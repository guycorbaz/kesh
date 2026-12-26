//! Activités TVA et taux nets — règles pures (Story 86-1a, Epic 86, TDFN et taux forfaitaires).
//!
//! Une **activité** porte le numéro de l'élément `activityID` d'eCH-0217 (cinq chiffres, ou un
//! code technique `T` suivi de quatre chiffres, norme § 5.3.11 et tableau 15) et un libellé ; son
//! **taux net** est le taux que l'AFC applique à l'activité pour une année (`vat_net_rates`), en
//! méthode des taux de la dette fiscale nette (TDFN) ou des taux forfaitaires. « Un code n'est pas
//! un taux » : le code TVA d'activité dit l'activité et le taux légal affiché, le taux net se lit
//! pour l'année de la ligne.
//!
//! Ce module est **sans I/O** : il juge une activité ([`valider_activite`]), un taux net
//! ([`valider_taux_net`]) et le désaccord de méthode entre un taux et le réglage de son année
//! ([`avertissements_taux_net`], jamais bloquant). Les refus HTTP, l'audit et la proposition des
//! codes d'activité sont posés par les routes (Story 86-1b).
//!
//! La forme du numéro se lit par [`kesh_vat::ActivityId::parse`] et le taux d'un code technique
//! par [`kesh_vat::technical_rate`] : aucune seconde expression de la norme ici.

use std::fmt;
use std::str::FromStr;

use kesh_vat::{ActivityId, TaxRate};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use super::juridiction::Juridiction;
use super::vat_codes::{LABEL_MAX_LEN, MethodSet, VatCodeKind, VatMethod};

/// Longueur maximale du libellé d'une activité, en caractères (`vat_activities.label`,
/// `VARCHAR(128)`).
pub const LIBELLE_ACTIVITE_MAX: usize = 128;

/// Refus d'une activité (règle pure ; `400 VAT_ACTIVITY_INVALID` en 86-1b).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VatActivityRuleError {
    /// Numéro qui n'a pas la forme d'un `activityID` (cinq chiffres, ou `T` + quatre chiffres).
    #[error("numéro d'activité invalide : cinq chiffres, ou T suivi de quatre chiffres")]
    NumeroInvalide,
    /// Code technique (`T…`) absent du tableau 15 de la norme : le contrôle du XML le refuserait.
    #[error("code d'activité technique inconnu de la norme eCH-0217")]
    NumeroTechniqueInconnu,
    /// Libellé vide (après suppression des espaces).
    #[error("le libellé de l'activité est requis")]
    LibelleRequis,
    /// Libellé de plus de [`LIBELLE_ACTIVITE_MAX`] caractères.
    #[error("le libellé de l'activité dépasse {LIBELLE_ACTIVITE_MAX} caractères")]
    LibelleTropLong,
}

impl VatActivityRuleError {
    /// Le champ JSON en cause (`details.field` en 86-1b).
    pub fn champ(&self) -> &'static str {
        match self {
            Self::NumeroInvalide | Self::NumeroTechniqueInconnu => "activityNumber",
            Self::LibelleRequis | Self::LibelleTropLong => "label",
        }
    }

    /// Le motif stable (`details.reason` de `400 VAT_ACTIVITY_INVALID` en 86-1b).
    pub fn raison(&self) -> &'static str {
        match self {
            Self::NumeroInvalide => "invalid_format",
            Self::NumeroTechniqueInconnu => "unknown_technical_id",
            Self::LibelleRequis => "label_required",
            Self::LibelleTropLong => "label_too_long",
        }
    }
}

/// Juge une activité : numéro au format `activityID` (lu par [`ActivityId::parse`]), code
/// technique connu de la norme, libellé non vide d'au plus [`LIBELLE_ACTIVITE_MAX`] caractères.
/// Aucune autre règle : Kesh ne connaît pas la liste des numéros « officiels ».
pub fn valider_activite(numero: &str, libelle: &str) -> Result<(), VatActivityRuleError> {
    let id = ActivityId::parse(numero).map_err(|_| VatActivityRuleError::NumeroInvalide)?;
    if id.is_technical() && kesh_vat::technical_rate(&id).is_none() {
        return Err(VatActivityRuleError::NumeroTechniqueInconnu);
    }
    if libelle.trim().is_empty() {
        return Err(VatActivityRuleError::LibelleRequis);
    }
    if libelle.chars().count() > LIBELLE_ACTIVITE_MAX {
        return Err(VatActivityRuleError::LibelleTropLong);
    }
    Ok(())
}

/// Refus d'un taux net (règle pure ; `400 VAT_NET_RATE_INVALID` ou
/// `400 VAT_NET_RATE_TECHNICAL_MISMATCH` en 86-1b).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VatNetRateRuleError {
    /// Méthode qui n'est ni `net_tax_rate` ni `flat_rate` (`effective` comprise).
    #[error("méthode de taux net invalide : net_tax_rate ou flat_rate")]
    MethodeInvalide,
    /// Taux nul, négatif ou supérieur à 100 %.
    #[error("le taux net doit être supérieur à 0 et au plus 100")]
    TauxHorsBornes,
    /// Taux de plus de deux décimales significatives.
    #[error("le taux net a au plus deux décimales")]
    TauxTropPrecis,
    /// Code technique dont le taux n'est pas celui que fixe la norme.
    #[error("le code technique porte le taux fixé par la norme ({attendu} centièmes)")]
    TauxTechniqueDifferent {
        /// Le taux de la norme, en centièmes de pour cent (`300` pour 3,00 %).
        attendu: u32,
    },
}

impl VatNetRateRuleError {
    /// Le champ JSON en cause (`details.field` en 86-1b).
    pub fn champ(&self) -> &'static str {
        match self {
            Self::MethodeInvalide => "method",
            Self::TauxHorsBornes | Self::TauxTropPrecis | Self::TauxTechniqueDifferent { .. } => {
                "rate"
            }
        }
    }

    /// Le motif stable (`details.reason` en 86-1b ; `TauxTechniqueDifferent` devient le code
    /// `VAT_NET_RATE_TECHNICAL_MISMATCH`, son motif n'est rendu que par cohérence).
    pub fn raison(&self) -> &'static str {
        match self {
            Self::MethodeInvalide => "method_invalid",
            Self::TauxHorsBornes => "rate_out_of_range",
            Self::TauxTropPrecis => "rate_too_precise",
            Self::TauxTechniqueDifferent { .. } => "technical_rate_mismatch",
        }
    }
}

/// Juge un taux net : méthode lue par [`VatMethod::from_str`] et limitée à `net_tax_rate` ou
/// `flat_rate` ; taux `> 0` et `≤ 100`, au plus deux décimales significatives (normalisé avant le
/// contrôle : `2.50` et `2.500` admis, `2.555` refusé — la colonne `DECIMAL(5,2)` n'arrondit donc
/// jamais en silence) ; pour un code technique, le taux de la norme ([`kesh_vat::technical_rate`]),
/// quelle que soit la méthode (Q-1-2). Rend la méthode lue.
pub fn valider_taux_net(
    numero: &ActivityId,
    rate: Decimal,
    method: &str,
) -> Result<VatMethod, VatNetRateRuleError> {
    let methode = VatMethod::from_str(method)
        .ok()
        .filter(|m| m.impot_au_decompte())
        .ok_or(VatNetRateRuleError::MethodeInvalide)?;
    if rate <= Decimal::ZERO || rate > Decimal::ONE_HUNDRED {
        return Err(VatNetRateRuleError::TauxHorsBornes);
    }
    let normalise = rate.normalize();
    if normalise.scale() > 2 {
        return Err(VatNetRateRuleError::TauxTropPrecis);
    }
    if let Some(norme) = kesh_vat::technical_rate(numero) {
        // Le taux tient en centièmes (≤ 100,00 et deux décimales au plus) : 10 000 au plus.
        let centiemes = (normalise * Decimal::ONE_HUNDRED)
            .to_u32()
            .and_then(|h| TaxRate::from_hundredths(h).ok());
        if centiemes != Some(norme) {
            return Err(VatNetRateRuleError::TauxTechniqueDifferent {
                attendu: norme.hundredths(),
            });
        }
    }
    Ok(methode)
}

/// Avertissement sur un taux net (jamais bloquant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvertissementTauxNet {
    /// Le taux est d'une autre méthode que celle que règle l'année (`vat_years`), `effective`
    /// comprise : `VAT_NET_RATE_METHOD_MISMATCH`.
    MethodeDifferente {
        /// Méthode du taux.
        method: VatMethod,
        /// Méthode du réglage de l'année.
        methode_de_l_annee: VatMethod,
    },
    /// Story 86-5a2 (AC-8) — le taux (ou sa méthode) d'une année change, ou il
    /// se crée ou se supprime, alors qu'un décompte **déposé** de l'année compte
    /// une ligne de l'activité **à un autre taux que le nouveau** — le taux
    /// déposé, non la valeur précédente (Story 86-9, R-16a :
    /// `vat_returns::decompte_depose_a_un_autre_taux`) :
    /// `VAT_NET_RATE_CHANGED_AFTER_FILING`. Le taux
    /// s'écrit quand même ; le décompte déposé reste tel que déposé (décision du
    /// décideur TVA du 2026-12-17 : avertir, jamais refuser). Vaut pour toute
    /// méthode de taux. Rendu par `vat_returns::avertissement_taux_net_apres_depot`,
    /// jamais par [`avertissements_taux_net`].
    ChangeApresDepot {
        /// L'année du taux.
        year: i32,
        /// Le premier décompte déposé qui compte l'activité à un autre taux.
        vat_return_id: i64,
        /// Début de sa période.
        period_start: chrono::NaiveDate,
        /// Fin de sa période.
        period_end: chrono::NaiveDate,
    },
}

impl AvertissementTauxNet {
    /// Le code stable de l'avertissement.
    pub fn code(&self) -> &'static str {
        match self {
            Self::MethodeDifferente { .. } => "VAT_NET_RATE_METHOD_MISMATCH",
            Self::ChangeApresDepot { .. } => "VAT_NET_RATE_CHANGED_AFTER_FILING",
        }
    }
}

impl fmt::Display for AvertissementTauxNet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Les avertissements d'un taux net de méthode `method` pour une année dont le réglage porte
/// `methode_de_l_annee` (`None` : l'année n'a pas de réglage, aucun avertissement). Seul juge du
/// désaccord de méthode (86-1b au `PUT` et à la lecture, 86-3 à la saisie, 86-5a1 au formulaire) ;
/// jamais bloquant.
pub fn avertissements_taux_net(
    method: VatMethod,
    methode_de_l_annee: Option<VatMethod>,
) -> Vec<AvertissementTauxNet> {
    match methode_de_l_annee {
        Some(annee) if annee != method => vec![AvertissementTauxNet::MethodeDifferente {
            method,
            methode_de_l_annee: annee,
        }],
        _ => Vec::new(),
    }
}

// --- Story 86-1b (AC-1) : proposition des codes d'activité -------------------

/// Les catégories de taux pour lesquelles un code d'activité est proposé, avec le
/// suffixe de son code court (C-1-4, C-0-9) : des noms de **catégorie** du modèle
/// (`rate_category`), jamais des noms de code. Une catégorie propre à la société
/// n'est pas proposée (code à créer à la main).
pub const CATEGORIES_PROPOSEES: [(&str, &str); 3] =
    [("normal", ""), ("reduced", "RED"), ("special", "HEB")];

/// Préfixe du code court proposé (`ACT<numéro><suffixe>`, au plus 11 caractères).
pub const PREFIXE_CODE_PROPOSE: &str = "ACT";

/// Une activité telle que la proposition la lit (`kesh-core` ne connaît pas
/// l'entité de `kesh-db` ; la route le remplit depuis `VatActivity`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiviteExistante {
    /// Identifiant de l'activité.
    pub id: i64,
    /// Numéro (`activityID`).
    pub numero: String,
    /// Libellé.
    pub libelle: String,
    /// Active ?
    pub active: bool,
}

/// Un code TVA de la société tel que la proposition le lit (distinct de
/// `vat_lines::CodeLu`, qui n'a ni identifiant ni nom).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeExistant {
    /// Identifiant.
    pub id: i64,
    /// Code court (sert seulement à dire si le code proposé est déjà pris).
    pub code: String,
    /// Genre.
    pub kind: VatCodeKind,
    /// Chiffre fixe du formulaire, ou aucun.
    pub form_box: Option<u16>,
    /// Catégorie de taux.
    pub rate_category: Option<String>,
    /// Juridiction.
    pub juridiction: Juridiction,
    /// Activité portée, ou aucune.
    pub activity_id: Option<i64>,
    /// Méthodes de validité.
    pub methods: MethodSet,
    /// Actif ?
    pub active: bool,
    /// Équivalences portées : `(méthode, code équivalent)`.
    pub equivalences: Vec<(VatMethod, i64)>,
}

/// Ce que la route fournit à la proposition.
pub struct ContexteProposition<'a> {
    /// La société peut-elle décompter au taux forfaitaire (association,
    /// conception § 1.4) ? Sinon, aucune équivalence `flat_rate` n'est proposée
    /// (C-1-13).
    pub flat_rate_admis: bool,
    /// Le libellé proposé pour un libellé d'activité (« Ventes — … », lu au
    /// catalogue dans la langue comptable de la société, C-1-12).
    pub libelle_du_code: &'a dyn Fn(&str) -> String,
}

/// Un code d'activité proposé (rien n'est créé : l'utilisateur confirme).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePropose {
    /// Code court proposé.
    pub code: String,
    /// Libellé proposé (au plus [`LABEL_MAX_LEN`] caractères).
    pub label: String,
    /// Genre : toujours `sale`.
    pub kind: VatCodeKind,
    /// Catégorie, dans la graphie des taux de la société.
    pub rate_category: String,
    /// Méthodes : TDFN et taux forfaitaire.
    pub methods: MethodSet,
    /// L'activité.
    pub activity_id: i64,
    /// Part déductible : 100.
    pub deductible_pct: Decimal,
    /// Présélectionné (catégorie `normal` seule).
    pub selected: bool,
    /// Le code court existe déjà dans la société.
    pub code_taken: bool,
    /// Équivalences du code proposé : `effective → <code de vente>`.
    pub equivalences: Vec<(VatMethod, i64)>,
    /// Équivalences à ajouter au code de vente : `(code de vente, méthode)`,
    /// pointant vers le code proposé.
    pub reverse_equivalences: Vec<(i64, VatMethod)>,
    /// Les codes de vente candidats (zéro, un ou plusieurs).
    pub equivalence_candidates: Vec<i64>,
    /// Les équivalences inverses que le candidat porte déjà (jamais remplacées) :
    /// `(code de vente, méthode)`.
    pub existing_equivalences: Vec<(i64, VatMethod)>,
}

/// La proposition des codes d'activité.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PropositionDeCodes {
    /// Les codes proposés, dans l'ordre de [`CATEGORIES_PROPOSEES`].
    pub codes: Vec<CodePropose>,
}

/// Story 86-1b (AC-1) — propose les codes d'activité d'une activité : un code par
/// catégorie de [`CATEGORIES_PROPOSEES`] présente parmi `categories` (les
/// catégories des taux `CH` de la société), avec ses équivalences quand un seul
/// code de vente suisse s'y prête. « Un appariement propose, il ne crée jamais » :
/// zéro ou plusieurs candidats, aucune équivalence ; une équivalence inverse déjà
/// portée n'est jamais remplacée. Aucun nom de code n'est lu : le candidat se
/// trouve par genre, chiffre, catégorie, juridiction et activité. Une activité
/// inactive n'a pas de proposition (C-1b-4).
pub fn proposer_codes(
    activite: &ActiviteExistante,
    categories: &[String],
    codes: &[CodeExistant],
    contexte: &ContexteProposition<'_>,
) -> PropositionDeCodes {
    if !activite.active {
        return PropositionDeCodes::default();
    }
    let methodes_visees: &[VatMethod] = if contexte.flat_rate_admis {
        &[VatMethod::NetTaxRate, VatMethod::FlatRate]
    } else {
        &[VatMethod::NetTaxRate]
    };
    let label: String = (contexte.libelle_du_code)(&activite.libelle)
        .chars()
        .take(LABEL_MAX_LEN)
        .collect();
    let meme = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let mut proposes = Vec::new();
    for (nom, suffixe) in CATEGORIES_PROPOSEES {
        let Some(categorie) = categories.iter().find(|c| meme(c, nom)) else {
            continue;
        };
        let code = format!("{PREFIXE_CODE_PROPOSE}{}{suffixe}", activite.numero);
        let code_taken = codes.iter().any(|c| meme(&c.code, &code));
        // Candidat : vente suisse sans chiffre, active, sans activité, de la
        // catégorie, valide en `effective` et non valide en TDFN (la méthode
        // visée de toute proposition).
        let candidats: Vec<&CodeExistant> = codes
            .iter()
            .filter(|c| {
                c.active
                    && c.kind == VatCodeKind::Sale
                    && c.form_box.is_none()
                    && c.rate_category.as_deref().is_some_and(|r| meme(r, nom))
                    && c.juridiction == Juridiction::CH
                    && c.activity_id.is_none()
                    && c.methods.effective
                    && !c.methods.net_tax_rate
            })
            .collect();
        let mut equivalences = Vec::new();
        let mut reverse_equivalences = Vec::new();
        let mut existing_equivalences = Vec::new();
        if let [cible] = candidats.as_slice() {
            equivalences.push((VatMethod::Effective, cible.id));
            for m in methodes_visees {
                if cible.methods.contains(*m) {
                    continue;
                }
                if cible.equivalences.iter().any(|(em, _)| em == m) {
                    existing_equivalences.push((cible.id, *m));
                } else {
                    reverse_equivalences.push((cible.id, *m));
                }
            }
        }
        proposes.push(CodePropose {
            code,
            label: label.clone(),
            kind: VatCodeKind::Sale,
            rate_category: categorie.clone(),
            methods: MethodSet {
                effective: false,
                net_tax_rate: true,
                flat_rate: true,
            },
            activity_id: activite.id,
            deductible_pct: Decimal::ONE_HUNDRED,
            selected: nom == "normal",
            code_taken,
            equivalences,
            reverse_equivalences,
            equivalence_candidates: candidats.iter().map(|c| c.id).collect(),
            existing_equivalences,
        });
    }
    PropositionDeCodes { codes: proposes }
}

#[cfg(test)]
#[path = "vat_activities_tests.rs"]
mod tests;
