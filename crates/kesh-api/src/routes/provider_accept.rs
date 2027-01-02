//! **Moteur commun** de la revue et de l'acceptation d'un compte de
//! prestataire de paiement — Story 38-11c2 (AC-5 à AC-9), servi tel quel à
//! PayPal (`routes::paypal`), Wise (39-11c) et Stripe (40-7c).
//!
//! ⛔ **Aucun nom de prestataire et aucune route ici** (NFR-38-11c2-3) : chaque
//! prestataire a son module de routes, mince, qui passe son paramétrage
//! ([`ProviderSpec`]) aux fonctions de ce module. Les codes d'erreur propres au
//! moteur sont génériques (`PROVIDER_*`).
//!
//! # Revue ([`load_review_in_tx`], [`review`])
//!
//! Lectures ordinaires dans **une** transaction de lecture, puis
//! [`build_review`] (pur). Refus : `404 PROVIDER_ACCOUNT_NOT_FOUND`, `404
//! FISCAL_YEAR_NOT_FOUND`. Rien n'est écrit.
//!
//! # Acceptation ([`prepare_accept`], [`accept_once`], [`PreparedAccept::finish`])
//!
//! 1. **Pré-vol**, sur le pool, hors verrou ([`prepare_accept`]) : `400` global
//!    pour un corps vide, de plus de `MAX_IN_CLAUSE_IDS` propositions, portant
//!    deux fois la même transaction (les deux d'une conversion comptent) ou
//!    mal formé ; `404 PROVIDER_ACCOUNT_NOT_FOUND`. Les transactions inconnues,
//!    d'une autre société ou hors du compte de prestataire vont en `failed[]`
//!    (`BANK_TRANSACTION_NOT_FOUND`). Les comptes bancaires à verrouiller sont
//!    ceux des transactions restantes, ceux que lie le compte du plan d'une
//!    contrepartie ([`EngineProposal::counterparty_ledgers`], #1851 : le compte
//!    bancaire où arrive un retrait), et les comptes supplémentaires que
//!    déclare le prestataire. Un compte lié à la contrepartie **après** le
//!    pré-vol n'est pas verrouillé : la proposition est périmée sous les
//!    verrous (`provider_settings_changed`).
//! 2. **Une tentative** ([`accept_once`]) : les verrous nommés (identifiants
//!    croissants), puis une transaction sur la même connexion, conclue
//!    **avant** qu'ils soient rendus (`with_account_locks_past_commit`) ; et,
//!    **avant toute lecture ordinaire**, les écritures que désignent les
//!    rattachements du lot prises `FOR UPDATE`
//!    (`reconciliation_link::lock_entries_for_update`, voir
//!    [`EngineProposal::entries_to_lock`]) : la vue de la transaction naît
//!    après l'attente d'une contre-passation, d'une modification ou d'un
//!    rattachement concurrent de ces écritures, que l'étape 4.4 de
//!    `link_entry_in_tx` voit donc (revue P1 de la 38-11c2, H1) ; relecture des
//!    réglages du prestataire sous les verrous nommés — une lecture
//!    **ordinaire** : ces verrous ne couvrent pas `PUT /bank-accounts/{id}`, et
//!    un changement concurrent du compte de frais n'est pas sérialisé (la garde
//!    `PROVIDER_ACCOUNT_IN_USE` protège, elle, le libellé et le compte lié). Une
//!    proposition `fee` compare le compte de frais relu à celui de la revue
//!    (`provider_settings_changed`) ; un `card_group` écrit au compte de frais
//!    relu, sans comparaison, rejugé actif, imputable et de charge ; puis un
//!    **point de sauvegarde par proposition** ; chaque proposition **rejuge** son
//!    classement sous les verrous (sinon `failed[]`
//!    [`PROVIDER_PROPOSAL_STALE`]) et écrit. En **dernier acte**, les comptes
//!    bancaires du lot **hors du compte de prestataire** (la destination d'un
//!    versement Stripe, la banque d'un retrait) sont relus sous verrou partagé
//!    ([`accounts_changed`], #1541) : les verrous nommés n'excluent pas
//!    `PUT /bank-accounts/{id}`, une clôture ni un archivage. Changés depuis
//!    la lecture du début, tout le lot est annulé et **rejoué** sur leur
//!    nouvel état : chaque proposition y est rejugée, aucune n'est refusée
//!    sans raison. Inchangés, ils le restent jusqu'au commit. Commit, verrous
//!    rendus.
//! 3. Le gestionnaire du prestataire enveloppe la tentative dans
//!    `crate::retry::retry_app_on_deadlock` (jamais `retry_with`, réservée à
//!    `reconciliation::post_accept`).
//!
//! ⚠️ **Interblocage, piège du patron par proposition.** Un 1213 levé *dans*
//! une proposition a annulé **toute** la transaction (InnoDB) : le ranger en
//! `failed[]` puis faire `ROLLBACK TO SAVEPOINT` échouerait en 1305, que
//! `retry_app_on_deadlock` ne rejoue pas. Toute erreur de base d'une
//! proposition passe donc par [`db_refusal`], qui teste
//! `kesh_db::retry::is_deadlock_error` **avant** tout `ROLLBACK TO SAVEPOINT`
//! et la rend [`Refusal::Abort`] ; [`run_batch`] la remonte aussitôt en
//! `ReconciliationError::Db(DbError::Sqlx(_))`, traverse `with_account_locks_past_commit`,
//! et [`accept_once`] la rend `AppError::Database(DbError::Sqlx(_))`, que
//! `is_app_deadlock` reconnaît : l'enveloppe rejoue toute l'opération, verrous
//! repris ; **jamais** un interblocage dans `failed[]`. Contrepartie : sans le
//! filet du 1305 de `post_accept`, un interblocage converti en refus avant ce
//! test finirait en 500 au `ROLLBACK TO SAVEPOINT` (test d'interblocage par
//! genre, `paypal_reconciliation_e2e.rs`).
//!
//! # Écritures ([`write_provider_entry`])
//!
//! Journal Banque, date de la transaction, deux lignes : compte du plan du
//! compte de prestataire et contrepartie, sens selon le signe. La ligne du
//! compte de prestataire est **en devise** si son compte du plan en a une, au
//! **cours mensuel retenu** par la société pour le mois (cours absent →
//! `RATE_UNAVAILABLE`) ; la contrepartie porte le même CHF, et, si elle est de
//! la même devise, le même montant en devise et le même cours.
//!
//! **Code TVA** *(Story 82-5a)* : pour `fee` et `rule`, la ligne de
//! contrepartie reçoit le code que choisit le corps (`vatCodeId`) ou, à défaut,
//! celui que propose le défaut de son compte, et, en méthode effective, la ligne
//! de TVA tirée du montant TVA comprise (`routes::contrepartie_tva`) ; une
//! contrepartie sans défaut s'écrit en deux lignes, sans code, comme avant ; une
//! contrepartie en devise n'est jamais codée. `withdrawal`, le versement Stripe
//! et la conversion ne sont pas codés (virements entre comptes propres).
//! Après l'écriture, la transaction passe `reconciled` par
//! `reconciliation::mark_reconciled_in_tx`. Une trace
//! `provider.proposal_accepted` par proposition acceptée, sous l'acteur.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;

use axum::Json;
use axum::extract::{FromRequest, Request};
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use kesh_core::exchange_rates::{RateKind, first_of_month};
use kesh_db::entities::audit_log::{Acteur, NewAuditLogEntry};
use kesh_db::entities::bank_transaction::BankTransaction;
use kesh_db::entities::{
    BankAccount, ForeignAmount, Journal, NewJournalEntry, NewJournalEntryLine, RateProvenance,
};
use kesh_db::errors::{DbError, FxAccountField, FxAccountReason};
use kesh_db::repositories::bank_accounts::{self, BASE_CURRENCY, ProviderBalance};
use kesh_db::repositories::exchange_rates::find_company_rate_in_tx;
use kesh_db::repositories::journal_entry_conversions::{
    ConversionErrorKind, create_provider_conversion_in_tx,
};
use kesh_db::repositories::reconciliation_link::{
    self, LinkEntryRequest, LinkRefusal, link_entry_in_tx, lock_entries_for_update,
};
use kesh_db::repositories::vat_lines::avertissement_json;
use kesh_db::repositories::{
    audit_log, fiscal_years, journal_entries, projects, provider_review as reads,
    reconciliation as reconciliation_repo, reconciliation_rules,
};
use kesh_db::retry::is_deadlock_error;
use kesh_reconciliation::conversion::{ConversionSide, PlanError, SourceRate, plan_conversion};
use kesh_reconciliation::mutex::with_account_locks_past_commit;
use kesh_reconciliation::provider_review::{
    ENTRY_DESCRIPTION_MAX_CHARS, EntryKind, FAILED_ALREADY_POSTED, FreeNames, Proposal,
    ProviderAccount, ProviderKind, ProviderSpec, Review, ReviewFinding, ReviewInput,
    ReviewProposal, SaleEntry, SaleMovement, admits_link, admits_rule, build_review,
    conversion_halves, counts, first_naming_entry, names_another, pair_conversion, payment_date,
};
use kesh_reconciliation::{ReconciliationError, rule_matches};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::MySql;

use super::contrepartie_tva::{
    ChoixTva, Codage, CompteContrepartie, ContrepartieRevue, EchecCodage, RefusCodage, UsageCodage,
    appliquer_codage, audit_tva, contrepartie_en_devise, refus_interne, remplir_vat_revue,
    resoudre_codage_in_tx, vat_code_id_positif,
};
use super::reconciliation::{
    FailedProposal, account_frozen_failed_proposal, closed_account_failed,
    counterparty_is_bank_ledger_failed_proposal, fx_failed_proposal,
    later_fiscal_year_closed_failed_proposal, non_postable_failed_proposal,
    period_locked_failed_proposal, project_error_to_failed_proposal,
};
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;

/// Code générique d'une proposition **périmée** : son classement ne tient plus
/// sous les verrous (transaction plus en attente, autre genre, autre écriture
/// ou paire, règle qui ne correspond plus, réglages du prestataire changés).
/// Servi tel quel à Wise et Stripe (Q-39-10).
pub const PROVIDER_PROPOSAL_STALE: &str = "PROVIDER_PROPOSAL_STALE";

/// Tentatives d'un lot dont un compte bancaire change pendant l'acceptation
/// ([`accounts_changed`]) ; au-delà, `409 OPTIMISTIC_LOCK_CONFLICT`.
const MAX_SETTINGS_ATTEMPTS: u32 = 3;

/// Délai d'attente du verrou nommé de chaque compte, en secondes (celui de la
/// réconciliation).
const LOCK_TIMEOUT_SECS: u32 = 5;

/// Borne du libellé d'une écriture, en caractères (celle des écritures de la
/// réconciliation, `accept_one_rule`) : la constante commune.
const DESCRIPTION_MAX_CHARS: usize = ENTRY_DESCRIPTION_MAX_CHARS;

// ---------------------------------------------------------------------------
// Revue
// ---------------------------------------------------------------------------

/// Paramètres de `GET /api/v1/<prestataire>/review`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewQuery {
    /// Libellé du compte du prestataire.
    pub account: String,
    /// Exercice revu.
    pub fiscal_year_id: i64,
}

/// Réponse de la revue — la forme que reprennent Wise et Stripe. Générique
/// en `P`, le type de proposition (voir [`ReviewProposal`]) : Stripe y sert
/// sa proposition `payout` (40-7c AC-4 d).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewResponse<P = Proposal> {
    /// Libellé du compte, tel que demandé.
    pub account: String,
    /// Exercice revu.
    pub fiscal_year_id: i64,
    /// Propositions.
    pub proposals: Vec<ReviewProposal<P>>,
    /// Écarts.
    pub gaps: Vec<ReviewFinding>,
    /// Lignes à examiner.
    pub to_review: Vec<ReviewFinding>,
    /// Décomptes.
    pub counts: BTreeMap<&'static str, usize>,
    /// Story 110-4 (#1850) — les montants identiques déjà comptabilisés sur un
    /// autre compte bancaire (information) ; liste vide quand rien.
    pub same_amount_received: Vec<SameAmountReceivedView>,
}

impl<P> ReviewResponse<P> {
    /// La réponse d'une revue (triée par l'appelant, [`Review::sort`]).
    pub fn of(
        account: String,
        fiscal_year_id: i64,
        review: Review<P>,
        same_amount_received: Vec<SameAmountReceivedView>,
    ) -> Self {
        let counts = counts(&review);
        Self {
            account,
            fiscal_year_id,
            proposals: review.proposals,
            gaps: review.gaps,
            to_review: review.to_review,
            counts,
            same_amount_received,
        }
    }
}

/// Ce qu'a lu une revue, rendu au prestataire avec elle pour qu'il décide ses
/// genres propres ([`Review::specific`]).
#[derive(Debug)]
pub struct LoadedReview {
    /// La revue commune.
    pub review: Review,
    /// Les comptes bancaires du compte de prestataire.
    pub balances: Vec<ProviderBalance>,
    /// Les transactions pending revues.
    pub pending: Vec<BankTransaction>,
    /// Celles qui sont **déjà comptabilisées** de l'autre côté : transaction →
    /// écriture ([`already_posted_entries`]). La revue commune s'en sert pour
    /// les genres qui écrivent ; un prestataire qui décide d'un genre propre
    /// qui écrit la lit ici (`ReviewFinding::already_posted`).
    pub already_posted: HashMap<i64, i64>,
}

/// Les comptes du prestataire, en paramètre de la revue pure.
fn provider_accounts(balances: &[ProviderBalance]) -> Vec<ProviderAccount> {
    balances
        .iter()
        .map(|b| ProviderAccount {
            bank_account_id: b.account.id,
            ledger_account_id: b.account.journal_account_id,
            currency: b.currency().to_string(),
            fee_account_id: b.account.provider_settings.fee_account_id,
        })
        .collect()
}

/// Les écritures de vente (AC-5) à partir des lignes lues : regroupées par
/// écriture, gardées si l'une de leurs lignes est au débit d'un des comptes du
/// plan, mouvement compté dans la devise de chaque compte.
fn sale_entries_of(
    lines: Vec<reads::SaleEntryLine>,
    currencies: &HashMap<i64, String>,
) -> Vec<SaleEntry> {
    let mut out: Vec<SaleEntry> = Vec::new();
    let mut has_debit: Vec<bool> = Vec::new();
    for l in lines {
        let currency = currencies
            .get(&l.account_id)
            .cloned()
            .unwrap_or_else(|| BASE_CURRENCY.to_string());
        let amount = if currency == BASE_CURRENCY {
            l.chf_movement
        } else {
            l.currency_movement
        };
        let movement = SaleMovement {
            ledger_account_id: l.account_id,
            currency,
            amount,
        };
        let debit = l.debit_total > Decimal::ZERO;
        match out.last_mut() {
            Some(e) if e.journal_entry_id == l.journal_entry_id => {
                e.movements.push(movement);
                if let Some(flag) = has_debit.last_mut() {
                    *flag |= debit;
                }
            }
            _ => {
                out.push(SaleEntry {
                    journal_entry_id: l.journal_entry_id,
                    entry_number: l.entry_number,
                    entry_date: l.entry_date,
                    description: l.description,
                    movements: vec![movement],
                    linked: l.linked != 0,
                });
                has_debit.push(debit);
            }
        }
    }
    out.into_iter()
        .zip(has_debit)
        .filter_map(|(e, d)| d.then_some(e))
        .collect()
}

/// Les lectures et la revue commune, **dans la transaction de lecture** de
/// l'appelant (Wise et Stripe y ajoutent leurs lectures propres, dans le même
/// instantané). Refus : `404 PROVIDER_ACCOUNT_NOT_FOUND`, `404
/// FISCAL_YEAR_NOT_FOUND`.
pub async fn load_review_in_tx(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    spec: &ProviderSpec,
    account: &str,
    fiscal_year_id: i64,
) -> Result<LoadedReview, AppError> {
    let balances =
        bank_accounts::list_provider_balances(&mut **tx, company_id, spec.provider, account)
            .await?;
    if balances.is_empty() {
        return Err(AppError::ProviderAccountNotFound {
            account: account.to_string(),
        });
    }
    let fiscal_year = reads::find_fiscal_year(&mut **tx, company_id, fiscal_year_id)
        .await?
        .ok_or(AppError::ReportFiscalYearNotFound { fiscal_year_id })?;

    let accounts = provider_accounts(&balances);
    let ledger_currencies: HashMap<i64, String> = balances
        .iter()
        .filter_map(|b| {
            b.account
                .journal_account_id
                .map(|l| (l, b.currency().to_string()))
        })
        .collect();
    let mut ledger_ids: Vec<i64> = ledger_currencies.keys().copied().collect();
    ledger_ids.sort_unstable();
    let own_ids: Vec<i64> = balances.iter().map(|b| b.account.id).collect();

    let pending = reads::pending_in_period(
        &mut **tx,
        company_id,
        &own_ids,
        fiscal_year.start_date,
        fiscal_year.end_date,
    )
    .await?;
    let linked_accounts =
        reads::bank_accounts_on_ledgers(&mut **tx, company_id, &ledger_ids).await?;
    let all_linked =
        reads::transactions_of_accounts(&mut **tx, company_id, &linked_accounts).await?;
    let lines = reads::sale_entries(&mut **tx, company_id, fiscal_year.id, &ledger_ids).await?;
    let sales = sale_entries_of(lines, &ledger_currencies);
    let rules = reconciliation_rules::find_active_for_company(&mut **tx, company_id).await?;
    let rule_account_ids = reads::rule_account_ids(&mut **tx, company_id).await?;
    let primary = reads::primary_ledger_account_id(&mut **tx, company_id).await?;
    let already_posted = already_posted_entries(
        tx,
        company_id,
        spec,
        &balances.iter().collect::<Vec<_>>(),
        &pending,
    )
    .await?;

    let review = build_review(
        &ReviewInput {
            accounts: &accounts,
            pending: &pending,
            all_linked_accounts_transactions: &all_linked,
            sale_entries: &sales,
            rules: &rules,
            rule_account_ids: &rule_account_ids,
            primary_ledger_account_id: primary,
            already_posted: &already_posted,
        },
        spec,
    );
    Ok(LoadedReview {
        review,
        balances,
        pending,
        already_posted,
    })
}

/// Les transactions **déjà comptabilisées** parmi `transactions` (correctif
/// « une transaction de prestataire n'est écrite qu'une fois », #1538, #2302) :
/// identifiant de la transaction → écriture. **La seule décision**, pour la
/// revue (toute sa page), pour [`rejudge_writing`] et pour
/// [`accept_link_entry`] (leur seule transaction, sous les verrous du lot).
///
/// Pour chaque compte bancaire de `balances` lié à un compte du plan, la
/// présélection lue en une fois ([`reconciliation_link::posted_elsewhere_for_page`] :
/// les écritures vivantes, hors règlement, dont le mouvement sur ce compte du
/// plan égale le montant de la transaction), puis l'écriture retenue
/// ([`first_naming_entry`]) : celle de **l'autre côté** qui nomme la
/// transaction, sinon celle, **libre**, qui la nomme ([`FreeNames`]), sinon le
/// repli prudent.
async fn already_posted_entries(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    spec: &ProviderSpec,
    balances: &[&ProviderBalance],
    transactions: &[BankTransaction],
) -> Result<HashMap<i64, i64>, DbError> {
    struct Found<'t> {
        t: &'t BankTransaction,
        ledger: i64,
        /// Rapprochées de l'autre côté.
        elsewhere: Vec<reconciliation_link::PostedEntry>,
        /// L'écriture libre qui nomme `t`.
        free_named: Option<i64>,
    }
    let mut found: Vec<Found<'_>> = Vec::new();
    for b in balances {
        let Some(ledger) = b.account.journal_account_id else {
            continue;
        };
        let page: Vec<BankTransaction> = transactions
            .iter()
            .filter(|t| t.bank_account_id == b.account.id)
            .cloned()
            .collect();
        if page.is_empty() {
            continue;
        }
        let mut posted = reconciliation_link::posted_elsewhere_for_page(
            &mut **tx,
            company_id,
            b.account.id,
            ledger,
            b.currency(),
            &page,
        )
        .await?;
        let free = FreeNames::new(spec, &posted.free);
        for t in transactions
            .iter()
            .filter(|t| t.bank_account_id == b.account.id)
        {
            let elsewhere = posted.elsewhere.remove(&t.id).unwrap_or_default();
            let free_named = free.nearest(spec, t);
            if !elsewhere.is_empty() || free_named.is_some() {
                found.push(Found {
                    t,
                    ledger,
                    elsewhere,
                    free_named,
                });
            }
        }
    }
    let mut entry_ids: Vec<i64> = found
        .iter()
        .flat_map(|f| f.elsewhere.iter().map(|e| e.journal_entry_id))
        .collect();
    entry_ids.sort_unstable();
    entry_ids.dedup();
    let linked = linked_to_entries(tx, company_id, &entry_ids).await?;
    // `own_keys`, une lecture par compte bancaire (revue de code P1 de la
    // #1660, L-2) : elle ne dépend que du compte de la transaction et de son
    // compte du plan, et une clé de plus, que le compte porte, n'y change
    // rien ; sur les liens de toutes les écritures présélectionnées du compte.
    let mut own_by_account: HashMap<i64, Vec<String>> = HashMap::new();
    for Found { t, ledger, .. } in &found {
        if own_by_account.contains_key(&t.bank_account_id) || !(spec.linkable)((spec.classify)(t)) {
            continue;
        }
        let on_account: Vec<BankTransaction> = linked
            .iter()
            .filter(|p| {
                found.iter().any(|f| {
                    f.t.bank_account_id == t.bank_account_id
                        && f.elsewhere
                            .iter()
                            .any(|e| p.matched_entry_id == Some(e.journal_entry_id))
                })
            })
            .cloned()
            .collect();
        let own = own_keys(tx, company_id, spec, t, *ledger, &on_account).await?;
        own_by_account.insert(t.bank_account_id, own);
    }
    let mut out = HashMap::new();
    for Found {
        t,
        elsewhere,
        free_named,
        ..
    } in found
    {
        let on_entries: Vec<BankTransaction> = linked
            .iter()
            .filter(|p| {
                elsewhere
                    .iter()
                    .any(|e| p.matched_entry_id == Some(e.journal_entry_id))
            })
            .cloned()
            .collect();
        let own = own_by_account
            .get(&t.bank_account_id)
            .map(Vec::as_slice)
            .unwrap_or_default();
        if let Some(entry_id) = first_naming_entry(
            spec,
            t,
            elsewhere
                .iter()
                .map(|e| (e.journal_entry_id, e.description.as_str())),
            &on_entries,
            own,
            free_named,
        ) {
            out.insert(t.id, entry_id);
        }
    }
    Ok(out)
}

/// Les clés ([`ProviderSpec::match_key`]) des transactions de `linked`
/// rapprochées depuis un **autre** compte bancaire que `t` que porte aussi une
/// transaction d'un compte bancaire lié au compte du plan de `t`
/// (`ledger_account_id`, le compte de `t` compris) — le paramètre `own_keys` de
/// [`first_naming_entry`] et de [`names_another`] (#1660 : le nom de l'autre
/// côté d'un virement entre deux comptes du prestataire n'est celui d'une
/// transaction du côté de `t` que si aucun compte de ce côté ne le porte). Le
/// compte du plan, non le seul compte de `t` (revue de code P1 de la #1660,
/// M-1) : deux comptes bancaires peuvent partager un compte du plan, et
/// l'écriture qui nomme la réception de l'un, sous l'identifiant de l'envoi,
/// n'est pas l'autre côté d'une réception de l'autre. Sans lecture quand `t`
/// n'est pas d'un genre admis au rattachement de l'autre côté
/// ([`ProviderSpec::linkable`], seul cas où ces clés comptent) ou qu'aucune de
/// ces transactions n'a de clé. Lectures ordinaires, par tranches.
pub async fn own_keys(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    spec: &ProviderSpec,
    t: &BankTransaction,
    ledger_account_id: i64,
    linked: &[BankTransaction],
) -> Result<Vec<String>, DbError> {
    if !(spec.linkable)((spec.classify)(t)) {
        return Ok(Vec::new());
    }
    let mut keys: Vec<String> = linked
        .iter()
        .filter(|p| p.bank_account_id != t.bank_account_id)
        .filter_map(|p| (spec.match_key)(p).map(str::to_string))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let mut accounts =
        reads::bank_accounts_on_ledgers(&mut **tx, company_id, &[ledger_account_id]).await?;
    if !accounts.contains(&t.bank_account_id) {
        accounts.push(t.bank_account_id);
    }
    let mut out = Vec::new();
    // Chaque clé est liée deux fois (`transaction_id`, `reference`), après
    // les comptes.
    let per_chunk =
        (reconciliation_repo::MAX_IN_CLAUSE_IDS.saturating_sub(accounts.len()) / 2).max(1);
    for chunk in keys.chunks(per_chunk) {
        let found = reads::transactions_by_keys(&mut **tx, company_id, &accounts, chunk).await?;
        out.extend(
            chunk
                .iter()
                .filter(|k| {
                    found
                        .iter()
                        .any(|f| (spec.match_key)(f) == Some(k.as_str()))
                })
                .cloned(),
        );
    }
    Ok(out)
}

/// Les transactions rapprochées des écritures `entry_ids`, lues par tranches
/// de [`reconciliation_repo::MAX_IN_CLAUSE_IDS`] ([`reads::transactions_matched_to_entries`]).
async fn linked_to_entries(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    entry_ids: &[i64],
) -> Result<Vec<BankTransaction>, DbError> {
    let mut out = Vec::new();
    for chunk in entry_ids.chunks(reconciliation_repo::MAX_IN_CLAUSE_IDS) {
        out.extend(reads::transactions_matched_to_entries(&mut **tx, company_id, chunk).await?);
    }
    Ok(out)
}

/// La revue complète d'un prestataire **sans genre propre** (PayPal) : une
/// transaction de lecture, [`load_review_in_tx`], la réponse.
pub async fn review(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    spec: &ProviderSpec,
    query: ReviewQuery,
) -> Result<ReviewResponse, AppError> {
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let loaded = load_review_in_tx(
        &mut tx,
        current_user.company_id,
        spec,
        &query.account,
        query.fiscal_year_id,
    )
    .await;
    // Story 82-5a (AC-7) — le code TVA de chaque `fee` et `rule`, dans la même
    // transaction de lecture.
    let loaded = match loaded {
        Ok(mut l) => remplir_vat_revue(
            &mut tx,
            current_user.company_id,
            &mut l.review,
            &l.balances,
            contrepartie_commune,
        )
        .await
        .map(|_| l),
        Err(e) => Err(e),
    };
    // Story 110-4 (#1850) — la pastille bleue, une fois la revue complète.
    let same_amount_received = match &loaded {
        Ok(l) => {
            received_elsewhere_for_review(
                &mut tx,
                current_user.company_id,
                &l.review,
                contrepartie_debitee_commune,
            )
            .await
        }
        Err(_) => Ok(Vec::new()),
    };
    // Lecture seule : rien à conclure.
    let _ = tx.rollback().await;
    let loaded = loaded?;
    Ok(ReviewResponse::of(
        query.account,
        query.fiscal_year_id,
        loaded.review,
        same_amount_received?,
    ))
}

/// La contrepartie d'une proposition commune dont la ligne peut être codée
/// (Story 82-5a, AC-7) : le compte de frais d'un `fee`, la contrepartie d'une
/// `rule` ; aucune pour les autres genres (C-82-5-2).
pub fn contrepartie_commune(p: &Proposal) -> Option<ContrepartieRevue> {
    match p {
        Proposal::Fee { fee_account_id, .. } => Some(ContrepartieRevue {
            compte_id: *fee_account_id,
            chf_connu: None,
        }),
        Proposal::Rule {
            counterparty_account_id,
            ..
        } => Some(ContrepartieRevue {
            compte_id: *counterparty_account_id,
            chf_connu: None,
        }),
        _ => None,
    }
}

/// Story 110-4 (#1850) — la **pastille bleue** d'une proposition de la revue : un montant
/// identique déjà comptabilisé sur un autre compte bancaire (voir
/// [`received_elsewhere_for_review`]). Un élément de la table
/// `sameAmountReceived` de la réponse, rattaché à sa proposition par
/// `proposedTransactionId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SameAmountReceivedView {
    /// La transaction de la proposition qui porte la pastille.
    pub proposed_transaction_id: i64,
    /// La réception déjà comptabilisée.
    pub bank_transaction_id: i64,
    /// L'écriture qui la comptabilise.
    pub journal_entry_id: i64,
    /// Son numéro (séquentiel par exercice).
    pub entry_number: i64,
    /// La date comptable de la réception.
    pub booking_date: NaiveDate,
    /// Son compte bancaire.
    pub bank_account_id: i64,
    /// Le libellé de ce compte.
    pub bank_account_label: String,
    /// Le montant reçu, deux décimales (chaîne décimale en JSON).
    pub amount: Decimal,
}

/// Les propositions de `review` qui **débitent** un compte bancaire de Kesh,
/// regroupées par compte bancaire de leur transaction : celles dont `quoi`
/// rend le compte du plan débité (`None` : genre sans pastille) et dont le montant
/// est négatif. Partie pure de [`received_elsewhere_for_review`].
pub fn debited_candidates<P>(
    review: &Review<P>,
    quoi: impl Fn(&P) -> Option<i64>,
) -> BTreeMap<i64, Vec<reconciliation_link::DebitedProposal>> {
    let mut out: BTreeMap<i64, Vec<reconciliation_link::DebitedProposal>> = BTreeMap::new();
    for p in &review.proposals {
        let t = &p.transaction;
        if t.amount >= Decimal::ZERO {
            continue;
        }
        let Some(ledger_account_id) = quoi(&p.proposal) else {
            continue;
        };
        out.entry(t.bank_account_id)
            .or_default()
            .push(reconciliation_link::DebitedProposal {
                bank_transaction_id: t.id,
                booking_date: t.date,
                amount: t.amount,
                currency: t.currency.clone(),
                ledger_account_id,
            });
    }
    out
}

/// Story 110-4 (#1850) — la **pastille bleue** d'une revue de prestataire : pour chaque
/// proposition qui débite un compte bancaire de Kesh (`quoi`, voir
/// [`debited_candidates`]), la première réception de montant identique déjà
/// comptabilisée sur un autre compte bancaire du même compte du plan, à cinq
/// jours au plus ([`reconciliation_link::received_elsewhere_for_page`]) ; deux
/// lectures par compte bancaire de proposition, dans la transaction de lecture de la revue, à
/// appeler **après la complétion** de la revue (les versements Stripe et les
/// genres propres de Wise n'existent qu'alors), dans l'ordre des propositions.
/// Une **information** : rien n'est refusé ni confirmé.
pub async fn received_elsewhere_for_review<P>(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    review: &Review<P>,
    quoi: impl Fn(&P) -> Option<i64>,
) -> Result<Vec<SameAmountReceivedView>, AppError> {
    let candidates = debited_candidates(review, quoi);
    let mut found = HashMap::new();
    for (bank_account_id, proposals) in &candidates {
        found.extend(
            reconciliation_link::received_elsewhere_for_page(
                tx,
                company_id,
                *bank_account_id,
                proposals,
            )
            .await
            .map_err(AppError::Database)?,
        );
    }
    Ok(review
        .proposals
        .iter()
        .filter_map(|p| {
            let r = found.remove(&p.transaction.id)?;
            let mut amount = r.amount;
            amount.rescale(2);
            Some(SameAmountReceivedView {
                proposed_transaction_id: p.transaction.id,
                bank_transaction_id: r.bank_transaction_id,
                journal_entry_id: r.journal_entry_id,
                entry_number: r.entry_number,
                booking_date: r.booking_date,
                bank_account_id: r.bank_account_id,
                bank_account_label: r.bank_account_label,
                amount,
            })
        })
        .collect())
}

/// Le compte du plan que débite une proposition **commune** : la contrepartie
/// d'une `rule` ou le retrait PayPal (contrepartie **préremplie**, rien quand
/// elle est vide) ; `None` pour les autres genres (`fee`, `conversion`,
/// `link_entry`).
pub fn contrepartie_debitee_commune(p: &Proposal) -> Option<i64> {
    match p {
        Proposal::Rule {
            counterparty_account_id,
            ..
        } => Some(*counterparty_account_id),
        Proposal::Withdrawal {
            counterparty_account_id,
            ..
        } => *counterparty_account_id,
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Acceptation : corps, réponse, pré-vol
// ---------------------------------------------------------------------------

/// Corps de `POST /api/v1/<prestataire>/accept`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptBody<P = Proposal> {
    /// Libellé du compte du prestataire.
    pub account: String,
    /// Propositions choisies (formes de la revue).
    pub proposals: Vec<P>,
}

/// Extracteur du corps : un JSON mal formé rend `400 VALIDATION_ERROR`
/// (*Pattern batch* : corps mal formé), non le `422` d'axum.
pub struct AcceptBodyExtractor<P = Proposal>(pub AcceptBody<P>);

impl<S, P> FromRequest<S> for AcceptBodyExtractor<P>
where
    S: Send + Sync,
    P: serde::de::DeserializeOwned,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<AcceptBody<P>>::from_request(req, state).await {
            Ok(Json(body)) => Ok(Self(body)),
            Err(rej) => Err(crate::extractors::rejet_json(&rej, "provider_accept::AcceptBodyExtractor", || {
                "corps JSON invalide : `account` et `proposals` attendus, chaque proposition avec son `type` et ses champs".to_string()
            })
            .into_response()),
        }
    }
}

/// Une proposition acceptée.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAccepted {
    /// Le genre (`link_entry`, `fee`…).
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// Les transactions rapprochées.
    pub bank_transaction_ids: Vec<i64>,
    /// Les écritures passées ou rattachées.
    pub journal_entry_ids: Vec<i64>,
    /// La règle appliquée (proposition `rule`), pour la trace.
    #[serde(skip)]
    pub rule_id: Option<i64>,
    /// Story 82-5a (AC-8) — les avertissements de TVA de l'écriture (81-4b,
    /// forme JSON de la saisie), omis vides : seule une ligne codée en produit.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<serde_json::Value>,
    /// Story 82-5a (AC-8) — l'objet `vat` de la trace
    /// `provider.proposal_accepted` (jamais servi) ; `None` : la trace d'avant.
    #[serde(skip)]
    pub vat_audit: Option<serde_json::Value>,
}

impl ProviderAccepted {
    /// Une acceptation sans codage TVA (avertissements vides, aucun `vat`).
    pub fn sans_tva(
        kind: &'static str,
        bank_transaction_ids: Vec<i64>,
        journal_entry_ids: Vec<i64>,
        rule_id: Option<i64>,
    ) -> Self {
        Self {
            kind,
            bank_transaction_ids,
            journal_entry_ids,
            rule_id,
            warnings: Vec::new(),
            vat_audit: None,
        }
    }

    /// La même acceptation, avec ce que le codage `codage` a écrit
    /// (avertissements et objet d'audit).
    pub fn avec_codage(mut self, codage: &Codage) -> Self {
        self.warnings = codage.avertissements.clone();
        self.vat_audit = audit_tva(codage);
        self
    }
}

/// Réponse de l'acceptation.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAcceptResponse {
    /// Propositions acceptées, dans l'ordre du corps.
    pub accepted: Vec<ProviderAccepted>,
    /// Propositions refusées, dans l'ordre du corps.
    pub failed: Vec<FailedProposal>,
}

/// Le refus d'une proposition dans le lot.
#[derive(Debug)]
pub enum Refusal {
    /// Refus par proposition, rangé dans `failed[]`.
    Failed(FailedProposal),
    /// Interblocage : remonté en erreur pour que l'enveloppe rejoue toute
    /// l'opération — **jamais** dans `failed[]`.
    Abort(DbError),
}

/// Une erreur de base d'une proposition : un interblocage (1213) →
/// [`Refusal::Abort`] ; toute autre → `failed[]` `DATABASE_ERROR`, par le
/// constructeur commun (Story 108-1, #936 : le texte de l'erreur au journal,
/// `details.message` fixe). **Le seul** passage des erreurs de base du moteur
/// vers un refus.
#[track_caller]
pub fn db_refusal(bank_transaction_id: i64, e: DbError) -> Refusal {
    if is_deadlock_error(&e) {
        return Refusal::Abort(e);
    }
    Refusal::Failed(super::reconciliation::database_error_failed_proposal(
        bank_transaction_id,
        "rapprochement d'un prestataire",
        &e,
    ))
}

/// Une proposition périmée ([`PROVIDER_PROPOSAL_STALE`], `details.reason`).
pub fn stale(bank_transaction_id: i64, reason: &str) -> Refusal {
    Refusal::Failed(FailedProposal {
        bank_transaction_id,
        error_code: PROVIDER_PROPOSAL_STALE.to_string(),
        details: Some(serde_json::json!({ "reason": reason })),
    })
}

/// Un refus par proposition, construit.
pub fn failed(bank_transaction_id: i64, code: &str, details: serde_json::Value) -> Refusal {
    Refusal::Failed(FailedProposal {
        bank_transaction_id,
        error_code: code.to_string(),
        details: Some(details),
    })
}

/// Une proposition que sait accepter le moteur. [`Proposal`] (les genres
/// communs) l'implémente ; un prestataire qui a des propositions propres
/// (Stripe : `payout`) définit son type, délègue les genres communs à
/// [`accept_common`] et décide les siens avec les briques de ce module.
///
/// ⚠️ **Un refus nomme toujours [`EngineProposal::primary_transaction_id`]** :
/// [`PreparedAccept::finish`] range `failed[]` par cet identifiant, dans
/// l'ordre du corps ; un refus d'une proposition propre qui nommerait une
/// autre de ses transactions **disparaîtrait de la réponse**. Les genres
/// communs y ramènent le refus de leur seconde transaction (la créditée d'une
/// conversion, [`accept_conversion`]) ; une proposition propre fait de même.
pub trait EngineProposal: Clone + Send + Sync {
    /// Toutes les transactions de la proposition.
    fn transaction_ids(&self) -> Vec<i64>;
    /// Celle que nomme un refus (voir l'en-tête du trait).
    fn primary_transaction_id(&self) -> i64;
    /// Les écritures **existantes** que la proposition rattache (celle d'un
    /// `link_entry`), prises `FOR UPDATE` au début du lot, avant toute lecture
    /// ordinaire (voir l'en-tête du module). ⛔ Une proposition propre qui
    /// délègue un rattachement à [`accept_common`] doit les rendre aussi :
    /// sinon [`accept_link_entry`] refuse le rattachement (`DATABASE_ERROR`,
    /// invariant), plutôt que de le poser sur une vue née trop tôt.
    fn entries_to_lock(&self) -> Vec<i64>;
    /// Les comptes du plan de la contrepartie que la proposition **écrit**
    /// (#1851) : les comptes bancaires qu'ils lient sont verrouillés avec ceux
    /// des transactions, pour qu'un geste sur l'autre côté (l'écriture de la
    /// réception d'un retrait) ne passe pas en même temps que la proposition :
    /// chacun des deux rejuge sous le verrou ce que l'autre a écrit.
    fn counterparty_ledgers(&self) -> Vec<i64>;
    /// Contrôle de forme du pré-vol (`Err` : message du `400` global).
    fn check_shape(&self) -> Result<(), String>;
    /// Acceptation sous les verrous, dans le point de sauvegarde du lot.
    fn accept<'a, 't>(
        &'a self,
        tx: &'a mut sqlx::Transaction<'t, MySql>,
        ctx: &'a AcceptContext<'a>,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderAccepted, Refusal>> + Send + 'a>>
    where
        't: 'a;
}

impl EngineProposal for Proposal {
    fn transaction_ids(&self) -> Vec<i64> {
        Proposal::transaction_ids(self)
    }

    fn primary_transaction_id(&self) -> i64 {
        Proposal::primary_transaction_id(self)
    }

    fn entries_to_lock(&self) -> Vec<i64> {
        match self {
            Proposal::LinkEntry {
                journal_entry_id, ..
            } => vec![*journal_entry_id],
            _ => Vec::new(),
        }
    }

    fn counterparty_ledgers(&self) -> Vec<i64> {
        match self {
            Proposal::Rule {
                counterparty_account_id,
                ..
            } => vec![*counterparty_account_id],
            Proposal::Withdrawal {
                counterparty_account_id,
                ..
            } => counterparty_account_id.iter().copied().collect(),
            // Un compte de charge, aucune contrepartie, ou deux soldes du même
            // compte de prestataire.
            Proposal::Fee { .. } | Proposal::LinkEntry { .. } | Proposal::Conversion { .. } => {
                Vec::new()
            }
        }
    }

    fn check_shape(&self) -> Result<(), String> {
        let positive = |v: i64, field: &str| {
            if v > 0 {
                Ok(())
            } else {
                Err(format!(
                    "{field} doit être strictement positif (type='{}')",
                    self.kind()
                ))
            }
        };
        for id in self.transaction_ids() {
            positive(id, "l'identifiant de transaction")?;
        }
        match self {
            Proposal::LinkEntry {
                journal_entry_id, ..
            } => positive(*journal_entry_id, "journalEntryId"),
            Proposal::Fee {
                fee_account_id,
                vat_code_id,
                ..
            } => {
                positive(*fee_account_id, "feeAccountId")?;
                vat_code_id_positif(*vat_code_id, self.kind())
            }
            Proposal::Rule {
                rule_id,
                counterparty_account_id,
                vat_code_id,
                ..
            } => {
                positive(*rule_id, "ruleId")?;
                positive(*counterparty_account_id, "counterpartyAccountId")?;
                vat_code_id_positif(*vat_code_id, self.kind())
            }
            Proposal::Withdrawal {
                counterparty_account_id,
                ..
            } => match counterparty_account_id {
                Some(id) => positive(*id, "counterpartyAccountId"),
                None => Err("counterpartyAccountId est obligatoire (type='withdrawal')".into()),
            },
            Proposal::Conversion { .. } => Ok(()),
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
        Box::pin(accept_common(tx, ctx, self))
    }
}

/// Un lot prêt pour la tentative sous verrous.
#[derive(Debug)]
pub struct PreparedAccept<P = Proposal> {
    /// Société.
    pub company_id: i64,
    /// Acteur (utilisateur, clé d'API).
    pub acteur: Acteur,
    /// Libellé du compte du prestataire.
    pub account: String,
    /// Propositions éligibles (pré-vol passé), dans l'ordre du corps.
    pub eligible: Vec<P>,
    /// Comptes bancaires à verrouiller.
    pub lock_ids: Vec<i64>,
    /// Écritures de la société que les propositions éligibles font rattacher,
    /// **présentes au pré-vol** : seules celles-ci se pré-verrouillent
    /// (`FOR UPDATE`, [`run_batch`]). Une absente, ou d'une autre société, ne
    /// pose aucun verrou d'intervalle : `link_entry_in_tx` la refuse `NOT_FOUND`.
    entries_to_lock: Vec<i64>,
    /// Ordre du corps (transaction nommée par chaque proposition).
    order: Vec<i64>,
    /// Refus du pré-vol.
    preflight_failed: HashMap<i64, FailedProposal>,
}

/// Issue d'une tentative : acceptées et refusées, dans l'ordre du lot éligible.
#[derive(Debug, Default)]
pub struct BatchOutcome {
    /// Acceptées.
    pub accepted: Vec<ProviderAccepted>,
    /// Refusées sous les verrous.
    pub failed: Vec<FailedProposal>,
}

impl<P> PreparedAccept<P> {
    /// Rien d'éligible : ni transaction, ni verrou.
    pub fn is_empty(&self) -> bool {
        self.eligible.is_empty()
    }

    /// La réponse : `failed[]` réunit le pré-vol et la tentative, dans
    /// l'ordre du corps.
    pub fn finish(self, outcome: BatchOutcome) -> ProviderAcceptResponse {
        let mut by_id = self.preflight_failed;
        for f in outcome.failed {
            by_id.insert(f.bank_transaction_id, f);
        }
        let failed = self
            .order
            .iter()
            .filter_map(|id| by_id.remove(id))
            .collect();
        ProviderAcceptResponse {
            accepted: outcome.accepted,
            failed,
        }
    }
}

/// Le pré-vol de l'acceptation (voir l'en-tête du module), sur le pool, hors
/// verrou. `extra_lock_accounts` : comptes bancaires que le prestataire fait
/// verrouiller en plus (Stripe : le compte de versement).
pub async fn prepare_accept<P: EngineProposal>(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    spec: &ProviderSpec,
    body: AcceptBody<P>,
    extra_lock_accounts: &[i64],
) -> Result<PreparedAccept<P>, AppError> {
    if body.proposals.is_empty() {
        return Err(AppError::Validation("proposals vide".into()));
    }
    if body.proposals.len() > reconciliation_repo::MAX_IN_CLAUSE_IDS {
        return Err(AppError::Validation(format!(
            "un lot ne peut pas dépasser {} propositions",
            reconciliation_repo::MAX_IN_CLAUSE_IDS
        )));
    }
    let mut seen: HashSet<i64> = HashSet::new();
    for p in &body.proposals {
        p.check_shape().map_err(AppError::Validation)?;
        for id in p.transaction_ids() {
            if !seen.insert(id) {
                return Err(AppError::Validation(format!(
                    "transaction {id} portée deux fois dans le lot"
                )));
            }
        }
    }

    let company_id = current_user.company_id;
    let balances =
        bank_accounts::list_provider_balances(pool, company_id, spec.provider, &body.account)
            .await?;
    if balances.is_empty() {
        return Err(AppError::ProviderAccountNotFound {
            account: body.account,
        });
    }
    let own: HashSet<i64> = balances.iter().map(|b| b.account.id).collect();
    let ids: Vec<i64> = seen.into_iter().collect();
    let transactions = reads::transactions_by_ids(pool, company_id, &ids).await?;

    let mut order = Vec::with_capacity(body.proposals.len());
    let mut preflight_failed = HashMap::new();
    let mut eligible = Vec::with_capacity(body.proposals.len());
    let mut lock_ids: Vec<i64> = extra_lock_accounts.to_vec();
    for p in body.proposals {
        let primary = p.primary_transaction_id();
        order.push(primary);
        let accounts: Option<Vec<i64>> = p
            .transaction_ids()
            .iter()
            .map(|id| {
                transactions
                    .get(id)
                    .map(|t| t.bank_account_id)
                    .filter(|a| own.contains(a))
            })
            .collect();
        match accounts {
            Some(accounts) => {
                lock_ids.extend(accounts);
                eligible.push(p);
            }
            None => {
                preflight_failed.insert(
                    primary,
                    FailedProposal {
                        bank_transaction_id: primary,
                        error_code: "BANK_TRANSACTION_NOT_FOUND".to_string(),
                        details: None,
                    },
                );
            }
        }
    }
    lock_ids.extend(
        reads::bank_accounts_on_ledgers(pool, company_id, &counterparty_ledgers(&eligible)).await?,
    );
    lock_ids.sort_unstable();
    lock_ids.dedup();
    let wanted: Vec<i64> = eligible
        .iter()
        .flat_map(EngineProposal::entries_to_lock)
        .collect::<HashSet<i64>>()
        .into_iter()
        .collect();
    let entries_to_lock = reads::existing_entry_ids(pool, company_id, &wanted).await?;
    Ok(PreparedAccept {
        company_id,
        acteur: current_user.acteur(),
        account: body.account,
        eligible,
        lock_ids,
        entries_to_lock,
        order,
        preflight_failed,
    })
}

/// Les comptes du plan des contreparties de `proposals`
/// ([`EngineProposal::counterparty_ledgers`]), sans doublon.
fn counterparty_ledgers<P: EngineProposal>(proposals: &[P]) -> Vec<i64> {
    let mut ledgers: Vec<i64> = proposals
        .iter()
        .flat_map(EngineProposal::counterparty_ledgers)
        .collect();
    ledgers.sort_unstable();
    ledgers.dedup();
    ledgers
}

// ---------------------------------------------------------------------------
// Acceptation : la tentative
// ---------------------------------------------------------------------------

/// Ce que voit chaque proposition sous les verrous.
pub struct AcceptContext<'a> {
    /// Le paramétrage du prestataire.
    pub spec: &'a ProviderSpec,
    /// Société.
    pub company_id: i64,
    /// Acteur.
    pub acteur: Acteur,
    /// Libellé du compte du prestataire.
    pub account: &'a str,
    /// Les comptes bancaires du compte de prestataire, lus une fois les verrous
    /// nommés pris, par identifiant.
    pub balances: HashMap<i64, ProviderBalance>,
    /// Les écritures prises `FOR UPDATE` au début du lot, avant toute lecture
    /// ordinaire ([`EngineProposal::entries_to_lock`]) : seules celles-ci se
    /// rattachent ([`accept_link_entry`]).
    pub locked_entries: HashSet<i64>,
    /// Les ventes dont un identifiant figure au libellé d'une **autre** vente du
    /// même exercice ([`ambiguous_sales`], #1477) : aucune ne se rattache par
    /// cet identifiant.
    pub ambiguous_sales: HashSet<(i64, String)>,
    /// Les comptes bancaires verrouillés pour le lot (ceux des transactions et
    /// les comptes supplémentaires du prestataire, `prepare_accept`) : une
    /// proposition propre qui écrit vers un autre compte bancaire (Stripe : le
    /// compte de versement, 40-7c AC-4) vérifie qu'il en est.
    pub locked_accounts: &'a [i64],
}

/// **Une tentative** de l'acceptation (voir l'en-tête du module), rejouée sur
/// interblocage par le gestionnaire du prestataire. Une erreur sqlx sort en
/// `AppError::Database(DbError::Sqlx(_))`, que reconnaît
/// `crate::retry::is_app_deadlock`. Un compte bancaire du lot changé pendant la
/// tentative ([`accounts_changed`]) l'annule et la rejoue ici, dans une
/// transaction neuve, [`MAX_SETTINGS_ATTEMPTS`] fois au plus.
pub async fn accept_once<P: EngineProposal>(
    pool: &sqlx::MySqlPool,
    spec: &ProviderSpec,
    prepared: &PreparedAccept<P>,
) -> Result<BatchOutcome, AppError> {
    for _ in 0..MAX_SETTINGS_ATTEMPTS {
        if let Some(outcome) = accept_attempt(pool, spec, prepared).await? {
            return Ok(outcome);
        }
        tracing::info!(
            company_id = prepared.company_id,
            "acceptation d'un prestataire : compte bancaire changé, lot rejoué"
        );
    }
    Err(AppError::Database(DbError::OptimisticLockConflict))
}

/// Une transaction du lot. `None` : un compte bancaire du lot a changé, rien
/// n'est écrit.
async fn accept_attempt<P: EngineProposal>(
    pool: &sqlx::MySqlPool,
    spec: &ProviderSpec,
    prepared: &PreparedAccept<P>,
) -> Result<Option<BatchOutcome>, AppError> {
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    with_account_locks_past_commit(
        &mut conn,
        prepared.company_id,
        &prepared.lock_ids,
        LOCK_TIMEOUT_SECS,
        async move |tx| run_batch(tx, spec, prepared).await,
    )
    .await
    .map_err(lock_error)
}

/// L'erreur de la tentative, rendue en `AppError` ; la transaction est annulée
/// et les verrous nommés rendus.
fn lock_error(e: ReconciliationError) -> AppError {
    match e {
        ReconciliationError::AccountLocked {
            bank_account_id,
            timeout_secs,
        } => AppError::ReconciliationAccountLocked {
            bank_account_id,
            timeout_secs,
        },
        ReconciliationError::Database(e) => AppError::Database(DbError::Sqlx(e)),
        ReconciliationError::Db(e) => AppError::Database(e),
        other => {
            tracing::error!(?other, "acceptation d'un prestataire : erreur inattendue");
            AppError::Internal("acceptation d'un prestataire : erreur inattendue".into())
        }
    }
}

/// Le lot, sous les verrous : les écritures à rattacher prises `FOR UPDATE`
/// **en premier acte** (avant toute lecture ordinaire, H1), lecture des
/// réglages, puis un point de sauvegarde par proposition. Un
/// [`Refusal::Abort`] remonte aussitôt, sans `ROLLBACK TO SAVEPOINT` (voir
/// l'en-tête du module). `None` : le lot a écrit, mais un de ses comptes
/// bancaires a changé pendant ce temps ([`accounts_changed`]).
async fn run_batch<P: EngineProposal>(
    tx: &mut sqlx::Transaction<'_, MySql>,
    spec: &ProviderSpec,
    prepared: &PreparedAccept<P>,
) -> Result<Option<BatchOutcome>, ReconciliationError> {
    // ⛔ Premier acte de la transaction, avant toute lecture ordinaire : la
    // vue naît après l'attente de ces verrous (corollaire de
    // `link_entry_in_tx`). Une lecture ordinaire placée avant rouvre le
    // rattachement d'une vente contre-passée, modifiée ou déjà rattachée
    // entre-temps (test `rattachement_d_une_vente_contre_passee_pendant_l_attente`).
    let locked_entries: HashSet<i64> =
        lock_entries_for_update(tx, prepared.company_id, &prepared.entries_to_lock)
            .await
            .map_err(ReconciliationError::Db)?
            .into_iter()
            .collect();
    let balances = bank_accounts::list_provider_balances(
        &mut **tx,
        prepared.company_id,
        spec.provider,
        &prepared.account,
    )
    .await
    .map_err(ReconciliationError::Db)?;
    // #1851 — un compte bancaire lié à une contrepartie depuis le pré-vol :
    // personne n'en tient le verrou. Cas normal : une lecture, aucun.
    let mut unlocked_ledgers: HashSet<i64> = HashSet::new();
    let ledgers = counterparty_ledgers(&prepared.eligible);
    let locked = |ids: &[i64]| ids.iter().all(|id| prepared.lock_ids.contains(id));
    if !locked(
        &reads::bank_accounts_on_ledgers(&mut **tx, prepared.company_id, &ledgers)
            .await
            .map_err(ReconciliationError::Db)?,
    ) {
        for ledger in ledgers {
            let linked = reads::bank_accounts_on_ledgers(&mut **tx, prepared.company_id, &[ledger])
                .await
                .map_err(ReconciliationError::Db)?;
            if !locked(&linked) {
                unlocked_ledgers.insert(ledger);
            }
        }
    }
    let ambiguous_sales = ambiguous_sales(
        tx,
        prepared.company_id,
        spec,
        &prepared.entries_to_lock,
        &balances,
    )
    .await
    .map_err(ReconciliationError::Db)?;
    let ctx = AcceptContext {
        spec,
        company_id: prepared.company_id,
        acteur: prepared.acteur,
        account: &prepared.account,
        balances: balances.into_iter().map(|b| (b.account.id, b)).collect(),
        locked_entries,
        ambiguous_sales,
        locked_accounts: &prepared.lock_ids,
    };
    let mut outcome = BatchOutcome::default();
    for p in &prepared.eligible {
        let primary = p.primary_transaction_id();
        if p.counterparty_ledgers()
            .iter()
            .any(|l| unlocked_ledgers.contains(l))
        {
            if let Refusal::Failed(f) = stale(primary, "provider_settings_changed") {
                outcome.failed.push(f);
            }
            continue;
        }
        let savepoint = format!("sp_{primary}");
        sqlx::query(sqlx::AssertSqlSafe(format!("SAVEPOINT {savepoint}")))
            .execute(&mut **tx)
            .await
            .map_err(|e| ReconciliationError::Db(DbError::Sqlx(e)))?;
        let result = match p.accept(tx, &ctx).await {
            Ok(accepted) => match audit_accepted(tx, &ctx, &accepted).await {
                Ok(()) => Ok(accepted),
                Err(e) => Err(db_refusal(primary, e)),
            },
            Err(r) => Err(r),
        };
        match result {
            Ok(accepted) => {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "RELEASE SAVEPOINT {savepoint}"
                )))
                .execute(&mut **tx)
                .await
                .map_err(|e| ReconciliationError::Db(DbError::Sqlx(e)))?;
                outcome.accepted.push(accepted);
            }
            Err(Refusal::Abort(e)) => return Err(ReconciliationError::Db(e)),
            Err(Refusal::Failed(f)) => {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "ROLLBACK TO SAVEPOINT {savepoint}"
                )))
                .execute(&mut **tx)
                .await
                .map_err(|e| ReconciliationError::Db(DbError::Sqlx(e)))?;
                outcome.failed.push(f);
            }
        }
    }
    // ⛔ Dernier verrou du lot, une fois toutes les écritures faites. Un lot qui
    // n'écrit rien n'a rien à protéger.
    let others: Vec<i64> = prepared
        .lock_ids
        .iter()
        .copied()
        .filter(|id| !ctx.balances.contains_key(id))
        .collect();
    if !outcome.accepted.is_empty()
        && accounts_changed(tx, prepared.company_id, &others)
            .await
            .map_err(ReconciliationError::Db)?
    {
        return Ok(None);
    }
    Ok(Some(outcome))
}

/// Les couples (vente, identifiant) dont l'identifiant figure au libellé de
/// **plusieurs** ventes du même exercice (#1477), parmi les exercices des
/// écritures `entries` : la règle de la revue. Lu une fois, au début du lot : ce
/// que le lot écrit ensuite n'est pas une vente de plus.
async fn ambiguous_sales(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    spec: &ProviderSpec,
    entries: &[i64],
    balances: &[ProviderBalance],
) -> Result<HashSet<(i64, String)>, DbError> {
    let ledgers: Vec<i64> = balances
        .iter()
        .filter_map(|b| b.account.journal_account_id)
        .collect();
    let mut carriers: HashMap<(i64, String), HashSet<i64>> = HashMap::new();
    for (id, year, description) in
        reads::sales_of_the_years_of(&mut **tx, company_id, entries, &ledgers).await?
    {
        for key in (spec.extract_ids)(&description) {
            carriers.entry((year, key)).or_default().insert(id);
        }
    }
    Ok(carriers
        .into_iter()
        .filter(|(_, ids)| ids.len() > 1)
        .flat_map(|((_, key), ids)| ids.into_iter().map(move |id| (id, key.clone())))
        .collect())
}

/// Un des comptes bancaires `ids` a-t-il changé depuis la vue de la transaction
/// (#1541) ? Pour chacun, la lecture ordinaire (ce que le lot a lu) est
/// comparée à la lecture **verrouillante partagée** (l'état commité), sur ce
/// que l'acceptation emploie : réglages de prestataire, compte du plan, type,
/// archivage, clôture. Un changement de nom ne compte pas.
///
/// ⛔ **Ordre des verrous** : la ligne du compte bancaire se prend en dernier,
/// en partagé, comme `bank_accounts::recheck_open_locked_in_tx` ; la prendre
/// avant une écriture l'inverserait par rapport aux routes de gestion, qui
/// tiennent la société avant elle. Un **cycle** reste avec les écrivains qui
/// tiennent cette ligne en exclusif avant de demander l'exercice
/// (`settle_invoice`, `supplier_invoices::pay_in_tx`), que le lot tient déjà :
/// interblocage, rejoué des deux côtés (`interblocage_rejoue_ligne_de_la_banque`).
/// Identifiants croissants (`PreparedAccept::lock_ids`).
async fn accounts_changed(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    ids: &[i64],
) -> Result<bool, DbError> {
    let used = |a: BankAccount| {
        (
            a.provider_settings,
            a.journal_account_id,
            a.account_kind,
            a.archived,
            a.closed_on,
        )
    };
    let mut changed = false;
    for id in ids {
        let read = match bank_accounts::find_by_id_in_tx(tx, company_id, *id).await {
            Ok(a) => Some(used(a)),
            Err(DbError::NotFound) => None,
            Err(e) => return Err(e),
        };
        let current = bank_accounts::find_by_id_locked_shared_in_tx(tx, company_id, *id)
            .await?
            .map(used);
        changed |= read != current;
    }
    Ok(changed)
}

/// La trace `provider.proposal_accepted` d'une proposition acceptée, sous
/// l'acteur.
async fn audit_accepted(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    accepted: &ProviderAccepted,
) -> Result<(), DbError> {
    let entity_id = accepted.bank_transaction_ids.first().copied().unwrap_or(0);
    let mut details = serde_json::json!({
        "provider": ctx.spec.provider,
        "provider_account": ctx.account,
        "type": accepted.kind,
        "bank_transaction_ids": accepted.bank_transaction_ids,
        "journal_entry_ids": accepted.journal_entry_ids,
        "rule_id": accepted.rule_id,
    });
    // Story 82-5a (AC-8) — à la racine, seulement quand une ligne est codée
    // (ou qu'un `null` a écarté une proposition) : octets inchangés sinon.
    if let Some(vat) = &accepted.vat_audit {
        details["vat"] = vat.clone();
    }
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            ctx.acteur.user_id,
            ctx.acteur.api_key_id,
            "provider.proposal_accepted",
            "bank_transaction",
            entity_id,
            Some(details),
        ),
    )
    .await
    .map(|_| ())
}

/// L'acceptation d'une proposition commune.
pub async fn accept_common(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    p: &Proposal,
) -> Result<ProviderAccepted, Refusal> {
    match p {
        Proposal::LinkEntry {
            bank_transaction_id,
            journal_entry_id,
        } => accept_link_entry(tx, ctx, *bank_transaction_id, *journal_entry_id).await,
        Proposal::Fee {
            bank_transaction_id,
            fee_account_id,
            vat_code_id,
        } => {
            accept_fee(
                tx,
                ctx,
                *bank_transaction_id,
                *fee_account_id,
                ChoixTva::du_corps(*vat_code_id),
            )
            .await
        }
        Proposal::Rule {
            bank_transaction_id,
            rule_id,
            counterparty_account_id,
            vat_code_id,
        } => {
            accept_rule(
                tx,
                ctx,
                *bank_transaction_id,
                *rule_id,
                *counterparty_account_id,
                ChoixTva::du_corps(*vat_code_id),
            )
            .await
        }
        Proposal::Withdrawal {
            bank_transaction_id,
            counterparty_account_id,
        } => {
            let Some(counterparty) = counterparty_account_id else {
                // Refusé au pré-vol (`check_shape`) : défense en profondeur.
                return Err(failed(
                    *bank_transaction_id,
                    "VALIDATION_ERROR",
                    serde_json::json!({ "reason": "counterparty_required" }),
                ));
            };
            accept_withdrawal(tx, ctx, *bank_transaction_id, *counterparty).await
        }
        Proposal::Conversion {
            debit_transaction_id,
            credit_transaction_id,
        } => accept_conversion(tx, ctx, *debit_transaction_id, *credit_transaction_id).await,
    }
}

// ---------------------------------------------------------------------------
// Briques : rejugement, contrepartie, écriture, rapprochement
// ---------------------------------------------------------------------------

/// Une transaction relue sous les verrous, avec son compte bancaire.
pub struct Rejudged<'a> {
    /// La transaction.
    pub transaction: BankTransaction,
    /// Son compte bancaire (compte de prestataire).
    pub balance: &'a ProviderBalance,
    /// Son compte du plan.
    pub ledger_account_id: i64,
}

/// Rejuge une transaction sous les verrous : encore **pending**, sur un compte
/// du compte de prestataire relu, de genre admis par `kind_ok` ; sinon
/// [`PROVIDER_PROPOSAL_STALE`]. Compte clos → `BANK_ACCOUNT_CLOSED` ; compte du
/// plan absent → `BANK_ACCOUNT_NOT_CONFIGURED`.
pub async fn rejudge<'a>(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &'a AcceptContext<'_>,
    id: i64,
    kind_ok: impl Fn(ProviderKind) -> bool,
) -> Result<Rejudged<'a>, Refusal> {
    let found = reads::transactions_by_ids(&mut **tx, ctx.company_id, &[id])
        .await
        .map_err(|e| db_refusal(id, e))?;
    let Some(t) = found.into_iter().next().map(|(_, t)| t) else {
        return Err(stale(id, "transaction_not_found"));
    };
    let Some(balance) = ctx.balances.get(&t.bank_account_id) else {
        return Err(stale(id, "provider_settings_changed"));
    };
    if kesh_db::repositories::bank_imports::is_reconciled(t.status.as_str(), t.matched_entry_id) {
        return Err(stale(id, "transaction_not_pending"));
    }
    if !kind_ok((ctx.spec.classify)(&t)) {
        return Err(stale(id, "kind_changed"));
    }
    if balance.account.is_closed() {
        return Err(Refusal::Failed(
            closed_account_failed(&[id], balance.account.id).remove(0),
        ));
    }
    let Some(ledger_account_id) = balance.account.journal_account_id else {
        return Err(failed(
            id,
            "BANK_ACCOUNT_NOT_CONFIGURED",
            serde_json::json!({ "bankAccountId": balance.account.id }),
        ));
    };
    Ok(Rejudged {
        transaction: t,
        balance,
        ledger_account_id,
    })
}

/// [`rejudge`], puis la règle « écrite une seule fois », pour les genres qui
/// **écrivent** (frais, règle, retrait, conversion ; un genre propre qui
/// écrit, chez le prestataire qui le déclare, s'y branche de même) :
/// une transaction **déjà comptabilisée** — [`already_posted_entries`], la
/// décision de la revue, lue sous les verrous du lot → [`FAILED_ALREADY_POSTED`]
/// (`details: { journalEntryId }`), sans rien écrire. Lecture non
/// verrouillante des écritures : le verrou nommé du compte de la transaction,
/// que le lot tient, exclut une acceptation, un rattachement ou une annulation
/// concurrents sur ce compte ; un geste sur l'autre côté (la réception)
/// attend aussi, si son compte est lié à la contrepartie que la proposition écrit
/// (#1851, [`EngineProposal::counterparty_ledgers`]), et voit l'écriture : le
/// lot ne rend ses verrous qu'après son commit, et les gestes de la
/// réconciliation générique de même (`with_account_lock_past_commit`). Reste
/// une réception sur un compte qui n'est pas celui de la contrepartie : angle
/// mort assumé. De
/// même pour la paire d'une conversion (autre solde, verrou non tenu par le
/// lot) : un rattachement ou une annulation concurrents de la paire entre la
/// présélection et la lecture de ses liens peut changer le nom de l'autre
/// moitié.
pub async fn rejudge_writing<'a>(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &'a AcceptContext<'_>,
    id: i64,
    kind_ok: impl Fn(ProviderKind) -> bool,
) -> Result<Rejudged<'a>, Refusal> {
    let r = rejudge(tx, ctx, id, kind_ok).await?;
    let posted = already_posted_entries(
        tx,
        ctx.company_id,
        ctx.spec,
        &[r.balance],
        std::slice::from_ref(&r.transaction),
    )
    .await
    .map_err(|e| db_refusal(id, e))?;
    if let Some(entry_id) = posted.get(&id) {
        return Err(failed(
            id,
            FAILED_ALREADY_POSTED,
            serde_json::json!({ "journalEntryId": entry_id }),
        ));
    }
    Ok(r)
}

/// Le contrôle d'une contrepartie, **paramétré par le genre** (AC-8), fait
/// avant l'écriture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterpartyRule {
    /// Frais : compte de charge (38-11b AC-2).
    Expense,
    /// Règle : le contrôle d'`accept_one_rule` (actif, imputable). La devise
    /// de la contrepartie — CHF ou celle de la transaction, décision du responsable de l'epic du
    /// 2026-11-21 — se contrôle à l'acceptation (`COUNTERPARTY_CURRENCY_MISMATCH`),
    /// où la devise de la transaction est connue ; la revue ne propose pas
    /// d'autre règle.
    Rule,
    /// Retrait : compte d'actif en CHF.
    AssetChf,
    /// Compte d'actif de la devise donnée (versement Stripe, 40-7c AC-4 d).
    AssetInCurrency(String),
}

/// Contrôle la contrepartie `account_id` (voir [`CounterpartyRule`]) : jamais
/// le compte du plan du compte de prestataire (`VALIDATION_ERROR`,
/// `counterparty_equals_bank_ledger`), active (`ACCOUNT_NOT_FOUND`),
/// imputable (`ACCOUNT_NOT_POSTABLE`), du type et de la devise attendus
/// (`VALIDATION_ERROR`, `counterparty_wrong_type`, `counterparty_wrong_currency`) ; pour une règle, la devise se contrôle à l'acceptation.
/// Rend sa devise (`None` : CHF).
pub async fn check_counterparty(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    account_id: i64,
    ledger_account_id: i64,
    rule: CounterpartyRule,
) -> Result<Option<String>, Refusal> {
    check_counterparty_account(
        tx,
        ctx,
        bank_transaction_id,
        account_id,
        ledger_account_id,
        rule,
    )
    .await
    .map(|a| a.currency)
}

/// [`check_counterparty`], qui rend le compte lu (Story 82-5a : sa devise **et**
/// son code TVA par défaut, sans seconde lecture du compte).
pub async fn check_counterparty_account(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    account_id: i64,
    ledger_account_id: i64,
    rule: CounterpartyRule,
) -> Result<reads::CounterpartyAccount, Refusal> {
    if account_id == ledger_account_id {
        return Err(Refusal::Failed(
            counterparty_is_bank_ledger_failed_proposal(bank_transaction_id),
        ));
    }
    let account = reads::counterparty_account(&mut **tx, ctx.company_id, account_id)
        .await
        .map_err(|e| db_refusal(bank_transaction_id, e))?;
    let Some(account) = account.filter(|a| a.active) else {
        return Err(failed(
            bank_transaction_id,
            "ACCOUNT_NOT_FOUND",
            serde_json::json!({ "missingAccountIds": [account_id] }),
        ));
    };
    if !account.postable {
        return Err(Refusal::Failed(non_postable_failed_proposal(
            bank_transaction_id,
            vec![kesh_db::errors::NonPostableAccount {
                account_id,
                account_number: account.number,
            }],
        )));
    }
    let (expected_type, expected_currency): (Option<&str>, Option<Option<&str>>) = match &rule {
        CounterpartyRule::Expense => (Some("Expense"), None),
        CounterpartyRule::Rule => (None, None),
        CounterpartyRule::AssetChf => (Some("Asset"), Some(None)),
        CounterpartyRule::AssetInCurrency(c) => (
            Some("Asset"),
            Some(if c == BASE_CURRENCY {
                None
            } else {
                Some(c.as_str())
            }),
        ),
    };
    if let Some(t) = expected_type
        && account.account_type != t
    {
        return Err(failed(
            bank_transaction_id,
            "VALIDATION_ERROR",
            serde_json::json!({ "reason": "counterparty_wrong_type", "expected": t, "accountId": account_id }),
        ));
    }
    if let Some(c) = expected_currency
        && account.currency.as_deref() != c
    {
        return Err(failed(
            bank_transaction_id,
            "VALIDATION_ERROR",
            serde_json::json!({ "reason": "counterparty_wrong_currency", "expected": c.unwrap_or(BASE_CURRENCY), "accountId": account_id }),
        ));
    }
    Ok(account)
}

/// Story 82-5a (AC-2, AC-6) — le codage TVA de la contrepartie `compte` d'une
/// transaction datée `date`, résolu dans la transaction de l'acceptation, ses
/// échecs rendus en [`Refusal`] : un refus par proposition dans `failed[]` ;
/// une erreur de base par [`db_refusal`] (interblocage → `Abort`) ; toute autre
/// erreur, défaut structurel, en `INTERNAL_ERROR` tracé.
pub async fn codage_de_contrepartie(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    compte: &reads::CounterpartyAccount,
    date: NaiveDate,
    choix: ChoixTva,
) -> Result<Codage, Refusal> {
    resoudre_codage_in_tx(
        tx,
        ctx.company_id,
        CompteContrepartie {
            id: compte.id,
            default_vat_code_id: compte.default_vat_code_id,
        },
        date,
        choix,
        UsageCodage::Ecriture,
    )
    .await
    .map_err(|e| match e {
        EchecCodage::Refus(r) => refus_de_codage(bank_transaction_id, r),
        EchecCodage::Erreur(AppError::Database(e)) => db_refusal(bank_transaction_id, e),
        EchecCodage::Erreur(autre) => {
            tracing::error!(?autre, "acceptation : codage TVA impossible");
            refus_de_codage(bank_transaction_id, refus_interne())
        }
    })
}

/// Un refus de codage, rangé dans `failed[]`.
pub fn refus_de_codage(bank_transaction_id: i64, r: RefusCodage) -> Refusal {
    failed(bank_transaction_id, r.code, r.details)
}

/// Une erreur de l'écriture : refus métier sous son code canonique
/// (verrou de période, compte gelé, exercice postérieur clos, contrôle central des lignes
/// en devise, compte clos, conflit de version), interblocage remonté, le reste
/// en `DATABASE_ERROR` ([`db_refusal`]).
pub fn entry_refusal(bank_transaction_id: i64, e: DbError) -> Refusal {
    if is_deadlock_error(&e) {
        return Refusal::Abort(e);
    }
    // Story 84-2 (AC-8) — un décompte de TVA déposé, même constructeur que les
    // voies du lot.
    if let Some(fp) = super::reconciliation::vat_freeze_failed_proposal(bank_transaction_id, &e) {
        return Refusal::Failed(fp);
    }
    match &e {
        DbError::PeriodLocked {
            locked_through,
            attempted,
        } => Refusal::Failed(period_locked_failed_proposal(
            bank_transaction_id,
            None,
            *locked_through,
            *attempted,
        )),
        DbError::LaterFiscalYearClosed {
            fiscal_year_id,
            fiscal_year_name,
        } => Refusal::Failed(later_fiscal_year_closed_failed_proposal(
            bank_transaction_id,
            None,
            *fiscal_year_id,
            fiscal_year_name,
        )),
        // Story 88-1b (AC-9) — un compte gelé à la date de l'écriture.
        DbError::AccountFrozen {
            account_id,
            account_number,
            level,
            frozen_through,
            attempted,
        } => Refusal::Failed(account_frozen_failed_proposal(
            bank_transaction_id,
            *account_id,
            account_number,
            *level,
            *frozen_through,
            *attempted,
        )),
        DbError::BankAccountClosed { bank_account_id } => Refusal::Failed(
            closed_account_failed(&[bank_transaction_id], *bank_account_id).remove(0),
        ),
        DbError::OptimisticLockConflict => failed(
            bank_transaction_id,
            "OPTIMISTIC_LOCK_CONFLICT",
            serde_json::json!({}),
        ),
        DbError::FxAccountInvalid {
            field,
            reason,
            holder_account_id,
        } => fx_account_invalid(bank_transaction_id, *field, *reason, *holder_account_id),
        // Story 82-5a (AC-6) — un refus de fond d'une écriture codée (81-4b),
        // par la table unique de la réponse HTTP.
        DbError::VatLineRefused(_) => match crate::errors::vat_line_db_refusal(&e) {
            Some((_, code, _, details)) => failed(bank_transaction_id, code, details),
            None => db_refusal(bank_transaction_id, e),
        },
        _ => match fx_failed_proposal(bank_transaction_id, &e) {
            Some(fp) => Refusal::Failed(fp),
            None => db_refusal(bank_transaction_id, e),
        },
    }
}

/// `FX_ACCOUNT_INVALID` par proposition, `details` de la réponse HTTP
/// (`field`, `reason`, `holderAccountId`).
fn fx_account_invalid(
    bank_transaction_id: i64,
    field: FxAccountField,
    reason: FxAccountReason,
    holder_account_id: Option<i64>,
) -> Refusal {
    let mut details = serde_json::json!({
        "field": field.as_api_field(),
        "reason": reason.as_str(),
    });
    if let Some(holder) = holder_account_id {
        details["holderAccountId"] = serde_json::json!(holder);
    }
    failed(bank_transaction_id, "FX_ACCOUNT_INVALID", details)
}

/// Le cours mensuel retenu par la société pour `currency` au mois de `date`,
/// et sa provenance ; absent → `RATE_UNAVAILABLE` (`details: { currency,
/// month }`, forme de `fx_failed_proposal`).
pub async fn month_rate(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    bank_transaction_id: i64,
    currency: &str,
    date: NaiveDate,
) -> Result<SourceRate, Refusal> {
    match cours_du_mois(tx, company_id, currency, date)
        .await
        .map_err(|e| db_refusal(bank_transaction_id, e))?
    {
        Some(r) => Ok(r),
        None => Err(entry_refusal(
            bank_transaction_id,
            DbError::RateUnavailable {
                currency: currency.to_string(),
                month: first_of_month(date),
            },
        )),
    }
}

/// Le cours mensuel retenu par la société pour `currency` au mois de `date`,
/// et sa provenance, ou `None`.
async fn cours_du_mois(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    currency: &str,
    date: NaiveDate,
) -> Result<Option<SourceRate>, DbError> {
    let month = first_of_month(date);
    Ok(
        find_company_rate_in_tx(tx, company_id, currency, RateKind::Month, month)
            .await?
            .map(|r| SourceRate {
                rate: r.rate,
                source: if r.source.is_afc() {
                    RateProvenance::Afc
                } else {
                    RateProvenance::Manual
                },
            }),
    )
}

/// Le `details.message` de `FX_RATE_INVALID` : un texte **constant**, jamais le
/// `Debug` d'un type interne (#2175) ; le détail est au journal du serveur.
pub const FX_RATE_INVALID_MESSAGE: &str =
    "le cours de change ne peut pas se calculer, détail au journal du serveur";

/// Le `details.message` de `VALIDATION_ERROR` / `conversion_refused` : constant
/// comme [`FX_RATE_INVALID_MESSAGE`] (#2175).
pub const CONVERSION_REFUSED_MESSAGE: &str = "conversion refusée, détail au journal du serveur";

/// Pourquoi un montant en devise n'a pas de CHF au cours du mois.
#[derive(Debug)]
pub enum EchecCours {
    /// Aucun cours mensuel retenu (`RATE_UNAVAILABLE` à l'acceptation).
    Absent,
    /// Conversion impossible (`FX_RATE_INVALID` à l'acceptation) ; le détail est
    /// au journal, jamais dans un texte rendu (#2175).
    Invalide,
    /// Erreur de base.
    Base(DbError),
}

/// Story 82-5a (AC-7, T3) — **le** calcul du CHF d'un montant en devise de
/// [`write_provider_entry`] (cours mensuel retenu au mois de `date`, puis
/// `fx_chf`), partagé avec la revue : l'acceptation convertit l'échec en refus,
/// la revue omet `vat`.
pub async fn chf_au_cours_du_mois(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    currency: &str,
    amount: Decimal,
    date: NaiveDate,
) -> Result<(Decimal, SourceRate), EchecCours> {
    let Some(rate) = cours_du_mois(tx, company_id, currency, date)
        .await
        .map_err(EchecCours::Base)?
    else {
        return Err(EchecCours::Absent);
    };
    let chf = kesh_core::accounting::fx::fx_chf(&amount, &rate.rate).map_err(|e| {
        // `warn`, non `error` : la revue lit aussi ce calcul et absorbe l'échec
        // (`vat` omis) ; un cours stocké hors bornes écrirait une ligne à chaque
        // chargement (angle mort assumé, #2175).
        tracing::warn!(
            error = ?e,
            currency,
            %amount,
            "CHF au cours du mois impossible"
        );
        EchecCours::Invalide
    })?;
    Ok((chf, rate))
}

/// Ce qu'écrit [`write_provider_entry`].
pub struct ProviderEntry<'a> {
    /// La transaction (relue sous les verrous).
    pub transaction: &'a BankTransaction,
    /// Le compte du plan du compte de prestataire.
    pub ledger_account_id: i64,
    /// Sa devise.
    pub ledger_currency: &'a str,
    /// La contrepartie, contrôlée avant ([`check_counterparty`]).
    pub counterparty_account_id: i64,
    /// Sa devise (`None` : CHF).
    pub counterparty_currency: Option<&'a str>,
    /// Le genre, pour le libellé.
    pub kind: EntryKind,
    /// Projet analytique (règle).
    pub project_id: Option<i64>,
    /// Le **CHF connu** de la transaction, quand le prestataire le donne :
    /// la ligne du compte de prestataire en devise porte alors ce CHF, au
    /// cours `rate_from_chf(|montant|, CHF)` de provenance `manual` — le CHF
    /// réel fait foi, aucun cours de Kesh, comme la conversion à une écriture.
    /// `None` : cours mensuel retenu (PayPal). Sans effet pour un compte du
    /// plan en CHF (le montant est déjà en CHF). ⚠️ **Aucun appelant
    /// aujourd'hui** : la 39-11c écrit son paiement groupé elle-même, au cours
    /// du mois (amendement A-1) ; champ hérité de la 38-11c2, à retirer ou à
    /// employer au prochain besoin.
    pub known_chf: Option<Decimal>,
    /// Story 82-5a (AC-3) — le codage TVA de la ligne de contrepartie (`fee`,
    /// `rule`) ; `None` pour un retrait et un versement (C-82-5-2). Le plan
    /// écrit et les avertissements de l'écriture s'y inscrivent.
    pub codage: Option<&'a mut Codage>,
}

/// **La** fonction d'écriture du moteur (AC-8) — voir l'en-tête du module.
/// Rend l'identifiant de l'écriture.
pub async fn write_provider_entry(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    entry: ProviderEntry<'_>,
) -> Result<i64, Refusal> {
    let t = entry.transaction;
    let id = t.id;
    if t.amount.is_zero() {
        return Err(failed(
            id,
            "VALIDATION_ERROR",
            serde_json::json!({ "reason": "zero_amount_transaction" }),
        ));
    }
    let date = payment_date(t);
    let amount = t.amount.abs();
    let (chf, foreign) = if entry.ledger_currency == BASE_CURRENCY {
        (amount, None)
    } else if let Some(known) = entry.known_chf {
        // Point d'entrée d'un CHF connu (revue P1, L7) : le CHF fait foi, le
        // cours s'en déduit.
        let chf = known.abs();
        let rate = kesh_core::accounting::fx::rate_from_chf(&amount, &chf).map_err(|e| {
            tracing::warn!(
                error = ?e,
                currency = entry.ledger_currency,
                %amount,
                %chf,
                "cours déduit du CHF connu impossible"
            );
            failed(
                id,
                "FX_RATE_INVALID",
                serde_json::json!({ "currency": entry.ledger_currency, "message": FX_RATE_INVALID_MESSAGE }),
            )
        })?;
        (
            chf,
            Some(ForeignAmount {
                declared_currency: None,
                amount,
                rate,
                source: Some(RateProvenance::Manual),
                rate_derived: false,
            }),
        )
    } else {
        let (chf, rate) = chf_au_cours_du_mois(
            tx,
            ctx.company_id,
            entry.ledger_currency,
            amount,
            date,
        )
        .await
        .map_err(|e| match e {
            EchecCours::Absent => entry_refusal(
                id,
                DbError::RateUnavailable {
                    currency: entry.ledger_currency.to_string(),
                    month: first_of_month(date),
                },
            ),
            EchecCours::Invalide => failed(
                id,
                "FX_RATE_INVALID",
                serde_json::json!({ "currency": entry.ledger_currency, "message": FX_RATE_INVALID_MESSAGE }),
            ),
            EchecCours::Base(e) => db_refusal(id, e),
        })?;
        (
            chf,
            Some(ForeignAmount {
                declared_currency: None,
                amount,
                rate: rate.rate,
                source: Some(rate.source),
                rate_derived: false,
            }),
        )
    };
    // Le prédicat unique de la contrepartie en devise (Story 82-5a, AC-2).
    let counterparty_foreign =
        if contrepartie_en_devise(entry.ledger_currency, entry.counterparty_currency) {
            foreign.clone()
        } else {
            None
        };
    // Crédit du prestataire (entrée) : débit de son compte du plan.
    let incoming = t.amount > Decimal::ZERO;
    let line = |account_id: i64, debit: bool, foreign: Option<ForeignAmount>| NewJournalEntryLine {
        account_id,
        debit: if debit { chf } else { Decimal::ZERO },
        credit: if debit { Decimal::ZERO } else { chf },
        project_id: None,
        foreign,
        vat: None,
    };
    let description: String = (ctx.spec.entry_label)(entry.kind, ctx.account, t)
        .chars()
        .take(DESCRIPTION_MAX_CHARS)
        .collect();
    let mut lines = vec![
        line(entry.ledger_account_id, incoming, foreign),
        line(
            entry.counterparty_account_id,
            !incoming,
            counterparty_foreign,
        ),
    ];
    // Story 82-5a (AC-3) — la ligne de contrepartie (indice 1), groupe 1.
    let mut codage = entry.codage;
    if let Some(c) = codage.as_deref_mut() {
        appliquer_codage(&mut lines, 1, c, 1).map_err(|r| refus_de_codage(id, r))?;
    }
    let new = NewJournalEntry {
        company_id: ctx.company_id,
        entry_date: date,
        journal: Journal::Banque,
        description,
        project_id: entry.project_id,
        lines,
    };
    let fiscal_year = fiscal_years::find_open_covering_date(tx, ctx.company_id, date)
        .await
        .map_err(|e| db_refusal(id, e))?;
    let Some(fiscal_year) = fiscal_year else {
        return Err(failed(
            id,
            "RECONCILIATION_FISCAL_YEAR_CLOSED",
            serde_json::json!({ "entryDate": date.to_string() }),
        ));
    };
    // Flux de rapprochement : garde de postabilité désactivée (14-3b, D-A0),
    // la contrepartie est contrôlée avant.
    let ecrite = journal_entries::create_in_tx(tx, fiscal_year.id, ctx.acteur, new, false)
        .await
        .map_err(|e| entry_refusal(id, e))?;
    if let Some(c) = codage {
        c.avertissements = ecrite.vat_warnings.iter().map(avertissement_json).collect();
    }
    Ok(ecrite.entry.id)
}

/// Passe la transaction `reconciled` sur l'écriture (version lue sous les
/// verrous) ; ligne non mise à jour → `RECONCILIATION_ALREADY_RECONCILED`.
pub async fn mark_reconciled(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    t: &BankTransaction,
    journal_entry_id: i64,
) -> Result<(), Refusal> {
    let updated = reconciliation_repo::mark_reconciled_in_tx(
        tx,
        ctx.company_id,
        t.id,
        journal_entry_id,
        t.version,
    )
    .await
    .map_err(|e| db_refusal(t.id, e))?;
    if updated {
        Ok(())
    } else {
        Err(failed(
            t.id,
            "RECONCILIATION_ALREADY_RECONCILED",
            serde_json::json!({ "reason": "race_during_update" }),
        ))
    }
}

// ---------------------------------------------------------------------------
// Les genres communs
// ---------------------------------------------------------------------------

/// `link_entry` : rattachement à une écriture déjà passée, par
/// `link_entry_in_tx` (aucune écriture). Rejugement : transaction pending, de
/// genre admis au rattachement ([`admits_link`] : encaissement, ou genre que
/// le prestataire déclare par `ProviderSpec::linkable` — Wise : `Other` de
/// préfixe `TRANSFER` et versement Stripe, 39-11c AC-4 ; PayPal et Stripe n'en
/// déclarent aucun : un versement Stripe ne se rattache pas côté Stripe, il s'y
/// propose en `payout`) ; pour un **encaissement**, l'identifiant figure
/// toujours au libellé de l'écriture, **une seule** écriture de vente de
/// l'exercice le porte (#1477, la règle de la revue : plusieurs → à examiner,
/// jamais proposées) et la vente n'est pas déjà rattachée (sinon périmée). Pour
/// tout genre, l'écriture a été prise `FOR UPDATE` au début du lot, avant toute lecture ordinaire ([`run_batch`]) : les lectures de ce
/// rejugement et l'étape 4.4 de `link_entry_in_tx` (mouvement, devise,
/// contre-passation, liens) voient donc tout ce qui a été commité sur elle
/// avant, et rien ne peut la changer jusqu'au commit du lot (H1).
pub async fn accept_link_entry(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    journal_entry_id: i64,
) -> Result<ProviderAccepted, Refusal> {
    if !ctx.locked_entries.contains(&journal_entry_id) {
        // Écriture absente (ou d'une autre société) : `link_entry_in_tx` la
        // refuse `NOT_FOUND` à l'étape 4.2. Sinon, une proposition propre qui
        // n'a pas déclaré l'écriture (`entries_to_lock`) : refusée plutôt que
        // rattachée sur une vue née trop tôt.
        let exists = reads::entry_description(&mut **tx, ctx.company_id, journal_entry_id)
            .await
            .map_err(|e| db_refusal(bank_transaction_id, e))?
            .is_some();
        if exists {
            return Err(db_refusal(
                bank_transaction_id,
                DbError::Invariant(
                    "rattachement d'un prestataire : écriture non verrouillée au début du lot \
                     (EngineProposal::entries_to_lock)"
                        .into(),
                ),
            ));
        }
    }
    let r = rejudge(tx, ctx, bank_transaction_id, |k| admits_link(ctx.spec, k)).await?;
    let sale = (ctx.spec.classify)(&r.transaction) == ProviderKind::SaleReceipt;
    if sale {
        let key = (ctx.spec.match_key)(&r.transaction).map(str::to_string);
        let description = reads::entry_description(&mut **tx, ctx.company_id, journal_entry_id)
            .await
            .map_err(|e| db_refusal(bank_transaction_id, e))?;
        let Some(key) =
            key.filter(|k| description.is_some_and(|d| (ctx.spec.extract_ids)(&d).contains(k)))
        else {
            return Err(stale(bank_transaction_id, "entry_changed"));
        };
        if ctx.ambiguous_sales.contains(&(journal_entry_id, key)) {
            return Err(stale(bank_transaction_id, "entry_changed"));
        }
        let links = reads::entry_link_count(&mut **tx, ctx.company_id, journal_entry_id)
            .await
            .map_err(|e| db_refusal(bank_transaction_id, e))?;
        if links > 0 {
            return Err(stale(bank_transaction_id, "entry_linked"));
        }
    } else {
        // L'autre côté déjà passé d'un virement (Wise) : jamais l'écriture qui
        // nomme une autre transaction du même genre (`names_another`), ni une
        // autre écriture que celle déjà passée de la transaction quand il y en
        // a une (`already_posted_entries`) — les règles de la
        // revue, rejugées ici pour une proposition forgée ou périmée.
        let description = reads::entry_description(&mut **tx, ctx.company_id, journal_entry_id)
            .await
            .map_err(|e| db_refusal(bank_transaction_id, e))?;
        let on_target = linked_to_entries(tx, ctx.company_id, &[journal_entry_id])
            .await
            .map_err(|e| db_refusal(bank_transaction_id, e))?;
        let own = own_keys(
            tx,
            ctx.company_id,
            ctx.spec,
            &r.transaction,
            r.ledger_account_id,
            &on_target,
        )
        .await
        .map_err(|e| db_refusal(bank_transaction_id, e))?;
        let on_target: Vec<&BankTransaction> = on_target.iter().collect();
        if description
            .is_some_and(|d| names_another(ctx.spec, &r.transaction, &d, &on_target, &own))
        {
            return Err(stale(bank_transaction_id, "entry_changed"));
        }
        let named = already_posted_entries(
            tx,
            ctx.company_id,
            ctx.spec,
            &[r.balance],
            std::slice::from_ref(&r.transaction),
        )
        .await
        .map_err(|e| db_refusal(bank_transaction_id, e))?
        .remove(&bank_transaction_id);
        if named.is_some_and(|e| e != journal_entry_id) {
            return Err(stale(bank_transaction_id, "entry_changed"));
        }
    }
    let req = LinkEntryRequest {
        company_id: ctx.company_id,
        bank_account_id: r.balance.account.id,
        bank_transaction_id,
        journal_entry_id,
        bank_ledger_account_id: r.ledger_account_id,
        bank_ledger_currency: r.balance.currency(),
        user_id: ctx.acteur.user_id,
        actor_api_key_id: ctx.acteur.api_key_id,
    };
    let linked = match link_entry_in_tx(tx, req).await {
        Ok(Ok(l)) => l,
        Ok(Err(refusal)) => {
            let code = match refusal {
                LinkRefusal::NotFound => "NOT_FOUND",
                LinkRefusal::NotPending => "RECONCILIATION_TRANSACTION_NOT_PENDING",
                LinkRefusal::NotLinkable => "RECONCILIATION_ENTRY_NOT_LINKABLE",
            };
            return Err(failed(
                bank_transaction_id,
                code,
                serde_json::json!({ "journalEntryId": journal_entry_id }),
            ));
        }
        Err(e) => return Err(entry_refusal(bank_transaction_id, e)),
    };
    Ok(ProviderAccepted::sans_tva(
        "link_entry",
        vec![bank_transaction_id],
        vec![linked.journal_entry_id],
        None,
    ))
}

/// `fee` : frais au compte de frais réglé (inchangé depuis la revue, sinon
/// périmée), compte de charge actif et imputable ; frais prélevé : débit
/// frais / crédit prestataire, frais rendu : l'inverse. Story 82-5a : la ligne
/// du compte de frais reçoit le code choisi (`choix`) ou proposé par son défaut.
pub async fn accept_fee(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    fee_account_id: i64,
    choix: ChoixTva,
) -> Result<ProviderAccepted, Refusal> {
    let r = rejudge_writing(tx, ctx, bank_transaction_id, |k| k == ProviderKind::Fee).await?;
    if r.balance.account.provider_settings.fee_account_id != Some(fee_account_id) {
        return Err(stale(bank_transaction_id, "provider_settings_changed"));
    }
    let compte = check_counterparty_account(
        tx,
        ctx,
        bank_transaction_id,
        fee_account_id,
        r.ledger_account_id,
        CounterpartyRule::Expense,
    )
    .await?;
    let mut codage = codage_de_contrepartie(
        tx,
        ctx,
        bank_transaction_id,
        &compte,
        payment_date(&r.transaction),
        choix,
    )
    .await?;
    let entry_id = write_provider_entry(
        tx,
        ctx,
        ProviderEntry {
            transaction: &r.transaction,
            ledger_account_id: r.ledger_account_id,
            ledger_currency: r.balance.currency(),
            counterparty_account_id: fee_account_id,
            counterparty_currency: compte.currency.as_deref(),
            kind: EntryKind::Fee,
            project_id: None,
            known_chf: None,
            codage: Some(&mut codage),
        },
    )
    .await?;
    mark_reconciled(tx, ctx, &r.transaction, entry_id).await?;
    Ok(
        ProviderAccepted::sans_tva("fee", vec![bank_transaction_id], vec![entry_id], None)
            .avec_codage(&codage),
    )
}

/// `rule` : transaction de genre admis à la règle ([`admits_rule`] : `Other`,
/// ou genre que le prestataire déclare) ; la règle (active, qui correspond
/// toujours, même contrepartie ; sinon périmée), contrepartie contrôlée comme
/// `accept_one_rule` ; en CHF, ou dans la devise de la transaction ; projet par
/// défaut revalidé ; écriture, compteur d'application et trace
/// `reconciliation_rule.applied`, comme `accept_one_rule`.
pub async fn accept_rule(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    rule_id: i64,
    counterparty_account_id: i64,
    choix: ChoixTva,
) -> Result<ProviderAccepted, Refusal> {
    let r = rejudge_writing(tx, ctx, bank_transaction_id, |k| admits_rule(ctx.spec, k)).await?;
    let rule = reconciliation_rules::find_by_id_for_company(&mut **tx, ctx.company_id, rule_id)
        .await
        .map_err(|e| db_refusal(bank_transaction_id, e))?;
    let Some(rule) = rule.filter(|rule| {
        rule.active
            && rule.counterparty_account_id == counterparty_account_id
            && rule_matches(rule, &r.transaction)
    }) else {
        return Err(stale(bank_transaction_id, "rule_no_longer_matches"));
    };
    let compte = check_counterparty_account(
        tx,
        ctx,
        bank_transaction_id,
        counterparty_account_id,
        r.ledger_account_id,
        CounterpartyRule::Rule,
    )
    .await?;
    let currency = compte.currency.clone();
    // Une contrepartie en devise ne sert qu'une transaction dans cette devise
    // (même source que la revue, `matching_rule` : la devise de la transaction).
    if let Some(c) = currency.as_deref()
        && c != r.transaction.currency
    {
        return Err(failed(
            bank_transaction_id,
            "COUNTERPARTY_CURRENCY_MISMATCH",
            serde_json::json!({
                "accountId": counterparty_account_id,
                "accountCurrency": c,
                "transactionCurrency": r.transaction.currency,
            }),
        ));
    }
    if let Some(pid) = rule.default_project_id
        && let Err(e) = projects::validate_taggable_in_tx(tx, ctx.company_id, &[pid]).await
    {
        if is_deadlock_error(&e) {
            return Err(Refusal::Abort(e));
        }
        return Err(Refusal::Failed(project_error_to_failed_proposal(
            bank_transaction_id,
            Some(pid),
            e,
        )));
    }
    let mut codage = codage_de_contrepartie(
        tx,
        ctx,
        bank_transaction_id,
        &compte,
        payment_date(&r.transaction),
        choix,
    )
    .await?;
    let entry_id = write_provider_entry(
        tx,
        ctx,
        ProviderEntry {
            transaction: &r.transaction,
            ledger_account_id: r.ledger_account_id,
            ledger_currency: r.balance.currency(),
            counterparty_account_id,
            counterparty_currency: currency.as_deref(),
            kind: EntryKind::Rule,
            project_id: rule.default_project_id,
            known_chf: None,
            codage: Some(&mut codage),
        },
    )
    .await?;
    mark_reconciled(tx, ctx, &r.transaction, entry_id).await?;
    let accepted = ProviderAccepted::sans_tva(
        "rule",
        vec![bank_transaction_id],
        vec![entry_id],
        Some(rule_id),
    )
    .avec_codage(&codage);
    record_rule_applied(
        tx,
        ctx,
        &rule,
        &r.transaction,
        entry_id,
        accepted.vat_audit.as_ref(),
    )
    .await?;
    Ok(accepted)
}

/// L'application d'une règle, une fois l'écriture passée et la transaction
/// `t` rapprochée : le compteur d'application et la trace
/// `reconciliation_rule.applied`, comme `accept_one_rule`. **Seule**
/// définition : la règle d'une transaction ([`accept_rule`]) et celle d'un
/// paiement par carte Wise groupé (Story 39-11c, `t` sa ligne principale)
/// l'appellent.
pub async fn record_rule_applied(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    rule: &kesh_db::entities::ReconciliationRule,
    t: &BankTransaction,
    entry_id: i64,
    vat_audit: Option<&serde_json::Value>,
) -> Result<(), Refusal> {
    let applied_count_after =
        reconciliation_rules::increment_applied_count_in_tx(tx, ctx.company_id, rule.id)
            .await
            .map_err(|e| db_refusal(t.id, e))?;
    let entry_date = payment_date(t);
    let mut details = serde_json::json!({
        "rule_id": rule.id,
        "rule_label": rule.label,
        "match_type": rule.match_type.as_str(),
        "match_value": rule.match_value,
        "bank_transaction_id": t.id,
        "counterparty_account_id": rule.counterparty_account_id,
        "journal_entry_id": entry_id,
        "applied_count_after": applied_count_after,
        "value_date": t.value_date.map(|d| d.to_string()),
        "entry_date": entry_date.to_string(),
        "was_previously_rejected": t.auto_match_rejected_at.is_some(),
    });
    // Story 82-5a (AC-8) — l'objet `vat` à la racine, seulement s'il y a lieu.
    if let Some(vat) = vat_audit {
        details["vat"] = vat.clone();
    }
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            ctx.acteur.user_id,
            ctx.acteur.api_key_id,
            "reconciliation_rule.applied",
            "reconciliation_rules",
            rule.id,
            Some(details),
        ),
    )
    .await
    .map_err(|e| db_refusal(t.id, e))?;
    Ok(())
}

/// `withdrawal` : retrait d'un solde **CHF** (sinon périmé) vers le compte
/// choisi, compte d'actif imputable en CHF : débit contrepartie / crédit
/// prestataire. Le mouvement de la banque, importé par CAMT, se rattache à la
/// même écriture comme l'autre côté d'un virement (34-11b).
pub async fn accept_withdrawal(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    bank_transaction_id: i64,
    counterparty_account_id: i64,
) -> Result<ProviderAccepted, Refusal> {
    let r = rejudge_writing(tx, ctx, bank_transaction_id, |k| {
        k == ProviderKind::Withdrawal
    })
    .await?;
    if r.balance.currency() != BASE_CURRENCY {
        return Err(stale(bank_transaction_id, "withdrawal_foreign_currency"));
    }
    let currency = check_counterparty(
        tx,
        ctx,
        bank_transaction_id,
        counterparty_account_id,
        r.ledger_account_id,
        CounterpartyRule::AssetChf,
    )
    .await?;
    let entry_id = write_provider_entry(
        tx,
        ctx,
        ProviderEntry {
            transaction: &r.transaction,
            ledger_account_id: r.ledger_account_id,
            ledger_currency: r.balance.currency(),
            counterparty_account_id,
            counterparty_currency: currency.as_deref(),
            kind: EntryKind::Withdrawal,
            project_id: None,
            known_chf: None,
            // Virement entre comptes propres : jamais codé (C-82-5-2).
            codage: None,
        },
    )
    .await?;
    mark_reconciled(tx, ctx, &r.transaction, entry_id).await?;
    Ok(ProviderAccepted::sans_tva(
        "withdrawal",
        vec![bank_transaction_id],
        vec![entry_id],
        None,
    ))
}

/// La paire (`debit`, `credit`) est-elle toujours la **seule** possible (#1477) ?
/// La règle de la revue ([`pair_conversion`]), au même périmètre : les
/// conversions en attente du compte de prestataire datées dans l'exercice de la
/// moitié débitée, celles qui sont déjà comptabilisées exceptées. Une conversion
/// de même clé arrivée après la revue la rend ambiguë : l'utilisateur relit la
/// revue. Sans exercice à cette date, l'écriture est refusée plus loin.
async fn still_only_pair(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    debit: &BankTransaction,
    credit: &BankTransaction,
) -> Result<bool, Refusal> {
    let refuse = |e| db_refusal(debit.id, e);
    let Some(fiscal_year) =
        fiscal_years::find_covering_date_in_tx(tx, ctx.company_id, debit.booking_date)
            .await
            .map_err(refuse)?
    else {
        return Ok(true);
    };
    let mut keys: Vec<String> = [debit, credit]
        .into_iter()
        .flat_map(|t| [&t.transaction_id, &t.end_to_end_id])
        .flatten()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let own: Vec<i64> = ctx.balances.keys().copied().collect();
    let others: Vec<BankTransaction> = reads::pending_sharing_keys(
        &mut **tx,
        ctx.company_id,
        &own,
        fiscal_year.start_date,
        fiscal_year.end_date,
        &keys,
    )
    .await
    .map_err(refuse)?
    .into_iter()
    .filter(|t| t.id != debit.id && t.id != credit.id)
    .filter(|t| (ctx.spec.classify)(t) == ProviderKind::Conversion)
    .collect();
    if others.is_empty() {
        return Ok(true);
    }
    let balances: Vec<&ProviderBalance> = ctx.balances.values().collect();
    let posted = already_posted_entries(tx, ctx.company_id, ctx.spec, &balances, &others)
        .await
        .map_err(refuse)?;
    let mut candidates: Vec<&BankTransaction> = vec![debit, credit];
    candidates.extend(others.iter().filter(|t| !posted.contains_key(&t.id)));
    Ok(pair_conversion(debit, &candidates, ctx.spec).is_some())
}

/// `conversion` : les deux moitiés rejugées (pending, genre conversion, du
/// compte de prestataire, débitée < 0 < créditée, devises différentes,
/// reconnues par `conversion_halves`, et chacune **seule partenaire** de
/// l'autre, [`still_only_pair`], #1477 ; sinon périmée), plan pur
/// (`plan_conversion`), écriture par `create_provider_conversion_in_tx`
/// (une écriture pointée par les deux transactions si un côté est en CHF ;
/// deux sinon, chaque transaction sur celle de son compte).
pub async fn accept_conversion(
    tx: &mut sqlx::Transaction<'_, MySql>,
    ctx: &AcceptContext<'_>,
    debit_transaction_id: i64,
    credit_transaction_id: i64,
) -> Result<ProviderAccepted, Refusal> {
    let id = debit_transaction_id;
    let is_conversion = |k| k == ProviderKind::Conversion;
    let debit = rejudge_writing(tx, ctx, debit_transaction_id, is_conversion).await?;
    let credit = rejudge_writing(tx, ctx, credit_transaction_id, is_conversion)
        .await
        .map_err(|r| match r {
            // Le refus nomme toujours la transaction débitée.
            Refusal::Failed(mut f) => {
                f.bank_transaction_id = id;
                Refusal::Failed(f)
            }
            abort => abort,
        })?;
    let paired = debit.transaction.amount < Decimal::ZERO
        && credit.transaction.amount > Decimal::ZERO
        && debit.balance.currency() != credit.balance.currency()
        && conversion_halves(&debit.transaction, &credit.transaction, ctx.spec)
        && still_only_pair(tx, ctx, &debit.transaction, &credit.transaction).await?;
    if !paired {
        return Err(stale(id, "conversion_pair_changed"));
    }
    let source = ConversionSide {
        ledger_account_id: debit.ledger_account_id,
        currency: debit.balance.currency().to_string(),
        amount: debit.transaction.amount.abs(),
    };
    let target = ConversionSide {
        ledger_account_id: credit.ledger_account_id,
        currency: credit.balance.currency().to_string(),
        amount: credit.transaction.amount.abs(),
    };
    let source_date = payment_date(&debit.transaction);
    let source_rate = if source.currency != BASE_CURRENCY && target.currency != BASE_CURRENCY {
        Some(month_rate(tx, ctx.company_id, id, &source.currency, source_date).await?)
    } else {
        None
    };
    let plan = plan_conversion(&source, &target, source_rate).map_err(|e| match e {
        // La devise du côté dont le cours est en cause (revue P1, L4).
        PlanError::RateInvalid { currency } => failed(
            id,
            "FX_RATE_INVALID",
            serde_json::json!({ "currency": currency, "message": FX_RATE_INVALID_MESSAGE }),
        ),
        // Montant nul, même devise, cours source absent : la paire jugée
        // ci-dessus ne le permet pas (défense en profondeur, motif constant).
        PlanError::ZeroAmount | PlanError::SameCurrency | PlanError::MissingRate => {
            stale(id, "conversion_pair_changed")
        }
    })?;
    let description: String =
        (ctx.spec.entry_label)(EntryKind::Conversion, ctx.account, &debit.transaction)
            .chars()
            .take(DESCRIPTION_MAX_CHARS)
            .collect();
    let entries = create_provider_conversion_in_tx(
        tx,
        ctx.company_id,
        ctx.acteur,
        plan,
        source_date,
        payment_date(&credit.transaction),
        description,
    )
    .await
    .map_err(|e| match e.kind {
        ConversionErrorKind::Db(db) => entry_refusal(id, db),
        ConversionErrorKind::NoFiscalYear(date) | ConversionErrorKind::FiscalYearClosed(date) => {
            failed(
                id,
                "RECONCILIATION_FISCAL_YEAR_CLOSED",
                serde_json::json!({ "entryDate": date.to_string() }),
            )
        }
        other => {
            // Le détail au journal (forme champ), un texte constant au client (#2175).
            tracing::warn!(
                error = ?other,
                bank_transaction_id = id,
                "conversion de prestataire refusée"
            );
            failed(
                id,
                "VALIDATION_ERROR",
                serde_json::json!({ "reason": "conversion_refused", "message": CONVERSION_REFUSED_MESSAGE }),
            )
        }
    })?;
    let (debit_entry, credit_entry) = match entries.as_slice() {
        [single] => (*single, *single),
        [first, second] => (*first, *second),
        _ => {
            return Err(db_refusal(
                id,
                DbError::Invariant("conversion de prestataire : écritures manquantes".into()),
            ));
        }
    };
    mark_reconciled(tx, ctx, &debit.transaction, debit_entry).await?;
    mark_reconciled(tx, ctx, &credit.transaction, credit_entry)
        .await
        .map_err(|r| match r {
            Refusal::Failed(mut f) => {
                f.bank_transaction_id = id;
                Refusal::Failed(f)
            }
            abort => abort,
        })?;
    let mut journal_entry_ids = vec![debit_entry];
    if credit_entry != debit_entry {
        journal_entry_ids.push(credit_entry);
    }
    Ok(ProviderAccepted::sans_tva(
        "conversion",
        vec![debit_transaction_id, credit_transaction_id],
        journal_entry_ids,
        None,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(entry: i64, account: i64, debit: &str, chf: &str, cur: &str) -> reads::SaleEntryLine {
        reads::SaleEntryLine {
            journal_entry_id: entry,
            entry_number: entry,
            entry_date: NaiveDate::from_ymd_opt(2025, 1, 2).unwrap(),
            description: format!("e{entry}"),
            account_id: account,
            debit_total: debit.parse().unwrap(),
            chf_movement: chf.parse().unwrap(),
            currency_movement: cur.parse().unwrap(),
            linked: 0,
        }
    }

    fn revue_de(propositions: Vec<(Proposal, i64, i64, &str)>) -> Review<Proposal> {
        let mut review = Review::default();
        for (proposal, id, bank_account_id, montant) in propositions {
            review.proposals.push(ReviewProposal {
                proposal,
                transaction: kesh_reconciliation::provider_review::TransactionSummary {
                    id,
                    bank_account_id,
                    date: NaiveDate::from_ymd_opt(2026, 6, 18).unwrap(),
                    amount: montant.parse().unwrap(),
                    currency: "CHF".into(),
                    provider_type: None,
                    name: None,
                    transaction_id: None,
                    counterparty_email: None,
                },
                other_transaction: None,
                entry: None,
                vat: None,
            });
        }
        review
    }

    fn regle(id: i64, contrepartie: i64) -> Proposal {
        Proposal::Rule {
            bank_transaction_id: id,
            rule_id: 1,
            counterparty_account_id: contrepartie,
            vat_code_id: None,
        }
    }

    /// Story 110-4 — la table des candidates : une entrée par proposition qui
    /// débite, regroupée par compte bancaire ; ni les frais, ni les crédits.
    #[test]
    fn candidates_du_bleu_une_par_proposition_qui_debite() {
        let review = revue_de(vec![
            (regle(1, 500), 1, 10, "-100.00"),
            (regle(2, 501), 2, 10, "-20.00"),
            (regle(3, 500), 3, 11, "-5.00"),
            // Crédite la banque : écartée.
            (regle(4, 500), 4, 10, "50.00"),
            // Frais : aucun compte débité.
            (
                Proposal::Fee {
                    bank_transaction_id: 5,
                    fee_account_id: 600,
                    vat_code_id: None,
                },
                5,
                10,
                "-1.00",
            ),
            // Conversion et rattachement : jamais de pastille.
            (
                Proposal::Conversion {
                    debit_transaction_id: 6,
                    credit_transaction_id: 7,
                },
                6,
                10,
                "-30.00",
            ),
            (
                Proposal::LinkEntry {
                    bank_transaction_id: 8,
                    journal_entry_id: 9,
                },
                8,
                10,
                "-40.00",
            ),
            // Retrait : la contrepartie préremplie, rien quand elle est vide.
            (
                Proposal::Withdrawal {
                    bank_transaction_id: 12,
                    counterparty_account_id: Some(502),
                },
                12,
                11,
                "-60.00",
            ),
            (
                Proposal::Withdrawal {
                    bank_transaction_id: 13,
                    counterparty_account_id: None,
                },
                13,
                11,
                "-70.00",
            ),
        ]);
        let table = debited_candidates(&review, contrepartie_debitee_commune);
        let ids = |c: i64| -> Vec<(i64, i64)> {
            table
                .get(&c)
                .map(|v| {
                    v.iter()
                        .map(|p| (p.bank_transaction_id, p.ledger_account_id))
                        .collect()
                })
                .unwrap_or_default()
        };
        assert_eq!(ids(10), vec![(1, 500), (2, 501)]);
        assert_eq!(ids(11), vec![(3, 500), (12, 502)]);
        assert_eq!(table.len(), 2);
        // Le montant et la devise sont ceux de la transaction.
        assert_eq!(table[&10][0].amount, Decimal::new(-10000, 2));
        assert_eq!(table[&10][0].currency, "CHF");
    }

    #[test]
    fn candidates_du_bleu_table_vide_sans_proposition_qui_debite() {
        let review = revue_de(vec![(regle(4, 500), 4, 10, "50.00")]);
        assert!(debited_candidates(&review, contrepartie_debitee_commune).is_empty());
        let vide: Review<Proposal> = Review::default();
        assert!(debited_candidates(&vide, contrepartie_debitee_commune).is_empty());
    }

    #[test]
    fn ecritures_de_vente_regroupees_et_comptees_dans_la_devise_du_compte() {
        let currencies: HashMap<i64, String> =
            [(1020, "CHF".to_string()), (1021, "USD".to_string())].into();
        let sales = sale_entries_of(
            vec![
                line(1, 1021, "22.50", "22.50", "25.00"),
                line(2, 1020, "0", "-10", "0"),
                line(3, 1020, "5", "5", "0"),
                line(3, 1021, "0", "-4.50", "-5.00"),
            ],
            &currencies,
        );
        // L'écriture 2 n'a aucune ligne au débit : écartée.
        assert_eq!(
            sales.iter().map(|s| s.journal_entry_id).collect::<Vec<_>>(),
            [1, 3]
        );
        assert_eq!(sales[0].movements[0].amount, Decimal::new(2500, 2));
        assert_eq!(sales[0].movements[0].currency, "USD");
        assert_eq!(sales[1].movements.len(), 2);
        assert_eq!(sales[1].movements[0].amount, Decimal::new(5, 0));
        assert_eq!(sales[1].movements[1].amount, Decimal::new(-500, 2));
    }

    /// ⚠️ Malgré son nom, ce test n'a **aucun cas 1213** : une
    /// `MySqlDatabaseError` ne se construit pas hors de sqlx. L'interblocage
    /// rendu en `Refusal::Abort` (jamais dans `failed[]`) est prouvé de bout en
    /// bout par `interblocage_rejoue_*` (`paypal_reconciliation_e2e.rs`,
    /// `stripe_reconciliation_e2e.rs`, `wise_reconciliation_e2e.rs`), qui
    /// exigent `failed == []` et un rejeu (Story 108-1, AC4).
    #[test]
    fn un_interblocage_n_est_jamais_un_refus_par_proposition() {
        // Une erreur de base quelconque : `DATABASE_ERROR`.
        match db_refusal(7, DbError::Invariant("x".into())) {
            Refusal::Failed(f) => {
                assert_eq!(f.error_code, "DATABASE_ERROR");
                assert_eq!(f.bank_transaction_id, 7);
            }
            Refusal::Abort(_) => panic!("pas un interblocage"),
        }
        // Un refus métier garde son code.
        match entry_refusal(7, DbError::OptimisticLockConflict) {
            Refusal::Failed(f) => assert_eq!(f.error_code, "OPTIMISTIC_LOCK_CONFLICT"),
            Refusal::Abort(_) => panic!("pas un interblocage"),
        }
        match entry_refusal(
            7,
            DbError::RateUnavailable {
                currency: "USD".into(),
                month: NaiveDate::from_ymd_opt(2025, 3, 1).unwrap(),
            },
        ) {
            Refusal::Failed(f) => {
                assert_eq!(f.error_code, "RATE_UNAVAILABLE");
                assert_eq!(
                    f.details.unwrap(),
                    serde_json::json!({ "currency": "USD", "month": "2025-03-01" })
                );
            }
            Refusal::Abort(_) => panic!("pas un interblocage"),
        }
    }

    /// Story 108-1 (#936, AC1) — `db_refusal` ne recopie pas le texte de
    /// l'erreur de base dans `failed[]` : `details.message` fixe, témoin absent.
    #[test]
    fn db_refusal_ne_recopie_pas_l_erreur() {
        use crate::routes::reconciliation::database_error_tests::{
            assert_panne_sans_fuite, erreurs_internes,
        };
        for err in erreurs_internes() {
            match db_refusal(7, err) {
                Refusal::Failed(f) => assert_panne_sans_fuite(&f, 7),
                Refusal::Abort(_) => panic!("pas un interblocage"),
            }
        }
    }

    #[test]
    fn forme_des_propositions_au_pre_vol() {
        let ok = Proposal::Fee {
            bank_transaction_id: 1,
            fee_account_id: 2,
            vat_code_id: None,
        };
        assert!(EngineProposal::check_shape(&ok).is_ok());
        let sans_contrepartie = Proposal::Withdrawal {
            bank_transaction_id: 1,
            counterparty_account_id: None,
        };
        assert!(EngineProposal::check_shape(&sans_contrepartie).is_err());
        let negatif = Proposal::Conversion {
            debit_transaction_id: 1,
            credit_transaction_id: -2,
        };
        assert!(EngineProposal::check_shape(&negatif).is_err());
    }
}
