//! Dépôt de la fiche de bail (Story 80-1a, #223).
//!
//! Patron de l'article (`products.rs`) : verrou optimiste `version`, audit
//! atomique dans la transaction, archivage, liste paginée — **sauf** son acteur
//! d'audit : chaque écriture prend un [`Acteur`] (une clé d'API agit en son
//! nom, `actor_type='api_key'`), jamais un `user_id` nu.
//!
//! Différences avec l'article :
//! - l'historique des montants (`lease_amounts`) s'écrit avec la fiche : le `PUT`
//!   remplace la liste entière (suppression puis insertion), sous le même
//!   verrou optimiste (F4) ; les personnes du bail (`lease_parties`, Story 116-3)
//!   de même ;
//! - une fiche archivée se **réactive** (F11) ;
//! - le compte du loyer se contrôle **dans la transaction**, par la garde du
//!   compte de produit de l'article ([`guard_rent_account_in_tx`]), avec son
//!   ordre de verrous.
//!
//! **L'objet du bail** (Story 80-4b). Deux fiches non archivées d'un même objet ne
//! se chevauchent pas ; une fiche archivée compte encore tant qu'elle a une facture
//! de loyer non annulée (Story 80-5a). Le contrôle joue à la création, à chaque modification qui
//! écrit et à la réactivation, sous le verrou de l'objet :
//!
//! - ordre unique des verrous : société, compte du loyer, **objet** (`FOR UPDATE`),
//!   fiche, lignes, personnes (l'insertion prend leurs contacts en partage, par la clé
//!   étrangère) ; l'immeuble ne se verrouille pas ;
//! - l'objet se lit d'abord **sans** verrou (son immeuble porte la société), ce qui
//!   ouvre l'instantané de la transaction ; ses baux se lisent donc sous verrou
//!   ([`refuse_overlap_in_tx`]) : une lecture simple manquerait un bail validé
//!   pendant l'attente du verrou de l'objet.
//!
//! **Interblocages connus**, que les routes rejouent (`kesh_db::retry`) : deux
//! créations sur deux objets encore sans bail tiennent chacune l'intervalle
//! d'index où l'autre insère ; l'archivage, qui ne prend pas l'objet, tient la
//! fiche avant l'index que lit le contrôle.
//!
//! Un autre, que la fiche rejoue mais **non** la suppression d'un brouillon : `delete`
//! tient la facture avant l'entrée d'`uq_invoices_lease_rent`, que les contrôles de la
//! périodicité et du chevauchement lisent dans l'ordre inverse. Si la suppression en est
//! la victime, elle échoue en `500`, sans rien écrire ; le geste se refait.

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_core::leases::periode_de_la_grille;
use sqlx::mysql::MySqlPool;
use sqlx::{MySql, MySqlConnection, QueryBuilder, Transaction};

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::lease::{
    Lease, LeaseAmount, LeaseFields, LeaseParty, LeasePartyRead, LeaseWithAmounts, NewLease,
    NewLeaseParty,
};
use crate::errors::{
    DbError, LeaseAccountReason, LeaseOverlap, LeaseRefusal, RevenueAccountRejection, map_db_error,
    revenue_account_rejection,
};
use crate::repositories::accounts::{self, DesignationRefusal};
use crate::repositories::audit_log;
use crate::repositories::buildings::conclude;
use crate::util::search::escape_like;

/// Colonnes de `leases`, préfixées par l'alias `l` (toutes les lectures
/// écrivent `FROM leases l`). Aucun `SELECT *`.
const COLUMNS: &str = "l.id, l.company_id, l.contact_id, l.unit_id, \
    l.start_date, l.fixed_term, l.end_date, l.due_terms, l.notice_months, l.termination_terms, \
    l.reference_rate, l.cpi_at_signature, l.last_adjustment_date, l.deposit_held, \
    l.deposit_amount, l.deposit_bank, l.deposit_date, l.remark, l.billing_months, \
    l.billing_anchor_month, l.standing_order, l.rent_account_id, l.vat_code_id, \
    l.family_home, l.joint_liability, l.active, l.version, l.created_at, l.updated_at";

/// Colonnes de `lease_amounts`, préfixées par l'alias `r`.
const AMOUNT_COLUMNS: &str = "r.id, r.lease_id, r.valid_from, r.rent_amount, r.charges_regime, \
    r.charges_amount, r.created_at";

/// Une ligne lue : la fiche et [`JOINED_COLUMNS`].
#[derive(sqlx::FromRow)]
struct LeaseRow {
    #[sqlx(flatten)]
    lease: Lease,
    contact_name: String,
    unit_label: String,
    building_id: i64,
    building_name: String,
    building_address: Option<String>,
    vat_code: Option<String>,
    rent_account_default_vat_code_id: Option<i64>,
}

impl LeaseRow {
    fn with_amounts(
        self,
        amounts: Vec<LeaseAmount>,
        parties: Option<Vec<LeasePartyRead>>,
    ) -> LeaseWithAmounts {
        LeaseWithAmounts {
            lease: self.lease,
            contact_name: self.contact_name,
            unit_label: self.unit_label,
            building_id: self.building_id,
            building_name: self.building_name,
            building_address: self.building_address,
            vat_code: self.vat_code,
            rent_account_default_vat_code_id: self.rent_account_default_vat_code_id,
            amounts,
            parties,
        }
    }
}

/// Les colonnes lues à côté de la fiche. L'objet et son immeuble, le code court et
/// le code par défaut du compte du loyer viennent de sous-requêtes scalaires, non
/// de jointures : une lecture `FOR UPDATE` de la fiche ne verrouille aucune de ces
/// lignes (un verrou de lecture de la requête externe
/// ne s'étend pas à une sous-requête).
const JOINED_COLUMNS: &str = "c.name AS contact_name, \
    (SELECT u.label FROM building_units u WHERE u.id = l.unit_id) AS unit_label, \
    (SELECT u.building_id FROM building_units u WHERE u.id = l.unit_id) AS building_id, \
    (SELECT b.name FROM building_units u JOIN buildings b ON b.id = u.building_id \
        WHERE u.id = l.unit_id) AS building_name, \
    (SELECT b.address FROM building_units u JOIN buildings b ON b.id = u.building_id \
        WHERE u.id = l.unit_id) AS building_address, \
    (SELECT v.code FROM vat_codes v WHERE v.id = l.vat_code_id) AS vat_code, \
    (SELECT a.default_vat_code_id FROM accounts a WHERE a.id = l.rent_account_id) \
        AS rent_account_default_vat_code_id";
const JOINS: &str = "JOIN contacts c ON c.id = l.contact_id";
/// Les jointures de la **liste** et de son compte, qui ne verrouillent rien :
/// elles trient et cherchent aussi par immeuble et par objet.
const LIST_JOINS: &str = "JOIN contacts c ON c.id = l.contact_id \
    JOIN building_units lu ON lu.id = l.unit_id JOIN buildings lb ON lb.id = lu.building_id";

/// Snapshot JSON d'une fiche, de ses lignes **et** de ses personnes pour l'audit
/// (montants en chaînes décimales).
fn snapshot_json(l: &LeaseWithAmounts) -> serde_json::Value {
    let amounts: Vec<serde_json::Value> = l
        .amounts
        .iter()
        .map(|r| {
            serde_json::json!({
                "validFrom": r.valid_from,
                "rentAmount": r.rent_amount.to_string(),
                "chargesRegime": r.charges_regime,
                "chargesAmount": r.charges_amount.map(|d| d.to_string()),
            })
        })
        .collect();
    let parties: Option<Vec<serde_json::Value>> = l.parties.as_ref().map(|parties| {
        parties
            .iter()
            .map(|p| {
                serde_json::json!({
                    "contactId": p.contact_id,
                    "contactName": p.contact_name,
                    "role": p.role.as_str(),
                })
            })
            .collect()
    });
    let f = &l.lease;
    serde_json::json!({
        "id": f.id,
        "companyId": f.company_id,
        "contactId": f.contact_id,
        "contactName": l.contact_name,
        "unitId": f.unit_id,
        "unitLabel": l.unit_label,
        "buildingId": l.building_id,
        "buildingName": l.building_name,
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
        "billingMonths": f.billing_months,
        "billingAnchorMonth": f.billing_anchor_month,
        "standingOrder": f.standing_order,
        "rentAccountId": f.rent_account_id,
        "vatCodeId": f.vat_code_id,
        "vatCode": l.vat_code,
        "familyHome": f.family_home,
        "jointLiability": f.joint_liability,
        "parties": parties,
        "active": f.active,
        "version": f.version,
        "amounts": amounts,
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
/// 3. **puis** l'objet, la ligne de la fiche et `lease_amounts`, chez l'appelant
///    (en-tête du module).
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

/// Lit une fiche, ses lignes, ses personnes et le nom du locataire dans la transaction,
/// scopée société ; `for_update` verrouille la ligne de la fiche.
async fn read_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    for_update: bool,
) -> Result<Option<LeaseWithAmounts>, DbError> {
    let sql = format!(
        "SELECT {COLUMNS}, {JOINED_COLUMNS} FROM leases l {JOINS} \
         WHERE l.id = ? AND l.company_id = ?{}",
        if for_update { " FOR UPDATE" } else { "" }
    );
    let Some(row) = sqlx::query_as::<_, LeaseRow>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
    else {
        return Ok(None);
    };
    let amounts = sqlx::query_as::<_, LeaseAmount>(sqlx::AssertSqlSafe(format!(
        "SELECT {AMOUNT_COLUMNS} FROM lease_amounts r WHERE r.lease_id = ? ORDER BY r.valid_from"
    )))
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let parties = sqlx::query_as::<_, LeasePartyRead>(
        "SELECT p.contact_id, p.role, c.name AS contact_name, c.active AS contact_active \
         FROM lease_parties p JOIN contacts c ON c.id = p.contact_id \
         WHERE p.lease_id = ? ORDER BY p.id",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(Some(row.with_amounts(amounts, Some(parties))))
}

/// Insère les personnes du bail (Story 116-3). Une contrainte heurtée par une course
/// se traduit dans le refus que la route rend d'ordinaire, avec le rang de la
/// personne : doublon ([`LeaseRefusal::PartyDuplicate`]) ou contact disparu
/// ([`LeaseRefusal::PartyInvalid`]).
async fn insert_parties_in_tx(
    tx: &mut Transaction<'_, MySql>,
    lease_id: i64,
    parties: &[NewLeaseParty],
) -> Result<(), DbError> {
    for (index, p) in parties.iter().enumerate() {
        sqlx::query("INSERT INTO lease_parties (lease_id, contact_id, role) VALUES (?, ?, ?)")
            .bind(lease_id)
            .bind(p.contact_id)
            .bind(p.role)
            .execute(&mut **tx)
            .await
            .map_err(|e| match map_db_error(e) {
                DbError::UniqueConstraintViolation(msg)
                    if msg.contains("uq_lease_parties_lease_contact") =>
                {
                    DbError::Lease(LeaseRefusal::PartyDuplicate { index })
                }
                DbError::ForeignKeyViolation(msg) if msg.contains("fk_lease_parties_contact") => {
                    DbError::Lease(LeaseRefusal::PartyInvalid { index })
                }
                other => other,
            })?;
    }
    Ok(())
}

/// Insère les lignes de l'historique ; la contrainte
/// `uq_lease_amounts_lease_date` se traduit en [`LeaseRefusal::RentDateDuplicate`].
async fn insert_amounts_in_tx(
    tx: &mut Transaction<'_, MySql>,
    lease_id: i64,
    fields: &LeaseFields,
) -> Result<(), DbError> {
    for r in &fields.amounts {
        sqlx::query(
            "INSERT INTO lease_amounts \
             (lease_id, valid_from, rent_amount, charges_regime, charges_amount) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(lease_id)
        .bind(r.valid_from)
        .bind(r.rent_amount)
        .bind(r.charges_regime.as_str())
        .bind(r.charges_amount)
        .execute(&mut **tx)
        .await
        .map_err(|e| match map_db_error(e) {
            DbError::UniqueConstraintViolation(msg)
                if msg.contains("uq_lease_amounts_lease_date") =>
            {
                DbError::Lease(LeaseRefusal::RentDateDuplicate)
            }
            other => other,
        })?;
    }
    Ok(())
}

/// L'objet d'un bail, sa **seule** ligne verrouillée `FOR UPDATE` : rend `true` si
/// lui et son immeuble sont actifs, `None` s'il n'existe pas dans la société, ou
/// n'existe plus après l'attente du verrou.
///
/// La société et l'état de l'immeuble se lisent avant, sans verrou : un archivage
/// de l'immeuble au même instant peut passer entre les deux, course bénigne (un
/// immeuble loué s'archive).
async fn lock_unit_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    unit_id: i64,
) -> Result<Option<bool>, DbError> {
    let building_active: Option<bool> = sqlx::query_scalar(
        "SELECT b.active FROM building_units u JOIN buildings b ON b.id = u.building_id \
         WHERE u.id = ? AND b.company_id = ?",
    )
    .bind(unit_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let Some(building_active) = building_active else {
        return Ok(None);
    };
    let unit_active: Option<bool> =
        sqlx::query_scalar("SELECT u.active FROM building_units u WHERE u.id = ? FOR UPDATE")
            .bind(unit_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
    Ok(unit_active.map(|active| active && building_active))
}

/// Verrouille l'objet d'une fiche qui existe, avant la fiche elle-même
/// ([`lock_unit_in_tx`]). L'objet d'une fiche ne change pas et ne s'efface pas : sa
/// lecture sans verrou est stable.
async fn lock_unit_of_lease_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lease_id: i64,
) -> Result<bool, DbError> {
    let unit_id: i64 =
        sqlx::query_scalar("SELECT l.unit_id FROM leases l WHERE l.id = ? AND l.company_id = ?")
            .bind(lease_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?
            .ok_or(DbError::NotFound)?;
    lock_unit_in_tx(tx, company_id, unit_id)
        .await?
        .ok_or_else(|| {
            DbError::Invariant(format!("objet {unit_id} du bail {lease_id} introuvable"))
        })
}

/// Refuse, sous le verrou de l'objet, une fiche du `start` au `end` (`None` : sans
/// fin) si une autre fiche de l'objet en partage un jour, bornes comprises ; le
/// refus nomme la première par date d'entrée.
///
/// Compte une fiche non archivée, et une fiche **archivée** qui a une facture de
/// loyer non annulée, brouillon compris (Story 80-5a) : la refaire facturerait deux
/// fois le même loyer.
///
/// Lectures **verrouillantes** : voir l'en-tête du module. Les factures d'une fiche
/// archivée se lisent après les baux de l'objet ; une lecture simple manquerait un
/// brouillon validé en base pendant l'attente du verrou. Le nom du locataire se lit
/// sous verrou aussi, un locataire créé après l'instantané restant sinon invisible.
async fn refuse_overlap_in_tx(
    tx: &mut Transaction<'_, MySql>,
    unit_id: i64,
    start: NaiveDate,
    end: Option<NaiveDate>,
    except_lease: Option<i64>,
) -> Result<(), DbError> {
    type Voisin = (i64, i64, NaiveDate, Option<NaiveDate>, bool);
    let voisins: Vec<Voisin> = sqlx::query_as(
        "SELECT id, contact_id, start_date, end_date, active \
         FROM leases FORCE INDEX (idx_leases_unit) \
         WHERE unit_id = ? AND NOT (id <=> ?) \
         AND (? IS NULL OR start_date <= ?) AND (end_date IS NULL OR end_date >= ?) \
         ORDER BY start_date, id LOCK IN SHARE MODE",
    )
    .bind(unit_id)
    .bind(except_lease)
    .bind(end)
    .bind(end)
    .bind(start)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    for (lease_id, contact_id, start_date, end_date, active) in voisins {
        let archived_invoice_id = if active {
            None
        } else {
            let facture: Option<i64> = sqlx::query_scalar(
                "SELECT id FROM invoices FORCE INDEX (uq_invoices_lease_rent) \
                 WHERE lease_id = ? AND lease_kind = 'rent' AND status <> 'cancelled' \
                 ORDER BY lease_period_start, id LIMIT 1 LOCK IN SHARE MODE",
            )
            .bind(lease_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
            if facture.is_none() {
                continue;
            }
            facture
        };
        let tenant_name =
            sqlx::query_scalar("SELECT name FROM contacts WHERE id = ? LOCK IN SHARE MODE")
                .bind(contact_id)
                .fetch_one(&mut **tx)
                .await
                .map_err(map_db_error)?;
        return Err(DbError::Lease(LeaseRefusal::UnitOverlap(Box::new(
            LeaseOverlap {
                lease_id,
                tenant_name,
                start_date,
                end_date,
                archived_invoice_id,
            },
        ))));
    }
    Ok(())
}

/// Refuse une nouvelle périodicité (`billing_months`, ancrée au mois `anchor`) qui ne
/// reprend pas au lendemain de la dernière période facturée du bail : des mois se
/// factureraient deux fois, ou jamais (Story 80-5a-bis).
///
/// Une facture de loyer **annulée** compte aussi, sa période restant facturée
/// (`create_for_lease`). Lecture verrouillante, sous le verrou de la fiche : une lecture
/// simple manquerait une facture validée en base pendant l'attente de ce verrou.
async fn refuse_periodicity_in_tx(
    tx: &mut Transaction<'_, MySql>,
    lease_id: i64,
    billing_months: i8,
    anchor: i8,
) -> Result<(), DbError> {
    let derniere: Option<NaiveDate> = sqlx::query_scalar(
        "SELECT MAX(lease_period_end) FROM invoices FORCE INDEX (uq_invoices_lease_rent) \
         WHERE lease_id = ? AND lease_kind = 'rent' LOCK IN SHARE MODE",
    )
    .bind(lease_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let Some(invoiced_through) = derniere else {
        return Ok(());
    };
    let lendemain = invoiced_through + chrono::Duration::days(1);
    if periode_de_la_grille(lendemain, billing_months, anchor).0 == lendemain {
        return Ok(());
    }
    Err(DbError::Lease(LeaseRefusal::PeriodicityNotAtBoundary {
        invoiced_through,
    }))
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
/// Refus, dans cet ordre : compte du loyer ([`LeaseRefusal::AccountInvalid`]),
/// objet introuvable ou d'une autre société ([`LeaseRefusal::UnitInvalid`]), objet
/// ou immeuble archivé ([`LeaseRefusal::UnitArchived`]), chevauchement
/// ([`LeaseRefusal::UnitOverlap`]). Le locataire, les personnes et le code TVA se
/// contrôlent à la route, avant la transaction.
pub async fn create(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewLease,
) -> Result<LeaseWithAmounts, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = create_in_tx(&mut tx, acteur, &new).await;
    conclude(tx, r).await
}

async fn create_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acteur: Acteur,
    new: &NewLease,
) -> Result<LeaseWithAmounts, DbError> {
    let f = &new.fields;
    if let Some(reason) = guard_rent_account_in_tx(tx, new.company_id, f.rent_account_id).await? {
        return Err(DbError::Lease(LeaseRefusal::AccountInvalid(reason)));
    }
    match lock_unit_in_tx(tx, new.company_id, new.unit_id).await? {
        None => return Err(DbError::Lease(LeaseRefusal::UnitInvalid)),
        Some(false) => return Err(DbError::Lease(LeaseRefusal::UnitArchived)),
        Some(true) => {}
    }
    refuse_overlap_in_tx(tx, new.unit_id, f.start_date, f.end_date, None).await?;

    let result = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, \
         fixed_term, end_date, due_terms, notice_months, termination_terms, reference_rate, \
         cpi_at_signature, last_adjustment_date, deposit_held, deposit_amount, deposit_bank, \
         deposit_date, remark, billing_months, billing_anchor_month, standing_order, \
         rent_account_id, vat_code_id, family_home, joint_liability) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.contact_id)
    .bind(new.unit_id)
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
    .bind(f.billing_months)
    .bind(f.billing_anchor_month)
    .bind(f.standing_order)
    .bind(f.rent_account_id)
    .bind(f.vat_code_id)
    .bind(f.family_home)
    .bind(f.joint_liability)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    let id = i64::try_from(last_id)
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| DbError::Invariant(format!("last_insert_id {last_id} invalide (leases)")))?;

    insert_amounts_in_tx(tx, id, f).await?;
    insert_parties_in_tx(tx, id, &f.parties).await?;

    let created = read_in_tx(tx, new.company_id, id, false)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("bail {id} introuvable après INSERT")))?;
    audit_in_tx(tx, acteur, "lease.created", id, snapshot_json(&created)).await?;
    Ok(created)
}

/// Une fiche, scopée par `company_id` (anti-IDOR : celle d'une autre société
/// est introuvable).
pub async fn find_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<LeaseWithAmounts>, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let found = read_in_tx(&mut tx, company_id, id, false).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(found)
}

/// Paramètres de la liste des fiches.
#[derive(Debug, Clone, Default)]
pub struct LeaseListQuery {
    /// Recherche sur le nom du locataire, de l'immeuble et de l'objet (`LIKE`,
    /// motif échappé).
    pub search: Option<String>,
    /// Seulement les fiches des objets de cet immeuble.
    pub building_id: Option<i64>,
    /// Seulement les fiches de cet objet.
    pub unit_id: Option<i64>,
    /// Montrer aussi les fiches archivées.
    pub include_archived: bool,
    pub limit: i64,
    pub offset: i64,
}

/// Une page de fiches.
#[derive(Debug)]
pub struct LeaseListResult {
    pub items: Vec<LeaseWithAmounts>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

fn push_where(qb: &mut QueryBuilder<MySql>, company_id: i64, query: &LeaseListQuery) {
    qb.push(" WHERE l.company_id = ");
    qb.push_bind(company_id);
    if !query.include_archived {
        qb.push(" AND l.active = TRUE");
    }
    if let Some(building_id) = query.building_id {
        qb.push(" AND lu.building_id = ");
        qb.push_bind(building_id);
    }
    if let Some(unit_id) = query.unit_id {
        qb.push(" AND l.unit_id = ");
        qb.push_bind(unit_id);
    }
    if let Some(search) = query.search.as_deref().map(str::trim)
        && !search.is_empty()
    {
        let pattern = format!("%{}%", escape_like(search));
        qb.push(" AND (c.name LIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR lb.name LIKE ");
        qb.push_bind(pattern.clone());
        qb.push(" OR lu.label LIKE ");
        qb.push_bind(pattern);
        qb.push(")");
    }
}

/// Liste paginée des fiches de la société, triée par nom du locataire, de
/// l'immeuble, puis de l'objet ; les lignes de la page se chargent en **une** requête (pas de N+1).
pub async fn list_by_company(
    pool: &MySqlPool,
    company_id: i64,
    query: LeaseListQuery,
) -> Result<LeaseListResult, DbError> {
    let mut count_qb: QueryBuilder<MySql> =
        QueryBuilder::new(format!("SELECT COUNT(*) FROM leases l {LIST_JOINS}"));
    push_where(&mut count_qb, company_id, &query);
    let total: i64 = count_qb
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    let mut items_qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
        "SELECT {COLUMNS}, {JOINED_COLUMNS} FROM leases l {LIST_JOINS}"
    ));
    push_where(&mut items_qb, company_id, &query);
    items_qb.push(" ORDER BY c.name ASC, lb.name ASC, lu.label ASC, l.id ASC LIMIT ");
    items_qb.push_bind(query.limit);
    items_qb.push(" OFFSET ");
    items_qb.push_bind(query.offset);
    let rows: Vec<LeaseRow> = items_qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    let mut conn = pool.acquire().await.map_err(map_db_error)?;
    let items = with_all_amounts(&mut conn, rows).await?;
    Ok(LeaseListResult {
        items,
        total,
        offset: query.offset,
        limit: query.limit,
    })
}

/// Joint à des fiches lues leurs lignes de montants, en **une** requête ; leurs
/// personnes ne se lisent pas.
async fn with_all_amounts(
    conn: &mut MySqlConnection,
    rows: Vec<LeaseRow>,
) -> Result<Vec<LeaseWithAmounts>, DbError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
        "SELECT {AMOUNT_COLUMNS} FROM lease_amounts r WHERE r.lease_id IN ("
    ));
    let mut sep = qb.separated(", ");
    for row in &rows {
        sep.push_bind(row.lease.id);
    }
    qb.push(") ORDER BY r.lease_id, r.valid_from");
    let amounts: Vec<LeaseAmount> = qb
        .build_query_as()
        .fetch_all(conn)
        .await
        .map_err(map_db_error)?;
    let mut par_bail: HashMap<i64, Vec<LeaseAmount>> = HashMap::new();
    for a in amounts {
        par_bail.entry(a.lease_id).or_default().push(a);
    }
    Ok(rows
        .into_iter()
        .map(|row| {
            let of_lease = par_bail.remove(&row.lease.id).unwrap_or_default();
            row.with_amounts(of_lease, None)
        })
        .collect())
}

/// Non archivée, et en vigueur au moins un jour du mois : lie son dernier jour, puis
/// son premier.
const EN_VIGUEUR: &str =
    "l.active = TRUE AND l.start_date <= ? AND (l.end_date IS NULL OR l.end_date >= ?)";

/// Les fiches **non archivées** de la société, en vigueur au moins un jour du
/// `premier` au `dernier` jour, avec leurs lignes, par identifiant (Story 80-5a).
///
/// Une fiche dont l'objet ou l'immeuble est archivé y figure comme les autres : un
/// immeuble archivé garde ses baux en cours (Story 80-4b).
pub async fn list_in_force(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    premier: NaiveDate,
    dernier: NaiveDate,
) -> Result<Vec<LeaseWithAmounts>, DbError> {
    let rows = sqlx::query_as::<_, LeaseRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS}, {JOINED_COLUMNS} FROM leases l {JOINS} \
         WHERE l.company_id = ? AND {EN_VIGUEUR} ORDER BY l.id"
    )))
    .bind(company_id)
    .bind(dernier)
    .bind(premier)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    with_all_amounts(tx, rows).await
}

/// Les fiches de [`list_in_force`], et toute fiche de la société, **archivée ou non**
/// et quelles que soient ses dates, dont une facture de loyer non annulée couvre un
/// jour du `premier` au `dernier` ; par identifiant (Story 80-5a-bis).
pub async fn list_for_month(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    premier: NaiveDate,
    dernier: NaiveDate,
) -> Result<Vec<LeaseWithAmounts>, DbError> {
    let rows = sqlx::query_as::<_, LeaseRow>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS}, {JOINED_COLUMNS} FROM leases l {JOINS} \
         WHERE l.company_id = ? AND (({EN_VIGUEUR}) OR EXISTS (\
             SELECT 1 FROM invoices f WHERE f.lease_id = l.id AND f.lease_kind = 'rent' \
             AND f.status <> 'cancelled' \
             AND f.lease_period_start <= ? AND f.lease_period_end >= ?)) ORDER BY l.id"
    )))
    .bind(company_id)
    .bind(dernier)
    .bind(premier)
    .bind(dernier)
    .bind(premier)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    with_all_amounts(tx, rows).await
}

/// `true` si `fields` ne change rien à `before` ; les lignes se comparent
/// **triées par date**, les personnes par contact (deux corps aux lignes permutées
/// sont identiques).
fn is_no_op_change(before: &LeaseWithAmounts, fields: &LeaseFields) -> bool {
    let b = &before.lease;
    let mut wanted: Vec<_> = fields
        .amounts
        .iter()
        .map(|r| {
            (
                r.valid_from,
                r.rent_amount,
                r.charges_regime.as_str(),
                r.charges_amount,
            )
        })
        .collect();
    wanted.sort();
    let current: Vec<_> = before
        .amounts
        .iter()
        .map(|r| {
            (
                r.valid_from,
                r.rent_amount,
                r.charges_regime.as_str(),
                r.charges_amount,
            )
        })
        .collect();
    let mut parties: Vec<NewLeaseParty> = before
        .parties
        .iter()
        .flatten()
        .map(|p| NewLeaseParty {
            contact_id: p.contact_id,
            role: p.role,
        })
        .collect();
    parties.sort();
    let mut wanted_parties = fields.parties.clone();
    wanted_parties.sort();
    current == wanted
        && parties == wanted_parties
        && b.family_home == fields.family_home
        && b.joint_liability == fields.joint_liability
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
        && b.billing_months == fields.billing_months
        && b.billing_anchor_month == fields.billing_anchor_month
        && b.standing_order == fields.standing_order
        && b.rent_account_id == fields.rent_account_id
        && b.vat_code_id == fields.vat_code_id
}

/// Modifie une fiche **active** et remplace son historique (F4) et ses personnes
/// entiers, sous
/// verrou optimiste ; `version` + 1 et audit `lease.updated` (`{before,
/// after}`). Aucun changement → la fiche telle quelle, ni `version` ni audit.
///
/// Le compte demandé et l'objet se verrouillent **avant** la ligne de la fiche ;
/// puis les refus, dans cet ordre : introuvable, archivée
/// ([`LeaseRefusal::Archived`]), `version` périmée (même pour un corps identique) ;
/// le no-op ; le compte, seulement s'il **change** (F14) ; le chevauchement
/// ([`LeaseRefusal::UnitOverlap`]) ; la périodicité, seulement si elle change
/// ([`LeaseRefusal::PeriodicityNotAtBoundary`]).
///
/// Ni le locataire ni l'objet ne se changent (Story 80-4b) : la route refuse le
/// corps qui les change. Un objet archivé depuis n'empêche pas la modification.
pub async fn update(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    fields: LeaseFields,
) -> Result<LeaseWithAmounts, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = update_in_tx(&mut tx, company_id, id, version, acteur, &fields).await;
    conclude(tx, r).await
}

async fn update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    f: &LeaseFields,
) -> Result<LeaseWithAmounts, DbError> {
    let account_refusal = guard_rent_account_in_tx(tx, company_id, f.rent_account_id).await?;
    lock_unit_of_lease_in_tx(tx, company_id, id).await?;

    let before = read_in_tx(tx, company_id, id, true)
        .await?
        .ok_or(DbError::NotFound)?;
    if !before.lease.active {
        return Err(DbError::Lease(LeaseRefusal::Archived));
    }
    if before.lease.version != version {
        return Err(DbError::OptimisticLockConflict);
    }
    if is_no_op_change(&before, f) {
        return Ok(before);
    }
    if let Some(reason) = account_refusal
        && f.rent_account_id != before.lease.rent_account_id
    {
        return Err(DbError::Lease(LeaseRefusal::AccountInvalid(reason)));
    }
    let unit_id = before.lease.unit_id;
    refuse_overlap_in_tx(tx, unit_id, f.start_date, f.end_date, Some(id)).await?;
    if (f.billing_months, f.billing_anchor_month)
        != (
            before.lease.billing_months,
            before.lease.billing_anchor_month,
        )
    {
        refuse_periodicity_in_tx(tx, id, f.billing_months, f.billing_anchor_month).await?;
    }

    let rows = sqlx::query(
        "UPDATE leases SET start_date = ?, fixed_term = ?, \
         end_date = ?, due_terms = ?, notice_months = ?, termination_terms = ?, \
         reference_rate = ?, cpi_at_signature = ?, last_adjustment_date = ?, deposit_held = ?, \
         deposit_amount = ?, deposit_bank = ?, deposit_date = ?, remark = ?, \
         billing_months = ?, billing_anchor_month = ?, standing_order = ?, \
         rent_account_id = ?, vat_code_id = ?, family_home = ?, joint_liability = ?, \
         version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND active = TRUE",
    )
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
    .bind(f.billing_months)
    .bind(f.billing_anchor_month)
    .bind(f.standing_order)
    .bind(f.rent_account_id)
    .bind(f.vat_code_id)
    .bind(f.family_home)
    .bind(f.joint_liability)
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }

    // Remplacement entier de l'historique (F4).
    sqlx::query("DELETE FROM lease_amounts WHERE lease_id = ?")
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    insert_amounts_in_tx(tx, id, f).await?;
    // Et celui des personnes (Story 116-3).
    sqlx::query("DELETE FROM lease_parties WHERE lease_id = ?")
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    insert_parties_in_tx(tx, id, &f.parties).await?;

    let after = read_in_tx(tx, company_id, id, false)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("bail {id} introuvable après UPDATE")))?;
    audit_in_tx(
        tx,
        acteur,
        "lease.updated",
        id,
        serde_json::json!({ "before": snapshot_json(&before), "after": snapshot_json(&after) }),
    )
    .await?;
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
) -> Result<LeaseWithAmounts, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = set_active_in_tx(&mut tx, company_id, id, version, acteur, active).await;
    conclude(tx, r).await
}

async fn set_active_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    active: bool,
) -> Result<LeaseWithAmounts, DbError> {
    // Seule la réactivation juge l'objet : elle le verrouille avant la fiche.
    let unit_available = !active || lock_unit_of_lease_in_tx(tx, company_id, id).await?;
    let before = read_in_tx(tx, company_id, id, true)
        .await?
        .ok_or(DbError::NotFound)?
        .lease;
    if before.active == active {
        return Err(DbError::Lease(if active {
            LeaseRefusal::NotArchived
        } else {
            LeaseRefusal::Archived
        }));
    }
    if before.version != version {
        return Err(DbError::OptimisticLockConflict);
    }
    if active {
        let unit_id = before.unit_id;
        if !unit_available {
            return Err(DbError::Lease(LeaseRefusal::ReactivationUnitArchived {
                unit_id,
            }));
        }
        refuse_overlap_in_tx(tx, unit_id, before.start_date, before.end_date, Some(id)).await?;
    }
    let rows = sqlx::query(
        "UPDATE leases SET active = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
    .bind(active)
    .bind(id)
    .bind(company_id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    let after = read_in_tx(tx, company_id, id, false)
        .await?
        .ok_or_else(|| DbError::Invariant(format!("bail {id} introuvable après UPDATE")))?;
    let action = if active {
        "lease.reactivated"
    } else {
        "lease.archived"
    };
    audit_in_tx(tx, acteur, action, id, snapshot_json(&after)).await?;
    Ok(after)
}

/// Archive une fiche active. Déjà archivée → [`LeaseRefusal::Archived`].
pub async fn archive(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<LeaseWithAmounts, DbError> {
    set_active(pool, company_id, id, version, acteur, false).await
}

/// Réactive une fiche archivée (F11). Refus : active ([`LeaseRefusal::NotArchived`]),
/// objet ou immeuble archivé ([`LeaseRefusal::ReactivationUnitArchived`]),
/// chevauchement ([`LeaseRefusal::UnitOverlap`]). Ni le locataire, ni le compte du
/// loyer, ni le code TVA ne sont recontrôlés.
pub async fn reactivate(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<LeaseWithAmounts, DbError> {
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
    sqlx::query_as::<_, Lease>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM leases l WHERE l.company_id = ? ORDER BY l.id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Toutes les lignes d'historique des fiches de la société (export de
/// souveraineté), par fiche puis par date — scopées par jointure sur `leases`.
pub async fn list_all_amounts_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<LeaseAmount>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, LeaseAmount>(sqlx::AssertSqlSafe(format!(
        "SELECT {AMOUNT_COLUMNS} FROM lease_amounts r JOIN leases l ON l.id = r.lease_id \
         WHERE l.company_id = ? ORDER BY r.lease_id, r.valid_from"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Toutes les personnes des fiches de la société (export de souveraineté, Story
/// 116-3), par fiche puis dans l'ordre de leur saisie — scopées par jointure sur
/// `leases`, la table n'ayant pas de `company_id`.
pub async fn list_all_parties_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<LeaseParty>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, LeaseParty>(
        "SELECT p.id, p.lease_id, p.contact_id, p.role \
         FROM lease_parties p JOIN leases l ON l.id = p.lease_id \
         WHERE l.company_id = ? ORDER BY p.lease_id, p.id",
    )
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}
