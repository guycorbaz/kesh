//! Tests de l'échéancier de la TVA (Story 87-4 ; T-1, T-2, T-4 à T-6, T-13 à
//! T-15 de la fiche). Dates recomptées à la main, écrites en dur (jamais
//! recalculées par la fonction testée). Fixtures fictives.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_annual::{ExerciceResume, delais_de_correction};
use crate::accounting::vat_form::{CHIFFRE_A_L_ETRANGER, periode, periodes_de_l_annee};
use crate::accounting::vat_form_generateur::{code_de_fixture, ligne_de_fixture};
use crate::accounting::vat_settings::{Inscription, VatConsideration};
use crate::chart_of_accounts::AccountType;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn toujours() -> Vec<Inscription> {
    vec![Inscription {
        id: None,
        du: d(2010, 1, 1),
        au: None,
    }]
}

fn reglage(year: i32, method: VatMethod, periodicity: VatPeriodicity) -> ReglageAnnee {
    ReglageAnnee {
        year,
        method,
        periodicity,
        consideration: VatConsideration::Agreed,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

// ---------------------------------------------------------------------------
// T-1 — échéances (AC-2)
// ---------------------------------------------------------------------------

#[test]
fn t1_echeances_de_remise_recomptees_a_la_main() {
    let cas = [
        (2027, VatPeriodicity::Quarterly, 1, d(2027, 5, 30)),
        (2026, VatPeriodicity::Quarterly, 3, d(2026, 11, 29)),
        (2027, VatPeriodicity::Monthly, 1, d(2027, 4, 1)),
        (2028, VatPeriodicity::Monthly, 1, d(2028, 3, 31)),
        (2027, VatPeriodicity::HalfYearly, 2, d(2028, 2, 29)),
        (2027, VatPeriodicity::Quarterly, 2, d(2027, 8, 29)),
        (2027, VatPeriodicity::Yearly, 1, d(2028, 2, 29)),
        (2026, VatPeriodicity::Yearly, 1, d(2027, 2, 28)),
    ];
    for (year, per, n, attendu) in cas {
        let p = periode(year, per, n).unwrap();
        let e = echeances_de_la_periode(&p, per);
        assert_eq!(e.filing_due, attendu, "{year} {per:?} {n}");
    }
}

#[test]
fn t1_paiement_sans_depot_egale_la_remise_partout() {
    for year in [2027, 2028] {
        for per in [
            VatPeriodicity::Monthly,
            VatPeriodicity::Quarterly,
            VatPeriodicity::HalfYearly,
            VatPeriodicity::Yearly,
        ] {
            for p in periodes_de_l_annee(year, per) {
                let e = echeances_de_la_periode(&p, per);
                assert_eq!(e.payment_due, e.filing_due, "{year} {per:?} {}", p.numero);
            }
        }
    }
    // L'annuel : le dernier jour de février, non la fin + 60 (M-2).
    let p = periode(2027, VatPeriodicity::Yearly, 1).unwrap();
    assert_eq!(
        echeances_de_la_periode(&p, VatPeriodicity::Yearly).payment_due,
        d(2028, 2, 29)
    );
}

#[test]
fn t1_sens_du_montant() {
    assert_eq!(sens_du_montant(dec!(0.05)), Some(Direction::Payment));
    assert_eq!(sens_du_montant(dec!(-12.30)), Some(Direction::Refund));
    assert_eq!(sens_du_montant(dec!(0)), None);
    assert_eq!(sens_du_montant(dec!(0.00)), None);
}

// ---------------------------------------------------------------------------
// T-2 — statut d'échéance (AC-3)
// ---------------------------------------------------------------------------

fn depot(status: EtatDeDepot, draft_id: Option<i64>) -> StatutDeDepot {
    StatutDeDepot { status, draft_id }
}

#[test]
fn t2_statut_d_echeance_table() {
    let fin = d(2027, 6, 30);
    let ech = d(2027, 8, 29);
    let s = |dep: StatutDeDepot, inscrite: bool, aujourd_hui: NaiveDate| {
        statut_d_echeance(&dep, inscrite, fin, ech, aujourd_hui)
    };
    let aucun = depot(EtatDeDepot::None, None);
    // Les sept valeurs.
    assert_eq!(
        s(aucun, false, d(2027, 9, 1)),
        StatutDEcheance::NotRegistered
    );
    assert_eq!(
        s(depot(EtatDeDepot::Filed, None), true, d(2027, 9, 1)),
        StatutDEcheance::Filed
    );
    assert_eq!(
        s(depot(EtatDeDepot::Reopened, Some(9)), true, d(2027, 7, 1)),
        StatutDEcheance::Reopened
    );
    assert_eq!(s(aucun, true, d(2027, 9, 1)), StatutDEcheance::Overdue);
    assert_eq!(
        s(depot(EtatDeDepot::Draft, Some(5)), true, d(2027, 7, 15)),
        StatutDEcheance::Draft
    );
    assert_eq!(s(aucun, true, d(2027, 7, 15)), StatutDEcheance::ToFile);
    assert_eq!(s(aucun, true, d(2027, 6, 1)), StatutDEcheance::Upcoming);
    // Bornes : le jour de l'échéance n'est pas en retard, le lendemain l'est (M-1).
    assert_eq!(s(aucun, true, ech), StatutDEcheance::ToFile);
    assert_eq!(s(aucun, true, d(2027, 8, 30)), StatutDEcheance::Overdue);
    // Un brouillon après l'échéance : en retard.
    assert_eq!(
        s(depot(EtatDeDepot::Draft, Some(5)), true, d(2027, 8, 30)),
        StatutDEcheance::Overdue
    );
    // Une période rouverte après l'échéance : rouverte (Q-4-3).
    assert_eq!(
        s(depot(EtatDeDepot::Reopened, Some(9)), true, d(2028, 1, 1)),
        StatutDEcheance::Reopened
    );
    // La fin de période égale au jour : à venir.
    assert_eq!(s(aucun, true, fin), StatutDEcheance::Upcoming);
    // Sans inscription, déposée ou non : `not_registered`.
    assert_eq!(
        s(depot(EtatDeDepot::Filed, None), false, d(2027, 9, 1)),
        StatutDEcheance::NotRegistered
    );
    // Toutes les valeurs ont leur chaîne, distinctes.
    let chaines: std::collections::BTreeSet<&str> =
        StatutDEcheance::ALL.iter().map(|s| s.as_str()).collect();
    assert_eq!(chaines.len(), 7);
    assert_eq!(
        serde_json::to_value(StatutDEcheance::ToFile).unwrap(),
        serde_json::json!("to_file")
    );
}

/// M-12 — `not_registered` se juge sur l'inscription (bornes assujetties), non
/// sur le motif servi : une période au taux forfaitaire **inscrite** garde ses
/// échéances ; une période **sans inscription** d'une année au taux forfaitaire
/// (motif servi `method_not_served`) est `not_registered`.
#[test]
fn t2_not_registered_juge_sur_l_inscription() {
    let inscriptions = vec![Inscription {
        id: None,
        du: d(2027, 4, 1),
        au: None,
    }];
    let t1 = periode(2027, VatPeriodicity::Quarterly, 1).unwrap();
    let t2 = periode(2027, VatPeriodicity::Quarterly, 2).unwrap();
    let inscrite = |p: &PeriodeCalendaire| {
        crate::accounting::vat_form::bornes_assujetties(p, &inscriptions).is_some()
    };
    let aucun = depot(EtatDeDepot::None, None);
    let ech = |p: &PeriodeCalendaire| echeance_de_remise(p, VatPeriodicity::Quarterly);
    assert_eq!(
        statut_d_echeance(&aucun, inscrite(&t1), t1.au, ech(&t1), d(2027, 9, 1)),
        StatutDEcheance::NotRegistered
    );
    for (aujourd_hui, attendu) in [
        (d(2027, 6, 1), StatutDEcheance::Upcoming),
        (d(2027, 7, 1), StatutDEcheance::ToFile),
        (d(2027, 9, 1), StatutDEcheance::Overdue),
    ] {
        assert_eq!(
            statut_d_echeance(&aucun, inscrite(&t2), t2.au, ech(&t2), aujourd_hui),
            attendu
        );
    }
}

#[test]
fn t2_interet_de_remise_le_lendemain_de_l_echeance() {
    let ech = d(2027, 8, 29);
    assert_eq!(
        interet_de_remise_depuis(StatutDEcheance::Overdue, ech, d(2027, 9, 1)),
        Some(d(2027, 8, 30))
    );
    assert_eq!(
        interet_de_remise_depuis(StatutDEcheance::Draft, ech, d(2027, 9, 1)),
        None
    );
    assert_eq!(
        interet_de_remise_depuis(StatutDEcheance::ToFile, ech, ech),
        None
    );
    // M-15 : la convention est un montant positif.
    assert!(MONTANT_SUPPOSE_DU > Decimal::ZERO);
}

// ---------------------------------------------------------------------------
// T-4 — acomptes (AC-5)
// ---------------------------------------------------------------------------

#[test]
fn t4_acomptes_attendus() {
    for m in [VatMethod::Effective, VatMethod::FlatRate] {
        let a = acomptes_attendus(&reglage(2027, m, VatPeriodicity::Yearly), &toujours());
        assert_eq!(
            a.iter()
                .map(|x| (x.sequence, x.due_date, x.share))
                .collect::<Vec<_>>(),
            vec![
                (1, d(2027, 5, 30), dec!(0.25)),
                (2, d(2027, 8, 30), dec!(0.25)),
                (3, d(2027, 11, 30), dec!(0.25)),
            ],
            "{m:?}"
        );
    }
    let a = acomptes_attendus(
        &reglage(2027, VatMethod::NetTaxRate, VatPeriodicity::Yearly),
        &toujours(),
    );
    assert_eq!(
        a.iter()
            .map(|x| (x.sequence, x.due_date, x.share))
            .collect::<Vec<_>>(),
        vec![(1, d(2027, 8, 30), dec!(0.5))]
    );
    for per in [
        VatPeriodicity::Quarterly,
        VatPeriodicity::Monthly,
        VatPeriodicity::HalfYearly,
    ] {
        assert!(
            acomptes_attendus(&reglage(2027, VatMethod::Effective, per), &toujours()).is_empty()
        );
    }
    // Revue de code P1 (L2) : seuls les acomptes dont l'échéance est inscrite.
    let effective = reglage(2027, VatMethod::Effective, VatPeriodicity::Yearly);
    let depuis_septembre = vec![Inscription {
        id: None,
        du: d(2027, 9, 1),
        au: None,
    }];
    assert_eq!(
        acomptes_attendus(&effective, &depuis_septembre)
            .iter()
            .map(|a| a.sequence)
            .collect::<Vec<_>>(),
        vec![3]
    );
    let jusqu_a_fin_mars = vec![Inscription {
        id: None,
        du: d(2020, 1, 1),
        au: Some(d(2027, 3, 31)),
    }];
    assert!(acomptes_attendus(&effective, &jusqu_a_fin_mars).is_empty());
    assert!(acomptes_attendus(&effective, &[]).is_empty());
    assert_eq!(MINIMUM_D_ACOMPTE_EFFECTIVE, dec!(500));
    assert_eq!(MINIMUM_D_ACOMPTE_TDFN, dec!(1000));
}

#[test]
fn t4_statut_d_acompte() {
    let ech = d(2027, 8, 30);
    // Légal : jamais en retard, même le 1er décembre.
    let s = statut_d_acompte(ech, None, d(2027, 12, 1));
    assert_eq!(s.status, StatutAcompte::Expected);
    assert_eq!(s.status.as_str(), "expected");
    assert_eq!(s.interest_from, None);
    // Saisi, non payé, après l'échéance.
    let s = statut_d_acompte(ech, Some((false, dec!(1500))), d(2027, 9, 2));
    assert_eq!(s.status, StatutAcompte::Paiement(StatutPaiement::Overdue));
    assert_eq!(s.interest_from, Some(d(2027, 8, 31)));
    // Le jour de l'échéance : ouvert.
    let s = statut_d_acompte(ech, Some((false, dec!(1500))), ech);
    assert_eq!(s.status, StatutAcompte::Paiement(StatutPaiement::Open));
    // Rapproché : payé.
    let s = statut_d_acompte(ech, Some((true, dec!(1500))), d(2027, 12, 1));
    assert_eq!(s.status.as_str(), "paid");
    assert_eq!(s.interest_from, None);
}

// ---------------------------------------------------------------------------
// T-7 (Story 87-5a) — acomptes de l'échéancier (AC-15)
// ---------------------------------------------------------------------------

fn saisi(id: i64, sequence: u32, ech: NaiveDate, rapproche: bool) -> AcompteSaisiLu {
    AcompteSaisiLu {
        id,
        sequence,
        due_date: ech,
        amount: dec!(1500),
        rapproche,
    }
}

#[test]
fn t7_aucun_saisi_les_legaux() {
    let r = reglage(2027, VatMethod::Effective, VatPeriodicity::Yearly);
    let attendus = acomptes_attendus(&r, &toujours());
    let (source, items) = acomptes_de_l_echeancier(&attendus, &[], d(2027, 6, 2)).unwrap();
    assert_eq!(source.as_str(), "legal");
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].share, Some(dec!(0.25)));
    assert_eq!(items[0].amount, None);
    assert_eq!(items[0].instalment_id, None);
    assert_eq!(items[0].statut.status, StatutAcompte::Expected);
    // Ni légal ni saisi : rien.
    assert_eq!(acomptes_de_l_echeancier(&[], &[], d(2027, 6, 2)), None);
}

#[test]
fn t7_un_saisi_remplace_les_legaux() {
    let r = reglage(2027, VatMethod::Effective, VatPeriodicity::Yearly);
    let attendus = acomptes_attendus(&r, &toujours());
    let (source, items) = acomptes_de_l_echeancier(
        &attendus,
        &[saisi(7, 1, d(2027, 5, 30), false)],
        d(2027, 6, 2),
    )
    .unwrap();
    assert_eq!(source, SourceDesAcomptes::Recorded);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].instalment_id, Some(7));
    assert_eq!(items[0].amount, Some(dec!(1500)));
    assert_eq!(items[0].share, None);
    // Non payé après l'échéance : en retard dès le lendemain.
    assert_eq!(
        items[0].statut.status,
        StatutAcompte::Paiement(StatutPaiement::Overdue)
    );
    assert_eq!(items[0].statut.interest_from, Some(d(2027, 5, 31)));
}

#[test]
fn t7_saisis_payes_ouverts_tries() {
    // Hors année annuelle (aucun légal) : servis quand même (Q-5a-4).
    let (source, items) = acomptes_de_l_echeancier(
        &[],
        &[
            saisi(9, 2, d(2027, 8, 30), false),
            saisi(8, 1, d(2027, 5, 30), true),
        ],
        d(2027, 6, 2),
    )
    .unwrap();
    assert_eq!(source.as_str(), "recorded");
    assert_eq!(items[0].sequence, 1);
    assert_eq!(items[0].statut.status.as_str(), "paid");
    assert_eq!(items[1].statut.status.as_str(), "open");
    assert_eq!(items[1].statut.interest_from, None);
}

// ---------------------------------------------------------------------------
// T-5 — notices (AC-7)
// ---------------------------------------------------------------------------

fn faits<'a>(
    inscrit: bool,
    chiffre: Option<Chiffre>,
    produits: Decimal,
    aujourd_hui: NaiveDate,
    delais: &'a [DelaiDeCorrection],
) -> FaitsDeLEcheancier<'a> {
    FaitsDeLEcheancier {
        year: 2027,
        aujourd_hui,
        inscrit,
        reglage_present: true,
        chiffre,
        mouvement_des_produits: produits,
        delais,
        periodicite_supposee: VatPeriodicity::Quarterly,
        periodes_infra_annuelles: false,
    }
}

fn codes_de(n: &[NoticeEcheancier]) -> Vec<&'static str> {
    n.iter().map(|x| x.code).collect()
}

fn par_codes(m: Decimal) -> Option<Chiffre> {
    Some(Chiffre {
        amount: m,
        basis: BaseDuChiffre::VatCodes,
    })
}

#[test]
fn t5_notices_du_seuil() {
    let fin = d(2028, 1, 10);
    // Non inscrit, exactement 100 000.00 : atteint (M-4).
    let n = notices(&faits(false, par_codes(dec!(100000.00)), dec!(0), fin, &[]));
    assert_eq!(codes_de(&n), vec![NOTICE_THRESHOLD_REACHED]);
    assert_eq!(
        n[0].params,
        serde_json::json!({ "year": 2027, "turnover": "100000.00",
            "threshold": "100000.00", "basis": "vat_codes" })
    );
    // 99 999.99 : rien.
    assert!(notices(&faits(false, par_codes(dec!(99999.99)), dec!(0), fin, &[])).is_empty());
    // Inscrit, année terminée, codes et produits sous le seuil : sous le seuil.
    let n = notices(&faits(
        true,
        par_codes(dec!(99999.99)),
        dec!(99999.99),
        fin,
        &[],
    ));
    assert_eq!(codes_de(&n), vec![NOTICE_BELOW_THRESHOLD]);
    // Inscrit, codes à 0 sur des ventes non codées, produits 250 000 : rien.
    assert!(notices(&faits(true, par_codes(dec!(0)), dec!(250000), fin, &[])).is_empty());
    // Inscrit, année en cours : rien.
    assert!(
        notices(&faits(
            true,
            par_codes(dec!(10)),
            dec!(10),
            d(2027, 12, 31),
            &[]
        ))
        .is_empty()
    );
}

#[test]
fn t5_notices_reglage_periodicite_echeance_et_ordre() {
    let exercices: Vec<ExerciceResume> = Vec::new();
    let mut delais = delais_de_correction(
        &exercices,
        2027,
        None,
        VatPeriodicity::Quarterly,
        d(2028, 1, 10),
    );
    assert!(delais[0].deadline_period.periodicity_assumed);
    delais[0].fiscal_year_name = Some("Exercice fictif".into());
    let mut f = faits(
        false,
        par_codes(dec!(150000)),
        dec!(0),
        d(2028, 1, 10),
        &delais,
    );
    f.inscrit = false;
    f.reglage_present = false;
    f.periodes_infra_annuelles = true;
    // Non inscrit sans réglage : ni YEAR_NOT_SET, ni PERIODICITY_ASSUMED
    // (revue de code P1, M3).
    assert_eq!(
        codes_de(&notices(&f)),
        vec![NOTICE_THRESHOLD_REACHED, NOTICE_DUE_DATE_UNCONFIRMED]
    );
    f.inscrit = true;
    f.chiffre = par_codes(dec!(10));
    f.mouvement_des_produits = dec!(10);
    let n = notices(&f);
    assert_eq!(
        codes_de(&n),
        vec![
            NOTICE_BELOW_THRESHOLD,
            NOTICE_YEAR_NOT_SET,
            NOTICE_PERIODICITY_ASSUMED,
            NOTICE_DUE_DATE_UNCONFIRMED
        ]
    );
    assert_eq!(
        n[2].params,
        serde_json::json!({ "year": 2028, "fiscalYearName": "Exercice fictif",
            "periodicity": "quarterly" })
    );
    // Revue de code P1 (M2) : la périodicité supposée est servie telle qu'elle est.
    f.periodicite_supposee = VatPeriodicity::Monthly;
    assert_eq!(notices(&f)[2].params["periodicity"], "monthly");
    f.periodicite_supposee = VatPeriodicity::Quarterly;
    // L'ordre rendu suit NOTICE_CODES.
    let positions: Vec<usize> = n
        .iter()
        .map(|x| NOTICE_CODES.iter().position(|c| *c == x.code).unwrap())
        .collect();
    assert!(positions.windows(2).all(|w| w[0] <= w[1]));
    // DUE_DATE_UNCONFIRMED absente pour une année annuelle seule.
    f.periodes_infra_annuelles = false;
    assert!(!codes_de(&notices(&f)).contains(&NOTICE_DUE_DATE_UNCONFIRMED));
    assert!(est_infra_annuelle(VatPeriodicity::Quarterly));
    assert!(!est_infra_annuelle(VatPeriodicity::Yearly));
}

// ---------------------------------------------------------------------------
// T-6 — délais (AC-11 étape 3)
// ---------------------------------------------------------------------------

#[test]
fn t6_delais_tels_que_84_5_pour_une_annee_reglee() {
    let exercices = vec![
        ExerciceResume {
            id: 1,
            name: "2026-27".into(),
            start: d(2026, 7, 1),
            end: d(2027, 6, 30),
            closed: false,
        },
        ExerciceResume {
            id: 2,
            name: "2027-28".into(),
            start: d(2027, 7, 1),
            end: d(2028, 6, 30),
            closed: false,
        },
    ];
    let attendu = delais_de_correction(
        &exercices,
        2027,
        Some(VatPeriodicity::Monthly),
        VatPeriodicity::Quarterly,
        d(2028, 3, 2),
    );
    assert_eq!(
        delais_de_l_echeancier(attendu.clone(), 2027, true, true),
        attendu
    );
    // Revue de code P1 (M3) : non inscrite, aucun délai.
    assert!(delais_de_l_echeancier(attendu, 2027, true, false).is_empty());
}

/// M-13 — sans réglage, seuls les délais dont la période de dépôt tombe dans
/// l'année sont marqués ; un délai de l'année suivante réglée garde `false`.
#[test]
fn t6_periodicite_supposee_forcee_dans_l_annee_seulement() {
    let exercices = vec![
        ExerciceResume {
            id: 1,
            name: "au 30.06".into(),
            start: d(2026, 7, 1),
            end: d(2027, 6, 30),
            closed: false,
        },
        ExerciceResume {
            id: 2,
            name: "au 31.12".into(),
            start: d(2027, 7, 1),
            end: d(2027, 12, 31),
            closed: false,
        },
    ];
    let bruts = delais_de_correction(
        &exercices,
        2027,
        Some(VatPeriodicity::Monthly),
        VatPeriodicity::Quarterly,
        d(2028, 3, 2),
    );
    assert_eq!(bruts[0].correction_day, d(2027, 12, 27));
    assert!(!bruts[0].deadline_period.periodicity_assumed);
    assert!(!bruts[1].deadline_period.periodicity_assumed);
    let marques = delais_de_l_echeancier(bruts, 2027, false, true);
    assert!(marques[0].deadline_period.periodicity_assumed);
    assert!(!marques[1].deadline_period.periodicity_assumed);
    assert_eq!(marques[1].deadline_period.year, 2028);
}

#[test]
fn annee_inscrite_un_jour_suffit() {
    let ins = vec![Inscription {
        id: None,
        du: d(2027, 12, 31),
        au: None,
    }];
    assert!(annee_inscrite(&ins, 2027));
    assert!(!annee_inscrite(&ins, 2026));
    assert!(!annee_inscrite(&[], 2027));
}

// ---------------------------------------------------------------------------
// T-13 à T-15 — chiffre d'affaires (AC-6)
// ---------------------------------------------------------------------------

const VENTE: i64 = 1;
const EXCLUE: i64 = 2;
const ACHAT: i64 = 3;
const HORS_CHAMP: i64 = 4;
const ETRANGER: i64 = 5;

fn codes() -> HashMap<i64, CodeDuFormulaire> {
    [
        code_de_fixture(
            VENTE,
            VatCodeKind::Sale,
            None,
            Some("normal"),
            Juridiction::CH,
        ),
        code_de_fixture(
            EXCLUE,
            VatCodeKind::Sale,
            Some(CHIFFRE_EXCLUES),
            None,
            Juridiction::CH,
        ),
        code_de_fixture(
            ACHAT,
            VatCodeKind::Purchase,
            None,
            Some("normal"),
            Juridiction::CH,
        ),
        code_de_fixture(
            HORS_CHAMP,
            VatCodeKind::Outside,
            Some(900),
            None,
            Juridiction::CH,
        ),
        code_de_fixture(
            ETRANGER,
            VatCodeKind::Sale,
            Some(CHIFFRE_A_L_ETRANGER),
            None,
            Juridiction::CH,
        ),
    ]
    .into_iter()
    .map(|c| (c.id, c))
    .collect()
}

fn ligne(id: i64, code: i64, role: VatLineRole, debit: Decimal, credit: Decimal) -> LigneCodeeLue {
    let mut l = ligne_de_fixture(id, id, d(2027, 3, 1), code, role, 1, debit, credit);
    l.account_type = AccountType::Revenue;
    l
}

#[test]
fn t13_chiffre_par_codes() {
    let lignes = vec![
        ligne(1, VENTE, VatLineRole::Base, dec!(0), dec!(1000)),
        ligne(2, VENTE, VatLineRole::Base, dec!(100), dec!(0)),
        ligne(3, EXCLUE, VatLineRole::Base, dec!(0), dec!(500)),
        ligne(4, VENTE, VatLineRole::Tax, dec!(0), dec!(81)),
        ligne(5, ACHAT, VatLineRole::Base, dec!(300), dec!(0)),
        ligne(6, HORS_CHAMP, VatLineRole::Base, dec!(0), dec!(700)),
    ];
    assert_eq!(chiffre_d_affaires_par_codes(&lignes, &codes()), dec!(900));
    // Le chiffre 221 compte (art. 10 al. 2bis).
    let mut avec_etranger = lignes.clone();
    avec_etranger.push(ligne(7, ETRANGER, VatLineRole::Base, dec!(0), dec!(50)));
    assert_eq!(
        chiffre_d_affaires_par_codes(&avec_etranger, &codes()),
        dec!(950)
    );
}

#[test]
fn t14_recu_code_sans_impot_compte_une_fois() {
    let lignes = vec![
        ligne(1, VENTE, VatLineRole::BaseDeferred, dec!(0), dec!(1000)),
        ligne(2, VENTE, VatLineRole::BaseDeferred, dec!(400), dec!(0)),
        ligne(3, VENTE, VatLineRole::Base, dec!(0), dec!(400)),
    ];
    assert_eq!(chiffre_d_affaires_par_codes(&lignes, &codes()), dec!(1000));
}

#[test]
fn t14b_recu_code_imposable() {
    let mut tax = ligne(2, VENTE, VatLineRole::Tax, dec!(0), dec!(32.40));
    tax.vat_base_amount = Some(dec!(400));
    let lignes = vec![
        ligne(1, VENTE, VatLineRole::BaseDeferred, dec!(0), dec!(1000)),
        tax,
    ];
    assert_eq!(chiffre_d_affaires_par_codes(&lignes, &codes()), dec!(1000));
    assert!(a_des_ventes_codees(&lignes[..1], &codes()));
    assert!(!a_des_ventes_codees(
        &[ligne(5, ACHAT, VatLineRole::Base, dec!(1), dec!(0))],
        &codes()
    ));
}

#[test]
fn t15_choisir_le_chiffre() {
    assert_eq!(
        choisir_le_chiffre(dec!(0), true, dec!(250000)),
        Some(Chiffre {
            amount: dec!(0),
            basis: BaseDuChiffre::VatCodes
        })
    );
    assert_eq!(
        choisir_le_chiffre(dec!(0), false, dec!(120000)),
        Some(Chiffre {
            amount: dec!(120000),
            basis: BaseDuChiffre::RevenueAccounts
        })
    );
    assert_eq!(choisir_le_chiffre(dec!(0), false, dec!(0)), None);
    // Revue de code P1 (L7) : un mouvement négatif n'est pas un chiffre.
    assert_eq!(choisir_le_chiffre(dec!(0), false, dec!(-500)), None);
    assert_eq!(chiffre_d_affaires_par_produits(dec!(12.5)), dec!(12.5));
}
