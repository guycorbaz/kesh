//! Routes `GET`/`PUT /api/v1/company/invoice-settings` (Story 5.2 — FR35).
//!
//! - `GET` : tout rôle authentifié (lecture config). Crée la row avec les
//!   DEFAULT si absente (pattern upsert read, cf. repository).
//! - `PUT` : Admin uniquement (paramétrage société).
//!
//! La validation métier (format, comptes Asset/Revenue actifs,
//! journal whitelist) vit ici. Le repository ne fait que persister +
//! auditer.
//!
//! **Postabilité à la désignation** (Story 15-5b, #429, choix C3) : tous les
//! comptes désignés ici — les six champs historiques comme les comptes
//! d'arrondi et d'écart soldé — sont refusés **non imputables** (compte de
//! regroupement, de résultat ou de clôture) quand leur valeur **change**. Une
//! valeur inchangée n'est pas re-contrôlée sur ce point (exemption « inchangé »,
//! patron de [`resolve_designated_account`]) : un compte devenu non imputable
//! après coup ne bloque pas l'enregistrement des réglages. Ce n'est **pas** une
//! garde à l'usage — celle des comptes de réglage est portée par la Story 15-5d.

use axum::extract::State;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use kesh_core::invoice_format;
use kesh_db::entities::{
    CompanyInvoiceSettings, CompanyInvoiceSettingsUpdate, Journal, account::AccountType,
};
use kesh_db::repositories::{accounts, company_invoice_settings};

use crate::AppState;
use crate::errors::AppError;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// Un montant de réglage au centime tel que `GET` l'affiche — le plafond de l'écart
/// d'un règlement groupé (Story 43-7) et le seuil du compte d'arrondi (Story 101-9a) :
/// **deux décimales**, le demi-centime **s'éloignant de zéro** (`MidpointAwayFromZero`),
/// l'arrondi du reste dû de Kesh (`amount_due_to_centime`) et non l'arrondi au pair
/// de `round_dp` (Story 43-7, revue P1 B1-2) : `5.0050` s'affiche `5.01`. La colonne
/// garde quatre décimales ; seule une valeur posée par SQL direct diffère de son
/// affichage (limite L-4).
fn centimes_setting_for_display(value: rust_decimal::Decimal) -> String {
    kesh_core::types::format_two_decimals(value)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceSettingsResponse {
    pub company_id: i64,
    pub invoice_number_format: String,
    pub default_receivable_account_id: Option<i64>,
    pub default_revenue_account_id: Option<i64>,
    pub default_vat_payable_account_id: Option<i64>,
    pub default_vat_recoverable_account_id: Option<i64>,
    pub default_vat_decompte_account_id: Option<i64>,
    pub default_sales_journal: String,
    pub journal_entry_description_template: String,
    pub credit_note_number_format: String,
    /// Story 33-1a (#926) — format du numéro interne des factures fournisseur.
    pub supplier_internal_number_format: String,
    pub default_payable_account_id: Option<i64>,
    /// Story 25-4-c3-a1 (#476) — compte de différences d'arrondi.
    pub default_rounding_account_id: Option<i64>,
    /// Story 25-4-c4-b (#494) — arrondir à 5 centimes le total des pièces émises.
    pub round_to_5_centimes: bool,
    /// Story 25-4-e (#495) — montant minimum d'une facture ; `null` = aucun seuil.
    pub minimum_invoice_amount: Option<rust_decimal::Decimal>,
    /// Story 25-4-d1 (#384) — comptes des natures d'écart soldé.
    pub default_discount_account_id: Option<i64>,
    pub default_bank_fees_account_id: Option<i64>,
    pub default_bad_debt_account_id: Option<i64>,
    /// Story 43-7 (#823) — plafond de l'écart d'un règlement groupé, en chaîne à
    /// **deux décimales** (la colonne en porte quatre : une valeur posée par SQL
    /// direct s'affiche arrondie au centime ; le `PUT` n'écrit qu'au centime).
    pub group_settlement_max_difference: String,
    /// Story 85-4a (AC-13) — type de prix par défaut des articles neufs (`net`).
    pub default_product_price_type: kesh_core::accounting::PriceType,
    /// Story 101-9a (#2050) — seuil du compte d'arrondi, en chaîne à deux décimales
    /// (même affichage que le plafond). Ne sert qu'à l'écran : le serveur ne le lit
    /// jamais (invariant au champ de l'entité `CompanyInvoiceSettings`).
    pub difference_rounding_threshold: String,
    pub version: i32,
}

impl From<CompanyInvoiceSettings> for InvoiceSettingsResponse {
    fn from(s: CompanyInvoiceSettings) -> Self {
        Self {
            company_id: s.company_id,
            invoice_number_format: s.invoice_number_format,
            default_receivable_account_id: s.default_receivable_account_id,
            default_revenue_account_id: s.default_revenue_account_id,
            default_vat_payable_account_id: s.default_vat_payable_account_id,
            default_vat_recoverable_account_id: s.default_vat_recoverable_account_id,
            default_vat_decompte_account_id: s.default_vat_decompte_account_id,
            default_sales_journal: s.default_sales_journal.as_str().to_string(),
            journal_entry_description_template: s.journal_entry_description_template,
            credit_note_number_format: s.credit_note_number_format,
            supplier_internal_number_format: s.supplier_internal_number_format,
            default_payable_account_id: s.default_payable_account_id,
            default_rounding_account_id: s.default_rounding_account_id,
            round_to_5_centimes: s.round_to_5_centimes,
            minimum_invoice_amount: s.minimum_invoice_amount,
            default_discount_account_id: s.default_discount_account_id,
            default_bank_fees_account_id: s.default_bank_fees_account_id,
            default_bad_debt_account_id: s.default_bad_debt_account_id,
            group_settlement_max_difference: centimes_setting_for_display(
                s.group_settlement_max_difference,
            ),
            default_product_price_type: s.default_product_price_type,
            difference_rounding_threshold: centimes_setting_for_display(
                s.difference_rounding_threshold,
            ),
            version: s.version,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInvoiceSettingsRequest {
    pub invoice_number_format: String,
    pub default_receivable_account_id: Option<i64>,
    pub default_revenue_account_id: Option<i64>,
    pub default_vat_payable_account_id: Option<i64>,
    pub default_vat_recoverable_account_id: Option<i64>,
    pub default_vat_decompte_account_id: Option<i64>,
    pub default_sales_journal: String,
    pub journal_entry_description_template: String,
    /// #216 — optionnel + **préservé** si absent : un client qui ne l'envoie pas
    /// (onglet ouvert avant la mise à jour ; la route est fermée aux clés d'API)
    /// ne l'efface pas ; sans ça,
    /// son enregistrement des réglages échouait en 422. L'écran l'envoie depuis la
    /// Story 35-1 (D3).
    #[serde(default)]
    pub credit_note_number_format: Option<String>,
    /// Story 33-1a (#926) — format du numéro interne. **Absent du corps : préservé**
    /// (patron #216) : le formulaire ne l'envoie qu'à partir de la Story 33-1b, et
    /// un onglet ouvert avant la mise à jour ne l'efface pas.
    #[serde(default)]
    pub supplier_internal_number_format: Option<String>,
    /// Story 12.2 — compte créanciers. **Absent du corps : préservé** (Story
    /// 15-5b, #521, choix C25 — patron du compte d'arrondi) : l'écran
    /// *Administration → Facturation* ne l'envoie pas, et chaque enregistrement
    /// l'effaçait, si bien que la saisie d'une facture fournisseur échouait
    /// ensuite en `ConfigurationRequired`. **Présent à `null` : effacé.**
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub default_payable_account_id: Option<Option<i64>>,
    /// Story 25-4-c3-a1 (#476) — compte de différences d'arrondi. **Absent du
    /// corps : préservé** (comme `credit_note_number_format`, #216), pour qu'un
    /// client qui ignore encore le champ — un onglet ouvert avant la mise à jour —
    /// ne l'efface pas en silence. **Présent à `null` : effacé.**
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub default_rounding_account_id: Option<Option<i64>>,
    /// Story 25-4-c4-b (#494) — arrondir à 5 centimes. **Absent du corps :
    /// préservé**, pour la même raison que le compte d'arrondi.
    #[serde(default)]
    pub round_to_5_centimes: Option<bool>,
    /// Story 25-4-e (#495) — montant minimum d'une facture. **Absent : préservé ;
    /// présent à `null` : effacé** (aucun seuil), patron du compte d'arrondi.
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub minimum_invoice_amount: Option<Option<rust_decimal::Decimal>>,
    /// Story 25-4-d1 (#384) — comptes des natures d'écart soldé (escompte, frais
    /// bancaires, perte sur débiteur). **Absent : préservé ; `null` : effacé**,
    /// patron du compte d'arrondi.
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub default_discount_account_id: Option<Option<i64>>,
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub default_bank_fees_account_id: Option<Option<i64>>,
    #[serde(default, deserialize_with = "crate::helpers::double_option")]
    pub default_bad_debt_account_id: Option<Option<i64>>,
    /// Story 43-7 (#823) — plafond de l'écart d'un règlement groupé. **Absent :
    /// préservé** (patron #216) ; non nul, de 0 à 100.00, au centime.
    #[serde(default)]
    pub group_settlement_max_difference: Option<rust_decimal::Decimal>,
    /// Story 85-4a (AC-13) — type de prix par défaut des articles neufs.
    /// **Absent : préservé** (patron #216) ; `gross` → `400
    /// PRICE_TYPE_NOT_SERVED` (C-0-7).
    #[serde(default)]
    pub default_product_price_type: Option<kesh_core::accounting::PriceType>,
    /// Story 101-9a (#2050) — seuil du compte d'arrondi. **Absent ou `null` :
    /// préservé** (patron du plafond) ; non nul, de 0 à 1.00, au centime.
    #[serde(default)]
    pub difference_rounding_threshold: Option<rust_decimal::Decimal>,
    pub version: i32,
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Borne haute du plafond de l'écart d'un règlement groupé (Story 43-7) : 100.00,
/// celle de la `CHECK` de la colonne.
const GROUP_SETTLEMENT_MAX_DIFFERENCE_CEILING: rust_decimal::Decimal =
    rust_decimal::Decimal::from_parts(100, 0, 0, false, 0);

/// Borne haute du seuil du compte d'arrondi (Story 101-9a) : 1.00, celle de la
/// `CHECK` de la colonne (`chk_company_invoice_settings_rounding_threshold`).
const DIFFERENCE_ROUNDING_THRESHOLD_CEILING: rust_decimal::Decimal = rust_decimal::Decimal::ONE;

/// Un montant de réglage au centime, de 0 à `ceiling` inclus : le plafond de l'écart
/// (Story 43-7) et le seuil du compte d'arrondi (Story 101-9a). Absent (ou `null`) :
/// la valeur en place, **sans contrôle** (une valeur posée par SQL à quatre
/// décimales ne bloque rien). Hors bornes ou plus de deux décimales :
/// `400 VALIDATION_ERROR` au texte `refusal`, qui nomme le champ et ses bornes.
fn resolve_centimes_setting(
    requested: Option<rust_decimal::Decimal>,
    current: rust_decimal::Decimal,
    ceiling: rust_decimal::Decimal,
    refusal: &str,
) -> Result<rust_decimal::Decimal, AppError> {
    match requested {
        None => Ok(current),
        Some(value) => {
            if value < rust_decimal::Decimal::ZERO
                || value > ceiling
                || !crate::routes::limits::scale_within(&value.normalize(), 2)
            {
                return Err(AppError::Validation(refusal.into()));
            }
            Ok(value)
        }
    }
}

fn parse_journal(raw: &str) -> Result<Journal, AppError> {
    raw.parse::<Journal>()
        .map_err(|_| AppError::Validation(format!("Journal inconnu : '{raw}'")))
}

/// Valide un des six comptes **historiques** des réglages (créance, produit,
/// TVA due, TVA récupérable, décompte TVA, créanciers) : existence, société,
/// et type, toujours ; `active` et postabilité **seulement si la valeur change**
/// par rapport à `current` (Story 15-5b, AC10, AC11 ; Story 33-8, #486 — exemption
/// « inchangé »).
///
/// **Différence avec les quatre comptes d'écart** (arrondi, escompte, frais bancaires,
/// pertes), [`resolve_designated_account`] : ceux-ci ne sont revalidés, type compris,
/// que s'ils changent ; les six champs ci-dessus, à chaque enregistrement, pour le
/// type, l'existence et la société, **à une exception près** : le compte créanciers
/// absent du corps est conservé sans contrôle (AC19 de la 15-5b, plus bas ; l'écran
/// l'envoie toujours). Épinglé par
/// `the_type_stays_checked_for_a_historical_field_only`.
async fn validate_account(
    state: &AppState,
    company_id: i64,
    account_id: Option<i64>,
    current: Option<i64>,
    expected: AccountType,
    field_label: &str,
) -> Result<(), AppError> {
    validate_account_of(
        state,
        company_id,
        account_id,
        &[expected],
        account_id != current,
        field_label,
    )
    .await
}

/// Un type de compte en mots, pour les refus de cette route (Story 35-3, #537,
/// D6) : « actif », « passif », « produit », « charge ». En français en dur,
/// comme les autres refus de la route (#710).
fn account_type_in_words(account_type: AccountType) -> &'static str {
    match account_type {
        AccountType::Asset => "actif",
        AccountType::Liability => "passif",
        AccountType::Revenue => "produit",
        AccountType::Expense => "charge",
    }
}

/// Forme générale de [`validate_account`] (Story 25-4-c3-a1) : plusieurs types
/// acceptés, et `changed` qui dit si la valeur change.
///
/// ⚠️ L'imputabilité est exigée pour un compte que des **écritures
/// automatiques** utiliseront : elles passent `enforce_postable = false`
/// (`journal_entries::create_in_tx`), si bien que la garde doit tenir ici, au
/// moment où le compte est désigné. Tous les champs l'exigent désormais quand
/// la valeur **change** — les six champs historiques depuis la Story 15-5b
/// (#429) ; une valeur inchangée en est exemptée, pour qu'un compte devenu non
/// imputable après coup ne bloque pas tout enregistrement. Le compte archivé suit
/// la même règle (Story 33-8, #486) : un compte archivé sur confirmation reste
/// désigné, et ne doit pas verrouiller les réglages. Le type, lui, reste vérifié.
async fn validate_account_of(
    state: &AppState,
    company_id: i64,
    account_id: Option<i64>,
    accepted: &[AccountType],
    changed: bool,
    field_label: &str,
) -> Result<(), AppError> {
    let Some(id) = account_id else {
        return Ok(());
    };
    let account = accounts::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::Validation(format!("{field_label} : compte introuvable")))?;
    if account.company_id != company_id {
        return Err(AppError::Validation(format!(
            "{field_label} : compte introuvable"
        )));
    }
    if changed && !account.active {
        return Err(AppError::Validation(format!(
            "{field_label} : compte archivé"
        )));
    }
    if !accepted.contains(&account.account_type) {
        // Story 35-3 (#537, D6) : le type attendu EN MOTS — c'est ici que
        // l'administrateur corrige un compte retypé que la validation refuse.
        // Le début de phrase reste (`accounts_designated_archive_e2e` l'asserte).
        let attendus: Vec<&str> = accepted.iter().map(|t| account_type_in_words(*t)).collect();
        return Err(AppError::Validation(format!(
            "{field_label} : type de compte incompatible (attendu : {})",
            attendus.join(" ou ")
        )));
    }
    if changed && !account.postable {
        return Err(AppError::Validation(format!(
            "{field_label} : compte non imputable (compte de regroupement, de résultat ou de clôture)"
        )));
    }
    Ok(())
}

/// Résout un compte **désigné** des réglages — compte d'arrondi (25-4-c3-a1) ou
/// d'une nature d'écart soldé (25-4-d1) : absent du corps, la valeur en place est
/// préservée ; présent, il est validé (charge ou produit, actif, imputable, de la
/// société).
///
/// ⚠️ Validé **seulement s'il change**. Le compte désigné peut devenir archivé
/// ou non imputable par une autre route (l'archivage avertit, sans refuser : #486) ;
/// le revalider à chaque enregistrement bloquerait tout changement SANS
/// rapport — un format de numérotation — sur un champ que l'utilisateur n'a
/// pas touché. L'écriture qui lit le réglage refuse d'écrire sur un compte
/// devenu invalide : c'est là que la garde tient.
async fn resolve_designated_account(
    state: &AppState,
    company_id: i64,
    requested: Option<Option<i64>>,
    current: Option<i64>,
    field_label: &str,
) -> Result<Option<i64>, AppError> {
    let resolved = requested.unwrap_or(current);
    if resolved != current {
        validate_account_of(
            state,
            company_id,
            resolved,
            &[AccountType::Expense, AccountType::Revenue],
            true,
            field_label,
        )
        .await?;
    }
    Ok(resolved)
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// `GET /api/v1/company/invoice-settings` — lecture config (tout rôle auth).
pub async fn get_invoice_settings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<InvoiceSettingsResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let settings = company_invoice_settings::get_or_create_default(&state.pool, company.id).await?;
    Ok(Json(settings.into()))
}

/// `PUT /api/v1/company/invoice-settings` — mise à jour config (Admin).
///
/// **Ordre des erreurs** (Story 15-6c, AC6 ; choix C-15-6-21) : forme et
/// contrôles du handler — dont le 400 `VALIDATION_ERROR` des comptes (type,
/// actif, imputable s'il change), qui ne dépendent que du corps et des comptes
/// visés — → **409** version (dépôt, `before` lu sous verrou) → **400**
/// `CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT` (compte débiteurs ou créanciers
/// **changé** vers un compte lié à un compte bancaire non archivé) →
/// court-circuit no-op.
///
/// ⚠️ **Un refus typé et traduit parmi des refus en français en dur** (Story
/// 15-6c, AC1) : les autres refus de cette route sont des
/// `AppError::Validation` au texte fixe (limite écrite par la 15-5b, choix
/// C3). `CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT` est au contraire un code dédié,
/// traduit, avec des `details` qui nomment le compte bancaire — par symétrie
/// avec son pendant bancaire `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT`. Route
/// fermée aux clés d'API : le code ne sert que l'écran.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e1, choix C70) par l'enveloppe
/// `DbError` [`kesh_db::retry::retry_on_deadlock`] ; la `version` du corps est
/// rejugée à chaque tentative par le verrou optimiste de `update`.
pub async fn update_invoice_settings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<UpdateInvoiceSettingsRequest>,
) -> Result<Json<InvoiceSettingsResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;

    // #216 — `credit_note_number_format` optionnel : si le client ne l'envoie pas
    // (un onglet ouvert avant la mise à jour — l'écran l'envoie depuis
    // la Story 35-1), on **préserve** la valeur existante au lieu de rejeter la
    // requête en 422.
    let current = company_invoice_settings::get_or_create_default(&state.pool, company.id).await?;
    let credit_note_number_format = req
        .credit_note_number_format
        .clone()
        .unwrap_or_else(|| current.credit_note_number_format.clone());
    let supplier_internal_number_format = req
        .supplier_internal_number_format
        .clone()
        .unwrap_or(current.supplier_internal_number_format);

    // 1. Valider le format (facture + avoir — même grammaire {YEAR}/{FY}/{SEQ:NN}).
    // Story 35-1 (#932, D1, D2) : le compteur est obligatoire, mais n'est jugé que
    // si le format **change** — un format enregistré sans compteur (avant la
    // 0.17.7, ou par SQL) ne bloque pas l'enregistrement d'autre chose ; tout autre
    // refus reste inconditionnel.
    invoice_format::validate_template_change(
        &req.invoice_number_format,
        &current.invoice_number_format,
    )
    .map_err(|e| AppError::Validation(e.to_string()))?;
    invoice_format::validate_template_change(
        &credit_note_number_format,
        &current.credit_note_number_format,
    )
    .map_err(|e| AppError::Validation(e.to_string()))?;
    // Le numéro interne, lui, a une forme fixe (C-e331-16).
    invoice_format::validate_numbering_template(&supplier_internal_number_format)
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // 2. Valider le template de description.
    invoice_format::validate_description_template(&req.journal_entry_description_template)
        .map_err(|e| AppError::Validation(e.to_string()))?;

    // 3. Valider le journal (whitelist via FromStr).
    let journal = parse_journal(&req.default_sales_journal)?;

    // 4. Valider les comptes (existence, scope company, type, actif ; imputable
    //    si la valeur change — Story 15-5b, AC10).
    // Story 35-3 (#537, D4) : les types de la créance et des créanciers sont lus
    // dans `CLAIM_SETTING_ACCOUNT_TYPES`, la constante que lit aussi la garde à
    // l'usage de la validation — la désignation et l'usage ne peuvent diverger.
    let claim_types = company_invoice_settings::CLAIM_SETTING_ACCOUNT_TYPES;
    validate_account(
        &state,
        company.id,
        req.default_receivable_account_id,
        current.default_receivable_account_id,
        claim_types.receivable,
        "Compte créance",
    )
    .await?;
    validate_account(
        &state,
        company.id,
        req.default_revenue_account_id,
        current.default_revenue_account_id,
        AccountType::Revenue,
        "Compte produit",
    )
    .await?;
    // Comptes TVA (Story 18-1a) : TVA due + décompte = Liability, récupérable = Asset.
    // Story 31-5 (C-31-5-19) : la règle est écrite UNE fois, en `kesh-db`
    // (`VAT_SETTING_ACCOUNT_TYPES`), que lit aussi la démonstration.
    let vat_types = company_invoice_settings::VAT_SETTING_ACCOUNT_TYPES;
    validate_account(
        &state,
        company.id,
        req.default_vat_payable_account_id,
        current.default_vat_payable_account_id,
        vat_types.payable,
        "Compte TVA due",
    )
    .await?;
    validate_account(
        &state,
        company.id,
        req.default_vat_recoverable_account_id,
        current.default_vat_recoverable_account_id,
        vat_types.recoverable,
        "Compte TVA récupérable",
    )
    .await?;
    validate_account(
        &state,
        company.id,
        req.default_vat_decompte_account_id,
        current.default_vat_decompte_account_id,
        vat_types.settlement,
        "Compte décompte TVA",
    )
    .await?;
    // Compte créanciers (Story 12.2) : contrepartie achat fournisseur = Liability.
    // Story 15-5b (AC19, #521) : absent du corps → valeur en place préservée,
    // **sans contrôle** (on ne refuse pas un enregistrement pour un champ que
    // le client n'a pas envoyé) ; `null` → effacé ; valeur → validée, et sur la
    // postabilité si elle change (AC10, AC11).
    let default_payable_account_id = match req.default_payable_account_id {
        None => current.default_payable_account_id,
        Some(requested) => {
            validate_account(
                &state,
                company.id,
                requested,
                current.default_payable_account_id,
                claim_types.payable,
                "Compte créanciers",
            )
            .await?;
            requested
        }
    };

    // Compte de différences d'arrondi (Story 25-4-c3-a1) : un écart d'arrondi est
    // un résultat, dans un sens ou dans l'autre — charge ou produit, imputable.
    let default_rounding_account_id = resolve_designated_account(
        &state,
        company.id,
        req.default_rounding_account_id,
        current.default_rounding_account_id,
        "Compte de différences d'arrondi",
    )
    .await?;
    // Story 25-4-d1 (#384) — les comptes des natures d'écart soldé.
    let default_discount_account_id = resolve_designated_account(
        &state,
        company.id,
        req.default_discount_account_id,
        current.default_discount_account_id,
        "Compte d'escompte",
    )
    .await?;
    let default_bank_fees_account_id = resolve_designated_account(
        &state,
        company.id,
        req.default_bank_fees_account_id,
        current.default_bank_fees_account_id,
        "Compte de frais bancaires",
    )
    .await?;
    let default_bad_debt_account_id = resolve_designated_account(
        &state,
        company.id,
        req.default_bad_debt_account_id,
        current.default_bad_debt_account_id,
        "Compte de pertes sur créances",
    )
    .await?;

    // Story 25-4-e (#495) — le montant minimum : strictement positif, au centime.
    let minimum_invoice_amount = req
        .minimum_invoice_amount
        .unwrap_or(current.minimum_invoice_amount);
    // Plafond : celui d'un prix unitaire (patron des frais de rappel, revue de code P1).
    if let Some(min) = minimum_invoice_amount
        && (min <= rust_decimal::Decimal::ZERO
            || min > *crate::routes::limits::MAX_UNIT_PRICE
            || !crate::routes::limits::scale_within(&min.normalize(), 2))
    {
        return Err(AppError::Validation(
            "Le montant minimum d'une facture doit être positif, au centime.".into(),
        ));
    }

    // Story 43-7 (#823) — le plafond de l'écart d'un règlement groupé : de 0 à
    // 100.00, au centime (la `CHECK` de la colonne dit 0 à 100). Absent : préservé,
    // sans contrôle (une valeur posée par SQL à quatre décimales ne bloque rien).
    let group_settlement_max_difference = resolve_centimes_setting(
        req.group_settlement_max_difference,
        current.group_settlement_max_difference,
        GROUP_SETTLEMENT_MAX_DIFFERENCE_CEILING,
        "Écart admis par le geste Régler des factures : entre 0 et 100.00, au centime.",
    )?;
    // Story 101-9a (#2050) — le seuil du compte d'arrondi : de 0 à 1.00, au centime ;
    // absent ou `null` : préservé. Seulement écrit : aucun code serveur ne le lit.
    let difference_rounding_threshold = resolve_centimes_setting(
        req.difference_rounding_threshold,
        current.difference_rounding_threshold,
        DIFFERENCE_ROUNDING_THRESHOLD_CEILING,
        "Seuil du compte d'arrondi : entre 0 et 1.00, au centime.",
    )?;

    // Story 85-4a (AC-13, C-0-7) : `gross` n'est pas encore servi.
    if req.default_product_price_type == Some(kesh_core::accounting::PriceType::Gross) {
        return Err(kesh_db::errors::DbError::VatDocumentRefused(
            kesh_db::errors::RefusDocumentTva::PriceTypeNotServed { line: None },
        )
        .into());
    }

    // 5. Persister.
    let update = CompanyInvoiceSettingsUpdate {
        invoice_number_format: req.invoice_number_format,
        default_receivable_account_id: req.default_receivable_account_id,
        default_revenue_account_id: req.default_revenue_account_id,
        default_vat_payable_account_id: req.default_vat_payable_account_id,
        default_vat_recoverable_account_id: req.default_vat_recoverable_account_id,
        default_vat_decompte_account_id: req.default_vat_decompte_account_id,
        default_sales_journal: journal,
        journal_entry_description_template: req.journal_entry_description_template,
        credit_note_number_format,
        supplier_internal_number_format,
        default_payable_account_id,
        default_rounding_account_id,
        // Changer le réglage ne touche aucune pièce émise : leur arrondi est figé.
        round_to_5_centimes: req
            .round_to_5_centimes
            .unwrap_or(current.round_to_5_centimes),
        minimum_invoice_amount,
        default_discount_account_id,
        default_bank_fees_account_id,
        default_bad_debt_account_id,
        group_settlement_max_difference,
        // Story 85-4a (AC-13) : absent du corps, préservé (patron #216).
        default_product_price_type: req
            .default_product_price_type
            .unwrap_or(current.default_product_price_type),
        // Story 85-2 : non exposé avant l'Epic 88 (story 8.3) — préservé.
        price_display: current.price_display,
        difference_rounding_threshold,
    };
    let settings = kesh_db::retry::retry_on_deadlock("company_invoice_settings::update", || {
        company_invoice_settings::update(
            &state.pool,
            company.id,
            req.version,
            current_user.user_id,
            update.clone(),
        )
    })
    .await?;

    Ok(Json(settings.into()))
}

// ---------------------------------------------------------------------------
// Tests unitaires (validation)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Revue P1 (B1-2) : demi-centime vers l'éloignement de zéro, deux décimales
    /// toujours ; l'arrondi au pair rendrait `5.00` et `5.02`.
    #[test]
    fn group_max_display_rounds_half_away_from_zero() {
        use rust_decimal_macros::dec;
        assert_eq!(centimes_setting_for_display(dec!(5.0050)), "5.01");
        assert_eq!(centimes_setting_for_display(dec!(5.0150)), "5.02");
        assert_eq!(centimes_setting_for_display(dec!(5.0250)), "5.03");
        assert_eq!(centimes_setting_for_display(dec!(5.0060)), "5.01");
        assert_eq!(centimes_setting_for_display(dec!(5.0049)), "5.00");
        assert_eq!(centimes_setting_for_display(dec!(5)), "5.00");
        assert_eq!(centimes_setting_for_display(dec!(100.0000)), "100.00");
    }

    #[test]
    fn parse_journal_ok() {
        assert_eq!(parse_journal("Ventes").unwrap(), Journal::Ventes);
        assert_eq!(parse_journal("OD").unwrap(), Journal::OD);
    }

    #[test]
    fn parse_journal_unknown_rejected() {
        assert!(parse_journal("Sales").is_err());
        assert!(parse_journal("ventes").is_err()); // casse matters (BINARY)
    }
}
