//! Story 83-2a — formulaires de décompte de **test**, partagés par les tests du
//! PDF (`pdf/vat_form/tests.rs`) et du CSV (`csv.rs`). Compilé sous
//! `#[cfg(test)]` seulement.
//!
//! Les agrégats (`figures`, `suppliesPerRate`, `acquisitions`, totaux) sont
//! **calculés depuis les contributions** des lignes : le CSV, qui écrit une
//! ligne par contribution, doit en redonner les sommes. Les chiffres par taux se
//! lisent dans la table datée de `kesh-core` (constantes `CHIFFRE_VENTE_*`,
//! `CHIFFRE_ACQUISITION_*`), jamais en dur.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use kesh_core::accounting::balance::Journal;
use kesh_core::accounting::vat_chiffres::{CHIFFRE_ACQUISITION_2018, CHIFFRE_ACQUISITION_2024};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{
    AvertissementFormulaire, CHIFFRE_AVOIR, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
    CHIFFRE_CONTRE_PRESTATIONS, CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_DEDUCTIONS, CHIFFRE_IMPOT_DU,
    CHIFFRE_PAR_ACTIVITE, CHIFFRES_DES_DEDUCTIONS, CHIFFRES_DU_FORMULAIRE,
    CHIFFRES_DU_FORMULAIRE_SIMPLE, Contribution, FormulaireTva, LigneDuFormulaire,
    LigneParActivite, LigneParTaux, MontantDuChiffre, PartContribution, PeriodeDuFormulaire,
    TotauxDuFormulaire, effet_sur_les_totaux,
};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use rust_decimal::Decimal;

pub(crate) fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Une contribution.
pub(crate) fn contribution(
    chiffre: u16,
    rate: Option<Decimal>,
    part: PartContribution,
    amount: Decimal,
) -> Contribution {
    Contribution {
        chiffre,
        rate,
        part,
        amount,
        activity_id: None,
        hors_comptes_de_tva: false,
    }
}

/// Une ligne du formulaire : `(id, compte, rôle, débit, crédit, contributions)`.
pub(crate) fn ligne(
    line_id: i64,
    compte: &str,
    role: VatLineRole,
    (debit, credit): (Decimal, Decimal),
    contributions: Vec<Contribution>,
) -> LigneDuFormulaire {
    LigneDuFormulaire {
        line_id,
        entry_id: 1000 + line_id,
        entry_number: 500 + line_id,
        entry_date: d(2025, 5, 2),
        journal: Journal::OD,
        description: format!("Ecriture {line_id}"),
        account_id: 10 + line_id,
        account_number: compte.to_string(),
        account_name: format!("Compte {compte}"),
        vat_code_id: 7,
        vat_code: "CODE".to_string(),
        vat_role: role,
        vat_group: 1,
        debit,
        credit,
        declared_base: None,
        contributions,
    }
}

/// La période T2 2025, close ou provisoire.
pub(crate) fn periode(provisional: bool) -> PeriodeDuFormulaire {
    PeriodeDuFormulaire {
        year: 2025,
        number: 2,
        periodicity: VatPeriodicity::Quarterly,
        calendar_from: d(2025, 4, 1),
        calendar_till: d(2025, 6, 30),
        from: Some(d(2025, 4, 1)),
        till: Some(d(2025, 6, 30)),
        provisional,
    }
}

/// `true` pour un chiffre d'acquisition (table datée).
fn est_acquisition(chiffre: u16) -> bool {
    [CHIFFRE_ACQUISITION_2018, CHIFFRE_ACQUISITION_2024].contains(&chiffre)
}

/// Le formulaire dont les agrégats sont **les sommes des contributions** de
/// `lines` (lignes par taux : par chiffre puis taux décroissant).
pub(crate) fn formulaire_depuis_les_lignes(
    lines: Vec<LigneDuFormulaire>,
    warnings: Vec<AvertissementFormulaire>,
) -> FormulaireTva {
    let mut fixes: BTreeMap<u16, Decimal> = BTreeMap::new();
    let mut par_taux: BTreeMap<(u16, std::cmp::Reverse<Decimal>), (Decimal, Decimal)> =
        BTreeMap::new();
    let (mut tax_due, mut input_tax) = (Decimal::ZERO, Decimal::ZERO);
    for c in lines.iter().flat_map(|l| &l.contributions) {
        let (du, prealable) = effet_sur_les_totaux(c);
        tax_due += du;
        input_tax += prealable;
        match c.rate {
            None => *fixes.entry(c.chiffre).or_default() += c.amount,
            Some(r) => {
                let e = par_taux
                    .entry((c.chiffre, std::cmp::Reverse(r)))
                    .or_default();
                match c.part {
                    PartContribution::Base => e.0 += c.amount,
                    PartContribution::Tax => e.1 += c.amount,
                }
            }
        }
    }
    let deductions: Decimal = CHIFFRES_DES_DEDUCTIONS
        .iter()
        .map(|c| fixes.get(c).copied().unwrap_or_default())
        .sum();
    let contre = fixes
        .get(&CHIFFRE_CONTRE_PRESTATIONS)
        .copied()
        .unwrap_or_default();
    fixes.insert(CHIFFRE_DEDUCTIONS, deductions);
    fixes.insert(CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE, contre - deductions);
    let payable = tax_due - input_tax;
    fixes.insert(CHIFFRE_IMPOT_DU, payable.max(Decimal::ZERO));
    fixes.insert(CHIFFRE_AVOIR, (-payable).max(Decimal::ZERO));
    let figures = CHIFFRES_DU_FORMULAIRE
        .iter()
        .map(|c| MontantDuChiffre {
            chiffre: *c,
            amount: fixes.get(c).copied().unwrap_or_default(),
        })
        .collect();
    let (mut supplies, mut acquisitions) = (Vec::new(), Vec::new());
    for ((chiffre, std::cmp::Reverse(rate)), (base, tax)) in par_taux {
        let l = LigneParTaux {
            chiffre,
            category: "normal".to_string(),
            rate,
            base,
            tax,
        };
        if est_acquisition(chiffre) {
            acquisitions.push(l);
        } else {
            supplies.push(l);
        }
    }
    let acquisition_base = acquisitions.iter().map(|l| l.base).sum();
    let acquisition_tax = acquisitions.iter().map(|l| l.tax).sum();
    FormulaireTva {
        period: periode(false),
        method: VatMethod::Effective,
        consideration: VatConsideration::Agreed,
        round_payable_to_5ct: false,
        figures,
        supplies_per_rate: supplies,
        supplies_per_activity: None,
        acquisitions,
        totals: TotauxDuFormulaire {
            tax_due,
            input_tax,
            payable,
            payable_rounded: payable.round_dp(2),
            acquisition_base,
            acquisition_tax,
        },
        lines,
        warnings,
        // Story 83-4a : champs d'information, sans effet sur le PDF ni le CSV.
        corrections: Vec::new(),
        non_deductible: Vec::new(),
    }
}

/// Un formulaire **sans ligne** dont chaque chiffre de `figures` porte un
/// montant unique (`chiffre + 0.07`), deux lignes de vente au même chiffre à
/// deux taux, et les lignes d'acquisition données.
pub(crate) fn formulaire_a_montants_uniques(
    supplies: Vec<LigneParTaux>,
    acquisitions: Vec<LigneParTaux>,
) -> FormulaireTva {
    let mut f = formulaire_depuis_les_lignes(Vec::new(), Vec::new());
    f.figures = CHIFFRES_DU_FORMULAIRE
        .iter()
        .map(|c| MontantDuChiffre {
            chiffre: *c,
            amount: Decimal::new(i64::from(*c) * 100 + 7, 2),
        })
        .collect();
    f.supplies_per_rate = supplies;
    f.acquisitions = acquisitions;
    f
}

/// Une ligne par taux de catégorie `normal`.
pub(crate) fn par_taux(chiffre: u16, rate: Decimal, base: Decimal, tax: Decimal) -> LigneParTaux {
    LigneParTaux {
        chiffre,
        category: "normal".to_string(),
        rate,
        base,
        tax,
    }
}

/// Story 86-5b — une contribution de base d'une activité TDFN (chiffre
/// [`CHIFFRE_PAR_ACTIVITE`], taux net de l'année ou `None`).
pub(crate) fn contribution_d_activite(
    activity_id: i64,
    rate: Option<Decimal>,
    amount: Decimal,
) -> Contribution {
    Contribution {
        activity_id: Some(activity_id),
        ..contribution(CHIFFRE_PAR_ACTIVITE, rate, PartContribution::Base, amount)
    }
}

/// Story 86-5b — un formulaire **TDFN** de test (`net_tax_rate`) : trois
/// activités, dont deux au **même** taux net (A « 12345 » d'identifiant 7, B
/// « 20000 » d'identifiant 3, 6,2 %) et une sans taux net (C « 30000 »
/// d'identifiant 9) ; les ventes de A sont sur les lignes 1 et 3, celle de B sur
/// la ligne 2 (l'ordre des lignes mêle les activités) ; une acquisition au taux
/// légal (base seule, aucune contribution d'impôt par ligne en méthode simple) ;
/// une correction au 415 hors comptes de TVA. Les agrégats sont les sommes des
/// contributions ; `figures` suit [`CHIFFRES_DU_FORMULAIRE_SIMPLE`].
pub(crate) fn formulaire_tdfn() -> FormulaireTva {
    let taux = Decimal::new(620, 2);
    let base = |c: u16, m: Decimal| contribution(c, None, PartContribution::Base, m);
    let vente = |id: i64, activite: i64, rate: Option<Decimal>, m: Decimal| {
        ligne(
            id,
            "3200",
            VatLineRole::Base,
            (Decimal::ZERO, m),
            vec![
                base(CHIFFRE_CONTRE_PRESTATIONS, m),
                contribution_d_activite(activite, rate, m),
            ],
        )
    };
    let mut correction = contribution(
        CHIFFRE_CORRECTION_PREALABLE,
        None,
        PartContribution::Tax,
        Decimal::new(1000, 2),
    );
    correction.hors_comptes_de_tva = true;
    let lines = vec![
        vente(1, 7, Some(taux), Decimal::new(100_000, 2)),
        vente(2, 3, Some(taux), Decimal::new(50_000, 2)),
        vente(3, 7, Some(taux), Decimal::new(20_000, 2)),
        vente(4, 9, None, Decimal::new(5_000, 2)),
        ligne(
            5,
            "4200",
            VatLineRole::Base,
            (Decimal::new(10_000, 2), Decimal::ZERO),
            vec![contribution(
                CHIFFRE_ACQUISITION_2024,
                Some(Decimal::new(810, 2)),
                PartContribution::Base,
                Decimal::new(10_000, 2),
            )],
        ),
        ligne(
            6,
            "2200",
            VatLineRole::Tax,
            (Decimal::ZERO, Decimal::new(1000, 2)),
            vec![correction],
        ),
    ];
    let activite = |id: i64, numero: &str, label: &str, rate: Option<Decimal>| {
        let base: Decimal = lines
            .iter()
            .flat_map(|l| &l.contributions)
            .filter(|c| c.activity_id == Some(id))
            .map(|c| c.amount)
            .sum();
        LigneParActivite {
            chiffre: CHIFFRE_PAR_ACTIVITE,
            activity_id: id,
            activity_number: numero.to_string(),
            label: label.to_string(),
            rate,
            own_rate: rate.map(|_| true),
            base,
            tax: rate.map(|r| base * r / Decimal::ONE_HUNDRED),
        }
    };
    let activites = vec![
        activite(7, "12345", "Conseil", Some(taux)),
        activite(3, "20000", "Vente", Some(taux)),
        activite(9, "30000", "Atelier", None),
    ];
    let acquisitions = vec![LigneParTaux {
        chiffre: CHIFFRE_ACQUISITION_2024,
        category: "normal".to_string(),
        rate: Decimal::new(810, 2),
        base: Decimal::new(10_000, 2),
        tax: Decimal::new(810, 2),
    }];
    let chiffre_d_affaires: Decimal = Decimal::new(175_000, 2);
    let correction_415 = Decimal::new(1000, 2);
    let tax_due: Decimal = activites.iter().filter_map(|a| a.tax).sum::<Decimal>()
        + acquisitions.iter().map(|l| l.tax).sum::<Decimal>();
    let input_tax = -correction_415;
    let payable = tax_due - input_tax;
    let montant = |c: u16| match c {
        CHIFFRE_CONTRE_PRESTATIONS | CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE => chiffre_d_affaires,
        CHIFFRE_CORRECTION_PREALABLE => correction_415,
        CHIFFRE_IMPOT_DU => payable.max(Decimal::ZERO),
        _ => Decimal::ZERO,
    };
    let mut f = formulaire_depuis_les_lignes(Vec::new(), Vec::new());
    f.method = VatMethod::NetTaxRate;
    f.figures = CHIFFRES_DU_FORMULAIRE_SIMPLE
        .iter()
        .map(|c| MontantDuChiffre {
            chiffre: *c,
            amount: montant(*c),
        })
        .collect();
    f.supplies_per_rate = Vec::new();
    f.supplies_per_activity = Some(activites);
    f.acquisitions = acquisitions;
    f.totals = TotauxDuFormulaire {
        tax_due,
        input_tax,
        payable,
        payable_rounded: payable.round_dp(2),
        acquisition_base: Decimal::new(10_000, 2),
        acquisition_tax: Decimal::new(810, 2),
    };
    f.lines = lines;
    f
}
