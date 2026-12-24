//! Story 85-4a (Epic 85, TVA-5) — les règles pures des **documents de vente
//! codés**, réexportées par [`super`] (`kesh_core::accounting::vat_lines::…`).
//!
//! - [`GenreDeDocument`] et [`code_de_vente_admis`] — le contrôle de genre d'un
//!   code posé sur un article ou une ligne de facture (AC-1, C-4a-5, C-4a-19) ;
//!   **une seule définition**, lue par la proposition et par les contrôles ;
//! - [`service_documents_codes`] — le prédicat partagé « année servie en
//!   documents codés » (AC-8, C-4a-20), seul endroit où la condition s'écrit ;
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

use super::{CodeLu, LineVat, VatLineRole};
use crate::accounting::pied::Pied;
use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_form::{CHIFFRE_A_L_ETRANGER, CHIFFRE_DIMINUTIONS, CHIFFRE_EXONEREES};
use crate::accounting::vat_settings::{StatutTva, VatConsideration};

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
    !(est_sans_impot_prealable(c) && methode != VatMethod::Effective)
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
    admis: impl Fn(&CodeLu) -> bool,
) -> Option<(i64, &CodeLu)> {
    equivalences
        .iter()
        .find(|(m, _, cible)| {
            *m == methode && cible.active && cible.methods.contains(methode) && admis(cible)
        })
        .map(|(_, id, cible)| (*id, cible))
}

// ---------------------------------------------------------------------------
// Le prédicat « année servie en documents codés » (AC-8, C-4a-20)
// ---------------------------------------------------------------------------

/// Pourquoi une date assujettie n'est pas servie en documents codés. **Forme
/// d'aujourd'hui** : la story 86-4a la remplace (TDFN et forfait en convenu
/// deviennent servis, `Received { au_taux_net }` en reçu) ; aucun site ne lit
/// ses variantes ailleurs que par [`RaisonNonServi::code`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaisonNonServi {
    /// Méthode des taux de la dette fiscale nette.
    NetTaxRate,
    /// Méthode des taux forfaitaires.
    FlatRate,
    /// Contre-prestations reçues.
    Received,
}

impl RaisonNonServi {
    /// La valeur de `details.reason` de l'avertissement `VAT_DOCUMENT_NOT_CODED`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NetTaxRate => "net_tax_rate",
            Self::FlatRate => "flat_rate",
            Self::Received => "received",
        }
    }
}

/// Le verdict du prédicat partagé (AC-8). Ni `#[non_exhaustive]` ni bras `_ =>`
/// chez les appelants : une variante neuve (86-4a : `ServiAuTauxNet`) doit
/// rougir à la compilation de chaque site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceDocumentsCodes {
    /// La date n'est pas assujettie.
    NonAssujetti,
    /// Méthode effective, contre-prestations convenues : les documents sont codés.
    Servi,
    /// Date assujettie, documents non codés pour la raison donnée.
    NonServi(RaisonNonServi),
}

impl ServiceDocumentsCodes {
    /// `true` si les documents de la date s'écrivent codés.
    pub fn est_servi(&self) -> bool {
        match self {
            Self::Servi => true,
            Self::NonAssujetti | Self::NonServi(_) => false,
        }
    }

    /// `true` si la société est assujettie **en méthode effective** à la date
    /// (C-4a-26) : la clause que 85-5 lit sans la réécrire. Vrai pour `Servi` et
    /// pour le mode reçu en méthode effective.
    pub fn est_assujetti_en_methode_effective(&self) -> bool {
        match self {
            Self::Servi => true,
            Self::NonServi(r) => match r {
                RaisonNonServi::Received => true,
                RaisonNonServi::NetTaxRate | RaisonNonServi::FlatRate => false,
            },
            Self::NonAssujetti => false,
        }
    }
}

/// **Le** prédicat « année servie en documents codés » (AC-8, C-4a-20), pur :
/// l'appelant lit le statut à la date du document (`vat_settings::status_at_on`).
/// Date non assujettie → `NonAssujetti` ; sinon **la méthode décide d'abord**
/// (TDFN, forfait : non servi pour la raison de la méthode, même en mode reçu),
/// puis le mode (convenu → `Servi`, reçu → `NonServi(Received)`).
///
/// Tant que `VatMethod::impot_au_decompte` (86-3) n'existe pas, la méthode se
/// juge par ce `match`, **dans cette seule fonction**.
pub fn service_documents_codes(statut: &StatutTva) -> ServiceDocumentsCodes {
    match statut {
        StatutTva::NonAssujetti { .. } => ServiceDocumentsCodes::NonAssujetti,
        StatutTva::Assujetti { reglage, .. } => match reglage.method {
            VatMethod::NetTaxRate => ServiceDocumentsCodes::NonServi(RaisonNonServi::NetTaxRate),
            VatMethod::FlatRate => ServiceDocumentsCodes::NonServi(RaisonNonServi::FlatRate),
            VatMethod::Effective => match reglage.consideration {
                VatConsideration::Agreed => ServiceDocumentsCodes::Servi,
                VatConsideration::Received => {
                    ServiceDocumentsCodes::NonServi(RaisonNonServi::Received)
                }
            },
        },
    }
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
    // Bases par (compte, code) et TVA par (code, taux), depuis le pied.
    let mut bases: BTreeMap<(i64, i64), Decimal> = BTreeMap::new();
    let mut tva: BTreeMap<(i64, Decimal), Decimal> = BTreeMap::new();
    let mut codes: BTreeSet<i64> = BTreeSet::new();
    for t in &pied.par_taux {
        for p in &t.par_code {
            let (Some(compte), Some(code)) = (p.compte_id, p.code_id) else {
                return Err(format!(
                    "part du pied sans compte ou sans code (taux {}, net {})",
                    t.taux, p.net
                ));
            };
            codes.insert(code);
            *bases.entry((compte, code)).or_default() += p.net;
            *tva.entry((code, t.taux)).or_default() += p.tva;
        }
    }
    let groupes = groupes_des_codes(codes.iter().copied());
    let groupe_de = |code: i64| -> Result<i16, String> {
        groupes
            .get(&code)
            .copied()
            .ok_or_else(|| format!("code {code} des lignes absent du pied"))
    };
    let base_vat = |code: i64| -> Result<LineVat, String> {
        Ok(LineVat {
            code_id: code,
            role: VatLineRole::Base,
            group: groupe_de(code)?,
            base_amount: None,
        })
    };
    let mut sortie = Vec::new();
    match lignes {
        None => {
            for ((compte, code), net) in &bases {
                if *net > Decimal::ZERO {
                    sortie.push(CreditDeVenteCode {
                        compte_id: *compte,
                        credit: *net,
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
                    credit: l.montant,
                    vat: base_vat(l.code_id)?,
                });
            }
        }
    }
    let mut impots: Vec<(i16, Decimal, i64, Decimal)> = Vec::new();
    for ((code, taux), montant) in &tva {
        if *montant > Decimal::ZERO {
            impots.push((groupe_de(*code)?, *taux, *code, *montant));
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
            },
        });
    }
    Ok(sortie)
}

#[cfg(test)]
#[path = "vat_lines_documents_tests.rs"]
mod tests;
