//! Story 85-4a (Epic 85, TVA-5) — les règles pures des **documents de vente
//! codés**, réexportées par [`super`] (`kesh_core::accounting::vat_lines::…`).
//!
//! - [`GenreDeDocument`] et [`code_de_vente_admis`] — le contrôle de genre d'un
//!   code posé sur un article ou une ligne de facture (AC-1, C-4a-5, C-4a-19) ;
//!   **une seule définition**, lue par la proposition et par les contrôles ;
//! - [`service_documents_codes`] — le prédicat partagé « année servie en
//!   documents codés » (AC-8, C-4a-20), seul endroit où la condition s'écrit ;
//! - [`premier_refus_de_fond`] et [`RefusDeCodeDeVente`] — le premier refus de
//!   fond d'un code de vente à une date (rangs 2 à 4, puis le « 3 bis »), **seule
//!   écriture de l'ordre** de ces rangs dans `kesh-core`, que
//!   [`super::controler_lignes`] lit aussi ;
//! - [`format_vat_rate`] et [`LangueTaux`] — l'écriture d'un taux dans un message
//!   (AC-6, C-4a-23), mêmes chaînes que `formatSwissRate` de l'écran ;
//! - [`TERRITOIRE_SUISSE`] et [`avertissement_pays`] — l'avertissement pays et
//!   code (AC-12, C-4a-13), lu par le chiffre et la catégorie, jamais par un nom ;
//! - [`assembler_vente_codee`] — les lignes codées de l'écriture d'une vente
//!   (AC-8, C-4a-3, C-4a-25), à côté de [`super::planifier_codage`].
//!
//! Aucun accès à la base : l'appelant (`kesh-db`) lit ce qu'elles jugent.

use std::collections::{BTreeMap, BTreeSet};

use rust_decimal::Decimal;

use super::{CodeLu, CodeRefusTva, LineVat, VatLineRole};
use crate::accounting::pied::Pied;
use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_form::{
    CHIFFRE_A_L_ETRANGER, CHIFFRE_DIMINUTIONS, CHIFFRE_EXONEREES, CHIFFRE_OPTION,
};
use crate::accounting::vat_settings::{MotifNonAssujetti, StatutTva, VatConsideration};

// ---------------------------------------------------------------------------
// Genre du document et contrôle de genre (AC-1, AC-4)
// ---------------------------------------------------------------------------

/// Le genre du document pour lequel on propose un code (C-4a-19). **Un seul
/// champ** : la variante `Achat` est ajoutée par la story 85-7a (C-7a-15), sans
/// second booléen — aucun état « vente et achat » n'est représentable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreDeDocument {
    /// Une ligne de facture client (ou un article).
    Vente,
    /// Story 85-7a (AC-3, C-7a-15) — une ligne de facture fournisseur : la
    /// proposition n'y pose qu'un code de forme [`FormeAdmiseAchat::Ordinaire`].
    Achat,
}

impl GenreDeDocument {
    /// `true` si le code passe le contrôle de genre de ce genre de document.
    /// Pour l'achat, **seule la forme ordinaire** passe : un code
    /// d'acquisition, que la validation admet quand l'utilisateur l'a choisi,
    /// n'est jamais posé par une proposition (AC-3).
    pub fn admet(&self, c: &CodeLu) -> bool {
        match self {
            Self::Vente => code_de_vente_admis(c),
            Self::Achat => forme_admise_achat(c) == Some(FormeAdmiseAchat::Ordinaire),
        }
    }
}

/// Story 85-7b (revue de code P3, MEDIUM-1 ; C-82-1b-12) — un code d'achat est
/// **offert** à la méthode, sauf le code sans impôt préalable hors méthode
/// effective : en TDFN et au forfait, aucun impôt préalable ne se déduit, et ce
/// code, valable en toutes méthodes, n'y distingue rien. Ni proposé — Story
/// 85-8a2 (AC-6, C-8a2-2) : par **toute** proposition à une date assujettie
/// (rangs « compte » et « équivalence » de [`proposer_code`](super::proposer_code),
/// avec ou sans genre de document : saisie, assistant, contrepartie, recodage,
/// facture fournisseur) — ni offert au sélecteur : miroir écran
/// `codeOffertALaMethode` (`vat-code-select.ts`). Un code choisi n'est jamais
/// refusé pour autant. Hors assujettissement, la règle ne s'applique pas (85-7a :
/// le code y est proposé, il ne demande pas l'assujettissement).
pub fn offert_a_la_methode(c: &CodeLu, methode: VatMethod) -> bool {
    !(est_sans_impot_prealable(c) && methode.impot_au_decompte())
}

/// Story 86-3 (AC-3b, C-3-33 ; décision Q-4c-3 ; art. 77 al. 3 et 97 al. 3 OTVA) — un code de
/// vente est **offert** à la méthode de la date, sauf, en TDFN ou au taux
/// forfaitaire ([`VatMethod::impot_au_decompte`]) :
///
/// - une **vente imposable** ([`vente_imposable`](crate::accounting::vat_codes::vente_imposable))
///   **sans activité** (`a_une_activite` faux : `vat_codes.activity_id` NULL) —
///   la vente s'écrit TVA comprise et seul un code d'activité la compte au
///   décompte ;
/// - une **vente à option** (genre `sale`, chiffre
///   [`CHIFFRE_OPTION`](crate::accounting::vat_form::CHIFFRE_OPTION), jamais un
///   nom de code) : l'option est interdite en TDFN (art. 77 al. 3 OTVA) et au
///   taux forfaitaire (art. 97 al. 3 OTVA).
///
/// La règle lit le chiffre et la méthode de la date, **non** les méthodes du
/// code. Appelée par [`proposer_code`](super::proposer_code) aux rangs
/// « article », « compte » et « équivalence », pour toute proposition ; miroir
/// écran `venteImposableSansActivite` dans `codeOffertALaMethode`
/// (`vat-code-select.ts`). Un code saisi ou déjà porté n'est jamais refusé pour
/// autant (86-4c refuse à la validation d'une facture).
pub fn vente_offerte_a_la_methode(c: &CodeLu, a_une_activite: bool, methode: VatMethod) -> bool {
    use crate::accounting::vat_codes::vente_imposable;
    use crate::accounting::vat_form::CHIFFRE_OPTION;
    let sans_activite = vente_imposable(c.kind, c.form_box) && !a_une_activite;
    let option = c.kind == VatCodeKind::Sale && c.form_box == Some(CHIFFRE_OPTION);
    !(methode.impot_au_decompte() && (sans_activite || option))
}

/// Story 85-7a (AC-3, AC-6, AC-9, C-7a-10) — la forme qu'un code admis donne à
/// une ligne de facture fournisseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormeAdmiseAchat {
    /// Code d'impôt préalable (genre `purchase`) : ligne ordinaire, ou ligne de
    /// TVA seule.
    Ordinaire,
    /// Code d'impôt sur les acquisitions (genre `acquisition`, art. 45 LTVA).
    Acquisition,
}

/// Story 85-7a — **la seule définition** du genre admis sur une pièce
/// fournisseur : genre `purchase` (forme ordinaire) ou `acquisition`, de
/// juridiction suisse ; `None` pour tout autre code (vente, hors champ,
/// correction, étranger). Appelée par le contrôle de la validation (les deux
/// formes) et par la règle de proposition ([`GenreDeDocument::Achat`], la forme
/// ordinaire seulement). Aucun nom de code n'y est lu.
pub fn forme_admise_achat(c: &CodeLu) -> Option<FormeAdmiseAchat> {
    if !c.jurisdiction.est_suisse() {
        return None;
    }
    match c.kind {
        VatCodeKind::Purchase => Some(FormeAdmiseAchat::Ordinaire),
        VatCodeKind::Acquisition => Some(FormeAdmiseAchat::Acquisition),
        VatCodeKind::Sale | VatCodeKind::Outside | VatCodeKind::Correction => None,
    }
}

/// Le contrôle de genre d'un code de vente (AC-1, C-4a-5) : genre `sale` ou
/// `outside`, **non diminution** (le chiffre posé n'est pas
/// [`CHIFFRE_DIMINUTIONS`], réservé aux avoirs et aux soldes), juridiction
/// suisse. **Seule définition** : le helper de `kesh-db` (article, ligne de
/// facture, validation) et le filtre de la proposition l'appellent. Aucun nom de
/// code n'y est lu.
pub fn code_de_vente_admis(c: &CodeLu) -> bool {
    matches!(c.kind, VatCodeKind::Sale | VatCodeKind::Outside)
        && c.form_box != Some(CHIFFRE_DIMINUTIONS)
        && c.jurisdiction.est_suisse()
}

/// La recherche de l'équivalent d'un code pour une méthode (AC-4, C-4a-9) :
/// le premier équivalent **actif, valide pour la méthode** et admis par le
/// filtre de genre. **Une seule fonction** pour le rang « article » et le rang
/// « équivalence » du défaut du compte.
pub fn equivalent_pour_la_methode(
    equivalences: &[(VatMethod, i64, CodeLu)],
    methode: VatMethod,
    admis: impl Fn(i64, &CodeLu) -> bool,
) -> Option<(i64, &CodeLu)> {
    equivalences
        .iter()
        .find(|(m, id, cible)| {
            *m == methode && cible.active && cible.methods.contains(methode) && admis(*id, cible)
        })
        .map(|(_, id, cible)| (*id, cible))
}

// ---------------------------------------------------------------------------
// Le prédicat « année servie en documents codés » (AC-8, C-4a-20)
// ---------------------------------------------------------------------------

/// Pourquoi une date assujettie n'est pas servie en documents codés. Depuis
/// 87-1a (AC-8 : la méthode effective en reçu est servie) et 86-4a (AC-2,
/// C-4a-1, C-4a-7 : la TDFN et le forfait en convenu le sont), seule reste non
/// servie la **contre-prestation reçue en TDFN ou au taux forfaitaire** ; la
/// raison porte la forme de la méthode (`tdfn`). Aucun site ne lit ses variantes
/// ailleurs que par [`RaisonNonServi::code`] et
/// [`ServiceDocumentsCodes::est_assujetti_en_methode_effective`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaisonNonServi {
    /// Contre-prestations reçues ; `tdfn` : la méthode de la date est la TDFN ou
    /// le taux forfaitaire ([`VatMethod::impot_au_decompte`]). Le prédicat ne
    /// construit plus `tdfn: false` depuis la Story 87-1a (reçu effectif servi).
    Received { tdfn: bool },
}

impl RaisonNonServi {
    /// La valeur de `details.reason` de l'avertissement `VAT_DOCUMENT_NOT_CODED`
    /// (`received` dans les deux formes).
    pub fn code(&self) -> &'static str {
        match self {
            Self::Received { .. } => "received",
        }
    }
}

/// Le verdict du prédicat partagé (AC-8). Ni `#[non_exhaustive]` ni bras `_ =>`
/// chez les appelants : une variante neuve doit rougir à la compilation de
/// chaque site (c'est ainsi que 86-4a a branché `ServiParTdfn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceDocumentsCodes {
    /// La date n'est pas assujettie.
    NonAssujetti,
    /// Méthode effective, contre-prestations convenues **ou reçues** (Story 87-1a) :
    /// les documents sont codés ; en reçu, `vat_received` les diffère ensuite.
    Servi,
    /// Story 86-4a (AC-2) — TDFN ou taux forfaitaire, contre-prestations
    /// convenues : les documents sont codés, **sans ligne de TVA** (montants TVA
    /// comprise contre le code d'activité ; aucun impôt préalable).
    ServiParTdfn,
    /// Date assujettie, documents non codés pour la raison donnée.
    NonServi(RaisonNonServi),
}

impl ServiceDocumentsCodes {
    /// `true` si les documents de la date s'écrivent codés (méthode effective ou
    /// TDFN).
    pub fn est_servi(&self) -> bool {
        match self {
            Self::Servi | Self::ServiParTdfn => true,
            Self::NonAssujetti | Self::NonServi(_) => false,
        }
    }

    /// `true` si la société est assujettie **en méthode effective** à la date
    /// (C-4a-26 de 85-4a, gardé exact par 86-4a, C-4a-7) : la clause que 85-5
    /// lit sans la réécrire. Vrai pour `Servi` (convenu ou reçu) ; faux pour la
    /// TDFN, convenue ou reçue.
    pub fn est_assujetti_en_methode_effective(&self) -> bool {
        match self {
            Self::Servi => true,
            Self::NonServi(r) => match r {
                RaisonNonServi::Received { tdfn } => !tdfn,
            },
            Self::ServiParTdfn | Self::NonAssujetti => false,
        }
    }
}

/// **Le** prédicat « année servie en documents codés » (AC-8 de 85-4a,
/// C-4a-20 ; étendu par 87-1a, AC-8, et par 86-4a, AC-2, C-4a-1), pur :
/// l'appelant lit le statut à la date du document (`vat_settings::status_at_on`).
/// Date non assujettie → `NonAssujetti` ; méthode effective → `Servi`, convenu
/// **ou reçu** (le reçu se distingue par `vat_received::est_recu(statut)`, non
/// par le verdict) ; TDFN ou forfait → `ServiParTdfn` en convenu,
/// `NonServi(Received)` en reçu. **Seul** endroit où la condition s'écrit.
pub fn service_documents_codes(statut: &StatutTva) -> ServiceDocumentsCodes {
    match statut {
        StatutTva::NonAssujetti { .. } => ServiceDocumentsCodes::NonAssujetti,
        StatutTva::Assujetti { reglage, .. } => {
            let tdfn = reglage.method.impot_au_decompte();
            match reglage.consideration {
                VatConsideration::Agreed | VatConsideration::Received if !tdfn => {
                    ServiceDocumentsCodes::Servi
                }
                VatConsideration::Agreed => ServiceDocumentsCodes::ServiParTdfn,
                VatConsideration::Received => {
                    ServiceDocumentsCodes::NonServi(RaisonNonServi::Received { tdfn })
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Le premier refus de fond d'un code de vente (rangs 2 à 4, puis « 3 bis »)
// ---------------------------------------------------------------------------

/// Pourquoi un code est hors méthode à une date assujettie (refus
/// `VAT_CODE_NOT_VALID_FOR_METHOD`, rang 4 et son « 3 bis »).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaisonHorsMethode {
    /// Rang 4 : la méthode de l'année n'est pas parmi les méthodes du code.
    MethodesDuCode,
    /// « 3 bis » : une vente imposée par option (genre `sale`, chiffre
    /// [`CHIFFRE_OPTION`]) en TDFN (art. 77 al. 3 OTVA) ou au taux forfaitaire
    /// (art. 97 al. 3 OTVA), où l'option n'est pas possible.
    OptionNonAdmise,
    /// « 3 bis » : une vente imposable
    /// ([`vente_imposable`](crate::accounting::vat_codes::vente_imposable)) sans
    /// code d'activité en TDFN ou au taux forfaitaire, en contre-prestations
    /// convenues : elle s'écrirait TVA comprise sans qu'aucune activité ne la
    /// compte au décompte.
    ActiviteManquante,
}

impl RaisonHorsMethode {
    /// La valeur de `details.reason` du refus, `None` pour le rang 4
    /// ordinaire (le refus ne porte alors pas de `reason`).
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            Self::MethodesDuCode => None,
            Self::OptionNonAdmise => Some("option_not_allowed"),
            Self::ActiviteManquante => Some("activity_missing"),
        }
    }
}

/// Le premier refus de fond d'un code de vente à une date, dans l'ordre des
/// rangs : [`premier_refus_de_fond`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusDeCodeDeVente {
    /// Rang 2 — code désactivé (`VAT_CODE_INACTIVE`).
    Inactif,
    /// Rang 3 — date non assujettie et code imposable
    /// ([`CodeLu::exige_l_assujettissement`]) : `VAT_CODE_NOT_REGISTERED`, avec
    /// le motif du statut.
    NonAssujetti(MotifNonAssujetti),
    /// Rang 4 et « 3 bis » — `VAT_CODE_NOT_VALID_FOR_METHOD`, avec sa raison.
    HorsMethode(RaisonHorsMethode),
}

impl RefusDeCodeDeVente {
    /// Le refus de fond correspondant de [`super::controler_lignes`] : le même
    /// code d'erreur de l'API.
    pub fn code(&self) -> CodeRefusTva {
        match self {
            Self::Inactif => CodeRefusTva::CodeInactive,
            Self::NonAssujetti(_) => CodeRefusTva::NotRegistered,
            Self::HorsMethode(_) => CodeRefusTva::NotValidForMethod,
        }
    }

    /// Le motif du non-assujettissement (rang 3), `None` pour les autres.
    pub fn motif_non_assujetti(&self) -> Option<MotifNonAssujetti> {
        match self {
            Self::NonAssujetti(m) => Some(*m),
            Self::Inactif | Self::HorsMethode(_) => None,
        }
    }
}

/// Ce que l'appelant de [`refus_de_fond_du_code`] juge : une ligne d'écriture
/// ([`super::controler_lignes`], rangs 2 à 4 seuls, avec l'exception du code
/// déjà porté) ou un code de vente ([`premier_refus_de_fond`], rangs 2 à 4 puis
/// « 3 bis », sans exception).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PorteeDuControle {
    /// Une ligne d'écriture : un code inactif déjà porté par l'écriture avant
    /// la modification est admis (rang 2, C-4-15) ; pas de « 3 bis ».
    Ligne { code_deja_porte: bool },
    /// Un code de vente : le « 3 bis » est jugé avec `a_une_activite`.
    Vente { a_une_activite: bool },
}

/// **La seule écriture de l'ordre des rangs 2 à 4** (et du « 3 bis ») d'un
/// code à une date dans `kesh-core` : [`premier_refus_de_fond`] et le
/// `refus_de_ligne` de [`super::controler_lignes`] l'appellent, chacun avec sa
/// portée. Hors de `kesh-core`, `controler_code_de_vente` (`kesh-db`), antérieur
/// à cette fonction, écrit encore son propre rang 2.
pub(super) fn refus_de_fond_du_code(
    c: &CodeLu,
    statut: &StatutTva,
    portee: PorteeDuControle,
) -> Option<RefusDeCodeDeVente> {
    let inactif_admis = match portee {
        PorteeDuControle::Ligne { code_deja_porte } => code_deja_porte,
        PorteeDuControle::Vente { .. } => false,
    };
    // Rang 2.
    if !c.active && !inactif_admis {
        return Some(RefusDeCodeDeVente::Inactif);
    }
    let reglage = match statut {
        // Rang 3 ; un code qui n'exige pas l'assujettissement passe, sans
        // méthode à juger.
        StatutTva::NonAssujetti { motif } => {
            return c
                .exige_l_assujettissement()
                .then_some(RefusDeCodeDeVente::NonAssujetti(*motif));
        }
        StatutTva::Assujetti { reglage, .. } => reglage,
    };
    let methode = reglage.method;
    // Rang 4.
    if !c.methods.contains(methode) {
        return Some(RefusDeCodeDeVente::HorsMethode(
            RaisonHorsMethode::MethodesDuCode,
        ));
    }
    // « 3 bis », pour un code de vente seulement. `match` exhaustifs sur la
    // méthode (TDFN ou forfait) et sur le mode.
    let a_une_activite = match portee {
        PorteeDuControle::Ligne { .. } => return None,
        PorteeDuControle::Vente { a_une_activite } => a_une_activite,
    };
    let tdfn_ou_forfait = match methode {
        VatMethod::NetTaxRate | VatMethod::FlatRate => true,
        VatMethod::Effective => false,
    };
    // L'activité, en contre-prestations convenues seulement (l'année
    // `ServiParTdfn` de `service_documents_codes`) : en reçu, la facture s'écrit
    // sans code et l'exigence n'a pas d'objet.
    let convenu = match reglage.consideration {
        VatConsideration::Agreed => true,
        VatConsideration::Received => false,
    };
    let activite_exigee = tdfn_ou_forfait && convenu;
    // L'option, dans les deux modes : art. 77 al. 3 OTVA (TDFN), art. 97 al. 3
    // OTVA (forfait).
    let option_interdite = tdfn_ou_forfait;
    // Activité, puis option ; les deux conditions sont disjointes (sans chiffre /
    // chiffre 205).
    if activite_exigee
        && crate::accounting::vat_codes::vente_imposable(c.kind, c.form_box)
        && !a_une_activite
    {
        return Some(RefusDeCodeDeVente::HorsMethode(
            RaisonHorsMethode::ActiviteManquante,
        ));
    }
    if option_interdite && c.kind == VatCodeKind::Sale && c.form_box == Some(CHIFFRE_OPTION) {
        return Some(RefusDeCodeDeVente::HorsMethode(
            RaisonHorsMethode::OptionNonAdmise,
        ));
    }
    None
}

/// Le **premier refus de fond** d'un code de vente à une date, ou `None` si le
/// code passe : ce que la validation d'une facture de vente datée de ce jour
/// refuse, sans lire la base. La validation l'appelle (`sale_documents_vat::
/// controler_validation` de `kesh-db`, contrôle « 3 bis »).
///
/// **Ordre des rangs**, le premier rencontré est rendu :
/// 1. rang 2 — code désactivé ([`RefusDeCodeDeVente::Inactif`]) ;
/// 2. rang 3 — date non assujettie et code imposable
///    ([`RefusDeCodeDeVente::NonAssujetti`], avec le motif de `statut`) ; un code
///    qui n'exige pas l'assujettissement passe alors, sans autre contrôle ;
/// 3. rang 4 — méthode de l'année absente des méthodes du code
///    ([`RaisonHorsMethode::MethodesDuCode`]) ;
/// 4. « 3 bis », en **TDFN** et au **taux forfaitaire** : vente imposable sans
///    activité, en contre-prestations convenues seulement
///    ([`RaisonHorsMethode::ActiviteManquante`]), puis vente à option, chiffre
///    205, dans les deux modes ([`RaisonHorsMethode::OptionNonAdmise`]).
///
/// Les rangs 2 à 4 sont ceux de [`super::controler_lignes`], écrits une seule
/// fois (`refus_de_fond_du_code`, privée au module) ; le « 3 bis » est propre
/// à cette fonction.
///
/// **Laissé à l'appelant** : le rang 1 (code inconnu ou d'une autre société),
/// le genre ([`code_de_vente_admis`]), le taux à la date, et la question « un
/// code est-il exigé ? » ([`ServiceDocumentsCodes::est_servi`]) : ils lisent la
/// base ou ne relèvent pas du code. Aucune exception « code déjà porté » : un
/// code désactivé est refusé.
///
/// **L'option** au chiffre 205 est refusée en TDFN (art. 77 al. 3 OTVA) et au
/// taux forfaitaire (art. 97 al. 3 OTVA), quel que soit le mode (convenu ou
/// reçu : les deux alinéas ne distinguent pas), même quand les méthodes du code
/// comprennent la méthode (le jeu suisse d'avant l'Epic 86 déclare l'option
/// valable pour les trois méthodes). **Limite** : ces alinéas visent les
/// prestations de l'art. 21 al. 2 LTVA, ch. 1 à 24 et 27 à 31 en TDFN, ch. 1 à
/// 24, 27 et 29 à 31 au forfait ; les ch. 25 et 26, et le ch. 28 au forfait,
/// n'y sont pas. Kesh ne connaissant pas le chiffre de l'art. 21 d'une vente, le
/// refus au chiffre 205 est un peu plus large que la loi.
///
/// **L'activité** est exigée en TDFN et au taux forfaitaire, en
/// contre-prestations **convenues** seulement, l'année que
/// [`service_documents_codes`] rend [`ServiceDocumentsCodes::ServiParTdfn`]. En
/// reçu, la facture s'écrit sans code et l'exigence n'a pas d'objet.
///
/// **`a_une_activite`** : `vat_codes.activity_id` posé, lu avec le code
/// (`CodeLu` ne le porte pas).
pub fn premier_refus_de_fond(
    c: &CodeLu,
    a_une_activite: bool,
    statut: &StatutTva,
) -> Option<RefusDeCodeDeVente> {
    refus_de_fond_du_code(c, statut, PorteeDuControle::Vente { a_une_activite })
}

// ---------------------------------------------------------------------------
// L'écriture d'un taux (AC-6, C-4a-23)
// ---------------------------------------------------------------------------

/// La langue d'écriture d'un taux, remplie par l'appelant serveur depuis sa
/// `Locale` (`kesh-api`, `langue_taux`) : `kesh-core` ne dépend pas de
/// `kesh-i18n` (Q-4a-p7-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangueTaux {
    Fr,
    De,
    It,
    En,
}

/// Un taux écrit pour un message (AC-6, C-4a-23) : **les chaînes de l'écran**
/// pour la même locale — le nombre comme `formatSwissRate` (zéros de fin
/// retirés, virgule en français, point ailleurs), suivi d'une espace ordinaire
/// et du « % » des gabarits, **dans les quatre langues** (décision du
/// mainteneur sur #2053, Story 85-9) : `8,1 %` (fr), `8.1 %` (de, it, en).
/// Aucune espace insécable n'est produite. **Seule** fonction serveur
/// d'écriture d'un taux d'une pièce (messages ; le PDF des factures l'a reprise,
/// dans la colonne *TVA* et au pied, avec la story 85-11).
///
/// Le nombre est celui de [`crate::accounting::vat::taux_court`] (reprise de `main` v0.27.0 :
/// une seule écriture du nombre côté serveur, que le formulaire de TVA de
/// `kesh-report` emploie aussi) ; le PDF du formulaire de TVA y remplace
/// ensuite l'espace par son insécable (`INSECABLE`, `kesh-report`).
pub fn format_vat_rate(rate: &Decimal, langue: LangueTaux) -> String {
    let locale = match langue {
        LangueTaux::Fr => "fr",
        LangueTaux::De => "de",
        LangueTaux::It => "it",
        LangueTaux::En => "en",
    };
    format!("{} %", crate::accounting::vat::taux_court(*rate, locale))
}

// ---------------------------------------------------------------------------
// Pays et code (AC-12, C-4a-13)
// ---------------------------------------------------------------------------

/// Le territoire de la TVA suisse : la Suisse et la Principauté de
/// Liechtenstein (traité de 1994 ; Q-4a-2, à confirmer par le décideur TVA).
pub const TERRITOIRE_SUISSE: [&str; 2] = ["CH", "LI"];

/// Le cas de l'avertissement `VAT_CODE_COUNTRY_MISMATCH` (`details.case`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CasPays {
    /// Une ligne d'exportation ou de prestation à l'étranger (chiffres 220,
    /// 221) pour un client du territoire de la juridiction du code. Faux
    /// positif connu : une exonération partage le chiffre 220 (C-4a-13).
    ClientDuTerritoire,
    /// Une ligne imposable pour un client étranger qui a un numéro TVA.
    ClientEtrangerAvecNumero,
}

impl CasPays {
    /// La valeur de `details.case`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ClientDuTerritoire => "domestic_customer",
            Self::ClientEtrangerAvecNumero => "foreign_customer_with_vat_number",
        }
    }
}

/// L'avertissement pays et code d'une ligne (AC-12) : rien sans pays connu
/// (signaler seulement ce dont on est sûr), rien pour un code d'une juridiction
/// dont Kesh ne connaît pas le territoire.
pub fn avertissement_pays(
    code: &CodeLu,
    pays: Option<&str>,
    client_a_un_numero_tva: bool,
) -> Option<CasPays> {
    let pays = pays?;
    if !code.jurisdiction.est_suisse() {
        return None;
    }
    let du_territoire = TERRITOIRE_SUISSE.contains(&pays);
    if du_territoire
        && matches!(
            code.form_box,
            Some(CHIFFRE_EXONEREES | CHIFFRE_A_L_ETRANGER)
        )
    {
        return Some(CasPays::ClientDuTerritoire);
    }
    if !du_territoire && client_a_un_numero_tva && code.rate_category.is_some() {
        return Some(CasPays::ClientEtrangerAvecNumero);
    }
    None
}

/// Story 85-7a (registre C-0-17) — un code d'achat **sans impôt préalable** :
/// genre `purchase`, suisse, sans catégorie de taux ni chiffre du formulaire. Lu
/// par le genre, la catégorie et le chiffre, jamais par un nom.
pub fn est_sans_impot_prealable(c: &CodeLu) -> bool {
    c.kind == VatCodeKind::Purchase
        && c.jurisdiction.est_suisse()
        && c.rate_category.is_none()
        && c.form_box.is_none()
}

/// Story 85-7a (C-0-17) — l'avertissement « fournisseur étranger, ligne sans
/// impôt préalable » : une prestation acquise à l'étranger appelle peut-être
/// l'impôt sur les acquisitions (art. 45 LTVA). Seulement si le pays du
/// fournisseur est **connu** et hors du territoire suisse (signaler ce dont on
/// est sûr) ; jamais un refus.
pub fn avertir_fournisseur_etranger(code: &CodeLu, pays_du_fournisseur: Option<&str>) -> bool {
    est_sans_impot_prealable(code)
        && pays_du_fournisseur.is_some_and(|p| !TERRITOIRE_SUISSE.contains(&p))
}

// ---------------------------------------------------------------------------
// L'écriture codée d'une vente (AC-8)
// ---------------------------------------------------------------------------

/// Story 85-7a (revue de code P1, L3) — **la** numérotation des groupes d'un
/// document codé : un groupe par code, numérotés de 1 à n dans l'ordre
/// croissant des identifiants (AC-8 de 85-4a). Lue par l'écriture d'une vente,
/// le pré-contrôle des positions (vente et achat) et l'écriture d'achat.
/// Au-delà de `i16::MAX` codes distincts (inatteignable : une pièce n'a pas tant
/// de lignes), le numéro sature.
pub fn groupes_des_codes(codes: impl IntoIterator<Item = i64>) -> BTreeMap<i64, i16> {
    codes
        .into_iter()
        .collect::<BTreeSet<i64>>()
        .into_iter()
        .enumerate()
        .map(|(i, c)| (c, i16::try_from(i + 1).unwrap_or(i16::MAX)))
        .collect()
}

/// Une ligne chiffrée d'une facture telle que l'écriture codée la lit
/// (pièce `per_line`, C-4a-25).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneDeVenteCodee {
    /// Position de la ligne de facture (départage des bases d'une même clé).
    pub position: i32,
    /// Compte de produit effectif.
    pub compte_id: i64,
    /// Code TVA de la ligne.
    pub code_id: i64,
    /// `line_total` (hors taxe).
    pub montant: Decimal,
    /// Story 86-4a (AC-5) — la TVA arrondie **de la ligne**, calculée par
    /// l'appelant avec la fonction même que le pied somme en `per_line`
    /// (`line_vat_amount`). Lue par [`assembler_vente_tdfn`] seulement (base =
    /// `montant + tva`) ; [`assembler_vente_codee`] l'ignore.
    pub tva: Decimal,
}

/// Une ligne de crédit de l'écriture codée d'une vente (base ou TVA).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditDeVenteCode {
    pub compte_id: i64,
    pub credit: Decimal,
    pub vat: LineVat,
}

/// Les crédits codés de l'écriture d'une vente (AC-8), **dans l'ordre** : les
/// bases, une par (compte, code) triées par `(compte, code)` — ou, pour une
/// pièce `per_line` (`lignes` donné), une par ligne chiffrée triées par
/// `(compte, code, position)` (C-4a-25) — puis une ligne de TVA par (code, taux)
/// au montant non nul, sur `compte_tva`, triées par groupe puis taux.
/// `vat_group` : 1 à n dans l'ordre croissant des identifiants de code, un
/// groupe par code. Les montants de TVA sont ceux du pied (`par_code`, 85-3).
///
/// Refus (`Err`, message) : une part du pied sans compte ou sans code, ou une
/// ligne `per_line` sans code — la validation l'a refusée avant (`VAT_CODE_REQUIRED`).
pub fn assembler_vente_codee(
    pied: &Pied,
    lignes: Option<&[LigneDeVenteCodee]>,
    compte_tva: i64,
) -> Result<Vec<CreditDeVenteCode>, String> {
    let parts = PartsDuPied::lire(pied)?;
    let mut sortie = parts.bases(lignes, |(net, _)| net, |l| l.montant)?;
    let mut impots: Vec<(i16, Decimal, i64, Decimal)> = Vec::new();
    for ((code, taux), montant) in &parts.tva {
        if *montant > Decimal::ZERO {
            impots.push((parts.groupe_de(*code)?, *taux, *code, *montant));
        }
    }
    impots.sort_by_key(|(g, taux, _, _)| (*g, *taux));
    for (group, _, code, montant) in impots {
        sortie.push(CreditDeVenteCode {
            compte_id: compte_tva,
            credit: montant,
            vat: LineVat {
                code_id: code,
                role: VatLineRole::Tax,
                group,
                base_amount: None,
                activity_id: None,
            },
        });
    }
    Ok(sortie)
}

/// Story 86-4a (AC-5, C-4a-10) — les crédits de l'écriture d'une vente d'une
/// année **en TDFN** (ou au taux forfaitaire) : **les bases de
/// [`assembler_vente_codee`]** — mêmes clés (compte, code), même tri, même
/// groupe par code —, chacune **TVA comprise**, et **aucune** ligne de TVA ni
/// compte de TVA.
///
/// - pièce `per_rate` (`lignes` = `None`) : base d'une clé = Σ, sur les taux du
///   pied, de `net + tva` de sa part (`CodePied`) — la TVA que le pied a déjà
///   répartie (celle que le PDF imprime), **jamais répartie une seconde fois** ;
/// - pièce `per_line` : une base par ligne chiffrée = `montant + tva` de la
///   ligne ([`LigneDeVenteCodee::tva`]) ; **garde** : pour chaque clé, Σ des
///   `tva` de ses lignes = Σ des `CodePied.tva` de la clé, sinon `Err`.
///
/// Invariant : Σ des bases = `Pied.brut`. Aucune fonction de répartition n'est
/// appelée ici.
pub fn assembler_vente_tdfn(
    pied: &Pied,
    lignes: Option<&[LigneDeVenteCodee]>,
) -> Result<Vec<CreditDeVenteCode>, String> {
    let parts = PartsDuPied::lire(pied)?;
    if let Some(lignes) = lignes {
        let mut tva_des_lignes: BTreeMap<(i64, i64), Decimal> = BTreeMap::new();
        for l in lignes.iter().filter(|l| l.montant > Decimal::ZERO) {
            *tva_des_lignes.entry((l.compte_id, l.code_id)).or_default() += l.tva;
        }
        for (cle, (_, tva_du_pied)) in &parts.bases {
            let des_lignes = tva_des_lignes.get(cle).copied().unwrap_or_default();
            if des_lignes != *tva_du_pied {
                return Err(format!(
                    "TVA des lignes {des_lignes} ≠ TVA du pied {tva_du_pied} pour (compte, code) {cle:?}"
                ));
            }
        }
    }
    parts.bases(lignes, |(net, tva)| net + tva, |l| l.montant + l.tva)
}

/// Les parts du pied telles que les deux assembleurs d'une vente les lisent :
/// `(net, tva)` par (compte, code), TVA par (code, taux), groupe par code.
struct PartsDuPied {
    bases: BTreeMap<(i64, i64), (Decimal, Decimal)>,
    tva: BTreeMap<(i64, Decimal), Decimal>,
    groupes: BTreeMap<i64, i16>,
}

impl PartsDuPied {
    /// Lit le pied ; `Err` pour une part sans compte ou sans code.
    fn lire(pied: &Pied) -> Result<Self, String> {
        let mut bases: BTreeMap<(i64, i64), (Decimal, Decimal)> = BTreeMap::new();
        let mut tva: BTreeMap<(i64, Decimal), Decimal> = BTreeMap::new();
        for t in &pied.par_taux {
            for p in &t.par_code {
                let (Some(compte), Some(code)) = (p.compte_id, p.code_id) else {
                    return Err(format!(
                        "part du pied sans compte ou sans code (taux {}, net {})",
                        t.taux, p.net
                    ));
                };
                let e = bases.entry((compte, code)).or_default();
                e.0 += p.net;
                e.1 += p.tva;
                *tva.entry((code, t.taux)).or_default() += p.tva;
            }
        }
        let groupes = groupes_des_codes(bases.keys().map(|(_, code)| *code));
        Ok(Self {
            bases,
            tva,
            groupes,
        })
    }

    fn groupe_de(&self, code: i64) -> Result<i16, String> {
        self.groupes
            .get(&code)
            .copied()
            .ok_or_else(|| format!("code {code} des lignes absent du pied"))
    }

    /// Les lignes de base, dans l'ordre de l'AC-8 de 85-4a : par clé
    /// (compte, code) pour une pièce `per_rate`, par ligne chiffrée triée par
    /// `(compte, code, position)` pour une pièce `per_line`. Le montant d'une
    /// base vient de `de_la_part` (pièce `per_rate`) ou de `de_la_ligne`.
    fn bases(
        &self,
        lignes: Option<&[LigneDeVenteCodee]>,
        de_la_part: impl Fn((Decimal, Decimal)) -> Decimal,
        de_la_ligne: impl Fn(&LigneDeVenteCodee) -> Decimal,
    ) -> Result<Vec<CreditDeVenteCode>, String> {
        let base_vat = |code: i64| -> Result<LineVat, String> {
            Ok(LineVat {
                code_id: code,
                role: VatLineRole::Base,
                group: self.groupe_de(code)?,
                base_amount: None,
                activity_id: None,
            })
        };
        let mut sortie = Vec::new();
        match lignes {
            None => {
                for ((compte, code), part) in &self.bases {
                    if part.0 > Decimal::ZERO {
                        sortie.push(CreditDeVenteCode {
                            compte_id: *compte,
                            credit: de_la_part(*part),
                            vat: base_vat(*code)?,
                        });
                    }
                }
            }
            Some(lignes) => {
                let mut triees: Vec<&LigneDeVenteCodee> = lignes
                    .iter()
                    .filter(|l| l.montant > Decimal::ZERO)
                    .collect();
                triees.sort_by_key(|l| (l.compte_id, l.code_id, l.position));
                for l in triees {
                    sortie.push(CreditDeVenteCode {
                        compte_id: l.compte_id,
                        credit: de_la_ligne(l),
                        vat: base_vat(l.code_id)?,
                    });
                }
            }
        }
        Ok(sortie)
    }
}

#[cfg(test)]
#[path = "vat_lines_documents_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "vat_lines_refus_vente_tests.rs"]
mod refus_vente_tests;
