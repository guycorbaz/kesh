//! Entité `CompanyInvoiceSettings` (Story 5.2 — FR35).
//!
//! Relation 1-1 avec `companies` (PK = `company_id`). Row créée à la volée
//! (lazy) via `INSERT IGNORE` au premier accès, avec les DEFAULT définis
//! dans le CREATE TABLE.
//!
//! `default_receivable_account_id` et `default_revenue_account_id` NULL à
//! l'install : forcent l'Admin à les configurer avant la première
//! validation de facture. Le handler `validate` refuse (400
//! `CONFIGURATION_REQUIRED`) si l'un des deux est NULL.

use chrono::NaiveDateTime;
use kesh_core::accounting::{PriceDisplay, PriceType};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::Journal;

/// Config facturation d'une company (Story 5.2).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CompanyInvoiceSettings {
    pub company_id: i64,
    pub invoice_number_format: String,
    pub default_receivable_account_id: Option<i64>,
    pub default_revenue_account_id: Option<i64>,
    /// Compte TVA due (collectée sur ventes), type Liability. Story 18-1a.
    pub default_vat_payable_account_id: Option<i64>,
    /// Compte impôt préalable (TVA récupérable sur achats), type Asset. Story 18-1a.
    pub default_vat_recoverable_account_id: Option<i64>,
    /// Compte de décompte TVA (solde net dû à l'AFC), type Liability. Story 18-1a.
    pub default_vat_decompte_account_id: Option<i64>,
    pub default_sales_journal: Journal,
    pub journal_entry_description_template: String,
    /// Format du numéro d'avoir (note de crédit). Story 12.1. Défaut `AV-{YEAR}-{SEQ:04}`.
    pub credit_note_number_format: String,
    /// Format du numéro interne des factures fournisseur (Story 33-1a, #926).
    /// Défaut `FF-{YEAR}-{SEQ:03}`, forme contrôlée par
    /// `invoice_format::validate_numbering_template`.
    pub supplier_internal_number_format: String,
    /// Compte créanciers (2000) par défaut, contrepartie de l'écriture d'achat
    /// des factures fournisseurs, type Liability. Story 12.2.
    pub default_payable_account_id: Option<i64>,
    /// Compte de **différences d'arrondi** — charge ou produit, actif et
    /// imputable — qui reçoit l'écart d'un demi-centime au plus qu'un paiement
    /// arrondi au centime laisse sur une facture (Story 25-4-c3-a1, #476).
    /// Lu seulement quand un écart se présente — mais l'arrondi à 5 centimes des
    /// pièces émises (Story 25-4-c4-a), actif par défaut, en produit un sur la
    /// plupart des factures : sans ce compte, leur validation est refusée.
    /// Un réglage et non un rôle de compte (arbitrage du 2026-09-30).
    pub default_rounding_account_id: Option<i64>,
    /// Arrondir à 5 centimes le total des pièces émises (Story 25-4-c4-a, #494).
    /// Actif par défaut ; lu à la validation, qui fige l'écart sur la pièce. Son
    /// API et son écran viennent avec la Story 25-4-c4-b.
    pub round_to_5_centimes: bool,
    /// Montant minimum d'une facture émise (Story 25-4-e, #495) : une facture dont
    /// le total TTC arrondi lui est inférieur ne se valide pas. `None` = aucun seuil.
    pub minimum_invoice_amount: Option<Decimal>,
    /// Comptes des **natures d'écart soldé** (Story 25-4-d1, #384) : ce qui reste
    /// dû sur une facture et que le comptable abandonne s'impute au compte de sa
    /// nature — escompte accordé, frais bancaires retenus par la banque du
    /// client, perte sur débiteur. Charge ou produit, imputable. Désignés
    /// d'office depuis le marqueur `writeOffNature` du plan à la création de la
    /// société ; `None` si le plan n'en marque pas (l'escompte des associations).
    pub default_discount_account_id: Option<i64>,
    pub default_bank_fees_account_id: Option<i64>,
    pub default_bad_debt_account_id: Option<i64>,
    /// Plafond de l'**écart** (moins-payé ou trop-perçu, au compte choisi)
    /// admis dans un règlement groupé (Story 43-1a, C-43-24, #823) : `|e| ≤` ce
    /// montant, au-delà le geste est refusé.
    /// Entre 0 et 100 (`chk_company_invoice_settings_group_max`), 5.00 par
    /// défaut. Lu **au moment du geste** par
    /// [`crate::repositories::company_invoice_settings::group_settlement_max_difference`] ;
    /// écrit par la Story 43-7 (`PUT /company/invoice-settings`).
    pub group_settlement_max_difference: Decimal,
    /// Type de prix par défaut des articles neufs (Story 85-2, plan point 13) ;
    /// `net` par défaut. Exposé par 85-4a.
    #[sqlx(try_from = "String")]
    #[serde(default)]
    pub default_product_price_type: PriceType,
    /// Affichage des prix hors taxe ou taxe comprise (Story 85-2, colonne de la
    /// story 8.3 de l'Epic 88, C-2-9) ; `net` par défaut, aucun comportement
    /// avant l'Epic 88.
    #[sqlx(try_from = "String")]
    #[serde(default)]
    pub price_display: PriceDisplay,
    /// **Seuil du compte d'arrondi** (Story 101-9a, #2050) : jusqu'à ce montant,
    /// l'écran de règlement par le relevé propose le compte de différences
    /// d'arrondi pour l'écart ; au-delà, un autre traitement ou aucun compte
    /// (Story 101-9b). Entre 0 et 1, au centime
    /// (`chk_company_invoice_settings_rounding_threshold`) ; 0.05 par défaut, valeur
    /// du seul `DEFAULT` de la colonne (aucune constante Rust ne la double). Écrit par
    /// `PUT /company/invoice-settings` (Administrateur seul).
    ///
    /// **Invariant de conception : le serveur ne lit jamais le seuil** (décision de
    /// Guy du 2026-12-11, Q-d). Il ne choisit jamais le compte de l'écart, qu'il
    /// reçoit de l'utilisateur ; changer le seuil ne touche donc aucune écriture.
    /// **Liste close des sites admis**, et eux seuls : cette entité,
    /// `repositories/company_invoice_settings.rs` (colonnes, instantané d'audit,
    /// `is_no_op_change`, `UPDATE`), `kesh-api/src/routes/company_invoice_settings.rs`
    /// (réponse, requête, contrôle) et `kesh-api/src/exports/csv_tables.rs` (export).
    /// Vérification, à chaque revue de code qui touche le réglage ou le chemin du
    /// règlement : `grep -rnE 'difference_rounding_threshold|differenceRoundingThreshold' crates/*/src/`
    /// ne rend que ces quatre fichiers ; tout autre est un lecteur (finding HIGH).
    pub difference_rounding_threshold: Decimal,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Données de mise à jour (PUT /company/invoice-settings). Tous les
/// champs sont requis (remplacement intégral). `version` est géré
/// séparément par le repository (verrou optimiste, pattern contacts/products).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanyInvoiceSettingsUpdate {
    pub invoice_number_format: String,
    pub default_receivable_account_id: Option<i64>,
    pub default_revenue_account_id: Option<i64>,
    pub default_vat_payable_account_id: Option<i64>,
    pub default_vat_recoverable_account_id: Option<i64>,
    pub default_vat_decompte_account_id: Option<i64>,
    pub default_sales_journal: Journal,
    pub journal_entry_description_template: String,
    pub credit_note_number_format: String,
    /// Story 33-1a (#926) — la valeur résolue (la route préserve l'absent).
    pub supplier_internal_number_format: String,
    pub default_payable_account_id: Option<i64>,
    /// Story 25-4-c3-a1 — absent du corps, il vaut `None` (comme les comptes
    /// TVA) : le remplacement est intégral.
    pub default_rounding_account_id: Option<i64>,
    /// Story 25-4-c4-b (#494) — la valeur **résolue** (la route préserve un champ
    /// absent du corps de la requête).
    pub round_to_5_centimes: bool,
    /// Story 25-4-e (#495) — la valeur résolue (la route préserve l'absent).
    pub minimum_invoice_amount: Option<Decimal>,
    /// Story 25-4-d1 (#384) — les valeurs résolues (la route préserve l'absent).
    pub default_discount_account_id: Option<i64>,
    pub default_bank_fees_account_id: Option<i64>,
    pub default_bad_debt_account_id: Option<i64>,
    /// Story 43-7 (#823) — le plafond de l'écart d'un règlement groupé : la valeur
    /// **résolue** (la route préserve l'absent). Entre 0 et 100, au centime.
    pub group_settlement_max_difference: Decimal,
    /// Story 85-2 — la valeur résolue : la route passe la valeur lue tant
    /// qu'elle ne l'expose pas (85-4a).
    #[serde(default)]
    pub default_product_price_type: PriceType,
    /// Story 85-2 (C-2-9) — la valeur résolue : la route passe la valeur lue
    /// tant qu'elle ne l'expose pas (Epic 88, story 8.3).
    #[serde(default)]
    pub price_display: PriceDisplay,
    /// Story 101-9a (#2050) — le seuil du compte d'arrondi : la valeur **résolue**
    /// (la route préserve l'absent). Entre 0 et 1, au centime. Jamais lu par le
    /// serveur (invariant au champ de [`CompanyInvoiceSettings`]).
    pub difference_rounding_threshold: Decimal,
}
