//! Tests des fonctions pures de la Story tva1-4b (AC-2, AC-4, AC-5) :
//! proposition, contrôles de fond, avertissements base × taux, scission.
//!
//! Fixtures fictives.

use super::*;
use crate::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use chrono::NaiveDate;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn assujetti(method: VatMethod) -> StatutTva {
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
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

fn non_assujetti(motif: MotifNonAssujetti) -> StatutTva {
    StatutTva::NonAssujetti { motif }
}

fn effective() -> StatutTva {
    assujetti(VatMethod::Effective)
}

const TDFN: MethodSet = MethodSet {
    effective: false,
    net_tax_rate: true,
    flat_rate: false,
};

fn code(kind: VatCodeKind, cat: Option<&str>, methods: MethodSet, active: bool) -> CodeLu {
    CodeLu {
        kind,
        jurisdiction: Juridiction::CH,
        rate_category: cat.map(str::to_string),
        methods,
        active,
        deductible_pct: dec!(100),
        form_box: None,
        reverse_charge: false,
    }
}

/// Story 81-1c — la juridiction de fixture `DE`.
fn de() -> Juridiction {
    "DE".parse().unwrap()
}

/// Un code d'une autre juridiction (fixture : aucun code étranger ne se crée
/// par l'API), valide pour les trois méthodes.
fn code_de(kind: VatCodeKind, cat: Option<&str>) -> CodeLu {
    CodeLu {
        jurisdiction: de(),
        ..code(kind, cat, MethodSet::ALL, true)
    }
}

fn vente() -> CodeLu {
    code(
        VatCodeKind::Sale,
        Some("normal"),
        MethodSet::EFFECTIVE,
        true,
    )
}

fn achat() -> CodeLu {
    code(
        VatCodeKind::Purchase,
        Some("normal"),
        MethodSet::EFFECTIVE,
        true,
    )
}

fn hors_champ() -> CodeLu {
    code(VatCodeKind::Outside, None, MethodSet::ALL, true)
}

fn tva(code_id: i64, role: VatLineRole, group: i16, base: Option<Decimal>) -> Option<LineVat> {
    Some(LineVat {
        code_id,
        role,
        group,
        base_amount: base,
    })
}

fn ligne(
    rang: usize,
    debit: Decimal,
    credit: Decimal,
    vat: Option<LineVat>,
    role: Option<AccountRole>,
    account_type: AccountType,
) -> LigneACoder {
    LigneACoder {
        rang,
        debit,
        credit,
        vat,
        role,
        account_type,
    }
}

/// Vente de 100 au taux normal : produit 100 au crédit (base), TVA due 8.10 au
/// crédit, débiteur 108.10.
fn vente_100(code_id: i64, tva_due: Decimal) -> Vec<LigneACoder> {
    vec![
        ligne(1, dec!(108.10), dec!(0), None, None, AccountType::Asset),
        ligne(
            2,
            dec!(0),
            dec!(100),
            tva(code_id, VatLineRole::Base, 1, None),
            None,
            AccountType::Revenue,
        ),
        ligne(
            3,
            dec!(0),
            tva_due,
            tva(code_id, VatLineRole::Tax, 1, None),
            Some(AccountRole::VatPayable),
            AccountType::Liability,
        ),
    ]
}

fn codes(paires: &[(i64, CodeLu)]) -> HashMap<i64, CodeLu> {
    paires.iter().cloned().collect()
}

fn taux_normal(t: Option<Decimal>) -> TauxALaDate {
    HashMap::from([((Juridiction::CH, "normal".to_string()), t)])
}

fn controler(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    c: &HashMap<i64, CodeLu>,
) -> Result<Vec<AvertissementTva>, RefusTva> {
    controler_lignes(
        lignes,
        statut,
        c,
        &HashSet::new(),
        &taux_normal(Some(dec!(8.1))),
    )
}

fn refus(r: Result<Vec<AvertissementTva>, RefusTva>) -> RefusTva {
    r.expect_err("refus attendu")
}

// ---------------------------------------------------------------------------
// proposer_code
// ---------------------------------------------------------------------------

fn proposer(
    saisi: Option<i64>,
    article: Option<(i64, &CodeLu)>,
    defaut: Option<(i64, &CodeLu)>,
    eqs: &[(VatMethod, i64, CodeLu)],
    statut: &StatutTva,
) -> Proposition {
    proposer_code(EntreeProposition {
        saisi,
        article,
        equivalences_article: &[],
        defaut,
        equivalences: eqs,
        acquisitions: &[],
        statut,
        genre_de_document: None,
    })
}

fn propose(id: i64, source: SourceProposition) -> Proposition {
    Proposition {
        code_id: Some(id),
        source: Some(source),
        acquisition: None,
    }
}

#[test]
fn le_saisi_puis_l_article_l_emportent() {
    let v = vente();
    let st = effective();
    assert_eq!(
        proposer(Some(7), Some((8, &v)), Some((1, &v)), &[], &st),
        propose(7, SourceProposition::Saisi)
    );
    assert_eq!(
        proposer(None, Some((8, &v)), Some((1, &v)), &[], &st),
        propose(8, SourceProposition::Article)
    );
}

#[test]
fn le_defaut_actif_et_valide_est_propose() {
    let v = vente();
    assert_eq!(
        proposer(None, None, Some((1, &v)), &[], &effective()),
        propose(1, SourceProposition::Compte)
    );
    assert_eq!(
        proposer(None, None, None, &[], &effective()),
        Proposition::AUCUNE
    );
}

#[test]
fn le_defaut_inactif_ou_non_valide_cede_a_son_equivalent() {
    let tdfn = assujetti(VatMethod::NetTaxRate);
    let equivalent = code(VatCodeKind::Sale, Some("normal"), TDFN, true);
    let eqs = [(VatMethod::NetTaxRate, 2, equivalent.clone())];
    // Non valide pour la méthode : l'équivalent.
    let v = vente();
    assert_eq!(
        proposer(None, None, Some((1, &v)), &eqs, &tdfn),
        propose(2, SourceProposition::Equivalence)
    );
    // Inactif, en effective : l'équivalent pour l'effective.
    let inactif = code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, false);
    let eqs_eff = [(VatMethod::Effective, 3, vente())];
    assert_eq!(
        proposer(None, None, Some((1, &inactif)), &eqs_eff, &effective()),
        propose(3, SourceProposition::Equivalence)
    );
}

#[test]
fn un_equivalent_inactif_non_valide_ou_absent_ne_donne_rien() {
    let tdfn = assujetti(VatMethod::NetTaxRate);
    let v = vente();
    // Équivalent inactif.
    let eqs = [(
        VatMethod::NetTaxRate,
        2,
        code(VatCodeKind::Sale, Some("normal"), TDFN, false),
    )];
    assert_eq!(
        proposer(None, None, Some((1, &v)), &eqs, &tdfn),
        Proposition::AUCUNE
    );
    // Équivalent non valide pour la méthode.
    let eqs = [(VatMethod::NetTaxRate, 2, vente())];
    assert_eq!(
        proposer(None, None, Some((1, &v)), &eqs, &tdfn),
        Proposition::AUCUNE
    );
    // Aucune équivalence pour la méthode (une pour une autre).
    let eqs = [(
        VatMethod::FlatRate,
        2,
        code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, true),
    )];
    assert_eq!(
        proposer(None, None, Some((1, &v)), &eqs, &tdfn),
        Proposition::AUCUNE
    );
}

#[test]
fn hors_assujettissement_seul_un_defaut_admis_est_propose() {
    for motif in [
        MotifNonAssujetti::HorsInscription,
        MotifNonAssujetti::AnneeNonReglee,
    ] {
        let st = non_assujetti(motif);
        // Défaut imposable : rien, ni lui ni son équivalent.
        let v = vente();
        let eqs = [(VatMethod::Effective, 2, hors_champ())];
        assert_eq!(
            proposer(None, None, Some((1, &v)), &eqs, &st),
            Proposition::AUCUNE
        );
        // Défaut hors champ : proposé.
        let h = hors_champ();
        assert_eq!(
            proposer(None, None, Some((1, &h)), &[], &st),
            propose(1, SourceProposition::Compte)
        );
        // Vente sans catégorie (exonérée) : proposée.
        let exo = code(VatCodeKind::Sale, None, MethodSet::EFFECTIVE, true);
        assert_eq!(
            proposer(None, None, Some((1, &exo)), &[], &st),
            propose(1, SourceProposition::Compte)
        );
        // Défaut hors champ mais inactif : rien.
        let hi = code(VatCodeKind::Outside, None, MethodSet::ALL, false);
        assert_eq!(
            proposer(None, None, Some((1, &hi)), &[], &st),
            Proposition::AUCUNE
        );
    }
}

#[test]
fn exige_l_assujettissement_suit_le_rang_3() {
    assert!(vente().exige_l_assujettissement());
    assert!(achat().exige_l_assujettissement());
    for k in [VatCodeKind::Acquisition, VatCodeKind::Correction] {
        assert!(code(k, None, MethodSet::ALL, true).exige_l_assujettissement());
    }
    assert!(!hors_champ().exige_l_assujettissement());
    assert!(!code(VatCodeKind::Sale, None, MethodSet::ALL, true).exige_l_assujettissement());
}

// ---------------------------------------------------------------------------
// Story 83-4a (AC-15) — la famille d'acquisition proposée à côté du code
// ---------------------------------------------------------------------------

/// Un code d'achat ou d'acquisition `CH`, valide pour les trois méthodes, de
/// chiffre `fb` et de catégorie `cat`.
fn chiffre(kind: VatCodeKind, fb: Option<u16>, cat: &str) -> CodeLu {
    CodeLu {
        form_box: fb,
        ..code(kind, Some(cat), MethodSet::ALL, true)
    }
}

/// Les quatre acquisitions du jeu (identifiants 11 à 14), retrouvées par la
/// règle seule (chiffre de déduction, catégorie) : les noms ne sont que des
/// étiquettes de fixture.
fn quatre_acquisitions() -> Vec<(i64, String, CodeLu)> {
    use VatCodeKind::Acquisition as A;
    vec![
        (11, "APSETRM".into(), chiffre(A, Some(400), "normal")),
        (12, "APSETRMRED".into(), chiffre(A, Some(400), "reduced")),
        (13, "APSETRI".into(), chiffre(A, Some(405), "normal")),
        (14, "APSETRIRED".into(), chiffre(A, Some(405), "reduced")),
    ]
}

fn proposer_avec(
    defaut: &CodeLu,
    eqs: &[(VatMethod, i64, CodeLu)],
    acquisitions: &[(i64, String, CodeLu)],
    statut: &StatutTva,
) -> Proposition {
    proposer_code(EntreeProposition {
        saisi: None,
        article: None,
        equivalences_article: &[],
        defaut: Some((1, defaut)),
        equivalences: eqs,
        acquisitions,
        statut,
        genre_de_document: None,
    })
}

#[test]
fn compte_en_charges_propose_la_famille_charges() {
    let ipm = chiffre(VatCodeKind::Purchase, Some(400), "normal");
    let ipmred = chiffre(VatCodeKind::Purchase, Some(400), "reduced");
    let ipi = chiffre(VatCodeKind::Purchase, Some(405), "normal");
    let acq = quatre_acquisitions();
    for (defaut, attendu) in [(&ipm, 11), (&ipmred, 12), (&ipi, 13)] {
        let p = proposer_avec(defaut, &[], &acq, &effective());
        assert_eq!(p.code_id, Some(1), "le code proposé reste celui du compte");
        assert_eq!(p.acquisition, Some(attendu));
    }
}

#[test]
fn acquisition_inactive_ou_non_valide_n_est_pas_proposee() {
    let ipi = chiffre(VatCodeKind::Purchase, Some(405), "normal");
    let mut acq = quatre_acquisitions();
    acq[2].2.active = false;
    assert_eq!(
        proposer_avec(&ipi, &[], &acq, &effective()).acquisition,
        None
    );
    let mut acq = quatre_acquisitions();
    acq[2].2.methods = TDFN;
    assert_eq!(
        proposer_avec(&ipi, &[], &acq, &effective()).acquisition,
        None
    );
    // Une acquisition d'une autre juridiction n'est jamais proposée.
    let mut acq = quatre_acquisitions();
    acq[2].2.jurisdiction = de();
    assert_eq!(
        proposer_avec(&ipi, &[], &acq, &effective()).acquisition,
        None
    );
}

#[test]
fn compte_de_vente_ou_non_assujetti_sans_acquisition() {
    let acq = quatre_acquisitions();
    let mut v = vente();
    v.methods = MethodSet::ALL;
    let p = proposer_avec(&v, &[], &acq, &effective());
    assert_eq!(p.code_id, Some(1));
    assert_eq!(p.acquisition, None);
    let ipm = chiffre(VatCodeKind::Purchase, Some(400), "normal");
    let p = proposer_avec(
        &ipm,
        &[],
        &acq,
        &non_assujetti(MotifNonAssujetti::HorsInscription),
    );
    assert_eq!(p, Proposition::AUCUNE);
    // Un code d'achat d'une autre juridiction ne propose rien.
    let mut ipm_de = ipm.clone();
    ipm_de.jurisdiction = de();
    assert_eq!(
        proposer_avec(&ipm_de, &[], &acq, &effective()).acquisition,
        None
    );
}

#[test]
fn deux_candidats_le_plus_petit_par_code() {
    let ipm = chiffre(VatCodeKind::Purchase, Some(400), "normal");
    let mut acq = quatre_acquisitions();
    acq.push((
        9,
        "AAUTRE".into(),
        chiffre(VatCodeKind::Acquisition, Some(400), "normal"),
    ));
    assert_eq!(
        proposer_avec(&ipm, &[], &acq, &effective()).acquisition,
        Some(9)
    );
}

#[test]
fn acquisition_anterieure_sans_chiffre_vaut_la_constante() {
    // Un code antérieur sans chiffre déduit au 400 (repli de 83-1a) : il répond
    // à un compte en IPM, jamais à un compte en IPI.
    let acq = vec![(
        21,
        "ANCIEN".to_string(),
        chiffre(VatCodeKind::Acquisition, None, "normal"),
    )];
    let ipm = chiffre(VatCodeKind::Purchase, Some(400), "normal");
    let ipi = chiffre(VatCodeKind::Purchase, Some(405), "normal");
    assert_eq!(
        proposer_avec(&ipm, &[], &acq, &effective()).acquisition,
        Some(21)
    );
    assert_eq!(
        proposer_avec(&ipi, &[], &acq, &effective()).acquisition,
        None
    );
}

#[test]
fn l_equivalence_d_achat_propose_aussi_sa_famille() {
    let inactif = CodeLu {
        active: false,
        ..chiffre(VatCodeKind::Purchase, Some(400), "normal")
    };
    let eqs = [(
        VatMethod::Effective,
        5,
        chiffre(VatCodeKind::Purchase, Some(405), "reduced"),
    )];
    let p = proposer_avec(&inactif, &eqs, &quatre_acquisitions(), &effective());
    assert_eq!(p.code_id, Some(5));
    assert_eq!(p.acquisition, Some(14));
}

// ---------------------------------------------------------------------------
// scinder_tva, tva_attendue, controle_tva_requis
// ---------------------------------------------------------------------------

/// Table de vecteurs partagée (AC-5) — à recopier dans le test TypeScript de
/// tva1-5 : `(montant, pct, déductible, non déductible)`.
pub(super) const VECTEURS_SCISSION: &[(&str, &str, &str, &str)] = &[
    ("8.10", "100", "8.10", "0.00"),
    ("8.10", "0", "0.00", "8.10"),
    ("8.10", "50", "4.05", "4.05"),
    ("8.10", "33.33", "2.70", "5.40"),
    ("0.05", "50", "0.03", "0.02"),
    ("0.15", "50", "0.08", "0.07"),
    ("-0.05", "50", "-0.03", "-0.02"),
];

#[test]
fn scinder_tva_suit_les_vecteurs() {
    for (m, p, dd, nd) in VECTEURS_SCISSION {
        let m: Decimal = m.parse().unwrap();
        let p: Decimal = p.parse().unwrap();
        let (a, b) = scinder_tva(m, p);
        assert_eq!(
            (a, b),
            (dd.parse().unwrap(), nd.parse().unwrap()),
            "{m} à {p} %"
        );
        assert_eq!(a + b, m, "somme exacte");
    }
}

#[test]
fn tva_attendue_applique_la_part_deductible() {
    assert_eq!(tva_attendue(dec!(100), dec!(8.1), None), dec!(8.10));
    assert_eq!(
        tva_attendue(dec!(100), dec!(8.1), Some(dec!(100))),
        dec!(8.10)
    );
    assert_eq!(
        tva_attendue(dec!(100), dec!(8.1), Some(dec!(50))),
        dec!(4.05)
    );
    assert_eq!(tva_attendue(dec!(100), dec!(7.7), None), dec!(7.70));
}

#[test]
fn controle_tva_requis_trois_branches() {
    let v = LineVat {
        code_id: 1,
        role: VatLineRole::Base,
        group: 1,
        base_amount: None,
    };
    assert!(!controle_tva_requis([None, None], false), "sans TVA");
    assert!(
        !controle_tva_requis([None, Some(&v)], true),
        "contre-passation"
    );
    assert!(controle_tva_requis([None, Some(&v)], false), "codée");
}

// ---------------------------------------------------------------------------
// controler_lignes — refus (AC-4)
// ---------------------------------------------------------------------------

#[test]
fn une_ecriture_juste_passe_sans_avertissement() {
    let c = codes(&[(1, vente())]);
    assert_eq!(
        controler(&vente_100(1, dec!(8.10)), &effective(), &c),
        Ok(vec![])
    );
}

#[test]
fn rang_1_code_inconnu() {
    let r = refus(controler(
        &vente_100(9, dec!(8.10)),
        &effective(),
        &codes(&[]),
    ));
    assert_eq!(
        (r.code, r.ligne, r.groupe),
        (CodeRefusTva::CodeNotFound, 2, None)
    );
}

#[test]
fn rang_2_code_inactif_sauf_s_il_etait_deja_porte() {
    let mut v = vente();
    v.active = false;
    let c = codes(&[(1, v)]);
    let r = refus(controler(&vente_100(1, dec!(8.10)), &effective(), &c));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::CodeInactive, 2));
    // Déjà porté avant la modification : admis.
    let avant = HashSet::from([1]);
    assert_eq!(
        controler_lignes(
            &vente_100(1, dec!(8.10)),
            &effective(),
            &c,
            &avant,
            &taux_normal(Some(dec!(8.1)))
        ),
        Ok(vec![])
    );
}

#[test]
fn rang_3_hors_assujettissement_deux_motifs() {
    let c = codes(&[(1, vente())]);
    for motif in [
        MotifNonAssujetti::HorsInscription,
        MotifNonAssujetti::AnneeNonReglee,
    ] {
        let r = refus(controler(
            &vente_100(1, dec!(8.10)),
            &non_assujetti(motif),
            &c,
        ));
        assert_eq!(
            (r.code, r.ligne, r.motif_non_assujetti),
            (CodeRefusTva::NotRegistered, 2, Some(motif))
        );
    }
    // Un code hors champ passe hors assujettissement (ligne de base seule).
    let c = codes(&[(1, hors_champ())]);
    let lignes = vec![
        ligne(1, dec!(50), dec!(0), None, None, AccountType::Asset),
        ligne(
            2,
            dec!(0),
            dec!(50),
            tva(1, VatLineRole::Base, 1, None),
            None,
            AccountType::Revenue,
        ),
    ];
    assert_eq!(
        controler(
            &lignes,
            &non_assujetti(MotifNonAssujetti::HorsInscription),
            &c
        ),
        Ok(vec![])
    );
}

#[test]
fn rang_4_code_non_valide_pour_la_methode() {
    let c = codes(&[(1, vente())]);
    let r = refus(controler(
        &vente_100(1, dec!(8.10)),
        &assujetti(VatMethod::NetTaxRate),
        &c,
    ));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::NotValidForMethod, 2));
}

#[test]
fn rang_5_ligne_de_tva_en_tdfn_ou_forfaitaire() {
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let c = codes(&[(
            1,
            code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, true),
        )]);
        let r = refus(controler(&vente_100(1, dec!(8.10)), &assujetti(m), &c));
        assert_eq!(
            (r.code, r.ligne),
            (CodeRefusTva::TaxLineNotAllowed, 3),
            "{m}"
        );
    }
}

#[test]
fn rang_6_ligne_de_tva_hors_compte_de_tva() {
    let c = codes(&[(1, vente())]);
    for role in [None, Some(AccountRole::VatPayableDeferred)] {
        let mut l = vente_100(1, dec!(8.10));
        l[2].role = role;
        let r = refus(controler(&l, &effective(), &c));
        assert_eq!((r.code, r.ligne), (CodeRefusTva::TaxLineNotOnVatAccount, 3));
    }
    // Impôt préalable : admis.
    let mut l = vente_100(1, dec!(8.10));
    l[2].role = Some(AccountRole::VatRecoverable);
    assert!(controler(&l, &effective(), &c).is_ok());
}

#[test]
fn rang_7_ligne_de_base_sur_un_compte_de_tva() {
    let c = codes(&[(1, vente())]);
    for role in [
        AccountRole::VatPayable,
        AccountRole::VatRecoverable,
        AccountRole::VatPayableDeferred,
        AccountRole::VatRecoverableDeferred,
    ] {
        let mut l = vente_100(1, dec!(8.10));
        l[1].role = Some(role);
        let r = refus(controler(&l, &effective(), &c));
        assert_eq!(
            (r.code, r.ligne),
            (CodeRefusTva::BaseLineOnVatAccount, 2),
            "{role:?}"
        );
    }
}

#[test]
fn rang_8_code_de_vente_au_debit_d_une_charge() {
    let c = codes(&[(1, vente())]);
    let lignes = vec![
        ligne(
            1,
            dec!(100),
            dec!(0),
            tva(1, VatLineRole::Base, 1, None),
            None,
            AccountType::Expense,
        ),
        ligne(2, dec!(0), dec!(100), None, None, AccountType::Asset),
    ];
    let r = refus(controler(&lignes, &effective(), &c));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::SaleCodeOnExpenseDebit, 1));
    // Au crédit d'une charge (diminution), ou un achat au débit : admis.
    let mut credit = lignes.clone();
    credit[0].debit = dec!(0);
    credit[0].credit = dec!(100);
    credit[1].debit = dec!(100);
    credit[1].credit = dec!(0);
    assert!(controler(&credit, &effective(), &c).is_ok());
}

#[test]
fn rang_9_deux_codes_dans_un_groupe() {
    let c = codes(&[(1, vente()), (2, vente())]);
    let mut l = vente_100(1, dec!(8.10));
    l[2].vat = tva(2, VatLineRole::Tax, 1, None);
    let r = refus(controler(&l, &effective(), &c));
    assert_eq!(
        (r.code, r.ligne, r.groupe),
        (CodeRefusTva::GroupMixedCodes, 2, Some(1))
    );
}

#[test]
fn rang_10_ligne_de_tva_sans_base() {
    let c = codes(&[(1, vente())]);
    let mut l = vente_100(1, dec!(8.10));
    l[1].vat = None;
    let r = refus(controler(&l, &effective(), &c));
    assert_eq!(
        (r.code, r.ligne, r.groupe),
        (CodeRefusTva::TaxLineWithoutBase, 3, Some(1))
    );
    // Avec `baseAmount`, admise.
    l[2].vat = tva(1, VatLineRole::Tax, 1, Some(dec!(100)));
    assert_eq!(controler(&l, &effective(), &c), Ok(vec![]));
}

#[test]
fn l_ordre_des_refus_ligne_par_ligne_puis_groupe_par_groupe() {
    // Ligne 2 : rang 7 ; ligne 3 : rang 1. La ligne 2 parle d'abord.
    let c = codes(&[(1, vente())]);
    let mut l = vente_100(1, dec!(8.10));
    l[1].role = Some(AccountRole::VatPayable);
    l[2].vat = tva(9, VatLineRole::Tax, 1, None);
    let r = refus(controler(&l, &effective(), &c));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::BaseLineOnVatAccount, 2));

    // Sur une même ligne, le rang le plus bas : inactif (2) avant méthode (4).
    let mut v = vente();
    v.active = false;
    let c = codes(&[(1, v)]);
    let r = refus(controler(
        &vente_100(1, dec!(8.10)),
        &assujetti(VatMethod::NetTaxRate),
        &c,
    ));
    assert_eq!(r.code, CodeRefusTva::CodeInactive);

    // Les rangs 1-8 avant les rangs de groupe, même sur une ligne postérieure.
    let c = codes(&[(1, vente()), (2, vente())]);
    let mut l = vente_100(1, dec!(8.10));
    l[2].vat = tva(2, VatLineRole::Tax, 1, None); // rang 9 au groupe 1
    l.push(ligne(
        4,
        dec!(0),
        dec!(1),
        tva(1, VatLineRole::Tax, 2, None),
        None, // rang 6
        AccountType::Liability,
    ));
    let r = refus(controler(&l, &effective(), &c));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::TaxLineNotOnVatAccount, 4));

    // Groupes par numéro croissant, rang 9 puis 10 pour un groupe.
    let c = codes(&[(1, vente()), (2, vente())]);
    let l = vec![
        // Groupe 5 : deux codes (rang 9).
        ligne(
            1,
            dec!(0),
            dec!(10),
            tva(1, VatLineRole::Base, 5, None),
            None,
            AccountType::Revenue,
        ),
        ligne(
            2,
            dec!(0),
            dec!(10),
            tva(2, VatLineRole::Base, 5, None),
            None,
            AccountType::Revenue,
        ),
        // Groupe 3 : TVA sans base (rang 10), plus loin dans la requête.
        ligne(
            3,
            dec!(0),
            dec!(1),
            tva(1, VatLineRole::Tax, 3, None),
            Some(AccountRole::VatPayable),
            AccountType::Liability,
        ),
        ligne(4, dec!(21), dec!(0), None, None, AccountType::Asset),
    ];
    let r = refus(controler(&l, &effective(), &c));
    assert_eq!(
        (r.code, r.ligne, r.groupe),
        (CodeRefusTva::TaxLineWithoutBase, 3, Some(3))
    );
}

#[test]
fn les_rangs_4_et_5_ne_jugent_pas_une_date_non_assujettie() {
    // Code hors champ, valide en effective seule, ligne de TVA sur un compte de
    // TVA : hors assujettissement, ni rang 4 ni rang 5.
    let c = codes(&[(
        1,
        code(VatCodeKind::Outside, None, MethodSet::EFFECTIVE, true),
    )]);
    let r = controler(
        &vente_100(1, dec!(8.10)),
        &non_assujetti(MotifNonAssujetti::AnneeNonReglee),
        &c,
    );
    assert_eq!(r, Ok(vec![]));
}

// ---------------------------------------------------------------------------
// controler_lignes — avertissements (AC-5)
// ---------------------------------------------------------------------------

fn ecart(ligne: usize, groupe: i16, attendu: Decimal, trouve: Decimal) -> AvertissementTva {
    AvertissementTva {
        code: CodeAvertissementTva::AmountDeviation,
        ligne,
        groupe,
        attendu: Some(attendu),
        trouve: Some(trouve),
        categorie: None,
    }
}

#[test]
fn un_centime_passe_deux_centimes_avertissent() {
    let c = codes(&[(1, vente())]);
    assert_eq!(
        controler(&vente_100(1, dec!(8.11)), &effective(), &c),
        Ok(vec![])
    );
    assert_eq!(
        controler(&vente_100(1, dec!(8.09)), &effective(), &c),
        Ok(vec![])
    );
    assert_eq!(
        controler(&vente_100(1, dec!(8.12)), &effective(), &c),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(8.12))])
    );
}

#[test]
fn deux_bases_tolerent_deux_centimes() {
    let c = codes(&[(1, vente())]);
    let mut l = vente_100(1, dec!(8.12));
    l[1].credit = dec!(60);
    l.insert(
        2,
        ligne(
            5,
            dec!(0),
            dec!(40),
            tva(1, VatLineRole::Base, 1, None),
            None,
            AccountType::Revenue,
        ),
    );
    assert_eq!(controler(&l, &effective(), &c), Ok(vec![]));
    l[3].credit = dec!(8.13);
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(8.13))])
    );
}

#[test]
fn base_declaree_comparee_seule() {
    let c = codes(&[(1, vente())]);
    // Ligne de TVA à base déclarée 200, sans ligne de base : 16.20 attendu.
    let l = vec![
        ligne(1, dec!(16.25), dec!(0), None, None, AccountType::Asset),
        ligne(
            2,
            dec!(0),
            dec!(16.25),
            tva(1, VatLineRole::Tax, 1, Some(dec!(200))),
            Some(AccountRole::VatPayable),
            AccountType::Liability,
        ),
    ];
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(2, 1, dec!(16.20), dec!(16.25))])
    );
    // Mélange : la ligne à base déclarée seule, les autres à la somme des bases.
    let mut m = vente_100(1, dec!(8.10));
    m.push(ligne(
        4,
        dec!(0),
        dec!(4.05),
        tva(1, VatLineRole::Tax, 1, Some(dec!(50))),
        Some(AccountRole::VatPayable),
        AccountType::Liability,
    ));
    m.push(ligne(
        5,
        dec!(4.05),
        dec!(0),
        None,
        None,
        AccountType::Asset,
    ));
    assert_eq!(controler(&m, &effective(), &c), Ok(vec![]));
}

#[test]
fn deux_lignes_de_tva_se_comparent_ensemble() {
    let c = codes(&[(1, vente())]);
    let mut l = vente_100(1, dec!(5.00));
    l.push(ligne(
        4,
        dec!(0),
        dec!(3.10),
        tva(1, VatLineRole::Tax, 1, None),
        Some(AccountRole::VatPayable),
        AccountType::Liability,
    ));
    assert_eq!(controler(&l, &effective(), &c), Ok(vec![]));
    l[3].credit = dec!(3.20);
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(8.20))])
    );
}

#[test]
fn part_deductible_a_cinquante_pour_cent() {
    let mut a = achat();
    a.deductible_pct = dec!(50);
    let c = codes(&[(1, a)]);
    let l = |impot: Decimal| {
        vec![
            ligne(
                1,
                dec!(100),
                dec!(0),
                tva(1, VatLineRole::Base, 1, None),
                None,
                AccountType::Expense,
            ),
            ligne(
                2,
                impot,
                dec!(0),
                tva(1, VatLineRole::Tax, 1, None),
                Some(AccountRole::VatRecoverable),
                AccountType::Asset,
            ),
            ligne(3, dec!(4.05), dec!(0), None, None, AccountType::Expense),
            ligne(
                4,
                dec!(0),
                dec!(104.05) + impot,
                None,
                None,
                AccountType::Asset,
            ),
        ]
    };
    assert_eq!(controler(&l(dec!(4.05)), &effective(), &c), Ok(vec![]));
    assert_eq!(
        controler(&l(dec!(8.10)), &effective(), &c),
        Ok(vec![ecart(2, 1, dec!(4.05), dec!(8.10))])
    );
}

/// Impôt sur les acquisitions (revue de code P1, M1, C-4b-rp1-1) : charge 100
/// au débit (base), impôt préalable au débit (`VatRecoverable`), TVA due au
/// crédit (`VatPayable`), dette 100. Chaque côté se compare **séparément** à
/// l'attendu de la base, avec sa propre part déductible.
fn acquisition_100(prealable: Decimal, due: Decimal) -> Vec<LigneACoder> {
    vec![
        ligne(
            1,
            dec!(100),
            dec!(0),
            tva(1, VatLineRole::Base, 1, None),
            None,
            AccountType::Expense,
        ),
        ligne(
            2,
            prealable,
            dec!(0),
            tva(1, VatLineRole::Tax, 1, None),
            Some(AccountRole::VatRecoverable),
            AccountType::Asset,
        ),
        ligne(
            3,
            dec!(0),
            due,
            tva(1, VatLineRole::Tax, 1, None),
            Some(AccountRole::VatPayable),
            AccountType::Liability,
        ),
        ligne(
            4,
            dec!(0),
            dec!(100) + prealable - due,
            None,
            None,
            AccountType::Liability,
        ),
    ]
}

fn acquisition(pct: Decimal) -> HashMap<i64, CodeLu> {
    let mut a = code(
        VatCodeKind::Acquisition,
        Some("normal"),
        MethodSet::EFFECTIVE,
        true,
    );
    a.deductible_pct = pct;
    codes(&[(1, a)])
}

#[test]
fn une_acquisition_juste_n_est_pas_avertie() {
    // Les deux côtés se compensent : leur somme vaut 0, et la comparer à 8.10
    // avertissait à tort chaque acquisition juste.
    assert_eq!(
        controler(
            &acquisition_100(dec!(8.10), dec!(8.10)),
            &effective(),
            &acquisition(dec!(100))
        ),
        Ok(vec![])
    );
    // Part déductible de 50 % : TVA due entière, impôt préalable à moitié.
    assert_eq!(
        controler(
            &acquisition_100(dec!(4.05), dec!(8.10)),
            &effective(),
            &acquisition(dec!(50))
        ),
        Ok(vec![])
    );
}

#[test]
fn une_acquisition_fausse_est_avertie_par_cote() {
    let c = acquisition(dec!(50));
    // Impôt préalable entier malgré la part de 50 % : seul ce côté s'écarte.
    assert_eq!(
        controler(&acquisition_100(dec!(8.10), dec!(8.10)), &effective(), &c),
        Ok(vec![ecart(2, 1, dec!(4.05), dec!(8.10))])
    );
    // TVA due à la moitié : seul le côté de la TVA due s'écarte.
    assert_eq!(
        controler(&acquisition_100(dec!(4.05), dec!(4.05)), &effective(), &c),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(4.05))])
    );
    // La TVA due avant l'impôt préalable : l'attendu de chaque côté ne dépend
    // pas de l'ordre des lignes (L-6).
    let mut l = acquisition_100(dec!(8.10), dec!(4.05));
    l.swap(1, 2);
    l[1].rang = 2;
    l[2].rang = 3;
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![
            ecart(2, 1, dec!(8.10), dec!(4.05)),
            ecart(3, 1, dec!(4.05), dec!(8.10)),
        ])
    );
}

#[test]
fn deux_lignes_d_un_meme_cote_d_une_acquisition_se_somment() {
    // Revue de code P2, L5 (a) : la TVA due en deux lignes (5.00 + 3.10) se
    // somme, l'impôt préalable reste seul de son côté.
    let c = acquisition(dec!(100));
    let mut l = acquisition_100(dec!(8.10), dec!(5.00));
    l.push(ligne(
        5,
        dec!(0),
        dec!(3.10),
        tva(1, VatLineRole::Tax, 1, None),
        Some(AccountRole::VatPayable),
        AccountType::Liability,
    ));
    assert_eq!(controler(&l, &effective(), &c), Ok(vec![]));
    // Seconde ligne fausse : un seul avertissement, sur la première ligne du
    // côté de la TVA due (rang 3), la somme trouvée valant 8.20.
    l[4].credit = dec!(3.20);
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(8.20))])
    );
}

#[test]
fn une_acquisition_a_base_declaree_d_un_seul_cote() {
    // Revue de code P2, L5 (b) : l'impôt préalable porte `baseAmount` (100) et
    // se compare seul, à sa part de 50 % ; la TVA due se compare à la somme des
    // lignes de base, de son côté.
    let c = acquisition(dec!(50));
    let mut l = acquisition_100(dec!(4.05), dec!(8.10));
    l[1].vat = tva(1, VatLineRole::Tax, 1, Some(dec!(100)));
    assert_eq!(controler(&l, &effective(), &c), Ok(vec![]));
    // La TVA due fausse : seul son côté s'avertit.
    l[2].credit = dec!(4.05);
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(4.05))])
    );
    // L'impôt préalable à base déclarée faux : seul lui s'avertit.
    l[2].credit = dec!(8.10);
    l[1].debit = dec!(8.10);
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(2, 1, dec!(4.05), dec!(8.10))])
    );
}

#[test]
fn la_tva_oubliee_d_une_acquisition_s_attend_du_cote_prealable() {
    // Revue de code P2, L2 (C-4b-rp2-1) : sans aucune ligne de TVA, `expected`
    // applique la part déductible (côté impôt préalable), même en acquisition.
    let l = vec![
        ligne(
            1,
            dec!(100),
            dec!(0),
            tva(1, VatLineRole::Base, 1, None),
            None,
            AccountType::Expense,
        ),
        ligne(2, dec!(0), dec!(100), None, None, AccountType::Liability),
    ];
    assert_eq!(
        controler(&l, &effective(), &acquisition(dec!(50))),
        Ok(vec![ecart(1, 1, dec!(4.05), dec!(0))])
    );
    assert_eq!(
        controler(&l, &effective(), &acquisition(dec!(100))),
        Ok(vec![ecart(1, 1, dec!(8.10), dec!(0))])
    );
}

#[test]
fn categorie_sans_taux_a_la_date() {
    let c = codes(&[(1, vente())]);
    let r = controler_lignes(
        &vente_100(1, dec!(8.10)),
        &effective(),
        &c,
        &HashSet::new(),
        &taux_normal(None),
    );
    assert_eq!(
        r,
        Ok(vec![AvertissementTva {
            code: CodeAvertissementTva::RateMissingAtDate,
            ligne: 3,
            groupe: 1,
            attendu: None,
            trouve: None,
            categorie: Some("normal".into()),
        }])
    );
}

#[test]
fn le_taux_de_la_date_fait_l_attendu() {
    let c = codes(&[(1, vente())]);
    let a_77 = |tva_due| {
        controler_lignes(
            &vente_100(1, tva_due),
            &effective(),
            &c,
            &HashSet::new(),
            &taux_normal(Some(dec!(7.7))),
        )
    };
    assert_eq!(a_77(dec!(7.70)), Ok(vec![]));
    assert_eq!(
        a_77(dec!(8.10)),
        Ok(vec![ecart(3, 1, dec!(7.70), dec!(8.10))])
    );
}

#[test]
fn groupe_imposable_sans_ligne_de_tva() {
    let c = codes(&[(
        1,
        code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, true),
    )]);
    let l = vec![
        ligne(1, dec!(100), dec!(0), None, None, AccountType::Asset),
        ligne(
            2,
            dec!(0),
            dec!(100),
            tva(1, VatLineRole::Base, 4, None),
            None,
            AccountType::Revenue,
        ),
    ];
    // Effective : la TVA oubliée.
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(2, 4, dec!(8.10), dec!(0))])
    );
    // TDFN et forfaitaire : aucune ligne de TVA n'existe, rien.
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        assert_eq!(controler(&l, &assujetti(m), &c), Ok(vec![]), "{m}");
    }
    // Code sans catégorie : rien.
    let c = codes(&[(1, code(VatCodeKind::Sale, None, MethodSet::ALL, true))]);
    assert_eq!(controler(&l, &effective(), &c), Ok(vec![]));
}

#[test]
fn les_avertissements_se_rangent_groupe_par_groupe() {
    let c = codes(&[(1, vente())]);
    let mut l = vente_100(1, dec!(8.20));
    for x in &mut l {
        if let Some(v) = x.vat.as_mut() {
            v.group = 2;
        }
    }
    // Groupe 1, plus loin dans la requête, sans TVA (oubliée).
    l.push(ligne(
        4,
        dec!(0),
        dec!(10),
        tva(1, VatLineRole::Base, 1, None),
        None,
        AccountType::Revenue,
    ));
    l.push(ligne(5, dec!(10), dec!(0), None, None, AccountType::Asset));
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![
            ecart(4, 1, dec!(0.81), dec!(0)),
            ecart(3, 2, dec!(8.10), dec!(8.20)),
        ])
    );
}

// ---------------------------------------------------------------------------
// Story 81-1c (AC-7) — le contrôle des lignes de TVA par juridiction
// ---------------------------------------------------------------------------

/// Taux de la catégorie `normal` : 8,1 % en Suisse, 19 % en `DE` (fixture).
fn taux_ch_et_de() -> TauxALaDate {
    HashMap::from([
        ((Juridiction::CH, "normal".to_string()), Some(dec!(8.1))),
        ((de(), "normal".to_string()), Some(dec!(19))),
    ])
}

fn controler_de(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    c: &HashMap<i64, CodeLu>,
) -> Result<Vec<AvertissementTva>, RefusTva> {
    controler_lignes(lignes, statut, c, &HashSet::new(), &taux_ch_et_de())
}

/// Vente `DE` de 100 : produit 100 (base), TVA due étrangère `tva` au crédit
/// d'un compte de rôle `role`.
fn vente_de_100(tva_due: Decimal, role: Option<AccountRole>) -> Vec<LigneACoder> {
    let mut l = vente_100(1, tva_due);
    l[0].debit = dec!(100) + tva_due;
    l[2].role = role;
    l
}

#[test]
fn une_ligne_de_tva_etrangere_va_sur_un_compte_de_tva_etrangere() {
    let c = codes(&[(1, code_de(VatCodeKind::Sale, Some("normal")))]);
    // Effective : accepté, sans avertissement au taux DE (19 %).
    assert_eq!(
        controler_de(
            &vente_de_100(dec!(19), Some(AccountRole::ForeignVatPayable)),
            &effective(),
            &c
        ),
        Ok(vec![])
    );
    // TDFN et taux forfaitaire : la ligne de TVA d'un code étranger est admise.
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        assert!(
            controler_de(
                &vente_de_100(dec!(19), Some(AccountRole::ForeignVatPayable)),
                &assujetti(m),
                &c
            )
            .is_ok(),
            "{m}"
        );
    }
    // Société non assujettie en Suisse : le rang 3 ne juge pas un code étranger.
    for motif in [
        MotifNonAssujetti::HorsInscription,
        MotifNonAssujetti::AnneeNonReglee,
    ] {
        assert!(
            controler_de(
                &vente_de_100(dec!(19), Some(AccountRole::ForeignVatPayable)),
                &non_assujetti(motif),
                &c
            )
            .is_ok()
        );
    }
}

#[test]
fn en_tdfn_la_ligne_de_tva_suisse_reste_refusee() {
    let c = codes(&[(
        1,
        code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, true),
    )]);
    let r = refus(controler_de(
        &vente_100(1, dec!(8.10)),
        &assujetti(VatMethod::NetTaxRate),
        &c,
    ));
    assert_eq!(r.code, CodeRefusTva::TaxLineNotAllowed);
}

#[test]
fn rang_6_bis_compte_de_tva_de_l_autre_juridiction() {
    // Code CH sur un compte de TVA étrangère.
    let ch = codes(&[(1, vente())]);
    for role in [
        AccountRole::ForeignVatPayable,
        AccountRole::ForeignVatRecoverable,
    ] {
        let mut l = vente_100(1, dec!(8.10));
        l[2].role = Some(role);
        let r = refus(controler_de(&l, &effective(), &ch));
        assert_eq!(
            (r.code, r.ligne),
            (CodeRefusTva::TaxLineJurisdictionMismatch, 3),
            "{role:?}"
        );
        assert_eq!(r.code.as_str(), "VAT_TAX_LINE_JURISDICTION_MISMATCH");
    }
    // Code DE sur un compte de TVA suisse ou différé.
    let de_ = codes(&[(1, code_de(VatCodeKind::Sale, Some("normal")))]);
    for role in [
        AccountRole::VatPayable,
        AccountRole::VatRecoverable,
        AccountRole::VatPayableDeferred,
        AccountRole::VatRecoverableDeferred,
    ] {
        let r = refus(controler_de(
            &vente_de_100(dec!(19), Some(role)),
            &effective(),
            &de_,
        ));
        assert_eq!(
            r.code,
            CodeRefusTva::TaxLineJurisdictionMismatch,
            "{role:?}"
        );
    }
    // Code CH sur un compte différé : le rang 6 de 81-4b, inchangé.
    let mut l = vente_100(1, dec!(8.10));
    l[2].role = Some(AccountRole::VatPayableDeferred);
    assert_eq!(
        refus(controler_de(&l, &effective(), &ch)).code,
        CodeRefusTva::TaxLineNotOnVatAccount
    );
}

#[test]
fn ligne_de_tva_etrangere_hors_compte_de_tva_et_base_sur_compte_de_tva() {
    let c = codes(&[(1, code_de(VatCodeKind::Sale, Some("normal")))]);
    // TVA DE sur un compte de charge (aucun rôle) : rang 6.
    let mut l = vente_de_100(dec!(19), None);
    l[2].account_type = AccountType::Expense;
    assert_eq!(
        refus(controler_de(&l, &effective(), &c)).code,
        CodeRefusTva::TaxLineNotOnVatAccount
    );
    // Base DE sur un compte de TVA étrangère : rang 7.
    let mut l = vente_de_100(dec!(19), Some(AccountRole::ForeignVatPayable));
    l[1].role = Some(AccountRole::ForeignVatPayable);
    let r = refus(controler_de(&l, &effective(), &c));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::BaseLineOnVatAccount, 2));
}

#[test]
fn l_avertissement_d_un_groupe_etranger_se_lit_au_taux_de_sa_juridiction() {
    let c = codes(&[(1, code_de(VatCodeKind::Sale, Some("normal")))]);
    // 8,10 (le taux suisse) sur une vente DE : écart contre 19,00.
    assert_eq!(
        controler_de(
            &vente_de_100(dec!(8.10), Some(AccountRole::ForeignVatPayable)),
            &effective(),
            &c
        ),
        Ok(vec![ecart(3, 1, dec!(19.00), dec!(8.10))])
    );
    // Sans taux DE à la date : `RATE_MISSING_AT_DATE`, même si la Suisse en a un.
    let r = controler_lignes(
        &vente_de_100(dec!(19), Some(AccountRole::ForeignVatPayable)),
        &effective(),
        &c,
        &HashSet::new(),
        &taux_normal(Some(dec!(8.1))),
    )
    .unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].code, CodeAvertissementTva::RateMissingAtDate);
}

/// AC-7.9 — `COR` (correction 415 à catégorie) entre dans l'avertissement base × taux.
#[test]
fn une_correction_a_categorie_s_avertit_base_par_taux() {
    let c = codes(&[(
        1,
        code(
            VatCodeKind::Correction,
            Some("normal"),
            MethodSet::ALL,
            true,
        ),
    )]);
    let groupe = |tva_: Decimal| {
        vec![
            ligne(
                1,
                dec!(0),
                dec!(100),
                tva(1, VatLineRole::Base, 1, None),
                None,
                AccountType::Expense,
            ),
            ligne(
                2,
                dec!(0),
                tva_,
                tva(1, VatLineRole::Tax, 1, None),
                Some(AccountRole::VatRecoverable),
                AccountType::Asset,
            ),
            ligne(3, dec!(100) + tva_, dec!(0), None, None, AccountType::Asset),
        ]
    };
    assert_eq!(controler(&groupe(dec!(8.10)), &effective(), &c), Ok(vec![]));
    assert_eq!(
        controler(&groupe(dec!(5.00)), &effective(), &c),
        Ok(vec![ecart(2, 1, dec!(8.10), dec!(5.00))])
    );
}

/// AC-7.10 — `DIMCP*` (vente 235) au débit : admis sur un produit, refusé sur
/// une charge (rang 8 inchangé).
#[test]
fn une_diminution_de_la_contre_prestation_au_debit() {
    let c = codes(&[(1, vente())]);
    let lignes = |t: AccountType| {
        vec![
            ligne(
                1,
                dec!(100),
                dec!(0),
                tva(1, VatLineRole::Base, 1, None),
                None,
                t,
            ),
            ligne(
                2,
                dec!(8.10),
                dec!(0),
                tva(1, VatLineRole::Tax, 1, None),
                Some(AccountRole::VatPayable),
                AccountType::Liability,
            ),
            ligne(3, dec!(0), dec!(108.10), None, None, AccountType::Asset),
        ]
    };
    assert_eq!(
        controler(&lignes(AccountType::Revenue), &effective(), &c),
        Ok(vec![])
    );
    assert_eq!(
        refus(controler(&lignes(AccountType::Expense), &effective(), &c)).code,
        CodeRefusTva::SaleCodeOnExpenseDebit
    );
}

/// Le rang 6 bis se place entre les rangs 6 et 7 (ordre dérivé).
#[test]
fn le_rang_6_bis_entre_6_et_7() {
    assert!(CodeRefusTva::TaxLineNotOnVatAccount < CodeRefusTva::TaxLineJurisdictionMismatch);
    assert!(CodeRefusTva::TaxLineJurisdictionMismatch < CodeRefusTva::BaseLineOnVatAccount);
    // Dans une même écriture, la première ligne fautive l'emporte : une ligne
    // de TVA hors juridiction (ligne 3) avant une ligne de base sur un compte de
    // TVA (ligne 4) rend 6 bis.
    let c = codes(&[(1, vente())]);
    let mut l = vente_100(1, dec!(8.10));
    l[2].role = Some(AccountRole::ForeignVatPayable);
    l.push(ligne(
        4,
        dec!(0),
        dec!(1),
        tva(1, VatLineRole::Base, 1, None),
        Some(AccountRole::VatPayable),
        AccountType::Liability,
    ));
    assert_eq!(
        refus(controler(&l, &effective(), &c)).code,
        CodeRefusTva::TaxLineJurisdictionMismatch
    );
}

// ---------------------------------------------------------------------------
// Story 83-4a (AC-2, AC-4) — unités de comparaison et tolérance, extraites
// ---------------------------------------------------------------------------

/// Une ligne vue par `unites_de_comparaison`.
fn vue(
    debit: Decimal,
    credit: Decimal,
    role: Option<AccountRole>,
    est_impot: bool,
    base: Option<Decimal>,
) -> LigneDeComparaison {
    LigneDeComparaison {
        debit,
        credit,
        role_du_compte: role,
        est_impot,
        base_declaree: base,
    }
}

const PREALABLE: Option<AccountRole> = Some(AccountRole::VatRecoverable);
const DUE: Option<AccountRole> = Some(AccountRole::VatPayable);

#[test]
fn tolerance_un_centime_par_base_au_moins_un() {
    assert_eq!(tolerance_tva(0), dec!(0.01));
    assert_eq!(tolerance_tva(1), dec!(0.01));
    assert_eq!(tolerance_tva(2), dec!(0.02));
}

#[test]
fn unites_une_base_une_tva_et_deux_bases_une_tva() {
    let u = unites_de_comparaison(&[
        vue(dec!(100), dec!(0), None, false, None),
        vue(dec!(8.10), dec!(0), PREALABLE, true, None),
    ]);
    assert_eq!(
        u,
        vec![UniteDeComparaison {
            cote_impot_prealable: true,
            impots: vec![1],
            base: dec!(100),
            tolerance: dec!(0.01),
        }]
    );
    let u = unites_de_comparaison(&[
        vue(dec!(60), dec!(0), None, false, None),
        vue(dec!(40), dec!(0), None, false, None),
        vue(dec!(8.10), dec!(0), PREALABLE, true, None),
    ]);
    assert_eq!(u.len(), 1);
    assert_eq!((u[0].base, u[0].tolerance), (dec!(100), dec!(0.02)));
}

#[test]
fn unites_base_declaree_seule_et_groupe_sans_tva() {
    let u = unites_de_comparaison(&[vue(dec!(8.10), dec!(0), PREALABLE, true, Some(dec!(100)))]);
    assert_eq!(
        u,
        vec![UniteDeComparaison {
            cote_impot_prealable: true,
            impots: vec![0],
            base: dec!(100),
            tolerance: dec!(0.01),
        }]
    );
    assert!(unites_de_comparaison(&[vue(dec!(100), dec!(0), None, false, None)]).is_empty());
}

#[test]
fn unites_contre_passation_base_en_valeur_absolue() {
    let u = unites_de_comparaison(&[
        vue(dec!(0), dec!(100), None, false, None),
        vue(dec!(0), dec!(8.10), PREALABLE, true, None),
    ]);
    assert_eq!(u.len(), 1);
    assert_eq!(u[0].base, dec!(100));
}

#[test]
fn unites_d_une_acquisition_cote_par_cote() {
    // Deux lignes `tax` sans base : une unité par côté, chacune à sa base déclarée.
    let u = unites_de_comparaison(&[
        vue(dec!(0), dec!(81), DUE, true, Some(dec!(1000))),
        vue(dec!(81), dec!(0), PREALABLE, true, Some(dec!(1000))),
    ]);
    assert_eq!(
        u.iter()
            .map(|x| (x.cote_impot_prealable, x.impots.clone()))
            .collect::<Vec<_>>(),
        vec![(false, vec![0]), (true, vec![1])]
    );
    // Ligne de base, ligne due à base déclarée, ligne d'impôt préalable : la base de
    // l'impôt préalable est celle des lignes de base, comptée une fois.
    let u = unites_de_comparaison(&[
        vue(dec!(1000), dec!(0), None, false, None),
        vue(dec!(0), dec!(81), DUE, true, Some(dec!(1000))),
        vue(dec!(81), dec!(0), PREALABLE, true, None),
    ]);
    let prealable: Vec<_> = u.iter().filter(|x| x.cote_impot_prealable).collect();
    assert_eq!(prealable.len(), 1);
    assert_eq!(
        (prealable[0].base, prealable[0].impots.clone()),
        (dec!(1000), vec![2])
    );
    // Sans ligne d'impôt préalable : aucune unité de ce côté.
    let u = unites_de_comparaison(&[vue(dec!(0), dec!(81), DUE, true, Some(dec!(1000)))]);
    assert!(u.iter().all(|x| !x.cote_impot_prealable));
}

/// AC-7.2 — l'assujettissement suisse ne juge pas un code étranger.
#[test]
fn un_code_etranger_n_exige_pas_l_assujettissement_suisse() {
    for kind in VatCodeKind::ALL {
        assert!(
            !code_de(kind, Some("normal")).exige_l_assujettissement(),
            "{kind}"
        );
    }
}

// ---------------------------------------------------------------------------
// Story 85-8a1 (AC-2 a, AC-4, AC-7 e) — le code d'achat sur un compte de produit
// ---------------------------------------------------------------------------

/// AC-2 a — le prédicat partagé : vrai pour `purchase` et `acquisition`
/// seulement (M-C3 : rendu faux pour `acquisition`, ce test rougit).
#[test]
fn s8a1_le_predicat_du_code_d_achat_suit_le_genre() {
    for kind in VatCodeKind::ALL {
        let attendu = matches!(kind, VatCodeKind::Purchase | VatCodeKind::Acquisition);
        assert_eq!(
            est_code_d_achat(&code(kind, None, MethodSet::ALL, true)),
            attendu,
            "{kind:?}"
        );
    }
}

/// AC-7 e — table genre × type de compte × côté × rôle : l'avertissement
/// `VAT_PURCHASE_CODE_ON_REVENUE` pour (`purchase` | `acquisition`, `Revenue`,
/// `Base` | `BaseDeferred`, les deux côtés) seulement ; jamais un refus (le
/// seul refus de la table est le rang 8, code de vente au débit d'une charge).
#[test]
fn s8a1_l_avertissement_du_code_d_achat_sur_un_produit() {
    let roles = [
        VatLineRole::Base,
        VatLineRole::Tax,
        VatLineRole::BaseDeferred,
        VatLineRole::TaxDeferred,
    ];
    let types = [
        AccountType::Revenue,
        AccountType::Expense,
        AccountType::Asset,
    ];
    for kind in VatCodeKind::ALL {
        let c = codes(&[(7, code(kind, None, MethodSet::ALL, true))]);
        for account_type in types {
            for au_debit in [true, false] {
                for role in roles {
                    let (debit, credit) = if au_debit {
                        (dec!(100), dec!(0))
                    } else {
                        (dec!(0), dec!(100))
                    };
                    // Une ligne de TVA sur un compte de TVA due (rang 6), base
                    // déclarée (rang 10) ; une base sur un compte sans rôle (rang 7).
                    let (role_du_compte, base) = if role.is_tax() {
                        (Some(AccountRole::VatPayable), Some(dec!(100)))
                    } else {
                        (None, None)
                    };
                    let lignes = vec![
                        ligne(1, credit, debit, None, None, AccountType::Asset),
                        ligne(
                            2,
                            debit,
                            credit,
                            tva(7, role, 1, base),
                            role_du_compte,
                            account_type,
                        ),
                    ];
                    let cas = format!("{kind:?} {account_type:?} débit={au_debit} {role:?}");
                    let r = controler(&lignes, &effective(), &c);
                    if kind == VatCodeKind::Sale && au_debit && account_type == AccountType::Expense
                    {
                        assert_eq!(refus(r).code, CodeRefusTva::SaleCodeOnExpenseDebit, "{cas}");
                        continue;
                    }
                    let w = r.unwrap_or_else(|e| panic!("{cas} : refus inattendu {e:?}"));
                    let attendu = matches!(kind, VatCodeKind::Purchase | VatCodeKind::Acquisition)
                        && account_type == AccountType::Revenue
                        && !role.is_tax();
                    let porte = w
                        .iter()
                        .any(|a| a.code == CodeAvertissementTva::PurchaseCodeOnRevenue);
                    assert_eq!(porte, attendu, "{cas} : {w:?}");
                    if attendu {
                        assert_eq!(
                            w,
                            vec![AvertissementTva {
                                code: CodeAvertissementTva::PurchaseCodeOnRevenue,
                                ligne: 2,
                                groupe: 1,
                                attendu: None,
                                trouve: None,
                                categorie: None,
                            }],
                            "{cas}"
                        );
                    }
                }
            }
        }
    }
}

/// AC-4 — l'avertissement se range avec ceux du groupe, dans l'ordre des
/// lignes : un code d'achat imposable sans ligne de TVA (TVA oubliée, ligne 2)
/// et sa base sur un produit (ligne 2) ; la représentation JSON du code.
#[test]
fn s8a1_l_avertissement_se_range_dans_le_groupe() {
    let c = codes(&[(
        7,
        code(VatCodeKind::Purchase, Some("normal"), MethodSet::ALL, true),
    )]);
    let lignes = vec![
        ligne(1, dec!(100), dec!(0), None, None, AccountType::Asset),
        ligne(
            2,
            dec!(0),
            dec!(100),
            tva(7, VatLineRole::Base, 3, None),
            None,
            AccountType::Revenue,
        ),
    ];
    let w = controler(&lignes, &effective(), &c).unwrap();
    let genres: Vec<_> = w.iter().map(|a| (a.code, a.ligne, a.groupe)).collect();
    assert_eq!(
        genres,
        vec![
            (CodeAvertissementTva::AmountDeviation, 2, 3),
            (CodeAvertissementTva::PurchaseCodeOnRevenue, 2, 3),
        ]
    );
    assert_eq!(
        CodeAvertissementTva::PurchaseCodeOnRevenue.as_str(),
        "VAT_PURCHASE_CODE_ON_REVENUE"
    );
}
