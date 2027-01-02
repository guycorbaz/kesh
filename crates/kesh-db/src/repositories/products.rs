//! Repository CRUD pour `Product` (Story 4.2) et son historique daté des prix
//! (Story 70-1a, #1832).
//!
//! Pattern strictement calqué sur `contacts.rs` (Story 4.1) :
//! - Mutations (`create`, `update`, `archive`, `add_price`, `remove_price`,
//!   `replace_price`) avec audit log atomique dans la même transaction. Toutes
//!   font un rollback explicite sur un échec d'audit ; `remove_price` en fait un
//!   aussi sur `ProductPriceLastEntry`, `replace_price` sur
//!   `ProductPriceNotToday`. Dans ces trois gestes de prix (Stories 70-1a et
//!   70-1b-4), seuls les retours précoces par `?` (la garde
//!   `lock_product_for_price_in_tx`, la lecture de l'entrée, les écritures SQL)
//!   laissent le rollback se faire à l'abandon de la transaction (`Drop` de
//!   `tx`).
//! - Convention `details_json` : snapshot direct pour create/archive,
//!   wrapper `{before, after}` pour update.
//! - Liste paginée via deux `QueryBuilder` distincts (COUNT + SELECT).
//!
//! ## Le prix d'un article (Story 70-1a, F1, F2)
//!
//! L'historique `product_prices` **fait foi** : le prix à une date se lit par
//! [`kesh_core::products::price_at`]. La colonne `products.unit_price` est un
//! **miroir**, égal au prix de l'entrée la plus récemment datée (grand
//! `valid_from`, éventuellement futur), **recalculé depuis l'historique** dans
//! la transaction de toute écriture de prix (`write_mirror_in_tx`) et jamais
//! recopié d'un corps de requête. Elle ne sert plus qu'à l'export CSV. Le
//! champ de l'entité s'appelle `unit_price_mirror` pour que le compilateur
//! désigne chaque lecteur.
//!
//! « Aujourd'hui » est toujours passé par l'appelant (`Horloge::aujourd_hui`),
//! jamais lu en SQL.

use std::collections::HashMap;
use std::ops::Deref;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::QueryBuilder;
use sqlx::mysql::MySqlPool;

use kesh_core::listing::SortDirection;
use kesh_core::products::{DatedPrice, price_at};

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::product::{NewProduct, Product, ProductUpdate};
use crate::entities::product_price::ProductPrice;
use crate::errors::{DbError, map_db_error};
use crate::repositories::{accounts, audit_log};
use crate::util::search::escape_boolean_ft;

const COLUMNS: &str = "id, company_id, name, description, unit_price, vat_rate, \
    product_type, default_revenue_account_id, vat_code_id, price_type, active, version, \
    created_at, updated_at";

/// Toujours scopé par `company_id` (anti-IDOR multi-tenant).
///
/// ⚠️ **Seconde liste de colonnes écrite à la main**, qui ne dérive pas de
/// [`COLUMNS`] : elle alimente les `query_as::<_, Product>`. `Product` dérive
/// `sqlx::FromRow`, donc une colonne absente ici produit un `ColumnNotFound`
/// **à l'exécution** — et met toutes les routes produits en 500. Toute
/// évolution du schéma doit toucher **les deux** constantes.
const FIND_BY_ID_SCOPED_SQL: &str = "SELECT id, company_id, name, description, unit_price, \
    vat_rate, product_type, default_revenue_account_id, vat_code_id, price_type, active, version, \
    created_at, updated_at FROM products WHERE id = ? AND company_id = ?";

/// Colonnes d'une entrée de l'historique, préfixées par l'alias `pp`.
const PRICE_COLUMNS: &str = "pp.id, pp.product_id, pp.valid_from, pp.unit_price, pp.created_at";

/// Un article et son prix **en vigueur** à une date (F2, F8).
///
/// Se déréférence en [`Product`] pour ses autres champs ; `unit_price` est
/// celui de la date, jamais le miroir.
#[derive(Debug, Clone)]
pub struct PricedProduct {
    pub product: Product,
    /// Le prix en vigueur à `price_date`, lu dans l'historique.
    pub unit_price: Decimal,
    /// La date à laquelle le prix est lu : la date demandée, ou le jour.
    pub price_date: NaiveDate,
}

impl Deref for PricedProduct {
    type Target = Product;

    fn deref(&self) -> &Product {
        &self.product
    }
}

/// Snapshot JSON d'un produit pour l'audit log.
///
/// `unit_price` est le prix **en vigueur au jour de l'écriture** (Story 70-1a,
/// AC-8), jamais le miroir : avec un prix futur, le miroir ferait lire à la
/// piste de contrôle un changement de 120 à 120 pour un prix du jour passé de
/// 100 à 110. Montants sérialisés en string décimal (pas de perte de précision).
fn product_snapshot_json(p: &Product, unit_price: Decimal) -> serde_json::Value {
    serde_json::json!({
        "id": p.id,
        "companyId": p.company_id,
        "name": p.name,
        "description": p.description,
        "unitPrice": unit_price.to_string(),
        "vatRate": p.vat_rate.to_string(),
        "productType": p.product_type,
        "defaultRevenueAccountId": p.default_revenue_account_id,
        "vatCodeId": p.vat_code_id,
        "priceType": p.price_type.as_str(),
        "active": p.active,
        "version": p.version,
    })
}

/// La violation d'invariant d'un article sans historique (F2 : un article a
/// toujours un prix, jamais un prix nul) — erreur interne, tracée.
fn empty_history(product_id: i64) -> DbError {
    tracing::error!(
        product_id,
        "article sans historique de prix — invariant F2 violé"
    );
    DbError::Invariant(format!("product {product_id} sans historique de prix"))
}

/// Le prix en vigueur à `date`, ou une violation d'invariant si l'historique
/// est vide.
fn price_or_invariant(
    product_id: i64,
    history: &[ProductPrice],
    date: NaiveDate,
) -> Result<Decimal, DbError> {
    let dated: Vec<DatedPrice> = history.iter().map(ProductPrice::dated).collect();
    price_at(&dated, date).ok_or_else(|| empty_history(product_id))
}

/// Colonne de tri pour la liste des produits (whitelist anti-injection).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProductSortBy {
    #[default]
    Name,
    /// Le prix **en vigueur** à la date de la liste (Story 70-1a, F1), non le
    /// miroir : la liste trie sur ce qu'elle affiche.
    UnitPrice,
    VatRate,
    CreatedAt,
}

/// Paramètres de recherche, tri et pagination pour `list_by_company_paginated`.
#[derive(Debug, Clone)]
pub struct ProductListQuery {
    pub search: Option<String>,
    pub include_archived: bool,
    pub sort_by: ProductSortBy,
    pub sort_direction: SortDirection,
    pub limit: i64,
    pub offset: i64,
}

impl Default for ProductListQuery {
    fn default() -> Self {
        Self {
            search: None,
            include_archived: false,
            sort_by: ProductSortBy::default(),
            // Asc par défaut (catalogue alphabétique) — pattern contacts.
            sort_direction: SortDirection::Asc,
            limit: 20,
            offset: 0,
        }
    }
}

/// Résultat paginé retourné par `list_by_company_paginated`.
#[derive(Debug)]
pub struct ProductListResult {
    pub items: Vec<PricedProduct>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

fn push_where_clauses(
    qb: &mut QueryBuilder<sqlx::MySql>,
    company_id: i64,
    query: &ProductListQuery,
) {
    qb.push(" WHERE p.company_id = ");
    qb.push_bind(company_id);

    if !query.include_archived {
        qb.push(" AND p.active = TRUE");
    }

    if let Some(ref search) = query.search {
        let trimmed = search.trim();
        if !trimmed.is_empty() {
            // Story 7-4 / KF-005 : `name` et `description` migrés vers
            // FULLTEXT BOOLEAN MODE (prefix wildcard auto-append). 2 index
            // FULLTEXT séparés (pas combiné) pour conserver la flexibilité
            // d'un futur ranking par colonne.
            let escaped = escape_boolean_ft(trimmed);
            if escaped.is_empty() {
                // Edge case (Pass 1 F4) : input non-vide entièrement composé
                // d'opérateurs BOOLEAN MODE strippés (ex. `"+++"`). Pas de
                // colonne LIKE-friendly à fallback (name + description sont
                // les 2 colonnes search). On force 0 résultats : le
                // pré-refactor `LIKE '%+++%'` retournait 0 par construction,
                // on préserve cette sémantique explicitement (pas de retour
                // de la totalité du catalogue par skip silencieux).
                qb.push(" AND FALSE");
            } else {
                let bool_query = format!("{escaped}*");
                qb.push(" AND (MATCH(p.name) AGAINST(");
                qb.push_bind(bool_query.clone());
                qb.push(" IN BOOLEAN MODE) OR MATCH(p.description) AGAINST(");
                qb.push_bind(bool_query);
                qb.push(" IN BOOLEAN MODE))");
            }
        }
    }
}

/// La clé de tri d'une page de liste.
///
/// Pour [`ProductSortBy::UnitPrice`], c'est **la seconde écriture de F2**, en
/// SQL — assumée, le tri d'une page se faisant en base : le prix de l'entrée la
/// plus récente datée au plus tard de `price_date`, et, à défaut (date
/// antérieure à la première entrée, DP4), le premier prix. Le test
/// `tri_unit_price_au_prix_en_vigueur` la tient égale à
/// [`kesh_core::products::price_at`].
fn push_order_key(
    qb: &mut QueryBuilder<sqlx::MySql>,
    sort_by: ProductSortBy,
    price_date: NaiveDate,
) {
    match sort_by {
        ProductSortBy::Name => {
            qb.push("p.name");
        }
        ProductSortBy::VatRate => {
            qb.push("p.vat_rate");
        }
        ProductSortBy::CreatedAt => {
            qb.push("p.created_at");
        }
        ProductSortBy::UnitPrice => {
            qb.push(
                "COALESCE((SELECT pp.unit_price FROM product_prices pp \
                 WHERE pp.product_id = p.id AND pp.valid_from <= ",
            );
            qb.push_bind(price_date);
            qb.push(
                " ORDER BY pp.valid_from DESC LIMIT 1), \
                 (SELECT pp.unit_price FROM product_prices pp \
                 WHERE pp.product_id = p.id ORDER BY pp.valid_from ASC LIMIT 1))",
            );
        }
    }
}

/// Gardes de devise du compte de produit par défaut d'un article (Story 37-1,
/// AC-4), dans la transaction d'écriture, **avant** tout verrou ou écriture de
/// la ligne d'article : `companies` en partage, puis le compte lu
/// `LOCK IN SHARE MODE` — en devise → `ACCOUNT_IN_FOREIGN_CURRENCY` ; compte de
/// gains ou de pertes de change (société ou comptes propres) →
/// `ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT` (les gains de change ne vont pas au
/// chiffre d'affaires). Le pré-vol de la route garde le reste (existence,
/// type, actif).
async fn guard_revenue_account_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    account_id: i64,
) -> Result<(), DbError> {
    let state =
        accounts::lock_company_currency_in_tx(tx, company_id, accounts::CompanyLock::Share).await?;
    // La règle partagée avec les réglages de facturation et la finalisation
    // (`designation_refusal_in_tx`, revue P1 de l'intégration de la v0.18.0, M1).
    accounts::refuse_designation_in_tx(tx, company_id, &state, account_id, true).await
}

/// L'historique d'un article, trié par date croissante, dans la transaction.
/// Sans garde d'appartenance : l'appelant a déjà résolu l'article dans sa
/// société.
async fn history_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    product_id: i64,
) -> Result<Vec<ProductPrice>, DbError> {
    sqlx::query_as::<_, ProductPrice>(sqlx::AssertSqlSafe(format!(
        "SELECT {PRICE_COLUMNS} FROM product_prices pp \
         WHERE pp.product_id = ? ORDER BY pp.valid_from"
    )))
    .bind(product_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Écrit le miroir `products.unit_price` (F1) : le prix de l'entrée la plus
/// récemment datée, **recalculé depuis l'historique** de la transaction.
async fn write_mirror_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    product_id: i64,
) -> Result<(), DbError> {
    let history = history_in_tx(tx, product_id).await?;
    let latest = history
        .iter()
        .max_by_key(|e| e.valid_from)
        .ok_or_else(|| empty_history(product_id))?;
    sqlx::query("UPDATE products SET unit_price = ? WHERE id = ?")
        .bind(latest.unit_price)
        .bind(product_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    Ok(())
}

/// Relit un article dans la transaction, avec son prix en vigueur à `date`.
async fn priced_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    date: NaiveDate,
) -> Result<PricedProduct, DbError> {
    let product = sqlx::query_as::<_, Product>(FIND_BY_ID_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
    let history = history_in_tx(tx, id).await?;
    let unit_price = price_or_invariant(id, &history, date)?;
    Ok(PricedProduct {
        product,
        unit_price,
        price_date: date,
    })
}

/// Crée un produit, sa première entrée d'historique datée de `today` et son
/// miroir, avec audit log atomique.
///
/// Story 37-1 (AC-4) : le compte de produit par défaut passe
/// [`guard_revenue_account_in_tx`] avant l'`INSERT`. Story 70-1a (F4) :
/// `today` est le jour de l'appelant (`Horloge::aujourd_hui`).
pub async fn create(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewProduct,
    today: NaiveDate,
) -> Result<PricedProduct, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    if let Some(account_id) = new.default_revenue_account_id {
        guard_revenue_account_in_tx(&mut tx, new.company_id, account_id).await?;
    }

    let result = sqlx::query(
        "INSERT INTO products (company_id, name, description, unit_price, vat_rate, \
         product_type, default_revenue_account_id, vat_code_id, price_type) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(&new.name)
    .bind(&new.description)
    .bind(new.unit_price)
    .bind(new.vat_rate)
    .bind(&new.product_type)
    .bind(new.default_revenue_account_id)
    .bind(new.vat_code_id)
    .bind(new.price_type.as_str())
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    if last_id == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT products".into(),
        ));
    }
    let id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    sqlx::query("INSERT INTO product_prices (product_id, valid_from, unit_price) VALUES (?, ?, ?)")
        .bind(id)
        .bind(today)
        .bind(new.unit_price)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
    write_mirror_in_tx(&mut tx, id).await?;

    let priced = priced_in_tx(&mut tx, new.company_id, id, today).await?;

    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "product.created".to_string(),
            "product".to_string(),
            id,
            Some(product_snapshot_json(&priced.product, priced.unit_price)),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(priced)
}

/// Retourne un produit par ID, scopé par `company_id` (anti-IDOR).
pub async fn find_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<Product>, DbError> {
    sqlx::query_as::<_, Product>(FIND_BY_ID_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Un produit, scopé par `company_id`, avec son prix en vigueur à `date` (F8).
pub async fn find_by_id_at(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    date: NaiveDate,
) -> Result<Option<PricedProduct>, DbError> {
    let Some(product) = find_by_id(pool, company_id, id).await? else {
        return Ok(None);
    };
    let history = list_prices(pool, company_id, id).await?;
    let unit_price = price_or_invariant(id, &history, date)?;
    Ok(Some(PricedProduct {
        product,
        unit_price,
        price_date: date,
    }))
}

/// Story 85-4a — [`find_by_id`] sur un exécuteur quelconque (transaction de
/// lecture de la préparation d'un brouillon, route de proposition) : actif ou
/// archivé, scopé par `company_id`, lecture non verrouillante.
pub async fn find_by_id_with<'e, E>(
    executor: E,
    company_id: i64,
    id: i64,
) -> Result<Option<Product>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, Product>(FIND_BY_ID_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)
}

/// Liste paginée avec filtres dynamiques ; chaque article porte son prix en
/// vigueur à `price_date` (F8), lu en **une** requête pour la page.
pub async fn list_by_company_paginated(
    pool: &MySqlPool,
    company_id: i64,
    query: ProductListQuery,
    price_date: NaiveDate,
) -> Result<ProductListResult, DbError> {
    let mut count_qb: QueryBuilder<sqlx::MySql> =
        QueryBuilder::new("SELECT COUNT(*) FROM products p");
    push_where_clauses(&mut count_qb, company_id, &query);
    let total: i64 = count_qb
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    let qualified: Vec<String> = COLUMNS.split(", ").map(|c| format!("p.{c}")).collect();
    let mut items_qb: QueryBuilder<sqlx::MySql> =
        QueryBuilder::new(format!("SELECT {} FROM products p", qualified.join(", ")));
    push_where_clauses(&mut items_qb, company_id, &query);
    items_qb.push(" ORDER BY ");
    push_order_key(&mut items_qb, query.sort_by, price_date);
    items_qb.push(" ");
    items_qb.push(query.sort_direction.as_sql_keyword());
    // Tiebreaker déterministe : garantit que la pagination ne skip/duplique pas
    // lorsque plusieurs lignes ont la même valeur sur la colonne de tri.
    items_qb.push(", p.id ASC");
    items_qb.push(" LIMIT ");
    items_qb.push_bind(query.limit);
    items_qb.push(" OFFSET ");
    items_qb.push_bind(query.offset);

    let products: Vec<Product> = items_qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    let ids: Vec<i64> = products.iter().map(|p| p.id).collect();
    let mut histories = prices_for(pool, company_id, &ids).await?;
    let mut items = Vec::with_capacity(products.len());
    for product in products {
        let history = histories.remove(&product.id).unwrap_or_default();
        let unit_price = price_or_invariant(product.id, &history, price_date)?;
        items.push(PricedProduct {
            product,
            unit_price,
            price_date,
        });
    }

    Ok(ProductListResult {
        items,
        total,
        offset: query.offset,
        limit: query.limit,
    })
}

/// L'historique d'un article de la société, trié par date croissante (F8).
/// Scopé par jointure sur `products` : vide pour un article d'une autre société
/// ou inexistant — un article existant a toujours au moins une entrée.
pub async fn list_prices(
    pool: &MySqlPool,
    company_id: i64,
    product_id: i64,
) -> Result<Vec<ProductPrice>, DbError> {
    sqlx::query_as::<_, ProductPrice>(sqlx::AssertSqlSafe(format!(
        "SELECT {PRICE_COLUMNS} FROM product_prices pp \
         JOIN products p ON p.id = pp.product_id \
         WHERE pp.product_id = ? AND p.company_id = ? \
         ORDER BY pp.valid_from"
    )))
    .bind(product_id)
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Les historiques de plusieurs articles de la société, en **une** requête (pas
/// de N+1 sur une page de liste), par identifiant d'article.
pub async fn prices_for(
    pool: &MySqlPool,
    company_id: i64,
    product_ids: &[i64],
) -> Result<HashMap<i64, Vec<ProductPrice>>, DbError> {
    let mut out: HashMap<i64, Vec<ProductPrice>> = HashMap::new();
    if product_ids.is_empty() {
        return Ok(out);
    }
    let mut qb: QueryBuilder<sqlx::MySql> = QueryBuilder::new(format!(
        "SELECT {PRICE_COLUMNS} FROM product_prices pp \
         JOIN products p ON p.id = pp.product_id WHERE p.company_id = "
    ));
    qb.push_bind(company_id);
    qb.push(" AND pp.product_id IN (");
    let mut sep = qb.separated(", ");
    for id in product_ids {
        sep.push_bind(*id);
    }
    sep.push_unseparated(") ORDER BY pp.product_id, pp.valid_from");
    let rows: Vec<ProductPrice> = qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
    for row in rows {
        out.entry(row.product_id).or_default().push(row);
    }
    Ok(out)
}

/// Tout l'historique des prix de la société, pour l'export global (archives
/// comprises). `product_prices` n'a pas de `company_id` : **scopé par
/// jointure** sur `products`.
pub async fn list_all_prices_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<ProductPrice>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, ProductPrice>(sqlx::AssertSqlSafe(format!(
        "SELECT {PRICE_COLUMNS} FROM product_prices pp \
         JOIN products p ON p.id = pp.product_id \
         WHERE p.company_id = ? \
         ORDER BY pp.product_id, pp.valid_from"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Compare l'état persisté au payload — `true` si aucun champ métier ne diffère
/// (KF-004 : court-circuit no-op pour ne pas bumper version inutilement).
///
/// Story 70-1a (F5) : le prix se compare au prix **en vigueur aujourd'hui**
/// (`price_today`), jamais au miroir — sans quoi un `PUT` identique au `GET`
/// d'un article qui porte un prix futur ferait monter la `version` ; et le type
/// compte quand le corps le porte.
fn is_no_op_change(before: &Product, price_today: Decimal, changes: &ProductUpdate) -> bool {
    before.name == changes.name
        && before.description == changes.description
        && price_today == changes.unit_price
        && before.vat_rate == changes.vat_rate
        && before.default_revenue_account_id == changes.default_revenue_account_id
        && changes
            .product_type
            .as_ref()
            .is_none_or(|t| *t == before.product_type)
        && before.vat_code_id == changes.vat_code_id
        && before.price_type == changes.price_type
}

/// Met à jour un produit actif. Verrouillage optimiste + audit {before, after}.
/// Scopé par `company_id` (anti-IDOR multi-tenant).
///
/// Story 70-1a (F5, DP5) : si `changes.unit_price` diffère du prix en vigueur
/// `today`, une entrée **datée de `today`** est écrite (ou remplace celle du
/// jour, **seulement avec `may_rewrite`** sauf le jour de la création de
/// l'article : Story 70-1c, DP18, DP20) ; sans ce droit, le remplacement est
/// refusé par `DbError::ProductPriceTodayLocked`, rien n'étant écrit (nom
/// compris, DP22). Le miroir est ensuite recalculé depuis l'historique — le
/// corps n'est jamais recopié dans `products.unit_price`. `product_type` à `None` laisse le
/// type inchangé.
#[allow(clippy::too_many_arguments)]
pub async fn update(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    changes: ProductUpdate,
    today: NaiveDate,
    may_rewrite: bool,
) -> Result<PricedProduct, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Story 37-1 (AC-4) — le compte demandé est lu sous verrou AVANT la ligne
    // d'article ; son refus ne s'applique que si la valeur CHANGE (motif C4),
    // jugé après le contrôle de version et le no-op.
    let revenue_refusal = match changes.default_revenue_account_id {
        Some(account_id) => {
            match guard_revenue_account_in_tx(&mut tx, company_id, account_id).await {
                Ok(()) => None,
                Err(
                    e @ (DbError::AccountInForeignCurrency { .. }
                    | DbError::AccountIsFxDifferenceAccount { .. }),
                ) => Some(e),
                Err(e) => return Err(e),
            }
        }
        None => None,
    };

    let before_opt = sqlx::query_as::<_, Product>(FIND_BY_ID_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let before = match before_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(p) if !p.active => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::IllegalStateTransition(
                "impossible de modifier un produit archivé".into(),
            ));
        }
        Some(p) if p.version != version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(p) => p,
    };
    let history_before = history_in_tx(&mut tx, id).await?;
    let price_before = price_or_invariant(id, &history_before, today)?;

    // KF-004 : court-circuit no-op AVANT toute mutation.
    // NOTE concurrence (KF-004): sous REPEATABLE READ + plain SELECT, si une tx
    // parallèle commit entre notre BEGIN et ce check, on retourne notre snapshot
    // stale au lieu d'un 409. Race acceptée v0.1 (cf. spec 7-3 §race-condition).
    // Mitigation future: SELECT FOR UPDATE partout (non v0.1).
    if is_no_op_change(&before, price_before, &changes) {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok(PricedProduct {
            product: before,
            unit_price: price_before,
            price_date: today,
        });
    }

    if let Some(refusal) = revenue_refusal
        && changes.default_revenue_account_id != before.default_revenue_account_id
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(refusal);
    }

    // Story 70-1c (DP18, F4, F6, DP20, DP22) — le prix déjà fixé pour aujourd'hui
    // ne se remplace que par qui a `may_rewrite`. Jugé ICI : après l'archivage, la
    // `version` et le compte de produit (F5), avant tout `UPDATE` — un refus
    // n'écrit donc rien, nom compris (la transaction n'est jamais validée).
    // Protégé par la `version` (`AND version = ?` de l'`UPDATE`), non par un verrou.
    // Le prix ne change pas : jamais refusé (le no-op et les autres champs passent).
    // Une entrée **future** n'est pas une entrée du jour (`==`, non `>=`).
    // Article créé aujourd'hui (jour de Zurich de `created_at`, UTC en base) : le
    // comptable remplace encore le prix du jour (DP20, défaut connu #1855).
    if !may_rewrite
        && changes.unit_price != price_before
        && history_before.iter().any(|e| e.valid_from == today)
        && kesh_core::horloge::jour_suisse(before.created_at.and_utc()) != today
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::ProductPriceTodayLocked);
    }

    // `unit_price` n'est PAS écrit ici : le miroir se recalcule depuis
    // l'historique (F1, M12).
    let rows = sqlx::query(
        "UPDATE products SET name = ?, description = ?, vat_rate = ?, \
         product_type = COALESCE(?, product_type), \
         default_revenue_account_id = ?, vat_code_id = ?, price_type = ?, \
         version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND active = TRUE",
    )
    .bind(&changes.name)
    .bind(&changes.description)
    .bind(changes.vat_rate)
    .bind(&changes.product_type)
    .bind(changes.default_revenue_account_id)
    .bind(changes.vat_code_id)
    .bind(changes.price_type.as_str())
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

    // F5 : le prix changé vaut à partir d'aujourd'hui — l'entrée du jour est
    // écrite, ou remplacée si elle existe.
    let price_entry = if changes.unit_price != price_before {
        sqlx::query(
            "INSERT INTO product_prices (product_id, valid_from, unit_price) VALUES (?, ?, ?) \
             ON DUPLICATE KEY UPDATE unit_price = VALUES(unit_price)",
        )
        .bind(id)
        .bind(today)
        .bind(changes.unit_price)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
        Some(serde_json::json!({
            "validFrom": today.to_string(),
            "unitPrice": changes.unit_price.to_string(),
        }))
    } else {
        None
    };
    write_mirror_in_tx(&mut tx, id).await?;

    let after = priced_in_tx(&mut tx, company_id, id, today).await?;

    let mut audit_details = serde_json::json!({
        "before": product_snapshot_json(&before, price_before),
        "after": product_snapshot_json(&after.product, after.unit_price),
    });
    if let Some(entry) = price_entry {
        audit_details["priceEntry"] = entry;
    }
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "product.updated".to_string(),
            "product".to_string(),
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

/// Archive un produit (active = false). Verrouillage optimiste + audit.
/// Scopé par `company_id` (anti-IDOR multi-tenant). Le produit est relu au
/// prix en vigueur `today` (Story 70-1a, F8).
pub async fn archive(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    today: NaiveDate,
) -> Result<PricedProduct, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let current_opt = sqlx::query_as::<_, Product>(FIND_BY_ID_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

    match current_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(p) if !p.active => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::IllegalStateTransition(
                "produit déjà archivé".into(),
            ));
        }
        Some(p) if p.version != version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(_) => {}
    }

    let rows = sqlx::query(
        "UPDATE products SET active = FALSE, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ?",
    )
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

    let priced = priced_in_tx(&mut tx, company_id, id, today).await?;

    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "product.archived".to_string(),
            "product".to_string(),
            id,
            Some(product_snapshot_json(&priced.product, priced.unit_price)),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok(priced)
}

/// **La garde d'appartenance des écritures de prix** (Story 70-1a, F4) :
/// verrouille l'article de la société (`FOR UPDATE`), exige qu'il soit actif et
/// à la `version` donnée. Un article d'une autre société est introuvable (404).
async fn lock_product_for_price_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    product_id: i64,
    version: i32,
) -> Result<Product, DbError> {
    let current = sqlx::query_as::<_, Product>(sqlx::AssertSqlSafe(format!(
        "{FIND_BY_ID_SCOPED_SQL} FOR UPDATE"
    )))
    .bind(product_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    match current {
        None => Err(DbError::NotFound),
        Some(p) if !p.active => Err(DbError::IllegalStateTransition(
            "impossible de modifier les prix d'un produit archivé".into(),
        )),
        Some(p) if p.version != version => Err(DbError::OptimisticLockConflict),
        Some(p) => Ok(p),
    }
}

/// Fait monter la `version` de l'article d'un cran, sous verrou optimiste.
async fn bump_version_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    product_id: i64,
    version: i32,
) -> Result<(), DbError> {
    let rows = sqlx::query(
        "UPDATE products SET version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND active = TRUE",
    )
    .bind(product_id)
    .bind(company_id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 0 {
        return Err(DbError::OptimisticLockConflict);
    }
    Ok(())
}

/// Lit une entrée de l'historique **de cet article** de la société, après le
/// verrou de l'article ; inexistante, ou d'un autre article : introuvable (404).
async fn price_entry_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    product_id: i64,
    price_id: i64,
) -> Result<ProductPrice, DbError> {
    sqlx::query_as::<_, ProductPrice>(sqlx::AssertSqlSafe(format!(
        "SELECT {PRICE_COLUMNS} FROM product_prices pp \
         JOIN products p ON p.id = pp.product_id \
         WHERE pp.id = ? AND pp.product_id = ? AND p.company_id = ?"
    )))
    .bind(price_id)
    .bind(product_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)
}

/// Ajoute un prix daté à un article (F4) : date et montant. Une date **passée**
/// n'est permise qu'avec `may_rewrite` (Story 70-1c, DP18 : un administrateur
/// connecté, jamais une clé) ; aujourd'hui et le futur le sont à tous. Verrou optimiste sur l'article (sa `version` monte d'un cran),
/// article actif exigé, miroir recalculé, audit `product.price_added`.
///
/// Une date déjà portée est refusée par la contrainte
/// `uq_product_prices_product_date` (409 `PRODUCT_PRICE_DATE_TAKEN` côté API,
/// y compris sous deux ajouts concurrents). Le produit est relu au prix en
/// vigueur `today`.
#[allow(clippy::too_many_arguments)]
pub async fn add_price(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    product_id: i64,
    version: i32,
    valid_from: NaiveDate,
    unit_price: Decimal,
    today: NaiveDate,
    may_rewrite: bool,
) -> Result<PricedProduct, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    lock_product_for_price_in_tx(&mut tx, company_id, product_id, version).await?;

    // Story 70-1c (DP18, F3, F5 étape 6) — une date **passée** (avant le jour de
    // Zurich `today`) est réservée à qui a `may_rewrite`. Jugée sous le verrou,
    // après l'article (404), l'archivage et la `version`, et AVANT la contrainte
    // d'unicité : un refus ne laisse ni ligne ni `version` bumpée. Aujourd'hui
    // exactement n'est pas rétroactif.
    if !may_rewrite && valid_from < today {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::ProductPricePastForbidden);
    }

    sqlx::query("INSERT INTO product_prices (product_id, valid_from, unit_price) VALUES (?, ?, ?)")
        .bind(product_id)
        .bind(valid_from)
        .bind(unit_price)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
    bump_version_in_tx(&mut tx, company_id, product_id, version).await?;
    write_mirror_in_tx(&mut tx, product_id).await?;

    let priced = priced_in_tx(&mut tx, company_id, product_id, today).await?;
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "product.price_added".to_string(),
            "product".to_string(),
            product_id,
            Some(serde_json::json!({
                "validFrom": valid_from.to_string(),
                "unitPrice": unit_price.to_string(),
            })),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }
    tx.commit().await.map_err(map_db_error)?;
    Ok(priced)
}

/// Retire un prix daté d'un article (F4). Le prix doit appartenir **à cet
/// article** de la société (`priceId` d'un autre article : 404) ; la dernière
/// entrée n'est pas retirable ([`DbError::ProductPriceLastEntry`]) — un
/// article a toujours un prix. Verrou optimiste, article actif exigé, miroir
/// recalculé, audit `product.price_removed`.
pub async fn remove_price(
    pool: &MySqlPool,
    user_id: i64,
    company_id: i64,
    product_id: i64,
    version: i32,
    price_id: i64,
    today: NaiveDate,
) -> Result<PricedProduct, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    lock_product_for_price_in_tx(&mut tx, company_id, product_id, version).await?;

    let entry = price_entry_in_tx(&mut tx, company_id, product_id, price_id).await?;

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM product_prices WHERE product_id = ?")
        .bind(product_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;
    if count <= 1 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::ProductPriceLastEntry);
    }

    sqlx::query("DELETE FROM product_prices WHERE id = ?")
        .bind(entry.id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
    bump_version_in_tx(&mut tx, company_id, product_id, version).await?;
    write_mirror_in_tx(&mut tx, product_id).await?;

    let priced = priced_in_tx(&mut tx, company_id, product_id, today).await?;
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            user_id,
            "product.price_removed".to_string(),
            "product".to_string(),
            product_id,
            Some(serde_json::json!({
                "validFrom": entry.valid_from.to_string(),
                "unitPrice": entry.unit_price.to_string(),
            })),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }
    tx.commit().await.map_err(map_db_error)?;
    Ok(priced)
}

/// Remplace le montant du prix daté d'**aujourd'hui** (Story 70-1b-4, G1), ouvert
/// au comptable comme à l'administrateur : le rôle se juge à la route, la date
/// ici, sous le verrou. L'entrée se nomme par son `id`, qu'elle garde — comme sa
/// date et son `created_at` — ; une entrée passée ou future est refusée par
/// [`DbError::ProductPriceNotToday`], introuvable ou d'un autre article par 404.
/// Un montant identique ne fait pas exception. Verrou optimiste, article actif
/// exigé, miroir recalculé, audit `product.price_replaced` (les deux montants).
#[allow(clippy::too_many_arguments)]
pub async fn replace_price(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    product_id: i64,
    version: i32,
    price_id: i64,
    unit_price: Decimal,
    today: NaiveDate,
) -> Result<PricedProduct, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    lock_product_for_price_in_tx(&mut tx, company_id, product_id, version).await?;

    let entry = price_entry_in_tx(&mut tx, company_id, product_id, price_id).await?;
    if entry.valid_from != today {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::ProductPriceNotToday);
    }

    sqlx::query("UPDATE product_prices SET unit_price = ? WHERE id = ?")
        .bind(unit_price)
        .bind(entry.id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
    bump_version_in_tx(&mut tx, company_id, product_id, version).await?;
    write_mirror_in_tx(&mut tx, product_id).await?;

    let priced = priced_in_tx(&mut tx, company_id, product_id, today).await?;
    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "product.price_replaced".to_string(),
            "product".to_string(),
            product_id,
            Some(serde_json::json!({
                "validFrom": entry.valid_from.to_string(),
                "previousUnitPrice": entry.unit_price.to_string(),
                "unitPrice": unit_price.to_string(),
            })),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }
    tx.commit().await.map_err(map_db_error)?;
    Ok(priced)
}

/// Story 9-2b T3.2.3 — Liste **tous** les produits d'une company sans filtre
/// `active`, pour l'export global ZIP (souveraineté complète : produits
/// archivés inclus pour cohérence référentielle factures).
///
/// Distincte de [`list_by_company_paginated`] (qui propose un filtre
/// `active`). Tri stable `id ASC`. Chaque produit porte son **miroir**
/// (`unit_price_mirror`, dernier prix daté) : c'est la colonne `unit_price` de
/// `products.csv` (Story 70-1a, F1).
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<Product>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, Product>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM products \
         WHERE company_id = ? \
         ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

// ---------------------------------------------------------------------------
// Tests d'intégration DB (Story 4.2)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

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

    /// Le « aujourd'hui » des tests du dépôt : une date **littérale** (jamais
    /// lue de l'heure, garde `date_du_jour_garde.rs`).
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    /// Supprime les articles de test dont le nom suit `motif` (`LIKE`), leurs
    /// prix **d'abord** : la FK `fk_product_prices_product` est `RESTRICT`, et
    /// un `DELETE FROM products` seul échouerait — en silence sous l'ancien
    /// `.ok()`, polluant les tests suivants (`UNIQUE (company_id, name)`).
    async fn cleanup_products_like(pool: &MySqlPool, company_id: i64, motif: &str) {
        sqlx::query(
            "DELETE pp FROM product_prices pp JOIN products p ON p.id = pp.product_id \
             WHERE p.company_id = ? AND p.name LIKE ?",
        )
        .bind(company_id)
        .bind(motif)
        .execute(pool)
        .await
        .expect("nettoyage des prix de test");
        sqlx::query("DELETE FROM products WHERE company_id = ? AND name LIKE ?")
            .bind(company_id)
            .bind(motif)
            .execute(pool)
            .await
            .expect("nettoyage des articles de test");
    }

    async fn cleanup_test_products(pool: &MySqlPool, company_id: i64) {
        cleanup_products_like(pool, company_id, "TestProduct%").await;
    }

    fn new_product(company_id: i64, name: &str) -> NewProduct {
        NewProduct {
            company_id,
            name: name.to_string(),
            description: None,
            unit_price: dec!(100.00),
            vat_rate: dec!(8.10),
            product_type: "other".into(),
            default_revenue_account_id: None,
            vat_code_id: None,
            price_type: Default::default(),
        }
    }

    #[tokio::test]
    async fn test_create_and_find() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct 001"),
            today(),
        )
        .await
        .unwrap();
        assert_eq!(product.name, "TestProduct 001");
        assert!(product.active);
        assert_eq!(product.version, 1);
        assert_eq!(product.unit_price, dec!(100.0000));
        assert_eq!(product.unit_price_mirror, dec!(100.0000));
        assert_eq!(product.vat_rate, dec!(8.10));
        assert_eq!(product.product_type, "other");

        let found = find_by_id(&pool, company_id, product.id).await.unwrap();
        assert!(found.is_some());

        // Story 70-1a (F4) : la création date la première entrée du jour passé.
        let history = list_prices(&pool, company_id, product.id).await.unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].valid_from, today());
        assert_eq!(history[0].unit_price, dec!(100.0000));

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_create_writes_audit_log() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Audit"),
            today(),
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "product", product.id, 10)
            .await
            .unwrap();
        let created_audit = entries
            .iter()
            .find(|e| e.action == "product.created")
            .expect("audit entry product.created must exist");

        assert_eq!(created_audit.user_id, admin_user_id);
        assert_eq!(created_audit.entity_type, "product");
        assert_eq!(created_audit.entity_id, product.id);

        let details = created_audit.details_json.as_ref().unwrap();
        assert!(details.get("before").is_none());
        assert_eq!(
            details.get("name").and_then(|v| v.as_str()),
            Some("TestProduct Audit")
        );
        assert_eq!(
            details.get("unitPrice").and_then(|v| v.as_str()),
            Some("100.0000")
        );
        assert_eq!(
            details.get("vatRate").and_then(|v| v.as_str()),
            Some("8.10")
        );
        assert_eq!(
            details.get("productType").and_then(|v| v.as_str()),
            Some("other")
        );

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_create_rejects_duplicate_name() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Dup"),
            today(),
        )
        .await
        .unwrap();

        let err = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Dup"),
            today(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::UniqueConstraintViolation(_)));

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_update_optimistic_lock() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Lock"),
            today(),
        )
        .await
        .unwrap();

        let updated = update(
            &pool,
            company_id,
            product.id,
            product.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            ProductUpdate {
                name: "TestProduct Lock Updated".into(),
                description: Some("desc".into()),
                unit_price: dec!(250.5000),
                vat_rate: dec!(2.60),
                product_type: None,
                default_revenue_account_id: None,
                vat_code_id: None,
                price_type: Default::default(),
            },
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(updated.name, "TestProduct Lock Updated");
        assert_eq!(updated.version, 2);
        assert_eq!(updated.unit_price, dec!(250.5000));

        let err = update(
            &pool,
            company_id,
            product.id,
            1,
            crate::entities::Acteur::utilisateur(admin_user_id),
            ProductUpdate {
                name: "Should Fail".into(),
                description: None,
                unit_price: dec!(0),
                vat_rate: dec!(0),
                product_type: None,
                default_revenue_account_id: None,
                vat_code_id: None,
                price_type: Default::default(),
            },
            today(),
            true,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::OptimisticLockConflict));

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_update_writes_audit_log_with_wrapper() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Before"),
            today(),
        )
        .await
        .unwrap();

        let updated = update(
            &pool,
            company_id,
            product.id,
            product.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            ProductUpdate {
                name: "TestProduct After".into(),
                description: None,
                unit_price: dec!(200.0000),
                vat_rate: dec!(8.10),
                product_type: None,
                default_revenue_account_id: None,
                vat_code_id: None,
                price_type: Default::default(),
            },
            today(),
            true,
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "product", updated.id, 10)
            .await
            .unwrap();
        let upd = entries
            .iter()
            .find(|e| e.action == "product.updated")
            .expect("audit entry product.updated must exist");

        let details = upd.details_json.as_ref().unwrap();
        let before = details.get("before").expect("wrapper must have 'before'");
        let after = details.get("after").expect("wrapper must have 'after'");
        assert_eq!(
            before.get("name").and_then(|v| v.as_str()),
            Some("TestProduct Before")
        );
        assert_eq!(
            after.get("name").and_then(|v| v.as_str()),
            Some("TestProduct After")
        );
        assert_eq!(
            after.get("unitPrice").and_then(|v| v.as_str()),
            Some("200.0000")
        );

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_update_rejects_archived() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct ArchUpd"),
            today(),
        )
        .await
        .unwrap();
        let archived = archive(
            &pool,
            company_id,
            product.id,
            product.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            today(),
        )
        .await
        .unwrap();

        let err = update(
            &pool,
            company_id,
            archived.id,
            archived.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            ProductUpdate {
                name: "Should Fail".into(),
                description: None,
                unit_price: dec!(1),
                vat_rate: dec!(0),
                product_type: None,
                default_revenue_account_id: None,
                vat_code_id: None,
                price_type: Default::default(),
            },
            today(),
            true,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)));

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_archive_sets_inactive_and_writes_audit() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Arch"),
            today(),
        )
        .await
        .unwrap();
        let archived = archive(
            &pool,
            company_id,
            product.id,
            product.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            today(),
        )
        .await
        .unwrap();
        assert!(!archived.active);
        assert_eq!(archived.version, 2);

        let entries = audit_log::find_by_entity(&pool, "product", archived.id, 10)
            .await
            .unwrap();
        let arch = entries
            .iter()
            .find(|e| e.action == "product.archived")
            .expect("audit entry product.archived must exist");
        let details = arch.details_json.as_ref().unwrap();
        assert!(details.get("before").is_none());
        assert_eq!(details.get("active").and_then(|v| v.as_bool()), Some(false));

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_archive_rejects_already_archived() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct DoubleArch"),
            today(),
        )
        .await
        .unwrap();
        let archived = archive(
            &pool,
            company_id,
            product.id,
            product.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            today(),
        )
        .await
        .unwrap();
        let err = archive(
            &pool,
            company_id,
            archived.id,
            archived.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            today(),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)));

        cleanup_test_products(&pool, company_id).await;
    }

    /// Liste des produits de test, au prix du jour.
    async fn list(pool: &MySqlPool, company_id: i64, query: ProductListQuery) -> ProductListResult {
        list_by_company_paginated(pool, company_id, query, today())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn test_filter_by_search() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Alpha"),
            today(),
        )
        .await
        .unwrap();
        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Beta"),
            today(),
        )
        .await
        .unwrap();

        let result = list(
            &pool,
            company_id,
            ProductListQuery {
                search: Some("Alpha".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await;
        assert!(result.items.iter().any(|p| p.name.contains("Alpha")));
        assert!(!result.items.iter().any(|p| p.name.contains("Beta")));

        cleanup_test_products(&pool, company_id).await;
    }

    /// Régression Pass 1 F4 : un input non-vide entièrement composé
    /// d'opérateurs BOOLEAN MODE (ex. `"+++"`) doit retourner 0 résultats,
    /// PAS la totalité du catalogue (skip silencieux pré-patch).
    #[tokio::test]
    async fn test_filter_by_search_pure_operators_returns_zero() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        // Seed 2 produits — si le skip silencieux régressait, on les
        // retrouverait tous au lieu d'avoir 0 résultats.
        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Gamma"),
            today(),
        )
        .await
        .unwrap();
        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Delta"),
            today(),
        )
        .await
        .unwrap();

        for gibberish in ["+++", "***", "()()", "~~~"] {
            let result = list(
                &pool,
                company_id,
                ProductListQuery {
                    search: Some(gibberish.into()),
                    limit: 100,
                    ..Default::default()
                },
            )
            .await;
            assert_eq!(
                result.total, 0,
                "input pure-opérateurs `{gibberish}` doit retourner 0, pas tout le catalogue"
            );
            assert!(result.items.is_empty());
        }

        cleanup_test_products(&pool, company_id).await;
    }

    /// Régression detector inversé pour KF-005 v0.1 : asserte que la
    /// recherche par fragment-mid-word est PERDUE en BOOLEAN MODE +
    /// prefix wildcard. Si une future migration MariaDB ajoute le suffix
    /// wildcard support, ou si Kesh migre vers Sphinx/Manticore (v0.3+),
    /// OU si la config `innodb_ft_min_token_size=1` est appliquée, ce
    /// test FAILERA et devra être inversé pour asserter le nouveau
    /// comportement (match attendu).
    #[tokio::test]
    async fn test_search_no_longer_matches_mid_word() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Cremant Alsace"),
            today(),
        )
        .await
        .unwrap();

        // « mant » fragment mid-word de « Cremant » → 0 résultat.
        let mid = list(
            &pool,
            company_id,
            ProductListQuery {
                search: Some("mant".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await;
        assert_eq!(
            mid.total, 0,
            "régression mid-word search documentée : `mant` ne doit plus matcher `Cremant`"
        );

        // Préfixe `crem` matche bien.
        let prefix = list(
            &pool,
            company_id,
            ProductListQuery {
                search: Some("crem".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await;
        assert!(
            prefix.items.iter().any(|p| p.name.contains("Cremant")),
            "préfixe `crem` doit matcher `Cremant` via FULLTEXT prefix wildcard"
        );

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_list_sort_order() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Charlie"),
            today(),
        )
        .await
        .unwrap();
        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Alpha"),
            today(),
        )
        .await
        .unwrap();
        create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Bravo"),
            today(),
        )
        .await
        .unwrap();

        let asc = list(
            &pool,
            company_id,
            ProductListQuery {
                search: Some("TestProduct".into()),
                sort_by: ProductSortBy::Name,
                sort_direction: SortDirection::Asc,
                limit: 100,
                ..Default::default()
            },
        )
        .await;
        let names: Vec<_> = asc.items.iter().map(|p| p.name.as_str()).collect();
        let a = names.iter().position(|n| n.contains("Alpha")).unwrap();
        let b = names.iter().position(|n| n.contains("Bravo")).unwrap();
        let c = names.iter().position(|n| n.contains("Charlie")).unwrap();
        assert!(a < b && b < c);

        // Couvre les 3 autres variants whitelist (ne crash pas).
        for sb in [
            ProductSortBy::UnitPrice,
            ProductSortBy::VatRate,
            ProductSortBy::CreatedAt,
        ] {
            let _ = list(
                &pool,
                company_id,
                ProductListQuery {
                    search: Some("TestProduct".into()),
                    sort_by: sb,
                    limit: 100,
                    ..Default::default()
                },
            )
            .await;
        }

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_archived_excluded_by_default() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let active = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct Active"),
            today(),
        )
        .await
        .unwrap();
        let to_arch = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct ToArch"),
            today(),
        )
        .await
        .unwrap();
        archive(
            &pool,
            company_id,
            to_arch.id,
            to_arch.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            today(),
        )
        .await
        .unwrap();

        let default_list = list(
            &pool,
            company_id,
            ProductListQuery {
                search: Some("TestProduct".into()),
                limit: 100,
                ..Default::default()
            },
        )
        .await;
        assert!(default_list.items.iter().any(|p| p.id == active.id));
        assert!(!default_list.items.iter().any(|p| p.id == to_arch.id));

        let full = list(
            &pool,
            company_id,
            ProductListQuery {
                search: Some("TestProduct".into()),
                include_archived: true,
                limit: 100,
                ..Default::default()
            },
        )
        .await;
        assert!(full.items.iter().any(|p| p.id == to_arch.id));

        cleanup_test_products(&pool, company_id).await;
    }

    #[tokio::test]
    async fn test_db_rejects_negative_price_via_direct_insert() {
        // Défense en profondeur : vérifie que le CHECK constraint fonctionne
        // indépendamment du handler (cas migration bugguée / seed SQL direct).
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let err = sqlx::query(
            "INSERT INTO products (company_id, name, unit_price, vat_rate) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind("TestProduct NegativePrice")
        .bind(dec!(-1.0000))
        .bind(dec!(8.10))
        .execute(&pool)
        .await
        .unwrap_err();

        let mapped = map_db_error(err);
        assert!(matches!(mapped, DbError::CheckConstraintViolation(_)));

        cleanup_test_products(&pool, company_id).await;
    }

    // ======================================================================
    // Story 16-2a (#144) — compte de produit sur la fiche produit.
    // ======================================================================

    /// Crée un compte de produit utilisable pour les tests, et rend son id.
    ///
    /// Numéro dérivé du suffixe pour éviter la collision sur
    /// `uq_accounts_company_number` entre tests.
    async fn seed_revenue_account(pool: &MySqlPool, company_id: i64, suffix: &str) -> i64 {
        let number = format!("39{suffix}");
        // ⚠️ Ne PAS jeter l'erreur du nettoyage par un `.ok()`. Ces tests
        // tournent sur `test_pool()` — base **partagée et persistante**,
        // contrairement aux `#[sqlx::test]` du reste du crate — et aucun ne
        // supprime son compte `39xx` en fin de test. Un run interrompu laisse
        // donc un produit référencer ce compte : le `DELETE` viole alors
        // `fk_products_default_revenue_account` (`ON DELETE RESTRICT`), et si
        // l'échec est avalé, c'est l'`INSERT` suivant qui panique sur
        // `uq_accounts_company_number` — le diagnostic arrive à un endroit qui
        // n'est pas celui du défaut. *(Passe 1 de revue.)*
        sqlx::query("DELETE FROM accounts WHERE company_id = ? AND number = ?")
            .bind(company_id)
            .bind(&number)
            .execute(pool)
            .await
            .unwrap_or_else(|e| {
                panic!(
                    "nettoyage du compte {number} impossible — un produit d'un run \
                     précédent le référence-t-il encore ? ({e})"
                )
            });
        let row: (i64,) = sqlx::query_as(
            "INSERT INTO accounts (company_id, number, name, account_type, active, version) \
             VALUES (?, ?, 'TestProduct compte', 'Revenue', TRUE, 1) RETURNING id",
        )
        .bind(company_id)
        .bind(&number)
        .fetch_one(pool)
        .await
        .expect("seed du compte de produit");
        row.0
    }

    /// Le champ persiste à la création et se relit à l'identique.
    #[tokio::test]
    async fn revenue_account_persists_and_reads_back() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;
        let account_id = seed_revenue_account(&pool, company_id, "01").await;

        let mut new = new_product(company_id, "TestProduct Persist");
        new.default_revenue_account_id = Some(account_id);
        let created = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new,
            today(),
        )
        .await
        .unwrap();
        assert_eq!(created.default_revenue_account_id, Some(account_id));

        let found = find_by_id(&pool, company_id, created.id)
            .await
            .unwrap()
            .expect("produit relu");
        assert_eq!(
            found.default_revenue_account_id,
            Some(account_id),
            "le compte doit être relu par FIND_BY_ID_SCOPED_SQL — une colonne absente \
             de cette SECONDE liste écrite à la main donnerait un ColumnNotFound"
        );

        cleanup_test_products(&pool, company_id).await;
    }

    /// **(a)** Modifier le SEUL compte n'est PAS un no-op : `version` est bumpée
    /// et l'audit écrit.
    ///
    /// Cible de la **mutation 3** (retrait du champ d'`is_no_op_change`).
    /// Distinct du test (b) ci-dessous, et c'est délibéré : sous la mutation 3
    /// ce scénario devient un no-op, `update` rollback et rend `before` **avant
    /// d'écrire l'audit**. Fusionner les deux ferait rougir (b) sous la
    /// mutation 3 aussi, contredisant « chaque mutation tue le test visé ET LUI
    /// SEUL ».
    #[tokio::test]
    async fn changing_only_the_account_bumps_version_and_writes_audit() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;
        let account_id = seed_revenue_account(&pool, company_id, "02").await;

        let created = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct OnlyAccount"),
            today(),
        )
        .await
        .unwrap();
        assert_eq!(created.default_revenue_account_id, None);

        let mut changes = product_to_update(&created);
        changes.default_revenue_account_id = Some(account_id);
        let updated = update(
            &pool,
            company_id,
            created.id,
            created.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            changes,
            today(),
            true,
        )
        .await
        .unwrap();

        assert_eq!(
            updated.version,
            created.version + 1,
            "modifier le seul compte doit bumper la version — non étendu, \
             `is_no_op_change` prendrait ce changement pour un no-op et l'API \
             répondrait succès sans rien écrire"
        );
        assert_eq!(updated.default_revenue_account_id, Some(account_id));

        let entries = audit_log::find_by_entity(&pool, "product", updated.id, 10)
            .await
            .unwrap();
        assert!(
            entries.iter().any(|e| e.action == "product.updated"),
            "une entrée d'audit product.updated doit exister"
        );

        cleanup_test_products(&pool, company_id).await;
    }

    /// **(b)** L'audit montre le changement DE COMPTE, clé par clé.
    ///
    /// Cible de la **mutation 4** (retrait du champ de
    /// `product_snapshot_json`). L'assertion porte sur **la clé**, jamais sur
    /// l'égalité globale des deux objets : `version` fait partie du snapshot et
    /// l'`UPDATE` la bumpe, donc `before != after` serait vrai **à tout coup**
    /// et le test resterait vert sous sa propre mutation.
    ///
    /// Le scénario modifie AUSSI le nom, pour que l'`UPDATE` aboutisse même
    /// sous la mutation 3 — sans quoi ce test rougirait pour la mauvaise raison.
    #[tokio::test]
    async fn audit_shows_the_account_change_key_by_key() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;
        let account_id = seed_revenue_account(&pool, company_id, "03").await;

        let created = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct AuditKey"),
            today(),
        )
        .await
        .unwrap();

        let mut changes = product_to_update(&created);
        changes.name = "TestProduct AuditKey Renamed".into();
        changes.default_revenue_account_id = Some(account_id);
        let updated = update(
            &pool,
            company_id,
            created.id,
            created.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            changes,
            today(),
            true,
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "product", updated.id, 10)
            .await
            .unwrap();
        let upd = entries
            .iter()
            .find(|e| e.action == "product.updated")
            .expect("audit entry product.updated must exist");
        let details = upd.details_json.as_ref().unwrap();
        let before = details.get("before").expect("wrapper must have 'before'");
        let after = details.get("after").expect("wrapper must have 'after'");

        // La clé doit être PRÉSENTE des deux côtés : absente, `get` rendrait
        // `None` des deux côtés et une comparaison naïve les croirait égaux.
        assert!(
            before.get("defaultRevenueAccountId").is_some(),
            "la clé doit figurer dans le snapshot `before`"
        );
        assert!(
            after.get("defaultRevenueAccountId").is_some(),
            "la clé doit figurer dans le snapshot `after`"
        );
        assert!(
            before.get("defaultRevenueAccountId").unwrap().is_null(),
            "avant : aucun compte"
        );
        assert_eq!(
            after
                .get("defaultRevenueAccountId")
                .and_then(|v| v.as_i64()),
            Some(account_id),
            "après : le compte posé — sans cette clé au snapshot, l'audit tairait \
             la seule chose qui a changé"
        );

        cleanup_test_products(&pool, company_id).await;
    }

    /// Une modification sans aucun changement reste un no-op, même avec un
    /// compte posé — la garde d'`is_no_op_change` ne se déclenche pas à tort.
    #[tokio::test]
    async fn identical_payload_with_account_stays_no_op() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;
        let account_id = seed_revenue_account(&pool, company_id, "04").await;

        let mut new = new_product(company_id, "TestProduct NoOp");
        new.default_revenue_account_id = Some(account_id);
        let created = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new,
            today(),
        )
        .await
        .unwrap();

        let unchanged = update(
            &pool,
            company_id,
            created.id,
            created.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            product_to_update(&created),
            today(),
            true,
        )
        .await
        .unwrap();

        assert_eq!(
            unchanged.version, created.version,
            "payload identique => no-op, version inchangée"
        );

        cleanup_test_products(&pool, company_id).await;
    }

    /// Le corps d'un `PUT` identique au `GET` : le prix **du jour** (Story
    /// 70-1a, F5), le type absent (inchangé).
    fn product_to_update(p: &PricedProduct) -> ProductUpdate {
        ProductUpdate {
            name: p.name.clone(),
            description: p.description.clone(),
            unit_price: p.unit_price,
            vat_rate: p.vat_rate,
            product_type: None,
            default_revenue_account_id: p.default_revenue_account_id,
            vat_code_id: p.vat_code_id,
            price_type: p.price_type,
        }
    }

    /// KF-004 : payload identique → pas de bump version, pas d'audit_log.
    #[tokio::test]
    async fn update_no_op_returns_unchanged_entity_no_audit() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct NoOp"),
            today(),
        )
        .await
        .unwrap();
        let version_initial = product.version;
        let updated_at_initial = product.updated_at;

        let result = update(
            &pool,
            company_id,
            product.id,
            version_initial,
            crate::entities::Acteur::utilisateur(admin_user_id),
            product_to_update(&product),
            today(),
            true,
        )
        .await
        .unwrap();

        assert_eq!(result.version, version_initial);
        assert_eq!(result.updated_at, updated_at_initial);

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'product' AND entity_id = ? AND action = 'product.updated'",
        )
        .bind(product.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count.0, 0);

        cleanup_test_products(&pool, company_id).await;
    }

    /// KF-004 régression : modifier `unit_price` → bump version + audit log présent.
    #[tokio::test]
    async fn update_partial_change_bumps_version() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        cleanup_test_products(&pool, company_id).await;

        let product = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new_product(company_id, "TestProduct PriceUp"),
            today(),
        )
        .await
        .unwrap();
        let version_initial = product.version;

        let mut changes = product_to_update(&product);
        changes.unit_price = dec!(150.00);

        let result = update(
            &pool,
            company_id,
            product.id,
            version_initial,
            crate::entities::Acteur::utilisateur(admin_user_id),
            changes,
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(result.version, version_initial + 1);
        assert_eq!(result.unit_price, dec!(150.0000));

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'product' AND entity_id = ? AND action = 'product.updated'",
        )
        .bind(product.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count.0, 1);

        cleanup_test_products(&pool, company_id).await;
    }

    // ======================================================================
    // Story 70-1a (#1832) — l'historique daté des prix.
    //
    // Chaque test nomme ses articles `TestPrix <nom du test>` et ne nettoie
    // que les siens : les tests de ce module tournent en parallèle sur la même
    // base persistante.
    // ======================================================================

    /// Crée un article `TestPrix <suffixe>` à 100.00, au jour des tests.
    async fn prix_article(pool: &MySqlPool, company_id: i64, suffixe: &str) -> PricedProduct {
        let name = format!("TestPrix {suffixe}");
        cleanup_products_like(pool, company_id, &name).await;
        let admin = get_admin_user_id(pool).await;
        create(
            pool,
            crate::entities::Acteur::utilisateur(admin),
            new_product(company_id, &name),
            today(),
        )
        .await
        .unwrap()
    }

    async fn miroir(pool: &MySqlPool, id: i64) -> Decimal {
        sqlx::query_scalar("SELECT unit_price FROM products WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// F1 (mutation M4) : un prix daté **postérieur** à toutes les entrées
    /// devient le miroir — sans quoi le miroir ne changerait pas et le test ne
    /// prouverait rien.
    #[tokio::test]
    async fn add_price_recalcule_le_miroir() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "MiroirAjout").await;
        assert_eq!(miroir(&pool, p.id).await, dec!(100));

        let after = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2027, 4, 1),
            dec!(130),
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(
            after.version,
            p.version + 1,
            "la version de l'article monte"
        );
        assert_eq!(
            after.unit_price,
            dec!(100),
            "relu au jour : le prix du jour"
        );
        assert_eq!(
            miroir(&pool, p.id).await,
            dec!(130),
            "le miroir suit le dernier prix daté"
        );

        let entries = audit_log::find_by_entity(&pool, "product", p.id, 10)
            .await
            .unwrap();
        let added = entries
            .iter()
            .find(|e| e.action == "product.price_added")
            .expect("audit product.price_added");
        let details = added.details_json.as_ref().unwrap();
        assert_eq!(details["validFrom"], "2027-04-01");
        assert_eq!(details["unitPrice"], "130");

        cleanup_products_like(&pool, c, "TestPrix MiroirAjout").await;
    }

    /// F4 (mutation M5) : la dernière entrée ne se retire pas ; une autre, si.
    #[tokio::test]
    async fn remove_price_refuse_la_derniere_entree() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "Derniere").await;
        let history = list_prices(&pool, c, p.id).await.unwrap();
        assert_eq!(history.len(), 1);

        let err = remove_price(&pool, admin, c, p.id, p.version, history[0].id, today())
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::ProductPriceLastEntry), "{err:?}");
        assert_eq!(list_prices(&pool, c, p.id).await.unwrap().len(), 1);

        let p2 = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2027, 1, 1),
            dec!(120),
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(miroir(&pool, p.id).await, dec!(120));
        let removed = remove_price(&pool, admin, c, p.id, p2.version, history[0].id, today())
            .await
            .unwrap();
        assert_eq!(removed.version, p2.version + 1);
        assert_eq!(
            removed.unit_price,
            dec!(120),
            "avant la première entrée restante, le premier prix (DP4)"
        );
        assert_eq!(miroir(&pool, p.id).await, dec!(120));

        cleanup_products_like(&pool, c, "TestPrix Derniere").await;
    }

    /// F4 : une date déjà portée est refusée par la contrainte nommée.
    #[tokio::test]
    async fn add_price_refuse_une_date_deja_portee() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "DatePortee").await;

        let err = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            today(),
            dec!(1),
            today(),
            true,
        )
        .await
        .unwrap_err();
        match err {
            DbError::UniqueConstraintViolation(m) => {
                assert!(m.contains("uq_product_prices_product_date"), "{m}")
            }
            autre => panic!("attendu la contrainte d'unicité nommée, reçu {autre:?}"),
        }

        cleanup_products_like(&pool, c, "TestPrix DatePortee").await;
    }

    /// F5, F1 (mutation M12) : un prix futur existe ; un `PUT` qui ne change que
    /// le nom laisse le miroir au prix futur.
    #[tokio::test]
    async fn update_garde_le_miroir_sur_le_prix_futur() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "MiroirFutur").await;
        let p = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2027, 4, 1),
            dec!(120),
            today(),
            true,
        )
        .await
        .unwrap();

        let mut changes = product_to_update(&p);
        changes.name = "TestPrix MiroirFutur bis".into();
        let after = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            changes,
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(after.version, p.version + 1);
        assert_eq!(after.unit_price, dec!(100), "le prix du jour, inchangé");
        assert_eq!(
            miroir(&pool, p.id).await,
            dec!(120),
            "le miroir reste le prix futur déjà annoncé"
        );
        assert_eq!(
            list_prices(&pool, c, p.id).await.unwrap().len(),
            2,
            "aucune entrée écrite : le prix du jour n'a pas changé"
        );

        cleanup_products_like(&pool, c, "TestPrix MiroirFutur%").await;
    }

    /// AC-8 (mutation M16) : prix futur à 120.00, `PUT` du prix de 100.00 à
    /// 110.00 → l'audit montre 100.00 → 110.00, non 120.00 → 120.00, et nomme
    /// l'entrée du jour écrite.
    #[tokio::test]
    async fn update_audit_montre_le_prix_du_jour() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "AuditJour").await;
        let p = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2027, 4, 1),
            dec!(120),
            today(),
            true,
        )
        .await
        .unwrap();

        let mut changes = product_to_update(&p);
        changes.unit_price = dec!(110);
        let after = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            changes,
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(after.unit_price, dec!(110));

        let entries = audit_log::find_by_entity(&pool, "product", p.id, 10)
            .await
            .unwrap();
        let upd = entries
            .iter()
            .find(|e| e.action == "product.updated")
            .expect("audit product.updated");
        let details = upd.details_json.as_ref().unwrap();
        assert_eq!(details["before"]["unitPrice"], "100.0000");
        assert_eq!(details["after"]["unitPrice"], "110.0000");
        assert_eq!(details["priceEntry"]["validFrom"], "2026-06-15");
        assert_eq!(details["priceEntry"]["unitPrice"], "110");

        cleanup_products_like(&pool, c, "TestPrix AuditJour").await;
    }

    /// AC-8 (mutations M14, M14b) : le tri `UnitPrice` suit le prix **en
    /// vigueur** à la date de la liste — trois articles dont le miroir (prix
    /// futur) **inverse** l'ordre, et un dont la première entrée est postérieure
    /// à la date (repli DP4). L'ordre rendu est celui des prix affichés.
    #[tokio::test]
    async fn tri_unit_price_au_prix_en_vigueur() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        cleanup_products_like(&pool, c, "TestTri %").await;
        let date = d(2026, 9, 1);

        // A : 100 aujourd'hui, 500 au 2027-01-01 (miroir 500).
        // B : 200 aujourd'hui, 50 au 2027-01-01 (miroir 50).
        // C : créé en 2026-12-01 (après la date) à 150 : avant sa première
        //     entrée, le premier prix (DP4) vaut 150.
        let mut ids = Vec::new();
        for (name, prix, jour, futur) in [
            ("TestTri A", dec!(100), today(), Some(dec!(500))),
            ("TestTri B", dec!(200), today(), Some(dec!(50))),
            ("TestTri C", dec!(150), d(2026, 12, 1), None),
        ] {
            let mut new = new_product(c, name);
            new.unit_price = prix;
            let p = create(
                &pool,
                crate::entities::Acteur::utilisateur(admin),
                new,
                jour,
            )
            .await
            .unwrap();
            if let Some(f) = futur {
                add_price(
                    &pool,
                    crate::entities::Acteur::utilisateur(admin),
                    c,
                    p.id,
                    p.version,
                    d(2027, 1, 1),
                    f,
                    today(),
                    true,
                )
                .await
                .unwrap();
            }
            ids.push(p.id);
        }

        let result = list_by_company_paginated(
            &pool,
            c,
            ProductListQuery {
                search: Some("TestTri".into()),
                sort_by: ProductSortBy::UnitPrice,
                sort_direction: SortDirection::Asc,
                limit: 100,
                ..Default::default()
            },
            date,
        )
        .await
        .unwrap();
        let rendu: Vec<(&str, Decimal)> = result
            .items
            .iter()
            .map(|p| (p.name.as_str(), p.unit_price))
            .collect();
        assert_eq!(
            rendu,
            vec![
                ("TestTri A", dec!(100.0000)),
                ("TestTri C", dec!(150.0000)),
                ("TestTri B", dec!(200.0000)),
            ],
            "trié sur le prix en vigueur au {date}, non sur le miroir (500, 150, 50)"
        );

        cleanup_products_like(&pool, c, "TestTri %").await;
    }
    // ======================================================================
    // Story 70-1c (#1832, DP18 à DP22) — les droits sur l'historique des prix,
    // jugés dans la transaction (`may_rewrite`).
    // ======================================================================

    /// Pose `created_at` (UTC) par SQL : la base le pose à l'heure réelle, et
    /// le jour des tests (2026-06-15) est fixé (AC-2, montage de `created_at`).
    async fn poser_created_at(pool: &MySqlPool, id: i64, instant_utc: &str) {
        sqlx::query("UPDATE products SET created_at = ? WHERE id = ?")
            .bind(instant_utc)
            .bind(id)
            .execute(pool)
            .await
            .expect("created_at posé par SQL");
    }

    /// Un article `TestPrix <suffixe>` créé **un jour antérieur** (la veille du
    /// jour des tests) : le verrou du jour mord.
    async fn article_ancien(pool: &MySqlPool, c: i64, suffixe: &str) -> PricedProduct {
        let p = prix_article(pool, c, suffixe).await;
        poser_created_at(pool, p.id, "2026-06-14 12:00:00").await;
        p
    }

    fn maj_prix(nom: &str, prix: Decimal) -> ProductUpdate {
        ProductUpdate {
            name: nom.into(),
            description: None,
            unit_price: prix,
            vat_rate: dec!(8.10),
            product_type: None,
            default_revenue_account_id: None,
            vat_code_id: None,
            price_type: Default::default(),
        }
    }

    /// L'état observable d'un article : version, nom, historique, nombre de
    /// lignes d'audit — pour prouver qu'un refus n'écrit rien (DP22).
    async fn etat(
        pool: &MySqlPool,
        c: i64,
        id: i64,
    ) -> (i32, String, Vec<(NaiveDate, Decimal)>, usize) {
        let p = find_by_id(pool, c, id).await.unwrap().unwrap();
        let h = list_prices(pool, c, id)
            .await
            .unwrap()
            .into_iter()
            .map(|e| (e.valid_from, e.unit_price))
            .collect();
        let audit = audit_log::find_by_entity(pool, "product", id, 50)
            .await
            .unwrap()
            .len();
        (p.version, p.name, h, audit)
    }

    /// AC-5, F3 (mutations M1, M3) : une date passée est refusée sous le
    /// verrou à qui n'a pas `may_rewrite` ; ni ligne, ni `version`, ni audit.
    #[tokio::test]
    async fn add_price_refuse_une_date_passee_sans_droit() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "PasseRefus").await;
        let avant = etat(&pool, c, p.id).await;

        let err = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2026, 6, 14),
            dec!(90),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::ProductPricePastForbidden), "{err:?}");
        assert_eq!(err.error_code(), "PRODUCT_PRICE_PAST_FORBIDDEN");
        assert_eq!(etat(&pool, c, p.id).await, avant, "rien n'est écrit");

        // Avec le droit : le rétroactif passe.
        let ok = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2026, 6, 14),
            dec!(90),
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(ok.version, p.version + 1);

        cleanup_products_like(&pool, c, "TestPrix PasseRefus").await;
    }

    /// AC-5, F3 (mutation M2) : aujourd'hui exactement et le futur ne sont pas
    /// rétroactifs ; la date passée déjà portée est refusée par le droit
    /// **avant** la contrainte (F5, étape 6 avant 7).
    #[tokio::test]
    async fn add_price_sans_droit_jour_et_futur_permis_passe_porte_refuse() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "JourFutur").await;
        // L'entrée de création passe à la veille : la date du jour est libre.
        sqlx::query("UPDATE product_prices SET valid_from = ? WHERE product_id = ?")
            .bind(d(2026, 6, 14))
            .bind(p.id)
            .execute(&pool)
            .await
            .unwrap();

        let p = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            today(),
            dec!(110),
            today(),
            false,
        )
        .await
        .expect("la date du jour n'est pas rétroactive (M2)");
        let p = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2026, 6, 16),
            dec!(120),
            today(),
            false,
        )
        .await
        .expect("une date future est permise");

        // 2026-06-14 est déjà portée : le droit passe avant la contrainte.
        let err = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2026, 6, 14),
            dec!(1),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::ProductPricePastForbidden), "{err:?}");
        // L'administrateur reçoit, lui, la contrainte.
        let err = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2026, 6, 14),
            dec!(1),
            today(),
            true,
        )
        .await
        .unwrap_err();
        assert!(
            matches!(&err, DbError::UniqueConstraintViolation(m) if m.contains("uq_product_prices_product_date")),
            "{err:?}"
        );

        cleanup_products_like(&pool, c, "TestPrix JourFutur").await;
    }

    /// AC-5, F5 (mutation M6) : le contrôle de date passe **après** l'archivage
    /// et la `version`.
    #[tokio::test]
    async fn add_price_ordre_archive_et_version_avant_la_date() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "OrdreAjout").await;

        let err = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version + 7,
            d(2026, 6, 1),
            dec!(1),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");

        let archive_p = archive(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            today(),
        )
        .await
        .unwrap();
        let err = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            archive_p.version,
            d(2026, 6, 1),
            dec!(1),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)), "{err:?}");

        cleanup_products_like(&pool, c, "TestPrix OrdreAjout").await;
    }

    /// AC-5, F4 (mutations M8, M12) : le remplacement du prix du jour est refusé
    /// à qui n'a pas `may_rewrite`, sur un article ancien ; l'article reste
    /// intact — **nom compris** (DP22, M10) ; `may_rewrite` l'autorise.
    #[tokio::test]
    async fn update_refuse_le_remplacement_du_jour_sans_droit() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        cleanup_products_like(&pool, c, "TestPrix JourVerrou%").await;
        let p = article_ancien(&pool, c, "JourVerrou").await;
        let avant = etat(&pool, c, p.id).await;

        let err = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix JourVerrou renommé", dec!(150)),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::ProductPriceTodayLocked), "{err:?}");
        assert_eq!(err.error_code(), "PRODUCT_PRICE_TODAY_LOCKED");
        assert_eq!(
            etat(&pool, c, p.id).await,
            avant,
            "ni nom, ni prix, ni version, ni audit"
        );

        let ok = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix JourVerrou renommé", dec!(150)),
            today(),
            true,
        )
        .await
        .unwrap();
        assert_eq!(ok.unit_price, dec!(150));
        assert_eq!(ok.version, p.version + 1);

        cleanup_products_like(&pool, c, "TestPrix JourVerrou%").await;
    }

    /// AC-5, DP20 (mutations M14, M15) : un article créé le jour même (jour de
    /// Zurich de `created_at`) garde son prix du jour remplaçable ; la
    /// frontière se juge sur le jour de Zurich, non sur le jour UTC.
    #[tokio::test]
    async fn update_article_cree_aujourdhui_remplacable_frontiere_de_zurich() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;

        // Créé à 12:00 UTC le jour J (jour de Zurich = J) : remplaçable.
        let p = prix_article(&pool, c, "CreeAujourdhui").await;
        poser_created_at(&pool, p.id, "2026-06-15 12:00:00").await;
        let ok = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix CreeAujourdhui", dec!(140)),
            today(),
            false,
        )
        .await
        .expect("article créé aujourd'hui : le comptable remplace (M14)");
        assert_eq!(ok.unit_price, dec!(140));

        // Frontière (été, UTC+2) : created_at = J-1 22:15 UTC = J 00:15 à
        // Zurich → créé aujourd'hui, bien que le jour UTC soit J-1 (M15).
        let p = prix_article(&pool, c, "CreeFrontiere").await;
        poser_created_at(&pool, p.id, "2026-06-14 22:15:00").await;
        update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix CreeFrontiere", dec!(141)),
            today(),
            false,
        )
        .await
        .expect("le jour de Zurich de created_at est aujourd'hui (M15)");

        // J-1 21:45 UTC = J-1 23:45 à Zurich → créé hier : verrou.
        let p = prix_article(&pool, c, "CreeHier").await;
        poser_created_at(&pool, p.id, "2026-06-14 21:45:00").await;
        let err = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix CreeHier", dec!(142)),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::ProductPriceTodayLocked), "{err:?}");

        cleanup_products_like(&pool, c, "TestPrix Cree%").await;
    }

    /// AC-5, F4 (mutations M7, M13) : un `PUT` qui ne change pas le prix n'est
    /// jamais refusé pour ce motif ; une entrée **future** n'est pas une entrée
    /// du jour (le prix du jour s'écrit).
    #[tokio::test]
    async fn update_sans_changement_de_prix_et_prix_futur_non_verrouilles() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;

        // M7 : même prix, nom changé, entrée du jour présente, article ancien.
        cleanup_products_like(&pool, c, "TestPrix MemePrix%").await;
        let p = article_ancien(&pool, c, "MemePrix").await;
        let ok = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix MemePrix bis", dec!(100)),
            today(),
            false,
        )
        .await
        .expect("même prix : jamais refusé pour le verrou du jour (M7)");
        assert_eq!(ok.product.name, "TestPrix MemePrix bis");

        // M13 : prix futur, aucune entrée du jour (fixture SQL).
        let p = article_ancien(&pool, c, "FuturSeul").await;
        let p = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2026, 9, 1),
            dec!(120),
            today(),
            true,
        )
        .await
        .unwrap();
        sqlx::query(
            "UPDATE product_prices SET valid_from = ? WHERE product_id = ? AND valid_from = ?",
        )
        .bind(d(2026, 6, 14))
        .bind(p.id)
        .bind(today())
        .execute(&pool)
        .await
        .unwrap();
        let ok = update(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix FuturSeul", dec!(105)),
            today(),
            false,
        )
        .await
        .expect("aucune entrée du jour : le prix du jour s'écrit (M13)");
        assert_eq!(ok.unit_price, dec!(105));
        let h = list_prices(&pool, c, p.id).await.unwrap();
        assert!(
            h.iter().any(|e| e.valid_from == today()),
            "entrée du jour écrite"
        );

        cleanup_products_like(&pool, c, "TestPrix MemePrix%").await;
        cleanup_products_like(&pool, c, "TestPrix FuturSeul").await;
    }

    /// AC-5, F5 (mutation M6) : paires de dépôt de `update(may_rewrite = false)`,
    /// entrée du jour présente — archivé et `version` périmée passent avant le
    /// verrou du jour.
    #[tokio::test]
    async fn update_ordre_archive_et_version_avant_le_verrou_du_jour() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;

        let p = article_ancien(&pool, c, "OrdreMaj").await;
        let err = update(
            &pool,
            c,
            p.id,
            p.version + 3,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix OrdreMaj", dec!(150)),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");

        let a = archive(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            today(),
        )
        .await
        .unwrap();
        let err = update(
            &pool,
            c,
            p.id,
            a.version,
            crate::entities::Acteur::utilisateur(admin),
            maj_prix("TestPrix OrdreMaj", dec!(150)),
            today(),
            false,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)), "{err:?}");

        cleanup_products_like(&pool, c, "TestPrix OrdreMaj").await;
    }

    /// AC-5, F4 : `remove_price` ne reçoit pas `may_rewrite` (le droit est celui
    /// de la route) ; son comportement ne change pas.
    #[tokio::test]
    async fn remove_price_inchange_par_la_70_1c() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "RetraitInchange").await;
        let p = add_price(
            &pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            d(2027, 1, 1),
            dec!(120),
            today(),
            true,
        )
        .await
        .unwrap();
        let h = list_prices(&pool, c, p.id).await.unwrap();
        remove_price(&pool, admin, c, p.id, p.version, h[1].id, today())
            .await
            .unwrap();
        cleanup_products_like(&pool, c, "TestPrix RetraitInchange").await;
    }

    // ======================================================================
    // Story 70-1b-4 (#1832, G1) — remplacer le prix daté d'aujourd'hui.
    // Mutations, chacune rouge : M1 sans contrôle de la date et M5 sans
    // `product_id` dans `price_entry_in_tx` (`…ordre_des_refus`) ; M2 sans
    // `write_mirror_in_tx` (`…recalcule_le_miroir`) ; M3 sans montée de la
    // `version` (`…change_le_seul_montant_du_jour`) ; M4 montants intervertis à
    // l'audit (`products_price_rights_e2e::audit_du_remplacement_…`).
    // ======================================================================

    /// Remplace, au jour des tests, l'entrée `price_id`.
    async fn remplacer(
        pool: &MySqlPool,
        c: i64,
        id: i64,
        version: i32,
        price_id: i64,
        prix: Decimal,
    ) -> Result<PricedProduct, DbError> {
        let admin = get_admin_user_id(pool).await;
        replace_price(
            pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            id,
            version,
            price_id,
            prix,
            today(),
        )
        .await
    }

    /// Ajoute, au jour des tests, un prix daté ; rend l'article relu.
    async fn ajouter(
        pool: &MySqlPool,
        c: i64,
        p: &PricedProduct,
        date: NaiveDate,
        prix: Decimal,
    ) -> PricedProduct {
        let admin = get_admin_user_id(pool).await;
        add_price(
            pool,
            crate::entities::Acteur::utilisateur(admin),
            c,
            p.id,
            p.version,
            date,
            prix,
            today(),
            true,
        )
        .await
        .unwrap()
    }

    /// Les `details_json` des remplacements d'un article, du plus ancien au plus
    /// récent.
    async fn audits_de_remplacement(pool: &MySqlPool, id: i64) -> Vec<serde_json::Value> {
        let mut entries = audit_log::find_by_entity(pool, "product", id, 50)
            .await
            .unwrap();
        entries.retain(|e| e.action == "product.price_replaced");
        entries.sort_by_key(|e| e.id);
        entries
            .into_iter()
            .map(|e| e.details_json.unwrap())
            .collect()
    }

    /// AC-1, F4 (mutation M3) : seul le montant de l'entrée du jour change —
    /// `id`, date, `created_at` et les autres entrées restent ; la `version`
    /// monte d'un cran. Le même montant ne fait pas exception.
    #[tokio::test]
    async fn replace_price_change_le_seul_montant_du_jour() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let p = prix_article(&pool, c, "RemplaceMontant").await;
        let p = ajouter(&pool, c, &p, d(2026, 1, 1), dec!(80)).await;
        let p = ajouter(&pool, c, &p, d(2027, 1, 1), dec!(120)).await;
        let avant = list_prices(&pool, c, p.id).await.unwrap();
        assert_eq!(avant[1].valid_from, today(), "montage : l'entrée du jour");

        let r = remplacer(&pool, c, p.id, p.version, avant[1].id, dec!(105.5))
            .await
            .unwrap();
        assert_eq!(r.version, p.version + 1);
        assert_eq!(r.unit_price, dec!(105.5), "relu au jour");

        let apres = list_prices(&pool, c, p.id).await.unwrap();
        assert_eq!(apres.len(), 3);
        for (a, b) in avant.iter().zip(&apres) {
            assert_eq!(
                (a.id, a.valid_from, a.created_at),
                (b.id, b.valid_from, b.created_at),
                "l'entrée reste la même"
            );
        }
        let montants: Vec<Decimal> = apres.iter().map(|e| e.unit_price).collect();
        assert_eq!(montants, vec![dec!(80), dec!(105.5), dec!(120)]);

        // Le même montant : `version` et audit comme pour un autre.
        let r2 = remplacer(&pool, c, p.id, r.version, avant[1].id, dec!(105.5))
            .await
            .unwrap();
        assert_eq!(r2.version, r.version + 1);
        assert_eq!(audits_de_remplacement(&pool, p.id).await.len(), 2);

        cleanup_products_like(&pool, c, "TestPrix RemplaceMontant").await;
    }

    /// AC-1, F1 de la 70-1a (mutation M2) : le miroir suit le remplacement quand
    /// l'entrée du jour est la dernière ; il reste au prix futur sinon.
    #[tokio::test]
    async fn replace_price_recalcule_le_miroir() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let p = prix_article(&pool, c, "RemplaceMiroir").await;
        let jour = list_prices(&pool, c, p.id).await.unwrap()[0].id;

        let p = remplacer(&pool, c, p.id, p.version, jour, dec!(111))
            .await
            .unwrap();
        assert_eq!(miroir(&pool, p.id).await, dec!(111), "sans prix futur");

        let p = ajouter(&pool, c, &p, d(2027, 1, 1), dec!(120)).await;
        let p = remplacer(&pool, c, p.id, p.version, jour, dec!(112))
            .await
            .unwrap();
        assert_eq!(p.unit_price, dec!(112));
        assert_eq!(miroir(&pool, p.id).await, dec!(120), "avec un prix futur");

        cleanup_products_like(&pool, c, "TestPrix RemplaceMiroir").await;
    }

    /// AC-2 (mutations M1, M5) : archivé, puis `version`, puis entrée
    /// introuvable (inexistante ou d'un **autre article** de la société), puis
    /// date. Chaque cas porte aussi le défaut suivant ; aucun n'écrit rien.
    #[tokio::test]
    async fn replace_price_ordre_des_refus() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let admin = get_admin_user_id(&pool).await;
        let p = prix_article(&pool, c, "RemplaceOrdre").await;
        let p = ajouter(&pool, c, &p, d(2026, 6, 14), dec!(80)).await;
        let p = ajouter(&pool, c, &p, d(2026, 6, 16), dec!(120)).await;
        let autre = prix_article(&pool, c, "RemplaceAutre").await;
        let h = list_prices(&pool, c, p.id).await.unwrap();
        let (hier, demain) = (h[0].id, h[2].id);
        let jour_autre = list_prices(&pool, c, autre.id).await.unwrap()[0].id;
        let avant = etat(&pool, c, p.id).await;
        let avant_autre = etat(&pool, c, autre.id).await;

        // La `version` périmée passe avant l'entrée introuvable.
        let err = remplacer(&pool, c, p.id, p.version + 7, jour_autre, dec!(1))
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");

        // L'entrée du jour d'un autre article, puis une entrée inexistante.
        for id in [jour_autre, i64::MAX] {
            let err = remplacer(&pool, c, p.id, p.version, id, dec!(1))
                .await
                .unwrap_err();
            assert!(matches!(err, DbError::NotFound), "{id} : {err:?}");
        }

        // Une entrée de la veille, puis une du lendemain.
        for id in [hier, demain] {
            let err = remplacer(&pool, c, p.id, p.version, id, dec!(1))
                .await
                .unwrap_err();
            assert!(matches!(err, DbError::ProductPriceNotToday), "{err:?}");
            assert_eq!(err.error_code(), "PRODUCT_PRICE_NOT_TODAY");
        }
        assert_eq!(etat(&pool, c, p.id).await, avant, "rien n'est écrit");
        assert_eq!(etat(&pool, c, autre.id).await, avant_autre);

        // Archivé, avec une `version` périmée.
        archive(
            &pool,
            c,
            p.id,
            p.version,
            crate::entities::Acteur::utilisateur(admin),
            today(),
        )
        .await
        .unwrap();
        let err = remplacer(&pool, c, p.id, p.version, hier, dec!(1))
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)), "{err:?}");

        cleanup_products_like(&pool, c, "TestPrix RemplaceOrdre").await;
        cleanup_products_like(&pool, c, "TestPrix RemplaceAutre").await;
    }

    /// AC-4 : deux remplacements de même `version` — un seul passe, l'autre est un
    /// conflit, une seule ligne d'audit. Prouve l'**issue**, non le verrou : la
    /// `version` de `bump_version_in_tx` suffirait à tenir ce test vert.
    #[tokio::test]
    async fn replace_price_concurrent_un_seul_passe() {
        let pool = test_pool().await;
        let c = get_company_id(&pool).await;
        let p = prix_article(&pool, c, "RemplaceConcurrent").await;
        let jour = list_prices(&pool, c, p.id).await.unwrap()[0].id;

        let (a, b) = tokio::join!(
            remplacer(&pool, c, p.id, p.version, jour, dec!(101)),
            remplacer(&pool, c, p.id, p.version, jour, dec!(102)),
        );
        let (gagnant, perdant) = match (a, b) {
            (Ok(g), Err(e)) | (Err(e), Ok(g)) => (g, e),
            autre => panic!("un seul remplacement doit passer : {autre:?}"),
        };
        assert!(
            matches!(perdant, DbError::OptimisticLockConflict),
            "{perdant:?}"
        );
        assert_eq!(gagnant.version, p.version + 1);
        let h = list_prices(&pool, c, p.id).await.unwrap();
        assert_eq!(h[0].unit_price, gagnant.unit_price);
        assert_eq!(audits_de_remplacement(&pool, p.id).await.len(), 1);

        cleanup_products_like(&pool, c, "TestPrix RemplaceConcurrent").await;
    }
}
