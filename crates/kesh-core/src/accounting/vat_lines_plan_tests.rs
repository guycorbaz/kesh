//! Tests des fonctions pures de la Story 82-5a (AC-1) : la TVA d'un montant TVA
//! comprise (`vat_from_gross`, la base absorbe l'arrondi) et le plan de codage
//! d'une ligne de contrepartie ([`planifier_codage`]).
//!
//! Fixtures fictives ; aucun code du jeu suisse n'y est nommé.

use super::*;
use crate::accounting::vat::vat_from_gross;
use crate::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use chrono::NaiveDate;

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

fn effective() -> StatutTva {
    assujetti(VatMethod::Effective)
}

fn code(kind: VatCodeKind, cat: Option<&str>, pct: Decimal) -> CodeLu {
    CodeLu {
        kind,
        jurisdiction: Juridiction::CH,
        rate_category: cat.map(str::to_string),
        methods: MethodSet {
            effective: true,
            net_tax_rate: true,
            flat_rate: true,
        },
        active: true,
        deductible_pct: pct,
        form_box: None,
        reverse_charge: false,
    }
}

fn vente() -> CodeLu {
    code(VatCodeKind::Sale, Some("normal"), dec!(100))
}

fn achat(pct: Decimal) -> CodeLu {
    code(VatCodeKind::Purchase, Some("normal"), pct)
}

fn plan(
    montant: Decimal,
    c: Option<&CodeLu>,
    statut: &StatutTva,
    taux: Option<Decimal>,
) -> Result<PlanCodage, RefusPlan> {
    planifier_codage(EntreePlan {
        montant,
        code: c.map(|c| (7, c)),
        statut,
        taux,
    })
}

/// `(base, tva)` d'un montant TVA comprise : la base absorbe l'arrondi.
fn base_et_tva(montant: Decimal, taux: Decimal) -> (Decimal, Decimal) {
    let tva = vat_from_gross(montant, taux);
    (montant - tva, tva)
}

// ---------------------------------------------------------------------------
// AC-1 — vecteurs de `vat_from_gross`, la base absorbe l'arrondi
// ---------------------------------------------------------------------------

#[test]
fn vecteurs_base_et_tva() {
    assert_eq!(
        base_et_tva(dec!(108.10), dec!(8.1)),
        (dec!(100.00), dec!(8.10))
    );
    assert_eq!(
        base_et_tva(dec!(10.00), dec!(8.1)),
        (dec!(9.25), dec!(0.75))
    );
    assert_eq!(base_et_tva(dec!(1.00), dec!(2.6)), (dec!(0.97), dec!(0.03)));
    assert_eq!(base_et_tva(dec!(0.01), dec!(8.1)), (dec!(0.01), dec!(0.00)));
    assert_eq!(
        base_et_tva(dec!(1000.00), dec!(7.7)),
        (dec!(928.51), dec!(71.49))
    );
    assert_eq!(base_et_tva(dec!(55.55), dec!(0)), (dec!(55.55), dec!(0)));
}

/// Propriété (AC-1) : sur 1 à 100 000 centimes, aux six taux, la somme est
/// exacte, l'écart au contrôle de 81-4b (`line_vat_amount(base)`) est d'au plus
/// un centime, et, à 50 % et 33,33 % déductibles, l'écart des parts déductibles
/// aussi.
#[test]
fn propriete_somme_exacte_et_ecart_au_plus_un_centime() {
    let centime = dec!(0.01);
    for taux in [
        dec!(8.1),
        dec!(2.6),
        dec!(3.8),
        dec!(7.7),
        dec!(2.5),
        dec!(3.7),
    ] {
        for c in 1..=100_000i64 {
            let m = Decimal::new(c, 2);
            let (base, tva) = base_et_tva(m, taux);
            assert_eq!(base + tva, m, "somme exacte à {m} / {taux}");
            let controle = line_vat_amount(base, taux);
            assert!(
                (controle - tva).abs() <= centime,
                "écart > 0,01 à {m} / {taux} : {controle} contre {tva}"
            );
            for pct in [dec!(50), dec!(33.33)] {
                let ecrite = scinder_tva(tva, pct).0;
                let attendue = scinder_tva(controle, pct).0;
                assert!(
                    (ecrite - attendue).abs() <= centime,
                    "parts déductibles à {m} / {taux} / {pct} : {ecrite} contre {attendue}"
                );
            }
        }
    }
}

/// Sonde de l'exception (C-82-5-28) : un groupe sans ligne de TVA dont
/// l'attendu de 81-4b n'est pas nul — 0,20 à 8,1 déductible à 33,33 %
/// (`BaseEtNonDeductible`).
#[test]
fn exception_base_et_non_deductible_attendu_non_nul() {
    let a = achat(dec!(33.33));
    let p = plan(dec!(0.20), Some(&a), &effective(), Some(dec!(8.1))).unwrap();
    assert_eq!(
        p,
        PlanCodage::BaseEtNonDeductible {
            code_id: 7,
            base: dec!(0.19),
            non_deductible: dec!(0.01),
        }
    );
    // L'attendu de 81-4b n'est pas nul : avertissement non bloquant (limite écrite).
    assert_ne!(
        tva_attendue(dec!(0.19), dec!(8.1), Some(dec!(33.33))),
        dec!(0)
    );
}

/// Sonde de l'exception (C-82-5-28) : `BaseSeule` né d'une `tva` nulle —
/// 0,20 à 2,5, attendu de 81-4b d'un centime.
#[test]
fn exception_base_seule_d_une_tva_nulle_attendu_d_un_centime() {
    let v = vente();
    let p = plan(dec!(0.20), Some(&v), &effective(), Some(dec!(2.5))).unwrap();
    assert_eq!(
        p,
        PlanCodage::BaseSeule {
            code_id: 7,
            montant: dec!(0.20),
        }
    );
    assert_eq!(line_vat_amount(dec!(0.20), dec!(2.5)), dec!(0.01));
}

// ---------------------------------------------------------------------------
// AC-1 — `planifier_codage`, chaque branche
// ---------------------------------------------------------------------------

#[test]
fn aucun_code_sans_code() {
    assert_eq!(
        plan(dec!(108.10), None, &effective(), None),
        Ok(PlanCodage::SansCode)
    );
}

#[test]
fn acquisition_et_correction_non_automatisees() {
    for kind in [VatCodeKind::Acquisition, VatCodeKind::Correction] {
        let c = code(kind, Some("normal"), dec!(100));
        assert_eq!(
            plan(dec!(10), Some(&c), &effective(), Some(dec!(8.1))),
            Err(RefusPlan::GenreNonAutomatise)
        );
    }
}

#[test]
fn hors_champ_base_seule() {
    let c = code(VatCodeKind::Outside, None, dec!(100));
    assert_eq!(
        plan(dec!(54.05), Some(&c), &effective(), None),
        Ok(PlanCodage::BaseSeule {
            code_id: 7,
            montant: dec!(54.05)
        })
    );
}

#[test]
fn vente_sans_categorie_base_seule() {
    let c = code(VatCodeKind::Sale, None, dec!(100));
    assert_eq!(
        plan(dec!(108.10), Some(&c), &effective(), None),
        Ok(PlanCodage::BaseSeule {
            code_id: 7,
            montant: dec!(108.10)
        })
    );
}

#[test]
fn non_assujettie_deux_motifs_base_seule() {
    for motif in [
        MotifNonAssujetti::HorsInscription,
        MotifNonAssujetti::AnneeNonReglee,
    ] {
        let s = StatutTva::NonAssujetti { motif };
        assert_eq!(
            plan(dec!(108.10), Some(&vente()), &s, Some(dec!(8.1))),
            Ok(PlanCodage::BaseSeule {
                code_id: 7,
                montant: dec!(108.10)
            })
        );
    }
}

#[test]
fn tdfn_et_taux_forfaitaire_base_seule() {
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let s = assujetti(m);
        assert_eq!(
            plan(dec!(108.10), Some(&vente()), &s, Some(dec!(8.1))),
            Ok(PlanCodage::BaseSeule {
                code_id: 7,
                montant: dec!(108.10)
            })
        );
    }
}

#[test]
fn taux_absent_refuse() {
    assert_eq!(
        plan(dec!(108.10), Some(&vente()), &effective(), None),
        Err(RefusPlan::TauxAbsent {
            categorie: "normal".into()
        })
    );
}

#[test]
fn vente_effective_tva_due() {
    assert_eq!(
        plan(dec!(108.10), Some(&vente()), &effective(), Some(dec!(8.1))),
        Ok(PlanCodage::BaseEtTva {
            code_id: 7,
            base: dec!(100.00),
            tva: dec!(8.10),
            non_deductible: dec!(0),
            compte_tva: RoleCompteTva::Due,
        })
    );
}

#[test]
fn achat_effectif_deductible_100_50_0() {
    let s = effective();
    assert_eq!(
        plan(dec!(54.05), Some(&achat(dec!(100))), &s, Some(dec!(8.1))),
        Ok(PlanCodage::BaseEtTva {
            code_id: 7,
            base: dec!(50.00),
            tva: dec!(4.05),
            non_deductible: dec!(0),
            compte_tva: RoleCompteTva::Prealable,
        })
    );
    assert_eq!(
        plan(dec!(54.05), Some(&achat(dec!(50))), &s, Some(dec!(8.1))),
        Ok(PlanCodage::BaseEtTva {
            code_id: 7,
            base: dec!(50.00),
            tva: dec!(2.03),
            non_deductible: dec!(2.02),
            compte_tva: RoleCompteTva::Prealable,
        })
    );
    assert_eq!(
        plan(dec!(54.05), Some(&achat(dec!(0))), &s, Some(dec!(8.1))),
        Ok(PlanCodage::BaseEtNonDeductible {
            code_id: 7,
            base: dec!(50.00),
            non_deductible: dec!(4.05),
        })
    );
}

#[test]
fn tva_nulle_base_seule_et_montant_d_un_centime() {
    assert_eq!(
        plan(
            dec!(0.01),
            Some(&achat(dec!(33.33))),
            &effective(),
            Some(dec!(8.1))
        ),
        Ok(PlanCodage::BaseSeule {
            code_id: 7,
            montant: dec!(0.01)
        })
    );
    assert_eq!(
        plan(dec!(0.06), Some(&vente()), &effective(), Some(dec!(8.1))),
        Ok(PlanCodage::BaseSeule {
            code_id: 7,
            montant: dec!(0.06)
        })
    );
}

#[test]
fn role_du_compte_de_tva() {
    assert_eq!(RoleCompteTva::Due.role_du_compte(), AccountRole::VatPayable);
    assert_eq!(
        RoleCompteTva::Prealable.role_du_compte(),
        AccountRole::VatRecoverable
    );
}
