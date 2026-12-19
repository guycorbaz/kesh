//! Tests sans base de la conversion du formulaire en `VatReturn` (AC-6), du
//! compte rendu (AC-4), des refus réunis (AC-5) et des paramètres (AC-1) —
//! Story 83-5b. Fixtures fictives ; les codes par genre, chiffre, catégorie.

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_core::accounting::balance::Journal;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::{VatCodeKind, VatMethod};
use kesh_core::accounting::vat_form::{
    AvertissementFormulaire, CHIFFRE_AVOIR, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
    CHIFFRE_DEDUCTIONS, CHIFFRE_IMPOT_DU, CHIFFRES_DU_FORMULAIRE, CodeAvertissementFormulaire,
    Contribution, LigneDuFormulaire, LigneParTaux, MontantDuChiffre, PartContribution,
    PeriodeDuFormulaire, TotauxDuFormulaire, calculer_formulaire,
};
use kesh_core::accounting::vat_form_generateur::{code_de_fixture, tirer_entree};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un UID fictif de la plage `CHE10000…`, chiffre de contrôle calculé.
const UID_FICTIF: &str = "CHE100000012";

fn entete() -> Entete {
    Entete {
        uid: UID_FICTIF.into(),
        organisation_name: "Société Fictive SA".into(),
        generation_time: Timestamp::from_unix_seconds(1_767_225_600).unwrap(),
        du: Date::new(2025, 4, 1).unwrap(),
        au: Date::new(2025, 6, 30).unwrap(),
        type_de_depot: SubmissionType::FirstFiling,
        business_reference_id: reference_du_depot(
            d(2025, 4, 1),
            d(2025, 6, 30),
            SubmissionType::FirstFiling,
        ),
        texte_280: String::new(),
        product_version: VERSION_DU_PRODUIT.to_string(),
    }
}

/// Un formulaire vide (tous les chiffres à zéro), sans ligne ni avertissement.
fn formulaire() -> FormulaireTva {
    FormulaireTva {
        period: PeriodeDuFormulaire {
            year: 2025,
            number: 2,
            periodicity: VatPeriodicity::Quarterly,
            calendar_from: d(2025, 4, 1),
            calendar_till: d(2025, 6, 30),
            from: Some(d(2025, 4, 1)),
            till: Some(d(2025, 6, 30)),
            provisional: false,
        },
        method: VatMethod::Effective,
        consideration: VatConsideration::Agreed,
        round_payable_to_5ct: false,
        figures: CHIFFRES_DU_FORMULAIRE
            .iter()
            .map(|c| MontantDuChiffre {
                chiffre: *c,
                amount: Decimal::ZERO,
            })
            .collect(),
        supplies_per_rate: Vec::new(),
        acquisitions: Vec::new(),
        totals: TotauxDuFormulaire {
            tax_due: Decimal::ZERO,
            input_tax: Decimal::ZERO,
            payable: Decimal::ZERO,
            payable_rounded: Decimal::ZERO,
            acquisition_base: Decimal::ZERO,
            acquisition_tax: Decimal::ZERO,
        },
        lines: Vec::new(),
        warnings: Vec::new(),
        corrections: Vec::new(),
        non_deductible: Vec::new(),
    }
}

fn poser(f: &mut FormulaireTva, chiffre: u16, montant: Decimal) {
    f.figures
        .iter_mut()
        .find(|x| x.chiffre == chiffre)
        .expect("chiffre du formulaire")
        .amount = montant;
}

fn ligne(rate: Decimal, base: Decimal) -> LigneParTaux {
    LigneParTaux {
        chiffre: 0,
        category: "normal".into(),
        rate,
        base,
        tax: Decimal::ZERO,
    }
}

fn effective(r: &VatReturn) -> &EffectiveMethod {
    match &r.method {
        ReportingMethod::Effective(e) => e,
        ReportingMethod::SimpleTaxRate(_) => panic!("méthode effective attendue"),
    }
}

fn codes_des_refus(r: &[ConstatKesh]) -> Vec<CodeKesh> {
    r.iter().map(|c| c.code).collect()
}

// ---------------------------------------------------------------------------
// C-5b-21 — la table unique, inventaire clos
// ---------------------------------------------------------------------------

#[test]
fn la_table_des_chiffres_est_close_contre_le_formulaire() {
    let dans_la_table: BTreeSet<u16> = TABLE_DES_CHIFFRES.iter().map(|(c, _)| *c).collect();
    assert_eq!(
        dans_la_table.len(),
        TABLE_DES_CHIFFRES.len(),
        "aucun doublon"
    );
    for c in &dans_la_table {
        assert!(CHIFFRES_DU_FORMULAIRE.contains(c), "{c} hors du formulaire");
    }
    let hors_table: BTreeSet<u16> = CHIFFRES_DU_FORMULAIRE
        .iter()
        .copied()
        .filter(|c| !dans_la_table.contains(c))
        .collect();
    let attendus: BTreeSet<u16> = [
        CHIFFRE_DEDUCTIONS,
        CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
        CHIFFRE_IMPOT_DU,
        CHIFFRE_AVOIR,
    ]
    .into_iter()
    .collect();
    assert_eq!(
        hors_table, attendus,
        "289, 299, 500 et 510 seuls hors table"
    );
    let elements: BTreeSet<&str> = TABLE_DES_CHIFFRES.iter().map(|(_, e)| e.nom()).collect();
    assert_eq!(
        elements.len(),
        TABLE_DES_CHIFFRES.len(),
        "éléments distincts"
    );
}

// ---------------------------------------------------------------------------
// AC-6 — chaque ligne du tableau de correspondance
// ---------------------------------------------------------------------------

/// Chaque chiffre de la table reçoit une valeur distincte ; chacun se retrouve
/// dans son élément.
#[test]
fn chaque_chiffre_va_a_son_element() {
    let mut f = formulaire();
    let mut attendu: HashMap<u16, Amount> = HashMap::new();
    for (rang, (chiffre, _)) in TABLE_DES_CHIFFRES.iter().enumerate() {
        let cents = 100 * (rang as i64 + 1) + 7;
        poser(&mut f, *chiffre, Decimal::new(cents, 2));
        attendu.insert(*chiffre, Amount::from_cents(cents));
    }
    let mut e = entete();
    e.texte_280 = "terrain".into();
    let r = vers_vat_return(&f, &e).expect("conversion");
    let m = effective(&r);
    let a = |c: u16| Some(attendu[&c]);
    let t = &r.turnover;
    assert_eq!(Some(t.total_consideration), a(CHIFFRE_CONTRE_PRESTATIONS));
    assert_eq!(m.opted, a(CHIFFRE_OPTION));
    assert_eq!(t.supplies_to_foreign_countries, a(CHIFFRE_EXONEREES));
    assert_eq!(t.supplies_abroad, a(CHIFFRE_A_L_ETRANGER));
    assert_eq!(
        t.transfer_notification_procedure,
        a(CHIFFRE_PROCEDURE_DE_DECLARATION)
    );
    assert_eq!(t.supplies_exempt_from_tax, a(CHIFFRE_EXCLUES));
    assert_eq!(t.reduction_of_consideration, a(CHIFFRE_DIMINUTIONS));
    let divers = t.various_deduction.as_ref().expect("280");
    assert_eq!(Some(divers.amount), a(CHIFFRE_DIVERS));
    assert_eq!(divers.description, "terrain");
    assert_eq!(
        m.input_tax_material_and_services,
        a(CHIFFRE_PREALABLE_CHARGES)
    );
    assert_eq!(
        m.input_tax_investments,
        a(CHIFFRE_PREALABLE_INVESTISSEMENTS)
    );
    assert_eq!(
        m.subsequent_input_tax_deduction,
        a(CHIFFRE_DEGREVEMENT_ULTERIEUR)
    );
    assert_eq!(m.input_tax_corrections, a(CHIFFRE_CORRECTION_PREALABLE));
    assert_eq!(m.input_tax_reductions, a(CHIFFRE_REDUCTION_DEDUCTION));
    assert_eq!(r.other_flows.subsidies, a(CHIFFRE_SUBVENTIONS));
    assert_eq!(r.other_flows.donations, a(CHIFFRE_AUTRES_FONDS));
    // L'en-tête, la forme, le net, le 500 laissé à la crate.
    assert_eq!(r.general.uid.as_str(), UID_FICTIF);
    assert_eq!(r.general.organisation_name, "Société Fictive SA");
    assert_eq!(r.general.reporting_period_from, e.du);
    assert_eq!(r.general.reporting_period_till, e.au);
    assert_eq!(r.general.form_of_reporting, FormOfReporting::Agreed);
    assert_eq!(r.general.type_of_submission, SubmissionType::FirstFiling);
    assert_eq!(r.general.sending_application.manufacturer, FABRICANT);
    assert_eq!(r.general.sending_application.product, PRODUIT);
    assert_eq!(
        r.general.sending_application.product_version,
        VERSION_DU_PRODUIT
    );
    assert_eq!(m.gross_or_net, GrossOrNet::Net);
    assert_eq!(r.payable_tax, None);
}

/// Un chiffre négatif (410 à 420, Q-4-3) passe tel quel.
#[test]
fn un_chiffre_negatif_passe_tel_quel() {
    let mut f = formulaire();
    poser(&mut f, CHIFFRE_CORRECTION_PREALABLE, dec!(-12.50));
    let r = vers_vat_return(&f, &entete()).unwrap();
    assert_eq!(
        effective(&r).input_tax_corrections,
        Some(Amount::from_cents(-1250))
    );
}

/// Le mode reçu se convertit (inatteignable aujourd'hui : 83-1b le refuse).
#[test]
fn la_forme_recue_se_convertit() {
    let mut f = formulaire();
    f.consideration = VatConsideration::Received;
    let r = vers_vat_return(&f, &entete()).unwrap();
    assert_eq!(r.general.form_of_reporting, FormOfReporting::Received);
}

/// C-5b-10 — les chiffres facultatifs nuls sont omis ; le 200 à zéro s'écrit.
#[test]
fn les_zeros_sont_omis_le_200_ecrit() {
    let f = formulaire();
    let r = vers_vat_return(&f, &entete()).unwrap();
    assert_eq!(r.turnover.total_consideration, Amount::ZERO);
    let m = effective(&r);
    assert_eq!(r.turnover.supplies_to_foreign_countries, None);
    assert_eq!(r.turnover.supplies_abroad, None);
    assert_eq!(r.turnover.transfer_notification_procedure, None);
    assert_eq!(r.turnover.supplies_exempt_from_tax, None);
    assert_eq!(r.turnover.reduction_of_consideration, None);
    assert_eq!(r.turnover.various_deduction, None);
    assert_eq!(m.opted, None);
    assert_eq!(m.input_tax_material_and_services, None);
    assert_eq!(m.input_tax_investments, None);
    assert_eq!(m.subsequent_input_tax_deduction, None);
    assert_eq!(m.input_tax_corrections, None);
    assert_eq!(m.input_tax_reductions, None);
    assert_eq!(r.other_flows, OtherFlowsOfFunds::default());
    assert!(m.supplies_per_tax_rate.is_empty() && m.acquisition_tax.is_empty());
    // Et la crate écrit ce décompte à zéro.
    let decl = kesh_vat::generate(&r, &kesh_vat::Options::default()).unwrap();
    assert!(
        decl.xml.contains("totalConsideration>0.00<"),
        "{}",
        decl.xml
    );
}

/// C-5b-12 — deux lignes de vente au même taux (deux chiffres ou deux
/// catégories) sont cumulées ; les taux sont écrits du plus élevé au plus bas.
#[test]
fn deux_lignes_de_meme_taux_sont_cumulees_taux_decroissant() {
    let mut f = formulaire();
    f.supplies_per_rate = vec![
        ligne(dec!(2.6), dec!(50)),
        ligne(dec!(8.1), dec!(100)),
        ligne(dec!(8.10), dec!(25.50)),
    ];
    let r = vers_vat_return(&f, &entete()).unwrap();
    let v = &effective(&r).supplies_per_tax_rate;
    assert_eq!(
        v,
        &vec![
            RatedTurnover {
                tax_rate: TaxRate::from_hundredths(810).unwrap(),
                turnover: Amount::from_cents(12_550),
            },
            RatedTurnover {
                tax_rate: TaxRate::from_hundredths(260).unwrap(),
                turnover: Amount::from_cents(5_000),
            },
        ]
    );
}

/// C-5b-12 — les acquisitions passent une à une, non agrégées (la crate agrège).
#[test]
fn les_acquisitions_passent_une_a_une() {
    let mut f = formulaire();
    f.acquisitions = vec![ligne(dec!(8.1), dec!(100)), ligne(dec!(8.1), dec!(40))];
    let r = vers_vat_return(&f, &entete()).unwrap();
    assert_eq!(effective(&r).acquisition_tax.len(), 2);
}

/// AC-5 — des millièmes refusés, jamais arrondis ; deux millièmes rendent deux
/// refus ; deux lignes à 0,005 cumulées font un chiffre au centime, admis.
#[test]
fn les_milliemes_sont_refuses_tous_reunis() {
    let mut f = formulaire();
    poser(&mut f, CHIFFRE_CONTRE_PRESTATIONS, dec!(100.005));
    poser(&mut f, CHIFFRE_PREALABLE_CHARGES, dec!(3.0001));
    f.supplies_per_rate = vec![ligne(dec!(8.1), dec!(100.005))];
    let refus = vers_vat_return(&f, &entete()).unwrap_err();
    assert_eq!(
        codes_des_refus(&refus),
        vec![CodeKesh::AmountNotInCents; 3],
        "{refus:?}"
    );
    let elements: Vec<&str> = refus
        .iter()
        .map(|c| {
            c.params
                .iter()
                .find(|(n, _)| *n == "element")
                .unwrap()
                .1
                .as_str()
        })
        .collect();
    assert!(elements.contains(&"totalConsideration"), "{elements:?}");
    assert!(elements.contains(&"inputTaxMaterialAndServices"));
    assert!(elements.iter().any(|e| e.starts_with("suppliesPerTaxRate")));
    // Revue P1 (M2) : le chiffre nommé, ou le taux de la ligne — jamais les deux.
    let valeur = |c: &ConstatKesh, nom: &str| {
        c.params
            .iter()
            .find(|(n, _)| *n == nom)
            .unwrap_or_else(|| panic!("{nom} : {c:?}"))
            .1
            .clone()
    };
    let du_chiffre = refus
        .iter()
        .find(|c| valeur(c, "element") == "totalConsideration")
        .unwrap();
    assert_eq!(
        valeur(du_chiffre, "box"),
        CHIFFRE_CONTRE_PRESTATIONS.to_string()
    );
    assert_eq!(valeur(du_chiffre, "rate"), SANS_VALEUR);
    assert!(du_chiffre.message.contains("chiffre 200"), "{du_chiffre:?}");
    let de_la_ligne = refus
        .iter()
        .find(|c| valeur(c, "element") == "suppliesPerTaxRate")
        .unwrap();
    assert_eq!(valeur(de_la_ligne, "box"), SANS_VALEUR);
    assert_eq!(valeur(de_la_ligne, "rate"), "8.1");
    assert!(
        de_la_ligne.message.contains("taux de 8.1 %"),
        "{de_la_ligne:?}"
    );

    let mut admis = formulaire();
    poser(&mut admis, CHIFFRE_CONTRE_PRESTATIONS, dec!(100.01));
    admis.supplies_per_rate = vec![
        ligne(dec!(8.1), dec!(100.005)),
        ligne(dec!(8.1), dec!(0.005)),
    ];
    let r = vers_vat_return(&admis, &entete()).expect("cumul au centime admis");
    assert_eq!(
        effective(&r).supplies_per_tax_rate[0].turnover,
        Amount::from_cents(10_001)
    );
}

/// AC-6 — un taux à trois décimales est refusé (une fois par taux).
#[test]
fn un_taux_a_trois_decimales_est_refuse() {
    let mut f = formulaire();
    f.supplies_per_rate = vec![ligne(dec!(8.125), dec!(10)), ligne(dec!(8.125), dec!(5))];
    f.acquisitions = vec![ligne(dec!(8.125), dec!(10))];
    let refus = vers_vat_return(&f, &entete()).unwrap_err();
    assert_eq!(codes_des_refus(&refus), vec![CodeKesh::RateNotInHundredths]);
}

/// AC-5 — un numéro TVA qui n'a pas la forme d'un UID, et un montant hors du
/// centime : les deux refus réunis.
#[test]
fn uid_mal_forme_et_montant_reunis() {
    let mut f = formulaire();
    poser(&mut f, CHIFFRE_SUBVENTIONS, dec!(1.001));
    let mut e = entete();
    e.uid = "XYZ".into();
    let refus = vers_vat_return(&f, &e).unwrap_err();
    assert_eq!(
        codes_des_refus(&refus),
        vec![CodeKesh::UidFormat, CodeKesh::AmountNotInCents]
    );
}

// ---------------------------------------------------------------------------
// C-5b-11 — le texte du chiffre 280
// ---------------------------------------------------------------------------

fn ligne_au_280(id: i64, code: i64) -> LigneDuFormulaire {
    LigneDuFormulaire {
        line_id: id,
        entry_id: id,
        entry_number: id,
        entry_date: d(2025, 5, 1),
        journal: Journal::OD,
        description: "Description d'écriture (jamais lue)".into(),
        account_id: 1,
        account_number: "3000".into(),
        account_name: "Compte".into(),
        vat_code_id: code,
        vat_code: format!("F{code}"),
        vat_role: VatLineRole::Base,
        vat_group: 1,
        debit: Decimal::ZERO,
        credit: dec!(10),
        declared_base: None,
        contributions: vec![Contribution {
            chiffre: CHIFFRE_DIVERS,
            rate: None,
            part: PartContribution::Base,
            amount: dec!(10),
        }],
    }
}

fn codes(libelles: &[(i64, &str)]) -> HashMap<i64, CodeDuFormulaire> {
    libelles
        .iter()
        .map(|(id, libelle)| {
            let mut c = code_de_fixture(
                *id,
                VatCodeKind::Sale,
                Some(CHIFFRE_DIVERS),
                None,
                Juridiction::CH,
            );
            c.label = (*libelle).to_string();
            (*id, c)
        })
        .collect()
}

#[test]
fn le_texte_du_280_trie_les_libelles_distincts() {
    let mut f = formulaire();
    poser(&mut f, CHIFFRE_DIVERS, dec!(30));
    f.lines = vec![ligne_au_280(1, 2), ligne_au_280(2, 1), ligne_au_280(3, 2)];
    let t = texte_du_280(
        &f,
        &codes(&[(1, "Terrain"), (2, "Biens  \u{1}immobiliers")]),
    );
    assert_eq!(t, "Biens immobiliers; Terrain");
    // 280 nul : texte vide.
    let mut nul = f.clone();
    poser(&mut nul, CHIFFRE_DIVERS, Decimal::ZERO);
    assert_eq!(texte_du_280(&nul, &codes(&[(1, "Terrain")])), "");
}

#[test]
fn le_texte_du_280_se_coupe_a_cinquante_caracteres_multioctets() {
    let mut f = formulaire();
    poser(&mut f, CHIFFRE_DIVERS, dec!(10));
    f.lines = vec![ligne_au_280(1, 1)];
    let long = "é".repeat(60);
    let t = texte_du_280(&f, &codes(&[(1, &long)]));
    assert_eq!(t.chars().count(), LONGUEUR_MAX_TEXTE_280);
    assert!(t.ends_with('…'));
    assert_eq!(
        t.chars().filter(|c| *c == 'é').count(),
        LONGUEUR_MAX_TEXTE_280 - 1
    );
    // Juste à la borne : intact.
    let juste = "é".repeat(LONGUEUR_MAX_TEXTE_280);
    assert_eq!(texte_du_280(&f, &codes(&[(1, &juste)])), juste);
    // La crate l'admet (forme : 0 à 50 caractères).
    let mut e = entete();
    e.texte_280 = t;
    let r = vers_vat_return(&f_au_centime(&f), &e).unwrap();
    kesh_vat::generate(&r, &kesh_vat::Options::default()).expect("texte admis");
}

/// `f` avec 200 = 280 pour que TVA-0005 tienne (aucune ligne de taux).
fn f_au_centime(f: &FormulaireTva) -> FormulaireTva {
    let mut g = f.clone();
    let divers = g.chiffre(CHIFFRE_DIVERS).unwrap();
    poser(&mut g, CHIFFRE_CONTRE_PRESTATIONS, divers);
    g
}

// ---------------------------------------------------------------------------
// C-5b-8, C-5b-9 — longueurs
// ---------------------------------------------------------------------------

#[test]
fn les_longueurs_de_la_version_et_de_la_reference() {
    assert!(!VERSION_DU_PRODUIT.is_empty() && VERSION_DU_PRODUIT.chars().count() <= 10);
    assert!(FABRICANT.chars().count() <= 30 && PRODUIT.chars().count() <= 30);
    let r = reference_du_depot(d(2025, 4, 15), d(2025, 6, 30), SubmissionType::Corrective);
    assert_eq!(r, "kesh-2025-04-15_2025-06-30-2");
    assert_eq!(r.len(), 28);
    assert!(r.len() <= 50);
}

// ---------------------------------------------------------------------------
// AC-6 — l'invariant TVA-0005 sur le générateur de 83-1a
// ---------------------------------------------------------------------------

/// Pour un formulaire sans avertissement bloquant dont la conversion réussit,
/// 200 − 289 égale la somme des bases écrites : TVA-0005 ne refuse jamais un
/// formulaire juste. Au moins 2000 jeux ; la moitié au moins convertis.
#[test]
fn l_invariant_tva_0005_sur_le_generateur() {
    const JEUX: u64 = 2000;
    let (mut convertis, mut bloquants, mut refuses) = (0u64, 0u64, 0u64);
    for graine in 0..JEUX {
        let f = calculer_formulaire(&tirer_entree(graine));
        if f.a_un_avertissement_bloquant() {
            bloquants += 1;
            continue;
        }
        match vers_vat_return(&f, &entete()) {
            Err(refus) => {
                assert!(
                    refus.iter().all(|c| c.code == CodeKesh::AmountNotInCents),
                    "graine {graine} : {refus:?}"
                );
                refuses += 1;
            }
            Ok(r) => {
                convertis += 1;
                let bases: i128 = effective(&r)
                    .supplies_per_tax_rate
                    .iter()
                    .map(|l| i128::from(l.turnover.cents()))
                    .sum();
                assert_eq!(
                    r.turnover.taxable_turnover_cents(),
                    bases,
                    "graine {graine} : formulaire {f:?}"
                );
            }
        }
    }
    assert!(
        convertis * 2 >= JEUX - bloquants,
        "trop peu de jeux convertis : {convertis} convertis, {refuses} refusés, {bloquants} bloquants"
    );
    assert!(convertis > 0);
}

// ---------------------------------------------------------------------------
// AC-3 — refus d'un formulaire non déposable
// ---------------------------------------------------------------------------

#[test]
fn un_avertissement_bloquant_sans_ligne_rend_line_id_null() {
    let mut f = formulaire();
    f.warnings = vec![
        AvertissementFormulaire::nouveau(CodeAvertissementFormulaire::BoxUnresolved),
        AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::BoxUnresolved, 42),
        AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::LineOutsideRegistration, 7),
        AvertissementFormulaire::de_ligne(CodeAvertissementFormulaire::CorrectionNegative, 9),
    ];
    let v = avertissements_bloquants(&f);
    assert_eq!(v.len(), 2, "un par code bloquant : {v:?}");
    assert_eq!(v[0]["code"], "VAT_FORM_BOX_UNRESOLVED");
    assert_eq!(v[0]["lineId"], 42, "premier lineId renseigné");
    assert_eq!(v[0]["count"], 2);
    assert_eq!(v[1]["lineId"], 7);

    let mut seul = formulaire();
    seul.warnings = vec![AvertissementFormulaire::nouveau(
        CodeAvertissementFormulaire::BoxUnresolved,
    )];
    let v = avertissements_bloquants(&seul);
    assert_eq!(v[0]["lineId"], serde_json::Value::Null);
    assert!(!v[0]["title"].as_str().unwrap().is_empty());
}

// ---------------------------------------------------------------------------
// AC-1 — paramètres
// ---------------------------------------------------------------------------

#[test]
fn les_parametres_de_la_demande() {
    assert_eq!(
        lire_type_de_depot(None).unwrap(),
        SubmissionType::FirstFiling
    );
    assert_eq!(
        lire_type_de_depot(Some("1")).unwrap(),
        SubmissionType::FirstFiling
    );
    assert_eq!(
        lire_type_de_depot(Some("2")).unwrap(),
        SubmissionType::Corrective
    );
    assert!(matches!(
        lire_type_de_depot(Some("3")),
        Err(AppError::VatXmlSubmissionTypeNotServed {
            submission_type: 3,
            year: None
        })
    ));
    for brut in ["x", "", "01", "4", " 1"] {
        match lire_type_de_depot(Some(brut)) {
            Err(AppError::Validation(m)) => assert!(m.starts_with("submissionType"), "{m}"),
            autre => panic!("{brut:?} : {autre:?}"),
        }
    }
    assert_eq!(lire_arrondi(None).unwrap(), None);
    assert_eq!(lire_arrondi(Some("cent")).unwrap(), Some(Arrondi::Centime));
    assert_eq!(
        lire_arrondi(Some("fiveCents")).unwrap(),
        Some(Arrondi::CinqCentimes)
    );
    for brut in ["FiveCents", "5ct", ""] {
        match lire_arrondi(Some(brut)) {
            Err(AppError::Validation(m)) => assert!(m.starts_with("rounding"), "{m}"),
            autre => panic!("{brut:?} : {autre:?}"),
        }
    }
    assert_eq!(Arrondi::de_l_annee(true), Arrondi::CinqCentimes);
    assert_eq!(Arrondi::de_l_annee(false), Arrondi::Centime);
}

// ---------------------------------------------------------------------------
// AC-4 — l'en-tête du compte rendu
// ---------------------------------------------------------------------------

fn constat(code: &str, message: &str) -> ConstatRendu {
    ConstatRendu {
        code: code.into(),
        message: Some(message.into()),
        params: [("rate".to_string(), "8.1".to_string())]
            .into_iter()
            .collect(),
    }
}

fn compte_rendu() -> CompteRendu {
    CompteRendu {
        submission_type: 1,
        rounding: "cent",
        payable_tax: "-12.30".into(),
        ledger_payable: "-12.31".into(),
        warnings: vec![constat(
            "TVA-0003",
            "période inhabituelle « été » — œuvre ü",
        )],
        notices: vec![constat("PORTAL_500_510_FALSE_DIFFERENCE", "Le portail…")],
        form_warnings: [("VAT_FORM_CORRECTION_NEGATIVE".to_string(), 2)]
            .into_iter()
            .collect(),
    }
}

#[test]
fn l_en_tete_fait_l_aller_retour_en_ascii_visible() {
    let cr = compte_rendu();
    let valeur = valeur_de_l_en_tete(&cr);
    assert!(
        valeur.bytes().all(|b| (0x21..=0x7e).contains(&b)),
        "octet hors de l'ASCII visible : {valeur}"
    );
    let json: serde_json::Value =
        serde_json::from_str(&decoder_en_pourcent(&valeur).unwrap()).unwrap();
    assert_eq!(json, serde_json::to_value(&cr).unwrap());
    assert_eq!(
        json["warnings"][0]["message"],
        "période inhabituelle « été » — œuvre ü"
    );
    assert_eq!(json["formWarnings"]["VAT_FORM_CORRECTION_NEGATIVE"], 2);
    assert_eq!(json["payableTax"], "-12.30");
    assert_eq!(json["warnings"][0]["params"]["rate"], "8.1");
}

/// C-5b-20 — au-delà de la borne, les messages des avertissements (non des
/// remarques) sont omis ; le compte rendu reste lisible.
#[test]
fn au_dela_de_la_borne_les_messages_des_avertissements_sont_omis() {
    let mut cr = compte_rendu();
    cr.warnings = (0..20)
        .map(|_| constat("TVA-0003", &"é".repeat(200)))
        .collect();
    let valeur = valeur_de_l_en_tete(&cr);
    assert!(
        valeur.len() <= BORNE_EN_TETE_DU_COMPTE_RENDU,
        "{}",
        valeur.len()
    );
    let json: serde_json::Value =
        serde_json::from_str(&decoder_en_pourcent(&valeur).unwrap()).unwrap();
    assert!(json["warnings"][0].get("message").is_none());
    assert_eq!(json["warnings"][0]["code"], "TVA-0003");
    assert_eq!(json["notices"][0]["message"], "Le portail…");
    // Sous la borne, rien n'est omis.
    let court = valeur_de_l_en_tete(&compte_rendu());
    assert!(
        decoder_en_pourcent(&court)
            .unwrap()
            .contains("période inhabituelle")
    );
}

// ---------------------------------------------------------------------------
// AC-9 — les clés de message
// ---------------------------------------------------------------------------

#[test]
fn les_cles_des_constatations() {
    assert_eq!(
        cle_de_repli_de_la_crate(FindingCode::Tva0003),
        "vat-xml-finding-tva-0003"
    );
    assert_eq!(
        cle_de_regle(cle_de_repli_de_la_crate(FindingCode::Form), "amount_bound"),
        "vat-xml-finding-form-amount-bound"
    );
    assert_eq!(
        cle_de_kesh(CodeKesh::AmountNotInCents),
        "vat-xml-finding-kesh-amount-not-in-cents"
    );
    assert_eq!(
        cle_de_kesh(CodeKesh::PayableDiffersFromLedger),
        "vat-xml-finding-vat-xml-payable-differs-from-ledger"
    );
}

/// Une règle inconnue retombe sur le repli du code ; un code sans clé, sur le
/// message de la crate.
#[test]
fn une_regle_inconnue_retombe_sur_le_repli() {
    let catalogue = |cle: &str, _: &FluentArgs<'_>| match cle {
        "vat-xml-finding-form" => Some("repli".to_string()),
        "vat-xml-finding-form-length" => Some("longueur".to_string()),
        _ => None,
    };
    let params = |regle: &str| vec![("element", "x".to_string()), ("rule", regle.to_string())];
    let r = rendre(
        "FORM",
        "vat-xml-finding-form",
        &params("length"),
        "fr",
        &catalogue,
    );
    assert_eq!(r.message.as_deref(), Some("longueur"));
    let r = rendre(
        "FORM",
        "vat-xml-finding-form",
        &params("inconnue"),
        "fr",
        &catalogue,
    );
    assert_eq!(r.message.as_deref(), Some("repli"));
    let r = rendre(
        "X",
        "vat-xml-finding-x",
        &[],
        "message de la crate",
        &catalogue,
    );
    assert_eq!(r.message.as_deref(), Some("message de la crate"));
}

/// Release des Epics 81 à 83 (décision du mainteneur) : un taux cité par un message de
/// constatation s'écrit au séparateur de la langue ; la liste `rates` taux par taux, « ; »
/// en français ; les autres paramètres ne changent pas.
#[test]
fn le_taux_d_un_message_suit_la_langue() {
    assert_eq!(taux_pour_le_message("rate", "8.10", "fr-CH"), "8,1");
    assert_eq!(taux_pour_le_message("rate", "8.10", "de-CH"), "8.1");
    assert_eq!(taux_pour_le_message("expected_rate", "2.6", "fr-CH"), "2,6");
    assert_eq!(
        taux_pour_le_message("rates", "2.6 %, 3.8 %, 8.1 %", "fr-CH"),
        "2,6 % ; 3,8 % ; 8,1 %"
    );
    assert_eq!(
        taux_pour_le_message("rates", "2.6 %, 3.8 %, 8.1 %", "en-CH"),
        "2.6 %, 3.8 %, 8.1 %"
    );
    assert_eq!(
        taux_pour_le_message("turnover", "1000.50", "fr-CH"),
        "1000.50"
    );
    assert_eq!(
        taux_pour_le_message("rate", "illisible", "fr-CH"),
        "illisible"
    );
}
