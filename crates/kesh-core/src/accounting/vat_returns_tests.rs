//! Tests des décomptes déposés (Story 84-1, AC-5) : genres et statuts,
//! transitions, refus de création et de réouverture, instantané et ses deux
//! conversions, fidélité sur le générateur déterministe du formulaire.
//! Fixtures fictives ; codes construits par genre, chiffre, catégorie et
//! juridiction, jamais par nom.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_codes::VatCodeKind;
use crate::accounting::vat_form::{
    CHIFFRE_AVOIR, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE, CHIFFRE_DEDUCTIONS, CHIFFRE_IMPOT_DU,
    CHIFFRES_DU_FORMULAIRE, EntreeFormulaire, PeriodeCalendaire, calculer_formulaire,
};
use crate::accounting::vat_form_generateur::{
    JEUX_DES_PROPRIETES, code_de_fixture, historique_suisse, ligne_de_fixture, reglage_effectif,
    taux_des_lignes, tirer_entree,
};
use crate::accounting::vat_settings::Inscription;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn entete() -> EnteteFige {
    EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: Some("Divers".into()),
    }
}

/// Le texte de la migration, lu pour la garde d'alignement Rust ↔ SQL.
const MIGRATION: &str = include_str!("../../../kesh-db/migrations/20261211000001_vat_returns.sql");

/// Les valeurs entre quotes du `CHECK` nommé `contrainte` de la migration.
fn valeurs_du_check(contrainte: &str) -> Vec<String> {
    let debut = MIGRATION
        .find(&format!("CONSTRAINT {contrainte} CHECK"))
        .unwrap_or_else(|| panic!("CHECK {contrainte} absent"));
    let reste = &MIGRATION[debut..];
    let fin = reste.find("))").expect("fin du CHECK");
    reste[..fin]
        .split('\'')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

// ---------------------------------------------------------------------------
// AC-5.1 — genres et statuts
// ---------------------------------------------------------------------------

#[test]
fn genres_et_statuts_font_l_aller_retour_par_leur_texte() {
    for k in VatReturnKind::ALL {
        assert_eq!(k.as_str().parse::<VatReturnKind>().unwrap(), k);
        assert_eq!(k.to_string(), k.as_str());
    }
    for s in VatReturnStatus::ALL {
        assert_eq!(s.as_str().parse::<VatReturnStatus>().unwrap(), s);
    }
    // Lecture à l'octet, comme le CHECK BINARY.
    assert!("Filed".parse::<VatReturnStatus>().is_err());
    assert!("INITIAL".parse::<VatReturnKind>().is_err());
    assert!("inconnu".parse::<VatReturnStatus>().is_err());
}

#[test]
fn les_jetons_rust_sont_ceux_des_check_de_la_migration() {
    let kinds = valeurs_du_check("chk_vat_returns_kind");
    let attendus: Vec<String> = VatReturnKind::ALL
        .iter()
        .map(|k| k.as_str().into())
        .collect();
    assert_eq!(kinds, attendus, "CHECK de kind ≠ VatReturnKind::ALL");
    let statuts = valeurs_du_check("chk_vat_returns_status");
    let attendus: Vec<String> = VatReturnStatus::ALL
        .iter()
        .map(|s| s.as_str().into())
        .collect();
    assert_eq!(statuts, attendus, "CHECK de status ≠ VatReturnStatus::ALL");
    let roles = valeurs_du_check("chk_vat_return_lines_vat_role");
    let attendus: Vec<String> = VatLineRole::ALL.iter().map(|r| r.as_str().into()).collect();
    assert_eq!(roles, attendus);
}

// ---------------------------------------------------------------------------
// AC-5.2 — transitions
// ---------------------------------------------------------------------------

#[test]
fn exactement_quatre_transitions_sur_seize_couples() {
    use VatReturnStatus::*;
    let vraies = [
        (Draft, Filed),
        (Filed, Reopened),
        (Reopened, Superseded),
        (Reopened, Filed),
    ];
    let mut n = 0;
    for de in VatReturnStatus::ALL {
        for vers in VatReturnStatus::ALL {
            let attendu = vraies.contains(&(de, vers));
            assert_eq!(de.peut_passer_a(vers), attendu, "{de} → {vers}");
            n += usize::from(attendu);
        }
    }
    assert_eq!(n, 4);
    assert!(!Filed.peut_passer_a(Draft));
    assert!(!Superseded.peut_passer_a(Filed));
    assert!(!Superseded.peut_passer_a(Reopened));
}

#[test]
fn seul_le_brouillon_est_supprimable() {
    for s in VatReturnStatus::ALL {
        assert_eq!(s.est_supprimable(), s == VatReturnStatus::Draft, "{s}");
    }
}

// ---------------------------------------------------------------------------
// AC-5.3 — création
// ---------------------------------------------------------------------------

fn demande(
    kind: VatReturnKind,
    period: u32,
    remplacee: Option<VersionRemplacee>,
) -> DemandeCreation {
    DemandeCreation {
        kind,
        year: 2026,
        period,
        remplacee,
    }
}

fn existante(id: i64, status: VatReturnStatus, revision: i32) -> VersionExistante {
    VersionExistante {
        id,
        status,
        revision,
    }
}

fn rouverte(id: i64, revision: i32) -> VersionRemplacee {
    VersionRemplacee {
        id,
        status: VatReturnStatus::Reopened,
        kind: VatReturnKind::Initial,
        year: 2026,
        period: 1,
        revision,
    }
}

#[test]
fn creation_admise_pour_chaque_genre() {
    use VatReturnKind::*;
    assert_eq!(controler_creation(&demande(Initial, 1, None), &[]), Ok(1));
    assert_eq!(controler_creation(&demande(Annual, 0, None), &[]), Ok(1));
    let existants = [existante(7, VatReturnStatus::Reopened, 2)];
    assert_eq!(
        controler_creation(&demande(Correction, 1, Some(rouverte(7, 2))), &existants),
        Ok(3)
    );
}

#[test]
fn refus_du_genre_incompatible() {
    use VatReturnKind::*;
    for (kind, period) in [(Annual, 3), (Initial, 0), (Correction, 0)] {
        assert_eq!(
            controler_creation(&demande(kind, period, None), &[]),
            Err(RefusDecompte::GenreIncompatible),
            "{kind} en période {period}"
        );
    }
    assert_eq!(
        RefusDecompte::GenreIncompatible.as_str(),
        "VAT_RETURN_KIND_MISMATCH"
    );
}

#[test]
fn refus_deja_depose_rend_la_plus_haute_revision() {
    use VatReturnStatus::*;
    for s in [Filed, Reopened, Superseded] {
        let r = controler_creation(
            &demande(VatReturnKind::Initial, 1, None),
            &[existante(4, s, 1)],
        );
        assert_eq!(
            r,
            Err(RefusDecompte::DejaDepose {
                existing_id: 4,
                status: s,
                revision: 1
            })
        );
    }
    let existants = [
        existante(4, Superseded, 1),
        existante(9, Filed, 2),
        existante(11, Draft, 3),
    ];
    assert_eq!(
        controler_creation(&demande(VatReturnKind::Initial, 1, None), &existants),
        Err(RefusDecompte::DejaDepose {
            existing_id: 9,
            status: Filed,
            revision: 2
        })
    );
    // Concordance déjà déposée.
    assert!(matches!(
        controler_creation(
            &demande(VatReturnKind::Annual, 0, None),
            &[existante(3, Filed, 1)]
        ),
        Err(RefusDecompte::DejaDepose { existing_id: 3, .. })
    ));
    assert_eq!(
        RefusDecompte::DejaDepose {
            existing_id: 1,
            status: Filed,
            revision: 1
        }
        .as_str(),
        "VAT_RETURN_ALREADY_FILED"
    );
}

#[test]
fn refus_non_corrigeable() {
    use VatReturnStatus::*;
    assert_eq!(
        controler_creation(&demande(VatReturnKind::Correction, 1, None), &[]),
        Err(RefusDecompte::NonCorrigeable {
            status: None,
            kind: None,
            revision: None
        })
    );
    for s in [Draft, Filed, Superseded] {
        let r = VersionRemplacee {
            status: s,
            ..rouverte(5, 1)
        };
        assert_eq!(
            controler_creation(&demande(VatReturnKind::Correction, 1, Some(r)), &[]),
            Err(RefusDecompte::NonCorrigeable {
                status: Some(s),
                kind: Some(VatReturnKind::Initial),
                revision: Some(1)
            })
        );
    }
    assert_eq!(
        RefusDecompte::NonCorrigeable {
            status: None,
            kind: None,
            revision: None
        }
        .as_str(),
        "VAT_RETURN_NOT_CORRECTABLE"
    );
}

#[test]
fn refus_periode_differente() {
    for r in [
        VersionRemplacee {
            year: 2025,
            ..rouverte(5, 1)
        },
        VersionRemplacee {
            period: 2,
            ..rouverte(5, 1)
        },
        VersionRemplacee {
            kind: VatReturnKind::Annual,
            ..rouverte(5, 1)
        },
    ] {
        assert_eq!(
            controler_creation(&demande(VatReturnKind::Correction, 1, Some(r)), &[]),
            Err(RefusDecompte::PeriodeDifferente),
            "{r:?}"
        );
    }
    assert_eq!(
        RefusDecompte::PeriodeDifferente.as_str(),
        "VAT_RETURN_PERIOD_MISMATCH"
    );
}

#[test]
fn refus_brouillon_existant() {
    use VatReturnStatus::*;
    assert_eq!(
        controler_creation(
            &demande(VatReturnKind::Initial, 1, None),
            &[existante(8, Draft, 1)]
        ),
        Err(RefusDecompte::BrouillonExistant { existing_id: 8 })
    );
    let existants = [existante(7, Reopened, 1), existante(8, Draft, 2)];
    assert_eq!(
        controler_creation(
            &demande(VatReturnKind::Correction, 1, Some(rouverte(7, 1))),
            &existants
        ),
        Err(RefusDecompte::BrouillonExistant { existing_id: 8 })
    );
    assert_eq!(
        RefusDecompte::BrouillonExistant { existing_id: 8 }.as_str(),
        "VAT_RETURN_DRAFT_EXISTS"
    );
}

#[test]
fn l_ordre_des_refus_simultanes_est_tenu() {
    use VatReturnStatus::*;
    // Genre avant tout : `annual` en période 1 avec une version déposée.
    assert_eq!(
        controler_creation(
            &demande(VatReturnKind::Annual, 1, None),
            &[existante(1, Filed, 1)]
        ),
        Err(RefusDecompte::GenreIncompatible)
    );
    // Déjà déposé avant brouillon existant (84-4a) : `initial` sur une période
    // rouverte qui porte déjà un brouillon rectificatif.
    let existants = [existante(1, Reopened, 1), existante(2, Draft, 2)];
    assert!(matches!(
        controler_creation(&demande(VatReturnKind::Initial, 1, None), &existants),
        Err(RefusDecompte::DejaDepose { existing_id: 1, .. })
    ));
    // Non corrigeable avant période différente.
    let r = VersionRemplacee {
        status: Filed,
        period: 2,
        ..rouverte(5, 1)
    };
    assert!(matches!(
        controler_creation(&demande(VatReturnKind::Correction, 1, Some(r)), &[]),
        Err(RefusDecompte::NonCorrigeable { .. })
    ));
    // Période différente avant brouillon existant.
    let r = VersionRemplacee {
        period: 2,
        ..rouverte(5, 1)
    };
    assert_eq!(
        controler_creation(
            &demande(VatReturnKind::Correction, 1, Some(r)),
            &[existante(8, Draft, 1)]
        ),
        Err(RefusDecompte::PeriodeDifferente)
    );
}

// ---------------------------------------------------------------------------
// AC-5.3 bis — réouverture et codes des transitions
// ---------------------------------------------------------------------------

#[test]
fn reouverture_sur_les_douze_couples() {
    let mut admis = 0;
    for s in VatReturnStatus::ALL {
        for k in VatReturnKind::ALL {
            let r = controler_reouverture(s, k);
            let attendu = s == VatReturnStatus::Filed && k != VatReturnKind::Annual;
            if attendu {
                assert_eq!(r, Ok(()), "{s} {k}");
                admis += 1;
            } else {
                assert_eq!(
                    r,
                    Err(RefusDecompte::NonRouvrable { status: s, kind: k }),
                    "{s} {k}"
                );
            }
        }
    }
    assert_eq!(admis, 2);
}

#[test]
fn codes_des_refus_de_transition() {
    assert_eq!(
        RefusDecompte::Immuable {
            status: VatReturnStatus::Filed
        }
        .as_str(),
        "VAT_RETURN_IMMUTABLE"
    );
    assert_eq!(
        RefusDecompte::NonRouvrable {
            status: VatReturnStatus::Draft,
            kind: VatReturnKind::Initial
        }
        .as_str(),
        "VAT_RETURN_NOT_REOPENABLE"
    );
    assert_eq!(
        RefusDecompte::MotifRequis.as_str(),
        "VAT_RETURN_REOPEN_REASON_REQUIRED"
    );
}

// ---------------------------------------------------------------------------
// AC-5.4 à AC-5.7 — instantané et fidélité
// ---------------------------------------------------------------------------

/// Retire les lignes du formulaire (la conversion retour ne les rend pas).
fn sans_lignes(f: &FormulaireTva) -> FormulaireTva {
    FormulaireTva {
        lines: Vec::new(),
        ..f.clone()
    }
}

/// Une entrée écrite : une vente dont la base porte deux lignes de TVA de taux
/// différents dans le même groupe, un achat, une base d'achat sans
/// contribution, et une ligne d'un code étranger.
fn entree_ecrite() -> EntreeFormulaire {
    let ch = Juridiction::CH;
    let vente_normale = code_de_fixture(1, VatCodeKind::Sale, None, Some("normal"), ch);
    let vente_reduite = code_de_fixture(2, VatCodeKind::Sale, None, Some("reduced"), ch);
    let achat = code_de_fixture(3, VatCodeKind::Purchase, Some(400), Some("normal"), ch);
    let etranger = code_de_fixture(
        4,
        VatCodeKind::Sale,
        None,
        Some("normal"),
        crate::accounting::vat_form_generateur::juridiction_etrangere(),
    );
    let codes: HashMap<i64, CodeDuFormulaire> = [vente_normale, vente_reduite, achat, etranger]
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let j = d(2024, 2, 10);
    let lignes = vec![
        ligne_de_fixture(1, 1, j, 1, VatLineRole::Base, 1, dec!(0), dec!(1000)),
        ligne_de_fixture(2, 1, j, 1, VatLineRole::Tax, 1, dec!(0), dec!(81)),
        ligne_de_fixture(3, 1, j, 2, VatLineRole::Tax, 1, dec!(0), dec!(26)),
        ligne_de_fixture(4, 2, j, 3, VatLineRole::Base, 1, dec!(500), dec!(0)),
        ligne_de_fixture(5, 2, j, 3, VatLineRole::Tax, 1, dec!(40.5), dec!(0)),
        ligne_de_fixture(6, 3, j, 4, VatLineRole::Base, 1, dec!(0), dec!(300)),
    ];
    let taux = taux_des_lignes(&lignes, &codes);
    EntreeFormulaire {
        reglage: reglage_effectif(2024),
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(2024, 1, 1),
            au: d(2024, 3, 31),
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
        aujourd_hui: d(2026, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    }
}

/// Une entrée minimale : une seule base d'achat (sans contribution admise).
fn entree_base_d_achat_seule() -> EntreeFormulaire {
    let mut e = entree_ecrite();
    e.lignes.retain(|l| l.line_id == 4);
    e.taux = taux_des_lignes(&e.lignes, &e.codes);
    e
}

/// Une entrée vide : aucune ligne.
fn entree_vide() -> EntreeFormulaire {
    let mut e = entree_ecrite();
    e.lignes.clear();
    e.taux.clear();
    e
}

fn entrees_de_fidelite() -> Vec<EntreeFormulaire> {
    let mut v = vec![entree_ecrite(), entree_base_d_achat_seule(), entree_vide()];
    v.extend((0..JEUX_DES_PROPRIETES / 10).map(tirer_entree));
    v
}

#[test]
fn aller_retour_rend_le_formulaire_sans_ses_lignes_et_l_entete() {
    for e in entrees_de_fidelite() {
        let f = calculer_formulaire(&e);
        let (i, _) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
        assert_eq!(formulaire_de_l_instantane(&i), sans_lignes(&f));
        assert_eq!(i.header, entete());
        assert_eq!(i.format, FORMAT_INSTANTANE);
    }
}

#[test]
fn json_relu_rend_l_egalite_et_les_montants_sans_perte() {
    for e in entrees_de_fidelite().into_iter().take(60) {
        let f = calculer_formulaire(&e);
        let (i, lignes) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
        assert_eq!(InstantaneDecompte::depuis_json(&i.vers_json()).unwrap(), i);
        let texte = serde_json::to_string(&lignes).unwrap();
        let relues: Vec<LigneInstantanee> = serde_json::from_str(&texte).unwrap();
        assert_eq!(relues, lignes);
    }
    let mut i = instantane_du_formulaire(
        &calculer_formulaire(&entree_ecrite()),
        &entree_ecrite().codes,
        entete(),
    )
    .unwrap()
    .0;
    i.totals.payable = dec!(0.0001);
    i.totals.tax_due = dec!(12345678901234.5678);
    let json = i.vers_json();
    assert!(json.contains("\"0.0001\""), "{json}");
    assert!(json.contains("\"12345678901234.5678\""));
    let relu = InstantaneDecompte::depuis_json(&json).unwrap();
    assert_eq!(relu.totals.payable, dec!(0.0001));
    assert_eq!(relu.totals.tax_due, dec!(12345678901234.5678));
}

#[test]
fn un_format_inconnu_ou_un_code_inconnu_est_une_erreur() {
    let i = instantane_du_formulaire(
        &calculer_formulaire(&entree_ecrite()),
        &entree_ecrite().codes,
        entete(),
    )
    .unwrap()
    .0;
    let mut v: serde_json::Value = serde_json::from_str(&i.vers_json()).unwrap();
    v["format"] = serde_json::json!(2);
    assert!(matches!(
        InstantaneDecompte::depuis_json(&v.to_string()),
        Err(ErreurInstantane::Lecture(_))
    ));
    let mut v: serde_json::Value = serde_json::from_str(&i.vers_json()).unwrap();
    v["warnings"] = serde_json::json!([{ "code": "VAT_FORM_INCONNU", "blocking": false }]);
    assert!(InstantaneDecompte::depuis_json(&v.to_string()).is_err());
    let mut v: serde_json::Value = serde_json::from_str(&i.vers_json()).unwrap();
    v["method"] = serde_json::json!("Effective");
    assert!(InstantaneDecompte::depuis_json(&v.to_string()).is_err());
    let mut v: serde_json::Value = serde_json::from_str(&i.vers_json()).unwrap();
    v.as_object_mut().unwrap().remove("header");
    assert!(InstantaneDecompte::depuis_json(&v.to_string()).is_err());
    // Un champ inconnu (ajouté plus tard) n'empêche pas la relecture
    // (Story 84-5 : `annual` est désormais un champ connu, d'où un autre nom).
    let mut v: serde_json::Value = serde_json::from_str(&i.vers_json()).unwrap();
    v["champFutur"] = serde_json::json!({ "x": 1 });
    assert_eq!(InstantaneDecompte::depuis_json(&v.to_string()).unwrap(), i);
    // `annual` absent se relit `None` ; présent, il fait l'aller-retour.
    assert!(!i.vers_json().contains("\"annual\""));
    let mut a = i.clone();
    a.annual = Some(crate::accounting::vat_annual::BaseDeLaConcordance {
        basis: Vec::new(),
        reopened_periods: vec![2],
    });
    assert_eq!(InstantaneDecompte::depuis_json(&a.vers_json()).unwrap(), a);
}

#[test]
fn tous_les_codes_d_avertissement_font_l_aller_retour() {
    let mut i = instantane_du_formulaire(
        &calculer_formulaire(&entree_vide()),
        &entree_vide().codes,
        entete(),
    )
    .unwrap()
    .0;
    i.warnings = CodeAvertissementFormulaire::ALL
        .iter()
        .map(|c| AvertissementInstantane {
            code: *c,
            line_id: Some(1),
            category: None,
            date: None,
            chiffre: None,
            expected: None,
            found: None,
            activity_id: None,
            // Story 86-9 (C-9-19) : la raison se relit et se réécrit à l'octet.
            reason: (*c == CodeAvertissementFormulaire::LineNotServedByMethod)
                .then_some(RaisonLigneNonServie::SaleTaxLine),
            variant: None,
            origin: (*c == CodeAvertissementFormulaire::LineNotServedByMethod)
                .then_some(OrigineLigneNonServie::Reversal),
            remedy: (*c == CodeAvertissementFormulaire::LineNotServedByMethod)
                .then_some(RemedeLigneNonServie::None),
            entry_id: None,
            entry_number: None,
            amount: None,
            turnover_gap: (*c == CodeAvertissementFormulaire::LineNotServedByMethod)
                .then_some(dec!(-81.00)),
            obstacles: if *c == CodeAvertissementFormulaire::LineNotServedByMethod {
                vec![EmpechementLigneNonServie::InvoiceSettled]
            } else {
                Vec::new()
            },
            confirmation_required: *c == CodeAvertissementFormulaire::LineNotServedByMethod,
            blocking: c.est_bloquant(),
        })
        .collect();
    // Dix depuis la Story 85-8a1 (`VAT_FORM_PURCHASE_CODE_ON_REVENUE`), treize
    // depuis la Story 86-5a1.
    assert_eq!(i.warnings.len(), 13);
    let relu = InstantaneDecompte::depuis_json(&i.vers_json()).unwrap();
    assert_eq!(relu, i);
    let codes: Vec<_> = formulaire_de_l_instantane(&relu)
        .warnings
        .iter()
        .map(|w| w.code)
        .collect();
    assert_eq!(codes, CodeAvertissementFormulaire::ALL.to_vec());
}

#[test]
fn reproductibilite_des_chiffres_par_les_lignes() {
    let derives = [
        CHIFFRE_DEDUCTIONS,
        CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
        CHIFFRE_IMPOT_DU,
        CHIFFRE_AVOIR,
    ];
    for e in entrees_de_fidelite() {
        let f = calculer_formulaire(&e);
        let (i, lignes) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
        // Correctif #2168, AC-16 : le 235 de chaque trimestre (périodicité du
        // générateur) s'arrête à zéro, son excédent est porté au 200 ; les lignes
        // de l'instantané restent celles de chaque ligne.
        let mut par_trimestre: std::collections::BTreeMap<(i32, u32), Decimal> =
            std::collections::BTreeMap::new();
        for l in lignes
            .iter()
            .filter(|l| l.form_box == Some(235) && l.rate.is_none())
        {
            use chrono::Datelike;
            let t = (l.entry_date.year(), (l.entry_date.month() - 1) / 3);
            *par_trimestre.entry(t).or_default() += l.amount + l.base_amount;
        }
        let excedent: Decimal = par_trimestre
            .values()
            .map(|s| (-*s).max(Decimal::ZERO))
            .sum();
        for c in &i.figures {
            if derives.contains(&c.chiffre) {
                continue;
            }
            let somme: Decimal = lignes
                .iter()
                .filter(|l| l.form_box == Some(c.chiffre) && l.rate.is_none())
                .map(|l| l.amount + l.base_amount)
                .sum();
            let report = if c.chiffre == 200 || c.chiffre == 235 {
                excedent
            } else {
                Decimal::ZERO
            };
            assert_eq!(somme + report, c.amount, "chiffre {}", c.chiffre);
        }
        // Par (chiffre, taux, catégorie) : ventes et acquisitions.
        let mut cles: Vec<(u16, Decimal, String)> = lignes
            .iter()
            .filter_map(|l| {
                l.rate.map(|r| {
                    (
                        l.form_box.unwrap(),
                        r,
                        l.rate_category.clone().unwrap_or_default(),
                    )
                })
            })
            .collect();
        cles.sort();
        cles.dedup();
        let tables: Vec<&ParTauxInstantane> =
            i.supplies_per_rate.iter().chain(&i.acquisitions).collect();
        for (chiffre, rate, cat) in &cles {
            let (base, tax) = lignes
                .iter()
                .filter(|l| {
                    l.form_box == Some(*chiffre)
                        && l.rate == Some(*rate)
                        && l.rate_category.clone().unwrap_or_default() == *cat
                })
                .fold((Decimal::ZERO, Decimal::ZERO), |a, l| {
                    (a.0 + l.base_amount, a.1 + l.amount)
                });
            let (eb, et) = tables
                .iter()
                .filter(|p| p.chiffre == *chiffre && p.rate == *rate && p.category == *cat)
                .fold((Decimal::ZERO, Decimal::ZERO), |a, p| {
                    (a.0 + p.base, a.1 + p.tax)
                });
            assert_eq!((base, tax), (eb, et), "({chiffre}, {rate}, {cat})");
        }
        // Chaque ligne de taux du formulaire est atteinte par une clé.
        for p in tables {
            assert!(
                cles.contains(&(p.chiffre, p.rate, p.category.clone()))
                    || (p.base.is_zero() && p.tax.is_zero()),
                "ligne {p:?} sans ligne d'instantané"
            );
        }
    }
}

#[test]
fn une_base_a_deux_lignes_de_tva_donne_les_bonnes_lignes() {
    let e = entree_ecrite();
    let f = calculer_formulaire(&e);
    let (_, lignes) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
    // La ligne étrangère est écartée par le formulaire.
    assert!(lignes.iter().all(|l| l.journal_entry_id != 3));
    let tva: Vec<_> = lignes
        .iter()
        .filter(|l| l.journal_entry_id == 1 && l.vat_role == VatLineRole::Tax)
        .collect();
    assert!(tva.iter().any(|l| l.journal_entry_line_id == 2));
    assert!(tva.iter().any(|l| l.journal_entry_line_id == 3));
    for l in &tva {
        assert!(l.rate_category.is_some());
        assert!(l.form_box.is_some());
    }
    // Les deux lignes de TVA ne portent pas le même taux.
    let t2: Vec<_> = tva
        .iter()
        .filter(|l| l.journal_entry_line_id == 2)
        .filter_map(|l| l.rate)
        .collect();
    let t3: Vec<_> = tva
        .iter()
        .filter(|l| l.journal_entry_line_id == 3)
        .filter_map(|l| l.rate)
        .collect();
    assert!(!t2.is_empty() && !t3.is_empty());
    assert_ne!(t2, t3);
    // `line_amount` = débit − crédit, répété.
    for l in lignes.iter().filter(|l| l.journal_entry_line_id == 1) {
        assert_eq!(l.line_amount, dec!(-1000));
    }
}

#[test]
fn une_ligne_sans_contribution_donne_une_ligne_sans_chiffre() {
    let e = entree_base_d_achat_seule();
    let f = calculer_formulaire(&e);
    assert!(f.lines[0].contributions.is_empty(), "{:?}", f.lines);
    let (_, lignes) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
    assert_eq!(lignes.len(), 1);
    let l = &lignes[0];
    assert_eq!(l.form_box, None);
    assert_eq!(l.rate, None);
    assert_eq!(l.amount, Decimal::ZERO);
    assert_eq!(l.base_amount, Decimal::ZERO);
    assert_eq!(l.line_amount, dec!(500));
    assert_eq!(l.vat_code, "F3");
    assert_eq!(l.rate_category.as_deref(), Some("normal"));
}

#[test]
fn ordre_des_lignes_d_une_ligne_du_formulaire() {
    let mut f = calculer_formulaire(&entree_vide());
    let mut l = calculer_formulaire(&entree_ecrite()).lines[0].clone();
    let c = |chiffre, rate: Option<Decimal>, part, amount| Contribution {
        chiffre,
        rate,
        part,
        amount,
        activity_id: None,
        hors_comptes_de_tva: false,
    };
    l.contributions = vec![
        c(302, Some(dec!(2.6)), PartContribution::Base, dec!(10)),
        c(200, None, PartContribution::Base, dec!(5)),
        c(302, None, PartContribution::Tax, dec!(1)),
        c(302, Some(dec!(8.1)), PartContribution::Tax, dec!(3)),
        c(302, Some(dec!(8.1)), PartContribution::Base, dec!(4)),
        c(302, Some(dec!(2.6)), PartContribution::Tax, dec!(2)),
    ];
    f.lines = vec![l];
    let (_, lignes) = instantane_du_formulaire(&f, &HashMap::new(), entete()).unwrap();
    let vues: Vec<_> = lignes
        .iter()
        .map(|l| (l.form_box, l.rate, l.amount, l.base_amount))
        .collect();
    assert_eq!(
        vues,
        vec![
            (Some(200), None, dec!(0), dec!(5)),
            (Some(302), Some(dec!(8.1)), dec!(3), dec!(4)),
            (Some(302), Some(dec!(2.6)), dec!(2), dec!(10)),
            (Some(302), None, dec!(1), dec!(0)),
        ]
    );
    // Code absent de la table : catégorie `None`, ligne gardée.
    assert!(lignes.iter().all(|l| l.rate_category.is_none()));
}

#[test]
fn chaque_erreur_de_conversion_est_provoquee() {
    let base = calculer_formulaire(&entree_ecrite());
    let codes = entree_ecrite().codes;
    let avec = |modif: &dyn Fn(&mut LigneDuFormulaire)| {
        let mut f = base.clone();
        modif(&mut f.lines[0]);
        instantane_du_formulaire(&f, &codes, entete())
    };
    assert!(matches!(
        avec(&|l| l.debit = dec!(0.00001)),
        Err(ErreurInstantane::MontantHorsColonne(_))
    ));
    assert!(matches!(
        avec(&|l| l.debit = dec!(2000000000000000)),
        Err(ErreurInstantane::MontantHorsColonne(_))
    ));
    assert!(matches!(
        avec(&|l| l.contributions[0].amount = dec!(0.12345)),
        Err(ErreurInstantane::MontantHorsColonne(_))
    ));
    assert!(matches!(
        avec(&|l| l.contributions = vec![Contribution {
            chiffre: 302,
            rate: Some(dec!(8.125)),
            part: PartContribution::Tax,
            amount: dec!(1),
            activity_id: None,
            hors_comptes_de_tva: false,
        }]),
        Err(ErreurInstantane::TauxHorsColonne(_))
    ));
    assert!(matches!(
        avec(&|l| l.contributions = vec![Contribution {
            chiffre: 302,
            rate: Some(dec!(1000)),
            part: PartContribution::Tax,
            amount: dec!(1),
            activity_id: None,
            hors_comptes_de_tva: false,
        }]),
        Err(ErreurInstantane::TauxHorsColonne(_))
    ));
    assert!(matches!(
        avec(&|l| l.vat_code = "X".repeat(33)),
        Err(ErreurInstantane::TexteTropLong(_))
    ));
    assert!(matches!(
        avec(&|l| l.account_number = "9".repeat(33)),
        Err(ErreurInstantane::TexteTropLong(_))
    ));
    // Une valeur à zéros finals tient (8.10 = 8.1).
    assert!(avec(&|l| l.debit = dec!(1.000000)).is_ok());
    // Bornes exactes.
    assert!(avec(&|l| l.debit = dec!(999999999999999.9999)).is_ok());
}

#[test]
fn la_coherence_de_la_periode_est_controlee() {
    let base = calculer_formulaire(&entree_ecrite());
    let (i, _) = instantane_du_formulaire(&base, &entree_ecrite().codes, entete()).unwrap();
    let p = i.period.clone();
    assert_eq!(p.controler_coherence(), Ok(()), "la période d'origine");
    // Numéro hors de la périodicité, pour chacune des quatre.
    for (periodicite, max) in [
        (VatPeriodicity::Monthly, 12),
        (VatPeriodicity::Quarterly, 4),
        (VatPeriodicity::HalfYearly, 2),
        (VatPeriodicity::Yearly, 1),
    ] {
        let mut q = p.clone();
        q.periodicity = periodicite;
        q.year = 2025;
        q.calendar_from = d(2025, 1, 1);
        q.calendar_till = d(2025, 1, 31);
        q.number = max;
        assert_eq!(q.controler_coherence(), Ok(()), "{periodicite:?} borne");
        q.number = max + 1;
        assert!(q.controler_coherence().is_err(), "{periodicite:?} dépassé");
    }
    // Bornes inversées.
    let mut q = p.clone();
    q.calendar_from = d(2025, 12, 31);
    q.calendar_till = d(2025, 1, 1);
    assert!(q.controler_coherence().is_err());
    // Bornes hors de l'année.
    let mut q = p.clone();
    q.year = 2025;
    q.number = 1;
    q.periodicity = VatPeriodicity::Monthly;
    q.calendar_from = d(2024, 12, 1);
    q.calendar_till = d(2024, 12, 31);
    assert!(q.controler_coherence().is_err());
    // La concordance (période 0) choisit ses bornes : un exercice à cheval
    // sur deux années civiles est admis, des bornes inversées non.
    let mut c = p.clone();
    c.number = 0;
    c.year = 2025;
    c.calendar_from = d(2025, 4, 1);
    c.calendar_till = d(2026, 3, 31);
    assert_eq!(c.controler_coherence(), Ok(()));
    c.calendar_from = d(2026, 4, 1);
    assert!(c.controler_coherence().is_err());
}

// ---------------------------------------------------------------------------
// Story 84-3a (C-3a-23) — le delta entre deux instantanés, livré ici pour le
// brouillon périmé (84-3a AC-10) ; 84-4a et 84-5 le réemploient.
// ---------------------------------------------------------------------------

fn instantane_de(e: &EntreeFormulaire) -> InstantaneDecompte {
    let f = calculer_formulaire(e);
    instantane_du_formulaire(&f, &e.codes, entete()).unwrap().0
}

#[test]
fn delta_nul_entre_deux_instantanes_egaux() {
    let i = instantane_de(&entree_ecrite());
    let delta = delta_entre_instantanes(&i, &i);
    assert!(delta.figures.iter().all(|c| c.delta.is_zero()));
    assert!(
        delta
            .supplies_per_rate
            .iter()
            .all(|p| p.delta_base.is_zero() && p.delta_tax.is_zero())
    );
    assert!(
        delta
            .acquisitions
            .iter()
            .all(|p| p.delta_base.is_zero() && p.delta_tax.is_zero())
    );
    assert!(delta.totals.payable.delta.is_zero());
    assert!(delta.est_nul());
    // Un élément par chiffre du formulaire, dans son ordre.
    let ordre: Vec<u16> = delta.figures.iter().map(|c| c.chiffre).collect();
    assert_eq!(ordre, CHIFFRES_DU_FORMULAIRE.to_vec());
}

#[test]
fn delta_courant_moins_precedent_par_chiffre_taux_et_total() {
    let precedent = instantane_de(&entree_base_d_achat_seule());
    let courant = instantane_de(&entree_ecrite());
    let delta = delta_entre_instantanes(&precedent, &courant);
    let du = |b: u16| {
        delta
            .figures
            .iter()
            .find(|c| c.chiffre == b)
            .unwrap()
            .clone()
    };
    let impot = du(CHIFFRE_IMPOT_DU);
    assert_eq!(impot.delta, impot.current - impot.previous);
    assert!(!impot.delta.is_zero(), "les ventes ajoutent de l'impôt dû");
    // Les lignes par taux de l'union : absentes du précédent, `previous` nul.
    assert!(!delta.supplies_per_rate.is_empty());
    for p in &delta.supplies_per_rate {
        assert_eq!(p.previous_base, Decimal::ZERO);
        assert_eq!(p.delta_base, p.current_base);
        assert_eq!(p.delta_tax, p.current_tax);
    }
    let t = &delta.totals.payable_rounded;
    assert_eq!(t.delta, t.current - t.previous);
    assert!(!delta.est_nul());
    // Antisymétrie.
    let inverse = delta_entre_instantanes(&courant, &precedent);
    for (a, b) in delta.figures.iter().zip(&inverse.figures) {
        assert_eq!(a.delta, -b.delta, "chiffre {}", a.chiffre);
    }
}

#[test]
fn delta_d_un_chiffre_hors_de_la_liste_trie_apres() {
    let mut precedent = instantane_de(&entree_vide());
    let courant = precedent.clone();
    precedent.figures.push(ChiffreInstantane {
        chiffre: 999,
        amount: dec!(1.2345),
    });
    let delta = delta_entre_instantanes(&precedent, &courant);
    let dernier = delta.figures.last().unwrap();
    assert_eq!(dernier.chiffre, 999);
    assert_eq!(dernier.previous, dec!(1.2345));
    assert_eq!(dernier.current, Decimal::ZERO);
    assert_eq!(dernier.delta, dec!(-1.2345), "aucun arrondi");
}

#[test]
fn delta_se_serialise_en_camel_case_sans_montant_du() {
    let i = instantane_de(&entree_ecrite());
    let v = serde_json::to_value(delta_entre_instantanes(&i, &i)).unwrap();
    assert!(v["figures"][0]["box"].is_number());
    assert!(v["figures"][0]["delta"].is_string());
    assert!(v["totals"]["payableRounded"]["previous"].is_string());
    assert!(v.get("suppliesPerRate").is_some());
    assert!(v.get("amountDue").is_none());
}

// ---------------------------------------------------------------------------
// Story 84-4a (AC-11) — propriétés du delta sur le générateur de 83-1a.
// ---------------------------------------------------------------------------

/// Les montants d'un delta, à plat : `(previous, current, delta)` de chaque
/// chiffre, ligne par taux (base et impôt) et total.
fn triplets(d: &DeltaDecompte) -> Vec<(Decimal, Decimal, Decimal)> {
    let mut v: Vec<_> = d
        .figures
        .iter()
        .map(|c| (c.previous, c.current, c.delta))
        .collect();
    for p in d.supplies_per_rate.iter().chain(&d.acquisitions) {
        v.push((p.previous_base, p.current_base, p.delta_base));
        v.push((p.previous_tax, p.current_tax, p.delta_tax));
    }
    let t = &d.totals;
    for x in [
        &t.tax_due,
        &t.input_tax,
        &t.payable,
        &t.payable_rounded,
        &t.acquisition_base,
        &t.acquisition_tax,
    ] {
        v.push((x.previous, x.current, x.delta));
    }
    v
}

#[test]
fn delta_proprietes_sur_le_generateur() {
    let entrees: Vec<EntreeFormulaire> = (0..JEUX_DES_PROPRIETES / 25).map(tirer_entree).collect();
    for paire in entrees.windows(2) {
        let a = instantane_de(&paire[0]);
        let b = instantane_de(&paire[1]);
        // `previous + delta = current`, élément par élément.
        let ab = delta_entre_instantanes(&a, &b);
        for (p, c, d) in triplets(&ab) {
            assert_eq!(p + d, c);
        }
        // `delta(a, a) = 0`.
        assert!(delta_entre_instantanes(&a, &a).est_nul());
        // `delta(a, b) = −delta(b, a)`, mêmes clés dans le même ordre.
        let ba = delta_entre_instantanes(&b, &a);
        let (x, y) = (triplets(&ab), triplets(&ba));
        assert_eq!(x.len(), y.len());
        for ((p1, c1, d1), (p2, c2, d2)) in x.into_iter().zip(y) {
            assert_eq!((p1, c1, d1), (c2, p2, -d2));
        }
    }
}

#[test]
fn delta_d_une_ligne_par_taux_presente_d_un_seul_cote() {
    let courant = instantane_de(&entree_ecrite());
    let mut precedent = courant.clone();
    let retiree = precedent.supplies_per_rate.remove(0);
    let delta = delta_entre_instantanes(&precedent, &courant);
    let p = delta
        .supplies_per_rate
        .iter()
        .find(|p| {
            p.chiffre == retiree.chiffre
                && p.category == retiree.category
                && p.rate == retiree.rate.normalize()
        })
        .expect("la clé de l'union");
    assert_eq!(p.previous_base, Decimal::ZERO);
    assert_eq!(p.delta_base, retiree.base);
    assert_eq!(p.delta_tax, retiree.tax);
    assert_eq!(
        delta.supplies_per_rate.len(),
        courant.supplies_per_rate.len()
    );
}

// ---------------------------------------------------------------------------
// Story 86-5a1 (AC-18, AC-19) — l'instantané d'un décompte TDFN
// ---------------------------------------------------------------------------

/// Une entrée TDFN (premier semestre 2026) : une vente de l'activité 1 (6,2 %),
/// une de l'activité 3 (sans taux net), une correction au 415.
fn entree_tdfn() -> EntreeFormulaire {
    use crate::accounting::vat_form::CHIFFRE_CORRECTION_PREALABLE;
    use crate::accounting::vat_form_generateur::{
        activites_de_fixture, code_d_activite, reglage_tdfn, taux_nets_de_fixture,
    };
    let ch = Juridiction::CH;
    let codes: HashMap<i64, CodeDuFormulaire> = [
        code_d_activite(1, 1, "normal"),
        code_d_activite(2, 3, "normal"),
        code_de_fixture(
            3,
            VatCodeKind::Correction,
            Some(CHIFFRE_CORRECTION_PREALABLE),
            Some("normal"),
            ch,
        ),
    ]
    .into_iter()
    .map(|c| (c.id, c))
    .collect();
    let jour = d(2026, 3, 10);
    let base = |id, code, debit, credit| {
        ligne_de_fixture(id, id, jour, code, VatLineRole::Base, 1, debit, credit)
    };
    let lignes = vec![
        base(1, 1, dec!(0), dec!(1234.55)),
        base(2, 2, dec!(0), dec!(100)),
        base(3, 3, dec!(12.30), dec!(0)),
    ];
    let taux = taux_des_lignes(&lignes, &codes);
    EntreeFormulaire {
        reglage: reglage_tdfn(2026),
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(2026, 1, 1),
            au: d(2026, 6, 30),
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
        aujourd_hui: d(2026, 12, 1),
        activites: activites_de_fixture(),
        taux_nets: taux_nets_de_fixture(2026),
    }
}

#[test]
fn instantane_tdfn_aller_retour_sans_perte() {
    let e = entree_tdfn();
    let f = calculer_formulaire(&e);
    let (i, _) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
    assert_eq!(i.method, VatMethod::NetTaxRate);
    assert_eq!(i.format, FORMAT_INSTANTANE);
    assert_eq!(i.supplies_per_activity.len(), 2);
    let sans_taux = &i.supplies_per_activity[1];
    assert_eq!(sans_taux.activity_number, "10003");
    assert_eq!(
        (sans_taux.rate, sans_taux.own_rate, sans_taux.tax),
        (None, None, None)
    );
    // Le texte : `null`, et la relecture rend le même instantané.
    let json = i.vers_json();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(v["suppliesPerActivity"][1]["rate"].is_null());
    assert_eq!(v["suppliesPerActivity"][0]["box"], serde_json::json!(323));
    assert_eq!(
        v["suppliesPerActivity"][0]["rate"],
        serde_json::json!("6.2")
    );
    let relu = InstantaneDecompte::depuis_json(&json).unwrap();
    assert_eq!(relu, i);
    assert_eq!(relu.vers_json(), json);
    // Formulaire → instantané → formulaire : rien ne se perd (lignes à part).
    assert_eq!(formulaire_de_l_instantane(&relu), sans_lignes(&f));
    let avert = relu
        .warnings
        .iter()
        .find(|w| w.code == CodeAvertissementFormulaire::NetRateMissing)
        .unwrap();
    assert_eq!(avert.activity_id, Some(3));
}

#[test]
fn instantane_effectif_sans_champ_neuf_relu_et_reecrit_a_l_octet() {
    let e = entree_ecrite();
    let f = calculer_formulaire(&e);
    let (i, _) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
    assert!(i.supplies_per_activity.is_empty());
    let json = i.vers_json();
    assert!(!json.contains("suppliesPerActivity") && !json.contains("activityId"));
    // Un instantané effectif écrit avant la story (sans les champs neufs) se
    // relit et se réécrit à l'octet.
    let relu = InstantaneDecompte::depuis_json(&json).unwrap();
    assert_eq!(relu.vers_json(), json);
    assert_eq!(
        formulaire_de_l_instantane(&relu).supplies_per_activity,
        None
    );
}

#[test]
fn lignes_d_instantane_d_une_vente_d_activite_et_du_415() {
    let e = entree_tdfn();
    let f = calculer_formulaire(&e);
    let (_, lignes) = instantane_du_formulaire(&f, &e.codes, entete()).unwrap();
    let de = |id: i64| -> Vec<&LigneInstantanee> {
        lignes
            .iter()
            .filter(|l| l.journal_entry_line_id == id)
            .collect()
    };
    let vente = de(1);
    assert!(vente.iter().all(|l| l.rate_category.is_none()));
    let activite = vente.iter().find(|l| l.form_box == Some(323)).unwrap();
    assert_eq!(activite.rate, Some(dec!(6.2)));
    assert_eq!(activite.base_amount, dec!(1234.55));
    assert_eq!(activite.amount, dec!(0));
    let correction = de(3);
    assert_eq!(correction.len(), 1);
    assert_eq!(correction[0].form_box, Some(415));
    assert_eq!(correction[0].rate, None);
    assert_eq!(correction[0].amount, dec!(12.30));
    // Aucun montant à plus de quatre décimales (l'impôt vit dans l'agrégat).
    assert!(lignes.iter().all(|l| l.amount.scale() <= 4));
}

// ---------------------------------------------------------------------------
// Story 86-5a2 (AC-3) — le delta d'un décompte TDFN, par activité
// ---------------------------------------------------------------------------

/// L'instantané de [`entree_tdfn`] dont la vente de l'activité 1 vaut `montant`.
fn instantane_tdfn_a(montant: Decimal) -> InstantaneDecompte {
    let mut e = entree_tdfn();
    e.lignes[0].credit = montant;
    instantane_de(&e)
}

#[test]
fn delta_tdfn_d_une_vente_d_activite_corrigee() {
    use crate::accounting::vat_form::CHIFFRES_DU_FORMULAIRE_SIMPLE;
    let precedent = instantane_tdfn_a(dec!(1234.55));
    let courant = instantane_tdfn_a(dec!(1300));
    let delta = delta_entre_instantanes(&precedent, &courant);
    // Les chiffres de la méthode, dans leur ordre ; aucun des chiffres propres
    // à la méthode effective.
    let ordre: Vec<u16> = delta.figures.iter().map(|c| c.chiffre).collect();
    assert_eq!(ordre, CHIFFRES_DU_FORMULAIRE_SIMPLE.to_vec());
    for b in [400, 405, 410, 420] {
        assert!(!ordre.contains(&b), "chiffre {b}");
    }
    let c200 = delta.figures.iter().find(|c| c.chiffre == 200).unwrap();
    assert_eq!(c200.delta, dec!(65.45));
    // L'activité 1 et l'activité 3 (sans taux) : une ligne chacune.
    assert_eq!(delta.supplies_per_activity.len(), 2);
    let a1 = &delta.supplies_per_activity[0];
    assert_eq!(
        (a1.chiffre, a1.activity_id, a1.activity_number.as_str()),
        (323, 1, "10001")
    );
    assert_eq!(a1.rate, Some(dec!(6.2)));
    assert_eq!(
        (a1.previous_base, a1.current_base, a1.delta_base),
        (dec!(1234.55), dec!(1300), dec!(65.45))
    );
    assert_eq!(a1.previous_tax, Some(dec!(76.5421)));
    assert_eq!(a1.current_tax, Some(dec!(80.6)));
    assert_eq!(a1.delta_tax, Some(dec!(4.0579)));
    let a3 = &delta.supplies_per_activity[1];
    assert_eq!(a3.activity_id, 3);
    assert_eq!(
        (a3.rate, a3.previous_tax, a3.current_tax, a3.delta_tax),
        (None, None, None, None)
    );
    assert!(a3.est_nulle());
    assert!(!delta.est_nul());
    let v = serde_json::to_value(&delta).unwrap();
    assert_eq!(v["suppliesPerActivity"][0]["box"], 323);
    assert_eq!(v["suppliesPerActivity"][0]["activityId"], 1);
    assert_eq!(
        v["suppliesPerActivity"][0]["deltaTax"]
            .as_str()
            .unwrap()
            .parse::<Decimal>()
            .unwrap(),
        dec!(4.0579)
    );
    assert!(v["suppliesPerActivity"][1]["rate"].is_null());
    assert!(v["suppliesPerActivity"][1]["deltaTax"].is_null());
}

#[test]
fn delta_tdfn_d_un_taux_net_change_donne_deux_lignes() {
    let precedent = instantane_tdfn_a(dec!(1000));
    let mut courant = precedent.clone();
    courant.supplies_per_activity[0].rate = Some(dec!(6.50));
    courant.supplies_per_activity[0].tax = Some(dec!(65));
    courant.supplies_per_activity[0].label = "Libellé neuf".into();
    // Le même taux écrit autrement (`6.20` contre `6.2`) : la même clé.
    let mut ecrit_autrement = precedent.clone();
    ecrit_autrement.supplies_per_activity[0].rate = Some(dec!(6.20));
    assert!(delta_entre_instantanes(&precedent, &ecrit_autrement).est_nul());
    let delta = delta_entre_instantanes(&precedent, &courant);
    let a1: Vec<&DeltaParActivite> = delta
        .supplies_per_activity
        .iter()
        .filter(|a| a.activity_id == 1)
        .collect();
    assert_eq!(a1.len(), 2, "l'ancien taux et le nouveau");
    // Taux décroissant : 6,5 avant 6,2.
    assert_eq!(a1[0].rate, Some(dec!(6.5)));
    assert_eq!(
        (a1[0].previous_base, a1[0].current_base),
        (dec!(0), dec!(1000))
    );
    assert_eq!(a1[1].rate, Some(dec!(6.2)));
    assert_eq!(
        (a1[1].previous_base, a1[1].current_base),
        (dec!(1000), dec!(0))
    );
    assert_eq!(a1[1].delta_tax, Some(dec!(-62)));
    // Le libellé du courant, à défaut celui du précédent.
    assert_eq!(a1[0].label, "Libellé neuf");
    assert_eq!(a1[1].label, "Activité de fixture 1");
    // Seule la ligne par activité change : le delta n'est pas nul.
    assert!(delta.figures.iter().all(|c| c.delta.is_zero()));
    assert!(!delta.est_nul());
}

#[test]
fn delta_effectif_sans_lignes_par_activite_a_l_octet() {
    let i = instantane_de(&entree_ecrite());
    let delta = delta_entre_instantanes(&i, &i);
    assert!(delta.supplies_per_activity.is_empty());
    let json = serde_json::to_string(&delta).unwrap();
    assert!(!json.contains("suppliesPerActivity"), "{json}");
    assert!(!json.contains("activityId"), "{json}");
}

#[test]
fn l_ordre_par_activite_numero_taux_puis_identifiant() {
    let mut v = vec![
        ("10002", None, 7),
        ("10001", Some(dec!(1.0)), 9),
        ("10002", Some(dec!(2.0)), 8),
        ("10001", Some(dec!(3.0)), 2),
        ("10001", Some(dec!(3.0)), 1),
        ("1001", None, 3),
    ];
    ordonner_par_activite(&mut v, |&(n, r, id)| (n, r, id));
    assert_eq!(
        v,
        vec![
            ("10001", Some(dec!(3.0)), 1),
            ("10001", Some(dec!(3.0)), 2),
            ("10001", Some(dec!(1.0)), 9),
            ("10002", Some(dec!(2.0)), 8),
            ("10002", None, 7),
            ("1001", None, 3),
        ]
    );
}

// ---------------------------------------------------------------------------
// Story 86-5a2 (AC-8) — le taux net changé après un dépôt
// ---------------------------------------------------------------------------

#[test]
fn le_decompte_qui_compte_l_activite() {
    let avec = instantane_tdfn_a(dec!(1000));
    let mut sans = avec.clone();
    sans.supplies_per_activity.clear();
    let (h1, f1, h2, f2) = (
        d(2026, 1, 1),
        d(2026, 6, 30),
        d(2026, 7, 1),
        d(2026, 12, 31),
    );
    assert_eq!(decompte_qui_compte_l_activite(&[], 1), None);
    assert_eq!(
        decompte_qui_compte_l_activite(&[(7, h1, f1, sans.clone())], 1),
        None
    );
    let un = [(7, h2, f2, avec.clone())];
    assert_eq!(decompte_qui_compte_l_activite(&un, 1), Some((7, h2, f2)));
    assert_eq!(
        decompte_qui_compte_l_activite(&un, 99),
        None,
        "activité absente"
    );
    // Deux décomptes : le plus tôt, puis le plus petit identifiant ; la
    // concordance annuelle (période de l'année) comptée comme les autres.
    let deux = [
        (9, h2, f2, avec.clone()),
        (8, h1, f1, avec.clone()),
        (3, h1, f2, sans.clone()),
    ];
    assert_eq!(decompte_qui_compte_l_activite(&deux, 1), Some((8, h1, f1)));
    let egaux = [(9, h1, f1, avec.clone()), (8, h1, f2, avec.clone())];
    assert_eq!(decompte_qui_compte_l_activite(&egaux, 1), Some((8, h1, f2)));
    let annuelle = [(5, h1, f2, avec)];
    assert_eq!(
        decompte_qui_compte_l_activite(&annuelle, 1),
        Some((5, h1, f2))
    );
}

#[test]
fn l_avertissement_du_taux_net_change_apres_un_depot() {
    let compte = Some((7, d(2026, 1, 1), d(2026, 6, 30)));
    let t = |m: &'static str, r: Decimal| Some((m, r));
    let avertissement = AvertissementTauxNet::ChangeApresDepot {
        year: 2026,
        vat_return_id: 7,
        period_start: d(2026, 1, 1),
        period_end: d(2026, 6, 30),
    };
    let attendu = Some(avertissement);
    let net = "net_tax_rate";
    // Taux changé, méthode changée, création, suppression : avertit.
    for (avant, apres) in [
        (t(net, dec!(6.2)), t(net, dec!(6.5))),
        (t(net, dec!(6.2)), t("flat_rate", dec!(6.2))),
        (None, t(net, dec!(6.2))),
        (t(net, dec!(6.2)), None),
    ] {
        assert_eq!(
            avertissement_taux_net_apres_depot(avant, apres, compte, 2026),
            attendu,
            "{avant:?} → {apres:?}"
        );
    }
    assert_eq!(avertissement.code(), "VAT_NET_RATE_CHANGED_AFTER_FILING");
    // Même taux écrit autrement : rien.
    assert_eq!(
        avertissement_taux_net_apres_depot(t(net, dec!(7.80)), t(net, dec!(7.8)), compte, 2026),
        None
    );
    assert!(!taux_net_change(t(net, dec!(7.80)), t(net, dec!(7.8))));
    assert!(!taux_net_change(None, None));
    // Aucun décompte qui compte : rien.
    assert_eq!(
        avertissement_taux_net_apres_depot(t(net, dec!(6.2)), t(net, dec!(6.5)), None, 2026),
        None
    );
}

/// Story 86-9 (R-16a ; revue P1 de 86-5a2, T1-L5) — le décompte se juge contre
/// le taux **déposé** (méthode de l'instantané, taux de la ligne de l'activité),
/// non contre la valeur précédente.
#[test]
fn le_decompte_depose_a_un_autre_taux() {
    let avec = instantane_tdfn_a(dec!(1000));
    let act = avec.supplies_per_activity[0].clone();
    let depose = act.rate.expect("taux déposé de la fixture");
    let (id_act, net) = (act.activity_id, "net_tax_rate");
    let (h1, f1, h2, f2) = (
        d(2026, 1, 1),
        d(2026, 6, 30),
        d(2026, 7, 1),
        d(2026, 12, 31),
    );
    let un = [(7, h1, f1, avec.clone())];
    let t = |m: &'static str, r: Decimal| Some((m, r));
    // Le taux déposé, écrit autrement ou recréé : rien.
    assert_eq!(
        decompte_depose_a_un_autre_taux(&un, id_act, t(net, depose)),
        None
    );
    assert_eq!(
        decompte_depose_a_un_autre_taux(&un, id_act, t(net, dec!(6.20))),
        None,
        "6.20 contre le taux déposé {depose}"
    );
    // Revue P2 de 86-9 (L1) : les deux écritures diffèrent bien, sans quoi
    // l'assertion ne testerait rien.
    assert_eq!(depose, dec!(6.2));
    assert_ne!(depose.to_string(), dec!(6.20).to_string());
    // Un autre taux, une autre méthode, la suppression : ce décompte.
    for apres in [t(net, depose + dec!(0.3)), t("flat_rate", depose), None] {
        assert_eq!(
            decompte_depose_a_un_autre_taux(&un, id_act, apres),
            Some((7, h1, f1)),
            "{apres:?}"
        );
    }
    // Une autre activité : rien.
    assert_eq!(decompte_depose_a_un_autre_taux(&un, 99, None), None);
    // Deux décomptes à deux taux (6,2 puis 6,5) : revenir à 6,2 désigne le
    // second, revenir à 6,5 le premier, un troisième taux le plus tôt.
    let mut second = avec.clone();
    second.supplies_per_activity[0].rate = Some(depose + dec!(0.3));
    let deux = [(9, h2, f2, second), (7, h1, f1, avec.clone())];
    assert_eq!(
        decompte_depose_a_un_autre_taux(&deux, id_act, t(net, depose)),
        Some((9, h2, f2))
    );
    assert_eq!(
        decompte_depose_a_un_autre_taux(&deux, id_act, t(net, depose + dec!(0.3))),
        Some((7, h1, f1))
    );
    assert_eq!(
        decompte_depose_a_un_autre_taux(&deux, id_act, t(net, dec!(1))),
        Some((7, h1, f1))
    );
    // Une ligne déposée sans taux : la suppression y revient, rien.
    let mut sans_taux = avec;
    sans_taux.supplies_per_activity[0].rate = None;
    let s = [(5, h1, f1, sans_taux)];
    assert_eq!(decompte_depose_a_un_autre_taux(&s, id_act, None), None);
    assert_eq!(
        decompte_depose_a_un_autre_taux(&s, id_act, t(net, depose)),
        Some((5, h1, f1))
    );
}

/// Revue de code P1 (T1-L1) — le delta lit l'impôt **figé** de chaque
/// instantané, jamais un recalcul `base × taux / 100` : un impôt figé qui
/// diffère du recalcul passe tel quel, et l'impôt du delta égale celui de
/// l'instantané, échelle comprise.
#[test]
fn delta_tdfn_lit_l_impot_fige() {
    let precedent = instantane_tdfn_a(dec!(1000));
    let mut courant = precedent.clone();
    courant.supplies_per_activity[0].tax = Some(dec!(62.01));
    let delta = delta_entre_instantanes(&precedent, &courant);
    let a1 = &delta.supplies_per_activity[0];
    assert_eq!(a1.previous_tax, precedent.supplies_per_activity[0].tax);
    assert_eq!(a1.current_tax, Some(dec!(62.01)));
    assert_eq!(a1.delta_tax, Some(dec!(0.01)));
    assert_eq!(
        a1.previous_tax.unwrap().to_string(),
        precedent.supplies_per_activity[0].tax.unwrap().to_string(),
        "même échelle que l'instantané"
    );
}
