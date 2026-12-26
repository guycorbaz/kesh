//! Tests des règles pures des activités et des taux nets (Story 86-1a, AC-8 à AC-10).

use std::str::FromStr;

use super::*;
use VatActivityRuleError as A;
use VatNetRateRuleError as N;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn id(s: &str) -> ActivityId {
    ActivityId::parse(s).unwrap()
}

// --- AC-8 : activité -------------------------------------------------------

#[test]
fn activite_a_cinq_chiffres_admise() {
    assert_eq!(valider_activite("12345", "Conseil"), Ok(()));
}

#[test]
fn activite_technique_connue_admise() {
    assert_eq!(valider_activite("T0005", "Prestations 2024"), Ok(()));
    assert_eq!(valider_activite("T0020", "Prestations 2023"), Ok(()));
}

#[test]
fn activite_technique_inconnue_refusee() {
    assert_eq!(
        valider_activite("T0021", "x"),
        Err(A::NumeroTechniqueInconnu)
    );
    assert_eq!(
        valider_activite("T0000", "x"),
        Err(A::NumeroTechniqueInconnu)
    );
}

#[test]
fn activite_numero_mal_forme_refuse() {
    for n in [
        "t0001", "1234", "123456", "", "T001", "1234a", "T00001", " 12345",
    ] {
        assert_eq!(valider_activite(n, "x"), Err(A::NumeroInvalide), "{n:?}");
    }
}

#[test]
fn activite_libelle_requis() {
    assert_eq!(valider_activite("12345", ""), Err(A::LibelleRequis));
    assert_eq!(valider_activite("12345", "   \t "), Err(A::LibelleRequis));
}

#[test]
fn activite_libelle_de_128_admis_129_refuse() {
    // Caractères, non octets : « é » compte pour un.
    assert_eq!(valider_activite("12345", &"é".repeat(128)), Ok(()));
    assert_eq!(
        valider_activite("12345", &"é".repeat(129)),
        Err(A::LibelleTropLong)
    );
}

#[test]
fn activite_numero_juge_avant_le_libelle() {
    assert_eq!(valider_activite("1234", ""), Err(A::NumeroInvalide));
}

#[test]
fn activite_champs_et_raisons_stables() {
    assert_eq!(A::NumeroInvalide.champ(), "activityNumber");
    assert_eq!(A::NumeroInvalide.raison(), "invalid_format");
    assert_eq!(A::NumeroTechniqueInconnu.champ(), "activityNumber");
    assert_eq!(A::NumeroTechniqueInconnu.raison(), "unknown_technical_id");
    assert_eq!(A::LibelleRequis.champ(), "label");
    assert_eq!(A::LibelleRequis.raison(), "label_required");
    assert_eq!(A::LibelleTropLong.champ(), "label");
    assert_eq!(A::LibelleTropLong.raison(), "label_too_long");
}

// --- AC-9 : taux net -------------------------------------------------------

#[test]
fn taux_net_admis_rend_la_methode() {
    assert_eq!(
        valider_taux_net(&id("12345"), dec("6.2"), "net_tax_rate"),
        Ok(VatMethod::NetTaxRate)
    );
    assert_eq!(
        valider_taux_net(&id("12345"), dec("2.1"), "flat_rate"),
        Ok(VatMethod::FlatRate)
    );
}

#[test]
fn taux_net_methode_effective_ou_inconnue_refusee() {
    assert_eq!(
        valider_taux_net(&id("12345"), dec("6.2"), "effective"),
        Err(N::MethodeInvalide)
    );
    assert_eq!(
        valider_taux_net(&id("12345"), dec("6.2"), "NET_TAX_RATE"),
        Err(N::MethodeInvalide)
    );
    assert_eq!(
        valider_taux_net(&id("12345"), dec("6.2"), ""),
        Err(N::MethodeInvalide)
    );
}

#[test]
fn taux_net_bornes() {
    let a = id("12345");
    assert_eq!(
        valider_taux_net(&a, dec("0"), "net_tax_rate"),
        Err(N::TauxHorsBornes)
    );
    assert_eq!(
        valider_taux_net(&a, dec("-1"), "net_tax_rate"),
        Err(N::TauxHorsBornes)
    );
    assert_eq!(
        valider_taux_net(&a, dec("100.01"), "net_tax_rate"),
        Err(N::TauxHorsBornes)
    );
    assert_eq!(
        valider_taux_net(&a, dec("100"), "net_tax_rate"),
        Ok(VatMethod::NetTaxRate)
    );
    assert_eq!(
        valider_taux_net(&a, dec("0.01"), "net_tax_rate"),
        Ok(VatMethod::NetTaxRate)
    );
}

#[test]
fn taux_net_deux_decimales_significatives() {
    let a = id("12345");
    for ok in ["2.50", "2.500", "2.5", "2.55", "3.000000"] {
        assert_eq!(
            valider_taux_net(&a, dec(ok), "net_tax_rate"),
            Ok(VatMethod::NetTaxRate),
            "{ok}"
        );
    }
    assert_eq!(
        valider_taux_net(&a, dec("2.555"), "net_tax_rate"),
        Err(N::TauxTropPrecis)
    );
    assert_eq!(
        valider_taux_net(&a, dec("0.001"), "net_tax_rate"),
        Err(N::TauxTropPrecis)
    );
}

#[test]
fn taux_net_technique_a_celui_de_la_norme() {
    assert_eq!(
        valider_taux_net(&id("T0005"), dec("3.00"), "net_tax_rate"),
        Ok(VatMethod::NetTaxRate)
    );
    assert_eq!(
        valider_taux_net(&id("T0005"), dec("3"), "net_tax_rate"),
        Ok(VatMethod::NetTaxRate)
    );
    assert_eq!(
        valider_taux_net(&id("T0005"), dec("3.01"), "net_tax_rate"),
        Err(N::TauxTechniqueDifferent { attendu: 300 })
    );
    assert_eq!(
        valider_taux_net(&id("T0005"), dec("2.99"), "net_tax_rate"),
        Err(N::TauxTechniqueDifferent { attendu: 300 })
    );
    // Q-1-2 : le contrôle s'applique aussi au taux forfaitaire.
    assert_eq!(
        valider_taux_net(&id("T0013"), dec("1.3"), "flat_rate"),
        Err(N::TauxTechniqueDifferent { attendu: 120 })
    );
    assert_eq!(
        valider_taux_net(&id("T0013"), dec("1.2"), "flat_rate"),
        Ok(VatMethod::FlatRate)
    );
}

#[test]
fn taux_net_technique_inconnu_sans_taux_de_reference() {
    // Un code technique inconnu est refusé à l'activité (AC-8) ; s'il parvient ici, aucun taux de
    // la norme ne le contraint (pas de panique).
    assert_eq!(
        valider_taux_net(&id("T0099"), dec("3"), "net_tax_rate"),
        Ok(VatMethod::NetTaxRate)
    );
}

#[test]
fn taux_net_methode_jugee_avant_le_taux() {
    assert_eq!(
        valider_taux_net(&id("12345"), dec("0"), "effective"),
        Err(N::MethodeInvalide)
    );
}

#[test]
fn taux_net_champs_et_raisons_stables() {
    assert_eq!(N::MethodeInvalide.champ(), "method");
    assert_eq!(N::MethodeInvalide.raison(), "method_invalid");
    assert_eq!(N::TauxHorsBornes.champ(), "rate");
    assert_eq!(N::TauxHorsBornes.raison(), "rate_out_of_range");
    assert_eq!(N::TauxTropPrecis.champ(), "rate");
    assert_eq!(N::TauxTropPrecis.raison(), "rate_too_precise");
    let t = N::TauxTechniqueDifferent { attendu: 300 };
    assert_eq!(t.champ(), "rate");
    assert_eq!(t.raison(), "technical_rate_mismatch");
}

// --- AC-10 : avertissement de méthode -------------------------------------

#[test]
fn sans_reglage_de_l_annee_aucun_avertissement() {
    for m in VatMethod::ALL {
        assert!(avertissements_taux_net(m, None).is_empty(), "{m}");
    }
}

#[test]
fn meme_methode_aucun_avertissement() {
    assert!(avertissements_taux_net(VatMethod::NetTaxRate, Some(VatMethod::NetTaxRate)).is_empty());
    assert!(avertissements_taux_net(VatMethod::FlatRate, Some(VatMethod::FlatRate)).is_empty());
}

#[test]
fn methode_differente_avertit_effective_comprise() {
    for (m, a) in [
        (VatMethod::NetTaxRate, VatMethod::Effective),
        (VatMethod::NetTaxRate, VatMethod::FlatRate),
        (VatMethod::FlatRate, VatMethod::NetTaxRate),
        (VatMethod::FlatRate, VatMethod::Effective),
    ] {
        let v = avertissements_taux_net(m, Some(a));
        assert_eq!(
            v,
            vec![AvertissementTauxNet::MethodeDifferente {
                method: m,
                methode_de_l_annee: a
            }],
            "{m} / {a}"
        );
        assert_eq!(v[0].code(), "VAT_NET_RATE_METHOD_MISMATCH");
    }
}

// --- Story 86-1b (AC-1) : proposition des codes d'activité ---------------------

mod proposition {
    use super::super::*;
    use crate::accounting::juridiction::Juridiction;
    use crate::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};

    fn activite(active: bool) -> ActiviteExistante {
        ActiviteExistante {
            id: 7,
            numero: "12345".into(),
            libelle: "Conseil".into(),
            active,
        }
    }

    /// Un code de vente suisse sans chiffre, valide en `effective` seule.
    fn vente(id: i64, code: &str, cat: &str) -> CodeExistant {
        CodeExistant {
            id,
            code: code.into(),
            kind: VatCodeKind::Sale,
            form_box: None,
            rate_category: Some(cat.into()),
            juridiction: Juridiction::CH,
            activity_id: None,
            methods: MethodSet::EFFECTIVE,
            active: true,
            equivalences: Vec::new(),
        }
    }

    fn libelle(l: &str) -> String {
        format!("Ventes — {l}")
    }

    fn proposer(
        a: &ActiviteExistante,
        cats: &[&str],
        codes: &[CodeExistant],
        association: bool,
    ) -> PropositionDeCodes {
        let cats: Vec<String> = cats.iter().map(|s| s.to_string()).collect();
        proposer_codes(
            a,
            &cats,
            codes,
            &ContexteProposition {
                flat_rate_admis: association,
                libelle_du_code: &libelle,
            },
        )
    }

    fn jeu() -> Vec<CodeExistant> {
        vec![
            vente(1, "TVA", "normal"),
            vente(2, "TVARED", "reduced"),
            vente(3, "TVAHEB", "special"),
        ]
    }

    #[test]
    fn activite_inactive_aucune_proposition() {
        let p = proposer(
            &activite(false),
            &["normal", "reduced", "special"],
            &jeu(),
            true,
        );
        assert!(p.codes.is_empty());
    }

    #[test]
    fn trois_categories_un_candidat_chacune() {
        let p = proposer(
            &activite(true),
            &["normal", "reduced", "special"],
            &jeu(),
            false,
        );
        let codes: Vec<&str> = p.codes.iter().map(|c| c.code.as_str()).collect();
        assert_eq!(codes, ["ACT12345", "ACT12345RED", "ACT12345HEB"]);
        let sel: Vec<bool> = p.codes.iter().map(|c| c.selected).collect();
        assert_eq!(sel, [true, false, false]);
        for (c, (cat, cible)) in p
            .codes
            .iter()
            .zip([("normal", 1), ("reduced", 2), ("special", 3)])
        {
            assert_eq!(c.label, "Ventes — Conseil");
            assert_eq!(c.kind, VatCodeKind::Sale);
            assert_eq!(c.rate_category, cat);
            assert_eq!(
                c.methods,
                MethodSet {
                    effective: false,
                    net_tax_rate: true,
                    flat_rate: true
                }
            );
            assert_eq!(c.activity_id, 7);
            assert_eq!(c.deductible_pct, rust_decimal::Decimal::ONE_HUNDRED);
            assert!(!c.code_taken);
            assert_eq!(c.equivalences, [(VatMethod::Effective, cible)]);
            // Société qui n'est pas une association : aucune équivalence `flat_rate`.
            assert_eq!(c.reverse_equivalences, [(cible, VatMethod::NetTaxRate)]);
            assert_eq!(c.equivalence_candidates, [cible]);
            assert!(c.existing_equivalences.is_empty());
        }
    }

    #[test]
    fn association_recoit_l_equivalence_flat_rate() {
        let p = proposer(&activite(true), &["normal"], &jeu(), true);
        assert_eq!(p.codes.len(), 1);
        assert_eq!(
            p.codes[0].reverse_equivalences,
            [(1, VatMethod::NetTaxRate), (1, VatMethod::FlatRate)]
        );
    }

    #[test]
    fn categories_absentes_non_proposees() {
        let p = proposer(&activite(true), &["normal", "propre"], &jeu(), false);
        let codes: Vec<&str> = p.codes.iter().map(|c| c.code.as_str()).collect();
        assert_eq!(codes, ["ACT12345"]);
    }

    #[test]
    fn aucun_candidat_aucune_equivalence() {
        let p = proposer(&activite(true), &["normal"], &[], false);
        let c = &p.codes[0];
        assert!(c.equivalences.is_empty());
        assert!(c.reverse_equivalences.is_empty());
        assert!(c.equivalence_candidates.is_empty());
    }

    #[test]
    fn deux_candidats_aucune_equivalence() {
        let codes = vec![vente(1, "TVA", "normal"), vente(9, "TVA2", "normal")];
        let p = proposer(&activite(true), &["normal"], &codes, true);
        let c = &p.codes[0];
        assert!(c.equivalences.is_empty());
        assert!(c.reverse_equivalences.is_empty());
        assert_eq!(c.equivalence_candidates, [1, 9]);
    }

    #[test]
    fn non_candidats_ecartes() {
        let mut inactif = vente(10, "A", "normal");
        inactif.active = false;
        let mut etranger = vente(11, "B", "normal");
        etranger.juridiction = "DE".parse().unwrap();
        let mut avec_activite = vente(12, "C", "normal");
        avec_activite.activity_id = Some(3);
        let mut sans_effective = vente(13, "D", "normal");
        sans_effective.methods = MethodSet {
            effective: false,
            net_tax_rate: false,
            flat_rate: true,
        };
        let mut deja_tdfn = vente(14, "E", "normal");
        deja_tdfn.methods = MethodSet::ALL;
        let mut a_chiffre = vente(15, "F", "normal");
        a_chiffre.form_box = Some(205);
        let mut achat = vente(16, "G", "normal");
        achat.kind = VatCodeKind::Purchase;
        let autre_cat = vente(17, "H", "reduced");
        let codes = vec![
            inactif,
            etranger,
            avec_activite,
            sans_effective,
            deja_tdfn,
            a_chiffre,
            achat,
            autre_cat,
            vente(1, "TVA", "normal"),
        ];
        let p = proposer(&activite(true), &["normal"], &codes, false);
        assert_eq!(p.codes[0].equivalence_candidates, [1]);
        assert_eq!(p.codes[0].equivalences, [(VatMethod::Effective, 1)]);
    }

    #[test]
    fn equivalence_inverse_existante_jamais_remplacee() {
        let mut tva = vente(1, "TVA", "normal");
        tva.equivalences = vec![(VatMethod::NetTaxRate, 42)];
        let p = proposer(&activite(true), &["normal"], &[tva], true);
        let c = &p.codes[0];
        assert_eq!(c.equivalences, [(VatMethod::Effective, 1)]);
        assert_eq!(c.reverse_equivalences, [(1, VatMethod::FlatRate)]);
        assert_eq!(c.existing_equivalences, [(1, VatMethod::NetTaxRate)]);
    }

    /// Revue de code P1 (L2, C-1b-d2) — un candidat valide en `effective` et
    /// `flat_rate`, sans `net_tax_rate` : à une association, seule l'équivalence
    /// `net_tax_rate` est proposée ; aucune `flat_rate`, ni proposée ni « existante ».
    #[test]
    fn candidat_deja_valide_au_forfait_sans_equivalence_flat_rate() {
        let mut tva = vente(1, "TVA", "normal");
        tva.methods = MethodSet {
            effective: true,
            net_tax_rate: false,
            flat_rate: true,
        };
        let p = proposer(&activite(true), &["normal"], &[tva], true);
        let c = &p.codes[0];
        assert_eq!(c.equivalence_candidates, [1]);
        assert_eq!(c.equivalences, [(VatMethod::Effective, 1)]);
        assert_eq!(c.reverse_equivalences, [(1, VatMethod::NetTaxRate)]);
        assert!(c.existing_equivalences.is_empty());
    }

    #[test]
    fn code_court_pris_sans_egard_a_la_casse() {
        let mut codes = jeu();
        codes.push(CodeExistant {
            code: " act12345red ".into(),
            ..vente(20, "x", "propre")
        });
        let p = proposer(&activite(true), &["normal", "reduced"], &codes, false);
        let pris: Vec<bool> = p.codes.iter().map(|c| c.code_taken).collect();
        assert_eq!(pris, [false, true]);
    }

    #[test]
    fn aucun_nom_de_code_lu() {
        let a = proposer(
            &activite(true),
            &["normal"],
            &[vente(1, "TVA", "normal")],
            true,
        );
        let b = proposer(
            &activite(true),
            &["normal"],
            &[vente(1, "XYZ", "normal")],
            true,
        );
        assert_eq!(a, b);
    }

    #[test]
    fn libelle_tronque_a_128_caracteres() {
        let mut act = activite(true);
        act.libelle = "é".repeat(128);
        let p = proposer(&act, &["normal"], &[], false);
        assert_eq!(p.codes[0].label.chars().count(), 128);
        assert!(p.codes[0].label.starts_with("Ventes — é"));
    }

    #[test]
    fn categorie_comparee_sans_casse_graphie_de_la_base() {
        let p = proposer(
            &activite(true),
            &["Normal"],
            &[vente(1, "TVA", "normal")],
            false,
        );
        assert_eq!(p.codes.len(), 1);
        assert_eq!(p.codes[0].rate_category, "Normal");
        assert_eq!(p.codes[0].equivalence_candidates, [1]);
    }

    #[test]
    fn table_des_categories_proposees() {
        assert_eq!(
            CATEGORIES_PROPOSEES,
            [("normal", ""), ("reduced", "RED"), ("special", "HEB")]
        );
    }
}
