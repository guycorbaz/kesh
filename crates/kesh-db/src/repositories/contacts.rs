//! Repository CRUD pour `Contact` (Story 4.1).
//!
//! Pattern strictement calqué sur `accounts.rs` post-Story 3.5 :
//! - Toutes les mutations (`create`, `update`, `archive`, `reactivate`) acceptent l'`Acteur`
//!   (l'utilisateur et, pour une clé d'API, la clé) et insèrent une entrée `audit_log` dans la même transaction.
//! - Rollback explicite sur erreur audit (cohérence stylistique).
//! - Convention `details_json` : snapshot direct pour create/archive/reactivate,
//!   wrapper `{before, after}` pour update.
//!
//! Pagination + filtres dynamiques via `sqlx::QueryBuilder` (pattern
//! `journal_entries.rs` Story 3.4). Deux `QueryBuilder` distincts
//! (COUNT + SELECT) car un `QueryBuilder` est un état mutable unique.

use serde::{Deserialize, Serialize};
use sqlx::QueryBuilder;
use sqlx::mysql::MySqlPool;

use kesh_core::listing::SortDirection;
use kesh_core::text::canonical_key;

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::contact::{Contact, ContactType, ContactUpdate, NewContact};
use crate::errors::{DbError, map_db_error};
use crate::repositories::audit_log;
use crate::util::search::{escape_boolean_ft, escape_like};

// pub(crate) : réutilisé par `repositories::reconciliation` (résolution des
// contacts des propositions) — une seule liste de colonnes à maintenir.
//
// ⚠️ `client_number_uniq` (colonne GENERATED VIRTUAL, migration 20260810000001)
// n'a PAS sa place ici : elle n'existe que pour porter l'unicité partielle et
// n'est pas un champ de `Contact`.
pub(crate) const COLUMNS: &str = "id, company_id, contact_type, name, first_name, last_name, is_client, is_supplier, \
    address, address_street, address_building, address_postal_code, address_city, \
    address_country, email, phone, ide_number, vat_number, client_number, default_payment_terms, default_payment_terms_days, \
    language, salutation, active, version, created_at, updated_at";

// ⚠️ Duplique `COLUMNS` mot pour mot : deux chaînes distinctes écrites à la
// main. Toute colonne ajoutée à l'une DOIT l'être à l'autre — l'oublier ici
// compile, laisse les tests de `list` au vert et rend `find_by_id`
// silencieusement amnésique sur le champ.
const FIND_BY_ID_SQL: &str = "SELECT id, company_id, contact_type, name, first_name, last_name, is_client, is_supplier, \
    address, address_street, address_building, address_postal_code, address_city, \
    address_country, email, phone, ide_number, vat_number, client_number, default_payment_terms, default_payment_terms_days, \
    language, salutation, active, version, created_at, updated_at FROM contacts WHERE id = ?";

/// Snapshot JSON d'un contact pour l'audit log (Story 3.5 pattern + P8 `companyId`).
fn contact_snapshot_json(c: &Contact) -> serde_json::Value {
    serde_json::json!({
        "id": c.id,
        "companyId": c.company_id,
        "contactType": c.contact_type.as_str(),
        "name": c.name,
        "isClient": c.is_client,
        "isSupplier": c.is_supplier,
        "address": c.address,
        "email": c.email,
        "phone": c.phone,
        "ideNumber": c.ide_number,
        // Story 16-3b : jumeau fonctionnel d'`ideNumber` — un identifiant du
        // contact, unique par société. L'omettre rendrait l'audit aveugle à sa
        // modification sans rien casser ni faire échouer la compilation.
        "clientNumber": c.client_number,
        // Story 85-2 : le numéro TVA du contact, comme l'IDE.
        "vatNumber": c.vat_number,
        "defaultPaymentTerms": c.default_payment_terms,
        "defaultPaymentTermsDays": c.default_payment_terms_days,
        "language": c.language.map(|l| l.as_str()),
        "salutation": c.salutation.as_str(),
        "active": c.active,
        "version": c.version,
    })
}

/// Colonne de tri pour les listes de contacts (whitelist anti-injection).
///
/// Enum local (pas dans `kesh_core::listing` qui est journal-entries-specific).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContactSortBy {
    Name,
    CreatedAt,
    UpdatedAt,
}

impl ContactSortBy {
    /// Retourne la colonne SQL littérale (whitelist). **CRITIQUE** : la
    /// valeur est un `&'static str` littéral — jamais construite depuis
    /// l'input utilisateur.
    pub fn as_sql_column(&self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::CreatedAt => "created_at",
            Self::UpdatedAt => "updated_at",
        }
    }
}

impl Default for ContactSortBy {
    /// Tri par nom par défaut (UX carnet d'adresses alphabétique).
    fn default() -> Self {
        Self::Name
    }
}

/// Paramètres de recherche, tri et pagination pour `list_by_company_paginated`.
#[derive(Debug, Clone)]
pub struct ContactListQuery {
    pub search: Option<String>,
    pub contact_type: Option<ContactType>,
    pub is_client: Option<bool>,
    pub is_supplier: Option<bool>,
    pub include_archived: bool,
    pub sort_by: ContactSortBy,
    pub sort_direction: SortDirection,
    pub limit: i64,
    pub offset: i64,
}

impl Default for ContactListQuery {
    fn default() -> Self {
        Self {
            search: None,
            contact_type: None,
            is_client: None,
            is_supplier: None,
            include_archived: false,
            sort_by: ContactSortBy::default(),
            // IMPORTANT : hardcoder Asc (SortDirection::default() est Desc,
            // convention comptable inappropriée pour un carnet d'adresses).
            sort_direction: SortDirection::Asc,
            limit: 20,
            offset: 0,
        }
    }
}

/// Résultat paginé retourné par `list_by_company_paginated`.
/// Converti en `ListResponse<ContactResponse>` côté handler API.
#[derive(Debug)]
pub struct ContactListResult {
    pub items: Vec<Contact>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

/// Pousse les clauses WHERE dynamiques dans un `QueryBuilder`.
///
/// **CRITIQUE** : cette fonction doit être appelée sur DEUX `QueryBuilder`
/// DISTINCTS (count + items) — un `QueryBuilder` encode un état mutable et
/// ne peut pas être réutilisé après un `build_*`.
fn push_where_clauses(
    qb: &mut QueryBuilder<sqlx::MySql>,
    company_id: i64,
    query: &ContactListQuery,
) {
    qb.push(" WHERE company_id = ");
    qb.push_bind(company_id);

    if !query.include_archived {
        qb.push(" AND active = TRUE");
    }

    if let Some(ct) = query.contact_type {
        qb.push(" AND contact_type = ");
        qb.push_bind(ct);
    }

    if let Some(is_client) = query.is_client {
        qb.push(" AND is_client = ");
        qb.push_bind(is_client);
    }

    if let Some(is_supplier) = query.is_supplier {
        qb.push(" AND is_supplier = ");
        qb.push_bind(is_supplier);
    }

    if let Some(ref search) = query.search {
        let trimmed = search.trim();
        if !trimmed.is_empty() {
            // Story 7-4 / KF-005 : `name` migré vers FULLTEXT BOOLEAN MODE
            // (prefix wildcard auto-append). `email` reste LIKE car format
            // structuré (`@`/`.` séparateurs de tokens FULLTEXT cassent
            // les fragments du type `@gmail`).
            // Story 16-3b (#151) : `client_number` rejoint `email` en LIKE et
            // NON l'index FULLTEXT — un `CLI-2026-00042` subirait exactement le
            // sort décrit ci-dessus, ses séparateurs cassant les tokens.
            // `escape_like` préserve les tirets, donc le fragment fonctionne.
            // Story 22-2b (#301) : `ide_number` rejoint les deux LIKE, pour que
            // la sonde anti-doublon puisse demander « qui porte cet IDE ? » sans
            // ouvrir une seconde route à scoper.
            //
            // ⚠️ La colonne est stockée NORMALISÉE (`CHE109322551`, 12 chars,
            // `CheNumber::new`) alors que le LIKE porte sur le terme BRUT : la
            // forme imprimée sur une facture (`CHE-109.322.551`) ne remonte donc
            // RIEN. Seule la saisie sans séparateurs matche — c'est ce que le
            // libellé de recherche et le manuel doivent dire.
            //
            // ⚠️ LES DEUX BRANCHES, ou aucune. N'en traiter qu'une compile et
            // passe les tests dont le terme survit à `escape_boolean_ft` — mais
            // la recherche cesse SILENCIEUSEMENT de chercher le numéro quand le
            // terme n'est fait que d'opérateurs FULLTEXT.
            let escaped = escape_boolean_ft(trimmed);
            let like_pattern = format!("%{}%", escape_like(trimmed));
            if escaped.is_empty() {
                qb.push(" AND (email LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR client_number LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR ide_number LIKE ");
                qb.push_bind(like_pattern);
                qb.push(" ESCAPE '\\\\')");
            } else {
                let bool_query = format!("{escaped}*");
                qb.push(" AND (MATCH(name) AGAINST(");
                qb.push_bind(bool_query);
                qb.push(" IN BOOLEAN MODE) OR email LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR client_number LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR ide_number LIKE ");
                qb.push_bind(like_pattern);
                qb.push(" ESCAPE '\\\\')");
            }
        }
    }
}

/// Crée un contact et retourne l'entité persistée, avec audit log atomique.
/// Le couple `(client_number stocké, canonique stockée)` — décision **D2** de
/// la Story 22-1, appliquée au SEUL endroit qui écrit ces colonnes.
///
/// La valeur affichée reste **intacte** (AC4) ; la canonique est calculée par
/// `kesh_core::text::canonical_key`. Une canonique **vide** (valeur
/// intégralement invisible) signifie « absent » : les DEUX colonnes valent
/// `NULL` — un « numéro » que personne ne voit n'identifie rien, et il ne doit
/// pas squatter l'unicité. C'est le prolongement, en défense en profondeur, de
/// la garde de vacuité que la route applique déjà (`normalize_optional`).
fn client_number_columns(raw: Option<&str>) -> (Option<String>, Option<String>) {
    match raw {
        None => (None, None),
        Some(v) => {
            let canonical = canonical_key(v);
            if canonical.is_empty() {
                (None, None)
            } else {
                (Some(v.to_string()), Some(canonical))
            }
        }
    }
}

pub async fn create(pool: &MySqlPool, acteur: Acteur, new: NewContact) -> Result<Contact, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Colonne `address` dérivée (#213) des composants structurés.
    let display = crate::entities::contact::derive_contact_address_display(
        new.address_street.as_deref(),
        new.address_building.as_deref(),
        new.address_postal_code.as_deref(),
        new.address_city.as_deref(),
    );
    // Story 22-1 (D2) : la canonique est écrite AVEC la valeur, jamais après.
    let (client_number, client_number_canonical) =
        client_number_columns(new.client_number.as_deref());
    let result = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, first_name, last_name, is_client, is_supplier, \
         address, address_street, address_building, address_postal_code, address_city, \
         address_country, email, phone, ide_number, vat_number, client_number, \
         client_number_canonical, default_payment_terms, default_payment_terms_days, language, \
         salutation) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.contact_type)
    .bind(&new.name)
    .bind(&new.first_name)
    .bind(&new.last_name)
    .bind(new.is_client)
    .bind(new.is_supplier)
    .bind(&display)
    .bind(&new.address_street)
    .bind(&new.address_building)
    .bind(&new.address_postal_code)
    .bind(&new.address_city)
    .bind(&new.address_country)
    .bind(&new.email)
    .bind(&new.phone)
    .bind(&new.ide_number)
    .bind(&new.vat_number)
    .bind(&client_number)
    .bind(&client_number_canonical)
    .bind(&new.default_payment_terms)
    .bind(new.default_payment_terms_days)
    .bind(new.language)
    .bind(new.salutation)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    if last_id == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT contacts".into(),
        ));
    }
    let id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    let contact = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| DbError::Invariant(format!("contact {id} introuvable après INSERT")))?;

    // Audit log (snapshot direct, pattern Story 3.5 create).
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "contact.created".to_string(),
            "contact".to_string(),
            contact.id,
            Some(contact_snapshot_json(&contact)),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(contact)
}

/// Retourne un contact par ID (ou None).
pub async fn find_by_id(pool: &MySqlPool, id: i64) -> Result<Option<Contact>, DbError> {
    sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Retourne un contact par ID si et seulement s'il appartient à la company spécifiée (ou None).
/// Story 6.2: Multi-tenant scoping — utilisé pour les handlers PUT/DELETE qui doivent vérifier IDOR.
///
/// **M7 Pass 1 code review** : Executor générique pour usage en transaction
/// (ex. `&mut **tx` depuis `kesh-api/routes/reconciliation.rs accept_one`),
/// remplace le helper dupliqué `reconciliation::find_contact_by_id_for_company`.
pub async fn find_by_id_in_company<'e, E>(
    executor: E,
    id: i64,
    company_id: i64,
) -> Result<Option<Contact>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM contacts WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Les contacts `ids` de la société, dans un ordre quelconque ; un identifiant inconnu,
/// ou d'une autre société, manque à la liste (Story 80-5a-bis).
pub async fn list_by_ids<'e, E>(
    executor: E,
    company_id: i64,
    ids: &[i64],
) -> Result<Vec<Contact>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut qb: QueryBuilder<sqlx::MySql> = QueryBuilder::new(format!(
        "SELECT {COLUMNS} FROM contacts WHERE company_id = "
    ));
    qb.push_bind(company_id);
    qb.push(" AND id IN (");
    let mut sep = qb.separated(", ");
    for id in ids {
        sep.push_bind(*id);
    }
    qb.push(")");
    qb.build_query_as()
        .fetch_all(executor)
        .await
        .map_err(map_db_error)
}

/// Forme normalisée d'une colonne d'IBAN en SQL : majuscules, puis retrait de
/// l'espace, de U+00A0 et de U+202F — les seuls blancs retirés côté base
/// (Story 30-2b, AC14). Une facture antérieure à la validation de l'AC12-bis
/// peut porter des espaces ; les autres blancs de l'ensemble de l'AC12-bis ne
/// sont pas retirés ici, perte de rappel écrite en angle mort.
fn iban_sql_key(column: &str) -> String {
    format!("REPLACE(REPLACE(REPLACE(UPPER({column}), ' ', ''), '\u{00A0}', ''), '\u{202F}', '')")
}

/// Story 30-2b (AC14, C-30-2-7) — les fournisseurs **actifs** de la société dont
/// une facture fournisseur **non annulée** porte cet IBAN, dans
/// `creditor_iban` ou `creditor_qr_iban`. Les contacts ne portent pas d'IBAN :
/// seules les factures passées le connaissent.
///
/// `iban` est attendu **normalisé** (sans blancs, en majuscules) ; la colonne
/// l'est par [`iban_sql_key`]. Ordre : la facture la plus récente d'abord
/// (`MAX(invoice_date) DESC`), puis `contacts.id` ; `limit` en SQL.
///
/// ⚠️ Le `WHERE` sur une expression n'est pas indexable : balayage des factures
/// de la société, acceptable à l'échelle visée. ⚠️ Lecture seule, **sans**
/// verrou — elle sert une proposition, jamais une décision : l'écran ne
/// présélectionne rien (« un appariement propose, il ne crée jamais »).
pub async fn find_suppliers_by_invoice_iban(
    pool: &MySqlPool,
    company_id: i64,
    iban: &str,
    limit: i64,
) -> Result<Vec<Contact>, DbError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM contacts \
         JOIN (SELECT si.contact_id, MAX(si.invoice_date) AS last_invoice_date \
               FROM supplier_invoices si \
               WHERE si.company_id = ? AND si.status <> 'cancelled' \
                 AND ({} = ? OR {} = ?) \
               GROUP BY si.contact_id) m ON m.contact_id = contacts.id \
         WHERE contacts.company_id = ? AND contacts.active = TRUE AND contacts.is_supplier = TRUE \
         ORDER BY m.last_invoice_date DESC, contacts.id \
         LIMIT ?",
        iban_sql_key("si.creditor_iban"),
        iban_sql_key("si.creditor_qr_iban"),
    );
    sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(iban)
        .bind(iban)
        .bind(company_id)
        .bind(limit)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)
}

/// Liste simple (non paginée) — usage interne / tests.
#[allow(dead_code)]
pub async fn list_by_company<'e, E>(
    executor: E,
    company_id: i64,
    include_archived: bool,
) -> Result<Vec<Contact>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    if include_archived {
        sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM contacts WHERE company_id = ? ORDER BY name"
        )))
        .bind(company_id)
        .fetch_all(executor)
        .await
        .map_err(map_db_error)
    } else {
        sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM contacts WHERE company_id = ? AND active = TRUE ORDER BY name"
        )))
        .bind(company_id)
        .fetch_all(executor)
        .await
        .map_err(map_db_error)
    }
}

/// Liste paginée avec filtres dynamiques (usage UI).
pub async fn list_by_company_paginated(
    pool: &MySqlPool,
    company_id: i64,
    query: ContactListQuery,
) -> Result<ContactListResult, DbError> {
    // COUNT(*) avec les mêmes WHERE.
    let mut count_qb: QueryBuilder<sqlx::MySql> =
        QueryBuilder::new("SELECT COUNT(*) FROM contacts");
    push_where_clauses(&mut count_qb, company_id, &query);
    let total: i64 = count_qb
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    // SELECT items paginés.
    let mut items_qb: QueryBuilder<sqlx::MySql> =
        QueryBuilder::new(format!("SELECT {COLUMNS} FROM contacts"));
    push_where_clauses(&mut items_qb, company_id, &query);
    items_qb.push(" ORDER BY ");
    items_qb.push(query.sort_by.as_sql_column());
    items_qb.push(" ");
    items_qb.push(query.sort_direction.as_sql_keyword());
    items_qb.push(" LIMIT ");
    items_qb.push_bind(query.limit);
    items_qb.push(" OFFSET ");
    items_qb.push_bind(query.offset);

    let items: Vec<Contact> = items_qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    Ok(ContactListResult {
        items,
        total,
        offset: query.offset,
        limit: query.limit,
    })
}

/// Compare l'état persisté (`before`) au payload de modification (`changes`).
/// Retourne `true` si aucun champ métier ne diffère — auquel cas `update()`
/// court-circuite la mutation pour ne pas bumper `version` inutilement (KF-004).
///
/// Ne compare PAS : `id`, `company_id`, `version`, `created_at`, `updated_at`,
/// `active` (gérés hors changements user-form).
fn is_no_op_change(before: &Contact, changes: &ContactUpdate) -> bool {
    before.contact_type == changes.contact_type
        && before.name == changes.name
        && before.first_name == changes.first_name
        && before.last_name == changes.last_name
        && before.is_client == changes.is_client
        && before.is_supplier == changes.is_supplier
        && before.address_street == changes.address_street
        && before.address_building == changes.address_building
        && before.address_postal_code == changes.address_postal_code
        && before.address_city == changes.address_city
        && before.address_country == changes.address_country
        && before.email == changes.email
        && before.phone == changes.phone
        && before.ide_number == changes.ide_number
        && before.vat_number == changes.vat_number
        // Story 16-3b : sans cette ligne, attribuer son numéro à une fiche
        // existante sans rien changer d'autre — le geste central de la story —
        // est classé no-op : rollback, `200 OK`, et la donnée est perdue en
        // silence.
        && before.client_number == changes.client_number
        && before.default_payment_terms == changes.default_payment_terms
        && before.default_payment_terms_days == changes.default_payment_terms_days
        && before.language == changes.language
        && before.salutation == changes.salutation
}

/// Met à jour un contact actif. Verrouillage optimiste + audit log (wrapper before/after).
/// Retourne `IllegalStateTransition` si le contact est archivé.
///
/// **Un client qui a des factures émises le reste** (Story 72-6a, #2083) : décocher
/// `is_client` d'un contact qui a des factures émises (validées, ou annulées par un
/// avoir ; [`invoices::count_issued_by_contact`](crate::repositories::invoices::count_issued_by_contact))
/// rend `DbError::ContactClientHasInvoices { count }`, sans rien écrire. Le refus
/// vient après le conflit de version et le court-circuit « rien n'a changé ».
pub async fn update(
    pool: &MySqlPool,
    id: i64,
    version: i32,
    acteur: Acteur,
    changes: ContactUpdate,
) -> Result<Contact, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Snapshot "before" AVANT l'UPDATE, dans la même transaction.
    let before_opt = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let before = match before_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(c) if !c.active => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::IllegalStateTransition(
                "impossible de modifier un contact archivé".into(),
            ));
        }
        Some(c) if c.version != version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(c) => c,
    };

    // KF-004 : court-circuit no-op AVANT toute mutation.
    // NOTE concurrence (KF-004): sous REPEATABLE READ + plain SELECT, si une tx
    // parallèle commit entre notre BEGIN et ce check, on retourne notre snapshot
    // stale au lieu d'un 409. Race acceptée v0.1 (cf. spec 7-3 §race-condition).
    // Mitigation future: SELECT FOR UPDATE partout (non v0.1).
    if is_no_op_change(&before, &changes) {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok(before);
    }

    // Story 72-6a (#2083, D2-D3) : un client qui a des factures émises le reste.
    // Après le verrou de version et le no-op, avant l'UPDATE ; seule la DÉCOCHE
    // est refusée (un non-client à factures se modifie, et se coche, comme avant).
    // Le décompte lit la société du contact (`before.company_id`), sans verrou :
    // aucun cycle de verrous avec la validation d'une facture (D9, E3 assumé).
    if before.is_client && !changes.is_client {
        let count =
            crate::repositories::invoices::count_issued_by_contact(&mut *tx, before.company_id, id)
                .await?;
        if count > 0 {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::ContactClientHasInvoices { count });
        }
    }

    let display = crate::entities::contact::derive_contact_address_display(
        changes.address_street.as_deref(),
        changes.address_building.as_deref(),
        changes.address_postal_code.as_deref(),
        changes.address_city.as_deref(),
    );
    // Story 22-1 (D2) : la canonique suit la valeur, dans le même UPDATE.
    let (client_number, client_number_canonical) =
        client_number_columns(changes.client_number.as_deref());
    let rows = sqlx::query(
        "UPDATE contacts SET contact_type = ?, name = ?, first_name = ?, last_name = ?, is_client = ?, is_supplier = ?, \
         address = ?, address_street = ?, address_building = ?, address_postal_code = ?, \
         address_city = ?, address_country = ?, \
         email = ?, phone = ?, ide_number = ?, vat_number = ?, client_number = ?, \
         client_number_canonical = ?, \
         default_payment_terms = ?, default_payment_terms_days = ?, language = ?, salutation = ?, \
         version = version + 1 \
         WHERE id = ? AND version = ? AND active = TRUE",
    )
    .bind(changes.contact_type)
    .bind(&changes.name)
    .bind(&changes.first_name)
    .bind(&changes.last_name)
    .bind(changes.is_client)
    .bind(changes.is_supplier)
    .bind(&display)
    .bind(&changes.address_street)
    .bind(&changes.address_building)
    .bind(&changes.address_postal_code)
    .bind(&changes.address_city)
    .bind(&changes.address_country)
    .bind(&changes.email)
    .bind(&changes.phone)
    .bind(&changes.ide_number)
    .bind(&changes.vat_number)
    .bind(&client_number)
    .bind(&client_number_canonical)
    .bind(&changes.default_payment_terms)
    .bind(changes.default_payment_terms_days)
    .bind(changes.language)
    .bind(changes.salutation)
    .bind(id)
    .bind(version)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows == 0 {
        // Défensif : race theorique entre le SELECT et l'UPDATE.
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }

    let after = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

    // Audit log avec wrapper {before, after} (pattern Story 3.5 update).
    let audit_details = serde_json::json!({
        "before": contact_snapshot_json(&before),
        "after": contact_snapshot_json(&after),
    });
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "contact.updated".to_string(),
            "contact".to_string(),
            id,
            Some(audit_details),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(after)
}

/// Story 72-6b (#2083, D1) — valider une facture **pose** le rôle « client » de
/// son contact. Appelée par `invoices::validate_invoice` dans sa transaction,
/// entre l'`UPDATE` de la facture et l'audit `invoice.validated` ; elle prend une
/// **transaction**, jamais le pool : la pose ne survit pas à un refus.
///
/// Lecture **verrouillante** (`FOR UPDATE`, lecture courante, jamais l'instantané
/// de la transaction, E2 et E5). Contact absent de la société : `Ok(false)`
/// (branche défensive, l'étape 6 de la validation refuse avant). Rôle déjà posé :
/// `Ok(false)`, ni version ni audit. Sinon `is_client = TRUE`, `version + 1`, une
/// ligne `contact.updated` (`before`/`after`, `cause: "invoice.validated"`,
/// `invoiceId`) au nom de l'utilisateur, et `Ok(true)`. Aucun filtre `active` : un
/// contact archivé qui reçoit une facture est un client de l'histoire. Ne retire
/// jamais le rôle.
pub async fn ensure_client_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    contact_id: i64,
    invoice_id: i64,
    acteur: Acteur,
) -> Result<bool, DbError> {
    let before = sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(format!(
        "{FIND_BY_ID_SQL} AND company_id = ? FOR UPDATE"
    )))
    .bind(contact_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let Some(before) = before else {
        return Ok(false);
    };
    if before.is_client {
        return Ok(false);
    }
    sqlx::query(
        "UPDATE contacts SET is_client = TRUE, version = version + 1 WHERE id = ? AND company_id = ?",
    )
    .bind(contact_id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let after = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(contact_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
    let details = serde_json::json!({
        "before": contact_snapshot_json(&before),
        "after": contact_snapshot_json(&after),
        "cause": "invoice.validated",
        "invoiceId": invoice_id,
    });
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "contact.updated".to_string(),
            "contact".to_string(),
            contact_id,
            Some(details),
        ),
    )
    .await?;
    Ok(true)
}

/// Archive un contact (active = false). Verrouillage optimiste + audit log.
/// Retourne `IllegalStateTransition` si le contact est déjà archivé.
pub async fn archive(
    pool: &MySqlPool,
    id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<Contact, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Pré-check : existence + pas déjà archivé (état courant) avant l'UPDATE.
    let current_opt = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

    match current_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(c) if !c.active => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::IllegalStateTransition(
                "contact déjà archivé".into(),
            ));
        }
        Some(c) if c.version != version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(_) => {}
    }

    let rows = sqlx::query(
        "UPDATE contacts SET active = FALSE, version = version + 1 \
         WHERE id = ? AND version = ?",
    )
    .bind(id)
    .bind(version)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }

    let contact = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

    // Audit log (snapshot direct, pattern Story 3.5 archive).
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "contact.archived".to_string(),
            "contact".to_string(),
            id,
            Some(contact_snapshot_json(&contact)),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(contact)
}

/// Réactive un contact archivé (#2304) : `active = TRUE`, `version + 1`, une ligne
/// d'audit `contact.reactivated`, dans la même transaction. Rien d'autre ne change :
/// ni l'IDE (unique archivés compris, donc libre), ni les personnes de contact.
///
/// Dans l'ordre : contact absent ou d'une autre société → [`DbError::NotFound`] ;
/// version périmée → [`DbError::OptimisticLockConflict`], **avant** le no-op (comme
/// `accounts::reactivate`) ; déjà actif → rendu tel quel, ni version ni audit ;
/// numéro de client porté par un contact actif → [`DbError::ContactClientNumberTaken`],
/// qui nomme ce contact, sans rien écrire.
///
/// Les deux colonnes du numéro sont **recalculées**, jamais recopiées : la canonique
/// d'un archivé peut être vide ou périmée (`backfill::backfill_client_number_canonical`
/// saute un archivé trop long), et le contact échapperait à l'unicité.
///
/// Le porteur se cherche par une lecture simple : un numéro pris au même instant est
/// refusé par la contrainte `uq_contacts_company_client_number` à l'`UPDATE`.
pub async fn reactivate(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<Contact, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let before = sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(format!(
        "{FIND_BY_ID_SQL} AND company_id = ? FOR UPDATE"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?;
    let Some(before) = before else {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::NotFound);
    };
    if before.version != version {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }
    if before.active {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok(before);
    }

    let (client_number, client_number_canonical) =
        client_number_columns(before.client_number.as_deref());
    if let Some(canonical) = &client_number_canonical {
        let holder = sqlx::query_as::<_, (i64, String, String)>(
            "SELECT id, name, client_number FROM contacts \
             WHERE company_id = ? AND client_number_uniq = ? AND id <> ?",
        )
        .bind(company_id)
        .bind(canonical)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if let Some((contact_id, contact_name, client_number)) = holder {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::ContactClientNumberTaken {
                contact_id,
                contact_name,
                client_number,
            });
        }
    }

    sqlx::query(
        "UPDATE contacts SET active = TRUE, client_number = ?, client_number_canonical = ?, \
         version = version + 1 WHERE id = ? AND company_id = ?",
    )
    .bind(&client_number)
    .bind(&client_number_canonical)
    .bind(id)
    .bind(company_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let contact = sqlx::query_as::<_, Contact>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "contact.reactivated".to_string(),
            "contact".to_string(),
            id,
            Some(contact_snapshot_json(&contact)),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(contact)
}

// ---------------------------------------------------------------------------
// Tests d'intégration DB (Story 4.1)
// ---------------------------------------------------------------------------
//
// Pattern identique à `accounts::tests` (Story 3.5) : pool réel via
// DATABASE_URL, helpers privés dupliqués (get_admin_user_id 4e copie,
// décision documentée spec 3.5 L1), cleanup par préfixe "TestContact" sur
// `name` pour éviter les collisions cross-tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::contact::ContactType;

    async fn test_pool() -> MySqlPool {
        dotenvy::dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL required for DB tests");
        MySqlPool::connect(&url).await.expect("DB connect failed")
    }

    async fn get_company_id(pool: &MySqlPool) -> i64 {
        let row: (i64,) = sqlx::query_as("SELECT id FROM companies LIMIT 1")
            .fetch_one(pool)
            .await
            .expect("need at least one company in DB for tests");
        row.0
    }

    async fn get_admin_user_id(pool: &MySqlPool) -> i64 {
        let row: (i64,) = sqlx::query_as("SELECT id FROM users WHERE role = 'Admin' LIMIT 1")
            .fetch_one(pool)
            .await
            .expect("need at least one Admin user in DB for tests");
        row.0
    }

    async fn cleanup_test_contacts(pool: &MySqlPool, company_id: i64) {
        sqlx::query("DELETE FROM contacts WHERE company_id = ? AND name LIKE 'TestContact%'")
            .bind(company_id)
            .execute(pool)
            .await
            .ok();
    }

    fn new_contact(company_id: i64, name: &str) -> NewContact {
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Entreprise,
            name: name.to_string(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: crate::entities::contact::Salutation::Neutre,
        }
    }

    #[tokio::test]
    async fn test_create_and_find() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact 001"),
        )
        .await
        .unwrap();
        assert_eq!(contact.name, "TestContact 001");
        assert_eq!(contact.contact_type, ContactType::Entreprise);
        assert!(contact.is_client);
        assert!(contact.active);
        assert_eq!(contact.version, 1);

        let found = find_by_id(&pool, contact.id).await.unwrap();
        assert!(found.is_some());

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_create_writes_audit_log() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Audit"),
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "contact", contact.id, 10)
            .await
            .unwrap();
        let created_audit = entries
            .iter()
            .find(|e| e.action == "contact.created")
            .expect("audit entry contact.created must exist");

        assert_eq!(created_audit.user_id, admin_user_id);
        assert_eq!(created_audit.entity_type, "contact");
        assert_eq!(created_audit.entity_id, contact.id);

        let details = created_audit.details_json.as_ref().unwrap();
        // Snapshot direct : pas de wrapper.
        assert!(details.get("before").is_none());
        assert!(details.get("after").is_none());
        assert_eq!(
            details.get("name").and_then(|v| v.as_str()),
            Some("TestContact Audit")
        );
        assert_eq!(
            details.get("companyId").and_then(|v| v.as_i64()),
            Some(company_id)
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_create_rejects_duplicate_ide() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact IDE A");
        a.ide_number = Some("CHE109322551".into());
        create(&pool, Acteur::utilisateur(admin_user_id), a)
            .await
            .unwrap();

        let mut b = new_contact(company_id, "TestContact IDE B");
        b.ide_number = Some("CHE109322551".into());
        let err = create(&pool, Acteur::utilisateur(admin_user_id), b)
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::UniqueConstraintViolation(_)));

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_create_allows_null_ide_duplicates() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Null A"),
        )
        .await
        .unwrap();
        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Null B"),
        )
        .await
        .unwrap();
        // NULL distinct dans l'index UNIQUE MariaDB.

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_create_stores_normalized_ide() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let mut n = new_contact(company_id, "TestContact MWST");
        n.ide_number = Some("CHE109322551".into());
        let contact = create(&pool, Acteur::utilisateur(admin_user_id), n)
            .await
            .unwrap();

        assert_eq!(contact.ide_number, Some("CHE109322551".to_string()));
        assert_eq!(contact.ide_number.as_ref().unwrap().len(), 12);

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_update_optimistic_lock() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Lock"),
        )
        .await
        .unwrap();

        let updated = update(
            &pool,
            contact.id,
            contact.version,
            Acteur::utilisateur(admin_user_id),
            ContactUpdate {
                vat_number: None,
                contact_type: ContactType::Personne,
                name: "TestContact Lock Updated".into(),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: true,
                address: None,
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: None,
                default_payment_terms_days: None,
                language: None,
                salutation: crate::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .unwrap();
        assert_eq!(updated.name, "TestContact Lock Updated");
        assert_eq!(updated.version, 2);
        assert!(updated.is_supplier);

        let err = update(
            &pool,
            contact.id,
            1,
            Acteur::utilisateur(admin_user_id),
            ContactUpdate {
                vat_number: None,
                contact_type: ContactType::Personne,
                name: "Should Fail".into(),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: false,
                address: None,
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: None,
                default_payment_terms_days: None,
                language: None,
                salutation: crate::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::OptimisticLockConflict));

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_update_writes_audit_log_with_wrapper() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Before"),
        )
        .await
        .unwrap();

        let updated = update(
            &pool,
            contact.id,
            contact.version,
            Acteur::utilisateur(admin_user_id),
            ContactUpdate {
                vat_number: None,
                contact_type: ContactType::Personne,
                name: "TestContact After".into(),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: false,
                address: None,
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: None,
                default_payment_terms_days: None,
                language: None,
                salutation: crate::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "contact", updated.id, 10)
            .await
            .unwrap();
        let update_audit = entries
            .iter()
            .find(|e| e.action == "contact.updated")
            .expect("audit entry contact.updated must exist");

        let details = update_audit.details_json.as_ref().unwrap();
        let before = details.get("before").expect("wrapper must have 'before'");
        let after = details.get("after").expect("wrapper must have 'after'");
        assert_eq!(
            before.get("name").and_then(|v| v.as_str()),
            Some("TestContact Before")
        );
        assert_eq!(
            after.get("name").and_then(|v| v.as_str()),
            Some("TestContact After")
        );
        assert_eq!(
            before.get("contactType").and_then(|v| v.as_str()),
            Some("Entreprise")
        );
        assert_eq!(
            after.get("contactType").and_then(|v| v.as_str()),
            Some("Personne")
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_update_rejects_archived_contact() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact ToArch"),
        )
        .await
        .unwrap();
        let archived = archive(
            &pool,
            contact.id,
            contact.version,
            Acteur::utilisateur(admin_user_id),
        )
        .await
        .unwrap();

        let err = update(
            &pool,
            archived.id,
            archived.version,
            Acteur::utilisateur(admin_user_id),
            ContactUpdate {
                vat_number: None,
                contact_type: ContactType::Entreprise,
                name: "Should Fail".into(),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: false,
                address: None,
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: None,
                default_payment_terms_days: None,
                language: None,
                salutation: crate::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)));

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_archive_sets_inactive_and_writes_audit() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Arch"),
        )
        .await
        .unwrap();
        assert!(contact.active);

        let archived = archive(
            &pool,
            contact.id,
            contact.version,
            Acteur::utilisateur(admin_user_id),
        )
        .await
        .unwrap();
        assert!(!archived.active);
        assert_eq!(archived.version, 2);

        let entries = audit_log::find_by_entity(&pool, "contact", archived.id, 10)
            .await
            .unwrap();
        let archive_audit = entries
            .iter()
            .find(|e| e.action == "contact.archived")
            .expect("audit entry contact.archived must exist");

        let details = archive_audit.details_json.as_ref().unwrap();
        assert!(details.get("before").is_none());
        assert_eq!(details.get("active").and_then(|v| v.as_bool()), Some(false));

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_archive_rejects_already_archived() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact DoubleArch"),
        )
        .await
        .unwrap();
        let archived = archive(
            &pool,
            contact.id,
            contact.version,
            Acteur::utilisateur(admin_user_id),
        )
        .await
        .unwrap();

        let err = archive(
            &pool,
            archived.id,
            archived.version,
            Acteur::utilisateur(admin_user_id),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)));

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_filter_by_contact_type() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let mut p1 = new_contact(company_id, "TestContact Personne 1");
        p1.contact_type = ContactType::Personne;
        create(&pool, Acteur::utilisateur(admin_user_id), p1)
            .await
            .unwrap();

        let e1 = new_contact(company_id, "TestContact Entreprise 1");
        create(&pool, Acteur::utilisateur(admin_user_id), e1)
            .await
            .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                contact_type: Some(ContactType::Entreprise),
                search: Some("TestContact".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            result
                .items
                .iter()
                .all(|c| c.contact_type == ContactType::Entreprise)
        );
        assert!(
            result
                .items
                .iter()
                .any(|c| c.name == "TestContact Entreprise 1")
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_filter_by_is_client() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let mut client = new_contact(company_id, "TestContact ClientOnly");
        client.is_client = true;
        client.is_supplier = false;
        create(&pool, Acteur::utilisateur(admin_user_id), client)
            .await
            .unwrap();

        let mut supplier = new_contact(company_id, "TestContact SupplierOnly");
        supplier.is_client = false;
        supplier.is_supplier = true;
        create(&pool, Acteur::utilisateur(admin_user_id), supplier)
            .await
            .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                is_client: Some(true),
                search: Some("TestContact".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            result
                .items
                .iter()
                .any(|c| c.name == "TestContact ClientOnly")
        );
        assert!(result.items.iter().all(|c| c.is_client));

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_filter_by_search_name() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Alpha SA"),
        )
        .await
        .unwrap();
        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Beta GmbH"),
        )
        .await
        .unwrap();
        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Gamma Srl"),
        )
        .await
        .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("Beta".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(result.items.iter().any(|c| c.name.contains("Beta")));
        assert!(!result.items.iter().any(|c| c.name.contains("Alpha")));
        assert!(!result.items.iter().any(|c| c.name.contains("Gamma")));

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 7-4 / KF-005 / T9.2 — adapté du précédent
    /// `test_filter_escape_like_wildcard` qui vérifiait l'échappement
    /// applicatif du `%` dans la clause LIKE.
    ///
    /// Sémantique nouvelle (BOOLEAN MODE) : `%` est remplacé par une espace
    /// par `escape_boolean_ft` (liste de 12 caractères, #2074). Le test
    /// vérifie que (i) la query passe sans erreur SQL et (ii) seul
    /// `"TestContact 100% Promo"` est trouvé via le token `100` (puis match
    /// `100*` du prefix wildcard).
    #[tokio::test]
    async fn test_search_handles_special_chars() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact 100% Promo"),
        )
        .await
        .unwrap();
        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Other"),
        )
        .await
        .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("100%".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(result.items.iter().any(|c| c.name.contains("100% Promo")));
        assert!(!result.items.iter().any(|c| c.name.contains("Other")));

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// **Story 22-2b (#301) — l'IDE est cherchable, branche COURANTE.**
    ///
    /// Le terme survit à `escape_boolean_ft` : la requête emprunte le bras
    /// `MATCH … OR LIKE`. C'est le chemin de la sonde anti-doublon.
    ///
    /// ⚠️ Le terme est la forme **normalisée** — la colonne stocke
    /// `CHE109322551` sur 12 caractères et le `LIKE` porte sur le terme brut.
    /// La forme imprimée sur une facture ne remonte donc **rien**, ce que la
    /// seconde assertion fige pour qu'on ne promette pas l'inverse au manuel.
    #[tokio::test]
    async fn search_finds_contact_by_ide_number() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let mut porteur = new_contact(company_id, "TestContact Porteur IDE");
        porteur.ide_number = Some("CHE109322551".into());
        create(&pool, Acteur::utilisateur(admin_user_id), porteur)
            .await
            .unwrap();

        let cherche = |terme: &str| ContactListQuery {
            search: Some(terme.to_string()),
            limit: 100,
            ..Default::default()
        };

        let normalise = list_by_company_paginated(&pool, company_id, cherche("CHE109322551"))
            .await
            .unwrap();
        assert_eq!(
            normalise.total, 1,
            "la forme normalisée doit remonter son porteur"
        );

        let formate = list_by_company_paginated(&pool, company_id, cherche("CHE-109.322.551"))
            .await
            .unwrap();
        assert_eq!(
            formate.total, 0,
            "la forme SÉPARÉE ne remonte rien : le libellé de recherche et le manuel doivent dire « sans séparateurs »"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// **Story 22-2b (#301) — l'IDE est cherchable, branche `escaped.is_empty()`.**
    ///
    /// ⚠️ **C'est la branche que rien n'exerçait dans ce dépôt.**
    /// `test_search_handles_special_chars` ne la couvre pas : il cherche
    /// `100%`, dont le terme nettoyé (`100`) n'est pas vide et emprunte
    /// l'autre bras. Il faut un terme **intégralement** composé des douze
    /// caractères remplacés par `escape_boolean_ft`.
    ///
    /// Sans `ide_number` dans CETTE branche, la recherche cesserait
    /// **silencieusement** de chercher l'IDE dès que le terme n'est fait que
    /// d'opérateurs.
    #[tokio::test]
    async fn search_covers_ide_in_the_empty_escaped_branch() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        assert!(
            crate::util::search::escape_boolean_ft("***").is_empty(),
            "le montage suppose un terme qui s'effondre — sinon ce test exercerait l'autre branche sans le dire"
        );

        let mut porteur = new_contact(company_id, "TestContact Etoiles");
        porteur.ide_number = Some("CHE116281838".into());
        create(&pool, Acteur::utilisateur(admin_user_id), porteur)
            .await
            .unwrap();

        // Le fragment `1162` ne survivrait pas seul à cette branche : on vérifie
        // qu'un terme d'opérateurs n'explose pas et ne remonte rien d'absurde.
        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("***".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(result.total, 0, "aucun champ ne contient la chaîne `***`");

        // Et la clause `ide_number LIKE` est bien poussée dans CE bras : un
        // fragment d'IDE, avec un terme qui s'effondre lui aussi, le prouve.
        let mut second = new_contact(company_id, "TestContact Tilde");
        // ⚠️ 12 caractères exactement — la colonne est un `VARCHAR(12)`.
        second.ide_number = Some("CHE~11628183".into());
        create(&pool, Acteur::utilisateur(admin_user_id), second)
            .await
            .unwrap();
        let par_ide = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("~".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(
            par_ide.total, 1,
            "la branche `escaped.is_empty()` doit chercher `ide_number` — sans elle, silence total"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// **Story 22-2b (#301) — preuve 9 d'AC-b1 : la fenêtre est assez large.**
    ///
    /// La sonde demande `limit: 20` pour que le doublon exact entre dans la
    /// fenêtre : à `limit: 5`, le tri **alphabétique** du serveur évincerait
    /// `Jean Zwahlen`, défaut fondateur de la Story 22-2.
    ///
    /// ⚠️ **Ce que ce test N'établit PAS, et la nuance est tout le sujet.**
    /// Il prouve que 20 suffit *pour sa fixture de six lignes*. Il ne prouve
    /// pas que la fenêtre est « assez large » en général, et elle ne l'est
    /// pas : le tri serveur reste alphabétique, sans aucun `ORDER BY MATCH(…)`
    /// de pertinence. Au-delà de 20 contacts partageant un token du terme, le
    /// doublon exact **n'entre pas dans la fenêtre**, et aucun classement
    /// client ne peut le rattraper — `rank` réordonne ce qu'il reçoit, il ne
    /// l'étend pas. Limite reproduite sur 25 sociétés en `Sàrl` et assumée
    /// (D-b12), résidu de l'issue #315 dont la correction — le tri par
    /// pertinence — touche un chemin partagé par quatre repositories.
    ///
    /// ⚠️ Ce test porte sur la **requête** — sémantique OU inclusif, tri, taille
    /// de fenêtre. Le **classement**, lui, est prouvé côté TypeScript
    /// (`duplicate-probe.test.ts`) : un test Rust ne peut pas appeler `rank`.
    #[tokio::test]
    async fn search_window_is_wide_enough_for_the_exact_duplicate() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        for nom in [
            "TestContact Jean Bernard",
            "TestContact Jean Dupont",
            "TestContact Jean Favre",
            "TestContact Jean Martin",
            "TestContact Jean Rochat",
            "TestContact Jean Zwahlen",
        ] {
            create(
                &pool,
                Acteur::utilisateur(admin_user_id),
                new_contact(company_id, nom),
            )
            .await
            .unwrap();
        }

        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("Jean Zwahlen".into()),
                limit: 20,
                ..Default::default()
            },
        )
        .await
        .unwrap();

        assert_eq!(result.total, 6, "OU inclusif — un seul token commun suffit");
        assert_eq!(result.items.len(), 6, "la fenêtre de 20 les rend tous");
        assert!(
            result.items.iter().any(|c| c.name.contains("Zwahlen")),
            "le doublon exact DOIT être dans la fenêtre : c'est ce que `limit: 20` achète, et ce que `limit: 5` perdrait"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 30-2b (AC14) — la recherche que compose `searchTermsFor` pour un
    /// créancier « Müller » (`mueller müller muller`, un « OU » de mots) rend les
    /// trois graphies : la collation de `contacts.name` confond `ü` et `u`, et la
    /// variante `mueller` ramène la forme développée. Le classement et le filtre
    /// d'éligibilité se prouvent côté TypeScript (`supplier-proposals.test.ts`).
    #[tokio::test]
    async fn search_terms_for_mueller_find_the_three_spellings() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        for nom in [
            "TestContact Müller AG",
            "TestContact Mueller AG",
            "TestContact Muller SA",
        ] {
            create(
                &pool,
                Acteur::utilisateur(admin_user_id),
                new_contact(company_id, nom),
            )
            .await
            .unwrap();
        }

        let result = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("mueller müller muller".into()),
                limit: 20,
                ..Default::default()
            },
        )
        .await
        .unwrap();

        for nom in ["Müller AG", "Mueller AG", "Muller SA"] {
            assert!(
                result.items.iter().any(|c| c.name.ends_with(nom)),
                "{nom} absent : {:?}",
                result.items.iter().map(|c| &c.name).collect::<Vec<_>>()
            );
        }

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Régression detector inversé pour KF-005 v0.1 : asserte que la recherche
    /// par fragment-mid-word est PERDUE en BOOLEAN MODE + prefix wildcard.
    /// Si une future migration MariaDB ajoute le suffix wildcard support,
    /// ou si Kesh migre vers Sphinx/Manticore (v0.3+), OU si la config
    /// `innodb_ft_min_token_size=1` est appliquée, ce test FAILERA et
    /// devra être inversé pour asserter le nouveau comportement (match attendu).
    #[tokio::test]
    async fn test_search_no_longer_matches_mid_word() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Camargo Associes"),
        )
        .await
        .unwrap();

        // « argo » est un fragment mid-word de « Camargo » → 0 résultat
        // attendu (régression v0.1 documentée KF-005).
        let mid = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("argo".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(
            mid.total, 0,
            "régression mid-word search documentée : `argo` ne doit plus matcher `Camargo`"
        );

        // Préfixe `camar` matche bien (sémantique préservée).
        let prefix = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("camar".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            prefix.items.iter().any(|c| c.name.contains("Camargo")),
            "préfixe `camar` doit matcher `Camargo` via FULLTEXT prefix wildcard"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_list_sort_order_all_variants() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Charlie"),
        )
        .await
        .unwrap();
        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Alpha"),
        )
        .await
        .unwrap();
        create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Bravo"),
        )
        .await
        .unwrap();

        // Name ASC
        let asc = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("TestContact".into()),
                sort_by: ContactSortBy::Name,
                sort_direction: SortDirection::Asc,
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let asc_names: Vec<_> = asc.items.iter().map(|c| c.name.as_str()).collect();
        let a_pos = asc_names.iter().position(|n| n.contains("Alpha")).unwrap();
        let b_pos = asc_names.iter().position(|n| n.contains("Bravo")).unwrap();
        let c_pos = asc_names
            .iter()
            .position(|n| n.contains("Charlie"))
            .unwrap();
        assert!(a_pos < b_pos && b_pos < c_pos);

        // Name DESC
        let desc = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("TestContact".into()),
                sort_by: ContactSortBy::Name,
                sort_direction: SortDirection::Desc,
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        let desc_names: Vec<_> = desc.items.iter().map(|c| c.name.as_str()).collect();
        let cd = desc_names
            .iter()
            .position(|n| n.contains("Charlie"))
            .unwrap();
        let ad = desc_names.iter().position(|n| n.contains("Alpha")).unwrap();
        assert!(cd < ad);

        // CreatedAt ASC — garantit que le tri ne crash pas.
        let created_asc = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("TestContact".into()),
                sort_by: ContactSortBy::CreatedAt,
                sort_direction: SortDirection::Asc,
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(created_asc.items.len(), desc.items.len());

        // UpdatedAt DESC — couvre le variant whitelist (P34).
        let updated_desc = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("TestContact".into()),
                sort_by: ContactSortBy::UpdatedAt,
                sort_direction: SortDirection::Desc,
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(updated_desc.items.len(), desc.items.len());

        cleanup_test_contacts(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_archived_excluded_by_default() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let active = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Active"),
        )
        .await
        .unwrap();
        let to_arch = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact ToArchive"),
        )
        .await
        .unwrap();
        archive(
            &pool,
            to_arch.id,
            to_arch.version,
            Acteur::utilisateur(admin_user_id),
        )
        .await
        .unwrap();

        let default_list = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("TestContact".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(default_list.items.iter().any(|c| c.id == active.id));
        assert!(!default_list.items.iter().any(|c| c.id == to_arch.id));

        let full_list = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("TestContact".into()),
                include_archived: true,
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(full_list.items.iter().any(|c| c.id == to_arch.id));

        cleanup_test_contacts(&pool, company_id).await;
    }

    fn contact_to_update(c: &Contact) -> ContactUpdate {
        ContactUpdate {
            vat_number: c.vat_number.clone(),
            contact_type: c.contact_type,
            name: c.name.clone(),
            first_name: None,
            last_name: None,
            is_client: c.is_client,
            is_supplier: c.is_supplier,
            address: c.address.clone(),
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: c.email.clone(),
            phone: c.phone.clone(),
            ide_number: c.ide_number.clone(),
            client_number: c.client_number.clone(),
            default_payment_terms: c.default_payment_terms.clone(),
            default_payment_terms_days: c.default_payment_terms_days,
            language: c.language,
            salutation: c.salutation,
        }
    }

    /// Story 21-1 (#245) : aller-retour du délai de paiement en jours +
    /// modification ISOLÉE du champ → version bumpée (preuve de l'extension
    /// `is_no_op_change`, sinon le changement serait silencieusement ignoré),
    /// puis re-soumission identique → no-op KF-004 (version inchangée).
    #[tokio::test]
    async fn payment_terms_days_roundtrip_and_isolated_update_bumps_version() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);

        let mut new = new_contact(company_id, "TestContact PTD 21-1");
        new.default_payment_terms_days = Some(30);
        let created = create(&pool, user_id, new).await.unwrap();
        assert_eq!(created.default_payment_terms_days, Some(30));

        let found = find_by_id(&pool, created.id).await.unwrap().unwrap();
        assert_eq!(found.default_payment_terms_days, Some(30));

        // Modification isolée du seul champ jours → PAS un no-op.
        let mut changes = contact_to_update(&found);
        changes.default_payment_terms_days = Some(60);
        let updated = update(&pool, found.id, found.version, user_id, changes)
            .await
            .unwrap();
        assert_eq!(updated.default_payment_terms_days, Some(60));
        assert_eq!(
            updated.version,
            found.version + 1,
            "un changement isolé de default_payment_terms_days doit bumper la version"
        );

        // Review Pass 1 AA-2 : l'audit `contact.updated` est bien écrit pour
        // ce changement isolé (pas seulement déduit du bump de version).
        let audit_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'contact' AND entity_id = ? AND action = 'contact.updated'",
        )
        .bind(found.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(audit_count, 1, "1 entrée audit pour l'update isolé");

        // Payload identique re-soumis → no-op KF-004.
        let noop = contact_to_update(&updated);
        let after = update(&pool, updated.id, updated.version, user_id, noop)
            .await
            .unwrap();
        assert_eq!(after.version, updated.version, "no-op : version inchangée");
    }

    /// KF-004 : payload identique à l'état persisté → pas de bump version,
    /// `updated_at` inchangé, **aucune entrée audit_log `contact.updated`**.
    #[tokio::test]
    async fn update_no_op_returns_unchanged_entity_no_audit() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let mut new = new_contact(company_id, "TestContact NoOp");
        new.address = Some("Rue 1".into());
        new.email = Some("a@b.ch".into());
        let contact = create(&pool, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();
        let version_initial = contact.version;
        let updated_at_initial = contact.updated_at;

        let result = update(
            &pool,
            contact.id,
            version_initial,
            Acteur::utilisateur(admin_user_id),
            contact_to_update(&contact),
        )
        .await
        .unwrap();

        assert_eq!(
            result.version, version_initial,
            "version doit être inchangée"
        );
        assert_eq!(
            result.updated_at, updated_at_initial,
            "updated_at doit être inchangé"
        );
        assert_eq!(result.name, contact.name);

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'contact' AND entity_id = ? AND action = 'contact.updated'",
        )
        .bind(contact.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            count.0, 0,
            "aucune entrée audit_log contact.updated ne doit exister"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// KF-004 régression : modifier un seul champ doit toujours bumper version
    /// et écrire l'entrée audit_log.
    #[tokio::test]
    async fn update_partial_change_bumps_version() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_contacts(&pool, company_id).await;

        let contact = create(
            &pool,
            Acteur::utilisateur(admin_user_id),
            new_contact(company_id, "TestContact Partial"),
        )
        .await
        .unwrap();
        let version_initial = contact.version;

        let mut changes = contact_to_update(&contact);
        changes.name = "TestContact Partial Renamed".into();

        let result = update(
            &pool,
            contact.id,
            version_initial,
            Acteur::utilisateur(admin_user_id),
            changes,
        )
        .await
        .unwrap();
        assert_eq!(result.version, version_initial + 1);
        assert_eq!(result.name, "TestContact Partial Renamed");

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'contact' AND entity_id = ? AND action = 'contact.updated'",
        )
        .bind(contact.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count.0, 1);

        cleanup_test_contacts(&pool, company_id).await;
    }

    // -----------------------------------------------------------------------
    // Story 16-3b (#151) — numéro de client
    // -----------------------------------------------------------------------

    /// AC2 + AC2-ter : le champ traverse le repository sans se perdre, et une
    /// modification portant sur LUI SEUL est réellement écrite.
    ///
    /// L'aller-retour passe délibérément par **`find_by_id`** et non par
    /// `list` : `FIND_BY_ID_SQL` duplique `COLUMNS` mot pour mot, et l'oubli du
    /// champ dans cette seule chaîne compile, laisse `list` au vert et rend
    /// `find_by_id` silencieusement amnésique.
    ///
    /// Le contrôle de `version` n'est pas décoratif : sans `client_number` dans
    /// `is_no_op_change`, `update` rollback et retourne `Ok(before)` — un
    /// `200 OK` sans écriture. Seule la version distingue les deux cas.
    #[tokio::test]
    async fn client_number_roundtrip_and_isolated_update_bumps_version() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut new = new_contact(company_id, "TestContact CN Roundtrip");
        new.client_number = Some("CLI-RT-0001".into());
        let created = create(&pool, user_id, new).await.unwrap();
        assert_eq!(created.client_number.as_deref(), Some("CLI-RT-0001"));

        let found = find_by_id(&pool, created.id).await.unwrap().unwrap();
        assert_eq!(
            found.client_number.as_deref(),
            Some("CLI-RT-0001"),
            "find_by_id doit relire le numéro (FIND_BY_ID_SQL duplique COLUMNS)"
        );

        // Modification du SEUL numéro — le geste central de la story.
        let mut changes = contact_to_update(&found);
        changes.client_number = Some("CLI-RT-0002".into());
        let updated = update(&pool, found.id, found.version, user_id, changes)
            .await
            .unwrap();
        assert_eq!(updated.client_number.as_deref(), Some("CLI-RT-0002"));
        assert_eq!(
            updated.version,
            found.version + 1,
            "un changement isolé du numéro doit bumper la version — sinon il a été \
             classé no-op et l'UPDATE n'a jamais eu lieu"
        );

        let reread = find_by_id(&pool, updated.id).await.unwrap().unwrap();
        assert_eq!(reread.client_number.as_deref(), Some("CLI-RT-0002"));

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC1 cas 1 : deux contacts **actifs** de la même société ne peuvent pas
    /// porter le même numéro.
    #[tokio::test]
    async fn client_number_rejects_duplicate_between_active_contacts() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN Dup A");
        a.client_number = Some("CLI-DUP-1".into());
        create(&pool, user_id, a).await.unwrap();

        let mut b = new_contact(company_id, "TestContact CN Dup B");
        b.client_number = Some("CLI-DUP-1".into());
        let err = create(&pool, user_id, b).await.unwrap_err();
        assert!(
            matches!(err, DbError::UniqueConstraintViolation(_)),
            "attendu UniqueConstraintViolation, obtenu {err:?}"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC1 cas 2 : plusieurs `NULL` coexistent. C'est l'invariant dont dépend
    /// toute la décision D2 — s'il tombait, la majorité du parc, qui n'aura
    /// jamais de numéro, deviendrait insaisissable.
    #[tokio::test]
    async fn client_number_allows_multiple_nulls() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let a = create(
            &pool,
            user_id,
            new_contact(company_id, "TestContact CN Null A"),
        )
        .await
        .unwrap();
        let b = create(
            &pool,
            user_id,
            new_contact(company_id, "TestContact CN Null B"),
        )
        .await
        .unwrap();
        assert_eq!(a.client_number, None);
        assert_eq!(b.client_number, None);

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC1 cas 3 : l'unicité est **insensible à la casse**. Depuis la Story
    /// 22-1, ce n'est plus la collation `_ci` héritée du serveur qui le tient
    /// — c'était le défaut #295, un comportement qui changeait d'installation
    /// en installation — mais la **canonique** (`canonical_key` replie la
    /// casse), comparée en collation binaire explicite. Le comportement
    /// observable est le même ; le mécanisme, non.
    #[tokio::test]
    async fn client_number_uniqueness_is_case_insensitive() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN Case A");
        a.client_number = Some("CLI-CASE-1".into());
        create(&pool, user_id, a).await.unwrap();

        let mut b = new_contact(company_id, "TestContact CN Case B");
        b.client_number = Some("cli-case-1".into());
        let err = create(&pool, user_id, b).await.unwrap_err();
        assert!(
            matches!(err, DbError::UniqueConstraintViolation(_)),
            "la collation _ci doit rendre CLI-CASE-1 et cli-case-1 identiques, obtenu {err:?}"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 22-1, AC3 cas neuf 1 : la **composition Unicode** ne distingue
    /// plus. `CLÉ-1` saisi en NFC (macOS enverrait la forme NFD) et sa forme
    /// décomposée `CLE`+U+0301`-1` sont deux séquences d'octets, une seule
    /// canonique — le chemin d'attaque #294 fermé, celui qu'aucun test ne
    /// couvrait (le test de casse passait sous TOUTES les collations).
    #[tokio::test]
    async fn client_number_uniqueness_folds_unicode_composition() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN NFC");
        a.client_number = Some("CL\u{00C9}-COMP-1".into()); // É précomposé (NFC)
        create(&pool, user_id, a).await.unwrap();

        let mut b = new_contact(company_id, "TestContact CN NFD");
        b.client_number = Some("CLE\u{0301}-COMP-1".into()); // E + combinant (NFD)
        let err = create(&pool, user_id, b).await.unwrap_err();
        assert!(
            matches!(err, DbError::UniqueConstraintViolation(_)),
            "NFC et NFD du même numéro doivent se percuter, obtenu {err:?}"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 22-1, AC3 cas neuf 2 : le **caractère invisible encastré** ne
    /// distingue plus. `CLI-1` et `CLI‹U+200B›-1` s'affichent identiques —
    /// fiche, liste, PDF — et le ZWSP est le résidu type d'un copier-coller
    /// depuis un courriel HTML, le geste exact que la saisie invite à faire.
    #[tokio::test]
    async fn client_number_uniqueness_sees_through_zero_width_characters() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN ZW A");
        a.client_number = Some("CLI-ZW-1".into());
        create(&pool, user_id, a).await.unwrap();

        let mut b = new_contact(company_id, "TestContact CN ZW B");
        b.client_number = Some("CLI\u{200B}-ZW-1".into());
        let err = create(&pool, user_id, b).await.unwrap_err();
        assert!(
            matches!(err, DbError::UniqueConstraintViolation(_)),
            "un ZWSP encastré ne doit pas fabriquer un numéro distinct, obtenu {err:?}"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 22-1, AC3 cas neuf 3 : **deux sociétés acceptent le même
    /// numéro** — l'unicité est par société (`company_id` en tête de la
    /// contrainte), et la canonicalisation ne doit pas l'avoir élargie.
    #[tokio::test]
    async fn client_number_same_number_coexists_across_companies() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let other_company_id: i64 = sqlx::query_scalar(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES ('TestCo CN CrossCompany', 'x', 'Pme', 'FR', 'FR') RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();

        let mut a = new_contact(company_id, "TestContact CN Cross A");
        a.client_number = Some("CLI-CROSS-1".into());
        create(&pool, user_id, a).await.unwrap();

        let mut b = new_contact(other_company_id, "TestContact CN Cross B");
        b.client_number = Some("CLI-CROSS-1".into());
        let created = create(&pool, user_id, b).await;
        // Nettoyage AVANT l'assertion : la company étrangère ne doit pas
        // survivre à un échec du test.
        sqlx::query("DELETE FROM contacts WHERE company_id = ?")
            .bind(other_company_id)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM companies WHERE id = ?")
            .bind(other_company_id)
            .execute(&pool)
            .await
            .unwrap();
        cleanup_test_contacts(&pool, company_id).await;
        assert!(
            created.is_ok(),
            "le même numéro doit coexister entre deux sociétés : {created:?}"
        );
    }

    /// Story 22-1, AC5 jambe **coexistence** : un accent DISTINGUE. `CLI-É1`
    /// et `CLI-E1` sont deux clients légitimes — c'est la fusion accidentelle
    /// sous collation UCA accent-insensible (#295) qui disparaît, pas la
    /// distinction. La jambe **collision** est tenue par le test de
    /// composition ci-dessus ; l'indépendance à la collation du serveur est
    /// STRUCTURELLE, et vérifiée par le test de collation ci-dessous.
    #[tokio::test]
    async fn client_number_accents_distinguish_two_clients() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN Acc A");
        a.client_number = Some("CLI-\u{00C9}ACC".into());
        create(&pool, user_id, a).await.unwrap();

        let mut b = new_contact(company_id, "TestContact CN Acc B");
        b.client_number = Some("CLI-EACC".into());
        let created = create(&pool, user_id, b).await;
        assert!(
            created.is_ok(),
            "CLI-ÉACC et CLI-EACC sont deux clients distincts : {created:?}"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 22-1, AC5 — le **support matériel** de l'indépendance à la
    /// collation : les deux colonnes de comparaison portent `utf8mb4_bin`
    /// EXPLICITE. C'est ce qui rend l'égalité d'index égale à l'égalité
    /// d'octets, quel que soit le défaut du serveur — sans cette déclaration,
    /// une collation UCA accent-insensible reproduirait #295 sur la colonne
    /// neuve en fusionnant `cli-é1` et `cli-e1`. Ce test rougit si la
    /// déclaration saute d'une migration future.
    #[tokio::test]
    async fn client_number_canonical_columns_carry_binary_collation() {
        let pool = test_pool().await;
        for column in ["client_number_canonical", "client_number_uniq"] {
            let collation: Option<String> = sqlx::query_scalar(
                "SELECT COLLATION_NAME FROM information_schema.COLUMNS \
                 WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'contacts' \
                 AND COLUMN_NAME = ?",
            )
            .bind(column)
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(
                collation.as_deref(),
                Some("utf8mb4_bin"),
                "{column} doit porter utf8mb4_bin explicite (AC5), obtenu {collation:?}"
            );
        }
    }

    /// Story 22-1, exception d'AC4 (D2, vacuité) : une valeur INTÉGRALEMENT
    /// invisible est « absente » — les deux colonnes valent `NULL`, le GET
    /// rend `null`. Test d'intégration au niveau repository, en DÉFENSE EN
    /// PROFONDEUR de la garde de route (`normalize_optional`) : ce chemin-ci
    /// couvre les appelants qui n'y passent pas.
    #[tokio::test]
    async fn entirely_invisible_client_number_is_stored_as_null() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN Invisible");
        a.client_number = Some("\u{200B}\u{FEFF} ".into());
        let created = create(&pool, user_id, a).await.unwrap();
        assert_eq!(
            created.client_number, None,
            "une valeur intégralement invisible est absente (D2)"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// Story 22-1, T8 — non-régression : la recherche apparie sur la valeur
    /// AFFICHÉE, pas sur la canonique. Un numéro saisi en forme décomposée est
    /// retrouvé par la graphie saisie ; la canonicalisation n'a rien changé au
    /// chemin de lecture.
    #[tokio::test]
    async fn search_matches_the_displayed_client_number() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN Search");
        a.client_number = Some("CLE\u{0301}-SRCH-1".into()); // forme décomposée, stockée telle quelle
        let created = create(&pool, user_id, a).await.unwrap();
        assert_eq!(
            created.client_number.as_deref(),
            Some("CLE\u{0301}-SRCH-1"),
            "AC4 : la séquence d'octets saisie est celle qui revient"
        );

        let found = list_by_company_paginated(
            &pool,
            company_id,
            ContactListQuery {
                search: Some("CLE\u{0301}-SRCH".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            found.items.iter().any(|c| c.id == created.id),
            "la recherche doit retrouver le numéro par sa graphie saisie"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC1 cas 4 : **l'invariant de D2-bis**, et rien d'autre ne le vérifie.
    ///
    /// La contrainte porte sur la colonne générée `client_number_uniq`, nulle
    /// dès que le contact est archivé : le numéro redevient donc attribuable.
    /// Sans cette unicité partielle, il faudrait réactiver le contact archivé pour
    /// lui retirer son numéro. La réactivation refuse, elle, un numéro repris.
    #[tokio::test]
    async fn archived_contact_releases_its_client_number() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut a = new_contact(company_id, "TestContact CN Archived");
        a.client_number = Some("CLI-ARCH-1".into());
        let created = create(&pool, user_id, a).await.unwrap();

        archive(&pool, created.id, created.version, user_id)
            .await
            .unwrap();

        let mut b = new_contact(company_id, "TestContact CN Successor");
        b.client_number = Some("CLI-ARCH-1".into());
        let successor = create(&pool, user_id, b)
            .await
            .expect("le numéro d'un contact archivé doit être réattribuable à un actif");
        assert_eq!(successor.client_number.as_deref(), Some("CLI-ARCH-1"));

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC2-bis : `contact_snapshot_json` est une liste de champs écrite à la
    /// main, non-SQL, que les listes de colonnes ne couvrent pas. Son omission
    /// rendrait l'audit aveugle à la modification du numéro **sans rien casser
    /// ni faire échouer la compilation**.
    #[tokio::test]
    async fn client_number_change_is_written_to_audit_log() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let user_id = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut new = new_contact(company_id, "TestContact CN Audit");
        new.client_number = Some("CLI-AUD-1".into());
        let created = create(&pool, user_id, new).await.unwrap();

        let mut changes = contact_to_update(&created);
        changes.client_number = Some("CLI-AUD-2".into());
        let updated = update(&pool, created.id, created.version, user_id, changes)
            .await
            .unwrap();

        let entries = audit_log::find_by_entity(&pool, "contact", updated.id, 10)
            .await
            .unwrap();
        let update_audit = entries
            .iter()
            .find(|e| e.action == "contact.updated")
            .expect("audit entry contact.updated must exist");
        let details = update_audit.details_json.as_ref().unwrap();

        assert_eq!(
            details
                .get("before")
                .and_then(|b| b.get("clientNumber"))
                .and_then(|v| v.as_str()),
            Some("CLI-AUD-1"),
            "le snapshot 'before' doit porter l'ancien numéro"
        );
        assert_eq!(
            details
                .get("after")
                .and_then(|a| a.get("clientNumber"))
                .and_then(|v| v.as_str()),
            Some("CLI-AUD-2"),
            "le snapshot 'after' doit porter le nouveau numéro"
        );

        cleanup_test_contacts(&pool, company_id).await;
    }

    // --- Réactivation d'un contact archivé (#2304) ---

    /// Crée un contact au numéro donné, puis l'archive.
    async fn archived_contact(
        pool: &MySqlPool,
        company_id: i64,
        acteur: Acteur,
        name: &str,
        client_number: Option<&str>,
    ) -> Contact {
        let mut new = new_contact(company_id, name);
        new.client_number = client_number.map(Into::into);
        let c = create(pool, acteur, new).await.unwrap();
        archive(pool, c.id, c.version, acteur).await.unwrap()
    }

    async fn reactivation_audits(pool: &MySqlPool, id: i64) -> Vec<serde_json::Value> {
        audit_log::find_by_entity(pool, "contact", id, 20)
            .await
            .unwrap()
            .into_iter()
            .filter(|e| e.action == "contact.reactivated")
            .map(|e| e.details_json.expect("détail d'audit"))
            .collect()
    }

    /// AC-1 : le contact revient tel qu'il était, `version + 1`, une ligne d'audit.
    #[tokio::test]
    async fn reactivate_restores_the_contact_and_writes_the_audit() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let acteur = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let mut new = new_contact(company_id, "TestContact Reac");
        new.client_number = Some("CLI-REAC-1".into());
        new.email = Some("reac@exemple.example".into());
        let created = create(&pool, acteur, new).await.unwrap();
        let archived = archive(&pool, created.id, created.version, acteur)
            .await
            .unwrap();

        let back = reactivate(&pool, company_id, archived.id, archived.version, acteur)
            .await
            .unwrap();
        assert!(back.active);
        assert_eq!(back.version, archived.version + 1);
        assert_eq!(back.name, created.name);
        assert_eq!(back.email, created.email);
        assert_eq!(back.client_number.as_deref(), Some("CLI-REAC-1"));

        let audits = reactivation_audits(&pool, back.id).await;
        assert_eq!(audits.len(), 1, "une seule ligne contact.reactivated");
        assert_eq!(audits[0]["active"], true);
        assert_eq!(audits[0]["version"], back.version);

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC-3 : le refus nomme le porteur, dans une autre graphie du même numéro ; rien
    /// n'est écrit.
    #[tokio::test]
    async fn reactivate_names_the_holder_of_the_client_number() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let acteur = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let archived = archived_contact(
            &pool,
            company_id,
            acteur,
            "TestContact Reac Ancien",
            Some("CLI-REAC-2"),
        )
        .await;
        let mut new = new_contact(company_id, "TestContact Reac Porteur");
        new.client_number = Some("cli-\u{200B}reac-2".into());
        let holder = create(&pool, acteur, new).await.unwrap();

        match reactivate(&pool, company_id, archived.id, archived.version, acteur).await {
            Err(DbError::ContactClientNumberTaken {
                contact_id,
                contact_name,
                client_number,
            }) => {
                assert_eq!(contact_id, holder.id);
                assert_eq!(contact_name, "TestContact Reac Porteur");
                assert_eq!(client_number, "cli-\u{200B}reac-2", "la graphie du porteur");
            }
            other => panic!("refus attendu, obtenu {other:?}"),
        }

        let after = find_by_id(&pool, archived.id).await.unwrap().unwrap();
        assert!(!after.active);
        assert_eq!(after.version, archived.version);
        assert!(reactivation_audits(&pool, archived.id).await.is_empty());

        cleanup_test_contacts(&pool, company_id).await;
    }

    /// AC-3 : le même numéro dans une autre société ne gêne pas.
    #[tokio::test]
    async fn reactivate_ignores_the_same_number_in_another_company() {
        const OTHER: &str = "TestCompany Reactivation";
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let acteur = Acteur::utilisateur(get_admin_user_id(&pool).await);
        let nettoie = || async {
            cleanup_test_contacts(&pool, company_id).await;
            for sql in [
                "DELETE FROM contacts WHERE company_id IN (SELECT id FROM companies WHERE name = ?)",
                "DELETE FROM companies WHERE name = ?",
            ] {
                sqlx::query(sqlx::AssertSqlSafe(sql))
                    .bind(OTHER)
                    .execute(&pool)
                    .await
                    .ok();
            }
        };
        nettoie().await;
        let other_id = sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES (?, 'Rue Test 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
        )
        .bind(OTHER)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;

        let archived = archived_contact(
            &pool,
            company_id,
            acteur,
            "TestContact Reac Ici",
            Some("CLI-REAC-3"),
        )
        .await;
        let mut new = new_contact(other_id, "TestContact Reac Ailleurs");
        new.client_number = Some("CLI-REAC-3".into());
        create(&pool, acteur, new).await.unwrap();

        let back = reactivate(&pool, company_id, archived.id, archived.version, acteur).await;
        nettoie().await;
        assert!(back.expect("aucun conflit entre sociétés").active);
    }

    /// AC-4 : une forme normalisée vide ou périmée dans la base est recalculée ; le
    /// contact réactivé participe à l'unicité.
    #[tokio::test]
    async fn reactivate_recomputes_the_canonical_client_number() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let acteur = Acteur::utilisateur(get_admin_user_id(&pool).await);

        for stored in [None, Some("perimee")] {
            cleanup_test_contacts(&pool, company_id).await;
            let archived = archived_contact(
                &pool,
                company_id,
                acteur,
                "TestContact Reac Forme",
                Some("CLI-REAC-4"),
            )
            .await;
            sqlx::query("UPDATE contacts SET client_number_canonical = ? WHERE id = ?")
                .bind(stored)
                .bind(archived.id)
                .execute(&pool)
                .await
                .unwrap();
            reactivate(&pool, company_id, archived.id, archived.version, acteur)
                .await
                .unwrap();

            let mut new = new_contact(company_id, "TestContact Reac Second");
            new.client_number = Some("CLI-REAC-4".into());
            let second = create(&pool, acteur, new).await;
            cleanup_test_contacts(&pool, company_id).await;
            assert!(
                matches!(second, Err(DbError::UniqueConstraintViolation(_))),
                "forme stockée {stored:?} : le second contact au même numéro doit être \
                 refusé, obtenu {second:?}"
            );
        }
    }

    /// AC-6 : la version périmée passe avant le no-op ; déjà actif à la bonne
    /// version, le contact revient tel quel, sans version ni audit.
    #[tokio::test]
    async fn reactivate_checks_the_version_before_the_no_op() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let acteur = Acteur::utilisateur(get_admin_user_id(&pool).await);
        cleanup_test_contacts(&pool, company_id).await;

        let c = create(
            &pool,
            acteur,
            new_contact(company_id, "TestContact Reac Actif"),
        )
        .await
        .unwrap();
        assert!(matches!(
            reactivate(&pool, company_id, c.id, c.version + 1, acteur).await,
            Err(DbError::OptimisticLockConflict)
        ));
        let same = reactivate(&pool, company_id, c.id, c.version, acteur)
            .await
            .unwrap();
        assert_eq!(contact_snapshot_json(&same), contact_snapshot_json(&c));
        assert!(reactivation_audits(&pool, c.id).await.is_empty());

        cleanup_test_contacts(&pool, company_id).await;
    }
}
