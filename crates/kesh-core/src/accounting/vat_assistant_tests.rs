//! Tests de l'assistant de TVA (Story 82-1a, AC-2) : chaque règle, chaque refus,
//! le cas #396 c, et l'équilibre sur une table de cas.
//!
//! Fixtures fictives ; les codes sont construits par genre et catégorie, jamais
//! par un nom du jeu suisse.

use super::*;
use crate::accounting::vat_codes::{MethodSet, VatMethod};
use crate::accounting::vat_lines::VatLineRole;
use crate::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use chrono::NaiveDate;
use rust_decimal_macros::dec;

const PRINCIPAL: i64 = 10;
const CONTREPARTIE: i64 = 20;
const TVA: i64 = 30;
const CODE: i64 = 5;

fn assujetti(method: VatMethod, prix_ttc: bool) -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: Some(1),
            du: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2026,
            method,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: prix_ttc,
            round_payable_to_5ct: false,
        },
    }
}

fn effective(prix_ttc: bool) -> StatutTva {
    assujetti(VatMethod::Effective, prix_ttc)
}

fn non_assujetti(motif: MotifNonAssujetti) -> StatutTva {
    StatutTva::NonAssujetti { motif }
}

fn code(kind: VatCodeKind, cat: Option<&str>, deductible: Decimal) -> CodeLu {
    CodeLu {
        kind,
        jurisdiction: crate::accounting::juridiction::Juridiction::CH,
        rate_category: cat.map(str::to_string),
        methods: MethodSet::ALL,
        active: true,
        deductible_pct: deductible,
        form_box: None,
        reverse_charge: false,
    }
}

fn code_achat() -> CodeLu {
    code(VatCodeKind::Purchase, Some("normal"), dec!(100))
}

fn code_vente() -> CodeLu {
    code(VatCodeKind::Sale, Some("normal"), dec!(100))
}

fn code_vente_exoneree() -> CodeLu {
    code(VatCodeKind::Sale, None, dec!(100))
}

fn code_hors_champ() -> CodeLu {
    code(VatCodeKind::Outside, None, dec!(100))
}

/// Une entrée type : achat de `montant`, code et taux donnés, compte de TVA
/// désigné.
fn entree<'a>(
    genre: GenreAssistant,
    statut: &'a StatutTva,
    code: Option<&'a CodeLu>,
    taux: Option<Decimal>,
    montant: Decimal,
    tva_facturee: Option<Decimal>,
) -> EntreeAssistant<'a> {
    EntreeAssistant {
        genre,
        statut,
        code: code.map(|c| (CODE, c)),
        taux,
        montant,
        tva_facturee,
        compte_principal: PRINCIPAL,
        contrepartie: CONTREPARTIE,
        compte_tva: CompteTva::Designe(TVA),
    }
}

fn base(group: i16) -> Option<LineVat> {
    Some(LineVat {
        code_id: CODE,
        role: VatLineRole::Base,
        group,
        base_amount: None,
        activity_id: None,
    })
}

fn tax(group: i16) -> Option<LineVat> {
    Some(LineVat {
        code_id: CODE,
        role: VatLineRole::Tax,
        group,
        base_amount: None,
        activity_id: None,
    })
}

fn l(
    compte: i64,
    debit: Decimal,
    credit: Decimal,
    vat: Option<LineVat>,
    part: Part,
) -> LigneProposee {
    LigneProposee {
        compte,
        debit,
        credit,
        vat,
        part,
    }
}

fn equilibre(b: &Brouillon) {
    let d: Decimal = b.lignes.iter().map(|x| x.debit).sum();
    let c: Decimal = b.lignes.iter().map(|x| x.credit).sum();
    assert_eq!(d, c, "déséquilibre : {b:?}");
    for x in &b.lignes {
        assert!(
            (x.debit.is_zero()) != (x.credit.is_zero()),
            "ligne à zéro ou des deux côtés : {b:?}"
        );
        assert!(
            x.debit >= Decimal::ZERO && x.credit >= Decimal::ZERO,
            "{b:?}"
        );
        assert_eq!(x.debit, x.debit.round_dp(2), "{b:?}");
        assert_eq!(x.credit, x.credit.round_dp(2), "{b:?}");
    }
}

// ---------------------------------------------------------------------------
// Règle 0 — le genre du code, dans tous les statuts
// ---------------------------------------------------------------------------

#[test]
fn regle_0_code_de_vente_sur_un_achat_refuse_partout() {
    let v = code_vente();
    for statut in [
        non_assujetti(MotifNonAssujetti::HorsInscription),
        non_assujetti(MotifNonAssujetti::AnneeNonReglee),
        assujetti(VatMethod::NetTaxRate, false),
        assujetti(VatMethod::FlatRate, true),
        effective(false),
    ] {
        let r = proposer_lignes(entree(
            GenreAssistant::Achat,
            &statut,
            Some(&v),
            Some(dec!(8.1)),
            dec!(100),
            None,
        ));
        assert_eq!(
            r,
            Err(RefusAssistant::CodeKindMismatch {
                attendu: GenreAssistant::Achat
            }),
            "{statut:?}"
        );
    }
}

#[test]
fn regle_0_code_d_achat_sur_une_vente_refuse_partout() {
    let a = code_achat();
    for statut in [
        non_assujetti(MotifNonAssujetti::HorsInscription),
        assujetti(VatMethod::NetTaxRate, false),
        effective(true),
    ] {
        let r = proposer_lignes(entree(
            GenreAssistant::Vente,
            &statut,
            Some(&a),
            Some(dec!(8.1)),
            dec!(100),
            None,
        ));
        assert_eq!(
            r,
            Err(RefusAssistant::CodeKindMismatch {
                attendu: GenreAssistant::Vente
            }),
            "{statut:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Règle 1 — non assujettie
// ---------------------------------------------------------------------------

#[test]
fn regle_1_deux_lignes_sans_mode() {
    let statut = non_assujetti(MotifNonAssujetti::HorsInscription);
    let hc = code_hors_champ();
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&hc),
        None,
        dec!(108.15),
        None,
    ))
    .unwrap();
    assert_eq!(b.mode, None);
    assert_eq!(b.source_tva, None);
    assert_eq!(
        b.lignes,
        vec![
            l(PRINCIPAL, dec!(108.15), dec!(0), base(1), Part::Base),
            l(
                CONTREPARTIE,
                dec!(0),
                dec!(108.15),
                None,
                Part::Contrepartie
            ),
        ]
    );
    // Sans code : la ligne principale sans `vat` ; une vente, contrepartie
    // d'abord.
    let b = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        None,
        None,
        dec!(50),
        None,
    ))
    .unwrap();
    assert_eq!(
        b.lignes,
        vec![
            l(CONTREPARTIE, dec!(50), dec!(0), None, Part::Contrepartie),
            l(PRINCIPAL, dec!(0), dec!(50), None, Part::Base),
        ]
    );
}

#[test]
fn regle_1_tva_facturee_refusee_sauf_zero() {
    for (motif, attendu) in [
        (
            MotifNonAssujetti::HorsInscription,
            MotifSansTva::HorsInscription,
        ),
        (
            MotifNonAssujetti::AnneeNonReglee,
            MotifSansTva::AnneeNonReglee,
        ),
    ] {
        let statut = non_assujetti(motif);
        let r = proposer_lignes(entree(
            GenreAssistant::Achat,
            &statut,
            None,
            None,
            dec!(108.15),
            Some(dec!(8.15)),
        ));
        assert_eq!(r, Err(RefusAssistant::NoTaxLine { motif: attendu }));
        // C-82-1a-10 : 0.00 vaut absente.
        let b = proposer_lignes(entree(
            GenreAssistant::Achat,
            &statut,
            None,
            None,
            dec!(108.15),
            Some(dec!(0.00)),
        ))
        .unwrap();
        assert_eq!(b.source_tva, None);
        assert_eq!(b.lignes.len(), 2);
    }
}

#[test]
fn regle_1_code_imposable_saisi_pose_tel_quel() {
    // Le code saisi n'est pas retiré : `controler_lignes` le refusera (rang 3).
    let statut = non_assujetti(MotifNonAssujetti::HorsInscription);
    let a = code_achat();
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        None,
        dec!(100),
        None,
    ))
    .unwrap();
    assert_eq!(b.lignes[0].vat, base(1));
}

// ---------------------------------------------------------------------------
// Règle 2 — TDFN et taux forfaitaire
// ---------------------------------------------------------------------------

#[test]
fn regle_2_brut_sans_ligne_de_tva() {
    for (methode, prix_ttc) in [
        (VatMethod::NetTaxRate, false),
        (VatMethod::NetTaxRate, true),
        (VatMethod::FlatRate, false),
    ] {
        let statut = assujetti(methode, prix_ttc);
        let v = code_vente();
        let b = proposer_lignes(entree(
            GenreAssistant::Vente,
            &statut,
            Some(&v),
            Some(dec!(8.1)),
            dec!(108.10),
            None,
        ))
        .unwrap();
        assert_eq!(b.mode, Some(ModeMontant::Brut), "{methode:?}");
        assert_eq!(b.source_tva, None);
        assert_eq!(
            b.lignes,
            vec![
                l(
                    CONTREPARTIE,
                    dec!(108.10),
                    dec!(0),
                    None,
                    Part::Contrepartie
                ),
                l(PRINCIPAL, dec!(0), dec!(108.10), base(1), Part::Base),
            ]
        );
        // Achat sans code : deux lignes sans code.
        let b = proposer_lignes(entree(
            GenreAssistant::Achat,
            &statut,
            None,
            None,
            dec!(20),
            None,
        ))
        .unwrap();
        assert!(b.lignes.iter().all(|x| x.vat.is_none()));
        assert_eq!(b.lignes.len(), 2);
    }
}

#[test]
fn regle_2_tva_facturee_refusee_sauf_zero() {
    let statut = assujetti(VatMethod::NetTaxRate, false);
    let r = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        None,
        None,
        dec!(108.10),
        Some(dec!(8.10)),
    ));
    assert_eq!(
        r,
        Err(RefusAssistant::NoTaxLine {
            motif: MotifSansTva::Methode
        })
    );
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        None,
        None,
        dec!(108.10),
        Some(dec!(0)),
    ))
    .unwrap();
    assert_eq!(b.lignes.len(), 2);
}

#[test]
fn regle_2_compte_de_tva_non_juge() {
    let statut = assujetti(VatMethod::NetTaxRate, false);
    let mut e = entree(GenreAssistant::Achat, &statut, None, None, dec!(10), None);
    e.compte_tva = CompteTva::NonDesigne;
    assert!(proposer_lignes(e).is_ok());
}

// ---------------------------------------------------------------------------
// Règle 3 — méthode effective
// ---------------------------------------------------------------------------

#[test]
fn regle_3_code_requis() {
    let statut = effective(false);
    let r = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        None,
        None,
        dec!(100),
        None,
    ));
    assert_eq!(r, Err(RefusAssistant::CodeRequired));
}

#[test]
fn regle_3_genre_strict() {
    // Un code hors champ ne passe pas par l'assistant en méthode effective.
    let statut = effective(false);
    let hc = code_hors_champ();
    for genre in [GenreAssistant::Achat, GenreAssistant::Vente] {
        let r = proposer_lignes(entree(genre, &statut, Some(&hc), None, dec!(100), None));
        assert_eq!(r, Err(RefusAssistant::CodeKindMismatch { attendu: genre }));
    }
}

#[test]
fn regle_3_code_sans_categorie() {
    let statut = effective(true);
    let x = code_vente_exoneree();
    let b = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        Some(&x),
        None,
        dec!(250),
        None,
    ))
    .unwrap();
    assert_eq!(b.mode, Some(ModeMontant::Brut));
    assert_eq!(b.source_tva, None);
    assert_eq!(
        b.lignes,
        vec![
            l(CONTREPARTIE, dec!(250), dec!(0), None, Part::Contrepartie),
            l(PRINCIPAL, dec!(0), dec!(250), base(1), Part::Base),
        ]
    );
    let r = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        Some(&x),
        None,
        dec!(250),
        Some(dec!(1)),
    ));
    assert_eq!(
        r,
        Err(RefusAssistant::NoTaxLine {
            motif: MotifSansTva::SansCategorie
        })
    );
    // TVA facturée 0.00 : sans refus ; compte de TVA non jugé.
    let mut e = entree(
        GenreAssistant::Vente,
        &statut,
        Some(&x),
        None,
        dec!(250),
        Some(dec!(0.00)),
    );
    e.compte_tva = CompteTva::MauvaisRole;
    assert_eq!(proposer_lignes(e).unwrap().source_tva, None);
}

#[test]
fn regle_3_achat_ht_tva_calculee() {
    let statut = effective(false);
    let a = code_achat();
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(8.1)),
        dec!(100),
        None,
    ))
    .unwrap();
    assert_eq!(b.mode, Some(ModeMontant::Net));
    assert_eq!(b.source_tva, Some(SourceTva::Calculee));
    assert_eq!(
        b.lignes,
        vec![
            l(PRINCIPAL, dec!(100), dec!(0), base(1), Part::Base),
            l(TVA, dec!(8.10), dec!(0), tax(1), Part::Tva),
            l(
                CONTREPARTIE,
                dec!(0),
                dec!(108.10),
                None,
                Part::Contrepartie
            ),
        ]
    );
}

#[test]
fn regle_3_achat_ttc_tva_facturee_396c() {
    // #396 c : TTC 108.15, TVA facturée 8.15 au taux 8,1 : la ligne de TVA vaut
    // 8.15, non 8.10.
    let statut = effective(true);
    let a = code_achat();
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(8.1)),
        dec!(108.15),
        Some(dec!(8.15)),
    ))
    .unwrap();
    assert_eq!(b.mode, Some(ModeMontant::Brut));
    assert_eq!(b.source_tva, Some(SourceTva::Facturee));
    assert_eq!(
        b.lignes,
        vec![
            l(PRINCIPAL, dec!(100.00), dec!(0), base(1), Part::Base),
            l(TVA, dec!(8.15), dec!(0), tax(1), Part::Tva),
            l(
                CONTREPARTIE,
                dec!(0),
                dec!(108.15),
                None,
                Part::Contrepartie
            ),
        ]
    );
}

#[test]
fn regle_3_achat_ttc_tva_calculee() {
    let statut = effective(true);
    let a = code_achat();
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(8.1)),
        dec!(100),
        None,
    ))
    .unwrap();
    assert_eq!(b.lignes[0].debit, dec!(92.51));
    assert_eq!(b.lignes[1].debit, dec!(7.49));
    assert_eq!(b.lignes[2].credit, dec!(100));
}

#[test]
fn regle_3_achat_deductible_a_moitie() {
    let statut = effective(false);
    let a = code(VatCodeKind::Purchase, Some("normal"), dec!(50));
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(8.1)),
        dec!(100),
        None,
    ))
    .unwrap();
    assert_eq!(
        b.lignes,
        vec![
            l(PRINCIPAL, dec!(100), dec!(0), base(1), Part::Base),
            l(TVA, dec!(4.05), dec!(0), tax(1), Part::Tva),
            l(PRINCIPAL, dec!(4.05), dec!(0), None, Part::NonDeductible),
            l(
                CONTREPARTIE,
                dec!(0),
                dec!(108.10),
                None,
                Part::Contrepartie
            ),
        ]
    );
}

#[test]
fn regle_3_achat_non_deductible_sans_compte_de_tva() {
    // 0 % déductible : aucune ligne de TVA, donc le compte de TVA n'est pas jugé.
    let statut = effective(false);
    let a = code(VatCodeKind::Purchase, Some("normal"), dec!(0));
    let mut e = entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(8.1)),
        dec!(100),
        None,
    );
    e.compte_tva = CompteTva::NonDesigne;
    let b = proposer_lignes(e).unwrap();
    assert_eq!(
        b.lignes,
        vec![
            l(PRINCIPAL, dec!(100), dec!(0), base(1), Part::Base),
            l(PRINCIPAL, dec!(8.10), dec!(0), None, Part::NonDeductible),
            l(
                CONTREPARTIE,
                dec!(0),
                dec!(108.10),
                None,
                Part::Contrepartie
            ),
        ]
    );
}

#[test]
fn regle_3_vente_ht_et_ttc() {
    let v = code_vente();
    let statut = effective(false);
    let b = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        Some(&v),
        Some(dec!(8.1)),
        dec!(100),
        None,
    ))
    .unwrap();
    assert_eq!(
        b.lignes,
        vec![
            l(
                CONTREPARTIE,
                dec!(108.10),
                dec!(0),
                None,
                Part::Contrepartie
            ),
            l(PRINCIPAL, dec!(0), dec!(100), base(1), Part::Base),
            l(TVA, dec!(0), dec!(8.10), tax(1), Part::Tva),
        ]
    );
    let statut = effective(true);
    let b = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        Some(&v),
        Some(dec!(8.1)),
        dec!(108.10),
        None,
    ))
    .unwrap();
    assert_eq!(b.mode, Some(ModeMontant::Brut));
    assert_eq!(b.lignes[1].credit, dec!(100.00));
    assert_eq!(b.lignes[2].credit, dec!(8.10));
}

#[test]
fn regle_3_vente_deductibilite_ignoree() {
    let v = code(VatCodeKind::Sale, Some("normal"), dec!(50));
    let statut = effective(false);
    let b = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        Some(&v),
        Some(dec!(8.1)),
        dec!(100),
        None,
    ))
    .unwrap();
    assert_eq!(b.lignes[2].credit, dec!(8.10));
}

#[test]
fn regle_3_taux_manquant() {
    let statut = effective(false);
    let a = code_achat();
    let r = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        None,
        dec!(100),
        None,
    ));
    assert_eq!(
        r,
        Err(RefusAssistant::RateMissing {
            categorie: "normal".into()
        })
    );
    // TVA facturée : le taux n'est pas requis.
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        None,
        dec!(100),
        Some(dec!(8)),
    ))
    .unwrap();
    assert_eq!(b.source_tva, Some(SourceTva::Facturee));
    assert_eq!(b.lignes[1].debit, dec!(8));
}

#[test]
fn regle_3_tva_pas_sous_le_ttc() {
    let statut = effective(true);
    let a = code_achat();
    for facturee in [dec!(10), dec!(12)] {
        let r = proposer_lignes(entree(
            GenreAssistant::Achat,
            &statut,
            Some(&a),
            Some(dec!(8.1)),
            dec!(10),
            Some(facturee),
        ));
        assert_eq!(r, Err(RefusAssistant::VatNotBelowGross), "{facturee}");
    }
}

#[test]
fn regle_3_compte_de_tva_manquant() {
    let statut = effective(false);
    let a = code_achat();
    for (compte, motif) in [
        (CompteTva::NonDesigne, MotifCompteTva::NonConfigure),
        (CompteTva::MauvaisRole, MotifCompteTva::MauvaisRole),
    ] {
        for genre in [GenreAssistant::Achat, GenreAssistant::Vente] {
            let v = code_vente();
            let c = if genre == GenreAssistant::Achat {
                &a
            } else {
                &v
            };
            let mut e = entree(genre, &statut, Some(c), Some(dec!(8.1)), dec!(100), None);
            e.compte_tva = compte;
            assert_eq!(
                proposer_lignes(e),
                Err(RefusAssistant::TaxAccountMissing { motif }),
                "{genre:?} {compte:?}"
            );
        }
    }
}

#[test]
fn regle_3_tva_nulle_sans_ligne_de_tva() {
    let a = code_achat();
    let statut = effective(false);
    // Taux 0 : aucune ligne de TVA, compte de TVA non jugé.
    let mut e = entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(0)),
        dec!(100),
        None,
    );
    e.compte_tva = CompteTva::NonDesigne;
    let b = proposer_lignes(e).unwrap();
    assert_eq!(b.source_tva, Some(SourceTva::Calculee));
    assert_eq!(
        b.lignes,
        vec![
            l(PRINCIPAL, dec!(100), dec!(0), base(1), Part::Base),
            l(CONTREPARTIE, dec!(0), dec!(100), None, Part::Contrepartie),
        ]
    );
    // TVA facturée 0.00 sur un code à taux non nul : une TVA facturée de zéro.
    let b = proposer_lignes(entree(
        GenreAssistant::Vente,
        &statut,
        Some(&code_vente()),
        Some(dec!(8.1)),
        dec!(100),
        Some(dec!(0.00)),
    ))
    .unwrap();
    assert_eq!(b.source_tva, Some(SourceTva::Facturee));
    assert_eq!(b.lignes.len(), 2);
    assert_eq!(b.lignes[1].vat, base(1));
}

#[test]
fn les_montants_sont_arrondis_au_centime_avant_le_calcul() {
    let statut = effective(false);
    let a = code_achat();
    let b = proposer_lignes(entree(
        GenreAssistant::Achat,
        &statut,
        Some(&a),
        Some(dec!(8.1)),
        dec!(100.005),
        Some(dec!(8.1049)),
    ))
    .unwrap();
    assert_eq!(b.lignes[0].debit, dec!(100.01));
    assert_eq!(b.lignes[1].debit, dec!(8.10));
    assert_eq!(b.lignes[2].credit, dec!(108.11));
}

// ---------------------------------------------------------------------------
// Équilibre par construction — table de cas
// ---------------------------------------------------------------------------

#[test]
fn toute_proposition_est_equilibree_et_sans_ligne_nulle() {
    let montants = [
        dec!(0.01),
        dec!(1.00),
        dec!(99.99),
        dec!(108.15),
        dec!(12345.67),
    ];
    let pcts = [dec!(100), dec!(50), dec!(33.33), dec!(0)];
    let taux = [dec!(8.1), dec!(2.6), dec!(7.7), dec!(0)];
    let mut vus = 0;
    for genre in [GenreAssistant::Achat, GenreAssistant::Vente] {
        for prix_ttc in [false, true] {
            let statut = effective(prix_ttc);
            for pct in pcts {
                let c = code(genre.genre_de_code(), Some("normal"), pct);
                for t in taux {
                    for m in montants {
                        let facturees = [None, Some(Decimal::ZERO), Some(line_tva(m, t))];
                        for f in facturees {
                            let r =
                                proposer_lignes(entree(genre, &statut, Some(&c), Some(t), m, f));
                            match r {
                                Ok(b) => {
                                    equilibre(&b);
                                    vus += 1;
                                }
                                Err(RefusAssistant::VatNotBelowGross) => {}
                                Err(e) => {
                                    panic!("{genre:?} {prix_ttc} {pct} {t} {m} {f:?} : {e:?}")
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(vus > 300, "{vus}");
}

fn line_tva(m: Decimal, t: Decimal) -> Decimal {
    crate::accounting::vat::line_vat_amount(m, t)
}
