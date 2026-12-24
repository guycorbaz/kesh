//! Générateur **déterministe** des propriétés du formulaire de TVA (Story 83-1a,
//! AC-6, C-1a-4, C-1a-9).
//!
//! Le dépôt n'a ni `proptest` ni `quickcheck` : un générateur congruentiel à
//! graine fixe tire des [`EntreeFormulaire`] reproductibles. Il est **une seule
//! définition**, réemployée par les propriétés de ce formulaire (AC-6, AC-9,
//! AC-12), par la concordance (83-3a, même crate), les corrections (83-4a) et le
//! XML (83-5b, par la feature `test-support`). Un appelant l'**étend** de ses
//! propres lignes par ses briques publiques ([`Lcg`], [`catalogue_de_codes`],
//! [`tirer_code`], [`tirer_groupe`], [`taux_suisse`]…), sans le réécrire.
//!
//! Les codes se construisent **par genre, chiffre, catégorie et juridiction**,
//! jamais par nom. Fixtures fictives.
//!
//! Compilé sous `cfg(test)` ou la feature `test-support` seulement : absent de
//! toute construction de production.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::accounting::balance::Journal;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat::line_vat_amount;
use crate::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use crate::accounting::vat_form::{
    CodeDuFormulaire, EntreeFormulaire, LigneCodeeLue, PeriodeCalendaire, TauxHistorique,
    TauxParDate,
};
use crate::accounting::vat_lines::{CodeLu, VatLineRole};
use crate::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use crate::chart_of_accounts::{AccountRole, AccountType};

/// Générateur congruentiel 64 bits (constantes de Knuth, MMIX), sortie par les
/// 32 bits de poids fort. Déterministe : une graine donne toujours le même tirage.
#[derive(Debug, Clone)]
pub struct Lcg(u64);

impl Lcg {
    /// Un générateur à la graine donnée.
    pub fn new(graine: u64) -> Self {
        Lcg(graine ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// Le tirage suivant (32 bits).
    pub fn suivant(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 32
    }

    /// Un entier de `0..n` (`n > 0`).
    pub fn entre(&mut self, n: u64) -> u64 {
        self.suivant() % n.max(1)
    }

    /// `true` avec une probabilité de `pour_cent` %.
    pub fn chance(&mut self, pour_cent: u64) -> bool {
        self.entre(100) < pour_cent
    }

    /// Un élément de la tranche (non vide).
    pub fn choisir<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.entre(v.len() as u64) as usize]
    }
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).expect("date de fixture")
}

/// La juridiction de fixture d'une autre juridiction que la Suisse.
pub fn juridiction_etrangere() -> Juridiction {
    "DE".parse().expect("juridiction de fixture")
}

/// Un code de fixture, construit par genre, chiffre fixe, catégorie et
/// juridiction ; valide pour les trois méthodes, actif, déductible à 100 %.
pub fn code_de_fixture(
    id: i64,
    kind: VatCodeKind,
    form_box: Option<u16>,
    categorie: Option<&str>,
    jurisdiction: Juridiction,
) -> CodeDuFormulaire {
    CodeDuFormulaire {
        id,
        code: format!("F{id}"),
        label: format!("Code de fixture {id}"),
        lu: CodeLu {
            kind,
            jurisdiction,
            rate_category: categorie.map(str::to_string),
            methods: MethodSet::ALL,
            active: true,
            deductible_pct: Decimal::ONE_HUNDRED,
            form_box,
            reverse_charge: false,
        },
    }
}

/// Une catégorie de taux propre à la société : absente de la table des chiffres
/// et sans taux suisse.
pub const CATEGORIE_MAISON: &str = "maison";

/// Le catalogue des codes du générateur : chaque genre, chaque chiffre fixe de
/// `form_boxes()`, des catégories de la table et hors table, des codes sans
/// chiffre résolu, et des codes d'une autre juridiction. Story 83-4a (AC-11) :
/// des acquisitions à chiffre de déduction (400, 405) et une antérieure à
/// chiffre hors règle (383), à côté des antérieures sans chiffre (ajoutées en
/// fin de liste : les identifiants des autres codes ne bougent pas).
pub fn catalogue_de_codes() -> Vec<CodeDuFormulaire> {
    use VatCodeKind::*;
    let ch = Juridiction::CH;
    let de = juridiction_etrangere();
    let spec: [(VatCodeKind, Option<u16>, Option<&str>, Juridiction); 34] = [
        (Sale, None, Some("normal"), ch),
        (Sale, None, Some("reduced"), ch),
        (Sale, None, Some("special"), ch),
        (Sale, None, Some(CATEGORIE_MAISON), ch),
        (Sale, None, None, ch),
        (Sale, Some(205), Some("normal"), ch),
        (Sale, Some(235), Some("reduced"), ch),
        (Sale, Some(235), Some(CATEGORIE_MAISON), ch),
        (Sale, Some(220), None, ch),
        (Sale, Some(221), None, ch),
        (Sale, Some(225), None, ch),
        (Sale, Some(230), Some("normal"), ch),
        (Sale, Some(280), None, ch),
        (Outside, Some(900), None, ch),
        (Outside, Some(910), None, ch),
        (Purchase, Some(400), Some("normal"), ch),
        (Purchase, Some(405), Some("reduced"), ch),
        (Purchase, Some(400), Some(CATEGORIE_MAISON), ch),
        (Correction, Some(410), Some("normal"), ch),
        (Correction, Some(415), Some("normal"), ch),
        (Correction, Some(420), None, ch),
        (Acquisition, None, Some("normal"), ch),
        (Acquisition, None, Some("reduced"), ch),
        (Sale, None, Some("normal"), de),
        (Purchase, Some(400), Some("normal"), de),
        (Sale, Some(205), None, ch),
        (Acquisition, None, Some(CATEGORIE_MAISON), ch),
        // Acquisition sans catégorie : sa dette n'a pas de taux (Story 83-4a ;
        // c'était le cas « chiffre étranger au genre » de C-1a-20).
        (Acquisition, Some(400), None, ch),
        // C-1a-20 : chiffre étranger au genre, ou absent d'un code hors champ.
        (Purchase, Some(410), None, ch),
        (Correction, Some(400), None, ch),
        (Outside, None, None, ch),
        // Story 83-4a (AC-11) : les deux familles, et une antérieure à 383.
        (Acquisition, Some(400), Some("normal"), ch),
        (Acquisition, Some(405), Some("reduced"), ch),
        (Acquisition, Some(383), Some("normal"), ch),
    ];
    spec.iter()
        .enumerate()
        .map(|(i, (k, b, c, j))| code_de_fixture(i as i64 + 1, *k, *b, *c, *j))
        .collect()
}

/// Un identifiant de code absent de tout catalogue (invariant de lecture rompu).
pub const CODE_ABSENT: i64 = 9_999;

/// L'historique suisse de fixture des trois catégories de la table : les taux en
/// vigueur du 1.1.2018 au 31.12.2023, puis depuis le 1.1.2024.
pub fn historique_suisse() -> Vec<TauxHistorique> {
    let mut v = Vec::new();
    for (categorie, avant, depuis) in [
        ("normal", Decimal::new(77, 1), Decimal::new(81, 1)),
        ("reduced", Decimal::new(25, 1), Decimal::new(26, 1)),
        ("special", Decimal::new(37, 1), Decimal::new(38, 1)),
    ] {
        v.push(TauxHistorique {
            categorie: categorie.to_string(),
            du: d(2018, 1, 1),
            au: Some(d(2023, 12, 31)),
            taux: avant,
        });
        v.push(TauxHistorique {
            categorie: categorie.to_string(),
            du: d(2024, 1, 1),
            au: None,
            taux: depuis,
        });
    }
    v
}

/// Le taux suisse de fixture d'une catégorie à une date, lu dans
/// [`historique_suisse`] (`None` hors de ses catégories et de ses dates).
pub fn taux_suisse(categorie: &str, date: NaiveDate) -> Option<Decimal> {
    historique_suisse()
        .into_iter()
        .find(|h| h.categorie == categorie && h.du <= date && h.au.is_none_or(|au| date <= au))
        .map(|h| h.taux)
}

/// La table des taux d'une entrée : pour chaque ligne dont le code porte une
/// catégorie, le taux suisse à la date de la ligne.
pub fn taux_des_lignes(
    lignes: &[LigneCodeeLue],
    codes: &HashMap<i64, CodeDuFormulaire>,
) -> TauxParDate {
    let mut t = TauxParDate::new();
    for l in lignes {
        if let Some(cat) = codes
            .get(&l.vat_code_id)
            .and_then(|c| c.lu.rate_category.clone())
        {
            let taux = taux_suisse(&cat, l.entry_date);
            t.insert((cat, l.entry_date), taux);
        }
    }
    t
}

/// Une ligne codée de fixture (journal OD, compte sans rôle, sans base déclarée).
/// Le compte est de type `Liability`, **jamais** `Revenue` (Story 85-8a1,
/// C-8a1-12) : un code d'achat ou d'acquisition d'une fixture n'est pas signalé
/// comme posé sur un compte de produit.
#[allow(clippy::too_many_arguments)]
pub fn ligne_de_fixture(
    line_id: i64,
    entry_id: i64,
    date: NaiveDate,
    vat_code_id: i64,
    vat_role: VatLineRole,
    vat_group: i16,
    debit: Decimal,
    credit: Decimal,
) -> LigneCodeeLue {
    LigneCodeeLue {
        line_id,
        entry_id,
        entry_number: entry_id,
        entry_date: date,
        journal: Journal::OD,
        description: format!("Écriture de fixture {entry_id}"),
        line_order: line_id as i32,
        account_id: 1,
        account_number: "9999".to_string(),
        account_name: "Compte de fixture".to_string(),
        account_role: None,
        account_type: AccountType::Liability,
        vat_code_id,
        vat_role,
        vat_group,
        debit,
        credit,
        vat_base_amount: None,
        est_contre_passation: false,
    }
}

/// Le réglage d'une année en méthode effective, contre-prestations convenues,
/// trimestriel.
pub fn reglage_effectif(year: i32) -> ReglageAnnee {
    ReglageAnnee {
        year,
        method: VatMethod::Effective,
        periodicity: VatPeriodicity::Quarterly,
        consideration: VatConsideration::Agreed,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

/// La période calendaire du générateur : elle franchit le changement de version
/// du formulaire (du 1.11.2023 au 29.2.2024 ; la fonction pure n'impose pas
/// qu'une période tienne dans une année).
pub fn periode_du_generateur() -> PeriodeCalendaire {
    PeriodeCalendaire {
        numero: 1,
        du: d(2023, 11, 1),
        au: d(2024, 2, 29),
    }
}

/// Un montant tiré : de 0 à 9 999,99, parfois à quatre décimales.
pub fn tirer_montant(rng: &mut Lcg) -> Decimal {
    if rng.chance(15) {
        Decimal::new(rng.entre(100_000_000) as i64, 4)
    } else {
        Decimal::new(rng.entre(1_000_000) as i64, 2)
    }
}

/// Un code tiré du catalogue.
pub fn tirer_code<'a>(rng: &mut Lcg, codes: &'a [CodeDuFormulaire]) -> &'a CodeDuFormulaire {
    rng.choisir(codes)
}

/// Les rôles de compte tirés pour une ligne de TVA (TVA due, impôt préalable,
/// étrangers, aucun).
const ROLES_DE_TVA: [Option<AccountRole>; 5] = [
    Some(AccountRole::VatPayable),
    Some(AccountRole::VatRecoverable),
    Some(AccountRole::ForeignVatPayable),
    Some(AccountRole::ForeignVatRecoverable),
    None,
];

/// Un groupe tiré : de zéro à deux lignes de base et de zéro à deux lignes de
/// TVA (au moins une ligne), du même code, des deux côtés, avec ou sans base
/// déclarée, parfois différées. `prochain_id` numérote les lignes.
pub fn tirer_groupe(
    rng: &mut Lcg,
    prochain_id: &mut i64,
    entry_id: i64,
    date: NaiveDate,
    vat_code_id: i64,
    vat_group: i16,
) -> Vec<LigneCodeeLue> {
    let bases = rng.entre(3);
    let taxes = if bases == 0 {
        1 + rng.entre(2)
    } else {
        rng.entre(3)
    };
    let mut v = Vec::new();
    for i in 0..(bases + taxes) {
        let role = if i < bases {
            if rng.chance(5) {
                VatLineRole::BaseDeferred
            } else {
                VatLineRole::Base
            }
        } else if rng.chance(5) {
            VatLineRole::TaxDeferred
        } else {
            VatLineRole::Tax
        };
        let montant = tirer_montant(rng);
        let (debit, credit) = if rng.chance(50) {
            (montant, Decimal::ZERO)
        } else {
            (Decimal::ZERO, montant)
        };
        *prochain_id += 1;
        let mut l = ligne_de_fixture(
            *prochain_id,
            entry_id,
            date,
            vat_code_id,
            role,
            vat_group,
            debit,
            credit,
        );
        if role.is_tax() {
            l.account_role = *rng.choisir(&ROLES_DE_TVA);
            if rng.chance(50) {
                l.vat_base_amount = Some(tirer_montant(rng));
            }
        }
        v.push(l);
    }
    v
}

/// Un groupe de diminution d'une vente d'une période ancienne (Q-1-8) : base au
/// débit, et TVA au débit au taux suisse du 31.12.2023 (celui de la vente
/// diminuée), quelle que soit la date de l'écriture.
pub fn groupe_de_diminution_ancienne(
    prochain_id: &mut i64,
    entry_id: i64,
    date: NaiveDate,
    vat_code_id: i64,
    categorie: &str,
    montant: Decimal,
) -> Vec<LigneCodeeLue> {
    let taux_ancien = taux_suisse(categorie, d(2023, 12, 31)).unwrap_or_default();
    let impot = line_vat_amount(montant, taux_ancien);
    let base = ligne_de_fixture(
        *prochain_id + 1,
        entry_id,
        date,
        vat_code_id,
        VatLineRole::Base,
        1,
        montant,
        Decimal::ZERO,
    );
    let mut tva = ligne_de_fixture(
        *prochain_id + 2,
        entry_id,
        date,
        vat_code_id,
        VatLineRole::Tax,
        1,
        impot,
        Decimal::ZERO,
    );
    tva.account_role = Some(AccountRole::VatPayable);
    *prochain_id += 2;
    vec![base, tva]
}

/// Les jeux d'inscriptions tirés : couvrante, commencée en cours de période,
/// radiée en cours de période, deux inscriptions séparées d'un trou, aucune.
pub fn tirer_inscriptions(rng: &mut Lcg) -> Vec<Inscription> {
    let i = |du, au| Inscription { id: None, du, au };
    match rng.entre(5) {
        0 => vec![i(d(2020, 1, 1), None)],
        1 => vec![i(d(2023, 12, 10), None)],
        2 => vec![i(d(2020, 1, 1), Some(d(2024, 1, 20)))],
        3 => vec![
            i(d(2020, 1, 1), Some(d(2023, 12, 20))),
            i(d(2024, 1, 6), None),
        ],
        _ => vec![],
    }
}

/// Une entrée tirée par graine : de 1 à 12 lignes, codes du
/// [`catalogue_de_codes`] (et parfois [`CODE_ABSENT`]), dates des deux versions
/// du formulaire, taux présents, absents ou `None`, inscriptions couvrantes ou
/// non, réglage arrondi aux 5 centimes ou non.
pub fn tirer_entree(graine: u64) -> EntreeFormulaire {
    let mut rng = Lcg::new(graine);
    let catalogue = catalogue_de_codes();
    let periode = periode_du_generateur();
    let jours = (periode.au - periode.du).num_days() as u64 + 1;
    let cible = 1 + rng.entre(12) as usize;
    let mut lignes: Vec<LigneCodeeLue> = Vec::new();
    let mut prochain_id = 0;
    let mut entry_id = 0;
    while lignes.len() < cible {
        entry_id += 1;
        let date = periode.du + chrono::Days::new(rng.entre(jours));
        let code_id = if rng.chance(3) {
            CODE_ABSENT
        } else {
            tirer_code(&mut rng, &catalogue).id
        };
        let groupe = 1 + rng.entre(2) as i16;
        let categorie = catalogue
            .iter()
            .find(|c| c.id == code_id && c.lu.kind == VatCodeKind::Sale)
            .and_then(|c| c.lu.rate_category.clone());
        match categorie {
            // Diminution d'une vente d'une période ancienne (Q-1-8).
            Some(cat) if rng.chance(15) => lignes.extend(groupe_de_diminution_ancienne(
                &mut prochain_id,
                entry_id,
                date,
                code_id,
                &cat,
                tirer_montant(&mut rng),
            )),
            _ => lignes.extend(tirer_groupe(
                &mut rng,
                &mut prochain_id,
                entry_id,
                date,
                code_id,
                groupe,
            )),
        }
    }
    lignes.truncate(cible);
    let codes: HashMap<i64, CodeDuFormulaire> = catalogue.into_iter().map(|c| (c.id, c)).collect();
    let mut taux = taux_des_lignes(&lignes, &codes);
    // Taux absents ou retirés de la table.
    let cles: Vec<_> = {
        let mut k: Vec<_> = taux.keys().cloned().collect();
        k.sort();
        k
    };
    for k in cles {
        match rng.entre(20) {
            0 => {
                taux.remove(&k);
            }
            1 => {
                taux.insert(k, None);
            }
            _ => {}
        }
    }
    let mut reglage = reglage_effectif(2024);
    reglage.round_payable_to_5ct = rng.chance(50);
    EntreeFormulaire {
        reglage,
        periode,
        inscriptions: tirer_inscriptions(&mut rng),
        lignes,
        codes,
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(2024, 3, 15),
    }
}

/// Le nombre de jeux des propriétés (au moins 2000, AC-6).
pub const JEUX_DES_PROPRIETES: u64 = 2_500;
