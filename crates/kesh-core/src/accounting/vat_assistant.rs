//! L'assistant de TVA de la saisie (Story 82-1a, #396 b et c) — fonction pure,
//! sans I/O.
//!
//! Depuis le montant d'une pièce, sa TVA facturée et ses comptes, [`proposer_lignes`]
//! rend les lignes codées de l'écriture selon le réglage TVA de la date :
//!
//! - **méthode effective** (conception § 1.3) : base codée en rôle `base`, ligne de
//!   TVA en rôle `tax` au compte de TVA désigné, la TVA **facturée** prise telle
//!   quelle (#396 c : jamais recalculée ; l'écart s'avertit par
//!   `vat_lines::controler_lignes`), sinon calculée au taux de la date ;
//! - **TDFN et taux forfaitaire** (conception § 1.4) : aucune ligne de TVA, la
//!   base TVA comprise ;
//! - **déductibilité partielle** (conception § 3.1) : la part non déductible
//!   s'ajoute à la charge, ligne ordinaire sans `vat` ([`scinder_tva`]) ;
//! - **hors assujettissement** : deux lignes, sans TVA.
//!
//! La fonction ne lit rien : le statut, le code et son taux, et le compte de TVA
//! désigné ([`CompteTva`]) lui sont donnés par la route
//! (`POST /api/v1/journal-entries/vat-assistant`). L'écriture rendue est
//! équilibrée par construction et ne porte aucune ligne à zéro.
//!
//! [`scinder_tva`]: crate::accounting::vat_lines::scinder_tva

use rust_decimal::Decimal;

use crate::accounting::vat::{line_vat_amount, vat_from_gross};
use crate::accounting::vat_codes::VatCodeKind;
use crate::accounting::vat_lines::{CodeLu, LineVat, VatLineRole, scinder_tva};
use crate::accounting::vat_settings::{MotifNonAssujetti, StatutTva};
use crate::types::Money;

/// Achat ou vente : le genre de la pièce saisie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreAssistant {
    /// Un achat : charge (ou immobilisation) au débit, impôt préalable.
    Achat,
    /// Une vente : produit au crédit, TVA due.
    Vente,
}

impl GenreAssistant {
    /// Représentation JSON (`purchase`, `sale`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Achat => "purchase",
            Self::Vente => "sale",
        }
    }

    /// Le genre de code qui correspond (règle 3).
    pub fn genre_de_code(&self) -> VatCodeKind {
        match self {
            Self::Achat => VatCodeKind::Purchase,
            Self::Vente => VatCodeKind::Sale,
        }
    }
}

/// Le compte de TVA du genre, tel que la route l'a établi depuis les réglages de
/// facturation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompteTva {
    /// Le compte désigné, de rôle attendu (impôt préalable à l'achat, TVA due à
    /// la vente).
    Designe(i64),
    /// Aucun compte désigné (colonne nulle, aucune ligne de réglages, compte
    /// introuvable dans la société).
    NonDesigne,
    /// Un compte désigné, d'un autre rôle.
    MauvaisRole,
}

/// Le montant saisi : hors taxe (`Net`) ou TVA comprise (`Brut`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeMontant {
    Net,
    Brut,
}

impl ModeMontant {
    /// Représentation JSON (`net`, `gross`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Net => "net",
            Self::Brut => "gross",
        }
    }
}

/// D'où vient la TVA d'une proposition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceTva {
    /// La TVA de la pièce, prise telle quelle.
    Facturee,
    /// Calculée au taux de la date.
    Calculee,
}

impl SourceTva {
    /// Représentation JSON (`invoiced`, `computed`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Facturee => "invoiced",
            Self::Calculee => "computed",
        }
    }
}

/// Le sens d'une ligne proposée pour le client (C-82-1a-2) ; le `POST` l'ignore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// La base (charge ou produit), codée en rôle `base`.
    Base,
    /// La TVA, codée en rôle `tax`.
    Tva,
    /// La part non déductible de l'impôt préalable, ligne ordinaire.
    NonDeductible,
    /// La contrepartie (trésorerie, débiteur, créancier).
    Contrepartie,
}

impl Part {
    /// Représentation JSON (`base`, `tax`, `nonDeductible`, `counterparty`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Tva => "tax",
            Self::NonDeductible => "nonDeductible",
            Self::Contrepartie => "counterparty",
        }
    }
}

/// Une ligne proposée : un seul de `debit` et `credit` est non nul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneProposee {
    pub compte: i64,
    pub debit: Decimal,
    pub credit: Decimal,
    pub vat: Option<LineVat>,
    pub part: Part,
}

/// La proposition : le mode du montant, la source de la TVA et les lignes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brouillon {
    /// `None` hors assujettissement.
    pub mode: Option<ModeMontant>,
    /// `None` sans TVA à poser ni TVA facturée lue.
    pub source_tva: Option<SourceTva>,
    pub lignes: Vec<LigneProposee>,
}

/// Pourquoi aucune ligne de TVA n'est possible (refus `NoTaxLine`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifSansTva {
    /// Date hors inscription.
    HorsInscription,
    /// Inscrite, année non réglée.
    AnneeNonReglee,
    /// TDFN ou taux forfaitaire.
    Methode,
    /// Code sans catégorie de taux (vente exonérée, exportée…).
    SansCategorie,
}

impl MotifSansTva {
    /// Représentation JSON (`details.reason`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HorsInscription => "not_registered",
            Self::AnneeNonReglee => "year_not_set",
            Self::Methode => "method",
            Self::SansCategorie => "no_rate_category",
        }
    }

    fn de(motif: MotifNonAssujetti) -> Self {
        match motif {
            MotifNonAssujetti::HorsInscription => Self::HorsInscription,
            MotifNonAssujetti::AnneeNonReglee => Self::AnneeNonReglee,
        }
    }
}

/// Pourquoi le compte de TVA manque (refus `TaxAccountMissing`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifCompteTva {
    /// Aucun compte désigné.
    NonConfigure,
    /// Le compte désigné n'a pas le rôle attendu.
    MauvaisRole,
}

impl MotifCompteTva {
    /// Représentation JSON (`details.reason`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NonConfigure => "not_configured",
            Self::MauvaisRole => "wrong_role",
        }
    }
}

/// Un refus de l'assistant (AC-4 de la fiche).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusAssistant {
    /// Méthode effective, aucun code saisi ni proposé.
    CodeRequired,
    /// Genre du code incompatible avec la pièce ; `attendu` : le genre de la pièce.
    CodeKindMismatch { attendu: GenreAssistant },
    /// TVA facturée non nulle alors qu'aucune ligne de TVA n'est possible.
    NoTaxLine { motif: MotifSansTva },
    /// TVA à calculer, aucun taux de la catégorie du code à la date.
    RateMissing { categorie: String },
    /// Mode brut, TVA ≥ TTC.
    VatNotBelowGross,
    /// Ligne de TVA à poser, compte de TVA absent ou de mauvais rôle.
    TaxAccountMissing { motif: MotifCompteTva },
}

/// Ce dont l'assistant a besoin, lu par la route.
#[derive(Debug, Clone, Copy)]
pub struct EntreeAssistant<'a> {
    pub genre: GenreAssistant,
    /// Le statut TVA de la société à la date.
    pub statut: &'a StatutTva,
    /// Le code retenu (saisi ou proposé) et ce qu'on en lit.
    pub code: Option<(i64, &'a CodeLu)>,
    /// Le taux de la catégorie du code à la date ; `None` sans catégorie ou sans
    /// taux.
    pub taux: Option<Decimal>,
    /// Le montant saisi, **strictement positif une fois arrondi** (la route le
    /// contrôle, et le borne par `MAX_LINE_TOTAL`).
    pub montant: Decimal,
    /// La TVA de la pièce, positive ou nulle (la route le contrôle).
    pub tva_facturee: Option<Decimal>,
    /// La charge ou le produit.
    pub compte_principal: i64,
    /// La trésorerie, le débiteur ou le créancier.
    pub contrepartie: i64,
    /// Le compte de TVA du genre.
    pub compte_tva: CompteTva,
}

/// Les lignes codées d'un achat ou d'une vente (AC-2 de la fiche), dans l'ordre
/// des règles 0 à 3. Voir la doc du module.
pub fn proposer_lignes(entree: EntreeAssistant<'_>) -> Result<Brouillon, RefusAssistant> {
    let e = entree;
    let montant = centimes(e.montant);
    let facturee = e.tva_facturee.map(centimes);
    // Une TVA facturée de 0.00 vaut absente quand aucune ligne de TVA n'est
    // possible (C-82-1a-10).
    let facturee_non_nulle = facturee.is_some_and(|t| !t.is_zero());

    // Règle 0 — le genre du code, dans tous les statuts (C-82-1a-8).
    if let Some((_, c)) = e.code {
        let contraire = match e.genre {
            GenreAssistant::Achat => VatCodeKind::Sale,
            GenreAssistant::Vente => VatCodeKind::Purchase,
        };
        if c.kind == contraire {
            return Err(RefusAssistant::CodeKindMismatch { attendu: e.genre });
        }
    }

    let reglage = match e.statut {
        // Règle 1 — non assujettie.
        StatutTva::NonAssujetti { motif } => {
            if facturee_non_nulle {
                return Err(RefusAssistant::NoTaxLine {
                    motif: MotifSansTva::de(*motif),
                });
            }
            return Ok(Brouillon {
                mode: None,
                source_tva: None,
                lignes: deux_lignes(&e, montant),
            });
        }
        StatutTva::Assujetti { reglage, .. } => reglage,
    };

    // Règle 2 — TDFN et taux forfaitaire : la base TVA comprise, aucune ligne
    // de TVA (conception § 1.4).
    if reglage.method.impot_au_decompte() {
        if facturee_non_nulle {
            return Err(RefusAssistant::NoTaxLine {
                motif: MotifSansTva::Methode,
            });
        }
        return Ok(Brouillon {
            mode: Some(ModeMontant::Brut),
            source_tva: None,
            lignes: deux_lignes(&e, montant),
        });
    }

    // Règle 3 — méthode effective.
    let Some((code_id, code)) = e.code else {
        return Err(RefusAssistant::CodeRequired);
    };
    if code.kind != e.genre.genre_de_code() {
        return Err(RefusAssistant::CodeKindMismatch { attendu: e.genre });
    }
    let mode = if reglage.prices_include_vat {
        ModeMontant::Brut
    } else {
        ModeMontant::Net
    };
    let Some(categorie) = code.rate_category.as_deref() else {
        if facturee_non_nulle {
            return Err(RefusAssistant::NoTaxLine {
                motif: MotifSansTva::SansCategorie,
            });
        }
        return Ok(Brouillon {
            mode: Some(mode),
            source_tva: None,
            lignes: deux_lignes(&e, montant),
        });
    };
    let (tva, source) = match (facturee, e.taux) {
        (Some(t), _) => (t, SourceTva::Facturee),
        (None, None) => {
            return Err(RefusAssistant::RateMissing {
                categorie: categorie.to_string(),
            });
        }
        (None, Some(taux)) => (
            match mode {
                ModeMontant::Net => line_vat_amount(montant, taux),
                ModeMontant::Brut => vat_from_gross(montant, taux),
            },
            SourceTva::Calculee,
        ),
    };
    let (base_ht, ttc) = match mode {
        ModeMontant::Net => (montant, montant + tva),
        ModeMontant::Brut => {
            if tva >= montant {
                return Err(RefusAssistant::VatNotBelowGross);
            }
            (montant - tva, montant)
        }
    };
    // La part de TVA qui va au compte de TVA : la part déductible à l'achat
    // (conception § 3.1), toute la TVA à la vente.
    let (au_compte_tva, non_deductible) = match e.genre {
        GenreAssistant::Achat => scinder_tva(tva, code.deductible_pct),
        GenreAssistant::Vente => (tva, Decimal::ZERO),
    };
    let compte_tva = if au_compte_tva > Decimal::ZERO {
        match e.compte_tva {
            CompteTva::Designe(id) => Some(id),
            CompteTva::NonDesigne => {
                return Err(RefusAssistant::TaxAccountMissing {
                    motif: MotifCompteTva::NonConfigure,
                });
            }
            CompteTva::MauvaisRole => {
                return Err(RefusAssistant::TaxAccountMissing {
                    motif: MotifCompteTva::MauvaisRole,
                });
            }
        }
    } else {
        None
    };
    let vat = |role| {
        Some(LineVat {
            code_id,
            role,
            group: 1,
            base_amount: None,
            activity_id: None,
        })
    };
    let mut lignes = Vec::with_capacity(4);
    match e.genre {
        GenreAssistant::Achat => {
            lignes.push(debit(
                e.compte_principal,
                base_ht,
                vat(VatLineRole::Base),
                Part::Base,
            ));
            if let Some(id) = compte_tva {
                lignes.push(debit(id, au_compte_tva, vat(VatLineRole::Tax), Part::Tva));
            }
            if non_deductible > Decimal::ZERO {
                // Ligne ordinaire, sans `vat` (C-4-18 de 81-4b).
                lignes.push(debit(
                    e.compte_principal,
                    non_deductible,
                    None,
                    Part::NonDeductible,
                ));
            }
            lignes.push(credit(e.contrepartie, ttc, None, Part::Contrepartie));
        }
        GenreAssistant::Vente => {
            lignes.push(debit(e.contrepartie, ttc, None, Part::Contrepartie));
            lignes.push(credit(
                e.compte_principal,
                base_ht,
                vat(VatLineRole::Base),
                Part::Base,
            ));
            if let Some(id) = compte_tva {
                lignes.push(credit(id, au_compte_tva, vat(VatLineRole::Tax), Part::Tva));
            }
        }
    }
    Ok(Brouillon {
        mode: Some(mode),
        source_tva: Some(source),
        lignes,
    })
}

/// Arrondi au centime (C-82-1a-3), le même que celui des montants de TVA.
fn centimes(x: Decimal) -> Decimal {
    Money::new(x).round_to_centimes().amount()
}

fn debit(compte: i64, montant: Decimal, vat: Option<LineVat>, part: Part) -> LigneProposee {
    LigneProposee {
        compte,
        debit: montant,
        credit: Decimal::ZERO,
        vat,
        part,
    }
}

fn credit(compte: i64, montant: Decimal, vat: Option<LineVat>, part: Part) -> LigneProposee {
    LigneProposee {
        compte,
        debit: Decimal::ZERO,
        credit: montant,
        vat,
        part,
    }
}

/// Deux lignes au montant saisi, sans TVA (règles 1, 2, et 3 sans catégorie) ;
/// la ligne principale codée en rôle `base`, groupe 1, si un code est retenu.
/// Achat : principale au débit d'abord ; vente : contrepartie au débit d'abord.
fn deux_lignes(e: &EntreeAssistant<'_>, montant: Decimal) -> Vec<LigneProposee> {
    let vat = e.code.map(|(code_id, _)| LineVat {
        code_id,
        role: VatLineRole::Base,
        group: 1,
        base_amount: None,
        activity_id: None,
    });
    match e.genre {
        GenreAssistant::Achat => vec![
            debit(e.compte_principal, montant, vat, Part::Base),
            credit(e.contrepartie, montant, None, Part::Contrepartie),
        ],
        GenreAssistant::Vente => vec![
            debit(e.contrepartie, montant, None, Part::Contrepartie),
            credit(e.compte_principal, montant, vat, Part::Base),
        ],
    }
}

#[cfg(test)]
#[path = "vat_assistant_tests.rs"]
mod tests;
