//! Tests de la concordance de la TVA (Story 83-3a) : tests purs par critère
//! (genres, motifs, base × taux, statut, comptes lus, comptes désignés,
//! invariants rompus), listes fermées, garde des numéros, et propriétés sur le
//! générateur de la Story 83-1a (`vat_form_generateur`, sa seule définition),
//! étendu ici de lignes du grand livre. Fixtures fictives ; codes construits par
//! genre, chiffre, catégorie et juridiction, jamais par nom.

use std::collections::{BTreeSet, HashMap};

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_codes::VatCodeKind;
use crate::accounting::vat_form::tests::litteraux_ecrits;
use crate::accounting::vat_form::{
    AvertissementFormulaire, CHIFFRE_DIVERS, CHIFFRE_EXONEREES, CHIFFRE_PREALABLE_CHARGES,
    CodeDuFormulaire, LigneCodeeLue, PeriodeCalendaire, calculer_formulaire, effet_sur_les_totaux,
};
use crate::accounting::vat_form_generateur::{
    JEUX_DES_PROPRIETES, Lcg, catalogue_de_codes, code_de_fixture, juridiction_etrangere,
    ligne_de_fixture, reglage_effectif, taux_des_lignes, tirer_entree, tirer_montant,
};
use crate::accounting::vat_settings::Inscription;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

const VENTE: i64 = 1;
const ACHAT: i64 = 2;
const ACQUISITION: i64 = 3;
const VENTE_EXONEREE: i64 = 4;
const VENTE_ETRANGERE: i64 = 5;

/// Les codes des tests purs : vente au taux normal, achat (400) au taux normal,
/// acquisition au taux normal, vente exonérée (220, sans catégorie), vente
/// d'une autre juridiction.
fn codes() -> HashMap<i64, CodeDuFormulaire> {
    let ch = Juridiction::CH;
    [
        code_de_fixture(VENTE, VatCodeKind::Sale, None, Some("normal"), ch),
        code_de_fixture(
            ACHAT,
            VatCodeKind::Purchase,
            Some(CHIFFRE_PREALABLE_CHARGES),
            Some("normal"),
            ch,
        ),
        code_de_fixture(
            ACQUISITION,
            VatCodeKind::Acquisition,
            Some(CHIFFRE_PREALABLE_CHARGES),
            Some("normal"),
            ch,
        ),
        code_de_fixture(
            VENTE_EXONEREE,
            VatCodeKind::Sale,
            Some(CHIFFRE_EXONEREES),
            None,
            ch,
        ),
        code_de_fixture(
            VENTE_ETRANGERE,
            VatCodeKind::Sale,
            None,
            Some("normal"),
            juridiction_etrangere(),
        ),
    ]
    .into_iter()
    .map(|c| (c.id, c))
    .collect()
}

/// Une ligne d'un jeu : compte (rôle), TVA facultative (code, rôle, groupe),
/// débit, crédit.
#[derive(Clone)]
struct L {
    id: i64,
    entry: i64,
    date: NaiveDate,
    role: Option<AccountRole>,
    account_id: i64,
    vat: Option<(i64, VatLineRole, i16)>,
    debit: Decimal,
    credit: Decimal,
    base_declaree: Option<Decimal>,
    contre_passation: bool,
}

fn l(
    id: i64,
    entry: i64,
    role: Option<AccountRole>,
    vat: Option<(i64, VatLineRole, i16)>,
    debit: Decimal,
    credit: Decimal,
) -> L {
    L {
        id,
        entry,
        date: d(2024, 2, 10),
        role,
        account_id: compte_du_role(role),
        vat,
        debit,
        credit,
        base_declaree: None,
        contre_passation: false,
    }
}

/// Un identifiant de compte par rôle (un compte par rôle dans les tests purs).
fn compte_du_role(role: Option<AccountRole>) -> i64 {
    match role {
        Some(AccountRole::VatPayable) => 2200,
        Some(AccountRole::VatRecoverable) => 1170,
        Some(AccountRole::VatPayableDeferred) => 2201,
        Some(AccountRole::ForeignVatPayable) => 2210,
        Some(AccountRole::VatSettlement) => 2209,
        Some(_) => 9000,
        None => 3000,
    }
}

const PAYABLE: Option<AccountRole> = Some(AccountRole::VatPayable);
const RECOVERABLE: Option<AccountRole> = Some(AccountRole::VatRecoverable);

fn base(code: i64) -> Option<(i64, VatLineRole, i16)> {
    Some((code, VatLineRole::Base, 1))
}

fn tax(code: i64) -> Option<(i64, VatLineRole, i16)> {
    Some((code, VatLineRole::Tax, 1))
}

/// La ligne codée vue par le formulaire.
fn codee(x: &L) -> Option<LigneCodeeLue> {
    let (code, role, groupe) = x.vat?;
    let mut c = ligne_de_fixture(x.id, x.entry, x.date, code, role, groupe, x.debit, x.credit);
    c.account_role = x.role;
    c.account_id = x.account_id;
    c.account_number = x.account_id.to_string();
    c.vat_base_amount = x.base_declaree;
    c.est_contre_passation = x.contre_passation;
    Some(c)
}

/// Une ligne du grand livre, depuis ses champs.
fn du_grand_livre(x: &L, codes: &HashMap<i64, CodeDuFormulaire>) -> LigneDeConcordance {
    LigneDeConcordance {
        line_id: x.id,
        entry_id: x.entry,
        entry_number: x.entry,
        entry_date: x.date,
        journal: Journal::OD,
        description: format!("Écriture de fixture {}", x.entry),
        line_order: x.id as i32,
        account_id: x.account_id,
        account_number: x.account_id.to_string(),
        account_name: "Compte de fixture".into(),
        account_type: AccountType::Liability,
        account_role: x.role,
        debit: x.debit,
        credit: x.credit,
        vat: x.vat.map(|(code, role, group)| TvaDeLaLigne {
            code_id: code,
            code: codes.get(&code).map(|c| c.code.clone()),
            jurisdiction: codes.get(&code).map(|c| c.lu.jurisdiction),
            role,
            group,
            base_amount: x.base_declaree,
            groupe_de_transfert: false,
        }),
        decompte: None,
    }
}

/// **La règle de reprise au grand livre** (AC-13) : une ligne y figure si et
/// seulement si la lecture de l'AC-1 la lirait — compte de rôle `VatPayable` ou
/// `VatRecoverable` (clause (i)), ou code suisse de rôle `base` ou `tax`
/// (clause (ii)). Une seule fonction, le prédicat de l'AC-1.
fn lue_par_le_grand_livre(l: &LigneDeConcordance) -> bool {
    matches!(
        l.account_role,
        Some(AccountRole::VatPayable | AccountRole::VatRecoverable)
    ) || l.vat.as_ref().is_some_and(|v| {
        v.jurisdiction == Some(Juridiction::CH)
            && matches!(v.role, VatLineRole::Base | VatLineRole::Tax)
    })
}

fn periode() -> PeriodeCalendaire {
    PeriodeCalendaire {
        numero: 1,
        du: d(2024, 1, 1),
        au: d(2024, 3, 31),
    }
}

fn toujours() -> Vec<Inscription> {
    vec![Inscription {
        id: None,
        du: d(2010, 1, 1),
        au: None,
    }]
}

/// L'entrée du formulaire d'un jeu : les lignes codées (la lecture de 83-1b
/// n'en garde que les suisses de base ou d'impôt, le calcul tolère les autres).
fn entree_formulaire(
    jeu: &[L],
    codes: HashMap<i64, CodeDuFormulaire>,
    inscriptions: Vec<Inscription>,
) -> EntreeFormulaire {
    let lignes: Vec<LigneCodeeLue> = jeu.iter().filter_map(codee).collect();
    let taux = taux_des_lignes(&lignes, &codes);
    EntreeFormulaire {
        reglage: reglage_effectif(2024),
        periode: periode(),
        inscriptions,
        lignes,
        codes,
        taux,
        historique_des_taux: crate::accounting::vat_form_generateur::historique_suisse(),
        aujourd_hui: d(2024, 6, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    }
}

/// L'entrée de la concordance d'un jeu.
fn entree_de(jeu: &[L], inscriptions: Vec<Inscription>) -> EntreeConcordance {
    let codes = codes();
    let grand_livre: Vec<LigneDeConcordance> = jeu
        .iter()
        .map(|x| du_grand_livre(x, &codes))
        .filter(lue_par_le_grand_livre)
        .collect();
    let entree = entree_formulaire(jeu, codes, inscriptions);
    EntreeConcordance {
        formulaire: calculer_formulaire(&entree),
        entree,
        grand_livre,
        comptes_designes: ComptesDesignes::default(),
    }
}

fn concorde(jeu: &[L]) -> ConcordanceTva {
    let c = concorder(&entree_de(jeu, toujours())).expect("concordance");
    invariant(&c);
    c
}

/// La concordance d'un jeu dont le grand livre n'est **pas** filtré par
/// [`lue_par_le_grand_livre`] : toutes les lignes atteignent `concorder`, qui
/// doit elle-même écarter celles que le rôle ne fait pas lire (Story 83-6, revue
/// P1 de la 83-3a, LOW-3 : le montage filtré rendait ces assertions vraies d'avance).
fn concorde_grand_livre_entier(jeu: &[L]) -> ConcordanceTva {
    let mut entree = entree_de(jeu, toujours());
    let codes = codes();
    entree.grand_livre = jeu.iter().map(|x| du_grand_livre(x, &codes)).collect();
    let c = concorder(&entree).expect("concordance");
    invariant(&c);
    c
}

/// `difference = Σ effets` et `ledger.accounts` somme aux totaux, côté par côté.
fn invariant(c: &ConcordanceTva) {
    let (mut du, mut prealable) = (Decimal::ZERO, Decimal::ZERO);
    for e in &c.discrepancies {
        du += e.effect_tax_due;
        prealable += e.effect_input_tax;
    }
    assert_eq!(c.difference.tax_due, du, "{c:#?}");
    assert_eq!(c.difference.input_tax, prealable, "{c:#?}");
    assert_eq!(c.difference.tax_due, c.ledger.tax_due - c.form.tax_due);
    assert_eq!(
        c.difference.input_tax,
        c.ledger.input_tax - c.form.input_tax
    );
    let somme = |cote: CoteTva, f: fn(&CompteLu) -> Decimal| -> Decimal {
        c.ledger
            .accounts
            .iter()
            .filter(|a| a.side == cote)
            .map(f)
            .sum()
    };
    assert_eq!(
        somme(CoteTva::TvaDue, |a| a.credit - a.debit),
        c.ledger.tax_due,
        "{c:#?}"
    );
    assert_eq!(
        somme(CoteTva::ImpotPrealable, |a| a.debit - a.credit),
        c.ledger.input_tax,
        "{c:#?}"
    );
}

fn genres(c: &ConcordanceTva) -> Vec<(i64, GenreEcartConcordance)> {
    c.discrepancies
        .iter()
        .map(|e| (e.line_id, e.kind))
        .collect()
}

/// Les écarts de mouvement seuls (sans les écarts base × taux).
fn mouvements(c: &ConcordanceTva) -> Vec<(i64, GenreEcartConcordance)> {
    genres(c)
        .into_iter()
        .filter(|(_, g)| *g != GenreEcartConcordance::EcartBaseFoisTaux)
        .collect()
}

/// Une vente : débiteur, produit (base), TVA due (impôt).
fn vente(entry: i64, premiere: i64, montant: Decimal, impot: Decimal) -> Vec<L> {
    vec![
        l(
            premiere,
            entry,
            Some(AccountRole::Receivable),
            None,
            montant + impot,
            dec!(0),
        ),
        l(premiere + 1, entry, None, base(VENTE), dec!(0), montant),
        l(premiere + 2, entry, PAYABLE, tax(VENTE), dec!(0), impot),
    ]
}

// ---------------------------------------------------------------------------
// AC-2, AC-3 — l'explication ligne par ligne, par `effet_sur_les_totaux`
// ---------------------------------------------------------------------------

#[test]
fn une_vente_codee_est_equilibree() {
    let c = concorde(&vente(1, 1, dec!(1000), dec!(81.00)));
    assert_eq!(c.status, StatutConcordance::Equilibree);
    assert!(c.discrepancies.is_empty());
    assert_eq!(c.ledger.tax_due, dec!(81.00));
    assert_eq!(c.form.tax_due, dec!(81.00));
    assert_eq!(c.difference, Totaux::default());
    assert_eq!(c.ledger.accounts.len(), 1);
    assert_eq!(c.ledger.accounts[0].side, CoteTva::TvaDue);
    assert_eq!(c.ledger.accounts[0].credit, dec!(81.00));
}

#[test]
fn un_achat_code_est_equilibre_du_cote_de_l_impot_prealable() {
    let jeu = vec![
        l(1, 1, Some(AccountRole::Payable), None, dec!(0), dec!(1081)),
        l(2, 1, None, base(ACHAT), dec!(1000), dec!(0)),
        l(3, 1, RECOVERABLE, tax(ACHAT), dec!(81.00), dec!(0)),
    ];
    let c = concorde(&jeu);
    assert_eq!(c.status, StatutConcordance::Equilibree);
    assert_eq!(c.ledger.input_tax, dec!(81.00));
    assert_eq!(c.form.input_tax, dec!(81.00));
}

// ---------------------------------------------------------------------------
// AC-4, AC-5 — les genres et les motifs
// ---------------------------------------------------------------------------

#[test]
fn une_ligne_sans_code_sur_un_compte_de_tva() {
    for (role, effet) in [
        (PAYABLE, (dec!(-81.00), dec!(0))),
        (RECOVERABLE, (dec!(0), dec!(81.00))),
    ] {
        let jeu = vec![l(1, 1, role, None, dec!(81.00), dec!(0))];
        let c = concorde(&jeu);
        assert_eq!(genres(&c), [(1, GenreEcartConcordance::LigneSansCode)]);
        let e = &c.discrepancies[0];
        assert_eq!((e.effect_tax_due, e.effect_input_tax), effet);
        assert_eq!(e.reason, None);
        assert_eq!(c.status, StatutConcordance::Ecarts);
    }
}

#[test]
fn une_ligne_codee_non_comptee_et_ses_motifs() {
    let deferred = Some((VENTE, VatLineRole::TaxDeferred, 1));
    let cas: [(L, MotifNonCompte, Option<CodeAvertissementFormulaire>); 4] = [
        (
            l(1, 1, PAYABLE, tax(VENTE_ETRANGERE), dec!(0), dec!(19)),
            MotifNonCompte::CodeEtranger,
            None,
        ),
        (
            l(1, 1, PAYABLE, deferred, dec!(0), dec!(19)),
            MotifNonCompte::RoleDiffere,
            None,
        ),
        (
            l(1, 1, PAYABLE, base(VENTE), dec!(0), dec!(19)),
            MotifNonCompte::RoleDeBase,
            None,
        ),
        (
            l(1, 1, PAYABLE, tax(VENTE_EXONEREE), dec!(0), dec!(19)),
            MotifNonCompte::AvertissementDuFormulaire,
            Some(CodeAvertissementFormulaire::TaxOnUntaxedCode),
        ),
    ];
    for (ligne, motif, avertissement) in cas {
        let c = concorde(&[ligne]);
        // Une ligne seule de son groupe s'écarte aussi de base × taux (base nulle,
        // ou TVA oubliée d'une base seule) : seul l'écart de mouvement est lu ici.
        assert_eq!(
            mouvements(&c),
            [(1, GenreEcartConcordance::LigneCodeeNonComptee)]
        );
        let e = &c.discrepancies[0];
        assert_eq!(e.reason, Some(motif));
        assert_eq!(e.form_warning, avertissement);
        assert_eq!((e.effect_tax_due, e.effect_input_tax), (dec!(19), dec!(0)));
    }
}

#[test]
fn une_ligne_d_impot_d_un_jour_non_inscrit_a_le_motif_de_l_avertissement() {
    let mut x = l(1, 1, PAYABLE, tax(VENTE), dec!(0), dec!(8.10));
    x.date = d(2024, 1, 5);
    let inscriptions = vec![Inscription {
        id: None,
        du: d(2024, 1, 15),
        au: None,
    }];
    let c = concorder(&entree_de(&[x], inscriptions)).unwrap();
    invariant(&c);
    let e = &c.discrepancies[0];
    assert_eq!(e.kind, GenreEcartConcordance::LigneCodeeNonComptee);
    assert_eq!(e.reason, Some(MotifNonCompte::AvertissementDuFormulaire));
    assert_eq!(
        e.form_warning,
        Some(CodeAvertissementFormulaire::LineOutsideRegistration)
    );
}

#[test]
fn une_ligne_comptee_hors_d_un_compte_de_tva() {
    // La TVA d'une vente posée sur un compte sans rôle (rôle retiré après coup).
    let mut jeu = vente(1, 1, dec!(1000), dec!(81.00));
    jeu[2].role = None;
    jeu[2].account_id = 2299;
    let c = concorde(&jeu);
    assert_eq!(
        genres(&c),
        [(3, GenreEcartConcordance::ImpotHorsCompteDeTva)]
    );
    let e = &c.discrepancies[0];
    assert_eq!(
        (e.effect_tax_due, e.effect_input_tax),
        (dec!(-81.00), dec!(0))
    );
    assert_eq!(c.ledger.tax_due, dec!(0));
}

#[test]
fn une_ligne_comptee_sur_le_compte_de_l_autre_cote() {
    // TVA d'achat au crédit de la TVA due (admis par le rang 6).
    let jeu = vec![l(1, 1, PAYABLE, tax(ACHAT), dec!(0), dec!(81.00))];
    let c = concorde(&jeu);
    // La ligne d'impôt sans base s'écarte aussi de base × taux : écart à part.
    assert_eq!(
        genres(&c),
        [
            (1, GenreEcartConcordance::ImpotDeLAutreCote),
            (1, GenreEcartConcordance::EcartBaseFoisTaux),
        ]
    );
    let e = &c.discrepancies[0];
    assert_eq!(
        (e.effect_tax_due, e.effect_input_tax),
        (dec!(81.00), dec!(81.00))
    );
    assert_eq!(c.difference.tax_due, dec!(81.00));
    assert_eq!(c.difference.input_tax, dec!(81.00));
}

// ---------------------------------------------------------------------------
// AC-6 — base × taux
// ---------------------------------------------------------------------------

#[test]
fn une_tva_qui_s_ecarte_de_base_fois_taux() {
    let c = concorde(&vente(1, 1, dec!(1000), dec!(80.00)));
    assert_eq!(genres(&c), [(3, GenreEcartConcordance::EcartBaseFoisTaux)]);
    let e = &c.discrepancies[0];
    assert_eq!(
        (e.expected, e.found),
        (Some(dec!(81.00)), Some(dec!(80.00)))
    );
    assert_eq!((e.effect_tax_due, e.effect_input_tax), (dec!(0), dec!(0)));
    assert_eq!(c.status, StatutConcordance::EcartsBaseFoisTauxSeulement);
}

#[test]
fn une_base_et_deux_lignes_d_impot_du_meme_cote() {
    let mut jeu = vente(1, 1, dec!(1000), dec!(40.00));
    jeu.push(l(4, 1, PAYABLE, tax(VENTE), dec!(0), dec!(41.00)));
    jeu[0].debit = dec!(1081);
    assert_eq!(concorde(&jeu).status, StatutConcordance::Equilibree);
}

#[test]
fn deux_bases_une_tva_tolerance_de_deux_centimes() {
    for (impot, ecarts) in [(dec!(81.02), 0), (dec!(81.03), 1)] {
        let jeu = vec![
            l(1, 1, None, base(VENTE), dec!(0), dec!(500)),
            l(2, 1, None, base(VENTE), dec!(0), dec!(500)),
            l(3, 1, PAYABLE, tax(VENTE), dec!(0), impot),
        ];
        assert_eq!(concorde(&jeu).discrepancies.len(), ecarts, "{impot}");
    }
}

/// Un achat à part déductible `pct`, scindé : part déductible codée sur
/// l'impôt préalable, part non déductible sans code sur la charge.
fn achat_scinde(pct: Decimal, deductible: Decimal, non_deductible: Decimal) -> EntreeConcordance {
    let jeu = vec![
        l(1, 1, Some(AccountRole::Payable), None, dec!(0), dec!(1081)),
        l(2, 1, None, base(ACHAT), dec!(1000), dec!(0)),
        l(3, 1, RECOVERABLE, tax(ACHAT), deductible, dec!(0)),
        l(4, 1, None, None, non_deductible, dec!(0)),
    ];
    let mut codes = codes();
    codes.get_mut(&ACHAT).unwrap().lu.deductible_pct = pct;
    let grand_livre = jeu
        .iter()
        .map(|x| du_grand_livre(x, &codes))
        .filter(lue_par_le_grand_livre)
        .collect();
    let entree = entree_formulaire(&jeu, codes, toujours());
    EntreeConcordance {
        formulaire: calculer_formulaire(&entree),
        entree,
        grand_livre,
        comptes_designes: ComptesDesignes::default(),
    }
}

#[test]
fn un_achat_a_part_deductible_scinde() {
    let c = concorder(&achat_scinde(dec!(60), dec!(48.60), dec!(32.40))).unwrap();
    invariant(&c);
    assert_eq!(c.status, StatutConcordance::Equilibree, "{c:#?}");
    let c = concorder(&achat_scinde(dec!(60), dec!(48.65), dec!(32.35))).unwrap();
    invariant(&c);
    assert_eq!(genres(&c), [(3, GenreEcartConcordance::EcartBaseFoisTaux)]);
    assert_eq!(c.discrepancies[0].expected, Some(dec!(48.60)));
}

#[test]
fn une_acquisition_aux_deux_cotes() {
    let jeu = vec![
        l(1, 1, None, base(ACQUISITION), dec!(100), dec!(0)),
        l(2, 1, RECOVERABLE, tax(ACQUISITION), dec!(8.10), dec!(0)),
        l(3, 1, PAYABLE, tax(ACQUISITION), dec!(0), dec!(8.10)),
        l(4, 1, Some(AccountRole::Payable), None, dec!(0), dec!(100)),
    ];
    let c = concorde(&jeu);
    assert_eq!(c.status, StatutConcordance::Equilibree, "{c:#?}");
    assert_eq!(c.ledger.accounts.len(), 2);
}

#[test]
fn une_contre_passation_d_une_vente_codee() {
    let mut jeu = vente(1, 1, dec!(1000), dec!(81.00));
    for x in jeu.iter_mut() {
        std::mem::swap(&mut x.debit, &mut x.credit);
        x.contre_passation = true;
    }
    let c = concorde(&jeu);
    assert_eq!(c.status, StatutConcordance::Equilibree, "{c:#?}");
    assert_eq!(c.ledger.tax_due, dec!(-81.00));
}

#[test]
fn la_tva_oubliee_d_une_vente_et_le_jour_non_inscrit() {
    let jeu = vec![l(1, 1, None, base(VENTE), dec!(0), dec!(1000))];
    let c = concorde(&jeu);
    assert_eq!(genres(&c), [(1, GenreEcartConcordance::EcartBaseFoisTaux)]);
    assert_eq!(c.discrepancies[0].expected, Some(dec!(81.00)));
    assert_eq!(c.discrepancies[0].found, Some(dec!(0)));
    assert_eq!(c.status, StatutConcordance::EcartsBaseFoisTauxSeulement);

    let inscriptions = vec![Inscription {
        id: None,
        du: d(2024, 3, 1),
        au: None,
    }];
    let c = concorder(&entree_de(&jeu, inscriptions)).unwrap();
    assert!(c.discrepancies.is_empty(), "{c:#?}");
}

#[test]
fn une_ligne_porte_deux_ecarts_le_mouvement_d_abord() {
    let mut jeu = vente(1, 1, dec!(1000), dec!(80.00));
    jeu[2].role = None;
    jeu[2].account_id = 2299;
    let c = concorde(&jeu);
    assert_eq!(
        genres(&c),
        [
            (3, GenreEcartConcordance::ImpotHorsCompteDeTva),
            (3, GenreEcartConcordance::EcartBaseFoisTaux),
        ]
    );
    assert_eq!(c.status, StatutConcordance::Ecarts);
}

#[test]
fn les_comptes_differes_etrangers_et_de_decompte_ne_sont_pas_lus_par_leur_role() {
    for role in [
        AccountRole::VatPayableDeferred,
        AccountRole::VatRecoverableDeferred,
        AccountRole::ForeignVatPayable,
        AccountRole::ForeignVatRecoverable,
        AccountRole::VatSettlement,
    ] {
        // Grand livre non filtré : c'est `concorder` qui écarte la ligne par son rôle.
        let c = concorde_grand_livre_entier(&[l(1, 1, Some(role), None, dec!(0), dec!(50))]);
        assert_eq!(c.status, StatutConcordance::Equilibree);
        assert!(c.ledger.accounts.is_empty());
    }
    // Une ligne d'impôt suisse sur un compte différé est lue (clause (ii)).
    let mut jeu = vente(1, 1, dec!(1000), dec!(81.00));
    jeu[2].role = Some(AccountRole::VatPayableDeferred);
    jeu[2].account_id = compte_du_role(jeu[2].role);
    let c = concorde(&jeu);
    assert_eq!(
        genres(&c),
        [(3, GenreEcartConcordance::ImpotHorsCompteDeTva)]
    );
}

// ---------------------------------------------------------------------------
// AC-7, AC-9 — statut, comptes lus, comptes désignés
// ---------------------------------------------------------------------------

#[test]
fn les_comptes_lus_une_entree_par_compte_et_cote() {
    let mut jeu = vente(1, 1, dec!(1000), dec!(81.00));
    jeu.extend(vente(2, 10, dec!(100), dec!(8.10)));
    let mut autre = l(20, 3, PAYABLE, None, dec!(5), dec!(0));
    autre.account_id = 2100;
    jeu.push(autre);
    jeu.push(l(21, 4, RECOVERABLE, None, dec!(3), dec!(0)));
    let c = concorde(&jeu);
    let lus: Vec<(CoteTva, i64, Decimal, Decimal)> = c
        .ledger
        .accounts
        .iter()
        .map(|a| (a.side, a.account_id, a.debit, a.credit))
        .collect();
    assert_eq!(
        lus,
        [
            (CoteTva::TvaDue, 2100, dec!(5), dec!(0)),
            (CoteTva::TvaDue, 2200, dec!(0), dec!(89.10)),
            (CoteTva::ImpotPrealable, 1170, dec!(3), dec!(0)),
        ]
    );
}

#[test]
fn les_comptes_designes_divergents() {
    let c = ComptesDesignes {
        designe_tva_due: Some(10),
        designe_impot_prealable: Some(20),
        role_tva_due: Some(11),
        role_impot_prealable: Some(20),
    };
    assert_eq!(
        comptes_designes_divergents(&c),
        [CompteDesigneDivergent {
            side: CoteTva::TvaDue,
            designated_account_id: 10,
            role_account_id: Some(11),
        }]
    );
    let sans_role = ComptesDesignes {
        designe_impot_prealable: Some(20),
        ..ComptesDesignes::default()
    };
    assert_eq!(
        comptes_designes_divergents(&sans_role)[0].role_account_id,
        None
    );
    assert!(comptes_designes_divergents(&ComptesDesignes::default()).is_empty());
}

#[test]
fn la_forme_json() {
    let mut jeu = vente(1, 1, dec!(1000), dec!(80.00));
    jeu.push(l(9, 2, PAYABLE, None, dec!(0), dec!(1)));
    let mut e = entree_de(&jeu, toujours());
    e.comptes_designes.designe_tva_due = Some(7);
    let c = concorder(&e).unwrap();
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["status"], "discrepancies");
    assert_eq!(v["form"]["taxDue"], "80.00");
    assert_eq!(v["ledger"]["accounts"][0]["side"], "taxDue");
    assert_eq!(v["difference"]["taxDue"], "1.00");
    let d0 = &v["discrepancies"][0];
    assert_eq!(d0["kind"], "TAX_AMOUNT_DEVIATION");
    assert_eq!(
        d0["expected"].as_str().unwrap().parse::<Decimal>().unwrap(),
        dec!(81),
        "montant en chaîne"
    );
    assert_eq!(d0["accountRole"], "VatPayable");
    assert_eq!(d0["vatRole"], "tax");
    assert_eq!(d0["vatJurisdiction"], "CH");
    let d1 = &v["discrepancies"][1];
    assert_eq!(d1["kind"], "UNCODED_LINE_ON_VAT_ACCOUNT");
    assert!(d1.get("vatCodeId").is_none() && d1.get("reason").is_none());
    assert_eq!(d1["effectTaxDue"], "1");
    assert_eq!(
        v["designatedAccountMismatches"][0],
        serde_json::json!({ "side": "taxDue", "designatedAccountId": 7, "roleAccountId": null })
    );
    assert_eq!(v["period"]["calendarFrom"], "2024-01-01");
}

#[test]
fn les_listes_fermees_dans_les_deux_sens() {
    fn aller_retour<T>(all: &[T])
    where
        T: Copy + PartialEq + std::fmt::Debug + Serialize + FromStr + fmt::Display,
        <T as FromStr>::Err: std::fmt::Debug,
    {
        let formes: BTreeSet<String> = all.iter().map(|v| v.to_string()).collect();
        assert_eq!(formes.len(), all.len(), "formes distinctes");
        for v in all {
            let json = serde_json::to_value(v).unwrap();
            assert_eq!(json, serde_json::json!(v.to_string()));
            assert_eq!(v.to_string().parse::<T>().unwrap(), *v);
        }
        assert!("INCONNU".parse::<T>().is_err());
    }
    aller_retour(&GenreEcartConcordance::ALL);
    aller_retour(&MotifNonCompte::ALL);
    aller_retour(&StatutConcordance::ALL);
    aller_retour(&CoteTva::ALL);
    aller_retour(&EtatDEcritureDeDecompte::ALL);
    assert_eq!(
        GenreEcartConcordance::ALL.map(|g| g.as_str()),
        [
            "UNCODED_LINE_ON_VAT_ACCOUNT",
            "CODED_LINE_NOT_COUNTED",
            "TAX_LINE_OFF_VAT_ACCOUNT",
            "TAX_LINE_ON_OTHER_SIDE",
            "TAX_AMOUNT_DEVIATION",
            "SETTLEMENT_ENTRY_OF_OTHER_PERIOD",
        ]
    );
    assert_eq!(
        EtatDEcritureDeDecompte::ALL.map(|g| g.as_str()),
        ["live", "cancelled", "reversal"]
    );
    assert_eq!(
        MotifNonCompte::ALL.map(|g| g.as_str()),
        ["foreign_code", "deferred_role", "base_role", "form_warning"]
    );
    assert_eq!(
        StatutConcordance::ALL.map(|g| g.as_str()),
        ["balanced", "amount_deviations_only", "discrepancies"]
    );
}

// ---------------------------------------------------------------------------
// AC-2, AC-4 — les invariants rompus, un par variante, et le cas (4)
// ---------------------------------------------------------------------------

#[test]
fn invariant_contribution_sans_ligne() {
    let mut e = entree_de(&vente(1, 1, dec!(1000), dec!(81.00)), toujours());
    e.grand_livre.retain(|l| l.line_id != 3);
    assert_eq!(
        concorder(&e),
        Err(InvariantConcordance::ContributionSansLigne { line_id: 3 })
    );
}

#[test]
fn invariant_ligne_codee_absente_du_formulaire() {
    let mut e = entree_de(&vente(1, 1, dec!(1000), dec!(81.00)), toujours());
    e.formulaire.lines.retain(|l| l.line_id != 2);
    assert_eq!(
        concorder(&e),
        Err(InvariantConcordance::LigneCodeeAbsenteDuFormulaire { line_id: 2 })
    );
}

#[test]
fn invariant_code_absent() {
    let mut e = entree_de(&vente(1, 1, dec!(1000), dec!(81.00)), toujours());
    e.entree.codes.remove(&VENTE);
    assert_eq!(
        concorder(&e),
        Err(InvariantConcordance::CodeAbsent {
            line_id: 2,
            vat_code_id: VENTE
        })
    );
}

#[test]
fn invariant_residu_non_nul() {
    let mut e = entree_de(&vente(1, 1, dec!(1000), dec!(81.00)), toujours());
    e.formulaire.totals.tax_due += dec!(1);
    assert_eq!(
        concorder(&e),
        Err(InvariantConcordance::ResiduNonNul {
            cote: CoteTva::TvaDue,
            residu: dec!(-1),
        })
    );
}

#[test]
fn invariant_cas_quatre_formulaire_construit_a_la_main() {
    // Une contribution d'impôt sans effet sur aucun total, posée sur une ligne
    // d'un compte de TVA : ni du bon côté, ni de l'autre.
    let mut e = entree_de(&vente(1, 1, dec!(1000), dec!(81.00)), toujours());
    let ligne = e
        .formulaire
        .lines
        .iter_mut()
        .find(|l| l.line_id == 3)
        .unwrap();
    ligne.contributions = vec![Contribution {
        chiffre: CHIFFRE_DIVERS,
        rate: None,
        part: PartContribution::Tax,
        amount: dec!(81.00),
        activity_id: None,
        hors_comptes_de_tva: false,
    }];
    e.formulaire.totals.tax_due = dec!(0);
    assert_eq!(
        concorder(&e),
        Err(InvariantConcordance::LigneInclassable { line_id: 3 })
    );
}

#[test]
fn invariant_ligne_d_impot_sans_contribution_ni_avertissement_bloquant() {
    let mut e = entree_de(
        &[l(1, 1, PAYABLE, tax(VENTE_EXONEREE), dec!(0), dec!(19))],
        toujours(),
    );
    e.formulaire.warnings.clear();
    assert_eq!(
        concorder(&e),
        Err(InvariantConcordance::LigneInclassable { line_id: 1 })
    );
    // Un avertissement non bloquant n'est jamais un motif.
    let mut e = entree_de(
        &[l(1, 1, PAYABLE, tax(VENTE_EXONEREE), dec!(0), dec!(19))],
        toujours(),
    );
    e.formulaire.warnings = vec![AvertissementFormulaire::de_ligne(
        CodeAvertissementFormulaire::DeclaredBaseIgnored,
        1,
    )];
    assert!(concorder(&e).is_err());
}

// ---------------------------------------------------------------------------
// AC-3 — garde mécanique des numéros
// ---------------------------------------------------------------------------

#[test]
fn aucun_numero_de_cent_a_neuf_cent_nonante_neuf_dans_la_concordance() {
    let fautes = litteraux_ecrits(
        &[("vat_concordance.rs", include_str!("vat_concordance.rs"))],
        100..=999,
    );
    assert!(fautes.is_empty(), "numéros écrits en dur : {fautes:?}");
}

#[test]
fn la_garde_des_numeros_rougit_sur_un_texte_fautif() {
    let fautif = "let x = 405; // 300 en commentaire\nlet y = 3_83u16;";
    assert_eq!(
        litteraux_ecrits(&[("témoin", fautif)], 100..=999),
        ["témoin:1 : 405", "témoin:2 : 3_83u16"]
    );
}

// ---------------------------------------------------------------------------
// AC-13 — propriétés sur le générateur de 83-1a, étendu de lignes du grand livre
// ---------------------------------------------------------------------------

/// Une ligne du grand livre depuis une ligne codée du générateur.
fn depuis_le_tirage(
    x: &LigneCodeeLue,
    codes: &HashMap<i64, CodeDuFormulaire>,
) -> LigneDeConcordance {
    let code = codes.get(&x.vat_code_id);
    LigneDeConcordance {
        line_id: x.line_id,
        entry_id: x.entry_id,
        entry_number: x.entry_number,
        entry_date: x.entry_date,
        journal: x.journal,
        description: x.description.clone(),
        line_order: x.line_order,
        account_id: compte_du_role(x.account_role),
        account_number: compte_du_role(x.account_role).to_string(),
        account_name: x.account_name.clone(),
        account_type: AccountType::Liability,
        account_role: x.account_role,
        debit: x.debit,
        credit: x.credit,
        vat: Some(TvaDeLaLigne {
            code_id: x.vat_code_id,
            code: code.map(|c| c.code.clone()),
            jurisdiction: code.map(|c| c.lu.jurisdiction),
            role: x.vat_role,
            group: x.vat_group,
            base_amount: x.vat_base_amount,
            groupe_de_transfert: false,
        }),
        decompte: None,
    }
}

/// Les rôles de compte des lignes ajoutées au tirage.
const ROLES_AJOUTES: [Option<AccountRole>; 8] = [
    Some(AccountRole::VatPayable),
    Some(AccountRole::VatRecoverable),
    Some(AccountRole::VatPayableDeferred),
    Some(AccountRole::VatRecoverableDeferred),
    Some(AccountRole::ForeignVatPayable),
    Some(AccountRole::ForeignVatRecoverable),
    Some(AccountRole::VatSettlement),
    None,
];

/// Un tirage étendu : l'entrée du générateur, plus des lignes codées (impôt sur
/// le compte de l'autre côté ou hors compte de TVA, rôle différé, code étranger
/// sur un compte suisse) et des lignes sans code sur les comptes de TVA.
fn tirage_etendu(graine: u64) -> EntreeConcordance {
    let mut entree = tirer_entree(graine);
    let mut rng = Lcg::new(graine.wrapping_mul(31).wrapping_add(7));
    let catalogue = catalogue_de_codes();
    let mut prochain = entree.lignes.iter().map(|l| l.line_id).max().unwrap_or(0) + 1000;
    let mut sans_code: Vec<LigneDeConcordance> = Vec::new();
    let periode = entree.periode;
    let jours = (periode.au - periode.du).num_days() as u64 + 1;
    for _ in 0..rng.entre(5) {
        prochain += 1;
        let date = periode.du + chrono::Days::new(rng.entre(jours));
        let montant = tirer_montant(&mut rng);
        let (debit, credit) = if rng.chance(50) {
            (montant, Decimal::ZERO)
        } else {
            (Decimal::ZERO, montant)
        };
        if rng.chance(40) {
            let role = if rng.chance(50) { PAYABLE } else { RECOVERABLE };
            sans_code.push(LigneDeConcordance {
                line_id: prochain,
                entry_id: 900 + prochain,
                entry_number: 900 + prochain,
                entry_date: date,
                journal: Journal::OD,
                description: "Sans code".into(),
                line_order: 1,
                account_id: compte_du_role(role),
                account_number: compte_du_role(role).to_string(),
                account_name: "Compte de fixture".into(),
                account_type: AccountType::Liability,
                account_role: role,
                debit,
                credit,
                vat: None,
                decompte: None,
            });
        } else {
            let code = rng.choisir(&catalogue).id;
            let role = if rng.chance(25) {
                VatLineRole::TaxDeferred
            } else {
                VatLineRole::Tax
            };
            let mut x =
                ligne_de_fixture(prochain, 900 + prochain, date, code, role, 1, debit, credit);
            x.account_role = *rng.choisir(&ROLES_AJOUTES);
            entree.lignes.push(x);
        }
    }
    // Story tva4b-2 : certaines lignes sans code sont des lignes d'écritures de
    // décompte (tirage à part, pour ne pas déplacer les tirages existants) —
    // vivantes à leur place ou hors de leur place, annulées, inverses.
    let mut rng_marques = Lcg::new(graine.wrapping_mul(97).wrapping_add(13));
    for l in &mut sans_code {
        if !rng_marques.chance(50) {
            continue;
        }
        let un_jour = chrono::Days::new(1);
        let (debut, fin) = match rng_marques.entre(4) {
            // À sa place : la période tirée.
            0 => (periode.du, periode.au),
            // Hors de sa place : une période qui finit la veille de la ligne.
            1 => (l.entry_date - chrono::Days::new(90), l.entry_date - un_jour),
            _ => (periode.du - chrono::Days::new(400), periode.du - un_jour),
        };
        let state = *rng_marques.choisir(&[
            EtatDEcritureDeDecompte::Live,
            EtatDEcritureDeDecompte::Live,
            EtatDEcritureDeDecompte::Cancelled,
            EtatDEcritureDeDecompte::Reversal,
        ]);
        l.decompte = Some(ecriture_de_decompte(state, debut, fin));
    }
    let formulaire = calculer_formulaire(&entree);
    let mut grand_livre: Vec<LigneDeConcordance> = entree
        .lignes
        .iter()
        .map(|x| depuis_le_tirage(x, &entree.codes))
        .chain(sans_code)
        .filter(lue_par_le_grand_livre)
        .collect();
    grand_livre.sort_by_key(|l| (l.entry_date, l.entry_number, l.entry_id, l.line_order));
    EntreeConcordance {
        formulaire,
        entree,
        grand_livre,
        comptes_designes: ComptesDesignes::default(),
    }
}

#[test]
fn proprietes_sur_le_generateur() {
    let mouvement_ = |l: &LigneDeConcordance| match l.account_role {
        Some(AccountRole::VatPayable) => (l.credit - l.debit, Decimal::ZERO),
        Some(AccountRole::VatRecoverable) => (Decimal::ZERO, l.debit - l.credit),
        _ => (Decimal::ZERO, Decimal::ZERO),
    };
    let mut genres_vus: BTreeSet<GenreEcartConcordance> = BTreeSet::new();
    for graine in 0..JEUX_DES_PROPRIETES {
        let e = tirage_etendu(graine);
        // (d) jamais d'invariant rompu sur un tirage cohérent.
        let c = concorder(&e).unwrap_or_else(|err| panic!("graine {graine} : {err} — {e:#?}"));
        // (a), (a bis).
        invariant(&c);
        // (b), (c) : les lignes dont le mouvement diffère de l'effet sont listées
        // exactement une fois en écart de mouvement, et elles seules.
        let effets: HashMap<i64, (Decimal, Decimal)> = e
            .formulaire
            .lines
            .iter()
            .map(|l| {
                (
                    l.line_id,
                    l.contributions
                        .iter()
                        .map(effet_sur_les_totaux)
                        .fold((Decimal::ZERO, Decimal::ZERO), |(a, b), (x, y)| {
                            (a + x, b + y)
                        }),
                )
            })
            .collect();
        // Story tva4b-2 — la règle d'exclusion, écrite ici sans `est_exclue` :
        // ligne sans code d'une écriture de décompte annulée, inverse, ou
        // vivante datée dans la période de son décompte.
        let exclue = |l: &LigneDeConcordance| {
            l.vat.is_none()
                && l.decompte.as_ref().is_some_and(|d| {
                    d.state != EtatDEcritureDeDecompte::Live
                        || (d.vat_return.period_start..=d.vat_return.period_end)
                            .contains(&l.entry_date)
                })
        };
        let attendues: Vec<i64> = e
            .grand_livre
            .iter()
            .filter(|l| !exclue(l))
            .filter(|l| {
                mouvement_(l)
                    != effets
                        .get(&l.line_id)
                        .copied()
                        .unwrap_or((Decimal::ZERO, Decimal::ZERO))
            })
            .map(|l| l.line_id)
            .collect();
        let listees: Vec<i64> = c
            .discrepancies
            .iter()
            .filter(|d| d.kind != GenreEcartConcordance::EcartBaseFoisTaux)
            .map(|d| d.line_id)
            .collect();
        assert_eq!(listees, attendues, "graine {graine} — {c:#?}");
        // Le membre « grand livre » est la somme des lignes non exclues.
        let (du, prealable) = e
            .grand_livre
            .iter()
            .filter(|l| !exclue(l))
            .map(mouvement_)
            .fold((Decimal::ZERO, Decimal::ZERO), |(a, b), (x, y)| {
                (a + x, b + y)
            });
        assert_eq!((c.ledger.tax_due, c.ledger.input_tax), (du, prealable));
        // Chaque écriture exclue est nommée, une fois, et elle seule.
        let mut nommees: Vec<i64> = Vec::new();
        for l in e.grand_livre.iter().filter(|l| exclue(l)) {
            if !nommees.contains(&l.entry_id) {
                nommees.push(l.entry_id);
            }
        }
        assert_eq!(
            c.settlement_entries
                .iter()
                .map(|s| s.entry_id)
                .collect::<Vec<_>>(),
            nommees,
            "graine {graine}"
        );
        genres_vus.extend(c.discrepancies.iter().map(|d| d.kind));
    }
    // Le tirage atteint chaque genre (sans quoi une propriété passerait à vide).
    assert_eq!(
        genres_vus.into_iter().collect::<Vec<_>>(),
        GenreEcartConcordance::ALL.to_vec()
    );
}

// ---------------------------------------------------------------------------
// Story tva4b-2 — l'écriture de décompte (AC-2, AC-3, AC-5)
// ---------------------------------------------------------------------------

/// Une écriture de décompte d'un décompte trimestriel initial (fixture), de
/// période `debut..=fin`, à l'état donné.
fn ecriture_de_decompte(
    state: EtatDEcritureDeDecompte,
    debut: NaiveDate,
    fin: NaiveDate,
) -> EcritureDeDecompte {
    EcritureDeDecompte {
        vat_return: ReferenceDeDecompte {
            vat_return_id: 77,
            year: debut.year(),
            period: 1,
            periodicity: VatPeriodicity::Quarterly,
            kind: VatReturnKind::Initial,
            revision: 1,
            period_start: debut,
            period_end: fin,
        },
        state,
    }
}

/// Une vente (1000 + 81) et un achat (200 + 16.20) du trimestre.
fn trimestre() -> Vec<L> {
    let mut jeu = vente(1, 1, dec!(1000), dec!(81.00));
    jeu.extend([
        l(
            4,
            2,
            Some(AccountRole::Payable),
            None,
            dec!(0),
            dec!(216.20),
        ),
        l(5, 2, None, base(ACHAT), dec!(200), dec!(0)),
        l(6, 2, RECOVERABLE, tax(ACHAT), dec!(16.20), dec!(0)),
    ]);
    jeu
}

/// L'écriture de décompte `entry`, datée `date`, sans code : TVA due au débit
/// (81), impôt préalable au crédit (16.20), compte de décompte (non lu).
fn ecriture_de_decompte_du_trimestre(entry: i64, premiere: i64, date: NaiveDate) -> Vec<L> {
    let mut lignes = vec![
        l(premiere, entry, PAYABLE, None, dec!(81.00), dec!(0)),
        l(premiere + 1, entry, RECOVERABLE, None, dec!(0), dec!(16.20)),
        l(
            premiere + 2,
            entry,
            Some(AccountRole::VatSettlement),
            None,
            dec!(0),
            dec!(64.80),
        ),
    ];
    for x in &mut lignes {
        x.date = date;
    }
    lignes
}

/// La concordance d'un jeu, les écritures de `marques` marquées par
/// [`marquer_les_ecritures_de_decompte`].
fn concorde_marque(jeu: &[L], marques: &[(i64, EcritureDeDecompte)]) -> ConcordanceTva {
    let mut e = entree_de(jeu, toujours());
    let carte: HashMap<i64, EcritureDeDecompte> = marques.iter().cloned().collect();
    marquer_les_ecritures_de_decompte(&mut e.grand_livre, &carte);
    let c = concorder(&e).expect("concordance");
    invariant(&c);
    c
}

fn t1() -> (NaiveDate, NaiveDate) {
    (d(2024, 1, 1), d(2024, 3, 31))
}

/// Test 1 (AC-2, M1, M4).
#[test]
fn ecriture_de_decompte_a_sa_place_exclue() {
    let (du, au) = t1();
    let mut jeu = trimestre();
    jeu.extend(ecriture_de_decompte_du_trimestre(50, 50, au));
    let marque = ecriture_de_decompte(EtatDEcritureDeDecompte::Live, du, au);
    let c = concorde_marque(&jeu, &[(50, marque.clone())]);
    assert_eq!(c.status, StatutConcordance::Equilibree, "{c:#?}");
    assert!(c.discrepancies.is_empty());
    assert_eq!(c.ledger.tax_due, c.form.tax_due);
    assert_eq!(c.ledger.input_tax, c.form.input_tax);
    // Les comptes lus ne portent pas ses montants.
    for a in &c.ledger.accounts {
        match a.side {
            CoteTva::TvaDue => assert_eq!((a.debit, a.credit), (dec!(0), dec!(81.00))),
            CoteTva::ImpotPrealable => assert_eq!((a.debit, a.credit), (dec!(16.20), dec!(0))),
        }
    }
    assert_eq!(
        c.settlement_entries,
        vec![EcritureDeDecompteExclue {
            entry_id: 50,
            entry_number: 50,
            entry_date: au,
            state: EtatDEcritureDeDecompte::Live,
            settled_vat_return: marque.vat_return,
            effect_tax_due: -c.form.tax_due,
            effect_input_tax: -c.form.input_tax,
        }]
    );
}

/// Test 2 (AC-2, M1).
#[test]
fn meme_concordance_avant_et_apres_la_comptabilisation() {
    let (du, au) = t1();
    let avant = concorde(&trimestre());
    let mut jeu = trimestre();
    jeu.extend(ecriture_de_decompte_du_trimestre(50, 50, au));
    let apres = concorde_marque(
        &jeu,
        &[(
            50,
            ecriture_de_decompte(EtatDEcritureDeDecompte::Live, du, au),
        )],
    );
    assert_eq!(apres.ledger, avant.ledger);
    assert_eq!(apres.discrepancies, avant.discrepancies);
    assert_eq!(apres.status, avant.status);
    assert!(avant.settlement_entries.is_empty());
}

/// Test 3 (AC-3, M2).
#[test]
fn ecriture_de_decompte_hors_place_en_ecart() {
    // L'écriture d'un décompte du trimestre précédent, datée dans celui-ci.
    let marque = ecriture_de_decompte(
        EtatDEcritureDeDecompte::Live,
        d(2023, 10, 1),
        d(2023, 12, 31),
    );
    let mut jeu = trimestre();
    jeu.extend(ecriture_de_decompte_du_trimestre(50, 50, d(2024, 1, 15)));
    let c = concorde_marque(&jeu, &[(50, marque.clone())]);
    assert_eq!(
        genres(&c),
        [
            (50, GenreEcartConcordance::EcritureDeDecompteHorsPeriode),
            (51, GenreEcartConcordance::EcritureDeDecompteHorsPeriode),
        ]
    );
    assert_eq!(c.status, StatutConcordance::Ecarts);
    assert!(c.settlement_entries.is_empty());
    let (a, b) = (&c.discrepancies[0], &c.discrepancies[1]);
    assert_eq!(
        (a.effect_tax_due, a.effect_input_tax),
        (dec!(-81.00), dec!(0))
    );
    assert_eq!(
        (b.effect_tax_due, b.effect_input_tax),
        (dec!(0), dec!(-16.20))
    );
    assert_eq!(a.settled_vat_return.as_ref(), Some(&marque.vat_return));
    assert_eq!(a.reason, None);
    // La forme JSON de la référence.
    let v = serde_json::to_value(a).unwrap();
    assert_eq!(v["kind"], "SETTLEMENT_ENTRY_OF_OTHER_PERIOD");
    assert_eq!(
        v["settledVatReturn"],
        serde_json::json!({
            "vatReturnId": 77, "year": 2023, "period": 1, "periodicity": "quarterly",
            "kind": "initial", "revision": 1, "periodStart": "2023-10-01",
            "periodEnd": "2023-12-31"
        })
    );
    // Tout autre genre ne porte pas le champ.
    let autre = concorde(&[l(9, 9, PAYABLE, None, dec!(0), dec!(1))]);
    assert!(
        serde_json::to_value(&autre.discrepancies[0])
            .unwrap()
            .get("settledVatReturn")
            .is_none()
    );
}

/// Test 4 (M3).
#[test]
fn a_sa_place_bornes_incluses() {
    let (du, au) = t1();
    let marque = ecriture_de_decompte(EtatDEcritureDeDecompte::Live, du, au);
    assert!(est_exclue(&marque, du));
    assert!(est_exclue(&marque, au));
    assert!(!est_exclue(&marque, du.pred_opt().unwrap()));
    assert!(!est_exclue(&marque, au.succ_opt().unwrap()));
}

/// Test 5 (AC-3 (b), M3) : l'écriture de la concordance annuelle, datée du 31
/// décembre, est à sa place dans la concordance du dernier trimestre.
#[test]
fn ecriture_annuelle_au_31_decembre_a_sa_place() {
    let annuelle = EcritureDeDecompte {
        vat_return: ReferenceDeDecompte {
            period: 0,
            kind: VatReturnKind::Annual,
            ..ecriture_de_decompte(
                EtatDEcritureDeDecompte::Live,
                d(2024, 1, 1),
                d(2024, 12, 31),
            )
            .vat_return
        },
        state: EtatDEcritureDeDecompte::Live,
    };
    let mut jeu = ecriture_de_decompte_du_trimestre(60, 60, d(2024, 12, 31));
    jeu.truncate(1);
    let c = concorde_marque(&jeu, &[(60, annuelle)]);
    assert!(c.discrepancies.is_empty(), "{c:#?}");
    assert_eq!(c.settlement_entries.len(), 1);
    assert_eq!(c.settlement_entries[0].effect_tax_due, dec!(-81.00));
}

/// Test 6 (AC-3 (d), M2 bis) : l'annulée et son inverse, hors de la période de
/// leur décompte, s'excluent sans épreuve de place ; une vivante hors place,
/// elle, reste en écart.
#[test]
fn annulee_et_inverse_exclues_sans_epreuve_de_place() {
    let (autre_du, autre_au) = (d(2023, 10, 1), d(2023, 12, 31));
    let date = d(2024, 1, 15);
    let mut jeu = trimestre();
    jeu.extend(ecriture_de_decompte_du_trimestre(50, 50, date));
    // L'inverse : mêmes comptes, sens opposés.
    let mut inverse = ecriture_de_decompte_du_trimestre(53, 53, date);
    for x in &mut inverse {
        std::mem::swap(&mut x.debit, &mut x.credit);
    }
    jeu.extend(inverse);
    let c = concorde_marque(
        &jeu,
        &[
            (
                50,
                ecriture_de_decompte(EtatDEcritureDeDecompte::Cancelled, autre_du, autre_au),
            ),
            (
                53,
                ecriture_de_decompte(EtatDEcritureDeDecompte::Reversal, autre_du, autre_au),
            ),
        ],
    );
    assert!(c.discrepancies.is_empty(), "{c:#?}");
    assert_eq!(c.ledger, concorde(&trimestre()).ledger);
    let etats: Vec<_> = c
        .settlement_entries
        .iter()
        .map(|s| (s.entry_id, s.state, s.effect_tax_due, s.effect_input_tax))
        .collect();
    assert_eq!(
        etats,
        [
            (
                50,
                EtatDEcritureDeDecompte::Cancelled,
                dec!(-81.00),
                dec!(-16.20)
            ),
            (
                53,
                EtatDEcritureDeDecompte::Reversal,
                dec!(81.00),
                dec!(16.20)
            ),
        ]
    );
    // Contraste : la même écriture vivante reste en écart.
    let c = concorde_marque(
        &jeu,
        &[(
            50,
            ecriture_de_decompte(EtatDEcritureDeDecompte::Live, autre_du, autre_au),
        )],
    );
    assert!(
        c.discrepancies
            .iter()
            .any(|e| e.kind == GenreEcartConcordance::EcritureDeDecompteHorsPeriode)
    );
}

/// Test 7 (AC-5, C-2-4, M5) : une ligne codée d'une écriture de décompte suit
/// le chemin ordinaire.
#[test]
fn ligne_codee_d_une_ecriture_de_decompte_suit_le_chemin_ordinaire() {
    let (du, au) = t1();
    let jeu = vente(1, 1, dec!(1000), dec!(81.00));
    let sans_marque = concorde(&jeu);
    let marque = concorde_marque(
        &jeu,
        &[(
            1,
            ecriture_de_decompte(EtatDEcritureDeDecompte::Live, du, au),
        )],
    );
    assert_eq!(marque.ledger, sans_marque.ledger);
    assert_eq!(marque.discrepancies, sans_marque.discrepancies);
    assert!(marque.settlement_entries.is_empty());
    // Une ligne codée hors place de même : son genre ordinaire.
    let jeu = vec![l(1, 1, PAYABLE, tax(VENTE_EXONEREE), dec!(0), dec!(19))];
    let c = concorde_marque(
        &jeu,
        &[(
            1,
            ecriture_de_decompte(EtatDEcritureDeDecompte::Live, d(2023, 1, 1), d(2023, 3, 31)),
        )],
    );
    assert_eq!(
        mouvements(&c),
        [(1, GenreEcartConcordance::LigneCodeeNonComptee)]
    );
}

/// `marquer_les_ecritures_de_decompte` pose la marque de son écriture, et
/// `None` sur toute autre.
#[test]
fn la_marque_suit_l_ecriture() {
    let (du, au) = t1();
    let mut e = entree_de(&trimestre(), toujours());
    let marque = ecriture_de_decompte(EtatDEcritureDeDecompte::Live, du, au);
    e.grand_livre[0].decompte = Some(marque.clone());
    marquer_les_ecritures_de_decompte(&mut e.grand_livre, &HashMap::from([(2, marque.clone())]));
    for l in &e.grand_livre {
        assert_eq!(l.decompte.is_some(), l.entry_id == 2, "ligne {}", l.line_id);
    }
}

/// Story 87-2a (revue de code P2, L-P2-3) — un groupe marqué **groupe de
/// transfert** par le dépôt (`groupe_de_transfert`) n'est jamais un écart base ×
/// taux, même quand son impôt s'écarte du taux de sa date (une facture d'un ancien
/// taux réglée sous le nouveau) ; le même groupe sans marqueur l'est.
#[test]
fn un_groupe_de_transfert_n_est_pas_un_ecart_base_fois_taux() {
    let jeu = vente(1, 1, dec!(1000), dec!(80.00));
    let sans = concorde(&jeu);
    assert_eq!(
        genres(&sans),
        [(3, GenreEcartConcordance::EcartBaseFoisTaux)]
    );
    let mut e = entree_de(&jeu, toujours());
    for l in &mut e.grand_livre {
        if let Some(v) = l.vat.as_mut() {
            v.groupe_de_transfert = true;
        }
    }
    let c = concorder(&e).expect("concordance");
    invariant(&c);
    assert!(
        !genres(&c)
            .iter()
            .any(|(_, g)| *g == GenreEcartConcordance::EcartBaseFoisTaux),
        "{c:#?}"
    );
}

// ---------------------------------------------------------------------------
// Story 86-5a1 (AC-14 à AC-16) — la concordance d'une période TDFN
// ---------------------------------------------------------------------------

const VENTE_D_ACTIVITE: i64 = 10;
const CORRECTION_TDFN: i64 = 11;

/// L'entrée de la concordance d'un jeu en TDFN (année 2024, taux nets de
/// fixture : 6,2 % pour l'activité 1), aux codes des tests purs, d'une vente
/// d'activité et d'une correction au chiffre de la correction de l'impôt
/// préalable.
fn entree_tdfn_de(jeu: &[L]) -> EntreeConcordance {
    use crate::accounting::vat_form::CHIFFRE_CORRECTION_PREALABLE;
    use crate::accounting::vat_form_generateur::{
        activites_de_fixture, code_d_activite, reglage_tdfn, taux_nets_de_fixture,
    };
    let mut codes = codes();
    codes.insert(
        VENTE_D_ACTIVITE,
        code_d_activite(VENTE_D_ACTIVITE, 1, "normal"),
    );
    codes.insert(
        CORRECTION_TDFN,
        code_de_fixture(
            CORRECTION_TDFN,
            VatCodeKind::Correction,
            Some(CHIFFRE_CORRECTION_PREALABLE),
            Some("normal"),
            Juridiction::CH,
        ),
    );
    let grand_livre: Vec<LigneDeConcordance> = jeu
        .iter()
        .map(|x| du_grand_livre(x, &codes))
        .filter(lue_par_le_grand_livre)
        .collect();
    let mut entree = entree_formulaire(jeu, codes, toujours());
    entree.reglage = reglage_tdfn(2024);
    entree.activites = activites_de_fixture();
    entree.taux_nets = taux_nets_de_fixture(2024);
    EntreeConcordance {
        formulaire: calculer_formulaire(&entree),
        entree,
        grand_livre,
        comptes_designes: ComptesDesignes::default(),
    }
}

fn concorde_tdfn(jeu: &[L]) -> ConcordanceTva {
    let c = concorder(&entree_tdfn_de(jeu)).expect("concordance");
    invariant(&c);
    c
}

/// AC-15 — une période TDFN sans ligne sur un compte de TVA est équilibrée ; le
/// formulaire n'attend rien des comptes ; les totaux calculés sont portés à
/// part (M5 : lue par `effet_sur_les_totaux`, la correction serait un écart).
#[test]
fn periode_tdfn_sans_ligne_de_tva_equilibree() {
    let jeu = vec![
        l(1, 1, None, None, dec!(1000), dec!(0)),
        l(2, 1, None, base(VENTE_D_ACTIVITE), dec!(0), dec!(1000)),
        l(3, 2, None, base(CORRECTION_TDFN), dec!(100), dec!(0)),
        l(4, 2, None, None, dec!(0), dec!(100)),
    ];
    let c = concorde_tdfn(&jeu);
    assert_eq!(c.method, VatMethod::NetTaxRate);
    assert_eq!(c.status, StatutConcordance::Equilibree, "{c:#?}");
    assert_eq!(c.form, Totaux::default());
    assert_eq!((c.ledger.tax_due, c.ledger.input_tax), (dec!(0), dec!(0)));
    assert_eq!(
        c.computed_totals,
        Some(Totaux {
            tax_due: dec!(62),
            input_tax: dec!(-100),
        })
    );
    let v = serde_json::to_value(&c).unwrap();
    assert_eq!(v["method"], serde_json::json!("net_tax_rate"));
    assert_eq!(v["computedTotals"]["inputTax"], serde_json::json!("-100"));
}

/// AC-16 — en TDFN, toute ligne d'un compte de TVA de la période est un écart :
/// sans code, ou codée et non comptée (ligne de TVA non servie par la méthode) ;
/// aucun écart pour la vente d'activité, l'acquisition et la correction, aucun
/// écart base × taux.
#[test]
fn ecarts_d_une_periode_tdfn() {
    let jeu = vec![
        l(1, 1, None, base(VENTE_D_ACTIVITE), dec!(0), dec!(1000)),
        l(2, 2, PAYABLE, None, dec!(0), dec!(20)),
        l(3, 3, None, base(VENTE), dec!(0), dec!(0)),
        l(4, 3, PAYABLE, tax(VENTE), dec!(0), dec!(81)),
        l(5, 4, None, base(ACQUISITION), dec!(500), dec!(0)),
        l(6, 5, None, base(CORRECTION_TDFN), dec!(10), dec!(0)),
    ];
    let c = concorde_tdfn(&jeu);
    assert_eq!(
        mouvements(&c),
        [
            (2, GenreEcartConcordance::LigneSansCode),
            (4, GenreEcartConcordance::LigneCodeeNonComptee)
        ]
    );
    let la_tva = c.discrepancies.iter().find(|x| x.line_id == 4).unwrap();
    assert_eq!(
        la_tva.reason,
        Some(MotifNonCompte::AvertissementDuFormulaire)
    );
    assert_eq!(
        la_tva.form_warning,
        Some(CodeAvertissementFormulaire::LineNotServedByMethod)
    );
    assert!(
        genres(&c)
            .iter()
            .all(|(_, g)| *g != GenreEcartConcordance::EcartBaseFoisTaux)
    );
    assert_eq!(c.form, Totaux::default());
    assert_eq!(c.ledger.tax_due, dec!(101));
}

/// AC-14 — en méthode effective, le membre « formulaire » égale les totaux du
/// formulaire et chaque contribution a le même effet sur les comptes que sur
/// les totaux (M13) ; la réponse ne porte pas de totaux calculés.
#[test]
fn en_effective_le_membre_formulaire_egale_les_totaux() {
    for graine in 0..JEUX_DES_PROPRIETES.min(1_000) {
        let f = calculer_formulaire(&tirer_entree(graine));
        let mut somme = (Decimal::ZERO, Decimal::ZERO);
        for c in f.lines.iter().flat_map(|l| &l.contributions) {
            assert!(!c.hors_comptes_de_tva, "graine {graine}");
            assert_eq!(effet_sur_les_comptes(c), effet_sur_les_totaux(c));
            let (x, y) = effet_sur_les_comptes(c);
            somme = (somme.0 + x, somme.1 + y);
        }
        assert_eq!(
            somme,
            (f.totals.tax_due, f.totals.input_tax),
            "graine {graine}"
        );
    }
    let c = concorde(&vente(1, 1, dec!(1000), dec!(81.00)));
    assert_eq!(c.method, VatMethod::Effective);
    assert_eq!(c.computed_totals, None);
    let v = serde_json::to_value(&c).unwrap();
    assert!(v.get("computedTotals").is_none());
}
