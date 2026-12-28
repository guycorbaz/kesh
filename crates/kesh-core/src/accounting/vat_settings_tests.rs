//! Tests des réglages TVA par année (Story tva1-3, AC-4 à AC-7, AC-9).

use super::*;
use CodeAvertissement as C;
use VatConsideration::{Agreed, Received};
use VatMethod::{Effective as E, FlatRate as F, NetTaxRate as T};
use VatPeriodicity::{HalfYearly as S, Monthly as M, Quarterly as Q, Yearly as Y};

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn ins(id: i64, du: NaiveDate, au: Option<NaiveDate>) -> Inscription {
    Inscription {
        id: Some(id),
        du,
        au,
    }
}

/// Une inscription en cours depuis 2000 : toutes les années de test sont
/// entièrement couvertes.
fn toujours() -> Vec<Inscription> {
    vec![ins(1, d(2000, 1, 1), None)]
}

fn an(year: i32, method: VatMethod, periodicity: VatPeriodicity) -> ReglageAnnee {
    ReglageAnnee {
        year,
        method,
        periodicity,
        consideration: Agreed,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

/// Jour d'enregistrement antérieur à toutes les années de test (2030 et
/// suivantes) : ni `MID_YEAR_CHANGE` ni `ANNOUNCEMENT_DEADLINE_PASSED`.
const AVANT: fn() -> NaiveDate = || d(2029, 6, 1);

fn ctx<'a>(annees: &'a [ReglageAnnee], inscriptions: &'a [Inscription]) -> ContexteAnnee<'a> {
    ContexteAnnee {
        annees,
        inscriptions,
        est_association: false,
        aujourd_hui: AVANT(),
        annee_deposee: false,
    }
}

fn cles(v: &[Avertissement]) -> Vec<(CodeAvertissement, Nature, Option<i32>)> {
    v.iter().map(|a| (a.code, a.nature, a.year)).collect()
}

fn a_le(v: &[Avertissement], code: CodeAvertissement) -> Option<&Avertissement> {
    v.iter().find(|a| a.code == code)
}

fn creer(annees: &[ReglageAnnee], ins: &[Inscription], r: &ReglageAnnee) -> Vec<Avertissement> {
    controler_annee(OperationAnnee::Creation { proposee: r }, ctx(annees, ins)).unwrap()
}

// ---------------------------------------------------------------------------
// AC-4 — énumérations et constantes
// ---------------------------------------------------------------------------

#[test]
fn enumerations_aller_retour() {
    for p in VatPeriodicity::ALL {
        assert_eq!(p.as_str().parse::<VatPeriodicity>().unwrap(), p);
    }
    for c in VatConsideration::ALL {
        assert_eq!(c.as_str().parse::<VatConsideration>().unwrap(), c);
    }
    assert!("Yearly".parse::<VatPeriodicity>().is_err());
    assert!("Agreed".parse::<VatConsideration>().is_err());
    let jetons: Vec<&str> = VatPeriodicity::ALL.iter().map(|p| p.as_str()).collect();
    assert_eq!(jetons, ["monthly", "quarterly", "half_yearly", "yearly"]);
    let jetons: Vec<&str> = VatConsideration::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(jetons, ["agreed", "received"]);
}

#[test]
fn constante_periodicites_effective() {
    assert_eq!(PERIODICITES_EFFECTIVE, &[M, Q, Y]);
}

#[test]
fn constante_periodicites_tdfn() {
    assert_eq!(PERIODICITES_TDFN, &[S, Y]);
}

#[test]
fn constante_periodicites_taux_forfaitaire() {
    assert_eq!(PERIODICITES_TAUX_FORFAITAIRE, &[M, Q, S, Y]);
}

#[test]
fn constante_periodes_min_effective_avant_tdfn() {
    assert_eq!(PERIODES_MIN_EFFECTIVE_AVANT_TDFN, 3);
}

#[test]
fn constante_periodes_min_tdfn_avant_effective() {
    assert_eq!(PERIODES_MIN_TDFN_AVANT_EFFECTIVE, 1);
}

#[test]
fn constante_periodes_min_taux_forfaitaire() {
    assert_eq!(PERIODES_MIN_TAUX_FORFAITAIRE, 1);
}

#[test]
fn constante_periodes_min_mode() {
    assert_eq!(PERIODES_MIN_MODE, 1);
}

#[test]
fn constante_periodes_min_annuel() {
    assert_eq!(PERIODES_MIN_ANNUEL, 1);
}

#[test]
fn constante_periodes_avant_retour_annuel() {
    assert_eq!(PERIODES_AVANT_RETOUR_ANNUEL, 3);
}

#[test]
fn constante_delai_annonce_jours() {
    assert_eq!(DELAI_ANNONCE_JOURS, 60);
}

#[test]
fn constante_seuil_tdfn_chiffre_affaires() {
    assert_eq!(SEUIL_TDFN_CHIFFRE_AFFAIRES, Decimal::from(5_024_000));
}

#[test]
fn constante_seuil_tdfn_impot() {
    assert_eq!(SEUIL_TDFN_IMPOT, Decimal::from(108_000));
}

#[test]
fn constante_seuil_decompte_annuel() {
    assert_eq!(SEUIL_DECOMPTE_ANNUEL, Decimal::from(5_005_000));
}

#[test]
fn constante_seuil_liberation() {
    assert_eq!(SEUIL_LIBERATION, Decimal::from(100_000));
}

#[test]
fn les_constantes_a_confirmer_sont_listees_par_leur_nom() {
    assert_eq!(
        CONSTANTES_A_CONFIRMER,
        &[
            "PERIODICITES_TAUX_FORFAITAIRE",
            "SEUIL_DECOMPTE_ANNUEL",
            "SEUIL_LIBERATION",
        ]
    );
    // Chaque nom désigne une constante déclarée dans ce module, documentée
    // « à confirmer ».
    let source = include_str!("vat_settings.rs");
    for nom in CONSTANTES_A_CONFIRMER {
        let pos = source
            .find(&format!("pub const {nom}"))
            .unwrap_or_else(|| panic!("{nom} non déclarée"));
        let doc_debut = source[..pos].rfind("\n\n").unwrap_or(0);
        assert!(
            source[doc_debut..pos]
                .to_lowercase()
                .contains("à confirmer"),
            "{nom} : la documentation ne dit pas « à confirmer »"
        );
    }
}

/// Story 86-1a (AC-7) : les constantes TDFN de `kesh-core` sont celles de
/// `kesh_vat::droit` — les seuils en francs × 100 = la source en centimes, les
/// périodes égales —, sans second littéral.
#[test]
fn les_seuils_tdfn_sont_ceux_de_kesh_vat() {
    use kesh_vat::droit;
    assert_eq!(
        SEUIL_TDFN_CHIFFRE_AFFAIRES * Decimal::from(100),
        Decimal::from(droit::SEUIL_TDFN_CHIFFRE_AFFAIRES_CENTIMES)
    );
    assert_eq!(
        SEUIL_TDFN_IMPOT * Decimal::from(100),
        Decimal::from(droit::SEUIL_TDFN_IMPOT_CENTIMES)
    );
    assert_eq!(
        PERIODES_MIN_EFFECTIVE_AVANT_TDFN,
        droit::PERIODES_MIN_EFFECTIVE_AVANT_TDFN
    );
    assert_eq!(
        PERIODES_MIN_TDFN_AVANT_EFFECTIVE,
        droit::PERIODES_MIN_TDFN_AVANT_EFFECTIVE
    );
    assert_eq!(
        PERIODES_MIN_TAUX_FORFAITAIRE,
        droit::PERIODES_MIN_TAUX_FORFAITAIRE
    );
    // Les seuils dérivés gardent l'échelle du franc (aucune décimale parasite).
    assert_eq!(SEUIL_TDFN_CHIFFRE_AFFAIRES.to_string(), "5024000.00");
    assert_eq!(SEUIL_TDFN_IMPOT.to_string(), "108000.00");
}

/// Story 86-1a (AC-7) : aucun nom passé à `kesh_vat::droit` ne reste au
/// registre de `kesh-core` (une seule liste vivante par constante, C-0-6).
#[test]
fn les_noms_passes_a_kesh_vat_ne_sont_plus_au_registre_de_kesh_core() {
    for nom in [
        "PERIODES_MIN_EFFECTIVE_AVANT_TDFN",
        "SEUIL_TDFN_CHIFFRE_AFFAIRES",
        "SEUIL_TDFN_IMPOT",
    ] {
        assert!(!CONSTANTES_A_CONFIRMER.contains(&nom), "{nom}");
    }
}

#[test]
fn la_liste_close_des_codes() {
    assert_eq!(CodeAvertissement::ALL.len(), 19);
    let jetons: BTreeSet<&str> = CodeAvertissement::ALL.iter().map(|c| c.as_str()).collect();
    assert_eq!(jetons.len(), 19, "codes uniques");
    assert_eq!(CODES_REFUS.len(), 5);
    assert_eq!(
        CodeAvertissement::RegistrationYearsNotSet.parametres(),
        &["years"]
    );
    assert!(
        CodeAvertissement::ExemptionThreshold
            .parametres()
            .is_empty()
    );
    assert_eq!(CodeAvertissement::MidYearChange.parametres(), &["year"]);
}

// ---------------------------------------------------------------------------
// AC-5 — périodes complètes
// ---------------------------------------------------------------------------

#[test]
fn trois_annees_effectives_completes() {
    let annees = [an(2030, E, Q), an(2031, E, Q), an(2032, E, Q)];
    let dc = periodes_completes_consecutives(&annees, &toujours(), 2032, |a| a.method == E);
    assert_eq!(dc.periodes, 3);
    assert_eq!(dc.arret, ArretDecompte::AnneeInconnue);
}

#[test]
fn deux_completes_puis_une_annee_non_reglee() {
    let annees = [an(2031, E, Q), an(2032, E, Q)];
    let dc = periodes_completes_consecutives(&annees, &toujours(), 2032, |a| a.method == E);
    assert_eq!(
        dc,
        Decompte {
            periodes: 2,
            arret: ArretDecompte::AnneeInconnue
        }
    );
}

#[test]
fn arret_sur_une_annee_non_conforme() {
    let annees = [an(2030, T, S), an(2031, E, Q), an(2032, E, Q)];
    let dc = periodes_completes_consecutives(&annees, &toujours(), 2032, |a| a.method == E);
    assert_eq!(
        dc,
        Decompte {
            periodes: 2,
            arret: ArretDecompte::AnneeNonConforme
        }
    );
}

#[test]
fn inscription_au_premier_juillet_rend_l_annee_partielle() {
    let annees = [an(2030, E, Q), an(2031, E, Q)];
    let i = [ins(1, d(2030, 7, 1), None)];
    assert_eq!(couverture(&i, 2030), Couverture::Partial);
    let dc = periodes_completes_consecutives(&annees, &i, 2031, |a| a.method == E);
    assert_eq!(
        dc,
        Decompte {
            periodes: 1,
            arret: ArretDecompte::AnneeInconnue
        }
    );
}

#[test]
fn trou_d_un_jour_entre_deux_inscriptions() {
    let i = [
        ins(1, d(2030, 1, 1), Some(d(2030, 6, 29))),
        ins(2, d(2030, 7, 1), None),
    ];
    assert_eq!(couverture(&i, 2030), Couverture::Partial);
    let annees = [an(2030, E, Q)];
    assert_eq!(
        periodes_completes_consecutives(&annees, &i, 2030, |_| true).periodes,
        0
    );
}

#[test]
fn deux_inscriptions_jointives_couvrent_l_annee() {
    let i = [
        ins(1, d(2030, 1, 1), Some(d(2030, 6, 30))),
        ins(2, d(2030, 7, 1), None),
    ];
    assert_eq!(couverture(&i, 2030), Couverture::Full);
    assert_eq!(couverture(&i, 2029), Couverture::None);
}

// ---------------------------------------------------------------------------
// AC-6 — refus
// ---------------------------------------------------------------------------

#[test]
fn les_douze_couples_methode_periodicite() {
    for m in VatMethod::ALL {
        for p in VatPeriodicity::ALL {
            let admis = match m {
                E => p != S,
                T => p == S || p == Y,
                F => true,
            };
            let r = an(2030, m, p);
            let res = controler_annee(
                OperationAnnee::Creation { proposee: &r },
                ContexteAnnee {
                    est_association: true,
                    ..ctx(&[], &toujours())
                },
            );
            match (admis, res) {
                (true, Ok(_)) => {}
                (false, Err(Refus::PeriodiciteIncompatible { .. })) => {}
                (a, r) => panic!("{m} {p} : admis {a}, reçu {r:?}"),
            }
        }
    }
}

#[test]
fn taux_forfaitaire_association_seulement() {
    let i = toujours();
    let r = an(2030, F, Y);
    let assoc = ContexteAnnee {
        est_association: true,
        ..ctx(&[], &i)
    };
    assert!(controler_annee(OperationAnnee::Creation { proposee: &r }, assoc).is_ok());
    // Independant et Pme : est_association = false.
    assert_eq!(
        controler_annee(OperationAnnee::Creation { proposee: &r }, ctx(&[], &i)),
        Err(Refus::TauxForfaitaireRefuse)
    );
    // Passage à flat_rate : refusé.
    let avant = an(2030, E, Y);
    let annees = [avant.clone()];
    assert_eq!(
        controler_annee(
            OperationAnnee::Modification {
                avant: &avant,
                proposee: &r
            },
            ctx(&annees, &i)
        ),
        Err(Refus::TauxForfaitaireRefuse)
    );
    // Année déjà en flat_rate d'une société qui n'est plus une association :
    // modifiable (C-3-17).
    let avant = an(2030, F, Y);
    let proposee = ReglageAnnee {
        round_payable_to_5ct: true,
        ..avant.clone()
    };
    let annees = [avant.clone()];
    assert!(
        controler_annee(
            OperationAnnee::Modification {
                avant: &avant,
                proposee: &proposee
            },
            ctx(&annees, &i)
        )
        .is_ok()
    );
}

#[test]
fn recu_et_tdfn_admis() {
    let r = ReglageAnnee {
        consideration: Received,
        received_authorized_on: Some(d(2029, 11, 1)),
        ..an(2030, T, S)
    };
    assert!(
        controler_annee(
            OperationAnnee::Creation { proposee: &r },
            ctx(&[], &toujours())
        )
        .is_ok()
    );
}

#[test]
fn champs_d_autorisation_en_convenu_refuses() {
    let e = valider_champs_annee(Agreed, Some(d(2030, 1, 1)), None).unwrap_err();
    assert_eq!(e.champ, "receivedAuthorizedOn");
    let e = valider_champs_annee(Agreed, None, Some("AFC-1")).unwrap_err();
    assert_eq!(e.champ, "afcReference");
    let e = valider_champs_annee(Received, None, Some("  ")).unwrap_err();
    assert_eq!(e.champ, "afcReference");
    let e = valider_champs_annee(Received, None, Some(&"x".repeat(65))).unwrap_err();
    assert_eq!(e.champ, "afcReference");
    assert!(valider_champs_annee(Received, Some(d(2030, 1, 1)), Some("AFC-1")).is_ok());
    assert!(valider_champs_annee(Agreed, None, None).is_ok());
}

/// Revue de code P1, L4 : la longueur se contrôle sur la référence **rognée**,
/// celle qui s'enregistre ; 64 caractères entourés d'espaces sont admis, et
/// la valeur rendue est rognée.
#[test]
fn reference_afc_rognee_avant_le_controle_de_longueur() {
    let soixante_quatre = "x".repeat(AFC_REFERENCE_MAX_LEN);
    let brute = format!("  {soixante_quatre}  ");
    assert_eq!(
        valider_champs_annee(Received, None, Some(&brute)).unwrap(),
        Some(soixante_quatre)
    );
    assert_eq!(
        valider_champs_annee(Received, None, Some(" AFC-1 ")).unwrap(),
        Some("AFC-1".to_string())
    );
    let e =
        valider_champs_annee(Received, None, Some(&format!(" {} ", "x".repeat(65)))).unwrap_err();
    assert_eq!(e.champ, "afcReference");
    assert_eq!(valider_champs_annee(Agreed, None, None).unwrap(), None);
}

/// Revue de code P1, M2 : le refus dit la règle légale (collectivités
/// publiques, associations, fondations ; art. 37 al. 5 LTVA) **puis** la limite
/// propre à Kesh (sociétés de type Association), séparément.
#[test]
fn refus_du_taux_forfaitaire_dit_la_loi_puis_la_limite_de_kesh() {
    let texte = Refus::TauxForfaitaireRefuse.to_string();
    for attendu in [
        "collectivités publiques",
        "associations",
        "fondations",
        "art. 37 al. 5 LTVA",
        "Kesh ne l'offre aujourd'hui qu'aux sociétés de type Association",
    ] {
        assert!(texte.contains(attendu), "« {attendu} » absent de : {texte}");
    }
}

#[test]
fn annee_deposee_refuse_creation_suppression_et_champs_gouvernes() {
    let i = toujours();
    let avant = ReglageAnnee {
        consideration: Received,
        received_authorized_on: Some(d(2029, 1, 1)),
        afc_reference: Some("A".into()),
        ..an(2030, E, Q)
    };
    let annees = [avant.clone()];
    let deposee = ContexteAnnee {
        annee_deposee: true,
        ..ctx(&annees, &i)
    };
    let refus = Err(Refus::AnneeDeposee { year: 2030 });
    assert_eq!(
        controler_annee(OperationAnnee::Creation { proposee: &avant }, deposee),
        refus
    );
    assert_eq!(
        controler_annee(OperationAnnee::Suppression { avant: &avant }, deposee),
        refus
    );
    let variantes = [
        ReglageAnnee {
            method: T,
            periodicity: S,
            ..avant.clone()
        },
        ReglageAnnee {
            periodicity: M,
            ..avant.clone()
        },
        ReglageAnnee {
            consideration: Agreed,
            received_authorized_on: None,
            afc_reference: None,
            ..avant.clone()
        },
        ReglageAnnee {
            received_authorized_on: Some(d(2029, 2, 1)),
            ..avant.clone()
        },
        ReglageAnnee {
            afc_reference: Some("B".into()),
            ..avant.clone()
        },
    ];
    for v in &variantes {
        assert_eq!(
            controler_annee(
                OperationAnnee::Modification {
                    avant: &avant,
                    proposee: v
                },
                deposee
            ),
            refus,
            "{v:?}"
        );
    }
    // Les deux conventions restent modifiables (C-3-13).
    let conv = ReglageAnnee {
        prices_include_vat: true,
        round_payable_to_5ct: true,
        ..avant.clone()
    };
    assert!(
        controler_annee(
            OperationAnnee::Modification {
                avant: &avant,
                proposee: &conv
            },
            deposee
        )
        .is_ok()
    );
}

#[test]
fn ordre_des_refus_deposee_avant_periodicite() {
    let i = toujours();
    let r = an(2030, T, Q); // périodicité incompatible
    let annees: [ReglageAnnee; 0] = [];
    assert_eq!(
        controler_annee(
            OperationAnnee::Creation { proposee: &r },
            ContexteAnnee {
                annee_deposee: true,
                ..ctx(&annees, &i)
            }
        ),
        Err(Refus::AnneeDeposee { year: 2030 })
    );
    let f = an(2030, F, M);
    // Taux forfaitaire refusé avant la périodicité (ici admise de toute façon).
    assert_eq!(
        controler_annee(OperationAnnee::Creation { proposee: &f }, ctx(&annees, &i)),
        Err(Refus::TauxForfaitaireRefuse)
    );
}

// ---------------------------------------------------------------------------
// AC-7 — avertissements, chacun émis et non émis
// ---------------------------------------------------------------------------

#[test]
fn net_tax_rate_too_early() {
    let i = toujours();
    // Deux effectives complètes puis une année non réglée : to_verify.
    let annees = [an(2030, E, Q), an(2031, E, Q)];
    let v = creer(&annees, &i, &an(2032, T, S));
    assert_eq!(
        a_le(&v, C::NetTaxRateTooEarly).unwrap().nature,
        Nature::ToVerify
    );
    // Arrêt sur une année connue non effective : exception.
    let annees = [an(2029, T, S), an(2030, E, Q), an(2031, E, Q)];
    let v = creer(&annees, &i, &an(2032, T, S));
    assert_eq!(
        a_le(&v, C::NetTaxRateTooEarly).unwrap().nature,
        Nature::Exception
    );
    // Trois effectives : non émis.
    let annees = [an(2029, E, Q), an(2030, E, Q), an(2031, E, Q)];
    assert!(a_le(&creer(&annees, &i, &an(2032, T, S)), C::NetTaxRateTooEarly).is_none());
}

#[test]
fn annee_precedente_inconnue_n_emet_pas_les_changements() {
    let v = creer(&[], &toujours(), &an(2032, T, S));
    assert!(a_le(&v, C::NetTaxRateTooEarly).is_none());
    assert!(a_le(&v, C::TransitionEntriesNotProposed).is_none());
    assert!(a_le(&v, C::AnnouncementDeadlinePassed).is_none());
}

#[test]
fn net_tax_rate_thresholds() {
    let i = toujours();
    assert_eq!(
        a_le(&creer(&[], &i, &an(2032, T, S)), C::NetTaxRateThresholds)
            .unwrap()
            .nature,
        Nature::ToVerify
    );
    assert!(a_le(&creer(&[], &i, &an(2032, E, Q)), C::NetTaxRateThresholds).is_none());
}

#[test]
fn effective_too_early() {
    // `N-1` en TDFN partielle : moins d'une période complète, to_verify.
    let i = [ins(1, d(2031, 7, 1), None)];
    let annees = [an(2031, T, S)];
    let v = creer(&annees, &i, &an(2032, E, Q));
    assert_eq!(
        a_le(&v, C::EffectiveTooEarly).unwrap().nature,
        Nature::ToVerify
    );
    // Une période complète en TDFN : non émis.
    let v = creer(&annees, &toujours(), &an(2032, E, Q));
    assert!(a_le(&v, C::EffectiveTooEarly).is_none());
}

#[test]
fn flat_rate_too_short() {
    let i = [ins(1, d(2031, 7, 1), None)];
    let annees = [an(2031, F, Y)];
    let v = creer(&annees, &i, &an(2032, E, Q));
    assert_eq!(
        a_le(&v, C::FlatRateTooShort).unwrap().nature,
        Nature::ToVerify
    );
    assert!(
        a_le(
            &creer(&annees, &toujours(), &an(2032, E, Q)),
            C::FlatRateTooShort
        )
        .is_none()
    );
}

#[test]
fn flat_rate_periodicity_unconfirmed() {
    let i = toujours();
    let assoc = |r: &ReglageAnnee| {
        controler_annee(
            OperationAnnee::Creation { proposee: r },
            ContexteAnnee {
                est_association: true,
                ..ctx(&[], &i)
            },
        )
        .unwrap()
    };
    assert_eq!(
        a_le(&assoc(&an(2032, F, Q)), C::FlatRatePeriodicityUnconfirmed)
            .unwrap()
            .nature,
        Nature::ToVerify
    );
    assert!(a_le(&assoc(&an(2032, F, Y)), C::FlatRatePeriodicityUnconfirmed).is_none());
}

#[test]
fn new_registrant_net_tax_rate() {
    let i = [ins(1, d(2032, 3, 1), None)];
    let v = creer(&[], &i, &an(2032, T, S));
    assert_eq!(
        a_le(&v, C::NewRegistrantNetTaxRate).unwrap().nature,
        Nature::ToVerify
    );
    // Inscription commencée avant : non émis.
    assert!(
        a_le(
            &creer(&[], &toujours(), &an(2032, T, S)),
            C::NewRegistrantNetTaxRate
        )
        .is_none()
    );
}

#[test]
fn reunion_jointive_n_emet_ni_partielle_ni_nouvel_assujetti() {
    let i = [
        ins(1, d(2031, 1, 1), Some(d(2032, 4, 30))),
        ins(2, d(2032, 5, 1), None),
    ];
    let v = creer(&[], &i, &an(2032, T, S));
    assert!(a_le(&v, C::YearPartiallyRegistered).is_none());
    assert!(a_le(&v, C::NewRegistrantNetTaxRate).is_none());
    // Reprise après un jour de trou : nouvel assujettissement.
    let i = [
        ins(1, d(2031, 1, 1), Some(d(2032, 4, 29))),
        ins(2, d(2032, 5, 1), None),
    ];
    let v = creer(&[], &i, &an(2032, T, S));
    assert!(a_le(&v, C::YearPartiallyRegistered).is_some());
    assert!(a_le(&v, C::NewRegistrantNetTaxRate).is_some());
}

#[test]
fn announcement_deadline_passed() {
    let i = toujours();
    let annees = [an(2029, E, Q), an(2030, E, Q), an(2031, E, Q)];
    let r = an(2032, T, S);
    let le = |jour| {
        controler_annee(
            OperationAnnee::Creation { proposee: &r },
            ContexteAnnee {
                aujourd_hui: jour,
                ..ctx(&annees, &i)
            },
        )
        .unwrap()
    };
    // 1er janvier + 60 jours = 1er mars 2032 : le lendemain, émis.
    let v = le(d(2032, 3, 2));
    assert_eq!(
        a_le(&v, C::AnnouncementDeadlinePassed).unwrap().nature,
        Nature::ToVerify
    );
    assert!(a_le(&le(d(2032, 3, 1)), C::AnnouncementDeadlinePassed).is_none());
    // Passage à l'annuel, même méthode : émis.
    let r2 = an(2032, E, Y);
    let v = controler_annee(
        OperationAnnee::Creation { proposee: &r2 },
        ContexteAnnee {
            aujourd_hui: d(2032, 6, 1),
            ..ctx(&annees, &i)
        },
    )
    .unwrap();
    assert!(a_le(&v, C::AnnouncementDeadlinePassed).is_some());
    // Mensuel → trimestriel, même méthode : non émis.
    let r3 = an(2032, E, M);
    let v = controler_annee(
        OperationAnnee::Creation { proposee: &r3 },
        ContexteAnnee {
            aujourd_hui: d(2032, 6, 1),
            ..ctx(&annees, &i)
        },
    )
    .unwrap();
    assert!(a_le(&v, C::AnnouncementDeadlinePassed).is_none());
}

#[test]
fn yearly_too_short() {
    let i = [ins(1, d(2031, 7, 1), None)];
    let annees = [an(2031, E, Y)];
    let v = creer(&annees, &i, &an(2032, E, Q));
    assert_eq!(
        a_le(&v, C::YearlyTooShort).unwrap().nature,
        Nature::ToVerify
    );
    assert!(
        a_le(
            &creer(&annees, &toujours(), &an(2032, E, Q)),
            C::YearlyTooShort
        )
        .is_none()
    );
}

#[test]
fn yearly_return_too_early_les_six_cas() {
    let i = toujours();
    // N-2 annuel, N-1 trimestriel, N annuel → exception.
    let v = creer(&[an(2030, E, Y), an(2031, E, Q)], &i, &an(2032, E, Y));
    assert_eq!(
        a_le(&v, C::YearlyReturnTooEarly).unwrap().nature,
        Nature::Exception
    );
    // N-2 annuel, N-1 non réglée, N annuel → to_verify.
    let v = creer(&[an(2030, E, Y)], &i, &an(2032, E, Y));
    assert_eq!(
        a_le(&v, C::YearlyReturnTooEarly).unwrap().nature,
        Nature::ToVerify
    );
    // N-3 annuel, N-2 trimestriel, N-1 annuel, N annuel → non émis pour N.
    let annees = [an(2029, E, Y), an(2030, E, Q), an(2031, E, Y)];
    let v = creer(&annees, &i, &an(2032, E, Y));
    assert!(
        !v.iter()
            .any(|a| a.code == C::YearlyReturnTooEarly && a.year == Some(2032))
    );
    // … et N-1 est, lui, averti exception (retour après une seule période).
    let n1 = avertissements_de_l_annee(&annees, &i, 2031, AVANT(), true);
    assert_eq!(
        a_le(&n1, C::YearlyReturnTooEarly).unwrap().nature,
        Nature::Exception
    );
    // N-4 annuel, N-3, N-2, N-1 trimestriels → non émis.
    let annees = [
        an(2028, E, Y),
        an(2029, E, Q),
        an(2030, E, Q),
        an(2031, E, Q),
    ];
    assert!(
        a_le(
            &creer(&annees, &i, &an(2032, E, Y)),
            C::YearlyReturnTooEarly
        )
        .is_none()
    );
    // Aucun annuel connu avant N → non émis.
    assert!(
        a_le(
            &creer(&[an(2031, E, Q)], &i, &an(2032, E, Y)),
            C::YearlyReturnTooEarly
        )
        .is_none()
    );
    // N-2 annuel mais partiellement couvert, N-1 trimestriel → exception
    // (« connue » = réglée).
    let partiel = [ins(1, d(2030, 7, 1), None)];
    let v = creer(&[an(2030, E, Y), an(2031, E, Q)], &partiel, &an(2032, E, Y));
    assert_eq!(
        a_le(&v, C::YearlyReturnTooEarly).unwrap().nature,
        Nature::Exception
    );
}

#[test]
fn yearly_et_monthly_conditions() {
    let i = toujours();
    assert_eq!(
        a_le(&creer(&[], &i, &an(2032, E, Y)), C::YearlyConditions)
            .unwrap()
            .nature,
        Nature::ToVerify
    );
    assert!(a_le(&creer(&[], &i, &an(2032, E, Q)), C::YearlyConditions).is_none());
    assert_eq!(
        a_le(&creer(&[], &i, &an(2032, E, M)), C::MonthlyConditions)
            .unwrap()
            .nature,
        Nature::ToVerify
    );
    assert!(a_le(&creer(&[], &i, &an(2032, E, Q)), C::MonthlyConditions).is_none());
}

#[test]
fn consideration_too_short() {
    let i = [ins(1, d(2031, 7, 1), None)];
    let annees = [an(2031, E, Q)];
    let recu = ReglageAnnee {
        consideration: Received,
        received_authorized_on: Some(d(2031, 12, 1)),
        ..an(2032, E, Q)
    };
    let v = creer(&annees, &i, &recu);
    assert_eq!(
        a_le(&v, C::ConsiderationTooShort).unwrap().nature,
        Nature::ToVerify
    );
    assert!(
        a_le(
            &creer(&annees, &toujours(), &recu),
            C::ConsiderationTooShort
        )
        .is_none()
    );
}

#[test]
fn received_not_authorized() {
    let i = toujours();
    let recu = ReglageAnnee {
        consideration: Received,
        ..an(2032, E, Q)
    };
    assert_eq!(
        a_le(&creer(&[], &i, &recu), C::ReceivedNotAuthorized)
            .unwrap()
            .nature,
        Nature::Exception
    );
    let autorise = ReglageAnnee {
        received_authorized_on: Some(d(2031, 12, 1)),
        ..recu
    };
    assert!(a_le(&creer(&[], &i, &autorise), C::ReceivedNotAuthorized).is_none());
}

#[test]
fn mid_year_change() {
    let i = toujours();
    let avant = an(2032, E, Q);
    let annees = [avant.clone()];
    let proposee = an(2032, T, S);
    let le = |jour, op| {
        controler_annee(
            op,
            ContexteAnnee {
                aujourd_hui: jour,
                ..ctx(&annees, &i)
            },
        )
        .unwrap()
    };
    let modif = OperationAnnee::Modification {
        avant: &avant,
        proposee: &proposee,
    };
    let v = le(d(2032, 1, 1), modif);
    assert_eq!(
        a_le(&v, C::MidYearChange).map(|a| (a.nature, a.year)),
        Some((Nature::Exception, Some(2032)))
    );
    assert!(a_le(&le(d(2031, 12, 31), modif), C::MidYearChange).is_none());
    // Suppression en cours d'année : émis.
    let supp = OperationAnnee::Suppression { avant: &avant };
    assert!(a_le(&le(d(2032, 6, 1), supp), C::MidYearChange).is_some());
    // Convention seule : non émis.
    let conv = ReglageAnnee {
        prices_include_vat: true,
        ..avant.clone()
    };
    let v = le(
        d(2032, 6, 1),
        OperationAnnee::Modification {
            avant: &avant,
            proposee: &conv,
        },
    );
    assert!(a_le(&v, C::MidYearChange).is_none());
}

#[test]
fn transition_entries_not_proposed() {
    let i = toujours();
    let annees = [an(2029, E, Q), an(2030, E, Q), an(2031, E, Q)];
    assert_eq!(
        a_le(
            &creer(&annees, &i, &an(2032, T, S)),
            C::TransitionEntriesNotProposed
        )
        .unwrap()
        .nature,
        Nature::Information
    );
    assert!(
        a_le(
            &creer(&annees, &i, &an(2032, E, M)),
            C::TransitionEntriesNotProposed
        )
        .is_none()
    );
    // Story 87-3a (AC-14) — un changement de **mode** seul n'émet plus
    // l'avertissement : Kesh propose les corrections de l'art. 106 OTVA.
    let recu = ReglageAnnee {
        consideration: Received,
        received_authorized_on: Some(d(2031, 12, 1)),
        ..an(2032, E, Q)
    };
    assert!(a_le(&creer(&annees, &i, &recu), C::TransitionEntriesNotProposed).is_none());
    // Mode et méthode changés ensemble : émis (pour la méthode).
    let recu_tdfn = ReglageAnnee {
        method: T,
        periodicity: S,
        ..recu
    };
    assert!(
        a_le(
            &creer(&annees, &i, &recu_tdfn),
            C::TransitionEntriesNotProposed
        )
        .is_some()
    ); // Revue P2 (L-2) — changement de mode entre deux années TDFN : émis (aucune
    // transition proposée hors méthode effective).
    let tdfn = [an(2031, T, S)];
    let tdfn_recu = ReglageAnnee {
        consideration: Received,
        received_authorized_on: Some(d(2031, 12, 1)),
        ..an(2032, T, S)
    };
    assert!(
        a_le(
            &creer(&tdfn, &i, &tdfn_recu),
            C::TransitionEntriesNotProposed
        )
        .is_some()
    );
}

#[test]
fn year_not_registered_et_partially_registered() {
    let v = creer(&[], &[], &an(2032, E, Q));
    assert_eq!(
        a_le(&v, C::YearNotRegistered).unwrap().nature,
        Nature::Information
    );
    assert!(a_le(&v, C::YearPartiallyRegistered).is_none());
    let v = creer(&[], &[ins(1, d(2032, 4, 1), None)], &an(2032, E, Q));
    assert_eq!(
        a_le(&v, C::YearPartiallyRegistered).unwrap().nature,
        Nature::Information
    );
    let v = creer(&[], &toujours(), &an(2032, E, Q));
    assert!(a_le(&v, C::YearNotRegistered).is_none());
    assert!(a_le(&v, C::YearPartiallyRegistered).is_none());
}

#[test]
fn tout_avertissement_d_annee_porte_son_annee() {
    let v = creer(&[an(2031, E, Q)], &[], &an(2032, T, S));
    assert!(!v.is_empty());
    assert!(v.iter().all(|a| a.year == Some(2032)), "{v:?}");
}

// ---------------------------------------------------------------------------
// AC-7 — années suivantes, couverture, différence
// ---------------------------------------------------------------------------

/// `N` = 2033 : `N-3` TDFN, `N-2`, `N-1`, `N` effectives, `N+1` TDFN.
fn suite() -> Vec<ReglageAnnee> {
    vec![
        an(2030, T, S),
        an(2031, E, Q),
        an(2032, E, Q),
        an(2033, E, Q),
        an(2034, T, S),
    ]
}

#[test]
fn annees_suivantes_aucun_avertissement_pour_n_plus_1() {
    let annees = suite();
    let n1 = avertissements_de_l_annee(&annees, &toujours(), 2034, AVANT(), true);
    assert!(a_le(&n1, C::NetTaxRateTooEarly).is_none());
}

#[test]
fn modifier_n_moins_2_en_tdfn_avertit_n_plus_1() {
    let annees = suite();
    let i = toujours();
    let avant = annees[1].clone();
    let proposee = an(2031, T, S);
    let v = controler_annee(
        OperationAnnee::Modification {
            avant: &avant,
            proposee: &proposee,
        },
        ctx(&annees, &i),
    )
    .unwrap();
    assert!(
        cles(&v).contains(&(C::NetTaxRateTooEarly, Nature::Exception, Some(2034))),
        "{v:?}"
    );
}

#[test]
fn supprimer_n_moins_2_avertit_n_plus_1_a_verifier() {
    let annees = suite();
    let i = toujours();
    let v = controler_annee(
        OperationAnnee::Suppression { avant: &annees[1] },
        ctx(&annees, &i),
    )
    .unwrap();
    assert!(
        cles(&v).contains(&(C::NetTaxRateTooEarly, Nature::ToVerify, Some(2034))),
        "{v:?}"
    );
}

#[test]
fn supprimer_n_n_emet_rien_pour_n_plus_1() {
    let annees = suite();
    let i = toujours();
    let v = controler_annee(
        OperationAnnee::Suppression { avant: &annees[3] },
        ctx(&annees, &i),
    )
    .unwrap();
    assert!(!v.iter().any(|a| a.year == Some(2034)), "{v:?}");
}

#[test]
fn raccourcir_une_inscription_avertit_l_annee_en_tdfn_suivante() {
    let annees = [
        an(2030, E, Q),
        an(2031, E, Q),
        an(2032, E, Q),
        an(2033, T, S),
    ];
    let avant = ins(1, d(2030, 1, 1), None);
    let proposee = ins(1, d(2030, 1, 1), Some(d(2032, 10, 31)));
    let inscriptions = [avant.clone()];
    let deposees = BTreeSet::new();
    let v = controler_inscription(
        OperationInscription::Modification {
            avant: &avant,
            proposee: &proposee,
        },
        ContexteInscription {
            inscriptions: &inscriptions,
            annees: &annees,
            aujourd_hui: AVANT(),
            annees_deposees: &deposees,
        },
    )
    .unwrap();
    assert!(
        cles(&v).contains(&(C::NetTaxRateTooEarly, Nature::ToVerify, Some(2033))),
        "{v:?}"
    );
    assert!(
        cles(&v).contains(&(C::YearPartiallyRegistered, Nature::Information, Some(2032))),
        "{v:?}"
    );
}

#[test]
fn difference_une_convention_seule_ne_rend_rien() {
    let i = toujours();
    // Année en TDFN qui portait déjà NET_TAX_RATE_TOO_EARLY (exception).
    let annees = [an(2030, T, S), an(2031, E, Q), an(2032, T, S)];
    let avant = annees[2].clone();
    let conv = ReglageAnnee {
        round_payable_to_5ct: true,
        ..avant.clone()
    };
    let v = controler_annee(
        OperationAnnee::Modification {
            avant: &avant,
            proposee: &conv,
        },
        ctx(&annees, &i),
    )
    .unwrap();
    assert!(v.is_empty(), "{v:?}");
    assert!(!exige_un_motif(&v));
}

#[test]
fn difference_convention_d_une_annee_m_ne_rend_rien_pour_m_plus_1() {
    let i = toujours();
    let annees = [an(2030, T, S), an(2031, E, Q), an(2032, T, S)];
    let avant = annees[1].clone();
    let conv = ReglageAnnee {
        prices_include_vat: true,
        ..avant.clone()
    };
    let v = controler_annee(
        OperationAnnee::Modification {
            avant: &avant,
            proposee: &conv,
        },
        ctx(&annees, &i),
    )
    .unwrap();
    assert!(!v.iter().any(|a| a.year == Some(2032)), "{v:?}");
}

#[test]
fn difference_un_ecart_confirme_est_rendu_et_exige_le_motif() {
    // N-1 (2032), N (2033) effectives, N+1 (2034) TDFN, N-2 (2031) non réglée :
    // to_verify pour 2034 ; créer 2031 en TDFN le rend exception (C-3-28).
    let i = toujours();
    let annees = [an(2032, E, Q), an(2033, E, Q), an(2034, T, S)];
    let avant = avertissements_de_l_annee(&annees, &i, 2034, AVANT(), true);
    assert_eq!(
        a_le(&avant, C::NetTaxRateTooEarly).unwrap().nature,
        Nature::ToVerify
    );
    let v = creer(&annees, &i, &an(2031, T, S));
    assert!(
        cles(&v).contains(&(C::NetTaxRateTooEarly, Nature::Exception, Some(2034))),
        "{v:?}"
    );
    assert!(exige_un_motif(&v));
}

// ---------------------------------------------------------------------------
// AC-7, AC-10 — inscriptions
// ---------------------------------------------------------------------------

fn ctx_ins<'a>(
    inscriptions: &'a [Inscription],
    annees: &'a [ReglageAnnee],
    deposees: &'a BTreeSet<i32>,
    aujourd_hui: NaiveDate,
) -> ContexteInscription<'a> {
    ContexteInscription {
        inscriptions,
        annees,
        aujourd_hui,
        annees_deposees: deposees,
    }
}

#[test]
fn chevauchement_refuse() {
    let base = [ins(1, d(2030, 1, 1), Some(d(2030, 12, 31)))];
    let vide = BTreeSet::new();
    let p = Inscription {
        id: None,
        du: d(2030, 12, 31),
        au: None,
    };
    assert_eq!(
        controler_inscription(
            OperationInscription::Creation { proposee: &p },
            ctx_ins(&base, &[], &vide, AVANT())
        ),
        Err(Refus::ChevauchementInscription { autre: Some(1) })
    );
    // Jointive : admise.
    let p = Inscription {
        id: None,
        du: d(2031, 1, 1),
        au: None,
    };
    assert!(
        controler_inscription(
            OperationInscription::Creation { proposee: &p },
            ctx_ins(&base, &[], &vide, AVANT())
        )
        .is_ok()
    );
    // Une modification ne se heurte pas à elle-même.
    let modif = ins(1, d(2029, 1, 1), None);
    assert!(
        controler_inscription(
            OperationInscription::Modification {
                avant: &base[0],
                proposee: &modif
            },
            ctx_ins(&base, &[], &vide, AVANT())
        )
        .is_ok()
    );
}

#[test]
fn champs_d_une_inscription() {
    let ch = Juridiction::CH;
    let e = valider_champs_inscription(ch, d(2030, 2, 1), Some(d(2030, 1, 31)), "CHE-109.322.551")
        .unwrap_err();
    assert_eq!(e.champ, "registeredTo");
    let e = valider_champs_inscription(ch, d(2030, 1, 1), None, "CHE-109.322.552").unwrap_err();
    assert_eq!(e.champ, "vatNumber");
    let n = valider_champs_inscription(
        ch,
        d(2030, 1, 1),
        Some(d(2030, 1, 1)),
        "CHE-109.322.551 VAT",
    )
    .unwrap();
    assert_eq!(n, "CHE109322551");
}

/// Story 81-1c (AC-2) — un numéro étranger : rogné, majuscules, 2 à 20 lettres
/// ou chiffres ; un numéro suisse reste contrôlé par `CheNumber`.
#[test]
fn numero_d_une_inscription_etrangere() {
    let de: Juridiction = "DE".parse().unwrap();
    assert_eq!(
        valider_champs_inscription(de, d(2030, 1, 1), None, " de123456789 ").unwrap(),
        "DE123456789"
    );
    assert_eq!(
        valider_champs_inscription(de, d(2030, 1, 1), None, "ATU12345678901234567").unwrap(),
        "ATU12345678901234567"
    );
    for faux in ["D", "DE-123", "DE1234567890123456789", "", "DÉ123"] {
        let e = valider_champs_inscription(de, d(2030, 1, 1), None, faux).unwrap_err();
        assert_eq!(e.champ, "vatNumber", "{faux}");
    }
    // Un numéro étranger n'est pas un numéro suisse.
    let e = valider_champs_inscription(Juridiction::CH, d(2030, 1, 1), None, "DE123456789")
        .unwrap_err();
    assert_eq!(e.champ, "vatNumber");
}

/// Story 81-1c (AC-2) — table de vérité de `regime_admis` (2 × 5).
#[test]
fn regimes_admis_par_juridiction() {
    let de: Juridiction = "DE".parse().unwrap();
    for s in VatScheme::ALL {
        assert_eq!(
            regime_admis(Juridiction::CH, s),
            s == VatScheme::Domestic,
            "CH {s}"
        );
        assert_eq!(regime_admis(de, s), s != VatScheme::Domestic, "DE {s}");
        assert_eq!(s.as_str().parse::<VatScheme>(), Ok(s));
    }
    let noms: Vec<_> = VatScheme::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        noms,
        [
            "domestic",
            "oss_union",
            "oss_non_union",
            "ioss",
            "foreign_domestic"
        ]
    );
    assert!("Oss".parse::<VatScheme>().is_err());
}

#[test]
fn annee_deposee_refuse_un_changement_de_couverture() {
    let annees = [an(2030, E, Q), an(2031, E, Q)];
    let avant = ins(1, d(2030, 1, 1), None);
    let base = [avant.clone()];
    let deposees: BTreeSet<i32> = [2030].into();
    // Raccourcir en 2031 : 2030 non touchée, admis.
    let p = ins(1, d(2030, 1, 1), Some(d(2031, 6, 30)));
    assert!(
        controler_inscription(
            OperationInscription::Modification {
                avant: &avant,
                proposee: &p
            },
            ctx_ins(&base, &annees, &deposees, AVANT())
        )
        .is_ok()
    );
    // Commencer au 1er février 2030 : 2030 touchée, déposée → refus.
    let p = ins(1, d(2030, 2, 1), None);
    assert_eq!(
        controler_inscription(
            OperationInscription::Modification {
                avant: &avant,
                proposee: &p
            },
            ctx_ins(&base, &annees, &deposees, AVANT())
        ),
        Err(Refus::AnneeDeposee { year: 2030 })
    );
    // Suppression : 2030 touchée → refus.
    assert_eq!(
        controler_inscription(
            OperationInscription::Suppression { avant: &avant },
            ctx_ins(&base, &annees, &deposees, AVANT())
        ),
        Err(Refus::AnneeDeposee { year: 2030 })
    );
}

#[test]
fn inscription_en_cours_raccourcie_seules_les_annees_reglees() {
    let annees = [an(2030, E, Q), an(2035, E, Q)];
    let avant = ins(1, d(2030, 1, 1), None);
    let apres = ins(1, d(2030, 1, 1), Some(d(2032, 12, 31)));
    // Différence non bornée (2033 → ∞) : seules les années réglées (2035).
    assert_eq!(
        annees_touchees(Some(&avant), Some(&apres), &annees),
        vec![2035]
    );
    assert_eq!(
        annees_touchees(Some(&avant), None, &annees),
        vec![2030, 2035]
    );
}

#[test]
fn registration_years_not_set_borne() {
    let aujourd_hui = d(2034, 5, 10);
    let vide = BTreeSet::new();
    // En cours depuis le 1er janvier de l'année du jour − 3, sans réglage : les
    // quatre années, l'année du jour comprise, aucune au-delà.
    let p = Inscription {
        id: None,
        du: d(2031, 1, 1),
        au: None,
    };
    let v = controler_inscription(
        OperationInscription::Creation { proposee: &p },
        ctx_ins(&[], &[], &vide, aujourd_hui),
    )
    .unwrap();
    let a = a_le(&v, C::RegistrationYearsNotSet).unwrap();
    assert_eq!(a.years, vec![2031, 2032, 2033, 2034]);
    assert_eq!(a.nature, Nature::Information);
    // En cours, commençant l'an prochain : cette seule année.
    let p = Inscription {
        id: None,
        du: d(2035, 3, 1),
        au: None,
    };
    let v = controler_inscription(
        OperationInscription::Creation { proposee: &p },
        ctx_ins(&[], &[], &vide, aujourd_hui),
    )
    .unwrap();
    assert_eq!(
        a_le(&v, C::RegistrationYearsNotSet).unwrap().years,
        vec![2035]
    );
    // Années réglées : non émis.
    let annees = [an(2035, E, Q)];
    let v = controler_inscription(
        OperationInscription::Creation { proposee: &p },
        ctx_ins(&[], &annees, &vide, aujourd_hui),
    )
    .unwrap();
    assert!(a_le(&v, C::RegistrationYearsNotSet).is_none());
}

/// Revue de code P1, L7 : une inscription très ancienne (admise par les bornes)
/// ne liste que les `ANNEES_NON_REGLEES_MAX` premières années sans réglage.
#[test]
fn registration_years_not_set_bornee_vers_le_passe() {
    let vide = BTreeSet::new();
    let p = Inscription {
        id: None,
        du: d(1000, 1, 1),
        au: None,
    };
    let v = controler_inscription(
        OperationInscription::Creation { proposee: &p },
        ctx_ins(&[], &[], &vide, d(2034, 5, 10)),
    )
    .unwrap();
    let a = a_le(&v, C::RegistrationYearsNotSet).unwrap();
    assert_eq!(a.years, (1000..1050).collect::<Vec<i32>>());
    assert_eq!(a.years.len(), ANNEES_NON_REGLEES_MAX);
    // Une inscription réelle (onze années sans réglage) reste listée en entier.
    let p = Inscription {
        id: None,
        du: d(2020, 1, 1),
        au: None,
    };
    let v = controler_inscription(
        OperationInscription::Creation { proposee: &p },
        ctx_ins(&[], &[], &vide, d(2030, 6, 1)),
    )
    .unwrap();
    assert_eq!(
        a_le(&v, C::RegistrationYearsNotSet).unwrap().years,
        (2020..=2030).collect::<Vec<i32>>()
    );
}

#[test]
fn registration_years_not_set_a_la_modification_du_seul_numero() {
    let avant = ins(1, d(2032, 1, 1), Some(d(2032, 12, 31)));
    let base = [avant.clone()];
    let vide = BTreeSet::new();
    let v = controler_inscription(
        OperationInscription::Modification {
            avant: &avant,
            proposee: &avant,
        },
        ctx_ins(&base, &[], &vide, AVANT()),
    )
    .unwrap();
    assert!(a_le(&v, C::RegistrationYearsNotSet).is_some());
    // Suppression : jamais.
    let v = controler_inscription(
        OperationInscription::Suppression { avant: &avant },
        ctx_ins(&base, &[], &vide, AVANT()),
    )
    .unwrap();
    assert!(a_le(&v, C::RegistrationYearsNotSet).is_none());
}

#[test]
fn exemption_threshold() {
    let avant = ins(1, d(2032, 1, 1), None);
    let base = [avant.clone()];
    let vide = BTreeSet::new();
    let c = || ctx_ins(&base, &[], &vide, AVANT());
    let nouvelle = Inscription {
        id: None,
        du: d(2040, 1, 1),
        au: None,
    };
    let vide2: [Inscription; 0] = [];
    let v = controler_inscription(
        OperationInscription::Creation {
            proposee: &nouvelle,
        },
        ctx_ins(&vide2, &[], &vide, AVANT()),
    )
    .unwrap();
    assert_eq!(
        a_le(&v, C::ExemptionThreshold).unwrap().nature,
        Nature::ToVerify
    );
    // Modification du début : émis.
    let p = ins(1, d(2032, 2, 1), None);
    let v = controler_inscription(
        OperationInscription::Modification {
            avant: &avant,
            proposee: &p,
        },
        c(),
    )
    .unwrap();
    assert!(a_le(&v, C::ExemptionThreshold).is_some());
    // Modification de la seule fin : non émis.
    let p = ins(1, d(2032, 1, 1), Some(d(2033, 1, 1)));
    let v = controler_inscription(
        OperationInscription::Modification {
            avant: &avant,
            proposee: &p,
        },
        c(),
    )
    .unwrap();
    assert!(a_le(&v, C::ExemptionThreshold).is_none());
    // Suppression : non émis.
    let v =
        controler_inscription(OperationInscription::Suppression { avant: &avant }, c()).unwrap();
    assert!(a_le(&v, C::ExemptionThreshold).is_none());
}

// ---------------------------------------------------------------------------
// AC-9 — statut à une date
// ---------------------------------------------------------------------------

#[test]
fn statut_a_la_date_les_sept_cas() {
    let i = [
        ins(1, d(2030, 3, 1), Some(d(2031, 6, 30))),
        ins(2, d(2031, 8, 1), None),
    ];
    let annees = [an(2030, E, Q), an(2031, E, Q), an(2029, E, Q)];
    let hors = StatutTva::NonAssujetti {
        motif: MotifNonAssujetti::HorsInscription,
    };
    // Avant la première inscription.
    assert_eq!(statut_a_la_date(&i, &annees, d(2030, 2, 28)), hors);
    // Premier et dernier jour inclus.
    assert!(matches!(
        statut_a_la_date(&i, &annees, d(2030, 3, 1)),
        StatutTva::Assujetti { .. }
    ));
    assert!(matches!(
        statut_a_la_date(&i, &annees, d(2031, 6, 30)),
        StatutTva::Assujetti { .. }
    ));
    // Lendemain de la fin, et trou entre deux inscriptions.
    assert_eq!(statut_a_la_date(&i, &annees, d(2031, 7, 1)), hors);
    // Inscription en cours.
    match statut_a_la_date(&i, &annees, d(2031, 8, 1)) {
        StatutTva::Assujetti {
            inscription,
            reglage,
        } => {
            assert_eq!(inscription.id, Some(2));
            assert_eq!(reglage.year, 2031);
        }
        autre => panic!("{autre:?}"),
    }
    // Année non réglée dans une inscription.
    assert_eq!(
        statut_a_la_date(&i, &annees, d(2032, 1, 1)),
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::AnneeNonReglee
        }
    );
    // Année réglée sans inscription.
    assert_eq!(statut_a_la_date(&i, &annees, d(2029, 5, 1)), hors);
}

// ---------------------------------------------------------------------------
// Story 82-3b (AC-1) — la première année assujettie réglée
// ---------------------------------------------------------------------------

#[test]
fn premiere_annee_sans_annee_reglee() {
    assert_eq!(premiere_annee_assujettie_reglee(&toujours(), &[]), None);
}

#[test]
fn premiere_annee_reglee_sans_inscription() {
    assert_eq!(
        premiere_annee_assujettie_reglee(&[], &[an(2024, E, Q)]),
        None
    );
}

#[test]
fn premiere_annee_inscription_commencee_en_cours_d_annee() {
    let i = vec![ins(1, d(2024, 7, 1), None)];
    assert_eq!(
        premiere_annee_assujettie_reglee(&i, &[an(2025, E, Q), an(2024, E, Q)]),
        Some(2024),
        "une année partiellement couverte compte"
    );
}

#[test]
fn premiere_annee_la_premiere_reglee_non_couverte() {
    let i = vec![ins(1, d(2025, 1, 1), None)];
    assert_eq!(
        premiere_annee_assujettie_reglee(&i, &[an(2023, E, Q), an(2025, T, S)]),
        Some(2025)
    );
}

// ---------------------------------------------------------------------------
// Story 85-4a (AC-11, C-4a-14) — numéro TVA d'un contact
// ---------------------------------------------------------------------------

#[test]
fn numero_tva_d_un_contact_suisse_normalise_et_controle() {
    for saisi in [
        "CHE-109.322.551",
        "che 109 322 551",
        "CHE-109.322.551 MWST",
        "CHE109322551TVA",
        "CHE-109.322.551 IVA",
    ] {
        assert_eq!(
            normaliser_numero_tva_contact(saisi).as_deref(),
            Ok("CHE109322551"),
            "{saisi}"
        );
    }
    // Chiffre de contrôle faux, forme fausse.
    for faux in ["CHE-109.322.552", "CHE-109.322", "CHEABC"] {
        let e = normaliser_numero_tva_contact(faux).expect_err(faux);
        assert_eq!(e, NumeroTvaContactInvalide::FormeSuisse, "{faux}");
        assert_eq!(e.as_str(), "swiss_format");
    }
}

#[test]
fn numero_tva_d_un_contact_etranger_libre_de_2_a_20() {
    assert_eq!(
        normaliser_numero_tva_contact("fr 12.345-678 901").as_deref(),
        Ok("FR12345678901")
    );
    assert_eq!(normaliser_numero_tva_contact("DE").as_deref(), Ok("DE"));
    use NumeroTvaContactInvalide::{FormeEtrangere, FormeSuisse};
    for (faux, attendu) in [
        ("D", FormeEtrangere),
        (&"A".repeat(21), FormeEtrangere),
        ("ATU/123", FormeEtrangere),
        // Le préfixe se lit après le nettoyage : « c h e » est un numéro suisse.
        (" c h e ", FormeSuisse),
    ] {
        assert_eq!(normaliser_numero_tva_contact(faux), Err(attendu), "{faux}");
    }
    assert_eq!(
        NumeroTvaContactInvalide::FormeEtrangere.as_str(),
        "foreign_format"
    );
    assert_eq!(
        normaliser_numero_tva_contact(&"A".repeat(20)).as_deref(),
        Ok("AAAAAAAAAAAAAAAAAAAA")
    );
    assert!(normaliser_numero_tva_contact("ATU/123").is_err());
}

#[test]
fn la_regle_etrangere_extraite_n_a_pas_change_pour_l_inscription() {
    let de: Juridiction = "DE".parse().unwrap();
    // Rognage et majuscules seulement : un espace interne reste refusé.
    assert_eq!(
        valider_champs_inscription(de, d(2024, 1, 1), None, " de123456789 ").as_deref(),
        Ok("DE123456789")
    );
    assert!(valider_champs_inscription(de, d(2024, 1, 1), None, "DE 123").is_err());
}

/// 87-8, T-1 (AC-1) : les deux motifs et « assujetti », TVA nulle ou non.
#[test]
fn statut_a_confirmer_selon_le_motif_et_la_tva() {
    let non = |motif| StatutTva::NonAssujetti { motif };
    let assujetti = StatutTva::Assujetti {
        inscription: ins(1, d(2000, 1, 1), None),
        reglage: an(2027, E, Q),
    };
    let (hors, annee) = (
        MotifNonAssujetti::HorsInscription,
        MotifNonAssujetti::AnneeNonReglee,
    );
    for (statut, tva, attendu) in [
        (non(hors), 0, None),
        (non(hors), 1, Some(hors)),
        (non(annee), 0, Some(annee)),
        (non(annee), 1, Some(annee)),
        (assujetti.clone(), 0, None),
        (assujetti, 1, None),
    ] {
        assert_eq!(
            statut_a_confirmer(&statut, Decimal::new(tva, 2)),
            attendu,
            "{statut:?}, {tva}"
        );
    }
}
