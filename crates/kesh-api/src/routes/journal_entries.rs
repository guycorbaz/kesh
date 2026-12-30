//! Routes HTTP pour les écritures comptables en partie double.
//!
//! - `GET /api/v1/journal-entries` — liste des 50 dernières écritures
//!   (authenticated_routes, tout rôle incluant Consultation).
//! - `POST /api/v1/journal-entries` — création atomique d'une écriture
//!   (comptable_routes, Admin + Comptable).
//! - `PUT /api/v1/journal-entries/{id}` — modification avec verrou optimiste
//!   (story 3.3 ; gelée par la 24-4b, rouverte par la Story 15-8a, #532).
//! - `DELETE /api/v1/journal-entries/{id}` — suppression avec audit (story 3.3).
//!
//! Les deux lectures (liste et détail) passent par `services::ecritures`
//! (Story 32-4a) ; les mutations restent ici (C-32-0-4).

use std::str::FromStr;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use kesh_core::accounting::freezes::{EditPermission, Gel, Verdict};
use kesh_core::accounting::{
    self, ForeignAmount, Journal as CoreJournal, JournalEntryDraft, JournalEntryLineDraft, LineVat,
    RateFromChfError, RateProvenance, VatLineRole, check_foreign_line, fx_chf, fx_line_error,
    rate_from_chf,
};
use kesh_core::errors::CoreError;
use kesh_core::listing::{SortBy, SortDirection};
use kesh_core::types::Money;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::{
    Journal as DbJournal, JournalEntry, JournalEntryLine, JournalEntryWithLines, NewJournalEntry,
    NewJournalEntryLine,
};
use kesh_db::repositories::duplicate_policy::DuplicatePolicy;
use kesh_db::repositories::{
    fiscal_years, imported_supplier_invoices, journal_entries, line_attributes,
};

use crate::AppState;
use crate::dates_recues::borner;
use crate::errors::{AppError, FxChfConflict};
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::services::acces::ContexteAcces;
use crate::services::ecritures;

use super::tx::begin_sur;

/// Défaut de la pagination de la liste des écritures : celui du service
/// (Story 32-4a, C-32-4a-5), qui écrête aussi.
fn default_limit() -> i64 {
    ecritures::LIMITE_DEFAUT
}

fn default_offset() -> i64 {
    0
}

fn default_sort_by() -> SortBy {
    SortBy::default()
}

fn default_sort_dir() -> SortDirection {
    SortDirection::default()
}

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateJournalEntryLineRequest {
    pub account_id: i64,
    /// Montant au débit (CHF), format string décimal (ex: "100.00"). Parsé
    /// via `Decimal::from_str` — rejet 400 si format invalide.
    ///
    /// Story 37-3a (AC-6, V2) : facultatif. Une ligne CHF exige `debit` **et**
    /// `credit` (400 sinon — et non plus 422) ; sur une ligne en devise, un
    /// seul fourni vaut l'autre à 0, aucun fourni → le serveur pose le CHF du
    /// côté `foreign.side`.
    #[serde(default)]
    pub debit: Option<String>,
    /// Montant au crédit (CHF), format string décimal. Voir `debit`.
    #[serde(default)]
    pub credit: Option<String>,
    /// Projet analytique de la ligne (Epic 19, Story 19-2). Optionnel —
    /// absent ou `null` = ligne non taguée. Validé côté repo (projet de
    /// la company, non archivé) : inconnu/cross-company → 404, archivé → 409.
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Partie en devise (Story 37-3a, AC-6) ; absente pour une ligne CHF.
    #[serde(default)]
    pub foreign: Option<ForeignLineRequest>,
    /// Attributs TVA de la ligne (Story tva1-4a, AC-5) ; absent ou `null` =
    /// ligne sans TVA. ⚠️ Le `PUT` remplace toutes les lignes : une ligne qui
    /// omet `vat` s'écrit sans code (sémantique de `projectId`).
    #[serde(default)]
    pub vat: Option<VatLineRequest>,
}

/// `vat` d'une ligne du corps (Story tva1-4a, AC-5). Les quatre champs sont
/// facultatifs à la désérialisation : un champ requis absent (ou `null`) rend
/// le `400` de forme nommant le champ (`lines[i].vat.codeId`…), et non le `422`
/// « missing field » d'axum. `role` et `baseAmount` sont des **chaînes** (une
/// chaîne invalide rend 400, patron [`ForeignLineRequest`] ; un **nombre** JSON
/// à leur place, ou un `vat` qui n'est pas un objet, rend le `422` de
/// désérialisation d'axum) ; `codeId` et `group` des entiers `i64` (un `group`
/// hors 1-999, même 40000, rend le 400 de forme, et non un 422 de dépassement
/// d'`i16` ; un non-entier rend 422).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VatLineRequest {
    /// Le code TVA (`vat_codes.id`), requis.
    #[serde(default)]
    pub code_id: Option<i64>,
    /// `base` ou `tax` (`base_deferred` et `tax_deferred` refusés jusqu'à
    /// TVA-7), requis.
    #[serde(default)]
    pub role: Option<String>,
    /// Le groupe qui lie une ligne de TVA à sa base, 1 à 999, requis.
    #[serde(default)]
    pub group: Option<i64>,
    /// Base déclarée (CHF, décimal positif, quatre décimales au plus), sur une
    /// ligne `tax` seulement.
    #[serde(default)]
    pub base_amount: Option<String>,
    /// Story 86-3b (AC-4) — l'activité d'une ligne d'exportation (TDFN, taux
    /// forfaitaire), entier facultatif ; absent ou `null` = non ventilée. Jugée
    /// par les contrôles de fond (`VAT_LINE_ACTIVITY_NOT_ALLOWED`,
    /// `VAT_ACTIVITY_NOT_FOUND`), non à l'analyse de forme.
    #[serde(default)]
    pub activity_id: Option<i64>,
}

/// `foreign` d'une ligne du corps (Story 37-3a, AC-6) : la ligne se passe par
/// l'API seule, sans calcul du client (V1, V2).
///
/// ⚠️ Tous les champs sont des **chaînes** analysées dans le handler : une
/// énumération ou un nombre JSON échouerait à la désérialisation d'axum, qui
/// rend 422 et non le 400 attendu.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ForeignLineRequest {
    /// Devise **annoncée** ; absente, la ligne prend celle de son compte.
    /// Comparée telle quelle à la devise du compte (`FX_CURRENCY_MISMATCH`) ;
    /// jamais stockée.
    #[serde(default)]
    pub currency: Option<String>,
    /// Montant en devise (requis).
    #[serde(default)]
    pub amount: Option<String>,
    /// Cours par unité ; absent, il se déduit du CHF (`rate_from_chf`).
    #[serde(default)]
    pub rate: Option<String>,
    /// Montant CHF de la ligne ; s'il accompagne `debit`/`credit`, il doit
    /// égaler `debit + credit`.
    #[serde(default)]
    pub chf: Option<String>,
    /// `afc` ou `manual` ; absent, le dépôt qualifie la ligne. `revaluation`
    /// est refusé ici (réservé à la réévaluation, 37-5).
    #[serde(default)]
    pub rate_source: Option<String>,
    /// `debit` ou `credit` : le côté où poser le CHF quand `debit`/`credit`
    /// sont absents.
    #[serde(default)]
    pub side: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateJournalEntryRequest {
    pub entry_date: NaiveDate,
    pub journal: CoreJournal,
    pub description: String,
    pub lines: Vec<CreateJournalEntryLineRequest>,
}

/// Corps du `POST /api/v1/journal-entries` (Story 53-1a, #1355, D5) : celui de
/// [`CreateJournalEntryRequest`], plus `confirmNotDuplicate`.
///
/// ⛔ Le champ **n'entre pas** dans `CreateJournalEntryRequest`, que la
/// conversion de devises partage (`CreateConversionRequest.entries`) : un
/// `confirmNotDuplicate` non booléen d'une **entrée** de conversion ne doit pas
/// devenir un `400` (c'est le **corps** de la conversion qui le porte, Story
/// 53-1b, et lui seul). Le `PUT` a son propre corps ([`UpdateJournalEntryRequest`]),
/// qui l'ignore. Précédent de `#[serde(flatten)]` sur un corps :
/// `UpdateSupplierInvoiceRequest`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateJournalEntryBody {
    #[serde(flatten)]
    pub entry: CreateJournalEntryRequest,
    /// `true` : l'appelant confirme que l'écriture n'est pas un doublon
    /// (lève le refus `JOURNAL_ENTRY_PROBABLE_DUPLICATE`, inscrit à l'audit).
    #[serde(default)]
    pub confirm_not_duplicate: bool,
}

/// Corps du `PUT /api/v1/journal-entries/{id}` (Story 15-8a, #532) : celui du
/// `POST`, plus la `version` lue (verrou optimiste).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateJournalEntryRequest {
    pub entry_date: NaiveDate,
    pub journal: CoreJournal,
    pub description: String,
    pub lines: Vec<CreateJournalEntryLineRequest>,
    pub version: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryLineResponse {
    pub id: i64,
    pub account_id: i64,
    pub line_order: i32,
    /// Stringifié pour éviter les erreurs d'arrondi JSON (JavaScript
    /// ne supporte que les f64).
    pub debit: String,
    pub credit: String,
    /// Projet analytique de la ligne (Epic 19). `null` = non taguée.
    pub project_id: Option<i64>,
    /// Clé du groupe de lettrage (Story 15-1a-i, #518) ; `null` si la ligne
    /// est ouverte. ⚠️ Toujours présents, nuls ou non : un champ du contrat.
    pub lettering_key: Option<i64>,
    /// Code affiché du groupe (`code_from_key` de la clé), `null` si ouverte.
    pub lettering_code: Option<String>,
    /// Origine du groupe (`document`, `reversal`, `manual`), `null` si ouverte.
    pub lettering_origin: Option<String>,
    /// Partie en devise (Story 37-3a, AC-6) — **omise** pour une ligne CHF
    /// (registre C-37-9 : le JSON reste identique en mono-devise ; ⚠️
    /// contrairement aux champs de lettrage, présents à `null`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreign: Option<ForeignLineResponse>,
    /// Attributs TVA (Story tva1-4a, AC-5) — **omis** pour une ligne sans TVA :
    /// le JSON d'une écriture sans TVA ne change pas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat: Option<VatLineResponse>,
}

/// `vat` d'une ligne rendue (Story tva1-4a, AC-5) : `baseAmount` en chaîne à
/// la forme de `debit`, omis sans base déclarée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatLineResponse {
    pub code_id: i64,
    pub role: &'static str,
    pub group: i16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_amount: Option<String>,
    /// Story 86-3b (AC-4) — l'activité d'une ligne d'exportation, omise quand
    /// elle n'est pas posée (une réponse sans exportation rattachée est
    /// identique à l'octet).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_id: Option<i64>,
}

/// `foreign` d'une ligne rendue (Story 37-3a, AC-6) : devise **lue sur le
/// compte**, décimaux en chaînes, provenance `afc|manual|revaluation`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForeignLineResponse {
    pub currency: String,
    pub amount: String,
    pub rate: String,
    pub rate_source: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryResponse {
    pub id: i64,
    pub company_id: i64,
    pub fiscal_year_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub journal: CoreJournal,
    pub description: String,
    pub version: i32,
    /// Écriture que celle-ci contre-passe (Story 24-4a, #380).
    pub reverses_entry_id: Option<i64>,
    pub lines: Vec<JournalEntryLineResponse>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    /// Avertissements de TVA de l'enregistrement (Story tva1-4b, AC-5) —
    /// `POST` et `PUT` seulement, **omis** quand il n'y en a pas : le JSON d'une
    /// écriture sans avertissement ne change pas.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<serde_json::Value>,
}

/// Détail d'une écriture, enrichi de quoi DÉCIDER côté écran (Story 24-4a).
///
/// ⛔ Ces trois champs vivent sur le **détail seul**, jamais sur la liste
/// paginée : aucun écran ne les y consomme, et les calculer par ligne
/// obligerait à joindre cinq tables plus `journal_entry_lines` → `accounts`.
///
/// Sans eux, l'écran devinerait — il ne pourrait ni masquer le bouton ni dire
/// pourquoi, et se rabattrait sur un 409 découvert APRÈS le clic.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryDetailResponse {
    #[serde(flatten)]
    pub entry: JournalEntryResponse,
    /// Écriture qui contre-passe celle-ci. **Dérivé** de l'`UNIQUE`, pas une
    /// colonne — une seconde colonne serait un second état à tenir cohérent.
    pub reversed_by_entry_id: Option<i64>,
    pub reversable: bool,
    /// Code canonique du motif, `null` si `reversable`. ⚠️ Un code, jamais une
    /// phrase : la traduction se fait à l'écran, dans les quatre locales.
    pub reversal_blocked_by: Option<String>,
    /// **Étiquette** de ce qui bloque — numéro de pièce, ou numéro du compte
    /// archivé.
    ///
    /// ⛔ Sans elle, l'écran dirait « réactivez-**le** » sans dire lequel : le
    /// refus qui NOMME les comptes est un 400 de l'ÉCRITURE, devenu
    /// inatteignable depuis que le bouton est masqué avant le clic.
    /// *(Relevé en passe 2 de revue de code.)*
    pub reversal_blocked_label: Option<String>,
    /// L'écriture se modifie-t-elle (Story 15-8a, D8) ? Motif d'écran, sur
    /// l'état **présent** : le `PUT` reste seul juge (corps, version, date).
    pub modifiable: bool,
    /// Code d'écran du motif, `null` si `modifiable` — l'une de quatorze valeurs :
    /// `FISCAL_YEAR_CLOSED`, `LATER_FISCAL_YEAR_CLOSED`, `IS_A_REVERSAL`,
    /// `ALREADY_REVERSED`, `OWNED_BY_*`, `MATCHED_BANK_TRANSACTION`,
    /// `DETACHED_SUPPLIER_SETTLEMENT`, `ENTRY_IS_FX_REVALUATION` (Story 37-3a,
    /// juste après la garde d'écriture), `ACCOUNT_FROZEN_FULL` (Story 88-2,
    /// juste avant le verrou), `PERIOD_LOCKED`, `ENTRY_LETTERED` (Story
    /// 15-1a-ii, en dernier).
    pub modification_blocked_by: Option<String>,
    /// Numéro de pièce, nom de l'exercice postérieur clos, numéro du compte
    /// gelé, borne du verrou (`AAAA-MM-JJ`), ou code de lettrage ; `null` sinon.
    pub modification_blocked_label: Option<String>,
    /// Story 88-2 (AC-6) — ce que les **gels** permettent, geste par geste, et
    /// les gels actifs. Champ **additif**, sur ce détail seul (ni la liste, ni
    /// les réponses du `POST` et du `PUT`). ⚠️ Il ne décrit que les gels : pour les
    /// trois gestes d'écriture (`amounts`, `vatAttributes`, `otherAttributes`),
    /// un verdict `allowed` n'ouvre pas un geste que `modifiable: false` ferme
    /// pour un autre motif (pièce, réévaluation, lettrage, contre-passation). Un
    /// tel motif ne ferme ni joindre ni effacer une pièce (Story 41-2) : parmi
    /// les motifs tirés de l'écriture, seul compte le verdict
    /// d'`attachDocument` ou de `deleteDocument`. Les droits de l'utilisateur et
    /// les limites propres à la route s'y ajoutent.
    pub edit_permission: EditPermissionResponse,
    /// Story 30-2c (AC21, C-30-2-15) — le document de la facture fournisseur
    /// dont cette écriture est l'**achat** ou le **règlement**, `null` sinon
    /// (écriture d'une autre origine, facture sans document). Le détail est le
    /// seul constructeur de cette réponse : `null` veut dire « aucun document »,
    /// jamais « non calculé ».
    pub source_document: Option<EntrySourceDocumentResponse>,
    /// Story tva4b-6 (AC-8, C-6-1) — le décompte de TVA dont cette écriture est
    /// l'**écriture de décompte** (`settlement_entry_id`), de la forme de
    /// `settledVatReturn` (concordance, tva4b-2) : `{ vatReturnId, year,
    /// period, periodicity, kind, revision, periodStart, periodEnd }` ; `null`
    /// pour toute autre écriture, et dès que la comptabilisation est annulée
    /// (l'inverse comprise). Champ **additif**, sur ce détail seul.
    pub vat_settlement: Option<ecritures::ReferenceDeDecompte>,
    /// Story tva4b-6 (revue de code P1, M1) — le décompte dont cette écriture
    /// est l'écriture de décompte **annulée** (`role: "cancelled"`) ou la
    /// **contre-passation** de celle-ci (`role: "reversal"`), lu dans
    /// l'historique des annulations : `{ vatReturnId, role }` ; `null` pour
    /// toute autre écriture (l'écriture de décompte en vigueur comprise, que
    /// nomme `vatSettlement`). Champ **additif**, sur ce détail seul.
    pub vat_settlement_cancelled_of: Option<VatSettlementPairResponse>,
    /// Story 87-7a (AC-2) — la date d'une écriture de **transition TVA** nommée
    /// par son audit : la contre-passation prendra cette date ; `null` sinon, sa
    /// contre-passation comprise. Champ **additif**, sur ce détail seul.
    pub vat_transition_date: Option<NaiveDate>,
}

/// Story tva4b-6 (revue de code P1, M1) — la paire d'une comptabilisation
/// annulée, vue d'une de ses deux écritures.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatSettlementPairResponse {
    pub vat_return_id: i64,
    /// `cancelled` (l'écriture de décompte annulée) ou `reversal` (sa
    /// contre-passation).
    pub role: &'static str,
}

impl From<ecritures::PaireDeDecompteAnnulee> for VatSettlementPairResponse {
    fn from(p: ecritures::PaireDeDecompteAnnulee) -> Self {
        Self {
            vat_return_id: p.vat_return_id,
            role: match p.role {
                ecritures::RoleDansLaPaire::Annulee => "cancelled",
                ecritures::RoleDansLaPaire::ContrePassation => "reversal",
            },
        }
    }
}

/// Story 88-2 (AC-6) — la projection de
/// [`kesh_core::accounting::freezes::EditPermission`].
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditPermissionResponse {
    pub amounts: GestureVerdictResponse,
    pub vat_attributes: GestureVerdictResponse,
    pub other_attributes: GestureVerdictResponse,
    /// Joindre une pièce justificative (Story 41-2).
    pub attach_document: GestureVerdictResponse,
    /// Effacer une pièce justificative (Story 41-2).
    pub delete_document: GestureVerdictResponse,
    /// Tous les gels actifs, du plus strict au moins strict.
    pub freezes: Vec<FreezeCauseResponse>,
}

/// Le verdict d'un geste : `allowed`, `needsAcknowledgement` ou `refused`, et
/// sa cause (`null` si permis).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GestureVerdictResponse {
    pub verdict: &'static str,
    pub cause: Option<FreezeCauseResponse>,
}

/// Une cause de gel : `code` (cause d'**écran**, non code d'erreur), `label`
/// non traduit (nom de l'exercice, borne `AAAA-MM-JJ`, numéro du compte) et
/// `details`, les données structurées que l'écran met en forme suisse.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FreezeCauseResponse {
    pub code: &'static str,
    pub label: Option<String>,
    pub details: Option<serde_json::Value>,
}

impl From<&Gel> for FreezeCauseResponse {
    fn from(gel: &Gel) -> Self {
        let details = match gel {
            Gel::FiscalYearClosed {
                fiscal_year_name: Some(name),
            }
            | Gel::LaterFiscalYearClosed {
                fiscal_year_name: name,
                ..
            } => Some(serde_json::json!({ "fiscalYearName": name })),
            Gel::FiscalYearClosed {
                fiscal_year_name: None,
            } => None,
            // Story 84-2 (AC-10) — les deux gels d'un décompte de TVA déposé :
            // `label` null, les dates en ISO (l'écran les met en forme suisse).
            Gel::VatReturnFrozen {
                vat_return_id,
                period_start,
                period_end,
            }
            | Gel::VatPeriodFiled {
                vat_return_id,
                period_start,
                period_end,
                ..
            } => Some(serde_json::json!({
                "vatReturnId": vat_return_id,
                "periodStart": period_start.to_string(),
                "periodEnd": period_end.to_string(),
            })),
            Gel::AccountFrozenFull {
                account_id,
                account_number,
                through,
            }
            | Gel::AccountFrozenAmounts {
                account_id,
                account_number,
                through,
            } => Some(serde_json::json!({
                "accountId": account_id,
                "accountNumber": account_number,
                "through": through.to_string(),
            })),
            Gel::PeriodLocked { through } => {
                Some(serde_json::json!({ "through": through.to_string() }))
            }
        };
        Self {
            code: gel.code(),
            label: gel.label(),
            details,
        }
    }
}

impl From<&Verdict> for GestureVerdictResponse {
    fn from(v: &Verdict) -> Self {
        Self {
            verdict: match v {
                Verdict::Allowed => "allowed",
                Verdict::NeedsAcknowledgement(_) => "needsAcknowledgement",
                Verdict::Refused(_) => "refused",
            },
            cause: v.cause().map(FreezeCauseResponse::from),
        }
    }
}

impl From<&EditPermission> for EditPermissionResponse {
    fn from(p: &EditPermission) -> Self {
        Self {
            amounts: (&p.amounts).into(),
            vat_attributes: (&p.vat_attributes).into(),
            other_attributes: (&p.other_attributes).into(),
            attach_document: (&p.attach_document).into(),
            delete_document: (&p.delete_document).into(),
            freezes: p.freezes.iter().map(FreezeCauseResponse::from).collect(),
        }
    }
}

/// Le document d'une écriture d'achat ou de règlement (Story 30-2c, AC21) :
/// de quoi afficher le lien vers la facture et ouvrir l'aperçu par
/// `GET /supplier-invoices/{supplierInvoiceId}/source-document`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntrySourceDocumentResponse {
    pub supplier_invoice_id: i64,
    pub supplier_invoice_number: Option<String>,
    /// Story 33-1b (#926) — le numéro interne, que dit le lien.
    pub internal_number: Option<String>,
    pub original_filename: String,
}

impl From<imported_supplier_invoices::EntrySourceDocument> for EntrySourceDocumentResponse {
    fn from(d: imported_supplier_invoices::EntrySourceDocument) -> Self {
        Self {
            supplier_invoice_id: d.supplier_invoice_id,
            supplier_invoice_number: d.supplier_invoice_number,
            internal_number: d.internal_number,
            original_filename: d.original_filename,
        }
    }
}

/// La forme `vat` d'une ligne rendue — partagée par les écritures et la liste
/// du recodage (Story 82-3b, AC-2).
impl From<LineVat> for VatLineResponse {
    fn from(v: LineVat) -> Self {
        Self {
            code_id: v.code_id,
            role: v.role.as_str(),
            group: v.group,
            base_amount: v.base_amount.map(|b| b.to_string()),
            activity_id: v.activity_id,
        }
    }
}

impl From<JournalEntryLine> for JournalEntryLineResponse {
    fn from(l: JournalEntryLine) -> Self {
        let foreign = l.foreign().map(|f| ForeignLineResponse {
            currency: f.currency,
            amount: f.amount.normalize().to_string(),
            rate: f.rate.normalize().to_string(),
            rate_source: f.source.as_str(),
        });
        let vat = l.vat().map(VatLineResponse::from);
        Self {
            foreign,
            vat,
            id: l.id,
            account_id: l.account_id,
            line_order: l.line_order,
            debit: l.debit.to_string(),
            credit: l.credit.to_string(),
            project_id: l.project_id,
            lettering_key: l.lettering_key,
            lettering_code: l
                .lettering_key
                .map(kesh_db::repositories::letterings::code_of),
            lettering_origin: l.lettering_origin,
        }
    }
}

fn convert_entry(entry: JournalEntry, lines: Vec<JournalEntryLine>) -> JournalEntryResponse {
    JournalEntryResponse {
        id: entry.id,
        company_id: entry.company_id,
        fiscal_year_id: entry.fiscal_year_id,
        entry_number: entry.entry_number,
        entry_date: entry.entry_date,
        journal: entry.journal.into(),
        description: entry.description,
        version: entry.version,
        reverses_entry_id: entry.reverses_entry_id,
        lines: lines
            .into_iter()
            .map(JournalEntryLineResponse::from)
            .collect(),
        created_at: entry.created_at,
        updated_at: entry.updated_at,
        warnings: Vec::new(),
    }
}

impl From<JournalEntryWithLines> for JournalEntryResponse {
    fn from(w: JournalEntryWithLines) -> Self {
        let mut r = convert_entry(w.entry, w.lines);
        r.warnings = w
            .vat_warnings
            .iter()
            .map(kesh_db::repositories::vat_lines::avertissement_json)
            .collect();
        r
    }
}

// ---------------------------------------------------------------------------
// CoreError → AppError mapping
// ---------------------------------------------------------------------------

/// Promu `pub(crate)` (Story 14-4, P1-L1-ECH) : réutilisé par
/// `routes::opening_balances` pour mapper les erreurs `accounting::validate`
/// sans dupliquer les arms (`ENTRY_UNBALANCED`, `EntryNeedsTwoLines`, …).
pub(crate) fn map_core_error(err: CoreError) -> AppError {
    match err {
        CoreError::EntryUnbalanced { debit, credit } => AppError::EntryUnbalanced {
            debit: debit.to_string(),
            credit: credit.to_string(),
        },
        CoreError::EntryNeedsTwoLines => {
            AppError::Validation("Écriture invalide : au moins deux lignes requises".into())
        }
        CoreError::EntryDescriptionEmpty => {
            AppError::Validation("Écriture invalide : le libellé est obligatoire".into())
        }
        CoreError::EntryNegativeAmount => AppError::Validation(
            "Écriture invalide : montant négatif non permis en saisie directe".into(),
        ),
        CoreError::EntryLineDebitCreditExclusive => AppError::Validation(
            "Écriture invalide : chaque ligne doit avoir soit un débit soit un crédit (exclusif)"
                .into(),
        ),
        CoreError::EntryZeroTotal => {
            AppError::Validation("Écriture invalide : le total ne peut pas être nul".into())
        }
        CoreError::EntryTotalOutOfRange => AppError::Validation(
            "Écriture invalide : le total des débits ou des crédits dépasse la valeur admise"
                .into(),
        ),
        // Story 37-3a (AC-3) — un bras par variante : sans lui, le code et les
        // `details` n'atteindraient jamais le client (repli ci-dessous).
        e @ (CoreError::FxValueOutOfRange { .. }
        | CoreError::FxLineRoundsToZero { .. }
        | CoreError::FxAmountMismatch { .. }) => AppError::FxLine(e),
        // Variantes non-écriture — fallback sur Validation générique.
        other => AppError::Validation(format!("Erreur métier : {other}")),
    }
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// DTO de query params pour `GET /api/v1/journal-entries`.
///
/// Tous les champs sont optionnels. Les dates sont reçues en string
/// (format ISO `YYYY-MM-DD`) et parsées au niveau du handler pour
/// permettre une erreur de validation explicite si le format est invalide.
/// Les montants sont reçus en string décimale et parsés via
/// `Decimal::from_str`.
///
/// **Note sérialisation** : les noms de champs sont en `camelCase` via
/// `rename_all`, mais les variants des enums imbriqués (`SortBy`,
/// `SortDirection`, `Journal`) restent en PascalCase par défaut Rust/serde
/// — cohérent avec `Journal` story 3.2 et documenté dans la spec story 3.4.
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ListJournalEntriesQuery {
    #[serde(default)]
    pub description: Option<String>,
    /// Ne garder que les écritures touchant ce compte (issue #374).
    #[serde(default)]
    pub account_id: Option<i64>,
    #[serde(default)]
    pub amount_min: Option<String>,
    #[serde(default)]
    pub amount_max: Option<String>,
    #[serde(default)]
    pub date_from: Option<String>,
    #[serde(default)]
    pub date_to: Option<String>,
    #[serde(default)]
    pub journal: Option<CoreJournal>,
    #[serde(default = "default_sort_by")]
    pub sort_by: SortBy,
    #[serde(default = "default_sort_dir")]
    pub sort_dir: SortDirection,
    #[serde(default = "default_offset")]
    pub offset: i64,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

/// GET /api/v1/journal-entries — liste paginée avec filtres et tri.
///
/// Query params : `description`, `accountId`, `amountMin`, `amountMax`,
/// `dateFrom`, `dateTo`, `journal`, `sortBy`, `sortDir`, `offset`, `limit`.
/// Tous optionnels. Voir `ListJournalEntriesQuery`.
///
/// Retour : envelope `ListResponse<JournalEntryResponse>` avec
/// `{ items, total, offset, limit }`.
///
/// Comportement par défaut d'Axum sur `Query<T>` : en cas d'erreur de
/// désérialisation (ex: `sortBy=invalid`), Axum retourne un 400 Bad
/// Request avec un corps texte non-JSON. **Intentionnel pour v0.1**
/// (Option A story 3.4) — refactor en extractor custom possible
/// post-MVP si besoin d'un format d'erreur cohérent.
pub async fn list_journal_entries(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListJournalEntriesQuery>,
) -> Result<Json<ListResponse<JournalEntryResponse>>, AppError> {
    // Story 32-4a — bornes, validation (neuf refus, même ordre, mêmes
    // messages) et lecture : `services::ecritures::lister`.
    let demande = ecritures::DemandeListeEcritures {
        description: params.description,
        account_id: params.account_id,
        amount_min: params.amount_min,
        amount_max: params.amount_max,
        date_from: params.date_from,
        date_to: params.date_to,
        journal: params.journal,
        sort_by: params.sort_by,
        sort_dir: params.sort_dir,
        limit: Some(params.limit),
        offset: Some(params.offset),
    };
    let result = ecritures::lister(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        demande,
    )
    .await?;

    Ok(Json(ListResponse {
        items: result
            .items
            .into_iter()
            .map(JournalEntryResponse::from)
            .collect(),
        total: result.total,
        offset: result.offset,
        limit: result.limit,
    }))
}

/// Limite haute sur le nombre de lignes par écriture (garde-fou DoS).
/// Largement au-dessus des usages réels (une écriture standard a 2-10
/// lignes) mais empêche un client abusif de soumettre 100k lignes dans
/// une seule transaction.
/// `pub(crate)` : borne réutilisée par `routes::opening_balances`
/// (défense en profondeur miroir, Story 14-4).
pub(crate) const MAX_LINES_PER_ENTRY: usize = 500;

/// Longueur maximale du libellé (alignée sur la colonne `description VARCHAR(500)`).
const MAX_DESCRIPTION_LEN: usize = 500;

/// GET /api/v1/journal-entries/{id} — détail d'une écriture (lignes incluses),
/// scopée à la company courante.
///
/// **P10 defense in depth** : le scoping `company_id` est délégué à
/// [`journal_entries::find_by_id`] (anti-énumération cross-tenant KF-002).
/// Une écriture inexistante OU appartenant à une autre company retourne
/// `404 NOT_FOUND`, jamais `403` (pas de fuite d'existence).
pub async fn get_journal_entry(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<JournalEntryDetailResponse>, AppError> {
    // Story 32-4a — société, écriture, puis les quatre motifs dans UNE
    // transaction de lecture (Story 15-1b-0, D2) : `services::ecritures::detail`,
    // où vit la garde `get_journal_entry_reads_in_one_transaction`.
    let detail = ecritures::detail(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        id,
    )
    .await?;
    let blocker = detail.blocage_contre_passation;
    let modification = detail.blocage_modification;

    Ok(Json(JournalEntryDetailResponse {
        entry: JournalEntryResponse::from(detail.ecriture),
        reversed_by_entry_id: detail.contre_passee_par,
        reversable: blocker.is_none(),
        reversal_blocked_by: blocker.as_ref().map(|(b, _, _)| b.code().to_string()),
        reversal_blocked_label: blocker.and_then(|(_, _, label)| label),
        modifiable: modification.is_none(),
        modification_blocked_by: modification.as_ref().map(|m| m.code().to_string()),
        modification_blocked_label: modification.and_then(|m| m.label()),
        edit_permission: EditPermissionResponse::from(&detail.permission),
        source_document: detail.piece_source.map(EntrySourceDocumentResponse::from),
        vat_settlement: detail.decompte_tva,
        vat_settlement_cancelled_of: detail
            .paire_decompte_annulee
            .map(VatSettlementPairResponse::from),
        vat_transition_date: detail.date_de_transition,
    }))
}

/// GET /api/v1/journal-entries/{id}/documents — les justificatifs d'une
/// écriture (Story 55-3a, #1607), avec l'état du PDF d'une facture
/// (`pdfStatus`). Les genres sont ceux de `kesh_report::documents`.
///
/// Tout rôle authentifié, clés d'API en lecture comprises, comme le détail ;
/// `404` pour une écriture inconnue ou d'une autre société. Lecture seule : rien
/// n'est figé (D12). Service : `services::ecritures::justificatifs`.
pub async fn get_journal_entry_documents(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<kesh_report::EntryDocument>>, AppError> {
    let documents = ecritures::justificatifs(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        id,
    )
    .await?;
    Ok(Json(documents))
}

/// POST /api/v1/journal-entries/{id}/reverse — contre-passe une écriture.
///
/// ⛔ **Crée une écriture ; de l'origine, ne touche qu'à la marque de lettrage.**
/// L'origine reste intacte dans ses montants, comptes, dates et libellés : c'est
/// l'exigence de l'art. 958f CO — la correction doit être apparente, non
/// substituée à ce qu'elle corrige. Seules ses lignes lettrables encore
/// ouvertes reçoivent la marque `reversal` qui les apparie à leur miroir (R6,
/// Story 15-1a-ii) ; la réponse `201` porte ces lignes lettrées.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`].
///
/// Story 87-7a — une écriture de **transition TVA** se contre-passe à sa propre
/// date ; si sa facture a bougé depuis, `409 VAT_TRANSITION_ENTRY_SETTLED`, levé
/// par le corps **facultatif** `{ "acknowledgeSettledTransition": true }`, lu en
/// octets sans regarder le `Content-Type`
/// ([`super::reconciliation::booleen_facultatif_du_corps`]).
pub async fn reverse_journal_entry(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    body: axum::body::Bytes,
) -> Result<(StatusCode, Json<JournalEntryResponse>), AppError> {
    let confirmee =
        super::reconciliation::booleen_facultatif_du_corps(&body, "acknowledgeSettledTransition")?
            .unwrap_or(false);
    let company = get_company_for(&current_user, &state.pool).await?;
    // Story 35-5a0 — la date du jour, lue une fois sur l'horloge de l'état.
    let aujourd_hui = state.horloge.aujourd_hui();

    let created = kesh_db::retry::retry_on_deadlock("journal_entries::reverse", || {
        journal_entries::reverse_confirmed(
            &state.pool,
            company.id,
            id,
            Acteur::from(&current_user),
            aujourd_hui,
            confirmee,
        )
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(JournalEntryResponse::from(created)),
    ))
}

/// POST /api/v1/journal-entries/{id}/reverse-at-next-fiscal-year-start —
/// contre-passe une écriture au **premier jour de l'exercice qui suit le
/// sien**, dans cet exercice (Story 29-1b, #232) : les transitoires de fin
/// d'exercice.
///
/// **Sans corps** ; une écriture de transition TVA y est refusée
/// (`409 VAT_TRANSITION_ENTRY`, Story 87-7a). Même
/// contre-passation que [`reverse_journal_entry`], à la datation près
/// (`journal_entries::reverse_at_next_fiscal_year_start`) ; refus propres
/// `409 NEXT_FISCAL_YEAR_MISSING` et `409 NEXT_FISCAL_YEAR_CLOSED`, les autres
/// sont ceux de la contre-passation.
///
/// ⚠️ **Rejouée sur interblocage**, comme `/reverse` : mêmes verrous, dans le
/// même ordre, donc mêmes cycles connus.
pub async fn reverse_journal_entry_at_next_fiscal_year_start(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<(StatusCode, Json<JournalEntryResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;

    let created = kesh_db::retry::retry_on_deadlock(
        "journal_entries::reverse_at_next_fiscal_year_start",
        || {
            journal_entries::reverse_at_next_fiscal_year_start(
                &state.pool,
                company.id,
                id,
                Acteur::from(&current_user),
            )
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(JournalEntryResponse::from(created)),
    ))
}

/// Prépare le `NewJournalEntry` d'un `POST` ou d'un `PUT` (Story 15-8a, D4 —
/// extraite du `POST`, jamais recopiée) : trim et longueur du libellé, borne
/// de lignes, parse des montants, `accounting::validate`.
///
/// ⛔ **Refus de FORME uniquement : ne lit pas la base.** C'est ce qui permet
/// de la placer avant le 404 sans révéler l'existence d'une ressource d'une
/// autre société, et hors de la fermeture rejouée sur interblocage.
///
/// `company_id` est celui de la société de l'appelant, jamais une donnée du
/// corps.
fn prepare_new_journal_entry(
    company_id: i64,
    entry_date: NaiveDate,
    journal: CoreJournal,
    description: &str,
    lines: &[CreateJournalEntryLineRequest],
) -> Result<NewJournalEntry, AppError> {
    let draft = parse_entry_body(entry_date, journal, description, lines)?;
    // Garde-fou #1 : validation métier pure (kesh-core).
    // P4 : on récupère le BalancedEntry validé et on l'utilise pour
    // construire le NewJournalEntry, éliminant la duplication fragile
    // entre line_drafts et line_decimals (ex-security theater).
    let balanced = accounting::validate(draft).map_err(map_core_error)?;
    Ok(draft_to_new_entry(company_id, balanced.into_draft()))
}

/// La règle de forme du libellé d'une écriture, **partagée** par la saisie
/// ([`parse_entry_body`]) et le geste « attributs de ligne » (Story 82-2a,
/// AC-1, DRY) : trim dès l'entrée (P5, unique source de vérité), puis longueur
/// avant tout appel à la base (P6). Le « non vide » est celui de
/// `accounting::validate` (`CoreError::EntryDescriptionEmpty`).
fn trimmed_description(description: &str) -> Result<String, AppError> {
    let trimmed = description.trim().to_string();
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::Validation(format!(
            "libellé trop long (max {MAX_DESCRIPTION_LEN} caractères)"
        )));
    }
    Ok(trimmed)
}

/// Partie de [`prepare_new_journal_entry`] **sans** `accounting::validate`
/// (Story 37-3b, AC-2 bis — extraite, partagée par la route de conversion, qui
/// ne valide l'équilibre qu'une fois l'écriture à compléter identifiée sous
/// verrou) : trim et longueur du libellé, borne de lignes du corps reçu, parse
/// des montants et analyse de `foreign` (37-3a AC-6), dans cet ordre. Ne lit
/// pas la base.
fn parse_entry_body(
    entry_date: NaiveDate,
    journal: CoreJournal,
    description: &str,
    lines: &[CreateJournalEntryLineRequest],
) -> Result<JournalEntryDraft, AppError> {
    let trimmed_description = trimmed_description(description)?;

    // P7 : borne haute sur le nombre de lignes (vecteur DoS).
    if lines.len() > MAX_LINES_PER_ENTRY {
        return Err(AppError::Validation(format!(
            "trop de lignes dans l'écriture (max {MAX_LINES_PER_ENTRY})"
        )));
    }

    // Parse des montants (string → Decimal) et analyse de `foreign` (Story
    // 37-3a, AC-6), dans l'ordre du corps. Rejet 400 si format invalide.
    let mut line_drafts: Vec<JournalEntryLineDraft> = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let (debit, credit, foreign) = parse_line_amounts(
            idx + 1,
            line.debit.as_deref(),
            line.credit.as_deref(),
            line.foreign.as_ref(),
        )?;
        // Story tva1-4a (AC-5) : la forme de `vat`, après les montants, dans
        // l'ordre des lignes, sans lecture de la base.
        let vat = parse_vat_line(idx + 1, line.vat.as_ref())?;
        line_drafts.push(JournalEntryLineDraft {
            account_id: line.account_id,
            debit: Money::new(debit),
            credit: Money::new(credit),
            project_id: line.project_id,
            foreign,
            vat,
        });
    }

    Ok(JournalEntryDraft {
        date: entry_date,
        journal,
        description: trimmed_description,
        lines: line_drafts,
    })
}

/// Le `NewJournalEntry` de `kesh-db` d'un brouillon analysé (validé par
/// `accounting::validate` au `POST`/`PUT` ; à valider sous verrou par la
/// conversion).
fn draft_to_new_entry(company_id: i64, validated: JournalEntryDraft) -> NewJournalEntry {
    NewJournalEntry {
        company_id,
        entry_date: validated.date,
        journal: DbJournal::from(validated.journal),
        description: validated.description,
        project_id: None,
        lines: validated
            .lines
            .into_iter()
            .map(|l| NewJournalEntryLine {
                account_id: l.account_id,
                debit: l.debit.amount(),
                credit: l.credit.amount(),
                // Tag analytique par-ligne (19-2) — a traversé validate()
                // verbatim depuis la request.
                project_id: l.project_id,
                // Story 37-3a : la partie en devise analysée, provenance
                // éventuellement `None` (qualifiée par le dépôt).
                foreign: l.foreign,
                // Story tva1-4a (AC-3) : les attributs TVA analysés, opaques
                // pour `validate`.
                vat: l.vat,
            })
            .collect(),
    }
}

/// Plus grande valeur absolue d'un `DECIMAL(19,4)` (quinze chiffres entiers) :
/// au-delà, MariaDB refuserait l'`INSERT` (1264).
fn max_decimal_19_4() -> Decimal {
    Decimal::new(1_000_000_000_000_000, 0)
}

/// Refus de forme d'un attribut TVA de la ligne `line` (rang 1-based) :
/// `400 VALIDATION_ERROR`, `details.line`, message en français littéral
/// nommant le champ (Story tva1-4a, AC-5), comme les refus de
/// [`parse_line_amounts`].
fn vat_form_error(line: usize, field: &str, why: &str) -> AppError {
    AppError::ValidationAtLine {
        message: format!("ligne {line} : lines[{}].vat.{field} {why}", line - 1),
        line: Some(line),
    }
}

/// Analyse l'objet `vat` d'**une** ligne du corps (Story tva1-4a, AC-5) et
/// rend ses attributs TVA, **sans lecture de la base** (le code n'est pas lu :
/// ses contrôles viennent avec la story suivante). Un seul refus, dans cet
/// ordre : `codeId` absent ; `role` absent ou hors des quatre valeurs (`400`
/// de forme) ; rôle différé (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, jusqu'à TVA-7) ;
/// `group` absent ou hors 1-999 ; `baseAmount` sur un rôle autre que `tax`,
/// non décimal, nul ou négatif, de plus de quatre décimales ou hors de
/// `DECIMAL(19,4)`.
fn parse_vat_line(line: usize, vat: Option<&VatLineRequest>) -> Result<Option<LineVat>, AppError> {
    let Some(v) = vat else {
        return Ok(None);
    };
    let code_id = v
        .code_id
        .ok_or_else(|| vat_form_error(line, "codeId", "requis"))?;
    let role_str = v
        .role
        .as_deref()
        .ok_or_else(|| vat_form_error(line, "role", "requis (base ou tax)"))?;
    let role = VatLineRole::from_str(role_str).map_err(|_| {
        vat_form_error(line, "role", &format!("inconnu ({role_str}) : base ou tax"))
    })?;
    if role.is_deferred() {
        return Err(AppError::VatRoleDeferredNotSupported { line });
    }
    let group = v
        .group
        .ok_or_else(|| vat_form_error(line, "group", "requis (1 à 999)"))?;
    if !(1..=999).contains(&group) {
        return Err(vat_form_error(
            line,
            "group",
            &format!("hors bornes ({group}) : 1 à 999"),
        ));
    }
    // Contrôlé dans 1..=999 : la conversion en `i16` ne peut pas échouer.
    let group =
        i16::try_from(group).map_err(|_| vat_form_error(line, "group", "hors bornes : 1 à 999"))?;
    let base_amount = match v.base_amount.as_deref() {
        None => None,
        Some(_) if !role.is_tax() => {
            return Err(vat_form_error(
                line,
                "baseAmount",
                "réservé à une ligne de TVA (role tax)",
            ));
        }
        Some(s) => {
            let b = Decimal::from_str(s)
                .map_err(|_| vat_form_error(line, "baseAmount", &format!("invalide ({s})")))?;
            if b <= Decimal::ZERO {
                return Err(vat_form_error(
                    line,
                    "baseAmount",
                    "doit être strictement positif",
                ));
            }
            if b.normalize().scale() > 4 {
                return Err(vat_form_error(
                    line,
                    "baseAmount",
                    "porte plus de quatre décimales",
                ));
            }
            if b >= max_decimal_19_4() {
                return Err(vat_form_error(
                    line,
                    "baseAmount",
                    "dépasse quinze chiffres entiers",
                ));
            }
            Some(b)
        }
    };
    Ok(Some(LineVat {
        code_id,
        role,
        group,
        base_amount,
        activity_id: v.activity_id,
    }))
}

/// Analyse un décimal du corps d'une ligne (refus 400 `Validation`).
fn parse_decimal(line: usize, champ: &str, s: &str) -> Result<Decimal, AppError> {
    Decimal::from_str(s)
        .map_err(|e| AppError::Validation(format!("ligne {line}: {champ} invalide ({e})")))
}

/// Analyse les montants d'**une** ligne du corps — `debit`, `credit` et
/// `foreign` (Story 37-3a, AC-6) — et rend `(débit, crédit, partie en devise)`,
/// la ligne complétée **sans lecture de la base** (V1, V2, CR-6) :
///
/// - ligne CHF (sans `foreign`) : `debit` **et** `credit` requis (400) ;
/// - ligne en devise : `amount` requis ; un `debit`, `credit` ou `chf` négatif
///   → `EntryNegativeAmount` avant tout calcul ; un seul de `debit`/`credit`
///   fourni vaut l'autre à 0 ; `chf` et `debit`/`credit` fournis doivent
///   s'égaler (`FX_AMOUNT_MISMATCH`) ; `debit` et `credit` tous deux nuls (ou
///   l'un nul et l'autre absent) avec `side` valent des colonnes absentes, le
///   CHF est calculé (#1311) ; sans `rate`, le cours se déduit du CHF
///   de référence (`rate_from_chf`, marqueur `rate_derived`) — ni cours ni CHF
///   → 400 ; sans `debit`/`credit`, `side` est requis et reçoit le CHF (fourni,
///   ou `round(montant × cours, 2)`) ; avec, `side` doit désigner la seule
///   colonne non nulle s'il y en a exactement une ;
/// - `rateSource` parmi `afc`, `manual` (absent → `None`, qualifié par le
///   dépôt) ; `revaluation` et toute autre valeur → 400.
///
/// `pub(crate)` : les routes d'ouverture et de complément (37-3b) emploient la
/// même analyse.
pub(crate) fn parse_line_amounts(
    line: usize,
    debit: Option<&str>,
    credit: Option<&str>,
    foreign: Option<&ForeignLineRequest>,
) -> Result<(Decimal, Decimal, Option<ForeignAmount>), AppError> {
    let debit = debit.map(|s| parse_decimal(line, "débit", s)).transpose()?;
    let credit = credit
        .map(|s| parse_decimal(line, "crédit", s))
        .transpose()?;
    let Some(f) = foreign else {
        return match (debit, credit) {
            (Some(d), Some(c)) => Ok((d, c, None)),
            _ => Err(AppError::Validation(format!(
                "ligne {line}: débit et crédit requis"
            ))),
        };
    };
    let amount = f
        .amount
        .as_deref()
        .ok_or_else(|| AppError::Validation(format!("ligne {line}: montant en devise requis")))
        .and_then(|s| parse_decimal(line, "montant en devise", s))?;
    let rate = f
        .rate
        .as_deref()
        .map(|s| parse_decimal(line, "cours", s))
        .transpose()?;
    let chf = f
        .chf
        .as_deref()
        .map(|s| parse_decimal(line, "montant CHF", s))
        .transpose()?;
    let source = match f.rate_source.as_deref() {
        None => None,
        Some("afc") => Some(RateProvenance::Afc),
        Some("manual") => Some(RateProvenance::Manual),
        Some(other) => {
            return Err(AppError::Validation(format!(
                "ligne {line}: provenance du cours inconnue ({other}) : afc ou manual"
            )));
        }
    };
    let side = match f.side.as_deref() {
        None => None,
        Some("debit") => Some(true),
        Some("credit") => Some(false),
        Some(other) => {
            return Err(AppError::Validation(format!(
                "ligne {line}: côté inconnu ({other}) : debit ou credit"
            )));
        }
    };
    // Signe d'abord (l'ordre des refus de l'AC-3 ne dépend pas de `rate`).
    if [debit, credit, chf]
        .iter()
        .flatten()
        .any(|d| d.is_sign_negative() && !d.is_zero())
    {
        return Err(map_core_error(CoreError::EntryNegativeAmount));
    }
    // Des colonnes à 0 avec un `side` ne portent aucun CHF : elles valent des
    // colonnes absentes (#1311). Sans `side`, rien ne dirait où poser le CHF :
    // la ligne garde son refus.
    let (debit, credit) = if side.is_some()
        && debit.unwrap_or_default().is_zero()
        && credit.unwrap_or_default().is_zero()
    {
        (None, None)
    } else {
        (debit, credit)
    };
    let fournis = debit.is_some() || credit.is_some();
    // Somme vérifiée : deux montants proches de la borne de `Decimal` ne
    // doivent pas faire paniquer le handler (revue de code P2).
    let somme = debit
        .unwrap_or_default()
        .checked_add(credit.unwrap_or_default())
        .ok_or(AppError::FxLine(CoreError::FxValueOutOfRange { line }))?;
    let chf_ref = chf.or(fournis.then_some(somme));
    if let (Some(c), true) = (chf, fournis)
        && c != somme
    {
        return Err(AppError::FxChfConflict {
            line,
            cause: FxChfConflict::DebitCredit,
            expected: c,
            provided: somme,
        });
    }
    let (rate, rate_derived) = match rate {
        Some(r) => (r, false),
        None => {
            let c = chf_ref.ok_or_else(|| {
                AppError::Validation(format!("ligne {line}: cours ou montant CHF requis"))
            })?;
            let r = rate_from_chf(&amount, &c).map_err(|e| match e {
                RateFromChfError::OutOfRange => {
                    AppError::FxLine(CoreError::FxValueOutOfRange { line })
                }
                RateFromChfError::Mismatch { expected } => AppError::FxChfConflict {
                    line,
                    cause: FxChfConflict::NoExactRate,
                    expected,
                    provided: c,
                },
            })?;
            (r, true)
        }
    };
    let (debit, credit) = if fournis {
        let (d, c) = (debit.unwrap_or_default(), credit.unwrap_or_default());
        if let Some(cote_debit) = side
            && (d.is_zero() != c.is_zero())
            && cote_debit == d.is_zero()
        {
            return Err(AppError::Validation(format!(
                "ligne {line}: le côté ne désigne pas la colonne renseignée"
            )));
        }
        (d, c)
    } else {
        let cote_debit = side.ok_or_else(|| {
            AppError::Validation(format!(
                "ligne {line}: côté requis (debit ou credit) quand débit et crédit sont absents"
            ))
        })?;
        let montant = match chf {
            Some(c) => c,
            None => fx_chf(&amount, &rate)
                .map_err(|_| AppError::FxLine(CoreError::FxValueOutOfRange { line }))?,
        };
        if cote_debit {
            (montant, Decimal::ZERO)
        } else {
            (Decimal::ZERO, montant)
        }
    };
    Ok((
        debit,
        credit,
        Some(ForeignAmount {
            declared_currency: f.currency.clone(),
            amount,
            rate,
            source,
            rate_derived,
        }),
    ))
}

/// POST /api/v1/journal-entries — crée une écriture en partie double.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`] ; le `NewJournalEntry` est cloné à
/// chaque tentative, et la correspondance d'erreur vient après le rejeu.
pub async fn create_journal_entry(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(body): Json<CreateJournalEntryBody>,
) -> Result<(StatusCode, Json<JournalEntryResponse>), AppError> {
    let policy = DuplicatePolicy::from_confirmation(body.confirm_not_duplicate);
    let req = body.entry;
    borner(req.entry_date, "entryDate")?;
    let company = get_company_for(&current_user, &state.pool).await?;

    // Refus de FORME d'abord (Story 15-8a, C-15-8-16) : ils ne lisent pas la
    // base. ⚠️ Effet de bord assumé : un corps déséquilibré ET sans exercice
    // rend désormais `ENTRY_UNBALANCED` avant `NO_FISCAL_YEAR`.
    let new = prepare_new_journal_entry(
        company.id,
        req.entry_date,
        req.journal,
        &req.description,
        &req.lines,
    )?;

    // Pré-check exercice couvrant la date (distingue NO_FISCAL_YEAR
    // et FISCAL_YEAR_CLOSED pour l'UX).
    let covering =
        fiscal_years::find_covering_date(&state.pool, company.id, req.entry_date).await?;
    let fiscal_year = match covering {
        None => {
            return Err(AppError::NoFiscalYear {
                date: req.entry_date.to_string(),
            });
        }
        Some(fy) if fy.status == kesh_db::entities::FiscalYearStatus::Closed => {
            return Err(AppError::FiscalYearClosed {
                date: req.entry_date.to_string(),
            });
        }
        Some(fy) => fy,
    };

    // Création atomique (re-lock FY + numérotation + INSERT + balance check).
    // P2 : mapping stable via variants DbError dédiés (plus de matching sur
    // le contenu du message).
    let result = kesh_db::retry::retry_on_deadlock("journal_entries::create_with_policy", || {
        journal_entries::create_with_policy(
            &state.pool,
            fiscal_year.id,
            Acteur::from(&current_user),
            new.clone(),
            policy,
        )
    })
    .await
    .map_err(|e| match e {
        // Race condition : clôture concurrente après le pré-check.
        kesh_db::errors::DbError::FiscalYearClosed => AppError::FiscalYearClosed {
            date: req.entry_date.to_string(),
        },
        other => AppError::from(other),
    })?;

    Ok((
        StatusCode::CREATED,
        Json(JournalEntryResponse::from(result)),
    ))
}

// ---------------------------------------------------------------------------
// Story 82-1a (#396 b, c) — l'assistant de TVA
// ---------------------------------------------------------------------------

/// Corps de `POST /api/v1/journal-entries/vat-assistant` (Story 82-1a, AC-3).
///
/// ⚠️ **Tous les champs sont facultatifs à la désérialisation** et jugés dans le
/// handler, pour qu'un champ absent ou mal formé rende le `400 VALIDATION_ERROR`
/// qui le nomme, et non le `422` en texte d'axum (patron [`VatLineRequest`]).
/// `kind`, `date`, `amount` et `invoicedVat` sont des chaînes ; un identifiant
/// qui n'est pas un entier JSON rend le `422` d'axum, comme `codeId` au `POST`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VatAssistantRequest {
    /// `purchase` ou `sale`.
    #[serde(default)]
    pub kind: Option<String>,
    /// `AAAA-MM-JJ` : la date de l'écriture, qui fixe le réglage TVA.
    #[serde(default)]
    pub date: Option<String>,
    /// La charge (achat) ou le produit (vente).
    #[serde(default)]
    pub account_id: Option<i64>,
    /// La trésorerie, le débiteur ou le créancier.
    #[serde(default)]
    pub counterparty_account_id: Option<i64>,
    /// Le code TVA ; absent, il est proposé par le compte.
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// Le montant, HT ou TTC selon la convention de l'année (`amountMode`).
    #[serde(default)]
    pub amount: Option<String>,
    /// La TVA de la pièce, prise telle quelle.
    #[serde(default)]
    pub invoiced_vat: Option<String>,
}

/// Une ligne proposée : la forme d'une ligne du `POST /journal-entries`
/// (`vat` omis sans TVA) plus `part`, que le `POST` ignore (C-82-1a-2).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatAssistantLineResponse {
    pub account_id: i64,
    pub debit: String,
    pub credit: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat: Option<VatLineResponse>,
    /// `base`, `tax`, `nonDeductible` ou `counterparty`.
    pub part: &'static str,
}

/// Réponse de `POST /api/v1/journal-entries/vat-assistant` (AC-3).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatAssistantResponse {
    pub kind: &'static str,
    pub date: NaiveDate,
    /// La date est-elle assujettie ?
    pub subject: bool,
    /// `not_registered`, `year_not_set`, `null`.
    pub reason: Option<&'static str>,
    /// La méthode de l'année, `null` hors assujettissement.
    pub method: Option<&'static str>,
    /// `agreed`, `received`, `null` hors assujettissement — informatif
    /// (C-82-1a-4).
    pub consideration: Option<&'static str>,
    /// `net`, `gross`, `null` hors assujettissement.
    pub amount_mode: Option<&'static str>,
    /// La convention de l'année, `null` hors assujettissement.
    pub prices_include_vat: Option<bool>,
    pub vat_code_id: Option<i64>,
    /// `entered`, `account`, `equivalence`, `null`.
    pub code_source: Option<&'static str>,
    /// Le taux tel qu'enregistré, au moins deux décimales, sans arrondi.
    pub rate: Option<String>,
    /// `invoiced`, `computed`, `null`.
    pub vat_source: Option<&'static str>,
    pub lines: Vec<VatAssistantLineResponse>,
    /// Les avertissements de 81-4b, omis sans avertissement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<serde_json::Value>,
}

/// Refus de forme du corps de l'assistant : `400 VALIDATION_ERROR` nommant le
/// champ.
fn assistant_champ(champ: &str, why: &str) -> AppError {
    AppError::Validation(format!("{champ} : {why}"))
}

/// Un montant du corps de l'assistant, contrôlé **avant tout calcul**
/// (C-82-1a-3, C-82-1a-5) : décimal, quatre décimales au plus, au plus
/// `MAX_LINE_TOTAL` (10¹² : `montant × taux` ne déborde pas un `Decimal`), non
/// négatif **avant l'arrondi** (`-0.004` est refusé, et non lu `0.00`), puis
/// arrondi au centime.
fn assistant_montant(champ: &str, s: &str) -> Result<Decimal, AppError> {
    use crate::routes::limits::{MAX_DECIMAL_SCALE, MAX_LINE_TOTAL};
    let d = Decimal::from_str(s.trim())
        .map_err(|_| assistant_champ(champ, &format!("« {s} » n’est pas un montant décimal")))?;
    if d.normalize().scale() > MAX_DECIMAL_SCALE {
        return Err(assistant_champ(champ, "porte plus de quatre décimales"));
    }
    if d.is_sign_negative() && !d.is_zero() {
        return Err(assistant_champ(champ, "ne peut être inférieur à zéro"));
    }
    if d.abs() > *MAX_LINE_TOTAL {
        return Err(assistant_champ(champ, "dépasse 1 000 000 000 000"));
    }
    Ok(Money::new(d).round_to_centimes().amount())
}

/// Le taux tel qu'enregistré, en chaîne d'au moins deux décimales, **sans
/// arrondi** (`8.10`, `8.101`).
fn taux_texte(taux: Decimal) -> String {
    let mut t = taux.normalize();
    if t.scale() < 2 {
        t.rescale(2);
    }
    t.to_string()
}

/// `POST /api/v1/journal-entries/vat-assistant` — propose, **sans rien écrire**,
/// les lignes codées d'un achat ou d'une vente selon le réglage TVA de la date
/// (Story 82-1a, #396 b et c) :
///
/// 1. refus de forme du corps (`400 VALIDATION_ERROR` nommant le champ) ;
/// 2. dans **une transaction de lecture**, terminée par `rollback` : les
///    réglages de facturation (`find_by_company`, sans création ni verrou), les
///    deux comptes (`404` hors de la société), le compte de TVA du genre
///    (`compte_tva_designe`, partagée avec 82-5a) et son refus comme ligne
///    (`VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`), le statut de la date, le code saisi
///    (`VAT_CODE_NOT_FOUND`) ou proposé (la lecture de `GET /vat-codes/proposal`,
///    `vat_lines::proposer_code`), le taux de sa catégorie à la date ;
/// 3. `proposer_lignes` (`kesh-core`), puis `controler_lignes` (81-4b) sur les
///    lignes proposées : ses refus sans rang dans le message (C-82-1a-7), ses
///    avertissements dans `warnings`.
///
/// Les lignes rendues se postent telles quelles par `POST /journal-entries`.
pub async fn vat_assistant(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(body): Json<VatAssistantRequest>,
) -> Result<Json<VatAssistantResponse>, AppError> {
    use kesh_core::accounting::vat_assistant::{
        self as assistant, CompteTva, EntreeAssistant, GenreAssistant,
    };
    use kesh_core::accounting::vat_lines::{self as core_vat_lines, LigneACoder};
    use kesh_core::accounting::vat_settings::StatutTva;
    use kesh_db::entities::AccountRole as DbRole;
    use kesh_db::repositories::{
        accounts, company_invoice_settings, vat_codes, vat_lines, vat_rates, vat_settings,
    };
    use std::collections::{HashMap, HashSet};

    use crate::errors::VatAssistantRefusal as Refus;
    use crate::vat_tax_account::{CompteTvaDesigne, colonne_du_role, compte_tva_designe};

    // 1. Forme du corps — aucune lecture.
    let genre = match body.kind.as_deref() {
        Some("purchase") => GenreAssistant::Achat,
        Some("sale") => GenreAssistant::Vente,
        None => return Err(assistant_champ("kind", "requis (purchase ou sale)")),
        Some(autre) => {
            return Err(assistant_champ(
                "kind",
                &format!("« {autre} » inconnu : purchase ou sale"),
            ));
        }
    };
    let date = match body.date.as_deref() {
        None | Some("") => return Err(assistant_champ("date", "requise (AAAA-MM-JJ)")),
        Some(s) => {
            let d = NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| {
                assistant_champ("date", &format!("« {s} » n’est pas une date AAAA-MM-JJ"))
            })?;
            borner(d, "date")?;
            d
        }
    };
    let account_id = body
        .account_id
        .ok_or_else(|| assistant_champ("accountId", "requis"))?;
    let counterparty_id = body
        .counterparty_account_id
        .ok_or_else(|| assistant_champ("counterpartyAccountId", "requis"))?;
    if account_id == counterparty_id {
        return Err(assistant_champ(
            "counterpartyAccountId",
            "doit différer de accountId",
        ));
    }
    let montant = match body.amount.as_deref() {
        None => return Err(assistant_champ("amount", "requis")),
        Some(s) => assistant_montant("amount", s)?,
    };
    if montant <= Decimal::ZERO {
        return Err(assistant_champ(
            "amount",
            "doit être strictement positif (au centime)",
        ));
    }
    // Le signe est jugé avant l'arrondi, par `assistant_montant`.
    let tva_facturee = body
        .invoiced_vat
        .as_deref()
        .map(|s| assistant_montant("invoicedVat", s))
        .transpose()?;

    // 2. Lectures, dans une transaction de lecture jamais validée.
    let company_id = current_user.company_id;
    // `begin_sur`, non `begin` : `state.pool` reste visible à l'inventaire de `services_motif.rs`.
    let mut tx = begin_sur(&state.pool).await?;
    let reglages = company_invoice_settings::find_by_company(&mut *tx, company_id).await?;
    let principal = accounts::find_by_id_in_company(&mut *tx, account_id, company_id)
        .await?
        .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))?;
    let contrepartie = accounts::find_by_id_in_company(&mut *tx, counterparty_id, company_id)
        .await?
        .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))?;
    let role_tva = match genre {
        GenreAssistant::Achat => DbRole::VatRecoverable,
        GenreAssistant::Vente => DbRole::VatPayable,
    };
    let (designe, colonne) = match &reglages {
        None => (CompteTvaDesigne::NonDesigne, None),
        Some(r) => (
            compte_tva_designe(&mut tx, company_id, r, role_tva).await?,
            colonne_du_role(r, role_tva).flatten(),
        ),
    };
    // Le compte de TVA désigné pris pour l'un des deux comptes, quel que soit
    // son rôle et le statut de la date (Q-82-1b-1).
    if let Some(id) = colonne {
        if id == account_id {
            return Err(AppError::VatAssistantRefused(Refus::TaxAccountAsLine {
                field: "accountId",
            }));
        }
        if id == counterparty_id {
            return Err(AppError::VatAssistantRefused(Refus::TaxAccountAsLine {
                field: "counterpartyAccountId",
            }));
        }
    }
    let statut = vat_settings::status_at_on(&mut tx, company_id, date).await?;
    // Story 86-3 (AC-6) : l'activité du code retenu, que `code_lu` ne garde pas.
    let mut activite_du_code_retenu: Option<i64> = None;
    let (code, code_source) = match body.vat_code_id {
        Some(id) => {
            let c = vat_codes::find_by_id_for_company(&mut tx, company_id, id)
                .await?
                .ok_or(AppError::VatAssistantRefused(Refus::CodeNotFound))?;
            activite_du_code_retenu = c.activity_id;
            (Some((id, vat_lines::code_lu(&c)?)), Some("entered"))
        }
        None => {
            let (proposition, _) = vat_lines::proposer_code(&mut tx, company_id, account_id, date)
                .await?
                .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))?;
            match proposition.code_id {
                None => (None, None),
                Some(id) => match vat_codes::find_by_id_for_company(&mut tx, company_id, id).await?
                {
                    None => (None, None),
                    Some(c) => {
                        activite_du_code_retenu = c.activity_id;
                        (
                            Some((id, vat_lines::code_lu(&c)?)),
                            proposition.source.map(|s| s.as_str()),
                        )
                    }
                },
            }
        }
    };
    // Le taux se lit dans la juridiction du code (Story 81-1c, AC-7.8), comme
    // au contrôle des lignes codées (`kesh_db::repositories::vat_lines`).
    let categorie = code
        .as_ref()
        .and_then(|(_, c)| c.rate_category.clone().map(|cat| (c.jurisdiction, cat)));
    let taux = match &categorie {
        Some((jur, cat)) => {
            vat_rates::find_for_category_at_date(&mut *tx, company_id, *jur, cat, date)
                .await?
                .map(|r| r.rate)
        }
        None => None,
    };
    // Story 86-3 (AC-6, C-3-21) — les taux nets, lus **avant** le `rollback` par la
    // fonction de la saisie, en TDFN ou au taux forfaitaire, pour un code d'activité
    // seulement (aucune lecture hors de ce cas).
    let activite_et_taux_nets = match (&statut, activite_du_code_retenu, &code) {
        (StatutTva::Assujetti { reglage, .. }, Some(activite), Some((code_id, _)))
            if reglage.method.impot_au_decompte() =>
        {
            let taux_nets =
                vat_lines::lire_taux_nets_in_tx(&mut *tx, company_id, reglage.year, &[activite])
                    .await?;
            Some((HashMap::from([(*code_id, activite)]), taux_nets))
        }
        _ => None,
    };
    tx.rollback()
        .await
        .map_err(|e| AppError::Internal(format!("rollback tx: {e}")))?;

    // 3. La proposition, puis les contrôles de 81-4b sur ses lignes.
    let compte_tva = match &designe {
        CompteTvaDesigne::Designe(a) => CompteTva::Designe(a.id),
        CompteTvaDesigne::NonDesigne => CompteTva::NonDesigne,
        CompteTvaDesigne::MauvaisRole => CompteTva::MauvaisRole,
    };
    let brouillon = assistant::proposer_lignes(EntreeAssistant {
        genre,
        statut: &statut,
        code: code.as_ref().map(|(id, c)| (*id, c)),
        taux,
        montant,
        tva_facturee,
        compte_principal: account_id,
        contrepartie: counterparty_id,
        compte_tva,
    })
    .map_err(|refus| AppError::VatAssistantRefused(Refus::Assistant { refus, genre }))?;

    // Rôle et type par la conversion de 81-4b (`vat_lines::role_et_type`).
    let tva_lue = match &designe {
        CompteTvaDesigne::Designe(a) => Some(&**a),
        _ => None,
    };
    let mut comptes = HashMap::new();
    for a in [&principal, &contrepartie].into_iter().chain(tva_lue) {
        let lu = vat_lines::role_et_type(a.role.map(|r| r.as_str()), a.account_type.as_str())?;
        comptes.insert(a.id, lu);
    }
    let mut a_coder = Vec::with_capacity(brouillon.lignes.len());
    for (i, l) in brouillon.lignes.iter().enumerate() {
        let (role, account_type) = comptes.get(&l.compte).copied().ok_or_else(|| {
            AppError::Internal(format!("assistant de TVA : compte {} non lu", l.compte))
        })?;
        a_coder.push(LigneACoder {
            rang: i + 1,
            debit: l.debit,
            credit: l.credit,
            vat: l.vat.clone(),
            role,
            account_type,
        });
    }
    let codes: HashMap<i64, core_vat_lines::CodeLu> =
        code.iter().map(|(id, c)| (*id, c.clone())).collect();
    let taux_par_categorie: core_vat_lines::TauxALaDate =
        categorie.iter().map(|c| (c.clone(), taux)).collect();
    let mut avertissements = core_vat_lines::controler_lignes(
        &a_coder,
        &statut,
        &codes,
        &HashSet::new(),
        &taux_par_categorie,
    )
    .map_err(|refus| {
        let part = brouillon
            .lignes
            .get(refus.ligne.saturating_sub(1))
            .map_or(assistant::Part::Base, |l| l.part);
        AppError::VatAssistantRefused(Refus::Line { refus, part })
    })?;
    // Story 86-3 (AC-6) — les avertissements de taux net, par la fonction de la saisie.
    if let Some((activite_du_code, taux_nets)) = &activite_et_taux_nets {
        avertissements.extend(core_vat_lines::avertissements_taux_net_des_lignes(
            &a_coder,
            &statut,
            activite_du_code,
            taux_nets,
        ));
    }
    // Story 86-9 (R-10, revue P1 M1) — la ligne que le formulaire ne comptera pas,
    // par la fonction de la saisie : avertie à l'aperçu, jamais refusée.
    let codes_a_activite: HashSet<i64> = code
        .iter()
        .filter(|_| activite_du_code_retenu.is_some())
        .map(|(id, _)| *id)
        .collect();
    avertissements.extend(core_vat_lines::avertissements_lignes_non_servies(
        &a_coder,
        &statut,
        &codes,
        &codes_a_activite,
    ));

    let (subject, reason, method, consideration, prices_include_vat) = match &statut {
        StatutTva::NonAssujetti { motif } => (false, Some(motif.as_str()), None, None, None),
        StatutTva::Assujetti { reglage, .. } => (
            true,
            None,
            Some(reglage.method.as_str()),
            Some(reglage.consideration.as_str()),
            Some(reglage.prices_include_vat),
        ),
    };
    let lines = brouillon
        .lignes
        .iter()
        .map(|l| VatAssistantLineResponse {
            account_id: l.compte,
            debit: kesh_core::types::format_two_decimals(l.debit),
            credit: kesh_core::types::format_two_decimals(l.credit),
            vat: l.vat.as_ref().map(|v| VatLineResponse {
                code_id: v.code_id,
                role: v.role.as_str(),
                group: v.group,
                base_amount: None,
                activity_id: None,
            }),
            part: l.part.as_str(),
        })
        .collect();
    Ok(Json(VatAssistantResponse {
        kind: genre.as_str(),
        date,
        subject,
        reason,
        method,
        consideration,
        amount_mode: brouillon.mode.map(|m| m.as_str()),
        prices_include_vat,
        vat_code_id: code.as_ref().map(|(id, _)| *id),
        code_source,
        rate: taux.map(taux_texte),
        vat_source: brouillon.source_tva.map(|s| s.as_str()),
        lines,
        warnings: (!avertissements.is_empty())
            .then(|| vat_lines::avertissements_json(&avertissements)),
    }))
}

/// Corps de `POST /api/v1/journal-entries/conversions` (Story 37-3b, AC-2 bis).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateConversionRequest {
    /// Les deux écritures de la conversion, chacune au format de
    /// `POST /journal-entries` ; une autre longueur rend 400.
    pub entries: Vec<CreateJournalEntryRequest>,
    /// Demande au serveur de calculer la ligne de différence de change de
    /// l'écriture à compléter (A31) ; absent = `false`. Un champ non booléen
    /// rend 400 (extracteur).
    #[serde(default)]
    pub complete_difference: bool,
    /// `true` : l'appelant confirme que la conversion n'est pas un doublon
    /// (Story 53-1b, #1365 ; lève le refus `JOURNAL_ENTRY_PROBABLE_DUPLICATE`
    /// de **chacune** des deux écritures, une entrée d'audit par écriture
    /// levée) ; absent = `false`. Un champ non booléen ou `null` rend 400
    /// (extracteur). ⛔ Il vit **au niveau du corps** : un `confirmNotDuplicate`
    /// dans `entries[i]` est ignoré (la saisie a son propre corps,
    /// [`CreateJournalEntryBody`]).
    #[serde(default)]
    pub confirm_not_duplicate: bool,
}

crate::extractors::impl_validation_extractor!(
    ConversionBody,
    CreateConversionRequest,
    "entries (deux écritures), completeDifference (booléen), confirmNotDuplicate (booléen)"
);

/// Réponse 201 de la conversion : les deux écritures créées, dans l'ordre du
/// corps.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionResponse {
    pub entries: Vec<JournalEntryResponse>,
}

/// Le refus d'une conversion en `AppError`, l'écriture visée en
/// [`AppError::ConversionEntry`]. Un interblocage reste un
/// `AppError::Database` nu : l'enveloppe de rejeu doit le reconnaître.
fn conversion_error(
    e: kesh_db::repositories::journal_entry_conversions::ConversionError,
) -> AppError {
    use kesh_db::repositories::journal_entry_conversions::ConversionErrorKind as K;
    let err = match e.kind {
        K::Db(d) if kesh_db::retry::is_deadlock_error(&d) => return AppError::Database(d),
        K::Db(d) => AppError::from(d),
        K::Core(c) => map_core_error(c),
        K::TransitUnbalanced { entry1, entry2 } => AppError::FxConversionTransitUnbalanced {
            entry1: entry1.to_string(),
            entry2: entry2.to_string(),
        },
        K::Validation { reason, line } => AppError::ValidationAtLine {
            message: crate::errors::conversion_validation_message(&reason),
            line,
        },
        K::NoFiscalYear(date) => AppError::NoFiscalYear {
            date: date.to_string(),
        },
        K::FiscalYearClosed(date) => AppError::FiscalYearClosed {
            date: date.to_string(),
        },
    };
    match e.entry {
        Some(entry) => AppError::ConversionEntry {
            entry,
            error: Box::new(err),
        },
        None => err,
    }
}

/// La réponse d'un refus de la conversion : celle de l'erreur, à laquelle un
/// refus qui vise une écriture ajoute `details.entry` (1 ou 2, rang dans le
/// corps) — **mécanisme commun** à tous les refus d'une écriture : un refus
/// sans `details` en reçoit (`{ "entry": n }`), un refus qui en porte les garde
/// et y ajoute `entry`. Le corps produit par l'erreur est relu, complété et
/// réécrit ; statut et en-têtes sont gardés (hors `Content-Length`).
async fn conversion_refusal(err: AppError) -> axum::response::Response {
    use axum::response::IntoResponse;
    let AppError::ConversionEntry { entry, error } = err else {
        return err.into_response();
    };
    crate::errors::refus_avec_detail(*error, "entry", serde_json::json!(entry)).await
}

/// POST /api/v1/journal-entries/conversions — passe une conversion entre deux
/// devises par le compte de conversion (Story 37-3b, AC-2 bis, R7) : **deux
/// écritures dans une transaction**, tout ou rien, chacune soumise à tous les
/// contrôles de `POST /journal-entries`.
///
/// Refus, une seule raison, dans l'ordre : `entries` de longueur ≠ 2 (400) ;
/// puis, **avant la transaction**, écriture par écriture dans l'ordre du corps
/// (`details.entry`) : date, libellé, nombre de lignes, analyse de `foreign`
/// (37-3a AC-6) et contrôle FX par ligne (37-3a AC-3) — sans
/// `accounting::validate`, qui attend l'identification de l'écriture à
/// compléter ; puis, sous verrou, l'ordre de
/// [`kesh_db::repositories::journal_entry_conversions::create_conversion_with_policy`],
/// où **chaque écriture**, dans l'ordre chronologique, passe la règle
/// anti-doublon de `POST /journal-entries` (Story 53-1b : `409
/// JOURNAL_ENTRY_PROBABLE_DUPLICATE`, `details.entry` = le rang, dans le corps,
/// de la première écriture identique ; `confirmNotDuplicate: true` au corps la
/// lève). Les refus propres à la conversion (compte de conversion, devises)
/// précèdent le doublon ; le doublon de la première écriture est rendu avant
/// les refus de création de la seconde.
/// La ligne de différence n'est calculée que sur `completeDifference: true`
/// (A31). Réponse 201 `{ entries }` dans l'ordre du corps ; audit
/// `journal_entry.created` ×2.
///
/// ⚠️ **Rejouée sur interblocage** (enveloppe `retry_app_on_deadlock`) : la
/// transaction est rejouée entière ; voir l'en-tête du module du dépôt pour
/// les cycles de verrous.
pub async fn create_conversion(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    ConversionBody(req): ConversionBody,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let result: Result<ConversionResponse, AppError> = async {
        if req.entries.len() != 2 {
            return Err(AppError::Validation(crate::errors::t(
                "error-conversion-two-entries",
                "Une conversion porte exactement deux écritures (entries).",
            )));
        }
        let company = get_company_for(&current_user, &state.pool).await?;
        let mut news: Vec<NewJournalEntry> = Vec::with_capacity(2);
        for (idx, e) in req.entries.iter().enumerate() {
            let tag = |error: AppError| AppError::ConversionEntry {
                entry: idx + 1,
                error: Box::new(error),
            };
            borner(e.entry_date, "entryDate").map_err(tag)?;
            // Story tva1-4a (AC-5, C-4a-v1-1) : une conversion ne porte aucun
            // code TVA. Lu sur les lignes de la REQUÊTE, avant
            // `parse_entry_body` : aucun contrôle de forme de `vat` ne précède
            // ce refus, et le message ne dépend pas du contenu de l'objet.
            if let Some(k) = e.lines.iter().position(|l| l.vat.is_some()) {
                return Err(tag(AppError::ValidationAtLine {
                    message: format!(
                        "ligne {} : lines[{k}].vat n'est pas admis dans une conversion entre devises",
                        k + 1
                    ),
                    line: Some(k + 1),
                }));
            }
            let draft =
                parse_entry_body(e.entry_date, e.journal, &e.description, &e.lines).map_err(tag)?;
            for (k, l) in draft.lines.iter().enumerate() {
                if let Some(f) = &l.foreign {
                    check_foreign_line(&l.debit.amount(), &l.credit.amount(), f)
                        .map_err(|x| tag(map_core_error(fx_line_error(k + 1, x))))?;
                }
            }
            news.push(draft_to_new_entry(company.id, draft));
        }
        let entries: [NewJournalEntry; 2] = news
            .try_into()
            .map_err(|_| AppError::Internal("conversion : deux écritures attendues".into()))?;
        let acteur = Acteur::from(&current_user);
        let complete_difference = req.complete_difference;
        let policy = DuplicatePolicy::from_confirmation(req.confirm_not_duplicate);
        let created = crate::retry::retry_app_on_deadlock("journal_entries::conversion", || {
            let pool = &state.pool;
            let entries = entries.clone();
            async move {
                kesh_db::repositories::journal_entry_conversions::create_conversion_with_policy(
                    pool,
                    company.id,
                    acteur,
                    entries,
                    complete_difference,
                    MAX_LINES_PER_ENTRY,
                    policy,
                )
                .await
                .map_err(conversion_error)
            }
        })
        .await?;
        Ok(ConversionResponse {
            entries: created
                .into_iter()
                .map(JournalEntryResponse::from)
                .collect(),
        })
    }
    .await;
    match result {
        Ok(body) => (StatusCode::CREATED, Json(body)).into_response(),
        Err(err) => conversion_refusal(err).await,
    }
}

/// PUT /api/v1/journal-entries/{id} — modifie une écriture tant que son
/// exercice est ouvert (Story 15-8a, #532 — révise le gel de la 24-4b).
///
/// Corps : `{ entryDate, journal, description, lines, version }` ; réponse
/// `200` + l'écriture (forme du `POST`). Le cadre, l'ordre des refus, la
/// sérialisation et les cycles de verrous sont au doc-comment de
/// [`journal_entries::update`].
///
/// ⚠️ Les refus de **forme** (400 du corps, `accounting::validate`) précèdent
/// le 404, comme au `POST` : ils ne dépendent d'aucune donnée de la base. Pas de
/// pré-contrôle `find_covering_date` : l'exercice est celui **de l'écriture**,
/// connu seulement sous le verrou.
///
/// ⛔ **Rejoué sur interblocage** par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`] (C-15-8-19, Story 15-5e2) : l'ordre de
/// verrous du `PUT` referme quatre cycles — trois hérités, et depuis la
/// Story 15-1a-ii le cycle lignes ↔ écriture avec l'acte 1 du lettrage (ligne
/// du `PUT` dans « Where This Applies » du Pattern 5). La transaction est rejouée entière — le
/// repository ouvre et ferme la sienne, l'interblocage l'a annulée sans rien
/// écrire, et le contrôle de `version` refuserait un second passage. La
/// préparation reste hors de la fermeture.
pub async fn update_journal_entry(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateJournalEntryRequest>,
) -> Result<Json<JournalEntryResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let new = prepare_new_journal_entry(
        company.id,
        req.entry_date,
        req.journal,
        &req.description,
        &req.lines,
    )?;

    let acteur = Acteur::from(&current_user);
    let updated = kesh_db::retry::retry_on_deadlock("journal_entries::update", || {
        let pool = &state.pool;
        let new = new.clone();
        async move { journal_entries::update(pool, company.id, id, req.version, acteur, new).await }
    })
    .await?;

    Ok(Json(JournalEntryResponse::from(updated)))
}

// ---------------------------------------------------------------------------
// Story 82-2a — le geste « attributs de ligne »
// ---------------------------------------------------------------------------

/// Corps de `PATCH /api/v1/journal-entries/{id}/line-attributes` (Story 82-2a,
/// AC-1). `description` : absent = inchangé, chaîne = le libellé, `null` → `400`.
/// `lines` : facultatif. Tout autre champ est **capturé** (`extra`) pour être
/// refusé par son nom : `deny_unknown_fields` rendrait le `422` d'Axum sans le
/// nommer (et ne se combine pas avec `flatten`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineAttributesRequest {
    /// La `version` de l'écriture, exigée.
    pub version: i32,
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub description: Option<Option<String>>,
    /// Facultatif ; `null` → `400` (comme `description` : absent = aucun
    /// élément, `null` ne veut rien dire ici).
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub lines: Option<Option<Vec<LineAttributesLineRequest>>>,
    /// L'accusé de l'avertissement de période close — sans effet hors
    /// Administrateur en session.
    #[serde(default)]
    pub acknowledge_closed_periods: bool,
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

/// Un élément de `lines` : la ligne (`lineId`, son `id` dans la réponse d'une
/// écriture) et ses attributs — pour chacun, absent = inchangé, `null` =
/// retiré, valeur = posée. Un `vat` posé **remplace l'objet entier** (même
/// analyse que la saisie, [`parse_vat_line`]).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineAttributesLineRequest {
    #[serde(default)]
    pub line_id: Option<i64>,
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub vat: Option<Option<VatLineRequest>>,
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub project_id: Option<Option<i64>>,
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

crate::extractors::impl_validation_extractor!(
    LineAttributesBody,
    LineAttributesRequest,
    "version (entier), description, lines (liste), acknowledgeClosedPeriods (booléen)"
);

/// Un nom de champ cité dans un message, tronqué à 64 caractères.
fn nom_de_champ(nom: &str) -> String {
    nom.chars().take(64).collect()
}

/// Le refus d'un champ que le geste ne modifie pas : les montants, les comptes
/// et la date se modifient par `PUT`.
const PAR_PUT: &str = "les montants, les comptes et la date d'une écriture se modifient par \
     PUT /api/v1/journal-entries/{id}";

/// Préfixe du nom du champ un refus de forme du libellé (C-82-2-27) : le `POST`
/// et le `PUT` gardent leur message.
fn refus_de_description(e: AppError) -> AppError {
    match e {
        AppError::Validation(m) => AppError::Validation(format!("description : {m}")),
        other => other,
    }
}

/// Analyse le corps du geste (AC-1), **sans lecture de la base** : rend la
/// demande du dépôt et l'accusé. Les refus, dans cet ordre : champ étranger du
/// corps ; `description` `null`, vide ou trop longue ; `lines` `null` ; rien à
/// demander ; plus de [`MAX_LINES_PER_ENTRY`] éléments ; puis, élément par
/// élément (`details.line` = rang 1-based dans `lines`) : champ étranger,
/// `lineId` absent ou en double, ni `vat` ni `projectId`, forme de `vat` (rôles
/// différés compris).
fn parse_line_attributes_body(
    entry_id: i64,
    req: LineAttributesRequest,
) -> Result<(line_attributes::EntryAttributesChange, bool), AppError> {
    if let Some(nom) = req.extra.keys().next() {
        return Err(AppError::Validation(format!(
            "champ non modifiable par ce geste : {} — {PAR_PUT}",
            nom_de_champ(nom)
        )));
    }
    let description = match req.description {
        None => None,
        Some(None) => {
            return Err(AppError::Validation(
                "description : ne peut pas être null (absent = inchangé)".into(),
            ));
        }
        Some(Some(d)) => {
            let d = trimmed_description(&d).map_err(refus_de_description)?;
            if d.is_empty() {
                return Err(refus_de_description(map_core_error(
                    CoreError::EntryDescriptionEmpty,
                )));
            }
            Some(d)
        }
    };
    let elements = match req.lines {
        None => Vec::new(),
        Some(None) => {
            return Err(AppError::Validation(
                "lines : ne peut pas être null (absent = aucun élément)".into(),
            ));
        }
        Some(Some(elements)) => elements,
    };
    if description.is_none() && elements.is_empty() {
        return Err(AppError::Validation(
            "rien à modifier : ni description ni élément dans lines".into(),
        ));
    }
    if elements.len() > MAX_LINES_PER_ENTRY {
        return Err(AppError::Validation(format!(
            "trop d'éléments dans lines (max {MAX_LINES_PER_ENTRY})"
        )));
    }
    let a_la_ligne = |n: usize, suite: String| AppError::ValidationAtLine {
        message: format!("ligne {n} : lines[{}].{suite}", n - 1),
        line: Some(n),
    };
    let mut vus: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let mut lines = Vec::with_capacity(elements.len());
    for (i, el) in elements.into_iter().enumerate() {
        let n = i + 1;
        if let Some(nom) = el.extra.keys().next() {
            return Err(a_la_ligne(
                n,
                format!(
                    "{} non modifiable par ce geste — {PAR_PUT}",
                    nom_de_champ(nom)
                ),
            ));
        }
        let line_id = el
            .line_id
            .ok_or_else(|| a_la_ligne(n, "lineId requis".into()))?;
        if !vus.insert(line_id) {
            return Err(a_la_ligne(n, format!("lineId en double ({line_id})")));
        }
        if el.vat.is_none() && el.project_id.is_none() {
            return Err(AppError::ValidationAtLine {
                message: format!("ligne {n} : lines[{i}] ne porte ni vat ni projectId"),
                line: Some(n),
            });
        }
        let vat = match el.vat {
            None => line_attributes::Change::Unchanged,
            Some(None) => line_attributes::Change::Clear,
            Some(Some(v)) => match parse_vat_line(n, Some(&v))? {
                Some(v) => line_attributes::Change::Set(v),
                None => line_attributes::Change::Clear,
            },
        };
        let project_id = match el.project_id {
            None => line_attributes::Change::Unchanged,
            Some(None) => line_attributes::Change::Clear,
            Some(Some(p)) => line_attributes::Change::Set(p),
        };
        lines.push(line_attributes::LineAttributesChange {
            line_id,
            vat,
            project_id,
        });
    }
    Ok((
        line_attributes::EntryAttributesChange {
            entry_id,
            version: req.version,
            description,
            lines,
        },
        req.acknowledge_closed_periods,
    ))
}

/// `PATCH /api/v1/journal-entries/{id}/line-attributes` — modifie le code TVA,
/// le rôle, le groupe et la base déclarée d'une ligne, son compte analytique et
/// le libellé de l'écriture, **sans remplacer les lignes** (Story 82-2a ; dépôt
/// `line_attributes::apply_one`). Réponse `200` : l'écriture telle qu'un `PUT`
/// la rend, lue dans la transaction (mêmes `id` de lignes), `warnings` omis
/// quand vide ; rien à faire → `200`, rien d'écrit.
///
/// - Administrateur et Comptable en session, clés `read-write`.
/// - Écriture d'une période verrouillée, ou libellé et compte analytique d'un
///   exercice clos : **Administrateur en session seulement**, après l'accusé
///   (`acknowledgeClosedPeriods`) — `403 LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`
///   pour tout autre auteur, `409 LINE_ATTRIBUTES_CLOSED_PERIOD` sans accusé.
/// - ⚠️ **Rejoué sur interblocage** (`retry_on_deadlock`) : la transaction est
///   rejouée entière, la `version` rend le rejeu sûr. L'analyse du corps reste
///   hors de la fermeture.
pub async fn patch_line_attributes(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    LineAttributesBody(req): LineAttributesBody,
) -> Result<Json<JournalEntryResponse>, AppError> {
    let (change, acknowledge) = parse_line_attributes_body(id, req)?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let may_acknowledge =
        current_user.role == kesh_db::entities::Role::Admin && current_user.api_key_id.is_none();
    let applied =
        kesh_db::retry::retry_on_deadlock("journal_entries::patch_line_attributes", || {
            line_attributes::apply_one(
                &state.pool,
                acteur,
                may_acknowledge,
                company.id,
                change.clone(),
                acknowledge,
            )
        })
        .await?;
    Ok(Json(JournalEntryResponse::from(JournalEntryWithLines {
        entry: applied.entry,
        lines: applied.lines,
        vat_warnings: applied.warnings,
    })))
}

/// DELETE /api/v1/journal-entries/{id} — supprime une écriture **dans le cadre
/// de la modification** (Story 15-8b, #532) : exercice ouvert, aucun exercice
/// postérieur clos, ni contre-passée ni contre-passation, aucune pièce, pas un
/// paiement détaché, date postérieure à la borne du verrou de période, aucune
/// ligne lettrée (Story 15-1a-ii, `409 ENTRY_LETTERED`, en dernier). Réponse
/// `204`. Les refus et leur ordre sont au doc-comment de
/// [`journal_entries::delete_in_tx`] ; le mappage HTTP est le même qu'au `PUT`
/// (même garde, mêmes codes).
///
/// La trace `journal_entry.deleted` porte l'instantané complet et l'acteur —
/// la **clé d'API** quand c'est elle qui appelle (C-15-8-8). Le numéro de
/// l'écriture n'est jamais réattribué.
///
/// ⛔ **Rejoué sur interblocage** par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`] (C-15-8-19, Story 15-5e2) — par uniformité
/// avec le `PUT` à l'origine, et contre un cycle connu depuis la Story 15-1a-ii :
/// l'acte 1 du lettrage prend une ligne puis son écriture, le `DELETE`
/// l'écriture puis ses lignes. L'ordre de verrous est écriture et exercice
/// (jointure) → exercices postérieurs → lignes de l'écriture (`FOR UPDATE`,
/// étape 3-quinquies) → contrôles des clés étrangères au `DELETE`, sans autre
/// `INSERT` que l'audit. La transaction est rejouée entière ; l'interblocage
/// l'a annulée sans rien écrire.
pub async fn delete_journal_entry(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;

    let acteur = Acteur::from(&current_user);
    kesh_db::retry::retry_on_deadlock("journal_entries::delete", || {
        let pool = &state.pool;
        async move { journal_entries::delete_by_id(pool, company.id, id, acteur).await }
    })
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;
    use http_body_util::BodyExt;

    async fn body_json(resp: axum::response::Response) -> (StatusCode, serde_json::Value) {
        let (parts, body) = resp.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        (parts.status, json)
    }

    #[tokio::test]
    async fn entry_unbalanced_maps_to_400() {
        let resp = AppError::EntryUnbalanced {
            debit: "100.00".into(),
            credit: "80.00".into(),
        }
        .into_response();
        let (status, body) = body_json(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "ENTRY_UNBALANCED");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("100.00"));
        assert!(msg.contains("80.00"));
        assert!(msg.contains("déséquilibrée"));
    }

    #[tokio::test]
    async fn no_fiscal_year_maps_to_400() {
        let resp = AppError::NoFiscalYear {
            date: "2030-01-15".into(),
        }
        .into_response();
        let (status, body) = body_json(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "NO_FISCAL_YEAR");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("2030-01-15"));
    }

    #[tokio::test]
    async fn fiscal_year_closed_maps_to_400() {
        let resp = AppError::FiscalYearClosed {
            date: "2025-06-30".into(),
        }
        .into_response();
        let (status, body) = body_json(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "FISCAL_YEAR_CLOSED");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("2025-06-30"));
        assert!(msg.contains("CO art. 957-964"));
    }

    // -- Story 19-2 : tag analytique par-ligne ------------------------------

    /// Le `projectId` d'une ligne est optionnel : absent → `None`,
    /// `null` → `None`, entier → `Some` (compat clients pré-19-2).
    #[test]
    fn line_request_project_id_is_optional() {
        let absent: CreateJournalEntryLineRequest =
            serde_json::from_str(r#"{"accountId":1,"debit":"10","credit":"0"}"#).unwrap();
        assert_eq!(absent.project_id, None);

        let null: CreateJournalEntryLineRequest =
            serde_json::from_str(r#"{"accountId":1,"debit":"10","credit":"0","projectId":null}"#)
                .unwrap();
        assert_eq!(null.project_id, None);

        let tagged: CreateJournalEntryLineRequest =
            serde_json::from_str(r#"{"accountId":1,"debit":"10","credit":"0","projectId":7}"#)
                .unwrap();
        assert_eq!(tagged.project_id, Some(7));
    }

    /// La réponse ligne expose `projectId` en camelCase (null si non taguée).
    #[test]
    fn line_response_serializes_project_id() {
        let resp = JournalEntryLineResponse::from(JournalEntryLine {
            id: 1,
            entry_id: 2,
            account_id: 3,
            line_order: 1,
            debit: rust_decimal_macros::dec!(10),
            credit: rust_decimal_macros::dec!(0),
            project_id: Some(7),
            lettering_key: None,
            lettering_origin: None,
            amount_currency: None,
            exchange_rate: None,
            rate_source: None,
            vat_code_id: None,
            vat_role: None,
            vat_group: None,
            vat_base_amount: None,
            vat_activity_id: None,
            account_currency: None,
        });
        let json = serde_json::to_value(&resp).unwrap();
        assert_eq!(json["projectId"], 7);
        // Story 37-3a (AC-6) — une ligne CHF n'a pas de clé `foreign`.
        assert!(json.get("foreign").is_none(), "{json}");
        // Story tva1-4a (AC-5) — une ligne sans TVA n'a pas de clé `vat`.
        assert!(json.get("vat").is_none(), "{json}");
    }

    /// Story tva1-4a (AC-5) — une ligne codée expose `vat` : `baseAmount` en
    /// chaîne à la forme de `debit`, omis sans base.
    #[test]
    fn line_response_exposes_vat() {
        let ligne = |role: &str, base: Option<Decimal>| JournalEntryLine {
            id: 1,
            entry_id: 2,
            account_id: 3,
            line_order: 1,
            debit: rust_decimal_macros::dec!(8.1),
            credit: rust_decimal_macros::dec!(0),
            project_id: None,
            lettering_key: None,
            lettering_origin: None,
            amount_currency: None,
            exchange_rate: None,
            rate_source: None,
            vat_code_id: Some(5),
            vat_role: Some(role.to_string()),
            vat_group: Some(2),
            vat_base_amount: base,
            vat_activity_id: None,
            account_currency: None,
        };
        let json = serde_json::to_value(JournalEntryLineResponse::from(ligne(
            "tax",
            Some(rust_decimal_macros::dec!(100.0000)),
        )))
        .unwrap();
        assert_eq!(
            json["vat"],
            serde_json::json!({ "codeId": 5, "role": "tax", "group": 2, "baseAmount": "100.0000" })
        );
        let json =
            serde_json::to_value(JournalEntryLineResponse::from(ligne("base", None))).unwrap();
        assert_eq!(
            json["vat"],
            serde_json::json!({ "codeId": 5, "role": "base", "group": 2 })
        );
    }

    /// Story tva1-4a (AC-5) — les refus de forme de `vat`, un par champ, dans
    /// l'ordre ; le rôle différé a son code ; une forme valide passe.
    #[test]
    fn parse_vat_line_refuse_chaque_forme() {
        let req =
            |code: Option<i64>, role: Option<&str>, group: Option<i64>, base: Option<&str>| {
                VatLineRequest {
                    code_id: code,
                    role: role.map(str::to_string),
                    group,
                    base_amount: base.map(str::to_string),
                    activity_id: None,
                }
            };
        let refus = |r: VatLineRequest, champ: &str| match parse_vat_line(3, Some(&r)) {
            Err(AppError::ValidationAtLine { message, line }) => {
                assert_eq!(line, Some(3));
                assert!(
                    message.contains(&format!("lines[2].vat.{champ}")),
                    "{message}"
                );
            }
            autre => panic!("attendu le refus de {champ}, reçu {autre:?}"),
        };
        assert_eq!(parse_vat_line(1, None).unwrap(), None);
        refus(req(None, Some("base"), Some(1), None), "codeId");
        refus(req(Some(1), None, Some(1), None), "role");
        refus(req(Some(1), Some("Tax"), Some(1), None), "role");
        refus(req(Some(1), Some("vat"), Some(1), None), "role");
        refus(req(Some(1), Some("base"), None, None), "group");
        for g in [0, 1000, 40000, -1] {
            refus(req(Some(1), Some("base"), Some(g), None), "group");
        }
        refus(
            req(Some(1), Some("base"), Some(1), Some("10")),
            "baseAmount",
        );
        for b in ["abc", "0", "-5", "1.23456", "1000000000000000"] {
            refus(req(Some(1), Some("tax"), Some(1), Some(b)), "baseAmount");
        }
        for role in ["base_deferred", "tax_deferred"] {
            assert!(matches!(
                parse_vat_line(4, Some(&req(Some(1), Some(role), Some(1), None))),
                Err(AppError::VatRoleDeferredNotSupported { line: 4 })
            ));
        }
        // Un rôle inconnu reste le refus de forme, avant le groupe.
        refus(req(Some(1), Some("autre"), Some(0), None), "role");
        let ok = parse_vat_line(
            1,
            Some(&req(
                Some(9),
                Some("tax"),
                Some(999),
                Some("999999999999999.9999"),
            )),
        )
        .unwrap()
        .unwrap();
        assert_eq!((ok.code_id, ok.role, ok.group), (9, VatLineRole::Tax, 999));
        assert_eq!(
            ok.base_amount,
            Some(rust_decimal_macros::dec!(999999999999999.9999))
        );
        // Zéros terminaux : quatre décimales significatives au plus.
        assert!(
            parse_vat_line(
                1,
                Some(&req(Some(9), Some("tax"), Some(1), Some("1.50000")))
            )
            .is_ok()
        );
    }

    /// Story 37-3a (AC-6) — une ligne en devise expose `foreign` : devise lue
    /// sur le compte, décimaux en chaînes sans zéros terminaux ; un montant posé
    /// sur un compte sans devise se lit comme une ligne CHF (pas de `foreign`).
    #[test]
    fn line_response_exposes_foreign_from_the_account_currency() {
        let ligne = |account_currency: Option<&str>| JournalEntryLine {
            id: 1,
            entry_id: 2,
            account_id: 3,
            line_order: 1,
            debit: rust_decimal_macros::dec!(1125.83),
            credit: rust_decimal_macros::dec!(0),
            project_id: None,
            lettering_key: None,
            lettering_origin: None,
            amount_currency: Some(rust_decimal_macros::dec!(1234.5600)),
            exchange_rate: Some(rust_decimal_macros::dec!(0.9119300000)),
            rate_source: Some("afc".into()),
            vat_code_id: None,
            vat_role: None,
            vat_group: None,
            vat_base_amount: None,
            vat_activity_id: None,
            account_currency: account_currency.map(str::to_string),
        };
        let json =
            serde_json::to_value(JournalEntryLineResponse::from(ligne(Some("USD")))).unwrap();
        assert_eq!(
            json["foreign"],
            serde_json::json!({
                "currency": "USD",
                "amount": "1234.56",
                "rate": "0.91193",
                "rateSource": "afc",
            })
        );
        let chf = serde_json::to_value(JournalEntryLineResponse::from(ligne(None))).unwrap();
        assert!(chf.get("foreign").is_none(), "{chf}");
    }

    /// Story 15-1a-i (AC14) — la ligne expose les trois champs du lettrage :
    /// présents et nuls sur une ligne ouverte, la clé, son code
    /// (`code_from_key`) et l'origine sur une ligne lettrée.
    #[test]
    fn journal_entry_line_response_exposes_lettering() {
        let ligne = |lettering_key: Option<i64>, lettering_origin: Option<&str>| JournalEntryLine {
            id: 27,
            entry_id: 2,
            account_id: 3,
            line_order: 1,
            debit: rust_decimal_macros::dec!(10),
            credit: rust_decimal_macros::dec!(0),
            project_id: None,
            lettering_key,
            lettering_origin: lettering_origin.map(str::to_string),
            amount_currency: None,
            exchange_rate: None,
            rate_source: None,
            vat_code_id: None,
            vat_role: None,
            vat_group: None,
            vat_base_amount: None,
            vat_activity_id: None,
            account_currency: None,
        };
        let ouverte =
            serde_json::to_value(JournalEntryLineResponse::from(ligne(None, None))).unwrap();
        for champ in ["letteringKey", "letteringCode", "letteringOrigin"] {
            assert!(
                ouverte.get(champ).is_some_and(serde_json::Value::is_null),
                "{champ} doit être présent et nul sur une ligne ouverte : {ouverte}"
            );
        }
        let lettree = serde_json::to_value(JournalEntryLineResponse::from(ligne(
            Some(27),
            Some("manual"),
        )))
        .unwrap();
        assert_eq!(lettree["letteringKey"], 27);
        assert_eq!(
            lettree["letteringCode"],
            kesh_core::lettering::code_from_key(27)
        );
        assert_eq!(lettree["letteringCode"], "AA");
        assert_eq!(lettree["letteringOrigin"], "manual");
    }

    /// Projet inconnu/cross-company → 404 ; projet archivé → 409 (mapping
    /// DbError générique réutilisé par la validation par-ligne 19-2).
    #[tokio::test]
    async fn project_validation_errors_map_to_4xx() {
        let resp = AppError::from(kesh_db::errors::DbError::NotFound).into_response();
        let (status, _) = body_json(resp).await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let resp = AppError::from(kesh_db::errors::DbError::IllegalStateTransition(
            "le projet analytique est archivé".into(),
        ))
        .into_response();
        let (status, body) = body_json(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "ILLEGAL_STATE_TRANSITION");
    }

    /// Revue de code P4 de la 37-3a — le bras `EntryTotalOutOfRange` de
    /// `map_core_error` rend 400 `VALIDATION_ERROR`, non le repli générique.
    #[tokio::test]
    async fn map_core_error_total_hors_intervalle_rend_validation_error() {
        let resp = map_core_error(CoreError::EntryTotalOutOfRange).into_response();
        let (status, body) = body_json(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
        let msg = body["error"]["message"].as_str().unwrap_or_default();
        assert!(msg.contains("dépasse la valeur admise"), "message : {msg}");
    }

    /// Revue de code P3 de la 37-3a — la somme `debit + credit` d'une ligne en
    /// devise, au débordement de `Decimal`, rend 400 `FX_VALUE_OUT_OF_RANGE`
    /// et ne panique pas (la route, non le noyau, fait cette somme).
    #[test]
    fn parse_line_amounts_somme_qui_deborde_rend_fx_value_out_of_range() {
        let max = "79228162514264337593543950335";
        let f = ForeignLineRequest {
            currency: Some("USD".into()),
            amount: Some("100".into()),
            rate: Some("0.9".into()),
            chf: None,
            rate_source: None,
            side: None,
        };
        let err = parse_line_amounts(3, Some(max), Some(max), Some(&f)).unwrap_err();
        assert!(
            matches!(
                err,
                AppError::FxLine(CoreError::FxValueOutOfRange { line: 3 })
            ),
            "attendu FxValueOutOfRange ligne 3, reçu {err:?}"
        );
    }
}
