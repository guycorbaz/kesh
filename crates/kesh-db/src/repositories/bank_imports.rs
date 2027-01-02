//! Repository pour `bank_imports` — entête d'un fichier bancaire importé.
//!
//! La méthode pivot [`create_with_transactions`] prend une `Transaction`
//! en cours pour garantir l'atomicité avec les `bank_transactions` filles
//! ET avec l'entrée audit_log côté handler API (T6.8). Si l'INSERT bulk
//! des transactions échoue (ex. erreur SQL ligne 150 sur 200), le ROLLBACK
//! caller supprime l'entête `bank_imports` ET toutes les transactions
//! déjà insérées (test AC #17 `create_with_transactions_rolls_back_on_constraint_violation`).
//!
//! Le réimport d'un même fichier n'est **pas** bloqué par une contrainte de
//! base : l'unicité `(company_id, file_hash)` a été retirée par la Story 8-3
//! (`20260507000001_bank_imports_relax_hash_unique.sql`, index non unique
//! `idx_bank_imports_company_hash`). Le blocage est **applicatif** : la route
//! cherche l'empreinte par [`find_by_company_and_hash`] et refuse en
//! `422 BANK_IMPORT_DUPLICATE_FILE` sans `confirmDuplicateFile=true`.
//!
//! Story 27-1 (#632) : [`delete_unreconciled_in_tx`] supprime un import entier,
//! avec ses transactions, tant qu'aucune n'est rapprochée — ce qui lève aussi ce
//! blocage applicatif pour le même fichier.

use sqlx::mysql::MySqlPool;
use sqlx::{MySql, QueryBuilder, Transaction};

use chrono::NaiveDateTime;

use crate::entities::bank_import::{BankImport, NewBankImport};
use crate::entities::bank_transaction::{BankTransaction, NewBankTransaction};
use crate::errors::{DbError, map_db_error};

const COLUMNS: &str = "id, company_id, bank_account_id, filename, file_hash, source_format, \
     statement_id, period_from, period_to, opening_balance, closing_balance, \
     transaction_count, imported_at, imported_by_user_id";

/// Story 38-11b — la liste de `bank_transactions`, source unique.
const TX_COLUMNS: &str = super::bank_transactions::COLUMNS;

/// Crée atomiquement un entête `bank_imports` + toutes les
/// `bank_transactions` filles dans une `Transaction` en cours.
///
/// **Atomicité critique** : cette fonction prend `&mut Transaction<MySql>`
/// et **ne commit jamais**. Le caller (handler API) gère le commit pour
/// inclure aussi l'entrée audit_log dans la même transaction.
///
/// Bulk INSERT via `QueryBuilder::push_values` en chunks de **1000**
/// transactions max (limite serveur MySQL `max_allowed_packet`).
/// Pour les fichiers de plus de 1000 lignes, la fonction itère en
/// chunks — c'est extrêmement rare pour CAMT.053 (un statement
/// mensuel typique = 50-300 lignes).
///
/// # Erreurs
///
/// - Aucune sur une empreinte déjà importée : `(company_id, file_hash)` n'est
///   plus unique depuis la Story 8-3 ; le doublon de fichier est refusé par la
///   route, **avant** cet appel (`422 BANK_IMPORT_DUPLICATE_FILE`).
/// - [`DbError::ForeignKeyViolation`] si `imported_by_user_id` n'existe pas /
///   appartient à une autre company (le compte bancaire est contrôlé avant, par
///   la garde de tête).
/// - [`DbError::NotFound`] si le compte bancaire est **absent, d'une autre
///   société ou archivé** (Story 28-4a, AC6-bis) — l'appelant le traduit en
///   `404 BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` ; hors ces cas, `NotFound` ne naît
///   que du `fetch_one` de relecture de l'entête, sur une ligne insérée dans la
///   même transaction (inatteignable).
/// - [`DbError::BankAccountClosed`] si le compte bancaire est **clos** (Story
///   28-4a, #642).
///
/// Les deux refus se lisent deux fois : par la garde de tête, non
/// verrouillante, puis par la revérification verrouillante qui suit l'`INSERT`
/// d'entête (Story 29-4a, #651, AC2) — une clôture ou un archivage commité
/// après la naissance de la vue de l'appelant est refusé là, rien d'écrit.
pub async fn create_with_transactions(
    tx: &mut Transaction<'_, MySql>,
    new: NewBankImport,
    transactions: Vec<NewBankTransaction>,
) -> Result<(BankImport, Vec<BankTransaction>), DbError> {
    // Story 28-4a (#642, W22, AC6-bis) — compte archivé ou clos : lecture non
    // verrouillante en tête de la fonction, avant l'`INSERT` d'entête — le
    // refus précoce. Sa position ne déplace pas la vue : elle est déjà née dans
    // la route (la recherche de doublons, `find_by_company_and_hash`), et le
    // chemin ne prend aucun verrou explicite avant ses écritures. Une clôture
    // ou un archivage commité après la naissance de la vue ne s'y voit pas :
    // revérifié sous le verrou de clé étrangère, après l'`INSERT` d'entête
    // (Story 29-4, AC2), ci-dessous.
    super::bank_accounts::ensure_open_unarchived_in_tx(tx, new.company_id, new.bank_account_id)
        .await?;

    // Étape 1 : INSERT entête bank_imports.
    let header_result = sqlx::query(
        "INSERT INTO bank_imports \
         (company_id, bank_account_id, filename, file_hash, source_format, statement_id, \
          period_from, period_to, opening_balance, closing_balance, transaction_count, \
          imported_by_user_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.bank_account_id)
    .bind(&new.filename)
    .bind(&new.file_hash)
    .bind(new.source_format)
    .bind(&new.statement_id)
    .bind(new.period_from)
    .bind(new.period_to)
    .bind(new.opening_balance)
    .bind(new.closing_balance)
    .bind(new.transaction_count)
    .bind(new.imported_by_user_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let last_id = header_result.last_insert_id();
    if last_id == 0 {
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT bank_imports".into(),
        ));
    }
    let import_id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    // Story 29-4a (#651, W22, AC2) — revérification verrouillante, archivé
    // puis clos. L'`INSERT` d'entête vient de poser, par sa clé étrangère, un
    // verrou partagé sur la ligne du compte, tenu jusqu'au commit : la
    // revérification le redemande sans en créer (aucun verrou neuf) et lit le
    // dernier état commité. Une clôture qui tenait la ligne a fait attendre
    // l'`INSERT`, puis se voit ici ; une clôture qui arrive après attend le
    // commit de l'import, puis voit ses transactions (I1). Ordre « entête →
    // revérification → transactions » : la poser avant l'`INSERT` prendrait le
    // compte avant `companies` (C-29-4-2). `NotFound` (archivé) → `404` par
    // `import_create_error`, comme la garde de tête.
    super::bank_accounts::recheck_open_unarchived_locked_in_tx(
        tx,
        new.company_id,
        new.bank_account_id,
    )
    .await?;

    // Étape 2 : bulk INSERT bank_transactions par chunks de 1000.
    //
    // Pass 1 review H4 : on n'accumule PAS les IDs depuis `last_insert_id()`
    // car (a) la SELECT-back en step 3 est la source de vérité unique et
    // (b) l'arithmétique `first_id + offset` reposait implicitement sur
    // `innodb_autoinc_lock_mode = 1`, qui n'est plus le défaut MariaDB
    // 10.6+ (mode 2 « interleaved » peut casser la séquence). Le SELECT
    // par `(company_id, import_id)` est correct quel que soit le mode.
    for chunk in transactions.chunks(1000) {
        if chunk.is_empty() {
            continue;
        }
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "INSERT INTO bank_transactions \
             (company_id, import_id, bank_account_id, booking_date, value_date, amount, \
              currency, reference, details, end_to_end_id, transaction_id, counterparty_iban, \
              counterparty_name, provider_type, counterparty_email) ",
        );
        qb.push_values(chunk.iter(), |mut b, t| {
            b.push_bind(t.company_id)
                .push_bind(import_id)
                .push_bind(t.bank_account_id)
                .push_bind(t.booking_date)
                .push_bind(t.value_date)
                .push_bind(t.amount)
                .push_bind(&t.currency)
                .push_bind(&t.reference)
                .push_bind(&t.details)
                .push_bind(&t.end_to_end_id)
                .push_bind(&t.transaction_id)
                .push_bind(&t.counterparty_iban)
                .push_bind(&t.counterparty_name)
                .push_bind(&t.provider_type)
                .push_bind(&t.counterparty_email);
        });
        qb.build().execute(&mut **tx).await.map_err(map_db_error)?;
    }

    // Étape 3 : SELECT-back pour récupérer les entités complètes (avec
    // status, version, timestamps DEFAULT). Ordre par id pour stabilité.
    let header = sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM bank_imports WHERE id = ?"
    )))
    .bind(import_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let inserted_txs = if transactions.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(format!(
            "SELECT {TX_COLUMNS} FROM bank_transactions \
             WHERE company_id = ? AND import_id = ? \
             ORDER BY id"
        )))
        .bind(new.company_id)
        .bind(import_id)
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
    };

    Ok((header, inserted_txs))
}

/// Liste paginée des imports bancaires d'une company (multi-tenant scoping).
///
/// Tri par `imported_at DESC` (les plus récents d'abord). Pagination
/// offset/limit cohérente avec `MAX_LIST_LIMIT` (cf. `super::MAX_LIST_LIMIT`).
pub async fn find_by_company_id(
    pool: &MySqlPool,
    company_id: i64,
    bank_account_id: Option<i64>,
    limit: i64,
    offset: i64,
) -> Result<Vec<BankImport>, DbError> {
    let limit = limit.clamp(1, super::MAX_LIST_LIMIT);
    let offset = offset.max(0);

    match bank_account_id {
        Some(bank_id) => sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM bank_imports \
             WHERE company_id = ? AND bank_account_id = ? \
             ORDER BY imported_at DESC, id DESC \
             LIMIT ? OFFSET ?"
        )))
        .bind(company_id)
        .bind(bank_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error),
        None => sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM bank_imports \
             WHERE company_id = ? \
             ORDER BY imported_at DESC, id DESC \
             LIMIT ? OFFSET ?"
        )))
        .bind(company_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error),
    }
}

/// Story 9-2b T3.2.6 — Liste **tous** les imports bancaires d'une company sans
/// pagination ni filtre `bank_account_id`, pour l'export global ZIP.
///
/// Distincte de [`find_by_company_id`] (paginée + filtrée). Tri stable `id ASC`
/// (les `imported_at` peuvent être identiques sur des imports batch).
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<BankImport>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM bank_imports \
         WHERE company_id = ? \
         ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Compte total des imports d'une company pour la pagination
/// (review code Pass 1 H5 : `total: 0` hardcoded était un contrat
/// JSON menteur — `BankImportListResponse.total` doit refléter la
/// réalité pour qu'une UI cliente puisse paginer correctement).
pub async fn count_by_company_id(
    pool: &MySqlPool,
    company_id: i64,
    bank_account_id: Option<i64>,
) -> Result<i64, DbError> {
    match bank_account_id {
        Some(bank_id) => sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM bank_imports \
             WHERE company_id = ? AND bank_account_id = ?",
        )
        .bind(company_id)
        .bind(bank_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error),
        None => {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM bank_imports WHERE company_id = ?")
                .bind(company_id)
                .fetch_one(pool)
                .await
                .map_err(map_db_error)
        }
    }
}

/// Cherche un import existant par `(company_id, file_hash)`. Renvoie
/// `Some(BankImport)` si déjà importé pour cette company (Story 8-3
/// dedup pre-insert), `None` sinon.
///
/// **Multi-tenant safety** : un même hash peut exister sur plusieurs
/// companies sans conflit. `(company_id, file_hash)` n'est pas unique non
/// plus (contrainte relâchée en simple index, Story 8-3) : un même hash peut
/// exister plusieurs fois dans une company, et la fonction rend l'un d'eux.
///
/// **Executor générique (M1, Pass 1 review)** : accepte `&MySqlPool`
/// (preview) ou `&mut Transaction<MySql>` (handler create dans une tx
/// ouverte) — pareillement à [`super::bank_transactions::find_in_dedup_window`].
/// Cette généralisation rapproche le code du modèle documenté en
/// spec L11 (« le check applicatif est dans la transaction »).
pub async fn find_by_company_and_hash<'e, E>(
    executor: E,
    company_id: i64,
    file_hash: &str,
) -> Result<Option<BankImport>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM bank_imports \
         WHERE company_id = ? AND file_hash = ? \
         LIMIT 1"
    )))
    .bind(company_id)
    .bind(file_hash)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Ce fichier est-il déjà importé **sur ce compte** ? Un même fichier peut porter les
/// relevés de plusieurs comptes, importés un à un.
pub async fn is_file_imported_on_account<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    file_hash: &str,
) -> Result<bool, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM bank_imports \
         WHERE company_id = ? AND bank_account_id = ? AND file_hash = ? \
         LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .bind(file_hash)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)?;
    Ok(found.is_some())
}

/// Récupère un import par id, scopé multi-tenant. Renvoie `None` si
/// l'import n'existe pas OU appartient à une autre company (KF-002
/// pattern : pas de leak d'existence cross-tenant).
pub async fn find_by_id_for_company(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<BankImport>, DbError> {
    sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM bank_imports \
         WHERE company_id = ? AND id = ? \
         LIMIT 1"
    )))
    .bind(company_id)
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// Story v016-2a (#816, AC-6) — le relevé **à solde** du compte qui précède
/// `before` : `closing_balance IS NOT NULL` et `period_to < before`
/// (strictement), le plus tardif selon `period_to DESC, imported_at DESC, id
/// DESC` — l'ordre du relevé de référence de la tuile
/// (`bank_accounts::list_with_balances`). Rend `(id, period_to,
/// closing_balance)`.
///
/// Sert à confronter le solde de départ d'un relevé saisi à la clôture du
/// relevé précédent (C-v016-2-5). Lecture seule, **sans verrou** : l'écart de
/// solde de départ est un avertissement, non une garde.
pub async fn previous_statement_closing<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    before: chrono::NaiveDate,
) -> Result<Option<(i64, chrono::NaiveDate, rust_decimal::Decimal)>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, (i64, chrono::NaiveDate, rust_decimal::Decimal)>(
        "SELECT id, period_to, closing_balance FROM bank_imports \
         WHERE company_id = ? AND bank_account_id = ? \
           AND closing_balance IS NOT NULL AND period_to < ? \
         ORDER BY period_to DESC, imported_at DESC, id DESC \
         LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .bind(before)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Story v016-2a (#816, AC-7) — les relevés du compte dont la période
/// chevauche `[from, to]` (`period_from <= to AND period_to >= from` : des
/// bornes jointives chevauchent), saisis ou importés, du plus ancien au plus
/// récent. Information de l'aperçu d'un relevé saisi, sans confirmation.
pub async fn overlapping_statements<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    from: chrono::NaiveDate,
    to: chrono::NaiveDate,
) -> Result<Vec<BankImport>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM bank_imports \
         WHERE company_id = ? AND bank_account_id = ? \
           AND period_from <= ? AND period_to >= ? \
         ORDER BY period_from, id"
    )))
    .bind(company_id)
    .bind(bank_account_id)
    .bind(to)
    .bind(from)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Écart de continuité entre un relevé et le relevé à solde qui le précède —
/// Story 39-11b (AC-5) : la clôture du relevé précédent (`expected`) diffère du
/// solde d'ouverture du relevé jugé (`found`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementGap {
    /// L'entrée `bank_imports` du relevé précédent.
    pub previous_import_id: i64,
    /// Sa clôture : le solde d'ouverture attendu.
    pub expected: rust_decimal::Decimal,
    /// Le solde d'ouverture du relevé jugé.
    pub found: rust_decimal::Decimal,
}

/// Story 39-11b (AC-5) — **la** règle de continuité d'un relevé avec le
/// précédent du même compte, servie par l'import Wise (à l'instant de
/// l'import) et par la revue des écarts de la Story 39-11c (sur l'état présent
/// des relevés, rien n'est stocké). Jugée sur le **premier jour** du relevé
/// seul :
///
/// 1. si un relevé du compte (saisi ou importé, hors `exclude_import_id` — le
///    relevé jugé lui-même, à la revue) couvre `first_date`
///    ([`overlapping_statements`] sur `[first_date, first_date]`), le relevé
///    **prolonge par chevauchement** : aucun écart ;
/// 2. sinon, le relevé à solde le plus tardif dont `period_to < first_date`
///    ([`previous_statement_closing`]) : si sa clôture diffère de
///    `opening_balance`, écart ; s'il n'y en a aucun, rien.
///
/// Jamais le chevauchement de toute la période : un relevé postérieur qui
/// chevauche la fin masquerait l'écart du début. Lectures sans verrou :
/// l'écart est un avertissement, non une garde.
pub async fn continuity_gap(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    first_date: chrono::NaiveDate,
    opening_balance: rust_decimal::Decimal,
    exclude_import_id: Option<i64>,
) -> Result<Option<StatementGap>, DbError> {
    let covering = overlapping_statements(
        &mut *conn,
        company_id,
        bank_account_id,
        first_date,
        first_date,
    )
    .await?;
    if covering.iter().any(|s| Some(s.id) != exclude_import_id) {
        return Ok(None);
    }
    let previous =
        previous_statement_closing(&mut *conn, company_id, bank_account_id, first_date).await?;
    Ok(previous.and_then(|(id, _, closing)| {
        (closing != opening_balance).then_some(StatementGap {
            previous_import_id: id,
            expected: closing,
            found: opening_balance,
        })
    }))
}

/// Ce que les relevés importés d'un compte disent d'une date — Story 39-11c
/// (revue de code P2, M2) : la garde du paiement par carte groupé
/// (`routes::wise`) en déduit qu'une ligne du paiement manque ou non.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateCoverage {
    /// Un relevé couvre la date ([`overlapping_statements`] sur `[date,
    /// date]`), ou le premier relevé postérieur prolonge **sans écart** le
    /// relevé à solde qui précède la date (sa clôture égale le solde
    /// d'ouverture du suivant) : aucune ligne n'a été sautée.
    Covered,
    /// Un relevé postérieur existe et un relevé à solde précède la date, mais
    /// les soldes ne se suivent pas (ou le relevé postérieur n'a pas de solde
    /// d'ouverture) : une ligne a pu être sautée, celle de la date comprise.
    Gap,
    /// Un relevé postérieur existe, mais aucun relevé à solde ne précède la
    /// date : rien n'atteste ce qui s'est passé avant le premier relevé.
    NoPrevious,
    /// Aucun relevé du compte n'atteint la date (`period_to >= date`) : rien
    /// n'est encore importé au-delà.
    NothingAfter,
}

/// Story 39-11c (revue de code P2, M2) — la couverture de `date` par les
/// relevés du compte (voir [`DateCoverage`]). La période d'un relevé importé
/// va de sa première à sa dernière **transaction** : un jour sans mouvement,
/// après la dernière ligne d'un fichier ou entre deux fichiers, n'est couvert
/// par aucun — c'est la continuité des soldes (la règle de
/// [`continuity_gap`]) qui atteste alors qu'aucune ligne n'y manque. Lectures
/// ordinaires, sans verrou.
pub async fn date_coverage(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    date: chrono::NaiveDate,
) -> Result<DateCoverage, DbError> {
    if !overlapping_statements(&mut *conn, company_id, bank_account_id, date, date)
        .await?
        .is_empty()
    {
        return Ok(DateCoverage::Covered);
    }
    // Aucun relevé ne couvre la date : un relevé atteignant la date commence
    // donc après elle. Le premier d'entre eux.
    let next: Option<(chrono::NaiveDate, Option<rust_decimal::Decimal>)> = sqlx::query_as(
        "SELECT period_from, opening_balance FROM bank_imports \
         WHERE company_id = ? AND bank_account_id = ? AND period_from > ? \
         ORDER BY period_from, imported_at, id LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .bind(date)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let Some((next_from, opening)) = next else {
        return Ok(DateCoverage::NothingAfter);
    };
    let Some(opening) = opening else {
        return Ok(DateCoverage::Gap);
    };
    let previous =
        previous_statement_closing(&mut *conn, company_id, bank_account_id, next_from).await?;
    Ok(match previous {
        None => DateCoverage::NoPrevious,
        Some((_, period_to, closing)) if period_to < date && closing == opening => {
            DateCoverage::Covered
        }
        Some(_) => DateCoverage::Gap,
    })
}

/// Issue de [`delete_unreconciled_in_tx`] (Story 27-1, #632).
#[derive(Debug)]
pub enum DeleteBankImportOutcome {
    /// L'import et ses transactions sont supprimés.
    Deleted(DeletedBankImport),
    /// Import inconnu, ou d'une autre société.
    NotFound,
    /// Au moins une transaction est rapprochée : rien n'est supprimé.
    HasReconciled {
        /// Transactions rapprochées au sens de [`is_reconciled`].
        reconciled_count: i64,
        /// Transactions de l'import, comptées sous verrou.
        transaction_count: i64,
    },
}

/// Ce qu'une suppression réussie a retiré, lu sous verrou.
#[derive(Debug)]
pub struct DeletedBankImport {
    /// L'entête tel qu'il était, lu sous verrou.
    pub import: BankImport,
    /// Lignes supprimées (par la cascade), comptées sous verrou.
    pub transaction_count: i64,
    /// Dont rejetées (`auto_match_rejected_at` non nul).
    pub rejected_count: i64,
}

/// **« Rapprochée »** — la définition fermée de la Story 27-1 (AC1) : une
/// transaction bancaire est rapprochée si et seulement si `status <> 'pending'`
/// **ou** `matched_entry_id IS NOT NULL`.
///
/// Elle s'appuie sur l'inventaire clos des écrivains de `bank_transactions` :
/// les huit chemins qui rapprochent — dont le rattachement à un règlement saisi
/// depuis la fiche (Story 29-8), l'acceptation d'une facture fournisseur
/// (Story 30-1b) et le rattachement à une écriture déjà passée (Story v017-3a)
/// — posent les deux colonnes ensemble, le seul
/// qui les retire (`reconciliation_cancel::cancel_in_tx`) les retire ensemble,
/// et le **rejet** (`reject_batch`) ne touche aucune des deux — une transaction
/// rejetée n'est donc **pas** rapprochée —, et l'**annulation du rejet**
/// (`unreject_once`, Story 28-5a) non plus. La disjonction couvre en plus deux
/// états qu'aucun chemin vivant ne produit (`reconciled` sans lien, `pending`
/// avec lien).
///
/// ⚠️ **Écrite deux fois, et seulement deux** : ici, et côté écran dans
/// `frontend/src/lib/features/bank-import/bank-import-deletion.ts`
/// (`isReconciled`). L'écran n'est qu'une commodité : le serveur seul décide.
///
/// **Appelée** par trois chemins du serveur : la suppression d'import
/// ([`delete_unreconciled_in_tx`]) ; depuis la Story 27-4 (C-27-4-19), la
/// classification des lots de réconciliation (`classify_batch_transaction`,
/// `kesh-api/src/routes/reconciliation.rs`), qui refuse une transaction
/// rapprochée en `RECONCILIATION_ALREADY_RECONCILED` sans écrire de second test
/// de statut ; et, depuis la Story 28-5a (#526), le classement de l'annulation
/// d'un rejet (`classify_unreject`, même fichier), qui refuse une transaction
/// rapprochée — même marquée — en `RECONCILIATION_TRANSACTION_NOT_REJECTED`.
pub fn is_reconciled(status: &str, matched_entry_id: Option<i64>) -> bool {
    status != "pending" || matched_entry_id.is_some()
}

/// Étape 2 de [`delete_unreconciled_in_tx`] : les transactions d'un import,
/// sous verrou, par identifiant croissant (paramètres : `company_id`,
/// `import_id`).
///
/// Le `FORCE INDEX (idx_bank_transactions_import)` est mesuré, non décoratif
/// (choix C-27-1-21) : sans lui, MariaDB 10.11 choisit `type=index` sur
/// `PRIMARY` dès que l'import porte la majorité des lignes de la société, et la
/// lecture verrouillante pose alors ses verrous sur **toutes** les lignes
/// examinées — rapprochements et acceptations des autres imports attendraient
/// la fin de la suppression. Exposée pour que le test
/// `lock_query_uses_the_import_index` (`tests/bank_import_delete.rs`) exécute
/// `EXPLAIN` sur **ce** texte, et non sur une copie qui pourrait diverger.
#[doc(hidden)]
pub const LOCK_IMPORT_TRANSACTIONS_SQL: &str = "SELECT id, status, matched_entry_id, auto_match_rejected_at \
     FROM bank_transactions FORCE INDEX (idx_bank_transactions_import) \
     WHERE company_id = ? AND import_id = ? ORDER BY id FOR UPDATE";

/// Supprime l'import `import_id` de la société `company_id` **avec toutes ses
/// transactions**, à condition qu'**aucune** ne soit rapprochée (au sens de
/// [`is_reconciled`]) — Story 27-1, #632. Un import sans transaction est donc
/// toujours supprimable.
///
/// **Ne commit pas** (comme [`create_with_transactions`]) : l'appelant y ajoute
/// la trace d'audit `bank_import.deleted` et conclut. Sur `NotFound` et
/// `HasReconciled`, rien n'a été écrit ; l'appelant doit `rollback` sans
/// tarder, la transaction tenant l'entête et les lignes sous `FOR UPDATE`.
///
/// # Ordre des verrous, et pourquoi
///
/// Aucune lecture ordinaire avant le premier verrou (règle de la 15-8a : elle
/// ouvrirait la vue cohérente avant l'attente, et la suite ne verrait pas le
/// commit d'une acceptation concurrente) :
///
/// 1. l'entête, `FOR UPDATE` (scopé société) — absent ⇒ `NotFound` ;
/// 2. les transactions de l'import, `FOR UPDATE`, **par identifiant
///    croissant**, par l'index `idx_bank_transactions_import` (sous
///    REPEATABLE READ, un plan par l'index `company_id` verrouillerait toutes
///    les lignes de la société examinées). Une lecture **verrouillante** lit la
///    version validée la plus récente : si une acceptation a écrit avant, on
///    attend son commit puis on la voit rapprochée ;
/// 3. le comptage des rapprochées se fait **sur ce résultat**, pas par une
///    seconde requête — > 0 ⇒ `HasReconciled`, sans rien écrire ;
/// 4. `DELETE` de l'entête (`rows_affected() != 1` ⇒ `NotFound`) ; les
///    transactions partent par `fk_bank_transactions_import … ON DELETE
///    CASCADE`, sans `DELETE` explicite ;
/// 5. revérification **verrouillante** du compte clos
///    (`bank_accounts::recheck_open_locked_in_tx`, Story 29-4b, #651), en
///    dernière acquisition de verrou — la vue, elle, est née à la garde non
///    verrouillante de la 28-4, entre les étapes 3 et 4.
///
/// Le verrou de l'entête n'est pas nécessaire à la correction (le contrôle de
/// `rows_affected()` suffit contre une seconde suppression) : il fixe l'ordre
/// import → transactions et réduit la fréquence des interblocages. Un
/// interblocage (1213) reste possible contre un lot d'acceptation, qui
/// verrouille ses transactions dans l'ordre des propositions : `map_db_error`
/// le garde en `DbError::Sqlx`, que reconnaît `crate::retry::is_deadlock_error`,
/// et la route le rejoue. Le lot de rejet, lui, verrouille par identifiant
/// croissant (Story 27-1, AC4-bis) : pas de cycle avec lui.
///
/// Conséquence connue, sans cycle : quand l'import supprimé est le plus récent
/// de l'installation, le verrou de trou de l'étape 2 sur `import_id` va
/// jusqu'au supremum d'un index non scopé par société — toute création
/// d'import, toutes sociétés confondues, attend alors la fin de la suppression.
///
/// Ce raisonnement sur les lectures verrouillantes vaut sous **MariaDB 10.11**
/// (`docker-compose.yml`, CI). Avec `innodb_snapshot_isolation` (actif par
/// défaut depuis 11.6), une lecture verrouillante qui rencontre une version
/// postérieure à une vue ouverte rend `ER_CHECKREAD` (1020). Les étapes 1 et 2
/// n'y sont pas exposées (aucune vue n'est ouverte avant elles) ; la
/// revérification de l'étape 5, si : elle s'exécute **vue ouverte** (la garde
/// de la 28-4 l'a fait naître), et tout commit sur la ligne du compte depuis —
/// la clôture, course même qu'elle traite, mais aussi un `PATCH`, un `PUT`,
/// une bascule du principal ou une réouverture — lui ferait rendre `1020`, que
/// `map_db_error` ne traduit pas et qu'aucun rejeu ne reprend (`500`, rien
/// d'écrit). Sans effet sous 10.11. Non épinglé : porté par #669 (voir
/// `bank_accounts::recheck_open_locked_in_tx`, § *Angle mort*).
///
/// # Angles morts assumés
///
/// - Un import créé pendant la suppression n'est pas concerné (autre
///   identifiant) ; deux imports du même fichier se suppriment un par un.
/// - Un lot d'acceptation ou de rejet préparé avant la suppression : depuis la
///   Story 27-4 (#634), la transaction supprimée sort **par proposition** dans
///   `failed[]` (`BANK_TRANSACTION_NOT_FOUND`, ou, pour une suppression entre
///   la relecture et l'écriture d'une acceptation, `RECONCILIATION_ALREADY_RECONCILED`
///   avec `details.reason = "race_during_update"` ; `RECONCILIATION_TRANSACTION_NOT_PENDING`
///   pour une proposition ventilée ou règle) ; les autres propositions du lot
///   sont traitées.
/// - Une création concurrente du même compte juge sa détection de doublons sur
///   une vue fixée avant la suppression : elle peut ignorer des lignes qui
///   n'existent plus. Fenêtre de quelques millisecondes, non fermée.
/// - La restauration supprime les lignes de `bank_transactions` puis celles de
///   `bank_imports` (`backup.rs`, boucle sur `TABLES_TO_TRUNCATE`), la
///   suppression verrouille l'entête puis les lignes : un interblocage est
///   possible, rejoué côté suppression par `retry_app_on_deadlock`. La
///   restauration n'étant exclusive que des autres imports (Story 15-12b), une
///   suppression concurrente d'une restauration n'est pas gardée au-delà.
/// - L'export global CSV et la sauvegarde d'installation lisent toutes leurs
///   tables dans un instantané commun (Stories 28-3 et 110-5, #465) : ils
///   montrent la base d'avant la suppression, ou d'après, jamais un mélange
///   (ni transaction orpheline, ni import privé de ses transactions).
pub async fn delete_unreconciled_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    import_id: i64,
) -> Result<DeleteBankImportOutcome, DbError> {
    // Étape 1 — l'entête, sous verrou : première instruction de la transaction.
    let import = sqlx::query_as::<_, BankImport>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM bank_imports WHERE id = ? AND company_id = ? FOR UPDATE"
    )))
    .bind(import_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let Some(import) = import else {
        return Ok(DeleteBankImportOutcome::NotFound);
    };

    // Étape 2 — les transactions, sous verrou, par identifiant croissant.
    let rows: Vec<(i64, String, Option<i64>, Option<NaiveDateTime>)> =
        sqlx::query_as(LOCK_IMPORT_TRANSACTIONS_SQL)
            .bind(company_id)
            .bind(import_id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;

    // Étape 3 — comptage sur le résultat de la lecture verrouillante.
    let transaction_count = rows.len() as i64;
    let reconciled_count = rows
        .iter()
        .filter(|(_, status, matched, _)| is_reconciled(status, *matched))
        .count() as i64;
    if reconciled_count > 0 {
        return Ok(DeleteBankImportOutcome::HasReconciled {
            reconciled_count,
            transaction_count,
        });
    }
    let rejected_count = rows
        .iter()
        .filter(|(_, _, _, rejected)| rejected.is_some())
        .count() as i64;

    // Story 28-4a (#642, W24, C-28-4-24) — compte clos : lecture non
    // verrouillante APRÈS le comptage de l'étape 3 (le refus du sol
    // `HasReconciled` passe avant) et AVANT le `DELETE` : entre l'étape 2,
    // dernier verrou avant la première écriture, et ici, il n'y a que le
    // comptage en mémoire. Position imposée par « aucune lecture ordinaire
    // avant le premier verrou » (ci-dessus) et la règle de placement de
    // `bank_accounts::ensure_open_in_tx`. Revérifiée sous verrou après le
    // `DELETE` (Story 29-4b, #651).
    super::bank_accounts::ensure_open_in_tx(tx, company_id, import.bank_account_id).await?;

    // Étape 4 — l'entête ; les transactions suivent par la cascade.
    let deleted = sqlx::query("DELETE FROM bank_imports WHERE id = ? AND company_id = ?")
        .bind(import_id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    if deleted.rows_affected() != 1 {
        return Ok(DeleteBankImportOutcome::NotFound);
    }

    // Étape 5 — Story 29-4b (#651, W24, AC6) : revérification VERROUILLANTE du
    // compte clos (`closed_on` seul, jamais `archived`), en DERNIÈRE acquisition
    // de verrou — après le `DELETE`, l'audit étant écrit par la route. Elle ne
    // mord que sur un import **vide** : un import qui porte des transactions les
    // a `pending` (aucune n'est rapprochée, étape 3), et la clôture refuse tant
    // que la suppression n'est pas commitée. Angle mort `innodb_snapshot_isolation`
    // (MariaDB ≥ 11.6, #669) et détail : voir
    // `bank_accounts::recheck_open_locked_in_tx`.
    super::bank_accounts::recheck_open_locked_in_tx(tx, company_id, import.bank_account_id).await?;

    Ok(DeleteBankImportOutcome::Deleted(DeletedBankImport {
        import,
        transaction_count,
        rejected_count,
    }))
}
