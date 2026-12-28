//! La concordance de la TVA (Story 83-3a, #392) — **un calcul pur, sans I/O**.
//!
//! Elle met en regard deux membres lus **séparément** :
//!
//! - le **formulaire** de la période ([`FormulaireTva`], rendu par le calcul de
//!   la Story 83-1a, jamais recalculé ici) et ses deux totaux, `taxDue` et
//!   `inputTax` ;
//! - le **grand livre** : les lignes que lit la requête propre de `kesh-db`
//!   (`repositories::vat_concordance`), réunion de deux clauses — (i) toutes les
//!   lignes des comptes de rôle `VatPayable` ou `VatRecoverable`, codées ou non ;
//!   (ii) les lignes de code suisse de rôle `base` ou `tax` posées sur tout autre
//!   compte. Aucun filtre n'est partagé avec la lecture du formulaire (C-3-2) :
//!   relire les lignes du formulaire referait #392.
//!
//! Pour **chaque** ligne du grand livre, son mouvement sur les comptes de TVA est
//! comparé à son effet au formulaire (ses contributions, par
//! [`effet_sur_les_comptes`] — `effet_sur_les_totaux`, la seule écriture du
//! « quel chiffre va dans quel total », sauf pour une contribution hors comptes
//! de TVA, d'effet nul : le 415 de la TDFN, Story 86-5a1) ; une ligne qui diffère est un **écart**, rangé dans une liste fermée
//! de genres ([`GenreEcartConcordance`]). Les groupes de la ligne passent en plus
//! la comparaison base × taux de la saisie
//! ([`avertissements_du_groupe`], une seule comparaison dans le dépôt).
//!
//! **Invariant** (exact, sans arrondi) : `difference = ledger − form = Σ effets`
//! des écarts, côté par côté. Il tient par construction quand les deux membres
//! sont lus dans le même instantané ; s'il est rompu — une contribution sans
//! ligne lue, une ligne codée suisse absente du formulaire, un code absent, un
//! résidu, une ligne inclassable —, c'est un **bug**, rendu par
//! [`InvariantConcordance`], jamais par une panique ni par un écart.
//!
//! **L'écriture de décompte** (Story tva4b-2, conception § 3.2 et § 6.3) : elle
//! n'est pas une opération imposable, elle solde le mouvement de la période vers
//! le compte de décompte. Ses lignes sur les comptes de TVA sont **sans code** ;
//! sans règle propre, elles paraîtraient en `UNCODED_LINE_ON_VAT_ACCOUNT`. Le
//! service marque donc chaque ligne de son écriture de décompte
//! ([`LigneDeConcordance::decompte`], posé par
//! [`marquer_les_ecritures_de_decompte`] depuis l'ensemble que lit `kesh-db`),
//! et une ligne **sans code** marquée :
//!
//! - est **exclue** (ni au membre « grand livre », totaux et comptes lus, ni aux
//!   écarts) si son écriture est vivante **à sa place** — datée dans la période
//!   du décompte qu'elle porte, bornes incluses — ou si elle est une écriture
//!   annulée ou sa contre-passation, sans épreuve de place (C-2-12) :
//!   [`est_exclue`]. Chaque écriture exclue est **nommée** dans
//!   [`ConcordanceTva::settlement_entries`], avec son état et son effet : rien
//!   n'est retranché en silence ;
//! - sinon (vivante hors de sa place), est comptée et rend un écart de genre
//!   `SETTLEMENT_ENTRY_OF_OTHER_PERIOD`, avec le décompte qu'elle porte.
//!
//! Une ligne **codée** ignore la marque (C-2-4) : l'exclure romprait l'invariant.
//!
//! Aucun numéro de chiffre n'est écrit ici (garde mécanique des tests :
//! `vat_concordance_tests.rs`), aucun nom de code du jeu suisse : le genre, la
//! juridiction, le rôle et l'effet d'une contribution suffisent.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::str::FromStr;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Serialize, Serializer};

use crate::accounting::balance::Journal;
use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_form::{
    CodeAvertissementFormulaire, Contribution, EntreeFormulaire, FormulaireTva, PartContribution,
    PeriodeDuFormulaire, effet_sur_les_comptes, variante_simple,
};

/// Sérialise la méthode par sa représentation JSON (`as_str`).
fn methode_en_chaine<S: Serializer>(m: &VatMethod, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(m.as_str())
}
use crate::accounting::vat_lines::{
    AvertissementTva, CodeAvertissementTva, LigneACoder, LineVat, TauxALaDate, VatLineRole,
    avertissements_du_groupe,
};
use crate::accounting::vat_returns::VatReturnKind;
use crate::accounting::vat_settings::{VatPeriodicity, statut_a_la_date};
use crate::chart_of_accounts::{AccountRole, AccountType};

// ---------------------------------------------------------------------------
// Entrée
// ---------------------------------------------------------------------------

/// Les attributs de TVA d'une ligne du grand livre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TvaDeLaLigne {
    /// `journal_entry_lines.vat_code_id`.
    pub code_id: i64,
    /// Le code court, `None` si le code n'est pas lu dans la société.
    pub code: Option<String>,
    /// La juridiction du code, `None` si le code n'est pas lu dans la société.
    pub jurisdiction: Option<Juridiction>,
    pub role: VatLineRole,
    pub group: i16,
    /// Base déclarée (CHF, positive) d'une ligne de TVA sans base dans l'écriture.
    pub base_amount: Option<Decimal>,
    /// Story 87-2a (AC-14, C-2a-8 ; revue de code P1, M-1) — la ligne appartient à
    /// un **groupe de transfert** : son écriture porte, dans le même groupe, une
    /// ligne `tax_deferred` à base déclarée
    /// ([`super::vat_lines::est_groupe_de_transfert`]). La concordance ne lit pas
    /// les rôles différés ; le dépôt pose donc ce marqueur, pour qu'un tel groupe
    /// soit traité comme une contre-passation (aucun écart base × taux).
    pub groupe_de_transfert: bool,
}

/// Une ligne du grand livre telle que la lit le membre « grand livre » (AC-8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneDeConcordance {
    pub line_id: i64,
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub journal: Journal,
    pub description: String,
    pub line_order: i32,
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub account_role: Option<AccountRole>,
    /// CHF (devise principale).
    pub debit: Decimal,
    /// CHF (devise principale).
    pub credit: Decimal,
    /// `None` : ligne sans code.
    pub vat: Option<TvaDeLaLigne>,
    /// L'écriture de décompte qu'est son écriture (Story tva4b-2, AC-2), posée
    /// par [`marquer_les_ecritures_de_decompte`] ; `None` pour toute autre
    /// écriture (le dépôt rend toujours `None`).
    pub decompte: Option<EcritureDeDecompte>,
}

impl LigneDeConcordance {
    /// `true` si la ligne porte un code suisse de rôle `base` ou `tax` (clause
    /// (ii) de la lecture).
    pub fn est_codee_suisse_de_base_ou_d_impot(&self) -> bool {
        self.vat.as_ref().is_some_and(|v| {
            v.jurisdiction.is_some_and(|j| j.est_suisse())
                && matches!(v.role, VatLineRole::Base | VatLineRole::Tax)
        })
    }
}

/// Les comptes désignés pour la TVA (`company_invoice_settings`) et les comptes
/// **actifs** qui portent les rôles (AC-7). Identifiants seulement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ComptesDesignes {
    pub designe_tva_due: Option<i64>,
    pub designe_impot_prealable: Option<i64>,
    pub role_tva_due: Option<i64>,
    pub role_impot_prealable: Option<i64>,
}

/// L'entrée de la concordance : le formulaire, son entrée (codes, taux de tout
/// genre, réglage, inscriptions), les lignes du grand livre dans l'ordre de la
/// lecture, les comptes désignés.
#[derive(Debug, Clone)]
pub struct EntreeConcordance {
    pub formulaire: FormulaireTva,
    pub entree: EntreeFormulaire,
    pub grand_livre: Vec<LigneDeConcordance>,
    pub comptes_designes: ComptesDesignes,
}

// ---------------------------------------------------------------------------
// Listes fermées
// ---------------------------------------------------------------------------

/// Écrit une liste fermée : variantes, `ALL`, `as_str`, `Display`, `FromStr`,
/// `Serialize` (chaîne).
macro_rules! liste_fermee {
    (
        $(#[$meta:meta])*
        $nom:ident ($n:expr) { $( $(#[$vmeta:meta])* $var:ident => $txt:literal ),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $nom { $( $(#[$vmeta])* $var ),+ }

        impl $nom {
            /// Toutes les valeurs, dans l'ordre de déclaration.
            pub const ALL: [$nom; $n] = [ $( $nom::$var ),+ ];

            /// La forme JSON.
            pub fn as_str(&self) -> &'static str {
                match self { $( $nom::$var => $txt ),+ }
            }
        }

        impl fmt::Display for $nom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $nom {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .into_iter()
                    .find(|v| v.as_str() == s)
                    .ok_or_else(|| format!(concat!(stringify!($nom), " inconnu : {}"), s))
            }
        }

        impl Serialize for $nom {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }
    };
}

liste_fermee! {
    /// Le genre d'un écart (AC-4) — **liste fermée**, dans l'ordre de décision,
    /// sauf le dernier (tva4b-2, C-2-3) : ajouté en fin de liste pour ne
    /// déplacer aucune valeur, il est décidé **avant** les autres.
    GenreEcartConcordance (6) {
        /// Ligne sans code sur un compte `VatPayable` ou `VatRecoverable`.
        LigneSansCode => "UNCODED_LINE_ON_VAT_ACCOUNT",
        /// Ligne codée sur un compte de TVA, sans contribution d'impôt au formulaire.
        LigneCodeeNonComptee => "CODED_LINE_NOT_COUNTED",
        /// Ligne comptée en impôt au formulaire, hors des deux comptes de TVA.
        ImpotHorsCompteDeTva => "TAX_LINE_OFF_VAT_ACCOUNT",
        /// Ligne comptée en impôt sur le compte de TVA de l'autre côté.
        ImpotDeLAutreCote => "TAX_LINE_ON_OTHER_SIDE",
        /// Groupe dont la TVA s'écarte de base × taux (aucun effet sur les totaux).
        EcartBaseFoisTaux => "TAX_AMOUNT_DEVIATION",
        /// Ligne sans code d'une écriture de décompte vivante datée hors de la
        /// période du décompte qu'elle porte (Story tva4b-2, AC-3).
        EcritureDeDecompteHorsPeriode => "SETTLEMENT_ENTRY_OF_OTHER_PERIOD",
    }
}

liste_fermee! {
    /// L'état d'une écriture de décompte (Story tva4b-2, AC-1) — **liste fermée**.
    EtatDEcritureDeDecompte (3) {
        /// Désignée par `vat_returns.settlement_entry_id`, quels que soient la
        /// version et le statut du décompte.
        Live => "live",
        /// Annulée : nommée par `vat_return_settlement_cancellations.journal_entry_id`.
        Cancelled => "cancelled",
        /// Contre-passation d'une annulée : nommée par
        /// `vat_return_settlement_cancellations.reversal_entry_id`.
        Reversal => "reversal",
    }
}

liste_fermee! {
    /// Le motif d'une ligne codée non comptée (AC-5) — **liste fermée**, dans
    /// l'ordre de décision.
    MotifNonCompte (4) {
        /// Code d'une autre juridiction que `CH`.
        CodeEtranger => "foreign_code",
        /// Rôle de ligne différé (`base_deferred`, `tax_deferred`).
        RoleDiffere => "deferred_role",
        /// Rôle `base` sur un compte de TVA.
        RoleDeBase => "base_role",
        /// Ligne nommée par un avertissement du formulaire qui la laisse hors du
        /// compte : bloquant, ou à confirmer au dépôt (Story 86-9).
        AvertissementDuFormulaire => "form_warning",
    }
}

liste_fermee! {
    /// Le statut de la concordance (AC-7) — **liste fermée**.
    StatutConcordance (3) {
        /// Aucun écart.
        Equilibree => "balanced",
        /// Seulement des écarts base × taux.
        EcartsBaseFoisTauxSeulement => "amount_deviations_only",
        /// Au moins un écart d'un autre genre.
        Ecarts => "discrepancies",
    }
}

liste_fermee! {
    /// Le côté d'un compte de TVA, ou d'un total.
    CoteTva (2) {
        /// La TVA due (`VatPayable`, total `taxDue`).
        TvaDue => "taxDue",
        /// L'impôt préalable (`VatRecoverable`, total `inputTax`).
        ImpotPrealable => "inputTax",
    }
}

impl CoteTva {
    /// Le côté d'un rôle de compte : `VatPayable` → TVA due, `VatRecoverable` →
    /// impôt préalable, tout autre rôle → `None` (différés, étrangers, décompte
    /// et autres ne sont pas lus par leur rôle, AC-1).
    pub fn du_role(role: Option<AccountRole>) -> Option<CoteTva> {
        match role {
            Some(AccountRole::VatPayable) => Some(CoteTva::TvaDue),
            Some(AccountRole::VatRecoverable) => Some(CoteTva::ImpotPrealable),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// L'écriture de décompte (Story tva4b-2)
// ---------------------------------------------------------------------------

/// Sérialise une valeur par sa forme `Display` (périodicité, genre de
/// décompte : leur `as_str`).
fn en_texte<T: fmt::Display, S: Serializer>(v: &T, s: S) -> Result<S::Ok, S::Error> {
    s.collect_str(v)
}

/// Le décompte que porte une écriture de décompte (AC-1, AC-3 ; JSON
/// `settledVatReturn`). `revision` est le numéro de version du décompte de la
/// période, non la colonne `version` du verrou optimiste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceDeDecompte {
    pub vat_return_id: i64,
    pub year: i32,
    /// `0` : concordance annuelle.
    pub period: u32,
    #[serde(serialize_with = "en_texte")]
    pub periodicity: VatPeriodicity,
    #[serde(serialize_with = "en_texte")]
    pub kind: VatReturnKind,
    pub revision: i32,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
}

/// Une écriture de décompte de l'ensemble lu par `kesh-db`
/// (`vat_concordance::ecritures_de_decompte`) : son décompte et son état.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcritureDeDecompte {
    pub vat_return: ReferenceDeDecompte,
    pub state: EtatDEcritureDeDecompte,
}

/// Une écriture de décompte **exclue** de la concordance (AC-2 ; JSON, un
/// élément de `settlementEntries`) : effets = la somme des mouvements de ses
/// lignes exclues, mêmes signes que le membre « grand livre ».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcritureDeDecompteExclue {
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub state: EtatDEcritureDeDecompte,
    pub settled_vat_return: ReferenceDeDecompte,
    pub effect_tax_due: Decimal,
    pub effect_input_tax: Decimal,
}

/// `true` si une ligne **sans code** de l'écriture de décompte `d`, datée
/// `date`, est exclue de la concordance (AC-2) : une écriture vivante **à sa
/// place** (`period_start <= date <= period_end` du décompte qu'elle porte,
/// bornes incluses, C-2-1), une écriture annulée ou sa contre-passation
/// toujours — la paire tombe le même jour et s'annule (C-2-12).
pub fn est_exclue(d: &EcritureDeDecompte, date: NaiveDate) -> bool {
    match d.state {
        EtatDEcritureDeDecompte::Live => {
            d.vat_return.period_start <= date && date <= d.vat_return.period_end
        }
        EtatDEcritureDeDecompte::Cancelled | EtatDEcritureDeDecompte::Reversal => true,
    }
}

/// Pose sur chaque ligne la marque de son écriture de décompte (`None` pour
/// toute autre écriture) — **la seule** écriture de la règle de jointure
/// « ligne → écriture de décompte » (C-2-8).
pub fn marquer_les_ecritures_de_decompte(
    lignes: &mut [LigneDeConcordance],
    decomptes: &HashMap<i64, EcritureDeDecompte>,
) {
    for l in lignes {
        l.decompte = decomptes.get(&l.entry_id).cloned();
    }
}

// ---------------------------------------------------------------------------
// Résultat
// ---------------------------------------------------------------------------

/// Les deux totaux d'un membre, ou leur différence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totaux {
    pub tax_due: Decimal,
    pub input_tax: Decimal,
}

/// Un compte de rôle lu par la clause (i), et les sommes de ses lignes de la
/// période (AC-9, C-3a-8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompteLu {
    pub side: CoteTva,
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Le membre « grand livre ».
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MembreGrandLivre {
    pub tax_due: Decimal,
    pub input_tax: Decimal,
    pub accounts: Vec<CompteLu>,
}

/// Un écart (AC-4, AC-9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcartConcordance {
    pub kind: GenreEcartConcordance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<MotifNonCompte>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub form_warning: Option<CodeAvertissementFormulaire>,
    pub line_id: i64,
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub journal: Journal,
    pub description: String,
    pub account_id: i64,
    pub account_number: String,
    pub account_name: String,
    /// Le rôle du compte (forme de `accounts.role`), `null` sans rôle.
    pub account_role: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_jurisdiction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_role: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_group: Option<i16>,
    pub debit: Decimal,
    pub credit: Decimal,
    pub effect_tax_due: Decimal,
    pub effect_input_tax: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Decimal>,
    /// Le décompte que porte l'écriture (genre
    /// `SETTLEMENT_ENTRY_OF_OTHER_PERIOD` seulement, Story tva4b-2, AC-3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_vat_return: Option<ReferenceDeDecompte>,
}

/// Un compte désigné qui n'est pas le compte actif du rôle (AC-7, C-3-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompteDesigneDivergent {
    pub side: CoteTva,
    pub designated_account_id: i64,
    pub role_account_id: Option<i64>,
}

/// La concordance d'une période (AC-9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcordanceTva {
    pub period: PeriodeDuFormulaire,
    /// Story 86-5a1 (AC-15) — la méthode du formulaire comparé.
    #[serde(serialize_with = "methode_en_chaine")]
    pub method: VatMethod,
    pub status: StatutConcordance,
    /// Ce que le formulaire attend des comptes de TVA : ses totaux en méthode
    /// effective, rien en TDFN (l'impôt calculé n'est passé à aucun compte
    /// avant l'écriture de décompte ; Story 86-5a1, AC-14).
    pub form: Totaux,
    /// Story 86-5a1 (AC-15) — en méthode simple, les totaux calculés du
    /// formulaire (`taxDue` au 399, `inputTax` au 479 = −415), pour
    /// information ; omis en méthode effective.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub computed_totals: Option<Totaux>,
    pub ledger: MembreGrandLivre,
    pub difference: Totaux,
    pub discrepancies: Vec<EcartConcordance>,
    pub designated_account_mismatches: Vec<CompteDesigneDivergent>,
    /// Les écritures de décompte exclues de la comparaison (Story tva4b-2,
    /// AC-2), une par écriture, dans l'ordre de la lecture ; vide sans
    /// écriture de décompte.
    pub settlement_entries: Vec<EcritureDeDecompteExclue>,
    /// Story 87-3a (AC-13) — le bloc des comptes différés, présent quand l'année
    /// de la période est en reçu ou qu'un compte différé a un solde non nul à la
    /// fin de la période ; absent, la réponse est celle de 83-3a.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_accounts: Option<ConcordanceDifferes>,
}

/// Un invariant rompu (AC-2) : un **bug** de lecture, jamais un écart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvariantConcordance {
    /// Une contribution d'impôt du formulaire nomme une ligne que le grand livre
    /// n'a pas lue.
    ContributionSansLigne { line_id: i64 },
    /// Une ligne du grand livre de code suisse et de rôle `base` ou `tax` est
    /// absente des lignes du formulaire.
    LigneCodeeAbsenteDuFormulaire { line_id: i64 },
    /// Une ligne du grand livre de code suisse nomme un code absent des codes de
    /// l'entrée.
    CodeAbsent { line_id: i64, vat_code_id: i64 },
    /// `difference ≠ Σ effets` sur un côté.
    ResiduNonNul { cote: CoteTva, residu: Decimal },
    /// Une ligne dont le mouvement diffère de son effet ne se range dans aucun
    /// genre (cas (4) de l'AC-4), ou une ligne `tax` suisse sans contribution ni
    /// avertissement bloquant (AC-5). Choix C-3a-12.
    LigneInclassable { line_id: i64 },
    /// Story 87-3a (AC-13) — bloc des comptes différés : `difference ≠ Σ amount`
    /// des écarts d'un compte.
    DiffereNonExplique {
        account_id: i64,
        difference: Decimal,
        ecarts: Decimal,
    },
}

impl fmt::Display for InvariantConcordance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invariant de concordance rompu : {self:?}")
    }
}

impl std::error::Error for InvariantConcordance {}

// ---------------------------------------------------------------------------
// Le calcul
// ---------------------------------------------------------------------------

/// Le côté où tombe l'effet d'une contribution d'impôt, lu par
/// [`effet_sur_les_comptes`] appliquée à un montant unité (jamais par le numéro
/// du chiffre) ; `None` si elle n'a d'effet sur aucun compte de TVA (Story
/// 86-5a1 : le 415 de la TDFN, hors comptes de TVA).
fn cote_de_la_contribution(c: &Contribution) -> Option<CoteTva> {
    let unite = Contribution {
        amount: Decimal::ONE,
        ..c.clone()
    };
    match effet_sur_les_comptes(&unite) {
        (du, _) if !du.is_zero() => Some(CoteTva::TvaDue),
        (_, prealable) if !prealable.is_zero() => Some(CoteTva::ImpotPrealable),
        _ => None,
    }
}

/// Ce que le formulaire dit d'une ligne : ses contributions.
struct VueFormulaire<'a> {
    contributions: &'a [Contribution],
}

impl VueFormulaire<'_> {
    /// L'effet de ses contributions sur les deux comptes de TVA (Story 86-5a1 :
    /// [`effet_sur_les_comptes`], nul pour une contribution hors comptes).
    fn effet(&self) -> (Decimal, Decimal) {
        effets_sur_les_comptes(self.contributions)
    }

    /// Les côtés où sont comptées ses contributions d'impôt passées par un
    /// compte de TVA (une contribution hors comptes de TVA n'en a aucun).
    fn cotes_d_impot(&self) -> Vec<Option<CoteTva>> {
        self.contributions
            .iter()
            .filter(|c| c.part == PartContribution::Tax && !c.hors_comptes_de_tva)
            .map(cote_de_la_contribution)
            .collect()
    }
}

/// Σ [`effet_sur_les_comptes`] de contributions.
fn effets_sur_les_comptes(contributions: &[Contribution]) -> (Decimal, Decimal) {
    contributions
        .iter()
        .map(effet_sur_les_comptes)
        .fold((Decimal::ZERO, Decimal::ZERO), |(a, b), (x, y)| {
            (a + x, b + y)
        })
}

/// Le mouvement d'une ligne sur les deux totaux du grand livre.
fn mouvement(l: &LigneDeConcordance) -> (Decimal, Decimal) {
    match CoteTva::du_role(l.account_role) {
        Some(CoteTva::TvaDue) => (l.credit - l.debit, Decimal::ZERO),
        Some(CoteTva::ImpotPrealable) => (Decimal::ZERO, l.debit - l.credit),
        None => (Decimal::ZERO, Decimal::ZERO),
    }
}

/// Un écart d'une ligne, ses champs d'écriture et de compte recopiés.
fn ecart(
    l: &LigneDeConcordance,
    kind: GenreEcartConcordance,
    (effect_tax_due, effect_input_tax): (Decimal, Decimal),
) -> EcartConcordance {
    EcartConcordance {
        kind,
        reason: None,
        form_warning: None,
        line_id: l.line_id,
        entry_id: l.entry_id,
        entry_number: l.entry_number,
        entry_date: l.entry_date,
        journal: l.journal,
        description: l.description.clone(),
        account_id: l.account_id,
        account_number: l.account_number.clone(),
        account_name: l.account_name.clone(),
        account_role: l.account_role.map(|r| r.as_str()),
        vat_code_id: l.vat.as_ref().map(|v| v.code_id),
        vat_code: l.vat.as_ref().and_then(|v| v.code.clone()),
        vat_jurisdiction: l
            .vat
            .as_ref()
            .and_then(|v| v.jurisdiction.map(|j| j.as_str().to_string())),
        vat_role: l.vat.as_ref().map(|v| v.role.as_str()),
        vat_group: l.vat.as_ref().map(|v| v.group),
        debit: l.debit,
        credit: l.credit,
        effect_tax_due,
        effect_input_tax,
        expected: None,
        found: None,
        settled_vat_return: None,
    }
}

/// Le genre (et le motif) d'une ligne dont le mouvement diffère de son effet
/// (AC-4, AC-5), ou `Err` si elle ne se range dans aucun.
fn classer(
    l: &LigneDeConcordance,
    vue: &VueFormulaire<'_>,
    avertissement_bloquant: Option<CodeAvertissementFormulaire>,
) -> Result<
    (
        GenreEcartConcordance,
        Option<MotifNonCompte>,
        Option<CodeAvertissementFormulaire>,
    ),
    InvariantConcordance,
> {
    use GenreEcartConcordance as G;
    let inclassable = || InvariantConcordance::LigneInclassable { line_id: l.line_id };
    let cotes = vue.cotes_d_impot();
    let comptee_en_impot = !cotes.is_empty();
    match CoteTva::du_role(l.account_role) {
        Some(cote_du_compte) => {
            let Some(tva) = &l.vat else {
                return Ok((G::LigneSansCode, None, None));
            };
            if !comptee_en_impot {
                let motif = if tva.jurisdiction.is_some_and(|j| !j.est_suisse()) {
                    MotifNonCompte::CodeEtranger
                } else if tva.role.is_deferred() {
                    MotifNonCompte::RoleDiffere
                } else if tva.role == VatLineRole::Base {
                    MotifNonCompte::RoleDeBase
                } else if let Some(code) = avertissement_bloquant {
                    return Ok((
                        G::LigneCodeeNonComptee,
                        Some(MotifNonCompte::AvertissementDuFormulaire),
                        Some(code),
                    ));
                } else {
                    return Err(inclassable());
                };
                return Ok((G::LigneCodeeNonComptee, Some(motif), None));
            }
            let autre_cote = cotes.iter().any(|c| c.is_some_and(|c| c != cote_du_compte));
            if autre_cote {
                Ok((G::ImpotDeLAutreCote, None, None))
            } else {
                Err(inclassable())
            }
        }
        None if comptee_en_impot => Ok((G::ImpotHorsCompteDeTva, None, None)),
        None => Err(inclassable()),
    }
}

/// Les écarts base × taux des groupes du grand livre (AC-6), par ligne nommée :
/// `line_id → [(attendu, trouvé)]`, dans l'ordre des avertissements.
fn ecarts_base_fois_taux(
    e: &EntreeConcordance,
) -> Result<HashMap<i64, Vec<(Decimal, Decimal)>>, InvariantConcordance> {
    // Story 86-5a1 (AC-16, C-5a1-4) : en méthode simple, aucune ligne de TVA
    // n'est comptée (chacune est déjà un écart, non servie par la méthode) ; la
    // comparaison base × taux n'y a pas d'objet.
    if variante_simple(e.formulaire.method).is_some() {
        return Ok(HashMap::new());
    }
    // Groupes (écriture, groupe, code) des lignes suisses de rôle base ou tax,
    // dans l'ordre de la lecture (un groupe aux codes mêlés — refusé par la
    // saisie — se compare code par code : C-3a-13).
    type Membre<'a> = (&'a LigneDeConcordance, &'a TvaDeLaLigne);
    let mut groupes: BTreeMap<(i64, i16, i64), Vec<Membre<'_>>> = BTreeMap::new();
    for (l, tva) in e.grand_livre.iter().filter_map(|l| {
        l.vat
            .as_ref()
            .filter(|_| l.est_codee_suisse_de_base_ou_d_impot())
            .map(|v| (l, v))
    }) {
        groupes
            .entry((l.entry_id, tva.group, tva.code_id))
            .or_default()
            .push((l, tva));
    }
    let reglages = [e.entree.reglage.clone()];
    let mut sortie: HashMap<i64, Vec<(Decimal, Decimal)>> = HashMap::new();
    for ((_, groupe, code_id), membres) in groupes {
        // Story 87-2a (AC-14, C-2a-8 ; revue de code P1, M-1) — un groupe de
        // transfert reprend le taux de la facture, comme une contre-passation :
        // aucun écart base × taux (la règle d'`avertissements_du_groupe`, dont la
        // ligne `tax_deferred` n'est pas lue ici).
        if membres.iter().any(|(_, tva)| tva.groupe_de_transfert) {
            continue;
        }
        let code = e
            .entree
            .codes
            .get(&code_id)
            .ok_or(InvariantConcordance::CodeAbsent {
                line_id: membres[0].0.line_id,
                vat_code_id: code_id,
            })?;
        let date = membres[0].0.entry_date;
        let statut = statut_a_la_date(&e.entree.inscriptions, &reglages, date);
        let mut taux = TauxALaDate::new();
        if let Some(categorie) = &code.lu.rate_category {
            let t = e
                .entree
                .taux
                .get(&(categorie.clone(), date))
                .copied()
                .flatten();
            taux.insert((code.lu.jurisdiction, categorie.clone()), t);
        }
        let a_coder: Vec<(LigneACoder, LineVat)> = membres
            .iter()
            .enumerate()
            .map(|(i, (l, tva))| {
                let vat = LineVat {
                    code_id: tva.code_id,
                    role: tva.role,
                    group: tva.group,
                    base_amount: tva.base_amount,
                    activity_id: None,
                };
                (
                    LigneACoder {
                        rang: i + 1,
                        debit: l.debit,
                        credit: l.credit,
                        vat: Some(vat.clone()),
                        role: l.account_role,
                        account_type: l.account_type,
                    },
                    vat,
                )
            })
            .collect();
        let vue: Vec<(&LigneACoder, &LineVat)> = a_coder.iter().map(|(l, v)| (l, v)).collect();
        for AvertissementTva {
            code: genre,
            ligne,
            attendu,
            trouve,
            ..
        } in avertissements_du_groupe(groupe, &vue, &code.lu, &statut, &taux)
        {
            // L'absence de taux est déjà avertie par le formulaire (AC-6).
            if genre != CodeAvertissementTva::AmountDeviation {
                continue;
            }
            let (Some(attendu), Some(trouve)) = (attendu, trouve) else {
                continue;
            };
            let Some((l, _)) = ligne.checked_sub(1).and_then(|i| membres.get(i)) else {
                return Err(InvariantConcordance::LigneInclassable {
                    line_id: membres[0].0.line_id,
                });
            };
            sortie.entry(l.line_id).or_default().push((attendu, trouve));
        }
    }
    Ok(sortie)
}

/// La concordance de la période (AC-2 à AC-9).
pub fn concorder(e: &EntreeConcordance) -> Result<ConcordanceTva, InvariantConcordance> {
    let f = &e.formulaire;
    let zero = Decimal::ZERO;

    // Les contributions du formulaire, par ligne.
    let par_ligne: HashMap<i64, &[Contribution]> = f
        .lines
        .iter()
        .map(|l| (l.line_id, l.contributions.as_slice()))
        .collect();
    let lues: HashSet<i64> = e.grand_livre.iter().map(|l| l.line_id).collect();

    // Invariant : toute contribution d'impôt vient d'une ligne lue.
    if let Some(l) = f.lines.iter().find(|l| {
        !lues.contains(&l.line_id)
            && l.contributions
                .iter()
                .any(|c| c.part == PartContribution::Tax)
    }) {
        return Err(InvariantConcordance::ContributionSansLigne { line_id: l.line_id });
    }
    // Invariant : toute ligne suisse de base ou d'impôt lue figure au formulaire,
    // et son code dans l'entrée.
    for l in e
        .grand_livre
        .iter()
        .filter(|l| l.est_codee_suisse_de_base_ou_d_impot())
    {
        if !par_ligne.contains_key(&l.line_id) {
            return Err(InvariantConcordance::LigneCodeeAbsenteDuFormulaire { line_id: l.line_id });
        }
        let code_id = l.vat.as_ref().map(|v| v.code_id).unwrap_or_default();
        if !e.entree.codes.contains_key(&code_id) {
            return Err(InvariantConcordance::CodeAbsent {
                line_id: l.line_id,
                vat_code_id: code_id,
            });
        }
    }

    // Le premier avertissement bloquant qui nomme une ligne ; une ligne à confirmer
    // au dépôt (Story 86-9) n'est pas comptée non plus, son écart s'explique de même.
    let mut bloquants: HashMap<i64, CodeAvertissementFormulaire> = HashMap::new();
    for w in f
        .warnings
        .iter()
        .filter(|w| w.blocking || w.confirmation_required)
    {
        if let Some(id) = w.line_id {
            bloquants.entry(id).or_insert(w.code);
        }
    }

    let base_fois_taux = ecarts_base_fois_taux(e)?;

    let mut ledger = Totaux::default();
    let mut comptes: BTreeMap<(CoteTva, String, i64), CompteLu> = BTreeMap::new();
    let mut discrepancies = Vec::new();
    let mut somme_des_effets = Totaux::default();
    let mut settlement_entries: Vec<EcritureDeDecompteExclue> = Vec::new();
    for l in &e.grand_livre {
        let (m_du, m_prealable) = mouvement(l);
        // L'écriture de décompte (Story tva4b-2) : une ligne **sans code**
        // seulement (C-2-4) ; exclue à sa place, annulée ou inverse ; sinon
        // comptée, et son écart est décidé avant `classer`.
        let decompte_hors_place = match (&l.vat, &l.decompte) {
            (None, Some(d)) if est_exclue(d, l.entry_date) => {
                let i = match settlement_entries
                    .iter()
                    .position(|s| s.entry_id == l.entry_id)
                {
                    Some(i) => i,
                    None => {
                        settlement_entries.push(EcritureDeDecompteExclue {
                            entry_id: l.entry_id,
                            entry_number: l.entry_number,
                            entry_date: l.entry_date,
                            state: d.state,
                            settled_vat_return: d.vat_return.clone(),
                            effect_tax_due: zero,
                            effect_input_tax: zero,
                        });
                        settlement_entries.len() - 1
                    }
                };
                settlement_entries[i].effect_tax_due += m_du;
                settlement_entries[i].effect_input_tax += m_prealable;
                continue;
            }
            (None, Some(d)) => Some(&d.vat_return),
            _ => None,
        };
        ledger.tax_due += m_du;
        ledger.input_tax += m_prealable;
        if let Some(cote) = CoteTva::du_role(l.account_role) {
            let c = comptes
                .entry((cote, l.account_number.clone(), l.account_id))
                .or_insert_with(|| CompteLu {
                    side: cote,
                    account_id: l.account_id,
                    account_number: l.account_number.clone(),
                    account_name: l.account_name.clone(),
                    debit: zero,
                    credit: zero,
                });
            c.debit += l.debit;
            c.credit += l.credit;
        }
        let vue = VueFormulaire {
            contributions: par_ligne.get(&l.line_id).copied().unwrap_or(&[]),
        };
        let (f_du, f_prealable) = vue.effet();
        if (m_du, m_prealable) != (f_du, f_prealable) {
            let effets = (m_du - f_du, m_prealable - f_prealable);
            let (kind, reason, form_warning) = match decompte_hors_place {
                Some(_) => (
                    GenreEcartConcordance::EcritureDeDecompteHorsPeriode,
                    None,
                    None,
                ),
                None => classer(l, &vue, bloquants.get(&l.line_id).copied())?,
            };
            somme_des_effets.tax_due += effets.0;
            somme_des_effets.input_tax += effets.1;
            discrepancies.push(EcartConcordance {
                reason,
                form_warning,
                settled_vat_return: decompte_hors_place.cloned(),
                ..ecart(l, kind, effets)
            });
        }
        for (attendu, trouve) in base_fois_taux.get(&l.line_id).into_iter().flatten() {
            discrepancies.push(EcartConcordance {
                expected: Some(*attendu),
                found: Some(*trouve),
                ..ecart(l, GenreEcartConcordance::EcartBaseFoisTaux, (zero, zero))
            });
        }
    }

    // Story 86-5a1 (AC-14) : le membre « formulaire » est ce que le formulaire
    // attend des comptes de TVA, Σ effet_sur_les_comptes de ses lignes — égal à
    // ses totaux en méthode effective (invariant), nul en TDFN.
    let (form_du, form_prealable) = f.lines.iter().fold((zero, zero), |(a, b), l| {
        let (x, y) = effets_sur_les_comptes(&l.contributions);
        (a + x, b + y)
    });
    let form = Totaux {
        tax_due: form_du,
        input_tax: form_prealable,
    };
    if variante_simple(f.method).is_none() {
        for (cote, membre, total) in [
            (CoteTva::TvaDue, form.tax_due, f.totals.tax_due),
            (CoteTva::ImpotPrealable, form.input_tax, f.totals.input_tax),
        ] {
            if membre != total {
                return Err(InvariantConcordance::ResiduNonNul {
                    cote,
                    residu: membre - total,
                });
            }
        }
    }
    let computed_totals = variante_simple(f.method).map(|_| Totaux {
        tax_due: f.totals.tax_due,
        input_tax: f.totals.input_tax,
    });
    let difference = Totaux {
        tax_due: ledger.tax_due - form.tax_due,
        input_tax: ledger.input_tax - form.input_tax,
    };
    for (cote, d, s) in [
        (
            CoteTva::TvaDue,
            difference.tax_due,
            somme_des_effets.tax_due,
        ),
        (
            CoteTva::ImpotPrealable,
            difference.input_tax,
            somme_des_effets.input_tax,
        ),
    ] {
        if d != s {
            return Err(InvariantConcordance::ResiduNonNul {
                cote,
                residu: d - s,
            });
        }
    }

    let status = if discrepancies.is_empty() {
        StatutConcordance::Equilibree
    } else if discrepancies
        .iter()
        .all(|d| d.kind == GenreEcartConcordance::EcartBaseFoisTaux)
    {
        StatutConcordance::EcartsBaseFoisTauxSeulement
    } else {
        StatutConcordance::Ecarts
    };

    Ok(ConcordanceTva {
        period: f.period.clone(),
        method: f.method,
        status,
        form,
        computed_totals,
        ledger: MembreGrandLivre {
            tax_due: ledger.tax_due,
            input_tax: ledger.input_tax,
            accounts: comptes.into_values().collect(),
        },
        difference,
        discrepancies,
        designated_account_mismatches: comptes_designes_divergents(&e.comptes_designes),
        settlement_entries,
        deferred_accounts: None,
    })
}

/// Les comptes désignés qui ne sont pas le compte actif du rôle (AC-7).
pub fn comptes_designes_divergents(c: &ComptesDesignes) -> Vec<CompteDesigneDivergent> {
    [
        (CoteTva::TvaDue, c.designe_tva_due, c.role_tva_due),
        (
            CoteTva::ImpotPrealable,
            c.designe_impot_prealable,
            c.role_impot_prealable,
        ),
    ]
    .into_iter()
    .filter_map(|(side, designe, role)| {
        let designe = designe?;
        (Some(designe) != role).then_some(CompteDesigneDivergent {
            side,
            designated_account_id: designe,
            role_account_id: role,
        })
    })
    .collect()
}

#[path = "vat_concordance_differes.rs"]
mod differes;
pub use differes::*;

#[cfg(test)]
#[path = "vat_concordance_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "vat_concordance_differes_tests.rs"]
mod differes_tests;
