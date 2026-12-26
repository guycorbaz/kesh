//! Tests des acomptes du décompte annuel (Story 87-5a ; T-4, T-5 de la fiche).
//! Valeurs écrites en dur, jamais recalculées par la fonction testée.

use chrono::NaiveDate;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_settings::VatConsideration;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn reglage(method: VatMethod, periodicity: VatPeriodicity) -> ReglageAnnee {
    ReglageAnnee {
        year: 2027,
        method,
        periodicity,
        consideration: VatConsideration::Agreed,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

fn acompte(sequence: u32, due_date: NaiveDate, amount: Decimal) -> AcompteSaisi {
    AcompteSaisi {
        year: 2027,
        sequence,
        due_date,
        amount,
    }
}

fn codes(n: &[NoticeAcompte]) -> Vec<&'static str> {
    n.iter().map(|x| x.code).collect()
}

// ---------------------------------------------------------------------------
// T-4 — notices d'une saisie (AC-4)
// ---------------------------------------------------------------------------

#[test]
fn t4_annee_non_reglee_seule_year_not_yearly() {
    // Séquence 4 et 100 CHF : aucune autre notice sans référence légale.
    let n = notices_d_un_acompte(&acompte(4, d(2027, 1, 2), dec!(100)), None);
    assert_eq!(codes(&n), vec![NOTICE_YEAR_NOT_YEARLY]);
    assert_eq!(
        n[0].params,
        serde_json::json!({ "year": 2027, "periodicity": null })
    );
}

#[test]
fn t4_trimestrielle_seule_year_not_yearly() {
    let r = reglage(VatMethod::Effective, VatPeriodicity::Quarterly);
    let n = notices_d_un_acompte(&acompte(4, d(2027, 1, 2), dec!(100)), Some(&r));
    assert_eq!(codes(&n), vec![NOTICE_YEAR_NOT_YEARLY]);
    assert_eq!(n[0].params["periodicity"], "quarterly");
}

#[test]
fn t4_annuelle_effective_sequence_3_au_30_novembre_aucune() {
    let r = reglage(VatMethod::Effective, VatPeriodicity::Yearly);
    let n = notices_d_un_acompte(&acompte(3, d(2027, 11, 30), dec!(500.00)), Some(&r));
    assert!(n.is_empty(), "{n:?}");
}

#[test]
fn t4_tdfn_sequence_2_inattendue() {
    let r = reglage(VatMethod::NetTaxRate, VatPeriodicity::Yearly);
    let n = notices_d_un_acompte(&acompte(2, d(2027, 8, 30), dec!(2000)), Some(&r));
    assert_eq!(codes(&n), vec![NOTICE_SEQUENCE_UNEXPECTED]);
    assert_eq!(
        n[0].params,
        serde_json::json!({ "sequence": 2, "expectedCount": 1, "method": "net_tax_rate" })
    );
}

#[test]
fn t4_echeance_au_31_mai_inattendue() {
    let r = reglage(VatMethod::Effective, VatPeriodicity::Yearly);
    let n = notices_d_un_acompte(&acompte(1, d(2027, 5, 31), dec!(1500)), Some(&r));
    assert_eq!(codes(&n), vec![NOTICE_DUE_DATE_UNEXPECTED]);
    assert_eq!(
        n[0].params,
        serde_json::json!({ "dueDate": "2027-05-31", "expectedDueDate": "2027-05-30" })
    );
}

#[test]
fn t4_sous_le_minimum() {
    let r = reglage(VatMethod::Effective, VatPeriodicity::Yearly);
    let n = notices_d_un_acompte(&acompte(1, d(2027, 5, 30), dec!(499.99)), Some(&r));
    assert_eq!(codes(&n), vec![NOTICE_BELOW_MINIMUM]);
    assert_eq!(
        n[0].params,
        serde_json::json!({ "amount": "499.99", "minimum": "500.00", "method": "effective" })
    );
    let t = reglage(VatMethod::NetTaxRate, VatPeriodicity::Yearly);
    let n = notices_d_un_acompte(&acompte(1, d(2027, 8, 30), dec!(999.99)), Some(&t));
    assert_eq!(codes(&n), vec![NOTICE_BELOW_MINIMUM]);
    assert_eq!(n[0].params["minimum"], "1000.00");
    let n = notices_d_un_acompte(&acompte(1, d(2027, 5, 30), dec!(500.00)), Some(&r));
    assert!(n.is_empty());
}

#[test]
fn t4_ordre_des_notices() {
    // Taux forfaitaire : dates de la méthode effective.
    let r = reglage(VatMethod::FlatRate, VatPeriodicity::Yearly);
    let n = notices_d_un_acompte(&acompte(2, d(2027, 9, 1), dec!(10)), Some(&r));
    assert_eq!(
        codes(&n),
        vec![NOTICE_DUE_DATE_UNEXPECTED, NOTICE_BELOW_MINIMUM]
    );
    let n = notices_d_un_acompte(
        &acompte(3, d(2027, 9, 1), dec!(10)),
        Some(&reglage(VatMethod::NetTaxRate, VatPeriodicity::Yearly)),
    );
    assert_eq!(
        codes(&n),
        vec![NOTICE_SEQUENCE_UNEXPECTED, NOTICE_BELOW_MINIMUM]
    );
    // L'ordre de la constante est celui de l'émission.
    for w in codes(&n).windows(2) {
        let i = |c| NOTICE_CODES.iter().position(|x| *x == c).unwrap();
        assert!(i(w[0]) < i(w[1]));
    }
}

// ---------------------------------------------------------------------------
// T-5 — révocation (AC-5)
// ---------------------------------------------------------------------------

#[test]
fn t5_revocation_effective() {
    let n = notice_de_revocation(dec!(10000), dec!(4999.99), VatMethod::Effective).unwrap();
    assert_eq!(n.code, NOTICE_TOO_LOW);
    assert_eq!(
        n.params,
        serde_json::json!({
            "invoicedTotal": "4999.99",
            "annualTax": "10000.00",
            "ratio": "49.99",
            "thresholdPercent": "50",
        })
    );
    let n = notice_de_revocation(dec!(10000), dec!(4000), VatMethod::Effective).unwrap();
    assert_eq!(n.params["ratio"], "40");
    assert!(notice_de_revocation(dec!(10000), dec!(5000.00), VatMethod::Effective).is_none());
    // Taux forfaitaire : seuil de la méthode effective.
    assert!(notice_de_revocation(dec!(10000), dec!(4999.99), VatMethod::FlatRate).is_some());
}

#[test]
fn t5_ratio_tronque_jamais_cinquante() {
    // 4 999.999 / 10 000 = 49.99999 % : tronqué à 49.99, jamais arrondi à 50.
    let n = notice_de_revocation(dec!(10000), dec!(4999.999), VatMethod::Effective).unwrap();
    assert_eq!(n.params["ratio"], "49.99");
}

#[test]
fn t5_revocation_tdfn() {
    let n = notice_de_revocation(dec!(10000), dec!(3499.99), VatMethod::NetTaxRate).unwrap();
    assert_eq!(n.params["thresholdPercent"], "35");
    assert_eq!(n.params["ratio"], "34.99");
    assert!(notice_de_revocation(dec!(10000), dec!(3500.00), VatMethod::NetTaxRate).is_none());
}

#[test]
fn t5_aucune_sans_impot_ni_acompte() {
    assert!(notice_de_revocation(dec!(0), dec!(100), VatMethod::Effective).is_none());
    assert!(notice_de_revocation(dec!(-500), dec!(100), VatMethod::Effective).is_none());
    // Aucun acompte saisi (Q-5a-6).
    assert!(notice_de_revocation(dec!(10000), dec!(0), VatMethod::Effective).is_none());
}

/// Revue de code P1, M-1 : un virement d'un autre montant que l'acompte saisi
/// se signale, dans les deux sens ; un montant égal (à l'échelle près) non.
#[test]
fn m1_ecart_de_paiement_signale() {
    let n = notice_d_ecart_de_paiement(dec!(1000), dec!(900)).unwrap();
    assert_eq!(n.code, NOTICE_PAID_AMOUNT_DIFFERS);
    assert_eq!(
        n.params,
        serde_json::json!({ "amount": "1000.00", "paidAmount": "900.00", "gap": "-100.00" })
    );
    let n = notice_d_ecart_de_paiement(dec!(1000), dec!(1000.05)).unwrap();
    assert_eq!(n.params["gap"], "0.05");
    assert!(notice_d_ecart_de_paiement(dec!(1000), dec!(1000.0000)).is_none());
}
