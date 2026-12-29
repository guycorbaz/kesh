//! Routes de la **revue** et de l'**acceptation** Wise — Story 39-11c (AC-1 à
//! AC-7, amendement du 21.11), gestionnaires minces sur le moteur commun des
//! prestataires ([`super::provider_accept`]) avec le paramétrage Wise
//! ([`kesh_reconciliation::wise::SPEC`]).
//!
//! - `GET /api/v1/wise/review?account=<libellé>&fiscalYearId=<id>` —
//!   Comptable et plus, clés d'API admises en lecture ; lecture seule, une
//!   transaction de lecture ; `404 PROVIDER_ACCOUNT_NOT_FOUND`, `404
//!   FISCAL_YEAR_NOT_FOUND`.
//! - `POST /api/v1/wise/accept` — Comptable et plus, clés d'API `read-write` ;
//!   corps `{ account, proposals: [ {type, …} ] }` (`fee`, `conversion`,
//!   `link_entry`, `rule`, `card_group`), réponse `{ accepted, failed }`
//!   (*Pattern batch*).
//!
//! # Ce que la revue Wise ajoute à la revue commune
//!
//! 1. **Paiements par carte convertis** ([`wise::card_groups`], amendement
//!    A-1) : leurs lignes sortent du classement ligne à ligne ; une
//!    proposition `card_group` par paiement (règle de contrepartie en CHF sur
//!    la ligne principale), sinon « à examiner » (`card_group_no_rule`,
//!    `card_group_unsupported`, `card_group_statements_missing`,
//!    `card_group_partly_reconciled` : [`card_group_blocker`] ;
//!    `fee_account_missing`, le motif commun d'un frais sans compte de frais,
//!    quand un solde du paiement porte un frais `FEE-CARD` sans compte de
//!    frais réglé : [`fee_accounts_missing`] ;
//!    `card_group_partly_posted` : une ligne déjà comptabilisée, règle commune
//!    « écrite une seule fois », la ligne elle-même sous `already_posted`).
//! 2. **Autre côté déjà passé** (AC-4) — pour un versement Stripe et un
//!    virement : `find_matched_elsewhere` (les écritures déjà rapprochées d'une
//!    transaction d'un autre compte bancaire), filtrée à
//!    [`wise::LINK_MAX_DAYS`] jours au plus **en Rust** (la lecture trie sans
//!    filtrer) : une → `link_entry` ; plusieurs → `ambiguous_link` ; aucune →
//!    `already_posted` si une écriture hors de la fenêtre la porte déjà,
//!    sinon `stripe_payout_unmatched` (versement, jamais de règle) ou les règles
//!    (virement : `rule`, sinon `no_rule`). Une écriture qui nomme un autre
//!    virement n'est pas candidate (`names_another`) — sauf si le nom cité est
//!    celui de **l'autre côté**, rapproché d'elle depuis un autre compte, et
//!    qu'aucune ligne du solde ne le porte : un virement entre deux comptes
//!    Wise, sous deux identifiants (#1660, `provider_review::ids_on_side`).
//! 3. **Écarts** (AC-6) : `fee_without_origin`, `balance_gap` (la règle de
//!    continuité de la Story 39-11b, `bank_imports::continuity_gap`, relue sur
//!    l'état présent des relevés) ; `conversion_half_missing` vient de la
//!    revue commune (paramétrage).
//!
//! # Ce que l'écran lit en plus (Story 39-11d2, AC-1)
//!
//! La revue se sert en [`WiseReviewProposal`], type **de revue** sérialisé
//! seul (patron de `StripeReviewProposal`) : la proposition `card_group` y
//! porte ses lignes (`lines`, les résumés dans l'ordre de
//! `bankTransactionIds`, principale en tête) et le montant du marchand
//! (`merchantAmount`, CHF, deux décimales) ; les quatre motifs `card_group_*`
//! portent `details.lines` ; `card_group_statements_missing` porte
//! `details.missingCurrencies` (posé par [`card_group_blocker`], donc servi
//! aussi dans `failed[].details` d'un refus `PROVIDER_PROPOSAL_STALE` de même
//! raison). Le corps de l'acceptation reste [`WiseProposal`] : un corps qui
//! reprend ces champs d'affichage est admis, ils sont ignorés.
//!
//! ⛔ Le gestionnaire d'acceptation s'appelle [`accept_proposals`], **jamais**
//! `post_accept` : l'exemption `RETRY_WITH_AUTORISE` du registre des routes
//! désigne une fonction par son seul nom. Il rejoue sur interblocage par
//! l'enveloppe `crate::retry::retry_app_on_deadlock` (opération
//! `wise::accept`), non par `retry_with`.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;

use axum::extract::{Query, State};
use axum::{Extension, Json};
use kesh_db::entities::bank_transaction::BankTransaction;
use kesh_db::entities::{
    ForeignAmount, Journal, NewJournalEntry, NewJournalEntryLine, ReconciliationRule,
};
use kesh_db::errors::{DbError, FxAccountField, FxAccountReason};
use kesh_db::repositories::bank_accounts::BASE_CURRENCY;
use kesh_db::repositories::bank_imports::DateCoverage;
use kesh_db::repositories::reconciliation_link::{EntryCandidate, find_matched_elsewhere};
use kesh_db::repositories::{
    bank_imports, fiscal_years, journal_entries, projects, provider_review as reads,
    reconciliation_rules,
};
use kesh_reconciliation::provider_review::{
    ENTRY_DESCRIPTION_MAX_CHARS, EntryKind, EntrySummary, Proposal, ProviderKind,
    REVIEW_FEE_ACCOUNT_MISSING, REVIEW_NO_RULE, Review, ReviewFinding, ReviewProposal,
    TransactionSummary, matching_rule, names_another, payment_date,
};
use kesh_reconciliation::rule_matches;
use kesh_reconciliation::wise::{
    self, CardGroupJudgement, CardGroupProposal, KIND_STRIPE_PAYOUT, KIND_TRANSFER, SPEC,
    WiseProposal,
};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::MySql;

use super::contrepartie_tva::{
    ChoixTva, ContrepartieRevue, appliquer_codage, remplir_vat_revue, vat_code_id_positif,
};
use super::provider_accept::{
    self, AcceptBodyExtractor, AcceptContext, BatchOutcome, CounterpartyRule, EngineProposal,
    FX_RATE_INVALID_MESSAGE, PROVIDER_PROPOSAL_STALE, ProviderAcceptResponse, ProviderAccepted,
    Refusal, ReviewQuery, ReviewResponse, SameAmountReceivedView, check_counterparty,
    check_counterparty_account, db_refusal, entry_refusal, failed, mark_reconciled, month_rate,
    record_rule_applied, rejudge_writing, stale,
};
use super::reconciliation::{
    counterparty_is_bank_ledger_failed_proposal, project_error_to_failed_proposal,
};
use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use kesh_db::repositories::vat_lines::avertissement_json;

/// Borne du libellé d'une écriture, en caractères : celle du moteur commun
/// (revue d'intégration de l'Epic 39, L1 : une seule définition).
const DESCRIPTION_MAX_CHARS: usize = ENTRY_DESCRIPTION_MAX_CHARS;

// ---------------------------------------------------------------------------
// Revue
// ---------------------------------------------------------------------------

/// Une proposition de la **revue** Wise (Story 39-11d2, AC-1), sérialisée à
/// plat (champ `type` compris) : un genre commun, ou un paiement par carte
/// groupé avec ce que l'écran en montre. Type de revue seul : le corps de
/// l'acceptation reste [`WiseProposal`].
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum WiseReviewProposal {
    /// Paiement par carte converti (`type: "card_group"`), avec ses lignes.
    CardGroup(CardGroupReview),
    /// Les genres communs (`link_entry`, `fee`, `rule`, `conversion`).
    Common(Proposal),
}

/// La proposition `card_group` de la revue : les champs du corps
/// d'acceptation, ses lignes et le montant du marchand.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardGroupReview {
    /// Les champs du corps (`type`, `bankTransactionIds`, `ruleId`,
    /// `counterpartyAccountId`).
    #[serde(flatten)]
    pub proposal: CardGroupProposal,
    /// Le résumé de chaque ligne, dans l'ordre de `bankTransactionIds`
    /// (principale en tête).
    pub lines: Vec<TransactionSummary>,
    /// Le montant du marchand en CHF, deux décimales (chaîne décimale).
    pub merchant_amount: String,
}

/// `GET /api/v1/wise/review` — voir l'en-tête du module.
pub async fn review(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(query): Query<ReviewQuery>,
) -> Result<Json<ReviewResponse<WiseReviewProposal>>, AppError> {
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let built = build_wise_review(&mut tx, current_user.company_id, &query).await;
    // Lecture seule : rien à conclure.
    let _ = tx.rollback().await;
    let (review, same_amount_received) = built?;
    Ok(Json(ReviewResponse::of(
        query.account,
        query.fiscal_year_id,
        review,
        same_amount_received,
    )))
}

/// Une proposition commune, avec la transaction qu'elle montre.
fn common(proposal: Proposal, t: &BankTransaction) -> ReviewProposal<WiseProposal> {
    ReviewProposal {
        proposal: WiseProposal::Common(proposal),
        transaction: TransactionSummary::of(t),
        other_transaction: None,
        entry: None,
        vat: None,
    }
}

/// Ce que la revue montre d'une écriture candidate.
fn entry_summary(c: &EntryCandidate) -> EntrySummary {
    EntrySummary {
        journal_entry_id: c.journal_entry_id,
        entry_number: c.entry_number,
        entry_date: c.entry_date,
        description: c.description.clone(),
        ids: Vec::new(),
    }
}

/// Le montant du marchand d'un paiement groupé, en chaîne à deux décimales.
fn merchant_amount(merchant_chf: Decimal) -> String {
    let mut merchant = merchant_chf;
    merchant.rescale(2);
    merchant.to_string()
}

/// La revue Wise, dans la transaction de lecture : la revue commune, puis ce
/// qu'y ajoute Wise (voir l'en-tête du module), convertie à la fin en type de
/// revue ([`WiseReviewProposal`]).
async fn build_wise_review(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    query: &ReviewQuery,
) -> Result<(Review<WiseReviewProposal>, Vec<SameAmountReceivedView>), AppError> {
    let loaded = provider_accept::load_review_in_tx(
        tx,
        company_id,
        &SPEC,
        &query.account,
        query.fiscal_year_id,
    )
    .await?;
    let mut review = loaded.review.map_proposals(WiseProposal::Common);
    let balances: HashMap<i64, _> = loaded.balances.iter().map(|b| (b.account.id, b)).collect();
    let own_ids: Vec<i64> = loaded.balances.iter().map(|b| b.account.id).collect();
    let rules = reconciliation_rules::find_active_for_company(&mut **tx, company_id).await?;
    let rule_accounts = reads::rule_account_ids(&mut **tx, company_id).await?;
    let pending_by_id: HashMap<i64, &BankTransaction> =
        loaded.pending.iter().map(|t| (t.id, t)).collect();

    // 1. Paiements par carte convertis (amendement A-1).
    let groups = wise::card_groups(&loaded.pending);
    let grouped: HashSet<i64> = groups.iter().flat_map(|g| g.ids()).collect();
    remove_transactions(&mut review, &grouped);
    let chf_accounts = wise::chf_rule_accounts(&rule_accounts);
    // Ce que l'écran montre d'une proposition `card_group`, par ligne
    // principale : ses lignes et le montant du marchand (AC-1 de la 39-11d2).
    let mut shown: HashMap<i64, (Vec<TransactionSummary>, String)> = HashMap::new();
    // Story 82-5a (AC-7) — le montant du marchand en CHF, par ligne principale
    // d'un groupe proposé : le montant de la ligne de charge que la revue code.
    let mut merchants: HashMap<i64, Decimal> = HashMap::new();
    for g in &groups {
        // Règle commune « une transaction de prestataire n'est écrite qu'une
        // fois » : une ligne du paiement déjà comptabilisée (l'écriture qui la
        // nomme, `already_posted_entries`) n'est jamais réécrite par le
        // groupe ; elle est « à examiner » sous `already_posted`, et le groupe
        // n'est pas proposé (la revue commune, dont les lignes groupées sont
        // retirées, ne la montre plus).
        let posted: Vec<(&BankTransaction, i64)> = g
            .lines
            .iter()
            .filter_map(|t| loaded.already_posted.get(&t.id).map(|e| (*t, *e)))
            .collect();
        if !posted.is_empty() {
            let posted_ids: Vec<i64> = posted.iter().map(|(t, _)| t.id).collect();
            let mut entry_ids: Vec<i64> = posted.iter().map(|(_, e)| *e).collect();
            entry_ids.sort_unstable();
            entry_ids.dedup();
            for (t, entry_id) in posted {
                review.push_to_review(ReviewFinding::already_posted(t, entry_id));
            }
            // Les autres lignes du paiement ne disparaissent pas de la revue :
            // une part du paiement est déjà comptabilisée (revue P1 de la PR,
            // M2 ; motif propre, revue P2, M-1) — sur la première d'entre
            // elles, la principale si elle n'est pas passée.
            let rest: Vec<&BankTransaction> = g
                .lines
                .iter()
                .copied()
                .filter(|t| !posted_ids.contains(&t.id))
                .collect();
            if let Some(first) = rest.first() {
                review.push_to_review(ReviewFinding {
                    details: Some(serde_json::json!({
                        "cardId": g.card_id,
                        "bankTransactionIds": rest.iter().map(|t| t.id).collect::<Vec<_>>(),
                        "lines": rest.iter().map(|t| TransactionSummary::of(t)).collect::<Vec<_>>(),
                        "postedBankTransactionIds": posted_ids,
                        "journalEntryIds": entry_ids,
                    })),
                    ..ReviewFinding::on(wise::REVIEW_CARD_GROUP_PARTLY_POSTED, first)
                });
            }
            continue;
        }
        let principal = g.principal();
        let lines: Vec<TransactionSummary> =
            g.lines.iter().map(|t| TransactionSummary::of(t)).collect();
        let mut details = serde_json::json!({
            "cardId": g.card_id,
            "bankTransactionIds": g.ids(),
            "lines": lines,
        });
        match g.judgement {
            CardGroupJudgement::Unsupported(reason) => {
                details["reason"] = serde_json::json!(reason);
                review.push_to_review(ReviewFinding {
                    details: Some(details),
                    ..ReviewFinding::on(wise::REVIEW_CARD_GROUP_UNSUPPORTED, principal)
                });
            }
            CardGroupJudgement::Valid { merchant_chf } => {
                let merchant = merchant_amount(merchant_chf);
                details["merchantAmount"] = serde_json::json!(merchant);
                let blocker = card_group_blocker(
                    &mut *tx,
                    company_id,
                    loaded.balances.iter().map(|b| (b.account.id, b.currency())),
                    g,
                )
                .await?;
                if let Some((code, extra)) = blocker {
                    merge(&mut details, extra);
                    review.push_to_review(ReviewFinding {
                        details: Some(details),
                        ..ReviewFinding::on(code, principal)
                    });
                    continue;
                }
                let missing = fee_accounts_missing(g, |id| {
                    balances
                        .get(&id)
                        .and_then(|b| b.account.provider_settings.fee_account_id)
                });
                if !missing.is_empty() {
                    details["bankAccountIds"] = serde_json::json!(missing);
                    review.push_to_review(ReviewFinding {
                        details: Some(details),
                        ..ReviewFinding::on(REVIEW_FEE_ACCOUNT_MISSING, principal)
                    });
                    continue;
                }
                let ledger = balances
                    .get(&principal.bank_account_id)
                    .and_then(|b| b.account.journal_account_id);
                match matching_rule(&rules, principal, &chf_accounts, ledger) {
                    Some(rule) => {
                        shown.insert(principal.id, (lines, merchant));
                        merchants.insert(principal.id, merchant_chf);
                        review.push_proposal(ReviewProposal {
                            proposal: WiseProposal::CardGroup(CardGroupProposal::CardGroup {
                                bank_transaction_ids: g.ids(),
                                rule_id: rule.id,
                                counterparty_account_id: rule.counterparty_account_id,
                                vat_code_id: None,
                            }),
                            transaction: TransactionSummary::of(principal),
                            other_transaction: None,
                            entry: None,
                            vat: None,
                        })
                    }
                    None => review.push_to_review(ReviewFinding {
                        details: Some(details),
                        ..ReviewFinding::on(wise::REVIEW_CARD_GROUP_NO_RULE, principal)
                    }),
                }
            }
        }
    }

    // 2. Autre côté déjà passé : versements Stripe et virements (AC-4, AC-5).
    let specific = std::mem::take(&mut review.specific);
    for (id, tag) in &specific {
        let Some(t) = pending_by_id.get(id).copied() else {
            continue;
        };
        let balance = balances.get(&t.bank_account_id);
        let ledger = balance.and_then(|b| b.account.journal_account_id);
        let candidates: Vec<EntryCandidate> = match (balance, ledger) {
            // Une écriture qui nomme un autre virement (ou versement) n'est
            // pas l'autre côté de celui-ci : la règle commune du nom
            // (`names_another`), comme pour la décision « déjà comptabilisée ».
            // Le nom de l'autre côté — l'envoi d'un virement entre deux
            // comptes Wise, rapproché de l'écriture depuis l'autre compte —
            // n'est pas celui d'un autre virement (#1660) : les transactions
            // rapprochées des candidates, et celles de leurs clés que porte le
            // compte de `t` (`own_keys`).
            (Some(b), Some(l)) => {
                let window: Vec<EntryCandidate> =
                    find_matched_elsewhere(&mut **tx, company_id, t, l, b.currency())
                        .await?
                        .into_iter()
                        .filter(|c| c.days_apart <= wise::LINK_MAX_DAYS)
                        .collect();
                let ids: Vec<i64> = window.iter().map(|c| c.journal_entry_id).collect();
                let linked =
                    reads::transactions_matched_to_entries(&mut **tx, company_id, &ids).await?;
                let own = provider_accept::own_keys(tx, company_id, &SPEC, t, l, &linked).await?;
                window
                    .into_iter()
                    .filter(|c| {
                        let on_entry: Vec<&BankTransaction> = linked
                            .iter()
                            .filter(|p| p.matched_entry_id == Some(c.journal_entry_id))
                            .collect();
                        !names_another(&SPEC, t, &c.description, &on_entry, &own)
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        // L'écriture déjà passée qui nomme `t` (ou, par prudence, ne nomme
        // aucune transaction de son genre) : un rattachement ne se propose que
        // vers elle (revue P1 de la PR, L1) — une autre candidate de la
        // fenêtre peut être l'écriture d'un autre virement.
        let posted = loaded.already_posted.get(&t.id).copied();
        match candidates.as_slice() {
            [only] if posted.is_some_and(|e| e != only.journal_entry_id) => {
                review.push_to_review(ReviewFinding::already_posted(t, posted.unwrap_or_default()))
            }
            [only] => review.push_proposal(ReviewProposal {
                entry: Some(entry_summary(only)),
                ..common(
                    Proposal::LinkEntry {
                        bank_transaction_id: t.id,
                        journal_entry_id: only.journal_entry_id,
                    },
                    t,
                )
            }),
            [_, _, ..] => review.push_to_review(ReviewFinding {
                entries: candidates.iter().map(entry_summary).collect(),
                ..ReviewFinding::on(wise::REVIEW_AMBIGUOUS_LINK, t)
            }),
            // Aucune écriture à rattacher dans la fenêtre, mais une écriture
            // déjà passée qui nomme le virement (ou, par prudence, ne nomme
            // aucun virement) : « à examiner » sous `already_posted`, jamais
            // une règle qui l'écrirait une seconde fois, ni « sans l'écriture de
            // son versement », qui conseille de la passer à la main (#2302).
            [] if posted.is_some() => {
                review.push_to_review(ReviewFinding::already_posted(t, posted.unwrap_or_default()))
            }
            [] if *tag == KIND_STRIPE_PAYOUT => {
                review.push_to_review(ReviewFinding::on(wise::REVIEW_STRIPE_PAYOUT_UNMATCHED, t))
            }
            [] => match matching_rule(&rules, t, &rule_accounts, ledger) {
                Some(rule) => review.push_proposal(common(
                    Proposal::Rule {
                        bank_transaction_id: t.id,
                        rule_id: rule.id,
                        counterparty_account_id: rule.counterparty_account_id,
                        vat_code_id: None,
                    },
                    t,
                )),
                None => review.push_to_review(ReviewFinding::on(REVIEW_NO_RULE, t)),
            },
        }
        debug_assert!(*tag == KIND_STRIPE_PAYOUT || *tag == KIND_TRANSFER);
    }

    // Wise n'a ni vente ni encaissement (aucun genre `SaleReceipt`) : les
    // identifiants de `wise_ids_in` ne servent qu'au nom d'une transaction déjà
    // comptabilisée, et une écriture passée à la main qui cite un identifiant
    // Wise n'est pas une « vente sans encaissement » (revue P1 de la PR, M1).
    review
        .gaps
        .retain(|g| g.code != kesh_reconciliation::provider_review::GAP_SALE_WITHOUT_RECEIPT);

    // 3. Écarts propres (AC-6).
    let all = reads::transactions_of_accounts(&mut **tx, company_id, &own_ids).await?;
    for t in wise::fees_without_origin(&loaded.pending, &all) {
        review.push_gap(ReviewFinding::on(wise::GAP_FEE_WITHOUT_ORIGIN, t));
    }
    let fiscal_year = reads::find_fiscal_year(&mut **tx, company_id, query.fiscal_year_id)
        .await?
        .ok_or(AppError::ReportFiscalYearNotFound {
            fiscal_year_id: query.fiscal_year_id,
        })?;
    let statements = reads::opening_statements_in_period(
        &mut **tx,
        company_id,
        &own_ids,
        fiscal_year.start_date,
        fiscal_year.end_date,
    )
    .await?;
    for s in statements {
        let gap = bank_imports::continuity_gap(
            &mut *tx,
            company_id,
            s.bank_account_id,
            s.period_from,
            s.opening_balance,
            Some(s.id),
        )
        .await?;
        if let Some(gap) = gap {
            let currency = balances
                .get(&s.bank_account_id)
                .map(|b| b.currency().to_string())
                .unwrap_or_else(|| BASE_CURRENCY.to_string());
            review.push_gap(ReviewFinding {
                code: wise::GAP_BALANCE_GAP,
                transaction: None,
                entries: Vec::new(),
                details: Some(serde_json::json!({
                    "bankAccountId": s.bank_account_id,
                    "importId": s.id,
                    "date": s.period_from.to_string(),
                    "currency": currency,
                    "expected": gap.expected.to_string(),
                    "found": gap.found.to_string(),
                    "previousImportId": gap.previous_import_id,
                })),
            });
        }
    }

    // Story 82-5a (AC-7) — le code TVA des `fee`, `rule` et `card_group`, une
    // fois toutes les propositions posées (la charge d'un groupe, au montant du
    // marchand, en CHF).
    remplir_vat_revue(tx, company_id, &mut review, &loaded.balances, |p| match p {
        WiseProposal::Common(c) => provider_accept::contrepartie_commune(c),
        WiseProposal::CardGroup(CardGroupProposal::CardGroup {
            bank_transaction_ids,
            counterparty_account_id,
            ..
        }) => bank_transaction_ids
            .first()
            .and_then(|id| merchants.get(id))
            .map(|chf| ContrepartieRevue {
                compte_id: *counterparty_account_id,
                chf_connu: Some(*chf),
            }),
    })
    .await?;
    review.sort();
    // Story 110-4 (#1850) — la pastille bleue, une fois toutes les propositions posées et
    // **triées** (l'ordre des pastilles suit celui des propositions rendues) : seules
    // les `rule` dont la contrepartie est un compte bancaire débitent ; `fee`,
    // `conversion`, `link_entry` et `card_group` n'en portent jamais.
    let same_amount_received =
        provider_accept::received_elsewhere_for_review(tx, company_id, &review, |p| match p {
            WiseProposal::Common(c) => provider_accept::contrepartie_debitee_commune(c),
            WiseProposal::CardGroup(_) => None,
        })
        .await?;
    // `map_proposals` ne sait pas échouer : la première erreur est gardée
    // à part, la revue construite avec elle est jetée.
    let failure = std::cell::RefCell::new(None);
    let mapped = review.map_proposals(|p| {
        let (proposal, error) = to_review_proposal(p, &shown);
        if let Some(e) = error {
            failure.borrow_mut().get_or_insert(e);
        }
        proposal
    });
    match failure.into_inner() {
        Some(e) => Err(e),
        None => Ok((mapped, same_amount_received)),
    }
}

/// Ce que `shown` tient pour la ligne principale d'un groupe : ses lignes et
/// le montant du marchand. Un groupe sans entrée est un défaut de
/// construction de [`build_wise_review`] (inatteignable : chaque groupe
/// y est inséré avant d'être proposé) : erreur interne tracée, jamais une
/// valeur vide que l'écran montrerait comme un montant absent.
fn card_group_display(
    bank_transaction_ids: &[i64],
    shown: &HashMap<i64, (Vec<TransactionSummary>, String)>,
) -> Result<(Vec<TransactionSummary>, String), AppError> {
    bank_transaction_ids
        .first()
        .and_then(|id| shown.get(id))
        .cloned()
        .ok_or_else(|| {
            tracing::error!(
                ?bank_transaction_ids,
                "revue Wise : groupe de carte sans lignes d'affichage"
            );
            AppError::Internal("revue Wise : groupe de carte sans lignes d'affichage".into())
        })
}

/// Le type de revue d'une proposition : une proposition commune telle
/// quelle ; un `card_group`, avec ce que `shown` tient pour sa ligne
/// principale (lignes et montant du marchand, posés pendant la boucle des
/// groupes de [`build_wise_review`]). Rend aussi l'erreur interne d'un groupe
/// sans lignes d'affichage : la proposition vide rendue avec elle ne sert
/// qu'à finir l'itération, la revue est alors jetée.
fn to_review_proposal(
    p: WiseProposal,
    shown: &HashMap<i64, (Vec<TransactionSummary>, String)>,
) -> (WiseReviewProposal, Option<AppError>) {
    match p {
        WiseProposal::Common(c) => (WiseReviewProposal::Common(c), None),
        WiseProposal::CardGroup(g) => {
            let CardGroupProposal::CardGroup {
                bank_transaction_ids,
                ..
            } = &g;
            let (shown_of, failed) = match card_group_display(bank_transaction_ids, shown) {
                Ok(v) => (v, None),
                Err(e) => ((Vec::new(), String::new()), Some(e)),
            };
            let (lines, merchant_amount) = shown_of;
            let review = WiseReviewProposal::CardGroup(CardGroupReview {
                proposal: g,
                lines,
                merchant_amount,
            });
            (review, failed)
        }
    }
}

/// Les détails du motif
/// [`wise::REVIEW_CARD_GROUP_PARTLY_RECONCILED`]
/// (`reconciledBankTransactionIds`, `journalEntryIds`) quand une ligne **de
/// carte** (`CARD-<id>`, frais exclus) du paiement `card_id` est déjà
/// rapprochée sur un solde de `own`, ou `None`.
///
/// Un frais `FEE-CARD-<id>` déjà rapproché n'y compte pas (revue de code P3
/// de la 39-11c, L1) : passé seul au compte de frais, il n'est pas dans le
/// groupe des lignes en attente, que l'écriture du groupe crédite sans lui —
/// aucun montant compté deux fois.
async fn reconciled_card_lines(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    own: &[i64],
    card_id: &str,
) -> Result<Option<serde_json::Value>, DbError> {
    let done =
        reads::reconciled_by_transaction_ids(&mut *conn, company_id, own, &[card_id.to_string()])
            .await?;
    if done.is_empty() {
        return Ok(None);
    }
    let mut entries: Vec<i64> = done.iter().filter_map(|t| t.matched_entry_id).collect();
    entries.sort_unstable();
    entries.dedup();
    Ok(Some(serde_json::json!({
        "reconciledBankTransactionIds": done.iter().map(|t| t.id).collect::<Vec<_>>(),
        "journalEntryIds": entries,
    })))
}

/// Ce qui empêche d'écrire un paiement par carte groupé, ou `None` : le
/// motif (`code` de la revue, `details.reason` de l'acceptation) et ses
/// détails, **les mêmes** des deux côtés — la revue et l'acceptation
/// l'appellent toutes deux (revues de code P1 et P2 de la 39-11c).
///
/// 1. [`wise::REVIEW_CARD_GROUP_PARTLY_RECONCILED`] : une ligne **de carte**
///    du même paiement (`CARD-<id>`) est déjà rapprochée, sur un solde du
///    compte Wise — une partielle dont une part, importée d'abord, a été
///    passée seule ; écrire le groupe en ferait une seconde écriture du
///    paiement (`details.reconciledBankTransactionIds`,
///    `details.journalEntryIds` : [`reconciled_card_lines`], qui ne compte pas
///    un frais passé seul). Aucun montant n'y serait compté deux fois — le
///    groupe ne réunit que les lignes en attente, son marchand celui de ces
///    seules lignes —, mais le motif garde la proposition à une écriture par
///    paiement. Il ne vaut que pour un groupe : la ligne de carte seule d'un
///    paiement converti, hors groupe (la part en CHF, sans segment, arrivée
///    après le groupe de sa part en devise), suit le classement ligne à ligne
///    et se propose par règle, au montant de sa seule part — comme la reprise
///    à la main de l'amendement A-3 (revue de code P3 de la 39-11c, M1).
/// 2. [`wise::REVIEW_CARD_GROUP_STATEMENTS_MISSING`] : un solde sans ligne dans
///    le groupe peut en avoir une qui n'est pas encore importée
///    (`details.missingBankAccountIds`) — une conversion partielle, sans sa
///    ligne, ressemble à une conversion totale. Couverture jugée par
///    [`bank_imports::date_coverage`] : un relevé couvre la date, ou la
///    continuité des soldes l'atteste. Exigée du solde en CHF toujours (la
///    partielle le débite d'abord) ; d'un solde en devise quand ses relevés
///    encadrent la date sans se suivre (`DateCoverage::Gap`). Avec les soldes,
///    leurs devises (`details.missingCurrencies`, Story 39-11d2 AC-1 : la
///    phrase de l'écran les nomme), triées avec eux par identifiant —
///    `missingCurrencies[i]` est la devise de `missingBankAccountIds[i]`.
///
/// ⚠️ Limites : un solde en devise dont aucun relevé n'encadre la date (rien
/// d'importé après elle, ou rien avant) n'est pas exigé — sinon un solde
/// dormant, ou ouvert après la date, mettrait tout paiement « à examiner » ;
/// une partielle sur deux soldes en devise dont l'une n'est pas encore
/// importée se propose alors sans elle, et sa part arrivée ensuite formerait
/// un second groupe, refusé par le motif 1 (une part rapprochée) ;
/// un frais `FEE-CARD` importé plus tard par un second fichier du **même**
/// solde que la carte se passe seul, au compte de frais (le groupe ne l'a pas
/// compté). La continuité (`closing == opening`) tient pour preuve qu'aucune
/// ligne ne manque, même quand des lignes absentes s'annulent (solde net
/// nul) ; et un solde en devise dont les relevés encadrent la date sans se
/// suivre met « à examiner » tout paiement daté entre eux, même sans rapport
/// avec lui.
async fn card_group_blocker<'b>(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    balances: impl Iterator<Item = (i64, &'b str)>,
    group: &wise::CardGroup<'_>,
) -> Result<Option<(&'static str, serde_json::Value)>, DbError> {
    let balances: Vec<(i64, &str)> = balances.collect();
    let own: Vec<i64> = balances.iter().map(|(id, _)| *id).collect();
    if let Some(details) =
        reconciled_card_lines(&mut *conn, company_id, &own, &group.card_id).await?
    {
        return Ok(Some((wise::REVIEW_CARD_GROUP_PARTLY_RECONCILED, details)));
    }
    let date = payment_date(group.principal());
    let present: HashSet<i64> = group.lines.iter().map(|t| t.bank_account_id).collect();
    let mut missing = Vec::new();
    for (id, currency) in balances {
        if present.contains(&id) {
            continue;
        }
        let coverage = bank_imports::date_coverage(&mut *conn, company_id, id, date).await?;
        let required = match coverage {
            DateCoverage::Covered => false,
            // Des relevés de part et d'autre de la date, qui ne se suivent pas.
            DateCoverage::Gap => true,
            // Le solde en CHF : rien n'atteste la date, il est exigé.
            DateCoverage::NoPrevious | DateCoverage::NothingAfter => currency == BASE_CURRENCY,
        };
        if required {
            missing.push((id, currency));
        }
    }
    if missing.is_empty() {
        return Ok(None);
    }
    // Paires triées ensemble : chaque devise reste celle de son solde.
    missing.sort_unstable();
    let ids: Vec<i64> = missing.iter().map(|(id, _)| *id).collect();
    let currencies: Vec<&str> = missing.iter().map(|(_, c)| *c).collect();
    Ok(Some((
        wise::REVIEW_CARD_GROUP_STATEMENTS_MISSING,
        serde_json::json!({
            "missingBankAccountIds": ids,
            "missingCurrencies": currencies,
        }),
    )))
}

/// Les soldes d'un paiement groupé qui portent un frais (`FEE-CARD-…`) sans
/// compte de frais réglé (`fee_account_of`, le réglage du compte bancaire),
/// triés. Non vide : la revue met le groupe « à examiner » et l'acceptation
/// le refuse, sous le motif du moteur commun pour un frais isolé sans compte
/// de frais ([`REVIEW_FEE_ACCOUNT_MISSING`], `details.bankAccountIds`) ; aucun
/// compte n'est deviné, le frais n'allant jamais à la perte de change.
fn fee_accounts_missing(
    group: &wise::CardGroup<'_>,
    fee_account_of: impl Fn(i64) -> Option<i64>,
) -> Vec<i64> {
    wise::fees_by_account(&group.lines)
        .into_keys()
        .filter(|account| fee_account_of(*account).is_none())
        .collect()
}

/// Ajoute à l'objet `into` les champs de l'objet `extra`.
fn merge(into: &mut serde_json::Value, extra: serde_json::Value) {
    if let (Some(into), serde_json::Value::Object(extra)) = (into.as_object_mut(), extra) {
        into.extend(extra);
    }
}

/// Retire de la revue toute proposition, tout écart et toute ligne à examiner
/// qui nomment une transaction de `ids` (les lignes d'un paiement groupé, que
/// la revue commune a classées une à une).
fn remove_transactions(review: &mut Review<WiseProposal>, ids: &HashSet<i64>) {
    if ids.is_empty() {
        return;
    }
    review.proposals.retain(|p| {
        let named = match &p.proposal {
            WiseProposal::Common(c) => c.transaction_ids(),
            WiseProposal::CardGroup(_) => Vec::new(),
        };
        !named.iter().any(|id| ids.contains(id))
    });
    let keep = |f: &ReviewFinding| f.transaction.as_ref().is_none_or(|t| !ids.contains(&t.id));
    review.gaps.retain(keep);
    review.to_review.retain(keep);
    review.specific.retain(|(id, _)| !ids.contains(id));
}

// ---------------------------------------------------------------------------
// Acceptation
// ---------------------------------------------------------------------------

/// `POST /api/v1/wise/accept` — voir l'en-tête du module.
pub async fn accept_proposals(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    AcceptBodyExtractor(body): AcceptBodyExtractor<WiseProposal>,
) -> Result<Json<ProviderAcceptResponse>, AppError> {
    let prepared =
        provider_accept::prepare_accept(&state.pool, &current_user, &SPEC, body, &[]).await?;
    if prepared.is_empty() {
        return Ok(Json(prepared.finish(BatchOutcome::default())));
    }
    let outcome = crate::retry::retry_app_on_deadlock("wise::accept", || {
        provider_accept::accept_once(&state.pool, &SPEC, &prepared)
    })
    .await?;
    Ok(Json(prepared.finish(outcome)))
}

impl EngineProposal for WiseProposal {
    fn transaction_ids(&self) -> Vec<i64> {
        match self {
            Self::Common(p) => p.transaction_ids(),
            Self::CardGroup(CardGroupProposal::CardGroup {
                bank_transaction_ids,
                ..
            }) => bank_transaction_ids.clone(),
        }
    }

    fn primary_transaction_id(&self) -> i64 {
        match self {
            Self::Common(p) => p.primary_transaction_id(),
            // Le pré-vol refuse une liste vide (`check_shape`).
            Self::CardGroup(CardGroupProposal::CardGroup {
                bank_transaction_ids,
                ..
            }) => bank_transaction_ids.first().copied().unwrap_or(0),
        }
    }

    fn entries_to_lock(&self) -> Vec<i64> {
        match self {
            Self::Common(p) => EngineProposal::entries_to_lock(p),
            Self::CardGroup(_) => Vec::new(),
        }
    }

    fn counterparty_ledgers(&self) -> Vec<i64> {
        match self {
            Self::Common(p) => EngineProposal::counterparty_ledgers(p),
            Self::CardGroup(CardGroupProposal::CardGroup {
                counterparty_account_id,
                ..
            }) => vec![*counterparty_account_id],
        }
    }

    fn check_shape(&self) -> Result<(), String> {
        match self {
            Self::Common(p) => EngineProposal::check_shape(p),
            Self::CardGroup(CardGroupProposal::CardGroup {
                bank_transaction_ids,
                rule_id,
                counterparty_account_id,
                vat_code_id,
            }) => {
                vat_code_id_positif(*vat_code_id, "card_group")?;
                if bank_transaction_ids.is_empty() {
                    return Err("bankTransactionIds est vide (type='card_group')".into());
                }
                if bank_transaction_ids.iter().any(|id| *id <= 0)
                    || *rule_id <= 0
                    || *counterparty_account_id <= 0
                {
                    return Err(
                        "chaque identifiant doit être strictement positif (type='card_group')"
                            .into(),
                    );
                }
                Ok(())
            }
        }
    }

    fn accept<'a, 't>(
        &'a self,
        tx: &'a mut sqlx::Transaction<'t, MySql>,
        ctx: &'a AcceptContext<'a>,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderAccepted, Refusal>> + Send + 'a>>
    where
        't: 'a,
    {
        match self {
            Self::Common(p) => Box::pin(provider_accept::accept_common(tx, ctx, p)),
            Self::CardGroup(CardGroupProposal::CardGroup {
                bank_transaction_ids,
                rule_id,
                counterparty_account_id,
                vat_code_id,
            }) => Box::pin(accept_card_group(
                tx,
                ctx,
                bank_transaction_ids,
                *rule_id,
                *counterparty_account_id,
                ChoixTva::du_corps(*vat_code_id),
            )),
        }
    }
}

/// Un refus d'une ligne du groupe, ramené à la transaction que nomme la
/// proposition (la première de la liste) : sinon il disparaîtrait de la
/// réponse (en-tête du trait `EngineProposal`).
fn naming(primary: i64, r: Refusal) -> Refusal {
    match r {
        Refusal::Failed(mut f) => {
            f.bank_transaction_id = primary;
            Refusal::Failed(f)
        }
        abort => abort,
    }
}

/// Une ligne de l'écriture d'un paiement groupé.
fn entry_line(
    account_id: i64,
    debit: Decimal,
    credit: Decimal,
    foreign: Option<ForeignAmount>,
) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign,
        vat: None,
    }
}

/// `card_group` : un paiement par carte converti, en **une** écriture
/// (amendement A-1). Rejugement sous les verrous : chaque ligne en attente,
/// sur un compte du compte Wise, de genre frais ou autre ; l'ensemble des
/// lignes en attente du paiement, relu, égal à la proposition et toujours
/// écrivable (sinon périmée, `card_group_changed`) ; la règle active, de même
/// contrepartie, qui correspond toujours à la ligne principale (sinon
/// `rule_no_longer_matches`). Contrepartie : celle d'une règle, en CHF
/// (`COUNTERPARTY_CURRENCY_MISMATCH`), jamais le compte du plan d'un solde.
/// Frais (`FEE-CARD-…`) : au compte de frais de son solde, contrôlé comme
/// celui d'un frais isolé ; un solde à frais sans compte de frais refuse le
/// groupe (`PROVIDER_PROPOSAL_STALE`, `reason` `fee_account_missing`,
/// `bankAccountIds`), aucun compte n'est deviné.
/// Écriture : la charge au montant du marchand, chaque solde crédité de sa
/// part, frais compris (cours mensuel retenu pour un solde en devise), chaque
/// frais au débit de son compte de frais, au même cours, et la différence —
/// le change seul — sur le compte de perte ou de gain de change de la
/// société.
async fn accept_card_group(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    ids: &[i64],
    rule_id: i64,
    counterparty_account_id: i64,
    choix: ChoixTva,
) -> Result<ProviderAccepted, Refusal> {
    let primary = ids[0];
    let card_or_fee = |k| matches!(k, ProviderKind::Fee | ProviderKind::Other);
    let mut lines: Vec<BankTransaction> = Vec::with_capacity(ids.len());
    let mut ledgers: HashMap<i64, (i64, String)> = HashMap::new();
    for id in ids {
        // `rejudge_writing` : une ligne déjà comptabilisée
        // n'est pas réécrite par le groupe (`PROVIDER_TRANSACTION_ALREADY_POSTED`).
        let r = rejudge_writing(tx, ctx, *id, card_or_fee)
            .await
            .map_err(|r| naming(primary, r))?;
        ledgers.insert(
            r.balance.account.id,
            (r.ledger_account_id, r.balance.currency().to_string()),
        );
        lines.push(r.transaction);
    }
    // Le même paiement, et tout le paiement.
    let card_ids: HashSet<&str> = lines.iter().filter_map(wise::card_id_of).collect();
    let [card_id] = card_ids.into_iter().collect::<Vec<_>>()[..] else {
        return Err(stale(primary, "card_group_changed"));
    };
    let wanted = vec![
        card_id.to_string(),
        format!("{}{card_id}", wise::FEE_PREFIX),
    ];
    let own: Vec<i64> = ctx.balances.keys().copied().collect();
    let current = reads::pending_by_transaction_ids(&mut **tx, ctx.company_id, &own, &wanted)
        .await
        .map_err(|e| db_refusal(primary, e))?;
    let current_ids: HashSet<i64> = current.iter().map(|t| t.id).collect();
    let proposed: HashSet<i64> = ids.iter().copied().collect();
    if current_ids != proposed {
        return Err(stale(primary, "card_group_changed"));
    }
    let groups = wise::card_groups(&lines);
    let [group] = groups.as_slice() else {
        return Err(stale(primary, "card_group_changed"));
    };
    let CardGroupJudgement::Valid { merchant_chf } = group.judgement else {
        return Err(stale(primary, "card_group_changed"));
    };
    let principal = group.principal();
    // Une part déjà rapprochée, une ligne peut-être pas encore importée : le
    // même jugement que la revue.
    let blocker = card_group_blocker(
        &mut *tx,
        ctx.company_id,
        ctx.balances.iter().map(|(id, b)| (*id, b.currency())),
        group,
    )
    .await
    .map_err(|e| db_refusal(primary, e))?;
    if let Some((reason, extra)) = blocker {
        let mut details = serde_json::json!({ "reason": reason });
        merge(&mut details, extra);
        return Err(failed(primary, PROVIDER_PROPOSAL_STALE, details));
    }
    // Un frais sans compte de frais : le même motif que la revue, rejugé sur
    // les réglages relus sous les verrous.
    let fee_account_of = |id: i64| {
        ctx.balances
            .get(&id)
            .and_then(|b| b.account.provider_settings.fee_account_id)
    };
    let missing = fee_accounts_missing(group, fee_account_of);
    if !missing.is_empty() {
        return Err(failed(
            primary,
            PROVIDER_PROPOSAL_STALE,
            serde_json::json!({
                "reason": REVIEW_FEE_ACCOUNT_MISSING,
                "bankAccountIds": missing,
            }),
        ));
    }

    // La règle, rejugée sur la ligne principale.
    let rule: Option<ReconciliationRule> =
        reconciliation_rules::find_by_id_for_company(&mut **tx, ctx.company_id, rule_id)
            .await
            .map_err(|e| db_refusal(primary, e))?;
    let Some(rule) = rule.filter(|r| {
        r.active
            && r.counterparty_account_id == counterparty_account_id
            && rule_matches(r, principal)
    }) else {
        return Err(stale(primary, "rule_no_longer_matches"));
    };
    for (ledger, _) in ledgers.values() {
        if *ledger == counterparty_account_id {
            return Err(Refusal::Failed(
                counterparty_is_bank_ledger_failed_proposal(primary),
            ));
        }
    }
    let principal_ledger = ledgers
        .get(&principal.bank_account_id)
        .map(|(l, _)| *l)
        .unwrap_or_default();
    let compte = check_counterparty_account(
        tx,
        ctx,
        primary,
        counterparty_account_id,
        principal_ledger,
        CounterpartyRule::Rule,
    )
    .await?;
    if let Some(c) = compte.currency.as_deref()
        && c != BASE_CURRENCY
    {
        return Err(failed(
            primary,
            "COUNTERPARTY_CURRENCY_MISMATCH",
            serde_json::json!({
                "accountId": counterparty_account_id,
                "accountCurrency": c,
                "transactionCurrency": BASE_CURRENCY,
            }),
        ));
    }
    if let Some(pid) = rule.default_project_id
        && let Err(e) = projects::validate_taggable_in_tx(tx, ctx.company_id, &[pid]).await
    {
        if kesh_db::retry::is_deadlock_error(&e) {
            return Err(Refusal::Abort(e));
        }
        return Err(Refusal::Failed(project_error_to_failed_proposal(
            primary,
            Some(pid),
            e,
        )));
    }

    // Le compte de frais de chaque solde qui porte un frais : le contrôle d'un
    // frais isolé (`accept_fee` : compte de charge actif, imputable, jamais le
    // compte du plan du solde) ; sa devise, comme pour un frais isolé, ne
    // porte le montant en devise que si c'est celle du solde.
    let fees = wise::fees_by_account(&group.lines);
    let mut fee_accounts: HashMap<i64, (i64, Option<String>)> = HashMap::new();
    for account in fees.keys() {
        let (Some(fee_account_id), Some((ledger, _))) =
            (fee_account_of(*account), ledgers.get(account))
        else {
            return Err(stale(primary, "card_group_changed"));
        };
        let fee_currency = check_counterparty(
            tx,
            ctx,
            primary,
            fee_account_id,
            *ledger,
            CounterpartyRule::Expense,
        )
        .await?;
        fee_accounts.insert(*account, (fee_account_id, fee_currency));
    }

    // Les lignes : la charge, la part de chaque solde, le frais au compte de
    // frais, la différence (le change seul) à la perte ou au gain de change.
    let date = payment_date(principal);
    let mut entry_lines = vec![entry_line(
        counterparty_account_id,
        merchant_chf,
        Decimal::ZERO,
        None,
    )];
    let mut fee_lines = Vec::new();
    let mut credited = Decimal::ZERO;
    let mut fees_chf = Decimal::ZERO;
    for (account, share) in wise::shares_by_account(&group.lines) {
        let Some((ledger, currency)) = ledgers.get(&account) else {
            return Err(stale(primary, "card_group_changed"));
        };
        let fee = fees.get(&account).copied();
        let rate = if currency == BASE_CURRENCY {
            None
        } else {
            Some(month_rate(tx, ctx.company_id, primary, currency, date).await?)
        };
        // Un montant du solde, en CHF (au cours mensuel retenu pour une
        // devise) et en devise.
        let in_chf = |amount: Decimal| -> Result<(Decimal, Option<ForeignAmount>), Refusal> {
            let Some(rate) = &rate else {
                return Ok((amount, None));
            };
            let chf = kesh_core::accounting::fx::fx_chf(&amount, &rate.rate).map_err(|e| {
                tracing::warn!(
                    error = ?e,
                    currency = %currency,
                    bank_transaction_id = primary,
                    "montant du solde en CHF impossible au cours mensuel"
                );
                failed(
                    primary,
                    "FX_RATE_INVALID",
                    serde_json::json!({ "currency": currency, "message": FX_RATE_INVALID_MESSAGE }),
                )
            })?;
            Ok((
                chf,
                Some(ForeignAmount {
                    declared_currency: None,
                    amount,
                    rate: rate.rate,
                    source: Some(rate.source),
                    rate_derived: false,
                }),
            ))
        };
        let (chf, foreign) = in_chf(share)?;
        credited += chf;
        entry_lines.push(entry_line(*ledger, Decimal::ZERO, chf, foreign));
        if let Some(fee) = fee
            && let Some((fee_account_id, fee_currency)) = fee_accounts.get(&account)
        {
            let (fee_chf, fee_foreign) = in_chf(fee)?;
            let fee_foreign =
                fee_foreign.filter(|_| fee_currency.as_deref() == Some(currency.as_str()));
            // Un frais nul en CHF (arrondi) n'a pas de ligne : il reste dans
            // la différence.
            if !fee_chf.is_zero() {
                fees_chf += fee_chf;
                fee_lines.push(entry_line(
                    *fee_account_id,
                    fee_chf,
                    Decimal::ZERO,
                    fee_foreign,
                ));
            }
        }
    }
    entry_lines.extend(fee_lines);
    let difference = credited - merchant_chf - fees_chf;
    if !difference.is_zero() {
        let (gain, loss) = reads::fx_difference_accounts(&mut **tx, ctx.company_id)
            .await
            .map_err(|e| db_refusal(primary, e))?;
        let (field, account) = if difference > Decimal::ZERO {
            (FxAccountField::Loss, loss)
        } else {
            (FxAccountField::Gain, gain)
        };
        let Some(account) = account else {
            return Err(entry_refusal(
                primary,
                DbError::FxAccountInvalid {
                    field,
                    reason: FxAccountReason::Missing,
                    holder_account_id: None,
                },
            ));
        };
        entry_lines.push(if difference > Decimal::ZERO {
            entry_line(account, difference, Decimal::ZERO, None)
        } else {
            entry_line(account, Decimal::ZERO, -difference, None)
        });
    }
    // Story 82-5a (AC-3) — la ligne de charge (indice 0, toujours en CHF) reçoit
    // le code choisi ou proposé ; les frais et l'écart de change ne sont jamais
    // codés (C-82-5-12).
    let mut codage =
        provider_accept::codage_de_contrepartie(tx, ctx, primary, &compte, date, choix).await?;
    appliquer_codage(&mut entry_lines, 0, &mut codage, 1)
        .map_err(|r| provider_accept::refus_de_codage(primary, r))?;
    let description: String = (ctx.spec.entry_label)(EntryKind::Rule, ctx.account, principal)
        .chars()
        .take(DESCRIPTION_MAX_CHARS)
        .collect();
    let new = NewJournalEntry {
        company_id: ctx.company_id,
        entry_date: date,
        journal: Journal::Banque,
        description,
        project_id: rule.default_project_id,
        lines: entry_lines,
    };
    let fiscal_year = fiscal_years::find_open_covering_date(tx, ctx.company_id, date)
        .await
        .map_err(|e| db_refusal(primary, e))?;
    let Some(fiscal_year) = fiscal_year else {
        return Err(failed(
            primary,
            "RECONCILIATION_FISCAL_YEAR_CLOSED",
            serde_json::json!({ "entryDate": date.to_string() }),
        ));
    };
    // Flux de rapprochement : garde de postabilité désactivée (14-3b, D-A0),
    // la contrepartie est contrôlée avant.
    let ecrite = journal_entries::create_in_tx(tx, fiscal_year.id, ctx.acteur, new, false)
        .await
        .map_err(|e| entry_refusal(primary, e))?;
    let entry_id = ecrite.entry.id;
    codage.avertissements = ecrite.vat_warnings.iter().map(avertissement_json).collect();
    for t in &group.lines {
        mark_reconciled(tx, ctx, t, entry_id)
            .await
            .map_err(|r| naming(primary, r))?;
    }
    let accepted =
        ProviderAccepted::sans_tva("card_group", group.ids(), vec![entry_id], Some(rule_id))
            .avec_codage(&codage);
    record_rule_applied(
        tx,
        ctx,
        &rule,
        principal,
        entry_id,
        accepted.vat_audit.as_ref(),
    )
    .await
    .map_err(|r| naming(primary, r))?;
    Ok(accepted)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un groupe sans entrée dans `shown` (ou sans identifiant) est une
    /// erreur interne, non des lignes vides.
    #[test]
    fn groupe_sans_lignes_d_affichage_est_une_erreur_interne() {
        let shown = HashMap::new();
        assert!(matches!(
            card_group_display(&[7, 8], &shown),
            Err(AppError::Internal(_))
        ));
        assert!(matches!(
            card_group_display(&[], &shown),
            Err(AppError::Internal(_))
        ));
    }

    /// Le groupe connu rend ses lignes et son montant.
    #[test]
    fn groupe_connu_rend_ses_lignes() {
        let mut shown = HashMap::new();
        shown.insert(7, (Vec::new(), "12.50".to_string()));
        let (lines, amount) = card_group_display(&[7, 8], &shown).expect("connu");
        assert!(lines.is_empty());
        assert_eq!(amount, "12.50");
    }

    /// #1851 — le compte de contrepartie d'un paiement par carte et celui d'une
    /// règle sont déclarés au moteur, qui en verrouille les comptes bancaires.
    #[test]
    fn contreparties_declarees_au_moteur() {
        let groupe = WiseProposal::CardGroup(CardGroupProposal::CardGroup {
            bank_transaction_ids: vec![7, 8],
            rule_id: 3,
            counterparty_account_id: 4,
            vat_code_id: None,
        });
        assert_eq!(groupe.counterparty_ledgers(), [4]);
        let regle = WiseProposal::Common(Proposal::Rule {
            bank_transaction_id: 9,
            rule_id: 3,
            counterparty_account_id: 5,
            vat_code_id: None,
        });
        assert_eq!(regle.counterparty_ledgers(), [5]);
    }

    /// Un groupe absent de `shown` rend l'erreur interne avec la proposition
    /// de repli (revue P2 de la 39-11d2, LOW-A) : c'est elle que
    /// [`build_wise_review`] garde pour jeter la revue ; l'ignorer rendrait
    /// visible une proposition sans lignes ni montant.
    #[test]
    fn groupe_absent_de_shown_rend_l_erreur_interne() {
        let shown = HashMap::new();
        let p = WiseProposal::CardGroup(CardGroupProposal::CardGroup {
            bank_transaction_ids: vec![7, 8],
            rule_id: 3,
            counterparty_account_id: 4,
            vat_code_id: None,
        });
        let (review, error) = to_review_proposal(p, &shown);
        assert!(
            matches!(error, Some(AppError::Internal(_))),
            "erreur interne attendue, obtenu {error:?}"
        );
        assert!(matches!(
            review,
            WiseReviewProposal::CardGroup(CardGroupReview { ref lines, ref merchant_amount, .. })
                if lines.is_empty() && merchant_amount.is_empty()
        ));

        // Une proposition commune n'a pas besoin de `shown` : aucune erreur.
        let common = WiseProposal::Common(Proposal::Rule {
            bank_transaction_id: 9,
            rule_id: 3,
            counterparty_account_id: 4,
            vat_code_id: None,
        });
        let (_, error) = to_review_proposal(common, &shown);
        assert!(error.is_none(), "aucune erreur attendue, obtenu {error:?}");
    }
}
