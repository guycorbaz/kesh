//! Tests du PDF du formulaire de décompte (Story 83-2a, AC-4) : texte relu par
//! l'extracteur du dépôt ([`crate::texte_pdf`]), libellés de test à jetons
//! uniques.

use std::collections::BTreeMap;

use kesh_core::accounting::vat_chiffres::{
    CHIFFRE_ACQUISITION_2024, CHIFFRE_VENTE_NORMAL_2018, CHIFFRE_VENTE_NORMAL_2024,
};
use kesh_core::accounting::vat_form::{
    AvertissementFormulaire, CHIFFRE_IMPOT_DU, CHIFFRE_OPTION, CHIFFRES_DU_FORMULAIRE,
    CodeAvertissementFormulaire, FormulaireTva,
};
use kesh_vat::tax::{Rounding, merge_acquisitions, round};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::texte_pdf::{lignes, poses};
use crate::vat_form_fixture::{d, formulaire_a_montants_uniques, par_taux};

/// Des libellés de test à jetons uniques (aucun n'est un préfixe d'un autre
/// relu par les assertions).
fn labels(form: &FormulaireTva) -> VatFormPdfLabels {
    let mut boxes: BTreeMap<u16, String> = form
        .figures
        .iter()
        .map(|f| (f.chiffre, format!("LIBC{}", f.chiffre)))
        .collect();
    boxes.insert(CHIFFRE_TOTAL_IMPOT_DU, "LIBTOTDU".into());
    boxes.insert(CHIFFRE_TOTAL_IMPOT_PREALABLE, "LIBTOTPREAL".into());
    VatFormPdfLabels {
        title: "TITREFORM".into(),
        period_name: "NOMPERIODE".into(),
        uid: "LIBUID".into(),
        established_on: "LIBETABLI".into(),
        provisional: "MENTIONPROVISOIRE".into(),
        warnings_count: "COMPTEAVERT".into(),
        not_fileable: "NONDEPOSABLE".into(),
        section_turnover: "SECTIONI".into(),
        section_tax: "SECTIONII".into(),
        section_other: "SECTIONIII".into(),
        column_box: "COLCHIFFRE".into(),
        column_rate: "COLTAUX".into(),
        column_base: "COLBASE".into(),
        column_tax: "COLIMPOT".into(),
        column_amount: "COLMONTANT".into(),
        boxes,
        supplies: (0..form.supplies_per_rate.len())
            .map(|i| format!("LIBVENTE{i}"))
            .collect(),
        acquisitions: (0..form.acquisitions.len())
            .map(|i| format!("LIBACQ{i}"))
            .collect(),
        activities: (0..form.supplies_per_activity.as_ref().map_or(0, Vec::len))
            .map(|i| format!("LIBACT{i}"))
            .collect(),
        acquisition_total: "TOTALACQ".into(),
        acquisition_mixed_rates: "TAUXREUNIS".into(),
        payable_rounded: "SOLDEARRONDI".into(),
        warnings: CodeAvertissementFormulaire::ALL
            .iter()
            .map(|c| (*c, format!("TITRE{}", c.as_str())))
            .collect(),
        not_counted_title: "TITRENONCOMPTEES".into(),
        not_counted: (0..lignes_non_comptees(form).count())
            .map(|i| format!("TEXTENONCOMPTEE{i}"))
            .collect(),
        not_counted_totals: vec!["TOTALNONCOMPTE".into()],
        corrections_title: "TITRECORRECTIONS".into(),
        column_entry: "ECRITURE".into(),
        non_deductible_title: "TITRENONDED".into(),
        non_deductible_note: "NOTENONDED".into(),
        non_deductible_pct: "PARTCODE".into(),
        non_deductible_base: "LIBNDBASE".into(),
        expected_tax: "LIBTVAATT".into(),
        expected_deductible: "LIBDEDATT".into(),
        expected_non_deductible: "LIBNONDEDATT".into(),
        deducted_tax: "LIBDEDUIT".into(),
        unknown_rate: "TAUXINCONNU".into(),
        rate_language: LangueTaux::Fr,
    }
}

fn entete() -> VatFormPdfEntete {
    VatFormPdfEntete {
        vat_number: Some("CHE-109.322.551".into()),
        established_on: d(2025, 7, 10),
    }
}

fn rendre(form: &FormulaireTva) -> Vec<u8> {
    let ctx = PdfContext::fr_ch_default("Societe Test");
    render_vat_form_pdf(form, &ctx, &entete(), &labels(form)).expect("rendu")
}

/// Release des Epics 81 à 83 (décision du mainteneur) : le taux suit la langue de la
/// comptabilité — « 8,1 % » en français (`rendre`), « 8.1 % » en allemand, sans zéro final.
/// Story 86-5b (AC-26, M20) : la langue est celle des libellés (`rate_language`, posée par
/// `kesh-api`), le formateur celui du serveur (`format_vat_rate`) ; la locale du contexte
/// n'y est plus pour rien.
#[test]
fn le_taux_imprime_suit_la_langue_de_la_comptabilite() {
    let form = formulaire_a_montants_uniques(ventes(), acquisitions_deux_taux());
    let ctx = PdfContext::fr_ch_default("Societe Test");
    for (langue, attendu, refuse) in [
        (LangueTaux::De, "8.1 %", "8,1 %"),
        (LangueTaux::En, "8.1 %", "8,1 %"),
        (LangueTaux::It, "8.1 %", "8,1 %"),
        (LangueTaux::Fr, "8,1 %", "8.1 %"),
    ] {
        let mut lb = labels(&form);
        lb.rate_language = langue;
        let pdf = render_vat_form_pdf(&form, &ctx, &entete(), &lb).expect("rendu");
        let l = lignes(&pdf);
        assert!(
            contient(
                &l,
                &format!("{CHIFFRE_VENTE_NORMAL_2024} LIBVENTE0 {attendu} 1'000.00 81.00")
            ),
            "{langue:?} : {l:?}"
        );
        assert!(
            !l.iter().any(|x| x.contains(refuse) || x.contains("8.10 %")),
            "{langue:?} : {l:?}"
        );
    }
}

/// Deux ventes au chiffre normal de 2024 à deux taux (changement de taux) et
/// une au chiffre ancien (diminution d'une vente ancienne, Q-1-8).
fn ventes() -> Vec<kesh_core::accounting::vat_form::LigneParTaux> {
    vec![
        par_taux(CHIFFRE_VENTE_NORMAL_2024, dec!(8.10), dec!(1000), dec!(81)),
        par_taux(CHIFFRE_VENTE_NORMAL_2024, dec!(7.70), dec!(100), dec!(7.70)),
        par_taux(
            CHIFFRE_VENTE_NORMAL_2018,
            dec!(7.70),
            dec!(-10),
            dec!(-0.77),
        ),
    ]
}

/// Deux acquisitions au même chiffre, à deux taux.
fn acquisitions_deux_taux() -> Vec<kesh_core::accounting::vat_form::LigneParTaux> {
    vec![
        par_taux(CHIFFRE_ACQUISITION_2024, dec!(8.10), dec!(100), dec!(8.10)),
        par_taux(CHIFFRE_ACQUISITION_2024, dec!(2.60), dec!(100), dec!(2.60)),
    ]
}

fn contient(lignes: &[String], texte: &str) -> bool {
    lignes.iter().any(|l| l.contains(texte))
}

#[test]
fn signature_et_chaque_chiffre_avec_son_libelle_et_son_montant() {
    let form = formulaire_a_montants_uniques(ventes(), acquisitions_deux_taux());
    let pdf = rendre(&form);
    assert!(pdf.starts_with(b"%PDF-1."));
    let l = lignes(&pdf);
    assert!(!form.figures.is_empty());
    for f in &form.figures {
        let attendu = format!(
            "{} LIBC{} {}",
            f.chiffre,
            f.chiffre,
            format_swiss_amount(f.amount)
        );
        // 500 et 510 : un seul des deux s'imprime (celui qui n'est pas nul ; 500
        // ici, les deux étant non nuls dans cette fixture).
        if f.chiffre == kesh_core::accounting::vat_form::CHIFFRE_AVOIR {
            assert!(!contient(&l, &attendu), "510 sans 500 nul : {l:?}");
            continue;
        }
        assert!(contient(&l, &attendu), "{attendu} absent : {l:?}");
    }
    for texte in [
        "TITREFORM",
        "NOMPERIODE",
        // Story 83-6 (revue P1, L3) : la ligne « Période » de l'en-tête a aussi son « : » collé au mot.
        "Période: ",
        // Story 83-6 (solde, 83-3b L1) : « : » sans espace avant, comme le reste du PDF
        // (C-3b : deux-points en dur, non dans une locale).
        "LIBUID: CHE-109.322.551",
        "LIBETABLI: 10.07.2025",
        "SECTIONI",
        "SECTIONII",
        "SECTIONIII",
        "LIBTOTDU",
        "LIBTOTPREAL",
    ] {
        assert!(contient(&l, texte), "{texte} absent : {l:?}");
    }
    // Les deux taux du même chiffre de vente, et le chiffre ancien.
    assert!(contient(
        &l,
        &format!("{CHIFFRE_VENTE_NORMAL_2024} LIBVENTE0 8,1 % 1'000.00 81.00")
    ));
    assert!(contient(
        &l,
        &format!("{CHIFFRE_VENTE_NORMAL_2024} LIBVENTE1 7,7 % 100.00 7.70")
    ));
    assert!(contient(
        &l,
        &format!("{CHIFFRE_VENTE_NORMAL_2018} LIBVENTE2 7,7 % -10.00 -0.77")
    ));
    // Les sections dans l'ordre : I, II, III.
    let rang = |t: &str| l.iter().position(|x| x.contains(t)).unwrap();
    assert!(rang("SECTIONI") < rang("SECTIONII") && rang("SECTIONII") < rang("SECTIONIII"));
}

#[test]
fn numero_tva_omis_sans_inscription() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let ctx = PdfContext::fr_ch_default("Societe Test");
    let mut e = entete();
    e.vat_number = None;
    let pdf = render_vat_form_pdf(&form, &ctx, &e, &labels(&form)).unwrap();
    let l = lignes(&pdf);
    assert!(!contient(&l, "LIBUID"), "{l:?}");
    assert!(contient(&l, "LIBETABLI"));
}

#[test]
fn provisoire_si_et_seulement_si_la_periode_l_est() {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    assert!(!contient(&lignes(&rendre(&form)), "MENTIONPROVISOIRE"));
    form.period.provisional = true;
    assert!(contient(&lignes(&rendre(&form)), "MENTIONPROVISOIRE"));
}

#[test]
fn le_bloc_des_avertissements_si_et_seulement_s_il_y_en_a() {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let l = lignes(&rendre(&form));
    assert!(!contient(&l, "COMPTEAVERT") && !contient(&l, "NONDEPOSABLE"));

    // Un avertissement non bloquant nommant une ligne : le bloc, sans la mention.
    form.warnings = vec![AvertissementFormulaire::de_ligne(
        CodeAvertissementFormulaire::DeclaredBaseIgnored,
        4,
    )];
    let l = lignes(&rendre(&form));
    assert!(contient(&l, "COMPTEAVERT"));
    assert!(
        contient(&l, "TITREVAT_FORM_DECLARED_BASE_IGNORED 1"),
        "{l:?}"
    );
    assert!(!contient(&l, "NONDEPOSABLE"));

    // Deux avertissements bloquants d'un même code, sans `lineId` : compte 2
    // (avertissements, non lignes), et la mention du dépôt.
    form.warnings.push(AvertissementFormulaire::nouveau(
        CodeAvertissementFormulaire::BoxUnresolved,
    ));
    form.warnings.push(AvertissementFormulaire::nouveau(
        CodeAvertissementFormulaire::BoxUnresolved,
    ));
    let l = lignes(&rendre(&form));
    assert!(contient(&l, "TITREVAT_FORM_BOX_UNRESOLVED 2"), "{l:?}");
    assert!(contient(&l, "NONDEPOSABLE"));
    // L'ordre des codes est celui de `ALL`.
    let rang = |t: &str| l.iter().position(|x| x.contains(t)).unwrap();
    assert!(rang("TITREVAT_FORM_DECLARED_BASE_IGNORED") < rang("TITREVAT_FORM_BOX_UNRESOLVED"));
}

/// Story 86-9 (revue Pt2p2, L1) — les lignes non comptées, chacune avec son écriture et
/// son montant, puis leur total, avant la section I ; aucune section sans elles.
#[test]
fn les_lignes_non_comptees_et_leur_total_avant_les_chiffres() {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let l = lignes(&rendre(&form));
    assert!(!contient(&l, "TITRENONCOMPTEES") && !contient(&l, "TOTALNONCOMPTE"));
    for (n, montant) in [(12, dec!(1000)), (13, dec!(81))] {
        let mut w = AvertissementFormulaire::de_ligne(
            CodeAvertissementFormulaire::LineNotServedByMethod,
            n,
        );
        w.entry_number = Some(n);
        w.amount = Some(montant);
        form.warnings.push(w);
    }
    let l = lignes(&rendre(&form));
    assert!(
        contient(&l, "ECRITURE 12 \u{97} TEXTENONCOMPTEE0 1'000.00"),
        "{l:?}"
    );
    assert!(
        contient(&l, "ECRITURE 13 \u{97} TEXTENONCOMPTEE1 81.00"),
        "{l:?}"
    );
    let rang = |t: &str| l.iter().position(|x| x.contains(t)).unwrap();
    assert!(rang("TITRENONCOMPTEES") < rang("TOTALNONCOMPTE"));
    assert!(rang("TOTALNONCOMPTE") < rang("SECTIONI"));
}

/// La ligne unique d'un chiffre d'acquisition à deux taux est celle de
/// `merge_acquisitions` : taux le plus élevé, base ≠ somme des bases, impôt =
/// `merged_tax` arrondi au centime.
#[test]
fn la_ligne_unique_d_acquisition_est_celle_de_la_crate() {
    let acq = acquisitions_deux_taux();
    let form = formulaire_a_montants_uniques(ventes(), acq.clone());
    let l = lignes(&rendre(&form));
    let attendu = merge_acquisitions(&[
        kesh_vat::RatedTurnover {
            tax_rate: kesh_vat::TaxRate::from_hundredths(810).unwrap(),
            turnover: kesh_vat::Amount::from_cents(10_000),
        },
        kesh_vat::RatedTurnover {
            tax_rate: kesh_vat::TaxRate::from_hundredths(260).unwrap(),
            turnover: kesh_vat::Amount::from_cents(10_000),
        },
    ])
    .unwrap()
    .unwrap();
    let impot = round(attendu.merged_tax, Rounding::Cent).unwrap();
    let base = Decimal::new(attendu.line.turnover.cents(), 2);
    assert_ne!(base, dec!(200), "la base n'est pas la somme des bases");
    let texte = format!(
        "{CHIFFRE_ACQUISITION_2024} TOTALACQ 8,1 % {} {}",
        format_swiss_amount(base),
        format_swiss_amount(Decimal::new(impot.cents(), 2))
    );
    assert!(contient(&l, &texte), "{texte} absent : {l:?}");
    assert!(contient(&l, "TAUXREUNIS"));
    // La fonction pure rend la même ligne.
    assert_eq!(acquisition_fusionnee(&acq), Some(attendu));
    // Les lignes par taux restent.
    assert!(contient(&l, "LIBACQ0") && contient(&l, "LIBACQ1"));
}

#[test]
fn pas_de_ligne_unique_pour_un_seul_taux() {
    let acq = vec![par_taux(
        CHIFFRE_ACQUISITION_2024,
        dec!(8.10),
        dec!(100),
        dec!(8.10),
    )];
    let l = lignes(&rendre(&formulaire_a_montants_uniques(ventes(), acq)));
    assert!(contient(&l, "LIBACQ0"));
    assert!(
        !contient(&l, "TOTALACQ") && !contient(&l, "TAUXREUNIS"),
        "{l:?}"
    );
}

/// Une base qui n'est pas au centime omet la ligne unique et sa mention ; les
/// lignes par taux restent.
#[test]
fn pas_de_ligne_unique_si_une_base_n_est_pas_au_centime() {
    let mut acq = acquisitions_deux_taux();
    acq[1].base = dec!(100.005);
    assert_eq!(acquisition_fusionnee(&acq), None);
    let l = lignes(&rendre(&formulaire_a_montants_uniques(ventes(), acq)));
    assert!(contient(&l, "LIBACQ0") && contient(&l, "LIBACQ1"));
    assert!(
        !contient(&l, "TOTALACQ") && !contient(&l, "TAUXREUNIS"),
        "{l:?}"
    );
}

#[test]
fn la_conversion_de_la_ligne_fusionnee_est_exacte() {
    let m = acquisition_fusionnee(&acquisitions_deux_taux()).unwrap();
    let e = ligne_fusionnee_en_decimal(&m).unwrap();
    assert_eq!(e.rate, dec!(8.10));
    assert_eq!(Decimal::new(m.line.turnover.cents(), 2), e.base);
    assert!(m.merged_tax.is_exact());
    assert_eq!(
        e.tax * dec!(100),
        e.base * e.rate,
        "impôt exact = base × taux"
    );
}

/// Un libellé de 200 caractères passe à la ligne ; le montant reste dans sa
/// colonne (même abscisse qu'avec un libellé court) et s'aligne sur la dernière
/// ligne du libellé.
#[test]
fn un_libelle_long_passe_a_la_ligne_sans_deplacer_le_montant() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let montant = format_swiss_amount(form.chiffre(CHIFFRE_OPTION).unwrap());
    let abscisse = |labels: &VatFormPdfLabels| {
        let pdf = render_vat_form_pdf(
            &form,
            &PdfContext::fr_ch_default("Societe Test"),
            &entete(),
            labels,
        )
        .unwrap();
        let p = poses(&pdf);
        let m = p
            .iter()
            .find(|x| x.texte == montant)
            .expect("montant")
            .clone();
        (m, p)
    };
    let court = labels(&form);
    let (m_court, _) = abscisse(&court);
    let mut long = labels(&form);
    let mot = "Libelle ";
    long.boxes
        .insert(CHIFFRE_OPTION, mot.repeat(25).trim().to_string());
    assert!(long.boxes[&CHIFFRE_OPTION].chars().count() >= 199);
    let (m_long, p) = abscisse(&long);
    assert!(
        (m_court.x_pt - m_long.x_pt).abs() < 0.01,
        "abscisse du montant"
    );
    let morceaux: Vec<_> = p
        .iter()
        .filter(|x| x.texte.starts_with("Libelle"))
        .collect();
    assert!(
        morceaux.len() >= 2,
        "le libellé passe à la ligne : {morceaux:?}"
    );
    let dernier = morceaux.last().unwrap();
    assert!(
        (dernier.y_pt - m_long.y_pt).abs() < 0.01,
        "montant sur la dernière ligne"
    );
    // Aucune ligne du libellé ne déborde sur la colonne du montant.
    for m in &morceaux {
        let fin = m.x_pt + largeur_mm(&m.texte, FONT_SIZE_PT, false) * 72.0 / 25.4;
        assert!(fin < m_long.x_pt, "{m:?} déborde");
    }
}

/// Story 120-8 (#1420) — chaque en-tête de colonne finit sur le bord de sa
/// colonne, comme les montants qu'il surmonte.
#[test]
fn les_en_tetes_de_colonnes_finissent_sur_le_bord_de_leur_colonne() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    let p = poses(&rendre(&form));
    for (jeton, bord) in [
        ("COLTAUX", TAUX_DROITE_MM),
        ("COLBASE", BASE_DROITE_MM),
        ("COLIMPOT", AMOUNT_RIGHT_MM),
        ("COLMONTANT", AMOUNT_RIGHT_MM),
    ] {
        let t = p
            .iter()
            .find(|x| x.texte == jeton)
            .unwrap_or_else(|| panic!("en-tête {jeton}"));
        let fin = t.x_pt * 25.4 / 72.0 + largeur_mm(&t.texte, FONT_SIZE_PT, true);
        assert!((fin - bord).abs() < 0.01, "{jeton} finit à {fin:.3} mm");
    }
}

#[test]
fn couper_en_lignes_coupe_dans_le_mot_en_dernier_recours() {
    assert!(couper_en_lignes("", 50.0, false).is_empty());
    assert_eq!(couper_en_lignes("deux mots", 100.0, false), ["deux mots"]);
    let long = "x".repeat(200);
    let l = couper_en_lignes(&long, 20.0, false);
    assert!(l.len() > 1);
    assert_eq!(l.concat(), long);
    assert!(l.iter().all(|s| largeur_mm(s, FONT_SIZE_PT, false) <= 20.0));
    // Colonne plus étroite qu'un caractère : un caractère par ligne, sans boucle.
    assert_eq!(couper_en_lignes("ab", 0.1, false), ["a", "b"]);
}

/// Un formulaire tout à zéro s'imprime avec ses zéros (aucun message « vide ») :
/// il porte 200 et 500.
#[test]
fn un_formulaire_tout_a_zero_s_imprime() {
    let mut form = formulaire_a_montants_uniques(Vec::new(), Vec::new());
    for f in &mut form.figures {
        f.amount = Decimal::ZERO;
    }
    let pdf = rendre(&form);
    assert!(pdf.len() > 500);
    let l = lignes(&pdf);
    assert!(
        contient(
            &l,
            &format!(
                "{} LIBC{} 0.00",
                CHIFFRES_DU_FORMULAIRE[0], CHIFFRES_DU_FORMULAIRE[0]
            )
        ),
        "{l:?}"
    );
    assert!(
        contient(
            &l,
            &format!("{CHIFFRE_IMPOT_DU} LIBC{CHIFFRE_IMPOT_DU} 0.00")
        ),
        "{l:?}"
    );
}

/// L'avoir s'imprime au lieu du montant à payer quand celui-ci est nul ; le
/// solde arrondi suit si demandé.
#[test]
fn l_avoir_et_le_solde_arrondi() {
    use kesh_core::accounting::vat_form::CHIFFRE_AVOIR;
    let mut form = formulaire_a_montants_uniques(Vec::new(), Vec::new());
    for f in &mut form.figures {
        if f.chiffre == CHIFFRE_IMPOT_DU {
            f.amount = Decimal::ZERO;
        }
    }
    form.round_payable_to_5ct = true;
    form.totals.payable_rounded = dec!(-510.05);
    let l = lignes(&rendre(&form));
    assert!(
        contient(&l, &format!("{CHIFFRE_AVOIR} LIBC{CHIFFRE_AVOIR} 510.07")),
        "{l:?}"
    );
    assert!(!contient(&l, &format!("{CHIFFRE_IMPOT_DU} LIBC")), "{l:?}");
    assert!(contient(&l, "SOLDEARRONDI 510.05"), "{l:?}");
}

// ---------------------------------------------------------------------------
// Story 83-3b (AC-10) — corrections de l'impôt préalable et part non déductible
// ---------------------------------------------------------------------------

use kesh_core::accounting::vat_codes::VatCodeKind;
use kesh_core::accounting::vat_form::{
    CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_DEGREVEMENT_ULTERIEUR, CHIFFRE_PREALABLE_CHARGES,
    CorrectionDuFormulaire, PartNonDeductible,
};

fn correction(chiffre: u16, n: i64, reason: &str, amount: Decimal) -> CorrectionDuFormulaire {
    CorrectionDuFormulaire {
        chiffre,
        entry_id: 900 + n,
        entry_number: 70 + n,
        entry_date: d(2025, 6, 3),
        vat_code_id: 4,
        vat_code: "CORR".into(),
        reason: reason.into(),
        amount,
    }
}

fn part(code: &str, rate: Option<Decimal>) -> PartNonDeductible {
    let attendu = |v: Decimal| rate.map(|_| v);
    PartNonDeductible {
        vat_code_id: 5,
        vat_code: code.into(),
        kind: VatCodeKind::Purchase,
        chiffre: Some(CHIFFRE_PREALABLE_CHARGES),
        category: Some("normal".into()),
        rate,
        deductible_pct: dec!(50),
        base: dec!(1234.50),
        expected_tax: attendu(dec!(99.99)),
        expected_deductible: attendu(dec!(49.99)),
        expected_non_deductible: attendu(dec!(50.01)),
        deducted_tax: dec!(98.76),
    }
}

/// Un formulaire à deux corrections au 415, une au 410, et deux parts non
/// déductibles (dont une à taux inconnu).
fn formulaire_avec_corrections() -> FormulaireTva {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    form.corrections = vec![
        correction(
            CHIFFRE_DEGREVEMENT_ULTERIEUR,
            1,
            "MOTIFDEGREVEMENT",
            dec!(12.34),
        ),
        correction(CHIFFRE_CORRECTION_PREALABLE, 2, "MOTIFPRIVE", dec!(-30.21)),
        correction(CHIFFRE_CORRECTION_PREALABLE, 3, "MOTIFMIXTE", dec!(-20.43)),
    ];
    form.non_deductible = vec![part("CODEND", Some(dec!(8.10))), part("CODEINC", None)];
    form
}

/// Les lignes du PDF, le tiret cadratin rendu lisible : l'extracteur décode en
/// Latin-1, où le `0x97` de WinAnsi se lit `\u{97}`.
fn lignes_tirets(pdf: &[u8]) -> Vec<String> {
    lignes(pdf)
        .into_iter()
        .map(|l| l.replace('\u{97}', "—"))
        .collect()
}

#[test]
fn les_corrections_par_chiffre_avec_motif_et_montant() {
    let l = lignes_tirets(&rendre(&formulaire_avec_corrections()));
    assert!(contient(&l, "TITRECORRECTIONS"), "{l:?}");
    let rang = |t: &str| {
        l.iter()
            .position(|x| x.contains(t))
            .unwrap_or_else(|| panic!("{t} : {l:?}"))
    };
    // Le titre de section après les chiffres (section III comprise).
    assert!(rang("SECTIONIII") < rang("TITRECORRECTIONS"));
    // Chaque chiffre par son libellé, dans l'ordre des entrées.
    let entete = |c: u16| format!("{c} LIBC{c}");
    let i410 = l
        .iter()
        .rposition(|x| x == &entete(CHIFFRE_DEGREVEMENT_ULTERIEUR))
        .expect("en-tête du 410");
    let i415 = l
        .iter()
        .rposition(|x| x == &entete(CHIFFRE_CORRECTION_PREALABLE))
        .expect("en-tête du 415");
    assert!(i410 < i415);
    assert!(contient(
        &l,
        "03.06.2025, ECRITURE 71, CORR — MOTIFDEGREVEMENT 12.34"
    ));
    assert!(contient(
        &l,
        "03.06.2025, ECRITURE 72, CORR — MOTIFPRIVE -30.21"
    ));
    assert!(contient(&l, "MOTIFMIXTE -20.43"));
    assert!(rang("MOTIFPRIVE") > i415 && rang("MOTIFDEGREVEMENT") > i410);
}

#[test]
fn la_part_non_deductible_et_le_taux_inconnu() {
    let l = lignes_tirets(&rendre(&formulaire_avec_corrections()));
    let rang = |t: &str| {
        l.iter()
            .position(|x| x.contains(t))
            .unwrap_or_else(|| panic!("{t} : {l:?}"))
    };
    assert!(rang("TITRECORRECTIONS") < rang("TITRENONDED"));
    assert!(contient(&l, "NOTENONDED"));
    assert!(contient(&l, "CODEND — 8,1 % — PARTCODE: 50 %"), "{l:?}");
    for t in [
        "LIBNDBASE 1'234.50",
        "LIBTVAATT 99.99",
        "LIBDEDATT 49.99",
        "LIBNONDEDATT 50.01",
        "LIBDEDUIT 98.76",
    ] {
        assert!(contient(&l, t), "{t} : {l:?}");
    }
    // Taux inconnu : la mention au lieu des trois attendus ; base et déduit imprimés.
    let i = rang("CODEINC — TAUXINCONNU — PARTCODE: 50 %");
    let suite = &l[i + 1..i + 6];
    assert!(suite[0].starts_with("LIBNDBASE"), "{suite:?}");
    for (j, lib) in ["LIBTVAATT", "LIBDEDATT", "LIBNONDEDATT"]
        .iter()
        .enumerate()
    {
        assert_eq!(suite[j + 1], format!("{lib}: TAUXINCONNU"), "{suite:?}");
    }
    assert!(suite[4].starts_with("LIBDEDUIT 98.76"), "{suite:?}");
}

/// L'espace insécable lie le taux et « % » à la coupe, puis s'imprime en espace ordinaire
/// (U+00A0 et U+202F n'ont pas d'octet imprimable en WinAnsi : `lopdf` les retirerait).
#[test]
fn le_taux_et_son_signe_ne_se_coupent_pas() {
    let texte = format!("AAAA BBBB 8,1{}% CCCC", '\u{a0}');
    let largeur = largeur_mm("AAAA BBBB 8,1", FONT_SIZE_PT, false);
    let lignes = couper_en_lignes(&texte, largeur + 0.5, false);
    assert!(lignes.iter().all(|l| !l.starts_with('%')), "{lignes:?}");
    assert!(lignes.iter().any(|l| l.contains("8,1 %")), "{lignes:?}");
    assert!(lignes.iter().all(|l| !l.contains('\u{a0}')), "{lignes:?}");
}

/// Une U+00A0 de tête ou de queue ne laisse ni espace parasite ni double espace ; le mot réduit
/// à ces blancs est sauté ; le taux et son signe restent liés.
#[test]
fn une_espace_insecable_de_bord_ne_laisse_aucune_espace_parasite() {
    let nb = '\u{a0}';
    let coupe = |t: &str| couper_en_lignes(t, 100.0, false);
    assert_eq!(coupe(&format!("a{nb}")), vec!["a"]);
    assert_eq!(coupe(&format!("a {nb}b")), vec!["a b"]);
    assert_eq!(coupe(&format!("{nb}a")), vec!["a"]);
    assert_eq!(coupe(&format!("a {nb} b")), vec!["a b"]);
    assert!(coupe(&nb.to_string()).is_empty());
    assert_eq!(coupe(&format!("x 8,1{nb}% y")), vec!["x 8,1 % y"]);
}

/// Lecture de l'**octet brut** du flux de la page (non compressé sous `cargo test`, chaque
/// texte en hexadécimal) : entre « 8,1 » et « % », l'octet est 0x20 — ni 0xA0, ni rien.
#[test]
fn l_espace_entre_le_taux_et_son_signe_est_l_octet_0x20_du_flux() {
    let pdf = rendre(&formulaire_avec_corrections());
    let flux = String::from_utf8_lossy(&pdf).to_ascii_lowercase();
    // « 8,1 » = 38 2c 31 ; « % » = 25 ; l'espace ordinaire = 20.
    assert!(flux.contains("382c312025"), "octet 0x20 absent");
    assert!(!flux.contains("382c3125"), "espace supprimée");
    assert!(!flux.contains("382c31a025"), "octet 0xA0 imprimé");
    assert!(!flux.contains("382c3120a025") && !flux.contains("382c31a02025"));
}

#[test]
fn sans_correction_ni_part_non_deductible_aucune_des_deux_sections() {
    let l = lignes(&rendre(&formulaire_a_montants_uniques(
        ventes(),
        Vec::new(),
    )));
    assert!(!contient(&l, "TITRECORRECTIONS") && !contient(&l, "TITRENONDED"));
}

/// AC-10 (c) — rien à écrire : le bloc des avertissements de 83-2a imprime les
/// titres des deux avertissements de 83-4a.
#[test]
fn les_deux_avertissements_de_83_4a_au_bloc() {
    let mut form = formulaire_avec_corrections();
    form.warnings = vec![
        AvertissementFormulaire::nouveau(CodeAvertissementFormulaire::NonDeductibleNotSplit),
        AvertissementFormulaire::nouveau(CodeAvertissementFormulaire::CorrectionNegative),
    ];
    let l = lignes(&rendre(&form));
    assert!(
        contient(&l, "TITREVAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT 1"),
        "{l:?}"
    );
    assert!(contient(&l, "TITREVAT_FORM_CORRECTION_NEGATIVE 1"), "{l:?}");
}

/// Un motif de 500 caractères en mots passe à la ligne ; le montant reste dans
/// sa colonne (même abscisse qu'avec un motif court), sur la dernière ligne, et
/// aucune ligne du libellé ne déborde sur lui — libellés de test de 60 caractères.
#[test]
fn un_motif_long_passe_a_la_ligne_sans_deplacer_le_montant() {
    let rendu = |motif: &str| {
        let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
        form.corrections = vec![correction(
            CHIFFRE_CORRECTION_PREALABLE,
            1,
            motif,
            dec!(-777.77),
        )];
        let mut lb = labels(&form);
        lb.column_entry = "E".repeat(60);
        lb.corrections_title = "T".repeat(60);
        let pdf = render_vat_form_pdf(
            &form,
            &PdfContext::fr_ch_default("Societe Test"),
            &entete(),
            &lb,
        )
        .unwrap();
        poses(&pdf)
    };
    let montant = |p: &[crate::texte_pdf::TextePose]| {
        p.iter()
            .find(|x| x.texte == "-777.77")
            .expect("montant")
            .clone()
    };
    let court = rendu("court");
    let long_motif = "Motif ".repeat(84).trim().to_string();
    assert!(long_motif.chars().count() >= 500);
    let long = rendu(&long_motif);
    let (m_court, m_long) = (montant(&court), montant(&long));
    assert!(
        (m_court.x_pt - m_long.x_pt).abs() < 0.01,
        "abscisse du montant"
    );
    let morceaux: Vec<_> = long.iter().filter(|x| x.texte.contains("Motif")).collect();
    assert!(
        morceaux.len() >= 3,
        "le motif passe à la ligne : {morceaux:?}"
    );
    assert!((morceaux.last().unwrap().y_pt - m_long.y_pt).abs() < 0.01);
    for m in long
        .iter()
        .filter(|x| x.texte.contains("Motif") || x.texte.contains("EEEE"))
    {
        let fin = m.x_pt + largeur_mm(&m.texte, FONT_SIZE_PT, false) * 72.0 / 25.4;
        if (m.y_pt - m_long.y_pt).abs() < 0.01 || m.y_pt > m_long.y_pt {
            assert!(fin < m_long.x_pt, "{m:?} déborde");
        }
    }
}

/// Le motif est un texte libre : un saut de ligne, une tabulation et un
/// caractère hors cp1252 ne font jamais échouer le rendu.
#[test]
fn un_motif_a_emoji_et_saut_de_ligne_rend_un_pdf_valide() {
    let mut form = formulaire_a_montants_uniques(ventes(), Vec::new());
    form.corrections = vec![correction(
        CHIFFRE_CORRECTION_PREALABLE,
        1,
        "Part\nprivée\tdu 🚗 véhicule",
        dec!(-5),
    )];
    let pdf = rendre(&form);
    assert!(pdf.starts_with(b"%PDF-1."));
    let l = lignes(&pdf);
    assert!(
        contient(&l, "Part priv"),
        "sauts de ligne en espaces : {l:?}"
    );
}

// ---------------------------------------------------------------------------
// Story 86-5b (AC-17, AC-26) — le PDF d'une méthode simple
// ---------------------------------------------------------------------------

use crate::vat_form_fixture::formulaire_tdfn;
use kesh_core::accounting::vat_form::CHIFFRE_PAR_ACTIVITE;

/// Une ligne par activité au chiffre 323, dans l'ordre de `suppliesPerActivity`,
/// avec son libellé, son taux net (forme de la langue), son chiffre d'affaires
/// TVA comprise et son impôt ; « — » pour le taux et l'impôt d'une activité sans
/// taux net (M1, M3).
#[test]
fn le_pdf_tdfn_imprime_une_ligne_par_activite() {
    let form = formulaire_tdfn();
    let l = lignes_tirets(&rendre(&form));
    let c = CHIFFRE_PAR_ACTIVITE;
    for attendu in [
        format!("{c} LIBACT0 6,2 % 1'200.00 74.40"),
        format!("{c} LIBACT1 6,2 % 500.00 31.00"),
        format!("{c} LIBACT2 — 50.00 —"),
    ] {
        assert!(contient(&l, &attendu), "{attendu} absent : {l:?}");
    }
    let rang = |t: &str| {
        l.iter()
            .position(|x| x.contains(t))
            .unwrap_or_else(|| panic!("{t} : {l:?}"))
    };
    // Après l'en-tête des colonnes de la section II, avant les acquisitions et le 399.
    assert!(rang("SECTIONII") < rang("LIBACT0"));
    assert!(rang("LIBACT0") < rang("LIBACT1") && rang("LIBACT1") < rang("LIBACT2"));
    assert!(rang("LIBACT2") < rang("LIBACQ0") && rang("LIBACQ0") < rang("LIBTOTDU"));
}

/// Le 399 et le 479 s'impriment en méthode simple (C-5b-3 amendé, Q-5b-5) ; le 415
/// est en section II, jamais en section I ; 500 et 510 hors de la section I (M3).
#[test]
fn le_pdf_tdfn_imprime_399_415_et_479() {
    let form = formulaire_tdfn();
    let l = lignes(&rendre(&form));
    assert!(contient(&l, "LIBTOTDU 113.50"), "{l:?}");
    assert!(contient(&l, "LIBTOTPREAL -10.00"), "{l:?}");
    assert!(contient(&l, "415 LIBC415 10.00"), "{l:?}");
    let rang = |t: &str| l.iter().position(|x| x.contains(t)).unwrap();
    assert!(rang("SECTIONII") < rang("LIBC415") && rang("LIBC415") < rang("LIBTOTPREAL"));
    assert!(rang("LIBC299") < rang("SECTIONII"));
}

/// En méthode effective, rien ne s'imprime pour les activités (`None`).
#[test]
fn aucune_ligne_d_activite_en_methode_effective() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    assert!(form.supplies_per_activity.is_none());
    let l = lignes(&rendre(&form));
    assert!(!contient(&l, "LIBACT"), "{l:?}");
}

/// Taux d'une activité en `en-CH` : la forme du formateur serveur (M20).
#[test]
fn le_taux_d_une_activite_suit_la_langue() {
    let form = formulaire_tdfn();
    let mut lb = labels(&form);
    lb.rate_language = LangueTaux::En;
    let pdf = render_vat_form_pdf(
        &form,
        &PdfContext::fr_ch_default("Societe Test"),
        &entete(),
        &lb,
    )
    .unwrap();
    let l = lignes(&pdf);
    assert!(
        contient(
            &l,
            &format!("{CHIFFRE_PAR_ACTIVITE} LIBACT0 6.2 % 1'200.00 74.40")
        ),
        "{l:?}"
    );
}

/// Revue P1 (L1) — l'impôt d'une activité s'imprime arrondi au centime, le 399 est
/// l'arrondi de la somme **exacte** : deux activités de base 100.25 à 6,2 %
/// (impôt exact 6.2155 chacune) impriment 6.22 et 6.22, et le 399 12.43 — la
/// somme des lignes imprimées (12.44) diffère d'un centime du total, comme le dit
/// le manuel.
#[test]
fn l_impot_d_une_activite_s_arrondit_a_l_impression_seulement() {
    let mut form = formulaire_tdfn();
    let taux = dec!(6.20);
    let activites = form.supplies_per_activity.as_mut().unwrap();
    activites.truncate(2);
    for a in activites.iter_mut() {
        a.rate = Some(taux);
        a.base = dec!(100.25);
        a.tax = Some(a.base * taux / Decimal::ONE_HUNDRED);
    }
    form.acquisitions.clear();
    form.totals.tax_due = activites.iter().filter_map(|a| a.tax).sum();
    assert_eq!(form.totals.tax_due, dec!(12.431));
    let l = lignes(&rendre(&form));
    let c = CHIFFRE_PAR_ACTIVITE;
    assert!(
        contient(&l, &format!("{c} LIBACT0 6,2 % 100.25 6.22")),
        "{l:?}"
    );
    assert!(
        contient(&l, &format!("{c} LIBACT1 6,2 % 100.25 6.22")),
        "{l:?}"
    );
    assert!(contient(&l, "LIBTOTDU 12.43"), "{l:?}");
}

/// Revue P1 (T2-L4, M21) — l'en-tête de la part non déductible ne coupe jamais une
/// ligne avant le « % » d'un taux : pour chaque longueur de code de 1 à 80
/// caractères, aucune ligne imprimée ne commence par « % », et chaque « 8,1 » y est
/// suivi de « % » sur la même ligne. Retirer l'appel à `taux_colle` fait rougir ce
/// test (une longueur au moins coupe entre le taux et son signe).
#[test]
fn l_en_tete_de_la_part_non_deductible_garde_le_taux_et_son_signe() {
    for n in 1..=80 {
        let mut form = formulaire_avec_corrections();
        form.non_deductible = vec![part(&"X".repeat(n), Some(dec!(8.10)))];
        let l = lignes_tirets(&rendre(&form));
        assert!(
            !l.iter().any(|x| x.trim_start().starts_with('%')),
            "{n} : {l:?}"
        );
        for x in l.iter().filter(|x| x.contains("8,1")) {
            assert!(x.contains("8,1 %"), "{n} : {x:?} dans {l:?}");
        }
    }
}

/// Story 86-9 (revue Pt2p4) — les en-têtes de la section II, aux libellés de la TDFN
/// en français et en allemand : chacun passe à la ligne dans sa colonne, et aucun
/// morceau n'en chevauche un autre de la même ligne. « Taux net » et « Chiffre
/// d'affaires TVA comprise » se chevauchaient.
#[test]
fn les_en_tetes_de_la_section_ii_ne_se_chevauchent_pas() {
    let form = formulaire_a_montants_uniques(ventes(), Vec::new());
    for (taux, base, impot) in [
        ("Taux net", "Chiffre d'affaires TVA comprise", "Impot"),
        (
            "Taux forfaitaire",
            "Chiffre d'affaires TVA comprise",
            "Impot",
        ),
        ("Pauschalsteuersatz", "Umsatz inkl. MWST", "Steuer"),
    ] {
        let mut lb = labels(&form);
        lb.column_rate = taux.into();
        lb.column_base = base.into();
        lb.column_tax = impot.into();
        let pdf = render_vat_form_pdf(
            &form,
            &PdfContext::fr_ch_default("Societe Test"),
            &entete(),
            &lb,
        )
        .unwrap();
        let morceaux: Vec<_> = poses(&pdf)
            .into_iter()
            .filter(|p| {
                [taux, base, impot]
                    .iter()
                    .any(|l| l.contains(p.texte.as_str()))
            })
            .filter(|p| p.texte.len() >= 3)
            .collect();
        let du_libelle = |l: &str| {
            morceaux
                .iter()
                .filter(|p| l.contains(p.texte.as_str()))
                .map(|p| p.texte.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(du_libelle(base), base, "{morceaux:?}");
        for (i, a) in morceaux.iter().enumerate() {
            for b in &morceaux[i + 1..] {
                if (a.y_pt - b.y_pt).abs() >= 0.01 {
                    continue;
                }
                let (g, d) = if a.x_pt < b.x_pt { (a, b) } else { (b, a) };
                let fin = g.x_pt + largeur_mm(&g.texte, FONT_SIZE_PT, true) * 72.0 / 25.4;
                assert!(fin < d.x_pt, "{g:?} chevauche {d:?}");
            }
        }
    }
}
