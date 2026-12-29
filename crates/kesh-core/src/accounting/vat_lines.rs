//! Lignes d'écriture codées TVA (Story tva1-4a, #396) — types purs, sans I/O.
//!
//! Une ligne d'écriture peut porter un code TVA, son **rôle** (base ou TVA, et
//! leurs variantes différées du mode « contre-prestations reçues »), le
//! **groupe** qui lie une ligne de TVA à sa base dans l'écriture, et, pour une
//! ligne de TVA sans base dans l'écriture, la **base déclarée** (CHF, positive ;
//! le sens vient du côté de la ligne).
//!
//! `kesh-db` réutilise ces types sans copie (la colonne `vat_role` se lit en
//! `Option<String>` et se lie par [`VatLineRole::as_str`]).
//!
//! **Story tva1-4b** y ajoute les fonctions pures de fond, **réemployables** par
//! toute route qui code des lignes (choix C-0-6 : l'Epic 82 les appelle par ces
//! noms) :
//!
//! - [`proposer_code`] — le code proposé pour une ligne (saisi, article, défaut
//!   du compte, son équivalent pour la méthode en vigueur) ;
//! - [`controler_lignes`] — les dix refus d'une écriture codée ([`CodeRefusTva`],
//!   dans l'ordre de l'AC-4) puis ses avertissements base × taux
//!   ([`AvertissementTva`]) ;
//! - [`scinder_tva`] — la part déductible et la part non déductible d'une TVA ;
//! - [`tva_attendue`] — l'attendu de l'avertissement (base × taux, part
//!   déductible pour un compte d'impôt préalable) ;
//! - [`tolerance_tva`] — sa tolérance, un centime par ligne de base (Story
//!   82-4a : partagée avec l'appariement des lignes de TVA).
//!
//! Ils ne lisent rien : le réglage de la date, les codes et les taux leur sont
//! donnés par l'appelant (`kesh-db`, dans la transaction de l'écriture).

use std::collections::{BTreeMap, HashMap, HashSet};

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat::line_vat_amount;
use crate::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use crate::accounting::vat_settings::{MotifNonAssujetti, StatutTva};
use crate::chart_of_accounts::{AccountRole, AccountType};

#[path = "vat_lines_documents.rs"]
mod documents;
pub use documents::*;

/// Rôle TVA d'une ligne d'écriture. Les quatre valeurs sont déclarées dès
/// TVA-1 (principe 7 de la conception) ; les deux différées servent le mode
/// « contre-prestations reçues » (TVA-7) : Kesh seul les écrit, à la validation
/// des pièces d'une année en reçu (Story 87-1a) ; la saisie les refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VatLineRole {
    /// Ligne de base (chiffre d'affaires ou charge soumis à la TVA).
    Base,
    /// Ligne de TVA (TVA due ou impôt préalable).
    Tax,
    /// Ligne de base, mode « contre-prestations reçues ».
    BaseDeferred,
    /// Ligne de TVA, mode « contre-prestations reçues ».
    TaxDeferred,
}

impl VatLineRole {
    /// Les quatre rôles, dans l'ordre de déclaration.
    pub const ALL: [VatLineRole; 4] =
        [Self::Base, Self::Tax, Self::BaseDeferred, Self::TaxDeferred];

    /// La valeur stockée en base et échangée par l'API (`base`, `tax`,
    /// `base_deferred`, `tax_deferred`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Tax => "tax",
            Self::BaseDeferred => "base_deferred",
            Self::TaxDeferred => "tax_deferred",
        }
    }

    /// `true` pour un rôle de ligne de TVA (`tax`, `tax_deferred`) — seul
    /// rôle qui admet une base déclarée.
    pub fn is_tax(&self) -> bool {
        matches!(self, Self::Tax | Self::TaxDeferred)
    }

    /// `true` pour un rôle du mode « contre-prestations reçues ».
    pub fn is_deferred(&self) -> bool {
        matches!(self, Self::BaseDeferred | Self::TaxDeferred)
    }
}

impl std::str::FromStr for VatLineRole {
    type Err = String;
    /// Lecture **à l'octet** : `Tax` ou `BASE` sont refusés, comme par la
    /// contrainte `chk_jel_vat_role`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .find(|r| r.as_str() == s)
            .copied()
            .ok_or_else(|| format!("VatLineRole inconnu : {s}"))
    }
}

/// Attributs TVA d'une ligne d'écriture. Absent (`None` au champ de la ligne) =
/// ligne sans TVA, qui se comporte exactement comme avant la Story tva1-4a.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineVat {
    /// Le code TVA (`vat_codes.id`).
    pub code_id: i64,
    /// Le rôle de la ligne.
    pub role: VatLineRole,
    /// Le groupe, propre à l'écriture, qui lie une ligne de TVA à sa base
    /// (1 à 999, contrôlé par l'API et par `chk_jel_vat_group`).
    pub group: i16,
    /// Base déclarée d'une ligne de TVA sans base dans l'écriture (CHF,
    /// positive) ; `None` sinon.
    pub base_amount: Option<Decimal>,
    /// Story 86-3b (AC-2) — l'activité d'une ligne d'exportation (TDFN, taux
    /// forfaitaire : ligne `base` d'une vente au chiffre 220) ; `None` = non
    /// ventilée, et toujours `None` hors de ce cas
    /// ([`controler_activites_d_exportation`]). Les chemins automatiques
    /// (documents, règlements, avoirs, recodage, assistant, diminutions) posent
    /// `None` ; la contre-passation recopie la ligne, activité comprise. **Sans
    /// `Default`** : chaque construction dit ce qu'elle pose. Absente du JSON
    /// quand elle n'est pas posée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_id: Option<i64>,
}

// ---------------------------------------------------------------------------
// Story tva1-4b — codes lus, proposition, contrôles, scission
// ---------------------------------------------------------------------------

/// Ce que les contrôles et la proposition lisent d'un code TVA, construit par le
/// dépôt depuis `VatCode` (`kind()`, `methods()`, `juridiction()`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeLu {
    /// Le genre du code.
    pub kind: VatCodeKind,
    /// La juridiction du code (Story 81-1c, AC-7) : `CH` pour le décompte
    /// suisse ; une autre juridiction n'existe aujourd'hui qu'en fixture.
    pub jurisdiction: Juridiction,
    /// La catégorie de taux (`vat_rates.category`), `None` pour un code sans taux.
    pub rate_category: Option<String>,
    /// Les méthodes pour lesquelles le code est valide.
    pub methods: MethodSet,
    /// `false` pour un code désactivé.
    pub active: bool,
    /// Part déductible de l'impôt préalable, en pourcent (100 = tout).
    pub deductible_pct: Decimal,
    /// Le chiffre posé du code (`VatCode::form_box_u16`, seule conversion),
    /// `None` sans chiffre. Pour une acquisition, le chiffre de sa **déduction**
    /// (Story 83-4a, AC-11, C-4a-5 : lu par la proposition et le formulaire).
    pub form_box: Option<u16>,
    /// Story 85-6b1 (AC-1) — l'attribut « autoliquidation par le preneur » :
    /// lu par la proposition de la case de la facture et ses avertissements.
    pub reverse_charge: bool,
}

impl CodeLu {
    /// `true` pour un code **imposable ou d'impôt préalable** (rang 3 de l'AC-4,
    /// C-4-16) : une vente avec catégorie de taux, un achat, une acquisition, une
    /// correction. Un tel code n'a pas de sens à une date non assujettie ; un
    /// code hors champ (`outside`) ou une vente sans catégorie (220, 230…) en a,
    /// comme, depuis la Story 85-7a (C-0-17), l'achat **sans impôt préalable**
    /// (genre `purchase` sans catégorie, hors champ : aucune TVA à déduire).
    ///
    /// **Faux pour un code d'une autre juridiction que `CH`** (Story 81-1c,
    /// AC-7.2, Q-1c-5) : l'assujettissement **suisse** ne juge pas un code
    /// étranger ; son inscription étrangère le jugera quand les codes étrangers
    /// existeront.
    pub fn exige_l_assujettissement(&self) -> bool {
        if !self.jurisdiction.est_suisse() {
            return false;
        }
        match self.kind {
            VatCodeKind::Sale => self.rate_category.is_some(),
            // La règle de l'achat sans impôt préalable, écrite une fois (revue
            // de code P3, LOW-3).
            VatCodeKind::Purchase => !est_sans_impot_prealable(self),
            VatCodeKind::Acquisition | VatCodeKind::Correction => true,
            VatCodeKind::Outside => false,
        }
    }
}

/// Story 85-8a1 (AC-1, AC-4, AC-6) — **le** prédicat « code d'achat » : genre
/// `purchase` ou `acquisition`, lu par le genre, jamais par un nom ; le genre
/// `correction` en est exclu (C-8a1-4 : une correction de l'impôt préalable peut
/// légitimement s'appuyer sur un produit). Lu par trois sites, une seule
/// définition : l'avertissement de [`controler_lignes`]
/// (`VAT_PURCHASE_CODE_ON_REVENUE`), celui du formulaire
/// (`VAT_FORM_PURCHASE_CODE_ON_REVENUE`) et le repli d'une diminution (avoir,
/// solde) qui ne recopie jamais un tel code.
pub fn est_code_d_achat(c: &CodeLu) -> bool {
    matches!(c.kind, VatCodeKind::Purchase | VatCodeKind::Acquisition)
}

/// D'où vient un code proposé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceProposition {
    /// Le code saisi sur la ligne.
    Saisi,
    /// Le code de l'article (documents, dès TVA-5).
    Article,
    /// Le code par défaut du compte.
    Compte,
    /// L'équivalent du défaut du compte pour la méthode en vigueur.
    Equivalence,
}

impl SourceProposition {
    /// Représentation JSON (`source` de `GET /vat-codes/proposal`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Saisi => "entered",
            Self::Article => "article",
            Self::Compte => "account",
            Self::Equivalence => "equivalence",
        }
    }
}

/// Le code proposé et sa source ; les deux `None` = aucune proposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proposition {
    pub code_id: Option<i64>,
    pub source: Option<SourceProposition>,
    /// Story 83-4a (AC-15) — le code d'acquisition de la même famille que le
    /// code proposé (même chiffre de déduction, même catégorie), mis en tête du
    /// groupe des acquisitions par l'écran ; jamais sélectionné d'office.
    pub acquisition: Option<i64>,
}

impl Proposition {
    /// Aucune proposition.
    pub const AUCUNE: Proposition = Proposition {
        code_id: None,
        source: None,
        acquisition: None,
    };
}

/// Ce dont la proposition a besoin, lu par l'appelant.
#[derive(Debug, Clone, Copy)]
pub struct EntreeProposition<'a> {
    /// Le code saisi sur la ligne.
    pub saisi: Option<i64>,
    /// Le code de l'article (Story 85-4a, AC-4) : son identifiant et ce qu'on en
    /// lit, comme `defaut`. `None` hors des documents.
    pub article: Option<(i64, &'a CodeLu)>,
    /// Story 85-4a (AC-4, C-4a-9, C-0-15) — les équivalences du code de
    /// l'article, comme `equivalences` porte celles du défaut du compte.
    pub equivalences_article: &'a [(VatMethod, i64, CodeLu)],
    /// Le défaut du compte : son identifiant et ce qu'on en lit.
    pub defaut: Option<(i64, &'a CodeLu)>,
    /// Les équivalences du défaut : méthode, code cible, et ce qu'on lit du
    /// code cible.
    pub equivalences: &'a [(VatMethod, i64, CodeLu)],
    /// Story 83-4a (AC-15) — les codes d'acquisition de la société : identifiant,
    /// code court (départage), et ce qu'on en lit.
    pub acquisitions: &'a [(i64, String, CodeLu)],
    /// Le statut TVA de la société à la date.
    pub statut: &'a StatutTva,
    /// Story 85-4a (AC-4, C-4a-19) — le genre du document : `Some(Vente)` filtre
    /// les rangs article, compte et équivalence par le contrôle de genre
    /// ([`code_de_vente_admis`]) ; `None` pour les écritures, la contrepartie, le
    /// rapprochement et le recodage (aucun contrôle de genre). La règle de méthode
    /// ([`offert_a_la_methode`]) ne dépend pas de ce champ : elle vaut pour toute
    /// proposition à une date assujettie (Story 85-8a2, AC-6).
    pub genre_de_document: Option<GenreDeDocument>,
    /// Story 86-3 (AC-3b, C-3-33) — les identifiants, parmi les codes lus
    /// (article, défaut, équivalences), de ceux qui portent une **activité**
    /// (`vat_codes.activity_id` posé ; `CodeLu` ne la porte pas, C-3-1). Lu par
    /// [`vente_offerte_a_la_methode`] : en TDFN ou au taux forfaitaire, une vente
    /// imposable sans activité n'est pas proposée.
    pub codes_a_activite: &'a [i64],
}

/// Le code proposé pour une ligne (AC-2, conception § 1.3) : le saisi l'emporte ;
/// sinon l'article ; sinon le défaut du compte **s'il est actif et valide pour la
/// méthode** en vigueur à la date ; sinon son équivalent actif et valide pour
/// cette méthode ; sinon rien. Société **non assujettie** à la date : le défaut
/// n'est proposé que s'il est actif et admis hors assujettissement
/// ([`CodeLu::exige_l_assujettissement`] faux), jamais son équivalent. La
/// proposition ne propose donc jamais un code que les rangs 1 à 4 de
/// [`controler_lignes`] refuseraient (C-4b-v1-3) — hors code saisi ou
/// d'article, rendus tels quels ; les rangs 5 à 10 tiennent à la ligne et à
/// l'écriture, non au code, et ne se prévoient pas ici.
///
/// Story 83-4a (AC-15, C-4a-2) — au rang « compte » ou « équivalence », société
/// assujettie, quand le code proposé est un code `purchase` `CH`, la proposition
/// porte aussi ([`Proposition::acquisition`]) le code d'acquisition actif, `CH`,
/// valide pour la méthode, dont le chiffre de déduction
/// ([`chiffre_de_deduction`](crate::accounting::vat_chiffres::chiffre_de_deduction))
/// égale le chiffre du code proposé et de même catégorie ; le plus petit par code
/// court s'il y en a plusieurs. La règle ne lit que genre, chiffre, catégorie,
/// juridiction et méthode, jamais un nom.
///
/// Story 85-4a (AC-4, C-4a-9, C-4a-19, C-0-15) — **le rang « article » est
/// filtré comme le défaut du compte** : proposé s'il est actif et valide pour la
/// méthode (société assujettie) ou admis hors assujettissement (non assujettie) ;
/// sinon, société assujettie seulement, remplacé par son équivalent pour la
/// méthode (source `article`) ; sinon sauté. Avec `genre_de_document`, les rangs
/// article (et son équivalent), compte et équivalence sautent un code qui ne
/// passe pas le contrôle de genre ; un code d'article refusé au genre est sauté
/// **sans** chercher d'équivalent. Le code **saisi** reste rendu tel quel.
///
/// Story 85-8a2 (AC-6, C-8a2-2, C-8a2-3) — à une date assujettie, les rangs
/// « compte » et « équivalence » appliquent **la** règle de méthode
/// ([`offert_a_la_methode`]) à toute proposition, avec ou sans genre de
/// document : le code « sans impôt préalable » n'est proposé qu'en méthode
/// effective. Hors assujettissement, rien ne change (il y reste proposé).
///
/// Story 86-3 (AC-3b, C-3-33) — à une date assujettie, les rangs « article »
/// (l'article et ses équivalents), « compte » et « équivalence » appliquent
/// aussi [`vente_offerte_a_la_methode`] : en TDFN ou au taux forfaitaire, ni une
/// vente imposable sans activité, ni une vente à option (chiffre 205) ne sont
/// proposées ; l'article ou le défaut écarté cède à son équivalent pour la
/// méthode. Le code saisi reste rendu tel quel.
pub fn proposer_code(entree: EntreeProposition<'_>) -> Proposition {
    let propose = |id: i64, source| Proposition {
        code_id: Some(id),
        source: Some(source),
        acquisition: None,
    };
    if let Some(id) = entree.saisi {
        return propose(id, SourceProposition::Saisi);
    }
    let admis = |c: &CodeLu| entree.genre_de_document.is_none_or(|g| g.admet(c));
    if let Some((id, article)) = entree.article
        && admis(article)
    {
        match entree.statut {
            StatutTva::NonAssujetti { .. } => {
                if article.active && !article.exige_l_assujettissement() {
                    return propose(id, SourceProposition::Article);
                }
            }
            StatutTva::Assujetti { reglage, .. } => {
                let methode = reglage.method;
                let vente_offerte = |cid: i64, c: &CodeLu| {
                    vente_offerte_a_la_methode(c, entree.codes_a_activite.contains(&cid), methode)
                };
                if article.active && article.methods.contains(methode) && vente_offerte(id, article)
                {
                    return propose(id, SourceProposition::Article);
                }
                if let Some((eid, _)) =
                    equivalent_pour_la_methode(entree.equivalences_article, methode, |cid, c| {
                        admis(c) && vente_offerte(cid, c)
                    })
                {
                    return propose(eid, SourceProposition::Article);
                }
            }
        }
    }
    let Some((defaut_id, defaut)) = entree.defaut else {
        return Proposition::AUCUNE;
    };
    match entree.statut {
        StatutTva::NonAssujetti { .. } => {
            if defaut.active && !defaut.exige_l_assujettissement() && admis(defaut) {
                propose(defaut_id, SourceProposition::Compte)
            } else {
                Proposition::AUCUNE
            }
        }
        StatutTva::Assujetti { reglage, .. } => {
            let methode = reglage.method;
            // Story 85-7b (revue de code P3, MEDIUM-1), Story 85-8a2 (AC-6, C-8a2-2) : à
            // une date assujettie, **toute** proposition suit la règle de méthode
            // (`offert_a_la_methode`), quel que soit le genre du document — avec ou sans
            // genre ; le contrôle de genre s'y ajoute quand le document en a un.
            // Story 86-3 (AC-3b) : et la règle de la vente imposable sans activité et
            // de l'option (`vente_offerte_a_la_methode`).
            let admis = |cid: i64, c: &CodeLu| {
                entree.genre_de_document.is_none_or(|g| g.admet(c))
                    && offert_a_la_methode(c, methode)
                    && vente_offerte_a_la_methode(
                        c,
                        entree.codes_a_activite.contains(&cid),
                        methode,
                    )
            };
            let avec_famille = |id: i64, source, propose_lu: &CodeLu| Proposition {
                acquisition: acquisition_de_la_famille(propose_lu, entree.acquisitions, methode),
                ..propose(id, source)
            };
            if defaut.active && defaut.methods.contains(methode) && admis(defaut_id, defaut) {
                return avec_famille(defaut_id, SourceProposition::Compte, defaut);
            }
            equivalent_pour_la_methode(entree.equivalences, methode, admis)
                .map_or(Proposition::AUCUNE, |(id, cible)| {
                    avec_famille(id, SourceProposition::Equivalence, cible)
                })
        }
    }
}

/// Le code d'acquisition de la famille d'un code d'achat proposé (AC-15) ;
/// `None` si le code proposé n'est pas un achat `CH` à chiffre.
fn acquisition_de_la_famille(
    propose: &CodeLu,
    acquisitions: &[(i64, String, CodeLu)],
    methode: VatMethod,
) -> Option<i64> {
    use crate::accounting::vat_chiffres::chiffre_de_deduction;
    if propose.kind != VatCodeKind::Purchase || !propose.jurisdiction.est_suisse() {
        return None;
    }
    let chiffre = propose.form_box?;
    acquisitions
        .iter()
        .filter(|(_, _, a)| {
            a.kind == VatCodeKind::Acquisition
                && a.active
                && a.jurisdiction.est_suisse()
                && a.methods.contains(methode)
                && a.rate_category == propose.rate_category
                && chiffre_de_deduction(a.kind, a.form_box) == Some(chiffre)
        })
        .min_by(|(_, x, _), (_, y, _)| x.cmp(y))
        .map(|(id, _, _)| *id)
}

/// Le motif d'un refus de fond d'une ligne codée (AC-4), dans l'ordre des rangs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CodeRefusTva {
    /// Rang 1 — code inconnu ou d'une autre société.
    CodeNotFound,
    /// Rang 2 — code inactif (sauf, au `PUT`, s'il était déjà porté).
    CodeInactive,
    /// Rang 3 — date non assujettie et code imposable ou d'impôt préalable.
    NotRegistered,
    /// Rang 4 — code non valide pour la méthode de l'année.
    NotValidForMethod,
    /// Rang 5 — ligne de TVA en TDFN ou en taux forfaitaire.
    TaxLineNotAllowed,
    /// Rang 6 — ligne de TVA hors compte de TVA.
    TaxLineNotOnVatAccount,
    /// Rang 6 bis (Story 81-1c, AC-7.6) — ligne de TVA sur un compte de TVA de
    /// l'autre juridiction (code `CH` sur un compte de TVA étrangère, code
    /// étranger sur un compte de TVA suisse ou différé).
    TaxLineJurisdictionMismatch,
    /// Rang 7 — ligne de base sur un compte de TVA.
    BaseLineOnVatAccount,
    /// Rang 8 — code de vente au débit d'une charge.
    SaleCodeOnExpenseDebit,
    /// Rang 9 — deux codes dans un même groupe.
    GroupMixedCodes,
    /// Rang 10 — ligne de TVA sans base dans un groupe sans ligne de base.
    TaxLineWithoutBase,
    /// Story 86-3b (AC-3) — après les rangs 1 à 10 : une activité posée sur une
    /// ligne qui n'est pas la ligne `base` d'une vente au chiffre des
    /// prestations exonérées d'une année en TDFN ou au taux forfaitaire
    /// ([`controler_activites_d_exportation`]) ; raison dans
    /// [`RefusTva::motif_activite`].
    LineActivityNotAllowed,
    /// Story 86-3b (AC-3) — l'activité d'une ligne n'est pas une activité de la
    /// société (lecture du dépôt, `404 VAT_ACTIVITY_NOT_FOUND`, code de 86-1b) ;
    /// l'activité dans [`RefusTva::activite`].
    ActivityNotFound,
}

impl CodeRefusTva {
    /// Le code d'erreur de l'API.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CodeNotFound => "VAT_CODE_NOT_FOUND",
            Self::CodeInactive => "VAT_CODE_INACTIVE",
            Self::NotRegistered => "VAT_CODE_NOT_REGISTERED",
            Self::NotValidForMethod => "VAT_CODE_NOT_VALID_FOR_METHOD",
            Self::TaxLineNotAllowed => "VAT_TAX_LINE_NOT_ALLOWED",
            Self::TaxLineNotOnVatAccount => "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT",
            Self::TaxLineJurisdictionMismatch => "VAT_TAX_LINE_JURISDICTION_MISMATCH",
            Self::BaseLineOnVatAccount => "VAT_BASE_LINE_ON_VAT_ACCOUNT",
            Self::SaleCodeOnExpenseDebit => "VAT_SALE_CODE_ON_EXPENSE_DEBIT",
            Self::GroupMixedCodes => "VAT_GROUP_MIXED_CODES",
            Self::TaxLineWithoutBase => "VAT_TAX_LINE_WITHOUT_BASE",
            Self::LineActivityNotAllowed => "VAT_LINE_ACTIVITY_NOT_ALLOWED",
            Self::ActivityNotFound => "VAT_ACTIVITY_NOT_FOUND",
        }
    }

    /// `true` pour un refus de groupe (rangs 9 et 10), qui porte `groupe`.
    pub fn est_de_groupe(&self) -> bool {
        matches!(self, Self::GroupMixedCodes | Self::TaxLineWithoutBase)
    }
}

/// Un refus de fond : le premier rencontré dans l'ordre de l'AC-4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusTva {
    pub code: CodeRefusTva,
    /// Rang 1-based de la ligne dans la requête (pour un refus de groupe : la
    /// première ligne du groupe).
    pub ligne: usize,
    /// Le groupe, pour les refus de groupe (rangs 9 et 10).
    pub groupe: Option<i16>,
    /// Le motif du non-assujettissement (rang 3).
    pub motif_non_assujetti: Option<MotifNonAssujetti>,
    /// Story 86-3b — la raison d'un refus
    /// [`CodeRefusTva::LineActivityNotAllowed`].
    pub motif_activite: Option<MotifActivite>,
    /// Story 86-3b — l'activité d'un refus [`CodeRefusTva::ActivityNotFound`].
    pub activite: Option<i64>,
    /// L'écriture refusée règle ou solde une **pièce en attente** (écrite en
    /// contre-prestations reçues) à une date d'une année en TDFN ou au taux
    /// forfaitaire : refus de rang 4 ou 5 d'une écriture qui porte une ligne en
    /// rôle différé, que Kesh seul écrit. Le code du refus ne change pas ; le
    /// serveur rend alors un message propre et sa marche à suivre.
    pub piece_en_attente: bool,
}

/// Story 86-3b (AC-3) — la raison du refus d'une activité sur une ligne
/// (`details.reason` de `400 VAT_LINE_ACTIVITY_NOT_ALLOWED`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifActivite {
    /// La ligne n'est pas une ligne `base`.
    Role,
    /// Le code n'est pas une vente suisse au chiffre des prestations exonérées.
    Code,
    /// L'année de la date n'est ni en TDFN ni au taux forfaitaire (non
    /// assujettie comprise).
    Methode,
}

impl MotifActivite {
    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Role => "role",
            Self::Code => "code",
            Self::Methode => "method",
        }
    }
}

/// Une ligne d'écriture telle que les contrôles la lisent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneACoder {
    /// Rang 1-based dans la requête.
    pub rang: usize,
    pub debit: Decimal,
    pub credit: Decimal,
    /// Les attributs TVA ; `None` = ligne sans TVA (ignorée).
    pub vat: Option<LineVat>,
    /// Le rôle du compte.
    pub role: Option<AccountRole>,
    /// Le type du compte.
    pub account_type: AccountType,
}

/// Le code d'un avertissement de TVA (AC-5) — ce n'est pas une erreur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeAvertissementTva {
    /// La TVA s'écarte de base × taux.
    AmountDeviation,
    /// Aucun taux de la catégorie à la date.
    RateMissingAtDate,
    /// Story 85-8a1 (AC-4) — une ligne de base (ou de base différée) d'un compte
    /// de produit porte un code d'achat ou d'acquisition ([`est_code_d_achat`]) :
    /// le montant n'est pas pris en compte au chiffre 200, au débit comme au
    /// crédit (revue de code P1, L1). Jamais un refus (Q-8a1-1).
    PurchaseCodeOnRevenue,
    /// Story 86-3 (AC-4) — une ligne de base d'un code d'activité, en TDFN ou au
    /// taux forfaitaire, dont l'activité n'a pas de taux net pour l'année de la
    /// date ([`avertissements_taux_net_des_lignes`]). Avertissement à la saisie,
    /// bloquant au formulaire de la période (86-5a1).
    NetRateMissing,
    /// Story 86-3 (AC-4) — le taux net de l'année de l'activité est d'une autre
    /// méthode que celle de l'année (jugé par
    /// [`crate::accounting::vat_activities::avertissements_taux_net`]).
    NetRateMethodMismatch,
    /// Story 86-9 (R-10) — en TDFN ou au taux forfaitaire, une ligne `base`
    /// d'un code suisse que le formulaire de la période ne comptera pas
    /// ([`avertissements_lignes_non_servies`]) : une vente sans activité, sans
    /// chiffre, à l'option ou aux diminutions. Avertissement à la saisie,
    /// bloquant au formulaire (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`) ; jamais un
    /// refus.
    LineNotServedByMethod,
}

impl CodeAvertissementTva {
    /// Représentation JSON.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AmountDeviation => "VAT_AMOUNT_DEVIATION",
            Self::RateMissingAtDate => "VAT_RATE_MISSING_AT_DATE",
            Self::PurchaseCodeOnRevenue => "VAT_PURCHASE_CODE_ON_REVENUE",
            Self::NetRateMissing => "VAT_NET_RATE_MISSING",
            Self::NetRateMethodMismatch => "VAT_NET_RATE_METHOD_MISMATCH",
            Self::LineNotServedByMethod => "VAT_LINE_NOT_SERVED_BY_METHOD",
        }
    }

    /// Story 86-4a (AC-11, C-4a-5) — `true` pour un avertissement du **taux
    /// net** (`VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`), le seul
    /// qu'un avoir ou un solde relaie depuis son écriture. `match` exhaustif :
    /// la story 86-3, qui ajoute ces deux codes à la création d'écriture, y
    /// rend `true` (C-4a-14).
    pub fn est_de_taux_net(&self) -> bool {
        match self {
            Self::AmountDeviation
            | Self::RateMissingAtDate
            | Self::PurchaseCodeOnRevenue
            | Self::LineNotServedByMethod => false,
            Self::NetRateMissing | Self::NetRateMethodMismatch => true,
        }
    }
}

/// Un avertissement de TVA d'une écriture (AC-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvertissementTva {
    pub code: CodeAvertissementTva,
    /// Rang 1-based de la ligne.
    pub ligne: usize,
    pub groupe: i16,
    /// L'attendu (`VAT_AMOUNT_DEVIATION`).
    pub attendu: Option<Decimal>,
    /// Le montant trouvé (`VAT_AMOUNT_DEVIATION`).
    pub trouve: Option<Decimal>,
    /// La catégorie sans taux (`VAT_RATE_MISSING_AT_DATE`).
    pub categorie: Option<String>,
    /// Story 86-3 (AC-4) — l'activité du code (`VAT_NET_RATE_MISSING`,
    /// `VAT_NET_RATE_METHOD_MISMATCH`).
    pub activite: Option<i64>,
    /// Story 86-3 (AC-4) — l'année civile de la date (mêmes codes).
    pub annee: Option<i32>,
    /// Story 86-3 (AC-4) — la méthode du taux net (`VAT_NET_RATE_METHOD_MISMATCH`).
    pub methode_du_taux: Option<VatMethod>,
    /// Story 86-9 (C-9-19) — la variante de la vente non comptée
    /// (`VAT_LINE_NOT_SERVED_BY_METHOD`, raison `sale_without_activity`).
    pub variante: Option<crate::accounting::vat_form::VarianteVenteNonServie>,
    /// Story 86-9 (C-9-19) — la méthode de l'année qui ne compte pas la ligne
    /// (`VAT_LINE_NOT_SERVED_BY_METHOD`, champ `method`).
    pub methode_de_l_annee: Option<VatMethod>,
}

/// La condition d'entrée des contrôles de fond (AC-4) : au moins une ligne
/// porte `vat`, et l'écriture n'est pas une contre-passation (C-4-10 : elle
/// recopie les attributs sans contrôle). **Seule** cette condition ouvre les
/// lectures du réglage, des codes et des taux : une écriture sans TVA ne lit
/// rien de neuf.
pub fn controle_tva_requis<'a>(
    vats: impl IntoIterator<Item = Option<&'a LineVat>>,
    contre_passation: bool,
) -> bool {
    !contre_passation && vats.into_iter().any(|v| v.is_some())
}

/// Le montant d'une ligne, ou d'un ensemble de lignes : `|Σ (débit − crédit)|`.
fn montant<'a>(lignes: impl IntoIterator<Item = &'a LigneACoder>) -> Decimal {
    montant_des_cotes(lignes.into_iter().map(|l| (l.debit, l.credit)))
}

/// `|Σ (débit − crédit)|` de couples (débit, crédit) : **seule écriture** du
/// calcul du montant, que [`montant`] et [`unites_de_comparaison`] réemploient
/// (Story 83-4a, revue de code P1, L4).
fn montant_des_cotes(cotes: impl IntoIterator<Item = (Decimal, Decimal)>) -> Decimal {
    cotes
        .into_iter()
        .map(|(debit, credit)| debit - credit)
        .sum::<Decimal>()
        .abs()
}

/// `true` pour un rôle de compte de TVA (rang 7 : les six, différés et
/// étrangers compris — Story 81-1c, AC-7.7). La liste est celle de
/// [`AccountRole::is_vat_account`], seule définition du crate (Story 82-3a) ;
/// les deux fonctions ci-dessous restent pour le contrôle par juridiction.
fn est_compte_de_tva(role: Option<AccountRole>) -> bool {
    role.is_some_and(|r| r.is_vat_account())
}

/// `true` pour un compte de TVA suisse, différé compris.
fn est_compte_de_tva_suisse(role: Option<AccountRole>) -> bool {
    matches!(
        role,
        Some(
            AccountRole::VatPayable
                | AccountRole::VatRecoverable
                | AccountRole::VatPayableDeferred
                | AccountRole::VatRecoverableDeferred
        )
    )
}

/// `true` pour un compte de TVA étrangère (Story 81-1c).
fn est_compte_de_tva_etrangere(role: Option<AccountRole>) -> bool {
    matches!(
        role,
        Some(AccountRole::ForeignVatPayable | AccountRole::ForeignVatRecoverable)
    )
}

/// `true` pour le côté de l'impôt préalable (`VatRecoverable`, différé
/// compris, et `ForeignVatRecoverable` — Story 81-1c, AC-7.8) ; tout autre
/// compte — la TVA due, différée ou étrangère comprise — est du côté de la TVA
/// due (AC-5 : chaque côté se compare séparément).
///
/// Les bras différés sont **atteignables** depuis la Story 87-1a (AC-2) : le
/// rang 6 admet une ligne `tax_deferred` d'un code suisse sur
/// `VatPayableDeferred` ou `VatRecoverableDeferred`, et l'avertissement base ×
/// taux compare un groupe différé comme un groupe ordinaire —
/// `VatRecoverableDeferred` du côté de l'impôt préalable.
///
/// Publique depuis la Story 83-1a (AC-7) : le formulaire classe par elle le côté
/// d'une ligne de TVA d'une acquisition. Réemployée aussi par l'appariement
/// (Story 82-4a, `vat_recoding::apparier`) : la parité avec l'avertissement
/// repose sur ce classement unique.
pub fn est_cote_impot_prealable(role: Option<AccountRole>) -> bool {
    matches!(
        role,
        Some(
            AccountRole::VatRecoverable
                | AccountRole::VatRecoverableDeferred
                | AccountRole::ForeignVatRecoverable
        )
    )
}

/// `true` pour un refus de méthode (rang 4) ou de ligne de TVA (rang 5) d'une
/// écriture qui porte une ligne en rôle différé, dans une année en TDFN ou au
/// taux forfaitaire : le règlement ou le solde d'une pièce en attente. Un code du
/// jeu suisse, valable en méthode effective seulement, y rend le rang 4 ; un code
/// valable aussi en TDFN, le rang 5.
fn piece_en_attente_refusee(
    code: CodeRefusTva,
    codees: &[(&LigneACoder, &LineVat)],
    statut: &StatutTva,
) -> bool {
    let impot_au_decompte = match statut {
        StatutTva::NonAssujetti { .. } => false,
        StatutTva::Assujetti { reglage, .. } => reglage.method.impot_au_decompte(),
    };
    impot_au_decompte
        && matches!(
            code,
            CodeRefusTva::NotValidForMethod | CodeRefusTva::TaxLineNotAllowed
        )
        && codees.iter().any(|(_, v)| v.role.is_deferred())
}

/// Les rangs 1 à 8 d'une ligne codée (6 bis compris, Story 81-1c).
fn refus_de_ligne(
    l: &LigneACoder,
    v: &LineVat,
    statut: &StatutTva,
    codes: &HashMap<i64, CodeLu>,
    codes_avant: &HashSet<i64>,
) -> Option<RefusTva> {
    let refus = |code, motif| {
        Some(RefusTva {
            code,
            ligne: l.rang,
            groupe: None,
            motif_non_assujetti: motif,
            motif_activite: None,
            activite: None,
            piece_en_attente: false,
        })
    };
    let Some(c) = codes.get(&v.code_id) else {
        return refus(CodeRefusTva::CodeNotFound, None);
    };
    // Rangs 2 à 4 : la même écriture de l'ordre que `premier_refus_de_fond`,
    // avec l'exception du code déjà porté (C-4-15) et sans « 3 bis ».
    let portee = documents::PorteeDuControle::Ligne {
        code_deja_porte: codes_avant.contains(&v.code_id),
    };
    if let Some(r) = documents::refus_de_fond_du_code(c, statut, portee) {
        return refus(r.code(), r.motif_non_assujetti());
    }
    let methode = match statut {
        StatutTva::NonAssujetti { .. } => None,
        StatutTva::Assujetti { reglage, .. } => Some(reglage.method),
    };
    if let Some(m) = methode {
        // Rang 5 pour un code `CH` seulement (Story 81-1c, AC-7.4) : en TDFN ou
        // en taux forfaitaire, la ligne de TVA d'un code étranger est admise
        // (note sur la TVA étrangère, § 5.3).
        if v.role.is_tax() && c.jurisdiction.est_suisse() && m.impot_au_decompte() {
            return refus(CodeRefusTva::TaxLineNotAllowed, None);
        }
    }
    if v.role.is_tax() {
        // Rangs 6 et 6 bis, par juridiction (Story 81-1c, AC-7.5, AC-7.6) : une
        // ligne `tax` d'un code `CH` va sur `VatPayable` ou `VatRecoverable`, une
        // ligne `tax_deferred` d'un code `CH` sur `VatPayableDeferred` ou
        // `VatRecoverableDeferred` (Story 87-1a, AC-2) ; celle d'un code étranger
        // sur un compte de TVA étrangère, jamais en rôle différé (C-1a-4 : le reçu
        // est un réglage du décompte suisse). Un compte de TVA de l'autre
        // juridiction rend le rang 6 bis, tout autre compte le rang 6.
        let differee = v.role == VatLineRole::TaxDeferred;
        let (admis, autre_juridiction) = if c.jurisdiction.est_suisse() {
            (
                if differee {
                    matches!(
                        l.role,
                        Some(AccountRole::VatPayableDeferred | AccountRole::VatRecoverableDeferred)
                    )
                } else {
                    matches!(
                        l.role,
                        Some(AccountRole::VatPayable | AccountRole::VatRecoverable)
                    )
                },
                est_compte_de_tva_etrangere(l.role),
            )
        } else {
            (
                !differee && est_compte_de_tva_etrangere(l.role),
                est_compte_de_tva_suisse(l.role),
            )
        };
        if !admis {
            return refus(
                if autre_juridiction {
                    CodeRefusTva::TaxLineJurisdictionMismatch
                } else {
                    CodeRefusTva::TaxLineNotOnVatAccount
                },
                None,
            );
        }
    }
    if !v.role.is_tax() && est_compte_de_tva(l.role) {
        return refus(CodeRefusTva::BaseLineOnVatAccount, None);
    }
    if c.kind == VatCodeKind::Sale && l.debit > l.credit && l.account_type == AccountType::Expense {
        return refus(CodeRefusTva::SaleCodeOnExpenseDebit, None);
    }
    None
}

/// Story 87-2a (AC-14, C-2a-8) — `true` pour un **groupe de transfert** : un
/// groupe qui porte une ligne `tax_deferred` **à base déclarée** (transfert
/// `D tax_deferred / C tax` d'un règlement en contre-prestations reçues, groupe
/// d'extinction d'un escompte ou d'une perte, transition de 87-3a). Un tel groupe
/// reprend le taux de la facture (la naissance de la TVA au paiement ne change
/// pas le taux de la prestation) : il est traité comme une contre-passation par
/// les avertissements de taux ([`avertissements_du_groupe`] et le classement des
/// ventes anciennes du formulaire). Le groupe d'une **vente** différée, dont la
/// ligne `tax_deferred` n'a pas de base déclarée (sa base est dans le groupe),
/// n'en est pas.
pub fn est_groupe_de_transfert<'a>(vats: impl IntoIterator<Item = &'a LineVat>) -> bool {
    vats.into_iter()
        .any(|v| v.role == VatLineRole::TaxDeferred && v.base_amount.is_some())
}

/// Les avertissements d'un groupe (AC-5), dans l'ordre des lignes.
///
/// Publique depuis la Story 83-3a (AC-6, C-3-9) : la concordance de la TVA
/// (`vat_concordance`) compare base × taux des groupes du grand livre par
/// **cette** fonction — une seule comparaison base × taux dans le dépôt.
/// `lignes` : les lignes codées du groupe (un seul code), `statut` celui de la
/// date de l'écriture, `taux` le taux à cette date par juridiction et catégorie.
pub fn avertissements_du_groupe(
    groupe: i16,
    lignes: &[(&LigneACoder, &LineVat)],
    c: &CodeLu,
    statut: &StatutTva,
    taux: &TauxALaDate,
) -> Vec<AvertissementTva> {
    // Story 87-2a (AC-14, C-2a-8) — un groupe de transfert reprend le taux de la
    // facture, comme une contre-passation : aucun écart base × taux à signaler.
    if est_groupe_de_transfert(lignes.iter().map(|(_, v)| *v)) {
        return Vec::new();
    }
    let Some(categorie) = c.rate_category.as_deref() else {
        return Vec::new();
    };
    let bases: Vec<&LigneACoder> = lignes
        .iter()
        .filter(|(_, v)| !v.role.is_tax())
        .map(|(l, _)| *l)
        .collect();
    let impots: Vec<(&LigneACoder, &LineVat)> = lignes
        .iter()
        .filter(|(_, v)| v.role.is_tax())
        .copied()
        .collect();
    let effective = matches!(
        statut,
        StatutTva::Assujetti { reglage, .. } if !reglage.method.impot_au_decompte()
    );
    // Rien à comparer : pas de ligne de TVA, et hors méthode effective (en TDFN
    // et en taux forfaitaire, la ligne de TVA n'existe pas, § 1.4).
    if impots.is_empty() && !effective {
        return Vec::new();
    }
    let premiere = impots.first().map(|(l, _)| *l).or(bases.first().copied());
    let Some(premiere) = premiere else {
        return Vec::new();
    };
    let Some(taux) = taux
        .get(&(c.jurisdiction, categorie.to_string()))
        .copied()
        .flatten()
    else {
        return vec![AvertissementTva {
            code: CodeAvertissementTva::RateMissingAtDate,
            ligne: premiere.rang,
            groupe,
            attendu: None,
            trouve: None,
            categorie: Some(categorie.to_string()),
            activite: None,
            annee: None,
            methode_du_taux: None,
            variante: None,
            methode_de_l_annee: None,
        }];
    };
    // La part déductible ne vaut que du côté de l'impôt préalable.
    let pct = |sur_impot_prealable: bool| {
        (sur_impot_prealable && c.deductible_pct < dec!(100)).then_some(c.deductible_pct)
    };
    let mut sortie = Vec::new();
    let mut ecart = |ligne: &LigneACoder, attendu: Decimal, trouve: Decimal, tolerance| {
        if (attendu - trouve).abs() > tolerance {
            sortie.push(AvertissementTva {
                code: CodeAvertissementTva::AmountDeviation,
                ligne: ligne.rang,
                groupe,
                attendu: Some(attendu),
                trouve: Some(trouve),
                categorie: None,
                activite: None,
                annee: None,
                methode_du_taux: None,
                variante: None,
                methode_de_l_annee: None,
            });
        }
    };
    if impots.is_empty() {
        // Groupe imposable sans ligne de TVA, en effective : la TVA oubliée.
        // L'attendu est celui du seul côté de l'impôt préalable (part
        // déductible appliquée), même pour une acquisition dont la TVA due est
        // entière (revue de code P2, L2, C-4b-rp2-1).
        let attendu = tva_attendue(montant(bases.iter().copied()), taux, pct(true));
        if !attendu.is_zero() {
            ecart(premiere, attendu, Decimal::ZERO, Decimal::ZERO);
        }
        return sortie;
    }
    // Les unités de comparaison (Story 83-4a, AC-2 : règle extraite, sans
    // changement) : une ligne à base déclarée seule, à sa base ; les autres à la
    // somme des lignes de base, **côté par côté** (revue de code P1, M1,
    // C-4b-rp1-1), chacune avec sa propre part déductible — une acquisition
    // porte les deux côtés, de sens opposés : leur somme vaudrait zéro.
    let vue: Vec<LigneDeComparaison> = lignes
        .iter()
        .map(|(l, v)| LigneDeComparaison {
            debit: l.debit,
            credit: l.credit,
            role_du_compte: l.role,
            est_impot: v.role.is_tax(),
            base_declaree: v.base_amount,
        })
        .collect();
    for u in unites_de_comparaison(&vue) {
        let impots_de_l_unite: Vec<&LigneACoder> = u.impots.iter().map(|&i| lignes[i].0).collect();
        ecart(
            impots_de_l_unite[0],
            tva_attendue(u.base, taux, pct(u.cote_impot_prealable)),
            montant(impots_de_l_unite.iter().copied()),
            u.tolerance,
        );
    }
    sortie.sort_by_key(|a| a.ligne);
    sortie
}

/// Story 83-4a (AC-2, C-4-14) — une ligne d'un groupe, **vue minimale** que
/// chaque appelant de [`unites_de_comparaison`] construit (depuis `LigneACoder`
/// à la saisie, depuis `LigneCodeeLue` au formulaire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneDeComparaison {
    pub debit: Decimal,
    pub credit: Decimal,
    /// Le rôle du compte (classe le côté d'une ligne `tax`).
    pub role_du_compte: Option<AccountRole>,
    /// `true` pour une ligne `tax` (différée comprise), `false` pour une base.
    pub est_impot: bool,
    /// La base déclarée d'une ligne `tax` sans base dans l'écriture.
    pub base_declaree: Option<Decimal>,
}

/// Story 83-4a (AC-2) — une unité de comparaison base × taux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniteDeComparaison {
    /// Le côté de ses lignes `tax` ([`est_cote_impot_prealable`]).
    pub cote_impot_prealable: bool,
    /// Les indices (dans la tranche reçue) de ses lignes `tax`, dans l'ordre reçu.
    pub impots: Vec<usize>,
    /// Sa base, positive : la base déclarée, ou `|Σ (débit − crédit)|` des lignes
    /// de base du groupe.
    pub base: Decimal,
    /// L'écart admis ([`tolerance_tva`]).
    pub tolerance: Decimal,
}

/// Story 83-4a (AC-2, C-4-14) — les unités de comparaison d'un groupe : **seule
/// écriture** de la règle de 81-4b, que la saisie et la concordance (par
/// `avertissements_du_groupe`) et le formulaire (part non déductible) appellent.
///
/// - chaque ligne `tax` qui porte une base déclarée forme sa propre unité, de
///   base la base déclarée, tolérance d'un centime ;
/// - les autres lignes `tax` forment **une unité par côté** (TVA due, puis impôt
///   préalable), de base `|Σ (débit − crédit)|` des lignes de base, tolérance
///   d'un centime par ligne de base.
///
/// Un groupe sans ligne `tax` n'a aucune unité (chaque appelant le traite).
pub fn unites_de_comparaison(lignes: &[LigneDeComparaison]) -> Vec<UniteDeComparaison> {
    let bases: Vec<&LigneDeComparaison> = lignes.iter().filter(|l| !l.est_impot).collect();
    let base_des_lignes = montant_des_cotes(bases.iter().map(|l| (l.debit, l.credit)));
    let mut unites = Vec::new();
    for (i, l) in lignes.iter().enumerate() {
        if let (true, Some(base)) = (l.est_impot, l.base_declaree) {
            unites.push(UniteDeComparaison {
                cote_impot_prealable: est_cote_impot_prealable(l.role_du_compte),
                impots: vec![i],
                base,
                tolerance: tolerance_tva(1),
            });
        }
    }
    for cote in [false, true] {
        let impots: Vec<usize> = lignes
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                l.est_impot
                    && l.base_declaree.is_none()
                    && est_cote_impot_prealable(l.role_du_compte) == cote
            })
            .map(|(i, _)| i)
            .collect();
        if !impots.is_empty() {
            unites.push(UniteDeComparaison {
                cote_impot_prealable: cote,
                impots,
                base: base_des_lignes,
                tolerance: tolerance_tva(bases.len()),
            });
        }
    }
    unites
}

/// Le taux à la date **par juridiction et catégorie** (`None` = aucun taux de la
/// catégorie à la date) : la table des avertissements de [`controler_lignes`]
/// (Story 81-1c, AC-7.8 — le taux d'un code se lit dans **sa** juridiction).
pub type TauxALaDate = HashMap<(Juridiction, String), Option<Decimal>>;

/// Les dix refus de fond (AC-4, plus le rang 6 bis de la Story 81-1c) puis les
/// avertissements base × taux (AC-5) d'une écriture codée.
///
/// - `codes` : les codes lus (un code absent de la table = rang 1) ;
/// - `codes_avant` : les codes des lignes de l'écriture **avant** la
///   modification (vide à la création ; exception du rang 2, C-4-15) ;
/// - `taux` : le taux à la date **par juridiction et catégorie** ([`TauxALaDate`]).
///
/// **Ordre** : les rangs 1 à 8 ligne par ligne dans l'ordre de la requête,
/// puis les rangs 9 et 10 groupe par groupe (numéro croissant). Le premier
/// refus est rendu. Les avertissements se rangent groupe par groupe, puis dans
/// l'ordre des lignes.
pub fn controler_lignes(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    codes: &HashMap<i64, CodeLu>,
    codes_avant: &HashSet<i64>,
    taux: &TauxALaDate,
) -> Result<Vec<AvertissementTva>, RefusTva> {
    // Rangs 1 à 8, ligne par ligne.
    let codees: Vec<(&LigneACoder, &LineVat)> = lignes
        .iter()
        .filter_map(|l| l.vat.as_ref().map(|v| (l, v)))
        .collect();
    for (l, v) in &codees {
        if let Some(mut r) = refus_de_ligne(l, v, statut, codes, codes_avant) {
            r.piece_en_attente = piece_en_attente_refusee(r.code, &codees, statut);
            return Err(r);
        }
    }
    // Rangs 9 et 10, groupe par groupe (numéro croissant).
    let mut groupes: BTreeMap<i16, Vec<(&LigneACoder, &LineVat)>> = BTreeMap::new();
    for (l, v) in &codees {
        groupes.entry(v.group).or_default().push((l, v));
    }
    for (g, membres) in &groupes {
        let premiere = membres[0].0.rang;
        let refus = |code| RefusTva {
            code,
            ligne: premiere,
            groupe: Some(*g),
            motif_non_assujetti: None,
            motif_activite: None,
            activite: None,
            piece_en_attente: false,
        };
        let code0 = membres[0].1.code_id;
        if membres.iter().any(|(_, v)| v.code_id != code0) {
            return Err(refus(CodeRefusTva::GroupMixedCodes));
        }
        let a_une_base = membres.iter().any(|(_, v)| !v.role.is_tax());
        if !a_une_base
            && membres
                .iter()
                .any(|(_, v)| v.role.is_tax() && v.base_amount.is_none())
        {
            return Err(refus(CodeRefusTva::TaxLineWithoutBase));
        }
    }
    // Avertissements, groupe par groupe (le code du groupe est unique et connu :
    // rangs 1 et 9), puis dans l'ordre des lignes.
    let mut sortie = Vec::new();
    for (g, membres) in &groupes {
        if let Some(c) = codes.get(&membres[0].1.code_id) {
            let mut du_groupe = avertissements_du_groupe(*g, membres, c, statut, taux);
            // Story 85-8a1 (AC-4) — un code d'achat ou d'acquisition sur la base
            // d'un compte de produit, au débit comme au crédit : émis ici, non dans
            // `avertissements_du_groupe` que la concordance rejoue (un seul lieu).
            if est_code_d_achat(c) {
                du_groupe.extend(
                    membres
                        .iter()
                        .filter(|(l, v)| !v.role.is_tax() && l.account_type == AccountType::Revenue)
                        .map(|(l, v)| AvertissementTva {
                            code: CodeAvertissementTva::PurchaseCodeOnRevenue,
                            ligne: l.rang,
                            groupe: v.group,
                            attendu: None,
                            trouve: None,
                            categorie: None,
                            activite: None,
                            annee: None,
                            methode_du_taux: None,
                            variante: None,
                            methode_de_l_annee: None,
                        }),
                );
                du_groupe.sort_by_key(|a| a.ligne);
            }
            sortie.extend(du_groupe);
        }
    }
    Ok(sortie)
}

/// Story 86-3 (AC-4) — le taux net d'une activité pour une année, tel que la
/// saisie le lit (`vat_net_rates`, Story 86-1a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TauxNetLu {
    pub method: VatMethod,
    pub own_rate: bool,
}

/// Story 86-3 (AC-4, C-3-1, C-3-3, C-3-21) — les avertissements de taux net
/// d'une écriture codée : rien hors assujettissement ni hors TDFN ou taux
/// forfaitaire ([`VatMethod::impot_au_decompte`]) ; sinon, par groupe (numéro
/// croissant) dont le code porte une activité (`activite_du_code`, construit
/// depuis `VatCode.activity_id` : `CodeLu` ne la porte pas) et qui a au moins
/// une ligne `base` :
///
/// - aucun taux net de l'activité pour l'année (`taux_nets`) →
///   [`CodeAvertissementTva::NetRateMissing`] ;
/// - un taux d'une autre méthode que l'année, jugé par **la** fonction de 86-1a
///   ([`crate::accounting::vat_activities::avertissements_taux_net`]) →
///   [`CodeAvertissementTva::NetRateMethodMismatch`].
///
/// Un avertissement par groupe, au rang de sa **première ligne `base`**.
/// L'année est celle du réglage de la date (`ReglageAnnee.year`). Aucun nom de
/// code n'y est lu. Distincte de `vat_activities::avertissements_taux_net` (même
/// crate, autre signature).
pub fn avertissements_taux_net_des_lignes(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    activite_du_code: &HashMap<i64, i64>,
    taux_nets: &HashMap<i64, TauxNetLu>,
) -> Vec<AvertissementTva> {
    use crate::accounting::vat_activities::{AvertissementTauxNet, avertissements_taux_net};
    let StatutTva::Assujetti { reglage, .. } = statut else {
        return Vec::new();
    };
    if !reglage.method.impot_au_decompte() {
        return Vec::new();
    }
    // Première ligne `base` de chaque groupe, et son code.
    let mut premieres: BTreeMap<i16, (usize, i64)> = BTreeMap::new();
    for l in lignes {
        let Some(v) = &l.vat else { continue };
        if v.role != VatLineRole::Base {
            continue;
        }
        let entree = premieres.entry(v.group).or_insert((l.rang, v.code_id));
        if l.rang < entree.0 {
            *entree = (l.rang, v.code_id);
        }
    }
    let mut sortie = Vec::new();
    for (groupe, (rang, code_id)) in premieres {
        let Some(&activite) = activite_du_code.get(&code_id) else {
            continue;
        };
        let (code, methode_du_taux) = match taux_nets.get(&activite) {
            None => (CodeAvertissementTva::NetRateMissing, None),
            Some(t) => match avertissements_taux_net(t.method, Some(reglage.method))
                .into_iter()
                .next()
            {
                Some(AvertissementTauxNet::MethodeDifferente { method, .. }) => {
                    (CodeAvertissementTva::NetRateMethodMismatch, Some(method))
                }
                // Jamais rendu par `avertissements_taux_net` (Story 86-5a2).
                Some(AvertissementTauxNet::ChangeApresDepot { .. }) | None => continue,
            },
        };
        sortie.push(AvertissementTva {
            ligne: rang,
            groupe,
            code,
            attendu: None,
            trouve: None,
            categorie: None,
            activite: Some(activite),
            annee: Some(reglage.year),
            methode_du_taux,
            variante: None,
            methode_de_l_annee: None,
        });
    }
    sortie
}

/// Story 86-9 (R-10 ; revue d'intégration de 86-5a1, LOW-5) — en TDFN ou au
/// taux forfaitaire ([`VatMethod::impot_au_decompte`]), les lignes `base` d'un
/// code **suisse** que le formulaire de la période ne comptera pas :
/// [`crate::accounting::vat_form::vente_non_servie_en_methode_simple`] (vente
/// sans activité, sans chiffre, à l'option ou aux diminutions ; `codes_a_activite`
/// : les codes qui portent une activité, depuis `VatCode.activity_id`). Une
/// [`CodeAvertissementTva::LineNotServedByMethod`] par ligne, à son rang, avec
/// l'année du réglage : la saisie avertit, le formulaire bloque
/// (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`) — **jamais un refus** (conception § 0 :
/// signaler, jamais bloquer ; un refus neuf sur une route existante changerait
/// son contrat). Un code absent de `codes` (refusé au rang 1) et une ligne de
/// TVA (refusée au rang 5) ne s'avertissent pas ici. Aucun nom de code n'y est
/// lu.
pub fn avertissements_lignes_non_servies(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    codes: &HashMap<i64, CodeLu>,
    codes_a_activite: &HashSet<i64>,
) -> Vec<AvertissementTva> {
    use crate::accounting::vat_form::variante_de_vente_non_servie;
    let StatutTva::Assujetti { reglage, .. } = statut else {
        return Vec::new();
    };
    if !reglage.method.impot_au_decompte() {
        return Vec::new();
    }
    lignes
        .iter()
        .filter_map(|l| {
            let v = l.vat.as_ref()?;
            if v.role != VatLineRole::Base {
                return None;
            }
            let c = codes.get(&v.code_id)?;
            if c.jurisdiction != Juridiction::CH {
                return None;
            }
            let variante = variante_de_vente_non_servie(
                c.kind,
                codes_a_activite.contains(&v.code_id),
                c.form_box,
            )?;
            Some(AvertissementTva {
                code: CodeAvertissementTva::LineNotServedByMethod,
                ligne: l.rang,
                groupe: v.group,
                attendu: None,
                trouve: None,
                categorie: None,
                activite: None,
                annee: Some(reglage.year),
                methode_du_taux: None,
                variante: Some(variante),
                methode_de_l_annee: Some(reglage.method),
            })
        })
        .collect()
}

/// Story 86-3b (AC-3) — **la** règle de l'activité d'une ligne d'exportation,
/// après [`controler_lignes`] (dont les refus ne changent pas) : une ligne qui
/// porte `activity_id` est refusée [`CodeRefusTva::LineActivityNotAllowed`] (rang
/// = la ligne, première dans l'ordre de la requête) si
///
/// - (a) son rôle n'est pas `base` → [`MotifActivite::Role`] ;
/// - (b) son code n'est pas une vente suisse au chiffre des prestations exonérées
///   ([`crate::accounting::vat_form::CHIFFRE_EXONEREES`]), lu par **la**
///   classification des parts ([`nature_de_la_ligne`] : genre et chiffre, jamais le
///   nom ; un code d'activité a déjà son activité) → [`MotifActivite::Code`] ;
/// - (c) l'année de la date n'est ni en TDFN ni au taux forfaitaire
///   ([`VatMethod::impot_au_decompte`]), non assujettie comprise →
///   [`MotifActivite::Methode`].
///
/// Un code absent de `codes` (rang 1, déjà refusé par [`controler_lignes`]) se
/// juge comme (b). L'appartenance de l'activité à la société se lit au dépôt
/// (`kesh-db`, `vat_lines::controler_tva_in_tx`).
///
/// [`nature_de_la_ligne`]: crate::accounting::vat_activity_shares::nature_de_la_ligne
pub fn controler_activites_d_exportation(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    codes: &HashMap<i64, CodeLu>,
) -> Result<(), RefusTva> {
    use crate::accounting::vat_activity_shares::{NatureDeLigne, nature_de_la_ligne};
    for l in lignes {
        let Some(v) = &l.vat else { continue };
        if v.activity_id.is_none() {
            continue;
        }
        let exportation = codes.get(&v.code_id).is_some_and(|c| {
            c.jurisdiction.est_suisse()
                && nature_de_la_ligne(c.kind, c.form_box, false) == Some(NatureDeLigne::Exoneree)
        });
        let methode_admise = matches!(
            statut,
            StatutTva::Assujetti { reglage, .. } if reglage.method.impot_au_decompte()
        );
        let motif = if v.role != VatLineRole::Base {
            MotifActivite::Role
        } else if !exportation {
            MotifActivite::Code
        } else if !methode_admise {
            MotifActivite::Methode
        } else {
            continue;
        };
        return Err(RefusTva {
            code: CodeRefusTva::LineActivityNotAllowed,
            ligne: l.rang,
            groupe: None,
            motif_non_assujetti: None,
            motif_activite: Some(motif),
            activite: None,
            piece_en_attente: false,
        });
    }
    Ok(())
}

/// Scinde une TVA d'achat en part déductible et part non déductible (conception
/// § 3.1, #393) : part déductible = [`line_vat_amount`]`(montant, pct)` (arrondi
/// au centime, demi loin de zéro), part non déductible = le reste. La somme est
/// exacte.
pub fn scinder_tva(montant: Decimal, deductible_pct: Decimal) -> (Decimal, Decimal) {
    let deductible = line_vat_amount(montant, deductible_pct);
    (deductible, montant - deductible)
}

/// L'attendu de l'avertissement base × taux (AC-5) : [`line_vat_amount`]`(base,
/// taux)`, puis, si `deductible_pct` est donné et inférieur à 100, sa part
/// déductible ([`scinder_tva`]).
pub fn tva_attendue(base: Decimal, taux: Decimal, deductible_pct: Option<Decimal>) -> Decimal {
    let attendu = line_vat_amount(base, taux);
    match deductible_pct {
        Some(pct) if pct < dec!(100) => scinder_tva(attendu, pct).0,
        _ => attendu,
    }
}

/// La tolérance de l'avertissement base × taux (AC-5 de 81-4b) : un centime par
/// ligne de base du groupe, au moins un — `0,01 × max(1, lignes_base)`. **Seule**
/// écriture de la tolérance : l'avertissement base × taux, le formulaire (Story
/// 83-1a, taux d'une diminution, Q-1-8) et l'appariement des lignes de TVA
/// (Story 82-4a, C-82-4a-1, C-82-4a-3 : un lien proposé ne fait jamais naître
/// `VAT_AMOUNT_DEVIATION`) la lisent. (À l'intégration des Epics 82 et 83, la
/// `tolerance_base_par_taux` de 83-1a, identique, s'est fondue dans celle-ci.)
pub fn tolerance_tva(lignes_base: usize) -> Decimal {
    dec!(0.01) * Decimal::from(lignes_base.max(1))
}

// ---------------------------------------------------------------------------
// Story 82-5a — le plan de codage d'une ligne de contrepartie
// ---------------------------------------------------------------------------

/// Le compte de TVA qu'un plan exige : TVA due (vente) ou impôt préalable
/// (achat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleCompteTva {
    /// TVA due, compte de rôle `VatPayable`.
    Due,
    /// Impôt préalable, compte de rôle `VatRecoverable`.
    Prealable,
}

impl RoleCompteTva {
    /// Le rôle du compte de TVA désigné.
    pub fn role_du_compte(&self) -> AccountRole {
        match self {
            Self::Due => AccountRole::VatPayable,
            Self::Prealable => AccountRole::VatRecoverable,
        }
    }
}

/// Ce dont [`planifier_codage`] a besoin : le montant CHF de la ligne de
/// contrepartie (positif, **TVA comprise** : un montant payé), le code retenu
/// (son identifiant et ce qu'on en lit), le statut TVA de la date et le taux du
/// code à la date.
#[derive(Debug, Clone, Copy)]
pub struct EntreePlan<'a> {
    pub montant: Decimal,
    pub code: Option<(i64, &'a CodeLu)>,
    pub statut: &'a StatutTva,
    pub taux: Option<Decimal>,
}

/// Ce que devient la ligne de contrepartie (AC-1 de la Story 82-5a). Aucune
/// variante n'écrit de ligne à 0,00.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanCodage {
    /// Aucun code : la ligne telle quelle.
    SansCode,
    /// La ligne codée, montant entier (TVA comprise), sans ligne de TVA.
    BaseSeule { code_id: i64, montant: Decimal },
    /// La ligne de base, la ligne de TVA (`tva`, la part déductible pour un
    /// achat) et, si `non_deductible` est positif, une ligne ordinaire de la
    /// part non déductible.
    BaseEtTva {
        code_id: i64,
        base: Decimal,
        tva: Decimal,
        non_deductible: Decimal,
        compte_tva: RoleCompteTva,
    },
    /// La ligne de base et la ligne ordinaire non déductible, sans ligne de TVA
    /// (part déductible nulle).
    BaseEtNonDeductible {
        code_id: i64,
        base: Decimal,
        non_deductible: Decimal,
    },
}

/// Ce que [`planifier_codage`] refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusPlan {
    /// Genre `acquisition` ou `correction` : non automatisé (C-82-5-8).
    GenreNonAutomatise,
    /// Méthode effective, code à catégorie de taux, aucun taux à la date.
    TauxAbsent { categorie: String },
}

/// Le plan de codage d'une ligne de contrepartie (Story 82-5a, AC-1), dans
/// l'ordre :
///
/// 1. aucun code → [`PlanCodage::SansCode`] ;
/// 2. genre `acquisition` ou `correction` → [`RefusPlan::GenreNonAutomatise`] ;
/// 3. genre `outside`, `sale` / `purchase` sans catégorie, société non assujettie
///    à la date, méthode TDFN ou taux forfaitaire → [`PlanCodage::BaseSeule`]
///    (le montant entier, TVA comprise) ;
/// 4. méthode effective, `sale` / `purchase` à catégorie : taux absent →
///    [`RefusPlan::TauxAbsent`] ; sinon `tva = vat_from_gross(montant, taux)`,
///    `base = montant − tva` (la base absorbe l'arrondi). Une `tva` nulle donne
///    `BaseSeule` ; un achat partiellement déductible se scinde
///    ([`scinder_tva`]) ; une part déductible nulle donne
///    [`PlanCodage::BaseEtNonDeductible`].
///
/// ⚠️ Un groupe **sans ligne de TVA** dont l'attendu de [`controler_lignes`]
/// n'est pas nul peut produire un avertissement d'un centime (C-82-5-28) ;
/// avec une ligne de TVA, l'écart est d'au plus un centime, sous la tolérance.
pub fn planifier_codage(entree: EntreePlan<'_>) -> Result<PlanCodage, RefusPlan> {
    let Some((code_id, code)) = entree.code else {
        return Ok(PlanCodage::SansCode);
    };
    let montant = entree.montant;
    let base_seule = Ok(PlanCodage::BaseSeule { code_id, montant });
    let compte_tva = match code.kind {
        VatCodeKind::Acquisition | VatCodeKind::Correction => {
            return Err(RefusPlan::GenreNonAutomatise);
        }
        VatCodeKind::Outside => return base_seule,
        VatCodeKind::Sale => RoleCompteTva::Due,
        VatCodeKind::Purchase => RoleCompteTva::Prealable,
    };
    let Some(categorie) = &code.rate_category else {
        return base_seule;
    };
    match entree.statut {
        StatutTva::NonAssujetti { .. } => return base_seule,
        StatutTva::Assujetti { reglage, .. } if reglage.method.impot_au_decompte() => {
            return base_seule;
        }
        StatutTva::Assujetti { .. } => {}
    }
    let Some(taux) = entree.taux else {
        return Err(RefusPlan::TauxAbsent {
            categorie: categorie.clone(),
        });
    };
    let tva = crate::accounting::vat::vat_from_gross(montant, taux);
    if tva.is_zero() {
        return base_seule;
    }
    let base = montant - tva;
    let (deductible, non_deductible) =
        if compte_tva == RoleCompteTva::Prealable && code.deductible_pct < dec!(100) {
            scinder_tva(tva, code.deductible_pct)
        } else {
            (tva, Decimal::ZERO)
        };
    if deductible.is_zero() {
        return Ok(PlanCodage::BaseEtNonDeductible {
            code_id,
            base,
            non_deductible,
        });
    }
    Ok(PlanCodage::BaseEtTva {
        code_id,
        base,
        tva: deductible,
        non_deductible,
        compte_tva,
    })
}

#[cfg(test)]
#[path = "vat_lines_tests.rs"]
mod controles_tests;

#[cfg(test)]
#[path = "vat_lines_plan_tests.rs"]
mod plan_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_str_et_from_str_sont_reciproques_a_l_octet() {
        for r in VatLineRole::ALL {
            assert_eq!(r.as_str().parse::<VatLineRole>(), Ok(r));
        }
        for faux in ["Tax", "BASE", "vat", "", "tax "] {
            assert!(faux.parse::<VatLineRole>().is_err(), "{faux} admis");
        }
    }

    #[test]
    fn roles_de_tva_et_differes() {
        assert!(VatLineRole::Tax.is_tax() && VatLineRole::TaxDeferred.is_tax());
        assert!(!VatLineRole::Base.is_tax() && !VatLineRole::BaseDeferred.is_tax());
        assert!(VatLineRole::BaseDeferred.is_deferred() && VatLineRole::TaxDeferred.is_deferred());
        assert!(!VatLineRole::Base.is_deferred() && !VatLineRole::Tax.is_deferred());
    }
}
