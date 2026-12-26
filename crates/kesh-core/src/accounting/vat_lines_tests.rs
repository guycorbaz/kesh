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
        activity_id: None,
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
        codes_a_activite: &[],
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
    // Non valide pour la méthode : l'équivalent. Story 86-3 (AC-3b) : en TDFN, l'équivalent de
    // vente doit porter une activité (code d'activité), sans quoi il n'est pas proposé.
    let v = vente();
    assert_eq!(
        proposer_86_3(None, &[], Some((1, &v)), &eqs, &tdfn, &[2]),
        propose(2, SourceProposition::Equivalence)
    );
    assert_eq!(
        proposer(None, None, Some((1, &v)), &eqs, &tdfn),
        Proposition::AUCUNE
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
        codes_a_activite: &[],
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
        activity_id: None,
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

/// Le règlement d'une pièce en attente (lignes en rôle différé) dans une année en
/// TDFN ou au taux forfaitaire : le code du refus ne change pas (rang 5, ou rang 4
/// d'un code valable en méthode effective seulement), le refus le signale. Une
/// ligne de TVA saisie, ou le même transfert en effective d'un code invalide, non.
#[test]
fn le_refus_d_une_piece_en_attente_se_signale() {
    let mut transfert = vente_100(1, dec!(8.10));
    for l in &mut transfert {
        if let Some(v) = &mut l.vat
            && v.role == VatLineRole::Tax
        {
            v.role = VatLineRole::TaxDeferred;
        }
    }
    let toutes = codes(&[(
        1,
        code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, true),
    )]);
    let effective_seule = codes(&[(
        1,
        code(
            VatCodeKind::Sale,
            Some("normal"),
            MethodSet::EFFECTIVE,
            true,
        ),
    )]);
    let tdfn_seule = codes(&[(1, code(VatCodeKind::Sale, Some("normal"), TDFN, true))]);
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        for (c, attendu) in [
            (&toutes, CodeRefusTva::TaxLineNotAllowed),
            (&effective_seule, CodeRefusTva::NotValidForMethod),
        ] {
            let r = refus(controler(&transfert, &assujetti(m), c));
            assert_eq!((r.code, r.piece_en_attente), (attendu, true), "{m}");
            let r = refus(controler(&vente_100(1, dec!(8.10)), &assujetti(m), c));
            assert_eq!((r.code, r.piece_en_attente), (attendu, false), "{m}");
        }
    }
    let r = refus(controler(&transfert, &effective(), &tdfn_seule));
    assert_eq!(
        (r.code, r.piece_en_attente),
        (CodeRefusTva::NotValidForMethod, false)
    );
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
        activite: None,
        annee: None,
        methode_du_taux: None,
        variante: None,
        methode_de_l_annee: None,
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
            activite: None,
            annee: None,
            methode_du_taux: None,
            variante: None,
            methode_de_l_annee: None,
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
                    // Story 87-1a (AC-2) : une ligne `tax_deferred` va sur le
                    // compte différé.
                    let (role_du_compte, base) = if role == VatLineRole::TaxDeferred {
                        (Some(AccountRole::VatPayableDeferred), Some(dec!(100)))
                    } else if role.is_tax() {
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
                                activite: None,
                                annee: None,
                                methode_du_taux: None,
                                variante: None,
                                methode_de_l_annee: None,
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

// ---------------------------------------------------------------------------
// Story 87-1a (AC-2) — le rang 6 élargi aux rôles différés (T-c5, T-c6)
// ---------------------------------------------------------------------------

/// [`vente_100`] dont la base et la TVA sont en rôles différés, la TVA sur un
/// compte de rôle `role`.
fn vente_100_differee(tva_due: Decimal, role: Option<AccountRole>) -> Vec<LigneACoder> {
    let mut l = vente_100(1, tva_due);
    l[1].vat = tva(1, VatLineRole::BaseDeferred, 1, None);
    l[2].vat = tva(1, VatLineRole::TaxDeferred, 1, None);
    l[2].role = role;
    l
}

/// T-c5 — `tax_deferred` d'un code `CH` n'est admise que sur un compte différé ;
/// `tax` sur un compte différé reste refusée ; un code étranger n'admet aucune
/// ligne `tax_deferred` (rang 6 bis sur un compte de TVA suisse, rang 6 sinon) ;
/// une base différée sur un compte différé reste au rang 7.
#[test]
fn s87_1a_rang_6_admet_la_tva_differee_sur_un_compte_differe() {
    let ch = codes(&[(1, vente())]);
    for role in [
        AccountRole::VatPayableDeferred,
        AccountRole::VatRecoverableDeferred,
    ] {
        assert!(
            controler(
                &vente_100_differee(dec!(8.10), Some(role)),
                &effective(),
                &ch
            )
            .is_ok(),
            "{role:?}"
        );
    }
    for role in [
        None,
        Some(AccountRole::VatPayable),
        Some(AccountRole::VatRecoverable),
    ] {
        let r = refus(controler(
            &vente_100_differee(dec!(8.10), role),
            &effective(),
            &ch,
        ));
        assert_eq!(
            (r.code, r.ligne),
            (CodeRefusTva::TaxLineNotOnVatAccount, 3),
            "{role:?}"
        );
    }
    // `tax` sur un compte différé : refusée (inchangé).
    let mut l = vente_100(1, dec!(8.10));
    l[2].role = Some(AccountRole::VatRecoverableDeferred);
    assert_eq!(
        refus(controler(&l, &effective(), &ch)).code,
        CodeRefusTva::TaxLineNotOnVatAccount
    );
    // Code `CH`, `tax_deferred` sur un compte de TVA étrangère : rang 6 bis.
    let r = refus(controler_de(
        &vente_100_differee(dec!(8.10), Some(AccountRole::ForeignVatPayable)),
        &effective(),
        &ch,
    ));
    assert_eq!(r.code, CodeRefusTva::TaxLineJurisdictionMismatch);
    // Code étranger : aucune ligne `tax_deferred`.
    let de_ = codes(&[(1, code_de(VatCodeKind::Sale, Some("normal")))]);
    for (role, attendu) in [
        (
            Some(AccountRole::ForeignVatPayable),
            CodeRefusTva::TaxLineNotOnVatAccount,
        ),
        (None, CodeRefusTva::TaxLineNotOnVatAccount),
        (
            Some(AccountRole::VatPayable),
            CodeRefusTva::TaxLineJurisdictionMismatch,
        ),
        (
            Some(AccountRole::VatPayableDeferred),
            CodeRefusTva::TaxLineJurisdictionMismatch,
        ),
    ] {
        let mut l = vente_100_differee(dec!(19), role);
        l[0].debit = dec!(119);
        assert_eq!(
            refus(controler_de(&l, &effective(), &de_)).code,
            attendu,
            "{role:?}"
        );
    }
    // Base différée sur un compte différé : rang 7.
    let mut l = vente_100_differee(dec!(8.10), Some(AccountRole::VatPayableDeferred));
    l[1].role = Some(AccountRole::VatPayableDeferred);
    let r = refus(controler(&l, &effective(), &ch));
    assert_eq!((r.code, r.ligne), (CodeRefusTva::BaseLineOnVatAccount, 2));
}

/// T-c6 — l'avertissement base × taux compare un groupe différé comme un groupe
/// ordinaire ; côté impôt préalable (part déductible) pour
/// `VatRecoverableDeferred`.
#[test]
fn s87_1a_base_fois_taux_sur_un_groupe_differe() {
    let ch = codes(&[(1, vente())]);
    assert_eq!(
        controler(
            &vente_100_differee(dec!(8.20), Some(AccountRole::VatPayableDeferred)),
            &effective(),
            &ch
        ),
        Ok(vec![ecart(3, 1, dec!(8.10), dec!(8.20))])
    );
    let mut a = achat();
    a.deductible_pct = dec!(50);
    let c = codes(&[(1, a)]);
    let l = vec![
        ligne(
            1,
            dec!(100),
            dec!(0),
            tva(1, VatLineRole::BaseDeferred, 1, None),
            None,
            AccountType::Expense,
        ),
        ligne(
            2,
            dec!(8.10),
            dec!(0),
            tva(1, VatLineRole::TaxDeferred, 1, None),
            Some(AccountRole::VatRecoverableDeferred),
            AccountType::Asset,
        ),
        ligne(3, dec!(0), dec!(108.10), None, None, AccountType::Liability),
    ];
    assert_eq!(
        controler(&l, &effective(), &c),
        Ok(vec![ecart(2, 1, dec!(4.05), dec!(8.10))])
    );
}

// ---------------------------------------------------------------------------
// Story 87-2a (AC-14, C-2a-8) — le groupe de transfert
// ---------------------------------------------------------------------------

/// Un transfert d'une facture d'un ancien taux (7,7 %), réglée quand le taux
/// du jour est 8,1 % : `D tax_deferred / C tax`, base déclarée 100, impôt 7.70.
/// Aucun `VAT_AMOUNT_DEVIATION` : un groupe de transfert reprend le taux de la
/// facture, comme une contre-passation (mutation M5).
#[test]
fn un_groupe_de_transfert_n_avertit_pas_du_taux() {
    let c = codes(&[(1, vente())]);
    let transfert = vec![
        ligne(
            1,
            dec!(7.70),
            dec!(0),
            tva(1, VatLineRole::TaxDeferred, 1, Some(dec!(100))),
            Some(AccountRole::VatPayableDeferred),
            AccountType::Liability,
        ),
        ligne(
            2,
            dec!(0),
            dec!(7.70),
            tva(1, VatLineRole::Tax, 1, Some(dec!(100))),
            Some(AccountRole::VatPayable),
            AccountType::Liability,
        ),
    ];
    assert_eq!(controler(&transfert, &effective(), &c), Ok(vec![]));
    // Sans la ligne différée (une ligne `tax` seule à base déclarée), le même
    // impôt avertit : c'est bien le marqueur de transfert qui tait l'écart.
    let seule = vec![
        ligne(1, dec!(7.70), dec!(0), None, None, AccountType::Asset),
        transfert[1].clone(),
    ];
    assert!(matches!(
        controler(&seule, &effective(), &c).as_deref(),
        Ok([a]) if a.code == CodeAvertissementTva::AmountDeviation
    ));
}

/// Le marqueur : une ligne `tax_deferred` à base déclarée ; la ligne différée
/// d'une vente (sans base déclarée) n'en fait pas un groupe de transfert.
#[test]
fn le_marqueur_du_groupe_de_transfert() {
    let a = tva(1, VatLineRole::TaxDeferred, 1, Some(dec!(10))).unwrap();
    let b = tva(1, VatLineRole::TaxDeferred, 1, None).unwrap();
    let t = tva(1, VatLineRole::Tax, 1, Some(dec!(10))).unwrap();
    assert!(est_groupe_de_transfert([&a]));
    assert!(est_groupe_de_transfert([&t, &a]));
    assert!(!est_groupe_de_transfert([&b]));
    assert!(!est_groupe_de_transfert([&t]));
}

// ---------------------------------------------------------------------------
// Story 86-3 (AC-4) — avertissements de taux net de la saisie
// ---------------------------------------------------------------------------

/// Une base d'activité (code 10, activité 7) au crédit d'un produit, rang `rang`.
fn base_activite(rang: usize, code_id: i64, group: i16) -> LigneACoder {
    ligne(
        rang,
        dec!(0),
        dec!(100),
        tva(code_id, VatLineRole::Base, group, None),
        None,
        AccountType::Revenue,
    )
}

fn activites(paires: &[(i64, i64)]) -> HashMap<i64, i64> {
    paires.iter().copied().collect()
}

fn taux_net(method: VatMethod) -> TauxNetLu {
    TauxNetLu {
        method,
        own_rate: true,
    }
}

#[test]
fn s86_3_tdfn_sans_taux_avertit_au_rang_de_la_premiere_base() {
    let lignes = vec![
        ligne(1, dec!(100), dec!(0), None, None, AccountType::Asset),
        base_activite(2, 10, 1),
    ];
    let a = avertissements_taux_net_des_lignes(
        &lignes,
        &assujetti(VatMethod::NetTaxRate),
        &activites(&[(10, 7)]),
        &HashMap::new(),
    );
    assert_eq!(
        a,
        vec![AvertissementTva {
            code: CodeAvertissementTva::NetRateMissing,
            ligne: 2,
            groupe: 1,
            attendu: None,
            trouve: None,
            categorie: None,
            activite: Some(7),
            annee: Some(2024),
            methode_du_taux: None,
            variante: None,
            methode_de_l_annee: None,
        }]
    );
    assert_eq!(a[0].code.as_str(), "VAT_NET_RATE_MISSING");
}

#[test]
fn s86_3_taux_d_une_autre_methode_avertit_du_desaccord() {
    let lignes = vec![base_activite(1, 10, 1)];
    let taux = HashMap::from([(7, taux_net(VatMethod::FlatRate))]);
    let a = avertissements_taux_net_des_lignes(
        &lignes,
        &assujetti(VatMethod::NetTaxRate),
        &activites(&[(10, 7)]),
        &taux,
    );
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].code, CodeAvertissementTva::NetRateMethodMismatch);
    assert_eq!(a[0].code.as_str(), "VAT_NET_RATE_METHOD_MISMATCH");
    assert_eq!(a[0].methode_du_taux, Some(VatMethod::FlatRate));
    assert_eq!((a[0].activite, a[0].annee), (Some(7), Some(2024)));
}

#[test]
fn s86_3_taux_present_de_la_bonne_methode_rien() {
    let lignes = vec![base_activite(1, 10, 1)];
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let taux = HashMap::from([(7, taux_net(m))]);
        assert!(
            avertissements_taux_net_des_lignes(
                &lignes,
                &assujetti(m),
                &activites(&[(10, 7)]),
                &taux
            )
            .is_empty(),
            "{m:?}"
        );
    }
}

#[test]
fn s86_3_au_taux_forfaitaire_sans_taux_avertit_aussi() {
    let a = avertissements_taux_net_des_lignes(
        &[base_activite(1, 10, 1)],
        &assujetti(VatMethod::FlatRate),
        &activites(&[(10, 7)]),
        &HashMap::new(),
    );
    assert_eq!(a.len(), 1);
    assert_eq!(a[0].code, CodeAvertissementTva::NetRateMissing);
}

#[test]
fn s86_3_effective_ou_non_assujetti_rien() {
    let lignes = vec![base_activite(1, 10, 1)];
    for st in [
        effective(),
        non_assujetti(MotifNonAssujetti::HorsInscription),
    ] {
        assert!(
            avertissements_taux_net_des_lignes(
                &lignes,
                &st,
                &activites(&[(10, 7)]),
                &HashMap::new()
            )
            .is_empty(),
            "{st:?}"
        );
    }
}

#[test]
fn s86_3_code_sans_activite_rien() {
    assert!(
        avertissements_taux_net_des_lignes(
            &[base_activite(1, 11, 1)],
            &assujetti(VatMethod::NetTaxRate),
            &activites(&[(10, 7)]),
            &HashMap::new(),
        )
        .is_empty()
    );
}

#[test]
fn s86_3_deux_bases_du_meme_groupe_un_seul_avertissement() {
    let lignes = vec![
        ligne(
            1,
            dec!(100),
            dec!(0),
            tva(10, VatLineRole::Tax, 1, None),
            Some(AccountRole::VatPayable),
            AccountType::Liability,
        ),
        base_activite(2, 10, 1),
        base_activite(3, 10, 1),
    ];
    let a = avertissements_taux_net_des_lignes(
        &lignes,
        &assujetti(VatMethod::NetTaxRate),
        &activites(&[(10, 7)]),
        &HashMap::new(),
    );
    // Un seul, au rang de la première `base` (2), non de la première ligne du groupe (1).
    assert_eq!(a.len(), 1);
    assert_eq!((a[0].ligne, a[0].groupe), (2, 1));
}

#[test]
fn s86_3_deux_groupes_sans_taux_deux_avertissements_dans_l_ordre() {
    let lignes = vec![base_activite(1, 20, 2), base_activite(2, 10, 1)];
    let a = avertissements_taux_net_des_lignes(
        &lignes,
        &assujetti(VatMethod::NetTaxRate),
        &activites(&[(10, 7), (20, 8)]),
        &HashMap::new(),
    );
    assert_eq!(
        a.iter().map(|w| (w.groupe, w.activite)).collect::<Vec<_>>(),
        vec![(1, Some(7)), (2, Some(8))]
    );
}

#[test]
fn s86_3_groupe_de_la_seule_ligne_tax_rien() {
    let lignes = vec![ligne(
        1,
        dec!(0),
        dec!(19),
        tva(10, VatLineRole::Tax, 1, Some(dec!(100))),
        Some(AccountRole::ForeignVatPayable),
        AccountType::Liability,
    )];
    assert!(
        avertissements_taux_net_des_lignes(
            &lignes,
            &assujetti(VatMethod::NetTaxRate),
            &activites(&[(10, 7)]),
            &HashMap::new(),
        )
        .is_empty()
    );
}

// ---------------------------------------------------------------------------
// Story 86-3 (AC-3b) — vente imposable sans activité, vente à option (205)
// ---------------------------------------------------------------------------

fn vente_tdfn_et_effective() -> CodeLu {
    code(
        VatCodeKind::Sale,
        Some("normal"),
        MethodSet {
            effective: true,
            net_tax_rate: true,
            flat_rate: true,
        },
        true,
    )
}

fn vente_a_chiffre(chiffre: u16) -> CodeLu {
    CodeLu {
        form_box: Some(chiffre),
        rate_category: None,
        ..vente_tdfn_et_effective()
    }
}

fn proposer_86_3(
    article: Option<(i64, &CodeLu)>,
    eqs_article: &[(VatMethod, i64, CodeLu)],
    defaut: Option<(i64, &CodeLu)>,
    eqs: &[(VatMethod, i64, CodeLu)],
    statut: &StatutTva,
    codes_a_activite: &[i64],
) -> Proposition {
    proposer_code(EntreeProposition {
        saisi: None,
        article,
        equivalences_article: eqs_article,
        defaut,
        equivalences: eqs,
        acquisitions: &[],
        statut,
        genre_de_document: None,
        codes_a_activite,
    })
}

#[test]
fn s86_3_vente_offerte_a_la_methode_table_de_verite() {
    use crate::accounting::vat_form::{CHIFFRE_EXONEREES, CHIFFRE_OPTION};
    let imposable = vente_tdfn_et_effective();
    let exportation = vente_a_chiffre(CHIFFRE_EXONEREES);
    let option = CodeLu {
        form_box: Some(CHIFFRE_OPTION),
        ..vente_tdfn_et_effective()
    };
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        assert!(!vente_offerte_a_la_methode(&imposable, false, m), "{m:?}");
        assert!(vente_offerte_a_la_methode(&imposable, true, m), "{m:?}");
        assert!(vente_offerte_a_la_methode(&exportation, false, m), "{m:?}");
        assert!(!vente_offerte_a_la_methode(&option, false, m), "{m:?}");
        assert!(!vente_offerte_a_la_methode(&option, true, m), "{m:?}");
        assert!(vente_offerte_a_la_methode(&achat(), false, m), "{m:?}");
    }
    let m = VatMethod::Effective;
    assert!(vente_offerte_a_la_methode(&imposable, false, m));
    assert!(vente_offerte_a_la_methode(&option, false, m));
    assert!(vente_offerte_a_la_methode(&exportation, false, m));
}

#[test]
fn s86_3_defaut_vente_sans_activite_en_tdfn_et_au_forfait() {
    let v = vente_tdfn_et_effective();
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let st = assujetti(m);
        // Sans équivalent : aucune proposition.
        assert_eq!(
            proposer_86_3(None, &[], Some((1, &v)), &[], &st, &[]),
            Proposition::AUCUNE,
            "{m:?}"
        );
        // Équivalent code d'activité : l'équivalent.
        let eqs = [(m, 2, vente_tdfn_et_effective())];
        assert_eq!(
            proposer_86_3(None, &[], Some((1, &v)), &eqs, &st, &[2]),
            propose(2, SourceProposition::Equivalence),
            "{m:?}"
        );
        // Équivalent lui-même sans activité : aucune.
        assert_eq!(
            proposer_86_3(None, &[], Some((1, &v)), &eqs, &st, &[]),
            Proposition::AUCUNE,
            "{m:?}"
        );
        // Le même défaut portant une activité : proposé.
        assert_eq!(
            proposer_86_3(None, &[], Some((1, &v)), &[], &st, &[1]),
            propose(1, SourceProposition::Compte),
            "{m:?}"
        );
    }
    // En effective et hors assujettissement : inchangé.
    assert_eq!(
        proposer_86_3(None, &[], Some((1, &v)), &[], &effective(), &[]),
        propose(1, SourceProposition::Compte)
    );
    assert_eq!(
        proposer_86_3(
            None,
            &[],
            Some((1, &v)),
            &[],
            &non_assujetti(MotifNonAssujetti::HorsInscription),
            &[]
        ),
        // Règle inchangée : hors assujettissement, un code imposable n'est jamais proposé.
        Proposition::AUCUNE
    );
}

#[test]
fn s86_3_defaut_option_non_propose_en_tdfn_propose_en_effective() {
    use crate::accounting::vat_form::CHIFFRE_OPTION;
    let option = CodeLu {
        form_box: Some(CHIFFRE_OPTION),
        ..vente_tdfn_et_effective()
    };
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let st = assujetti(m);
        assert_eq!(
            proposer_86_3(None, &[], Some((1, &option)), &[], &st, &[]),
            Proposition::AUCUNE,
            "{m:?}"
        );
        // Équivalent valide pour la méthode (code d'activité) : l'équivalent.
        let eqs = [(m, 2, vente_tdfn_et_effective())];
        assert_eq!(
            proposer_86_3(None, &[], Some((1, &option)), &eqs, &st, &[2]),
            propose(2, SourceProposition::Equivalence),
            "{m:?}"
        );
    }
    assert_eq!(
        proposer_86_3(None, &[], Some((1, &option)), &[], &effective(), &[]),
        propose(1, SourceProposition::Compte)
    );
}

#[test]
fn s86_3_defaut_exportation_reste_propose_en_tdfn() {
    use crate::accounting::vat_form::CHIFFRE_EXONEREES;
    let e = vente_a_chiffre(CHIFFRE_EXONEREES);
    assert_eq!(
        proposer_86_3(
            None,
            &[],
            Some((1, &e)),
            &[],
            &assujetti(VatMethod::NetTaxRate),
            &[]
        ),
        propose(1, SourceProposition::Compte)
    );
}

#[test]
fn s86_3_article_vente_sans_activite_cede_a_son_equivalent() {
    use crate::accounting::vat_form::CHIFFRE_OPTION;
    let st = assujetti(VatMethod::NetTaxRate);
    let v = vente_tdfn_et_effective();
    let eqs = [(VatMethod::NetTaxRate, 9, vente_tdfn_et_effective())];
    assert_eq!(
        proposer_86_3(Some((8, &v)), &eqs, None, &[], &st, &[9]),
        propose(9, SourceProposition::Article)
    );
    // Équivalent lui-même sans activité : rang suivant (pas de défaut) → aucune.
    assert_eq!(
        proposer_86_3(Some((8, &v)), &eqs, None, &[], &st, &[]),
        Proposition::AUCUNE
    );
    // Article à option : son équivalent ; sans équivalent, le défaut du compte.
    let option = CodeLu {
        form_box: Some(CHIFFRE_OPTION),
        ..vente_tdfn_et_effective()
    };
    assert_eq!(
        proposer_86_3(Some((8, &option)), &eqs, None, &[], &st, &[9]),
        propose(9, SourceProposition::Article)
    );
    let d = vente_tdfn_et_effective();
    assert_eq!(
        proposer_86_3(Some((8, &option)), &[], Some((1, &d)), &[], &st, &[1]),
        propose(1, SourceProposition::Compte)
    );
}

#[test]
fn s86_3_le_saisi_sans_activite_reste_rendu() {
    let v = vente_tdfn_et_effective();
    let p = proposer_code(EntreeProposition {
        saisi: Some(5),
        article: None,
        equivalences_article: &[],
        defaut: Some((1, &v)),
        equivalences: &[],
        acquisitions: &[],
        statut: &assujetti(VatMethod::NetTaxRate),
        genre_de_document: None,
        codes_a_activite: &[],
    });
    assert_eq!(p, propose(5, SourceProposition::Saisi));
}

// ---------------------------------------------------------------------------
// Story 86-3b (AC-3) — l'activité d'une ligne d'exportation
// ---------------------------------------------------------------------------

/// Une vente au chiffre `chiffre` (sans catégorie), valide pour les trois méthodes.
fn vente_au_chiffre_86_3b(chiffre: u16) -> CodeLu {
    CodeLu {
        form_box: Some(chiffre),
        ..code(VatCodeKind::Sale, None, MethodSet::ALL, true)
    }
}

/// Une ligne codée `code_id` de rôle `role`, crédit 100 sur un produit, qui porte
/// l'activité 7.
fn ligne_rattachee(rang: usize, code_id: i64, role: VatLineRole) -> LigneACoder {
    ligne(
        rang,
        dec!(0),
        dec!(100),
        Some(LineVat {
            code_id,
            role,
            group: 1,
            base_amount: None,
            activity_id: Some(7),
        }),
        None,
        AccountType::Revenue,
    )
}

fn motif_86_3b(r: Result<(), RefusTva>) -> (usize, Option<MotifActivite>) {
    let r = r.expect_err("refus attendu");
    assert_eq!(r.code, CodeRefusTva::LineActivityNotAllowed);
    assert_eq!(r.code.as_str(), "VAT_LINE_ACTIVITY_NOT_ALLOWED");
    (r.ligne, r.motif_activite)
}

#[test]
fn s86_3b_une_exportation_rattachee_est_admise_en_tdfn_et_au_taux_forfaitaire() {
    use crate::accounting::vat_form::CHIFFRE_EXONEREES;
    let c = codes(&[(1, vente_au_chiffre_86_3b(CHIFFRE_EXONEREES))]);
    let lignes = vec![ligne_rattachee(1, 1, VatLineRole::Base)];
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        assert_eq!(
            controler_activites_d_exportation(&lignes, &assujetti(m), &c),
            Ok(()),
            "{m:?}"
        );
    }
    // Sans activité : rien à juger, quelle que soit la méthode.
    let sans = vec![ligne(
        1,
        dec!(0),
        dec!(100),
        tva(1, VatLineRole::Base, 1, None),
        None,
        AccountType::Revenue,
    )];
    assert_eq!(
        controler_activites_d_exportation(&sans, &effective(), &c),
        Ok(())
    );
}

#[test]
fn s86_3b_raison_method_hors_tdfn_et_taux_forfaitaire() {
    use crate::accounting::vat_form::CHIFFRE_EXONEREES;
    let c = codes(&[(1, vente_au_chiffre_86_3b(CHIFFRE_EXONEREES))]);
    let lignes = vec![ligne_rattachee(1, 1, VatLineRole::Base)];
    for statut in [
        effective(),
        non_assujetti(MotifNonAssujetti::HorsInscription),
        non_assujetti(MotifNonAssujetti::AnneeNonReglee),
    ] {
        assert_eq!(
            motif_86_3b(controler_activites_d_exportation(&lignes, &statut, &c)),
            (1, Some(MotifActivite::Methode)),
            "{statut:?}"
        );
    }
    assert_eq!(MotifActivite::Methode.as_str(), "method");
}

#[test]
fn s86_3b_raison_code_chiffre_221_code_d_activite_achat_etranger_inconnu() {
    use crate::accounting::vat_form::CHIFFRE_EXONEREES;
    let tdfn = assujetti(VatMethod::NetTaxRate);
    let code_d_activite = code(VatCodeKind::Sale, Some("normal"), TDFN, true);
    let achat_220 = CodeLu {
        kind: VatCodeKind::Purchase,
        ..vente_au_chiffre_86_3b(CHIFFRE_EXONEREES)
    };
    let etranger_220 = CodeLu {
        jurisdiction: de(),
        ..vente_au_chiffre_86_3b(CHIFFRE_EXONEREES)
    };
    let c = codes(&[
        (1, vente_au_chiffre_86_3b(221)),
        (2, code_d_activite),
        (3, achat_220),
        (4, etranger_220),
    ]);
    for code_id in [1, 2, 3, 4, 99] {
        let lignes = vec![ligne_rattachee(1, code_id, VatLineRole::Base)];
        assert_eq!(
            motif_86_3b(controler_activites_d_exportation(&lignes, &tdfn, &c)),
            (1, Some(MotifActivite::Code)),
            "code {code_id}"
        );
    }
    assert_eq!(MotifActivite::Code.as_str(), "code");
}

#[test]
fn s86_3b_raison_role_sur_une_ligne_de_tva_et_premiere_ligne_rendue() {
    use crate::accounting::vat_form::CHIFFRE_EXONEREES;
    let tdfn = assujetti(VatMethod::NetTaxRate);
    let c = codes(&[(1, vente_au_chiffre_86_3b(CHIFFRE_EXONEREES))]);
    let lignes = vec![
        ligne_rattachee(1, 1, VatLineRole::Base),
        ligne_rattachee(2, 1, VatLineRole::Tax),
        ligne_rattachee(3, 1, VatLineRole::BaseDeferred),
    ];
    // Le rôle se juge d'abord, même en effective ; la première ligne refusée est
    // rendue.
    assert_eq!(
        motif_86_3b(controler_activites_d_exportation(&lignes, &tdfn, &c)),
        (2, Some(MotifActivite::Role))
    );
    assert_eq!(
        motif_86_3b(controler_activites_d_exportation(
            &lignes[2..],
            &effective(),
            &c
        )),
        (3, Some(MotifActivite::Role))
    );
    assert_eq!(MotifActivite::Role.as_str(), "role");
    assert_eq!(
        CodeRefusTva::ActivityNotFound.as_str(),
        "VAT_ACTIVITY_NOT_FOUND"
    );
}

// ---------------------------------------------------------------------------
// Story 86-9 (R-10) — une ligne que la méthode simple de l'année ne compte pas :
// avertie à la saisie, jamais refusée
// ---------------------------------------------------------------------------

/// Une vente au chiffre fixe `chiffre` (ou sans chiffre), catégorie normale,
/// valide pour les trois méthodes, sans activité.
fn vente_86_9(chiffre: Option<u16>) -> CodeLu {
    CodeLu {
        form_box: chiffre,
        ..code(VatCodeKind::Sale, Some("normal"), MethodSet::ALL, true)
    }
}

#[test]
fn s86_9_vente_au_235_sans_activite_avertie_en_tdfn_et_au_forfait() {
    use crate::accounting::vat_form::CHIFFRE_DIMINUTIONS;
    let c = codes(&[(1, vente_86_9(Some(CHIFFRE_DIMINUTIONS)))]);
    let lignes = vec![
        ligne(1, dec!(100), dec!(0), None, None, AccountType::Asset),
        base_activite(2, 1, 4),
    ];
    for methode in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let a =
            avertissements_lignes_non_servies(&lignes, &assujetti(methode), &c, &HashSet::new());
        assert_eq!(
            a,
            vec![AvertissementTva {
                code: CodeAvertissementTva::LineNotServedByMethod,
                ligne: 2,
                groupe: 4,
                attendu: None,
                trouve: None,
                categorie: None,
                activite: None,
                annee: Some(2024),
                methode_du_taux: None,
                variante: Some(crate::accounting::vat_form::VarianteVenteNonServie::Reduction),
                methode_de_l_annee: Some(methode),
            }],
            "{methode:?}"
        );
    }
    assert_eq!(
        CodeAvertissementTva::LineNotServedByMethod.as_str(),
        "VAT_LINE_NOT_SERVED_BY_METHOD"
    );
    assert!(!CodeAvertissementTva::LineNotServedByMethod.est_de_taux_net());
}

#[test]
fn s86_9_l_option_et_la_vente_sans_chiffre_sans_activite_aussi() {
    use crate::accounting::vat_form::CHIFFRE_OPTION;
    let c = codes(&[(1, vente_86_9(Some(CHIFFRE_OPTION))), (2, vente_86_9(None))]);
    let lignes = vec![base_activite(1, 1, 1), base_activite(2, 2, 2)];
    let a = avertissements_lignes_non_servies(
        &lignes,
        &assujetti(VatMethod::NetTaxRate),
        &c,
        &HashSet::new(),
    );
    let rangs: Vec<_> = a.iter().map(|w| (w.code, w.ligne)).collect();
    assert_eq!(
        rangs,
        vec![
            (CodeAvertissementTva::LineNotServedByMethod, 1),
            (CodeAvertissementTva::LineNotServedByMethod, 2),
        ]
    );
}

#[test]
fn s86_9_rien_hors_des_cas_non_servis() {
    use crate::accounting::vat_form::{CHIFFRE_DIMINUTIONS, CHIFFRE_EXONEREES};
    let c = codes(&[
        (1, vente_86_9(Some(CHIFFRE_DIMINUTIONS))),
        (2, vente_86_9(None)),
        (3, vente_au_chiffre_86_3b(CHIFFRE_EXONEREES)),
        (
            4,
            CodeLu {
                form_box: Some(CHIFFRE_DIMINUTIONS),
                ..code_de(VatCodeKind::Sale, Some("normal"))
            },
        ),
    ]);
    let tdfn = assujetti(VatMethod::NetTaxRate);
    // Méthode effective, date non assujettie : rien.
    let lignes = vec![base_activite(1, 1, 1)];
    for statut in [
        effective(),
        non_assujetti(MotifNonAssujetti::HorsInscription),
    ] {
        assert!(
            avertissements_lignes_non_servies(&lignes, &statut, &c, &HashSet::new()).is_empty(),
            "{statut:?}"
        );
    }
    // Une vente sans chiffre portant une activité (code d'activité) : rien.
    let lignes = vec![base_activite(1, 2, 1)];
    assert!(avertissements_lignes_non_servies(&lignes, &tdfn, &c, &HashSet::from([2])).is_empty());
    // Une exportation (220), un code étranger, un code inconnu, une ligne sans
    // TVA : rien.
    let lignes = vec![
        base_activite(1, 3, 1),
        base_activite(2, 4, 2),
        base_activite(3, 99, 3),
        ligne(4, dec!(100), dec!(0), None, None, AccountType::Asset),
    ];
    assert!(avertissements_lignes_non_servies(&lignes, &tdfn, &c, &HashSet::new()).is_empty());
    // Une ligne de TVA d'un code au 235 : refusée par le rang 5, jamais avertie
    // ici.
    let lignes = vec![ligne(
        1,
        dec!(0),
        dec!(8),
        tva(1, VatLineRole::Tax, 1, None),
        None,
        AccountType::Liability,
    )];
    assert!(avertissements_lignes_non_servies(&lignes, &tdfn, &c, &HashSet::new()).is_empty());
}

/// Story 86-9 (R-10) — la table de vérité du prédicat
/// [`crate::accounting::vat_form::vente_non_servie_en_methode_simple`], que la
/// saisie et le formulaire appellent tous deux : vrai pour une vente sans
/// activité sans chiffre, à l'option ou aux diminutions, faux sinon (le calcul du
/// formulaire n'est pas appelé ici ; ses propres tests le couvrent).
#[test]
fn s86_9_le_predicat_couvre_les_chiffres_de_vente_que_le_formulaire_refuse() {
    use crate::accounting::vat_form::{
        CHIFFRE_DIMINUTIONS, CHIFFRE_OPTION, CHIFFRES_NON_IMPOSABLES,
        vente_non_servie_en_methode_simple,
    };
    for b in [None, Some(CHIFFRE_OPTION), Some(CHIFFRE_DIMINUTIONS)] {
        assert!(
            vente_non_servie_en_methode_simple(VatCodeKind::Sale, false, b),
            "{b:?}"
        );
        assert!(
            !vente_non_servie_en_methode_simple(VatCodeKind::Sale, true, b),
            "{b:?}"
        );
    }
    for b in CHIFFRES_NON_IMPOSABLES {
        assert!(!vente_non_servie_en_methode_simple(
            VatCodeKind::Sale,
            false,
            Some(b)
        ));
    }
    for kind in [
        VatCodeKind::Purchase,
        VatCodeKind::Outside,
        VatCodeKind::Acquisition,
        VatCodeKind::Correction,
    ] {
        assert!(!vente_non_servie_en_methode_simple(
            kind,
            false,
            Some(CHIFFRE_DIMINUTIONS)
        ));
    }
}
