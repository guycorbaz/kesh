//! Tests de la concordance annuelle (Story 84-5, AC-2 à AC-8) : périodes
//! requises, entrée d'une période, préparation, delta de l'année et ses lignes,
//! ventilation, délais de l'art. 72 LTVA, notices. Fixtures fictives ; codes
//! construits par genre, chiffre, catégorie et juridiction, jamais par nom.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_form::{
    CHIFFRE_AVOIR, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE, CHIFFRE_DEDUCTIONS, CHIFFRE_IMPOT_DU,
    CHIFFRES_DU_FORMULAIRE, CodeDuFormulaire, EntreeFormulaire, LigneCodeeLue, calculer_formulaire,
};
use crate::accounting::vat_form_generateur::{
    Lcg, catalogue_de_codes, historique_suisse, ligne_de_fixture, reglage_effectif,
    taux_des_lignes, tirer_groupe, tirer_montant,
};
use crate::accounting::vat_lines::VatLineRole;
use crate::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, VatReturnKind, VatReturnStatus,
    instantane_du_formulaire,
};
use crate::accounting::vat_settings::{Inscription, VatPeriodicity};

const ANNEE: i32 = 2025;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn dt(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S%.3f").unwrap()
}

fn entete() -> EnteteFige {
    EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    }
}

fn inscription(du: NaiveDate, au: Option<NaiveDate>) -> Inscription {
    Inscription { id: None, du, au }
}

fn codes() -> HashMap<i64, CodeDuFormulaire> {
    let mut codes: HashMap<i64, CodeDuFormulaire> = catalogue_de_codes()
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    // Un second code de même genre, chiffre, catégorie et juridiction.
    let mut jumelle = codes[&VENTE_NORMALE].clone();
    jumelle.id = VENTE_NORMALE_JUMELLE;
    jumelle.code = format!("F{VENTE_NORMALE_JUMELLE}");
    codes.insert(VENTE_NORMALE_JUMELLE, jumelle);
    codes
}

/// Les identifiants des codes du catalogue utilisés par les cas écrits.
const VENTE_NORMALE: i64 = 1;
const VENTE_REDUITE: i64 = 2;
const AVOIR_REDUIT: i64 = 7;
const ACHAT_NORMAL: i64 = 16;
const ACQUISITION_NORMALE: i64 = 22;
/// Copie de [`VENTE_NORMALE`] sous un autre identifiant (ajoutée par [`codes`]).
const VENTE_NORMALE_JUMELLE: i64 = 99;

/// L'entrée de l'année 2025, trimestrielle, inscription couvrante.
fn entree_annee(lignes: Vec<LigneCodeeLue>) -> EntreeFormulaire {
    entree_annee_avec(lignes, VatPeriodicity::Quarterly, false)
}

fn entree_annee_avec(
    lignes: Vec<LigneCodeeLue>,
    periodicity: VatPeriodicity,
    round_5ct: bool,
) -> EntreeFormulaire {
    let codes = codes();
    let taux = taux_des_lignes(&lignes, &codes);
    let mut reglage = reglage_effectif(ANNEE);
    reglage.periodicity = periodicity;
    reglage.round_payable_to_5ct = round_5ct;
    EntreeFormulaire {
        reglage,
        periode: periode_de_l_annee(ANNEE),
        inscriptions: vec![inscription(d(2020, 1, 1), None)],
        lignes,
        codes,
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(2026, 3, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    }
}

fn instantane(e: &EntreeFormulaire) -> (InstantaneDecompte, Vec<LigneInstantanee>) {
    let f = calculer_formulaire(e);
    instantane_du_formulaire(&f, &e.codes, entete()).unwrap()
}

/// Une vente (base au crédit, TVA au crédit) d'une écriture.
fn vente(
    entry: i64,
    premier_id: i64,
    date: NaiveDate,
    code: i64,
    base: Decimal,
    tva: Decimal,
) -> Vec<LigneCodeeLue> {
    vec![
        ligne_de_fixture(
            premier_id,
            entry,
            date,
            code,
            VatLineRole::Base,
            1,
            Decimal::ZERO,
            base,
        ),
        ligne_de_fixture(
            premier_id + 1,
            entry,
            date,
            code,
            VatLineRole::Tax,
            1,
            Decimal::ZERO,
            tva,
        ),
    ]
}

/// Un achat (base au débit, impôt préalable au débit).
fn achat(
    entry: i64,
    premier_id: i64,
    date: NaiveDate,
    base: Decimal,
    tva: Decimal,
) -> Vec<LigneCodeeLue> {
    vec![
        ligne_de_fixture(
            premier_id,
            entry,
            date,
            ACHAT_NORMAL,
            VatLineRole::Base,
            1,
            base,
            Decimal::ZERO,
        ),
        ligne_de_fixture(
            premier_id + 1,
            entry,
            date,
            ACHAT_NORMAL,
            VatLineRole::Tax,
            1,
            tva,
            Decimal::ZERO,
        ),
    ]
}

/// Les bases de chaque période requise : `depose` donne l'instantané déposé
/// (version `filed`, révision 1), `courant` le grand livre.
fn bases(depose: &EntreeFormulaire, courant: &EntreeFormulaire) -> Vec<BaseDePeriode> {
    periodes_requises(&courant.reglage, &courant.inscriptions)
        .into_iter()
        .map(|p| {
            let (depot, lignes) = instantane(&entree_de_la_periode(depose, &p));
            let (grand_livre, _) = instantane(&entree_de_la_periode(courant, &p));
            BaseDePeriode {
                instantane: depot,
                periode: p,
                version: VersionResume {
                    id: 100 + i64::from(p.numero),
                    period: p.numero,
                    kind: VatReturnKind::Initial,
                    revision: 1,
                    status: VatReturnStatus::Filed,
                },
                lignes,
                grand_livre,
            }
        })
        .collect()
}

/// La concordance complète : (instantané D, lignes du delta).
fn concordance(
    depose: &EntreeFormulaire,
    courant: &EntreeFormulaire,
    round_5ct: bool,
) -> (
    InstantaneDecompte,
    Vec<LigneInstantanee>,
    Vec<BaseDePeriode>,
) {
    let bs = bases(depose, courant);
    let (f_annee, lignes_gl) = instantane(courant);
    let deposees: Vec<LigneInstantanee> = bs.iter().flat_map(|b| b.lignes.clone()).collect();
    let lignes = lignes_du_delta(&lignes_gl, &deposees);
    let d = instantane_de_la_concordance(&f_annee, &bs, &lignes, round_5ct);
    (d, lignes, bs)
}

fn chiffre(i: &InstantaneDecompte, b: u16) -> Decimal {
    i.figures
        .iter()
        .find(|c| c.chiffre == b)
        .map_or(Decimal::ZERO, |c| c.amount)
}

/// Une entrée annuelle tirée : groupes du générateur de 83-1a, à des dates de
/// toute l'année 2025.
fn entree_tiree(graine: u64) -> EntreeFormulaire {
    let mut rng = Lcg::new(graine);
    let catalogue = catalogue_de_codes();
    let mut lignes = Vec::new();
    let mut prochain = 0;
    for entry in 1..=(4 + rng.entre(10) as i64) {
        let date = d(ANNEE, 1, 1) + chrono::Days::new(rng.entre(365));
        let code = rng.choisir(&catalogue).id;
        lignes.extend(tirer_groupe(&mut rng, &mut prochain, entry, date, code, 1));
    }
    let _ = tirer_montant;
    entree_annee_avec(lignes, VatPeriodicity::Quarterly, rng.chance(50))
}

// ---------------------------------------------------------------------------
// AC-2 — la période annuelle et les périodes requises
// ---------------------------------------------------------------------------

#[test]
fn la_periode_de_l_annee() {
    let p = periode_de_l_annee(ANNEE);
    assert_eq!((p.numero, p.du, p.au), (0, d(2025, 1, 1), d(2025, 12, 31)));
}

#[test]
fn les_periodes_requises() {
    let numeros = |periodicity, ins: Vec<Inscription>| -> Vec<u32> {
        let mut r = reglage_effectif(ANNEE);
        r.periodicity = periodicity;
        periodes_requises(&r, &ins)
            .iter()
            .map(|p| p.numero)
            .collect()
    };
    use VatPeriodicity::*;
    let entiere = vec![inscription(d(2020, 1, 1), None)];
    assert_eq!(numeros(Quarterly, entiere.clone()), [1, 2, 3, 4]);
    assert_eq!(numeros(Monthly, entiere.clone()).len(), 12);
    assert_eq!(numeros(HalfYearly, entiere.clone()), [1, 2]);
    assert_eq!(numeros(Yearly, entiere), [1]);
    // Inscription du 15 mai : T1 exclu ; bornes assujetties de l'année du 15.5.
    let mai = vec![inscription(d(2025, 5, 15), None)];
    assert_eq!(numeros(Quarterly, mai.clone()), [2, 3, 4]);
    assert_eq!(
        bornes_assujetties(&periode_de_l_annee(ANNEE), &mai),
        Some((d(2025, 5, 15), d(2025, 12, 31)))
    );
    // Radiation au 30 septembre : T4 exclu.
    assert_eq!(
        numeros(
            Quarterly,
            vec![inscription(d(2020, 1, 1), Some(d(2025, 9, 30)))]
        ),
        [1, 2, 3]
    );
    // Trou couvrant tout le T2 : exclu.
    assert_eq!(
        numeros(
            Quarterly,
            vec![
                inscription(d(2020, 1, 1), Some(d(2025, 3, 31))),
                inscription(d(2025, 7, 1), None),
            ]
        ),
        [1, 3, 4]
    );
}

// ---------------------------------------------------------------------------
// AC-3 — l'entrée d'une période
// ---------------------------------------------------------------------------

#[test]
fn l_entree_d_une_periode_filtre_les_lignes() {
    let mut lignes = vente(1, 1, d(2025, 3, 31), VENTE_NORMALE, dec!(100), dec!(8.10));
    lignes.extend(vente(
        2,
        3,
        d(2025, 4, 1),
        VENTE_NORMALE,
        dec!(50),
        dec!(4.05),
    ));
    let e = entree_annee(lignes);
    let t2 = periode(ANNEE, VatPeriodicity::Quarterly, 2).unwrap();
    let e2 = entree_de_la_periode(&e, &t2);
    assert_eq!(e2.periode, t2);
    assert_eq!(
        e2.lignes.iter().map(|l| l.entry_id).collect::<Vec<_>>(),
        [2, 2]
    );
    assert_eq!(
        (e2.reglage.clone(), e2.inscriptions.clone()),
        (e.reglage, e.inscriptions)
    );
}

// ---------------------------------------------------------------------------
// AC-4 — la préparation
// ---------------------------------------------------------------------------

fn v(
    id: i64,
    period: u32,
    kind: VatReturnKind,
    revision: i32,
    status: VatReturnStatus,
) -> VersionResume {
    VersionResume {
        id,
        period,
        kind,
        revision,
        status,
    }
}

#[test]
fn la_preparation_table_des_cas() {
    use VatReturnKind::*;
    use VatReturnStatus::*;
    let requises: Vec<_> = periodes_de_l_annee(ANNEE, VatPeriodicity::Quarterly);
    let versions = vec![
        v(1, 1, Initial, 1, Superseded),
        v(2, 1, Correction, 2, Filed),
        v(3, 2, Initial, 1, Reopened),
        v(4, 4, Initial, 1, Filed),
        v(5, 4, Correction, 2, Draft),
    ];
    let p = preparation(&requises, &versions, None);
    let bases: Vec<Option<i64>> = p.bases.iter().map(|(_, b)| b.map(|b| b.id)).collect();
    assert_eq!(
        bases,
        [Some(2), Some(3), None, Some(4)],
        "superseded + filed → filed"
    );
    assert_eq!(p.reopened, [2]);
    assert_eq!(
        p.blocking,
        [
            Blocage::PeriodNotFiled { periods: vec![3] },
            Blocage::PeriodDraftPending {
                periods: vec![BrouillonEnAttente {
                    period: 4,
                    return_id: 5
                }]
            },
        ]
    );
    assert_eq!(p.non_deposees(), [3]);
    assert_eq!(p.brouillons().len(), 1);
    // Concordance en brouillon, puis déposée.
    let p = preparation(&requises, &versions, Some(v(9, 0, Annual, 1, Draft)));
    assert_eq!(
        p.blocking.last(),
        Some(&Blocage::AnnualDraftExists { return_id: 9 })
    );
    let p = preparation(&requises, &versions, Some(v(9, 0, Annual, 1, Filed)));
    assert_eq!(
        p.blocking.last(),
        Some(&Blocage::AnnualFiled { return_id: 9 })
    );
    // Tout déposé : aucun blocage.
    let toutes: Vec<_> = (1..=4).map(|n| v(n as i64, n, Initial, 1, Filed)).collect();
    let p = preparation(&requises, &toutes, None);
    assert!(p.blocking.is_empty());
    assert!(p.hors_inscription.is_empty());
    // Une version d'une période non requise : hors des bases, signalée.
    let p = preparation(&requises[1..], &toutes, None);
    assert_eq!(p.bases.len(), 3);
    assert_eq!(p.hors_inscription, [1]);
    // Un brouillon initial seul : non déposée ET brouillon en attente.
    let p = preparation(&requises[..1], &[v(7, 1, Initial, 1, Draft)], None);
    assert_eq!(
        p.blocking.iter().map(Blocage::code).collect::<Vec<_>>(),
        ["period_not_filed", "period_draft_pending"]
    );
}

#[test]
fn les_blocages_se_serialisent_code_et_params() {
    let b = Blocage::PeriodDraftPending {
        periods: vec![BrouillonEnAttente {
            period: 4,
            return_id: 5,
        }],
    };
    assert_eq!(
        serde_json::to_value(&b).unwrap(),
        serde_json::json!({ "code": "period_draft_pending",
                            "params": { "periods": [{ "period": 4, "returnId": 5 }] } })
    );
    assert_eq!(Blocage::CODES.len(), 5);
}

// ---------------------------------------------------------------------------
// AC-5 — le delta, ses lignes, le solde
// ---------------------------------------------------------------------------

#[test]
fn les_chiffres_de_solde() {
    assert_eq!(chiffres_de_solde(dec!(12.30)), (dec!(12.30), Decimal::ZERO));
    assert_eq!(chiffres_de_solde(dec!(-7)), (Decimal::ZERO, dec!(7)));
    assert_eq!(
        chiffres_de_solde(Decimal::ZERO),
        (Decimal::ZERO, Decimal::ZERO)
    );
}

/// (a) F_Y = Σ F_p sur chaque chiffre hors 500 et 510, ligne par taux et total.
#[test]
fn propriete_a_l_annee_est_la_somme_des_periodes() {
    for graine in 0..400 {
        let e = entree_tiree(graine);
        let (f_annee, _) = instantane(&e);
        let parties: Vec<InstantaneDecompte> = periodes_requises(&e.reglage, &e.inscriptions)
            .iter()
            .map(|p| instantane(&entree_de_la_periode(&e, p)).0)
            .collect();
        let refs: Vec<&InstantaneDecompte> = parties.iter().collect();
        let somme = somme_des_instantanes(&f_annee, &refs);
        for c in &f_annee.figures {
            if c.chiffre == CHIFFRE_IMPOT_DU || c.chiffre == CHIFFRE_AVOIR {
                continue;
            }
            assert_eq!(
                c.amount,
                chiffre(&somme, c.chiffre),
                "graine {graine}, chiffre {}",
                c.chiffre
            );
        }
        let d = delta_entre_instantanes(&somme, &f_annee);
        assert!(
            d.supplies_per_rate
                .iter()
                .chain(&d.acquisitions)
                .all(|p| p.delta_base.is_zero() && p.delta_tax.is_zero()),
            "graine {graine}"
        );
        for t in [
            &d.totals.tax_due,
            &d.totals.input_tax,
            &d.totals.payable,
            &d.totals.acquisition_base,
            &d.totals.acquisition_tax,
        ] {
            assert!(t.delta.is_zero(), "graine {graine}");
        }
        // 500 et 510 de la somme : par le solde sommé.
        assert_eq!(
            (
                chiffre(&somme, CHIFFRE_IMPOT_DU),
                chiffre(&somme, CHIFFRE_AVOIR)
            ),
            chiffres_de_solde(f_annee.totals.payable)
        );
    }
}

#[test]
fn t1_a_payer_et_t2_a_rembourser() {
    let mut lignes = vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(1000), dec!(81));
    lignes.extend(achat(2, 3, d(2025, 5, 1), dec!(2000), dec!(162)));
    let e = entree_annee(lignes);
    let (f_annee, _) = instantane(&e);
    let parties: Vec<InstantaneDecompte> = periodes_requises(&e.reglage, &e.inscriptions)
        .iter()
        .map(|p| instantane(&entree_de_la_periode(&e, p)).0)
        .collect();
    let s500: Decimal = parties.iter().map(|p| chiffre(p, CHIFFRE_IMPOT_DU)).sum();
    let s510: Decimal = parties.iter().map(|p| chiffre(p, CHIFFRE_AVOIR)).sum();
    assert_eq!(
        (s500, s510),
        (dec!(81), dec!(162)),
        "les sommes des périodes"
    );
    assert_eq!(
        (
            chiffre(&f_annee, CHIFFRE_IMPOT_DU),
            chiffre(&f_annee, CHIFFRE_AVOIR)
        ),
        chiffres_de_solde(dec!(-81))
    );
    assert_eq!(
        chiffres_de_solde(f_annee.totals.payable),
        (Decimal::ZERO, dec!(81))
    );
}

/// (b) Bases = instantanés des F_p → delta nul, aucune ligne ; y compris après
/// un `PUT` d'attributs qui renouvelle les identifiants de ligne.
#[test]
fn propriete_b_bases_egales_delta_nul() {
    for graine in 0..300 {
        let e = entree_tiree(graine);
        let (d_, lignes, _) = concordance(&e, &e, e.reglage.round_payable_to_5ct);
        assert!(
            est_sans_difference(&d_),
            "graine {graine} : {:?}",
            d_.totals
        );
        assert!(lignes.is_empty(), "graine {graine}");
        // Identifiants de ligne renouvelés, montants égaux.
        let mut renouvelee = e.clone();
        for l in &mut renouvelee.lignes {
            l.line_id += 10_000;
        }
        let (d_, lignes, _) = concordance(&e, &renouvelee, false);
        assert!(est_sans_difference(&d_), "graine {graine}");
        assert!(lignes.is_empty(), "graine {graine} : lignes renouvelées");
    }
}

/// L'excédent du 235 (correctif #2168, AC-16) des lignes `lignes` : Σ, par
/// trimestre de la date de la ligne, de `max(−s_t, 0)`.
fn excedent_235_par_trimestre(lignes: &[LigneInstantanee]) -> Decimal {
    use chrono::Datelike;
    let mut par: std::collections::BTreeMap<(i32, u32), Decimal> =
        std::collections::BTreeMap::new();
    for l in lignes
        .iter()
        .filter(|l| l.form_box == Some(235) && l.rate.is_none())
    {
        *par.entry((l.entry_date.year(), (l.entry_date.month() - 1) / 3))
            .or_default() += l.amount + l.base_amount;
    }
    par.values().map(|s| (-*s).max(Decimal::ZERO)).sum()
}

/// (c) Les lignes du delta somment au delta de chaque chiffre fixe et de chaque
/// ligne par taux ; (d) payable = taxDue − inputTax.
#[test]
fn propriete_c_et_d_les_lignes_somment_au_delta() {
    for graine in 0..300 {
        let depose = entree_tiree(graine);
        let courant = entree_tiree(graine + 10_000);
        let (d_, lignes, bs) = concordance(&depose, &courant, false);
        assert_eq!(d_.totals.payable, d_.totals.tax_due - d_.totals.input_tax);
        // Correctif #2168, AC-16 : le 235 de chaque trimestre s'arrête à zéro,
        // l'excédent va au 200 ; les lignes restent celles de chaque ligne. Le
        // delta du 200 et du 235 est donc celui des lignes plus la différence
        // des excédents, grand livre moins périodes déposées.
        let gl = instantane(&courant).1;
        let deposees: Vec<LigneInstantanee> = bs.iter().flat_map(|b| b.lignes.clone()).collect();
        let report = excedent_235_par_trimestre(&gl) - excedent_235_par_trimestre(&deposees);
        for &b in CHIFFRES_DU_FORMULAIRE.iter().filter(|b| {
            ![
                CHIFFRE_DEDUCTIONS,
                CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
                CHIFFRE_IMPOT_DU,
                CHIFFRE_AVOIR,
            ]
            .contains(b)
        }) {
            let s: Decimal = lignes
                .iter()
                .filter(|l| l.form_box == Some(b) && l.rate.is_none())
                .map(|l| l.amount + l.base_amount)
                .sum();
            let s = if b == 200 || b == 235 { s + report } else { s };
            assert_eq!(s, chiffre(&d_, b), "graine {graine}, chiffre {b}");
        }
        for p in d_.supplies_per_rate.iter().chain(&d_.acquisitions) {
            let (base, tax) = lignes
                .iter()
                .filter(|l| {
                    l.form_box == Some(p.chiffre)
                        && l.rate.map(|r| r.normalize()) == Some(p.rate.normalize())
                        && l.rate_category.as_deref().unwrap_or("") == p.category
                })
                .fold((Decimal::ZERO, Decimal::ZERO), |(b, t), l| {
                    (b + l.base_amount, t + l.amount)
                });
            assert_eq!((base, tax), (p.base, p.tax), "graine {graine}, {p:?}");
        }
    }
}

#[test]
fn propriete_d_aucun_delta_d_arrondi() {
    // Deux périodes déposées arrondies aux 5 ct, grand livre inchangé.
    let mut lignes = vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(100.13), dec!(8.11));
    lignes.extend(vente(
        2,
        3,
        d(2025, 5, 1),
        VENTE_NORMALE,
        dec!(100.13),
        dec!(8.12),
    ));
    let e = entree_annee_avec(lignes, VatPeriodicity::Quarterly, true);
    let (d_, _, bs) = concordance(&e, &e, true);
    assert!(
        bs.iter()
            .any(|b| b.instantane.totals.payable_rounded != b.instantane.totals.payable)
    );
    assert_eq!(d_.totals.payable, Decimal::ZERO);
    assert_eq!(
        d_.totals.payable_rounded,
        Decimal::ZERO,
        "jamais un delta d'arrondi"
    );
}

#[test]
fn cas_une_vente_ajoutee_dans_le_t2() {
    let base = vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(1000), dec!(81));
    let depose = entree_annee(base.clone());
    let mut lignes = base;
    lignes.extend(vente(
        2,
        3,
        d(2025, 5, 3),
        VENTE_NORMALE,
        dec!(500),
        dec!(40.50),
    ));
    let courant = entree_annee(lignes);
    let (d_, lignes, bs) = concordance(&depose, &courant, false);
    assert_eq!(chiffre(&d_, 200), dec!(500));
    assert_eq!(chiffre(&d_, CHIFFRE_IMPOT_DU), dec!(40.50));
    assert_eq!(d_.totals.tax_due, dec!(40.50));
    assert_eq!(d_.supplies_per_rate.len(), 1);
    assert_eq!(
        (d_.supplies_per_rate[0].base, d_.supplies_per_rate[0].tax),
        (dec!(500), dec!(40.50))
    );
    assert!(lignes.iter().all(|l| l.journal_entry_id == 2));
    assert!(!lignes.is_empty());
    assert_eq!(d_.period.number, 0);
    assert_eq!(
        (d_.period.calendar_from, d_.period.calendar_till),
        (d(2025, 1, 1), d(2025, 12, 31))
    );
    assert!(!d_.period.provisional);
    // `annual.basis` : D_p du T2 seul non nul.
    let a = d_.annual.as_ref().unwrap();
    assert_eq!(a.basis.len(), 4);
    assert!(a.basis[0].figures.is_empty());
    assert_eq!(
        delta_declare_de_la_periode(a, 2),
        [
            MontantDeclare {
                chiffre: 200,
                amount: dec!(500)
            },
            MontantDeclare {
                chiffre: CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
                amount: dec!(500)
            },
            MontantDeclare {
                chiffre: CHIFFRE_IMPOT_DU,
                amount: dec!(40.50)
            },
        ]
    );
    assert!(ecart_de_ventilation(&d_, &bs, &[]).is_empty());
}

#[test]
fn cas_une_vente_supprimee_et_un_avoir_ajoute() {
    let mut lignes = vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(1000), dec!(81));
    lignes.extend(vente(
        2,
        3,
        d(2025, 5, 3),
        VENTE_NORMALE,
        dec!(500),
        dec!(40.50),
    ));
    let depose = entree_annee(lignes.clone());
    let mut courant_l: Vec<_> = lignes.into_iter().filter(|l| l.entry_id != 2).collect();
    // Avoir (235, réduit) : base et TVA au débit.
    courant_l.push(ligne_de_fixture(
        10,
        5,
        d(2025, 8, 1),
        AVOIR_REDUIT,
        VatLineRole::Base,
        1,
        dec!(100),
        Decimal::ZERO,
    ));
    courant_l.push(ligne_de_fixture(
        11,
        5,
        d(2025, 8, 1),
        AVOIR_REDUIT,
        VatLineRole::Tax,
        1,
        dec!(2.60),
        Decimal::ZERO,
    ));
    let courant = entree_annee(courant_l);
    let (d_, lignes, bs) = concordance(&depose, &courant, false);
    assert_eq!(chiffre(&d_, 200), dec!(-500));
    assert!(
        lignes
            .iter()
            .any(|l| l.journal_entry_id == 2 && l.base_amount < Decimal::ZERO)
    );
    assert!(lignes.iter().any(|l| l.journal_entry_id == 5));
    assert!(chiffre(&d_, 235) != Decimal::ZERO);
    assert!(d_.totals.payable < Decimal::ZERO);
    assert_eq!(chiffre(&d_, CHIFFRE_IMPOT_DU), Decimal::ZERO);
    assert_eq!(chiffre(&d_, CHIFFRE_AVOIR), -d_.totals.payable);
    assert!(ecart_de_ventilation(&d_, &bs, &[]).is_empty());
}

#[test]
fn cas_une_ligne_recodee_d_un_taux_a_l_autre() {
    let depose = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100),
        dec!(8.10),
    ));
    let courant = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_REDUITE,
        dec!(100),
        dec!(2.60),
    ));
    let (d_, lignes, _) = concordance(&depose, &courant, false);
    let par_taux: Vec<_> = d_
        .supplies_per_rate
        .iter()
        .map(|p| (p.rate, p.base))
        .collect();
    assert_eq!(par_taux, [(dec!(8.1), dec!(-100)), (dec!(2.6), dec!(100))]);
    // Deux clés par rôle et taux, de signes opposés.
    assert!(
        lignes
            .iter()
            .any(|l| l.vat_code_id == VENTE_NORMALE && l.base_amount == dec!(-100))
    );
    assert!(
        lignes
            .iter()
            .any(|l| l.vat_code_id == VENTE_REDUITE && l.base_amount == dec!(100))
    );
    assert_eq!(chiffre(&d_, 200), Decimal::ZERO);
}

#[test]
fn cas_un_montant_change_de_0_0001() {
    let depose = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100),
        dec!(8.10),
    ));
    let courant = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100.0001),
        dec!(8.10),
    ));
    let (d_, lignes, _) = concordance(&depose, &courant, false);
    assert_eq!(chiffre(&d_, 200), dec!(0.0001));
    // La ligne de base contribue au chiffre fixe et à sa ligne par taux.
    assert!(!lignes.is_empty());
    assert!(
        lignes
            .iter()
            .all(|l| l.base_amount == dec!(0.0001) && l.amount.is_zero())
    );
    assert!(!est_sans_difference(&d_));
}

#[test]
fn cas_une_acquisition_corrigee() {
    // La base corrigée de 100 à 200 (l'impôt de l'acquisition suit la base).
    let acq = |base: Decimal, tva: Decimal| {
        vec![
            ligne_de_fixture(
                1,
                1,
                d(2025, 6, 1),
                ACQUISITION_NORMALE,
                VatLineRole::Base,
                1,
                base,
                Decimal::ZERO,
            ),
            ligne_de_fixture(
                2,
                1,
                d(2025, 6, 1),
                ACQUISITION_NORMALE,
                VatLineRole::Tax,
                1,
                tva,
                Decimal::ZERO,
            ),
            ligne_de_fixture(
                3,
                1,
                d(2025, 6, 1),
                ACQUISITION_NORMALE,
                VatLineRole::Tax,
                1,
                Decimal::ZERO,
                tva,
            ),
        ]
    };
    let (d_, lignes, bs) = concordance(
        &entree_annee(acq(dec!(100), dec!(8.10))),
        &entree_annee(acq(dec!(200), dec!(16.20))),
        false,
    );
    assert_eq!(d_.totals.acquisition_base, dec!(100), "{:?}", d_.totals);
    assert_eq!(d_.acquisitions.len(), 1);
    assert_eq!(d_.acquisitions[0].base, dec!(100));
    assert!(lignes.iter().all(|l| l.journal_entry_id == 1));
    assert!(!lignes.is_empty());
    assert!(ecart_de_ventilation(&d_, &bs, &[]).is_empty());
}

#[test]
fn cas_un_recodage_de_meme_chiffre_et_de_meme_taux_ne_change_rien() {
    let depose = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100),
        dec!(8.10),
    ));
    let courant = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE_JUMELLE,
        dec!(100),
        dec!(8.10),
    ));
    let (d_, lignes, bs) = concordance(&depose, &courant, false);
    let notices_ = notices(&FaitsDesNotices {
        year: ANNEE,
        sans_difference: est_sans_difference(&d_),
        ecart_de_ventilation: ecart_de_ventilation(&d_, &bs, &[]),
        ..FaitsDesNotices::default()
    });
    // Deux codes de même chiffre et de même taux : delta nul, lignes opposées.
    assert!(est_sans_difference(&d_), "{:?}", d_.totals);
    assert!(lignes.iter().any(|l| l.vat_code_id == VENTE_NORMALE));
    assert!(
        lignes
            .iter()
            .any(|l| l.vat_code_id == VENTE_NORMALE_JUMELLE)
    );
    assert!(notices_.iter().any(|n| n.code == NOTICE_NO_DIFFERENCE));
    assert!(
        notices_
            .iter()
            .all(|n| n.code != NOTICE_PERIOD_SPLIT_MISMATCH)
    );
}

#[test]
fn cas_une_ligne_sans_contribution_ajoutee() {
    let base = vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(100), dec!(8.10));
    let depose = entree_annee(base.clone());
    let mut lignes = base;
    // Ligne différée : aucune contribution.
    lignes.push(ligne_de_fixture(
        9,
        3,
        d(2025, 3, 1),
        VENTE_NORMALE,
        VatLineRole::BaseDeferred,
        1,
        Decimal::ZERO,
        dec!(55),
    ));
    let (d_, lignes, _) = concordance(&depose, &entree_annee(lignes), false);
    assert!(lignes.is_empty());
    assert!(est_sans_difference(&d_));
}

#[test]
fn la_cle_des_lignes_du_delta_ignore_l_identifiant_de_ligne() {
    let a = instantane(&entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100),
        dec!(8.10),
    )))
    .1;
    let mut b = a.clone();
    for l in &mut b {
        l.journal_entry_line_id += 50;
    }
    assert!(lignes_du_delta(&b, &a).is_empty());
    // Une seule clé de chaque côté, signée.
    let delta = lignes_du_delta(&a, &[]);
    assert_eq!(
        delta.len(),
        a.iter().filter(|l| l.form_box.is_some()).count()
    );
    let inverse = lignes_du_delta(&[], &a);
    assert!(
        inverse
            .iter()
            .zip(&delta)
            .all(|(x, y)| x.amount == -y.amount && x.base_amount == -y.base_amount)
    );
}

#[test]
fn le_payable_arrondi_du_delta_n_est_pas_la_difference_des_arrondis() {
    let depose = entree_annee_avec(
        vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(100), dec!(8.12)),
        VatPeriodicity::Quarterly,
        true,
    );
    let courant = entree_annee_avec(
        vente(1, 1, d(2025, 2, 1), VENTE_NORMALE, dec!(100), dec!(8.14)),
        VatPeriodicity::Quarterly,
        true,
    );
    let (d_, _, bs) = concordance(&depose, &courant, true);
    assert_eq!(d_.totals.payable, dec!(0.02));
    // Arrondi aux 5 ct en faveur de l'assujetti : 0.02 → 0.00.
    assert_eq!(
        d_.totals.payable_rounded,
        arrondir_solde(dec!(0.02), true).unwrap()
    );
    let difference =
        instantane(&courant).0.totals.payable_rounded - bs[0].instantane.totals.payable_rounded;
    assert_eq!(d_.totals.payable_rounded, Decimal::ZERO);
    let _ = difference;
    let (sans, _, _) = concordance(&depose, &courant, false);
    assert_eq!(sans.totals.payable_rounded, dec!(0.02));
    assert!(!sans.round_payable_to_5ct);
}

// ---------------------------------------------------------------------------
// AC-5.6, AC-5.7 — declaredDelta, changedSinceAnnual
// ---------------------------------------------------------------------------

fn base_declaree_de(
    period: u32,
    return_id: i64,
    revision: i32,
    status: &str,
    figures: Vec<ChiffreCompare>,
) -> BaseDeclaree {
    BaseDeclaree {
        period,
        period_from: d(2025, 1, 1),
        period_till: d(2025, 3, 31),
        return_id,
        revision,
        status: status.into(),
        figures,
        totals: TotauxDeclares {
            tax_due: Decimal::ZERO,
            input_tax: Decimal::ZERO,
            payable: Decimal::ZERO,
        },
    }
}

#[test]
fn le_delta_declare_d_une_periode() {
    let a = BaseDeLaConcordance {
        basis: vec![
            base_declaree_de(1, 11, 1, "filed", vec![]),
            base_declaree_de(
                2,
                12,
                1,
                "reopened",
                vec![ChiffreCompare {
                    chiffre: 200,
                    filed: dec!(0),
                    ledger: dec!(5),
                    delta: dec!(5),
                }],
            ),
        ],
        reopened_periods: vec![2],
    };
    assert!(
        delta_declare_de_la_periode(&a, 1).is_empty(),
        "présente sans delta"
    );
    assert_eq!(
        delta_declare_de_la_periode(&a, 2),
        [MontantDeclare {
            chiffre: 200,
            amount: dec!(5)
        }]
    );
    assert!(delta_declare_de_la_periode(&a, 3).is_empty(), "absente");
    // Sérialisation camelCase, aller-retour.
    let json = serde_json::to_value(&a).unwrap();
    assert!(json["basis"][1]["periodFrom"].is_string());
    assert_eq!(json["reopenedPeriods"], serde_json::json!([2]));
    let relu: BaseDeLaConcordance = serde_json::from_value(json).unwrap();
    assert_eq!(relu, a);
}

#[test]
fn modifiee_depuis_la_concordance_table() {
    use VatReturnKind::*;
    use VatReturnStatus::*;
    let a = BaseDeLaConcordance {
        basis: vec![base_declaree_de(2, 12, 1, "reopened", vec![])],
        reopened_periods: vec![2],
    };
    let depot = dt("2026-03-01 10:00:00.000");
    // Regelée au dépôt : même version, statut `filed` (compté `reopened`).
    assert!(!modifiee_depuis_la_concordance(
        &a,
        &v(12, 2, Initial, 1, Filed),
        Some(dt("2026-02-01 09:00:00.000")),
        depot,
        2
    ));
    // Inchangée, jamais rouverte.
    assert!(!modifiee_depuis_la_concordance(
        &a,
        &v(12, 2, Initial, 1, Filed),
        None,
        depot,
        2
    ));
    // Rouverte avant le dépôt puis regelée, puis rouverte depuis.
    assert!(modifiee_depuis_la_concordance(
        &a,
        &v(12, 2, Initial, 1, Reopened),
        Some(dt("2026-03-01 10:00:00.001")),
        depot,
        2
    ));
    // Rouverte avant le dépôt, encore rouverte (cas construit) : non changée.
    assert!(!modifiee_depuis_la_concordance(
        &a,
        &v(12, 2, Initial, 1, Reopened),
        Some(dt("2026-02-01 09:00:00.000")),
        depot,
        2
    ));
    // Rectifiée depuis : autre version.
    assert!(modifiee_depuis_la_concordance(
        &a,
        &v(15, 2, Correction, 2, Filed),
        None,
        depot,
        2
    ));
    // Période absente de `basis`.
    assert!(modifiee_depuis_la_concordance(
        &a,
        &v(16, 3, Initial, 1, Filed),
        None,
        depot,
        3
    ));
}

// ---------------------------------------------------------------------------
// AC-6 — la ventilation
// ---------------------------------------------------------------------------

#[test]
fn propriete_la_ventilation_tient() {
    for graine in 0..200 {
        let depose = entree_tiree(graine);
        let courant = entree_tiree(graine + 20_000);
        let (d_, _, bs) = concordance(&depose, &courant, false);
        assert!(
            ecart_de_ventilation(&d_, &bs, &[]).is_empty(),
            "graine {graine}"
        );
    }
}

#[test]
fn la_ventilation_signale_un_ecart() {
    let depose = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100),
        dec!(8.10),
    ));
    let courant = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(200),
        dec!(16.20),
    ));
    let (mut d_, _, bs) = concordance(&depose, &courant, false);
    for c in &mut d_.figures {
        if c.chiffre == 200 {
            c.amount += Decimal::ONE;
        }
    }
    d_.totals.payable += Decimal::ONE;
    assert_eq!(ecart_de_ventilation(&d_, &bs, &[]), [200, CHIFFRE_IMPOT_DU]);
    // Une période sans base compte son F_p entier.
    let (d2, _, bs2) = concordance(&depose, &courant, false);
    let sans = instantane(&entree_de_la_periode(&courant, &bs2[0].periode)).0;
    let bs_sans_t1: Vec<_> = bs2[1..].to_vec();
    let parties: Vec<&InstantaneDecompte> = vec![];
    let _ = parties;
    let d_sans = instantane_de_la_concordance(&instantane(&courant).0, &bs_sans_t1, &[], false);
    assert!(ecart_de_ventilation(&d_sans, &bs_sans_t1, &[&sans]).is_empty());
    let _ = d2;
}

// ---------------------------------------------------------------------------
// AC-7 — les délais
// ---------------------------------------------------------------------------

fn exercice(id: i64, start: NaiveDate, end: NaiveDate, closed: bool) -> ExerciceResume {
    ExerciceResume {
        id,
        name: format!("Exercice {id}"),
        start,
        end,
        closed,
    }
}

#[test]
fn delais_exercice_civil_trimestriel() {
    let ex = [exercice(1, d(2026, 1, 1), d(2026, 12, 31), true)];
    let delai = |jour| {
        delais_de_correction(
            &ex,
            2026,
            Some(VatPeriodicity::Quarterly),
            VatPeriodicity::Quarterly,
            jour,
        )
    };
    let x = &delai(d(2027, 8, 28))[0];
    assert_eq!(x.correction_day, d(2027, 6, 29));
    assert_eq!(
        (x.deadline_period.year, x.deadline_period.period),
        (2027, 2)
    );
    assert!(!x.deadline_period.periodicity_assumed);
    assert_eq!(x.filing_due, d(2027, 8, 29));
    assert_eq!(x.finalized_on, d(2027, 8, 28));
    assert_eq!(x.status, StatutDuDelai::Open);
    assert_eq!(delai(d(2027, 8, 29))[0].status, StatutDuDelai::Finalized);
    assert_eq!(
        delai(d(2027, 8, 30))[0].status,
        StatutDuDelai::DeadlinePassed
    );
    assert_eq!(x.fiscal_year_id, Some(1));
    assert!(!x.assumed_fiscal_year_end);
}

#[test]
fn delais_exercice_juillet_juin_deux_delais() {
    let ex = [
        exercice(2, d(2025, 7, 1), d(2026, 6, 30), false),
        exercice(1, d(2024, 7, 1), d(2025, 6, 30), true),
    ];
    let v = delais_de_correction(&ex, 2025, None, VatPeriodicity::Quarterly, d(2025, 9, 1));
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].fiscal_year_id, Some(1), "le plus proche d'abord");
    // 30.6.2025 + 180 = 27.12.2025, T4 2025 (périodicité de l'année).
    assert_eq!(v[0].correction_day, d(2025, 12, 27));
    assert_eq!(
        (v[0].deadline_period.year, v[0].deadline_period.period),
        (2025, 4)
    );
    assert!(!v[0].deadline_period.periodicity_assumed);
    // 30.6.2026 + 180 = 27.12.2026, année suivante non réglée : supposée.
    assert_eq!(v[1].deadline_period.year, 2026);
    assert!(v[1].deadline_period.periodicity_assumed);
}

#[test]
fn delais_bissextile_mensuel_annuel_et_sans_exercice() {
    // Année bissextile 2024 : 31.12.2024 + 180 = 29.6.2025.
    let v = delais_de_correction(
        &[],
        2024,
        Some(VatPeriodicity::Monthly),
        VatPeriodicity::Monthly,
        d(2025, 1, 1),
    );
    assert_eq!(v.len(), 1);
    assert!(v[0].assumed_fiscal_year_end);
    assert_eq!(v[0].fiscal_year_id, None);
    assert_eq!(v[0].correction_day, d(2025, 6, 29));
    assert_eq!(
        (v[0].deadline_period.period, v[0].filing_due),
        (6, d(2025, 8, 29))
    );
    // Exercice finissant le 29.2.2024 : jour 180 = 27.8.2024.
    let v = delais_de_correction(
        &[exercice(1, d(2023, 3, 1), d(2024, 2, 29), false)],
        2024,
        None,
        VatPeriodicity::Monthly,
        d(2024, 3, 1),
    );
    assert_eq!(v[0].correction_day, d(2024, 8, 27));
    // Annuel : échéance fin février de l'année qui suit, 29 février compris.
    let v = delais_de_correction(
        &[],
        2026,
        Some(VatPeriodicity::Yearly),
        VatPeriodicity::Yearly,
        d(2027, 1, 1),
    );
    assert_eq!(v[0].deadline_period.period, 1);
    assert_eq!(v[0].filing_due, d(2028, 2, 29));
    // Annuel : échéance avant finalisation possible.
    let v = delais_de_correction(
        &[],
        2027,
        Some(VatPeriodicity::Yearly),
        VatPeriodicity::Yearly,
        d(2029, 3, 1),
    );
    assert_eq!(v[0].filing_due, d(2029, 2, 28));
    assert_eq!(v[0].status, StatutDuDelai::DeadlinePassed);
}

#[test]
fn le_statut_veille_jour_lendemain() {
    assert_eq!(statut_du_delai(false, false), StatutDuDelai::Open);
    assert_eq!(statut_du_delai(true, false), StatutDuDelai::Finalized);
    assert_eq!(statut_du_delai(true, true), StatutDuDelai::DeadlinePassed);
    assert_eq!(statut_du_delai(false, true), StatutDuDelai::DeadlinePassed);
    let ex = [exercice(1, d(2026, 1, 1), d(2026, 12, 31), true)];
    for (jour, finalise, depasse) in [
        (d(2027, 8, 27), false, false),
        (d(2027, 8, 28), false, false),
        (d(2027, 8, 29), true, false),
        (d(2027, 8, 30), true, true),
    ] {
        let x = &delais_de_correction(
            &ex,
            2026,
            Some(VatPeriodicity::Quarterly),
            VatPeriodicity::Quarterly,
            jour,
        )[0];
        assert_eq!(
            (x.finalized, x.deadline_passed),
            (finalise, depasse),
            "{jour}"
        );
    }
    let json = serde_json::to_value(
        &delais_de_correction(&ex, 2026, None, VatPeriodicity::Quarterly, d(2027, 9, 1))[0],
    )
    .unwrap();
    assert_eq!(json["status"], "deadline_passed");
    assert!(
        json["deadlinePeriod"]["periodicityAssumed"]
            .as_bool()
            .unwrap()
    );
}

#[test]
fn l_echeance_de_remise() {
    let t2 = periode(2027, VatPeriodicity::Quarterly, 2).unwrap();
    assert_eq!(
        echeance_de_remise(&t2, VatPeriodicity::Quarterly),
        d(2027, 8, 29)
    );
    let a = periode(2027, VatPeriodicity::Yearly, 1).unwrap();
    assert_eq!(
        echeance_de_remise(&a, VatPeriodicity::Yearly),
        d(2028, 2, 29)
    );
}

// ---------------------------------------------------------------------------
// AC-8 — les notices
// ---------------------------------------------------------------------------

#[test]
fn les_notices_dans_l_ordre() {
    let ex = [
        exercice(1, d(2025, 1, 1), d(2025, 12, 31), false),
        exercice(2, d(2024, 1, 1), d(2024, 12, 31), false),
    ];
    let delais = delais_de_correction(&ex, 2025, None, VatPeriodicity::Quarterly, d(2026, 9, 1));
    let n = notices(&FaitsDesNotices {
        rouvertes: vec![PeriodeRouverte {
            period: 2,
            declared_delta: vec![MontantDeclare {
                chiffre: 200,
                amount: dec!(5),
            }],
        }],
        brouillons_orphelins: vec![BrouillonOrphelin {
            period: 2,
            return_id: 41,
        }],
        exercices: &ex,
        year: 2025,
        delais: &delais,
        ecart_de_ventilation: vec![200],
        hors_inscription: vec![1],
        sans_difference: true,
    });
    let codes: Vec<&str> = n.iter().map(|x| x.code).collect();
    assert_eq!(codes, NOTICE_CODES.to_vec());
    assert_eq!(n[0].params["periods"][0]["declaredDelta"][0]["box"], 200);
    // Story 84-7 : la notice des brouillons orphelins suit `PERIOD_REOPENED`.
    assert_eq!(n[1].params["periods"][0]["returnId"], 41);
    assert_eq!(n[2].params["fiscalYearName"], "Exercice 1");
    // Minimum : la seule notice du portail.
    let n = notices(&FaitsDesNotices {
        year: 2025,
        ..FaitsDesNotices::default()
    });
    assert_eq!(
        n.iter().map(|x| x.code).collect::<Vec<_>>(),
        [NOTICE_PORTAL_IMPORT_UNCONFIRMED]
    );
}

/// Story 84-7 (AC-8) : `CORRECTION_DRAFT_ORPHANED` vient juste après
/// `PERIOD_REOPENED` dans la liste fermée, porte `{ periods: [{ period,
/// returnId }] }` dans l'ordre reçu, et n'apparaît pas sans brouillon orphelin.
#[test]
fn notices_rangent_le_brouillon_orphelin_apres_les_periodes_rouvertes() {
    assert_eq!(NOTICE_CODES[0], NOTICE_PERIOD_REOPENED);
    assert_eq!(NOTICE_CODES[1], NOTICE_CORRECTION_DRAFT_ORPHANED);
    assert_eq!(NOTICE_CODES.len(), 9);
    let n = notices(&FaitsDesNotices {
        year: 2025,
        brouillons_orphelins: vec![
            BrouillonOrphelin {
                period: 1,
                return_id: 7,
            },
            BrouillonOrphelin {
                period: 3,
                return_id: 9,
            },
        ],
        ..FaitsDesNotices::default()
    });
    assert_eq!(n[0].code, NOTICE_CORRECTION_DRAFT_ORPHANED);
    assert_eq!(
        n[0].params,
        serde_json::json!({ "periods": [
            { "period": 1, "returnId": 7 },
            { "period": 3, "returnId": 9 },
        ] })
    );
    let sans = notices(&FaitsDesNotices {
        year: 2025,
        ..FaitsDesNotices::default()
    });
    assert!(
        sans.iter()
            .all(|x| x.code != NOTICE_CORRECTION_DRAFT_ORPHANED)
    );
}

#[test]
fn sans_difference_lit_chiffres_taux_et_totaux() {
    let e = entree_annee(vente(
        1,
        1,
        d(2025, 2, 1),
        VENTE_NORMALE,
        dec!(100),
        dec!(8.10),
    ));
    let (d_, _, _) = concordance(&e, &e, false);
    assert!(est_sans_difference(&d_));
    let mut x = d_.clone();
    x.totals.acquisition_base = Decimal::ONE;
    assert!(!est_sans_difference(&x));
}

// ---------------------------------------------------------------------------
// Revue de code P1 — L3, L6
// ---------------------------------------------------------------------------

/// L3 : un brouillon d'une période non requise n'est pas « déposé hors de
/// l'inscription » ; une version déposée l'est.
#[test]
fn hors_inscription_ne_compte_que_les_versions_deposees() {
    use VatReturnKind::*;
    use VatReturnStatus::*;
    let requises: Vec<_> = periodes_de_l_annee(ANNEE, VatPeriodicity::Quarterly)[1..].to_vec();
    let p = preparation(&requises, &[v(1, 1, Initial, 1, Draft)], None);
    assert!(
        p.hors_inscription.is_empty(),
        "un brouillon n'est pas déposé"
    );
    let p = preparation(&requises, &[v(1, 1, Initial, 1, Reopened)], None);
    assert_eq!(p.hors_inscription, [1]);
}

/// L6 : un solde hors de portée de l'arrondi garde le solde exact et pose un
/// avertissement bloquant, comme le formulaire — jamais avalé en silence.
#[test]
fn un_solde_hors_de_portee_de_l_arrondi_est_averti() {
    let e = entree_annee(Vec::new());
    let (mut f, _) = instantane(&e);
    f.totals.tax_due = Decimal::new(1, 13);
    let d_ = instantane_de_la_concordance(&f, &[], &[], false);
    assert_eq!(d_.totals.payable_rounded, d_.totals.payable);
    assert!(d_.warnings.iter().any(|w| w.blocking
        && w.code == crate::accounting::vat_form::CodeAvertissementFormulaire::BoxUnresolved));
}

// ---------------------------------------------------------------------------
// Story 86-5a2 (AC-1) — la concordance annuelle d'une année TDFN
// ---------------------------------------------------------------------------

/// Les codes de l'année TDFN : l'activité 1 (6,2 %) et une correction au 415.
const VENTE_D_ACTIVITE: i64 = 501;
const CORRECTION_415: i64 = 502;

/// L'entrée de l'année 2025 en TDFN semestrielle : activités et taux nets de
/// fixture, une vente de l'activité 1 par semestre (`(h1, h2)`), et, si
/// `correction`, une correction de l'impôt préalable de 12.30 au 415 (H1).
fn entree_tdfn(h1: Decimal, h2: Decimal, correction: bool) -> EntreeFormulaire {
    use crate::accounting::juridiction::Juridiction;
    use crate::accounting::vat_codes::VatCodeKind;
    use crate::accounting::vat_form::CHIFFRE_CORRECTION_PREALABLE;
    use crate::accounting::vat_form_generateur::{
        activites_de_fixture, code_d_activite, code_de_fixture, reglage_tdfn, taux_nets_de_fixture,
    };
    let codes: HashMap<i64, CodeDuFormulaire> = [
        code_d_activite(VENTE_D_ACTIVITE, 1, "normal"),
        code_de_fixture(
            CORRECTION_415,
            VatCodeKind::Correction,
            Some(CHIFFRE_CORRECTION_PREALABLE),
            Some("normal"),
            Juridiction::CH,
        ),
    ]
    .into_iter()
    .map(|c| (c.id, c))
    .collect();
    let vente = |id: i64, jour: NaiveDate, montant: Decimal| {
        ligne_de_fixture(
            id,
            id,
            jour,
            VENTE_D_ACTIVITE,
            VatLineRole::Base,
            1,
            Decimal::ZERO,
            montant,
        )
    };
    let mut lignes = vec![vente(1, d(ANNEE, 3, 10), h1), vente(2, d(ANNEE, 9, 10), h2)];
    if correction {
        lignes.push(ligne_de_fixture(
            3,
            3,
            d(ANNEE, 4, 2),
            CORRECTION_415,
            VatLineRole::Base,
            1,
            dec!(12.30),
            Decimal::ZERO,
        ));
    }
    let taux = taux_des_lignes(&lignes, &codes);
    EntreeFormulaire {
        reglage: reglage_tdfn(ANNEE),
        periode: periode_de_l_annee(ANNEE),
        inscriptions: vec![inscription(d(2020, 1, 1), None)],
        lignes,
        codes,
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(2026, 3, 1),
        activites: activites_de_fixture(),
        taux_nets: taux_nets_de_fixture(ANNEE),
    }
}

#[test]
fn la_somme_tdfn_porte_les_activites_des_parties_et_les_chiffres_de_la_methode() {
    use crate::accounting::vat_form::CHIFFRES_DU_FORMULAIRE_SIMPLE;
    let depose = entree_tdfn(dec!(1000), dec!(500), false);
    let courant = entree_tdfn(dec!(1100), dec!(500), false);
    let bs = bases(&depose, &courant);
    assert_eq!(bs.len(), 2, "deux semestres");
    let (f_annee, _) = instantane(&courant);
    let parties: Vec<&InstantaneDecompte> = bs.iter().map(|b| &b.instantane).collect();
    let somme = somme_des_instantanes(&f_annee, &parties);
    let ordre: Vec<u16> = somme.figures.iter().map(|c| c.chiffre).collect();
    assert_eq!(ordre, CHIFFRES_DU_FORMULAIRE_SIMPLE.to_vec());
    // Les activités sommées des parties (1000 + 500), non celles du modèle
    // (l'instantané recalculé de l'année : 1600).
    assert_eq!(somme.supplies_per_activity.len(), 1);
    let a = &somme.supplies_per_activity[0];
    assert_eq!((a.activity_id, a.rate), (1, Some(dec!(6.2))));
    assert_eq!(a.base, dec!(1500));
    assert_eq!(a.tax, Some(dec!(93)));
    assert_eq!(a.own_rate, Some(true), "celui de la première partie");
    // Les chiffres comparés : ceux de la méthode.
    let compares: Vec<u16> = chiffres_compares(&somme, &f_annee)
        .iter()
        .map(|c| c.chiffre)
        .collect();
    assert_eq!(compares, CHIFFRES_DU_FORMULAIRE_SIMPLE.to_vec());
    // La somme de zéro partie : aucune activité.
    assert!(
        somme_des_instantanes(&f_annee, &[])
            .supplies_per_activity
            .is_empty()
    );
}

#[test]
fn la_somme_tdfn_separe_une_activite_sans_taux() {
    let (mut p1, _) = instantane(&entree_tdfn(dec!(1000), dec!(0), false));
    let mut p2 = p1.clone();
    p2.supplies_per_activity[0].rate = None;
    p2.supplies_per_activity[0].tax = None;
    p2.supplies_per_activity[0].own_rate = None;
    p2.supplies_per_activity[0].base = dec!(40);
    // `6.20` et `6.2` : la même clé.
    p1.supplies_per_activity[0].rate = Some(dec!(6.20));
    let p3 = p1.clone();
    let somme = somme_des_instantanes(&p1, &[&p1, &p2, &p3]);
    assert_eq!(somme.supplies_per_activity.len(), 2);
    let (avec, sans) = (
        &somme.supplies_per_activity[0],
        &somme.supplies_per_activity[1],
    );
    assert_eq!(
        (avec.rate, avec.base, avec.tax),
        (Some(dec!(6.2)), dec!(2000), Some(dec!(124)))
    );
    assert_eq!((sans.rate, sans.base, sans.tax), (None, dec!(40), None));
}

#[test]
fn la_concordance_tdfn_rend_le_delta_d_une_activite_et_le_415() {
    let depose = entree_tdfn(dec!(1000), dec!(500), false);
    let courant = entree_tdfn(dec!(1100), dec!(500), true);
    let (d, _, _) = concordance(&depose, &courant, false);
    assert_eq!(d.method, VatMethod::NetTaxRate);
    // Le delta de l'activité, sans `own_rate` ; aucune ligne nulle.
    assert_eq!(
        d.supplies_per_activity.len(),
        1,
        "{:?}",
        d.supplies_per_activity
    );
    let a = &d.supplies_per_activity[0];
    assert_eq!(
        (a.activity_id, a.rate, a.own_rate),
        (1, Some(dec!(6.2)), None)
    );
    assert_eq!((a.base, a.tax), (dec!(100), Some(dec!(6.2))));
    assert_eq!(chiffre(&d, 200), dec!(100));
    assert_eq!(chiffre(&d, 415), dec!(12.30));
    // Les totaux : `taxDue` = 399 (impôt des activités), `inputTax` = −415,
    // `payable = taxDue − inputTax`.
    assert_eq!(d.totals.tax_due, dec!(6.2));
    assert_eq!(d.totals.input_tax, dec!(-12.30));
    assert_eq!(d.totals.payable, d.totals.tax_due - d.totals.input_tax);
    assert_eq!(d.totals.payable, dec!(18.50));
    assert_eq!(chiffre(&d, CHIFFRE_IMPOT_DU), dec!(18.50));
    assert!(!est_sans_difference(&d));
}

#[test]
fn la_concordance_tdfn_sans_difference_et_l_activite_seule_differente() {
    let depose = entree_tdfn(dec!(1000), dec!(500), false);
    let (d, _, _) = concordance(&depose, &depose, false);
    assert!(d.supplies_per_activity.is_empty(), "lignes nulles retirées");
    assert!(est_sans_difference(&d));
    // Une ligne par activité non nulle suffit à faire une différence.
    let mut seule = d.clone();
    seule.supplies_per_activity.push(ParActiviteInstantane {
        chiffre: 323,
        activity_id: 1,
        activity_number: "10001".into(),
        label: "Activité".into(),
        rate: None,
        own_rate: None,
        base: dec!(1),
        tax: None,
    });
    assert!(!est_sans_difference(&seule));
    seule.supplies_per_activity[0].base = Decimal::ZERO;
    seule.supplies_per_activity[0].tax = Some(dec!(0.01));
    assert!(!est_sans_difference(&seule));
}

/// Revue de code P1 (T1-L3) — la concordance annuelle après un taux net changé
/// depuis les dépôts : deux lignes de la même activité, l'ancien taux à base
/// négative et le nouveau à base positive ; la différence est réelle.
#[test]
fn la_concordance_tdfn_apres_un_taux_net_change() {
    let depose = entree_tdfn(dec!(1000), dec!(500), false);
    let mut courant = depose.clone();
    courant
        .taux_nets
        .get_mut(&(1, ANNEE))
        .expect("taux de l'activité 1")
        .rate = dec!(6.5);
    let (d, _, bs) = concordance(&depose, &courant, false);
    let (f_annee, _) = instantane(&courant);
    let parties: Vec<&InstantaneDecompte> = bs.iter().map(|b| &b.instantane).collect();
    let somme = somme_des_instantanes(&f_annee, &parties);
    assert_eq!(
        somme.supplies_per_activity.len(),
        1,
        "la somme déposée : l'ancien taux"
    );
    assert_eq!(somme.supplies_per_activity[0].rate, Some(dec!(6.2)));
    assert_eq!(
        d.supplies_per_activity.len(),
        2,
        "{:?}",
        d.supplies_per_activity
    );
    let (neuf, ancien) = (&d.supplies_per_activity[0], &d.supplies_per_activity[1]);
    assert_eq!(
        (neuf.rate, neuf.base, neuf.tax),
        (Some(dec!(6.5)), dec!(1500), Some(dec!(97.5)))
    );
    assert_eq!(
        (ancien.rate, ancien.base, ancien.tax),
        (Some(dec!(6.2)), dec!(-1500), Some(dec!(-93)))
    );
    assert!(
        d.supplies_per_activity
            .iter()
            .all(|a| a.activity_id == 1 && a.own_rate.is_none())
    );
    // Chiffre d'affaires inchangé, impôt changé.
    assert_eq!(chiffre(&d, 200), dec!(0));
    assert_eq!(d.totals.tax_due, dec!(4.5));
    assert!(!est_sans_difference(&d));
}
