//! Routes CRUD pour le catalogue produits/services (Story 4.2).
//!
//! **Security Note (Story 6.2):** All handlers scope by `current_user.company_id` from JWT.
//! The company_id in JWT can become stale if a user is reassigned to a different company
//! during an active session. See `middleware/auth.rs` for staleness window (proportional to
//! `KESH_JWT_EXPIRY_MINUTES`, default 15 min).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use kesh_core::accounting::PriceType;
use kesh_core::listing::SortDirection;
use kesh_core::products::ProductType;
use kesh_db::entities::account::AccountType;
use kesh_db::entities::product::{NewProduct, ProductUpdate};
use kesh_db::entities::product_price::ProductPrice;
use kesh_db::errors::{DbError, RefusDocumentTva, RevenueAccountRejection, VatRateBasis};
use kesh_db::repositories::products::{self, PricedProduct, ProductListQuery, ProductSortBy};
use kesh_db::repositories::vat_lines::{self, TauxDuCode};
use kesh_db::repositories::{accounts, company_invoice_settings, sale_documents_vat, vat_rates};

use crate::AppState;
use crate::dates_recues;
use crate::errors::AppError;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::routes::limits::{MAX_DECIMAL_SCALE, MAX_UNIT_PRICE, scale_within};

use super::tx::begin;

/// Story tva1-2a (#395, AC-6) — le taux d'un article, **non échu au jour de
/// Zurich** : actif, `valid_to` absente ou postérieure à aujourd'hui (un taux
/// futur est admis, choix C-2-3) — le prédicat de la liste par défaut de
/// `GET /vat-rates`, donc ce que l'écran propose est ce que le serveur accepte.
/// Contrôlé à chaque enregistrement (choix C-2-7). Refus
/// `400 VAT_RATE_NOT_VALID_AT_DATE`, `basis = "today"`.
async fn controler_le_taux(
    state: &AppState,
    company_id: i64,
    rate: Decimal,
) -> Result<(), AppError> {
    vat_rates::ensure_rates_valid(
        &state.pool,
        company_id,
        kesh_core::accounting::juridiction::Juridiction::CH,
        vat_rates::PorteeTaux::NonEchuAu(state.horloge.aujourd_hui()),
        VatRateBasis::Today,
        &[rate],
    )
    .await?;
    Ok(())
}

/// Story 85-4a (AC-1, AC-5) — le code et le taux d'un article à enregistrer.
///
/// - `controler` : le code se contrôle (société, actif, genre ; un helper
///   unique, partagé avec la ligne de facture) — à la création, et au `PUT`
///   seulement s'il change (patron D4) ;
/// - un code posé rend le taux **instantané** recalculé par `taux_du_code` au
///   jour de Zurich : `Taux(R)` ou `SansCategorie` remplacent un `vatRate`
///   différent (`VAT_RATE_FROM_CODE`), `SansTaux` garde l'envoyé
///   (`VAT_RATE_MISSING_AT_DATE`) ; le taux enregistré passe ensuite **toujours**
///   par [`controler_le_taux`] (la règle de la 89-7 n'est pas assouplie).
///
/// Rend le taux à enregistrer et les avertissements.
async fn code_et_taux_de_l_article(
    state: &AppState,
    company_id: i64,
    vat_code_id: Option<i64>,
    controler: bool,
    vat_rate: Decimal,
) -> Result<(Decimal, Vec<serde_json::Value>), AppError> {
    let mut avertissements = Vec::new();
    let mut taux = vat_rate;
    if let Some(id) = vat_code_id {
        let mut tx = begin(state).await?;
        let lu = if controler {
            Some(vat_lines::controler_code_de_vente(&mut tx, company_id, id, None, true).await)
        } else {
            vat_lines::code_lu_de_la_societe(&mut tx, company_id, id)
                .await
                .transpose()
        };
        let lu = match lu {
            Some(Ok(lu)) => Some(lu),
            Some(Err(e)) => {
                let _ = tx.rollback().await;
                return Err(e.into());
            }
            None => None,
        };
        if let Some(lu) = lu {
            let t = vat_lines::taux_du_code(&mut *tx, company_id, &lu, state.horloge.aujourd_hui())
                .await;
            let _ = tx.rollback().await;
            match t? {
                TauxDuCode::SansTaux => {
                    if let Some(cat) = lu.rate_category.as_deref() {
                        avertissements.push(serde_json::json!({
                            "code": "VAT_RATE_MISSING_AT_DATE",
                            "category": cat,
                        }));
                    }
                }
                t => {
                    let applique = t.taux().unwrap_or(vat_rate);
                    if applique != vat_rate {
                        let mut a = sale_documents_vat::avertissement_taux_du_code(
                            0, vat_rate, applique, id,
                        );
                        if let Some(o) = a.as_object_mut() {
                            o.remove("line");
                        }
                        avertissements.push(a);
                        taux = applique;
                    }
                }
            }
        } else {
            let _ = tx.rollback().await;
        }
    }
    controler_le_taux(state, company_id, taux).await?;
    Ok((taux, avertissements))
}

// ---------------------------------------------------------------------------
// Limites
// ---------------------------------------------------------------------------

const MAX_NAME_LEN: usize = 255;
const MAX_DESCRIPTION_LEN: usize = 1000;
const MAX_LIST_LIMIT: i64 = 100;
const DEFAULT_LIST_LIMIT: i64 = 20;
/// Plafond anti-DoS pour le paramètre `search` avant `escape_like` + LIKE SQL.
const MAX_SEARCH_LEN: usize = 100;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListProductsQuery {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub sort_by: Option<ProductSortBy>,
    #[serde(default)]
    pub sort_direction: Option<SortDirection>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
    /// Story 70-1a (F8) — la date à laquelle lire le prix de chaque article ;
    /// absente : le jour (`Horloge::aujourd_hui`). Bornée aux années 1000 à
    /// 9999 (400 hors plage).
    #[serde(default, deserialize_with = "dates_recues::date_opt")]
    pub price_date: Option<NaiveDate>,
}

/// Story 70-1a (F8) — `GET /api/v1/products/{id}?priceDate=`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetProductQuery {
    #[serde(default, deserialize_with = "dates_recues::date_opt")]
    pub price_date: Option<NaiveDate>,
}

/// Story 70-1a (F4) — corps de `POST /api/v1/products/{id}/prices`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddProductPriceRequest {
    #[serde(deserialize_with = "dates_recues::date")]
    pub valid_from: NaiveDate,
    pub unit_price: Decimal,
    /// La `version` de l'**article** (verrou optimiste).
    pub version: i32,
}

/// Story 70-1b-4 (F1) — corps de `PUT /api/v1/products/{id}/prices/{priceId}`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceProductPriceRequest {
    pub unit_price: Decimal,
    /// La `version` de l'**article** (verrou optimiste).
    pub version: i32,
}

/// Story 70-1a (F4) — `DELETE /api/v1/products/{id}/prices/{priceId}?version=`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveProductPriceQuery {
    pub version: i32,
}

/// Une entrée de l'historique des prix (F8).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductPriceResponse {
    pub id: i64,
    pub valid_from: NaiveDate,
    pub unit_price: Decimal,
}

impl From<ProductPrice> for ProductPriceResponse {
    fn from(e: ProductPrice) -> Self {
        Self {
            id: e.id,
            valid_from: e.valid_from,
            unit_price: e.unit_price,
        }
    }
}

/// Un type d'article et son taux de TVA **proposé** à la création (F7, DP14).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductTypeResponse {
    pub code: &'static str,
    pub proposed_vat_rate: Option<Decimal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// Compte de produit de l'article (Story 16-2a, #144).
    ///
    /// Le contrat visé : **omettre la clé** vaut `None`, au même titre que
    /// `null` explicite — sans quoi toute intégration existante qui ignore ce
    /// champ casserait. Verrouillé par `absent_key_and_explicit_null_both_mean_no_account`.
    ///
    /// ⚠️ *(Rectifié en passe 2 de revue.)* Ce commentaire affirmait que
    /// `#[serde(default)]` était ce qui rend la clé facultative, « sans lui un
    /// `Option<T>` reste obligatoire dans le JSON ». **C'est faux, et vérifié
    /// par exécution** : `serde_derive` traite `Option<T>` comme un cas
    /// spécial, une clé absente donne `None` **sans** l'attribut. L'attribut
    /// est donc redondant ici — conservé par cohérence avec les champs voisins,
    /// pas parce qu'il porte le contrat. Ne pas raisonner à partir de l'ancienne
    /// justification pour un autre champ : `description`, deux lignes plus
    /// haut, repose sur ce même comportement.
    #[serde(default)]
    pub default_revenue_account_id: Option<i64>,
    /// Story 70-1a (F7) — facultatif, `other` par défaut.
    #[serde(default)]
    pub product_type: Option<String>,
    /// Story 85-4a (AC-1) — le code TVA proposé aux lignes de facture : vente ou
    /// hors champ, suisse, non diminution, actif. Facultatif.
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// Story 85-4a (AC-1) — le type du prix ; absent : `defaultProductPriceType`
    /// des réglages. `gross` → `400 PRICE_TYPE_NOT_SERVED` (C-0-7).
    #[serde(default)]
    pub price_type: Option<PriceType>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductRequest {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// Cf. `CreateProductRequest` — même contrat « clé absente vaut `None` »,
    /// et même rectification de passe 2 : ce n'est pas `#[serde(default)]` qui
    /// le porte.
    ///
    /// ⚠️ Le `PUT` est **full-replace** (décision D5) : omettre la clé
    /// **efface** le compte, sans erreur. C'est le CR #278, différé.
    #[serde(default)]
    pub default_revenue_account_id: Option<i64>,
    /// Story 70-1a (F7) — facultatif ; **absent = inchangé** : sur ce champ,
    /// le `PUT` n'est pas un remplacement complet, pour qu'un client v1 qui ne
    /// le connaît pas n'efface rien.
    #[serde(default)]
    pub product_type: Option<String>,
    /// Story 85-4a (AC-1) — remplacement complet (D5) : **omettre la clé efface
    /// le code**, comme `defaultRevenueAccountId`. Contrôlé seulement s'il change
    /// (patron D4 : un code déjà porté puis désactivé reste accepté).
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// Story 85-4a (AC-1) — absent : le type de l'article est **conservé**.
    #[serde(default)]
    pub price_type: Option<PriceType>,
    pub version: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveProductRequest {
    pub version: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductResponse {
    pub id: i64,
    pub company_id: i64,
    pub name: String,
    pub description: Option<String>,
    /// Le prix **en vigueur** à `price_date` (Story 70-1a, F2, F8), lu dans
    /// l'historique — jamais le miroir. Sérialisé en string via la feature
    /// `serde-str` de `rust_decimal`.
    pub unit_price: Decimal,
    /// La date à laquelle `unit_price` est lu : la date demandée, ou le jour
    /// (Story 70-1a, F8) — jamais la date de l'entrée retenue.
    pub price_date: NaiveDate,
    pub vat_rate: Decimal,
    /// Le code du type (Story 70-1a, F7), rendu tel quel même inconnu.
    pub product_type: String,
    /// Toujours présent, `null` quand l'article n'impose aucun compte — le
    /// patron du fichier, aucun champ ne porte `skip_serializing_if`.
    pub default_revenue_account_id: Option<i64>,
    /// Story 85-4a — le code TVA de l'article (`null` sans code).
    pub vat_code_id: Option<i64>,
    /// Story 85-4a — le type du prix (`net`).
    pub price_type: PriceType,
    /// Story 85-4a (AC-1, AC-5) — avertissements de l'enregistrement
    /// (`VAT_RATE_FROM_CODE`, `VAT_RATE_MISSING_AT_DATE`) : présents sur les
    /// réponses de `POST` et `PUT`, absents des lectures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<serde_json::Value>>,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl From<PricedProduct> for ProductResponse {
    fn from(priced: PricedProduct) -> Self {
        let PricedProduct {
            product: p,
            unit_price,
            price_date,
        } = priced;
        Self {
            id: p.id,
            company_id: p.company_id,
            name: p.name,
            description: p.description,
            unit_price,
            price_date,
            vat_rate: p.vat_rate,
            product_type: p.product_type,
            default_revenue_account_id: p.default_revenue_account_id,
            vat_code_id: p.vat_code_id,
            price_type: p.price_type,
            warnings: None,
            active: p.active,
            version: p.version,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn normalize_optional(s: Option<String>) -> Option<String> {
    s.and_then(|v| {
        let t = v.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_string())
        }
    })
}

/// Les bornes d'un prix unitaire d'article (≥ 0, quatre décimales, ≤ 1e9),
/// partagées par la fiche (`validate_common`) et l'ajout d'un prix daté
/// (Story 70-1a, F4).
fn validate_unit_price(unit_price: Decimal) -> Result<(), AppError> {
    if unit_price < Decimal::ZERO {
        return Err(AppError::Validation(
            "Le prix unitaire doit être positif ou nul".into(),
        ));
    }
    // Scale ≤ 4 : empêche toute truncation silencieuse MariaDB sur DECIMAL(19,4).
    if !scale_within(&unit_price, MAX_DECIMAL_SCALE) {
        return Err(AppError::Validation(format!(
            "Le prix unitaire doit avoir au plus {MAX_DECIMAL_SCALE} décimales"
        )));
    }
    // Plafond 1 milliard CHF : anti-overflow Epic 5 (ligne facture = prix × qty).
    if unit_price > *MAX_UNIT_PRICE {
        return Err(AppError::Validation(
            "Le prix unitaire doit être inférieur ou égal à 1 000 000 000".into(),
        ));
    }
    Ok(())
}

/// Le code d'un type d'article reçu à l'écriture (F7) : un code de
/// [`ProductType`], à l'octet près, ou 400 `PRODUCT_TYPE_UNKNOWN`.
fn parse_product_type(code: &str) -> Result<ProductType, AppError> {
    ProductType::from_code(code).ok_or_else(|| AppError::ProductTypeUnknown(code.to_string()))
}

#[derive(Debug)]
struct ValidatedFields {
    name: String,
    description: Option<String>,
    unit_price: Decimal,
    vat_rate: Decimal,
}

fn validate_common(
    name: String,
    description: Option<String>,
    unit_price: Decimal,
    vat_rate: Decimal,
) -> Result<ValidatedFields, AppError> {
    // Normalisation NFC pour éviter les collisions `UNIQUE(company_id, name)` entre
    // formes composées (NFC) et décomposées (NFD) du même glyphe (ex: "Café" vs "Café").
    let trimmed_name: String = name.trim().nfc().collect();
    if trimmed_name.is_empty() {
        return Err(AppError::Validation("Le nom est obligatoire".into()));
    }
    if trimmed_name.chars().count() > MAX_NAME_LEN {
        return Err(AppError::Validation(format!(
            "Le nom doit faire au plus {MAX_NAME_LEN} caractères"
        )));
    }

    // Normalisation NFC aussi sur `description` pour rester cohérent avec `name`
    // (recherche LIKE comparant des représentations Unicode homogènes).
    let description = normalize_optional(description).map(|d| d.nfc().collect::<String>());
    if let Some(ref d) = description
        && d.chars().count() > MAX_DESCRIPTION_LEN
    {
        return Err(AppError::Validation(format!(
            "La description doit faire au plus {MAX_DESCRIPTION_LEN} caractères"
        )));
    }

    validate_unit_price(unit_price)?;

    Ok(ValidatedFields {
        name: trimmed_name,
        description,
        unit_price,
        vat_rate,
    })
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// Story 6.2: Scoped by current_user.company_id.
pub async fn list_products(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListProductsQuery>,
) -> Result<Json<ListResponse<ProductResponse>>, AppError> {
    // Validate company exists (defensive: company_id staleness window)
    let _ = get_company_for(&current_user, &state.pool).await?;

    let limit = params.limit.unwrap_or(DEFAULT_LIST_LIMIT);
    if !(1..=MAX_LIST_LIMIT).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit doit être compris entre 1 et {MAX_LIST_LIMIT}"
        )));
    }
    let offset = params.offset.unwrap_or(0);
    if offset < 0 {
        return Err(AppError::Validation(
            "offset doit être positif ou nul".into(),
        ));
    }

    // Anti-DoS : plafonner la longueur du filtre LIKE (après trim, cohérent
    // avec le comportement du repository qui trim avant d'exécuter le LIKE).
    if let Some(ref s) = params.search
        && s.trim().chars().count() > MAX_SEARCH_LEN
    {
        return Err(AppError::Validation(format!(
            "search doit faire au plus {MAX_SEARCH_LEN} caractères"
        )));
    }

    let query = ProductListQuery {
        search: params.search,
        include_archived: params.include_archived,
        sort_by: params.sort_by.unwrap_or_default(),
        sort_direction: params.sort_direction.unwrap_or(SortDirection::Asc),
        limit,
        offset,
    };

    let price_date = params
        .price_date
        .unwrap_or_else(|| state.horloge.aujourd_hui());
    let result = products::list_by_company_paginated(
        &state.pool,
        current_user.company_id,
        query,
        price_date,
    )
    .await?;

    Ok(Json(ListResponse {
        items: result
            .items
            .into_iter()
            .map(ProductResponse::from)
            .collect(),
        total: result.total,
        limit: result.limit,
        offset: result.offset,
    }))
}

/// Story 6.2: Scoped by current_user.company_id.
pub async fn get_product(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Query(params): Query<GetProductQuery>,
) -> Result<Json<ProductResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let price_date = params
        .price_date
        .unwrap_or_else(|| state.horloge.aujourd_hui());
    let product = products::find_by_id_at(&state.pool, company.id, id, price_date)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    Ok(Json(ProductResponse::from(product)))
}

/// Story 70-1a (F8) — l'historique des prix d'un article, trié par date
/// croissante. La garde d'appartenance est la jointure de
/// `products::list_prices` : un article existant a toujours une entrée, une
/// liste vide est donc un article d'une autre société ou inexistant (404).
pub async fn list_product_prices(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<ProductPriceResponse>>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let history = products::list_prices(&state.pool, company.id, id).await?;
    if history.is_empty() {
        return Err(AppError::Database(DbError::NotFound));
    }
    Ok(Json(
        history
            .into_iter()
            .map(ProductPriceResponse::from)
            .collect(),
    ))
}

/// Story 70-1c (DP18, F2, DP19) — le droit de **réécrire** l'historique des
/// prix : un administrateur connecté, jamais une clé d'API (même créée par un
/// administrateur). Précédent : `reassign_project_handler`. Une seule réécriture y
/// échappe : [`replace_product_price`], ouverte au comptable et aux clés, sur le
/// prix daté d'aujourd'hui (Story 70-1b-4, G1).
fn may_rewrite_prices(current_user: &CurrentUser) -> bool {
    current_user.role == kesh_db::entities::Role::Admin && current_user.api_key_id.is_none()
}

/// Story 70-1a (F4) — ajoute un prix daté ; 201 avec l'article relu au jour.
/// Story 70-1c (DP18) : une date passée (avant le jour de Zurich) est refusée à qui
/// n'a pas [`may_rewrite_prices`] (403 `PRODUCT_PRICE_PAST_FORBIDDEN`).
pub async fn add_product_price(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<AddProductPriceRequest>,
) -> Result<(StatusCode, Json<ProductResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    validate_unit_price(req.unit_price)?;
    let product = products::add_price(
        &state.pool,
        current_user.acteur(),
        company.id,
        id,
        req.version,
        req.valid_from,
        req.unit_price,
        state.horloge.aujourd_hui(),
        may_rewrite_prices(&current_user),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(ProductResponse::from(product))))
}

/// Story 70-1b-4 (#1832, G1, F1) — remplace le montant du prix daté
/// d'**aujourd'hui** ; 200 avec l'article relu au jour. Route de `comptable_routes` :
/// ouverte au Comptable et à toute clé `read-write` (décision de Guy du 2026-12-30),
/// sans [`may_rewrite_prices`]. Une entrée passée ou future est refusée à tous
/// (409 `PRODUCT_PRICE_NOT_TODAY`), au dépôt, dans la transaction.
pub async fn replace_product_price(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, price_id)): Path<(i64, i64)>,
    Json(req): Json<ReplaceProductPriceRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    validate_unit_price(req.unit_price)?;
    let product = products::replace_price(
        &state.pool,
        current_user.acteur(),
        company.id,
        id,
        req.version,
        price_id,
        req.unit_price,
        state.horloge.aujourd_hui(),
    )
    .await?;
    Ok(Json(ProductResponse::from(product)))
}

/// Story 70-1a (F4) — retire un prix daté de l'article ; 200 avec l'article
/// relu au jour. Story 70-1c (F1, DP18) : route d'**administration** (`admin_routes`),
/// fermée à un Comptable (403 `FORBIDDEN`) et à toute clé (`API_KEY_ADMIN_FORBIDDEN`,
/// une clé `read` recevant avant `API_KEY_READ_ONLY`) ;
/// le droit se juge donc avant ce handler, qui ne relit pas le rôle.
pub async fn remove_product_price(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, price_id)): Path<(i64, i64)>,
    Query(params): Query<RemoveProductPriceQuery>,
) -> Result<Json<ProductResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let product = products::remove_price(
        &state.pool,
        current_user.user_id,
        company.id,
        id,
        params.version,
        price_id,
        state.horloge.aujourd_hui(),
    )
    .await?;
    Ok(Json(ProductResponse::from(product)))
}

/// Story 70-1a (F7) — la liste fixe des types d'article et le taux de TVA
/// **proposé** pour chacun, dans l'ordre de [`ProductType::ALL`], pour que le
/// frontend n'en tienne pas une seconde liste.
pub async fn list_product_types() -> Json<Vec<ProductTypeResponse>> {
    Json(
        ProductType::ALL
            .into_iter()
            .map(|t| ProductTypeResponse {
                code: t.code(),
                proposed_vat_rate: t.proposed_vat_rate(),
            })
            .collect(),
    )
}

/// Valide le compte de produit choisi sur une fiche article — décision **D3**.
///
/// Trois critères, et **`postable` en est délibérément exclu** : l'article ne
/// poste rien — son compte est recopié sur la ligne de facture, où la garde
/// tient (`NotPostable` à la validation de la facture) — et le sanctionner ici
/// bloquerait l'édition d'un article sur un champ que l'utilisateur n'a pas
/// touché (exemption « inchangé » de **D4**). *(La justification d'origine
/// invoquait le code jumeau `company_invoice_settings::validate_account`, qui
/// ne contrôlait pas non plus `postable` ; il le contrôle depuis la Story
/// 15-5b quand la valeur change — l'argument est tombé, la décision D3 reste,
/// choix C6.)*
///
/// ⚠️ Les trois critères sont **calqués** sur ce jumeau, jamais appelés : il
/// est privé à son module, et son retour (`AppError::Validation`) porte un code
/// figé à `VALIDATION_ERROR`, incompatible avec la décision **D10**.
///
/// `None` est toujours valide : l'article n'impose alors aucun compte et la
/// ligne suit le défaut société.
///
/// ## Course acceptée entre cette lecture et l'écriture *(consignée en passe 2)*
///
/// Ce `SELECT` est **hors transaction** et précède `products::create` /
/// `products::update`. Un tiers peut donc archiver le compte dans l'intervalle :
/// l'écriture réussira — la clé étrangère n'exige que l'**existence** de la
/// ligne, `ON DELETE RESTRICT` ne protégeant que de la suppression — et le
/// client recevra **200/201** pour un compte déjà inutilisable.
///
/// **Cette course n'est pas à fermer, et c'est délibéré** : l'état qui en
/// résulte — un article référençant un compte archivé — est exactement celui
/// que **D4** organise et que la ligne de facture signale en aval. La fermer
/// exigerait de valider dans la transaction d'écriture, ce qui reviendrait à
/// rejeter la modification d'un article dont le compte a été archivé ailleurs :
/// précisément ce que D4 interdit.
///
/// Elle est écrite ici parce qu'une course tue est plus dangereuse qu'une
/// course connue — même raison que la note **KF-004** sur `is_no_op_change`.
async fn validate_revenue_account(
    state: &AppState,
    company_id: i64,
    account_id: Option<i64>,
) -> Result<(), AppError> {
    let Some(id) = account_id else {
        return Ok(());
    };

    // Critère 1 — exister ET appartenir à la société. Un seul verdict pour les
    // deux cas : un compte d'une autre société doit rester indiscernable d'un
    // compte inexistant (garde anti-IDOR).
    let Some(account) = accounts::find_by_id(&state.pool, id).await? else {
        return Err(AppError::ProductRevenueAccountInvalid(
            RevenueAccountRejection::UnknownOrCrossCompany,
        ));
    };
    if account.company_id != company_id {
        return Err(AppError::ProductRevenueAccountInvalid(
            RevenueAccountRejection::UnknownOrCrossCompany,
        ));
    }

    // Critère 2 — actif.
    if !account.active {
        return Err(AppError::ProductRevenueAccountInvalid(
            RevenueAccountRejection::Inactive,
        ));
    }

    // Critère 3 — de type Revenue.
    if account.account_type != AccountType::Revenue {
        return Err(AppError::ProductRevenueAccountInvalid(
            RevenueAccountRejection::NotRevenue,
        ));
    }

    Ok(())
}

/// Story 6.2: Scoped by current_user.company_id.
pub async fn create_product(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<ProductResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;

    let v = validate_common(req.name, req.description, req.unit_price, req.vat_rate)?;
    let product_type = match req.product_type.as_deref() {
        Some(code) => parse_product_type(code)?,
        None => ProductType::DEFAULT,
    };
    // Story 85-4a (AC-1, AC-13) : un article neuf sans type prend le type par
    // défaut des réglages ; `gross` n'est pas encore servi (C-0-7).
    let price_type = match req.price_type {
        Some(t) => t,
        None => company_invoice_settings::find_by_company(&state.pool, company.id)
            .await?
            .map(|s| s.default_product_price_type)
            .unwrap_or_default(),
    };
    refuser_le_type_non_servi(price_type)?;
    // Story 85-4a (AC-1, AC-5) : code contrôlé, taux recalculé depuis le code,
    // puis le contrôle du taux (tva1-2a, 89-7) sur la valeur enregistrée.
    let (vat_rate, warnings) = code_et_taux_de_l_article(
        &state,
        current_user.company_id,
        req.vat_code_id,
        true,
        v.vat_rate,
    )
    .await?;

    // D3 s'applique **inconditionnellement** à la création : il n'existe aucun
    // état antérieur auquel comparer, donc rien à exempter (D4 ne concerne que
    // l'`update`).
    validate_revenue_account(&state, company.id, req.default_revenue_account_id).await?;

    let new = NewProduct {
        company_id: company.id,
        name: v.name,
        description: v.description,
        unit_price: v.unit_price,
        vat_rate,
        product_type: product_type.code().to_string(),
        default_revenue_account_id: req.default_revenue_account_id,
        vat_code_id: req.vat_code_id,
        price_type,
    };

    let product = products::create(
        &state.pool,
        current_user.acteur(),
        new,
        state.horloge.aujourd_hui(),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(ProductResponse::from(product).with_warnings(warnings)),
    ))
}

/// Story 85-4a (C-0-7) — `gross` refusé jusqu'à la story 8.3 de l'Epic 88.
fn refuser_le_type_non_servi(t: PriceType) -> Result<(), AppError> {
    match t {
        PriceType::Net => Ok(()),
        PriceType::Gross => Err(DbError::VatDocumentRefused(
            RefusDocumentTva::PriceTypeNotServed { line: None },
        )
        .into()),
    }
}

impl ProductResponse {
    /// Story 85-4a — la réponse d'une écriture, avec ses avertissements.
    fn with_warnings(mut self, warnings: Vec<serde_json::Value>) -> Self {
        self.warnings = Some(warnings);
        self
    }
}

/// Story 70-1c (DP18, F4, DP22) : **par cette route**, le remplacement du prix déjà
/// fixé pour aujourd'hui (voir [`replace_product_price`] pour le geste voulu) est
/// refusé à qui n'a pas [`may_rewrite_prices`] (403 `PRODUCT_PRICE_TODAY_LOCKED`),
/// sauf le jour de la création de l'article ; le refus n'enregistre rien. Le droit se
/// juge au dépôt, dans la transaction.
pub async fn update_product(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let v = validate_common(req.name, req.description, req.unit_price, req.vat_rate)?;
    // Story 70-1a (F7) : absent = inchangé ; un code inconnu — même relu tel
    // quel d'un `GET` — est refusé.
    let product_type = req
        .product_type
        .as_deref()
        .map(parse_product_type)
        .transpose()?;
    if let Some(t) = req.price_type {
        refuser_le_type_non_servi(t)?;
    }
    // Sans code, l'ordre des refus d'avant la Story 85-4a ; avec un code, le
    // taux se recalcule depuis lui après la lecture de l'article (AC-1).
    if req.vat_code_id.is_none() {
        controler_le_taux(&state, current_user.company_id, v.vat_rate).await?;
    }

    // --- Décision D4 : la validation ne se déclenche QUE si le compte CHANGE.
    //
    // Le raisonnement qui écarte `postable` de D3 vaut mot pour mot pour
    // `active` : archiver un compte est bien plus fréquent que basculer
    // `postable`, et rien n'inspecte les référents à l'archivage. Sans cette
    // condition, renommer un article dont le compte a été archivé ailleurs
    // serait rejeté sur un champ non touché — et l'utilisateur ne pourrait plus
    // **conserver** la valeur, le compte archivé étant absent des propositions
    // du sélecteur (`AccountAutocomplete.svelte`, le `$derived` `active` filtre
    // `a.active && a.postable`). Il
    // serait donc contraint d'en choisir un autre pour pouvoir renommer.
    //
    // ⚠️ Il pourrait en revanche toujours la **remplacer** : choisir un compte
    // valide à la place a toujours fonctionné et déclenche la validation
    // normalement. *(Le commentaire d'origine écrivait « ni conserver ni
    // remplacer » — la seconde moitié était fausse, corrigée en passe 1 de
    // revue.)*
    //
    // La comparaison exige l'état antérieur, que ce handler ne lisait pas : on
    // ajoute un `find_by_id` hors transaction, sur le patron déjà accepté de
    // `company_invoice_settings::update_invoice_settings`. Une modification
    // concurrente du **compte référencé** ne touche pas `products.version`, et
    // c'est précisément le cas que D4 veut laisser passer.
    //
    // ⚠️ *(Rectifié en passe 2 de revue.)* Ce commentaire affirmait que « le
    // verrou optimiste couvre la fenêtre ». **C'était faux dans ce chemin** :
    // le verrou de `products::update()` s'exécute APRÈS la validation du
    // compte, donc il ne pouvait pas couvrir ce qui le précède. C'est ce que
    // les deux gardes explicites ci-dessous rétablissent.
    let before = products::find_by_id(&state.pool, company.id, id)
        .await?
        .ok_or(DbError::NotFound)?;

    // ⚠️ ORDRE DES ERREURS — ces deux gardes doivent précéder la validation du
    // compte, et ce n'est pas une préférence de style.
    //
    // `FIND_BY_ID_SCOPED_SQL` ne filtre **ni `active` ni `version`** (son
    // `WHERE` porte sur `id` et `company_id`, rien d'autre). Sans ces gardes,
    // `validate_revenue_account` s'exécutait **avant** que `products::update()`
    // n'atteigne ses propres verrous, et rendait une erreur de compte là où la
    // cause réelle est ailleurs :
    //
    // - article **archivé** → `PRODUCT_REVENUE_ACCOUNT_INVALID` au lieu de
    //   « impossible de modifier un produit archivé » ;
    // - **édition concurrente** → le `before` frais diverge de ce que le client
    //   croit avoir sous les yeux, donc `req != before` est vrai pour un compte
    //   qu'il n'a **jamais voulu changer** ; il recevait une erreur nommant ce
    //   compte au lieu d'`OPTIMISTIC_LOCK_CONFLICT`, ce qui **masque le vrai
    //   conflit** et le laisse corriger un champ qui n'est pas en cause.
    //
    // Ces gardes ne **remplacent pas** celles de `products::update()`, qui
    // restent la source de vérité : elles sont dans la transaction, celles-ci
    // ne le sont pas. Elles rendent seulement le message juste dans le cas
    // nominal. Les variantes sont volontairement **les mêmes**, pour qu'un
    // client ne puisse pas distinguer laquelle a mordu. *(Passe 2 de revue.)*
    if !before.active {
        return Err(DbError::IllegalStateTransition(
            "impossible de modifier un produit archivé".into(),
        )
        .into());
    }
    if before.version != req.version {
        return Err(DbError::OptimisticLockConflict.into());
    }

    // Story 85-4a (AC-1) : le code, en remplacement complet (D5 : omis, il
    // s'efface), contrôlé seulement s'il change (patron D4) ; le taux recalculé
    // depuis le code posé, puis contrôlé.
    let (vat_rate, warnings) = match req.vat_code_id {
        Some(code) => {
            code_et_taux_de_l_article(
                &state,
                current_user.company_id,
                Some(code),
                Some(code) != before.vat_code_id,
                v.vat_rate,
            )
            .await?
        }
        None => (v.vat_rate, Vec::new()),
    };

    if req.default_revenue_account_id != before.default_revenue_account_id {
        validate_revenue_account(&state, company.id, req.default_revenue_account_id).await?;
    }

    let changes = ProductUpdate {
        name: v.name,
        description: v.description,
        unit_price: v.unit_price,
        vat_rate,
        product_type: product_type.map(|t| t.code().to_string()),
        default_revenue_account_id: req.default_revenue_account_id,
        vat_code_id: req.vat_code_id,
        // Absent : le type de l'article est conservé (colonne `NOT NULL`).
        price_type: req.price_type.unwrap_or(before.price_type),
    };

    // Story 70-1a (F5, DP5) : le prix vaut à partir d'aujourd'hui.
    let product = products::update(
        &state.pool,
        company.id,
        id,
        req.version,
        current_user.acteur(),
        changes,
        state.horloge.aujourd_hui(),
        may_rewrite_prices(&current_user),
    )
    .await?;
    Ok(Json(ProductResponse::from(product).with_warnings(warnings)))
}

pub async fn archive_product(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<ArchiveProductRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let product = products::archive(
        &state.pool,
        company.id,
        id,
        req.version,
        current_user.acteur(),
        state.horloge.aujourd_hui(),
    )
    .await?;
    Ok(Json(ProductResponse::from(product)))
}

// ---------------------------------------------------------------------------
// Tests unitaires
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    // Story 7.2 : `validate_common` ne valide plus le `vat_rate` (shape-check
    // sync vs VAT-check async DB-driven séparés). Le shape-check passe pour
    // n'importe quel `Decimal` ; le refus d'un taux échu, désactivé ou inconnu
    // se fait dans le handler via `controler_le_taux` (Story tva1-2a, couvert
    // par `vat_rate_at_date_e2e.rs`).
    #[test]
    fn validate_accepts_any_vat_rate_shape() {
        for d in [dec!(0.00), dec!(2.60), dec!(3.80), dec!(8.10), dec!(7.70)] {
            let r = validate_common("Logo".into(), None, dec!(100), d);
            assert!(
                r.is_ok(),
                "shape-check ne doit pas filtrer le rate ({d}) — délégué à la couche DB"
            );
        }
    }

    #[test]
    fn validate_rejects_empty_name() {
        let err = validate_common("   ".into(), None, dec!(100), dec!(8.10)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_trims_name() {
        let v = validate_common("  Logo  ".into(), None, dec!(100), dec!(8.10)).unwrap();
        assert_eq!(v.name, "Logo");
    }

    #[test]
    fn validate_rejects_name_too_long() {
        let long = "a".repeat(256);
        let err = validate_common(long, None, dec!(100), dec!(8.10)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_rejects_description_too_long() {
        let long = "a".repeat(1001);
        let err = validate_common("Logo".into(), Some(long), dec!(100), dec!(8.10)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_rejects_negative_price() {
        let err = validate_common("Logo".into(), None, dec!(-0.01), dec!(8.10)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_accepts_zero_price() {
        // Produit offert : prix 0 OK.
        let v = validate_common("Logo".into(), None, dec!(0), dec!(8.10)).unwrap();
        assert_eq!(v.unit_price, dec!(0));
    }

    #[test]
    fn validate_rejects_unit_price_scale_above_4() {
        let err = validate_common("Logo".into(), None, dec!(100.12345), dec!(8.10)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_accepts_unit_price_scale_up_to_4() {
        let v = validate_common("Logo".into(), None, dec!(100.1234), dec!(8.10)).unwrap();
        assert_eq!(v.unit_price, dec!(100.1234));
    }

    #[test]
    fn validate_rejects_unit_price_above_one_billion() {
        let err =
            validate_common("Logo".into(), None, dec!(1000000000.0001), dec!(8.10)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_accepts_unit_price_at_cap() {
        let v = validate_common("Logo".into(), None, dec!(1000000000), dec!(8.10)).unwrap();
        assert_eq!(v.unit_price, dec!(1000000000));
    }

    #[test]
    fn validate_normalizes_name_and_description_to_nfc() {
        // "é" décomposé (NFD) : U+0065 U+0301 = "e\u{0301}"
        let nfd_name = "Caf\u{0065}\u{0301}";
        let nfd_desc = "logo Caf\u{0065}\u{0301}";
        let v = validate_common(
            nfd_name.into(),
            Some(nfd_desc.into()),
            dec!(100),
            dec!(8.10),
        )
        .unwrap();
        // "é" composé (NFC) : U+00E9
        let nfc = "Caf\u{00E9}";
        assert_eq!(v.name, nfc);
        // La description est également normalisée en NFC.
        let desc = v.description.unwrap();
        assert!(desc.contains(nfc), "description should be NFC-normalized");
        assert!(
            !desc.contains('\u{0301}'),
            "description should not contain NFD combining mark"
        );
    }

    #[test]
    fn normalize_optional_trims_and_collapses_empty_to_none() {
        assert_eq!(
            normalize_optional(Some("  desc  ".into())),
            Some("desc".into())
        );
        assert_eq!(normalize_optional(Some("   ".into())), None);
        assert_eq!(normalize_optional(None), None);
    }
}
