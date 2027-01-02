//! Repository `vat_instalments` — les acomptes du décompte annuel (Story 87-5a,
//! Epic 87).
//!
//! **Multi-tenant** : toutes les fonctions exigent `company_id`. Un acompte
//! d'une autre société est **indiscernable** d'un absent (`None` / `NotFound` ;
//! la route rend `404 VAT_INSTALMENT_NOT_FOUND`).
//!
//! # Place dans l'ordre des verrous (rang 4 bis)
//!
//! L'ordre unique est celui du doc-comment de [`super::vat_returns`] ; la ligne
//! `vat_instalments` y prend le rang **4 bis** (après les versions
//! `vat_returns`). Les gestes de ce module prennent la sentinelle (rang 1)
//! puis la ligne `FOR UPDATE` (rang 4 bis), sans rien entre les deux ; un geste
//! qui tient des versions `vat_returns` ne verrouille **jamais** un acompte : il
//! en lit les totaux **sans verrou** ([`totals_by_year`]).
//!
//! # Inventaire clos des écrivains de la table (AC-14)
//!
//! - [`create_in_tx`] : `INSERT` (route `POST /vat-instalments`) ;
//! - [`update_in_tx`] : `UPDATE` de l'échéance, du montant, de la référence et
//!   de la note, **jamais** de `payment_entry_id` (route `PUT`) ;
//! - [`delete_in_tx`] : `DELETE`, gardé par `payment_entry_id IS NULL` (route
//!   `DELETE`, qui a déjà refusé un acompte payé sous le verrou) ;
//! - [`super::vat_liabilities::mark_paid_in_tx`] et
//!   [`super::vat_liabilities::clear_payment_in_tx`] : `payment_entry_id`, et
//!   eux seuls (acceptation et annulation du rapprochement, Story 104-4) ;
//! - angles morts assumés : l'import d'installation (`backup.rs`, noms de
//!   tables non littéraux) et la remise à zéro (`TABLES_TO_TRUNCATE`), gestes
//!   d'installation qui laissent un état cohérent.
//!
//! Les tests de lecture des sources `vat_payment_inventory.rs` et
//! `vat_returns_ecritures_closes.rs` (kesh-api) rougissent dès qu'un site neuf
//! écrit la table.

use rust_decimal::Decimal;
use sqlx::{Acquire, MySql, MySqlConnection, Transaction};

use crate::entities::vat_instalment::{
    NewVatInstalment, VatInstalmentChanges, VatInstalmentRecord,
};
use crate::errors::{DbError, map_db_error};
use crate::repositories::bank_accounts::acquire_company_sentinel_lock;

/// Les colonnes lues d'un acompte — partagées avec
/// [`super::vat_liabilities`].
pub(crate) const COLONNES: &str = "id, company_id, year, sequence, due_date, amount, \
     rf_reference, payment_entry_id, note, version, created_at, created_by, updated_at";

/// Les acomptes d'une année, par séquence.
pub async fn list_by_year<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<Vec<VatInstalmentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_by_year_on(&mut conn, company_id, year).await
}

/// [`list_by_year`] sur une connexion déjà tenue.
pub async fn list_by_year_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<Vec<VatInstalmentRecord>, DbError> {
    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_instalments WHERE company_id = ? AND year = ? \
         ORDER BY sequence, id"
    )))
    .bind(company_id)
    .bind(year)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Un acompte de la société, ou `None` (absent ou d'une autre société).
pub async fn find_by_id<'a, A>(
    acq: A,
    company_id: i64,
    id: i64,
) -> Result<Option<VatInstalmentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_instalments WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// L'acompte qui occupe `(year, sequence)` dans la société, ou `None` — lu
/// pour les `details` d'un doublon (`existingId`).
pub async fn find_by_slot<'a, A>(
    acq: A,
    company_id: i64,
    year: i16,
    sequence: i8,
) -> Result<Option<VatInstalmentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_instalments \
         WHERE company_id = ? AND year = ? AND sequence = ?"
    )))
    .bind(company_id)
    .bind(year)
    .bind(sequence)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Crée un acompte : sentinelle (rang 1), puis insertion. Un doublon de
/// `(company_id, year, sequence)` rend [`DbError::UniqueConstraintViolation`]
/// (la route le traduit en `409 VAT_INSTALMENT_SEQUENCE_TAKEN`).
pub async fn create_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    new: NewVatInstalment,
    created_by: i64,
) -> Result<VatInstalmentRecord, DbError> {
    acquire_company_sentinel_lock(tx, company_id).await?;
    let r = sqlx::query(
        "INSERT INTO vat_instalments \
         (company_id, year, sequence, due_date, amount, rf_reference, note, created_by) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(new.year)
    .bind(new.sequence)
    .bind(new.due_date)
    .bind(new.amount)
    .bind(new.rf_reference)
    .bind(new.note)
    .bind(created_by)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let id = i64::try_from(r.last_insert_id())
        .map_err(|_| DbError::Invariant("vat_instalments : identifiant hors bornes".into()))?;
    relire_in_tx(tx, company_id, id)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("vat_instalments {id} : absent après insertion")))
}

async fn relire_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<VatInstalmentRecord>, DbError> {
    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_instalments WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Sentinelle (rang 1), puis la ligne `FOR UPDATE` (rang 4 bis) ; `None` pour
/// un acompte absent ou d'une autre société.
pub async fn lock_for_update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<VatInstalmentRecord>, DbError> {
    acquire_company_sentinel_lock(tx, company_id).await?;
    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_instalments WHERE id = ? AND company_id = ? FOR UPDATE"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Aucune ligne touchée par une écriture gardée par `version` : relecture,
/// absente → [`DbError::NotFound`], sinon [`DbError::OptimisticLockConflict`].
async fn aucune_ligne(tx: &mut Transaction<'_, MySql>, company_id: i64, id: i64) -> DbError {
    match relire_in_tx(tx, company_id, id).await {
        Ok(None) => DbError::NotFound,
        Ok(Some(_)) => DbError::OptimisticLockConflict,
        Err(e) => e,
    }
}

/// Modifie un acompte, `version + 1` — **ne nomme jamais `payment_entry_id`**.
/// Version périmée → [`DbError::OptimisticLockConflict`] ; absent ou d'une
/// autre société → [`DbError::NotFound`]. Le refus d'un acompte payé est rendu
/// par la route, sous le verrou de [`lock_for_update_in_tx`].
pub async fn update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    version: i32,
    changes: VatInstalmentChanges,
) -> Result<VatInstalmentRecord, DbError> {
    let r = sqlx::query(
        "UPDATE vat_instalments SET due_date = ?, amount = ?, rf_reference = ?, note = ?, \
         version = version + 1 WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(changes.due_date)
    .bind(changes.amount)
    .bind(changes.rf_reference)
    .bind(changes.note)
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(aucune_ligne(tx, company_id, id).await);
    }
    relire_in_tx(tx, company_id, id)
        .await?
        .ok_or(DbError::NotFound)
}

/// Supprime un acompte **non payé** (`payment_entry_id IS NULL` dans le
/// `WHERE`, seconde garde de l'AC-14). Version périmée ou acompte payé entre
/// temps → [`DbError::OptimisticLockConflict`] ; absent → [`DbError::NotFound`].
pub async fn delete_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    version: i32,
) -> Result<(), DbError> {
    let r = sqlx::query(
        "DELETE FROM vat_instalments \
         WHERE id = ? AND company_id = ? AND version = ? AND payment_entry_id IS NULL",
    )
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(aucune_ligne(tx, company_id, id).await);
    }
    Ok(())
}

/// Les totaux des acomptes d'une année.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TotauxDesAcomptes {
    /// Somme des montants saisis, payés ou non.
    pub invoiced: Decimal,
    /// Somme des montants **payés** des acomptes payés — le montant de leur
    /// écriture de paiement, celui que le grand livre débite au compte de
    /// décompte (C-0-26, qui tranche C-5a-13), non leur montant saisi.
    pub paid: Decimal,
    /// Nombre d'acomptes saisis.
    pub count: i64,
}

impl TotauxDesAcomptes {
    /// Les totaux **dérivés des lignes déjà lues** (revue de code P1, L-8) : une
    /// liste et ses totaux viennent alors du même instantané, jamais d'une
    /// seconde lecture entre laquelle une acceptation se serait intercalée.
    /// `payes` : les montants payés de [`list_by_year_with_paid_on`] ; un
    /// acompte payé compte pour **son montant payé** (C-0-26).
    pub fn des_acomptes(saisis: &[VatInstalmentRecord], payes: &[(i64, Decimal)]) -> Self {
        saisis.iter().fold(Self::default(), |mut t, a| {
            t.invoiced += a.amount;
            if a.payment_entry_id.is_some() {
                // L'écriture de paiement porte toujours ses lignes (au moins
                // deux, équilibrées) : l'absence n'arrive pas ; elle compterait
                // zéro, jamais le montant saisi (C-0-26).
                t.paid += montant_paye(payes, a.id).unwrap_or(Decimal::ZERO);
            }
            t.count += 1;
            t
        })
    }
}

/// Le montant payé d'un acompte dans la liste de [`paid_amounts_by_year_on`].
pub fn montant_paye(payes: &[(i64, Decimal)], id: i64) -> Option<Decimal> {
    payes.iter().find(|(i, _)| *i == id).map(|(_, m)| *m)
}

/// Les acomptes d'une année **et** leurs montants payés, lus dans une même
/// transaction de lecture (un seul instantané InnoDB), sans verrou (règle (i)
/// du rang 4 bis) : la liste et le total payé qui en dérive ne se désaccordent
/// jamais (revue de code P1, L-8).
pub async fn list_by_year_with_paid_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<(Vec<VatInstalmentRecord>, Vec<(i64, Decimal)>), DbError> {
    let mut tx = sqlx::Connection::begin(&mut *conn)
        .await
        .map_err(map_db_error)?;
    let saisis = list_by_year_on(&mut tx, company_id, year).await?;
    let payes = paid_amounts_by_year_on(&mut tx, company_id, year).await?;
    tx.rollback().await.map_err(map_db_error)?;
    Ok((saisis, payes))
}

/// Le montant de l'écriture de paiement de chaque acompte **payé** d'une année
/// (somme des débits de l'écriture posée par le rapprochement — le débit du
/// compte de décompte), par `id` — lecture ordinaire, jamais verrouillante
/// (règle (i) du rang 4 bis). C'est ce montant que le reste à payer impute
/// (C-0-26) ; la notice `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` signale, pour
/// information, qu'il diffère du montant saisi.
pub async fn paid_amounts_by_year_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<Vec<(i64, Decimal)>, DbError> {
    sqlx::query_as::<_, (i64, Decimal)>(
        "SELECT i.id, SUM(l.debit) FROM vat_instalments i \
         JOIN journal_entry_lines l ON l.entry_id = i.payment_entry_id \
         WHERE i.company_id = ? AND i.year = ? GROUP BY i.id ORDER BY i.id",
    )
    .bind(company_id)
    .bind(year)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Les totaux d'une année, en **une** requête — lecture **ordinaire, jamais
/// verrouillante** (règle (i) du rang 4 bis : un geste qui tient des versions
/// `vat_returns` lit les acomptes sans verrou). `0` si l'année n'en a aucun.
pub async fn totals_by_year<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<TotauxDesAcomptes, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    totals_by_year_on(&mut conn, company_id, year).await
}

/// [`totals_by_year`] sur une connexion déjà tenue (une transaction comprise :
/// lecture ordinaire, sans verrou).
pub async fn totals_by_year_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<TotauxDesAcomptes, DbError> {
    // Le total payé est celui des écritures de paiement (C-0-26) : la somme
    // des débits de chaque écriture, par une sous-requête corrélée (une
    // jointure sur les lignes compterait le montant saisi une fois par ligne).
    let (invoiced, paid, count): (Option<Decimal>, Option<Decimal>, i64) = sqlx::query_as(
        "SELECT SUM(t.amount), SUM(t.paye), COUNT(*) FROM ( \
         SELECT i.amount, (SELECT SUM(l.debit) FROM journal_entry_lines l \
         WHERE l.entry_id = i.payment_entry_id) AS paye \
         FROM vat_instalments i WHERE i.company_id = ? AND i.year = ?) t",
    )
    .bind(company_id)
    .bind(year)
    .fetch_one(&mut *conn)
    .await
    .map_err(map_db_error)?;
    Ok(TotauxDesAcomptes {
        invoiced: invoiced.unwrap_or(Decimal::ZERO),
        paid: paid.unwrap_or(Decimal::ZERO),
        count,
    })
}

/// Le total des montants **payés** des acomptes payés d'une année — ceux de
/// leurs écritures de paiement (C-0-26, [`totals_by_year`]).
pub async fn paid_total_by_year<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<Decimal, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    Ok(totals_by_year(acq, company_id, year).await?.paid)
}

/// [`paid_total_by_year`] sur une connexion déjà tenue — lecture ordinaire,
/// jamais verrouillante (règle (i) du rang 4 bis).
pub async fn paid_total_by_year_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<Decimal, DbError> {
    Ok(totals_by_year_on(conn, company_id, year).await?.paid)
}

/// Le total des montants saisis d'une année, payés ou non ([`totals_by_year`]).
pub async fn invoiced_total_by_year<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<Decimal, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    Ok(totals_by_year(acq, company_id, year).await?.invoiced)
}

/// Tous les acomptes de la société (export et sauvegarde), par `id`.
///
/// **Générique sur l'exécuteur** (consigne de l'Epic 110, patron de
/// `accounts::list_by_company_with`) : le pool reste accepté, et l'export
/// global pourra passer la connexion de son instantané.
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<VatInstalmentRecord>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, VatInstalmentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_instalments WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}
