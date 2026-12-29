//! Tests de `vat_received` (Story 87-1a, T-c1 à T-c4).

use super::*;
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_lines::service_documents_codes;
use crate::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, VatPeriodicity,
};
use chrono::NaiveDate;
use rust_decimal_macros::dec;

fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: Some(1),
            du: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2027,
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

/// T-c1 — vrai seulement en méthode effective et en reçu ; la TDFN et le
/// forfait en reçu sont faux (M18). L'invariant `est_recu ⇒ Servi`, vrai par
/// construction, n'est gardé que pour sa valeur de documentation.
#[test]
fn est_recu_seulement_en_methode_effective_et_en_recu() {
    assert!(est_recu(&assujetti(
        VatMethod::Effective,
        VatConsideration::Received
    )));
    assert!(!est_recu(&assujetti(
        VatMethod::Effective,
        VatConsideration::Agreed
    )));
    assert!(!est_recu(&assujetti(
        VatMethod::NetTaxRate,
        VatConsideration::Received
    )));
    assert!(!est_recu(&assujetti(
        VatMethod::FlatRate,
        VatConsideration::Received
    )));
    for motif in [
        MotifNonAssujetti::HorsInscription,
        MotifNonAssujetti::AnneeNonReglee,
    ] {
        assert!(!est_recu(&StatutTva::NonAssujetti { motif }));
    }
    for m in [
        VatMethod::Effective,
        VatMethod::NetTaxRate,
        VatMethod::FlatRate,
    ] {
        for c in [VatConsideration::Agreed, VatConsideration::Received] {
            let s = assujetti(m, c);
            if est_recu(&s) {
                assert_eq!(service_documents_codes(&s), ServiceDocumentsCodes::Servi);
            }
        }
    }
}

/// T-c2 — les correspondances de rôles et leurs inverses.
#[test]
fn les_correspondances_de_roles() {
    use VatLineRole::*;
    assert_eq!(role_differe(Base), BaseDeferred);
    assert_eq!(role_differe(Tax), TaxDeferred);
    assert_eq!(role_differe(BaseDeferred), BaseDeferred);
    assert_eq!(role_differe(TaxDeferred), TaxDeferred);
    assert_eq!(role_ordinaire(BaseDeferred), Base);
    assert_eq!(role_ordinaire(TaxDeferred), Tax);
    assert_eq!(role_ordinaire(Base), Base);
    assert_eq!(role_ordinaire(Tax), Tax);
    for r in [Base, Tax] {
        assert_eq!(role_ordinaire(role_differe(r)), r);
    }
    for r in [BaseDeferred, TaxDeferred] {
        assert_eq!(role_differe(role_ordinaire(r)), r);
    }
    for r in AccountRole::ALL {
        let attendu = match r {
            AccountRole::VatPayable => Some(AccountRole::VatPayableDeferred),
            AccountRole::VatRecoverable => Some(AccountRole::VatRecoverableDeferred),
            _ => None,
        };
        assert_eq!(role_de_compte_differe(r), attendu, "{r:?}");
        let inverse = match r {
            AccountRole::VatPayableDeferred => Some(AccountRole::VatPayable),
            AccountRole::VatRecoverableDeferred => Some(AccountRole::VatRecoverable),
            _ => None,
        };
        assert_eq!(role_de_compte_ordinaire(r), inverse, "{r:?}");
    }
}

/// T-c3 — un seul candidat, aucun, plusieurs (triés, dédoublonnés).
#[test]
fn le_choix_du_compte_differe() {
    let role = AccountRole::VatPayableDeferred;
    assert_eq!(
        choisir_compte_differe(role, &[]),
        Err(RefusCompteDiffere::Manquant { role })
    );
    assert_eq!(choisir_compte_differe(role, &[7]), Ok(7));
    assert_eq!(choisir_compte_differe(role, &[7, 7]), Ok(7));
    assert_eq!(
        choisir_compte_differe(role, &[9, 4, 9]),
        Err(RefusCompteDiffere::Ambigu {
            role,
            comptes: vec![4, 9]
        })
    );
}

fn lv(role: VatLineRole, base: Option<rust_decimal::Decimal>) -> Option<LineVat> {
    Some(LineVat {
        code_id: 3,
        role,
        group: 2,
        base_amount: base,
        activity_id: None,
    })
}

/// T-c4 — la transformation ligne par ligne.
#[test]
fn la_transformation_des_lignes() {
    let ch = Some(Juridiction::CH);
    let de: Option<Juridiction> = Some("DE".parse().unwrap());
    let lignes = [
        // Sans TVA.
        LigneADifferer {
            vat: None,
            juridiction_du_code: None,
            role_du_compte: Some(AccountRole::Receivable),
        },
        // Code étranger.
        LigneADifferer {
            vat: lv(VatLineRole::Tax, None),
            juridiction_du_code: de,
            role_du_compte: Some(AccountRole::ForeignVatPayable),
        },
        // Base CH.
        LigneADifferer {
            vat: lv(VatLineRole::Base, None),
            juridiction_du_code: ch,
            role_du_compte: None,
        },
        // TVA due CH.
        LigneADifferer {
            vat: lv(VatLineRole::Tax, None),
            juridiction_du_code: ch,
            role_du_compte: Some(AccountRole::VatPayable),
        },
        // Impôt préalable CH.
        LigneADifferer {
            vat: lv(VatLineRole::Tax, None),
            juridiction_du_code: ch,
            role_du_compte: Some(AccountRole::VatRecoverable),
        },
        // TVA d'importation (ligne de TVA à base déclarée) : jamais différée
        // (décision C-0-23).
        LigneADifferer {
            vat: lv(VatLineRole::Tax, Some(dec!(500))),
            juridiction_du_code: ch,
            role_du_compte: Some(AccountRole::VatRecoverable),
        },
    ];
    assert_eq!(
        differer(&lignes),
        vec![
            Differe {
                role: None,
                compte_differe: None
            },
            Differe {
                role: Some(VatLineRole::Tax),
                compte_differe: None
            },
            Differe {
                role: Some(VatLineRole::BaseDeferred),
                compte_differe: None
            },
            Differe {
                role: Some(VatLineRole::TaxDeferred),
                compte_differe: Some(AccountRole::VatPayableDeferred)
            },
            Differe {
                role: Some(VatLineRole::TaxDeferred),
                compte_differe: Some(AccountRole::VatRecoverableDeferred)
            },
            Differe {
                role: Some(VatLineRole::Tax),
                compte_differe: None
            },
        ]
    );
}
