//! Tests de [`premier_refus_de_fond`] : sa table de vérité, et sa concordance
//! avec [`controler_lignes`](super::super::controler_lignes) sur les rangs 2 à 4.
//! Fixtures fictives.

use std::collections::{HashMap, HashSet};

use super::super::{CodeRefusTva, LigneACoder, TauxALaDate, controler_lignes};
use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_codes::MethodSet;
use crate::accounting::vat_form::CHIFFRE_EXCLUES;
use crate::accounting::vat_settings::{Inscription, ReglageAnnee, VatPeriodicity};
use crate::chart_of_accounts::AccountType;
use chrono::NaiveDate;
use rust_decimal_macros::dec;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: Some(1),
            du: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2026,
            method,
            periodicity: VatPeriodicity::HalfYearly,
            consideration,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

/// Tous les statuts jugés : les deux motifs de non-assujettissement, puis les
/// trois méthodes, la TDFN et le taux forfaitaire dans les deux modes.
fn statuts() -> Vec<(&'static str, StatutTva)> {
    vec![
        (
            "hors inscription",
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::HorsInscription,
            },
        ),
        (
            "année non réglée",
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::AnneeNonReglee,
            },
        ),
        (
            "effective convenue",
            assujetti(VatMethod::Effective, VatConsideration::Agreed),
        ),
        (
            "effective reçue",
            assujetti(VatMethod::Effective, VatConsideration::Received),
        ),
        (
            "TDFN convenue",
            assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed),
        ),
        (
            "TDFN reçue",
            assujetti(VatMethod::NetTaxRate, VatConsideration::Received),
        ),
        (
            "forfait convenu",
            assujetti(VatMethod::FlatRate, VatConsideration::Agreed),
        ),
        (
            "forfait reçu",
            assujetti(VatMethod::FlatRate, VatConsideration::Received),
        ),
    ]
}

/// Les formes de code jugées, lues par le genre, la catégorie et le chiffre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Forme {
    /// Vente imposable : `sale`, catégorie, sans chiffre.
    Imposable,
    /// Vente à option : `sale`, catégorie, chiffre 205.
    Option,
    /// Prestation exclue : `sale`, sans catégorie, chiffre 230.
    Exclue,
    /// Hors champ : `outside`, sans catégorie ni chiffre.
    HorsChamp,
}

const FORMES: [Forme; 4] = [
    Forme::Imposable,
    Forme::Option,
    Forme::Exclue,
    Forme::HorsChamp,
];

const METHODES: [(&str, MethodSet); 4] = [
    ("effective seule", MethodSet::EFFECTIVE),
    (
        "TDFN seule",
        MethodSet {
            effective: false,
            net_tax_rate: true,
            flat_rate: false,
        },
    ),
    (
        "forfait seul",
        MethodSet {
            effective: false,
            net_tax_rate: false,
            flat_rate: true,
        },
    ),
    ("les trois", MethodSet::ALL),
];

fn code(forme: Forme, methods: MethodSet, active: bool) -> CodeLu {
    let (kind, cat, form_box) = match forme {
        Forme::Imposable => (VatCodeKind::Sale, Some("normal"), None),
        Forme::Option => (VatCodeKind::Sale, Some("normal"), Some(CHIFFRE_OPTION)),
        Forme::Exclue => (VatCodeKind::Sale, None, Some(CHIFFRE_EXCLUES)),
        Forme::HorsChamp => (VatCodeKind::Outside, None, None),
    };
    CodeLu {
        kind,
        jurisdiction: Juridiction::CH,
        rate_category: cat.map(str::to_string),
        methods,
        active,
        deductible_pct: dec!(100),
        form_box,
        reverse_charge: false,
    }
}

/// L'oracle de la table de vérité, écrit règle par règle et indépendamment de
/// la fonction jugée : ce que la conception et la relecture C8 attendent.
fn attendu(
    forme: Forme,
    methods: MethodSet,
    active: bool,
    activite: bool,
    st: &StatutTva,
) -> Option<RefusDeCodeDeVente> {
    use RaisonHorsMethode as R;
    use RefusDeCodeDeVente as X;
    if !active {
        return Some(X::Inactif);
    }
    let imposable = matches!(forme, Forme::Imposable | Forme::Option);
    let (method, consideration) = match st {
        StatutTva::NonAssujetti { motif } => {
            return imposable.then_some(X::NonAssujetti(*motif));
        }
        StatutTva::Assujetti { reglage, .. } => (reglage.method, reglage.consideration),
    };
    if !methods.contains(method) {
        return Some(X::HorsMethode(R::MethodesDuCode));
    }
    let en_tdfn = method == VatMethod::NetTaxRate;
    let au_forfait = method == VatMethod::FlatRate;
    // Activité : en TDFN et au forfait, en contre-prestations convenues
    // seulement, comme dans l'Epic 86.
    let convenu = consideration == VatConsideration::Agreed;
    if (en_tdfn || au_forfait) && convenu && forme == Forme::Imposable && !activite {
        return Some(X::HorsMethode(R::ActiviteManquante));
    }
    // Option : art. 77 al. 3 OTVA (TDFN) et art. 97 al. 3 OTVA (forfait).
    if (en_tdfn || au_forfait) && forme == Forme::Option {
        return Some(X::HorsMethode(R::OptionNonAdmise));
    }
    None
}

// ---------------------------------------------------------------------------
// Table de vérité
// ---------------------------------------------------------------------------

/// Chaque combinaison : actif ou non, huit statuts (deux motifs de non
/// assujettissement, trois méthodes, chacune convenue et reçue), quatre formes
/// de code, quatre jeux de méthodes, activité ou non — 2 × 8 × 4 × 4 × 2 = 512
/// cas.
#[test]
fn table_de_verite_de_premier_refus_de_fond() {
    let mut cas = 0;
    let mut vus: HashSet<String> = HashSet::new();
    for active in [true, false] {
        for (nom_st, st) in statuts() {
            for forme in FORMES {
                for (nom_m, methods) in METHODES {
                    for activite in [false, true] {
                        let c = code(forme, methods, active);
                        let rendu = premier_refus_de_fond(&c, activite, &st);
                        let voulu = attendu(forme, methods, active, activite, &st);
                        assert_eq!(
                            rendu, voulu,
                            "actif={active}, {nom_st}, {forme:?}, méthodes {nom_m}, activité={activite}"
                        );
                        vus.insert(format!("{rendu:?}"));
                        cas += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cas, 512);
    // Chaque issue est atteinte : la table n'est pas muette sur un bras.
    for issue in [
        "None",
        "Some(Inactif)",
        "Some(NonAssujetti(HorsInscription))",
        "Some(NonAssujetti(AnneeNonReglee))",
        "Some(HorsMethode(MethodesDuCode))",
        "Some(HorsMethode(OptionNonAdmise))",
        "Some(HorsMethode(ActiviteManquante))",
    ] {
        assert!(vus.contains(issue), "issue jamais atteinte : {issue}");
    }
}

/// Avant le raccord à l'Epic 86, l'appelant passe `a_une_activite = true` :
/// aucun cas de la table, TDFN et forfait compris, ne rend alors
/// `ActiviteManquante`.
#[test]
fn avec_activite_vraie_aucune_activite_manquante() {
    let mut en_tdfn = 0;
    let mut au_forfait = 0;
    for active in [true, false] {
        for (nom_st, st) in statuts() {
            for forme in FORMES {
                for (nom_m, methods) in METHODES {
                    let rendu = premier_refus_de_fond(&code(forme, methods, active), true, &st);
                    assert_ne!(
                        rendu,
                        Some(RefusDeCodeDeVente::HorsMethode(
                            RaisonHorsMethode::ActiviteManquante
                        )),
                        "actif={active}, {nom_st}, {forme:?}, méthodes {nom_m}"
                    );
                    if nom_st.starts_with("TDFN") {
                        en_tdfn += 1;
                    }
                    if nom_st.starts_with("forfait") {
                        au_forfait += 1;
                    }
                }
            }
        }
    }
    // Anti-muet : la TDFN et le forfait sont bien parcourus (chacun deux modes
    // × 2 × 4 × 4).
    assert_eq!(en_tdfn, 64);
    assert_eq!(au_forfait, 64);
}

/// Les cas nommés de la relecture C8, écrits en clair à côté de l'oracle.
#[test]
fn cas_nommes_de_l_option_et_de_l_activite() {
    let tdfn = assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed);
    let tdfn_recue = assujetti(VatMethod::NetTaxRate, VatConsideration::Received);
    let forfait = assujetti(VatMethod::FlatRate, VatConsideration::Agreed);
    let forfait_recu = assujetti(VatMethod::FlatRate, VatConsideration::Received);
    let effective = assujetti(VatMethod::Effective, VatConsideration::Agreed);
    let option = code(Forme::Option, MethodSet::ALL, true);
    let hors = |r| Some(RefusDeCodeDeVente::HorsMethode(r));
    // L'option du jeu d'avant l'Epic 86 (les trois méthodes) : refusée en TDFN,
    // dans les deux modes, même avec une activité.
    assert_eq!(
        premier_refus_de_fond(&option, true, &tdfn),
        hors(RaisonHorsMethode::OptionNonAdmise)
    );
    assert_eq!(
        premier_refus_de_fond(&option, false, &tdfn_recue),
        hors(RaisonHorsMethode::OptionNonAdmise)
    );
    // De même au taux forfaitaire (art. 97 al. 3 OTVA), dans les deux modes ;
    // la méthode effective l'admet.
    assert_eq!(
        premier_refus_de_fond(&option, true, &forfait),
        hors(RaisonHorsMethode::OptionNonAdmise)
    );
    assert_eq!(
        premier_refus_de_fond(&option, false, &forfait_recu),
        hors(RaisonHorsMethode::OptionNonAdmise)
    );
    assert_eq!(premier_refus_de_fond(&option, false, &effective), None);
    // L'option du jeu de l'Epic 86 (méthode effective seule) : rang 4 ordinaire.
    let option_corrigee = code(Forme::Option, MethodSet::EFFECTIVE, true);
    assert_eq!(
        premier_refus_de_fond(&option_corrigee, true, &tdfn),
        hors(RaisonHorsMethode::MethodesDuCode)
    );
    // Une vente imposable élargie à la TDFN ou au forfait : refusée sans
    // activité, en convenu seulement, comme dans l'Epic 86 ; en reçu, rien.
    let imposable = code(Forme::Imposable, MethodSet::ALL, true);
    assert_eq!(
        premier_refus_de_fond(&imposable, false, &tdfn),
        hors(RaisonHorsMethode::ActiviteManquante)
    );
    assert_eq!(premier_refus_de_fond(&imposable, true, &tdfn), None);
    assert_eq!(
        premier_refus_de_fond(&imposable, false, &forfait),
        hors(RaisonHorsMethode::ActiviteManquante)
    );
    assert_eq!(
        premier_refus_de_fond(&imposable, false, &forfait_recu),
        None
    );
    assert_eq!(premier_refus_de_fond(&imposable, false, &tdfn_recue), None);
    assert_eq!(premier_refus_de_fond(&imposable, true, &forfait), None);
    // La prestation exclue (230) passe partout où ses méthodes le permettent.
    let exclue = code(Forme::Exclue, MethodSet::ALL, true);
    for (nom, st) in statuts() {
        assert_eq!(premier_refus_de_fond(&exclue, false, &st), None, "{nom}");
    }
}

#[test]
fn reason_et_code_de_l_api() {
    assert_eq!(RaisonHorsMethode::MethodesDuCode.reason(), None);
    assert_eq!(
        RaisonHorsMethode::OptionNonAdmise.reason(),
        Some("option_not_allowed")
    );
    assert_eq!(
        RaisonHorsMethode::ActiviteManquante.reason(),
        Some("activity_missing")
    );
    let motif = MotifNonAssujetti::AnneeNonReglee;
    assert_eq!(
        RefusDeCodeDeVente::Inactif.code(),
        CodeRefusTva::CodeInactive
    );
    assert_eq!(
        RefusDeCodeDeVente::NonAssujetti(motif).code(),
        CodeRefusTva::NotRegistered
    );
    assert_eq!(
        RefusDeCodeDeVente::NonAssujetti(motif).motif_non_assujetti(),
        Some(motif)
    );
    for r in [
        RaisonHorsMethode::MethodesDuCode,
        RaisonHorsMethode::OptionNonAdmise,
        RaisonHorsMethode::ActiviteManquante,
    ] {
        let x = RefusDeCodeDeVente::HorsMethode(r);
        assert_eq!(x.code(), CodeRefusTva::NotValidForMethod);
        assert_eq!(x.motif_non_assujetti(), None);
    }
    assert_eq!(RefusDeCodeDeVente::Inactif.motif_non_assujetti(), None);
}

// ---------------------------------------------------------------------------
// Concordance avec `controler_lignes`, rangs 2 à 4
// ---------------------------------------------------------------------------

const ID: i64 = 7;

/// Le refus des rangs 2 à 4 que `controler_lignes` rend pour une ligne de base
/// de vente portant `c`, au crédit d'un compte de produit ; `None` si elle n'en
/// rend aucun de ces rangs.
fn rangs_2_a_4_de_controler_lignes(
    c: &CodeLu,
    st: &StatutTva,
    deja_porte: bool,
) -> Option<(CodeRefusTva, Option<MotifNonAssujetti>)> {
    let ligne = LigneACoder {
        rang: 1,
        debit: dec!(0),
        credit: dec!(100),
        vat: Some(LineVat {
            code_id: ID,
            role: VatLineRole::Base,
            group: 1,
            base_amount: None,
        }),
        role: None,
        account_type: AccountType::Revenue,
    };
    let codes = HashMap::from([(ID, c.clone())]);
    let avant: HashSet<i64> = if deja_porte {
        HashSet::from([ID])
    } else {
        HashSet::new()
    };
    match controler_lignes(&[ligne], st, &codes, &avant, &TauxALaDate::new()) {
        Ok(_) => None,
        Err(r) => {
            assert_eq!(r.ligne, 1);
            matches!(
                r.code,
                CodeRefusTva::CodeInactive
                    | CodeRefusTva::NotRegistered
                    | CodeRefusTva::NotValidForMethod
            )
            .then_some((r.code, r.motif_non_assujetti))
        }
    }
}

/// Sur le jeu commun (actif ou non, huit statuts, quatre formes, quatre jeux de
/// méthodes) : mêmes refus des rangs 2 à 4, dans le même ordre. Seul le « 3
/// bis » (absent de `controler_lignes`) les sépare, et il est compté.
///
/// Cette concordance est **verte par construction** : les deux côtés passent
/// par le même helper (`refus_de_fond_du_code`). Elle ne prouve donc pas la
/// justesse des rangs ; la garantie vient de l'oracle `attendu` de la table de
/// vérité, des tests existants de `controler_lignes` et de la mutation m7 (qui
/// retire l'appel du helper dans `refus_de_ligne`).
#[test]
fn concordance_avec_controler_lignes_sur_les_rangs_2_a_4() {
    let mut cas = 0;
    let mut trois_bis = 0;
    let mut refuses = 0;
    for active in [true, false] {
        for (nom_st, st) in statuts() {
            for forme in FORMES {
                for (nom_m, methods) in METHODES {
                    let c = code(forme, methods, active);
                    let ctx = format!("actif={active}, {nom_st}, {forme:?}, méthodes {nom_m}");
                    let lignes = rangs_2_a_4_de_controler_lignes(&c, &st, false);
                    // `a_une_activite` vrai : seule l'option reste au « 3 bis ».
                    let vente = premier_refus_de_fond(&c, true, &st);
                    match vente {
                        Some(RefusDeCodeDeVente::HorsMethode(
                            RaisonHorsMethode::OptionNonAdmise
                            | RaisonHorsMethode::ActiviteManquante,
                        )) => {
                            assert_eq!(lignes, None, "{ctx}");
                            trois_bis += 1;
                        }
                        _ => {
                            let vente = vente.map(|r| (r.code(), r.motif_non_assujetti()));
                            assert_eq!(lignes, vente, "{ctx}");
                            if vente.is_some() {
                                refuses += 1;
                            }
                        }
                    }
                    cas += 1;
                }
            }
        }
    }
    assert_eq!(cas, 256);
    assert!(trois_bis > 0 && refuses > 0);
}

/// L'exception « code déjà porté » de `controler_lignes` (rang 2, C-4-15) :
/// un code inactif déjà porté s'y juge comme le même code actif chez
/// `premier_refus_de_fond`, qui, lui, n'a pas d'exception.
#[test]
fn le_code_deja_porte_seule_exception_de_controler_lignes() {
    for (nom_st, st) in statuts() {
        for forme in FORMES {
            for (nom_m, methods) in METHODES {
                let inactif = code(forme, methods, false);
                let actif = code(forme, methods, true);
                let ctx = format!("{nom_st}, {forme:?}, méthodes {nom_m}");
                assert_eq!(
                    premier_refus_de_fond(&inactif, true, &st),
                    Some(RefusDeCodeDeVente::Inactif),
                    "{ctx}"
                );
                let lignes = rangs_2_a_4_de_controler_lignes(&inactif, &st, true);
                let vente = match premier_refus_de_fond(&actif, true, &st) {
                    Some(RefusDeCodeDeVente::HorsMethode(RaisonHorsMethode::OptionNonAdmise)) => {
                        None
                    }
                    r => r.map(|r| (r.code(), r.motif_non_assujetti())),
                };
                assert_eq!(lignes, vente, "{ctx}");
            }
        }
    }
}
