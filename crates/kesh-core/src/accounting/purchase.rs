//! Le montant d'une ligne de facture fournisseur — Story v017-3b (#687).
//!
//! Story 85-7a (Epic 85, TVA-5) : le module porte aussi les **totaux** d'une
//! facture fournisseur (HT ou TTC, TVA facturée, trois formes de ligne :
//! [`purchase_invoice_totals`]) et **l'assembleur** de son écriture
//! ([`assembler_ecriture_achat`], codée ou actuelle) — seul écrivain de
//! l'écriture d'achat ; `kesh-db` n'a que les lectures et l'appel.
//!
//! Une ligne de facture fournisseur vaut `quantité × prix unitaire`. Ce produit
//! est écrit tel quel au journal (une ligne de débit de charge **par ligne**,
//! [`assembler_ecriture_achat`]) et il entre dans le TTC, que
//! le règlement écrit au compte de la banque. Une ligne dont le produit n'est
//! pas **au centime** écrirait donc au grand livre un montant qu'aucun relevé
//! bancaire ne peut porter, et la réconciliation ne proposerait jamais son
//! règlement.
//!
//! ⚠️ **La règle porte sur chaque ligne, non sur le seul total** : deux lignes
//! `1 × 0.005` donnent un TTC au centime (`0.01`), mais chacune écrit au journal
//! une ligne de charge à `0.005`.
//!
//! [`purchase_line_total`] est la **seule définition** de cette règle : la
//! saisie (`create_in_tx`) et la complétion d'une pièce importée l'appellent par
//! la même passe de forme (`purchase_lines_form`, `kesh-db`), et le formulaire
//! de l'écran en porte le miroir (`supplier-invoice-form.ts`).
//!
//! Toute l'arithmétique est en [`rust_decimal::Decimal`] — jamais de `f64` — et
//! **contrôlée** : un produit ou une somme que `Decimal` ne représente pas est
//! une erreur, jamais une panique (Story 111-1, #825).

use rust_decimal::Decimal;

use super::vat_assistant::MotifCompteTva;
use super::vat_lines::{
    LineVat, RaisonNonServi, ServiceDocumentsCodes, VatLineRole, groupes_des_codes, scinder_tva,
};
use crate::errors::CoreError;

/// Refus d'une ligne de facture fournisseur par [`purchase_line_total`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LineNotInCentimes {
    /// `quantité × prix` n'est pas au centime.
    ///
    /// `line_total` est le produit **normalisé** (`4.9995`, jamais `4.999500`) :
    /// c'est la valeur que le message montre à l'utilisateur.
    #[error("le montant de la ligne ({line_total}) n'est pas au centime")]
    NotInCentimes {
        /// Le produit `quantité × prix`, normalisé.
        line_total: Decimal,
    },
    /// `quantité × prix` dépasse ce que `Decimal` représente (Story 111-1, #825) :
    /// refusé par `checked_mul`, jamais paniqué. La route le borne bien avant
    /// (plafonds de ligne) ; ce refus protège l'appel direct.
    #[error("le montant de la ligne dépasse la valeur admise")]
    OutOfRange,
}

/// Le montant d'une ligne de facture fournisseur, s'il est au centime.
///
/// Rend `quantity × unit_price` si ce produit, **après `normalize()`**, a au
/// plus deux décimales ; sinon [`LineNotInCentimes::NotInCentimes`], qui porte le
/// produit normalisé. La normalisation compte : `4 × 2.5000` vaut `10.0000`
/// (échelle 4) et **est** au centime. Un produit que `Decimal` ne représente pas
/// rend [`LineNotInCentimes::OutOfRange`] (`checked_mul`), jamais une panique.
///
/// ⚠️ Ne contrôle **ni le signe ni l'échelle des facteurs** : la positivité se
/// juge avant (la route la juge d'abord, puis la passe de forme de `kesh-db`),
/// l'échelle des facteurs à la conversion de la requête (quatre décimales,
/// `MAX_DECIMAL_SCALE`).
///
/// # Exemples
///
/// ```
/// use rust_decimal::Decimal;
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::{LineNotInCentimes, purchase_line_total};
///
/// assert_eq!(purchase_line_total(dec!(2), dec!(0.125)), Ok(dec!(0.25)));
/// assert!(purchase_line_total(dec!(3), dec!(33.3333)).is_err());
/// assert_eq!(
///     purchase_line_total(Decimal::MAX, Decimal::MAX),
///     Err(LineNotInCentimes::OutOfRange)
/// );
/// ```
pub fn purchase_line_total(
    quantity: Decimal,
    unit_price: Decimal,
) -> Result<Decimal, LineNotInCentimes> {
    let line_total = quantity
        .checked_mul(unit_price)
        .ok_or(LineNotInCentimes::OutOfRange)?;
    let normalized = line_total.normalize();
    if normalized.scale() <= 2 {
        Ok(line_total)
    } else {
        Err(LineNotInCentimes::NotInCentimes {
            line_total: normalized,
        })
    }
}

// ---------------------------------------------------------------------------
// Story 85-7a (Epic 85, TVA-5) — les formes de ligne et les totaux (AC-2)
// ---------------------------------------------------------------------------

/// La forme d'une ligne de facture fournisseur (AC-2), reconnue par ce qu'elle
/// porte : une base déclarée fait une ligne de **TVA seule** (AC-9, C-7a-3) ; un
/// code de genre `acquisition` une ligne **d'acquisition** (AC-8) ; sinon la
/// ligne est **ordinaire**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormeLigneAchat {
    /// Charge et TVA facturée par le fournisseur.
    Ordinaire,
    /// Prestation acquise à l'étranger (art. 45 LTVA) : le fournisseur ne
    /// facture aucune TVA ; l'impôt sur les acquisitions se lit au code.
    Acquisition,
    /// TVA d'importation facturée seule (douane, transporteur) : la ligne *est*
    /// la TVA, sa base est déclarée.
    TvaSeule,
}

/// Une ligne telle que les totaux la lisent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneAchat {
    pub forme: FormeLigneAchat,
    /// `line_total` : le montant saisi (net en HT, brut en TTC, TVA pour une
    /// ligne de TVA seule).
    pub montant: Decimal,
    /// `vat_rate` : le taux de la TVA **facturée** (0 pour une acquisition et
    /// une TVA seule, C-7a-5).
    pub taux: Decimal,
    /// `vat_amount` : la TVA facturée saisie ; `None` = l'attendue (C-7a-19).
    pub tva_saisie: Option<Decimal>,
}

/// Le net, la TVA et le brut d'une ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MontantsLigne {
    pub net: Decimal,
    pub tva: Decimal,
    pub brut: Decimal,
}

/// Les totaux d'une facture fournisseur : par ligne, et leurs sommes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TotauxAchat {
    pub lignes: Vec<MontantsLigne>,
    pub net: Decimal,
    pub tva: Decimal,
    pub brut: Decimal,
}

/// La TVA **attendue** d'une ligne ordinaire (AC-2, AC-5) : `net × taux`
/// ([`line_vat_amount`](super::vat::line_vat_amount)) en HT,
/// [`vat_from_gross`](super::vat::vat_from_gross) du brut en TTC.
pub fn tva_attendue_de_ligne(prices_include_vat: bool, montant: Decimal, taux: Decimal) -> Decimal {
    if prices_include_vat {
        super::vat::vat_from_gross(montant, taux)
    } else {
        super::vat::line_vat_amount(montant, taux)
    }
}

/// Le net, la TVA et le brut d'**une** ligne (AC-2) :
/// - ordinaire : TVA = la saisie, sinon l'attendue ; en HT `montant` est le
///   net (brut = net + TVA), en TTC le brut (net = brut − TVA) ;
/// - TVA seule : `(0, montant, montant)`, quelle que soit la convention ;
/// - acquisition : `(montant, 0, montant)` — la dette envers le fournisseur est
///   le montant facturé.
///
/// Précondition (fusion de la Story 111-1, #825, dans l'Epic 85) : la ligne a
/// passé [`purchase_invoice_totals`], qui refuse en
/// [`CoreError::SupplierInvoiceTotalOutOfRange`] une ligne dont le net ou le
/// brut déborde `Decimal` ; toute ligne enregistrée l'a passé (le brouillon en
/// tire son total). Hors de cette précondition, l'appel panique.
// À ARBITRER (2208) : la précondition plutôt qu'un `Result` (qui changerait
// `parts_de_ligne` et ses appelants) ; voir `montants_de_ligne_controles`.
pub fn montants_de_ligne(prices_include_vat: bool, l: &LigneAchat) -> MontantsLigne {
    montants_de_ligne_controles(prices_include_vat, l)
        .expect("ligne hors bornes : purchase_invoice_totals la refuse avant")
}

/// [`montants_de_ligne`] en arithmétique **contrôlée** (Story 111-1, #825) :
/// `None` si le net ou le brut d'une ligne ordinaire déborde `Decimal`. Le
/// produit `montant × taux` de la TVA attendue n'est pas contrôlé : l'appelant
/// borne le taux (0 à 100) et le montant de ligne avant.
fn montants_de_ligne_controles(prices_include_vat: bool, l: &LigneAchat) -> Option<MontantsLigne> {
    match l.forme {
        FormeLigneAchat::TvaSeule => Some(MontantsLigne {
            net: Decimal::ZERO,
            tva: l.montant,
            brut: l.montant,
        }),
        FormeLigneAchat::Acquisition => Some(MontantsLigne {
            net: l.montant,
            tva: Decimal::ZERO,
            brut: l.montant,
        }),
        FormeLigneAchat::Ordinaire => {
            let tva = l
                .tva_saisie
                .unwrap_or_else(|| tva_attendue_de_ligne(prices_include_vat, l.montant, l.taux));
            Some(if prices_include_vat {
                MontantsLigne {
                    net: l.montant.checked_sub(tva)?,
                    tva,
                    brut: l.montant,
                }
            } else {
                MontantsLigne {
                    net: l.montant,
                    tva,
                    brut: l.montant.checked_add(tva)?,
                }
            })
        }
    }
}

/// Les totaux d'une facture fournisseur — Story v017-4a (#849, AC-6,
/// C-v017-4-27), étendue par la Story 85-7a (AC-2) aux prix TVA comprise, à la
/// TVA facturée saisie et aux trois formes de ligne.
///
/// **La seule définition** du total d'une facture fournisseur : le brouillon
/// en tire `total_amount`, l'écriture d'achat ([`assembler_ecriture_achat`])
/// son crédit aux créanciers, la complétion d'un document son contrôle
/// `AMOUNT_MISMATCH`, la route son plafond de total (Story 111-1), l'écran 85-7b
/// son miroir. Un brouillon enregistré porte donc déjà le montant que sa
/// validation écrira.
///
/// La TVA se somme **par ligne** (facturée, jamais regroupée par taux : C-3-5 de
/// 85-3, C-7a-7). Précondition, tenue par la passe de forme de `kesh-db` : en
/// TTC, la TVA saisie d'une ligne ordinaire est inférieure à son brut.
///
/// Le net et le brut de chaque ligne, et les trois sommes, se font par
/// `checked_add` / `checked_sub` (Story 111-1, #825) : un débordement de
/// `Decimal` est [`CoreError::SupplierInvoiceTotalOutOfRange`], jamais une
/// panique. Le produit `montant × taux` de la TVA attendue d'une ligne n'est
/// **pas** contrôlé : l'appelant borne le taux (0 à 100) et le montant de ligne
/// avant.
///
/// # Exemples
///
/// ```
/// use rust_decimal_macros::dec;
/// use kesh_core::accounting::purchase::{FormeLigneAchat, LigneAchat, purchase_invoice_totals};
///
/// let l = |montant, taux| LigneAchat { forme: FormeLigneAchat::Ordinaire, montant, taux, tva_saisie: None };
/// let t = purchase_invoice_totals(false, &[l(dec!(100.05), dec!(8.1)), l(dec!(10), dec!(2.6))]).unwrap();
/// assert_eq!((t.net, t.tva, t.brut), (dec!(110.05), dec!(8.36), dec!(118.41)));
/// let t = purchase_invoice_totals(true, &[l(dec!(108.10), dec!(8.1))]).unwrap();
/// assert_eq!((t.net, t.tva, t.brut), (dec!(100.00), dec!(8.10), dec!(108.10)));
/// ```
pub fn purchase_invoice_totals(
    prices_include_vat: bool,
    lignes: &[LigneAchat],
) -> Result<TotauxAchat, CoreError> {
    let hors_bornes = || CoreError::SupplierInvoiceTotalOutOfRange;
    let mut t = TotauxAchat::default();
    for l in lignes {
        let m = montants_de_ligne_controles(prices_include_vat, l).ok_or_else(hors_bornes)?;
        t.net = t.net.checked_add(m.net).ok_or_else(hors_bornes)?;
        t.tva = t.tva.checked_add(m.tva).ok_or_else(hors_bornes)?;
        t.brut = t.brut.checked_add(m.brut).ok_or_else(hors_bornes)?;
        t.lignes.push(m);
    }
    Ok(t)
}

// ---------------------------------------------------------------------------
// Story 85-7a (AC-7 à AC-10, AC-15) — l'assembleur de l'écriture d'achat
// ---------------------------------------------------------------------------

/// La forme de l'écriture d'une facture fournisseur (AC-15), déduite du verdict
/// du prédicat partagé par [`forme_ecriture_achat`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormeEcritureAchat {
    /// Année servie : lignes codées (AC-7 à AC-9).
    Codee,
    /// L'écriture d'avant l'Epic 85 (AC-10) : charges, impôt préalable agrégé
    /// sans code, créanciers. `Some(raison)` pour une année non servie (la
    /// raison est transmise **sans être ouverte**, AC-10 (ii)), `None` pour une
    /// date non assujettie.
    Actuelle(Option<RaisonNonServi>),
    /// Story 86-4a (AC-16 à AC-18) — date en TDFN ou au taux forfaitaire,
    /// contre-prestations convenues : **aucun impôt préalable** (« die
    /// Ermittlung der Vorsteuer entfällt ») ; chaque ligne est une charge au
    /// brut, codée en rôle `base` si elle porte un code, sans ligne de TVA.
    Tdfn,
}

/// La forme d'écriture d'un verdict (AC-10, AC-15, C-7a-21) : un `match`
/// exhaustif, **sans bras `_`** — une variante neuve du verdict (86-4a :
/// `ServiParTdfn`) rougit ici à la compilation et y reçoit sa forme.
pub fn forme_ecriture_achat(service: ServiceDocumentsCodes) -> FormeEcritureAchat {
    match service {
        ServiceDocumentsCodes::Servi => FormeEcritureAchat::Codee,
        ServiceDocumentsCodes::ServiParTdfn => FormeEcritureAchat::Tdfn,
        ServiceDocumentsCodes::NonServi(raison) => FormeEcritureAchat::Actuelle(Some(raison)),
        ServiceDocumentsCodes::NonAssujetti => FormeEcritureAchat::Actuelle(None),
    }
}

/// Le code d'une ligne, tel que l'assembleur le lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeDeLigneAchat {
    pub id: i64,
    /// Part déductible du code, en pourcent.
    pub deductible_pct: Decimal,
    /// Le taux du code à la date de la pièce (`taux_du_code`), lu pour une
    /// acquisition seulement ; `None` sans taux (refus AC-8).
    pub taux_acquisition: Option<Decimal>,
}

/// Une ligne de la pièce, à assembler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneAAssembler {
    /// Position 1-based de la ligne de la pièce.
    pub position: usize,
    pub ligne: LigneAchat,
    pub compte_charge: i64,
    pub code: Option<CodeDeLigneAchat>,
    /// La base déclarée d'une ligne de TVA seule.
    pub base_declaree: Option<Decimal>,
}

/// Un compte de réglage de TVA : `None` si la colonne est nulle ; sinon son
/// identifiant et `true` s'il porte le rôle attendu (ou s'il n'est pas jugé ici
/// — compte introuvable ou archivé, que la garde des comptes désignés nomme).
pub type CompteDeReglage = Option<(i64, bool)>;

/// Les comptes de l'écriture d'achat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComptesAchat {
    pub creanciers: i64,
    /// Impôt préalable (`VatRecoverable`).
    pub impot_prealable: CompteDeReglage,
    /// TVA due (`VatPayable`), écrite par une acquisition seulement.
    pub tva_due: CompteDeReglage,
}

/// L'entrée de l'assembleur.
#[derive(Debug, Clone, Copy)]
pub struct EntreeAchat<'a> {
    pub forme: FormeEcritureAchat,
    pub prices_include_vat: bool,
    pub lignes: &'a [LigneAAssembler],
    pub comptes: ComptesAchat,
}

/// Les comptes de réglage qu'une écriture écrit (pour la garde à l'usage des
/// comptes désignés de `kesh-db`, AC-17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoleEcritAchat {
    Creanciers,
    ImpotPrealable,
    TvaDue,
}

/// Une ligne de l'écriture d'achat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneEcritureAchat {
    pub compte_id: i64,
    pub debit: Decimal,
    pub credit: Decimal,
    pub vat: Option<LineVat>,
}

/// Les parts d'une ligne (AC-16, réponse par ligne ; vecteurs de l'AC-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PartsLigneAchat {
    pub net: Decimal,
    pub tva: Decimal,
    pub brut: Decimal,
    /// Part déductible de la TVA (facturée, ou due d'une acquisition).
    pub deductible: Decimal,
    /// Part non déductible, portée à la charge de la ligne.
    pub non_deductible: Decimal,
    /// Impôt sur les acquisitions dû (AC-8).
    pub impot_acquisition: Decimal,
}

/// Ce que rend l'assembleur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssemblageAchat {
    pub lignes: Vec<LigneEcritureAchat>,
    pub roles: std::collections::BTreeSet<RoleEcritAchat>,
    pub parts: Vec<PartsLigneAchat>,
    /// Le total des créanciers : Σ brut ([`purchase_invoice_totals`]).
    pub total: Decimal,
}

/// Le compte de TVA que réclame un refus (AC-17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompteTvaAchat {
    ImpotPrealable,
    TvaDue,
}

/// Un refus de l'assembleur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusAchat {
    /// Le compte de TVA est absent ([`MotifCompteTva::NonConfigure`], `400
    /// CONFIGURATION_REQUIRED`) ou sans le rôle attendu
    /// ([`MotifCompteTva::MauvaisRole`], `400 SUPPLIER_VAT_ACCOUNT_INVALID`).
    CompteTva {
        compte: CompteTvaAchat,
        motif: MotifCompteTva,
    },
    /// Acquisition dont le code n'a pas de taux à la date (`400
    /// VAT_ACQUISITION_RATE_MISSING`, C-7a-17).
    TauxAcquisitionAbsent { position: usize, code_id: i64 },
    /// Écriture codée et ligne sans code : la validation l'a refusée avant
    /// (`VAT_CODE_REQUIRED`) — défaut structurel.
    LigneSansCode { position: usize },
    /// Le net, le brut ou une somme déborde `Decimal` (Story 111-1, #825 :
    /// `400 SUPPLIER_INVOICE_TOTAL_OUT_OF_RANGE`, jamais une panique). Le
    /// brouillon l'a refusé avant (son total vient de [`purchase_invoice_totals`]).
    TotalHorsBornes,
}

/// Le compte de TVA d'un réglage, ou le refus de l'AC-17. Absent →
/// `NonConfigure` ; sans le rôle attendu, en écriture codée → `MauvaisRole`.
/// L'écriture actuelle ne juge pas le rôle (comportement d'avant, AC-10).
fn compte_tva(
    reglage: CompteDeReglage,
    compte: CompteTvaAchat,
    juger_le_role: bool,
) -> Result<i64, RefusAchat> {
    let refus = |motif| RefusAchat::CompteTva { compte, motif };
    match reglage {
        None => Err(refus(MotifCompteTva::NonConfigure)),
        Some((_, false)) if juger_le_role => Err(refus(MotifCompteTva::MauvaisRole)),
        Some((id, _)) => Ok(id),
    }
}

/// Les parts d'une ligne (AC-7 à AC-10) — **la seule définition** du partage
/// déductible / non déductible, de la dette et de la déduction d'une
/// acquisition : l'assembleur et la réponse par ligne la lisent.
///
/// En écriture actuelle (AC-10), la TVA d'une ligne ordinaire est déduite
/// entière, une acquisition ou une TVA seule ne compte rien.
pub fn parts_de_ligne(
    forme: FormeEcritureAchat,
    prices_include_vat: bool,
    l: &LigneAAssembler,
) -> Result<PartsLigneAchat, RefusAchat> {
    let m = montants_de_ligne(prices_include_vat, &l.ligne);
    let mut p = PartsLigneAchat {
        net: m.net,
        tva: m.tva,
        brut: m.brut,
        ..PartsLigneAchat::default()
    };
    match forme {
        FormeEcritureAchat::Actuelle(_) => {
            if l.ligne.forme == FormeLigneAchat::Ordinaire {
                p.deductible = m.tva;
            }
        }
        // Story 86-4a (AC-16) : rien ne se déduit ; la TVA facturée entre dans la
        // charge (`net + non_deductible` = le brut), aucune dette d'acquisition
        // n'est écrite (elle se calcule au formulaire, Q-4-5).
        FormeEcritureAchat::Tdfn => {
            p.non_deductible = m.tva;
        }
        FormeEcritureAchat::Codee => {
            let code = l.code.ok_or(RefusAchat::LigneSansCode {
                position: l.position,
            })?;
            let a_scinder = match l.ligne.forme {
                FormeLigneAchat::Ordinaire | FormeLigneAchat::TvaSeule => m.tva,
                FormeLigneAchat::Acquisition => {
                    let taux = code
                        .taux_acquisition
                        .ok_or(RefusAchat::TauxAcquisitionAbsent {
                            position: l.position,
                            code_id: code.id,
                        })?;
                    p.impot_acquisition = super::vat::line_vat_amount(m.net, taux);
                    p.impot_acquisition
                }
            };
            let (deductible, non_deductible) = scinder_tva(a_scinder, code.deductible_pct);
            p.deductible = deductible;
            p.non_deductible = non_deductible;
        }
    }
    Ok(p)
}

/// Les comptes de TVA qu'une écriture écrira — `(impôt préalable, TVA due)` —
/// selon sa forme et les parts de ses lignes : **la seule définition**, lue par
/// l'assembleur et par [`controler_achat`]. Écriture actuelle : l'impôt
/// préalable si la TVA déduite est positive, jamais de TVA due ; écriture
/// codée : l'impôt préalable si une part déductible est positive, la TVA due si
/// un impôt sur les acquisitions l'est.
pub fn comptes_de_tva_ecrits(forme: FormeEcritureAchat, parts: &[PartsLigneAchat]) -> (bool, bool) {
    let prealable = parts.iter().any(|p| p.deductible > Decimal::ZERO);
    match forme {
        FormeEcritureAchat::Actuelle(_) => (prealable, false),
        FormeEcritureAchat::Tdfn => (false, false),
        FormeEcritureAchat::Codee => (
            prealable,
            parts.iter().any(|p| p.impot_acquisition > Decimal::ZERO),
        ),
    }
}

/// Story 85-7a (AC-6, revue de code P1, M1) — les refus **neufs** de
/// l'écriture d'achat, jugés sans rien écrire, **avant l'exercice** (comme le
/// rôle du compte de TVA due d'une facture client, 85-4a) : le taux d'une
/// acquisition (`TauxAcquisitionAbsent`) et le **rôle** des comptes de TVA que
/// l'écriture codée écrira (`MauvaisRole`). L'**absence** d'un compte n'est pas
/// jugée ici : elle garde sa place d'avant, à l'assemblage, après l'exercice
/// (`CONFIGURATION_REQUIRED`). Mêmes règles que l'assembleur, qui la rejoue,
/// **dans son ordre** (revue de code P2, LOW-1) : l'impôt préalable puis la
/// TVA due ; un compte écrit **absent** arrête le contrôle, si bien que le rôle
/// d'un compte suivant n'est pas jugé avant lui — l'absence garde la priorité
/// que lui donne l'assembleur.
pub fn controler_achat(
    forme: FormeEcritureAchat,
    prices_include_vat: bool,
    lignes: &[LigneAAssembler],
    impot_prealable: CompteDeReglage,
    tva_due: CompteDeReglage,
) -> Result<(), RefusAchat> {
    let mut parts = Vec::with_capacity(lignes.len());
    for l in lignes {
        parts.push(parts_de_ligne(forme, prices_include_vat, l)?);
    }
    if forme != FormeEcritureAchat::Codee {
        return Ok(());
    }
    let (prealable, due) = comptes_de_tva_ecrits(forme, &parts);
    for (ecrit, reglage, compte) in [
        (prealable, impot_prealable, CompteTvaAchat::ImpotPrealable),
        (due, tva_due, CompteTvaAchat::TvaDue),
    ] {
        if !ecrit {
            continue;
        }
        match reglage {
            // L'absence se juge à l'assemblage, après l'exercice : rien après elle.
            None => return Ok(()),
            Some((_, false)) => {
                return Err(RefusAchat::CompteTva {
                    compte,
                    motif: MotifCompteTva::MauvaisRole,
                });
            }
            Some((_, true)) => {}
        }
    }
    Ok(())
}

/// **L'**assembleur de l'écriture d'achat (AC-15) — seul écrivain : écriture
/// codée (AC-7 à AC-9) ou actuelle (AC-10). Pur : aucune lecture, aucune I/O.
///
/// **Écriture actuelle** (identique à celle d'avant l'Epic 85 pour une pièce
/// HT sans TVA saisie) : une charge au débit par ligne (le net ; le montant
/// facturé d'une acquisition ou d'une TVA seule), l'impôt préalable agrégé
/// sans code (omis s'il est nul), les créanciers au brut en dernière ligne.
///
/// **Écriture codée**, groupes numérotés de 1 à n dans l'ordre croissant des
/// identifiants de code (un code, un groupe), dans cet ordre :
/// 1. par ligne, dans l'ordre des positions : sa base au débit (rôle `base`,
///    sauf TVA seule) puis sa part non déductible, ligne ordinaire sans `vat` ;
/// 2. par groupe : la ligne `tax` au débit de l'impôt préalable pour la somme
///    des parts déductibles des lignes ordinaires et d'acquisition, puis une
///    ligne `tax` par ligne de TVA seule (part déductible, base déclarée) ;
/// 3. les créanciers au crédit (brut) — **première ligne au crédit** (AC-16) ;
/// 4. par groupe d'acquisition : la ligne `tax` au crédit de la TVA due.
///
/// Une part nulle n'est jamais écrite (`chk_jel_debit_credit_exclusive`).
pub fn assembler_ecriture_achat(e: EntreeAchat<'_>) -> Result<AssemblageAchat, RefusAchat> {
    use std::collections::{BTreeMap, BTreeSet};

    let lignes_achat: Vec<LigneAchat> = e.lignes.iter().map(|l| l.ligne).collect();
    let totaux = purchase_invoice_totals(e.prices_include_vat, &lignes_achat)
        .map_err(|_| RefusAchat::TotalHorsBornes)?;
    let mut parts = Vec::with_capacity(e.lignes.len());
    for l in e.lignes {
        parts.push(parts_de_ligne(e.forme, e.prices_include_vat, l)?);
    }
    let (a_deduire, a_devoir) = comptes_de_tva_ecrits(e.forme, &parts);
    let mut roles = BTreeSet::from([RoleEcritAchat::Creanciers]);
    let mut sortie: Vec<LigneEcritureAchat> = Vec::new();
    let debit = |compte_id, montant, vat| LigneEcritureAchat {
        compte_id,
        debit: montant,
        credit: Decimal::ZERO,
        vat,
    };
    let credit = |compte_id, montant, vat| LigneEcritureAchat {
        compte_id,
        debit: Decimal::ZERO,
        credit: montant,
        vat,
    };
    match e.forme {
        FormeEcritureAchat::Actuelle(_) => {
            for (l, p) in e.lignes.iter().zip(&parts) {
                let charge = match l.ligne.forme {
                    FormeLigneAchat::Ordinaire => p.net,
                    FormeLigneAchat::Acquisition | FormeLigneAchat::TvaSeule => p.brut,
                };
                sortie.push(debit(l.compte_charge, charge, None));
            }
            let tva: Decimal = parts.iter().map(|p| p.deductible).sum();
            if a_deduire {
                let compte = compte_tva(
                    e.comptes.impot_prealable,
                    CompteTvaAchat::ImpotPrealable,
                    false,
                )?;
                roles.insert(RoleEcritAchat::ImpotPrealable);
                sortie.push(debit(compte, tva, None));
            }
            sortie.push(credit(e.comptes.creanciers, totaux.brut, None));
        }
        FormeEcritureAchat::Tdfn => {
            // Story 86-4a (AC-16 à AC-18) : une charge au brut par ligne, codée
            // en rôle `base` si la ligne porte un code (contrôlée ensuite par
            // `create_in_tx`, rang 4 compris), aucune ligne de TVA ; puis les
            // créanciers. Aucun compte de TVA n'est requis.
            let groupes = groupes_des_codes(e.lignes.iter().filter_map(|l| l.code.map(|c| c.id)));
            for (l, p) in e.lignes.iter().zip(&parts) {
                let charge = p.net + p.non_deductible;
                if charge > Decimal::ZERO {
                    let vat = l.code.map(|c| LineVat {
                        code_id: c.id,
                        role: VatLineRole::Base,
                        group: groupes.get(&c.id).copied().unwrap_or(0),
                        base_amount: None,
                        activity_id: None,
                    });
                    sortie.push(debit(l.compte_charge, charge, vat));
                }
            }
            sortie.push(credit(e.comptes.creanciers, totaux.brut, None));
        }
        FormeEcritureAchat::Codee => {
            let groupes = groupes_des_codes(e.lignes.iter().filter_map(|l| l.code.map(|c| c.id)));
            let codes: BTreeSet<i64> = groupes.keys().copied().collect();
            let groupe_de = |id: i64| -> i16 { groupes.get(&id).copied().unwrap_or(0) };
            let vat = |id: i64, role, base_amount| {
                Some(LineVat {
                    code_id: id,
                    role,
                    group: groupe_de(id),
                    base_amount,
                    activity_id: None,
                })
            };
            let mut deductibles: BTreeMap<i64, Decimal> = BTreeMap::new();
            let mut dues: BTreeMap<i64, Decimal> = BTreeMap::new();
            let mut tva_seules: Vec<(i64, Decimal, Option<Decimal>)> = Vec::new();
            // (1) Bases et parts non déductibles, ligne par ligne.
            for (l, p) in e.lignes.iter().zip(&parts) {
                let code = l.code.ok_or(RefusAchat::LigneSansCode {
                    position: l.position,
                })?;
                match l.ligne.forme {
                    FormeLigneAchat::Ordinaire | FormeLigneAchat::Acquisition => {
                        if p.net > Decimal::ZERO {
                            sortie.push(debit(
                                l.compte_charge,
                                p.net,
                                vat(code.id, VatLineRole::Base, None),
                            ));
                        }
                        *deductibles.entry(code.id).or_default() += p.deductible;
                        if l.ligne.forme == FormeLigneAchat::Acquisition {
                            *dues.entry(code.id).or_default() += p.impot_acquisition;
                        }
                    }
                    FormeLigneAchat::TvaSeule => {
                        tva_seules.push((code.id, p.deductible, l.base_declaree));
                    }
                }
                if p.non_deductible > Decimal::ZERO {
                    sortie.push(debit(l.compte_charge, p.non_deductible, None));
                }
            }
            // (2) Impôt préalable, groupe par groupe.
            let prealable = if a_deduire {
                roles.insert(RoleEcritAchat::ImpotPrealable);
                Some(compte_tva(
                    e.comptes.impot_prealable,
                    CompteTvaAchat::ImpotPrealable,
                    true,
                )?)
            } else {
                None
            };
            let due = if a_devoir {
                roles.insert(RoleEcritAchat::TvaDue);
                Some(compte_tva(e.comptes.tva_due, CompteTvaAchat::TvaDue, true)?)
            } else {
                None
            };
            if let Some(compte) = prealable {
                for code in &codes {
                    if let Some(m) = deductibles.get(code).filter(|m| **m > Decimal::ZERO) {
                        sortie.push(debit(compte, *m, vat(*code, VatLineRole::Tax, None)));
                    }
                    for (c, m, base) in tva_seules.iter().filter(|(c, _, _)| c == code) {
                        if *m > Decimal::ZERO {
                            sortie.push(debit(compte, *m, vat(*c, VatLineRole::Tax, *base)));
                        }
                    }
                }
            }
            // (3) Les créanciers, première ligne au crédit.
            sortie.push(credit(e.comptes.creanciers, totaux.brut, None));
            // (4) La TVA due des acquisitions.
            if let Some(compte) = due {
                for (code, m) in &dues {
                    if *m > Decimal::ZERO {
                        sortie.push(credit(compte, *m, vat(*code, VatLineRole::Tax, None)));
                    }
                }
            }
        }
    }
    Ok(AssemblageAchat {
        lignes: sortie,
        roles,
        parts,
        total: totaux.brut,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::CoreError;
    use rust_decimal_macros::dec;

    /// Les totaux d'avant la 85-7a : `(ht, tva, ttc)` de lignes ordinaires HT
    /// sans TVA saisie ; `Err` au débordement (Story 111-1, #825).
    fn ht(lines: &[(Decimal, Decimal)]) -> Result<(Decimal, Decimal, Decimal), CoreError> {
        let lignes: Vec<LigneAchat> = lines
            .iter()
            .map(|(montant, taux)| LigneAchat {
                forme: FormeLigneAchat::Ordinaire,
                montant: *montant,
                taux: *taux,
                tva_saisie: None,
            })
            .collect();
        purchase_invoice_totals(false, &lignes).map(|t| (t.net, t.tva, t.brut))
    }

    /// AC-6 (c) — TVA nulle : TTC = HT, TVA zéro.
    #[test]
    fn totals_without_vat() {
        assert_eq!(
            ht(&[(dec!(100), dec!(0)), (dec!(0.05), dec!(0))]),
            Ok((dec!(100.05), dec!(0), dec!(100.05)))
        );
    }

    /// AC-6 (c) — plusieurs taux, TVA arrondie par ligne : 100.05 × 8.1 % =
    /// 8.10405 → 8.10 ; 10 × 2.6 % = 0.26 ; 33.33 × 8.1 % = 2.69973 → 2.70.
    #[test]
    fn totals_round_vat_per_line() {
        let (ht, tva, ttc) = ht(&[
            (dec!(100.05), dec!(8.1)),
            (dec!(10.00), dec!(2.6)),
            (dec!(33.33), dec!(8.1)),
        ])
        .unwrap();
        assert_eq!(ht, dec!(143.38));
        assert_eq!(tva, dec!(11.06));
        assert_eq!(ttc, dec!(154.44));
        assert_eq!(ttc, ht + tva);
    }

    /// L'arrondi par ligne se distingue de l'arrondi de la base agrégée : deux
    /// lignes de 0.10 à 7.7 % font 0.01 chacune (0.0077 → 0.01), donc 0.02 ;
    /// la base agrégée, 0.20 × 7.7 % = 0.0154 → 0.02 ; trois lignes, 0.03 contre
    /// 0.30 × 7.7 % = 0.0231 → 0.02.
    #[test]
    fn totals_are_not_rounded_on_the_aggregate_base() {
        let (_, tva, _) = ht(&[
            (dec!(0.10), dec!(7.7)),
            (dec!(0.10), dec!(7.7)),
            (dec!(0.10), dec!(7.7)),
        ])
        .unwrap();
        assert_eq!(tva, dec!(0.03));
    }

    /// Aucune ligne : tout à zéro (une facture sans ligne est refusée avant).
    #[test]
    fn totals_of_nothing() {
        assert_eq!(ht(&[]), Ok((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO)));
    }

    fn refus(q: Decimal, p: Decimal) -> Decimal {
        match purchase_line_total(q, p).expect_err("la ligne doit être refusée") {
            LineNotInCentimes::NotInCentimes { line_total } => line_total,
            autre => panic!("NotInCentimes attendu : {autre:?}"),
        }
    }

    #[test]
    fn une_ligne_au_centime_est_admise() {
        assert_eq!(purchase_line_total(dec!(1), dec!(12.50)), Ok(dec!(12.50)));
    }

    #[test]
    fn un_produit_a_quatre_decimales_est_refuse() {
        assert_eq!(refus(dec!(3), dec!(33.3333)), dec!(99.9999));
    }

    #[test]
    fn un_prix_a_trois_decimales_dont_le_produit_est_au_centime_est_admis() {
        assert_eq!(purchase_line_total(dec!(2), dec!(0.125)), Ok(dec!(0.25)));
    }

    #[test]
    fn une_quantite_decimale_dont_le_produit_n_est_pas_au_centime_est_refusee() {
        assert_eq!(refus(dec!(1.5), dec!(3.333)), dec!(4.9995));
    }

    /// Tue M1 : sans `normalize()`, `10.0000` a l'échelle 4 et serait refusé.
    #[test]
    fn l_echelle_se_juge_apres_normalisation() {
        let total = purchase_line_total(dec!(4), dec!(2.5000)).expect("10.0000 est au centime");
        assert_eq!(total, dec!(10));
    }

    #[test]
    fn de_petits_facteurs_au_centime_sont_admis() {
        assert_eq!(purchase_line_total(dec!(0.1), dec!(0.1)), Ok(dec!(0.01)));
        assert_eq!(purchase_line_total(dec!(0.3), dec!(0.1)), Ok(dec!(0.03)));
    }

    /// Le produit refusé est rendu normalisé : `4.9995`, jamais `4.999500`.
    #[test]
    fn le_produit_refuse_est_normalise() {
        let total = refus(dec!(1.50), dec!(3.3330));
        assert_eq!(total.to_string(), "4.9995");
    }

    /// Story 111-1 (#825, AC3) — un produit non représentable est une erreur, non
    /// une panique (mutation M3).
    #[test]
    fn un_produit_non_representable_est_refuse() {
        assert_eq!(
            purchase_line_total(Decimal::MAX, Decimal::MAX),
            Err(LineNotInCentimes::OutOfRange)
        );
        assert_eq!(
            purchase_line_total(Decimal::MAX, dec!(2)),
            Err(LineNotInCentimes::OutOfRange)
        );
    }

    /// Story 111-1 (AC7, M8) — `Σ HT` déborde alors que chaque ligne tient.
    #[test]
    fn le_total_ht_qui_deborde_est_une_erreur() {
        let cinq = dec!(50000000000000000000000000000);
        assert_eq!(
            ht(&[(cinq, dec!(0)), (cinq, dec!(0))]),
            Err(CoreError::SupplierInvoiceTotalOutOfRange)
        );
    }

    /// Story 111-1 (AC7, M8bis) — `Σ TVA` déborde alors que `Σ HT` tient : mille
    /// lignes de HT 10^22 au taux 10^6 (TVA 10^26 chacune, `Σ TVA` 10^29).
    /// Test d'unité seulement : la route borne le taux à 100.
    #[test]
    fn le_total_tva_qui_deborde_est_une_erreur() {
        let ligne = (dec!(10000000000000000000000), dec!(1000000));
        let lignes = vec![ligne; 1000];
        assert_eq!(ht(&lignes), Err(CoreError::SupplierInvoiceTotalOutOfRange));
    }

    /// Story 111-1 (AC7, M16) — HT et TVA tiennent chacun, leur somme déborde :
    /// 7,9·10^28 + 7,9·10^26 > 7,9228·10^28. Test d'unité seulement.
    #[test]
    fn le_ttc_qui_deborde_alors_que_ht_et_tva_tiennent_est_une_erreur() {
        assert_eq!(
            ht(&[(dec!(79000000000000000000000000000), dec!(1))]),
            Err(CoreError::SupplierInvoiceTotalOutOfRange)
        );
    }
}
