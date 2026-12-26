//! Tests sans base du service des décomptes déposés (Story 84-3a) : statut
//! d'une période (AC-7), écarts du brouillon périmé (AC-10), type de dépôt et
//! référence métier (C-3a-10), arrondi (C-3a-9), montant calculé (C-3a-18).
//! Fixtures fictives ; aucun nom de code du jeu suisse.

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{CHIFFRE_CONTRE_PRESTATIONS, CHIFFRE_IMPOT_DU};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::{
    ChiffreInstantane, EnteteFige, PeriodeInstantanee, TotauxInstantanes, VatReturnStatus,
};
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use rust_decimal_macros::dec;

use super::*;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn instantane(impot: Decimal) -> InstantaneDecompte {
    InstantaneDecompte {
        format: kesh_core::accounting::vat_returns::FORMAT_INSTANTANE,
        period: PeriodeInstantanee {
            year: 2025,
            number: 1,
            periodicity: VatPeriodicity::Quarterly,
            calendar_from: d(2025, 1, 1),
            calendar_till: d(2025, 3, 31),
            from: Some(d(2025, 1, 1)),
            till: Some(d(2025, 3, 31)),
            provisional: false,
        },
        method: VatMethod::Effective,
        consideration: VatConsideration::Agreed,
        round_payable_to_5ct: false,
        figures: vec![
            ChiffreInstantane {
                chiffre: CHIFFRE_CONTRE_PRESTATIONS,
                amount: dec!(1000),
            },
            ChiffreInstantane {
                chiffre: CHIFFRE_IMPOT_DU,
                amount: impot,
            },
        ],
        supplies_per_rate: Vec::new(),
        supplies_per_activity: Vec::new(),
        acquisitions: Vec::new(),
        totals: TotauxInstantanes {
            tax_due: impot,
            input_tax: Decimal::ZERO,
            payable: impot,
            payable_rounded: impot,
            acquisition_base: Decimal::ZERO,
            acquisition_tax: Decimal::ZERO,
        },
        warnings: Vec::new(),
        corrections: Vec::new(),
        non_deductible: Vec::new(),
        header: EnteteFige {
            uid: "CHE100000012".into(),
            organisation_name: "Société fictive SA".into(),
            generation_time: 1_767_225_600,
            product_version: "0.0.0".into(),
            text280: None,
        },
        annual: None,
    }
}

fn ligne(ecriture: i64, id: i64, chiffre: Option<u16>, montant: Decimal) -> LigneInstantanee {
    LigneInstantanee {
        journal_entry_id: ecriture,
        journal_entry_line_id: id,
        entry_number: ecriture,
        entry_date: d(2025, 2, 1),
        account_id: 1,
        account_number: "3000".into(),
        vat_code_id: 7,
        vat_code: "X".into(),
        rate_category: Some("normal".into()),
        vat_role: VatLineRole::Base,
        line_amount: montant,
        form_box: chiffre,
        rate: chiffre.map(|_| dec!(8.1)),
        amount: Decimal::ZERO,
        base_amount: montant,
    }
}

fn actuel_identique(i: &InstantaneDecompte) -> EnteteActuel {
    EnteteActuel {
        uid: Some(i.header.uid.clone()),
        organisation_name: i.header.organisation_name.clone(),
    }
}

// --- AC-10 : les écarts -----------------------------------------------------

#[test]
fn aucun_ecart() {
    let i = instantane(dec!(81));
    let l = vec![ligne(1, 10, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000))];
    let e = ecarts(&i, &l, &i, &l, &actuel_identique(&i));
    assert!(e.est_vide(), "{e:?}");
}

#[test]
fn un_chiffre_qui_differe() {
    let i = instantane(dec!(81));
    let r = instantane(dec!(81.0001));
    let e = ecarts(&i, &[], &r, &[], &actuel_identique(&i));
    assert_eq!(e.figures.len(), 1);
    assert_eq!(e.figures[0].chiffre, CHIFFRE_IMPOT_DU);
    assert_eq!(e.figures[0].snapshot, dec!(81));
    assert_eq!(e.figures[0].ledger, dec!(81.0001));
    assert!(!e.est_vide());
}

#[test]
fn une_ligne_par_taux_qui_differe() {
    let i = instantane(dec!(81));
    let mut r = i.clone();
    r.supplies_per_rate
        .push(kesh_core::accounting::vat_returns::ParTauxInstantane {
            chiffre: 303,
            category: "normal".into(),
            rate: dec!(8.1),
            base: dec!(100),
            tax: dec!(8.1),
        });
    let e = ecarts(&i, &[], &r, &[], &actuel_identique(&i));
    assert_eq!(e.rates.len(), 1);
    assert_eq!(e.rates[0].list, "suppliesPerRate");
    assert_eq!(e.rates[0].snapshot_base, Decimal::ZERO);
    assert_eq!(e.rates[0].ledger_tax, Some(dec!(8.1)));
    assert!(e.figures.is_empty());
    // Story 86-5a2 (AC-7) : le JSON et l'audit d'un écart par taux ne changent
    // pas à l'octet (aucun champ d'activité, `category` et impôts présents).
    assert_eq!(
        serde_json::to_string(&e.rates[0]).unwrap(),
        r#"{"list":"suppliesPerRate","box":303,"category":"normal","rate":"8.1","snapshotBase":"0","ledgerBase":"100","snapshotTax":"0","ledgerTax":"8.1"}"#
    );
    assert_eq!(
        e.pour_audit()["rates"][0].to_string(),
        r#"{"box":303,"category":"normal","ledger_base":"100","ledger_tax":"8.1","list":"suppliesPerRate","rate":"8.1","snapshot_base":"0","snapshot_tax":"0"}"#
    );
}

/// Story 86-5a2 (AC-7) — une vente d'activité ajoutée, puis un taux net
/// supprimé : les écarts `suppliesPerActivity`, `rate` et impôts `null` sans
/// taux ; l'audit en snake_case, `category` omise.
#[test]
fn les_ecarts_par_activite_d_un_brouillon_tdfn() {
    use kesh_core::accounting::vat_returns::ParActiviteInstantane;
    let activite = |rate: Option<Decimal>, base: Decimal| ParActiviteInstantane {
        chiffre: 323,
        activity_id: 7,
        activity_number: "10001".into(),
        label: "Conseil".into(),
        rate,
        own_rate: rate.map(|_| true),
        base,
        tax: rate.map(|r| base * r / Decimal::ONE_HUNDRED),
    };
    let mut i = instantane(dec!(62));
    i.method = VatMethod::NetTaxRate;
    i.supplies_per_activity = vec![activite(Some(dec!(6.2)), dec!(1000))];
    let mut r = i.clone();
    r.supplies_per_activity = vec![activite(None, dec!(1000))];
    let e = ecarts(&i, &[], &r, &[], &actuel_identique(&i));
    assert_eq!(e.rates.len(), 2, "{e:?}");
    assert!(e.rates.iter().all(|x| x.list == "suppliesPerActivity"));
    let avec = &e.rates[0];
    assert_eq!(avec.rate, Some(dec!(6.2)));
    assert_eq!(
        (avec.snapshot_base, avec.ledger_base),
        (dec!(1000), dec!(0))
    );
    assert_eq!(
        (avec.snapshot_tax, avec.ledger_tax),
        (Some(dec!(62)), Some(dec!(0)))
    );
    let sans = &e.rates[1];
    assert_eq!(
        (sans.rate, sans.snapshot_tax, sans.ledger_tax),
        (None, None, None)
    );
    assert_eq!(
        (sans.snapshot_base, sans.ledger_base),
        (dec!(0), dec!(1000))
    );
    let json = serde_json::to_value(sans).unwrap();
    assert_eq!(json["activityId"], 7);
    assert_eq!(json["activityNumber"], "10001");
    assert_eq!(json["label"], "Conseil");
    assert!(json.get("category").is_none());
    assert!(json["rate"].is_null() && json["ledgerTax"].is_null());
    let audit = &e.pour_audit()["rates"][1];
    assert_eq!(audit["activity_id"], 7);
    assert!(audit.get("category").is_none());
    assert!(audit["rate"].is_null() && audit["snapshot_tax"].is_null());
    assert!(!e.est_vide());
}

#[test]
fn lignes_ajoutees_retirees_et_modifiees() {
    let i = instantane(dec!(81));
    let figees = vec![
        ligne(1, 10, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000)),
        ligne(2, 20, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(50)),
    ];
    // L'écriture 1 réécrite par un PUT (identifiant neuf, montant changé),
    // l'écriture 2 supprimée, l'écriture 3 neuve.
    let courantes = vec![
        ligne(1, 11, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000.0001)),
        ligne(3, 30, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(5)),
    ];
    let e = ecarts(&i, &figees, &i, &courantes, &actuel_identique(&i));
    assert_eq!((e.lines_added, e.lines_removed, e.lines_changed), (1, 1, 1));
    assert_eq!(e.line_ids.added, vec![30]);
    assert_eq!(e.line_ids.removed, vec![20]);
    assert_eq!(e.line_ids.changed, vec![11]);
}

#[test]
fn une_ligne_au_meme_montant_mais_au_code_change() {
    let i = instantane(dec!(81));
    let figees = vec![ligne(1, 10, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000))];
    let mut autre = figees[0].clone();
    autre.vat_code_id = 8;
    autre.vat_code = "Y".into();
    let e = ecarts(&i, &figees, &i, &[autre], &actuel_identique(&i));
    assert_eq!(e.lines_changed, 1);
    assert_eq!(e.lines_added + e.lines_removed, 0);
}

#[test]
fn un_put_sans_changement_n_est_pas_un_ecart() {
    // Mêmes valeurs, identifiant de ligne neuf (le PUT réécrit les lignes).
    let i = instantane(dec!(81));
    let figees = vec![ligne(1, 10, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000))];
    let courantes = vec![ligne(1, 99, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000))];
    assert!(ecarts(&i, &figees, &i, &courantes, &actuel_identique(&i)).est_vide());
}

#[test]
fn plus_de_vingt_lignes_tronquees_comptes_exacts() {
    let i = instantane(dec!(81));
    let courantes: Vec<LigneInstantanee> = (0..25)
        .map(|k| ligne(100 + k, 1000 + k, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1)))
        .collect();
    let e = ecarts(&i, &[], &i, &courantes, &actuel_identique(&i));
    assert_eq!(e.lines_added, 25);
    assert_eq!(e.line_ids.added.len(), IDENTIFIANTS_MAX);
}

#[test]
fn l_en_tete_uid_absent_ou_nom_change() {
    let i = instantane(dec!(81));
    let sans_uid = EnteteActuel {
        uid: None,
        organisation_name: i.header.organisation_name.clone(),
    };
    let e = ecarts(&i, &[], &i, &[], &sans_uid);
    assert!(e.header.uid && !e.header.organisation_name);
    let renommee = EnteteActuel {
        uid: Some(i.header.uid.clone()),
        organisation_name: "Autre nom SA".into(),
    };
    let e = ecarts(&i, &[], &i, &[], &renommee);
    assert!(!e.header.uid && e.header.organisation_name);
    assert!(!e.est_vide());
}

#[test]
fn sans_recalcul_reglage_change_ou_raison() {
    let i = instantane(dec!(81));
    let e = Ecarts::sans_recalcul(&i, &i.header.organisation_name, true, None);
    assert!(e.settings_changed && !e.header.uid && !e.est_vide());
    let raison = serde_json::json!({ "code": "VAT_FORM_UNAVAILABLE" });
    let e = Ecarts::sans_recalcul(&i, "Autre", false, Some(raison));
    assert!(e.header.organisation_name && e.reason.is_some() && !e.est_vide());
}

#[test]
fn les_ecarts_se_rendent_en_camel_case_et_l_audit_en_snake_case() {
    let i = instantane(dec!(81));
    let e = Ecarts::sans_recalcul(&i, "Autre", true, None);
    let api = serde_json::to_value(&e).unwrap();
    for cle in [
        "figures",
        "rates",
        "linesAdded",
        "linesRemoved",
        "linesChanged",
        "lineIds",
        "header",
        "settingsChanged",
    ] {
        assert!(api.get(cle).is_some(), "{cle}");
    }
    assert!(api["header"]["organisationName"].as_bool().unwrap());
    let audit = e.pour_audit();
    assert_eq!(audit["settings_changed"], true);
    assert!(audit.get("lines_added").is_some());
    assert_eq!(audit["header"]["organisation_name"], true);
    assert!(audit.get("settingsChanged").is_none());
}

// --- AC-7 : le statut d'une période ----------------------------------------

fn v(id: i64, status: VatReturnStatus, revision: i32) -> VatReturnResume {
    VatReturnResume {
        id,
        status,
        revision,
        filed_at: None,
    }
}

#[test]
fn statut_de_chaque_combinaison() {
    use VatReturnStatus::*;
    assert_eq!(statut_de_la_periode(&[]).status, "none");
    let s = statut_de_la_periode(&[v(1, Draft, 1)]);
    assert_eq!(
        (s.status, s.draft_id, s.current_return_id),
        ("draft", Some(1), None)
    );
    let s = statut_de_la_periode(&[v(1, Filed, 1)]);
    assert_eq!(
        (s.status, s.current_return_id, s.revision),
        ("filed", Some(1), Some(1))
    );
    let s = statut_de_la_periode(&[v(1, Reopened, 1), v(2, Draft, 2)]);
    assert_eq!(
        (s.status, s.current_return_id, s.draft_id),
        ("reopened", Some(1), Some(2))
    );
    let s = statut_de_la_periode(&[v(1, Superseded, 1), v(2, Filed, 2)]);
    assert_eq!(
        (s.status, s.current_return_id, s.revision),
        ("filed", Some(2), Some(2))
    );
    let s = statut_de_la_periode(&[v(1, Superseded, 1)]);
    assert_eq!(s.status, "none");
}

// --- C-3a-10 : type de dépôt et référence métier ----------------------------

#[test]
fn type_de_depot_par_genre() {
    assert_eq!(
        type_de_depot(VatReturnKind::Initial).unwrap(),
        SubmissionType::FirstFiling
    );
    assert_eq!(
        type_de_depot(VatReturnKind::Correction).unwrap(),
        SubmissionType::Corrective
    );
    // Story 84-5 (AC-14) : le type 3 est servi depuis une concordance.
    assert_eq!(
        type_de_depot(VatReturnKind::Annual).unwrap(),
        SubmissionType::AnnualReconciliation
    );
}

#[test]
fn reference_metier_avec_et_sans_identifiant() {
    let r = reference_metier(
        d(2025, 1, 1),
        d(2025, 3, 31),
        SubmissionType::FirstFiling,
        Some(i64::MAX),
    );
    assert_eq!(r, format!("kesh-2025-01-01_2025-03-31-1-{}", i64::MAX));
    assert!(r.chars().count() <= 48, "{r}");
    assert_eq!(
        reference_metier(
            d(2025, 1, 1),
            d(2025, 3, 31),
            SubmissionType::Corrective,
            None
        ),
        "kesh-2025-01-01_2025-03-31-2"
    );
}

// --- C-3a-9, C-3a-18 : arrondi et montant calculé ----------------------------

#[test]
fn le_montant_calcule_est_le_solde_arrondi_de_l_instantane() {
    let mut i = instantane(dec!(81.07));
    i.totals.payable_rounded = dec!(81.05);
    assert_eq!(montant_calcule(&i), dec!(81.05));
}

#[test]
fn avec_arrondi_ne_touche_que_le_solde_arrondi() {
    let i = instantane(dec!(81.07));
    let f = formulaire_de_l_instantane(&i);
    let cinq = avec_arrondi(f.clone(), true);
    assert!(cinq.round_payable_to_5ct);
    assert_eq!(cinq.totals.payable_rounded, dec!(81.05));
    assert_eq!(cinq.figures, f.figures, "500/510 restent le solde exact");
    let centime = avec_arrondi(cinq, false);
    assert_eq!(centime.totals.payable_rounded, dec!(81.07));
}

// ---------------------------------------------------------------------------
// Story 84-4a — raisons de refus, prescription, instant, delta pour l'audit
// ---------------------------------------------------------------------------

#[test]
fn les_raisons_de_non_reouverture_et_leur_priorite() {
    use VatReturnKind as K;
    use VatReturnStatus as S;
    assert_eq!(raison_de_non_reouverture(S::Filed, K::Initial), None);
    assert_eq!(raison_de_non_reouverture(S::Filed, K::Correction), None);
    assert_eq!(
        raison_de_non_reouverture(S::Draft, K::Correction),
        Some("not_filed")
    );
    assert_eq!(
        raison_de_non_reouverture(S::Reopened, K::Initial),
        Some("already_reopened")
    );
    assert_eq!(
        raison_de_non_reouverture(S::Superseded, K::Initial),
        Some("superseded")
    );
    // Le genre `annual` d'abord, quel que soit le statut.
    for s in [S::Draft, S::Filed, S::Reopened, S::Superseded] {
        assert_eq!(
            raison_de_non_reouverture(s, K::Annual),
            Some("annual_not_correctable")
        );
    }
}

#[test]
fn la_prescription_relative_puis_absolue() {
    assert!(notice_de_prescription(2025, d(2030, 12, 31)).is_none());
    let n = notice_de_prescription(2025, d(2031, 1, 1)).unwrap();
    assert_eq!(n.code, NOTICE_PRESCRIPTION_LIKELY);
    assert_eq!(
        n.params,
        serde_json::json!({ "year": 2025, "prescribedFrom": "2031-01-01" })
    );
    let n = notice_de_prescription(2025, d(2035, 12, 31)).unwrap();
    assert_eq!(n.code, NOTICE_PRESCRIPTION_LIKELY);
    let n = notice_de_prescription(2025, d(2036, 1, 1)).unwrap();
    assert_eq!(n.code, NOTICE_PRESCRIPTION_ABSOLUTE);
    assert_eq!(
        n.params,
        serde_json::json!({ "year": 2025, "absolutelyPrescribedFrom": "2036-01-01" })
    );
    assert!(!n.message.is_empty());
}

#[test]
fn l_instant_de_reouverture_suit_strictement_la_concordance() {
    let t = |s: &str| NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.f").unwrap();
    let maintenant = t("2025-07-15 10:00:00.123456");
    assert_eq!(
        instant_de_reouverture(maintenant, None),
        t("2025-07-15 10:00:00.123")
    );
    // Concordance antérieure : l'instant lu.
    assert_eq!(
        instant_de_reouverture(maintenant, Some(t("2025-07-15 10:00:00.122"))),
        t("2025-07-15 10:00:00.123")
    );
    // Égale (à la milliseconde) ou postérieure : filed_at + 1 ms.
    assert_eq!(
        instant_de_reouverture(maintenant, Some(t("2025-07-15 10:00:00.123"))),
        t("2025-07-15 10:00:00.124")
    );
    assert_eq!(
        instant_de_reouverture(maintenant, Some(t("2025-07-15 10:00:01.000"))),
        t("2025-07-15 10:00:01.001")
    );
}

#[test]
fn les_cles_des_notices_et_le_delta_pour_l_audit() {
    assert_eq!(
        cle_de_la_notice(NOTICE_ANNUAL_RECONCILIATION_FILED),
        "vat-return-notice-annual-reconciliation-filed"
    );
    assert_eq!(NOTICE_CODES.len(), 5);
    let a = instantane(dec!(10));
    let b = instantane(dec!(12.5));
    let v = delta_totals_pour_audit(&delta_entre_instantanes(&a, &b));
    let cles: Vec<&String> = v.as_object().unwrap().keys().collect();
    assert_eq!(cles.len(), 6);
    for cle in [
        "tax_due",
        "input_tax",
        "payable",
        "payable_rounded",
        "acquisition_base",
        "acquisition_tax",
    ] {
        assert!(v[cle]["previous"].is_string(), "{cle}");
        assert!(v[cle]["current"].is_string(), "{cle}");
        assert!(v[cle]["delta"].is_string(), "{cle}");
    }
    assert!(v.get("taxDue").is_none(), "snake_case seulement");
}

// --- Revue de code P1 ---------------------------------------------------------

/// L1 : de deux lignes codées d'une écriture, la première est retirée (la seconde
/// garde son identifiant) : « retirée » une fois, avec l'identifiant de la ligne
/// retirée, et rien de modifié.
#[test]
fn la_premiere_de_deux_lignes_retiree_s_apparie_par_identifiant() {
    let i = instantane(dec!(81));
    let premiere = ligne(1, 10, Some(CHIFFRE_CONTRE_PRESTATIONS), dec!(1000));
    let seconde = ligne(1, 11, Some(CHIFFRE_IMPOT_DU), dec!(81));
    let e = ecarts(
        &i,
        &[premiere, seconde.clone()],
        &i,
        &[seconde],
        &actuel_identique(&i),
    );
    assert_eq!(
        (e.lines_added, e.lines_removed, e.lines_changed),
        (0, 1, 0),
        "{e:?}"
    );
    assert_eq!(e.line_ids.removed, vec![10]);
}

/// C-0-20 : un réglage changé rend le brouillon périmé non accusable ; un grand
/// livre changé reste accusable.
#[test]
fn seul_le_grand_livre_change_est_accusable() {
    let i = instantane(dec!(81));
    let raison = serde_json::json!({ "code": "settings_changed" });
    assert!(
        !Ecarts::sans_recalcul(&i, &i.header.organisation_name, true, Some(raison))
            .acknowledgeable()
    );
    let r = instantane(dec!(82));
    assert!(ecarts(&i, &[], &r, &[], &actuel_identique(&i)).acknowledgeable());
    let raison = serde_json::json!({ "code": "VAT_FORM_UNAVAILABLE" });
    assert!(Ecarts::sans_recalcul(&i, "Autre", false, Some(raison)).acknowledgeable());
}

/// L10 : un refus de 84-1 que cette story ne démêle pas garde le bras générique.
#[test]
fn un_refus_non_demele_garde_le_bras_generique() {
    use kesh_core::accounting::vat_returns::RefusDecompte;
    assert!(matches!(
        demeler_refus(RefusDecompte::GenreIncompatible),
        AppError::Database(DbError::VatReturnRefused(RefusDecompte::GenreIncompatible))
    ));
    assert!(matches!(
        demeler_refus(RefusDecompte::PeriodeDifferente),
        AppError::Database(DbError::VatReturnRefused(RefusDecompte::PeriodeDifferente))
    ));
    assert!(matches!(
        demeler_refus(RefusDecompte::BrouillonExistant { existing_id: 7 }),
        AppError::VatReturnDraftExists { existing_id: 7 }
    ));
}
