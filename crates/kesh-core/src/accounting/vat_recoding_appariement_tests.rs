//! Tests de l'appariement des lignes de TVA (Story 82-4a, AC-1) : table de cas
//! et test de parité avec l'avertissement de 81-4b. Fixtures fictives ; aucun
//! code du jeu suisse n'est nommé (les codes sont des identifiants d'essai, par
//! genre, catégorie et part déductible).

use super::*;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use crate::accounting::vat_lines::{
    CodeAvertissementTva, CodeLu, LigneACoder, LineVat, TauxALaDate, controler_lignes,
};
use crate::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use crate::chart_of_accounts::{AccountRole, AccountType};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::collections::{HashMap, HashSet};

// --- codes d'essai ------------------------------------------------------------

const VENTE: i64 = 1;
const ACHAT: i64 = 2;
const ACHAT_50: i64 = 3;
const VENTE_RED: i64 = 4;
const EXONERE: i64 = 5;
const ACQUISITION: i64 = 6;
const ACHAT_RED: i64 = 7;
const VENTE_BIS: i64 = 8;
const SANS_TAUX: i64 = 9;
/// Vente et achat (part déductible 50 %) d'une juridiction étrangère d'essai
/// (C-82-4a-15 ; revue de code P1, M1).
const VENTE_ETR: i64 = 10;
const ACHAT_ETR_50: i64 = 11;

/// La juridiction étrangère d'essai, et son taux normal (distinct du taux
/// suisse : une ligne ne concorde qu'avec la base de sa juridiction).
fn etrangere() -> Juridiction {
    "DE".parse().unwrap()
}

fn code(kind: VatCodeKind, cat: Option<&str>, pct: Decimal) -> CodeLu {
    code_de(Juridiction::CH, kind, cat, pct)
}

fn code_de(
    jurisdiction: Juridiction,
    kind: VatCodeKind,
    cat: Option<&str>,
    pct: Decimal,
) -> CodeLu {
    CodeLu {
        kind,
        jurisdiction,
        rate_category: cat.map(str::to_string),
        methods: MethodSet::ALL,
        active: true,
        deductible_pct: pct,
        form_box: None,
        reverse_charge: false,
    }
}

fn codes() -> HashMap<i64, CodeLu> {
    let mut c = HashMap::new();
    c.insert(VENTE, code(VatCodeKind::Sale, Some("normal"), dec!(100)));
    c.insert(
        ACHAT,
        code(VatCodeKind::Purchase, Some("normal"), dec!(100)),
    );
    c.insert(
        ACHAT_50,
        code(VatCodeKind::Purchase, Some("normal"), dec!(50)),
    );
    c.insert(
        VENTE_RED,
        code(VatCodeKind::Sale, Some("reduced"), dec!(100)),
    );
    c.insert(EXONERE, code(VatCodeKind::Sale, None, dec!(100)));
    c.insert(
        ACQUISITION,
        code(VatCodeKind::Acquisition, Some("normal"), dec!(100)),
    );
    c.insert(
        ACHAT_RED,
        code(VatCodeKind::Purchase, Some("reduced"), dec!(100)),
    );
    c.insert(
        VENTE_BIS,
        code(VatCodeKind::Sale, Some("normal"), dec!(100)),
    );
    c.insert(
        SANS_TAUX,
        code(VatCodeKind::Sale, Some("inexistante"), dec!(100)),
    );
    c.insert(
        VENTE_ETR,
        code_de(etrangere(), VatCodeKind::Sale, Some("normal"), dec!(100)),
    );
    c.insert(
        ACHAT_ETR_50,
        code_de(etrangere(), VatCodeKind::Purchase, Some("normal"), dec!(50)),
    );
    c
}

fn taux_avec(normal: Decimal) -> TauxALaDate {
    let mut t = TauxALaDate::new();
    t.insert((Juridiction::CH, "normal".into()), Some(normal));
    t.insert((Juridiction::CH, "reduced".into()), Some(dec!(2.6)));
    t.insert((Juridiction::CH, "inexistante".into()), None);
    t.insert((etrangere(), "normal".into()), Some(dec!(19)));
    t
}

fn taux() -> TauxALaDate {
    taux_avec(dec!(8.1))
}

// --- statuts ----------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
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
            consideration,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

fn effective() -> StatutTva {
    assujetti(VatMethod::Effective, VatConsideration::Agreed)
}

// --- lignes -----------------------------------------------------------------

/// Un compte d'essai : son rôle et son type.
#[derive(Clone, Copy)]
enum Compte {
    Banque,
    Produit,
    Charge,
    TvaDue,
    Prealable,
    TvaDueDifferee,
    /// TVA étrangère due et impôt préalable étranger.
    TvaDueEtr,
    PrealableEtr,
}

impl Compte {
    fn role(self) -> Option<AccountRole> {
        match self {
            Self::Banque | Self::Produit | Self::Charge => None,
            Self::TvaDue => Some(AccountRole::VatPayable),
            Self::Prealable => Some(AccountRole::VatRecoverable),
            Self::TvaDueDifferee => Some(AccountRole::VatPayableDeferred),
            Self::TvaDueEtr => Some(AccountRole::ForeignVatPayable),
            Self::PrealableEtr => Some(AccountRole::ForeignVatRecoverable),
        }
    }
    fn account_type(self) -> AccountType {
        match self {
            Self::Banque | Self::Prealable | Self::PrealableEtr => AccountType::Asset,
            Self::TvaDue | Self::TvaDueDifferee | Self::TvaDueEtr => AccountType::Liability,
            Self::Produit => AccountType::Revenue,
            Self::Charge => AccountType::Expense,
        }
    }
}

/// Une ligne : compte, montant signé (débit positif), proposition, attributs.
struct L {
    compte: Compte,
    montant: Decimal,
    proposition: Option<i64>,
    vat: Option<LineVat>,
}

fn l(compte: Compte, montant: Decimal) -> L {
    L {
        compte,
        montant,
        proposition: None,
        vat: None,
    }
}

/// Une base proposée (ligne sans code hors compte de TVA, proposition `code`).
fn p(compte: Compte, montant: Decimal, code: i64) -> L {
    L {
        proposition: Some(code),
        ..l(compte, montant)
    }
}

/// Une ligne codée.
fn c(compte: Compte, montant: Decimal, code_id: i64, role: VatLineRole, group: i16) -> L {
    L {
        vat: Some(LineVat {
            code_id,
            role,
            group,
            base_amount: None,
            activity_id: None,
        }),
        ..l(compte, montant)
    }
}

/// Les lignes de l'écriture : identifiants 100, 101, … et rangs 1, 2, … ; la
/// banque équilibre (ajoutée en dernière ligne).
fn ecriture(lignes: Vec<L>) -> Vec<LigneEcriture> {
    let solde: Decimal = lignes.iter().map(|x| x.montant).sum();
    let mut lignes = lignes;
    if !solde.is_zero() {
        lignes.push(l(Compte::Banque, -solde));
    }
    lignes
        .into_iter()
        .enumerate()
        .map(|(i, x)| LigneEcriture {
            line_id: 100 + i as i64,
            rang: i + 1,
            debit: x.montant.max(Decimal::ZERO),
            credit: (-x.montant).max(Decimal::ZERO),
            role_compte: x.compte.role(),
            vat: x.vat,
            proposition: x.proposition,
        })
        .collect()
}

fn apparier_avec(statut: &StatutTva, lignes: &[LigneEcriture], t: &TauxALaDate) -> Appariement {
    let codes = codes();
    apparier(&EntreeAppariement {
        statut,
        lignes,
        codes: &codes,
        taux: t,
    })
    .unwrap()
}

fn app(lignes: &[LigneEcriture]) -> Appariement {
    apparier_avec(&effective(), lignes, &taux())
}

fn paire(tax: i64, code_id: i64, groupe: i16, bases: &[i64], a_coder: &[i64]) -> Paire {
    Paire {
        tax_line_id: tax,
        code_id,
        groupe,
        bases: bases.to_vec(),
        bases_a_coder: a_coder.to_vec(),
    }
}

/// La raison de la seule ligne à rattacher, sans paire.
fn seule_raison(a: &Appariement) -> RaisonARattacher {
    assert!(a.paires.is_empty(), "{a:?}");
    assert_eq!(a.a_rattacher.len(), 1, "{a:?}");
    a.a_rattacher[0].1
}

// --- table de cas -----------------------------------------------------------

#[test]
fn ecriture_sans_ligne_de_tva_non_listee() {
    let e = ecriture(vec![p(Compte::Produit, dec!(-100), VENTE)]);
    assert_eq!(app(&e), Appariement::default());
}

#[test]
fn achat_simple() {
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT),
        l(Compte::Prealable, dec!(8.10)),
    ]);
    let a = app(&e);
    assert_eq!(a.raison_ecriture, None);
    assert_eq!(a.paires, vec![paire(101, ACHAT, 1, &[100], &[100])]);
    assert!(a.a_rattacher.is_empty());
}

#[test]
fn vente_a_un_centime() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDue, dec!(-8.11)),
    ]);
    assert_eq!(app(&e).paires, vec![paire(101, VENTE, 1, &[100], &[100])]);
}

#[test]
fn deux_bases_au_meme_code_tolerance_de_deux_centimes() {
    let e = ecriture(vec![
        p(Compte::Charge, dec!(33.33), ACHAT),
        p(Compte::Charge, dec!(66.67), ACHAT),
        l(Compte::Prealable, dec!(8.12)),
    ]);
    assert_eq!(
        app(&e).paires,
        vec![paire(102, ACHAT, 1, &[100, 101], &[100, 101])]
    );
    let e = ecriture(vec![
        p(Compte::Charge, dec!(33.33), ACHAT),
        p(Compte::Charge, dec!(66.67), ACHAT),
        l(Compte::Prealable, dec!(8.13)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn deux_codes_deux_lignes_de_tva() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        p(Compte::Produit, dec!(-100), VENTE_RED),
        l(Compte::TvaDue, dec!(-8.10)),
        l(Compte::TvaDue, dec!(-2.60)),
    ]);
    assert_eq!(
        app(&e).paires,
        vec![
            paire(102, VENTE, 1, &[100], &[100]),
            paire(103, VENTE_RED, 2, &[101], &[101]),
        ]
    );
}

#[test]
fn deux_codes_au_meme_taux_et_deux_tva_egales_ambigu() {
    let lignes = vec![
        p(Compte::Produit, dec!(-100), VENTE),
        p(Compte::Produit, dec!(-100), VENTE_BIS),
        l(Compte::TvaDue, dec!(-8.10)),
        l(Compte::TvaDue, dec!(-8.10)),
    ];
    let a = app(&ecriture(lignes));
    assert!(a.paires.is_empty(), "{a:?}");
    assert_eq!(
        a.a_rattacher,
        vec![
            (102, RaisonARattacher::Ambiguous),
            (103, RaisonARattacher::Ambiguous)
        ]
    );
}

#[test]
fn deux_candidats_egaux_ne_se_departagent_pas_par_l_ordre() {
    // Une seule TVA, deux ensembles concordants : ni l'ordre des lignes, ni le
    // compte ne choisissent (C-82-4a-4).
    for lignes in [
        vec![
            p(Compte::Produit, dec!(-100), VENTE),
            p(Compte::Produit, dec!(-100), VENTE_BIS),
            l(Compte::TvaDue, dec!(-8.10)),
        ],
        vec![
            p(Compte::Produit, dec!(-100), VENTE_BIS),
            p(Compte::Produit, dec!(-100), VENTE),
            l(Compte::TvaDue, dec!(-8.10)),
        ],
    ] {
        assert_eq!(
            seule_raison(&app(&ecriture(lignes))),
            RaisonARattacher::Ambiguous
        );
    }
}

#[test]
fn une_tva_pour_deux_codes() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        p(Compte::Produit, dec!(-100), VENTE_RED),
        l(Compte::TvaDue, dec!(-10.70)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::SeveralCodes);
}

#[test]
fn tva_a_deux_centimes() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDue, dec!(-8.12)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn sens_contraire() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDue, dec!(8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn genre_incompatible_vente_sur_impot_prealable() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::Prealable, dec!(-8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoBase);
}

#[test]
fn aucune_base_tva_a_l_importation() {
    let e = ecriture(vec![l(Compte::Prealable, dec!(8.10))]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoBase);
}

#[test]
fn part_deductible_concorde_tva_entiere_non() {
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT_50),
        l(Compte::Prealable, dec!(4.05)),
    ]);
    assert_eq!(
        app(&e).paires,
        vec![paire(101, ACHAT_50, 1, &[100], &[100])]
    );
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT_50),
        l(Compte::Prealable, dec!(8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn base_au_code_exonere_ignoree() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), EXONERE),
        l(Compte::TvaDue, dec!(-8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoBase);
}

#[test]
fn ecriture_partiellement_codee_groupe_existant_apparie() {
    // La charge codée (groupe 3) ; une autre charge sans code, proposée : elle
    // n'entre pas dans l'ensemble (sinon la base vaudrait 150).
    let e = ecriture(vec![
        c(Compte::Charge, dec!(100), ACHAT, VatLineRole::Base, 3),
        p(Compte::Charge, dec!(50), ACHAT),
        l(Compte::Prealable, dec!(8.10)),
    ]);
    let a = app(&e);
    assert_eq!(
        a.raison_ecriture, None,
        "codée en partie : pas de raison d'écriture"
    );
    assert_eq!(a.paires, vec![paire(102, ACHAT, 3, &[100], &[])]);
}

#[test]
fn groupe_existant_deja_muni_d_une_tax_ignore() {
    let e = ecriture(vec![
        c(Compte::Charge, dec!(100), ACHAT, VatLineRole::Base, 1),
        c(Compte::Prealable, dec!(8.10), ACHAT, VatLineRole::Tax, 1),
        l(Compte::Prealable, dec!(8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoBase);
}

#[test]
fn base_proposee_et_part_non_deductible_sans_code_sur_le_meme_compte() {
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT_50),
        p(Compte::Charge, dec!(4.05), ACHAT_50),
        l(Compte::Prealable, dec!(4.05)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn taux_absent() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), SANS_TAUX),
        l(Compte::TvaDue, dec!(-8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::RateMissing);
}

#[test]
fn raisons_d_ecriture() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDue, dec!(-8.10)),
    ]);
    for (statut, attendue) in [
        (
            assujetti(VatMethod::Effective, VatConsideration::Received),
            RaisonARattacher::ReceivedMode,
        ),
        (
            assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed),
            RaisonARattacher::NetRateVatLine,
        ),
        (
            assujetti(VatMethod::FlatRate, VatConsideration::Agreed),
            RaisonARattacher::NetRateVatLine,
        ),
        (
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::HorsInscription,
            },
            RaisonARattacher::NotAssessed,
        ),
        (
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::AnneeNonReglee,
            },
            RaisonARattacher::NotAssessed,
        ),
    ] {
        let a = apparier_avec(&statut, &e, &taux());
        assert_eq!(a.raison_ecriture, Some(attendue));
        assert!(a.paires.is_empty());
        assert_eq!(a.a_rattacher, vec![(101, attendue)]);
    }
}

#[test]
fn ligne_de_tva_sans_code_et_codee_en_partie_pas_de_raison_d_ecriture() {
    // `VAT_LINE_TO_PAIR` et `ENTRY_PARTLY_CODED` du recodage ne retiennent rien.
    let e = ecriture(vec![
        c(Compte::Charge, dec!(100), ACHAT, VatLineRole::Base, 1),
        l(Compte::Prealable, dec!(8.10)),
    ]);
    let a = app(&e);
    assert_eq!(a.raison_ecriture, None);
    assert_eq!(a.paires.len(), 1);
}

#[test]
fn compte_differe() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDueDifferee, dec!(-8.10)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::DeferredVatAccount);
}

#[test]
fn taux_de_la_date() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDue, dec!(-7.70)),
    ]);
    // Écriture de 2023 (7,7) : paire ; même écriture lue au taux 2024 : non.
    assert_eq!(
        apparier_avec(&effective(), &e, &taux_avec(dec!(7.7)))
            .paires
            .len(),
        1
    );
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn contre_passation_meme_proposition_sens_inverses() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(100), VENTE),
        l(Compte::TvaDue, dec!(8.10)),
    ]);
    assert_eq!(app(&e).paires, vec![paire(101, VENTE, 1, &[100], &[100])]);
}

#[test]
fn avoir_au_debit_du_produit_et_de_la_tva_due() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(50), VENTE),
        l(Compte::TvaDue, dec!(4.05)),
    ]);
    assert_eq!(app(&e).paires.len(), 1);
}

#[test]
fn tva_saisie_en_deux_lignes_pour_un_ensemble() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        l(Compte::TvaDue, dec!(-4.05)),
        l(Compte::TvaDue, dec!(-4.05)),
    ]);
    let a = app(&e);
    assert!(a.paires.is_empty());
    assert_eq!(
        a.a_rattacher,
        vec![
            (101, RaisonARattacher::NoMatch),
            (102, RaisonARattacher::NoMatch)
        ]
    );
}

#[test]
fn impot_sur_les_acquisitions() {
    // TVA due sans base (aucun genre n'apparie `acquisition`) ; impôt préalable
    // sur la charge au code d'achat proposé : paire.
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT),
        l(Compte::Prealable, dec!(8.10)),
        l(Compte::TvaDue, dec!(-8.10)),
    ]);
    let a = app(&e);
    assert_eq!(a.paires, vec![paire(101, ACHAT, 1, &[100], &[100])]);
    assert_eq!(a.a_rattacher, vec![(102, RaisonARattacher::NoBase)]);
    let _ = ACQUISITION;
}

#[test]
fn facture_fournisseur_un_taux_trois_charges() {
    // TVA par ligne arrondie puis sommée : 3 × 0,81 = 2,43 ; base × taux = 2,44.
    let e = ecriture(vec![
        p(Compte::Charge, dec!(10.05), ACHAT),
        p(Compte::Charge, dec!(10.05), ACHAT),
        p(Compte::Charge, dec!(10.05), ACHAT),
        l(Compte::Prealable, dec!(2.43)),
    ]);
    assert_eq!(
        app(&e).paires,
        vec![paire(103, ACHAT, 1, &[100, 101, 102], &[100, 101, 102])]
    );
}

#[test]
fn facture_fournisseur_deux_codes_une_ligne_d_impot_prealable() {
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT),
        p(Compte::Charge, dec!(100), ACHAT_RED),
        l(Compte::Prealable, dec!(10.70)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::SeveralCodes);
}

#[test]
fn grouper_paires_sur_une_selection() {
    // Deux paires proposées (groupes 1 et 2) ; la seule seconde confirmée prend 1.
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE),
        p(Compte::Produit, dec!(-100), VENTE_RED),
        l(Compte::TvaDue, dec!(-8.10)),
        l(Compte::TvaDue, dec!(-2.60)),
    ]);
    let a = app(&e);
    let mut seconde = vec![a.paires[1].clone()];
    grouper_paires(&e, &mut seconde).unwrap();
    assert_eq!(seconde[0].groupe, 1);
}

// --- juridiction (C-82-4a-15 ; revue de code P1, M1) ---------------------------

#[test]
fn juridiction_etrangere_vente_sur_tva_etrangere_due() {
    let e = ecriture(vec![
        p(Compte::Produit, dec!(-100), VENTE_ETR),
        l(Compte::TvaDueEtr, dec!(-19.00)),
    ]);
    assert_eq!(
        app(&e).paires,
        vec![paire(101, VENTE_ETR, 1, &[100], &[100])]
    );
}

#[test]
fn juridiction_croisee_sans_base() {
    // Un code suisse sur un compte de TVA étrangère, et l'inverse : aucun
    // ensemble compatible, même quand le montant concorde au taux du code.
    for lignes in [
        vec![
            p(Compte::Produit, dec!(-100), VENTE),
            l(Compte::TvaDueEtr, dec!(-8.10)),
        ],
        vec![
            p(Compte::Produit, dec!(-100), VENTE_ETR),
            l(Compte::TvaDue, dec!(-19.00)),
        ],
        vec![
            p(Compte::Charge, dec!(100), ACHAT),
            l(Compte::PrealableEtr, dec!(8.10)),
        ],
        vec![
            p(Compte::Charge, dec!(100), ACHAT_ETR_50),
            l(Compte::Prealable, dec!(9.50)),
        ],
    ] {
        assert_eq!(
            seule_raison(&app(&ecriture(lignes))),
            RaisonARattacher::NoBase
        );
    }
}

#[test]
fn juridiction_etrangere_part_deductible_sur_impot_prealable_etranger() {
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT_ETR_50),
        l(Compte::PrealableEtr, dec!(9.50)),
    ]);
    assert_eq!(
        app(&e).paires,
        vec![paire(101, ACHAT_ETR_50, 1, &[100], &[100])]
    );
    let e = ecriture(vec![
        p(Compte::Charge, dec!(100), ACHAT_ETR_50),
        l(Compte::PrealableEtr, dec!(19.00)),
    ]);
    assert_eq!(seule_raison(&app(&e)), RaisonARattacher::NoMatch);
}

#[test]
fn raisons_json() {
    let attendu = [
        "RECEIVED_MODE",
        "NET_RATE_VAT_LINE",
        "NOT_ASSESSED",
        "DEFERRED_VAT_ACCOUNT",
        "AMBIGUOUS",
        "RATE_MISSING",
        "SEVERAL_CODES",
        "NO_BASE",
        "NO_MATCH",
    ];
    let lu: Vec<&str> = RaisonARattacher::ALL.iter().map(|r| r.as_str()).collect();
    assert_eq!(lu, attendu);
}

// --- parité avec l'avertissement de 81-4b -------------------------------------

/// Les lignes après pose des paires (bases à coder en `base`, TVA en `tax`).
fn apres_pose(lignes: &[LigneEcriture], comptes: &[Compte], a: &Appariement) -> Vec<LigneACoder> {
    lignes
        .iter()
        .zip(comptes)
        .map(|(x, compte)| {
            let mut vat = x.vat.clone();
            for p in &a.paires {
                let role = if p.tax_line_id == x.line_id {
                    Some(VatLineRole::Tax)
                } else if p.bases_a_coder.contains(&x.line_id) {
                    Some(VatLineRole::Base)
                } else {
                    None
                };
                if let Some(role) = role {
                    vat = Some(LineVat {
                        code_id: p.code_id,
                        role,
                        group: p.groupe,
                        base_amount: None,
                        activity_id: None,
                    });
                }
            }
            LigneACoder {
                rang: x.rang,
                debit: x.debit,
                credit: x.credit,
                vat,
                role: x.role_compte,
                account_type: compte.account_type(),
            }
        })
        .collect()
}

#[test]
fn parite_aucune_paire_ne_fait_naitre_d_ecart() {
    let cas: Vec<Vec<L>> = vec![
        vec![
            p(Compte::Charge, dec!(100), ACHAT),
            l(Compte::Prealable, dec!(8.10)),
        ],
        vec![
            p(Compte::Produit, dec!(-100), VENTE),
            l(Compte::TvaDue, dec!(-8.11)),
        ],
        vec![
            p(Compte::Charge, dec!(33.33), ACHAT),
            p(Compte::Charge, dec!(66.67), ACHAT),
            l(Compte::Prealable, dec!(8.12)),
        ],
        vec![
            p(Compte::Produit, dec!(-100), VENTE),
            p(Compte::Produit, dec!(-100), VENTE_RED),
            l(Compte::TvaDue, dec!(-8.10)),
            l(Compte::TvaDue, dec!(-2.60)),
        ],
        vec![
            p(Compte::Charge, dec!(100), ACHAT_50),
            l(Compte::Prealable, dec!(4.05)),
        ],
        vec![
            p(Compte::Produit, dec!(100), VENTE),
            l(Compte::TvaDue, dec!(8.10)),
        ],
        vec![
            p(Compte::Charge, dec!(10.05), ACHAT),
            p(Compte::Charge, dec!(10.05), ACHAT),
            p(Compte::Charge, dec!(10.05), ACHAT),
            l(Compte::Prealable, dec!(2.43)),
        ],
        vec![
            c(Compte::Charge, dec!(100), ACHAT, VatLineRole::Base, 3),
            l(Compte::Prealable, dec!(8.10)),
        ],
        // Juridiction étrangère (revue de code P1, M1) : vente, et achat à la
        // part déductible.
        vec![
            p(Compte::Produit, dec!(-100), VENTE_ETR),
            l(Compte::TvaDueEtr, dec!(-19.00)),
        ],
        vec![
            p(Compte::Charge, dec!(100), ACHAT_ETR_50),
            l(Compte::PrealableEtr, dec!(9.50)),
        ],
    ];
    for lignes in cas {
        let mut comptes: Vec<Compte> = lignes.iter().map(|x| x.compte).collect();
        let e = ecriture(lignes);
        if comptes.len() < e.len() {
            comptes.push(Compte::Banque);
        }
        let a = app(&e);
        assert!(!a.paires.is_empty(), "le cas porte une paire : {a:?}");
        let posees = apres_pose(&e, &comptes, &a);
        let avertissements =
            controler_lignes(&posees, &effective(), &codes(), &HashSet::new(), &taux())
                .expect("aucun refus après pose");
        let rangs_tva: Vec<usize> = a
            .paires
            .iter()
            .filter_map(|p| e.iter().find(|x| x.line_id == p.tax_line_id))
            .map(|x| x.rang)
            .collect();
        assert!(
            !avertissements
                .iter()
                .any(|w| w.code == CodeAvertissementTva::AmountDeviation
                    && rangs_tva.contains(&w.ligne)),
            "{avertissements:?}"
        );
    }
}
