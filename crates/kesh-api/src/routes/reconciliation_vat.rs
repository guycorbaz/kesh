//! Story tva4b-4 (Epic TVA-4b, #397) — le **paiement d'une dette de TVA**
//! proposé au rapprochement bancaire, côté serveur.
//!
//! - la candidate `vat_liability` de `GET /api/v1/reconciliation/proposals`
//!   ([`vat_liability_candidates`], appelée par `reconciliation::get_proposals`) ;
//! - le type `vat_liability` de `POST /api/v1/reconciliation/accept`
//!   ([`accept_one_vat_liability`], aiguillé par `reconciliation::accept_one`) ;
//! - l'objet `vatLiability` de la vue et de la réponse de l'annulation d'un
//!   rapprochement ([`view_of`]) — le geste d'annulation vit dans le dépôt
//!   (`reconciliation_cancel::cancel_in_tx`, genre `VatLiability`).
//!
//! Aucune route neuve : le paiement de la TVA suit le chemin ordinaire du
//! rapprochement. ⛔ **Kesh propose, l'utilisateur confirme** : rien n'est
//! rapproché d'office, et l'acceptation recalcule la note sous verrou —
//! elle n'accepte que ce qu'elle aurait proposé (`VAT_LIABILITY_NO_LONGER_MATCHES`).
//! ⛔ **Aucune erreur d'une proposition ne sort au lot** (§ *Pattern batch* du
//! `CLAUDE.md`) : chaque refus est un [`FailedProposal`].
//!
//! **La cible est générique** (`VatLiabilityTarget`, `kesh_db::repositories::
//! vat_liabilities`) : sa forme JSON est `{ "kind": "vat_return", "id": … }` ;
//! l'Epic 87 n'y ajoute qu'une valeur de `kind` (`vat_instalment`).

use std::sync::Arc;

use crate::services::depots_tva::Notice;
use chrono::NaiveDate;
use kesh_db::entities::audit_log::{Acteur, NewAuditLogEntry};
use kesh_db::entities::bank_transaction::{BankTransaction, BankTransactionStatus};
use kesh_db::repositories::company_invoice_settings::{self, AccountLock};
use kesh_db::repositories::invoice_settlements::amount_due_to_centime;
use kesh_db::repositories::reconciliation as reconciliation_repo;
use kesh_db::repositories::reconciliation::payment_date;
use kesh_db::repositories::reconciliation_cancel::ReconciliationKind;
use kesh_db::repositories::vat_liabilities::{
    self, PayableFacts, PayableVatLiability, VatInstalmentRefusal, VatLiabilityRefusal,
    VatLiabilityTarget, VatReturnRefusal,
};
use kesh_db::repositories::{audit_log, fiscal_years, journal_entries};
use kesh_reconciliation::{
    VatLiabilityProposal, build_journal_entry_for_counterparty, propose_vat_liabilities,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::reconciliation::{
    AcceptedProposal, CandidateType, FailedProposal, ReconciliationCandidate, SettlementDirection,
    active_bank_ledger_for_proposal, counterparty_entry_refusal,
    counterparty_is_bank_ledger_failed_proposal, refuse_wrong_direction,
};

// ─────────────────────────────────────────────────────────────────────────────
// Le contrat JSON de la cible (AC-2)
// ─────────────────────────────────────────────────────────────────────────────

/// La sorte de cible reçue (`target.kind`) ; une valeur inconnue est un corps
/// invalide (`400`, message de l'extracteur `AcceptBodyExtractor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum VatLiabilityKindInput {
    /// Un décompte de TVA.
    #[serde(rename = "vat_return")]
    VatReturn,
    /// Un acompte du décompte annuel (Story 87-5a).
    #[serde(rename = "vat_instalment")]
    VatInstalment,
}

/// La cible reçue, `{ "kind": "vat_return" | "vat_instalment", "id": <i64> }`
/// (AC-2, AC-7).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct VatLiabilityTargetInput {
    pub kind: VatLiabilityKindInput,
    pub id: i64,
}

impl VatLiabilityTargetInput {
    /// La cible du dépôt.
    pub fn target(&self) -> VatLiabilityTarget {
        match self.kind {
            VatLiabilityKindInput::VatReturn => VatLiabilityTarget::Return {
                vat_return_id: self.id,
            },
            VatLiabilityKindInput::VatInstalment => VatLiabilityTarget::Instalment {
                vat_instalment_id: self.id,
            },
        }
    }
}

/// La cible rendue, `{ "kind", "id" }` (AC-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct TargetRef {
    pub kind: &'static str,
    pub id: i64,
}

impl From<VatLiabilityTarget> for TargetRef {
    fn from(t: VatLiabilityTarget) -> Self {
        Self {
            kind: t.code(),
            id: t.id(),
        }
    }
}

/// Le sens d'une cible, lu au signe du montant confirmé : `payment` (dû) ou
/// `refund` (remboursement).
fn direction_of_due(amount_due: Decimal) -> &'static str {
    if amount_due > Decimal::ZERO {
        "payment"
    } else {
        "refund"
    }
}

/// Un montant au centime, normalisé, comme `invoiceAmount`.
fn montant(d: Decimal) -> String {
    amount_due_to_centime(d).normalize().to_string()
}

// ─────────────────────────────────────────────────────────────────────────────
// La proposition (AC-5)
// ─────────────────────────────────────────────────────────────────────────────

/// Le décompte visé par une candidate (`vatLiability.vatReturn`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateVatReturn {
    pub year: i16,
    pub period: i16,
    /// `VatPeriodicity::as_str()` (C-4-18) : l'écran libelle la période.
    pub periodicity: &'static str,
    pub kind: &'static str,
    pub revision: i32,
    pub status: &'static str,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    /// Story tva4b-6 (revue de code P1 puis P2, Q-0-5, M1) — **cette version**
    /// attend-elle sa comptabilisation, le geste lui étant ouvert (déposée,
    /// méthode servie, sans écriture de décompte :
    /// `VatReturnRecord::settlement_pending`) ? Elle reste proposée dans tous
    /// les cas (aucun refus) ; l'écran n'avertit et ne renvoie à
    /// *Comptabiliser* que si `true`. Champ additif.
    pub settlement_pending: bool,
}

/// L'objet `vatLiability` d'une candidate `vat_liability` (AC-5).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatLiabilityCandidate {
    pub target: TargetRef,
    pub direction: &'static str,
    /// `null` si la cible n'en porte pas (un remboursement, C-4-14).
    pub rf_reference: Option<String>,
    pub amount_due: String,
    /// `|montant| − |amountDue|`, `null` si le montant égale.
    pub amount_gap: Option<String>,
    pub reference_matched: bool,
    /// Le décompte visé ; `null` pour un acompte (Story 87-5a).
    pub vat_return: Option<CandidateVatReturn>,
    /// L'acompte visé (Story 87-5a) ; `null` pour un décompte.
    pub vat_instalment: Option<InstalmentRef>,
    /// Revue de code P1 de 87-5a (M-1) : pour un acompte proposé avec un
    /// `amountGap`, la notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS`, pour
    /// information (le reste à payer comptera le montant payé, C-0-26). Omis
    /// vide.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<Notice>,
}

/// L'acompte d'une candidate ou d'un paiement rapproché (Story 87-5a,
/// `vatLiability.vatInstalment`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalmentRef {
    pub year: i16,
    pub sequence: i8,
    pub due_date: NaiveDate,
}

fn candidate_view(t: &PayableVatLiability, p: &VatLiabilityProposal) -> VatLiabilityCandidate {
    let (vat_return, vat_instalment) = match &t.facts {
        PayableFacts::Return {
            year,
            period,
            periodicity,
            kind,
            revision,
            period_start,
            period_end,
            status,
            settlement_pending,
        } => (
            Some(CandidateVatReturn {
                year: *year,
                period: *period,
                periodicity: periodicity.as_str(),
                kind: kind.as_str(),
                revision: *revision,
                status: status.as_str(),
                period_start: *period_start,
                period_end: *period_end,
                settlement_pending: *settlement_pending,
            }),
            None,
        ),
        PayableFacts::Instalment {
            year,
            sequence,
            due_date,
        } => (
            None,
            Some(InstalmentRef {
                year: *year,
                sequence: *sequence,
                due_date: *due_date,
            }),
        ),
    };
    VatLiabilityCandidate {
        target: t.target.into(),
        direction: direction_of_due(t.amount_due),
        rf_reference: t.rf_reference.clone(),
        amount_due: montant(t.amount_due),
        amount_gap: p.amount_gap.map(montant),
        reference_matched: p.reference_matched,
        vat_return,
        vat_instalment,
        notices: notices_d_ecart(t, p.amount_gap),
    }
}

/// Les candidates `vat_liability` d'une transaction, notées par
/// [`propose_vat_liabilities`] contre les cibles lues une fois pour la page
/// (AC-5). Les champs de facture et de règle sont `null`.
pub(super) fn vat_liability_candidates(
    tx: &BankTransaction,
    payables: &[PayableVatLiability],
) -> Vec<ReconciliationCandidate> {
    propose_vat_liabilities(tx, payables)
        .into_iter()
        .filter_map(|p| {
            let t = payables.iter().find(|x| x.target == p.target)?;
            Some(ReconciliationCandidate {
                candidate_type: CandidateType::VatLiability,
                invoice_id: None,
                supplier_invoice_id: None,
                contact_name: None,
                invoice_number: None,
                internal_number: None,
                invoice_amount: None,
                invoice_total_ttc: None,
                invoice_date: None,
                // Epic 101 (fusion dans release/2026-12-18) : les frais de rappel
                // ne concernent qu'une facture client.
                unpaid_reminder_fees: None,
                due_date: None,
                contact_id: None,
                client_number: None,
                contact_city: None,
                lease_id: None,
                lease_kind: None,
                lease_period_start: None,
                lease_period_end: None,
                lease_abandoned_count: None,
                open_rents: Vec::new(),
                past_payment_window: false,
                rent_payer: kesh_reconciliation::RentPayer::Unknown,
                rule_id: None,
                rule_label: None,
                rule_match_type: None,
                counterparty_account_id: None,
                counterparty_account_name: None,
                score: p.score,
                vat: None,
                vat_liability: Some(candidate_view(t, &p)),
            })
        })
        .collect()
}

// ─────────────────────────────────────────────────────────────────────────────
// La vue et la réponse de l'annulation (AC-15)
// ─────────────────────────────────────────────────────────────────────────────

/// Le décompte d'un paiement rapproché (`vatLiability.vatReturn` de la vue).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatReturnRef {
    pub year: i16,
    pub period: i16,
    pub periodicity: &'static str,
    pub kind: &'static str,
    pub revision: i32,
}

/// L'objet `vatLiability` de `GET …/transactions/{id}` et de la réponse de
/// `POST …/cancel` (AC-15).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatLiabilityView {
    pub target: TargetRef,
    /// Lu au sens de la transaction : un débit paie (`payment`), un crédit
    /// rembourse (`refund`) — le sens que l'acceptation a exigé.
    pub direction: &'static str,
    /// `null` pour un acompte (Story 87-5a).
    pub vat_return: Option<VatReturnRef>,
    /// L'acompte payé (Story 87-5a) ; `null` pour un décompte.
    pub vat_instalment: Option<InstalmentRef>,
}

/// La vue de la cible d'un paiement de TVA rapproché, ou `None` hors du genre
/// `vat_liability` (ou si la cible n'existe plus).
pub(super) fn view_of(
    kind: Option<ReconciliationKind>,
    facts: Option<&PayableFacts>,
    transaction_amount: Decimal,
) -> Option<VatLiabilityView> {
    let target = match kind? {
        ReconciliationKind::VatLiability { target } => target,
        ReconciliationKind::InvoiceSettlement { .. }
        | ReconciliationKind::SupplierSettlement { .. }
        | ReconciliationKind::GroupedSettlement { .. }
        | ReconciliationKind::Entry => return None,
    };
    let (vat_return, vat_instalment) = match facts? {
        PayableFacts::Return {
            year,
            period,
            periodicity,
            kind,
            revision,
            ..
        } => (
            Some(VatReturnRef {
                year: *year,
                period: *period,
                periodicity: periodicity.as_str(),
                kind: kind.as_str(),
                revision: *revision,
            }),
            None,
        ),
        PayableFacts::Instalment {
            year,
            sequence,
            due_date,
        } => (
            None,
            Some(InstalmentRef {
                year: *year,
                sequence: *sequence,
                due_date: *due_date,
            }),
        ),
    };
    Some(VatLiabilityView {
        target: target.into(),
        direction: if transaction_amount < Decimal::ZERO {
            "payment"
        } else {
            "refund"
        },
        vat_return,
        vat_instalment,
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// L'acceptation (AC-7 à AC-11)
// ─────────────────────────────────────────────────────────────────────────────

/// L'objet `vatLiability` d'un élément d'`accepted[]` (AC-9).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedVatLiability {
    pub target: TargetRef,
    pub direction: &'static str,
    pub amount_gap: Option<String>,
    pub reference_matched: bool,
    /// Revue de code P1 de 87-5a (M-1) : la notice d'écart d'un acompte payé
    /// pour un autre montant que son montant saisi. Omis vide.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<Notice>,
}

/// La notice d'écart d'une cible (revue de code P1 de 87-5a, M-1) : un acompte
/// proposé ou payé avec un `amount_gap` ; rien pour un décompte (son écart se
/// juge au montant confirmé, `VAT_AMOUNT_DUE_DIFFERS`).
fn notices_d_ecart(t: &PayableVatLiability, amount_gap: Option<Decimal>) -> Vec<Notice> {
    match (&t.facts, amount_gap) {
        (PayableFacts::Instalment { .. }, Some(gap)) => {
            let du = t.amount_due.abs();
            crate::services::acomptes_tva::notice_d_ecart_de_paiement(du, du + gap)
                .into_iter()
                .collect()
        }
        _ => Vec::new(),
    }
}

/// La langue comptable de la société, lue une fois par requête et seulement si
/// le lot porte une proposition `vat_liability` (C-4-7).
#[derive(Clone)]
pub struct LibellesTva {
    pub i18n: Arc<kesh_i18n::I18nBundle>,
    pub locale: kesh_i18n::Locale,
}

impl LibellesTva {
    /// Le libellé de l'écriture : « Paiement TVA 01.10.2025 – 31.12.2025 », ou
    /// « Remboursement TVA … », dans la langue comptable (patron
    /// `opening_entry_description` : marques BiDi retirées), tronqué à
    /// `ENTRY_DESCRIPTION_MAX_CHARS`.
    fn description(&self, payment: bool, start: NaiveDate, end: NaiveDate) -> String {
        let mut args = kesh_i18n::FluentArgs::new();
        args.set("start", kesh_i18n::format_date(&start));
        args.set("end", kesh_i18n::format_date(&end));
        let key = if payment {
            "reconciliation-vat-payment-entry-description"
        } else {
            "reconciliation-vat-refund-entry-description"
        };
        self.libelle(key, &args)
    }

    /// Le libellé de l'écriture du paiement d'un acompte (Story 87-5a) :
    /// « Acompte TVA 2027 n° 1 », dans la langue comptable, même mise en forme
    /// que [`Self::description`] (seconde méthode de la même structure, choix
    /// écrit au Change Log de la fiche).
    fn description_d_acompte(&self, year: i16, sequence: i8) -> String {
        let mut args = kesh_i18n::FluentArgs::new();
        args.set("year", year.to_string());
        args.set("sequence", sequence.to_string());
        self.libelle("reconciliation-vat-instalment-entry-description", &args)
    }

    /// Un libellé de la langue comptable, marques BiDi retirées, tronqué à
    /// `ENTRY_DESCRIPTION_MAX_CHARS`.
    fn libelle(&self, key: &str, args: &kesh_i18n::FluentArgs<'_>) -> String {
        self.i18n
            .format(&self.locale, key, Some(args))
            .replace(['\u{2068}', '\u{2069}'], "")
            .chars()
            .take(kesh_reconciliation::provider_review::ENTRY_DESCRIPTION_MAX_CHARS)
            .collect()
    }
}

/// Ce que le geste reçoit de `accept_one`.
pub(super) struct VatPaymentGesture {
    pub company_id: i64,
    pub bank_account_id: i64,
    pub bank_transaction_id: i64,
    pub target: VatLiabilityTarget,
    pub batch_size: i64,
    pub acteur: Acteur,
}

/// Une panne de base du paiement d'une dette de TVA : par le constructeur
/// commun (Story 108-1, #936 : texte au journal, `details.message` fixe) ;
/// `#[track_caller]` transmet le site de l'appel au journal.
#[track_caller]
fn database_error(bank_transaction_id: i64, e: &dyn std::fmt::Display) -> FailedProposal {
    super::reconciliation::database_error_failed_proposal(
        bank_transaction_id,
        "accept_one_vat_liability",
        e,
    )
}

/// Le refus d'éligibilité de la cible verrouillée (AC-8.3) ; chaque code est
/// écrit au site de construction. Le refus porte sa sorte et sa cible (Story
/// 87-5a, C-5a-22) : un `match` exhaustif sur lui seul, sans bras
/// d'invariant — un refus de décompte n'est pas constructible pour un acompte.
fn refusal_failed_proposal(
    bank_transaction_id: i64,
    refusal: VatLiabilityRefusal,
) -> FailedProposal {
    let (code, details) = match refusal {
        VatLiabilityRefusal::Return {
            vat_return_id,
            refusal,
        } => match refusal {
            VatReturnRefusal::NotFound => ("VAT_RETURN_NOT_FOUND", None),
            VatReturnRefusal::NotFiled => (
                "VAT_RETURN_NOT_FILED",
                Some(serde_json::json!({ "vatReturnId": vat_return_id })),
            ),
            VatReturnRefusal::AmountNotConfirmed => (
                "VAT_PAYMENT_NOT_CONFIRMED",
                Some(serde_json::json!({ "vatReturnId": vat_return_id })),
            ),
            VatReturnRefusal::NothingDue => (
                "VAT_RETURN_NOTHING_DUE",
                Some(serde_json::json!({ "vatReturnId": vat_return_id })),
            ),
            VatReturnRefusal::Paid { payment_entry_id } => (
                "VAT_RETURN_PAID",
                Some(serde_json::json!({
                    "vatReturnId": vat_return_id,
                    "paymentEntryId": payment_entry_id,
                })),
            ),
        },
        VatLiabilityRefusal::Instalment {
            vat_instalment_id,
            refusal,
        } => match refusal {
            VatInstalmentRefusal::NotFound => ("VAT_INSTALMENT_NOT_FOUND", None),
            VatInstalmentRefusal::Paid { payment_entry_id } => (
                "VAT_INSTALMENT_PAID",
                Some(serde_json::json!({
                    "vatInstalmentId": vat_instalment_id,
                    "paymentEntryId": payment_entry_id,
                })),
            ),
        },
    };
    FailedProposal {
        bank_transaction_id,
        error_code: code.to_string(),
        details,
    }
}

/// Accepte UNE proposition `vat_liability` dans le point de sauvegarde de la
/// proposition, sous le verrou nommé du compte (AC-8), dans cet ordre :
///
/// 1. la transaction relue — `BANK_TRANSACTION_NOT_FOUND`,
///    `RECONCILIATION_ALREADY_RECONCILED`, devise ≠ CHF
///    `RECONCILIATION_CURRENCY_MISMATCH` ;
/// 2. le compte du grand livre de la banque, actif (aide partagée avec la
///    règle, C-4-8) ;
/// 3. les verrous de la cible (`lock_payable_in_tx`, à la date du paiement :
///    sentinelle — déjà prise en tête de lot par `accept_batch` (revue de code
///    P1), la reprendre est sans effet —, `vat_years`, exercice de la date,
///    versions de la période ; toutes les lectures verrouillantes), puis
///    l'éligibilité —
///    `VAT_RETURN_NOT_FOUND`, `VAT_RETURN_NOT_FILED`,
///    `VAT_PAYMENT_NOT_CONFIRMED`, `VAT_RETURN_NOTHING_DUE`, `VAT_RETURN_PAID` ;
/// 4. le sens (`refuse_wrong_direction`) ;
/// 5. la note recalculée sous verrou — `VAT_LIABILITY_NO_LONGER_MATCHES` ;
/// 6. le compte de décompte (`usable_settlement_account`, `LOCK IN SHARE
///    MODE`, après les verrous) — `VAT_SETTLEMENT_ACCOUNT_MISSING`, ou égal au
///    compte de la banque ;
/// 7. l'exercice ouvert de la date — `RECONCILIATION_FISCAL_YEAR_CLOSED` ;
/// 8. l'écriture banque ↔ compte de décompte, au montant de la transaction,
///    par `create_in_tx` (mêmes refus que la règle, C-4-8) ;
/// 9. le lien (`mark_reconciled_in_tx`) ;
/// 10. `payment_entry_id` posé (`mark_paid_in_tx`) ;
/// 11. l'audit : `vat_return.paid` puis `reconciliation.accepted`
///     (`journal_entry.created` est écrit par `create_in_tx`).
pub(super) async fn accept_one_vat_liability(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    g: VatPaymentGesture,
    libelles: &LibellesTva,
) -> Result<AcceptedProposal, FailedProposal> {
    let bt_id = g.bank_transaction_id;
    let company_id = g.company_id;

    // (1) La transaction, rechargée sous le verrou du compte.
    let bt = match reconciliation_repo::find_pending_by_id_for_account(
        &mut **tx,
        company_id,
        g.bank_account_id,
        bt_id,
    )
    .await
    {
        Ok(Some(t)) => t,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id: bt_id,
                error_code: "BANK_TRANSACTION_NOT_FOUND".to_string(),
                details: None,
            });
        }
        Err(e) => return Err(database_error(bt_id, &e)),
    };
    if bt.status != BankTransactionStatus::Pending {
        return Err(FailedProposal {
            bank_transaction_id: bt_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: None,
        });
    }
    if bt.currency != "CHF" {
        return Err(FailedProposal {
            bank_transaction_id: bt_id,
            error_code: "RECONCILIATION_CURRENCY_MISMATCH".to_string(),
            details: Some(serde_json::json!({
                "transactionCurrency": bt.currency,
                "expected": "CHF",
            })),
        });
    }

    // (2) Le compte du grand livre de la banque, actif.
    let bank_ledger =
        active_bank_ledger_for_proposal(tx, company_id, g.bank_account_id, bt_id).await?;

    // (3) Les verrous de la cible, puis l'éligibilité sur la ligne verrouillée.
    let value_date = payment_date(&bt);
    let payable =
        match vat_liabilities::lock_payable_in_tx(tx, company_id, g.target, value_date).await {
            Ok(Ok(p)) => p,
            Ok(Err(refusal)) => return Err(refusal_failed_proposal(bt_id, refusal)),
            Err(e) => return Err(database_error(bt_id, &e)),
        };

    // (4) Le sens : un dû se paie par un débit, un remboursement par un crédit.
    let expected = if payable.amount_due > Decimal::ZERO {
        SettlementDirection::Debit
    } else {
        SettlementDirection::Credit
    };
    if let Some(refusal) = refuse_wrong_direction(bt_id, bt.amount, expected) {
        return Err(refusal);
    }

    // (5) La note, recalculée sous verrou : Kesh n'accepte que ce qu'il aurait
    //     proposé (la référence ou le montant ont pu changer depuis).
    let Some(proposal) = propose_vat_liabilities(&bt, std::slice::from_ref(&payable)).pop() else {
        return Err(FailedProposal {
            bank_transaction_id: bt_id,
            error_code: "VAT_LIABILITY_NO_LONGER_MATCHES".to_string(),
            details: Some(serde_json::json!({
                "target": TargetRef::from(g.target),
                "rfReference": payable.rf_reference,
                "amountDue": montant(payable.amount_due),
            })),
        });
    };

    // (6) Le compte de décompte, après les verrous, en partagé (C-1-6).
    let settlement_account = match company_invoice_settings::usable_settlement_account(
        tx,
        company_id,
        AccountLock::Share,
    )
    .await
    {
        Ok(Some(id)) => id,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id: bt_id,
                error_code: "VAT_SETTLEMENT_ACCOUNT_MISSING".to_string(),
                details: None,
            });
        }
        Err(e) => return Err(database_error(bt_id, &e)),
    };
    if settlement_account == bank_ledger {
        return Err(counterparty_is_bank_ledger_failed_proposal(bt_id));
    }

    // (7) L'exercice ouvert de la date (déjà tenu au rang 3).
    let fiscal_year = match fiscal_years::find_open_covering_date(tx, company_id, value_date).await
    {
        Ok(Some(fy)) => fy,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id: bt_id,
                error_code: "RECONCILIATION_FISCAL_YEAR_CLOSED".to_string(),
                details: Some(serde_json::json!({ "entryDate": value_date.to_string() })),
            });
        }
        Err(e) => return Err(database_error(bt_id, &e)),
    };

    // (8) L'écriture : un débit crédite la banque et débite le compte de
    //     décompte (la dette diminue) ; un crédit l'inverse. Aucune ligne codée.
    let payment = payable.amount_due > Decimal::ZERO;
    let description = match &payable.facts {
        PayableFacts::Return {
            period_start,
            period_end,
            ..
        } => libelles.description(payment, *period_start, *period_end),
        PayableFacts::Instalment { year, sequence, .. } => {
            libelles.description_d_acompte(*year, *sequence)
        }
    };
    let new_je = build_journal_entry_for_counterparty(
        &bt,
        bank_ledger,
        settlement_account,
        description,
        value_date,
        None,
    );
    let je = match journal_entries::create_in_tx(tx, fiscal_year.id, g.acteur, new_je, false).await
    {
        Ok(j) => j,
        Err(e) => return Err(counterparty_entry_refusal(bt_id, &e)),
    };
    let journal_entry_id = je.entry.id;

    // (9) Le lien.
    match reconciliation_repo::mark_reconciled_in_tx(
        tx,
        company_id,
        bt_id,
        journal_entry_id,
        bt.version,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => {
            return Err(FailedProposal {
                bank_transaction_id: bt_id,
                error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
                details: Some(serde_json::json!({ "reason": "race_during_update" })),
            });
        }
        Err(e) => return Err(database_error(bt_id, &e)),
    }

    // (10) Le paiement posé sur la cible, dans la même transaction.
    if let Err(e) =
        vat_liabilities::mark_paid_in_tx(tx, company_id, g.target, journal_entry_id).await
    {
        return Err(database_error(bt_id, &e));
    }

    // (11) L'audit (clés en `snake_case`, C-4-19).
    let direction = direction_of_due(payable.amount_due);
    let mut transaction_amount = bt.amount;
    transaction_amount.rescale(2);
    let mut amount_due = payable.amount_due;
    amount_due.rescale(2);
    let amount_gap = proposal.amount_gap.map(|mut gap| {
        gap.rescale(2);
        gap.to_string()
    });
    let paid = g.target.paid_audit_entry(
        g.acteur.user_id,
        g.acteur.api_key_id,
        serde_json::json!({
            "bank_transaction_id": bt_id,
            "bank_account_id": g.bank_account_id,
            "payment_entry_id": journal_entry_id,
            "direction": direction,
            "transaction_amount": transaction_amount.to_string(),
            "amount_due": amount_due.to_string(),
            "amount_gap": amount_gap,
            "rf_reference": payable.rf_reference,
            "reference_matched": proposal.reference_matched,
            "score": proposal.score.total,
        }),
    );
    if let Err(e) = audit_log::insert_in_tx(tx, paid).await {
        return Err(database_error(bt_id, &e));
    }
    if let Err(e) = audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            g.acteur,
            "reconciliation.accepted",
            "bank_transaction",
            bt_id,
            Some(serde_json::json!({
                "type": "vat_liability",
                "bank_transaction_id": bt_id,
                "target": TargetRef::from(g.target),
                "journal_entry_id": journal_entry_id,
                "score": proposal.score.total,
                "batch_size": g.batch_size,
                "transaction_amount": transaction_amount.to_string(),
            })),
        ),
    )
    .await
    {
        return Err(database_error(bt_id, &e));
    }

    Ok(AcceptedProposal {
        bank_transaction_id: bt_id,
        // Sentinelle (comme `rule`, `split` et `supplier_invoice`).
        invoice_id: 0,
        supplier_invoice_id: None,
        journal_entry_id,
        score: proposal.score,
        group: None,
        warnings: Vec::new(),
        vat_liability: Some(AcceptedVatLiability {
            target: g.target.into(),
            direction,
            amount_gap: proposal.amount_gap.map(montant),
            reference_matched: proposal.reference_matched,
            notices: notices_d_ecart(&payable, proposal.amount_gap),
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routes::reconciliation::database_error_tests::{
        assert_panne_sans_fuite, erreurs_internes,
    };

    /// Story 108-1 (#936, AC1) — la panne de base du paiement d'une dette de
    /// TVA ne recopie pas le texte de l'erreur dans `failed[]`.
    #[test]
    fn database_error_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let f = database_error(7, &err);
            assert_panne_sans_fuite(&f, 7);
        }
    }
}
