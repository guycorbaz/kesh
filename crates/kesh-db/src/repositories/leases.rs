//! Dépôt de la fiche de bail (Story 80-1a, #223).
//!
//! Patron de l'article (`products.rs`) : verrou optimiste `version`, audit
//! atomique dans la transaction, archivage, liste paginée — **sauf** son acteur
//! d'audit : chaque écriture prend un [`Acteur`] (une clé d'API agit en son
//! nom, `actor_type='api_key'`), jamais un `user_id` nu.
//!
//! Différences avec l'article :
//! - l'historique du loyer (`lease_rents`) s'écrit avec la fiche : le `PUT`
//!   remplace la liste entière (suppression puis insertion), sous le même
//!   verrou optimiste (F4) ;
//! - une fiche archivée se **réactive** (F11) ;
//! - le compte du loyer se contrôle **dans la transaction**, par la garde du
//!   compte de produit de l'article ([`guard_rent_account_in_tx`]), avec son
//!   ordre de verrous.

use sqlx::mysql::MySqlPool;
use sqlx::{MySql, QueryBuilder, Transaction};

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::lease::{Lease, LeaseFields, LeaseRent, LeaseWithRents, NewLease};
use crate::errors::{
    DbError, LeaseAccountReason, LeaseRefusal, RevenueAccountRejection, map_db_error,
    revenue_account_rejection,
};
use crate::repositories::accounts::{self, DesignationRefusal};
use crate::repositories::audit_log;
use crate::util::search::escape_like;

/// Colonnes de `leases`, préfixées par l'alias `l` (toutes les lectures
/// écrivent `FROM leases l`). Aucun `SELECT *`.
const COLUMNS: &str = "l.id, l.company_id, l.contact_id, l.object_label, l.object_address, \
    l.start_date, l.fixed_term, l.end_date, l.due_terms, l.notice_months, l.termination_terms, \
    l.reference_rate, l.cpi_at_signature, l.last_adjustment_date, l.deposit_held, \
    l.deposit_amount, l.deposit_bank, l.deposit_date, l.remark, l.rent_account_id, l.vat_code_id, \
    l.active, l.version, l.created_at, l.updated_at";

/// Colonnes de `lease_rents`, préfixées par l'alias `r`.
const RENT_COLUMNS: &str = "r.id, r.lease_id, r.valid_from, r.rent_amount, r.created_at";

/// Une ligne lue : la fiche, le nom de son locataire, le code court de son
/// code TVA et le code par défaut de son compte du loyer.
#[derive(sqlx::FromRow)]
struct LeaseRow {
    #[sqlx(flatten)]
    lease: Lease,
    contact_name: String,
    vat_code: Option<String>,
    rent_account_default_vat_code_id: Option<i64>,
}

/// Les colonnes lues à côté de la fiche. Le code court et le code par défaut
/// du compte du loyer viennent de sous-requêtes scalaires, non de jointures :
/// une lecture `FOR UPDATE` de la fiche ne verrouille ni la ligne de
/// `vat_codes` ni celle du compte (un verrou de lecture de la requête externe
/// ne s'étend pas à une sous-requête).
const JOINED_COLUMNS: &str = "c.name AS contact_name, \
    (SELECT v.code FROM vat_codes v WHERE v.id = l.vat_code_id) AS vat_code, \
    (SELECT a.default_vat_code_id FROM accounts a WHERE a.id = l.rent_account_id) \
        AS rent_account_default_vat_code_id";
const JOINS: &str = "JOIN contacts c ON c.id = l.contact_id";

/// Snapshot JSON d'une fiche **et** de ses lignes pour l'audit (montants en
/// chaînes décimales).
fn snapshot_json(l: &LeaseWithRents) -> serde_json::Value {
    let rents: Vec<serde_json::Value> = l
        .rents
        .iter()
        .map(|r| {
            serde_json::json!({
                "validFrom": r.valid_from,
                "rentAmount": r.rent_amount.to_string(),
            })
        })
        .collect();
    let f = &l.lease;
    serde_json::json!({
        "id": f.id,
        "companyId": f.company_id,
        "contactId": f.contact_id,
        "contactName": l.contact_name,
        "objectLabel": f.object_label,
        "objectAddress": f.object_address,
        "startDate": f.start_date,
        "fixedTerm": f.fixed_term,
        "endDate": f.end_date,
        "dueTerms": f.due_terms,
        "noticeMonths": f.notice_months,
        "terminationTerms": f.termination_terms,
        "referenceRate": f.reference_rate.map(|d| d.to_string()),
        "cpiAtSignature": f.cpi_at_signature,
        "lastAdjustmentDate": f.last_adjustment_date,
        "depositHeld": f.deposit_held,
        "depositAmount": f.deposit_amount.map(|d| d.to_string()),
        "depositBank": f.deposit_bank,
        "depositDate": f.deposit_date,
        "remark": f.remark,
        "rentAccountId": f.rent_account_id,
        "vatCodeId": f.vat_code_id,
        "vatCode": l.vat_code,
        "active": f.active,
        "version": f.version,
        "rents": rents,
    })
}

/// Le compte du loyer, jugé dans la transaction de l'appelant, par **la garde
/// du compte de produit de l'article, telle quelle** (Story 80-1a, F5, AC-8) —
/// rend la cause du refus, ou `None`.
///
/// **Ordre des verrous, celui de l'article** (`products::guard_revenue_account_in_tx`) :
///
/// 1. `companies` en partage ([`accounts::lock_company_currency_in_tx`]) ;
/// 2. le compte en partage : ses critères (`active`, `account_type`,
///    `postable`) relus `LOCK IN SHARE MODE`
///    ([`accounts::revenue_criteria_in_share_mode`] — **ajout** à l'article,
///    qui les juge sans verrou à sa route ; une lecture simple ouvrirait
///    l'instantané avant l'attente et rouvrirait la course), jugés par
///    [`revenue_account_rejection`] sans exemption (`is_default = false`) ;
///    puis [`accounts::designation_refusal_in_tx`] (`default_revenue = true`) :
///    devise relue en partage, désignations de change par des recherches
///    verrouillantes ;
/// 3. **puis** la ligne de la fiche (chez l'appelant : `update`) ;
/// 4. **puis** `lease_rents`.
///
/// *Pourquoi* : les gardes du plan comptable (F18 : regroupement, devise,
/// compte de gains ou de pertes de change) tiennent `companies` ou le compte
/// avant de lire `leases` en partage ; prendre `companies` puis le compte avant
/// la fiche ferme la course et l'interblocage.
///
/// Le contrôle de devise des pièces (`refuse_foreign_currency_accounts_in_tx`,
/// sans verrou ni désignation de change) n'est **pas** employé.
async fn guard_rent_account_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    account_id: i64,
) -> Result<Option<LeaseAccountReason>, DbError> {
    let state =
        accounts::lock_company_currency_in_tx(tx, company_id, accounts::CompanyLock::Share).await?;
    let Some((active, account_type, postable)) =
        accounts::revenue_criteria_in_share_mode(tx, company_id, account_id).await?
    else {
        return Ok(Some(LeaseAccountReason::Rejection(
            RevenueAccountRejection::UnknownOrCrossCompany,
        )));
    };
    if let Some(rejection) = revenue_account_rejection(active, account_type, postable, false) {
        return Ok(Some(LeaseAccountReason::Rejection(rejection)));
    }
    Ok(
        match accounts::designation_refusal_in_tx(tx, company_id, &state, account_id, true).await? {
            None => None,
            Some(DesignationRefusal::ForeignCurrency { .. }) => {
                Some(LeaseAccountReason::ForeignCurrency)
            }
            Some(DesignationRefusal::FxDifference(hit)) => Some(LeaseAccountReason::FxDifference {
                designation: hit.designation,
                holder: hit.holder,
            }),
        },
    )
}

/// Lit une fiche, ses lignes et le nom du locataire dans la transaction,
/// scopée société ; `for_update` verrouille la ligne de la fiche.
async fn read_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    for_update: bool,
) -> Result<Option<LeaseWithRents>, DbError> {
    let sql = format!(
        "SELECT {COLUMNS}, {JOINED_COLUMNS} FROM leases l {JOINS} \
         WHERE l.id = ? AND l.company_id = ?{}",
        if for_update { " FOR UPDATE" } else { "" }
    );
    let Some(row) = sqlx::query_as::<_, LeaseRow>(&sql)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
    else {
        return Ok(None);
    };
    let rents = sqlx::query_as::<_, LeaseRent>(&format!(
        "SELECT {RENT_COLUMNS} FROM lease_rents r WHERE r.lease_id = ? ORDER BY r.valid_from"
    ))
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(Some(LeaseWithRents {
        lease: row.lease,
        contact_name: row.contact_name,
        vat_code: row.vat_code,
        rent_account_default_vat_code_id: row.rent_account_default_vat_code_id,
        rents,
    }))
}

/// Insère les lignes de l'historique ; la contrainte
/// `uq_lease_rents_lease_date` se traduit en [`LeaseRefusal::RentDateDuplicate`].
async fn insert_rents_in_tx(
    tx: &mut Transaction<'_, MySql>,
    lease_id: i64,
    fields: &LeaseFields,
) -> Result<(), DbError> {
    for r in &fields.rents {
        sqlx::query("INSERT INTO lease_rents (lease_id, valid_from, rent_amount) VALUES (?, ?, ?)")
            .bind(lease_id)
            .bind(r.valid_from)
            .bind(r.rent_amount)
            .execute(&mut **tx)
            .await
            .map_err(|e| match map_db_error(e) {
                DbError::UniqueConstraintViolation(msg)
                    if msg.contains("uq_lease_rents_lease_date") =>
                {
                    DbError::Lease(LeaseRefusal::RentDateDuplicate)
                }
                other => other,
            })?;
    }
    Ok(())
}

/// Écrit une entrée d'audit dans la transaction ; l'annule sur erreur.
async fn audit_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acteur: Acteur,
    action: &str,
    lease_id: i64,
    details: serde_json::Value,
) -> Result<(), DbError> {
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(acteur, action, "lease", lease_id, Some(details)),
    )
    .await
    .map(|_| ())
}

/// Crée une fiche et ses lignes, en une transaction, avec l'audit
/// `lease.created` (snapshot de la fiche et des lignes).
///
/// Le compte du loyer passe [`guard_rent_account_in_tx`] avant l'`INSERT` :
/// refus → [`LeaseRefusal::AccountInvalid`]. Le locataire et le code TVA se
/// contrôlent à la route, avant la transaction.
pub async fn create(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewLease,
) -> Result<LeaseWithRents, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let f = &new.fields;

    if let Some(reason) =
        guard_rent_account_in_tx(&mut tx, new.company_id, f.rent_account_id).await?
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Lease(LeaseRefusal::AccountInvalid(reason)));
    }

    let result = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, object_label, object_address, start_date, \
         fixed_term, end_date, due_terms, notice_months, termination_terms, reference_rate, \
         cpi_at_signature, last_adjustment_date, deposit_held, deposit_amount, deposit_bank, \
         deposit_date, remark, rent_account_id, vat_code_id) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.contact_id)
    .bind(&f.object_label)
    .bind(&f.object_address)
    .bind(f.start_date)
    .bind(f.fixed_term)
    .bind(f.end_date)
    .bind(&f.due_terms)
    .bind(f.notice_months)
    .bind(&f.termination_terms)
    .bind(f.reference_rate)
    .bind(&f.cpi_at_signature)
    .bind(f.last_adjustment_date)
    .bind(f.deposit_held)
    .bind(f.deposit_amount)
    .bind(&f.deposit_bank)
    .bind(f.deposit_date)
    .bind(&f.remark)
    .bind(f.rent_account_id)
    .bind(f.vat_code_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    let id = i64::try_from(last_id)
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| DbError::Invariant(format!("last_insert_id {last_id} invalide (leases)")))?;

    insert_rents_in_tx(&mut tx, id, f).await?;

    let created = read_in_tx(&mut tx, new.company_id, id, false)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("bail {id} introuvable après INSERT")))?;
    audit_in_tx(
        &mut tx,
        acteur,
        "lease.created",
        id,
        snapshot_json(&created),
    )
    .await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(created)
}

/// Une fiche, scopée par `company_id` (anti-IDOR : celle d'une autre société
/// est introuvable).
pub async fn find_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<LeaseWithRents>, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let found = read_in_tx(&mut tx, company_id, id, false).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(found)
}

/// Paramètres de la liste des fiches.
#[derive(Debug, Clone, Default)]
pub struct LeaseListQuery {
    /// Recherche sur le nom du locataire et l'objet (`LIKE`, motif échappé).
    pub search: Option<String>,
    /// Montrer aussi les fiches archivées.
    pub include_archived: bool,
    pub limit: i64,
    pub offset: i64,
}

/// Une page de fiches.
#[derive(Debug)]
pub struct LeaseListResult {
    pub items: Vec<LeaseWithRents>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

fn push_where<'a>(qb: &mut QueryBuilder<'a, MySql>, company_id: i64, query: &'a LeaseListQuery) {
    qb.push(" WHERE l.company_id = ");
    qb.push_bind(company_id);
    if !query.include_archived {
        qb.push(" AND l.active = TRUE");
    }
    if let Some(search) = query.search.as_deref().map(str::trim)
        && !search.is_empty()
    {
        let pattern = format!("%{}%", escape_like(search));
        qb.push(" AND (c.name LIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR l.object_label LIKE ");
        qb.push_bind(pattern);
        qb.push(")");
    }
}

/// Liste paginée des fiches de la société, triée par nom du locataire puis
/// objet ; les lignes de la page se chargent en **une** requête (pas de N+1).
pub async fn list_by_company(
    pool: &MySqlPool,
    company_id: i64,
    query: LeaseListQuery,
) -> Result<LeaseListResult, DbError> {
    let mut count_qb: QueryBuilder<MySql> =
        QueryBuilder::new("SELECT COUNT(*) FROM leases l JOIN contacts c ON c.id = l.contact_id");
    push_where(&mut count_qb, company_id, &query);
    let total: i64 = count_qb
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    let mut items_qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
        "SELECT {COLUMNS}, {JOINED_COLUMNS} FROM leases l {JOINS}"
    ));
    push_where(&mut items_qb, company_id, &query);
    items_qb.push(" ORDER BY c.name ASC, l.object_label ASC, l.id ASC LIMIT ");
    items_qb.push_bind(query.limit);
    items_qb.push(" OFFSET ");
    items_qb.push_bind(query.offset);
    let rows: Vec<LeaseRow> = items_qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    let mut rents: Vec<LeaseRent> = Vec::new();
    if !rows.is_empty() {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
            "SELECT {RENT_COLUMNS} FROM lease_rents r WHERE r.lease_id IN ("
        ));
        let mut sep = qb.separated(", ");
        for row in &rows {
            sep.push_bind(row.lease.id);
        }
        qb.push(") ORDER BY r.lease_id, r.valid_from");
        rents = qb
            .build_query_as()
            .fetch_all(pool)
            .await
            .map_err(map_db_error)?;
    }

    let items = rows
        .into_iter()
        .map(|row| {
            let lease_rents = rents
                .iter()
                .filter(|r| r.lease_id == row.lease.id)
                .cloned()
                .collect();
            LeaseWithRents {
                lease: row.lease,
                contact_name: row.contact_name,
                vat_code: row.vat_code,
                rent_account_default_vat_code_id: row.rent_account_default_vat_code_id,
                rents: lease_rents,
            }
        })
        .collect();
    Ok(LeaseListResult {
        items,
        total,
        offset: query.offset,
        limit: query.limit,
    })
}

/// `true` si `fields` ne change rien à `before` ; les lignes se comparent
/// **triées par date** (deux corps aux lignes permutées sont identiques).
fn is_no_op_change(before: &LeaseWithRents, contact_id: i64, fields: &LeaseFields) -> bool {
    let b = &before.lease;
    let mut wanted: Vec<_> = fields
        .rents
        .iter()
        .map(|r| (r.valid_from, r.rent_amount))
        .collect();
    wanted.sort();
    let current: Vec<_> = before
        .rents
        .iter()
        .map(|r| (r.valid_from, r.rent_amount))
        .collect();
    b.contact_id == contact_id
        && b.object_label == fields.object_label
        && b.object_address == fields.object_address
        && b.start_date == fields.start_date
        && b.fixed_term == fields.fixed_term
        && b.end_date == fields.end_date
        && b.due_terms == fields.due_terms
        && b.notice_months == fields.notice_months
        && b.termination_terms == fields.termination_terms
        && b.reference_rate == fields.reference_rate
        && b.cpi_at_signature == fields.cpi_at_signature
        && b.last_adjustment_date == fields.last_adjustment_date
        && b.deposit_held == fields.deposit_held
        && b.deposit_amount == fields.deposit_amount
        && b.deposit_bank == fields.deposit_bank
        && b.deposit_date == fields.deposit_date
        && b.remark == fields.remark
        && b.rent_account_id == fields.rent_account_id
        && b.vat_code_id == fields.vat_code_id
        && current == wanted
}

/// Modifie une fiche **active** et remplace son historique entier (F4), sous
/// verrou optimiste ; `version` + 1 et audit `lease.updated` (`{before,
/// after}`). Aucun changement → la fiche telle quelle, ni `version` ni audit.
///
/// Ordre (AC-8, AC-9) : le compte demandé se lit sous verrou **avant** la ligne
/// de la fiche ([`guard_rent_account_in_tx`]) ; puis la fiche (`FOR UPDATE`) :
/// introuvable → `NotFound`, archivée → [`LeaseRefusal::Archived`], `version`
/// périmée → `OptimisticLockConflict` (même pour un corps identique), puis le
/// no-op ; le refus du compte ne s'applique que s'il **change** (F14).
///
/// `contact_id` est le locataire voulu (décision de Guy du 2026-12-05 : il se
/// modifie) ; la route l'a contrôlé s'il change. L'audit `{before, after}`
/// porte l'ancien et le nouveau locataire.
pub async fn update(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    contact_id: i64,
    fields: LeaseFields,
) -> Result<LeaseWithRents, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let account_refusal =
        guard_rent_account_in_tx(&mut tx, company_id, fields.rent_account_id).await?;

    let before = match read_in_tx(&mut tx, company_id, id, true).await? {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(l) if !l.lease.active => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::Lease(LeaseRefusal::Archived));
        }
        Some(l) if l.lease.version != version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(l) => l,
    };

    if is_no_op_change(&before, contact_id, &fields) {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok(before);
    }

    if let Some(reason) = account_refusal
        && fields.rent_account_id != before.lease.rent_account_id
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Lease(LeaseRefusal::AccountInvalid(reason)));
    }

    let f = &fields;
    let rows = sqlx::query(
        "UPDATE leases SET contact_id = ?, object_label = ?, object_address = ?, start_date = ?, fixed_term = ?, \
         end_date = ?, due_terms = ?, notice_months = ?, termination_terms = ?, \
         reference_rate = ?, cpi_at_signature = ?, last_adjustment_date = ?, deposit_held = ?, \
         deposit_amount = ?, deposit_bank = ?, deposit_date = ?, remark = ?, \
         rent_account_id = ?, vat_code_id = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND active = TRUE",
    )
    .bind(contact_id)
    .bind(&f.object_label)
    .bind(&f.object_address)
    .bind(f.start_date)
    .bind(f.fixed_term)
    .bind(f.end_date)
    .bind(&f.due_terms)
    .bind(f.notice_months)
    .bind(&f.termination_terms)
    .bind(f.reference_rate)
    .bind(&f.cpi_at_signature)
    .bind(f.last_adjustment_date)
    .bind(f.deposit_held)
    .bind(f.deposit_amount)
    .bind(&f.deposit_bank)
    .bind(f.deposit_date)
    .bind(&f.remark)
    .bind(f.rent_account_id)
    .bind(f.vat_code_id)
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }

    // Remplacement entier de l'historique (F4).
    sqlx::query("DELETE FROM lease_rents WHERE lease_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
    insert_rents_in_tx(&mut tx, id, f).await?;

    let after = read_in_tx(&mut tx, company_id, id, false)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("bail {id} introuvable après UPDATE")))?;
    audit_in_tx(
        &mut tx,
        acteur,
        "lease.updated",
        id,
        serde_json::json!({ "before": snapshot_json(&before), "after": snapshot_json(&after) }),
    )
    .await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(after)
}

/// Archive (`active = false`) ou réactive (`true`) une fiche, sous verrou
/// optimiste ; `version` + 1 et audit (`lease.archived` / `lease.reactivated`).
async fn set_active(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    active: bool,
) -> Result<LeaseWithRents, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    match read_in_tx(&mut tx, company_id, id, true).await? {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(l) if l.lease.active == active => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::Lease(if active {
                LeaseRefusal::NotArchived
            } else {
                LeaseRefusal::Archived
            }));
        }
        Some(l) if l.lease.version != version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(_) => {}
    }
    let rows = sqlx::query(
        "UPDATE leases SET active = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(active)
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }
    let after = read_in_tx(&mut tx, company_id, id, false)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("bail {id} introuvable après UPDATE")))?;
    let action = if active {
        "lease.reactivated"
    } else {
        "lease.archived"
    };
    audit_in_tx(&mut tx, acteur, action, id, snapshot_json(&after)).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(after)
}

/// Archive une fiche active. Déjà archivée → [`LeaseRefusal::Archived`].
pub async fn archive(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<LeaseWithRents, DbError> {
    set_active(pool, company_id, id, version, acteur, false).await
}

/// Réactive une fiche archivée (F11), sans recontrôler ni le locataire, ni le
/// compte du loyer, ni le code TVA. Active → [`LeaseRefusal::NotArchived`].
pub async fn reactivate(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<LeaseWithRents, DbError> {
    set_active(pool, company_id, id, version, acteur, true).await
}

/// Toutes les fiches de la société, archivées comprises (export de
/// souveraineté), par identifiant.
///
/// Générique sur l'exécuteur : l'export de souveraineté lit sur la connexion de
/// son instantané (`snap.conn()`), comme les autres tables.
pub async fn list_all_by_company<'e, E>(executor: E, company_id: i64) -> Result<Vec<Lease>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, Lease>(&format!(
        "SELECT {COLUMNS} FROM leases l WHERE l.company_id = ? ORDER BY l.id"
    ))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Toutes les lignes d'historique des fiches de la société (export de
/// souveraineté), par fiche puis par date — scopées par jointure sur `leases`.
pub async fn list_all_rents_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<LeaseRent>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, LeaseRent>(&format!(
        "SELECT {RENT_COLUMNS} FROM lease_rents r JOIN leases l ON l.id = r.lease_id \
         WHERE l.company_id = ? ORDER BY r.lease_id, r.valid_from"
    ))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}
