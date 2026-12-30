//! Cœur commun de l'import des mouvements d'un prestataire — socle S6 (Story
//! 38-12a, extrait de la route PayPal de la Story 38-11b ; l'import Wise y
//! passe depuis la Story 39-14).
//!
//! Le cœur reçoit des lignes **neutres** ([`ProviderLine`]), déjà ventilées par
//! devise : le format d'origine (CSV PayPal, téléchargement par l'API, relevés
//! Wise, puis Stripe) est l'affaire de l'appelant. Il fait, et lui seul :
//!
//! 1. la recherche des comptes bancaires par devise et les refus indépendants
//!    du format, dans l'ordre : `422 PROVIDER_CURRENCY_ACCOUNT_MISSING` → `409
//!    PROVIDER_CURRENCY_DUPLICATE` → `409 BANK_ACCOUNT_CLOSED` ;
//! 2. les **verrous** de chaque compte visé, par identifiant croissant
//!    (`with_account_locks`), sur une connexion dédiée, et l'écriture dans une
//!    **seconde** transaction, une seule pour toutes les devises (tout ou rien),
//!    rejouée sur interblocage (`retry_app_on_deadlock`) ;
//! 3. sous les verrous : la relecture verrouillante des soldes, l'empreinte
//!    (refus `422 BANK_IMPORT_DUPLICATE_FILE` pour un fichier, aucun pour un
//!    téléchargement), les **doublons** par identifiant de transaction, une
//!    entrée `bank_imports` par devise qui insère au moins une transaction, les
//!    traces `bank_import.created` (une par entrée) et la trace de la source
//!    (`paypal_import.created`, `paypal_download.created` ou
//!    `wise_import.created`, une seule).
//!
//! **Doublons** : l'unité est le **groupe** d'une ligne de la source (le brut
//! et ses frais, [`ProviderLine::group_id`]). Un groupe dont l'identifiant a
//! déjà paru plus haut, ou dont une transaction (brut ou frais) existe déjà sur
//! le compte bancaire, est ignoré entier. Une ligne qui porte un **sens**
//! ([`ProviderLine::direction`], Wise) se juge sur (identifiant, sens)
//! ([`ExistingKeys`]). La fenêtre date-montant-référence des imports bancaires
//! ne s'applique pas.
//!
//! **Relevés** ([`ImportSource::Statements`], Wise, Story 39-14) : un fichier
//! par devise, dans l'ordre de l'appelant. Refus et écritures suivent cet
//! ordre (sinon celui des devises) ; nom, empreinte, période et soldes de
//! l'entrée sont ceux du relevé entier ; la continuité est jugée
//! (`bank_imports::continuity_gap`, avertissements au compte rendu) ; la trace
//! de la source porte `files` (le compte rendu de chaque relevé) au lieu de
//! `currencies`.
//!
//! **Rejeu sur interblocage** (Story 38-11c1, P2-L1 de la 38-11b) : la
//! relecture verrouillante des soldes pose ses verrous partagés sur les lignes
//! `bank_accounts` de la société, puis l'`INSERT bank_imports` demande
//! `companies` en partage ; un geste de compte bancaire qui tient la sentinelle
//! `companies` en exclusif puis demande une de ces lignes forme un
//! interblocage, dont l'import, victime, est rejoué : rien n'est écrit hors de
//! la transaction annulée.

use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;

use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::bank_import::{BankImportSourceFormat, NewBankImport};
use kesh_db::entities::bank_transaction::NewBankTransaction;
use kesh_db::errors::DbError;
use kesh_db::repositories::bank_accounts::{self, ProviderBalance};
use kesh_db::repositories::bank_transactions::ExistingTransaction;
use kesh_db::repositories::{audit_log, bank_imports, bank_transactions};
use kesh_reconciliation::{ReconciliationError, with_account_locks};

use crate::document_storage::nettoyer_le_nom;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::routes::bank_imports::{
    ImportAuditAction, compute_sha256_hex, import_create_error, insert_canonical_audit_log,
};
use crate::routes::bank_statements_manual::MANUAL_STATEMENT_LOCK_TIMEOUT_SECS;

/// Les actions de trace que les appelants passent à [`import_lines`]
/// (`ImportRequest::audit_action`) : écrites en toutes lettres ici pour que
/// l'inventaire des sites d'audit indirects (`audit_label_registry`) les relise,
/// et contrôlées en tête d'[`import_lines`], avant toute écriture
/// ([`check_audit_action`]), y compris dans la version publiée. Une tranche et
/// non un tableau de taille fixe (revue P1, F4) : chaque prestataire y ajoute
/// sa ligne sans toucher aux autres — à la fusion avec la 40-7b
/// (`stripe_import.created`), l'union des deux listes. Un prestataire qui
/// ajoute une action l'écrit ici, à `audit_labels::ACTIONS`, aux quatre `.ftl`
/// et à l'inventaire `SITES_INDIRECTS` d'`audit_label_registry`.
pub const AUDIT_ACTIONS: &[&str] = &[
    "paypal_download.created",
    "paypal_import.created",
    "stripe_download.created",
    "stripe_import.created",
    "wise_import.created",
];

/// Code de l'avertissement de continuité ([`ImportWarning`]).
pub const WARNING_GAP: &str = "gap";

/// Refuse une action de trace absente d'[`AUDIT_ACTIONS`] : faute de Kesh (un
/// appelant neuf non inscrit, dont la trace n'aurait pas de libellé), non de
/// l'utilisateur — `AppError::Internal`, journalisée, rien d'écrit.
pub fn check_audit_action(action: &str) -> Result<(), AppError> {
    if AUDIT_ACTIONS.contains(&action) {
        return Ok(());
    }
    tracing::error!(
        action,
        "import de prestataire : action de trace non inscrite"
    );
    Err(AppError::Internal(
        "action de trace d'import non inscrite".into(),
    ))
}

/// Sens d'une ligne, pour une source où un même identifiant peut porter un
/// débit **et** un crédit (Wise : réserve de carte expirée puis recréditée,
/// vérification de carte — Story 39-11a2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineDirection {
    Debit,
    Credit,
}

/// Une transaction à importer, indépendante du format d'origine.
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderLine {
    /// Identifiant de la ligne de la source dont la transaction vient (le brut
    /// et ses frais partagent le même) : l'unité des doublons.
    pub group_id: String,
    /// Identifiant de la transaction (`bank_transactions.transaction_id`) : le
    /// brut, ou `<id>:FEE` pour des frais.
    pub transaction_id: String,
    /// Date de comptabilisation.
    pub booking_date: NaiveDate,
    /// Montant signé.
    pub amount: Decimal,
    /// Devise (celle du compte bancaire visé).
    pub currency: String,
    /// Référence affichée.
    pub reference: Option<String>,
    /// Libellé.
    pub details: String,
    /// Référence de bout en bout (transaction liée).
    pub end_to_end_id: Option<String>,
    /// Nom de la contrepartie.
    pub counterparty_name: Option<String>,
    /// Adresse électronique de la contrepartie.
    pub counterparty_email: Option<String>,
    /// Type de mouvement chez le prestataire.
    pub provider_type: Option<String>,
    /// Rang de la ligne dans la source (ordre, messages, solde de clôture).
    pub rank: usize,
    /// Solde du compte du prestataire après la ligne, s'il est connu.
    pub balance_after: Option<Decimal>,
    /// IBAN de la contrepartie, s'il est connu (Wise, Story 39-14).
    pub counterparty_iban: Option<String>,
    /// Sens de la ligne ([`LineDirection`]) : `Some` fait juger le doublon sur
    /// (identifiant, sens) ; `None` (PayPal, Stripe), sur l'identifiant seul.
    pub direction: Option<LineDirection>,
    /// Date de valeur (Stripe : disponibilité des fonds) ; `None` pour PayPal.
    /// *Ajout de la 40-7b à la forme de la 38-12a.*
    pub value_date: Option<NaiveDate>,
}

impl ProviderLine {
    /// La transaction bancaire de la ligne.
    pub fn into_new_bank_transaction(
        self,
        company_id: i64,
        bank_account_id: i64,
    ) -> NewBankTransaction {
        NewBankTransaction {
            company_id,
            bank_account_id,
            booking_date: self.booking_date,
            value_date: self.value_date,
            amount: self.amount,
            currency: self.currency,
            reference: self.reference,
            details: self.details,
            end_to_end_id: self.end_to_end_id,
            transaction_id: Some(self.transaction_id),
            counterparty_iban: self.counterparty_iban,
            counterparty_name: self.counterparty_name,
            provider_type: self.provider_type,
            counterparty_email: self.counterparty_email,
        }
    }
}

/// Les transactions d'**une** ligne de la source (le brut et ses frais) :
/// l'unité des doublons. Jamais vide.
pub type ProviderGroup = Vec<ProviderLine>;

/// Avertissement d'un relevé — Story 39-11b (AC-5), au cœur depuis la Story
/// 39-14 : `gap`, le relevé ne prolonge pas le précédent du compte
/// (`expected` = sa clôture, `found` = l'ouverture du relevé).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportWarning {
    pub code: &'static str,
    pub expected: Decimal,
    pub found: Decimal,
    pub previous_import_id: i64,
}

/// Compte rendu d'une devise : son compte bancaire, l'entrée `bank_imports`
/// créée (`null` si toutes ses lignes étaient des doublons), et les nombres de
/// **transactions** insérées et ignorées comme doublons. `warnings` : les
/// avertissements de continuité d'un relevé ([`ImportSource::Statements`],
/// éventuellement vide) ; **omis** pour les autres sources (la réponse PayPal
/// ne change pas). Pour un relevé, la trace `*_import.created` fusionne ce
/// compte rendu à [`CurrencyStatement::trace`] (`files`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrencyReport {
    pub currency: String,
    pub bank_account_id: i64,
    pub import_id: Option<i64>,
    pub inserted: usize,
    pub duplicates: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<ImportWarning>>,
}

/// Le relevé d'une devise ([`ImportSource::Statements`]) : un fichier.
#[derive(Debug, Clone)]
pub struct CurrencyStatement<'a> {
    /// Devise du relevé (une clé de [`ImportRequest::by_currency`]).
    pub currency: String,
    /// Nom de l'entrée (`bank_imports.filename`), borné par l'appelant.
    pub filename: String,
    /// Octets du fichier : empreinte = SHA-256(octets ‖ `:` ‖ devise).
    pub bytes: &'a [u8],
    /// Période du relevé entier (doublons compris).
    pub period_from: NaiveDate,
    pub period_to: NaiveDate,
    /// Soldes d'ouverture et de clôture du relevé.
    pub opening_balance: Decimal,
    pub closing_balance: Decimal,
    /// Champs propres au fichier, portés à la trace de la source avec le
    /// compte rendu de la devise (`files`).
    pub trace: serde_json::Map<String, serde_json::Value>,
}

/// Ce sur quoi porte l'empreinte d'une devise.
#[derive(Debug, Clone, Copy)]
pub enum ImportSource<'a> {
    /// Un fichier : empreinte = SHA-256 des octets ‖ `:` ‖ devise, et refus
    /// `422 BANK_IMPORT_DUPLICATE_FILE` si elle est déjà importée.
    File(&'a [u8]),
    /// Un téléchargement : empreinte = SHA-256 des identifiants de la devise,
    /// triés, ‖ `:` ‖ devise ; **aucun** refus d'empreinte (relancer la même
    /// période rend « 0 insérée »).
    Download,
    /// Un relevé par devise, dans l'ordre de l'appelant (Wise, Story 39-14) :
    /// voir l'en-tête du module. `ImportRequest::filename` est alors ignoré.
    Statements(&'a [CurrencyStatement<'a>]),
}

/// Une demande d'import au cœur.
pub struct ImportRequest<'a> {
    /// Prestataire (`bank_accounts.provider`).
    pub provider: &'static str,
    /// Libellé du compte du prestataire.
    pub account: &'a str,
    /// Nom de l'import (`bank_imports.filename`), borné par l'appelant.
    pub filename: &'a str,
    /// Fichier, téléchargement ou relevés par devise ([`ImportSource`]).
    pub source: ImportSource<'a>,
    /// Nom de l'opération du rejeu sur interblocage (journal et tests).
    pub retry_operation: &'static str,
    /// Action de la trace de la source (`paypal_import.created`…).
    pub audit_action: &'static str,
    /// `details` de cette trace, sans `currencies` (que le cœur ajoute pour un
    /// fichier ou un téléchargement) ni `files` (qu'il ajoute pour des relevés).
    pub audit_details: serde_json::Map<String, serde_json::Value>,
    /// Les groupes (une ligne de la source chacun), ventilés par devise,
    /// dans l'ordre de la source.
    pub by_currency: BTreeMap<String, Vec<ProviderGroup>>,
}

/// Les soldes non archivés d'un compte du prestataire ; `404
/// PROVIDER_ACCOUNT_NOT_FOUND` s'il n'en a aucun.
pub async fn load_balances(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    provider: &'static str,
    account: &str,
) -> Result<Vec<ProviderBalance>, AppError> {
    let balances =
        bank_accounts::list_provider_balances(pool, company_id, provider, account).await?;
    if balances.is_empty() {
        return Err(AppError::ProviderAccountNotFound {
            account: account.to_string(),
        });
    }
    Ok(balances)
}

/// Une devise et son compte bancaire.
struct Target<'a> {
    currency: String,
    balance: &'a ProviderBalance,
    groups: Vec<ProviderGroup>,
    file_hash: String,
    /// Son relevé ([`ImportSource::Statements`]).
    statement: Option<&'a CurrencyStatement<'a>>,
}

/// L'empreinte d'une devise : des octets d'un fichier ou d'un relevé
/// (`bytes`), sinon des identifiants triés d'un téléchargement
/// ([`ImportSource`]).
fn file_hash(bytes: Option<&[u8]>, currency: &str, groups: &[ProviderGroup]) -> String {
    let mut hashed = match bytes {
        Some(bytes) => bytes.to_vec(),
        None => {
            let mut ids: Vec<&str> = groups
                .iter()
                .flatten()
                .map(|l| l.transaction_id.as_str())
                .collect();
            ids.sort_unstable();
            ids.join("\n").into_bytes()
        }
    };
    hashed.push(b':');
    hashed.extend_from_slice(currency.as_bytes());
    compute_sha256_hex(&hashed)
}

/// Les transactions déjà sur un compte bancaire, pour le jugement des
/// doublons : par identifiant, et par (identifiant, sens) — le sens d'une
/// transaction en base se lit au signe de son montant (débit ≤ 0, crédit ≥ 0 ;
/// un montant **nul** vaut pour les deux sens : il ne fait jamais insérer une
/// seconde ligne). Règle de la Story 39-11a2, au cœur depuis la 39-14. Les
/// identifiants se comparent exactement, tels que la base les rend.
#[derive(Debug, Default)]
pub struct ExistingKeys {
    ids: HashSet<String>,
    debits: HashSet<String>,
    credits: HashSet<String>,
}

impl ExistingKeys {
    /// Les clés des transactions `existing`.
    pub fn of(existing: &[ExistingTransaction]) -> Self {
        let mut keys = Self::default();
        for t in existing {
            if t.amount <= Decimal::ZERO {
                keys.debits.insert(t.transaction_id.clone());
            }
            if t.amount >= Decimal::ZERO {
                keys.credits.insert(t.transaction_id.clone());
            }
            keys.ids.insert(t.transaction_id.clone());
        }
        keys
    }

    /// Des identifiants seuls, sans montant : une ligne sans sens y est
    /// présente si son identifiant y est ; une ligne à sens, jamais.
    pub fn from_ids<I: IntoIterator<Item = String>>(ids: I) -> Self {
        Self {
            ids: ids.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Vrai si `line` est déjà sur le compte : par identifiant, ou par
    /// (identifiant, sens) si la ligne porte un sens.
    pub fn contains(&self, line: &ProviderLine) -> bool {
        let set = match line.direction {
            None => &self.ids,
            Some(LineDirection::Debit) => &self.debits,
            Some(LineDirection::Credit) => &self.credits,
        };
        set.contains(&line.transaction_id)
    }
}

/// [`dedupe_by_keys`] contre des identifiants seuls
/// ([`ExistingKeys::from_ids`]) : la forme de la Story 38-12a, gardée pour
/// ses appelants (tests de PayPal et de Stripe) ; le cœur appelle
/// [`dedupe_by_keys`].
pub fn dedupe_groups<'a>(
    groups: &'a [ProviderGroup],
    existing: &HashSet<String>,
) -> (Vec<&'a ProviderLine>, usize) {
    dedupe_by_keys(groups, &ExistingKeys::from_ids(existing.iter().cloned()))
}

/// Écarte les **doublons** — par groupe ([`ProviderGroup`], une ligne de la
/// source) : un groupe dont l'identifiant ([`ProviderLine::group_id`]) a déjà
/// paru plus haut avec le même sens, ou dont une transaction existe déjà sur
/// le compte (`existing`), est ignoré entier. Rend les lignes gardées et le
/// nombre de **transactions** ignorées.
pub fn dedupe_by_keys<'a>(
    groups: &'a [ProviderGroup],
    existing: &ExistingKeys,
) -> (Vec<&'a ProviderLine>, usize) {
    let mut seen: HashSet<(&str, Option<LineDirection>)> = HashSet::new();
    let mut kept = Vec::new();
    let mut duplicates = 0;
    for group in groups {
        let Some(first) = group.first() else {
            continue;
        };
        let in_source = !seen.insert((first.group_id.as_str(), first.direction));
        if in_source || group.iter().any(|l| existing.contains(l)) {
            duplicates += group.len();
        } else {
            kept.extend(group.iter());
        }
    }
    (kept, duplicates)
}

/// Importe les lignes d'un compte du prestataire — le cœur (voir l'en-tête du
/// module). `balances` vient de [`load_balances`].
pub async fn import_lines(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    balances: &[ProviderBalance],
    request: &ImportRequest<'_>,
) -> Result<Vec<CurrencyReport>, AppError> {
    check_audit_action(request.audit_action)?;
    let missing: Vec<String> = request
        .by_currency
        .keys()
        .filter(|c| !balances.iter().any(|b| b.currency() == c.as_str()))
        .cloned()
        .collect();
    if !missing.is_empty() {
        return Err(AppError::ProviderCurrencyAccountMissing {
            currencies: missing,
        });
    }

    let order = currency_order(request)?;
    let mut targets: Vec<Target<'_>> = Vec::new();
    for (currency, statement) in order {
        let groups = &request.by_currency[currency];
        let mut matching = balances
            .iter()
            .filter(|b| b.currency() == currency.as_str());
        let first = matching
            .next()
            .expect("devise couverte, contrôlée ci-dessus");
        if let Some(second) = matching.next() {
            return Err(AppError::ProviderCurrencyDuplicate {
                account: request.account.to_string(),
                currency: currency.clone(),
                bank_account_id: second.account.id,
            });
        }
        let bytes = match (request.source, statement) {
            (_, Some(statement)) => Some(statement.bytes),
            (ImportSource::File(bytes), None) => Some(bytes),
            _ => None,
        };
        targets.push(Target {
            currency: currency.clone(),
            balance: first,
            groups: groups.clone(),
            file_hash: file_hash(bytes, currency, groups),
            statement,
        });
    }
    if let Some(closed) = targets.iter().find(|t| t.balance.account.is_closed()) {
        return Err(AppError::BankAccountClosed {
            bank_account_id: closed.balance.account.id,
        });
    }

    let ids: Vec<i64> = targets.iter().map(|t| t.balance.account.id).collect();
    let audit_entity_id = balances.iter().map(|b| b.account.id).min().ok_or_else(|| {
        AppError::ProviderAccountNotFound {
            account: request.account.to_string(),
        }
    })?;
    crate::retry::retry_app_on_deadlock(request.retry_operation, || {
        import_under_locks(pool, current_user, request, &targets, &ids, audit_entity_id)
    })
    .await
}

/// L'ordre des devises : celui des relevés ([`ImportSource::Statements`]),
/// sinon celui de `by_currency`, chacune avec son relevé. Des relevés qui ne
/// couvrent pas exactement les devises de `by_currency`, une fois chacune,
/// sont une faute de l'appelant : `AppError::Internal`, rien d'écrit.
fn currency_order<'r>(
    request: &'r ImportRequest<'_>,
) -> Result<Vec<(&'r String, Option<&'r CurrencyStatement<'r>>)>, AppError> {
    let ImportSource::Statements(statements) = request.source else {
        return Ok(request.by_currency.keys().map(|c| (c, None)).collect());
    };
    let distinct: HashSet<&str> = statements.iter().map(|s| s.currency.as_str()).collect();
    let covered = distinct.len() == statements.len()
        && statements.len() == request.by_currency.len()
        && statements
            .iter()
            .all(|s| request.by_currency.contains_key(&s.currency));
    if !covered {
        tracing::error!(
            provider = request.provider,
            "import : relevés et devises ne coïncident pas"
        );
        return Err(AppError::Internal(
            "import : relevés et devises ne coïncident pas".into(),
        ));
    }
    Ok(statements.iter().map(|s| (&s.currency, Some(s))).collect())
}

/// **Une tentative** de l'import : les verrous nommés des comptes `ids`, par
/// identifiant croissant, sur une connexion dédiée, puis l'écriture
/// ([`write_under_locks`]), conclue avant qu'ils soient rendus. Rejouée sur
/// interblocage par l'appelant : une erreur sqlx sort en
/// `AppError::Database(DbError::Sqlx(_))`, que reconnaît
/// `crate::retry::is_app_deadlock`.
async fn import_under_locks(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    request: &ImportRequest<'_>,
    targets: &[Target<'_>],
    ids: &[i64],
    audit_entity_id: i64,
) -> Result<Vec<CurrencyReport>, AppError> {
    let mut lock_tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let mut outcome: Option<Result<Vec<CurrencyReport>, AppError>> = None;
    let slot = &mut outcome;
    let locked = with_account_locks(
        &mut lock_tx,
        current_user.company_id,
        ids,
        MANUAL_STATEMENT_LOCK_TIMEOUT_SECS,
        async move |_held| {
            *slot = Some(
                write_under_locks(pool, current_user, request, targets, audit_entity_id).await,
            );
            Ok(())
        },
    )
    .await;
    drop(lock_tx);

    match (outcome, locked) {
        (Some(written), Ok(())) => written,
        // L'écriture a conclu ; seul un `RELEASE_LOCK` a échoué (verrou rendu
        // au retour de la connexion au pool, #842) : on rend son issue.
        (Some(written), Err(e)) => {
            tracing::error!(error = ?e, provider = request.provider, "import : libération des verrous en échec");
            written
        }
        (
            None,
            Err(ReconciliationError::AccountLocked {
                bank_account_id,
                timeout_secs,
            }),
        ) => Err(AppError::ReconciliationAccountLocked {
            bank_account_id,
            timeout_secs,
        }),
        (None, Err(ReconciliationError::Database(e))) => Err(AppError::Database(DbError::Sqlx(e))),
        (None, other) => {
            tracing::error!(
                ?other,
                provider = request.provider,
                "import : verrous des comptes non acquis"
            );
            Err(AppError::Internal(
                "verrous des comptes bancaires non acquis".to_string(),
            ))
        }
    }
}

/// Relit, **sous les verrous nommés** et par lectures verrouillantes, les
/// soldes du compte du prestataire, et refuse si les comptes visés ont changé
/// depuis la lecture du pool — Story 38-11b, revue P1 (L1). Un `PUT` qui retire
/// les réglages d'un compte encore sans transaction, ou change son compte du
/// plan, ne prend pas le verrou nommé : sans cette relecture, l'import
/// écrirait des transactions du prestataire sur un compte devenu ordinaire. Le
/// `PUT` tient la ligne en exclusif jusqu'à son commit ; la lecture partagée
/// l'attend, puis voit son effet — ou le `PUT`, venu après le premier
/// `INSERT`, trouve les transactions et refuse (garde 5). ⚠️ Entre cette
/// relecture et le premier `INSERT`, un geste de compte bancaire qui tient la
/// sentinelle `companies` et demande une ligne relue ici forme un
/// **interblocage** (P2-L1 de la 38-11b) : l'import, victime, est rejoué
/// ([`import_under_locks`]). Pour chaque devise visée : aucun solde → `422
/// PROVIDER_CURRENCY_ACCOUNT_MISSING` ; deux → `409
/// PROVIDER_CURRENCY_DUPLICATE` ; un autre compte que celui verrouillé → `409
/// OPTIMISTIC_LOCK_CONFLICT` (à rejouer).
async fn recheck_targets_locked(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    provider: &'static str,
    account: &str,
    targets: &[Target<'_>],
) -> Result<(), AppError> {
    let balances =
        bank_accounts::list_provider_balances_locked(tx, company_id, provider, account).await?;
    for target in targets {
        let matching: Vec<&ProviderBalance> = balances
            .iter()
            .filter(|b| b.currency() == target.currency)
            .collect();
        match matching.as_slice() {
            [] => {
                return Err(AppError::ProviderCurrencyAccountMissing {
                    currencies: vec![target.currency.clone()],
                });
            }
            [only] if only.account.id == target.balance.account.id => {}
            [_] => return Err(AppError::Database(DbError::OptimisticLockConflict)),
            [_, second, ..] => {
                return Err(AppError::ProviderCurrencyDuplicate {
                    account: account.to_string(),
                    currency: target.currency.clone(),
                    bank_account_id: second.account.id,
                });
            }
        }
    }
    Ok(())
}

/// L'écriture, **sous les verrous** des comptes visés : une seule transaction
/// pour toutes les devises (tout ou rien), conclue avant que les verrous soient
/// rendus.
async fn write_under_locks(
    pool: &sqlx::MySqlPool,
    current_user: &CurrentUser,
    request: &ImportRequest<'_>,
    targets: &[Target<'_>],
    audit_entity_id: i64,
) -> Result<Vec<CurrencyReport>, AppError> {
    let company_id = current_user.company_id;
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;

    if let Err(e) = recheck_targets_locked(
        &mut tx,
        company_id,
        request.provider,
        request.account,
        targets,
    )
    .await
    {
        let _ = tx.rollback().await;
        return Err(e);
    }

    if !matches!(request.source, ImportSource::Download) {
        for target in targets {
            if let Some(existing) =
                bank_imports::find_by_company_and_hash(&mut *tx, company_id, &target.file_hash)
                    .await?
            {
                let _ = tx.rollback().await;
                return Err(AppError::BankImportDuplicateFile {
                    existing_import_id: existing.id,
                    existing_filename: existing.filename,
                });
            }
        }
    }

    let mut reports = Vec::with_capacity(targets.len());
    for target in targets {
        let bank_account_id = target.balance.account.id;
        let candidate_ids: Vec<String> = target
            .groups
            .iter()
            .flatten()
            .map(|l| l.transaction_id.clone())
            .collect();
        let existing = bank_transactions::existing_transactions_by_ids(
            &mut tx,
            company_id,
            bank_account_id,
            &candidate_ids,
        )
        .await?;
        let (kept, duplicates) = dedupe_by_keys(&target.groups, &ExistingKeys::of(&existing));
        // Continuité d'un relevé : jugée sous les verrous, avant l'insertion.
        let warnings = match target.statement {
            None => None,
            Some(statement) => Some(
                bank_imports::continuity_gap(
                    &mut tx,
                    company_id,
                    bank_account_id,
                    statement.period_from,
                    statement.opening_balance,
                    None,
                )
                .await?
                .into_iter()
                .map(|gap| ImportWarning {
                    code: WARNING_GAP,
                    expected: gap.expected,
                    found: gap.found,
                    previous_import_id: gap.previous_import_id,
                })
                .collect(),
            ),
        };
        if kept.is_empty() {
            reports.push(CurrencyReport {
                currency: target.currency.clone(),
                bank_account_id,
                import_id: None,
                inserted: 0,
                duplicates,
                warnings,
            });
            continue;
        }
        let (period_from, period_to, opening_balance, closing_balance) = match target.statement {
            // Le relevé entier, doublons compris (la continuité relit ces
            // valeurs stockées, Story 39-11c).
            Some(s) => (
                s.period_from,
                s.period_to,
                Some(s.opening_balance),
                Some(s.closing_balance),
            ),
            None => (
                kept.iter()
                    .map(|l| l.booking_date)
                    .min()
                    .unwrap_or(NaiveDate::MIN),
                kept.iter()
                    .map(|l| l.booking_date)
                    .max()
                    .unwrap_or(NaiveDate::MIN),
                None,
                // Le solde de la dernière ligne (date la plus tardive ; à date
                // égale, la dernière de la source) qui en porte un.
                kept.iter()
                    .filter(|l| l.balance_after.is_some())
                    .max_by_key(|l| (l.booking_date, l.rank))
                    .and_then(|l| l.balance_after),
            ),
        };
        let new_txs: Vec<NewBankTransaction> = kept
            .into_iter()
            .map(|l| {
                l.clone()
                    .into_new_bank_transaction(company_id, bank_account_id)
            })
            .collect();
        let inserted = new_txs.len();
        let transaction_count = i32::try_from(inserted)
            .map_err(|_| AppError::Internal("import : trop de transactions".into()))?;
        let new_import = NewBankImport {
            company_id,
            bank_account_id,
            filename: target
                .statement
                .map_or(request.filename, |s| s.filename.as_str())
                .to_string(),
            file_hash: target.file_hash.clone(),
            source_format: BankImportSourceFormat::Csv,
            statement_id: None,
            period_from,
            period_to,
            opening_balance,
            closing_balance,
            transaction_count,
            imported_by_user_id: current_user.user_id,
        };
        let header =
            match bank_imports::create_with_transactions(&mut tx, new_import, new_txs).await {
                Ok((header, _)) => header,
                Err(e) => {
                    let _ = tx.rollback().await;
                    return Err(import_create_error(e));
                }
            };
        let mut details_extra = serde_json::Map::new();
        details_extra.insert("provider".into(), serde_json::json!(request.provider));
        details_extra.insert(
            "provider_account".into(),
            serde_json::json!(request.account),
        );
        details_extra.insert("currency".into(), serde_json::json!(target.currency));
        details_extra.insert("duplicates_skipped".into(), serde_json::json!(duplicates));
        insert_canonical_audit_log(
            &mut tx,
            ImportAuditAction::Created,
            current_user.user_id,
            current_user.api_key_id,
            header.id,
            &header.filename,
            header.transaction_count,
            "CSV",
            vec![request.provider],
            details_extra,
            None,
        )
        .await?;
        reports.push(CurrencyReport {
            currency: target.currency.clone(),
            bank_account_id,
            import_id: Some(header.id),
            inserted,
            duplicates,
            warnings,
        });
    }

    let mut details = request.audit_details.clone();
    match request.source {
        // Un relevé : ses champs propres, complétés du compte rendu de sa
        // devise (les cibles suivent l'ordre des relevés).
        ImportSource::Statements(statements) => {
            let files: Vec<serde_json::Value> = statements
                .iter()
                .zip(&reports)
                .map(|(statement, report)| {
                    let mut file = statement.trace.clone();
                    if let serde_json::Value::Object(report) = serde_json::json!(report) {
                        file.extend(report);
                    }
                    serde_json::Value::Object(file)
                })
                .collect();
            details.insert("files".into(), serde_json::Value::Array(files));
        }
        _ => {
            details.insert("currencies".into(), serde_json::json!(reports));
        }
    }
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            request.audit_action,
            "bank_account",
            audit_entity_id,
            Some(serde_json::Value::Object(details)),
        ),
    )
    .await?;

    tx.commit()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    Ok(reports)
}

// ---------------------------------------------------------------------------
// Aides communes aux routes d'import de prestataire (ajout de la 40-7b ;
// les copies de PayPal et de Wise y sont repliées à l'intégration des Epics
// 39 et 40 : une seule définition, PayPal, Stripe et Wise s'en servent)
// ---------------------------------------------------------------------------

/// Borne des colonnes texte `details`, en caractères.
pub const DETAILS_MAX_CHARS: usize = 500;
/// Borne des noms et références, en caractères.
pub const NAME_MAX_CHARS: usize = 255;
/// Borne du type chez le prestataire, en caractères.
pub const PROVIDER_TYPE_MAX_CHARS: usize = 64;
/// Borne du nom de fichier, en octets.
pub const FILENAME_MAX_BYTES: usize = 255;
/// Longueur de la colonne `bank_transactions.transaction_id`, et de
/// `reference`, en caractères.
pub const TXID_COLUMN_MAX_CHARS: usize = 255;
/// Suffixe de l'identifiant de la transaction des **frais** : `<id>:FEE`,
/// celui du classement qui le lit (`kesh_reconciliation::paypal`, repris par
/// `kesh_reconciliation::stripe`) — une seule définition.
pub const FEE_SUFFIX: &str = kesh_reconciliation::paypal::PAYPAL_FEE_SUFFIX;

/// Nombre d'éléments d'une liste détaillés à la trace d'audit d'un import ou
/// d'un téléchargement (#1473).
pub const AUDIT_LIST_MAX: usize = 100;

/// Les éléments de `items` à détailler à la trace d'audit : les
/// [`AUDIT_LIST_MAX`] premiers. L'appelant écrit le total à côté ; la réponse,
/// elle, les rend tous.
pub fn audit_list<T>(items: &[T]) -> &[T] {
    &items[..items.len().min(AUDIT_LIST_MAX)]
}

/// Coupe `s` à `max` caractères.
pub fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Coupe `s` à `max` octets, sur une frontière de caractère.
pub fn truncate_bytes(s: &str, max: usize) -> String {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

/// Une valeur facultative, rognée, non vide, bornée à `max` caractères.
pub fn bounded(value: &Option<String>, max: usize) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| truncate_chars(s, max))
}

/// Le formulaire d'un import de fichier de prestataire : `file` et `account`.
pub struct ProviderImportForm {
    pub file_bytes: axum::body::Bytes,
    pub filename: String,
    pub account: String,
}

/// Lit le formulaire multipart (`file`, `account`) ; `default_filename` sert
/// quand le fichier n'a pas de nom lisible. Champ manquant ou en double → `400
/// VALIDATION_ERROR`.
pub async fn parse_form(
    mut multipart: axum::extract::Multipart,
    default_filename: &str,
) -> Result<ProviderImportForm, AppError> {
    let mut file: Option<(axum::body::Bytes, String)> = None;
    let mut account: Option<String> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("multipart : {e}")))?
    {
        match field.name() {
            Some("file") => {
                if file.is_some() {
                    return Err(AppError::Validation("champ `file` en double".into()));
                }
                // Story 120-7a (#2284) — sans rien de lisible, le repli de l'appelant.
                let name = field
                    .file_name()
                    .and_then(nettoyer_le_nom)
                    .unwrap_or_else(|| default_filename.to_string());
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::Validation(format!("multipart : {e}")))?;
                file = Some((bytes, name));
            }
            Some("account") => {
                if account.is_some() {
                    return Err(AppError::Validation("champ `account` en double".into()));
                }
                let text = field
                    .text()
                    .await
                    .map_err(|e| AppError::Validation(format!("multipart : {e}")))?;
                account = Some(text);
            }
            _ => {}
        }
    }
    let (file_bytes, filename) =
        file.ok_or_else(|| AppError::Validation("champ `file` manquant".into()))?;
    let account = account
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty())
        .ok_or_else(|| AppError::Validation("champ `account` manquant".into()))?;
    Ok(ProviderImportForm {
        file_bytes,
        filename,
        account,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Revue P1, F4 — une action non inscrite se refuse aussi en version
    /// publiée (plus de `debug_assert!`), les actions des appelants passent.
    #[test]
    fn action_de_trace_inscrite_ou_refusee() {
        assert!(check_audit_action("paypal_import.created").is_ok());
        assert!(check_audit_action("paypal_download.created").is_ok());
        assert!(check_audit_action("wise_import.created").is_ok());
        assert!(matches!(
            check_audit_action("inconnue"),
            Err(AppError::Internal(_))
        ));
    }

    fn line(group: &str, id: &str, amount: &str) -> ProviderLine {
        ProviderLine {
            group_id: group.into(),
            transaction_id: id.into(),
            booking_date: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
            amount: amount.parse().unwrap(),
            currency: "EUR".into(),
            reference: None,
            details: String::new(),
            end_to_end_id: None,
            counterparty_name: None,
            counterparty_email: None,
            provider_type: None,
            rank: 1,
            balance_after: None,
            counterparty_iban: None,
            direction: None,
            value_date: None,
        }
    }

    #[test]
    fn l_empreinte_d_un_telechargement_ne_depend_pas_de_l_ordre() {
        let a = [vec![line("A", "A", "1")], vec![line("B", "B", "2")]];
        let b = [vec![line("B", "B", "2")], vec![line("A", "A", "1")]];
        assert_eq!(file_hash(None, "EUR", &a), file_hash(None, "EUR", &b));
        assert_ne!(file_hash(None, "EUR", &a), file_hash(None, "USD", &a));
        assert_ne!(file_hash(None, "EUR", &a), file_hash(None, "EUR", &a[..1]));
    }

    #[test]
    fn un_groupe_se_garde_ou_s_ecarte_entier() {
        // Deux lignes de la source au même identifiant, à la suite : deux
        // groupes, le second doublon.
        let groups = [
            vec![line("A", "A", "10"), line("A", "A:FEE", "-1")],
            vec![line("A", "A", "10"), line("A", "A:FEE", "-1")],
            vec![line("B", "B", "5"), line("B", "B:FEE", "-0.5")],
            vec![line("C", "C", "7")],
        ];
        let existing: HashSet<String> = ["B:FEE".to_string()].into_iter().collect();
        let (kept, duplicates) = dedupe_groups(&groups, &existing);
        let ids: Vec<&str> = kept.iter().map(|l| l.transaction_id.as_str()).collect();
        assert_eq!(ids, ["A", "A:FEE", "C"]);
        assert_eq!(duplicates, 4, "la seconde A (deux) et B (deux)");
    }
    /// Story 39-11a2, au cœur depuis la 39-14 — le sens d'une transaction en
    /// base se lit au signe de son montant, un montant nul vaut pour les deux ;
    /// une ligne sans sens se juge sur l'identifiant seul.
    #[test]
    fn les_cles_existantes_lisent_le_sens_au_signe() {
        let t = |id: &str, amount: &str| ExistingTransaction {
            transaction_id: id.into(),
            amount: amount.parse().unwrap(),
            booking_date: NaiveDate::from_ymd_opt(2020, 1, 1).unwrap(),
        };
        let keys = ExistingKeys::of(&[
            t("CARD-1", "-32.10"),
            t("CARD-2", "0.50"),
            t("CARD-3", "0.00"),
        ]);
        let has = |id: &str, direction| {
            keys.contains(&ProviderLine {
                direction,
                ..line(id, id, "1")
            })
        };
        use LineDirection::{Credit, Debit};
        assert!(has("CARD-1", Some(Debit)));
        assert!(!has("CARD-1", Some(Credit)));
        assert!(has("CARD-2", Some(Credit)));
        assert!(!has("CARD-2", Some(Debit)));
        assert!(has("CARD-3", Some(Debit)));
        assert!(has("CARD-3", Some(Credit)));
        assert!(has("CARD-1", None) && has("CARD-2", None) && has("CARD-3", None));
        assert!(!has("CARD-4", None));
    }

    /// Un même identifiant au débit puis au crédit, dans la source : deux
    /// groupes distincts, aucun doublon ; le même sens deux fois : doublon.
    #[test]
    fn dans_la_source_le_doublon_tient_compte_du_sens() {
        let sens = |id: &str, amount: &str, direction| {
            vec![ProviderLine {
                direction: Some(direction),
                ..line(id, id, amount)
            }]
        };
        let groups = [
            sens("CARD-1", "-5", LineDirection::Debit),
            sens("CARD-1", "5", LineDirection::Credit),
            sens("CARD-1", "-5", LineDirection::Debit),
        ];
        let (kept, duplicates) = dedupe_by_keys(&groups, &ExistingKeys::default());
        assert_eq!(kept.len(), 2);
        assert_eq!(duplicates, 1);
    }

    /// L'empreinte d'un relevé est celle d'un fichier de mêmes octets
    /// (SHA-256(octets ‖ `:` ‖ devise)), indépendante des lignes.
    #[test]
    fn l_empreinte_d_un_releve_est_celle_de_ses_octets() {
        let groups = [vec![line("A", "A", "1")]];
        assert_eq!(
            file_hash(Some(b"abc"), "CHF", &groups),
            compute_sha256_hex(b"abc:CHF")
        );
        assert_eq!(
            file_hash(Some(b"abc"), "CHF", &groups),
            file_hash(Some(b"abc"), "CHF", &[])
        );
    }

    fn request<'a>(
        statements: &'a [CurrencyStatement<'a>],
        currencies: &[&str],
    ) -> ImportRequest<'a> {
        ImportRequest {
            provider: "wise",
            account: "Compte",
            filename: "",
            source: ImportSource::Statements(statements),
            retry_operation: "test",
            audit_action: "wise_import.created",
            audit_details: serde_json::Map::new(),
            by_currency: currencies
                .iter()
                .map(|c| (c.to_string(), vec![vec![line("A", "A", "1")]]))
                .collect(),
        }
    }

    fn statement(currency: &str) -> CurrencyStatement<'static> {
        let d = NaiveDate::from_ymd_opt(2020, 1, 1).unwrap();
        CurrencyStatement {
            currency: currency.into(),
            filename: format!("{currency}.csv"),
            bytes: b"x",
            period_from: d,
            period_to: d,
            opening_balance: Decimal::ZERO,
            closing_balance: Decimal::ZERO,
            trace: serde_json::Map::new(),
        }
    }

    /// Les relevés fixent l'ordre des devises (celui de l'appelant, non
    /// l'alphabétique) ; des relevés qui ne couvrent pas exactement les
    /// devises, une fois chacune, sont refusés en erreur interne.
    #[test]
    fn l_ordre_des_releves_et_leur_couverture() {
        let usd_chf = [statement("USD"), statement("CHF")];
        let usd_chf_request = request(&usd_chf, &["CHF", "USD"]);
        let order: Vec<&str> = currency_order(&usd_chf_request)
            .unwrap()
            .into_iter()
            .map(|(c, s)| {
                assert_eq!(s.map(|s| s.currency.as_str()), Some(c.as_str()));
                c.as_str()
            })
            .collect();
        assert_eq!(order, ["USD", "CHF"]);
        let refuse = |statements: &[CurrencyStatement<'_>], currencies: &[&str]| {
            matches!(
                currency_order(&request(statements, currencies)),
                Err(AppError::Internal(_))
            )
        };
        assert!(refuse(&[statement("USD")], &["CHF", "USD"]));
        assert!(refuse(&usd_chf, &["USD"]));
        assert!(refuse(
            &[statement("USD"), statement("USD")],
            &["CHF", "USD"]
        ));
        assert!(refuse(&[statement("EUR")], &["USD"]));
    }
}
