//! Story 12.2 — endpoints factures fournisseurs & règlement binaire (#191).
//!
//! - `GET    /api/v1/supplier-invoices`          liste paginée (tout rôle)
//! - `GET    /api/v1/supplier-invoices/{id}`     détail + lignes (tout rôle)
//! - `POST   /api/v1/supplier-invoices`          enregistrer un brouillon (Comptable+)
//! - `PUT    /api/v1/supplier-invoices/{id}`     modifier un brouillon (Comptable+, v017-4a)
//! - `DELETE /api/v1/supplier-invoices/{id}`     supprimer un brouillon (Admin, v017-4a)
//! - `POST   /api/v1/supplier-invoices/{id}/validate`   valider (Comptable+, v017-4a)
//! - `POST   /api/v1/supplier-invoices/{id}/unvalidate` repasser en brouillon, validée ou annulée (Comptable+, v017-4a, v0172)
//! - `POST   /api/v1/supplier-invoices/{id}/pay` régler binaire (Comptable+)
//! - `POST   /api/v1/supplier-invoices/{id}/cancel` annuler, même payée (Comptable+)
//!
//! Les deux lectures (liste, détail) passent par `services::factures_fournisseur`
//! (Story 32-4b).
//!
//! Erreurs métier (config absente, déjà payée, compte étranger/inactif, etc.)
//! → `AppError` typée 4xx, jamais 500 (AC5/AC9).

use axum::Extension;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{NaiveDate, NaiveDateTime};
use kesh_db::entities::{Acteur, SettlementChoice, SupplierInvoice, SupplierInvoiceLine};
use kesh_db::repositories::supplier_invoices;
use kesh_qrbill::{ScannedAddress, ScannedQrBill, ScannedReference, parse_spc_payload};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::dates_recues::{borner, borner_opt};
use crate::errors::AppError;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::routes::limits::{
    MAX_DECIMAL_SCALE, MAX_SUPPLIER_INVOICE_TOTAL, MAX_VAT_RATE_SCALE, check_line_total_max,
    check_quantity_max, check_quantity_positive, check_unit_price_max,
    check_unit_price_non_negative, line_scale_error, line_scale_error_max, scale_within,
};
use crate::services::acces::ContexteAcces;
use crate::services::factures_fournisseur::{self, DemandeListeFacturesFournisseur};

// ---------------------------------------------------------------------------
// Réponses
// ---------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInvoiceLineResponse {
    pub position: i32,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// Le montant **saisi** de la ligne : net en HT, brut en TTC
    /// (`pricesIncludeVat`), la TVA d'une ligne de TVA seule (Story 85-7a, C-7a-9).
    pub line_total: Decimal,
    pub expense_account_id: i64,
    /// Story 85-7a (AC-1) — le code TVA de la ligne (`null` sans code).
    pub vat_code_id: Option<i64>,
    /// Story 85-7a (AC-1, AC-5) — la TVA **facturée** saisie, `null` : l'attendue.
    pub vat_amount: Option<Decimal>,
    /// Story 85-7a (AC-9) — la base déclarée d'une ligne de TVA seule.
    pub declared_base_amount: Option<Decimal>,
    /// Story 85-7a (AC-3) — d'où vient le code (`entered`, `account`,
    /// `equivalence`), **non persisté** : présent dans la réponse de `POST`, de
    /// `PUT` et de la complétion pour une ligne codée à l'enregistrement, absent
    /// ailleurs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code_source: Option<&'static str>,
    /// Story 85-7a (AC-3) — le code d'acquisition de la famille du code proposé,
    /// **rendu seulement** (jamais posé) ; présent à l'enregistrement s'il y en a
    /// un, absent ailleurs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acquisition_code_id: Option<i64>,
    /// Story 85-7a (AC-16) — net, TVA et brut de la ligne, parts déductible et
    /// non déductible de la TVA (facturée, ou due d'une acquisition), impôt sur
    /// les acquisitions : par l'assembleur, à la date de la pièce. `null` quand
    /// ils ne se calculent pas (acquisition sans taux à la date) ou ne sont pas
    /// calculés ici.
    pub line_net: Option<Decimal>,
    pub line_vat: Option<Decimal>,
    pub line_gross: Option<Decimal>,
    pub deductible_vat: Option<Decimal>,
    pub non_deductible_vat: Option<Decimal>,
    pub acquisition_tax: Option<Decimal>,
}

impl From<SupplierInvoiceLine> for SupplierInvoiceLineResponse {
    fn from(l: SupplierInvoiceLine) -> Self {
        Self {
            position: l.position,
            description: l.description,
            quantity: l.quantity,
            unit_price: l.unit_price,
            vat_rate: l.vat_rate,
            line_total: l.line_total,
            expense_account_id: l.expense_account_id,
            vat_code_id: l.vat_code_id,
            vat_amount: l.vat_amount,
            declared_base_amount: l.declared_base_amount,
            vat_code_source: None,
            acquisition_code_id: None,
            line_net: None,
            line_vat: None,
            line_gross: None,
            deductible_vat: None,
            non_deductible_vat: None,
            acquisition_tax: None,
        }
    }
}

impl SupplierInvoiceLineResponse {
    /// Pose les parts de la ligne (AC-16).
    fn avec_parts(&mut self, p: &kesh_core::accounting::purchase::PartsLigneAchat) {
        self.line_net = Some(p.net);
        self.line_vat = Some(p.tva);
        self.line_gross = Some(p.brut);
        self.deductible_vat = Some(p.deductible);
        self.non_deductible_vat = Some(p.non_deductible);
        self.acquisition_tax = Some(p.impot_acquisition);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInvoiceResponse {
    pub id: i64,
    pub contact_id: i64,
    pub supplier_invoice_number: Option<String>,
    /// Le numéro interne (Story 33-1a, #926) — **`null` pour un brouillon jamais
    /// validé** ; le champ est toujours présent.
    pub internal_number: Option<String>,
    pub status: String,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub total_amount: Decimal,
    pub creditor_iban: Option<String>,
    pub creditor_qr_iban: Option<String>,
    pub payment_reference: Option<String>,
    pub expected_payment_amount: Option<Decimal>,
    pub project_id: Option<i64>,
    /// L'écriture d'achat — **`null` pour un brouillon** (Story v017-4a, #849,
    /// AC-4) ; le champ est toujours présent.
    pub purchase_journal_entry_id: Option<i64>,
    pub settlement_type: Option<String>,
    pub settlement_bank_account_id: Option<i64>,
    pub settlement_account_id: Option<i64>,
    pub settlement_journal_entry_id: Option<i64>,
    pub paid_at: Option<NaiveDateTime>,
    /// Story 85-7a (AC-1) — la convention de saisie des prix de la pièce :
    /// `true`, les `lineTotal` sont des bruts (TVA comprise).
    pub prices_include_vat: bool,
    /// Story 85-7a (AC-13) — le numéro TVA du fournisseur, lu au contact à la
    /// lecture ; **absent** s'il n'en a pas, ou s'il n'est pas calculé ici.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_vat_number: Option<String>,
    /// Story 85-7a (canal des avertissements) — les avertissements non bloquants
    /// de l'enregistrement (`POST`, `PUT`, complétion) ou de la validation ;
    /// tableau vide si rien, **absent** des autres réponses (`GET` compris).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<serde_json::Value>>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub lines: Vec<SupplierInvoiceLineResponse>,
    /// Story 25-3-a-2 (#414) — le règlement peut-il être annulé ?
    ///
    /// ⚠️ **`None` veut dire « non calculé ici », jamais « non »** — même
    /// discipline que `InvoiceResponse::amount_settled` : seuls le GET et les neuf
    /// gestes qui écrivent le calculent ([`Self::from_view`], Story 34-8).
    /// Calculé par la fonction même qui refuse l'annulation : l'écran masque le
    /// bouton avant le clic. Ne tient pas compte du rôle.
    pub settlement_cancellable: Option<bool>,
    /// Code du motif qui empêche l'annulation, quand il y en a un.
    pub settlement_cancel_blocked_by: Option<&'static str>,
    /// Le numéro du compte archivé, ou la borne du verrou (`AAAA-MM-JJ`) pour
    /// `PERIOD_LOCKED` (Story 63-1), quand c'est le motif.
    pub settlement_cancel_blocked_label: Option<String>,
    /// Le lot de paiement **confirmé le plus récent** qui contient la facture.
    ///
    /// ⛔ **Historique** : il ne dit PAS d'où vient le règlement courant
    /// (`payment_batch_items` ne relie aucune ligne à une écriture). Il sert à
    /// prévenir, avant d'annuler, que la banque a peut-être déjà exécuté un
    /// ordre pour cette facture — donc un double paiement.
    pub last_confirmed_batch: Option<LastConfirmedBatchResponse>,
    /// Story 89-1 (#1913, M-10) — le lot **confirmé** dont une ligne non libérée
    /// **retient** la facture (le plus récent), `null` sinon : la facture
    /// rouverte n'entrera dans un nouveau lot qu'après sa libération par un
    /// administrateur. À la différence de `last_confirmed_batch` (historique),
    /// `null` dès la libération. Calculé par [`Self::from_view`], dans
    /// l'instantané de la vue ; `null` (non calculé) ailleurs.
    pub held_by_confirmed_batch_id: Option<i64>,
    /// Story 96-10 (#1880) — le lot **`generated`** (« Créé ») dont une ligne non
    /// libérée engage la facture, `null` sinon (lot confirmé ou annulé, ligne
    /// libérée, facture hors lot). C'est ce que refusera `POST …/pay`
    /// (`409 ILLEGAL_STATE_TRANSITION`, inchangé). Calculé par [`Self::from_view`],
    /// dans l'instantané de la vue ; `null` (non calculé) ailleurs.
    pub open_payment_batch: Option<OpenPaymentBatchResponse>,
    /// Story 25-3-c (#454) — la **facture** peut-elle être annulée ?
    ///
    /// ⚠️ Même discipline que `settlement_cancellable` : **`None` = non
    /// calculé ici**, jamais « non ». Calculé par la fonction même qui refuse
    /// (`supplier_invoices::supplier_invoice_cancel_blocker`), dans le même
    /// instantané que la facture. Ne tient pas compte du rôle.
    pub cancellable: Option<bool>,
    /// Code du motif qui empêche l'annulation de la facture.
    pub cancel_blocked_by: Option<&'static str>,
    /// Le numéro du compte archivé, ou la borne du verrou (`AAAA-MM-JJ`) pour
    /// `PERIOD_LOCKED` (Story 63-1), quand c'est le motif.
    pub cancel_blocked_label: Option<String>,
    /// Story 30-2c (AC18) — le document de la facture, à **trois états** :
    /// - champ **absent** (`None`) : non calculé ici — réponses de
    ///   [`Self::from_parts`], dont `POST /supplier-invoices` ;
    /// - `null` (`Some(None)`) : la facture n'a pas de document ;
    /// - l'objet (`Some(Some(_))`) : son nom, son type et sa taille.
    ///
    /// Même discipline que `settlement_cancellable` (« non calculé n'est jamais
    /// non »), à ceci près qu'ici l'absence se distingue de `null`. Calculé par
    /// [`Self::from_view`], dans l'instantané de la vue (celui du GET, ou celui de
    /// la transaction d'écriture, Story 34-8).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_document: Option<Option<SourceDocumentInfo>>,
}

/// Ce que la fiche d'une facture fournisseur dit de son document (Story 30-2c,
/// AC18) — jamais son chemin de stockage ni son empreinte.
///
/// Story v017-4a (#849, C-v017-4-30) — enrichi de ce que l'édition d'un
/// brouillon doit savoir : l'identifiant du document, l'**origine** du lien
/// (`completion`, `attachment`, ou `null` pour un lien antérieur à la 0.17.0) et
/// les données du **QR** (`null` pour un document sans QR). Ajout de champs,
/// sans retrait.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceDocumentInfo {
    pub imported_supplier_invoice_id: i64,
    pub original_filename: String,
    pub mime_type: String,
    pub byte_size: i64,
    pub link_origin: Option<String>,
    pub qr: Option<SourceDocumentQr>,
}

/// Les données du QR d'un document, telles que les lit le mode « document avec
/// QR » du formulaire (Story v017-4a, AC-23) — jamais le chemin ni l'empreinte.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceDocumentQr {
    pub creditor_iban: Option<String>,
    pub is_qr_iban: Option<bool>,
    pub reference_type: Option<String>,
    pub reference_value: Option<String>,
    pub amount: Option<Decimal>,
    pub currency: Option<String>,
    pub creditor_name: Option<String>,
    pub creditor_address_type: Option<String>,
    pub creditor_line1: Option<String>,
    pub creditor_line2: Option<String>,
    pub creditor_postal_code: Option<String>,
    pub creditor_town: Option<String>,
    pub creditor_country: Option<String>,
}

impl From<kesh_db::entities::imported_supplier_invoice::ImportedSupplierInvoice>
    for SourceDocumentInfo
{
    fn from(d: kesh_db::entities::imported_supplier_invoice::ImportedSupplierInvoice) -> Self {
        let qr = d.has_qr().then(|| SourceDocumentQr {
            creditor_iban: d.creditor_iban.clone(),
            is_qr_iban: d.is_qr_iban,
            reference_type: d.reference_type.clone(),
            reference_value: d.reference_value.clone(),
            amount: d.amount,
            currency: d.currency.clone(),
            creditor_name: d.creditor_name.clone(),
            creditor_address_type: d.creditor_address_type.clone(),
            creditor_line1: d.creditor_line1.clone(),
            creditor_line2: d.creditor_line2.clone(),
            creditor_postal_code: d.creditor_postal_code.clone(),
            creditor_town: d.creditor_town.clone(),
            creditor_country: d.creditor_country.clone(),
        });
        Self {
            imported_supplier_invoice_id: d.id,
            original_filename: d.original_filename,
            mime_type: d.mime_type,
            byte_size: d.byte_size,
            link_origin: d.link_origin,
            qr,
        }
    }
}

/// Le lot confirmé le plus récent qui contient une facture (Story 25-3-a-2).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastConfirmedBatchResponse {
    pub id: i64,
    pub confirmed_at: Option<NaiveDateTime>,
}

/// Le lot « Créé » qui engage une facture (Story 96-10, #1880).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenPaymentBatchResponse {
    pub id: i64,
    /// La date d'exécution demandée (`AAAA-MM-JJ`).
    pub requested_execution_date: chrono::NaiveDate,
}

impl SupplierInvoiceResponse {
    /// `pub` (Story 12-5c) : appelé par le module `imported_supplier_invoices`
    /// pour construire la réponse de complétion à partir du `SupplierInvoiceWithLines`
    /// retourné par `create_draft_in_tx` (DRY — pas de redéfinition cross-module).
    pub fn from_parts(inv: SupplierInvoice, lines: Vec<SupplierInvoiceLine>) -> Self {
        Self {
            id: inv.id,
            contact_id: inv.contact_id,
            supplier_invoice_number: inv.supplier_invoice_number,
            internal_number: inv.internal_number,
            status: inv.status,
            invoice_date: inv.invoice_date,
            due_date: inv.due_date,
            total_amount: inv.total_amount,
            creditor_iban: inv.creditor_iban,
            creditor_qr_iban: inv.creditor_qr_iban,
            payment_reference: inv.payment_reference,
            expected_payment_amount: inv.expected_payment_amount,
            project_id: inv.project_id,
            purchase_journal_entry_id: inv.purchase_journal_entry_id,
            settlement_type: inv.settlement_type,
            settlement_bank_account_id: inv.settlement_bank_account_id,
            settlement_account_id: inv.settlement_account_id,
            settlement_journal_entry_id: inv.settlement_journal_entry_id,
            paid_at: inv.paid_at,
            prices_include_vat: inv.prices_include_vat,
            supplier_vat_number: None,
            warnings: None,
            version: inv.version,
            created_at: inv.created_at,
            lines: lines.into_iter().map(Into::into).collect(),
            settlement_cancellable: None,
            settlement_cancel_blocked_by: None,
            settlement_cancel_blocked_label: None,
            last_confirmed_batch: None,
            held_by_confirmed_batch_id: None,
            open_payment_batch: None,
            cancellable: None,
            cancel_blocked_by: None,
            cancel_blocked_label: None,
            source_document: None,
        }
    }

    /// Story 32-4b (C-32-4b-5) — la mise en forme **pure** d'une vue de
    /// règlement (`supplier_invoices::SupplierInvoiceSettlementView`), champs
    /// d'annulation du règlement et de la facture, dernier lot confirmé et
    /// document compris, **depuis un seul instantané** : la seule. Employée par le
    /// handler de la fiche, qui lit la vue par `services::factures_fournisseur::detail`,
    /// et — Story 34-8 (#938) — par les neuf gestes qui écrivent (valider, repasser en
    /// brouillon, modifier, payer, annuler, annuler le règlement, compléter, joindre,
    /// détacher), sur la vue que rend l'écriture elle-même, **lue dans sa transaction
    /// avant le commit** (`supplier_invoices::commit_with_view`). Aucune relecture
    /// après le commit : celle qui rendait 404 ou 500 pour un geste réussi.
    /// Ailleurs (`POST /supplier-invoices`, [`Self::from_parts`]), les champs
    /// restent `None` — « non calculé », jamais une valeur qui mentirait.
    pub fn from_view(view: supplier_invoices::SupplierInvoiceSettlementView) -> Self {
        let hit = view.settlement_cancel_blocker;
        let invoice_hit = view.invoice_cancel_blocker;
        let mut resp = Self::from_parts(view.invoice, view.lines);
        resp.avec_tva(&view.parts, view.supplier_vat_number);
        resp.settlement_cancellable = Some(hit.is_none());
        resp.settlement_cancel_blocked_by = hit.as_ref().map(|h| h.0.code());
        resp.settlement_cancel_blocked_label = hit.and_then(|h| h.2);
        resp.cancellable = Some(invoice_hit.is_none());
        resp.cancel_blocked_by = invoice_hit.as_ref().map(|h| h.0.code());
        resp.cancel_blocked_label = invoice_hit.and_then(|h| h.2);
        resp.last_confirmed_batch = view
            .last_confirmed_batch
            .map(|(id, confirmed_at)| LastConfirmedBatchResponse { id, confirmed_at });
        resp.held_by_confirmed_batch_id = view.held_by_confirmed_batch_id;
        resp.open_payment_batch = view
            .open_payment_batch
            .map(|(id, requested_execution_date)| OpenPaymentBatchResponse {
                id,
                requested_execution_date,
            });
        resp.source_document = Some(view.source_document.map(SourceDocumentInfo::from));
        resp
    }

    /// Story 85-7a (AC-13, AC-16) — les parts des lignes et le numéro TVA du
    /// fournisseur.
    pub(crate) fn avec_tva(
        &mut self,
        parts: &[kesh_core::accounting::purchase::PartsLigneAchat],
        supplier_vat_number: Option<String>,
    ) {
        if parts.len() == self.lines.len() {
            for (l, p) in self.lines.iter_mut().zip(parts) {
                l.avec_parts(p);
            }
        }
        self.supplier_vat_number = supplier_vat_number;
    }

    /// Story 85-7a (AC-3, canal des avertissements) — la réponse d'un
    /// **enregistrement** : par ligne, la provenance du code (`vatCodeSource`,
    /// non persistée) et le code d'acquisition proposé ; les avertissements
    /// (tableau vide si rien).
    pub(crate) fn avec_saisie(
        mut self,
        saisie: &kesh_db::repositories::supplier_documents_vat::SaisieTvaAchat,
    ) -> Self {
        for (i, l) in self.lines.iter_mut().enumerate() {
            l.vat_code_source = saisie.sources.get(i).copied().flatten().map(|s| s.as_str());
            l.acquisition_code_id = saisie.acquisitions.get(i).copied().flatten();
        }
        self.warnings = Some(saisie.avertissements.clone());
        self
    }

    /// Story 85-7a — la réponse de la **validation** : ses avertissements.
    pub(crate) fn avec_avertissements(mut self, warnings: Vec<serde_json::Value>) -> Self {
        self.warnings = Some(warnings);
        self
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInvoiceListItemResponse {
    pub id: i64,
    pub contact_id: i64,
    pub contact_name: String,
    pub supplier_invoice_number: Option<String>,
    pub internal_number: Option<String>,
    pub status: String,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub total_amount: Decimal,
    /// Story 96-9 (#1879) — le numéro du lot `generated` qui porte la facture (ligne
    /// non libérée), `null` sinon. **Toujours présent**.
    pub open_payment_batch_id: Option<i64>,
}

impl From<kesh_db::repositories::supplier_invoices::SupplierInvoiceListItem>
    for SupplierInvoiceListItemResponse
{
    fn from(it: kesh_db::repositories::supplier_invoices::SupplierInvoiceListItem) -> Self {
        Self {
            id: it.id,
            contact_id: it.contact_id,
            contact_name: it.contact_name,
            supplier_invoice_number: it.supplier_invoice_number,
            internal_number: it.internal_number,
            status: it.status,
            invoice_date: it.invoice_date,
            due_date: it.due_date,
            total_amount: it.total_amount,
            open_payment_batch_id: it.open_payment_batch_id,
        }
    }
}

// ---------------------------------------------------------------------------
// Requêtes
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSupplierInvoiceLineRequest {
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    pub expense_account_id: i64,
    /// Story 85-7a (AC-1) — le code TVA de la ligne ; absent : proposé à
    /// l'enregistrement (AC-3).
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// Story 85-7a (AC-1, AC-5) — la TVA **facturée** (≥ 0, au centime) ;
    /// absente : la TVA attendue.
    #[serde(default)]
    pub vat_amount: Option<Decimal>,
    /// Story 85-7a (AC-9) — la base déclarée (> 0, au centime) : sa présence
    /// fait de la ligne une ligne de **TVA seule**.
    #[serde(default)]
    pub declared_base_amount: Option<Decimal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSupplierInvoiceRequest {
    pub contact_id: i64,
    pub supplier_invoice_number: Option<String>,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub creditor_iban: Option<String>,
    pub creditor_qr_iban: Option<String>,
    pub payment_reference: Option<String>,
    pub expected_payment_amount: Option<Decimal>,
    /// Projet analytique (Epic 19, Story 19-3) — document-level, optionnel.
    pub project_id: Option<i64>,
    pub lines: Vec<CreateSupplierInvoiceLineRequest>,
    /// Story 48-12a (#975, D5) — `confirmNotDuplicate`, facultatif : `true` lève
    /// le refus `SUPPLIER_INVOICE_PROBABLE_DUPLICATE` (même date et même montant)
    /// et l'inscrit au journal d'audit ; il ne lève **jamais**
    /// `SUPPLIER_INVOICE_DUPLICATE` (même numéro dans la même année) à ces gestes
    /// (table : `DuplicateRule::lifted_by_confirmation`). Partagé par
    /// la création, le `PUT` (corps aplati) et la complétion.
    #[serde(default)]
    pub confirm_not_duplicate: bool,
    /// Story 85-7a (AC-1) — la convention de saisie des prix : `true`, les
    /// montants des lignes sont des bruts (TVA comprise). Absente : celle de
    /// l'année de la date de la pièce à la création, celle du brouillon au `PUT`.
    #[serde(default)]
    pub prices_include_vat: Option<bool>,
}

impl CreateSupplierInvoiceRequest {
    /// La politique anti-doublon que demande le corps (Story 48-12a, D5).
    pub(crate) fn duplicate_policy(&self) -> supplier_invoices::DuplicatePolicy {
        supplier_invoices::DuplicatePolicy::from_confirmation(self.confirm_not_duplicate)
    }

    /// Story 85-7a — les options de l'enregistrement : la convention envoyée
    /// (ou celle de l'année, ou du brouillon), le montant du QR d'une pièce née
    /// de la complétion (`AMOUNT_MISMATCH`, C-7a-13).
    pub(crate) fn options_saisie(
        &self,
        montant_du_qr: Option<Decimal>,
    ) -> supplier_invoices::OptionsSaisie {
        supplier_invoices::OptionsSaisie {
            prices_include_vat: self.prices_include_vat,
            montant_du_qr,
        }
    }
}

// ---------------------------------------------------------------------------
// Story 30-2b (#685) — un seul corps, une seule conversion, une seule validation
// ---------------------------------------------------------------------------

/// Longueur maximale d'une référence de paiement libre — colonne
/// `supplier_invoices.payment_reference VARCHAR(64)`.
const PAYMENT_REFERENCE_MAX_CHARS: usize = 64;

// L'ensemble de blancs **écrit** de l'AC12-bis (`White_Space` d'Unicode, plus
// U+200B et U+FEFF) et sa normalisation ont leur **seule** définition côté serveur
// dans `kesh_core::payment_text` depuis la Story 48-12a (#975) : `kesh-db` s'en
// sert aussi pour comparer les numéros de facture du refus de doublon. Ici,
// `normalize_payment_field` retire tous les blancs, et le rognage de la référence
// libre (`validate_payment_details`) ne les retire qu'aux extrémités (revue P1 de
// la 30-2b, B3 — un U+200B final collé depuis un PDF n'est plus stocké ni compté).
// La même liste est tenue côté écran par `normalizeIban`
// (`frontend/src/lib/shared/utils/iban.ts`), un test de chaque côté portant les
// mêmes sept caractères.
use kesh_core::payment_text::{is_payment_blank, normalize_payment_field};

/// Une coordonnée de paiement **présente** : sa forme normalisée n'est pas vide.
/// Une chaîne vide ou faite de blancs vaut absente (AC11, AC12-bis).
fn present(raw: Option<&str>) -> Option<&str> {
    raw.filter(|s| !normalize_payment_field(s).is_empty())
}

/// Les coordonnées de paiement validées et normalisées d'une facture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PaymentDetails {
    pub creditor_iban: Option<String>,
    pub creditor_qr_iban: Option<String>,
    pub payment_reference: Option<String>,
}

fn invalid(field: &'static str, reason: &'static str) -> AppError {
    AppError::InvalidPaymentDetails { field, reason }
}

/// Valide les coordonnées de paiement saisies (AC12-bis, C-30-2-20) — **seule**
/// définition côté serveur, appelée par la conversion commune des deux routes.
///
/// - `creditorIban` : `kesh_core::types::Iban` (format, ASCII, pays de la table
///   intégrée et longueur propre à ce pays, MOD-97), et **pas** un QR-IBAN ;
/// - `creditorQrIban` : `kesh_core::types::QrIban` (IBAN CH/LI, QR-IID
///   30000-31999) — une valeur qui n'est pas un IBAN rend `INVALID_IBAN`, un IBAN
///   hors plage QR `NOT_A_QR_IBAN` ;
/// - pas les deux ensemble ;
/// - référence : avec un QR-IBAN, **obligatoire** et QRR valide
///   (`validate_qrr`, blancs retirés) ; sinon texte libre rogné de 64
///   caractères au plus, 27 chiffres compris (ancienne référence BVR/ESR) —
///   jamais de refus « forme QRR ».
///
/// Valeurs rendues normalisées (`Iban::as_str`, QRR sans blancs, texte rogné).
///
/// ⚠️ Angle mort écrit : le **montant attendu** (`expectedPaymentAmount`) n'est
/// pas validé ici — ni en signe, ni en échelle, ni contre le total des lignes
/// (comportement antérieur à la 30-2b, gardé ; écrit au manuel et à
/// `docs/api-external.md`).
pub(crate) fn validate_payment_details(
    creditor_iban: Option<&str>,
    creditor_qr_iban: Option<&str>,
    payment_reference: Option<&str>,
) -> Result<PaymentDetails, AppError> {
    use kesh_core::errors::CoreError;
    use kesh_core::types::{Iban, QrIban};

    let iban = present(creditor_iban).map(normalize_payment_field);
    let qr_iban = present(creditor_qr_iban).map(normalize_payment_field);
    let reference = present(payment_reference);

    if iban.is_some() && qr_iban.is_some() {
        return Err(invalid("creditorIban", "BOTH_IBANS"));
    }

    let creditor_iban = match iban {
        None => None,
        Some(raw) => {
            let parsed = Iban::new(&raw).map_err(|_| invalid("creditorIban", "INVALID_IBAN"))?;
            if QrIban::new(parsed.as_str()).is_ok() {
                return Err(invalid("creditorIban", "QR_IBAN_IN_IBAN_FIELD"));
            }
            Some(parsed.as_str().to_string())
        }
    };

    let creditor_qr_iban = match qr_iban {
        None => None,
        Some(raw) => match QrIban::new(&raw) {
            Ok(q) => Some(q.as_str().to_string()),
            Err(CoreError::InvalidIban(_)) => {
                return Err(invalid("creditorQrIban", "INVALID_IBAN"));
            }
            Err(_) => return Err(invalid("creditorQrIban", "NOT_A_QR_IBAN")),
        },
    };

    let payment_reference = if creditor_qr_iban.is_some() {
        let qrr = reference
            .map(normalize_payment_field)
            .ok_or_else(|| invalid("paymentReference", "QRR_REQUIRED"))?;
        kesh_qrbill::validation::validate_qrr(&qrr)
            .map_err(|_| invalid("paymentReference", "INVALID_QRR"))?;
        Some(qrr)
    } else {
        match reference {
            None => None,
            Some(r) => {
                // Rognée du même ensemble de blancs que `present()`, longueur comptée
                // APRÈS ce rognage et en caractères (la colonne est `VARCHAR(64)`).
                let trimmed = r.trim_matches(is_payment_blank);
                if trimmed.chars().count() > PAYMENT_REFERENCE_MAX_CHARS {
                    return Err(invalid("paymentReference", "REFERENCE_TOO_LONG"));
                }
                Some(trimmed.to_string())
            }
        }
    };

    Ok(PaymentDetails {
        creditor_iban,
        creditor_qr_iban,
        payment_reference,
    })
}

/// D'où viennent les coordonnées de paiement de la facture créée.
pub(crate) enum PaymentSource {
    /// Du corps, validées par [`validate_payment_details`] : `POST
    /// /supplier-invoices` et la complétion d'un document **sans** QR.
    Body,
    /// Du QR-code du document (complétion d'un document **avec** QR) : lues sur
    /// la ligne de staging **verrouillée**, déjà validées au décodage. Le corps
    /// ne doit en porter aucune (AC11, `QR_FIELDS_FROM_DOCUMENT`).
    Document {
        payment: PaymentDetails,
        expected_payment_amount: Option<Decimal>,
    },
}

impl CreateSupplierInvoiceRequest {
    /// Vrai si le corps porte l'une des quatre coordonnées que fournit un QR
    /// (une chaîne vide ou blanche vaut absente).
    fn carries_payment_fields(&self) -> bool {
        present(self.creditor_iban.as_deref()).is_some()
            || present(self.creditor_qr_iban.as_deref()).is_some()
            || present(self.payment_reference.as_deref()).is_some()
            || self.expected_payment_amount.is_some()
    }

    /// La conversion **commune** des deux routes (AC13, C-30-2-10) : `POST
    /// /supplier-invoices` et `POST /imported-supplier-invoices/{id}/complete`
    /// construisent leur `NewSupplierInvoice` ici, projet compris, et nulle part
    /// ailleurs. Porte la validation de l'AC12-bis (source [`PaymentSource::Body`])
    /// et le refus `QR_FIELDS_FROM_DOCUMENT` (source [`PaymentSource::Document`]).
    ///
    /// **L'ordre des refus** (Story 111-1, #825, AC4) — le premier l'emporte ;
    /// **avant** toute écriture. Les bornes de date (`borner`) se jugent avant
    /// tout. Les points 1 à 3 rendent un `400 VALIDATION_ERROR` (les points 1 et
    /// 2 nomment la ligne) ; le point 4 rend ses propres codes
    /// (`SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE`, `INVALID_PAYMENT_DETAILS`,
    /// `QR_FIELDS_FROM_DOCUMENT`) :
    ///
    /// 1. **première passe**, ligne par ligne : les **planchers** (la quantité
    ///    strictement positive, puis le prix unitaire positif ou nul — mêmes
    ///    textes que la facture client), **puis** les échelles (Story v017-3b,
    ///    #687 : la quantité et le prix à au plus [`MAX_DECIMAL_SCALE`] décimales
    ///    **après `normalize()`** ; Story 76-5, #826 : le taux à au plus
    ///    [`MAX_VAT_RATE_SCALE`] — refusés, jamais arrondis ni tronqués) ;
    /// 2. **seconde passe**, ligne par ligne : les **plafonds** (quantité, prix,
    ///    total de ligne, partagés avec la facture client, `routes/limits.rs`) puis
    ///    le **taux de TVA de 0 à 100** ;
    /// 3. le **total de la facture** : le TTC, par la seule définition
    ///    `purchase_invoice_totals`, ne dépasse pas [`MAX_SUPPLIER_INVOICE_TOTAL`]
    ///    (aucune limite du nombre de lignes) ;
    /// 4. l'échéance (Story v017-4a, #853), puis les coordonnées de paiement.
    ///
    /// Un défaut d'échelle de la ligne 2 se dit donc avant un plafond de la ligne 1.
    /// Le centime (`SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES`) et le prix nul (409)
    /// se jugent après, **au dépôt**, ligne par ligne (`purchase_lines_form`).
    /// Les planchers passent avant tout plafond et tout calcul : aucune quantité
    /// ni aucun prix négatif n'atteint une multiplication ni `line_vat_amount`.
    ///
    /// ⚠️ Écarts voulus avec la facture client : elle juge l'échelle **sans**
    /// normaliser (`routes/invoices.rs` : `2.50000` y est refusé, accepté ici — la
    /// valeur est la même, et MariaDB la stocke sans perte), et elle entrelace
    /// plancher, échelle et plafond champ par champ, ce que la route fournisseur
    /// groupe par nature. Sans l'échelle, une quantité ou un prix à cinq décimales
    /// était arrondi en silence par la colonne `DECIMAL(19,4)` alors que
    /// `line_total` était calculé sur la valeur reçue.
    ///
    pub(crate) fn to_new_supplier_invoice(
        &self,
        company_id: i64,
        source: PaymentSource,
    ) -> Result<kesh_db::entities::NewSupplierInvoice, AppError> {
        borner(self.invoice_date, "invoiceDate")?;
        borner_opt(self.due_date, "dueDate")?;
        // Première passe : les planchers, puis les échelles (AC4).
        for (index, line) in self.lines.iter().enumerate() {
            check_quantity_positive(index, line.quantity)?;
            check_unit_price_non_negative(index, line.unit_price)?;
            if !scale_within(&line.quantity.normalize(), MAX_DECIMAL_SCALE) {
                return Err(line_scale_error(index, "la quantité"));
            }
            if !scale_within(&line.unit_price.normalize(), MAX_DECIMAL_SCALE) {
                return Err(line_scale_error(index, "le prix unitaire"));
            }
            // Story 76-5 (#826) : le taux porte au plus deux décimales (échelle de
            // la colonne `DECIMAL(5,2)`), refusé et non arrondi — après le prix.
            if !scale_within(&line.vat_rate.normalize(), MAX_VAT_RATE_SCALE) {
                return Err(line_scale_error_max(
                    index,
                    "le taux de TVA",
                    MAX_VAT_RATE_SCALE,
                ));
            }
        }
        // Seconde passe : les plafonds, puis le taux de TVA de 0 à 100, avant tout
        // calcul de TVA. Le produit rendu par `check_line_total_max` est le HT de
        // la ligne, que le total additionne sans second calcul.
        let mut lignes_ht: Vec<kesh_core::accounting::purchase::LigneAchat> =
            Vec::with_capacity(self.lines.len());
        for (index, line) in self.lines.iter().enumerate() {
            check_quantity_max(index, line.quantity)?;
            check_unit_price_max(index, line.unit_price)?;
            let ht = check_line_total_max(index, line.quantity, line.unit_price)?;
            if line.vat_rate < Decimal::ZERO || line.vat_rate > Decimal::from(100) {
                return Err(AppError::Validation(format!(
                    "Ligne {} : taux de TVA hors bornes (0-100)",
                    index + 1
                )));
            }
            lignes_ht.push(kesh_core::accounting::purchase::LigneAchat {
                forme: kesh_core::accounting::purchase::FormeLigneAchat::Ordinaire,
                montant: ht,
                taux: line.vat_rate,
                tva_saisie: line.vat_amount,
            });
        }
        // Le total de la facture : le brut (celui que la colonne `total_amount`
        // stocke) ne dépasse pas le plafond ; un débordement de `Decimal` est le
        // même refus. Aucune limite du nombre de lignes.
        // À ARBITRER (2208) : fusion de la Story 111-1 dans l'Epic 85 — avant la
        // résolution des codes (forme de ligne, taux du code) et de la convention
        // de l'année, la route borne le brut des lignes ordinaires, prix hors
        // taxe (brut = montant + TVA, au taux envoyé). Une pièce TTC ou une
        // acquisition proche du plafond peut donc être refusée un peu tôt ; et
        // quand le taux du code remplace le taux envoyé (`VAT_RATE_FROM_CODE`, ou
        // code proposé sur une ligne à taux 0), le brut résolu peut dépasser le
        // plafond d'au plus le montant hors taxe de la ligne multiplié par ce
        // taux (en fraction : taux ÷ 100), au centime d'arrondi de la TVA près,
        // sans effet sur la base.
        match kesh_core::accounting::purchase_invoice_totals(false, &lignes_ht) {
            Ok(t) if t.brut <= *MAX_SUPPLIER_INVOICE_TOTAL => {}
            _ => {
                return Err(AppError::Validation(
                    "Total de la facture trop élevé".to_string(),
                ));
            }
        }
        // Story v017-4a (#853, AC-14) — l'échéance ne précède pas la date de la
        // facture : APRÈS l'échelle des lignes, AVANT les coordonnées de
        // paiement. Une échéance égale ou absente passe.
        if let Some(due_date) = self.due_date
            && due_date < self.invoice_date
        {
            return Err(AppError::SupplierInvoiceDueBeforeInvoiceDate {
                invoice_date: self.invoice_date,
                due_date,
            });
        }
        let (payment, expected_payment_amount) = match source {
            PaymentSource::Body => (
                validate_payment_details(
                    self.creditor_iban.as_deref(),
                    self.creditor_qr_iban.as_deref(),
                    self.payment_reference.as_deref(),
                )?,
                self.expected_payment_amount,
            ),
            PaymentSource::Document {
                payment,
                expected_payment_amount,
            } => {
                if self.carries_payment_fields() {
                    return Err(AppError::QrFieldsFromDocument);
                }
                (payment, expected_payment_amount)
            }
        };
        Ok(kesh_db::entities::NewSupplierInvoice {
            company_id,
            contact_id: self.contact_id,
            supplier_invoice_number: self.supplier_invoice_number.clone(),
            invoice_date: self.invoice_date,
            due_date: self.due_date,
            creditor_iban: payment.creditor_iban,
            creditor_qr_iban: payment.creditor_qr_iban,
            payment_reference: payment.payment_reference,
            expected_payment_amount,
            project_id: self.project_id,
            // Story 85-7a (AC-1) : la valeur envoyée ; absente, le dépôt la lit
            // (l'année à la création, le brouillon au `PUT`, `options_saisie`).
            prices_include_vat: self.prices_include_vat.unwrap_or(false),
            lines: self
                .lines
                .iter()
                .map(|l| kesh_db::entities::NewSupplierInvoiceLine {
                    description: l.description.clone(),
                    quantity: l.quantity,
                    unit_price: l.unit_price,
                    vat_rate: l.vat_rate,
                    expense_account_id: l.expense_account_id,
                    // Story 85-7a (AC-1) : jugés par le dépôt (passe de forme,
                    // code lu dans la société, proposition, taux).
                    vat_code_id: l.vat_code_id,
                    vat_amount: l.vat_amount,
                    declared_base_amount: l.declared_base_amount,
                })
                .collect(),
        })
    }
}

/// Requête de règlement binaire. `settlementType` = `bank_transfer` (→ `bankAccountId`)
/// ou `internal_account` (→ `accountId`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaySupplierInvoiceRequest {
    pub settlement_type: String,
    pub bank_account_id: Option<i64>,
    pub account_id: Option<i64>,
    pub payment_date: NaiveDate,
}

impl PaySupplierInvoiceRequest {
    fn into_choice(self) -> Result<(SettlementChoice, NaiveDate), AppError> {
        let choice = match self.settlement_type.as_str() {
            "bank_transfer" => {
                let bank_account_id = self.bank_account_id.ok_or_else(|| {
                    AppError::Validation("bankAccountId requis pour un virement".into())
                })?;
                SettlementChoice::BankTransfer { bank_account_id }
            }
            "internal_account" => {
                let account_id = self.account_id.ok_or_else(|| {
                    AppError::Validation("accountId requis pour un compte interne".into())
                })?;
                SettlementChoice::InternalAccount { account_id }
            }
            other => {
                return Err(AppError::Validation(format!(
                    "settlementType inconnu : '{other}' (attendu bank_transfer | internal_account)"
                )));
            }
        };
        Ok((choice, self.payment_date))
    }
}

#[derive(Deserialize)]
pub struct ListSupplierInvoicesQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// Story v017-4a (AC-15) — une ou plusieurs valeurs parmi `draft`, `open`,
    /// `paid`, `cancelled`, séparées par des virgules ; absent = tous.
    pub status: Option<String>,
    /// Story 33-1b (#926) — recherche : numéro interne, numéro et nom du fournisseur.
    pub q: Option<String>,
    /// Story 33-1b (#926) — `internalNumber`, seule valeur admise ; absent : la date.
    pub sort: Option<String>,
    /// Story 33-1b (#926) — `asc` (défaut) ou `desc`, avec `sort`.
    pub order: Option<String>,
}

/// Corps de `PUT /api/v1/supplier-invoices/{id}` (Story v017-4a, AC-8) : celui
/// de la création, plus la `version` lue.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSupplierInvoiceRequest {
    #[serde(flatten)]
    pub invoice: CreateSupplierInvoiceRequest,
    pub version: i32,
}

/// Corps de `validate` et `unvalidate` (Story v017-4a, AC-10, AC-11) : le
/// verrou optimiste, convention du dépôt.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplierInvoiceVersionRequest {
    pub version: i32,
    /// Story 48-12a (#975, D6bis) — `confirmNotDuplicate`, facultatif, lu par la
    /// **seule dévalidation** : `true` lève le refus de doublon (les deux règles,
    /// `DuplicateRule::lifted_by_confirmation`) d'une facture annulée repassée
    /// en brouillon alors qu'une facture équivalente est active, et l'inscrit au
    /// journal d'audit. Sans effet sur la validation, qui ne compare pas.
    #[serde(default)]
    pub confirm_not_duplicate: bool,
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `GET /api/v1/supplier-invoices` — liste paginée (les plus récentes d'abord).
pub async fn list_supplier_invoices(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListSupplierInvoicesQuery>,
) -> Result<Json<ListResponse<SupplierInvoiceListItemResponse>>, AppError> {
    // Story 32-4b — la société, les bornes (écrêtage) et la page passent par le
    // service (`services::factures_fournisseur::lister`).
    let page = factures_fournisseur::lister(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        DemandeListeFacturesFournisseur {
            limit: params.limit,
            offset: params.offset,
            statuts: factures_fournisseur::statuts_du_filtre(params.status.as_deref())?,
            recherche: factures_fournisseur::recherche_du_filtre(params.q.as_deref())?,
            tri: factures_fournisseur::tri_du_filtre(
                params.sort.as_deref(),
                params.order.as_deref(),
            )?,
        },
    )
    .await?;
    Ok(Json(ListResponse {
        items: page.items.into_iter().map(Into::into).collect(),
        total: page.total,
        offset: page.offset,
        limit: page.limit,
    }))
}

/// `GET /api/v1/supplier-invoices/{id}` — détail + lignes.
pub async fn get_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<SupplierInvoiceResponse>, AppError> {
    // Story 32-4b — la société et la vue passent par le service
    // (`services::factures_fournisseur::detail`) ; la mise en forme est celle des
    // gestes qui écrivent (`from_view`).
    let vue = factures_fournisseur::detail(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        id,
    )
    .await?;
    Ok(Json(SupplierInvoiceResponse::from_view(vue)))
}

/// `POST /api/v1/supplier-invoices` — enregistre un **brouillon** de facture
/// fournisseur (Comptable+), **sans écriture** (Story v017-4a, #849, AC-6 —
/// changement de contrat : jusqu'à la 0.17.0-rc1, la création passait
/// l'écriture d'achat). La facture se valide ensuite (`…/validate`).
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e1, choix C66 ; gardée par
/// C-v017-4-37 : les verrous partagés des clés étrangères de l'insertion ne
/// sont pas compatibles avec tout) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`] ; le `NewSupplierInvoice` est cloné à
/// chaque tentative.
pub async fn create_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateSupplierInvoiceRequest>,
) -> Result<(StatusCode, Json<SupplierInvoiceResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    // Story 30-2b (AC12-bis, AC13) : conversion commune, coordonnées validées.
    let new = req.to_new_supplier_invoice(company.id, PaymentSource::Body)?;
    // Story 48-12a (#975) : le refus de doublon, levé (règle 2 seulement, à ce
    // geste) par `confirmNotDuplicate` — table : `DuplicateRule::lifted_by_confirmation`.
    let policy = req.duplicate_policy();
    // Story 85-7a (AC-1) : la convention envoyée, ou celle de l'année.
    let options = req.options_saisie(None);
    let (created, saisie) = kesh_db::retry::retry_on_deadlock("supplier_invoices::create", || {
        supplier_invoices::create_draft_with_options(
            &state.pool,
            new.clone(),
            current_user.acteur(),
            policy,
            options,
        )
    })
    .await?;
    let mut resp = SupplierInvoiceResponse::from_parts(created.invoice, created.lines);
    resp.avec_tva(&saisie.parts, saisie.supplier_vat_number.clone());
    Ok((StatusCode::CREATED, Json(resp.avec_saisie(&saisie))))
}

/// `PUT /api/v1/supplier-invoices/{id}` — **remplace** un brouillon (Comptable+,
/// clés `read-write` ; Story v017-4a, #849, AC-8 ; C-v017-4-5, C-v017-4-29).
///
/// Corps : celui de la création, plus `version`. Si la facture est **née de la
/// complétion** de son document (`link_origin = 'completion'`), les règles
/// « document » de la complétion s'appliquent
/// ([`super::imported_supplier_invoices::new_from_document`]) : coordonnées du
/// corps refusées (`QR_FIELDS_FROM_DOCUMENT`), coordonnées gardées du QR,
/// devise, `AMOUNT_MISMATCH`. Un document joint après coup, ou lié avant la
/// 0.17.0, n'impose rien : le `PUT` se juge comme une saisie.
///
/// Refus : facture absente → `404` ; pas un brouillon → `409
/// ILLEGAL_STATE_TRANSITION` ; version périmée → `409 OPTIMISTIC_LOCK_CONFLICT`
/// ; puis ceux de la création. Réponse : la facture telle que le `PUT` l'a écrite,
/// lue dans sa transaction avant le commit (Story 34-8, #938).
///
/// ⚠️ **Rejouée sur interblocage** par l'enveloppe `AppError`
/// [`crate::retry::retry_app_on_deadlock`] (C-v017-4-37, P4) : la transaction
/// vit dans [`update_supplier_invoice_once`], parce que les règles « document »
/// rendent des `AppError`.
pub async fn update_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateSupplierInvoiceRequest>,
) -> Result<Json<SupplierInvoiceResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let (view, saisie) = crate::retry::retry_app_on_deadlock("supplier_invoices::update", || {
        update_supplier_invoice_once(&state.pool, current_user.acteur(), company.id, id, &req)
    })
    .await?;
    Ok(Json(
        SupplierInvoiceResponse::from_view(view).avec_saisie(&saisie),
    ))
}

/// Une tentative du `PUT` : la facture verrouillée (brouillon, version), le
/// document joint lu par une **lecture ordinaire** (ses données de QR et son
/// origine ne changent qu'avec un détachement, bénin), la conversion selon
/// l'origine, puis le remplacement. Rend la vue de la facture, lue dans la
/// transaction avant son commit (`supplier_invoices::commit_with_view`, Story 34-8,
/// #938).
async fn update_supplier_invoice_once(
    pool: &sqlx::MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    req: &UpdateSupplierInvoiceRequest,
) -> Result<
    (
        supplier_invoices::SupplierInvoiceSettlementView,
        kesh_db::repositories::supplier_documents_vat::SaisieTvaAchat,
    ),
    AppError,
> {
    use kesh_db::errors::map_db_error;
    use kesh_db::repositories::imported_supplier_invoices;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(map_db_error(e)))?;
    let result = async {
        // Story 48-12a (#975, D3) : la facture puis le fournisseur du corps,
        // AVANT la lecture ordinaire du document joint — sans quoi l'instantané
        // de la transaction naîtrait avant le verrou du fournisseur, et la
        // comparaison anti-doublon ne verrait pas une facture concurrente.
        supplier_invoices::lock_draft_and_supplier_in_tx(
            &mut tx,
            company_id,
            id,
            req.version,
            req.invoice.contact_id,
        )
        .await?;
        let document = imported_supplier_invoices::find_by_supplier_invoice_id_scoped(
            &mut *tx, company_id, id,
        )
        .await?;
        // Story 85-7a (AC-16, C-7a-13) : le montant du QR d'un brouillon né de
        // la complétion se compare, dans le dépôt, au Σ brut des lignes résolues.
        let (new, montant_du_qr) = match document {
            Some(doc) if doc.born_from_completion() => {
                super::imported_supplier_invoices::new_from_document(
                    &doc,
                    &req.invoice,
                    company_id,
                )?
            }
            _ => (
                req.invoice
                    .to_new_supplier_invoice(company_id, PaymentSource::Body)?,
                None,
            ),
        };
        let (_, saisie) = supplier_invoices::update_draft_in_tx_with_options(
            &mut tx,
            company_id,
            id,
            req.version,
            new,
            acteur,
            req.invoice.duplicate_policy(),
            req.invoice.options_saisie(montant_du_qr),
        )
        .await?;
        Ok::<_, AppError>(saisie)
    }
    .await;
    let (view, saisie) =
        supplier_invoices::commit_with_view(tx, company_id, result, |_| id).await?;
    Ok((view, saisie))
}

/// `DELETE /api/v1/supplier-invoices/{id}` — supprime un **brouillon**
/// (**Administrateur**, fermé aux clés ; Story v017-4a, #849, AC-9 ;
/// C-v017-4-6). Son document joint, s'il en a un, est rendu « à traiter ».
/// Refus : validée → `409 SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST` ; payée,
/// annulée → `409 ILLEGAL_STATE_TRANSITION` ; historique de lot → `409
/// SUPPLIER_INVOICE_HAS_PAYMENT_BATCH_HISTORY`. `204` sinon.
///
/// ⚠️ **Rejouée sur interblocage** (C-v017-4-37) : l'ordre « facture puis
/// document » évite le cycle avec le rattachement ; l'enveloppe couvre le reste.
pub async fn delete_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    kesh_db::retry::retry_on_deadlock("supplier_invoices::delete", || {
        supplier_invoices::delete_draft(&state.pool, company.id, id, current_user.user_id)
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/supplier-invoices/{id}/validate` `{version}` — valide un
/// brouillon : l'écriture d'achat est passée (Comptable+, clés `read-write` ;
/// Story v017-4a, #849, AC-10). Réponse : la facture telle que la validation l'a
/// écrite, `status: "open"`, lue avant le commit (Story 34-8, #938).
///
/// ⚠️ **Rejouée sur interblocage** par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`] (cycle connu avec la confirmation d'un
/// lot et l'acceptation d'un lot de rapprochement).
pub async fn validate_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<SupplierInvoiceVersionRequest>,
) -> Result<Json<SupplierInvoiceResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let (view, warnings) = kesh_db::retry::retry_on_deadlock("supplier_invoices::validate", || {
        supplier_invoices::validate_avec_avertissements(
            &state.pool,
            company.id,
            id,
            req.version,
            current_user.acteur(),
        )
    })
    .await?;
    Ok(Json(
        SupplierInvoiceResponse::from_view(view).avec_avertissements(warnings),
    ))
}

/// `POST /api/v1/supplier-invoices/{id}/unvalidate` `{version}` — repasse en
/// brouillon (« dévalide ») une facture validée : son écriture d'achat est
/// **supprimée**, elle redevient brouillon (Comptable+, clés `read-write` ;
/// Story v017-4a, #849, AC-11 ; la règle de la facture client). Depuis la
/// Story v0172-annulees (#868), une facture **annulée** aussi : son achat **et**
/// sa contre-passation sont supprimés. Précédence des refus, et les cinq
/// champs neufs de `details` (`batchId`, `transactionDate`, `entryId`,
/// `entryNumber`, `entryDate`) : doc-comment de
/// `supplier_invoices::unvalidate_in_tx` et `docs/api-external.md`. Réponse :
/// la facture telle que le geste l'a écrite, lue avant le commit (Story 34-8).
///
/// ⚠️ **Rejouée sur interblocage** par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`].
pub async fn unvalidate_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<SupplierInvoiceVersionRequest>,
) -> Result<Json<SupplierInvoiceResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    // Story 48-12a (#975, D6bis) : une annulée qui ferait doublon se repasse en
    // brouillon par `confirmNotDuplicate: true`, inscrit au journal d'audit
    // (table : `DuplicateRule::lifted_by_confirmation`).
    let policy = supplier_invoices::DuplicatePolicy::from_confirmation(req.confirm_not_duplicate);
    let view = kesh_db::retry::retry_on_deadlock("supplier_invoices::unvalidate", || {
        supplier_invoices::unvalidate_with_policy(
            &state.pool,
            company.id,
            id,
            req.version,
            // Story 35-8a1 (#892 item 11) : la clé d'API, quand il y en a une.
            Acteur::from(&current_user),
            policy,
        )
    })
    .await?;
    Ok(Json(SupplierInvoiceResponse::from_view(view)))
}

/// `POST /api/v1/supplier-invoices/{id}/pay` — règlement binaire (Comptable+).
/// Réponse : la facture payée, lue avant le commit (Story 34-8, #938).
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`].
pub async fn pay_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<PaySupplierInvoiceRequest>,
) -> Result<Json<SupplierInvoiceResponse>, AppError> {
    borner(req.payment_date, "paymentDate")?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let (choice, payment_date) = req.into_choice()?;
    let view = kesh_db::retry::retry_on_deadlock("supplier_invoices::pay", || {
        supplier_invoices::pay(
            &state.pool,
            company.id,
            id,
            choice,
            payment_date,
            current_user.acteur(),
        )
    })
    .await?;
    Ok(Json(SupplierInvoiceResponse::from_view(view)))
}

/// `POST /api/v1/supplier-invoices/{id}/cancel` — annule une facture
/// fournisseur, **validée ou payée** (Comptable+, Story 25-3-c, #454) :
/// contre-passe l'écriture d'achat par le socle, **datée de l'achat, dans son
/// exercice** (Story 63-1, #1754) ; payée, son règlement reste au grand livre,
/// détaché, à sa date. Un achat sous la borne du verrou est refusé par le socle
/// (`400 PERIOD_LOCKED`). La réponse porte ses champs de lecture, dans un seul
/// instantané : celui de la transaction d'écriture, lu avant le commit (Story
/// 34-8, #938).
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`].
pub async fn cancel_supplier_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<SupplierInvoiceResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let view = kesh_db::retry::retry_on_deadlock("supplier_invoices::cancel", || {
        supplier_invoices::cancel(&state.pool, company.id, id, current_user.acteur())
    })
    .await?;
    Ok(Json(SupplierInvoiceResponse::from_view(view)))
}

/// Réponse de l'annulation d'un règlement fournisseur : la facture telle que
/// l'annulation l'a écrite, et l'écriture inverse produite (Story 25-3-a-2 ;
/// Story 34-8).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelSupplierSettlementResponse {
    pub invoice: SupplierInvoiceResponse,
    pub reversal_journal_entry_id: i64,
    /// Story 87-6c — les avertissements de l'annulation, tableau vide si rien :
    /// `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` (`details` : `tax`, `year`,
    /// `period`, `side`), une entrée par côté — `sale` pour l'impôt sur les
    /// acquisitions, `purchase` pour l'impôt préalable ;
    /// `VAT_TRANSITION_REGULARIZATION_REVERSED` et `VAT_TRANSITION_TO_RECONFIRM` (cf.
    /// `routes::invoices::CancelSettlementResponse`). L'annulation n'est jamais
    /// refusée pour lui (champ additif).
    pub warnings: Vec<serde_json::Value>,
}

/// `POST /api/v1/supplier-invoices/{id}/settlement/cancel` — annule le
/// règlement d'une facture `paid` par contre-passation **datée du paiement,
/// dans son exercice** (Story 63-1, #1753) et la ramène à `open` (Comptable+,
/// Story 25-3-a-2, #414). Un paiement sous la borne du verrou est refusé par le
/// socle (`400 PERIOD_LOCKED`). Le lot de paiement confirmé qui l'a
/// éventuellement réglée n'est pas modifié.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`].
pub async fn cancel_supplier_invoice_settlement(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<CancelSupplierSettlementResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    // Story 36-4 (#1131) : l'acteur de la requête, clé d'API comprise — tiré
    // une fois, hors de la fermeture de rejeu (`Acteur` est `Copy`).
    let acteur = Acteur::from(&current_user);
    let done = kesh_db::retry::retry_on_deadlock("supplier_invoices::cancel_settlement", || {
        supplier_invoices::cancel_settlement(&state.pool, company.id, id, acteur)
    })
    .await?;
    Ok(Json(CancelSupplierSettlementResponse {
        invoice: SupplierInvoiceResponse::from_view(done.invoice),
        reversal_journal_entry_id: done.reversal_journal_entry_id,
        warnings: done
            .transition_notices
            .iter()
            .map(|r| r.avertissement())
            .collect(),
    }))
}

// ─────────────────────────────────────────────────────────────────────────────
// Story 12.4 — scan / import du QR-facture (pré-remplissage)
// ─────────────────────────────────────────────────────────────────────────────

/// Corps de `POST /api/v1/supplier-invoices/scan-qr` : le texte SPC brut décodé
/// **côté navigateur** (jsQR, DC1 — pas de caméra ni de décodage image serveur).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanQrRequest {
    pub spc_text: String,
}

/// Coordonnées extraites d'un QR-facture, destinées à pré-remplir le formulaire
/// de facture fournisseur (12-2). **Lecture seule** — rien n'est persisté.
///
/// Exactement l'un de `creditor_iban` / `creditor_qr_iban` est renseigné, selon
/// que l'IBAN est un QR-IBAN (plage IID 30000–31999) ou un IBAN classique
/// (AC4 / mapping `supplier_invoices`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanQrResponse {
    pub creditor_iban: Option<String>,
    pub creditor_qr_iban: Option<String>,
    pub payment_reference: Option<String>,
    pub expected_payment_amount: Option<Decimal>,
    pub currency: String,
    pub creditor_name: String,
    pub creditor_address: Option<String>,
    pub unstructured_message: Option<String>,
}

/// Recompose une adresse lisible (indice pour retrouver/créer le fournisseur) à
/// partir du bloc `ScannedAddress` — combiné (`K`, deux lignes libres) ou
/// structuré (`S`, rue/NPA/localité). `None` si aucun élément d'adresse.
fn format_scanned_address(a: &ScannedAddress) -> Option<String> {
    let parts: Vec<&str> = [
        a.street_or_line1.as_str(),
        a.building_or_line2.as_str(),
        a.postal_code.as_deref().unwrap_or(""),
        a.town.as_deref().unwrap_or(""),
        a.country.as_str(),
    ]
    .into_iter()
    .map(str::trim)
    .filter(|s| !s.is_empty())
    .collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(", "))
    }
}

impl ScanQrResponse {
    fn from_scanned(s: ScannedQrBill) -> Self {
        // QR-IBAN → creditor_qr_iban ; IBAN classique → creditor_iban (AC4).
        let (creditor_iban, creditor_qr_iban) = if s.is_qr_iban {
            (None, Some(s.creditor_iban))
        } else {
            (Some(s.creditor_iban), None)
        };
        // QRR comme SCOR fournissent une référence de paiement ; NON → aucune.
        let payment_reference = match s.reference {
            ScannedReference::Qrr(r) | ScannedReference::Scor(r) => Some(r),
            ScannedReference::None => None,
        };
        Self {
            creditor_iban,
            creditor_qr_iban,
            payment_reference,
            expected_payment_amount: s.amount,
            currency: s.currency,
            creditor_address: format_scanned_address(&s.creditor),
            creditor_name: s.creditor.name,
            unstructured_message: s.unstructured_message,
        }
    }
}

/// `POST /api/v1/supplier-invoices/scan-qr` — pré-remplissage par scan QR (Comptable+).
///
/// Prend le texte SPC décodé côté navigateur et retourne les coordonnées de
/// paiement (IBAN/QR-IBAN, référence, montant attendu, créancier). **Ne crée
/// rien** : pure transformation en lecture seule. Un payload SPC invalide (en-tête,
/// IBAN, référence…) → `400 VALIDATION_ERROR`, **jamais 500** (AC3).
pub async fn scan_qr_supplier_invoice(
    Json(req): Json<ScanQrRequest>,
) -> Result<Json<ScanQrResponse>, AppError> {
    let scanned = parse_spc_payload(&req.spc_text)
        .map_err(|e| AppError::Validation(format!("QR-facture illisible : {e}")))?;
    Ok(Json(ScanQrResponse::from_scanned(scanned)))
}

#[cfg(test)]
mod scan_qr_tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn addr(name: &str) -> ScannedAddress {
        ScannedAddress {
            address_type: 'K',
            name: name.to_string(),
            street_or_line1: "Rue du Test 1".to_string(),
            building_or_line2: "1000 Lausanne".to_string(),
            postal_code: None,
            town: None,
            country: "CH".to_string(),
        }
    }

    #[test]
    fn qr_iban_maps_to_creditor_qr_iban_with_qrr() {
        let scanned = ScannedQrBill {
            creditor_iban: "CH4431999123000889012".to_string(),
            is_qr_iban: true,
            creditor: addr("Fournisseur QR SA"),
            amount: Some(dec!(199.95)),
            currency: "CHF".to_string(),
            reference: ScannedReference::Qrr("210000000003139471430009017".to_string()),
            unstructured_message: Some("Facture 42".to_string()),
            billing_information: None,
        };
        let r = ScanQrResponse::from_scanned(scanned);
        assert_eq!(r.creditor_qr_iban.as_deref(), Some("CH4431999123000889012"));
        assert!(r.creditor_iban.is_none());
        assert_eq!(
            r.payment_reference.as_deref(),
            Some("210000000003139471430009017")
        );
        assert_eq!(r.expected_payment_amount, Some(dec!(199.95)));
        assert_eq!(r.currency, "CHF");
        assert_eq!(r.creditor_name, "Fournisseur QR SA");
        assert_eq!(r.unstructured_message.as_deref(), Some("Facture 42"));
        assert_eq!(
            r.creditor_address.as_deref(),
            Some("Rue du Test 1, 1000 Lausanne, CH")
        );
    }

    #[test]
    fn classic_iban_maps_to_creditor_iban_and_open_amount() {
        let scanned = ScannedQrBill {
            creditor_iban: "CH9300762011623852957".to_string(),
            is_qr_iban: false,
            creditor: addr("Fournisseur IBAN SA"),
            amount: None, // montant ouvert
            currency: "CHF".to_string(),
            reference: ScannedReference::None,
            unstructured_message: None,
            billing_information: None,
        };
        let r = ScanQrResponse::from_scanned(scanned);
        assert_eq!(r.creditor_iban.as_deref(), Some("CH9300762011623852957"));
        assert!(r.creditor_qr_iban.is_none());
        assert!(r.payment_reference.is_none());
        assert!(r.expected_payment_amount.is_none());
    }

    #[test]
    fn scor_reference_is_exposed_as_payment_reference() {
        let scanned = ScannedQrBill {
            creditor_iban: "CH9300762011623852957".to_string(),
            is_qr_iban: false,
            creditor: addr("Fournisseur SCOR"),
            amount: Some(dec!(50.00)),
            currency: "CHF".to_string(),
            reference: ScannedReference::Scor("RF18539007547034".to_string()),
            unstructured_message: None,
            billing_information: None,
        };
        let r = ScanQrResponse::from_scanned(scanned);
        assert_eq!(r.payment_reference.as_deref(), Some("RF18539007547034"));
    }

    #[test]
    fn empty_address_lines_yield_none() {
        let a = ScannedAddress {
            address_type: 'S',
            name: "X".to_string(),
            street_or_line1: "  ".to_string(),
            building_or_line2: String::new(),
            postal_code: None,
            town: None,
            country: String::new(),
        };
        assert!(format_scanned_address(&a).is_none());
    }

    /// Story v0171 (#854, AC-4) — le chemin du navigateur (`scan-qr`) : un
    /// `spcText` en CR+LF donne la même réponse que son jumeau LF.
    #[test]
    fn crlf_spc_text_maps_like_lf() {
        use kesh_qrbill::{Address, AddressType, Currency, QrBillData, Reference, build_payload};
        let lf = build_payload(&QrBillData {
            creditor_iban: "CH9300762011623852957".into(),
            creditor: Address {
                address_type: AddressType::Combined,
                name: "Fournisseur CRLF SA".into(),
                line1: "Rue du Test 1".into(),
                line2: "1000 Lausanne".into(),
                postal_code: String::new(),
                town: String::new(),
                country: "CH".into(),
            },
            ultimate_debtor: None,
            amount: Some(dec!(123.45)),
            currency: Currency::Chf,
            reference: Reference::None,
            unstructured_message: Some("Facture 7".into()),
            billing_information: None,
        })
        .unwrap();
        let crlf = lf.replace('\n', "\r\n");
        let a = ScanQrResponse::from_scanned(parse_spc_payload(&lf).unwrap());
        let b = ScanQrResponse::from_scanned(parse_spc_payload(&crlf).unwrap());
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&b).unwrap()
        );
        assert_eq!(b.creditor_name, "Fournisseur CRLF SA");
        assert_eq!(b.expected_payment_amount, Some(dec!(123.45)));
        assert_eq!(
            b.creditor_address.as_deref(),
            Some("Rue du Test 1, 1000 Lausanne, CH")
        );
    }
}

#[cfg(test)]
mod to_new_supplier_invoice_tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn requete(
        quantity: Decimal,
        unit_price: Decimal,
        vat_rate: Decimal,
    ) -> CreateSupplierInvoiceRequest {
        CreateSupplierInvoiceRequest {
            contact_id: 1,
            supplier_invoice_number: None,
            invoice_date: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            due_date: None,
            creditor_iban: None,
            creditor_qr_iban: None,
            payment_reference: None,
            expected_payment_amount: None,
            project_id: None,
            lines: vec![CreateSupplierInvoiceLineRequest {
                description: "Ligne".to_string(),
                quantity,
                unit_price,
                vat_rate,
                expense_account_id: 1,
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
            }],
            confirm_not_duplicate: false,
            prices_include_vat: None,
        }
    }

    fn message(r: Result<kesh_db::entities::NewSupplierInvoice, AppError>) -> String {
        match r {
            Err(AppError::Validation(m)) => m,
            Err(_) => "autre erreur".to_string(),
            Ok(_) => "accepté".to_string(),
        }
    }

    /// AC2 : l'ordre des refus de la fonction commune, sans HTTP.
    #[test]
    fn to_new_supplier_invoice_refuses_in_the_documented_order() {
        let conv = |r: CreateSupplierInvoiceRequest| {
            message(r.to_new_supplier_invoice(1, PaymentSource::Body))
        };
        // Plancher avant plafond et avant tout calcul.
        assert_eq!(
            conv(requete(dec!(-1), dec!(1), dec!(7.7))),
            "Ligne 1 : la quantité doit être strictement positive"
        );
        assert_eq!(
            conv(requete(dec!(1), dec!(-0.01), dec!(7.7))),
            "Ligne 1 : le prix unitaire doit être positif ou nul"
        );
        // Taux démesuré : refusé sans panique.
        assert_eq!(
            conv(requete(dec!(1), dec!(1), dec!(100.01))),
            "Ligne 1 : taux de TVA hors bornes (0-100)"
        );
        // Total TTC au-delà de 10^14 : 101 lignes de 10^12 (le plafond de ligne),
        // taux 0.
        let mut r = requete(dec!(1000000), dec!(1000000), dec!(0));
        let ligne = r.lines[0].quantity;
        r.lines = (0..101)
            .map(|_| CreateSupplierInvoiceLineRequest {
                description: "Ligne".to_string(),
                quantity: ligne,
                unit_price: dec!(1000000),
                vat_rate: dec!(0),
                expense_account_id: 1,
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
            })
            .collect();
        assert_eq!(conv(r), "Total de la facture trop élevé");
    }
}
