//! Story 85-5 (Epic 85, TVA-5, refs #391) — **la décision de codage d'une
//! diminution de contre-prestation** : l'avoir d'une facture client et le solde
//! de son reste (escompte, perte sur débiteur) héritent du code et du taux de la
//! vente, ou s'écrivent comme avant (« repli »), jamais refusés pour un code
//! (AC-1).
//!
//! # Forme de la décision (C-5-15, point d'accroche de 86-4a)
//!
//! - l'appelant lit les lignes de l'écriture de vente **une seule fois**
//!   ([`super::invoice_settlements::sale_entry_lines`]) et le statut TVA de la
//!   date de la diminution (`vat_settings::status_at_on`), et les passe dans un
//!   [`ContexteDecision`] : aucune étape ne les relit ;
//! - les étapes 1 à 3 sont des fonctions **pures** du contexte, enchaînées dans
//!   une suite ordonnée ([`ETAPES`]) où l'étape 0 de 86-4a s'insère **en tête**
//!   sans toucher aux suivantes ; une étape qui conclut arrête la suite ;
//! - l'étape 4 ([`decider_codage_diminution`], fin de suite) juge la version
//!   codée par les contrôles de l'Epic 81 ([`super::vat_lines::controler_lignes`])
//!   puis par **le jugement du gel**, fonction séparée
//!   ([`juger_gel_version_codee`]) qu'une issue de l'étape 0 peut appeler seule ;
//! - le résultat est un type somme ([`DecisionDiminution`]) que les deux
//!   appelants (`credit_notes::create_credit_note`,
//!   `invoice_settlements_write::write_off_invoice`) lisent par un `match`
//!   exhaustif, sans bras par défaut.
//!
//! # Aucune copie du prédicat de service (AC-1 étapes 1 à 3)
//!
//! Le verdict se lit par `kesh_core::accounting::vat_lines::service_documents_codes`
//! (85-4a, C-4a-20) ; la clause « assujettie en méthode effective » de l'étape 1
//! par son accesseur `est_assujetti_en_methode_effective` (C-4a-26). Ni méthode
//! ni mode n'est testé ici.

use std::collections::HashSet;
use std::str::FromStr;

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::{VatCodeKind, VatMethod, vente_a_categorie};
use kesh_core::accounting::vat_lines::{
    CodeRefusTva, RaisonNonServi, ServiceDocumentsCodes, VatLineRole, est_code_d_achat,
    service_documents_codes,
};
use kesh_core::accounting::vat_settings::StatutTva;
use serde_json::{Value, json};
use sqlx::{MySql, Transaction};

use super::invoice_settlements::SaleEntryLine;
use super::journal_entries::Lecture;
use crate::entities::NewJournalEntryLine;
use crate::errors::DbError;

/// Le code d'avertissement d'un repli ou d'une limite d'une diminution (même
/// code que l'avertissement de document de 85-4a, AC-9).
pub const VAT_DOCUMENT_NOT_CODED: &str = "VAT_DOCUMENT_NOT_CODED";

// ---------------------------------------------------------------------------
// Prédicat et avertissements
// ---------------------------------------------------------------------------

/// **Le** prédicat « écriture de vente codée » (définitions de la fiche) : au
/// moins une ligne de l'écriture porte un attribut `vat` (base **ou** TVA). Une
/// facture entièrement à 0 % (exportations) est codée par ses bases. Fonction
/// pure des lignes déjà lues, sans refus : elle ne lit que la présence d'un
/// attribut (C-1-9 de 85-1 reste vraie).
pub fn ecriture_de_vente_codee(lignes: &[SaleEntryLine]) -> bool {
    lignes.iter().any(|l| l.vat.is_some())
}

/// L'avertissement d'un repli ou d'une limite : `{code, details: {reason, …}}`,
/// sans `line` (forme d'un avertissement de document de 85-4a, AC-6).
fn avertissement(reason: &str, plus: Option<(&str, Value)>) -> Value {
    let mut details = json!({ "reason": reason });
    if let (Some((cle, valeur)), Some(o)) = (plus, details.as_object_mut()) {
        o.insert(cle.into(), valeur);
    }
    json!({ "code": VAT_DOCUMENT_NOT_CODED, "details": details })
}

/// `origin_not_coded` : la vente n'est pas codée (AC-1 étape 1).
pub fn avertissement_origine_non_codee() -> Value {
    avertissement("origin_not_coded", None)
}

/// `received` : l'année de la diminution n'est pas servie (AC-1 étape 3), la
/// raison lue par `raison.code()` seul (depuis 87-1a et 86-4a, seuls la TDFN et
/// le forfait en reçu ne le sont pas).
pub fn avertissement_annee_non_servie(raison: RaisonNonServi) -> Value {
    avertissement(raison.code(), None)
}

/// Story 86-4a (AC-13, AC-15, C-4-6) — `sale_method_differs` : la vente n'est
/// pas de la forme de la date de la diminution ; l'écriture contre-passe la
/// vente telle qu'elle est écrite, sans code. `details` : `documentMethod`
/// (méthode à la date de la diminution), `saleForm`, `invoiceId`.
pub fn avertissement_methode_differente(
    document_method: VatMethod,
    forme: FormeVente,
    invoice_id: i64,
) -> Value {
    json!({
        "code": VAT_DOCUMENT_NOT_CODED,
        "details": {
            "reason": "sale_method_differs",
            "documentMethod": document_method.as_str(),
            "saleForm": forme.as_str(),
            "invoiceId": invoice_id,
        }
    })
}

/// Story 86-4a (AC-14, C-4-11) — `expense_nature_account` : le compte de la
/// nature d'un solde en TDFN est une charge ; la ligne de nature s'écrit sans
/// code (le rang 8 refuserait un code de vente au débit d'une charge).
pub fn avertissement_nature_de_charge() -> Value {
    avertissement("expense_nature_account", None)
}

// ---------------------------------------------------------------------------
// La forme de la vente (Story 86-4a, AC-13)
// ---------------------------------------------------------------------------

/// Story 86-4a (AC-13, AC-22) — la forme de l'écriture d'une vente, lue sur
/// l'écriture (gelée), jamais sur les lignes de la facture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormeVente {
    /// Au moins une ligne de base codée et **aucune** ligne de TVA (rôle `tax`
    /// ou différé). `tva_comprise` (Story 86-4c, AC-7) : une base porte un code
    /// de vente **à catégorie de taux** (code d'activité ou non) — la TVA légale
    /// est dans la base ; faux si les bases n'ont que des codes sans catégorie
    /// (exportations, prestations exonérées : HT = TTC). `avec_code_d_activite` :
    /// une base porte un code d'activité (`vat_codes.activity_id` non NULL,
    /// 86-1a) — ne sert plus qu'à `saleHasActivityCode` (C-4c-6).
    Tdfn {
        tva_comprise: bool,
        avec_code_d_activite: bool,
    },
    /// Écriture codée avec TVA (Epic 85), ou non codée (d'avant 85-4a, ou
    /// branche `VAT_DOCUMENT_NOT_CODED`).
    TvaSeparee,
}

impl FormeVente {
    /// La valeur de `saleForm` (`details.saleForm`, fiche de facture).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tdfn { .. } => "tdfn",
            Self::TvaSeparee => "separate_vat",
        }
    }

    /// `true` pour la forme TDFN.
    pub fn est_tdfn(&self) -> bool {
        matches!(self, Self::Tdfn { .. })
    }

    /// `saleHasActivityCode` (AC-22 de 86-4a) : une base porte un code
    /// d'activité. Ne décide ni l'avoir ni le solde (C-4c-6).
    pub fn a_un_code_d_activite(&self) -> bool {
        matches!(
            self,
            Self::Tdfn {
                avec_code_d_activite: true,
                ..
            }
        )
    }

    /// Story 86-4c (AC-7) — la vente est en TDFN **à TVA comprise** : la règle
    /// de la classification ([`cas_de_la_forme`]), de l'avoir et du champ
    /// `saleVatIncluded`.
    pub fn a_une_tva_comprise(&self) -> bool {
        matches!(
            self,
            Self::Tdfn {
                tva_comprise: true,
                ..
            }
        )
    }

    /// **La** règle, pure : `codes_d_activite` = les codes de la société qui
    /// portent une activité, `codes_a_categorie` = les codes de vente à
    /// catégorie de taux, parmi ceux des lignes.
    pub fn des_lignes(
        lignes: &[SaleEntryLine],
        codes_d_activite: &HashSet<i64>,
        codes_a_categorie: &HashSet<i64>,
    ) -> Self {
        let mut base_codee = false;
        let mut avec_code_d_activite = false;
        let mut tva_comprise = false;
        for v in lignes.iter().filter_map(|l| l.vat.as_ref()) {
            match v.role {
                VatLineRole::Tax | VatLineRole::TaxDeferred => return Self::TvaSeparee,
                VatLineRole::Base | VatLineRole::BaseDeferred => {
                    base_codee = true;
                    avec_code_d_activite |= codes_d_activite.contains(&v.code_id);
                    tva_comprise |= codes_a_categorie.contains(&v.code_id);
                }
            }
        }
        if base_codee {
            Self::Tdfn {
                tva_comprise,
                avec_code_d_activite,
            }
        } else {
            Self::TvaSeparee
        }
    }
}

/// Story 86-4a (AC-13, AC-22) — **la** lecture de la forme d'une vente : les
/// lignes déjà lues par [`super::invoice_settlements::sale_entry_lines`] (aucune
/// seconde lecture des lignes) et, pour leurs codes, dans la société, une
/// **seule** lecture par code de `activity_id`, `kind` et `rate_category`
/// (Story 86-4c, AC-7). Lectures ordinaires, aucun verrou.
pub async fn forme_de_la_vente(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    lignes: &[SaleEntryLine],
) -> Result<FormeVente, DbError> {
    let mut codes: Vec<i64> = lignes
        .iter()
        .filter_map(|l| l.vat.as_ref().map(|v| v.code_id))
        .collect();
    codes.sort_unstable();
    codes.dedup();
    let mut d_activite = HashSet::new();
    let mut a_categorie = HashSet::new();
    for code in codes {
        let lu: Option<(Option<i64>, String, Option<String>)> = sqlx::query_as(
            "SELECT activity_id, kind, rate_category FROM vat_codes \
             WHERE id = ? AND company_id = ?",
        )
        .bind(code)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(crate::errors::map_db_error)?;
        if let Some((activite, kind, categorie)) = lu {
            if activite.is_some() {
                d_activite.insert(code);
            }
            // Revue de code P1 (LOW-3) : la règle pure de `kesh-core`, plus large
            // que `vente_imposable` (le chiffre n'est pas filtré).
            if VatCodeKind::from_str(&kind)
                .is_ok_and(|k| vente_a_categorie(k, categorie.as_deref()))
            {
                a_categorie.insert(code);
            }
        }
    }
    Ok(FormeVente::des_lignes(lignes, &d_activite, &a_categorie))
}

/// Story 86-4a (AC-22) — la forme de l'écriture de vente `sale_entry_id` de la
/// société, pour la fiche d'une facture validée : la même lecture et la même
/// règle que l'avoir et le solde (aucune seconde règle). Lectures ordinaires,
/// aucun verrou.
pub async fn forme_de_l_ecriture_de_vente(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    sale_entry_id: i64,
) -> Result<FormeVente, DbError> {
    let mut conn = pool.acquire().await.map_err(crate::errors::map_db_error)?;
    let lignes =
        super::invoice_settlements::lire_sale_entry_lines(&mut conn, company_id, sale_entry_id)
            .await?;
    forme_de_la_vente(&mut conn, company_id, &lignes).await
}

/// `code_unusable` : un code de la vente n'est plus utilisable à la date de la
/// diminution (AC-1 étape 4), `details.refusal` = le code stable du refus.
pub fn avertissement_code_inutilisable(refus: CodeRefusTva) -> Value {
    avertissement("code_unusable", Some(("refusal", json!(refus.as_str()))))
}

/// Story 85-8a1 (AC-1, C-8a1-7) — `purchase_code_on_sale` : une ligne de la
/// version codée porte un code d'achat ou d'acquisition (vente retouchée) ; la
/// diminution ne le recopie jamais. `details.reason` seul, sans autre champ.
pub fn avertissement_code_d_achat() -> Value {
    avertissement("purchase_code_on_sale", None)
}

/// `untaxed_part` : des parts sans TVA d'un solde codé n'atteignent pas le
/// formulaire (AC-7, limite assumée C-5-4), `details.codeIds` croissants.
pub fn avertissement_part_sans_tva(codes: &[i64]) -> Value {
    avertissement("untaxed_part", Some(("codeIds", json!(codes))))
}

// ---------------------------------------------------------------------------
// Les étapes
// ---------------------------------------------------------------------------

/// Ce que lisent les étapes : les lignes de la vente lues **une fois** par
/// l'appelant, le caractère codé du document (le solde, AC-5 ; toujours vrai
/// pour l'avoir, miroir de l'écriture) et le statut TVA de la date de la
/// diminution, lu une fois par l'appelant.
#[derive(Debug, Clone, Copy)]
pub struct ContexteDecision<'a> {
    /// Les lignes de l'écriture de vente.
    pub lignes_vente: &'a [SaleEntryLine],
    /// Chaque ligne chiffrée du document porte un code (le solde) ; l'avoir
    /// passe `true` (il reprend l'écriture, non le document).
    pub document_code: bool,
    /// Le statut TVA à la date de la diminution.
    pub statut: &'a StatutTva,
    /// Story 86-4a (AC-13) — la forme de la vente, lue une fois par l'appelant
    /// ([`forme_de_la_vente`]), que l'étape 0 lit.
    pub forme_vente: FormeVente,
    /// La facture diminuée (`details.invoiceId` de `sale_method_differs`).
    pub invoice_id: i64,
}

/// Ce que rend une étape : continuer, ou conclure au repli (avec ou sans
/// avertissement), en demandant ou non le jugement du gel de la version codée
/// (seule l'étape 0 de 86-4a, cas (b), le demande : les étapes 1 à 3 ne jugent
/// aucune ligne codée).
#[derive(Debug, Clone, PartialEq)]
pub enum Suite {
    /// L'étape ne conclut pas : la suivante décide.
    Continuer,
    /// Repli : l'écriture actuelle, sans code.
    Replier {
        /// L'avertissement à rendre, s'il y en a un.
        avertissement: Option<Value>,
        /// Juger le gel de la version codée avant de replier.
        juger_le_gel: bool,
    },
    /// Story 86-4a (AC-13 cas (c), AC-15) — une vente en TDFN à TVA comprise
    /// (Story 86-4c) diminuée hors de la branche TDFN : miroir des bases de la vente **sans
    /// code** (montants TVA comprise), aucune ligne de TVA ; avertissement
    /// facultatif (aucun à une date non assujettie, C-4a-13).
    MiroirSansCode {
        /// L'avertissement à rendre, s'il y en a un.
        avertissement: Option<Value>,
    },
}

/// Une étape de la décision, pure.
pub type Etape = fn(&ContexteDecision<'_>) -> Suite;

/// Étape 1 — écriture de vente non codée (ou, pour le solde, document non
/// codé) → repli ; `origin_not_coded` **si et seulement si** le verdict du
/// prédicat partagé, lu pour les étapes 2 et 3 sur le même statut, dit la
/// société assujettie en méthode effective (accesseur de 85-4a, aucune variante
/// énumérée ici).
pub fn etape_origine(ctx: &ContexteDecision<'_>) -> Suite {
    if ecriture_de_vente_codee(ctx.lignes_vente) && ctx.document_code {
        return Suite::Continuer;
    }
    let effective = service_documents_codes(ctx.statut).est_assujetti_en_methode_effective();
    Suite::Replier {
        avertissement: effective.then(avertissement_origine_non_codee),
        juger_le_gel: false,
    }
}

/// Étapes 2 et 3 — **une** lecture du prédicat partagé : date non assujettie →
/// repli sans avertissement (C-0-4) ; année non servie → repli et
/// `VAT_DOCUMENT_NOT_CODED`, raison par `raison.code()` ; servie → étape 4.
/// `match` exhaustif, sans bras `_` : une variante neuve du verdict (86-4a)
/// rougit ici à la compilation.
pub fn etape_service(ctx: &ContexteDecision<'_>) -> Suite {
    match service_documents_codes(ctx.statut) {
        ServiceDocumentsCodes::NonAssujetti => Suite::Replier {
            avertissement: None,
            juger_le_gel: false,
        },
        ServiceDocumentsCodes::NonServi(raison) => Suite::Replier {
            avertissement: Some(avertissement_annee_non_servie(raison)),
            juger_le_gel: false,
        },
        ServiceDocumentsCodes::Servi | ServiceDocumentsCodes::ServiParTdfn => Suite::Continuer,
    }
}

/// Story 86-4a (AC-13, C-4a-6, C-4a-12) — **étape 0** : la forme de la vente
/// contre le verdict de la date, avant les étapes de 85-5.
///
/// - vente en TDFN **à TVA comprise** (Story 86-4c), date hors de la branche TDFN (non
///   assujettie, effective, TDFN en reçu) → cas (c), [`Suite::MiroirSansCode`] :
///   `sale_method_differs` en date effective (convenu ou reçu, 87-1a),
///   `received` en TDFN en reçu, rien à une date non assujettie (C-4a-13) ;
/// - date en TDFN (`ServiParTdfn`) : vente en TDFN → cas (a), `Continuer` ;
///   vente à TVA séparée → cas (b), repli `sale_method_differs`, gel jugé
///   seulement si la vente est codée (b1) — une vente non codée (b2) n'a pas de
///   version codée ;
/// - tout le reste continue aux étapes de 85-5, inchangées.
pub fn etape_0(ctx: &ContexteDecision<'_>) -> Suite {
    let service = service_documents_codes(ctx.statut);
    let differe = || match ctx.statut {
        StatutTva::Assujetti { reglage, .. } => Some(avertissement_methode_differente(
            reglage.method,
            ctx.forme_vente,
            ctx.invoice_id,
        )),
        StatutTva::NonAssujetti { .. } => None,
    };
    match cas_de_la_forme(service, ctx.forme_vente) {
        CasDeLaForme::Tdfn | CasDeLaForme::Ordinaire => Suite::Continuer,
        CasDeLaForme::FormeDifferente => Suite::Replier {
            avertissement: differe(),
            juger_le_gel: ecriture_de_vente_codee(ctx.lignes_vente),
        },
        CasDeLaForme::TdfnHorsBranche => Suite::MiroirSansCode {
            avertissement: match service {
                ServiceDocumentsCodes::NonServi(raison) => {
                    Some(avertissement_annee_non_servie(raison))
                }
                ServiceDocumentsCodes::Servi
                | ServiceDocumentsCodes::ServiParTdfn
                | ServiceDocumentsCodes::NonAssujetti => differe(),
            },
        },
    }
}

/// Story 86-4a (AC-13, revue de code P1, LOW-2) — le cas d'une diminution selon
/// la forme de la vente et le verdict de sa date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CasDeLaForme {
    /// (a) Date en TDFN, vente en TDFN : branche TDFN.
    Tdfn,
    /// (b) Date en TDFN, vente à TVA séparée : repli de l'Epic 85.
    FormeDifferente,
    /// (c) Vente en TDFN à TVA comprise (Story 86-4c, AC-8 ; « à code
    /// d'activité » jusqu'à elle), date hors de la branche TDFN : miroir des
    /// bases sans code, sans correction de TVA.
    TdfnHorsBranche,
    /// Tout le reste : les étapes de 85-5, inchangées.
    Ordinaire,
}

impl CasDeLaForme {
    /// `true` pour (a) et (c) : la diminution s'écrit TVA comprise, sans ligne de
    /// TVA ni ventilation par taux (le solde, AC-14 et AC-15).
    pub fn sans_tva_separee(&self) -> bool {
        matches!(self, Self::Tdfn | Self::TdfnHorsBranche)
    }
}

/// **La** classification des cas (a), (b), (c) — seule écriture de la règle,
/// lue par [`etape_0`] et par le solde (`invoice_settlements_write`).
pub fn cas_de_la_forme(service: ServiceDocumentsCodes, forme: FormeVente) -> CasDeLaForme {
    match (service, forme) {
        (ServiceDocumentsCodes::ServiParTdfn, FormeVente::Tdfn { .. }) => CasDeLaForme::Tdfn,
        (ServiceDocumentsCodes::ServiParTdfn, FormeVente::TvaSeparee) => {
            CasDeLaForme::FormeDifferente
        }
        (
            ServiceDocumentsCodes::Servi
            | ServiceDocumentsCodes::NonServi(_)
            | ServiceDocumentsCodes::NonAssujetti,
            FormeVente::Tdfn {
                tva_comprise: true, ..
            },
        ) => CasDeLaForme::TdfnHorsBranche,
        (
            ServiceDocumentsCodes::Servi
            | ServiceDocumentsCodes::NonServi(_)
            | ServiceDocumentsCodes::NonAssujetti,
            FormeVente::Tdfn {
                tva_comprise: false,
                ..
            }
            | FormeVente::TvaSeparee,
        ) => CasDeLaForme::Ordinaire,
    }
}

/// La suite des étapes 0 à 3, dans l'ordre : l'étape 0 de 86-4a en tête, puis
/// les étapes de 85-5, inchangées.
pub const ETAPES: [Etape; 3] = [etape_0, etape_origine, etape_service];

// ---------------------------------------------------------------------------
// La décision
// ---------------------------------------------------------------------------

/// L'issue de la décision. Lue par ses appelants par un `match` exhaustif sans
/// bras par défaut : la variante de 86-4a fait rougir leur compilation.
#[derive(Debug, Clone)]
pub enum DecisionDiminution {
    /// Écrire la version codée, jugée par les contrôles et le gel (étape 4).
    Coder(Vec<NewJournalEntryLine>),
    /// Repli signalé : l'écriture actuelle, et cet avertissement.
    ReplierSignale(Value),
    /// Repli sans avertissement (date non assujettie ; vente non codée hors de
    /// la méthode effective).
    ReplierSansAvertissement,
    /// Story 86-4a (AC-13 cas (c), AC-15) — vente en TDFN à TVA comprise
    /// (Story 86-4c), date hors de la branche TDFN : l'appelant écrit le miroir des bases sans
    /// code (avoir) ou la nature au montant entier sans code (solde), et cet
    /// avertissement s'il y en a un.
    MiroirSansCode(Option<Value>),
}

/// Le jugement de l'étape 4 sur un refus des contrôles de l'Epic 81 : un refus
/// de rang 2 à 8 (rang 6 bis compris) est un code devenu inutilisable depuis la
/// vente → repli ; un refus de rang 1 (code inconnu : la clé étrangère de la
/// vente l'exclut), 9 ou 10 est un défaut de construction de la version codée →
/// `None` (l'appelant rend un [`DbError::Invariant`]). `match` exhaustif.
pub fn refus_repliable(code: CodeRefusTva) -> bool {
    match code {
        CodeRefusTva::CodeInactive
        | CodeRefusTva::NotRegistered
        | CodeRefusTva::NotValidForMethod
        | CodeRefusTva::TaxLineNotAllowed
        | CodeRefusTva::TaxLineNotOnVatAccount
        | CodeRefusTva::TaxLineJurisdictionMismatch
        | CodeRefusTva::BaseLineOnVatAccount
        | CodeRefusTva::SaleCodeOnExpenseDebit => true,
        CodeRefusTva::CodeNotFound
        | CodeRefusTva::GroupMixedCodes
        | CodeRefusTva::TaxLineWithoutBase
        // Story 86-3b : un document ne pose jamais d'activité ; refus non repliable.
        | CodeRefusTva::LineActivityNotAllowed
        | CodeRefusTva::ActivityNotFound => false,
    }
}

/// **Le jugement du gel** de la version codée (AC-1, « le gel n'est jamais
/// contourné par le repli ») : la période de TVA déposée de l'Epic 84
/// (`VAT_PERIOD_FILED`), lue verrouillante comme l'étape 1-tva de
/// `journal_entries::create_in_tx`, sur l'état de la version codée — sa date,
/// ses comptes, la présence d'un code. **Séparé des contrôles** : l'étape 4 les
/// appelle puis lui ; l'étape 0 de 86-4a (cas (b)) l'appelle seul.
///
/// Écart à la fiche (C-5-16) : la fonction reçoit la **version codée**
/// (`lignes`), non les lignes de la vente — pour un solde, la version codée
/// n'est pas le miroir de la vente ; pour l'avoir, elle l'est.
pub async fn juger_gel_version_codee(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[NewJournalEntryLine],
) -> Result<(), DbError> {
    let comptes: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    let codee = lignes.iter().any(|l| l.vat.is_some());
    super::journal_entries::refuser_si_periode_tva_deposee(
        tx,
        company_id,
        date,
        &comptes,
        codee,
        Lecture::Verrouillante,
    )
    .await
}

/// **La** décision de codage d'une diminution (AC-1), à la date `date` de
/// l'avoir ou du solde, **à la position de l'étape 4** (après les verrous du
/// flux, juste avant `create_in_tx` : ordre « exercice, comptes, puis
/// `vat_returns` en partagé », C-0-13).
///
/// - `etapes` : la suite des étapes 1 à 3 ([`ETAPES`] en production) ; la
///   première qui conclut arrête la suite (une issue anticipée n'évalue aucune
///   étape suivante, ni l'étape 4) ;
/// - `version_codee` : construit la version codée (miroir de la vente pour
///   l'avoir, lignes de TVA à base déclarée pour le solde) — appelée seulement
///   si l'étape 4 est atteinte, ou si une issue demande le jugement du gel ; son
///   erreur (recoupement de la vente, `SALE_VAT_NOT_FOUND`) remonte telle quelle.
///
/// Étape 4 : d'abord les codes de la version codée (Story 85-8a1, AC-1) — si
/// l'un est un code d'achat ou d'acquisition ([`est_code_d_achat`], lu par le
/// genre, sur le code et jamais sur le compte), le gel est jugé puis la
/// diminution se replie, signalée `purchase_code_on_sale` (C-8a1-11 : ce repli
/// ne contourne jamais `VAT_PERIOD_FILED`) ; sinon les contrôles de l'Epic 81
/// sur la version codée (sans écrire), puis le gel ([`juger_gel_version_codee`])
/// ; un refus de rang 2 à 8 → repli `code_unusable` ; un refus de rang 1, 9 ou
/// 10 → [`DbError::Invariant`].
pub async fn decider_codage_diminution<F>(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    ctx: &ContexteDecision<'_>,
    etapes: &[Etape],
    version_codee: F,
) -> Result<DecisionDiminution, DbError>
where
    F: FnOnce() -> Result<Vec<NewJournalEntryLine>, DbError>,
{
    for etape in etapes {
        match etape(ctx) {
            Suite::Continuer => {}
            Suite::MiroirSansCode { avertissement } => {
                return Ok(DecisionDiminution::MiroirSansCode(avertissement));
            }
            Suite::Replier {
                avertissement,
                juger_le_gel,
            } => {
                if juger_le_gel {
                    let lignes = version_codee()?;
                    juger_gel_version_codee(tx, company_id, date, &lignes).await?;
                }
                return Ok(match avertissement {
                    Some(a) => DecisionDiminution::ReplierSignale(a),
                    None => DecisionDiminution::ReplierSansAvertissement,
                });
            }
        }
    }
    // Étape 4 : codes d'achat (85-8a1), contrôles, puis gel.
    let lignes = version_codee()?;
    if porte_un_code_d_achat(tx, company_id, &lignes).await? {
        juger_gel_version_codee(tx, company_id, date, &lignes).await?;
        return Ok(DecisionDiminution::ReplierSignale(
            avertissement_code_d_achat(),
        ));
    }
    let refus = controler_sans_ecrire(tx, company_id, date, &lignes).await?;
    juger_gel_version_codee(tx, company_id, date, &lignes).await?;
    match refus {
        None => Ok(DecisionDiminution::Coder(lignes)),
        Some(code) => Ok(DecisionDiminution::ReplierSignale(
            avertissement_code_inutilisable(code),
        )),
    }
}

/// Story 85-8a1 (AC-1) — `true` si une ligne de `lines` porte un code d'achat
/// ou d'acquisition de la société, lu par
/// [`super::vat_lines::code_lu_de_la_societe`] dans la transaction de
/// l'appelant (un code inconnu ne replie pas : le rang 1 le refusera).
async fn porte_un_code_d_achat(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lignes: &[NewJournalEntryLine],
) -> Result<bool, DbError> {
    let mut ids: Vec<i64> = lignes
        .iter()
        .filter_map(|l| l.vat.as_ref().map(|v| v.code_id))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    for id in ids {
        if let Some(c) = super::vat_lines::code_lu_de_la_societe(tx, company_id, id).await?
            && est_code_d_achat(&c)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Les contrôles de fond de l'Epic 81 sur `lignes`, sans écrire : `None` si
/// rien n'est refusé (avertissements jetés : base × taux, C-5-8 ; et
/// `VAT_PURCHASE_CODE_ON_REVENUE`, que la version codée ne peut porter — un
/// code d'achat l'a repliée avant, Story 85-8a1, AC-9), le code d'un
/// refus repliable, ou [`DbError::Invariant`] pour un défaut de construction.
/// Sans ligne codée, rien n'est lu.
async fn controler_sans_ecrire(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    date: NaiveDate,
    lignes: &[NewJournalEntryLine],
) -> Result<Option<CodeRefusTva>, DbError> {
    if !lignes.iter().any(|l| l.vat.is_some()) {
        return Ok(None);
    }
    let mut ids: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    ids.sort_unstable();
    ids.dedup();
    let comptes: super::vat_lines::RolesEtTypes =
        super::accounts::roles_types_by_ids(tx, company_id, &ids, Lecture::Verrouillante)
            .await?
            .into_iter()
            .map(|(id, role, typ)| (id, (role, typ)))
            .collect();
    match super::vat_lines::controler_lignes(
        tx,
        company_id,
        date,
        lignes,
        &comptes,
        &HashSet::new(),
    )
    .await
    {
        Ok(_avertissements_base_par_taux) => Ok(None),
        Err(DbError::VatLineRefused(r)) if refus_repliable(r.code) => Ok(Some(r.code)),
        Err(DbError::VatLineRefused(r)) => Err(DbError::Invariant(format!(
            "diminution codée : version codée refusée au rang de construction ({})",
            r.code.as_str()
        ))),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_lines::{LineVat, VatLineRole};
    use kesh_core::accounting::vat_settings::{
        Inscription, MotifNonAssujetti, ReglageAnnee, VatConsideration, VatPeriodicity,
    };
    use rust_decimal_macros::dec;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
        StatutTva::Assujetti {
            inscription: Inscription {
                id: None,
                du: d(2024, 1, 1),
                au: None,
            },
            reglage: ReglageAnnee {
                year: 2026,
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

    fn ligne(code: Option<i64>) -> SaleEntryLine {
        SaleEntryLine {
            account_id: 1,
            debit: dec!(0),
            credit: dec!(100),
            vat: code.map(|c| LineVat {
                code_id: c,
                role: VatLineRole::Base,
                group: 1,
                base_amount: None,
                activity_id: None,
            }),
        }
    }

    /// Story 86-4c — les codes de vente à catégorie de taux de la forme TDFN des
    /// fixtures : 7 (code d'activité) et 8 (vente taxée sans activité) ; 5 est
    /// une exportation, sans catégorie ; 9, code des tests de 85-5, reste hors
    /// de l'ensemble (sa forme y est celle d'avant 86-4c).
    fn a_categorie() -> HashSet<i64> {
        HashSet::from([7, 8])
    }

    fn suite(lignes: &[SaleEntryLine], document_code: bool, statut: &StatutTva) -> Option<Suite> {
        suite_avec(lignes, document_code, statut, &HashSet::new())
    }

    /// Story 86-4a — la suite, avec les codes d'activité de la société.
    fn suite_avec(
        lignes: &[SaleEntryLine],
        document_code: bool,
        statut: &StatutTva,
        d_activite: &HashSet<i64>,
    ) -> Option<Suite> {
        let ctx = ContexteDecision {
            lignes_vente: lignes,
            document_code,
            statut,
            forme_vente: FormeVente::des_lignes(lignes, d_activite, &a_categorie()),
            invoice_id: 42,
        };
        ETAPES
            .iter()
            .map(|e| e(&ctx))
            .find(|s| *s != Suite::Continuer)
    }

    fn raison(s: &Option<Suite>) -> Option<String> {
        match s {
            Some(Suite::Replier {
                avertissement: Some(a),
                ..
            })
            | Some(Suite::MiroirSansCode {
                avertissement: Some(a),
            }) => Some(a["details"]["reason"].as_str().unwrap().to_string()),
            _ => None,
        }
    }

    fn ligne_tva(code: i64) -> SaleEntryLine {
        SaleEntryLine {
            account_id: 2,
            debit: dec!(0),
            credit: dec!(8.10),
            vat: Some(LineVat {
                code_id: code,
                role: VatLineRole::Tax,
                group: 1,
                base_amount: None,
                activity_id: None,
            }),
        }
    }

    /// Story 86-4a (AC-13, mutation 17) — la forme se lit « codée sans ligne
    /// `tax` », jamais au seul code d'activité.
    #[test]
    fn forme_de_la_vente_lue_sur_l_ecriture() {
        let act = HashSet::from([7]);
        let cat = a_categorie();
        assert_eq!(
            FormeVente::des_lignes(&[ligne(Some(7))], &act, &cat),
            FormeVente::Tdfn {
                tva_comprise: true,
                avec_code_d_activite: true
            }
        );
        // Exportations seules : codée, sans TVA, sans activité ni TVA comprise
        // (HT = TTC).
        assert_eq!(
            FormeVente::des_lignes(&[ligne(Some(5))], &act, &cat),
            FormeVente::Tdfn {
                tva_comprise: false,
                avec_code_d_activite: false
            }
        );
        // Une ligne de TVA : à TVA séparée, même avec un code d'activité.
        assert_eq!(
            FormeVente::des_lignes(&[ligne(Some(7)), ligne_tva(7)], &act, &cat),
            FormeVente::TvaSeparee
        );
        // Non codée.
        assert_eq!(
            FormeVente::des_lignes(&[ligne(None)], &act, &cat),
            FormeVente::TvaSeparee
        );
        assert_eq!(FormeVente::TvaSeparee.as_str(), "separate_vat");
        assert_eq!(
            FormeVente::Tdfn {
                tva_comprise: false,
                avec_code_d_activite: false
            }
            .as_str(),
            "tdfn"
        );
    }

    /// Story 86-4c (AC-7, AC-8, test 4, mutations M6, M9) — `tva_comprise` lit
    /// la catégorie du code (code d'activité ou non) ; la classification lit
    /// `tva_comprise`, jamais le code d'activité.
    #[test]
    fn forme_tva_comprise_et_classification() {
        let act = HashSet::from([7]);
        let cat = a_categorie();
        // Code taxé (8, catégorie) sans activité : TVA comprise, sans activité.
        let taxee = FormeVente::des_lignes(&[ligne(Some(8))], &act, &cat);
        assert_eq!(
            taxee,
            FormeVente::Tdfn {
                tva_comprise: true,
                avec_code_d_activite: false
            }
        );
        assert!(taxee.a_une_tva_comprise());
        assert!(!taxee.a_un_code_d_activite());
        // Code d'activité : TVA comprise.
        assert!(FormeVente::des_lignes(&[ligne(Some(7))], &act, &cat).a_une_tva_comprise());
        // Exportations seules (5, sans catégorie) : pas de TVA comprise (M9).
        assert!(!FormeVente::des_lignes(&[ligne(Some(5))], &act, &cat).a_une_tva_comprise());
        // Une exportation et un code taxé : TVA comprise.
        assert!(
            FormeVente::des_lignes(&[ligne(Some(5)), ligne(Some(8))], &act, &cat)
                .a_une_tva_comprise()
        );
        let sans = FormeVente::Tdfn {
            tva_comprise: false,
            avec_code_d_activite: false,
        };
        for s in [
            ServiceDocumentsCodes::Servi,
            ServiceDocumentsCodes::NonServi(RaisonNonServi::Received { tdfn: false }),
            ServiceDocumentsCodes::NonServi(RaisonNonServi::Received { tdfn: true }),
            ServiceDocumentsCodes::NonAssujetti,
        ] {
            assert_eq!(
                cas_de_la_forme(s, taxee),
                CasDeLaForme::TdfnHorsBranche,
                "{s:?}"
            );
            assert_eq!(cas_de_la_forme(s, sans), CasDeLaForme::Ordinaire, "{s:?}");
        }
        assert_eq!(
            cas_de_la_forme(ServiceDocumentsCodes::ServiParTdfn, taxee),
            CasDeLaForme::Tdfn
        );
        assert_eq!(
            cas_de_la_forme(ServiceDocumentsCodes::ServiParTdfn, sans),
            CasDeLaForme::Tdfn
        );
    }

    /// Story 86-4a (AC-13, test 25, mutation 20) — l'étape 0 : cas (a), (b1),
    /// (b2) et (c) aux trois sorties.
    #[test]
    fn etape_0_forme_contre_date() {
        let act = HashSet::from([7]);
        let tdfn = assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed);
        let eff = assujetti(VatMethod::Effective, VatConsideration::Agreed);
        let recu = assujetti(VatMethod::Effective, VatConsideration::Received);
        let non = StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription,
        };
        let vente_tdfn = [ligne(Some(7))];
        // (a) date en TDFN, vente en TDFN : étape 4.
        assert_eq!(suite_avec(&vente_tdfn, true, &tdfn, &act), None);
        // (b1) vente codée à TVA séparée : repli signalé, gel jugé.
        let b1 = suite_avec(&[ligne(Some(9)), ligne_tva(9)], true, &tdfn, &act);
        match &b1 {
            Some(Suite::Replier {
                avertissement: Some(a),
                juger_le_gel: true,
            }) => {
                assert_eq!(a["details"]["reason"], "sale_method_differs");
                assert_eq!(a["details"]["documentMethod"], "net_tax_rate");
                assert_eq!(a["details"]["saleForm"], "separate_vat");
                assert_eq!(a["details"]["invoiceId"], 42);
            }
            autre => panic!("b1 : {autre:?}"),
        }
        // (b2) vente non codée : même repli, sans gel (mutation 25).
        assert!(matches!(
            suite_avec(&[ligne(None)], true, &tdfn, &act),
            Some(Suite::Replier {
                avertissement: Some(_),
                juger_le_gel: false
            })
        ));
        // (c) date effective : miroir sans code, sale_method_differs (tdfn).
        match suite_avec(&vente_tdfn, true, &eff, &act) {
            Some(Suite::MiroirSansCode {
                avertissement: Some(a),
            }) => {
                assert_eq!(a["details"]["documentMethod"], "effective");
                assert_eq!(a["details"]["saleForm"], "tdfn");
            }
            autre => panic!("c effective : {autre:?}"),
        }
        // (c) reçu en méthode effective : date servie depuis 87-1a, même motif
        // qu'en convenu.
        assert_eq!(
            raison(&suite_avec(&vente_tdfn, true, &recu, &act)).as_deref(),
            Some("sale_method_differs")
        );
        // (c) TDFN en reçu (non servie) : la raison du reçu prime.
        let tdfn_recu = assujetti(VatMethod::NetTaxRate, VatConsideration::Received);
        assert_eq!(
            raison(&suite_avec(&vente_tdfn, true, &tdfn_recu, &act)).as_deref(),
            Some("received")
        );
        // (c) non assujettie : aucun avertissement (C-4a-13).
        assert_eq!(
            suite_avec(&vente_tdfn, true, &non, &act),
            Some(Suite::MiroirSansCode {
                avertissement: None
            })
        );
        // Vente en TDFN sans TVA comprise (bases à codes sans catégorie :
        // exportations), date effective :
        // l'Epic 85 (miroir codé), aucun avertissement.
        assert_eq!(suite_avec(&[ligne(Some(5))], true, &eff, &act), None);
    }

    #[test]
    fn le_predicat_lit_la_presence_d_un_attribut() {
        assert!(!ecriture_de_vente_codee(&[ligne(None), ligne(None)]));
        // Une seule base codée (exportation) suffit : M4.
        assert!(ecriture_de_vente_codee(&[ligne(None), ligne(Some(5))]));
    }

    #[test]
    fn etape_1_vente_non_codee_signalee_seulement_en_effective() {
        let eff = assujetti(VatMethod::Effective, VatConsideration::Agreed);
        let s = suite(&[ligne(None)], true, &eff);
        assert_eq!(raison(&s).as_deref(), Some("origin_not_coded"));
        // Reçu en méthode effective : signalé aussi (servi depuis la Story
        // 87-1a, assujetti en méthode effective).
        let recu = assujetti(VatMethod::Effective, VatConsideration::Received);
        assert_eq!(
            raison(&suite(&[ligne(None)], true, &recu)).as_deref(),
            Some("origin_not_coded")
        );
        // Story 86-4a : TDFN et forfait convenus, vente non codée → cas (b2) de
        // l'étape 0 (sale_method_differs, sans gel), jamais origin_not_coded.
        for statut in [
            assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed),
            assujetti(VatMethod::FlatRate, VatConsideration::Agreed),
        ] {
            assert_eq!(
                raison(&suite(&[ligne(None)], true, &statut)).as_deref(),
                Some("sale_method_differs"),
                "{statut:?}"
            );
        }
        // TDFN ou forfait en reçu, non assujetti : repli sans avertissement
        // (l'accesseur de 85-4a est faux pour la TDFN en reçu, C-4a-7, mutation 23).
        for statut in [
            assujetti(VatMethod::NetTaxRate, VatConsideration::Received),
            assujetti(VatMethod::FlatRate, VatConsideration::Received),
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::HorsInscription,
            },
        ] {
            assert_eq!(
                suite(&[ligne(None)], true, &statut),
                Some(Suite::Replier {
                    avertissement: None,
                    juger_le_gel: false
                }),
                "{statut:?}"
            );
        }
        // Document non codé (solde) sur une écriture codée : étape 1 aussi.
        assert_eq!(
            raison(&suite(&[ligne(Some(9))], false, &eff)).as_deref(),
            Some("origin_not_coded")
        );
    }

    #[test]
    fn etapes_2_et_3_lisent_le_verdict() {
        let codee = [ligne(Some(9))];
        // Story 87-1a (AC-8) : la méthode effective, convenue ou reçue, est
        // servie — étape 4. Story 86-4a : TDFN et forfait convenus aussi.
        for statut in [
            assujetti(VatMethod::Effective, VatConsideration::Agreed),
            assujetti(VatMethod::Effective, VatConsideration::Received),
            assujetti(VatMethod::NetTaxRate, VatConsideration::Agreed),
            assujetti(VatMethod::FlatRate, VatConsideration::Agreed),
        ] {
            assert_eq!(suite(&codee, true, &statut), None, "{statut:?}");
        }
        for (statut, attendu) in [
            (
                assujetti(VatMethod::NetTaxRate, VatConsideration::Received),
                "received",
            ),
            (
                assujetti(VatMethod::FlatRate, VatConsideration::Received),
                "received",
            ),
        ] {
            assert_eq!(
                raison(&suite(&codee, true, &statut)).as_deref(),
                Some(attendu)
            );
        }
        let non = StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription,
        };
        assert_eq!(
            suite(&codee, true, &non),
            Some(Suite::Replier {
                avertissement: None,
                juger_le_gel: false
            })
        );
    }

    #[test]
    fn rangs_repliables_et_rangs_de_construction() {
        assert!(refus_repliable(CodeRefusTva::CodeInactive));
        assert!(refus_repliable(CodeRefusTva::SaleCodeOnExpenseDebit));
        assert!(refus_repliable(CodeRefusTva::TaxLineJurisdictionMismatch));
        assert!(!refus_repliable(CodeRefusTva::CodeNotFound));
        assert!(!refus_repliable(CodeRefusTva::GroupMixedCodes));
        assert!(!refus_repliable(CodeRefusTva::TaxLineWithoutBase));
    }

    #[test]
    fn les_avertissements_ont_la_forme_d_un_avertissement_de_document() {
        assert_eq!(
            avertissement_code_inutilisable(CodeRefusTva::CodeInactive),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED",
                "details": { "reason": "code_unusable", "refusal": "VAT_CODE_INACTIVE" } })
        );
        assert_eq!(
            avertissement_part_sans_tva(&[3, 5]),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED",
                "details": { "reason": "untaxed_part", "codeIds": [3, 5] } })
        );
        assert_eq!(
            avertissement_annee_non_servie(RaisonNonServi::Received { tdfn: true }),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "received" } })
        );
        assert_eq!(
            avertissement_nature_de_charge(),
            json!({ "code": "VAT_DOCUMENT_NOT_CODED",
                "details": { "reason": "expense_nature_account" } })
        );
    }
}
