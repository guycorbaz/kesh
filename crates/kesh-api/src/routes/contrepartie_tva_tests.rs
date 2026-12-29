//! Tests purs de `contrepartie_tva` (Story 82-5a, AC-2, AC-3, AC-7, AC-8) :
//! `juger_codage` (chaque provenance, chaque refus, devise avec et sans code
//! explicite), `appliquer_codage` (côtés, somme, part non déductible, devise),
//! l'audit et la vue de la revue. Fixtures fictives : aucun code du jeu suisse
//! n'est nommé.

use super::*;
use chrono::NaiveDateTime;
use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use kesh_core::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::{Account, AccountType};
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn statut(method: VatMethod) -> StatutTva {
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

fn instant() -> NaiveDateTime {
    d(2024, 1, 1).and_hms_opt(0, 0, 0).unwrap()
}

fn code(id: i64, kind: VatCodeKind, cat: Option<&str>, pct: Decimal) -> (VatCode, CodeLu) {
    let c = VatCode {
        id,
        company_id: 1,
        code: format!("C{id}"),
        label: format!("Code {id}"),
        kind: kind.as_str().to_string(),
        form_box: None,
        rate_category: cat.map(str::to_string),
        valid_effective: true,
        valid_net_tax_rate: true,
        valid_flat_rate: true,
        deductible_pct: pct,
        active: true,
        version: 1,
        created_at: instant(),
        updated_at: instant(),
        jurisdiction: "CH".into(),
        reverse_charge: false,
        activity_id: None,
    };
    let lu = CodeLu {
        kind,
        jurisdiction: kesh_core::accounting::juridiction::Juridiction::CH,
        rate_category: c.rate_category.clone(),
        methods: MethodSet {
            effective: true,
            net_tax_rate: true,
            flat_rate: true,
        },
        active: true,
        deductible_pct: pct,
        form_box: None,
        reverse_charge: false,
    };
    (c, lu)
}

fn compte_tva(id: i64, active: bool, postable: bool) -> CompteTvaDesigne {
    CompteTvaDesigne::Designe(Box::new(Account {
        id,
        company_id: 1,
        number: "2200".into(),
        name: "TVA".into(),
        account_type: AccountType::Liability,
        parent_id: None,
        active,
        role: None,
        postable,
        currency: None,
        fx_gain_account_id: None,
        fx_loss_account_id: None,
        mirror_account_id: None,
        default_vat_code_id: None,
        frozen_full_through: None,
        frozen_amounts_through: None,
        version: 1,
        created_at: instant(),
        updated_at: instant(),
    }))
}

/// Un codage lu : code retenu, statut effectif, taux 8,1, compte de TVA 99.
fn codage(choix: ChoixTva, kind: VatCodeKind, pct: Decimal, provenance: Provenance) -> Codage {
    Codage {
        choix,
        date: d(2024, 3, 1),
        code: Some(code(7, kind, Some("normal"), pct)),
        taux: Some(dec!(8.1)),
        statut: Some(statut(VatMethod::Effective)),
        compte_tva: Some(compte_tva(99, true, true)),
        provenance,
        propose: Some(7),
        confirmation_requise: false,
        ecrit: None,
        proposition_ecartee: None,
        proposition_aurait_code: false,
        avertissements: Vec::new(),
    }
}

fn ligne(account_id: i64, debit: Decimal, credit: Decimal) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: Some(5),
        foreign: None,
        vat: None,
    }
}

// ---------------------------------------------------------------------------
// juger_codage
// ---------------------------------------------------------------------------

#[test]
fn prédicat_de_devise() {
    assert!(contrepartie_en_devise("EUR", Some("EUR")));
    assert!(!contrepartie_en_devise("EUR", None));
    assert!(!contrepartie_en_devise("CHF", Some("CHF")));
    assert!(!contrepartie_en_devise("CHF", None));
    assert!(!contrepartie_en_devise("EUR", Some("USD")));
}

#[test]
fn juge_vente_proposee_base_et_tva() {
    let c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Account,
    );
    let j = juger_codage(&c, dec!(108.10), false).unwrap();
    assert_eq!(j.provenance, Provenance::Account);
    assert_eq!(j.compte_tva_id, Some(99));
    assert!(
        matches!(j.plan, PlanCodage::BaseEtTva { base, tva, .. } if base == dec!(100.00) && tva == dec!(8.10))
    );
}

#[test]
fn juge_sans_code_garde_la_provenance() {
    let mut c = Codage::sans_lecture(ChoixTva::Proposition, d(2024, 3, 1));
    assert_eq!(
        juger_codage(&c, dec!(10), false).unwrap().provenance,
        Provenance::None
    );
    c.provenance = Provenance::InputTaxNeedsConfirmation;
    let j = juger_codage(&c, dec!(10), false).unwrap();
    assert_eq!(
        (j.plan, j.provenance),
        (PlanCodage::SansCode, Provenance::InputTaxNeedsConfirmation)
    );
}

#[test]
fn juge_devise_sans_code_ou_refus_d_un_code_explicite() {
    let c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Account,
    );
    let j = juger_codage(&c, dec!(10), true).unwrap();
    assert_eq!(
        (j.plan, j.provenance),
        (PlanCodage::SansCode, Provenance::ForeignCounterparty)
    );
    // L'emporte sur `input_tax_needs_confirmation`.
    let mut i = Codage::sans_lecture(ChoixTva::Proposition, d(2024, 3, 1));
    i.provenance = Provenance::InputTaxNeedsConfirmation;
    assert_eq!(
        juger_codage(&i, dec!(10), true).unwrap().provenance,
        Provenance::ForeignCounterparty
    );
    // Sans défaut : rien à dire.
    let rien = Codage::sans_lecture(ChoixTva::Proposition, d(2024, 3, 1));
    assert_eq!(
        juger_codage(&rien, dec!(10), true).unwrap().provenance,
        Provenance::None
    );
    // Code explicite : refusé.
    let e = codage(
        ChoixTva::Code(7),
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Override,
    );
    let r = juger_codage(&e, dec!(10), true).unwrap_err();
    assert_eq!(r.code, "VALIDATION_ERROR");
    assert_eq!(
        r.details,
        serde_json::json!({ "reason": "vat_code_on_foreign_counterparty", "vatCodeId": 7 })
    );
}

#[test]
fn juge_genre_non_automatise_propose_ou_choisi() {
    for kind in [VatCodeKind::Acquisition, VatCodeKind::Correction] {
        let p = codage(ChoixTva::Proposition, kind, dec!(100), Provenance::Account);
        assert_eq!(
            juger_codage(&p, dec!(10), false).unwrap().provenance,
            Provenance::KindNotAutomated
        );
        let e = codage(ChoixTva::Code(7), kind, dec!(100), Provenance::Override);
        let r = juger_codage(&e, dec!(10), false).unwrap_err();
        assert_eq!(r.code, "VAT_CODE_KIND_NOT_AUTOMATED");
        assert_eq!(
            r.details,
            serde_json::json!({ "vatCodeId": 7, "kind": kind.as_str() })
        );
    }
}

#[test]
fn juge_taux_absent() {
    let mut c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Account,
    );
    c.taux = None;
    let r = juger_codage(&c, dec!(10), false).unwrap_err();
    assert_eq!(r.code, "VAT_RATE_MISSING_AT_DATE");
    assert_eq!(
        r.details,
        serde_json::json!({ "vatCodeId": 7, "category": "normal", "date": "2024-03-01" })
    );
}

#[test]
fn juge_compte_de_tva_trois_motifs_et_seulement_pour_une_ligne_de_tva() {
    let base = codage(
        ChoixTva::Code(7),
        VatCodeKind::Purchase,
        dec!(100),
        Provenance::Override,
    );
    for (compte, motif) in [
        (Some(CompteTvaDesigne::NonDesigne), "not_configured"),
        (None, "not_configured"),
        (Some(CompteTvaDesigne::MauvaisRole), "wrong_role"),
        (Some(compte_tva(99, false, true)), "account_unusable"),
        (Some(compte_tva(99, true, false)), "account_unusable"),
    ] {
        let mut c = base.clone();
        c.compte_tva = compte;
        let r = juger_codage(&c, dec!(54.05), false).unwrap_err();
        assert_eq!(r.code, "CONFIGURATION_REQUIRED");
        assert_eq!(
            r.details,
            serde_json::json!({ "role": "VatRecoverable", "reason": motif })
        );
        // Un centime : `BaseSeule`, le compte de TVA ne se juge pas.
        assert!(matches!(
            juger_codage(&c, dec!(0.01), false).unwrap().plan,
            PlanCodage::BaseSeule { .. }
        ));
    }
}

// ---------------------------------------------------------------------------
// appliquer_codage
// ---------------------------------------------------------------------------

fn somme(lignes: &[NewJournalEntryLine]) -> (Decimal, Decimal) {
    lignes
        .iter()
        .fold((Decimal::ZERO, Decimal::ZERO), |(d, c), l| {
            (d + l.debit, c + l.credit)
        })
}

#[test]
fn applique_vente_au_credit() {
    let mut lignes = vec![
        ligne(1, dec!(108.10), dec!(0)),
        ligne(30, dec!(0), dec!(108.10)),
    ];
    let mut c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Account,
    );
    appliquer_codage(&mut lignes, 1, &mut c, 1).unwrap();
    assert_eq!(lignes.len(), 3);
    assert_eq!(somme(&lignes), (dec!(108.10), dec!(108.10)));
    assert_eq!((lignes[1].account_id, lignes[1].credit), (30, dec!(100.00)));
    assert_eq!(lignes[1].vat.as_ref().unwrap().role, VatLineRole::Base);
    assert_eq!(lignes[1].project_id, Some(5));
    assert_eq!((lignes[2].account_id, lignes[2].credit), (99, dec!(8.10)));
    let v = lignes[2].vat.as_ref().unwrap();
    assert_eq!((v.role, v.group, v.code_id), (VatLineRole::Tax, 1, 7));
    assert_eq!(lignes[2].project_id, Some(5));
    assert!(c.ecrit.is_some());
}

#[test]
fn applique_achat_partiel_au_debit_avec_part_non_deductible() {
    let mut lignes = vec![
        ligne(60, dec!(54.05), dec!(0)),
        ligne(1, dec!(0), dec!(54.05)),
    ];
    let mut c = codage(
        ChoixTva::Code(7),
        VatCodeKind::Purchase,
        dec!(50),
        Provenance::Override,
    );
    appliquer_codage(&mut lignes, 0, &mut c, 1).unwrap();
    assert_eq!(lignes.len(), 4);
    assert_eq!(somme(&lignes), (dec!(54.05), dec!(54.05)));
    assert_eq!((lignes[0].account_id, lignes[0].debit), (60, dec!(50.00)));
    assert_eq!((lignes[1].account_id, lignes[1].debit), (99, dec!(2.03)));
    assert_eq!((lignes[2].account_id, lignes[2].debit), (60, dec!(2.02)));
    assert!(
        lignes[2].vat.is_none(),
        "part non déductible : ligne ordinaire"
    );
    assert_eq!(lignes[3].account_id, 1);
}

#[test]
fn applique_achat_non_deductible_sans_ligne_de_tva() {
    let mut lignes = vec![
        ligne(60, dec!(54.05), dec!(0)),
        ligne(1, dec!(0), dec!(54.05)),
    ];
    let mut c = codage(
        ChoixTva::Code(7),
        VatCodeKind::Purchase,
        dec!(0),
        Provenance::Override,
    );
    appliquer_codage(&mut lignes, 0, &mut c, 1).unwrap();
    assert_eq!(lignes.len(), 3);
    assert_eq!(somme(&lignes), (dec!(54.05), dec!(54.05)));
    assert!(lignes.iter().all(|l| l.account_id != 99));
    assert_eq!(lignes[1].debit, dec!(4.05));
}

#[test]
fn applique_base_seule_et_sans_code_et_devise() {
    let mut lignes = vec![
        ligne(1, dec!(108.10), dec!(0)),
        ligne(30, dec!(0), dec!(108.10)),
    ];
    let mut c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Account,
    );
    c.statut = Some(statut(VatMethod::NetTaxRate));
    appliquer_codage(&mut lignes, 1, &mut c, 1).unwrap();
    assert_eq!(lignes.len(), 2);
    assert_eq!(lignes[1].credit, dec!(108.10));
    assert_eq!(lignes[1].vat.as_ref().unwrap().role, VatLineRole::Base);

    // Contrepartie en devise : la ligne reste telle quelle.
    let mut devise = vec![ligne(1, dec!(95), dec!(0)), {
        let mut l = ligne(30, dec!(0), dec!(95));
        l.foreign = Some(kesh_db::entities::ForeignAmount {
            declared_currency: None,
            amount: dec!(100),
            rate: dec!(0.95),
            source: None,
            rate_derived: false,
        });
        l
    }];
    let mut c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Account,
    );
    appliquer_codage(&mut devise, 1, &mut c, 1).unwrap();
    assert_eq!(devise.len(), 2);
    assert!(devise[1].vat.is_none());
    assert_eq!(
        c.ecrit.as_ref().unwrap().provenance,
        Provenance::ForeignCounterparty
    );
}

// ---------------------------------------------------------------------------
// Audit et vue de la revue
// ---------------------------------------------------------------------------

#[test]
fn audit_ligne_codee_override_none_et_absent() {
    let mut lignes = vec![
        ligne(60, dec!(54.05), dec!(0)),
        ligne(1, dec!(0), dec!(54.05)),
    ];
    let mut c = codage(
        ChoixTva::Code(7),
        VatCodeKind::Purchase,
        dec!(100),
        Provenance::Override,
    );
    appliquer_codage(&mut lignes, 0, &mut c, 1).unwrap();
    assert_eq!(
        audit_tva(&c),
        Some(serde_json::json!({
            "vat_code_id": 7, "source": "override", "tax_line": true, "tax_line_computed": true,
        }))
    );
    // Vente : pas de `tax_line_computed`.
    let mut lignes = vec![
        ligne(1, dec!(108.10), dec!(0)),
        ligne(30, dec!(0), dec!(108.10)),
    ];
    let mut v = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Equivalence,
    );
    appliquer_codage(&mut lignes, 1, &mut v, 1).unwrap();
    assert_eq!(
        audit_tva(&v),
        Some(serde_json::json!({ "vat_code_id": 7, "source": "equivalence", "tax_line": true }))
    );
    // `null` contre une proposition que l'écriture aurait appliquée.
    let null_contre = |ecartee: Codage| {
        let mut n = Codage::sans_lecture(ChoixTva::SansCode, d(2024, 3, 1));
        n.propose = Some(7);
        n.proposition_ecartee = Some(Box::new(ecartee));
        n
    };
    let vente_proposee = || {
        codage(
            ChoixTva::Proposition,
            VatCodeKind::Sale,
            dec!(100),
            Provenance::Account,
        )
    };
    let mut n = null_contre(vente_proposee());
    let mut lignes = vec![ligne(1, dec!(10), dec!(0)), ligne(30, dec!(0), dec!(10))];
    appliquer_codage(&mut lignes, 1, &mut n, 1).unwrap();
    assert_eq!(lignes.len(), 2, "le null n'écrit rien de la proposition");
    assert_eq!(
        audit_tva(&n),
        Some(serde_json::json!({ "source": "override_none", "proposed_vat_code_id": 7 }))
    );
    // … sauf contre une contrepartie en devise.
    let mut n = null_contre(vente_proposee());
    let mut devise = vec![ligne(1, dec!(10), dec!(0)), ligne(30, dec!(0), dec!(10))];
    devise[1].foreign = Some(kesh_db::entities::ForeignAmount {
        declared_currency: None,
        amount: dec!(10),
        rate: dec!(0.95),
        source: None,
        rate_derived: false,
    });
    appliquer_codage(&mut devise, 1, &mut n, 1).unwrap();
    assert_eq!(audit_tva(&n), None);
    // … ni quand la proposition n'aurait rien écrit (L1 de la revue P1) :
    // impôt préalable calculé proposé (`input_tax_needs_confirmation`), genre
    // non automatisé, taux absent (refus), proposition non lue.
    let mut prealable = codage(
        ChoixTva::Proposition,
        VatCodeKind::Purchase,
        dec!(100),
        Provenance::Account,
    );
    prealable.code = None;
    prealable.provenance = Provenance::InputTaxNeedsConfirmation;
    let mut acquisition = codage(
        ChoixTva::Proposition,
        VatCodeKind::Acquisition,
        dec!(100),
        Provenance::Account,
    );
    acquisition.compte_tva = None;
    let mut sans_taux = vente_proposee();
    sans_taux.taux = None;
    for ecartee in [prealable, acquisition, sans_taux] {
        let mut n = null_contre(ecartee);
        let mut lignes = vec![ligne(1, dec!(10), dec!(0)), ligne(30, dec!(0), dec!(10))];
        appliquer_codage(&mut lignes, 1, &mut n, 1).unwrap();
        assert_eq!(audit_tva(&n), None, "{:?}", n.proposition_ecartee);
    }
    let mut non_lue = Codage::sans_lecture(ChoixTva::SansCode, d(2024, 3, 1));
    non_lue.propose = Some(7);
    let mut lignes = vec![ligne(1, dec!(10), dec!(0)), ligne(30, dec!(0), dec!(10))];
    appliquer_codage(&mut lignes, 1, &mut non_lue, 1).unwrap();
    assert_eq!(audit_tva(&non_lue), None);
    // Sans défaut : rien.
    let mut rien = Codage::sans_lecture(ChoixTva::Proposition, d(2024, 3, 1));
    appliquer_codage(&mut lignes, 1, &mut rien, 1).unwrap();
    assert_eq!(audit_tva(&rien), None);
}

#[test]
fn vue_par_statut() {
    let mut c = codage(
        ChoixTva::Proposition,
        VatCodeKind::Purchase,
        dec!(50),
        Provenance::Account,
    );
    c.confirmation_requise = true;
    let vue = vue_de_revue(&c, &juger_codage(&c, dec!(54.05), false)).unwrap();
    assert_eq!(
        serde_json::to_value(&vue).unwrap(),
        serde_json::json!({
            "status": "coded", "vatCodeId": 7, "code": "C7", "label": "Code 7",
            "source": "account", "method": "effective",
            "taxLine": { "accountId": 99, "amount": "2.03", "computed": true },
            "explicitChoiceRequired": true, "nonDeductibleAmount": "2.02",
            "baseAmount": "50.00", "category": "normal", "role": "VatRecoverable",
        })
    );
    // Taux manquant : l'impôt préalable proposé exige toujours le choix
    // explicite (revue de code P1 de 82-5b, M1 — la cause peut être levée
    // entre la revue et l'acceptation).
    let mut t = c.clone();
    t.taux = None;
    let vue = vue_de_revue(&t, &juger_codage(&t, dec!(54.05), false)).unwrap();
    assert_eq!(
        serde_json::to_value(&vue).unwrap(),
        serde_json::json!({
            "status": "rate_missing", "vatCodeId": 7, "code": "C7", "label": "Code 7",
            "source": "account", "method": "effective", "category": "normal",
            "explicitChoiceRequired": true,
        })
    );
    // Compte de TVA manquant, impôt préalable proposé : choix explicite (M1).
    let mut mp = c.clone();
    mp.compte_tva = Some(CompteTvaDesigne::NonDesigne);
    let vue = vue_de_revue(&mp, &juger_codage(&mp, dec!(54.05), false)).unwrap();
    assert_eq!(vue.status, "vat_account_missing");
    assert!(vue.explicit_choice_required);
    // Compte de TVA manquant, sans confirmation requise : rien à confirmer.
    let mut m = c.clone();
    m.confirmation_requise = false;
    m.compte_tva = Some(CompteTvaDesigne::NonDesigne);
    let vue = vue_de_revue(&m, &juger_codage(&m, dec!(54.05), false)).unwrap();
    assert_eq!(vue.status, "vat_account_missing");
    assert_eq!(vue.role, Some("VatRecoverable"));
    assert!(vue.tax_line.is_none() && vue.base_amount.is_none());
    assert!(!vue.explicit_choice_required);
    // Devise, genre non automatisé : aucun code ne s'écrit, aucun choix
    // demandé, même sur un impôt préalable proposé.
    let vue = vue_de_revue(&c, &juger_codage(&c, dec!(54.05), true)).unwrap();
    assert_eq!(vue.status, "foreign_counterparty");
    assert!(!vue.explicit_choice_required);
    let k = codage(
        ChoixTva::Proposition,
        VatCodeKind::Acquisition,
        dec!(100),
        Provenance::Account,
    );
    assert_eq!(
        vue_de_revue(&k, &juger_codage(&k, dec!(1), false))
            .unwrap()
            .status,
        "kind_not_automated"
    );
    // TDFN : base seule, sans méthode effective.
    let mut b = codage(
        ChoixTva::Proposition,
        VatCodeKind::Sale,
        dec!(100),
        Provenance::Equivalence,
    );
    b.statut = Some(statut(VatMethod::NetTaxRate));
    let vue = vue_de_revue(&b, &juger_codage(&b, dec!(108.10), false)).unwrap();
    assert_eq!(
        serde_json::to_value(&vue).unwrap(),
        serde_json::json!({
            "status": "coded", "vatCodeId": 7, "code": "C7", "label": "Code 7",
            "source": "equivalence", "method": "net_tax_rate", "baseAmount": "108.10",
            "category": "normal",
        })
    );
    // Aucun code : omis. Non assujettie : pas de méthode.
    let rien = Codage::sans_lecture(ChoixTva::Proposition, d(2024, 3, 1));
    assert!(vue_de_revue(&rien, &juger_codage(&rien, dec!(1), false)).is_none());
    let mut na = codage(
        ChoixTva::Proposition,
        VatCodeKind::Outside,
        dec!(100),
        Provenance::Account,
    );
    na.statut = Some(StatutTva::NonAssujetti {
        motif: MotifNonAssujetti::HorsInscription,
    });
    let vue = vue_de_revue(&na, &juger_codage(&na, dec!(5), false)).unwrap();
    assert_eq!(vue.method, None);
    assert_eq!(vue.base_amount.as_deref(), Some("5.00"));
}

#[test]
fn choix_du_corps() {
    assert_eq!(ChoixTva::du_corps(None), ChoixTva::Proposition);
    assert_eq!(ChoixTva::du_corps(Some(None)), ChoixTva::SansCode);
    assert_eq!(ChoixTva::du_corps(Some(Some(3))), ChoixTva::Code(3));
}

// ---------------------------------------------------------------------------
// Mémoire de la revue (AC-7) — une lecture par (compte, date)
// ---------------------------------------------------------------------------

/// 500 propositions sur 3 comptes de contrepartie à une date : la résolution
/// (défaut, code, équivalences, statut, taux, compte de TVA) n'est lue que
/// **trois** fois ; une autre date la relit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn memo_de_revue_une_lecture_par_compte_et_date(pool: sqlx::MySqlPool) {
    let seeded = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .unwrap();
    let cid = seeded.company_id;
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct, active) \
         VALUES (?, 'TH', 'Hors champ', 'outside', NULL, TRUE, TRUE, TRUE, 100, TRUE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let comptes: Vec<i64> = ["3000", "4000", "1100"]
        .iter()
        .map(|n| seeded.accounts[n])
        .collect();
    let mut tx = pool.begin().await.unwrap();
    let mut memo = MemoRevue::default();
    for i in 0..500 {
        let compte = CompteContrepartie {
            id: comptes[i % 3],
            default_vat_code_id: Some(code),
        };
        let c = memo
            .codage(&mut tx, cid, compte, d(2024, 3, 1))
            .await
            .unwrap()
            .expect("codage");
        assert_eq!(c.code.as_ref().map(|(v, _)| v.id), Some(code));
    }
    assert_eq!(memo.lectures, 3);
    let compte = CompteContrepartie {
        id: comptes[0],
        default_vat_code_id: Some(code),
    };
    memo.codage(&mut tx, cid, compte, d(2024, 3, 2))
        .await
        .unwrap();
    assert_eq!(memo.lectures, 4);
    tx.rollback().await.unwrap();
}

/// Sans défaut et sans code choisi, la résolution ne lit rien ; avec un
/// `null`, non plus (C-82-5-10 : l'écriture d'avant).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn sans_defaut_aucune_lecture(pool: sqlx::MySqlPool) {
    // Une transaction sur une base sans société : toute lecture rendrait des
    // valeurs vides ; on vérifie l'issue `SansCode`, provenance `none`.
    let mut tx = pool.begin().await.unwrap();
    for choix in [ChoixTva::Proposition, ChoixTva::SansCode] {
        let c = resoudre_codage_in_tx(
            &mut tx,
            999_999,
            CompteContrepartie {
                id: 1,
                default_vat_code_id: None,
            },
            d(2024, 3, 1),
            choix,
            UsageCodage::Ecriture,
        )
        .await
        .unwrap();
        assert!(c.code.is_none() && c.statut.is_none() && c.propose.is_none());
        assert_eq!(c.provenance, Provenance::None);
    }
    tx.rollback().await.unwrap();
}
