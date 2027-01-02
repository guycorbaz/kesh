//! Story 43-2 (#823) — **une transaction, plusieurs factures** : l'API du
//! règlement groupé.
//!
//! - `GET /api/v1/reconciliation/transactions/{id}/group-candidates` — les
//!   factures candidates, cherchées par texte ([`get_group_candidates`]) ;
//! - le type `invoice_group` de `POST /api/v1/reconciliation/accept`
//!   ([`accept_one_invoice_group`]), aiguillé par `reconciliation::accept_one`.
//!
//! Le règlement lui-même, ses refus et son audit vivent dans le dépôt
//! (`kesh_db::repositories::grouped_settlements`, Story 43-1a) ; ce module ne
//! fait que traduire. ⛔ **Aucune erreur d'un groupe ne sort au lot** (D2,
//! § *Pattern batch* du `CLAUDE.md`) : chaque refus devient un
//! [`FailedProposal`] par [`group_refusal_to_failed_proposal`], chaque
//! `DbError` par [`group_error_to_failed_proposal`] ; la route n'écrit aucune
//! trace d'audit (D3 : le dépôt les écrit).

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Extension, Query, State};
use chrono::NaiveDate;
use kesh_db::entities::LeaseKind;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::bank_transaction::BankTransaction;
use kesh_db::errors::DbError;
use kesh_db::repositories::company_invoice_settings;
use kesh_db::repositories::grouped_settlements::{
    self, GroupFamily, GroupRefusal, GroupedDocument, GroupedPiece, GroupedSettlement,
};
use kesh_db::repositories::invoice_settlements::{
    amount_due_to_centime, claim_account_refusal_details,
};
use kesh_db::repositories::reconciliation::{InvoiceDateWindow, imputation_order};
use kesh_db::repositories::reconciliation_group_candidates::{
    CandidateFamily, GroupCandidate, GroupCandidatesQuery, find_group_candidates,
};
use kesh_db::repositories::vat_transfert::PieceRef;
use kesh_reconciliation::MatchScore;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;

use super::reconciliation::{
    AcceptedProposal, FailedProposal, SettlementDirection, account_frozen_failed_proposal,
    bank_account_of_transaction, classify_db_error_to_failed_proposal,
    counterparty_is_bank_ledger_failed_proposal, fx_failed_proposal,
    later_fiscal_year_closed_failed_proposal, lease_abandoned_count, link_preflight,
    non_postable_failed_proposal, payment_before_invoice_details, period_locked_failed_proposal,
    refuse_wrong_direction, vat_freeze_failed_proposal, vat_line_failed_proposal,
    vat_transfer_account_failed_proposal,
};

// ─────────────────────────────────────────────────────────────────────────────
// L'acceptation d'un groupe
// ─────────────────────────────────────────────────────────────────────────────

/// Le pré-vol d'un type groupé dans `post_accept` (M7) : un identifiant de
/// facture `≤ 0`, ou un `differenceAccountId` `≤ 0`, rend `400
/// VALIDATION_ERROR` pour le **lot**, comme les types existants. Le nombre de
/// factures et les doublons ne se contrôlent **pas** ici : une seule
/// définition, dans le dépôt, par proposition (`RECONCILIATION_GROUP_INVALID`).
pub(super) fn preflight_group(
    ids: &[i64],
    difference_account_id: Option<i64>,
    field: &str,
    kind: &str,
) -> Result<(), AppError> {
    if ids.iter().any(|id| *id <= 0) {
        return Err(AppError::Validation(format!(
            "{field} : chaque identifiant doit être strictement positif (type='{kind}')"
        )));
    }
    if difference_account_id.is_some_and(|id| id <= 0) {
        return Err(AppError::Validation(format!(
            "differenceAccountId doit être strictement positif (type='{kind}')"
        )));
    }
    Ok(())
}

/// Ce qu'un geste groupé reçoit de `accept_one`, hors identifiants des
/// factures.
#[derive(Debug, Clone, Copy)]
pub(super) struct GroupGesture {
    pub company_id: i64,
    pub bank_account_id: i64,
    pub bank_transaction_id: i64,
    pub difference_account_id: Option<i64>,
    /// La taille du lot **reçu** (trace `reconciliation.accepted`).
    pub batch_size: i64,
    pub acteur: Acteur,
    pub aujourd_hui: NaiveDate,
}

/// Une facture réglée par un groupe, dans `accepted[].settledInvoices`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettledInvoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplier_invoice_id: Option<i64>,
    /// Le montant soldé, brut, à quatre décimales.
    pub amount: String,
    /// Story 67-1a — la part portée au produit des frais de rappel de cette
    /// facture, au centime (`"0.00"` sans frais et côté fournisseur).
    pub fee_amount: String,
}

/// Les champs d'un élément d'`accepted[]` propres à un groupe (M1), aplatis
/// dans [`AcceptedProposal`].
///
/// Invariant : `difference = roundingDifference + gap` (D8 bis), avec
/// `difference = |montant| − Σ apports bruts − fees` (Story 67-1a).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupAcceptedFields {
    /// `d = |montant| − Σ apports bruts − fees`, signé, à quatre décimales.
    pub difference: String,
    /// Story 67-1a — le total des frais de rappel encaissés par le groupe, au
    /// centime (`"0.00"` sans frais).
    pub fees: String,
    /// `r = d − e`, la fraction sous le centime passée au compte d'arrondi,
    /// signée, à quatre décimales.
    pub rounding_difference: String,
    /// `e = centime(d)`, l'écart passé au compte choisi, signé, à deux
    /// décimales (`"0.00"` dans l'arrondi automatique).
    pub gap: String,
    /// Le compte de l'écart ; `null` quand `gap` est nul.
    pub difference_account_id: Option<i64>,
    pub settled_invoices: Vec<SettledInvoice>,
}

/// L'élément d'`accepted[]` d'un groupe réglé : `invoiceId` à `0`
/// (sentinelle), `supplierInvoiceId` à `null`, score conventionnel du type
/// `rule` (total 1.0, sous-scores à 0).
fn accepted_group(bank_transaction_id: i64, done: GroupedSettlement) -> AcceptedProposal {
    let d = done.decomposition;
    AcceptedProposal {
        bank_transaction_id,
        invoice_id: 0,
        supplier_invoice_id: None,
        journal_entry_id: done.journal_entry_id,
        score: MatchScore {
            total: 1.0,
            amount_score: 0.0,
            reference_score: 0.0,
            contact_score: 0.0,
        },
        group: Some(GroupAcceptedFields {
            difference: fixed(d.difference, 4),
            fees: fixed(done.fees, 2),
            rounding_difference: fixed(d.rounding_difference, 4),
            gap: fixed(d.gap, 2),
            difference_account_id: done.difference_account_id,
            settled_invoices: done
                .invoices
                .into_iter()
                .map(|r| {
                    let (invoice_id, supplier_invoice_id) = match r.kind {
                        GroupFamily::Client => (Some(r.id), None),
                        GroupFamily::Supplier => (None, Some(r.id)),
                    };
                    SettledInvoice {
                        invoice_id,
                        supplier_invoice_id,
                        amount: fixed(r.amount, 4),
                        fee_amount: fixed(r.fee_amount, 2),
                    }
                })
                .collect(),
        }),
        warnings: Vec::new(),
        vat_liability: None,
    }
}

/// `type: "invoice_group"` — règle les factures clients `invoice_ids` par la
/// transaction au crédit, **sous le verrou du compte** pris par
/// `accept_once`, dans le point de sauvegarde de `accept_batch` (Story 43-2,
/// AC2). Rien n'est écrit pour une proposition refusée (le dépôt revient à son
/// propre point de sauvegarde avant de rendre le refus).
pub(super) async fn accept_one_invoice_group(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    g: GroupGesture,
    invoice_ids: &[i64],
) -> Result<AcceptedProposal, FailedProposal> {
    let outcome = grouped_settlements::settle_invoices_in_tx(
        tx,
        g.company_id,
        g.bank_account_id,
        g.bank_transaction_id,
        invoice_ids,
        g.difference_account_id,
        g.batch_size,
        g.acteur,
        g.aujourd_hui,
    )
    .await;
    conclude(g, SettlementDirection::Credit, outcome)
}

/// `type: "supplier_invoice_group"` (D4) — règle les
/// factures fournisseur `supplier_invoice_ids` par la transaction au débit,
/// symétrique de [`accept_one_invoice_group`] (Story 43-2, AC3), par
/// `grouped_settlements::pay_supplier_invoices_in_tx` (Story 43-1b).
pub(super) async fn accept_one_supplier_invoice_group(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    g: GroupGesture,
    supplier_invoice_ids: &[i64],
) -> Result<AcceptedProposal, FailedProposal> {
    let outcome = grouped_settlements::pay_supplier_invoices_in_tx(
        tx,
        g.company_id,
        g.bank_account_id,
        g.bank_transaction_id,
        supplier_invoice_ids,
        g.difference_account_id,
        g.batch_size,
        g.acteur,
        g.aujourd_hui,
    )
    .await;
    conclude(g, SettlementDirection::Debit, outcome)
}

/// La conclusion commune des deux familles : le règlement en
/// [`AcceptedProposal`], le refus et l'erreur en [`FailedProposal`].
fn conclude(
    g: GroupGesture,
    direction: SettlementDirection,
    outcome: Result<Result<GroupedSettlement, GroupRefusal>, DbError>,
) -> Result<AcceptedProposal, FailedProposal> {
    match outcome {
        Ok(Ok(done)) => Ok(accepted_group(g.bank_transaction_id, done)),
        Ok(Err(refusal)) => Err(group_refusal_to_failed_proposal(
            g.bank_transaction_id,
            g.bank_account_id,
            direction,
            refusal,
        )),
        Err(err) => Err(group_error_to_failed_proposal(g.bank_transaction_id, err)),
    }
}

/// D2 — une erreur de base d'un groupe en [`FailedProposal`] : **délégation**
/// au classement de `lettering_error_to_failed_proposal`
/// (`classify_db_error_to_failed_proposal`), même classement que l'unitaire —
/// `INTERNAL_ERROR` (après `tracing::error!`) pour `Invariant`, `NotFound` et
/// les refus de lettrage exclus par construction, `DATABASE_ERROR` au
/// `details.message` fixe pour le reste, le texte de l'erreur au journal
/// (Story 108-1 ; un interblocage est rejoué par le lot).
/// Le journal nomme le règlement groupé (revue P2, P2-6). Jamais une
/// `AppError`.
///
/// Epic 37 (reprise de `main`, M2) : un refus du contrôle central des
/// devises passe **d'abord** par `fx_failed_proposal` (code canonique et
/// `details` du refus HTTP), jamais en `DATABASE_ERROR`.
pub(super) fn group_error_to_failed_proposal(
    bank_transaction_id: i64,
    err: DbError,
) -> FailedProposal {
    if let Some(fp) = fx_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    // Un refus de fond d'une écriture codée (rangs de l'Epic 81) — le transfert
    // d'une pièce en attente dans une année en TDFN —, jamais `DATABASE_ERROR`.
    if let Some(fp) = vat_line_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    classify_db_error_to_failed_proposal(
        bank_transaction_id,
        err,
        "règlement groupé : erreur de la proposition",
    )
}

/// `invoiceId` ou `supplierInvoiceId`, selon la famille de la pièce.
fn document_key(document: GroupedDocument) -> &'static str {
    match document {
        GroupedDocument::Invoice(_) => "invoiceId",
        GroupedDocument::SupplierInvoice(_) => "supplierInvoiceId",
    }
}

/// Ajoute à `details` l'identifiant de la pièce (`invoiceId` ou
/// `supplierInvoiceId`) et son numéro affichable (`invoiceNumber`).
fn with_piece(mut details: serde_json::Value, piece: &GroupedPiece) -> serde_json::Value {
    if let Some(obj) = details.as_object_mut() {
        obj.insert(
            document_key(piece.document).to_string(),
            serde_json::json!(piece.document.id()),
        );
        obj.insert("invoiceNumber".to_string(), serde_json::json!(piece.number));
    }
    details
}

/// D2, M8 — **la** traduction d'un refus d'un groupe en [`FailedProposal`] :
/// `match` exhaustif sans joker sur [`GroupRefusal`] (une variante ajoutée
/// sans sa ligne ne compile pas). Les constructeurs de l'unitaire sont
/// **appelés**, non recopiés ; chaque code neuf est écrit au site de
/// construction (`error_code: "…"`), pour le décompte de
/// `failed-proposal-label.ts`.
///
/// `bank_account_id` : le compte bancaire du lot, rendu en
/// `details.bankAccountId` de `BANK_ACCOUNT_CLOSED` et
/// `BANK_ACCOUNT_NOT_CONFIGURED`, comme l'unitaire (revue P1, B6) ;
/// `direction` : le sens que la famille attend (refus `WrongDirection`).
pub(super) fn group_refusal_to_failed_proposal(
    bank_transaction_id: i64,
    bank_account_id: i64,
    direction: SettlementDirection,
    refusal: GroupRefusal,
) -> FailedProposal {
    let fail = |error_code: &str, details: Option<serde_json::Value>| FailedProposal {
        bank_transaction_id,
        error_code: error_code.to_string(),
        details,
    };
    match refusal {
        GroupRefusal::TooFew { count } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_GROUP_INVALID".to_string(),
            details: Some(serde_json::json!({ "reason": "too_few", "count": count })),
        },
        GroupRefusal::TooMany { count } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_GROUP_INVALID".to_string(),
            details: Some(serde_json::json!({ "reason": "too_many", "count": count })),
        },
        GroupRefusal::Duplicate { document } => {
            let mut details = serde_json::json!({ "reason": "duplicate" });
            details[document_key(document)] = serde_json::json!(document.id());
            FailedProposal {
                bank_transaction_id,
                error_code: "RECONCILIATION_GROUP_INVALID".to_string(),
                details: Some(details),
            }
        }
        GroupRefusal::DifferenceAccountRequired { gap } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_GROUP_INVALID".to_string(),
            details: Some(serde_json::json!({
                "reason": "difference_account_required",
                "gap": fixed(gap, 2),
            })),
        },
        GroupRefusal::DifferenceTooLarge {
            transaction_amount,
            sum_applied,
            gap,
            max_difference,
        } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE".to_string(),
            details: Some(serde_json::json!({
                "transactionAmount": fixed(transaction_amount, 2),
                "sumApplied": fixed(sum_applied, 4),
                "gap": fixed(gap, 2),
                "maxDifference": fixed(max_difference, 2),
            })),
        },
        GroupRefusal::CurrencyMismatch { currency } => fail(
            "RECONCILIATION_CURRENCY_MISMATCH",
            Some(serde_json::json!({
                "transactionCurrency": currency,
                "expected": "CHF",
            })),
        ),
        GroupRefusal::TransactionNotFound => fail("BANK_TRANSACTION_NOT_FOUND", None),
        GroupRefusal::TransactionNotPending => fail("RECONCILIATION_ALREADY_RECONCILED", None),
        GroupRefusal::WrongDirection { amount } => {
            refuse_wrong_direction(bank_transaction_id, amount, direction).unwrap_or_else(|| {
                // Le dépôt a refusé le sens, la garde de la route l'admet :
                // défaut structurel, jamais un refus métier inventé.
                tracing::error!(
                    %amount,
                    "règlement groupé : sens refusé par le dépôt, admis par la route"
                );
                fail("INTERNAL_ERROR", None)
            })
        }
        GroupRefusal::InvoiceNotFound { document } => {
            let code = match document {
                GroupedDocument::Invoice(_) => "INVOICE_NOT_FOUND",
                GroupedDocument::SupplierInvoice(_) => "SUPPLIER_INVOICE_NOT_FOUND",
            };
            let mut details = serde_json::json!({});
            details[document_key(document)] = serde_json::json!(document.id());
            fail(code, Some(details))
        }
        GroupRefusal::InvoiceNotEligible { piece, reason } => fail(
            "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
            Some(with_piece(
                serde_json::json!({ "reason": reason.code() }),
                &piece,
            )),
        ),
        GroupRefusal::PaymentBeforeInvoiceDate {
            piece,
            tolerance_days,
        } => fail(
            "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
            Some(with_piece(
                payment_before_invoice_details(tolerance_days),
                &piece,
            )),
        ),
        GroupRefusal::HeldByPaymentBatch {
            piece,
            payment_batch_id,
        } => fail(
            "RECONCILIATION_SUPPLIER_PAYMENT_HOLD",
            Some(with_piece(
                serde_json::json!({
                    "reason": "other_invoice_in_payment_batch",
                    "paymentBatchId": payment_batch_id,
                }),
                &piece,
            )),
        ),
        GroupRefusal::SaleEntryMalformed {
            piece,
            sale_entry_id,
        } => fail(
            "INVOICE_SALE_ENTRY_MALFORMED",
            Some(with_piece(
                serde_json::json!({
                    "reason": "no_debit_line_on_sale_entry",
                    "saleEntryId": sale_entry_id,
                }),
                &piece,
            )),
        ),
        GroupRefusal::BankAccountNotConfigured => fail(
            "BANK_ACCOUNT_NOT_CONFIGURED",
            Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        ),
        GroupRefusal::BankAccountNotFound => fail("BANK_ACCOUNT_NOT_FOUND", None),
        GroupRefusal::BankAccountClosed => fail(
            "BANK_ACCOUNT_CLOSED",
            Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        ),
        GroupRefusal::SettlementAccountIsCreditCard => fail(
            "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD",
            Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        ),
        GroupRefusal::ClaimAccount {
            claim,
            role,
            account_id,
            account_number,
            bank_account_id,
            piece,
        } => {
            // D9 — les deux causes de `role: "counterparty"` : le compte de
            // tiers d'une facture égal à la banque (`bankAccountId` présent),
            // ou le compte de l'écart égal à un compte de tiers (`accountId` =
            // `differenceAccountId` envoyé, sans `bankAccountId`).
            let details = claim_account_refusal_details(
                account_id,
                account_number.as_deref(),
                claim,
                role,
                bank_account_id,
            );
            let details = match &piece {
                Some(piece) => with_piece(details, piece),
                None => details,
            };
            fail("SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT", Some(details))
        }
        GroupRefusal::DifferenceAccountIsBankLedger { .. } => {
            counterparty_is_bank_ledger_failed_proposal(bank_transaction_id)
        }
        GroupRefusal::DifferenceAccountInvalid { account_id } => fail(
            "ACCOUNT_NOT_FOUND",
            Some(serde_json::json!({ "missingAccountIds": [account_id] })),
        ),
        GroupRefusal::DifferenceAccountNotPostable {
            account_id,
            account_number,
        } => non_postable_failed_proposal(
            bank_transaction_id,
            vec![kesh_db::errors::NonPostableAccount {
                account_id,
                account_number,
            }],
        ),
        // Epic 37 — le compte choisi est tenu en devise : le code et les
        // `details` du refus HTTP du règlement unitaire
        // (`DbError::AccountInForeignCurrency`, `errors.rs`).
        GroupRefusal::DifferenceAccountInForeignCurrency {
            account_id,
            currency,
        } => FailedProposal {
            bank_transaction_id,
            error_code: "ACCOUNT_IN_FOREIGN_CURRENCY".to_string(),
            details: Some(serde_json::json!({ "accountId": account_id, "currency": currency })),
        },
        GroupRefusal::RoundingAccountNotConfigured => fail("ROUNDING_ACCOUNT_NOT_CONFIGURED", None),
        GroupRefusal::DunningFeeAccountNotConfigured { fees } => fail(
            "DUNNING_FEE_ACCOUNT_NOT_CONFIGURED",
            Some(serde_json::json!({ "fees": fixed(fees, 2) })),
        ),
        GroupRefusal::PeriodLocked {
            locked_through,
            attempted,
        } => period_locked_failed_proposal(bank_transaction_id, None, locked_through, attempted),
        GroupRefusal::LaterFiscalYearClosed {
            fiscal_year_id,
            fiscal_year_name,
        } => later_fiscal_year_closed_failed_proposal(
            bank_transaction_id,
            None,
            fiscal_year_id,
            &fiscal_year_name,
        ),
        GroupRefusal::FiscalYearInvalid { value_date } => fail(
            "FISCAL_YEAR_INVALID",
            Some(serde_json::json!({ "valueDate": value_date })),
        ),
        // Story 88-1b (AC-9) — un compte gelé : le constructeur des voies
        // unitaires, mêmes `details` que la réponse HTTP.
        GroupRefusal::AccountFrozen {
            account_id,
            account_number,
            level,
            frozen_through,
            attempted,
        } => account_frozen_failed_proposal(
            bank_transaction_id,
            account_id,
            &account_number,
            level,
            frozen_through,
            attempted,
        ),
        // Story 84-2 (AC-8) — un décompte de TVA déposé : le constructeur des
        // voies unitaires, mêmes `details` que la réponse HTTP.
        GroupRefusal::VatReturnFrozen {
            vat_return_id,
            period_start,
            period_end,
        } => vat_freeze_refusal(
            bank_transaction_id,
            DbError::VatReturnFrozen {
                vat_return_id,
                period_start,
                period_end,
            },
        ),
        GroupRefusal::VatPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            attempted,
        } => vat_freeze_refusal(
            bank_transaction_id,
            DbError::VatPeriodFiled {
                vat_return_id,
                period_start,
                period_end,
                attempted,
            },
        ),
        // Story 87-2a (AC-12) — les refus du transfert d'un membre en
        // contre-prestations reçues : mêmes codes et `details` que le
        // rapprochement unitaire (`vat_transfer_failed_proposal`).
        GroupRefusal::VatDeferredBalanceInconsistent {
            piece,
            vat_code_id,
            vat_code,
            tax_remaining,
            base_remaining,
            reason,
        } => fail(
            "VAT_DEFERRED_BALANCE_INCONSISTENT",
            Some(crate::errors::vat_deferred_balance_details(
                document_key(piece.document),
                piece.document.id(),
                vat_code_id,
                &vat_code,
                tax_remaining,
                base_remaining,
                reason,
            )),
        ),
        // Story 87-7c (AC-2) — la date de valeur précède la transition d'une
        // facture du groupe : mêmes `details` que la réponse HTTP.
        GroupRefusal::VatTransitionPostedForPiece {
            piece,
            journal_entry_ids,
            avant,
        } => fail(
            "VAT_TRANSITION_POSTED_FOR_PIECE",
            Some(crate::errors::vat_transition_posted_details(
                match piece.document {
                    GroupedDocument::Invoice(id) => PieceRef::Invoice(id),
                    GroupedDocument::SupplierInvoice(id) => PieceRef::SupplierInvoice(id),
                },
                &journal_entry_ids,
                Some(&avant),
            )),
        ),
        GroupRefusal::VatAccountNotConfigured { role } => vat_transfer_account_failed_proposal(
            bank_transaction_id,
            DbError::ConfigurationRequired(
                if role == "VatRecoverable" {
                    "default_vat_recoverable_account_id"
                } else {
                    "default_vat_payable_account_id"
                }
                .into(),
            ),
        ),
        GroupRefusal::VatAccountWrongType {
            account_id,
            account_number,
            setting,
            expected_type,
            actual_type,
            role,
        } => vat_transfer_account_failed_proposal(
            bank_transaction_id,
            DbError::DesignatedAccountsWrongType(
                kesh_db::errors::WrongTypeDesignatedAccounts::new([
                    kesh_db::errors::WrongTypeDesignatedAccount {
                        account_id,
                        account_number,
                        setting,
                        expected_type,
                        actual_type,
                        role,
                    },
                ]),
            ),
        ),
    }
}

/// Story 84-2 (AC-8) — le `failed[]` d'un refus de groupe pour un décompte de
/// TVA déposé, par [`vat_freeze_failed_proposal`] (le repli ne sert que si la
/// variante n'était pas un gel de TVA, ce que les deux appelants excluent).
fn vat_freeze_refusal(bank_transaction_id: i64, e: DbError) -> FailedProposal {
    vat_freeze_failed_proposal(bank_transaction_id, &e).unwrap_or_else(|| FailedProposal {
        bank_transaction_id,
        error_code: e.error_code().to_string(),
        details: None,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// La vue et l'annulation (M5)
// ─────────────────────────────────────────────────────────────────────────────

/// Une facture d'un groupe dans la vue (`groupedInvoices`) : montant soldé
/// brut, à quatre décimales.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupedInvoiceResponse {
    /// `invoice` ou `supplier_invoice`.
    pub kind: &'static str,
    pub id: i64,
    pub number: Option<String>,
    pub amount: String,
    /// Story 67-1a — la part encaissée au produit des frais de rappel, au
    /// centime (`"0.00"` sans frais et côté fournisseur).
    pub fee_amount: String,
}

/// Une pièce nommée (`cancelBlockedInvoice`, `cancelledInvoices[]`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupedPieceResponse {
    /// `invoice` ou `supplier_invoice`.
    pub kind: &'static str,
    pub id: i64,
    pub number: Option<String>,
}

impl GroupedPieceResponse {
    fn from_piece(piece: &GroupedPiece) -> Self {
        Self {
            kind: piece.document.family().code(),
            id: piece.document.id(),
            number: piece.number.clone(),
        }
    }

    /// Une facture d'un groupe défait (`cancelledInvoices[]`).
    pub(super) fn from_view(v: grouped_settlements::GroupedViewInvoice) -> Self {
        Self {
            kind: v.kind.code(),
            id: v.id,
            number: v.number,
        }
    }
}

/// Un compte nommé (`differenceAccount`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountRef {
    pub id: i64,
    pub number: String,
    pub name: String,
}

/// Les champs de groupe de `GET /reconciliation/transactions/{id}`.
pub(super) struct GroupViewFields {
    pub grouped_invoices: Vec<GroupedInvoiceResponse>,
    pub gap: Option<String>,
    pub difference_account: Option<AccountRef>,
    pub cancel_blocked_invoice: Option<GroupedPieceResponse>,
}

/// Les champs de groupe de la vue, **chacun à sa source** (M5) :
/// - `groupedInvoices` ← `view.grouped_invoices` (dépôt) ;
/// - `gap` ← **recalculé** par `group_difference(montant, <apports bruts des
///   factures du groupe>, Decimal::MAX).gap`, sur les montants du règlement —
///   jamais sur les réglages, qui ont pu changer depuis ;
/// - `differenceAccount` ← `view.grouped_difference_account_id` (relu par le
///   dépôt sur la ligne d'écart), numéro et nom lus du compte, société de la
///   requête ;
/// - `cancelBlockedInvoice` ← `view.cancel_blocked_invoice`.
///
/// Hors groupe : liste vide et `null` partout.
pub(super) async fn group_view_fields(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    view: &kesh_db::repositories::reconciliation_cancel::ReconciliationView,
) -> Result<GroupViewFields, AppError> {
    use kesh_db::repositories::reconciliation_cancel::ReconciliationKind;
    let cancel_blocked_invoice = view
        .cancel_blocked_invoice
        .as_ref()
        .map(GroupedPieceResponse::from_piece);
    if !matches!(
        view.kind,
        Some(ReconciliationKind::GroupedSettlement { .. })
    ) {
        return Ok(GroupViewFields {
            grouped_invoices: Vec::new(),
            gap: None,
            difference_account: None,
            cancel_blocked_invoice,
        });
    }
    let amounts: Vec<Decimal> = view.grouped_invoices.iter().map(|i| i.amount).collect();
    // Story 67-1a : l'écart se décompose sur le montant NET des frais de rappel
    // encaissés par le groupe (la même règle qu'à l'écriture et que
    // `difference_account_of`) ; sinon il contiendrait les frais.
    let fees: Decimal = view.grouped_invoices.iter().map(|i| i.fee_amount).sum();
    let net = if view.bank_transaction.amount < Decimal::ZERO {
        view.bank_transaction.amount + fees
    } else {
        view.bank_transaction.amount - fees
    };
    let gap = grouped_settlements::group_difference(net, &amounts, Decimal::MAX)
        .map(|d| fixed(d.gap, 2))
        .ok();
    let difference_account = match view.grouped_difference_account_id {
        Some(id) => kesh_db::repositories::accounts::find_by_id_in_company(pool, id, company_id)
            .await?
            .map(|a| AccountRef {
                id: a.id,
                number: a.number,
                name: a.name,
            }),
        None => None,
    };
    Ok(GroupViewFields {
        grouped_invoices: view
            .grouped_invoices
            .iter()
            .map(|i| GroupedInvoiceResponse {
                kind: i.kind.code(),
                id: i.id,
                number: i.number.clone(),
                amount: fixed(i.amount, 4),
                fee_amount: fixed(i.fee_amount, 2),
            })
            .collect(),
        gap,
        difference_account,
        cancel_blocked_invoice,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// La recherche des candidates
// ─────────────────────────────────────────────────────────────────────────────

/// Le nombre de candidates rendues par défaut.
pub const DEFAULT_GROUP_CANDIDATES_LIMIT: usize = 50;

/// Le nombre de candidates rendues au plus (`limit` au-delà est ramené ici).
pub const MAX_GROUP_CANDIDATES_LIMIT: usize = 100;

/// Le nombre d'identifiants que `exclude` admet au plus.
pub const MAX_GROUP_CANDIDATES_EXCLUDE: usize = 50;

/// Un montant à `dp` décimales exactement, demi arrondi en s'éloignant de zéro
/// (`"500.01"`, `"500.0050"`), un zéro négatif écrit sans signe.
pub(crate) fn fixed(amount: Decimal, dp: u32) -> String {
    let mut d = amount.round_dp_with_strategy(dp, RoundingStrategy::MidpointAwayFromZero);
    if d.is_zero() {
        d = Decimal::ZERO;
    }
    d.rescale(dp);
    d.to_string()
}

/// Les paramètres de `GET …/group-candidates`.
#[derive(Debug, Deserialize)]
pub struct GroupCandidatesParams {
    /// Le terme de recherche (taillé) ; absent ou vide : aucun filtre.
    pub q: Option<String>,
    /// Le nombre de candidates rendues : 50 par défaut, ramené à 100 au plus ;
    /// une valeur `≤ 0` vaut le défaut (patron de `get_proposals`).
    pub limit: Option<i64>,
    /// Les factures à retirer, `12,15` ; 50 identifiants au plus, chacun `> 0`.
    pub exclude: Option<String>,
}

/// Une facture candidate, telle que l'API la rend (`kind` en snake_case).
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GroupCandidateResponse {
    #[serde(rename_all = "camelCase")]
    Invoice {
        id: i64,
        number: Option<String>,
        contact_name: String,
        date: NaiveDate,
        due_date: Option<NaiveDate>,
        /// Le TTC, au centime.
        total_ttc: String,
        /// Le reste dû au centime (affichage).
        amount_due: String,
        /// Le reste dû brut, à quatre décimales (calcul de l'écart).
        amount_due_raw: String,
        /// Story 67-1a — les frais de rappel non encaissés, au centime (`"0.00"`
        /// sans rappel) : la part d'un excédent du groupe qui irait au produit des
        /// frais de cette facture.
        unpaid_reminder_fees: String,
        /// Story 116-2a (#223) — les champs de bail de `ReconciliationCandidate`,
        /// de même sens ; `null` hors bail.
        lease_kind: Option<LeaseKind>,
        lease_period_start: Option<NaiveDate>,
        lease_period_end: Option<NaiveDate>,
        lease_abandoned_count: Option<i64>,
    },
    #[serde(rename_all = "camelCase")]
    SupplierInvoice {
        id: i64,
        internal_number: Option<String>,
        supplier_invoice_number: Option<String>,
        contact_name: String,
        date: NaiveDate,
        due_date: Option<NaiveDate>,
        payment_reference: Option<String>,
        /// Le TTC au centime.
        amount_due: String,
        /// Le TTC brut, à quatre décimales.
        amount_due_raw: String,
    },
}

impl GroupCandidateResponse {
    fn from_candidate(
        family: CandidateFamily,
        c: GroupCandidate,
        abandoned_by_lease: &HashMap<i64, i64>,
    ) -> Self {
        let amount_due = fixed(amount_due_to_centime(c.amount_due), 2);
        let amount_due_raw = fixed(c.amount_due, 4);
        match family {
            CandidateFamily::Client => Self::Invoice {
                id: c.id,
                number: c.invoice_number,
                contact_name: c.contact_name,
                date: c.date,
                due_date: c.due_date,
                total_ttc: fixed(amount_due_to_centime(c.total_ttc), 2),
                amount_due,
                amount_due_raw,
                unpaid_reminder_fees: fixed(c.unpaid_reminder_fees, 2),
                lease_kind: c.lease_kind,
                lease_period_start: c.lease_period_start,
                lease_period_end: c.lease_period_end,
                lease_abandoned_count: lease_abandoned_count(
                    c.lease_kind,
                    c.lease_id,
                    abandoned_by_lease,
                ),
            },
            CandidateFamily::Supplier => Self::SupplierInvoice {
                id: c.id,
                internal_number: c.internal_number,
                supplier_invoice_number: c.supplier_invoice_number,
                contact_name: c.contact_name,
                date: c.date,
                due_date: c.due_date,
                payment_reference: c.payment_reference,
                amount_due,
                amount_due_raw,
            },
        }
    }
}

/// La famille cherchée : `client` pour un crédit, `supplier` pour un débit.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GroupDirection {
    Client,
    Supplier,
}

/// Réponse de `GET …/group-candidates`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupCandidatesResponse {
    /// `null` pour un montant nul ou une transaction hors CHF : la liste est
    /// alors vide.
    pub direction: Option<GroupDirection>,
    /// Le montant de la transaction, **signé**, à deux décimales.
    pub transaction_amount: String,
    /// Le plafond de l'écart de la société, à deux décimales (le réglage
    /// `group_settlement_max_difference`, 5.00 par défaut).
    pub max_difference: String,
    pub candidates: Vec<GroupCandidateResponse>,
    /// Vrai si la troncature à `limit` a coupé, ou si le plafond de lecture
    /// (`GROUP_CANDIDATES_SCAN_LIMIT`) a été dépassé.
    pub has_more: bool,
    /// Pour un **débit** seulement : la facture qui retient son montant exact
    /// dans un lot de paiement `generated` de ce compte (revue P3, P3-4,
    /// C-e432-20). La liste est alors vide — tout groupe serait refusé en
    /// `RECONCILIATION_SUPPLIER_PAYMENT_HOLD` ; `null` sinon.
    pub held_by_payment_batch: Option<HeldByPaymentBatch>,
}

/// La retenue d'un débit par un lot de paiement (`heldByPaymentBatch`).
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HeldByPaymentBatch {
    pub supplier_invoice_id: i64,
    pub payment_batch_id: i64,
}

/// Le nombre de candidates rendues pour `limit` : absent ou `≤ 0` → 50,
/// au-delà de 100 → 100 (patron de `get_proposals`).
fn effective_limit(limit: Option<i64>) -> usize {
    limit
        .filter(|&l| l > 0)
        .map(|l| usize::try_from(l).unwrap_or(usize::MAX))
        .map(|l| l.min(MAX_GROUP_CANDIDATES_LIMIT))
        .unwrap_or(DEFAULT_GROUP_CANDIDATES_LIMIT)
}

/// `exclude=12,15` → les identifiants ; vide ou absent → aucun.
fn parse_exclude(raw: Option<&str>) -> Result<Vec<i64>, AppError> {
    let Some(raw) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Vec::new());
    };
    let ids = raw
        .split(',')
        .map(|part| {
            part.trim()
                .parse::<i64>()
                .ok()
                .filter(|id| *id > 0)
                .ok_or_else(|| {
                    AppError::Validation(
                        "exclude : identifiants de factures strictement positifs, séparés par des virgules"
                            .into(),
                    )
                })
        })
        .collect::<Result<Vec<i64>, AppError>>()?;
    if ids.len() > MAX_GROUP_CANDIDATES_EXCLUDE {
        return Err(AppError::Validation(format!(
            "exclude : {MAX_GROUP_CANDIDATES_EXCLUDE} identifiants au plus"
        )));
    }
    Ok(ids)
}

/// La famille et la fenêtre de dates d'une transaction, ou `None` si aucune
/// facture ne peut la régler : montant nul, ou devise autre que CHF (la règle
/// de `transaction_can_be_linked_to_entry` et de la proposition).
///
/// Un **débit** cherche des factures fournisseur (D4), que le type
/// `supplier_invoice_group` règle.
fn family_of(t: &BankTransaction) -> Option<(CandidateFamily, InvoiceDateWindow)> {
    if t.currency != "CHF" {
        return None;
    }
    if t.amount > Decimal::ZERO {
        Some((
            CandidateFamily::Client,
            InvoiceDateWindow::for_transaction(t),
        ))
    } else if t.amount < Decimal::ZERO {
        Some((
            CandidateFamily::Supplier,
            InvoiceDateWindow::for_supplier_transaction(t),
        ))
    } else {
        None
    }
}

/// `GET /api/v1/reconciliation/transactions/{id}/group-candidates` — les
/// factures qu'une transaction peut régler ensemble (Comptable+, lecture,
/// clés d'API en lecture admises ; Story 43-2, AC5).
///
/// Ordre des refus, celui de `get_link_candidates` à un point près : `404
/// NOT_FOUND` (transaction inexistante ou d'une autre société) → pré-vol
/// (`link_preflight` : compte archivé, `409 BANK_ACCOUNT_CLOSED`, `412
/// BANK_ACCOUNT_NOT_CONFIGURED`) → compte de prestataire, `409
/// BANK_ACCOUNT_IS_PROVIDER` (Story 74-1, #1468, D5 — là où
/// `get_link_candidates` rend une liste vide) → `404
/// RECONCILIATION_TRANSACTION_NOT_PENDING` (rapprochée). Une transaction **rejetée** est servie, comme par la route
/// sœur. Un montant nul ou une devise autre que CHF rend `200`,
/// `direction: null` et une liste vide.
///
/// Crédit → factures clients, débit → factures fournisseur, **tous tiers** ;
/// critères et recherche : `kesh_db::repositories::reconciliation_group_candidates`.
/// Au plus `GROUP_CANDIDATES_SCAN_LIMIT` factures sont lues (date puis
/// identifiant), triées ici par l'ordre d'imputation, puis tronquées à
/// `limit`.
pub async fn get_group_candidates(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Query(params): Query<GroupCandidatesParams>,
) -> Result<Json<GroupCandidatesResponse>, AppError> {
    let exclude = parse_exclude(params.exclude.as_deref())?;
    let limit = effective_limit(params.limit);
    let company_id = current_user.company_id;
    let bank_account_id = bank_account_of_transaction(&state.pool, company_id, id).await?;
    // Story 74-1 (#1468, D5) — compte de prestataire : `409
    // BANK_ACCOUNT_IS_PROVIDER`, avant la lecture de la transaction (donc avant
    // « déjà rapprochée »).
    let preflight = link_preflight(&state.pool, company_id, bank_account_id).await?;
    preflight.refuse_provider(bank_account_id)?;
    let t = kesh_db::repositories::reconciliation::find_pending_by_id_for_account(
        &state.pool,
        company_id,
        bank_account_id,
        id,
    )
    .await?
    .ok_or(AppError::Database(kesh_db::errors::DbError::NotFound))?;
    if kesh_db::repositories::bank_imports::is_reconciled(t.status.as_str(), t.matched_entry_id) {
        return Err(AppError::ReconciliationTransactionNotPending {
            bank_transaction_id: id,
        });
    }
    let max_difference =
        company_invoice_settings::group_settlement_max_difference(&state.pool, company_id).await?;
    let mut response = GroupCandidatesResponse {
        direction: None,
        transaction_amount: fixed(t.amount, 2),
        max_difference: fixed(max_difference, 2),
        candidates: Vec::new(),
        has_more: false,
        held_by_payment_batch: None,
    };
    let Some((family, window)) = family_of(&t) else {
        return Ok(Json(response));
    };
    // Story 111-9 (#1033) — une carte de crédit ne règle aucune facture client :
    // la liste n'offre jamais ce que l'acceptation refuserait
    // (`SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`) ; réponse vide, sans erreur.
    if family == CandidateFamily::Client && preflight.is_credit_card {
        response.direction = Some(GroupDirection::Client);
        return Ok(Json(response));
    }
    if family == CandidateFamily::Supplier {
        // La garde (d) du règlement fournisseur, par la **même** fonction
        // (C-e432-20) : la liste n'offre jamais ce que le `POST` refuserait
        // (AC5). Lecture ordinaire, comme la proposition (C-30-1-39).
        if let Some(held) =
            kesh_db::repositories::reconciliation::find_open_supplier_invoice_in_account_batch(
                &state.pool,
                company_id,
                bank_account_id,
                t.amount.abs(),
            )
            .await?
        {
            response.direction = Some(GroupDirection::Supplier);
            response.held_by_payment_batch = Some(HeldByPaymentBatch {
                supplier_invoice_id: held.supplier_invoice_id,
                payment_batch_id: held.payment_batch_id,
            });
            return Ok(Json(response));
        }
    }
    let found = find_group_candidates(
        &state.pool,
        GroupCandidatesQuery {
            company_id,
            family,
            window,
            q: params.q.as_deref(),
            exclude: &exclude,
        },
    )
    .await?;
    let mut candidates = found.candidates;
    candidates.sort_by(imputation_order);
    let truncated = candidates.len() > limit;
    candidates.truncate(limit);
    response.direction = Some(match family {
        CandidateFamily::Client => GroupDirection::Client,
        CandidateFamily::Supplier => GroupDirection::Supplier,
    });
    response.has_more = truncated || found.scan_limit_reached;
    // Story 116-2a (AC-10) — le rappel des abandons, pour les baux des loyers rendus.
    let lease_ids: Vec<i64> = candidates
        .iter()
        .filter(|c| c.lease_kind == Some(LeaseKind::Rent))
        .filter_map(|c| c.lease_id)
        .collect();
    let abandoned_by_lease = if lease_ids.is_empty() {
        HashMap::new()
    } else {
        let mut conn = state
            .pool
            .acquire()
            .await
            .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
        kesh_db::repositories::reconciliation::count_abandoned_rents_by_lease(
            &mut conn,
            company_id,
            &lease_ids,
            state.horloge.aujourd_hui(),
        )
        .await?
    };
    response.candidates = candidates
        .into_iter()
        .map(|c| GroupCandidateResponse::from_candidate(family, c, &abandoned_by_lease))
        .collect();
    Ok(Json(response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn fixed_writes_the_requested_scale() {
        assert_eq!(fixed(dec!(500.005), 2), "500.01");
        assert_eq!(fixed(dec!(-500.005), 2), "-500.01");
        assert_eq!(fixed(dec!(10.005), 4), "10.0050");
        assert_eq!(fixed(dec!(5), 2), "5.00");
        assert_eq!(fixed(dec!(-0.00), 2), "0.00");
        assert_eq!(fixed(dec!(5.0000), 2), "5.00");
    }

    /// AC2, D2 (L3) — une erreur de base d'un groupe se classe comme dans
    /// l'unitaire : un refus de lettrage exclu par construction et un
    /// `Invariant` en `INTERNAL_ERROR` sans détail, une erreur SQL en
    /// `DATABASE_ERROR` au `details.message` fixe, sans le texte de l'erreur
    /// (Story 108-1, #936) — jamais une `AppError`.
    #[test]
    fn a_database_error_is_classified_like_the_unit_settlement() {
        let lettered = group_error_to_failed_proposal(
            7,
            DbError::LetteringLineAlreadyLettered { code: "L-3".into() },
        );
        assert_eq!(lettered.bank_transaction_id, 7);
        assert_eq!(lettered.error_code, "INTERNAL_ERROR");
        assert!(lettered.details.is_none());
        let invariant =
            group_error_to_failed_proposal(7, DbError::Invariant("reste dû > 0".into()));
        assert_eq!(invariant.error_code, "INTERNAL_ERROR");
        let sql = group_error_to_failed_proposal(7, DbError::Sqlx(sqlx::Error::PoolTimedOut));
        assert_eq!(sql.error_code, "DATABASE_ERROR");
        assert_eq!(
            sql.details,
            Some(serde_json::json!({
                "message": "erreur de base de données, détail au journal du serveur"
            })),
        );
        for err in crate::routes::reconciliation::database_error_tests::erreurs_internes() {
            let f = group_error_to_failed_proposal(7, err);
            crate::routes::reconciliation::database_error_tests::assert_panne_sans_fuite(&f, 7);
        }
    }

    /// D2 (mutation a) — la conclusion d'un geste groupé rend une `DbError`
    /// dans `failed[]`, jamais une panique ni une erreur du lot ; un refus
    /// aussi, avec le sens de la famille.
    #[test]
    fn the_conclusion_keeps_errors_in_the_proposal() {
        let g = GroupGesture {
            company_id: 1,
            bank_account_id: 2,
            bank_transaction_id: 41,
            difference_account_id: None,
            batch_size: 1,
            acteur: Acteur {
                user_id: 1,
                api_key_id: None,
            },
            aujourd_hui: NaiveDate::from_ymd_opt(2026, 11, 17).unwrap(),
        };
        let failed = conclude(
            g,
            SettlementDirection::Credit,
            Err(DbError::Sqlx(sqlx::Error::PoolTimedOut)),
        )
        .expect_err("une erreur de base est un refus de la proposition");
        assert_eq!(failed.bank_transaction_id, 41);
        assert_eq!(failed.error_code, "DATABASE_ERROR");
        let refused = conclude(
            g,
            SettlementDirection::Credit,
            Ok(Err(GroupRefusal::WrongDirection { amount: dec!(-5) })),
        )
        .expect_err("refus");
        assert_eq!(refused.error_code, "RECONCILIATION_TRANSACTION_NOT_CREDIT");
        assert_eq!(refused.details.unwrap()["reason"], "debit_transaction");
    }

    /// Le nombre de variantes de [`GroupRefusal`], tenu par [`rang`] : un bras
    /// neuf prend le rang `RANGS`, puis `RANGS` grandit d'un.
    // Story 84-2 (AC-8) : 28 → 30, les deux gels d'un décompte de TVA déposé.
    // Story 87-2a (AC-12) : 30 → 33, les trois refus du transfert.
    // Story 111-9 : 33 → 34, le refus d'une carte de crédit (rang 33 à la
    // reprise de la v0.29.0, après les trois de l'Epic 87).
    // Story 87-7c : 34 → 35, la date d'avant la transition.
    const RANGS: usize = 35;

    /// Le rang d'une variante — `match` exhaustif **sans joker** (revue P2,
    /// P2-2) : une variante neuve de [`GroupRefusal`] fait échouer la
    /// **compilation** de ce module jusqu'à ce qu'elle reçoive son rang, puis
    /// le test en table jusqu'à ce qu'elle y ait sa ligne. ⚠️ Angle mort
    /// assumé (C-e432-18) : rien ne force [`RANGS`] à grandir ni les rangs à
    /// être uniques — un bras neuf au rang `RANGS`, `RANGS` laissé tel quel et
    /// sans ligne de table, laisse passer le test.
    fn rang(r: &GroupRefusal) -> usize {
        match r {
            GroupRefusal::TooFew { .. } => 0,
            GroupRefusal::TooMany { .. } => 1,
            GroupRefusal::Duplicate { .. } => 2,
            GroupRefusal::TransactionNotFound => 3,
            GroupRefusal::TransactionNotPending => 4,
            GroupRefusal::WrongDirection { .. } => 5,
            GroupRefusal::CurrencyMismatch { .. } => 6,
            GroupRefusal::InvoiceNotFound { .. } => 7,
            GroupRefusal::InvoiceNotEligible { .. } => 8,
            GroupRefusal::HeldByPaymentBatch { .. } => 9,
            GroupRefusal::SaleEntryMalformed { .. } => 10,
            GroupRefusal::BankAccountNotConfigured => 11,
            GroupRefusal::BankAccountNotFound => 12,
            GroupRefusal::BankAccountClosed => 13,
            GroupRefusal::ClaimAccount { .. } => 14,
            GroupRefusal::PaymentBeforeInvoiceDate { .. } => 15,
            GroupRefusal::DifferenceTooLarge { .. } => 16,
            GroupRefusal::DifferenceAccountRequired { .. } => 17,
            GroupRefusal::DifferenceAccountIsBankLedger { .. } => 18,
            GroupRefusal::DifferenceAccountInvalid { .. } => 19,
            GroupRefusal::DifferenceAccountNotPostable { .. } => 20,
            GroupRefusal::RoundingAccountNotConfigured => 21,
            GroupRefusal::PeriodLocked { .. } => 22,
            GroupRefusal::LaterFiscalYearClosed { .. } => 23,
            GroupRefusal::FiscalYearInvalid { .. } => 24,
            GroupRefusal::DifferenceAccountInForeignCurrency { .. } => 25,
            GroupRefusal::DunningFeeAccountNotConfigured { .. } => 26,
            // Story 88-1b (AC-9) ; 27 à la reprise de `main` (Story 67-1a prend 26).
            GroupRefusal::AccountFrozen { .. } => 27,
            // Story 84-2 (AC-8).
            GroupRefusal::VatReturnFrozen { .. } => 28,
            GroupRefusal::VatPeriodFiled { .. } => 29,
            // Story 87-2a (AC-12).
            GroupRefusal::VatDeferredBalanceInconsistent { .. } => 30,
            GroupRefusal::VatAccountNotConfigured { .. } => 31,
            GroupRefusal::VatAccountWrongType { .. } => 32,
            // Story 111-9 (#1033).
            GroupRefusal::SettlementAccountIsCreditCard => 33,
            // Story 87-7c (AC-2).
            GroupRefusal::VatTransitionPostedForPiece { .. } => 34,
        }
    }

    /// D2, M8 (revue P1, A2/B4) — **chaque** variante de [`GroupRefusal`] :
    /// son code et ses `details` exacts. Toute variante a sa ligne : [`rang`]
    /// les énumère toutes (sa compilation l'impose), et le test exige une ligne
    /// par rang.
    #[test]
    fn every_refusal_has_its_code_and_details() {
        use grouped_settlements::IneligibleReason;
        use kesh_db::errors::{ClaimSide, SettlementAccountRole};
        use kesh_db::repositories::vat_mode_transitions::AvantTransition;
        use serde_json::{Value, json};
        let date = |d: u32| NaiveDate::from_ymd_opt(2026, 11, d).unwrap();
        let client = GroupedPiece {
            document: GroupedDocument::Invoice(12),
            number: Some("F-12".into()),
        };
        let fournisseur = GroupedPiece {
            document: GroupedDocument::SupplierInvoice(9),
            number: None,
        };
        let cas: Vec<(GroupRefusal, &str, Option<Value>)> = vec![
            (
                GroupRefusal::TooFew { count: 1 },
                "RECONCILIATION_GROUP_INVALID",
                Some(json!({ "reason": "too_few", "count": 1 })),
            ),
            (
                GroupRefusal::TooMany { count: 51 },
                "RECONCILIATION_GROUP_INVALID",
                Some(json!({ "reason": "too_many", "count": 51 })),
            ),
            (
                GroupRefusal::Duplicate {
                    document: GroupedDocument::SupplierInvoice(9),
                },
                "RECONCILIATION_GROUP_INVALID",
                Some(json!({ "reason": "duplicate", "supplierInvoiceId": 9 })),
            ),
            (
                GroupRefusal::TransactionNotFound,
                "BANK_TRANSACTION_NOT_FOUND",
                None,
            ),
            (
                GroupRefusal::TransactionNotPending,
                "RECONCILIATION_ALREADY_RECONCILED",
                None,
            ),
            (
                GroupRefusal::WrongDirection { amount: dec!(-5) },
                "RECONCILIATION_TRANSACTION_NOT_CREDIT",
                Some(json!({ "reason": "debit_transaction", "transactionAmount": dec!(-5) })),
            ),
            (
                GroupRefusal::CurrencyMismatch {
                    currency: "EUR".into(),
                },
                "RECONCILIATION_CURRENCY_MISMATCH",
                Some(json!({ "transactionCurrency": "EUR", "expected": "CHF" })),
            ),
            (
                GroupRefusal::InvoiceNotFound {
                    document: GroupedDocument::Invoice(12),
                },
                "INVOICE_NOT_FOUND",
                Some(json!({ "invoiceId": 12 })),
            ),
            (
                GroupRefusal::InvoiceNotFound {
                    document: GroupedDocument::SupplierInvoice(9),
                },
                "SUPPLIER_INVOICE_NOT_FOUND",
                Some(json!({ "supplierInvoiceId": 9 })),
            ),
            (
                GroupRefusal::InvoiceNotEligible {
                    piece: client.clone(),
                    reason: IneligibleReason::NotValidated,
                },
                "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
                Some(json!({ "reason": "invoice_not_validated", "invoiceId": 12,
                             "invoiceNumber": "F-12" })),
            ),
            (
                GroupRefusal::InvoiceNotEligible {
                    piece: client.clone(),
                    reason: IneligibleReason::JournalEntryNotSet,
                },
                "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
                Some(
                    json!({ "reason": "invoice_journal_entry_not_set", "invoiceId": 12,
                             "invoiceNumber": "F-12" }),
                ),
            ),
            (
                GroupRefusal::InvoiceNotEligible {
                    piece: fournisseur.clone(),
                    reason: IneligibleReason::SupplierInPaymentBatch,
                },
                "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
                Some(json!({ "reason": "supplier_invoice_in_payment_batch",
                             "supplierInvoiceId": 9, "invoiceNumber": null })),
            ),
            (
                GroupRefusal::HeldByPaymentBatch {
                    piece: fournisseur.clone(),
                    payment_batch_id: Some(4),
                },
                "RECONCILIATION_SUPPLIER_PAYMENT_HOLD",
                Some(
                    json!({ "reason": "other_invoice_in_payment_batch", "paymentBatchId": 4,
                             "supplierInvoiceId": 9, "invoiceNumber": null }),
                ),
            ),
            (
                GroupRefusal::SaleEntryMalformed {
                    piece: client.clone(),
                    sale_entry_id: 77,
                },
                "INVOICE_SALE_ENTRY_MALFORMED",
                Some(
                    json!({ "reason": "no_debit_line_on_sale_entry", "saleEntryId": 77,
                             "invoiceId": 12, "invoiceNumber": "F-12" }),
                ),
            ),
            (
                GroupRefusal::BankAccountNotConfigured,
                "BANK_ACCOUNT_NOT_CONFIGURED",
                Some(json!({ "bankAccountId": 2 })),
            ),
            (
                GroupRefusal::BankAccountNotFound,
                "BANK_ACCOUNT_NOT_FOUND",
                None,
            ),
            (
                GroupRefusal::BankAccountClosed,
                "BANK_ACCOUNT_CLOSED",
                Some(json!({ "bankAccountId": 2 })),
            ),
            (
                GroupRefusal::SettlementAccountIsCreditCard,
                "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD",
                Some(json!({ "bankAccountId": 2 })),
            ),
            (
                GroupRefusal::ClaimAccount {
                    claim: ClaimSide::Receivable,
                    role: SettlementAccountRole::Rounding,
                    account_id: 31,
                    account_number: Some("1100".into()),
                    bank_account_id: None,
                    piece: None,
                },
                "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
                Some(json!({ "accountId": 31, "accountNumber": "1100",
                             "claim": ClaimSide::Receivable.as_str(),
                             "role": SettlementAccountRole::Rounding.as_str() })),
            ),
            (
                GroupRefusal::ClaimAccount {
                    claim: ClaimSide::Receivable,
                    role: SettlementAccountRole::Counterparty,
                    account_id: 31,
                    account_number: Some("1100".into()),
                    bank_account_id: Some(2),
                    piece: Some(client.clone()),
                },
                "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
                Some(json!({ "accountId": 31, "accountNumber": "1100",
                             "claim": ClaimSide::Receivable.as_str(),
                             "role": SettlementAccountRole::Counterparty.as_str(),
                             "bankAccountId": 2, "invoiceId": 12, "invoiceNumber": "F-12" })),
            ),
            (
                GroupRefusal::PaymentBeforeInvoiceDate {
                    piece: client.clone(),
                    tolerance_days: 1,
                },
                "RECONCILIATION_INVOICE_NOT_ELIGIBLE",
                Some(
                    json!({ "reason": "payment_date_before_invoice_date", "tolerance_days": 1,
                             "invoiceId": 12, "invoiceNumber": "F-12" }),
                ),
            ),
            (
                GroupRefusal::DifferenceTooLarge {
                    transaction_amount: dec!(801.01),
                    sum_applied: dec!(800.0000),
                    gap: dec!(1.01),
                    max_difference: dec!(1.0000),
                },
                "RECONCILIATION_GROUP_DIFFERENCE_TOO_LARGE",
                Some(
                    json!({ "transactionAmount": "801.01", "sumApplied": "800.0000",
                             "gap": "1.01", "maxDifference": "1.00" }),
                ),
            ),
            (
                GroupRefusal::DifferenceAccountRequired { gap: dec!(-0.4) },
                "RECONCILIATION_GROUP_INVALID",
                Some(json!({ "reason": "difference_account_required", "gap": "-0.40" })),
            ),
            (
                GroupRefusal::DifferenceAccountIsBankLedger { account_id: 5 },
                "VALIDATION_ERROR",
                Some(json!({ "reason": "counterparty_equals_bank_ledger" })),
            ),
            (
                GroupRefusal::DifferenceAccountInvalid { account_id: 5 },
                "ACCOUNT_NOT_FOUND",
                Some(json!({ "missingAccountIds": [5] })),
            ),
            (
                GroupRefusal::DifferenceAccountNotPostable {
                    account_id: 5,
                    account_number: "69".into(),
                },
                "ACCOUNT_NOT_POSTABLE",
                Some(json!({ "rejected": [{ "accountId": 5, "accountNumber": "69" }] })),
            ),
            (
                GroupRefusal::DifferenceAccountInForeignCurrency {
                    account_id: 5,
                    currency: "EUR".into(),
                },
                "ACCOUNT_IN_FOREIGN_CURRENCY",
                Some(json!({ "accountId": 5, "currency": "EUR" })),
            ),
            (
                GroupRefusal::RoundingAccountNotConfigured,
                "ROUNDING_ACCOUNT_NOT_CONFIGURED",
                None,
            ),
            (
                GroupRefusal::DunningFeeAccountNotConfigured { fees: dec!(20) },
                "DUNNING_FEE_ACCOUNT_NOT_CONFIGURED",
                Some(json!({ "fees": "20.00" })),
            ),
            (
                GroupRefusal::PeriodLocked {
                    locked_through: date(10),
                    attempted: date(5),
                },
                "PERIOD_LOCKED",
                Some(json!({ "lockedThrough": "2026-11-10", "attempted": "2026-11-05" })),
            ),
            (
                GroupRefusal::LaterFiscalYearClosed {
                    fiscal_year_id: 3,
                    fiscal_year_name: "2027".into(),
                },
                "LATER_FISCAL_YEAR_CLOSED",
                Some(json!({ "fiscalYearId": 3, "fiscalYearName": "2027" })),
            ),
            (
                GroupRefusal::FiscalYearInvalid {
                    value_date: date(5),
                },
                "FISCAL_YEAR_INVALID",
                Some(json!({ "valueDate": "2026-11-05" })),
            ),
            // Story 88-1b (AC-9) — le compte gelé, `details` de la réponse HTTP.
            (
                GroupRefusal::AccountFrozen {
                    account_id: 5,
                    account_number: "1020".into(),
                    level: kesh_core::accounting::freezes::FreezeLevel::Full,
                    frozen_through: date(10),
                    attempted: date(5),
                },
                "ACCOUNT_FROZEN",
                Some(json!({
                    "accountId": 5,
                    "accountNumber": "1020",
                    "level": "full",
                    "frozenThrough": "2026-11-10",
                    "attempted": "2026-11-05",
                })),
            ),
            // Story 84-2 (AC-8) — les deux gels d'un décompte de TVA déposé.
            (
                GroupRefusal::VatReturnFrozen {
                    vat_return_id: 8,
                    period_start: date(1),
                    period_end: date(30),
                },
                "VAT_RETURN_FROZEN",
                Some(json!({
                    "vatReturnId": 8,
                    "periodStart": "2026-11-01",
                    "periodEnd": "2026-11-30",
                })),
            ),
            (
                GroupRefusal::VatPeriodFiled {
                    vat_return_id: 8,
                    period_start: date(1),
                    period_end: date(30),
                    attempted: date(5),
                },
                "VAT_PERIOD_FILED",
                Some(json!({
                    "vatReturnId": 8,
                    "periodStart": "2026-11-01",
                    "periodEnd": "2026-11-30",
                    "attempted": "2026-11-05",
                })),
            ),
            // Story 87-2a (AC-12) — les trois refus du transfert d'un membre.
            (
                GroupRefusal::VatDeferredBalanceInconsistent {
                    piece: client.clone(),
                    vat_code_id: 4,
                    vat_code: "VN".into(),
                    tax_remaining: dec!(0.10),
                    base_remaining: dec!(0),
                    reason: "tax_without_base",
                },
                "VAT_DEFERRED_BALANCE_INCONSISTENT",
                Some(json!({
                    "invoiceId": 12,
                    "vatCodeId": 4,
                    "vatCode": "VN",
                    "taxRemaining": "0.10",
                    "baseRemaining": "0",
                    "reason": "tax_without_base",
                })),
            ),
            // Story 87-7c (AC-2) — la date d'avant la transition, deux familles.
            (
                GroupRefusal::VatTransitionPostedForPiece {
                    piece: client.clone(),
                    journal_entry_ids: vec![77],
                    avant: AvantTransition {
                        piece_label: "F-12".into(),
                        not_before: date(5),
                    },
                },
                "VAT_TRANSITION_POSTED_FOR_PIECE",
                Some(json!({
                    "pieceKind": "invoice",
                    "pieceId": 12,
                    "pieceLabel": "F-12",
                    "journalEntryIds": [77],
                    "notBefore": "2026-11-05",
                })),
            ),
            (
                GroupRefusal::VatTransitionPostedForPiece {
                    piece: fournisseur.clone(),
                    journal_entry_ids: vec![78],
                    avant: AvantTransition {
                        piece_label: "FF-2026-009".into(),
                        not_before: date(5),
                    },
                },
                "VAT_TRANSITION_POSTED_FOR_PIECE",
                Some(json!({
                    "pieceKind": "supplierInvoice",
                    "pieceId": 9,
                    "pieceLabel": "FF-2026-009",
                    "journalEntryIds": [78],
                    "notBefore": "2026-11-05",
                })),
            ),
            (
                GroupRefusal::VatAccountNotConfigured { role: "VatPayable" },
                "CONFIGURATION_REQUIRED",
                Some(json!({ "role": "VatPayable", "context": "vat_transfer" })),
            ),
            (
                GroupRefusal::VatAccountWrongType {
                    account_id: 5,
                    account_number: "2200".into(),
                    setting: kesh_db::errors::DesignatedSetting::VatPayable,
                    expected_type: kesh_db::entities::AccountType::Liability,
                    actual_type: kesh_db::entities::AccountType::Liability,
                    role: Some(kesh_db::errors::RoleRefuse {
                        expected: "VatPayable",
                        actual: None,
                    }),
                },
                "DESIGNATED_ACCOUNT_WRONG_TYPE",
                Some(json!({ "rejected": [{
                    "accountId": 5,
                    "accountNumber": "2200",
                    "setting": "vatPayable",
                    "expectedType": "Liability",
                    "actualType": "Liability",
                    "expectedRole": "VatPayable",
                    "actualRole": null,
                }] })),
            ),
        ];
        let mut couvertes = std::collections::BTreeSet::new();
        for (refusal, code, details) in cas {
            couvertes.insert(rang(&refusal));
            let label = format!("{refusal:?}");
            let f = group_refusal_to_failed_proposal(41, 2, SettlementDirection::Credit, refusal);
            assert_eq!(f.bank_transaction_id, 41, "{label}");
            assert_eq!(f.error_code, code, "{label}");
            assert_eq!(f.details, details, "{label}");
        }
        // Chaque rang de `rang` a au moins une ligne dans la table.
        assert_eq!(
            couvertes,
            (0..RANGS).collect::<std::collections::BTreeSet<usize>>(),
            "une variante de GroupRefusal n'a pas de ligne dans la table"
        );

        // Le sens d'un débit (famille fournisseur).
        let f = group_refusal_to_failed_proposal(
            1,
            2,
            SettlementDirection::Debit,
            GroupRefusal::WrongDirection { amount: dec!(5) },
        );
        assert_eq!(f.error_code, "RECONCILIATION_TRANSACTION_NOT_DEBIT");
        assert_eq!(f.details.unwrap()["reason"], "credit_transaction");
    }

    /// E4, B9 — `limit` : absent, nul ou négatif → 50 ; au-delà de 100 → 100.
    #[test]
    fn limit_is_defaulted_and_capped() {
        assert_eq!(effective_limit(None), 50);
        assert_eq!(effective_limit(Some(0)), 50);
        assert_eq!(effective_limit(Some(-1)), 50);
        assert_eq!(effective_limit(Some(1)), 1);
        assert_eq!(effective_limit(Some(100)), 100);
        assert_eq!(effective_limit(Some(101)), 100);
        assert_eq!(effective_limit(Some(i64::MAX)), 100);
    }

    #[test]
    fn exclude_is_parsed_and_bounded() {
        assert_eq!(parse_exclude(None).unwrap(), Vec::<i64>::new());
        assert_eq!(parse_exclude(Some(" ")).unwrap(), Vec::<i64>::new());
        assert_eq!(parse_exclude(Some("12, 15")).unwrap(), vec![12, 15]);
        assert!(parse_exclude(Some("12,x")).is_err());
        assert!(parse_exclude(Some("12,0")).is_err());
        assert!(parse_exclude(Some("12,,15")).is_err());
        let many: Vec<String> = (1..=51).map(|i| i.to_string()).collect();
        assert!(parse_exclude(Some(&many.join(","))).is_err());
        let fifty: Vec<String> = (1..=50).map(|i| i.to_string()).collect();
        assert_eq!(parse_exclude(Some(&fifty.join(","))).unwrap().len(), 50);
    }
}
