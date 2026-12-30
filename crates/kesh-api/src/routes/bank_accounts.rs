//! Routes bank-accounts — Story 8-5a-zero (foundation `journal_account_id`)
//! + Story v014-1 (CRUD complet post-onboarding + solde calculé).
//!
//! ## Endpoints
//!
//! - `GET    /api/v1/bank-accounts` — liste les bank_accounts de la company
//!   (tous rôles authentifiés). Query `?includeArchived=true` retourne aussi
//!   les comptes archivés (défaut false). Payload étendu avec `currentBalance`
//!   calculé depuis `journal_entry_lines` (status='Posted', solde toutes années
//!   confondues — cf. FINDING-10 Pass 3 Opus).
//! - `POST   /api/v1/bank-accounts` — création d'un compte bancaire
//!   (Comptable+). Transition primary silencieuse symétrique au PUT. Guard
//!   `step_completed >= 7` (sauf mode demo).
//! - `PUT    /api/v1/bank-accounts/{id}` — édition complète (Comptable+).
//!   Optimistic lock via `version`. Transition primary atomique.
//! - `DELETE /api/v1/bank-accounts/{id}` — soft-delete via `archived=TRUE`
//!   (Comptable+). Refuse 412 si bank_transactions existent OU si primary +
//!   autres comptes actifs.
//! - `PATCH  /api/v1/bank-accounts/{id}` — legacy 8-5a-zero, scope strict
//!   `journal_account_id` (Comptable+). Audit log `details_json.trigger =
//!   "journal_account_link"` (F7 Pass 3 Opus — cohérence audit avec PUT).
//! - `POST   /api/v1/bank-accounts/{id}/close` et `…/reopen` — Story 28-4a
//!   (#642) : clore un compte (lecture seule, historique conservé) et le
//!   rouvrir (Comptable+). `PUT`, `PATCH` et `DELETE` refusent un compte clos
//!   en `409 BANK_ACCOUNT_CLOSED` ; `GET` l'écarte sauf `?includeClosed=true`.
//!
//! Audit log émis depuis le handler (jamais le repo) dans la même transaction
//! que les UPDATEs — atomicité garantie. Court-circuit no-op KF-004 sur le
//! PATCH legacy.

use crate::audit::AuditActor;
use axum::Extension;
use axum::Json;
use axum::extract::Query;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use kesh_db::entities::JournalEntryWithLines;
use kesh_db::entities::account::AccountType;
use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::bank_account::{
    BANK_ACCOUNT_BANK_NAME_MAX_CHARS, BANK_ACCOUNT_DESCRIPTION_MAX_CHARS, BankAccount,
    BankAccountKind, NewBankAccount, PROVIDER_ACCOUNT_MAX_CHARS, PROVIDER_STRIPE, PROVIDER_WISE,
    PaypalSettings, ProviderSettings, StripeSettings, bank_account_display_name,
};
use kesh_db::errors::{DbError, NonPostableAccount};
use kesh_db::repositories::bank_accounts::BankAccountPutFields;
use kesh_db::repositories::company_invoice_settings::{self, ClaimAccounts};
use kesh_db::repositories::opening_complement::{self, ComplementLine, ComplementScope};
use kesh_db::repositories::{accounts, audit_log, bank_accounts, onboarding};
use kesh_i18n::Locale;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{MySql, Transaction};

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::provider_env::ProviderApiStatus;

use super::tx::{begin_sur, commit};

// ===========================================================================
// Payload types
// ===========================================================================

/// Body du PATCH `/bank-accounts/{id}`.
///
/// Story 8-5a-zero : un seul champ mutable v0.1 (`journalAccountId`).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatchJournalLinkBody {
    /// `Some(account_id)` lie au compte comptable, `None` délie.
    pub journal_account_id: Option<i64>,
    /// Optimistic lock — version attendue de la row.
    pub version: i32,
}

/// Body du POST `/bank-accounts` — création v014-1.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBankAccountBody {
    pub bank_name: String,
    /// Story 26-2a (#622) — description optionnelle ; absente ou `null` →
    /// pas de description.
    #[serde(default)]
    pub description: Option<String>,
    /// Story 34-11a2 (#972, validation P3, 4.1) — facultatif au niveau du
    /// corps : obligatoire pour un compte bancaire (`400` de
    /// [`validate_bank_input`], comme en 0.17.5), refusé pour une carte.
    #[serde(default)]
    pub iban: Option<String>,
    #[serde(default)]
    pub qr_iban: Option<String>,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub journal_account_id: Option<i64>,
    /// Story 34-11a2 — type du compte ; absent = compte bancaire (un corps
    /// 0.17.5 passe inchangé). Immuable ensuite.
    #[serde(default)]
    pub account_kind: Option<BankAccountKind>,
    /// Story 34-11a2 — quatre derniers chiffres d'une carte (facultatif).
    /// Absent, `null` ou vide valent absent (C-e341-42).
    #[serde(default)]
    pub card_last4: Option<String>,
    /// Story 34-2 (#533, AC-2) — solde d'ouverture, facultatif. Absent, `null`
    /// ou de montant vide ou nul : aucune écriture, comportement d'avant.
    /// Présent : exige `journalAccountId`.
    #[serde(default)]
    pub opening_balance: Option<OpeningBalanceBody>,
    /// Story 38-11b (AC-2) — réglages PayPal, facultatifs : `{ account,
    /// feeAccountId }`. Présents, le compte est le solde, dans la devise de son
    /// compte du plan, du compte PayPal `account` (IBAN facultatif, compte du
    /// plan obligatoire et admis en devise). Absents ou `null` : un compte
    /// bancaire ordinaire.
    #[serde(default)]
    pub paypal: Option<PaypalSettings>,
    /// Story 39-11b (AC-2) — réglages Wise, de même forme que `paypal` : le
    /// compte est le solde, dans la devise de son compte du plan, du compte Wise
    /// `account`.
    #[serde(default)]
    pub wise: Option<PaypalSettings>,
    /// Story 40-7b (AC-2) — réglages Stripe, facultatifs : `{ account,
    /// feeAccountId, payoutBankAccountId }`. Mêmes règles que `paypal` ; deux
    /// prestataires ensemble (`paypal`, `wise`, `stripe`) sont refusés (`400
    /// VALIDATION_ERROR`).
    #[serde(default)]
    pub stripe: Option<StripeSettings>,
}

/// Sens d'un solde d'ouverture — Story 34-2 (#533, C-e341-7) : le solde **lu
/// sur le relevé**. `debit` (*Avoir*) porte le montant au débit du compte lié,
/// `credit` (*Dette*, un découvert ou une carte) au crédit — quel que soit le
/// type du compte lié. La contrepartie va à l'opposé, au compte de report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OpeningBalanceSide {
    Debit,
    Credit,
}

/// Solde d'ouverture d'un compte bancaire — Story 34-2 (#533). Forme partagée
/// par `POST /bank-accounts` (champ `openingBalance`) et `POST
/// /bank-accounts/{id}/opening-balance` (corps entier).
///
/// `amount` : chaîne décimale positive, au plus quatre décimales (contrôles de
/// `opening_balances::parse_complement_amount`, réemployés). `side` est exigé
/// dès que le montant n'est pas nul.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningBalanceBody {
    #[serde(default)]
    pub amount: Option<String>,
    #[serde(default)]
    pub side: Option<OpeningBalanceSide>,
}

/// Écriture d'ouverture passée avec un compte bancaire — Story 34-2 (#533,
/// AC-2) : de quoi la nommer (numéro, date) et la retrouver.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningEntrySummary {
    pub id: i64,
    pub entry_number: i64,
    pub entry_date: chrono::NaiveDate,
    pub fiscal_year_id: i64,
}

impl From<&JournalEntryWithLines> for OpeningEntrySummary {
    fn from(e: &JournalEntryWithLines) -> Self {
        Self {
            id: e.entry.id,
            entry_number: e.entry.entry_number,
            entry_date: e.entry.entry_date,
            fiscal_year_id: e.entry.fiscal_year_id,
        }
    }
}

/// Réponse `201` de `POST /bank-accounts` — Story 34-2 (#533, AC-2) : le
/// compte, aplati comme avant, plus `openingEntry` **seulement** quand une
/// écriture a été passée (absent sinon : la réponse d'avant, octet pour octet).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedBankAccountResponse {
    #[serde(flatten)]
    pub account: BankAccount,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_entry: Option<OpeningEntrySummary>,
}

/// Body du PUT `/bank-accounts/{id}` — édition complète v014-1.
///
/// **Remplacement complet** : un champ optionnel absent est effacé — `qrIban`
/// comme `description` (Story 26-2a, C-26-2-8, C-26-2-19), et `cardLast4`
/// (Story 34-11a2).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBankAccountBody {
    pub bank_name: String,
    /// Story 26-2a (#622) — description optionnelle ; **absente ⇒ effacée**.
    #[serde(default)]
    pub description: Option<String>,
    /// Story 34-11a2 — voir [`CreateBankAccountBody::iban`].
    #[serde(default)]
    pub iban: Option<String>,
    #[serde(default)]
    pub qr_iban: Option<String>,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub journal_account_id: Option<i64>,
    /// Story 34-11a2 (C-e341-30) — absent = le type courant ; présent et
    /// différent → `400 BANK_ACCOUNT_KIND_IMMUTABLE`.
    #[serde(default)]
    pub account_kind: Option<BankAccountKind>,
    /// Story 34-11a2 — **absents ⇒ effacés** (remplacement complet).
    #[serde(default)]
    pub card_last4: Option<String>,
    /// Story 38-11b (AC-2) — réglages PayPal : **absents = inchangés** (à la
    /// différence des autres champs facultatifs), `null` = retirés, valeur =
    /// posés ou remplacés.
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub paypal: Option<Option<PaypalSettings>>,
    /// Story 39-11b (AC-2) — réglages Wise : mêmes règles que `paypal`
    /// (absents = inchangés, `null` = retirés).
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub wise: Option<Option<PaypalSettings>>,
    /// Story 40-7b (AC-2) — réglages Stripe : mêmes règles que `paypal`
    /// (absents = inchangés, `null` = retirés).
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub stripe: Option<Option<StripeSettings>>,
    /// Optimistic lock.
    pub version: i32,
}

/// Body du DELETE `/bank-accounts/{id}` — archive v014-1.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveBankAccountBody {
    /// Optimistic lock.
    pub version: i32,
}

/// Query string du GET `/bank-accounts` — paramètres `includeArchived` et,
/// depuis la Story 28-4a (#642), `includeClosed` (défaut `false` : un compte
/// clos n'est pas proposé là où l'on écrit).
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ListBankAccountsQuery {
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub include_closed: bool,
}

/// Body de `POST /bank-accounts/{id}/close` — Story 28-4a (#642, AC3).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseBankAccountBody {
    /// Optimistic lock.
    pub version: i32,
    /// Date de clôture, informative (C-28-4-3) ; absente → date du jour, à
    /// Zurich (Story 35-5b, #929).
    #[serde(default)]
    pub closed_on: Option<chrono::NaiveDate>,
}

/// Body de `POST /bank-accounts/{id}/reopen` — Story 28-4a (#642, AC4).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReopenBankAccountBody {
    /// Optimistic lock.
    pub version: i32,
}

/// Payload étendu retourné par GET `/bank-accounts` — Story v014-1 T5.
///
/// `currentBalance: Option<Decimal>` — `None` si `journal_account_id` n'est
/// pas configuré sur ce compte ; sinon solde calculé `SUM(debit) - SUM(credit)`
/// sur `journal_entry_lines` (toutes les écritures du compte sont par
/// construction validées — pas de colonne `status` v0.1).
///
/// `lastTransactionDate: Option<NaiveDate>` — F13 Pass 1 code review (AC#30) :
/// date `MAX(je.entry_date)` agrégée sur le `journal_account_id` lié.
/// `None` si journal_account_id NULL ou aucune écriture.
///
/// `Decimal` est sérialisé via `serde-str` → JSON string. Le frontend convertit
/// via `Number(item.currentBalance)`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BankAccountWithBalance {
    #[serde(flatten)]
    pub account: BankAccount,
    /// **Solde comptable** du compte de grand livre lié (pas le solde bancaire).
    pub current_balance: Option<Decimal>,
    pub last_transaction_date: Option<chrono::NaiveDate>,
    /// Story 25-6-a (#389) — solde de clôture du relevé dont la période se termine
    /// le plus tard (`period_to` le plus récent, non le dernier importé) qui en porte un (CAMT ; un import CSV n'en a pas). Rendu **même sans compte de
    /// grand livre lié** : le relevé est un fait bancaire, seul l'écart exige le
    /// compte lié.
    pub statement_closing_balance: Option<Decimal>,
    /// Date de ce relevé (`period_to`).
    pub statement_date: Option<chrono::NaiveDate>,
    /// Solde comptable à `statement_date`, corrigé des dates de valeur ; `null`
    /// sans relevé, sans compte lié, ou si plusieurs comptes bancaires partagent
    /// le compte de grand livre.
    pub ledger_balance_at_statement: Option<Decimal>,
    /// Story 29-1a (#232, C-29-1-25) — l'écart entre les livres et le relevé,
    /// `bank_accounts::statement_gap`, au centime ; `null` si nul ou non
    /// calculable. Seule définition de l'écart : la page d'accueil l'affiche
    /// sans le recalculer, le contrôle K3 de la préparation de clôture le lit.
    pub statement_gap: Option<Decimal>,
    /// Story 38-12b (AC-1, socle S7) — pour un compte de prestataire,
    /// `{ configured, mode? }` : une série d'identifiants porte son libellé
    /// (`KESH_<P>_<n>_ACCOUNT`), et le mode de l'hôte ; **jamais un secret**.
    /// `null` pour un compte sans prestataire.
    pub provider_api: Option<ProviderApiStatus>,
}

// ===========================================================================
// Body extractors (convertit serde rejection en AppError::Validation 400)
// ===========================================================================

// La macro vit dans `crate::extractors` depuis la Story v016-2a (C-v016-2-19) :
// elle convertit tout rejet du corps en `AppError::Validation` (400 standard
// Kesh) au lieu du 422 Axum natif.
use crate::extractors::impl_validation_extractor;

impl_validation_extractor!(
    PatchJournalLinkBodyExtractor,
    PatchJournalLinkBody,
    "`journalAccountId` Option<i64>, `version` i32"
);
impl_validation_extractor!(
    CreateBankAccountBodyExtractor,
    CreateBankAccountBody,
    "`bankName` str, `description?` str, `iban?` str, `qrIban?` str, `isPrimary?` bool, `journalAccountId?` i64, `accountKind?` (`bank` | `credit_card`), `cardLast4?` str, `openingBalance?` { `amount` str, `side` \"debit\" | \"credit\" }, `paypal?` { `account` str, `feeAccountId?` i64 }, `wise?` { `account` str, `feeAccountId?` i64 }, `stripe?` { `account` str, `feeAccountId?` i64, `payoutBankAccountId?` i64 }"
);
impl_validation_extractor!(
    OpeningBalanceBodyExtractor,
    OpeningBalanceBody,
    "`amount` str, `side` \"debit\" | \"credit\""
);
impl_validation_extractor!(
    UpdateBankAccountBodyExtractor,
    UpdateBankAccountBody,
    "`bankName` str, `description?` str, `iban?` str, `qrIban?` str, `isPrimary?` bool, `journalAccountId?` i64, `accountKind?` (`bank` | `credit_card`), `cardLast4?` str, `paypal?` { `account` str, `feeAccountId?` i64 } | null, `wise?` { `account` str, `feeAccountId?` i64 } | null, `stripe?` { `account` str, `feeAccountId?` i64, `payoutBankAccountId?` i64 } | null, `version` i32"
);
impl_validation_extractor!(
    ArchiveBankAccountBodyExtractor,
    ArchiveBankAccountBody,
    "`version` i32"
);
impl_validation_extractor!(
    CloseBankAccountBodyExtractor,
    CloseBankAccountBody,
    "`version` i32, `closedOn?` date AAAA-MM-JJ"
);
impl_validation_extractor!(
    ReopenBankAccountBodyExtractor,
    ReopenBankAccountBody,
    "`version` i32"
);

// ===========================================================================
// Helpers communs
// ===========================================================================

/// Guard onboarding (FINDING-11 Pass 3 Opus + F1 Pass 1 code review) — refuse
/// les CRUD post-onboarding si l'onboarding n'est pas terminé (step_completed
/// < 7). Mode demo autorise le CRUD (cohérent UX demo = full feature set).
///
/// **F1 Pass 1 code review** : `None` (DB fresh, onboarding_state jamais
/// initialisée) → `Err(OnboardingNotComplete)`. Defense-in-depth : en théorie
/// le middleware 423 Locked redirige vers `/setup` avant tout call de ces
/// endpoints, mais si `users_exist=true` sans `onboarding_state` (cas
/// pathologique post-recovery par exemple), le guard doit refuser le CRUD.
async fn assert_onboarding_complete(pool: &sqlx::MySqlPool) -> Result<(), AppError> {
    let state = onboarding::get_state(pool).await?;
    match state {
        Some(s) if s.step_completed >= 7 || s.is_demo => Ok(()),
        Some(_) | None => Err(AppError::OnboardingNotComplete),
    }
}

/// Champs métier d'un payload create/update, **normalisés** par
/// [`validate_bank_input`].
struct ValidatedBankInput {
    /// Story 34-11a2 — le type du compte (celui du corps au `POST`, le type
    /// courant au `PUT`).
    kind: BankAccountKind,
    bank_name: String,
    /// Story 26-2a — `None` si absente, vide ou faite d'espaces.
    description: Option<String>,
    /// Story 34-11a2 (C-e341-39) — `Some` pour un compte bancaire, `None` pour
    /// une carte.
    iban: Option<String>,
    qr_iban: Option<String>,
    /// Story 34-11a2 — quatre chiffres ASCII d'une carte, ou `None`.
    card_last4: Option<String>,
    /// Story 38-11b (AC-2) — réglages de prestataire **résultants** (PayPal ;
    /// Stripe depuis la 40-7b), libellé rogné et contrôlé ; `None` pour un
    /// compte ordinaire.
    provider: Option<ProviderSettings>,
}

/// Les champs d'un corps de création ou de `PUT`, tels que reçus, que
/// [`validate_bank_input`] contrôle — Story 34-11a2 (regroupés pour garder la
/// fonction lisible).
struct BankInputFields<'a> {
    kind: BankAccountKind,
    bank_name: &'a str,
    description: Option<&'a str>,
    iban: Option<&'a str>,
    qr_iban: Option<&'a str>,
    is_primary: bool,
    card_last4: Option<&'a str>,
    /// Story 38-11b — réglages de prestataire résultants (corps, ou ceux du
    /// compte si le `PUT` ne les porte pas).
    provider: Option<&'a ProviderSettings>,
}

/// Un champ facultatif **fourni** : présent et non vide après `trim` —
/// Story 34-11a2 (C-e341-42) : absent, `null` et `""` valent absent.
fn provided(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|v| !v.is_empty())
}

/// Refuse un texte qui porte un numéro de carte complet — Story 34-11a2 (#972,
/// C-e341-15) : `400 CARD_NUMBER_NOT_ALLOWED`, `details.field`. Appelée sur le
/// nom et la description, pour les deux types, par [`validate_bank_input`]
/// (création, `PUT`) **et** par l'assistant (`onboarding::set_bank_account`).
pub(crate) fn refuse_card_number(field: &'static str, text: &str) -> Result<(), AppError> {
    if kesh_core::card_number::looks_like_card_number(text) {
        Err(AppError::CardNumberNotAllowed { field })
    } else {
        Ok(())
    }
}

/// Le refus d'un compte lié dont le type n'est pas admis par `kind` — Story
/// 34-11a2 (C-e341-16) : `400 CREDIT_CARD_LEDGER_MUST_BE_LIABILITY` pour une
/// carte, `400 INVALID_ACCOUNT_TYPE` (règle d'avant) pour un compte bancaire.
fn ledger_type_refusal(
    kind: BankAccountKind,
    account_id: i64,
    account_type: AccountType,
) -> AppError {
    match kind {
        BankAccountKind::CreditCard => AppError::CreditCardLedgerMustBeLiability {
            account_id: Some(account_id),
        },
        BankAccountKind::Bank => AppError::InvalidAccountType {
            account_id,
            account_type: account_type.as_str().to_string(),
        },
    }
}

/// Le type du compte lié, relu **dans la transaction** sous verrou partagé
/// (`accounts::type_in_share_mode`), puis contrôlé contre `kind` — Story
/// 34-11a2 (C-e341-16, C-e341-40). Une carte sans compte lié est refusée.
///
/// ⛔ À appeler **après** les réglages (`claims_for_target`) et **avant** tout
/// verrou sur `bank_accounts` : ordre `companies` → réglages → `accounts` →
/// `bank_accounts`. Le retypage d'un compte du plan prend la même ligne
/// `FOR UPDATE` : un retypage commité avant cette lecture est vu ici et refusé ;
/// un retypage qui attend derrière elle voit le lien commité et se refuse.
///
/// Story 38-11b (AC-3) — `provider` : le compte est PayPal à l'issue du geste
/// (état résultant) ; un compte du plan en devise est alors admis (levée de
/// C-37-9 pour ce seul cas). Rend la devise du compte lié (`None` = CHF ou sans
/// lien), lue sous le même verrou, pour les gardes PayPal.
///
/// `pub(crate)` depuis la Story 119-2 (#1039) : l'étape bancaire de l'assistant
/// l'appelle, à la même place (après la société, avant `bank_accounts`).
pub(crate) async fn recheck_ledger_type_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    kind: BankAccountKind,
    journal_account_id: Option<i64>,
    provider: bool,
) -> Result<Option<String>, AppError> {
    let linked = locked_ledger_type(tx, company_id, journal_account_id, provider).await?;
    let (linked_type, currency) = match linked {
        Some((t, c)) => (Some(t), c),
        None => (None, None),
    };
    ensure_kind_admits(kind, journal_account_id, linked_type)?;
    Ok(currency)
}

/// Refuse un compte lié **actif et non imputable** (regroupement, résultat,
/// clôture), jugé dans la transaction — Story 119-2 (#1703, #1002) : le pré-vol ne
/// lit que le pool, un compte devenu groupe entre-temps se liait. Même code qu'au
/// pré-vol, `400 ACCOUNT_NOT_POSTABLE`. Un compte absent ou archivé n'est pas jugé
/// ici : [`recheck_ledger_type_in_tx`], appelée juste avant, l'a déjà refusé.
///
/// ⛔ Lecture **verrouillante** (`LOCK IN SHARE MODE`), et non celle, ordinaire,
/// d'`accounts::ensure_postable_if_active_in_tx` : la création ne doit pas ouvrir
/// son instantané avant l'écriture d'ouverture (voir [`create_once`]). Le numéro du
/// compte n'est lu que sur le chemin du refus.
pub(crate) async fn refuse_if_not_postable_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    account_id: i64,
) -> Result<(), AppError> {
    let facts = accounts::fee_account_facts_in_share_mode(tx, company_id, account_id).await?;
    let Some((_, true, false, _)) = facts else {
        return Ok(());
    };
    let account_number = accounts::number_in_company(tx, company_id, account_id)
        .await?
        .unwrap_or_default();
    Err(AppError::Database(DbError::accounts_not_postable([
        NonPostableAccount {
            account_id,
            account_number,
        },
    ])))
}

/// Lit sous verrou partagé le type et la devise du compte lié (`None` sans
/// lien) ; absent ou archivé → `404`, comme au pré-vol.
///
/// `provider` (Story 38-11b, AC-3) : vrai quand le compte est PayPal à l'issue
/// du `POST` ou du `PUT` — le refus `ACCOUNT_IN_FOREIGN_CURRENCY` ne
/// s'applique pas ; le `PATCH` passe toujours faux.
async fn locked_ledger_type(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    journal_account_id: Option<i64>,
    provider: bool,
) -> Result<Option<(AccountType, Option<String>)>, AppError> {
    let Some(account_id) = journal_account_id else {
        return Ok(None);
    };
    match accounts::type_in_share_mode(tx, company_id, account_id).await? {
        // Story 37-1 (AC-4) — un compte en devise ne se lie pas à un compte
        // bancaire, jugé sous le même verrou partagé.
        Some((_, true, Some(currency))) if !provider => {
            Err(AppError::Database(DbError::AccountInForeignCurrency {
                account_id: Some(account_id),
                currency,
            }))
        }
        Some((account_type, true, currency)) => Ok(Some((account_type, currency))),
        _ => Err(AppError::AccountNotFound {
            account_id,
            missing_account_ids: None,
        }),
    }
}

/// Le type du compte lié (déjà lu) est-il admis par `kind` ? Une carte exige un
/// compte lié (C-e341-16).
fn ensure_kind_admits(
    kind: BankAccountKind,
    journal_account_id: Option<i64>,
    linked_type: Option<AccountType>,
) -> Result<(), AppError> {
    match (journal_account_id, linked_type) {
        (Some(account_id), Some(account_type)) if !kind.admits_ledger_type(account_type) => {
            Err(ledger_type_refusal(kind, account_id, account_type))
        }
        (None, _) if kind == BankAccountKind::CreditCard => {
            Err(AppError::CreditCardLedgerMustBeLiability { account_id: None })
        }
        _ => Ok(()),
    }
}

/// Caractères refusés dans une description de compte bancaire — Story 26-2a
/// (#622, C-26-2-17, C-26-2-28).
///
/// Depuis la Story 32-8b0, c'est le prédicat partagé d'une **valeur d'une
/// ligne**, [`kesh_core::text::is_hidden_in_line`] : tout contrôle Cc (dont
/// `\n`, `\r`, `\t`) et tout caractère caché de
/// [`kesh_core::text::is_hidden_format`] — catégories Unicode Cf, Co, Cn et
/// deux listes écrites d'invisibles d'autres catégories. Il remplace la liste
/// fermée de la 26-2a, dont chaque point reste refusé (test
/// `ancienne_liste_reste_refusee` de `kesh-core`) ; l'angle mort qui reste est
/// écrit sur `is_hidden_format`.
fn is_forbidden_in_description(c: char) -> bool {
    kesh_core::text::is_hidden_in_line(c)
}

/// Le premier caractère refusé dans une valeur d'une ligne
/// ([`is_forbidden_in_description`]), et sa place : `(position, « U+XXXX »)` — commun à
/// la description et au nom du compte d'un prestataire (Story 119-2, #1831).
///
/// Position 1-based en points de code dans le texte **reçu** : les caractères que
/// `trim` a retirés en tête comptent, mais le prédicat ne juge que le texte rogné (#763).
fn first_hidden_char(received: &str) -> Option<(usize, String)> {
    let leading = received.chars().count() - received.trim_start().chars().count();
    received
        .trim()
        .chars()
        .enumerate()
        .find(|(_, c)| is_forbidden_in_description(*c))
        .map(|(rank, c)| (leading + rank + 1, format!("U+{:04X}", c as u32)))
}

/// Normalise et valide la description d'un compte bancaire — Story 26-2a
/// (#622, AC3).
///
/// Absente, vide ou faite d'espaces → `None`. Sinon `trim()` **puis** contrôles
/// (C-26-2-28 : `str::trim` retire tout `White_Space` des bords, donc
/// `"Épargne\n"` est accepté et stocké `"Épargne"`) : au plus
/// [`BANK_ACCOUNT_DESCRIPTION_MAX_CHARS`] caractères Unicode, aucun caractère
/// de [`is_forbidden_in_description`].
///
/// `pub(crate)` depuis la Story 34-1 (#966, C-e341-2) : l'étape bancaire de
/// l'assistant (`routes::onboarding::set_bank_account`) l'appelle — un seul
/// contrôle, un seul message.
pub(crate) fn normalize_description(description: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = description.map(str::trim).filter(|d| !d.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > BANK_ACCOUNT_DESCRIPTION_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "La description ne peut pas dépasser {BANK_ACCOUNT_DESCRIPTION_MAX_CHARS} caractères"
        )));
    }
    if let Some((position, code)) = first_hidden_char(description.unwrap_or_default()) {
        return Err(AppError::Validation(format!(
            "La description contient un caractère interdit à la position {position} ({code}) : saut de ligne, tabulation, caractère de contrôle, invisible, de mise en page, d'usage privé ou non attribué"
        )));
    }
    Ok(Some(trimmed.to_string()))
}

/// Refuse un nom de banque plus long que la colonne
/// ([`BANK_ACCOUNT_BANK_NAME_MAX_CHARS`], en caractères Unicode) — Story 34-2
/// (#533, revue P1 E-1). Sans ce contrôle, l'`INSERT` échouait en `500` («
/// Data too long ») ; avec un solde d'ouverture, **après** l'écriture du
/// complément, que seul le `rollback` défaisait. `pub(crate)` : l'étape
/// bancaire de l'assistant l'appelle aussi.
pub(crate) fn refuse_too_long_bank_name(bank_name: &str) -> Result<(), AppError> {
    if bank_name.chars().count() > BANK_ACCOUNT_BANK_NAME_MAX_CHARS {
        return Err(AppError::Validation(crate::errors::t(
            "error-bank-account-bank-name-too-long",
            "Le nom de la banque ne peut pas dépasser 255 caractères.",
        )));
    }
    Ok(())
}

/// Valide et normalise les champs métier d'un payload create/update.
///
/// **Ordre des refus de forme** (Story 26-2a, AC3 ; Story 34-2 ; Story 34-11a2) :
/// banque vide → banque trop longue (Story 34-2) → numéro de carte dans le nom →
/// description → numéro de carte dans la description → par type. Compte
/// bancaire : `cardLast4` fourni (`400
/// BANK_ACCOUNT_FIELD_NOT_ALLOWED`) → IBAN (absent ou invalide : `400`, comme
/// en 0.17.5) → QR-IBAN. Carte : IBAN, QR-IBAN, `isPrimary` (`400
/// CREDIT_CARD_FIELD_NOT_ALLOWED`) → quatre chiffres.
fn validate_bank_input(f: BankInputFields<'_>) -> Result<ValidatedBankInput, AppError> {
    let bank_name = f.bank_name.trim().to_string();
    if bank_name.is_empty() {
        return Err(AppError::Validation(
            "Le nom de la banque ne peut pas être vide".into(),
        ));
    }
    refuse_too_long_bank_name(&bank_name)?;
    refuse_card_number("bankName", &bank_name)?;

    let description = normalize_description(f.description)?;
    if let Some(d) = description.as_deref() {
        refuse_card_number("description", d)?;
    }

    // Story 38-11b (AC-2, garde 1) — le libellé du compte PayPal : rogné, 1 à
    // 120 caractères, jamais un numéro de carte.
    let provider = match f.provider {
        Some(settings) => Some(normalize_provider_settings(settings)?),
        None => None,
    };

    let (iban, qr_iban, card_last4) = match f.kind {
        BankAccountKind::Bank if provider.is_some() => {
            // Story 38-11b (AC-3) — compte PayPal : IBAN facultatif (contrôlé
            // s'il est donné), ni QR-IBAN, ni principal, ni quatre chiffres.
            if provided(f.card_last4).is_some() {
                return Err(AppError::BankAccountFieldNotAllowed { field: "cardLast4" });
            }
            if provided(f.qr_iban).is_some() {
                return Err(AppError::BankAccountFieldNotAllowed { field: "qrIban" });
            }
            if f.is_primary {
                return Err(AppError::BankAccountFieldNotAllowed { field: "isPrimary" });
            }
            let iban = match provided(f.iban) {
                Some(iban) => Some(
                    kesh_core::types::Iban::new(iban)
                        .map_err(|e| AppError::Validation(e.to_string()))?
                        .as_str()
                        .to_string(),
                ),
                None => None,
            };
            (iban, None, None)
        }
        BankAccountKind::Bank => {
            if provided(f.card_last4).is_some() {
                return Err(AppError::BankAccountFieldNotAllowed { field: "cardLast4" });
            }
            // Le message de `kesh-core` nomme déjà le champ : servi tel quel,
            // sans second préfixe ; le QR-IBAN passe par le helper commun, qui
            // étiquette du bon champ l'erreur d'IBAN que `QrIban::new` propage
            // (Story v017-6, #832). Un IBAN absent ou `null` (Story 34-11a2) est
            // refusé comme un IBAN vide.
            let iban_normalized = kesh_core::types::Iban::new(f.iban.unwrap_or(""))
                .map_err(|e| AppError::Validation(e.to_string()))?
                .as_str()
                .to_string();
            let qr_iban_normalized = match provided(f.qr_iban) {
                Some(qr) => {
                    let qr_obj =
                        kesh_core::types::QrIban::new(qr).map_err(crate::util::refus_qr_iban)?;
                    Some(qr_obj.as_iban().as_str().to_string())
                }
                None => None,
            };
            (Some(iban_normalized), qr_iban_normalized, None)
        }
        BankAccountKind::CreditCard => {
            // Story 38-11b — une carte n'est jamais le solde d'un prestataire
            // (`chk_bank_accounts_provider` : `account_kind = 'bank'`).
            if let Some(p) = provider.as_ref() {
                return Err(AppError::CreditCardFieldNotAllowed { field: p.provider });
            }
            if provided(f.iban).is_some() {
                return Err(AppError::CreditCardFieldNotAllowed { field: "iban" });
            }
            if provided(f.qr_iban).is_some() {
                return Err(AppError::CreditCardFieldNotAllowed { field: "qrIban" });
            }
            if f.is_primary {
                return Err(AppError::CreditCardFieldNotAllowed { field: "isPrimary" });
            }
            let card_last4 = match provided(f.card_last4) {
                Some(d) if d.len() == 4 && d.bytes().all(|b| b.is_ascii_digit()) => {
                    Some(d.to_string())
                }
                // Revue P1 (E5) — un numéro complet collé dans le champ des quatre
                // chiffres est nommé comme tel ; rien n'en est gardé ni tronqué.
                Some(d) if kesh_core::card_number::looks_like_card_number(d) => {
                    return Err(AppError::CardNumberNotAllowed { field: "cardLast4" });
                }
                Some(_) => {
                    return Err(AppError::Validation(
                        "cardLast4 : exactement quatre chiffres (les quatre derniers de la carte)"
                            .into(),
                    ));
                }
                None => None,
            };
            (None, None, card_last4)
        }
    };

    Ok(ValidatedBankInput {
        kind: f.kind,
        bank_name,
        description,
        iban,
        qr_iban,
        card_last4,
        provider,
    })
}

/// Garde 1 des réglages de prestataire — Story 38-11b (AC-2), généralisée par
/// la 40-7b : le libellé du compte rogné, de 1 à [`PROVIDER_ACCOUNT_MAX_CHARS`]
/// caractères (`400 VALIDATION_ERROR`), sans numéro de carte (`400
/// CARD_NUMBER_NOT_ALLOWED`, `field: paypal.account`, `wise.account` ou
/// `stripe.account`), et
/// — Story 40-7b — un compte de versement **refusé hors Stripe** (`400
/// VALIDATION_ERROR`). Le compte de frais et le compte de versement passent
/// tels quels : ils sont jugés dans la transaction
/// ([`check_provider_guards_in_tx`]).
fn normalize_provider_settings(settings: &ProviderSettings) -> Result<ProviderSettings, AppError> {
    let account = settings.account.trim();
    if account.is_empty() || account.chars().count() > PROVIDER_ACCOUNT_MAX_CHARS {
        return Err(AppError::Validation(crate::errors::t(
            "error-provider-account-length",
            "Le nom du compte du prestataire est obligatoire et compte au plus 120 caractères.",
        )));
    }
    if let Some((position, code)) = first_hidden_char(&settings.account) {
        // Story 119-2 (#1831) — le refus nomme le caractère et sa place. Passés en
        // texte : un nombre serait groupé selon la langue.
        let mut args = kesh_i18n::FluentArgs::new();
        args.set("position", position.to_string());
        args.set("code", code.clone());
        return Err(AppError::Validation(crate::errors::t_args(
            "error-provider-account-hidden-char",
            &format!(
                "Le nom du compte du prestataire contient un caractère interdit à la position {position} ({code}) : saut de ligne, caractère de contrôle ou caractère invisible."
            ),
            &args,
        )));
    }
    refuse_card_number(
        match settings.provider {
            PROVIDER_STRIPE => "stripe.account",
            PROVIDER_WISE => "wise.account",
            _ => "paypal.account",
        },
        account,
    )?;
    if settings.payout_bank_account_id.is_some() && settings.provider != PROVIDER_STRIPE {
        return Err(AppError::Validation(
            "payoutBankAccountId : réservé aux comptes Stripe".into(),
        ));
    }
    Ok(ProviderSettings {
        provider: settings.provider,
        account: account.to_string(),
        fee_account_id: settings.fee_account_id,
        payout_bank_account_id: settings.payout_bank_account_id,
    })
}

/// Le refus de deux prestataires posés ensemble — Story 39-11b (AC-2),
/// étendu à Stripe à l'intégration des Epics 39 et 40 : `400
/// VALIDATION_ERROR`, rien d'écrit.
fn several_providers_refusal() -> AppError {
    AppError::Validation(crate::errors::t(
        "error-provider-settings-both",
        "Un compte bancaire ne peut être le solde que d'un seul prestataire : réglages de plusieurs prestataires ensemble refusés.",
    ))
}

/// Ramène les corps `paypal`, `wise` (Story 39-11b) et `stripe` (Story 40-7b)
/// à **un** prestataire : deux ou trois ensemble sont refusés (`400
/// VALIDATION_ERROR`).
fn choose_provider(
    paypal: Option<&PaypalSettings>,
    wise: Option<&PaypalSettings>,
    stripe: Option<&StripeSettings>,
) -> Result<Option<ProviderSettings>, AppError> {
    let given = [
        paypal.map(|p| ProviderSettings::from(p.clone())),
        wise.map(|w| ProviderSettings::wise(w.clone())),
        stripe.map(|s| ProviderSettings::from(s.clone())),
    ];
    let mut given = given.into_iter().flatten();
    let first = given.next();
    if given.next().is_some() {
        return Err(several_providers_refusal());
    }
    Ok(first)
}

/// Les réglages **résultants** d'un `PUT` — Story 38-11b (AC-2), 39-11b,
/// 40-7b : un prestataire donné (non `null`) remplace ; `null` retire les
/// réglages du compte **s'il porte ce prestataire** (un `paypal: null` sur un
/// compte Stripe ne retire rien) ; absents, les réglages du compte restent.
/// Deux prestataires donnés ensemble : `400`.
fn resulting_provider(
    current: &BankAccount,
    paypal: &Option<Option<PaypalSettings>>,
    wise: &Option<Option<PaypalSettings>>,
    stripe: &Option<Option<StripeSettings>>,
) -> Result<Option<ProviderSettings>, AppError> {
    let given_paypal = paypal.as_ref().and_then(|p| p.as_ref());
    let given_wise = wise.as_ref().and_then(|w| w.as_ref());
    let given_stripe = stripe.as_ref().and_then(|s| s.as_ref());
    if given_paypal.is_some() || given_wise.is_some() || given_stripe.is_some() {
        return choose_provider(given_paypal, given_wise, given_stripe);
    }
    let settings = &current.provider_settings;
    let removed = (matches!(paypal, Some(None)) && settings.is_paypal())
        || (matches!(wise, Some(None)) && settings.is_wise())
        || (matches!(stripe, Some(None)) && settings.is_stripe());
    Ok(if removed { None } else { settings.settings() })
}

/// Gardes 2 à 4 des réglages de prestataire — Story 38-11b (AC-2), 40-7b,
/// **une seule fonction** pour le `POST`, le `PUT` et chaque prestataire, jugée
/// sur l'état résultant, dans la transaction, après la sentinelle `companies`,
/// les réglages et la relecture du compte lié (`ledger_currency`, `None` =
/// CHF), **avant** tout verrou exclusif sur `bank_accounts`. Dans l'ordre :
///
/// 2. compte du plan lié obligatoire (`400 PROVIDER_LEDGER_REQUIRED`) ;
/// 3. un compte bancaire par devise et par compte du prestataire : un autre
///    compte non archivé du même prestataire et du même libellé (collation,
///    sans casse ni accents) lié à un compte de même devise → `409
///    PROVIDER_CURRENCY_DUPLICATE`. Lecture **verrouillante**
///    (`list_provider_balances_locked`, revue P1, M1), sous la sentinelle qui
///    sérialise le `POST` et le `PUT` : au `POST`, elle précède l'écriture
///    d'ouverture et ne doit pas ouvrir l'instantané ; l'import refuse aussi
///    une devise portée par deux comptes (AC-4), filet d'un écrivain futur ;
/// 4. compte de frais : présent, actif, imputable, de type charge, en CHF ou
///    dans la devise du compte lié (une écriture ne porte qu'une devise
///    étrangère) → sinon `400 PROVIDER_FEE_ACCOUNT_INVALID` ;
///    Pour Stripe (Story 40-7b), le compte de versement est aussi jugé ici :
///    voir [`check_payout_destination_in_tx`] → `400 STRIPE_PAYOUT_ACCOUNT_INVALID` —
///    sauf si `payout_unchanged` (le `PUT` ne change ni la destination, ni le
///    compte du plan, ni le prestataire : voir [`payout_is_unchanged`]).
///
/// La garde 5 (compte qui porte déjà une transaction) se juge après le verrou
/// de la ligne : [`refuse_provider_change_in_use`].
async fn check_provider_guards_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    self_id: Option<i64>,
    provider: Option<&ProviderSettings>,
    journal_account_id: Option<i64>,
    ledger_currency: Option<&str>,
    payout_unchanged: bool,
) -> Result<(), AppError> {
    let Some(provider) = provider else {
        return Ok(());
    };
    if journal_account_id.is_none() {
        return Err(AppError::ProviderLedgerRequired);
    }
    let currency = ledger_currency.unwrap_or(bank_accounts::BASE_CURRENCY);
    // Lecture verrouillante (revue P1, M1) : au `POST`, cette garde précède
    // l'écriture d'ouverture, qui n'admet avant elle aucune lecture ordinaire.
    let duplicate = bank_accounts::list_provider_balances_locked(
        tx,
        company_id,
        provider.provider,
        &provider.account,
    )
    .await?
    .into_iter()
    .find(|b| Some(b.account.id) != self_id && b.currency() == currency);
    if let Some(other) = duplicate {
        return Err(AppError::ProviderCurrencyDuplicate {
            account: provider.account.clone(),
            currency: currency.to_string(),
            bank_account_id: other.account.id,
        });
    }
    if let Some(fee_id) = provider.fee_account_id {
        let reason = match accounts::fee_account_facts_in_share_mode(tx, company_id, fee_id).await?
        {
            None | Some((_, false, _, _)) => Some("not_found"),
            Some((_, true, false, _)) => Some("not_postable"),
            Some((t, true, true, _)) if t != AccountType::Expense => Some("not_expense"),
            Some((_, _, _, Some(fee_currency)))
                if Some(fee_currency.as_str()) != ledger_currency =>
            {
                Some("currency")
            }
            Some(_) => None,
        };
        if let Some(reason) = reason {
            return Err(AppError::ProviderFeeAccountInvalid {
                account_id: fee_id,
                reason,
            });
        }
    }
    // Un `PUT` qui laisse la destination comme elle est (un renommage) ne la
    // rejuge pas : une destination archivée ou close depuis ne doit pas
    // verrouiller le compte Stripe (revue P1, L2) ; elle se relit à l'usage
    // (40-7c). Seule une destination posée ou changée est contrôlée.
    if !payout_unchanged && let Some(payout_id) = provider.payout_bank_account_id {
        check_payout_destination_in_tx(tx, company_id, self_id, payout_id, currency).await?;
    }
    Ok(())
}

/// Garde 4-bis — Story 40-7b (AC-2) : le compte de versement d'un compte
/// Stripe désigne un compte bancaire **de la société**, non archivé ni clos,
/// **ni carte de crédit**, sans prestataire Stripe ni PayPal (un compte Wise ou une banque
/// ordinaire sont des destinations ; un compte Stripe ou PayPal n'en est
/// jamais une), dont le compte du plan est **dans la devise** du solde Stripe
/// (`currency`). Un compte qui se désignerait lui-même est un compte Stripe :
/// refusé comme tel. `400 STRIPE_PAYOUT_ACCOUNT_INVALID`, `reason` ∈
/// `not_found`, `archived`, `closed`, `credit_card`, `stripe`, `paypal`,
/// `currency`. Lecture
/// verrouillante partagée (`payout_destination_locked`) : même contrat que les
/// autres gardes (aucune lecture ordinaire avant l'écriture d'ouverture).
async fn check_payout_destination_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    self_id: Option<i64>,
    payout_id: i64,
    currency: &str,
) -> Result<(), AppError> {
    let facts = if Some(payout_id) == self_id {
        // Un compte Stripe ne se désigne pas lui-même (et sa ligne n'a pas à
        // être relue : elle est refusée par construction).
        None
    } else {
        bank_accounts::payout_destination_locked(tx, company_id, payout_id).await?
    };
    // La règle elle-même est `PayoutDestination::refusal`, que la revue et
    // l'acceptation Stripe rejugent aussi (revue d'intégration de l'Epic 39, M2).
    let reason = match facts {
        None if Some(payout_id) == self_id => Some(bank_accounts::PAYOUT_DESTINATION_STRIPE),
        None => Some(bank_accounts::PAYOUT_DESTINATION_NOT_FOUND),
        Some(f) => f.refusal(currency),
    };
    match reason {
        Some(reason) => Err(AppError::StripePayoutAccountInvalid {
            bank_account_id: payout_id,
            reason,
        }),
        None => Ok(()),
    }
}

/// Vrai quand un `PUT` laisse **inchangée** la destination d'un compte Stripe :
/// le compte portait déjà ce compte de versement, chez Stripe, avec le même
/// compte du plan (donc la même devise). La garde 4-bis ne rejuge alors rien —
/// un renommage ne doit pas être refusé parce que la destination a été archivée
/// ou close depuis (revue P1, L2) ; la destination se relit à l'usage (40-7c).
fn payout_is_unchanged(
    current: &BankAccount,
    next: Option<&ProviderSettings>,
    journal_account_id: Option<i64>,
) -> bool {
    let before = &current.provider_settings;
    matches!(next, Some(n) if n.provider == PROVIDER_STRIPE
        && before.is_stripe()
        && n.payout_bank_account_id.is_some()
        && n.payout_bank_account_id == before.payout_bank_account_id
        && journal_account_id == current.journal_account_id)
}

/// Garde 5 des réglages de prestataire — Story 38-11b (AC-2), 40-7b : retirer
/// les réglages, **changer de prestataire**, changer le libellé ou le compte du
/// plan d'un compte de prestataire qui porte déjà une transaction → `409
/// PROVIDER_ACCOUNT_IN_USE` ; changer le compte de frais, **ou le compte de
/// versement** (il n'agit que sur les écritures à venir), reste admis, comme
/// écrire **le même libellé** autrement (casse, accents : la collation de
/// l'unicité, #1475).
/// `before` est l'état d'avant (le `PUT` le lit sous le `FOR UPDATE` de la
/// ligne, le pré-vol sur le pool) ; le décompte est une lecture verrouillante.
///
/// #1476 — un compte **ordinaire** qui reçoit des réglages de prestataire : refusé
/// sous le même code dès qu'il porte une transaction (importée ou saisie) ou un
/// lot de paiement, dans tout statut ([`AppError::OrdinaryAccountInUse`]). Un
/// compte qui reste ordinaire n'est pas compté. La course est fermée des deux
/// côtés : le `PUT` compte sous le `FOR UPDATE` de la ligne, et la création d'un
/// relevé (`create_import_or_roll_back`) ou d'un lot (`create_batch`) relit
/// `provider` sous son verrou de clé étrangère.
async fn refuse_provider_change_in_use(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    before: &BankAccount,
    provider: Option<&ProviderSettings>,
    journal_account_id: Option<i64>,
) -> Result<(), AppError> {
    let Some(previous) = before.provider_settings.settings() else {
        if provider.is_some()
            && (bank_accounts::count_transactions_locked(conn, company_id, before.id).await? > 0
                || bank_accounts::count_payment_batches_locked(conn, company_id, before.id).await?
                    > 0)
        {
            return Err(AppError::OrdinaryAccountInUse {
                bank_account_id: before.id,
            });
        }
        return Ok(());
    };
    let changes = match provider {
        None => true,
        // Libellé comparé rogné : le pré-vol le reçoit avant la normalisation.
        Some(next) => {
            next.provider != previous.provider
                || journal_account_id != before.journal_account_id
                || !bank_accounts::same_provider_account(
                    conn,
                    next.account.trim(),
                    &previous.account,
                )
                .await?
        }
    };
    if changes && bank_accounts::count_transactions_locked(conn, company_id, before.id).await? > 0 {
        return Err(AppError::ProviderAccountInUse {
            bank_account_id: before.id,
        });
    }
    Ok(())
}

/// Validation pré-flight du `journalAccountId` (compte existe + actif +
/// Asset|Liability) — cohérent pattern PATCH.
///
/// `require_postable` (Story 15-5b, AC12, #427) : vrai à la **création**, où
/// un compte non imputable (regroupement, résultat, clôture) est refusé en 400
/// `ACCOUNT_NOT_POSTABLE` **après** les contrôles d'existence (404) et de type
/// (400) ; la transaction le rejuge sous verrou
/// ([`refuse_if_not_postable_in_tx`], Story 119-2). Faux au **remplacement** (PUT)
/// et au **lien** (PATCH) : là, la postabilité est contrôlée dans la transaction
/// du dépôt, sous le verrou de la ligne et **seulement si la valeur change** (choix C10) — un compte lié
/// devenu non imputable après coup reste accepté tel quel (D-A0, choix C6).
///
/// `kind` (Story 34-11a2, C-e341-16) : une carte exige un compte lié, et un
/// **passif** (`400 CREDIT_CARD_LEDGER_MUST_BE_LIABILITY`) ; un compte bancaire
/// garde la règle d'avant (actif ou passif, lien facultatif). Ce pré-vol lit le
/// pool ; la transaction relit le type sous verrou
/// ([`recheck_ledger_type_in_tx`]). Le `PATCH`, qui ne connaît pas le type du
/// compte avant sa transaction, passe `Bank` ici et contrôle la carte dedans.
///
/// `pub(crate)` depuis la Story 34-1 (#966, C-e341-2) : l'étape bancaire de
/// l'assistant l'appelle (`kind` [`BankAccountKind::Bank`] — l'assistant ne crée
/// pas de carte), sur le pool et avant sa transaction, où elle rejuge le type et la
/// devise ([`recheck_ledger_type_in_tx`], Story 119-2, #1039) et, si le lien change,
/// le caractère imputable ([`refuse_if_not_postable_in_tx`], #1002 :
/// `require_postable = false` ici, comme au `PUT`).
///
/// `provider` (Story 38-11b, AC-3) : vrai quand le compte est PayPal à l'issue
/// du `POST` ou du `PUT` (état résultant) — un compte du plan en devise est
/// alors admis. Le `PATCH` et l'assistant passent toujours faux.
pub(crate) async fn validate_journal_account_id(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    kind: BankAccountKind,
    journal_account_id: Option<i64>,
    require_postable: bool,
    provider: bool,
) -> Result<(), AppError> {
    let Some(account_id) = journal_account_id else {
        return ensure_kind_admits(kind, None, None);
    };

    if account_id <= 0 {
        return Err(AppError::Validation(
            "journalAccountId doit être strictement positif".to_string(),
        ));
    }
    let account = accounts::find_by_id_in_company(pool, account_id, company_id)
        .await?
        .ok_or(AppError::AccountNotFound {
            account_id,
            missing_account_ids: None,
        })?;

    if !account.active {
        return Err(AppError::AccountNotFound {
            account_id,
            missing_account_ids: None,
        });
    }

    // Story 37-1 (AC-4) — un compte en devise ne se lie pas à un compte
    // bancaire. Pré-vol sur le pool : les routes bancaires et l'étape bancaire
    // de l'assistant le rejugent sous verrou (`locked_ledger_type`).
    if let Some(currency) = account.currency
        && !provider
    {
        return Err(AppError::Database(DbError::AccountInForeignCurrency {
            account_id: Some(account_id),
            currency,
        }));
    }

    if !kind.admits_ledger_type(account.account_type) {
        return Err(ledger_type_refusal(kind, account_id, account.account_type));
    }

    if require_postable && !account.postable {
        return Err(AppError::Database(DbError::accounts_not_postable([
            NonPostableAccount {
                account_id,
                account_number: account.number,
            },
        ])));
    }
    Ok(())
}

/// Les comptes de créance des réglages, lus **sous verrou partagé** si la cible
/// du lien est un compte — sinon `ClaimAccounts::default()`, sans lecture ni
/// verrou (Story 15-6c, AC2 ; choix C-15-6-27) : une dé-liaison, une création
/// ou un remplacement sans compte lié n'attendent rien.
///
/// ⛔ **À appeler avant tout `FOR UPDATE` sur `bank_accounts`** (ordre global
/// `companies` → réglages → `bank_accounts`) : juste après la sentinelle à la
/// création et au remplacement, en première instruction au lien.
///
/// Dérogation écrite (Story 34-2, revue P2 A LOW-5) : la saisie du solde
/// d'ouverture d'un compte existant (`enter_opening_balance_once`) lit les
/// réglages **après** la ligne `bank_accounts`, toutes deux en **partagé**, et
/// sous la sentinelle `companies` exclusive : aucun `FOR UPDATE` sur
/// `bank_accounts` n'y suit. Les écrivains des réglages
/// (`company_invoice_settings::update`, réglages en exclusif puis
/// `bank_accounts` en partagé) ne forment donc pas de cycle avec elle, deux
/// partagés étant compatibles ; elle est rejouée sur interblocage. Non testé
/// par un entrelacement : raisonné ici.
async fn claims_for_target(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    journal_account_id: Option<i64>,
) -> Result<ClaimAccounts, AppError> {
    match journal_account_id {
        Some(_) => {
            Ok(company_invoice_settings::claim_accounts_in_share_mode(tx, company_id).await?)
        }
        None => Ok(ClaimAccounts::default()),
    }
}

/// Solde d'ouverture contrôlé, prêt pour le complément — Story 34-2 (#533).
#[derive(Debug, Clone, Copy)]
struct OpeningAmount {
    amount: Decimal,
    side: OpeningBalanceSide,
}

/// Refus de forme du montant d'un solde d'ouverture : même code que le
/// complément (`OPENING_COMPLEMENT_INVALID_AMOUNT`), message propre au champ
/// (le message du complément parle de « lignes » ; choix C-e341-44).
fn invalid_opening_amount() -> AppError {
    AppError::OpeningComplementInvalid {
        error_code: "OPENING_COMPLEMENT_INVALID_AMOUNT",
        message: crate::errors::t(
            "error-bank-account-opening-invalid-amount",
            "Le solde d'ouverture est un montant positif d'au plus quatre décimales, au plus 999’999’999’999’999.9999.",
        ),
    }
}

/// Contrôles de forme d'un solde d'ouverture — Story 34-2 (#533, AC-2).
///
/// `Ok(None)` : corps absent, montant absent, vide ou nul — rien à passer. Le
/// montant passe par `opening_balances::parse_complement_amount` (positif, au
/// plus quatre décimales, borne de `DECIMAL(19,4)`), réemployé ; un montant non
/// nul exige `side`.
fn parse_opening_balance(
    body: Option<&OpeningBalanceBody>,
) -> Result<Option<OpeningAmount>, AppError> {
    let Some(body) = body else {
        return Ok(None);
    };
    let amount = crate::routes::opening_balances::parse_complement_amount(body.amount.as_deref())
        .map_err(|_| invalid_opening_amount())?;
    if amount.is_zero() {
        return Ok(None);
    }
    let side = body.side.ok_or_else(|| {
        AppError::Validation(crate::errors::t(
            "error-bank-account-opening-side-required",
            "Le sens du solde d'ouverture est requis : « debit » (avoir) ou « credit » (dette).",
        ))
    })?;
    Ok(Some(OpeningAmount { amount, side }))
}

/// La ligne du compte lié : *Avoir* au débit, *Dette* au crédit (C-e341-7).
fn opening_line(journal_account_id: i64, opening: OpeningAmount) -> ComplementLine {
    let (debit, credit) = match opening.side {
        OpeningBalanceSide::Debit => (opening.amount, Decimal::ZERO),
        OpeningBalanceSide::Credit => (Decimal::ZERO, opening.amount),
    };
    ComplementLine {
        account_id: journal_account_id,
        debit,
        credit,
        // Story 37-3b (AC-1) : jamais de devise ici — un compte lié à un
        // compte bancaire ne peut porter de devise (37-1).
        foreign: None,
    }
}

/// Libellé de l'écriture, dans la langue comptable : « Solde d'ouverture — UBS
/// — Personnel » (C-e341-11). Les marques d'isolation BiDi que Fluent pose
/// autour d'une variable sont retirées : le libellé est stocké et imprimé.
fn opening_entry_description(
    i18n: &kesh_i18n::I18nBundle,
    locale: &Locale,
    display_name: &str,
) -> String {
    let mut args = kesh_i18n::FluentArgs::new();
    args.set("account", display_name.to_string());
    i18n.format(
        locale,
        "bank-accounts-opening-entry-description",
        Some(&args),
    )
    .replace(['\u{2068}', '\u{2069}'], "")
}

/// Ce que la création transmet au complément : montant et sens, libellé, date
/// du jour (celle de Zurich, l'horloge de l'état, comme le complément de l'écran).
struct OpeningRequest {
    opening: OpeningAmount,
    description: String,
    today: chrono::NaiveDate,
}

/// Passe l'écriture d'ouverture d'un compte bancaire dans la transaction de
/// l'appelant — portée [`ComplementScope::SingleBankLedger`], un seul compte
/// (`owned` : le compte lié, déjà établi de la société).
///
/// ⚠️ Contrat : la transaction n'a fait que des lectures **verrouillantes**
/// avant cet appel (AC-10 ; voir `create_opening_complement_in_tx`).
async fn post_opening_entry_in_tx(
    tx: &mut Transaction<'_, MySql>,
    current_user: &CurrentUser,
    journal_account_id: i64,
    request: &OpeningRequest,
) -> Result<JournalEntryWithLines, AppError> {
    Ok(opening_complement::create_opening_complement_in_tx(
        tx,
        current_user.company_id,
        current_user.acteur(),
        &[opening_line(journal_account_id, request.opening)],
        &[journal_account_id],
        request.description.clone(),
        request.today,
        ComplementScope::SingleBankLedger,
    )
    .await?)
}

/// Émet l'audit log `bank_account.updated` `trigger=primary_transition` sur
/// l'ancien primary démoté (helper FINDING-3 Pass 3 Opus).
///
/// **F15 Pass 1 code review** : reçoit `(updated, before)` snapshot — pas
/// d'arithmétique sur `version` (cf. doc-comment `flip_primary_off_for_company`).
async fn audit_primary_transition(
    tx: &mut Transaction<'_, MySql>,
    user_id: i64,
    actor_api_key_id: Option<i64>,
    updated: &BankAccount,
    before: &BankAccount,
    new_primary_id: i64,
) -> Result<(), AppError> {
    let details = serde_json::json!({
        "bank_account_id": updated.id,
        "trigger": "primary_transition",
        "new_primary_id": new_primary_id,
        "before": { "is_primary": before.is_primary, "version": before.version },
        "after": { "is_primary": updated.is_primary, "version": updated.version },
    });
    // Story 17-2a (DC5 cat ii) — `actor_api_key_id` threadé depuis le handler
    // appelant (current_user.api_key_id) : attribue la mutation au PAT le cas échéant.
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            user_id,
            actor_api_key_id,
            "bank_account.updated",
            "bank_account",
            updated.id,
            Some(details),
        ),
    )
    .await?;
    Ok(())
}

// ===========================================================================
// Handlers
// ===========================================================================

/// Handler `GET /api/v1/bank-accounts` — liste les bank_accounts de la
/// company courante (multi-tenant scoping via `current_user.company_id`).
///
/// Story v014-1 T5 — payload étendu avec `currentBalance` calculé.
/// Query `?includeArchived=true` retourne aussi les archivés (défaut false).
///
/// **Périmètre du solde calculé** (F4 Pass 1 code review — clarification
/// vs F10 Pass 3 Opus) : `journal_entries` n'a **pas** de colonne `status`
/// dans le schéma v0.1 — toute écriture insérée est par construction validée
/// (la double-partie est balanced + toutes les FK existent + pas de notion
/// de draft). Le calcul `SUM(debit) - SUM(credit)` agrège donc toutes les
/// `journal_entry_lines` du `journal_account_id` lié, sans filtre de statut.
/// La spec F10 Pass 3 Opus prévoyait initialement un filtre `status='Posted'`
/// mais la vérification du schéma a invalidé cette hypothèse. Pas de filtre
/// `fiscal_year_id` non plus (« solde depuis création » v0.1).
pub async fn list_bank_accounts(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(query): Query<ListBankAccountsQuery>,
) -> Result<Json<Vec<BankAccountWithBalance>>, AppError> {
    let rows = bank_accounts::list_by_company_with_balances(
        &state.pool,
        current_user.company_id,
        bank_accounts::BankAccountListFilter {
            include_archived: query.include_archived,
            include_closed: query.include_closed,
        },
    )
    .await?;

    let payload: Vec<BankAccountWithBalance> = rows
        .into_iter()
        .map(|(account, balances)| BankAccountWithBalance {
            provider_api: provider_api_status(&state, &account),
            account,
            statement_gap: bank_accounts::statement_gap(&balances),
            current_balance: balances.current_balance,
            last_transaction_date: balances.last_transaction_date,
            statement_closing_balance: balances.statement_closing_balance,
            statement_date: balances.statement_date,
            ledger_balance_at_statement: balances.ledger_balance_at_statement,
        })
        .collect();

    Ok(Json(payload))
}

/// L'état du téléchargement par l'API d'un compte de prestataire (Story
/// 38-12b, AC-1) ; `None` pour un compte sans prestataire.
fn provider_api_status(state: &AppState, account: &BankAccount) -> Option<ProviderApiStatus> {
    let settings = &account.provider_settings;
    let provider = settings.provider.as_deref()?;
    let label = settings.provider_account.as_deref().unwrap_or_default();
    Some(state.config.providers.status_for(provider, label))
}

/// Handler `POST /api/v1/bank-accounts` — création v014-1 (Comptable+).
///
/// Transition primary silencieuse symétrique au PUT (FINDING-3 Pass 3 Opus).
/// Guard onboarding step >= 7 (sauf is_demo).
///
/// Story 15-5b (AC12, #427) : un `journalAccountId` non imputable est refusé
/// en 400 `ACCOUNT_NOT_POSTABLE`, après le 404 et le 400 de type.
///
/// **Ordre des erreurs** (Story 15-6c, AC6) : forme (400) → 404 / 400 type /
/// 400 `ACCOUNT_NOT_POSTABLE` du compte lié (`validate_journal_account_id`,
/// hors transaction) → 400 `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` (compte lié =
/// compte débiteurs ou créanciers désigné, contrôlé dans la transaction,
/// sous le verrou partagé des réglages). Un refus ne crée rien et ne démote
/// aucun principal.
///
/// ⚠️ **Rejouée sur interblocage** (opération `bank_accounts::create`, Story
/// 29-4a, revue de code P1, E-1, #651) ; la transaction vit dans
/// [`create_once`]. Comme le `PUT` et l'archivage, la création tient la
/// sentinelle `companies` en exclusif avant de prendre d'autres verrous (les
/// partagés des réglages, l'ancien principal qu'elle démote) : un import ou
/// un lot qui tient la ligne d'un compte en partagé par son `INSERT` et
/// demande `companies` ferme un cycle avec elle quand elle démote ce compte
/// principal — préexistant ; plus légère que l'écrivain, elle en était la
/// victime, en `500`. ⚠️ Raisonné, non mesuré (Story 29-4b, T6-bis, R-4) : la
/// démotion balaie l'index `fk_bank_accounts_company`, son exclusif peut
/// couvrir d'autres comptes de la société (aucun `EXPLAIN` au dépôt), et
/// l'ordre des contrôles de clé étrangère de l'`INSERT` d'un import est
/// supposé ; T29a-15 joue un cycle synthétique, non la démotion. Les
/// contrôles de forme, l'onboarding et
/// `validate_journal_account_id` (sur le pool) restent devant l'enveloppe.
///
/// **Solde d'ouverture** (Story 34-2, #533, AC-2 à AC-5) : `openingBalance`
/// facultatif ; présent et non nul, il exige `journalAccountId` (`400
/// VALIDATION_ERROR`, avant toute écriture) et fait passer, **dans la même
/// transaction**, l'écriture d'ouverture du compte lié par le mécanisme du mode
/// *Compléter* (portée `SingleBankLedger`). Un refus du complément sort tel quel
/// (code et message `OPENING_COMPLEMENT_*`) et n'écrit rien : ni compte, ni
/// écriture, ni démotion. Ordre des erreurs : forme (dont le montant) → `400`
/// sans compte lié → contrôles du compte lié → refus du compte de créance →
/// refus du complément. La réponse porte `openingEntry` quand une écriture est
/// passée.
///
/// **Carte de crédit** (Story 34-11a2, C-e341-16) : une carte exige un compte
/// lié, un passif (`400 CREDIT_CARD_LEDGER_MUST_BE_LIABILITY`, contrôlé par
/// [`validate_journal_account_id`] puis relu dans la transaction). Une carte
/// **avec** un solde d'ouverture non nul **et sans** `journalAccountId` reçoit
/// d'abord le refus du solde (`400 VALIDATION_ERROR`, « le solde d'ouverture
/// exige un compte comptable lié ») : la forme du solde passe avant les
/// contrôles du compte lié (intégration de la 0.17.6, revue P1, A-3 ; tenu par
/// `carte_avec_solde_sans_compte_lie_refus_du_solde_d_abord`).
pub async fn create_bank_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    CreateBankAccountBodyExtractor(body): CreateBankAccountBodyExtractor,
) -> Result<(StatusCode, Json<CreatedBankAccountResponse>), AppError> {
    assert_onboarding_complete(&state.pool).await?;

    // Story 34-11a2 — le type vient du corps ; absent = compte bancaire.
    let kind = body.account_kind.unwrap_or_default();
    let input = validate_bank_input(BankInputFields {
        kind,
        bank_name: &body.bank_name,
        description: body.description.as_deref(),
        iban: body.iban.as_deref(),
        qr_iban: body.qr_iban.as_deref(),
        is_primary: body.is_primary,
        card_last4: body.card_last4.as_deref(),
        provider: choose_provider(
            body.paypal.as_ref(),
            body.wise.as_ref(),
            body.stripe.as_ref(),
        )?
        .as_ref(),
    })?;
    let opening = parse_opening_balance(body.opening_balance.as_ref())?;
    if opening.is_some() && body.journal_account_id.is_none() {
        return Err(AppError::Validation(crate::errors::t(
            "error-bank-account-opening-ledger-required",
            "Le solde d'ouverture exige un compte comptable lié (journalAccountId).",
        )));
    }
    validate_journal_account_id(
        &state.pool,
        current_user.company_id,
        kind,
        body.journal_account_id,
        true,
        input.provider.is_some(),
    )
    .await?;

    let opening_request = match opening {
        Some(opening) => {
            let company = crate::helpers::get_company_for(&current_user, &state.pool).await?;
            let locale = Locale::from(company.accounting_language.as_str());
            let display_name =
                bank_account_display_name(&input.bank_name, input.description.as_deref());
            Some(OpeningRequest {
                opening,
                description: opening_entry_description(&state.i18n, &locale, &display_name),
                today: state.horloge.aujourd_hui(),
            })
        }
        None => None,
    };

    let (is_primary, journal_account_id) = (body.is_primary, body.journal_account_id);
    let (account, opening_entry) =
        crate::retry::retry_app_on_deadlock("bank_accounts::create", || {
            create_once(
                &state.pool,
                &current_user,
                &input,
                is_primary,
                journal_account_id,
                opening_request.as_ref(),
            )
        })
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(CreatedBankAccountResponse {
            account,
            opening_entry: opening_entry.as_ref().map(OpeningEntrySummary::from),
        }),
    ))
}

/// Une tentative de la création : sentinelle `companies`, refus du compte de
/// créance, **écriture d'ouverture** (Story 34-2), démotion de l'ancien
/// principal, `INSERT`, traces — conclusion par [`conclure`] (`rollback`
/// explicite sur refus). Chaque tentative clone ce qu'elle consomme de `input`.
///
/// **Ordre des verrous** (Story 34-2, T2) : `companies` (X, sentinelle) →
/// réglages (S) → comptes et exercices (complément) → `bank_accounts`
/// (démotion, `INSERT`). La sentinelle sérialise ce geste avec la route de
/// ligne (`POST …/opening-balance`), qui prend `companies` (X) →
/// `bank_accounts` (S) → comptes et exercices : l'inversion `bank_accounts` /
/// comptes ne joue que contre un geste sans sentinelle (un rapprochement, qui
/// tient `bank_accounts` en partagé puis écrit ; le retypage d'un compte du
/// plan), et les deux routes sont rejouées sur interblocage.
///
/// **L'instantané** (Story 34-2, AC-10, C-e341-38) : le complément est appelé
/// **avant** la démotion et l'`INSERT`. La démotion relit l'ancien principal
/// par une lecture **ordinaire** (`flip_primary_off_for_company`), qui ouvrirait
/// l'instantané REPEATABLE READ avant les verrous du complément : sa lecture
/// « jamais mouvementé » ne verrait pas une ligne commitée entre-temps sur le
/// compte lié (la modification d'une écriture, qui ne prend pas `companies`).
/// Avant le complément ne restent que des lectures verrouillantes (sentinelle
/// `FOR UPDATE`, réglages, type et caractère imputable du compte lié `LOCK IN
/// SHARE MODE`, et, pour un compte PayPal, les gardes 2 à 4 de
/// [`check_provider_guards_in_tx`] — Story 38-11b, revue P1, M1) ; le numéro lu
/// par `refuse_if_ledger_is_claim_account` ou `refuse_if_not_postable_in_tx` ne
/// l'est que sur le chemin du refus.
/// Le libellé se forme de la banque et de la description saisies : le
/// complément n'a pas besoin de la ligne `bank_accounts`.
async fn create_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    input: &ValidatedBankInput,
    is_primary: bool,
    journal_account_id: Option<i64>,
    opening: Option<&OpeningRequest>,
) -> Result<(BankAccount, Option<JournalEntryWithLines>), AppError> {
    let mut tx = begin_sur(pool).await?;
    let result = async {
        // Advisory lock sentinel (L5 mitigation — FINDING-9 Pass 3 Opus).
        bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;

        // Story 15-6c (AC3) — un compte bancaire ne se lie pas au compte de
        // créance désigné. Premier verrou après la sentinelle, avant la démotion
        // de l'ancien principal : un refus ne crée rien et ne démote rien.
        if let Some(account_id) = journal_account_id {
            let claims = company_invoice_settings::claim_accounts_in_share_mode(
                &mut tx,
                current_user.company_id,
            )
            .await?;
            bank_accounts::refuse_if_ledger_is_claim_account(
                &mut tx,
                current_user.company_id,
                account_id,
                &claims,
            )
            .await?;
        }
        // Story 34-11a2 (C-e341-40) — le type du compte lié, relu sous verrou
        // partagé après les réglages, avant la démotion et l'`INSERT`.
        let ledger_currency = recheck_ledger_type_in_tx(
            &mut tx,
            current_user.company_id,
            input.kind,
            journal_account_id,
            input.provider.is_some(),
        )
        .await?;
        // Story 119-2 (#1703) — « imputable », rejugé sous le même verrou.
        if let Some(account_id) = journal_account_id {
            refuse_if_not_postable_in_tx(&mut tx, current_user.company_id, account_id).await?;
        }
        // Story 38-11b (AC-2) — gardes PayPal 2 à 4, sur l'état résultant,
        // avant l'écriture d'ouverture, la démotion et l'`INSERT`. Toutes leurs
        // lectures sont verrouillantes (revue P1, M1) : l'instantané n'est pas
        // ouvert avant le complément (doc-comment ci-dessus).
        check_provider_guards_in_tx(
            &mut tx,
            current_user.company_id,
            None,
            input.provider.as_ref(),
            journal_account_id,
            ledger_currency.as_deref(),
            false,
        )
        .await?;

        // Story 34-2 (#533, AC-10) — l'écriture d'ouverture, AVANT la démotion et
        // l'INSERT : aucune lecture ordinaire ne l'a précédée (voir le
        // doc-comment). Un refus abandonne tout — ni compte, ni démotion.
        // Intégration de la 0.17.6 (C-e34a2-1, raccord 4) : elle vient APRÈS
        // `recheck_ledger_type_in_tx` (une lecture verrouillante) — un refus de
        // type n'écrit aucune écriture d'ouverture. Tenu par
        // `carte_refusee_par_la_relecture_du_type_n_ecrit_aucune_ouverture`.
        let opening_entry = match (opening, journal_account_id) {
            (Some(request), Some(account_id)) => {
                Some(post_opening_entry_in_tx(&mut tx, current_user, account_id, request).await?)
            }
            // Le handler refuse un solde sans compte lié avant l'enveloppe.
            (Some(_), None) => {
                return Err(AppError::Internal(
                    "bank_accounts::create: solde d'ouverture sans compte lié".into(),
                ));
            }
            (None, _) => None,
        };

        // Si is_primary=true et un autre primary existe → flip silencieux atomique.
        // L'INSERT n'a pas encore d'id, on passe -1 comme excluded_id sentinel
        // (les ids MariaDB AUTO_INCREMENT sont toujours > 0 — F8 Pass 1 code review,
        // plus défensif que 0 qui pourrait coïncider avec un id dans des fixtures
        // pathologiques avec `AUTO_INCREMENT=0`).
        let demoted_primary = if is_primary {
            bank_accounts::flip_primary_off_for_company(&mut tx, current_user.company_id, -1)
                .await
                .map_err(AppError::Database)?
        } else {
            None
        };

        // INSERT du nouveau compte. Story 34-11a2 (C-e341-39) : l'IBAN (`NULL`
        // pour une carte), le type et les quatre chiffres se lient depuis
        // l'entrée validée, comme la description — `NewBankAccount` reste
        // inchangé.
        // Story 38-11b (AC-2) — les réglages PayPal (trois colonnes `NULL` pour
        // un compte ordinaire).
        let provider = input.provider.as_ref();
        let result = sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, description, iban, qr_iban, is_primary, journal_account_id, account_kind, card_last4, \
             provider, provider_account, fee_account_id, payout_bank_account_id) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(current_user.company_id)
        .bind(&input.bank_name)
        .bind(&input.description)
        .bind(&input.iban)
        .bind(&input.qr_iban)
        .bind(is_primary)
        .bind(journal_account_id)
        .bind(input.kind)
        .bind(&input.card_last4)
        .bind(provider.map(|p| p.provider))
        .bind(provider.map(|p| p.account.as_str()))
        .bind(provider.and_then(|p| p.fee_account_id))
        .bind(provider.and_then(|p| p.payout_bank_account_id))
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Database(kesh_db::errors::map_db_error(e)))?;

        let new_id = i64::try_from(result.last_insert_id())
            .map_err(|_| AppError::Internal("last_insert_id overflow".into()))?;

        let inserted = bank_accounts::find_by_id_in_tx(&mut tx, current_user.company_id, new_id)
            .await
            .map_err(AppError::Database)?;

        // Audit log primary_transition sur l'ancien primary démoté, puis création.
        if let Some((updated_old, before_old)) = demoted_primary.as_ref() {
            audit_primary_transition(
                &mut tx,
                current_user.user_id,
                current_user.api_key_id,
                updated_old,
                before_old,
                new_id,
            )
            .await?;
        }

        let mut details = serde_json::json!({
            "bank_account_id": new_id,
            "description": inserted.description,
            "is_primary": inserted.is_primary,
            // Story 34-11a1 (#972, AC-8) — lu, non plus codé en dur.
            "iban_present": inserted.iban.is_some(),
            "qr_iban_present": inserted.qr_iban.is_some(),
            "journal_account_id": inserted.journal_account_id,
            // Story 34-11a2 (AC-6) — le type, et la seule présence des quatre
            // chiffres : jamais les chiffres eux-mêmes.
            "account_kind": inserted.account_kind,
            "card_last4_present": inserted.card_last4.is_some(),
            // Story 38-11b (AC-2) — les réglages de prestataire.
            "provider": inserted.provider_settings.provider,
            "provider_account": inserted.provider_settings.provider_account,
            "fee_account_id": inserted.provider_settings.fee_account_id,
            "payout_bank_account_id": inserted.provider_settings.payout_bank_account_id,
        });
        // Story 34-2 (AC-3) — la trace nomme l'écriture d'ouverture passée avec
        // le compte ; sans solde, la trace d'avant, inchangée.
        if let (Some(entry), serde_json::Value::Object(map)) = (&opening_entry, &mut details) {
            map.insert("opening_entry_id".into(), serde_json::json!(entry.entry.id));
        }
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::from_current_user(
                current_user,
                "bank_account.created",
                "bank_account",
                new_id,
                Some(details),
            ),
        )
        .await?;
        Ok((inserted, opening_entry))
    }
    .await;
    conclure(tx, result).await
}

/// Handler `POST /api/v1/bank-accounts/{id}/opening-balance` — saisit le solde
/// d'ouverture d'un compte bancaire **existant** (Story 34-2, #533, AC-6 ;
/// C-e341-10). Comptable+, clés d'API `read-write` admises. Corps `{ amount,
/// side }` ; `201` avec l'écriture (`{ id, entryNumber, entryDate,
/// fiscalYearId }`).
///
/// Couvre la « liaison » de #533 : un compte lié après coup (*Modifier*,
/// *Lier*) reçoit ici son solde, sans greffer une écriture sur le `PUT`
/// (remplacement complet, rejouable) ni sur le `PATCH`.
///
/// **Ordre des refus** : forme (`400`, montant nul compris) → `404` (absent,
/// d'une autre société, archivé) → `409 BANK_ACCOUNT_CLOSED` → `412
/// BANK_ACCOUNT_NOT_CONFIGURED` (aucun compte lié) → `400
/// BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` (compte lié = compte de créance
/// désigné, revue P1 E-2) → refus du complément (`OPENING_COMPLEMENT_*`, tels
/// quels — dont `ACCOUNT_INVALID` et `NOT_BALANCE_ACCOUNT` pour un compte lié
/// devenu inactif, non imputable ou retypé, que le lien tolère ; et
/// `LATER_FISCAL_YEAR_CLOSED` de `create_in_tx`). Trace
/// `bank_account.opening_balance_entered` (`opening_entry_id`), en plus de
/// `journal_entry.created` (revue P1 B-4).
///
/// ⚠️ **Rejouée sur interblocage** (opération `bank_accounts::opening_balance`).
/// **Ordre des verrous** : sentinelle `companies` en exclusif, puis la ligne
/// `bank_accounts` `LOCK IN SHARE MODE` (archivé, clos et lien lus sous ce
/// verrou — lecture verrouillante, qui n'ouvre pas l'instantané), puis les
/// réglages de facturation en partagé, puis le complément (son partagé sur
/// `companies` est couvert par l'exclusif ; comptes, exercices). La création
/// prend les réglages avant `bank_accounts` : les deux tiennent d'abord la
/// sentinelle, qui les sérialise.
pub async fn enter_opening_balance(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    OpeningBalanceBodyExtractor(body): OpeningBalanceBodyExtractor,
) -> Result<(StatusCode, Json<OpeningEntrySummary>), AppError> {
    assert_onboarding_complete(&state.pool).await?;
    // Ici, un montant nul n'a pas de sens : c'est le seul objet de la requête.
    let opening = parse_opening_balance(Some(&body))?.ok_or_else(invalid_opening_amount)?;
    let company = crate::helpers::get_company_for(&current_user, &state.pool).await?;
    let locale = Locale::from(company.accounting_language.as_str());
    let today = state.horloge.aujourd_hui();

    let entry = crate::retry::retry_app_on_deadlock("bank_accounts::opening_balance", || {
        enter_opening_balance_once(
            &state.pool,
            &state.i18n,
            &current_user,
            id,
            opening,
            &locale,
            today,
        )
    })
    .await?;
    Ok((StatusCode::CREATED, Json(OpeningEntrySummary::from(&entry))))
}

/// Une tentative de [`enter_opening_balance`] : sentinelle, ligne du compte en
/// partagé, gardes, complément ; conclusion par [`conclure`].
async fn enter_opening_balance_once(
    pool: &sqlx::MySqlPool,
    i18n: &kesh_i18n::I18nBundle,
    current_user: &CurrentUser,
    id: i64,
    opening: OpeningAmount,
    locale: &Locale,
    today: chrono::NaiveDate,
) -> Result<JournalEntryWithLines, AppError> {
    let mut tx = begin_sur(pool).await?;
    let result = async {
        bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;
        let account =
            bank_accounts::find_by_id_locked_shared_in_tx(&mut tx, current_user.company_id, id)
                .await?
                .filter(|a| !a.archived)
                .ok_or(AppError::BankAccountNotFound)?;
        if account.is_closed() {
            return Err(AppError::BankAccountClosed {
                bank_account_id: id,
            });
        }
        let Some(journal_account_id) = account.journal_account_id else {
            return Err(AppError::BankAccountNotConfigured {
                bank_account_id: id,
            });
        };
        // Revue P1 (E-2) — la garde de la création : un compte bancaire lié au
        // compte débiteurs ou créanciers désigné (lien antérieur à la 15-6c, que
        // le `PUT` tolère s'il ne change pas) ne reçoit pas de solde d'ouverture
        // sur le compte collectif. Lecture verrouillante des réglages : elle
        // n'ouvre pas l'instantané avant le complément.
        let claims = company_invoice_settings::claim_accounts_in_share_mode(
            &mut tx,
            current_user.company_id,
        )
        .await?;
        bank_accounts::refuse_if_ledger_is_claim_account(
            &mut tx,
            current_user.company_id,
            journal_account_id,
            &claims,
        )
        .await?;
        let request = OpeningRequest {
            opening,
            description: opening_entry_description(i18n, locale, &account.display_name()),
            today,
        };
        let entry =
            post_opening_entry_in_tx(&mut tx, current_user, journal_account_id, &request).await?;
        // Revue P1 (B-4) — la trace qui relie l'écriture au compte bancaire, comme
        // `bank_account.created` le fait à la création (`opening_entry_id`).
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::from_current_user(
                current_user,
                "bank_account.opening_balance_entered",
                "bank_account",
                id,
                Some(serde_json::json!({
                    "bank_account_id": id,
                    "journal_account_id": journal_account_id,
                    "opening_entry_id": entry.entry.id,
                })),
            ),
        )
        .await?;
        Ok(entry)
    }
    .await;
    conclure(tx, result).await
}

/// Handler `PUT /api/v1/bank-accounts/{id}` — édition complète v014-1
/// (Comptable+).
///
/// **Remplacement complet** (Story 26-2a, C-26-2-8, C-26-2-19) : un champ
/// optionnel absent du corps est **effacé** — `qrIban` comme `description`.
/// Changement de contrat pour une intégration par clé d'API écrite pour la
/// 0.13.0 : un corps sans `description` efface celle saisie à l'écran.
///
/// **Ordre des erreurs** (Story 15-5b, AC12 ; Story 15-6c, AC6 ; Story 34-11a2,
/// C-e341-43) : `version < 1` (400) → 404 compte bancaire (inconnu, autre
/// société, archivé : lu sur le pool pour connaître son type) → 400
/// `BANK_ACCOUNT_KIND_IMMUTABLE` → forme selon le type (400, dont
/// `CARD_NUMBER_NOT_ALLOWED`, `CREDIT_CARD_FIELD_NOT_ALLOWED`,
/// `BANK_ACCOUNT_FIELD_NOT_ALLOWED`) → 404 / 400 type du compte lié
/// (`validate_journal_account_id`, hors transaction ; carte :
/// `CREDIT_CARD_LEDGER_MUST_BE_LIABILITY`) → dans la transaction, type relu sous
/// verrou → 404 compte bancaire (archivé entre-temps) → 409 version → 400
/// `ACCOUNT_NOT_POSTABLE` (compte lié **changé** vers un compte non imputable,
/// contrôlé par le dépôt sous verrou) → 400 `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT`
/// (compte lié **changé** vers le compte débiteurs ou créanciers désigné). Un
/// refus abandonne la transaction : l'ancien principal, s'il avait été démoté,
/// le reste.
///
/// ⚠️ **Rejouée sur interblocage** (opération `bank_accounts::update`, Story
/// 29-4a, revue de code P1, E-1, #651) ; la transaction vit dans
/// [`update_once`]. Le `PUT` tient la sentinelle `companies` en exclusif puis
/// demande la ligne du compte en exclusif (`update_for_company`) : un import
/// ou un lot qui tient cette ligne en partagé par le premier contrôle de clé
/// étrangère de son `INSERT` et demande `companies` (le second — ordre des
/// contrôles supposé, non mesuré : voir `recheck_open_locked_in_tx`) ferme un
/// cycle avec lui — à deux, ou à trois par la file quand la clôture, la
/// réouverture ou le `PATCH` attend la ligne entre eux. Préexistant ; plus
/// léger que l'écrivain, le `PUT` en était la victime, en `500`. Les contrôles
/// de forme, l'onboarding et `validate_journal_account_id` (sur le pool)
/// restent devant l'enveloppe.
pub async fn update_bank_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    UpdateBankAccountBodyExtractor(body): UpdateBankAccountBodyExtractor,
) -> Result<Json<BankAccount>, AppError> {
    assert_onboarding_complete(&state.pool).await?;

    if body.version < 1 {
        return Err(AppError::Validation("version doit être >= 1".to_string()));
    }

    // Story 34-11a2 (C-e341-43) — le type courant se lit **avant** tout refus de
    // forme qui en dépend : sur le pool, filtré par société (le type est
    // immuable, la lecture hors transaction est sûre). Inconnu, d'une autre
    // société ou archivé → `404`. Un archivage commité ensuite est refusé par
    // `update_for_company`, sous le verrou de la ligne.
    let current = bank_accounts::find_by_id_for_company(&state.pool, current_user.company_id, id)
        .await?
        .filter(|b| !b.archived)
        .ok_or(AppError::BankAccountNotFound)?;
    // C-e341-30 — `accountKind` absent = le type courant ; présent et différent
    // → refus : un compte ne change pas de type.
    if let Some(kind) = body.account_kind
        && kind != current.account_kind
    {
        return Err(AppError::BankAccountKindImmutable);
    }
    let kind = current.account_kind;
    // Story 38-11b (AC-2) — l'état résultant des réglages PayPal.
    let provider = resulting_provider(&current, &body.paypal, &body.wise, &body.stripe)?;

    // Story 38-11b (AC-2, AC-3) — pré-vol de la garde 5 (compte PayPal qui
    // porte des transactions ; compte ordinaire employé, #1476), avant tout autre refus : un `PUT` qui retire les
    // réglages d'un compte mouvementé rend `PROVIDER_ACCOUNT_IN_USE`, non le
    // refus de son IBAN absent ni `ACCOUNT_IN_FOREIGN_CURRENCY`. Rejugée sous
    // le verrou de la ligne.
    {
        let mut conn = state
            .pool
            .acquire()
            .await
            .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
        refuse_provider_change_in_use(
            &mut conn,
            current_user.company_id,
            &current,
            provider.as_ref(),
            body.journal_account_id,
        )
        .await?;
    }
    let input = validate_bank_input(BankInputFields {
        kind,
        bank_name: &body.bank_name,
        description: body.description.as_deref(),
        iban: body.iban.as_deref(),
        qr_iban: body.qr_iban.as_deref(),
        is_primary: body.is_primary,
        card_last4: body.card_last4.as_deref(),
        provider: provider.as_ref(),
    })?;
    validate_journal_account_id(
        &state.pool,
        current_user.company_id,
        kind,
        body.journal_account_id,
        // Postabilité contrôlée dans le dépôt, sous verrou, si changée (AC12).
        false,
        input.provider.is_some(),
    )
    .await?;

    let (is_primary, journal_account_id, version) =
        (body.is_primary, body.journal_account_id, body.version);
    let payout_unchanged =
        payout_is_unchanged(&current, input.provider.as_ref(), journal_account_id);
    let updated = crate::retry::retry_app_on_deadlock("bank_accounts::update", || {
        update_once(
            &state.pool,
            &current_user,
            id,
            &input,
            is_primary,
            journal_account_id,
            version,
            payout_unchanged,
        )
    })
    .await?;
    Ok(Json(updated))
}

/// État d'un compte tel que la trace `bank_account.updated` le consigne, avant
/// et après le `PUT` (aucun IBAN en clair : sa seule présence).
///
/// Story 34-11a1 (#972, AC-8) — `iban_present` est **lu** (`iban.is_some()`),
/// et non plus écrit `true` en dur : un compte sans IBAN (carte de crédit) y
/// porte `false`. Extrait en fonction pour être vérifiable avant qu'aucune
/// route ne permette de créer un tel compte (34-11a2).
fn full_update_audit_state(b: &BankAccount) -> serde_json::Value {
    serde_json::json!({
        "bank_name": b.bank_name,
        "description": b.description,
        "iban_present": b.iban.is_some(),
        "qr_iban_present": b.qr_iban.is_some(),
        "is_primary": b.is_primary,
        "journal_account_id": b.journal_account_id,
        "version": b.version,
        // Story 34-11a2 (AC-6) — jamais les quatre chiffres : leur présence.
        "account_kind": b.account_kind,
        "card_last4_present": b.card_last4.is_some(),
        // Story 38-11b (AC-2) — les réglages de prestataire.
        "provider": b.provider_settings.provider,
        "provider_account": b.provider_settings.provider_account,
        "fee_account_id": b.provider_settings.fee_account_id,
        "payout_bank_account_id": b.provider_settings.payout_bank_account_id,
    })
}

/// Une tentative du `PUT` : sentinelle `companies`, partagés des réglages
/// (`claims_for_target`), démotion de l'ancien principal, `FOR UPDATE` et
/// `UPDATE` du compte (`update_for_company`), traces — conclusion par
/// [`conclure`] (`rollback` explicite sur refus). Chaque tentative clone ce
/// qu'elle consomme de `input`.
// Huit paramètres : `payout_unchanged` (revue P1, L2) s'ajoute aux sept d'une tentative
// du `PUT`, qui se passent tels quels à chaque nouvel essai du `retry`.
#[allow(clippy::too_many_arguments)]
async fn update_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    id: i64,
    input: &ValidatedBankInput,
    is_primary: bool,
    journal_account_id: Option<i64>,
    version: i32,
    payout_unchanged: bool,
) -> Result<BankAccount, AppError> {
    let mut tx = begin_sur(pool).await?;
    let result = async {
        bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;

        // Story 15-6c (AC2, AC4) — les comptes de créance, premier verrou après la
        // sentinelle ; la comparaison se fait dans le dépôt, sous le verrou de la
        // ligne, seulement si le compte lié change.
        let claims =
            claims_for_target(&mut tx, current_user.company_id, journal_account_id).await?;
        // Story 34-11a2 (C-e341-40) — le type du compte lié relu sous verrou
        // partagé, après les réglages, avant la démotion et la ligne du compte.
        let ledger_currency = recheck_ledger_type_in_tx(
            &mut tx,
            current_user.company_id,
            input.kind,
            journal_account_id,
            input.provider.is_some(),
        )
        .await?;
        // Story 38-11b (AC-2) — gardes PayPal 2 à 4, état résultant.
        check_provider_guards_in_tx(
            &mut tx,
            current_user.company_id,
            Some(id),
            input.provider.as_ref(),
            journal_account_id,
            ledger_currency.as_deref(),
            payout_unchanged,
        )
        .await?;

        // Si l'utilisateur veut promouvoir ce compte primary, flip l'éventuel
        // ancien (avant l'UPDATE de notre row, dans la même tx).
        let demoted_primary = if is_primary {
            bank_accounts::flip_primary_off_for_company(&mut tx, current_user.company_id, id)
                .await
                .map_err(AppError::Database)?
        } else {
            None
        };

        // Story 34-11a2 (C-e341-39) — `NewBankAccount::iban` n'est plus lu par
        // le `PUT` : l'IBAN passe par `BankAccountPutFields`.
        let new = NewBankAccount {
            company_id: current_user.company_id,
            bank_name: input.bank_name.clone(),
            iban: String::new(),
            qr_iban: input.qr_iban.clone(),
            is_primary,
        };

        let (updated, before) = match bank_accounts::update_for_company(
            &mut tx,
            current_user.company_id,
            id,
            &new,
            BankAccountPutFields {
                journal_account_id,
                description: input.description.as_deref(),
                iban: input.iban.as_deref(),
                card_last4: input.card_last4.as_deref(),
                provider: input.provider.as_ref().map(|p| p.provider),
                provider_account: input.provider.as_ref().map(|p| p.account.as_str()),
                fee_account_id: input.provider.as_ref().and_then(|p| p.fee_account_id),
                payout_bank_account_id: input
                    .provider
                    .as_ref()
                    .and_then(|p| p.payout_bank_account_id),
            },
            version,
            &claims,
        )
        .await
        {
            Ok(pair) => pair,
            Err(DbError::NotFound) => return Err(AppError::BankAccountNotFound),
            Err(e) => return Err(AppError::Database(e)),
        };
        // Story 38-11b (AC-2, garde 5) — rejugée sur l'état d'avant lu sous le
        // `FOR UPDATE` de la ligne ; un refus annule l'`UPDATE` (`conclure`).
        refuse_provider_change_in_use(
            &mut tx,
            current_user.company_id,
            &before,
            input.provider.as_ref(),
            journal_account_id,
        )
        .await?;

        if let Some((updated_old, before_old)) = demoted_primary.as_ref() {
            audit_primary_transition(
                &mut tx,
                current_user.user_id,
                current_user.api_key_id,
                updated_old,
                before_old,
                id,
            )
            .await?;
        }

        let details = serde_json::json!({
            "bank_account_id": id,
            "trigger": "full_update",
            "before": full_update_audit_state(&before),
            "after": full_update_audit_state(&updated),
        });
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::from_current_user(
                current_user,
                "bank_account.updated",
                "bank_account",
                id,
                Some(details),
            ),
        )
        .await?;
        Ok(updated)
    }
    .await;
    conclure(tx, result).await
}

/// Handler `DELETE /api/v1/bank-accounts/{id}` — soft-delete (archive) v014-1
/// (Comptable+).
///
/// AC#8 : refus 412 BANK_ACCOUNT_HAS_TRANSACTIONS si transactions existent.
/// AC#9 : refus 412 BANK_ACCOUNT_CANNOT_ARCHIVE_PRIMARY si primary + autres.
/// AC#10 : autorisé pour primary unique (cas dégénéré).
///
/// ⚠️ **Rejouée sur interblocage** (opération `bank_accounts::archive`, Story
/// 29-4a, revue de code P1, E-1, #651) ; la transaction vit dans
/// [`archive_once`]. Même cycle que le `PUT` : la sentinelle `companies` en
/// exclusif, puis la ligne du compte en exclusif (prise depuis la Story 29-4b
/// par `primary_flag_locked_in_tx`, dans la garde du principal, et redemandée
/// par `archive_for_company`), contre un import ou un lot qui tient cette
/// ligne en partagé par son `INSERT` et demande `companies`. Depuis la revérification de l'import et
/// du lot, aucun d'eux n'aboutit plus sur un compte archivé ; le rejeu ôte à
/// la course son dernier effet, le `500` de l'archivage. Le pré-vol (`404`,
/// `409 BANK_ACCOUNT_CLOSED`, sur le pool) reste devant l'enveloppe.
pub async fn archive_bank_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    ArchiveBankAccountBodyExtractor(body): ArchiveBankAccountBodyExtractor,
) -> Result<Json<BankAccount>, AppError> {
    assert_onboarding_complete(&state.pool).await?;

    if body.version < 1 {
        return Err(AppError::Validation("version doit être >= 1".to_string()));
    }

    // Pré-flight hors-tx pour 404 rapide (économise begin tx si compte
    // inexistant/cross-tenant/déjà archivé). Les guards "fonds" (transactions
    // existantes, primary + autres actifs) sont déplacés DANS la tx pour
    // éliminer la fenêtre TOCTOU (F2 Pass 1 code review).
    let existing = bank_accounts::find_by_id_for_company(&state.pool, current_user.company_id, id)
        .await?
        .ok_or(AppError::BankAccountNotFound)?;
    if existing.archived {
        // Idempotence v0.1 non-supportée — déjà archivé → 404 anti-énumération.
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, AC5) — un compte clos ne s'archive pas : il faut le
    // rouvrir d'abord. Lu sur ce pré-vol existant (aucun verrou ajouté),
    // AVANT la sentinelle et le décompte : un compte clos qui porte des imports
    // rend `409 BANK_ACCOUNT_CLOSED`, non le `412` dont le message propose la
    // clôture. Une clôture commitée après ce pré-vol est refusée par
    // `archive_for_company`, sous le verrou de la ligne (pris dès
    // `primary_flag_locked_in_tx`, Story 29-4b).
    if existing.is_closed() {
        return Err(AppError::BankAccountClosed {
            bank_account_id: id,
        });
    }

    let version = body.version;
    let updated = crate::retry::retry_app_on_deadlock("bank_accounts::archive", || {
        archive_once(&state.pool, &current_user, id, version)
    })
    .await?;
    Ok(Json(updated))
}

/// Une tentative de l'archivage : sentinelle `companies`, gardes « fonds »
/// (transactions ; principal, sous le `FOR UPDATE` de la ligne pris par
/// `primary_flag_locked_in_tx` ; autres comptes actifs), puis `UPDATE` du
/// compte (`archive_for_company`, qui redemande le verrou), trace — conclusion par
/// [`conclure`] (`rollback` explicite sur refus).
///
/// Story 29-4b (T6-bis, R-2, #651) — `is_primary` est **relu dans chaque
/// tentative**, sous le `FOR UPDATE` de la ligne
/// (`bank_accounts::primary_flag_locked_in_tx`), et non plus pris au pré-vol :
/// le pré-vol, hors transaction, et le rejeu, qui le réutilisait à chaque
/// tentative, laissaient la garde décider sur un état périmé (test
/// `archive_rereads_the_primary_flag_inside_its_transaction`).
async fn archive_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    id: i64,
    version: i32,
) -> Result<BankAccount, AppError> {
    let mut tx = begin_sur(pool).await?;
    let result = async {
        // Advisory lock sentinel — serialize les mutations CRUD bank_accounts d'un
        // même tenant ET protège contre une création concurrente de
        // bank_transactions via le même chemin (mais bank_imports n'acquiert pas
        // ce lock — L5 limitation v0.1 documentée) ; la course qu'il laissait est
        // fermée par la revérification de l'import et du lot (Story 29-4).
        bank_accounts::acquire_company_sentinel_lock(&mut tx, current_user.company_id).await?;

        // Guard transactions (AC#8) — DANS la tx, après sentinel lock.
        let tx_count = bank_accounts::count_transactions_for_bank_account(
            &mut tx,
            current_user.company_id,
            id,
        )
        .await?;
        if tx_count > 0 {
            return Err(AppError::BankAccountHasTransactions {
                transaction_count: tx_count,
            });
        }

        // Guard primary + autres comptes actifs (AC#9 / AC#10) — DANS la tx, sur
        // `is_primary` lu sous le `FOR UPDATE` de la ligne (Story 29-4b, R-2).
        // Compte absent ou archivé entre-temps : 404, le refus même
        // qu'`archive_for_company` aurait rendu sur la même ligne.
        let was_primary =
            bank_accounts::primary_flag_locked_in_tx(&mut tx, current_user.company_id, id)
                .await?
                .ok_or(AppError::BankAccountNotFound)?;
        if was_primary {
            let others =
                bank_accounts::count_other_active_for_company(&mut tx, current_user.company_id, id)
                    .await?;
            if others > 0 {
                return Err(AppError::BankAccountCannotArchivePrimary);
            }
            // others == 0 : primary unique → autorisé (AC#10).
        }

        let (updated, before) =
            match bank_accounts::archive_for_company(&mut tx, current_user.company_id, id, version)
                .await
            {
                Ok(pair) => pair,
                Err(DbError::NotFound) => return Err(AppError::BankAccountNotFound),
                Err(e) => return Err(AppError::Database(e)),
            };

        let details = serde_json::json!({
            "bank_account_id": id,
            "before": { "archived": before.archived, "version": before.version },
            "after": { "archived": updated.archived, "version": updated.version },
            "was_primary": before.is_primary,
        });
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::from_current_user(
                current_user,
                "bank_account.archived",
                "bank_account",
                id,
                Some(details),
            ),
        )
        .await?;
        Ok(updated)
    }
    .await;
    conclure(tx, result).await
}

/// Traduit le refus d'une clôture ou d'une réouverture (Story 28-4a, #642).
fn closure_refusal_error(refusal: bank_accounts::ClosureRefusal) -> AppError {
    use bank_accounts::ClosureRefusal;
    match refusal {
        ClosureRefusal::NotClosed => AppError::BankAccountNotClosed,
        ClosureRefusal::Primary => AppError::BankAccountCannotClosePrimary,
        ClosureRefusal::PendingTransactions { pending_count } => {
            AppError::BankAccountHasPendingTransactions { pending_count }
        }
        ClosureRefusal::OpenPaymentBatches { batch_count } => {
            AppError::BankAccountHasOpenPaymentBatches { batch_count }
        }
    }
}

/// Handler `POST /api/v1/bank-accounts/{id}/close` — **clôt** un compte
/// bancaire : il passe en lecture seule, son historique reste entier
/// (Comptable+, clés d'API `read-write` admises ; Story 28-4a, #642, AC3).
///
/// Corps `{ "version", "closedOn"? }` ; `closedOn` absent → date du jour, **à
/// Zurich** (Story 35-5b, #929 ; l'écran l'envoie toujours). Effet : `closed_on = <date>`,
/// `version + 1`, rien d'autre. Trace `bank_account.closed`.
///
/// **Ordre des refus** : forme (`400` : `version < 1`, date illisible, ou année
/// de `closedOn` hors de `1000..=9999`, le domaine de `DATE`) →
/// `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`
/// (inexistant, autre société, archivé) → sous verrou : `409
/// OPTIMISTIC_LOCK_CONFLICT` → `409 BANK_ACCOUNT_CLOSED` (déjà clos) → `412
/// BANK_ACCOUNT_CANNOT_CLOSE_PRIMARY` → `412 BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS`
/// → `412 BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES`.
///
/// ⛔ La route ne lit **rien** dans la transaction avant
/// `bank_accounts::close_in_tx` : le `FOR UPDATE` de la ligne est sa première
/// instruction, et c'est ce qui fait voir aux décomptes tout écrivain commité
/// (voir le doc-comment de `close_in_tx`).
///
/// ⚠️ **Rejouée sur interblocage** par [`crate::retry::retry_app_on_deadlock`]
/// (opération `bank_accounts::close`, Story 29-4a, #651, AC4) ; la transaction
/// vit dans [`close_once`]. La route ne tient rien **comme détenteur**, mais sa
/// demande exclusive **en attente** fait attendre derrière elle toute demande
/// **neuve** de la ligne du compte — non la revérification de l'import et du
/// lot, redemande d'un partagé déjà tenu, qui passe (T29a-6, T29a-7). Cycle
/// atteignable en 29-4a, préexistant : un import ou un lot `I` tient la ligne
/// en partagé par le premier contrôle de clé étrangère de son `INSERT` et
/// demande `companies` (le second — ordre des contrôles supposé, non mesuré :
/// voir `recheck_open_locked_in_tx`) ; une route de gestion `M` (`PUT`,
/// archivage) tient la sentinelle `companies` et demande la ligne en exclusif,
/// en file derrière la clôture — `I → M → clôture → I` (à partir de la 29-4b,
/// la revérification d'une annulation ajoute ses propres cycles). La clôture y
/// est la victime désignée, la plus légère (aucune écriture, aucun verrou
/// d'enregistrement accordé) — raisonné pour un cycle à plus de deux, éprouvé
/// par T29a-4. Les contrôles de forme et l'onboarding restent devant
/// l'enveloppe.
pub async fn close_bank_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    CloseBankAccountBodyExtractor(body): CloseBankAccountBodyExtractor,
) -> Result<Json<BankAccount>, AppError> {
    assert_onboarding_complete(&state.pool).await?;
    if body.version < 1 {
        return Err(AppError::Validation("version doit être >= 1".to_string()));
    }
    let closed_on = body
        .closed_on
        .unwrap_or_else(|| state.horloge.aujourd_hui());
    // Revue P1 (B-1) — la date est informative (C-28-4-3), non sans domaine :
    // `chrono` admet des années signées et au-delà de 9999, que la colonne `DATE`
    // de MariaDB refuserait en `500`. Hors de `1000..=9999` (le domaine de
    // `DATE`) : `400`, avant toute transaction.
    if !kesh_core::dates::annee_stockable(closed_on) {
        return Err(AppError::Validation(
            "closedOn doit être une date entre l'an 1000 et l'an 9999".to_string(),
        ));
    }

    let version = body.version;
    let after = crate::retry::retry_app_on_deadlock("bank_accounts::close", || {
        close_once(&state.pool, &current_user, id, version, closed_on)
    })
    .await?;
    Ok(Json(after))
}

/// Une tentative de la clôture : ouvre la transaction, appelle
/// `bank_accounts::close_in_tx` **en première instruction**, trace
/// `bank_account.closed` dans la même transaction, conclut. Sur refus,
/// `rollback` explicite **avant** de rendre l'erreur : la transaction tient le
/// `FOR UPDATE` du compte, qu'un abandon implicite ne rendrait qu'au retour de
/// la connexion au pool — autant d'attente en plus pour les écrivains en file
/// derrière la clôture. Les erreurs de dépôt sortent en
/// `AppError::Database(_)`, visibles du prédicat de rejeu.
async fn close_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    id: i64,
    version: i32,
    closed_on: chrono::NaiveDate,
) -> Result<BankAccount, AppError> {
    let mut tx = begin_sur(pool).await?;
    let result = async {
        let (after, before) = match bank_accounts::close_in_tx(
            &mut tx,
            current_user.company_id,
            id,
            version,
            closed_on,
        )
        .await
        {
            Ok(bank_accounts::ClosureOutcome::Done { after, before }) => (after, before),
            Ok(bank_accounts::ClosureOutcome::Refused(refusal)) => {
                return Err(closure_refusal_error(refusal));
            }
            Err(DbError::NotFound) => return Err(AppError::BankAccountNotFound),
            Err(e) => return Err(AppError::Database(e)),
        };

        let details = serde_json::json!({
            "bank_account_id": id,
            "closed_on": after.closed_on,
            "before": { "closed_on": before.closed_on, "version": before.version },
            "after": { "closed_on": after.closed_on, "version": after.version },
        });
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::from_current_user(
                current_user,
                "bank_account.closed",
                "bank_account",
                id,
                Some(details),
            ),
        )
        .await?;
        Ok(*after)
    }
    .await;
    conclure(tx, result).await
}

/// Conclut une tentative de [`close_once`], [`reopen_once`], [`patch_once`]
/// et — revue de code P1, E-1 — de [`create_once`], [`update_once`],
/// [`archive_once`] (Story 29-4a) : commit sur succès, `rollback`
/// **explicite** sur erreur avant de la rendre — la transaction tient le
/// `FOR UPDATE` de la ligne du compte, ou la sentinelle `companies`.
async fn conclure<T>(
    tx: Transaction<'_, MySql>,
    result: Result<T, AppError>,
) -> Result<T, AppError> {
    match result {
        Ok(v) => {
            commit(tx).await?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Handler `POST /api/v1/bank-accounts/{id}/reopen` — **rouvre** un compte
/// bancaire clos (Comptable+, clés d'API `read-write` admises ; Story 28-4a,
/// #642, AC4). Corps `{ "version" }`. Effet : `closed_on = NULL`,
/// `version + 1` ; le compte ne redevient pas principal. Trace
/// `bank_account.reopened`, dont `before.closed_on` garde la date levée.
///
/// **Ordre des refus** : forme (`400`) → `404` (inexistant, autre société,
/// archivé) → sous verrou : `409 OPTIMISTIC_LOCK_CONFLICT` → `409
/// BANK_ACCOUNT_NOT_CLOSED`.
///
/// ⚠️ **Rejouée sur interblocage** (opération `bank_accounts::reopen`, Story
/// 29-4a, #651, AC4) ; la transaction vit dans [`reopen_once`]. Comme la
/// clôture, la réouverture ne tient rien comme détenteur, mais sa demande
/// exclusive en attente sur la ligne du compte clos fait attendre derrière
/// elle les demandes **neuves** de la ligne. Cycle atteignable en 29-4a : un
/// import ou un lot `I` dont la vue précède la clôture a posé son `INSERT` à
/// clé étrangère (partagé du compte) et demande `companies`, que tient une
/// route de gestion `M` en file derrière la réouverture — `I → M →
/// réouverture → I` ; sa revérification, qui le refusera, ne fait pas la
/// queue (T29a-6, T29a-7). À partir de la 29-4b, une annulation qui revérifie
/// ajoute le cycle à quatre de la fiche. La réouverture en est la victime —
/// d'où le rejeu.
pub async fn reopen_bank_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    ReopenBankAccountBodyExtractor(body): ReopenBankAccountBodyExtractor,
) -> Result<Json<BankAccount>, AppError> {
    assert_onboarding_complete(&state.pool).await?;
    if body.version < 1 {
        return Err(AppError::Validation("version doit être >= 1".to_string()));
    }
    let version = body.version;
    let after = crate::retry::retry_app_on_deadlock("bank_accounts::reopen", || {
        reopen_once(&state.pool, &current_user, id, version)
    })
    .await?;
    Ok(Json(after))
}

/// Une tentative de la réouverture : `bank_accounts::reopen_in_tx` en
/// première instruction, trace `bank_account.reopened`, conclusion par
/// [`conclure`] (`rollback` explicite sur refus).
async fn reopen_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    id: i64,
    version: i32,
) -> Result<BankAccount, AppError> {
    let mut tx = begin_sur(pool).await?;
    let result =
        async {
            let (after, before) =
                match bank_accounts::reopen_in_tx(&mut tx, current_user.company_id, id, version)
                    .await
                {
                    Ok(bank_accounts::ClosureOutcome::Done { after, before }) => (after, before),
                    Ok(bank_accounts::ClosureOutcome::Refused(refusal)) => {
                        return Err(closure_refusal_error(refusal));
                    }
                    Err(DbError::NotFound) => return Err(AppError::BankAccountNotFound),
                    Err(e) => return Err(AppError::Database(e)),
                };

            let details = serde_json::json!({
                "bank_account_id": id,
                "before": { "closed_on": before.closed_on, "version": before.version },
                "after": { "closed_on": after.closed_on, "version": after.version },
            });
            audit_log::insert_in_tx(
                &mut tx,
                NewAuditLogEntry::from_current_user(
                    current_user,
                    "bank_account.reopened",
                    "bank_account",
                    id,
                    Some(details),
                ),
            )
            .await?;
            Ok(*after)
        }
        .await;
    conclure(tx, result).await
}

/// Handler `PATCH /api/v1/bank-accounts/{id}` — met à jour le
/// `journalAccountId` du bank_account (legacy 8-5a-zero).
///
/// Story v014-1 (F7 Pass 3 Opus) — `details_json.trigger = "journal_account_link"`
/// ajouté pour cohérence audit log avec PUT (`trigger = "full_update"`).
///
/// **Ordre des erreurs** (Story 15-5b, AC12 ; Story 15-6c, AC6) : forme (400)
/// → 404 / 400 type du compte lié → 404 compte bancaire → 409 version → 400
/// `ACCOUNT_NOT_POSTABLE` (compte lié **changé** vers un compte non imputable ;
/// une valeur inchangée court-circuite sans contrôle) → 400
/// `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` (compte lié **changé** vers le compte
/// débiteurs ou créanciers désigné).
///
/// **Carte de crédit** (Story 34-11a2, revue P1 B1 = E1, B8 = E6) : le type du
/// compte bancaire est lu sur le pool **avant** le pré-vol (il est immuable) ;
/// pour une carte, le pré-vol applique la règle de la carte, si bien que délier
/// une carte, ou la lier à un actif, une charge ou un produit — le compte
/// débiteurs et un actif non imputable compris — rend `400
/// CREDIT_CARD_LEDGER_MUST_BE_LIABILITY` **avant** les refus de la transaction,
/// comme au `POST` et au `PUT`. Un id inconnu, d'une autre société ou archivé ne
/// change rien à l'ordre d'avant : le pré-vol garde alors la règle d'un compte
/// bancaire, et la transaction rend son `404`. Dans la transaction, le type du
/// compte lié est relu sous verrou partagé avant la ligne du compte bancaire, et
/// la carte contrôlée encore une fois (une course avec un retypage) — ce dernier
/// refus vient alors après la version (`409`) et la clôture (`409
/// BANK_ACCOUNT_CLOSED`).
///
/// ⚠️ **Rejouée sur interblocage** (opération `bank_accounts::patch`, Story
/// 29-4a, #651, AC4) ; la transaction vit dans [`patch_once`]. Sa demande
/// exclusive de la ligne du compte (`set_journal_account_id_for_company`), en
/// attente derrière un détenteur partagé, fait attendre les demandes neuves de
/// la ligne : en 29-4a, l'exclusif d'une route de gestion `M` qui tient la
/// sentinelle `companies` qu'attend un import ou un lot `I` (`I → M → PATCH →
/// I`) ; à partir de la 29-4b, aussi le cycle à trois par l'intervalle — un
/// import (partagé du compte) attend l'intervalle que tient une suppression
/// d'import, le `PATCH` attend derrière l'import, la suppression revérifie
/// derrière le `PATCH`. Le `PATCH`, qui n'a rien écrit, peut y être la victime.
/// La version et `validate_journal_account_id` (sur le pool) restent devant
/// l'enveloppe.
pub async fn patch_bank_account_journal_link(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    PatchJournalLinkBodyExtractor(body): PatchJournalLinkBodyExtractor,
) -> Result<Json<BankAccount>, AppError> {
    if body.version < 1 {
        return Err(AppError::Validation("version doit être >= 1".to_string()));
    }

    // Story 34-11a2 (revue P1, B1 = E1) — le type du compte, lu sur le pool
    // (immuable) ; inconnu ou archivé : la règle d'un compte bancaire, et le
    // `404` de la transaction, comme avant.
    let current = bank_accounts::find_by_id_for_company(&state.pool, current_user.company_id, id)
        .await?
        .filter(|b| !b.archived);
    // Story 38-11b (AC-2) — le compte d'un prestataire ne se lie ni ne se délie
    // par ce chemin (le `PUT` porte les gardes) ; rejugé dans la transaction.
    if current
        .as_ref()
        .is_some_and(|b| b.provider_settings.is_provider())
    {
        return Err(AppError::BankAccountFieldNotAllowed {
            field: "journalAccountId",
        });
    }
    let kind = current.map_or(BankAccountKind::Bank, |b| b.account_kind);
    validate_journal_account_id(
        &state.pool,
        current_user.company_id,
        kind,
        body.journal_account_id,
        // Postabilité contrôlée dans le dépôt, sous verrou, si changée (AC12).
        false,
        false,
    )
    .await?;

    let (journal_account_id, version) = (body.journal_account_id, body.version);
    let updated = crate::retry::retry_app_on_deadlock("bank_accounts::patch", || {
        patch_once(&state.pool, &current_user, id, journal_account_id, version)
    })
    .await?;
    Ok(Json(updated))
}

/// Une tentative du `PATCH` : partagés des réglages (`claims_for_target`, en
/// première instruction), `FOR UPDATE` du compte et `UPDATE`
/// (`set_journal_account_id_for_company`), trace `bank_account.updated` si la
/// version a bougé, conclusion par [`conclure`] (`rollback` explicite sur
/// refus).
async fn patch_once(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    id: i64,
    journal_account_id: Option<i64>,
    version: i32,
) -> Result<BankAccount, AppError> {
    let mut tx = begin_sur(pool).await?;
    let result = async {
        // Story 15-6c (AC2, AC4) — première instruction de la transaction (le
        // lien ne prend pas la sentinelle), avant le `FOR UPDATE` de la ligne.
        let claims =
            claims_for_target(&mut tx, current_user.company_id, journal_account_id).await?;
        // Story 34-11a2 (C-e341-40) — le type du compte lié, relu sous verrou
        // partagé avant la ligne du compte bancaire ; contrôlé contre le type
        // de ce compte, lu sous son `FOR UPDATE` (immuable), après l'appel.
        let linked_type =
            locked_ledger_type(&mut tx, current_user.company_id, journal_account_id, false)
                .await?
                .map(|(t, _)| t);

        let (updated, before) = match bank_accounts::set_journal_account_id_for_company(
            &mut tx,
            current_user.company_id,
            id,
            journal_account_id,
            version,
            &claims,
        )
        .await
        {
            Ok(pair) => pair,
            Err(DbError::NotFound) => return Err(AppError::BankAccountNotFound),
            Err(e) => return Err(AppError::Database(e)),
        };
        // C-e341-16 — une carte ne se délie pas et ne se lie qu'à un passif. Le
        // refus annule la transaction (`conclure`) : rien n'est écrit.
        ensure_kind_admits(before.account_kind, journal_account_id, linked_type)?;
        // Story 38-11b (AC-2) — compte d'un prestataire devenu tel depuis le
        // pré-vol : refusé sur l'état lu sous le `FOR UPDATE`, rien d'écrit.
        if before.provider_settings.is_provider() {
            return Err(AppError::BankAccountFieldNotAllowed {
                field: "journalAccountId",
            });
        }

        if updated.version != before.version {
            let details = serde_json::json!({
                "bank_account_id": id,
                "trigger": "journal_account_link",
                "before": {
                    "journal_account_id": before.journal_account_id,
                    "version": before.version,
                },
                "after": {
                    "journal_account_id": updated.journal_account_id,
                    "version": updated.version,
                },
            });
            audit_log::insert_in_tx(
                &mut tx,
                NewAuditLogEntry::from_current_user(
                    current_user,
                    "bank_account.updated",
                    "bank_account",
                    id,
                    Some(details),
                ),
            )
            .await?;
        }
        Ok(updated)
    }
    .await;
    conclure(tx, result).await
}

#[cfg(test)]
mod tests {
    use super::*;

    // Le test `ensemble_refuse_borne_par_borne` de la 26-2a a déménagé en
    // `kesh-core` (`text::tests::ancienne_liste_reste_refusee`), Story 32-8b0.

    /// Story 34-11a1 (#972, AC-8) — `iban_present` suit l'IBAN du compte : faux
    /// pour une carte sans IBAN, vrai pour un compte bancaire ; jamais l'IBAN
    /// lui-même dans la trace.
    #[test]
    fn audit_du_put_dit_si_l_iban_est_present() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 11, 10)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let banque = BankAccount {
            id: 1,
            company_id: 1,
            bank_name: "UBS".into(),
            description: None,
            iban: Some("CH9300762011623852957".into()),
            qr_iban: None,
            account_kind: kesh_db::entities::BankAccountKind::Bank,
            card_last4: None,
            is_primary: false,
            journal_account_id: None,
            version: 1,
            archived: false,
            closed_on: None,
            created_at: now,
            updated_at: now,
            provider_settings: Default::default(),
        };
        let carte = BankAccount {
            bank_name: "Visa".into(),
            iban: None,
            account_kind: kesh_db::entities::BankAccountKind::CreditCard,
            card_last4: Some("1234".into()),
            ..banque.clone()
        };
        assert_eq!(full_update_audit_state(&banque)["iban_present"], true);
        assert_eq!(full_update_audit_state(&carte)["iban_present"], false);
        let texte = full_update_audit_state(&banque).to_string();
        assert!(
            !texte.contains("CH93"),
            "IBAN en clair dans la trace : {texte}"
        );
    }

    /// Story 32-8b0 (AC-03) — un point **hors de l'ancienne liste fermée** pour
    /// chaque voie neuve du prédicat partagé : contrôle de format attribué
    /// (U+0600, Cf), usage privé (U+F8FF), non attribué (U+0378),
    /// remplissage `Lo` (U+115F), sélecteur de variante supplémentaire `Mn`
    /// (U+E0100). Tous étaient admis avant la 32-8b0 (M08).
    #[test]
    fn description_refuse_par_categorie() {
        for c in ['\u{0600}', '\u{F8FF}', '\u{0378}', '\u{115F}', '\u{E0100}'] {
            assert!(is_forbidden_in_description(c), "{c:?} doit être refusé");
            let saisie = format!("Épargne {c}");
            assert!(
                normalize_description(Some(&saisie)).is_err(),
                "{saisie:?} doit être refusée"
            );
        }
    }

    /// Story 76-6 (#763) : le refus nomme la position (en points de code, dans
    /// le texte reçu) et le point de code du premier caractère fautif.
    #[test]
    fn description_refus_nomme_position_et_point_de_code() {
        fn refus(saisie: &str) -> String {
            match normalize_description(Some(saisie)) {
                Err(AppError::Validation(m)) => m,
                autre => panic!("{saisie:?} doit être refusée : {autre:?}"),
            }
        }
        let m = refus("Épargne \u{F8FF}");
        assert!(m.contains("position 9") && m.contains("U+F8FF"), "{m}");
        let m = refus("  a\u{200B}");
        assert!(m.contains("position 4") && m.contains("U+200B"), "{m}");
        let m = refus("\n a\u{200B}");
        assert!(m.contains("position 4") && m.contains("U+200B"), "{m}");
        // Blancs de tête sur plusieurs octets : la position se compte en
        // caractères, non en octets (U+3000 : 3 octets, U+00A0 : 2 octets).
        let m = refus("\u{3000}a\u{200B}");
        assert!(m.contains("position 3") && m.contains("U+200B"), "{m}");
        let m = refus("\u{00A0}a\u{200B}");
        assert!(m.contains("position 3") && m.contains("U+200B"), "{m}");
        // Au-delà de U+FFFF : cinq chiffres hexadécimaux, au moins quatre.
        let m = refus("a\u{E0100}");
        assert!(m.contains("position 2") && m.contains("(U+E0100)"), "{m}");
        // Deux fautifs : le premier.
        let m = refus("ab\u{200B}c\u{F8FF}");
        assert!(m.contains("position 3") && m.contains("U+200B"), "{m}");
        // Points de code, non signes visibles.
        let m = refus("Épargne \u{2764}\u{FE0F}");
        assert!(m.contains("position 10") && m.contains("U+FE0F"), "{m}");
        let m = refus("E\u{0301}\u{200B}");
        assert!(m.contains("position 3") && m.contains("U+200B"), "{m}");
        assert_eq!(
            normalize_description(Some("E\u{0301}")).unwrap().as_deref(),
            Some("E\u{0301}")
        );
        // Non-régression : les caractères de bord rognés ne sont pas jugés.
        assert_eq!(
            normalize_description(Some("\nÉpargne\n"))
                .unwrap()
                .as_deref(),
            Some("Épargne")
        );
        // Ordre : la longueur d'abord.
        let long = format!("{}\u{200B}", "a".repeat(60));
        assert!(refus(&long).contains("dépasser"), "{}", refus(&long));
    }

    /// Story 119-2 (#1831) : le refus du nom du compte d'un prestataire nomme lui
    /// aussi le caractère et sa place, blancs de tête comptés.
    #[test]
    fn compte_de_prestataire_refus_nomme_position_et_point_de_code() {
        for (saisie, position) in [
            ("PayPal\u{200B}www", "position 7"),
            ("  PayPal\u{200B}www", "position 9"),
        ] {
            for provider in ["paypal", PROVIDER_WISE, PROVIDER_STRIPE] {
                let settings = ProviderSettings {
                    provider,
                    account: saisie.into(),
                    fee_account_id: None,
                    payout_bank_account_id: None,
                };
                match normalize_provider_settings(&settings) {
                    Err(AppError::Validation(m)) => {
                        assert!(m.contains(position) && m.contains("U+200B"), "{m}");
                    }
                    autre => panic!("{saisie:?} doit être refusé : {autre:?}"),
                }
            }
        }
    }

    /// Story 32-8b0 (AC-04), non-régression : un emoji simple est admis dans
    /// une description, un emoji composé (sélecteur U+FE0F, liant U+200D) y est
    /// refusé — l'ancienne liste le tenait déjà.
    #[test]
    fn emojis_simples_admis_composes_refuses() {
        for simple in ["Épargne \u{26A0}", "Pro \u{1F4BB}"] {
            assert_eq!(
                normalize_description(Some(simple)).unwrap().as_deref(),
                Some(simple),
                "{simple:?} (emoji simple) doit être admis"
            );
        }
        for compose in ["Épargne \u{26A0}\u{FE0F}", "Pro \u{1F468}\u{200D}\u{1F4BB}"] {
            assert!(
                normalize_description(Some(compose)).is_err(),
                "{compose:?} (emoji composé) doit être refusé"
            );
        }
    }

    #[test]
    fn controles_cc_refuses() {
        for c in [
            '\n', '\r', '\t', '\u{0000}', '\u{001F}', '\u{007F}', '\u{0085}', '\u{009F}',
        ] {
            assert!(is_forbidden_in_description(c), "{:?} doit être refusé", c);
        }
    }

    #[test]
    fn lettres_et_espaces_ordinaires_acceptes() {
        for c in ['a', 'É', 'é', ' ', '-', '\u{00A0}', '’', '«', '»', '—'] {
            assert!(!is_forbidden_in_description(c), "{:?} doit être accepté", c);
        }
        // Story 32-8b0 (revue P1, B-M1) : une saisie **décomposée** (`e` suivi
        // de l'accent aigu combinant U+0301, `Mn` visible) est admise telle
        // quelle — `normalize_description` ne recompose pas en NFC.
        let decomposee = "Re\u{0301}serve";
        assert_eq!(
            normalize_description(Some(decomposee)).unwrap().as_deref(),
            Some(decomposee),
            "{decomposee:?} (forme décomposée) doit être admise"
        );
    }

    #[test]
    fn normalisation_de_la_description() {
        assert_eq!(normalize_description(None).unwrap(), None);
        assert_eq!(normalize_description(Some("")).unwrap(), None);
        assert_eq!(normalize_description(Some("   ")).unwrap(), None);
        assert_eq!(
            normalize_description(Some("  Épargne  "))
                .unwrap()
                .as_deref(),
            Some("Épargne")
        );
        // Contrôle APRÈS trim (C-26-2-28) : `\n` de bord retiré, accepté.
        assert_eq!(
            normalize_description(Some("Épargne\n")).unwrap().as_deref(),
            Some("Épargne")
        );
        assert!(normalize_description(Some("Épar\ngne")).is_err());
        // Bornes écrites en littéraux (M4, M15) — jamais la constante.
        assert!(normalize_description(Some(&"a".repeat(60))).is_ok());
        assert!(normalize_description(Some(&"a".repeat(61))).is_err());
        // Caractères, pas octets : 60 « é » précomposés (120 octets) acceptés.
        assert!(normalize_description(Some(&"\u{e9}".repeat(60))).is_ok());
        assert!(normalize_description(Some(&"\u{e9}".repeat(61))).is_err());
    }
}
