//! Conversion des relevés bancaires importés (`kesh-import`) vers les types
//! domaine `kesh-core`.
//!
//! Ce module matérialise la décision architecture #7 : les crates publiables
//! (`kesh-import`, `kesh-payment`, `kesh-qrbill`) ont des types autonomes,
//! et les conversions vers les types domaine vivent côté `kesh-core` via
//! `From`/`Into`. La direction de dépendance Cargo est donc
//! `kesh-core → kesh-import` (jamais l'inverse).
//!
//! # Story 8-1a — extensions livrées
//!
//! - [`BankImportDraft`] : entête de relevé bancaire prêt à être persisté
//!   (clés étrangères incluses).
//! - [`SourceFormatTag`] : projection finie de
//!   [`kesh_import::SourceFormat`] vers les valeurs effectivement stockées
//!   en base (8-1b).
//! - [`from_imported`] : conversion `ImportedStatement` →
//!   `(BankImportDraft, Vec<BankTransactionDraft>)`. Les FK
//!   (`bank_account_id`, `company_id`, `imported_at`,
//!   `imported_by_user_id`) sont passées en paramètres pour préserver la
//!   pureté `kesh-core` (zéro I/O, zéro horloge interne).
//! - [`validate_balance`] : check de cohérence
//!   `opening + Σ transactions ≈ closing` à 0.01 près (CR-010 #62). Skip
//!   silencieux si les soldes sont absents.
//! - [`validate_currency_supported_v0_1`] : enforce le périmètre de cette
//!   version, limité à CHF (relevés CAMT.053, et CSV dont le profil lit la
//!   colonne Devise — Story 27-2).

use std::collections::VecDeque;
use std::collections::hash_map::{Entry, HashMap};
use std::fmt;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_import::{ImportedStatement, ImportedTransaction, SourceFormat};
use rust_decimal::Decimal;

use crate::errors::CoreError;
use crate::types::{Money, round_for_display};

pub mod manual;

/// Brouillon de transaction bancaire — image projetée d'un
/// [`ImportedTransaction`] dans le vocabulaire domaine `kesh-core`.
///
/// Les clés étrangères (`bank_account_id`, `import_id`, `company_id`) ne
/// figurent pas dans ce type : elles sont injectées par
/// `kesh-api::routes::bank_imports` au moment de la persistance, à partir du
/// contexte de la requête (compte sélectionné par l'utilisateur, tenant
/// courant, hash du fichier importé).
///
/// L'IBAN de la contrepartie est conservé sous forme de `String` brute à ce
/// stade : la validation MOD-97 via [`crate::types::Iban`] est laissée à
/// Story 8-1 pour permettre un import « tolérant » (transaction conservée
/// même si l'IBAN est mal formé, avec un statut d'avertissement) plutôt
/// qu'un rejet strict du fichier entier.
#[derive(Clone, Debug, PartialEq)]
pub struct BankTransactionDraft {
    pub booking_date: NaiveDate,
    pub value_date: Option<NaiveDate>,
    pub amount: Money,
    pub currency: String,
    pub reference: Option<String>,
    pub details: String,
    pub end_to_end_id: Option<String>,
    pub transaction_id: Option<String>,
    pub counterparty_iban: Option<String>,
    pub counterparty_name: Option<String>,
}

impl From<ImportedTransaction> for BankTransactionDraft {
    fn from(tx: ImportedTransaction) -> Self {
        Self {
            booking_date: tx.booking_date,
            value_date: tx.value_date,
            amount: Money::new(tx.amount),
            currency: tx.currency,
            reference: tx.reference,
            details: tx.details,
            end_to_end_id: tx.end_to_end_id,
            transaction_id: tx.transaction_id,
            counterparty_iban: tx.counterparty_iban,
            counterparty_name: tx.counterparty_name,
        }
    }
}

impl From<&ImportedTransaction> for BankTransactionDraft {
    fn from(tx: &ImportedTransaction) -> Self {
        Self {
            booking_date: tx.booking_date,
            value_date: tx.value_date,
            amount: Money::new(tx.amount),
            currency: tx.currency.clone(),
            reference: tx.reference.clone(),
            details: tx.details.clone(),
            end_to_end_id: tx.end_to_end_id.clone(),
            transaction_id: tx.transaction_id.clone(),
            counterparty_iban: tx.counterparty_iban.clone(),
            counterparty_name: tx.counterparty_name.clone(),
        }
    }
}

/// Entête d'import bancaire prêt à être persisté.
///
/// Le `BankImportDraft` matérialise la trace d'un fichier CAMT.053 (ou
/// CSV, dès Story 8-2) traité par l'application : le crate
/// `kesh-import` produit un [`ImportedStatement`] sans clés étrangères ;
/// `from_imported` complète celui-ci avec les FK injectées par le
/// handler API à partir du contexte de la requête (compte sélectionné,
/// tenant courant, hash du fichier, timestamp serveur, user du JWT).
///
/// Le champ [`SourceFormatTag`] est une projection finie pour la base
/// (`'CAMT053_V04'`, `'CAMT053_V08'`, `'CSV'`, et `'MANUAL'` pour un relevé
/// saisi à la main depuis la v016-2a ; la colonne est un `VARCHAR(32)`) — il évite d'embarquer
/// la `String` arbitraire de `kesh_import::SourceFormat::Camt053 { version }`.
///
/// `imported_by_user_id` est passé en paramètre par le caller (handler
/// API 8-1b) pour rester compatible avec la pureté `kesh-core` : zéro
/// horloge interne, zéro lookup user.
#[derive(Clone, Debug, PartialEq)]
pub struct BankImportDraft {
    pub company_id: i64,
    pub bank_account_id: i64,
    pub filename: String,
    /// SHA-256 hex du fichier source (64 caractères). Utilisé pour la
    /// détection de doublons stricte (Story 8-3).
    pub file_hash: String,
    pub source_format: SourceFormatTag,
    pub statement_id: Option<String>,
    pub period_from: NaiveDate,
    pub period_to: NaiveDate,
    pub opening_balance: Option<Money>,
    pub closing_balance: Option<Money>,
    pub transaction_count: i32,
    pub imported_at: NaiveDateTime,
    pub imported_by_user_id: i64,
}

/// Projection finie du format source d'un import bancaire.
///
/// Stockée en base comme une chaîne courte (`ENUM` MariaDB) pour rester
/// indexable et stable face à l'évolution du schéma `SourceFormat` côté
/// `kesh-import` (qui peut accumuler des versions et des profils CSV
/// arbitraires).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceFormatTag {
    Camt053V04,
    Camt053V08,
    /// Story 8-2 T5.0.b — import CSV (multi-encodage + profil banque).
    /// La distinction par profil bancaire spécifique vit dans
    /// `audit_log.details_json.bank_profile_id` (cf. Limitation L4).
    Csv,
    /// Story v016-2a (#816) — relevé saisi à la main (aucun fichier).
    /// Seul `kesh_core::bank_imports::manual` le produit ; aucun chemin
    /// d'import de fichier ne peut le rendre (`from_imported`).
    Manual,
}

impl SourceFormatTag {
    /// Code stable utilisé pour la persistance (colonne `source_format`).
    pub fn as_db_str(&self) -> &'static str {
        match self {
            Self::Camt053V04 => "CAMT053_V04",
            Self::Camt053V08 => "CAMT053_V08",
            Self::Csv => "CSV",
            Self::Manual => "MANUAL",
        }
    }
}

/// Délègue à [`SourceFormatTag::as_db_str`] (review code Pass 2 finding
/// F18 — `format!("{}", tag)` sera utilisé en 8-1b pour le logging et
/// les messages d'erreur sans dépendre du `Debug` derive).
impl fmt::Display for SourceFormatTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_db_str())
    }
}

/// Convertit un [`ImportedStatement`] (sortie du parseur) en couple
/// `(BankImportDraft, Vec<BankTransactionDraft>)` prêt à être persisté.
///
/// Les clés étrangères (`bank_account_id`, `company_id`,
/// `imported_at`, `imported_by_user_id`) ne sont pas dérivables du
/// fichier importé — elles viennent du contexte HTTP (JWT, formulaire
/// de l'utilisateur). Elles sont passées en paramètres pour préserver
/// la pureté `kesh-core` (zéro I/O, zéro horloge interne).
///
/// # Erreurs
///
/// Retourne [`CoreError::BankImportUnknownVersion`] si le suffixe de
/// version porté par `stmt.source_format` ne correspond à aucune
/// variante connue de [`SourceFormatTag`].
pub fn from_imported(
    stmt: &ImportedStatement,
    bank_account_id: i64,
    company_id: i64,
    file_hash: String,
    filename: String,
    imported_at: NaiveDateTime,
    imported_by_user_id: i64,
) -> Result<(BankImportDraft, Vec<BankTransactionDraft>), CoreError> {
    let source_format = match &stmt.source_format {
        SourceFormat::Camt053 { version } if version == "001.04" => SourceFormatTag::Camt053V04,
        SourceFormat::Camt053 { version } if version == "001.08" => SourceFormatTag::Camt053V08,
        SourceFormat::Camt053 { version } => {
            return Err(CoreError::BankImportUnknownVersion(version.clone()));
        }
        SourceFormat::Csv { .. } => SourceFormatTag::Csv,
    };

    let transactions: Vec<BankTransactionDraft> = stmt
        .transactions
        .iter()
        .map(BankTransactionDraft::from)
        .collect();

    let draft = BankImportDraft {
        company_id,
        bank_account_id,
        filename,
        file_hash,
        source_format,
        statement_id: stmt.statement_id.clone(),
        period_from: stmt.period_from,
        period_to: stmt.period_to,
        opening_balance: stmt.opening_balance.map(Money::new),
        closing_balance: stmt.closing_balance.map(Money::new),
        transaction_count: i32::try_from(stmt.transactions.len()).unwrap_or(i32::MAX),
        imported_at,
        imported_by_user_id,
    };

    Ok((draft, transactions))
}

/// Vérifie la cohérence du solde de clôture déclaré (CR-010 #62).
///
/// Pour un relevé `stmt` portant à la fois `opening_balance` et
/// `closing_balance`, calcule `opening + Σ transactions` et compare au
/// `closing` déclaré. Tolère un écart absolu de **0.01** (un centime,
/// règle d'arrondi commerciale).
///
/// La comparaison utilise `>` strict : un écart **égal** à 0.01 est
/// accepté (dans la tolérance), seul un écart **strictement supérieur**
/// déclenche l'erreur. Voir tests `validate_balance_passes_at_exactly_one_cent`
/// et `validate_balance_fails_just_above_one_cent` pour les bornes.
///
/// Si l'un des deux soldes est absent, retourne `Ok(())` (skip
/// silencieux). Cette tolérance est calibrée pour les CSV (Story 8-2)
/// dont certains profils n'embarquent pas les soldes. **Pour CAMT.053
/// spécifiquement**, le schéma ISO 20022 impose `OPBD` et `CLBD` : un
/// `ImportedStatement` issu du parseur `kesh-import::camt053` sans
/// soldes doit être traité comme un signal de fichier malformé en
/// amont (le parseur lève `MissingRequiredField` sur un `<Bal>`
/// partiellement renseigné depuis Story 8-1a Pass 1 review). Le
/// présent skip ne s'applique donc en pratique qu'aux sources CSV.
///
/// # Erreurs
///
/// Retourne [`CoreError::BankImportBalanceMismatch`] si l'écart absolu
/// dépasse 0.01, ou [`CoreError::BankImportAmountOutOfRange`] si le calcul dépasse ce
/// qu'un [`Decimal`] sait tenir.
pub fn validate_balance(stmt: &ImportedStatement) -> Result<(), CoreError> {
    let (Some(opening), Some(closing)) = (stmt.opening_balance, stmt.closing_balance) else {
        return Ok(());
    };
    let sum = stmt.checked_sum_transactions();
    let expected = sum.and_then(|sum| opening.checked_add(sum));
    let diff = expected.and_then(|expected| expected.checked_sub(closing));
    let (Some(sum), Some(diff)) = (sum, diff.map(|d| d.abs())) else {
        return Err(CoreError::BankImportAmountOutOfRange);
    };
    if diff > Decimal::new(1, 2) {
        return Err(CoreError::BankImportBalanceMismatch {
            opening: Money::new(opening),
            closing: Money::new(closing),
            sum: Money::new(sum),
            diff: Money::new(diff),
        });
    }
    Ok(())
}

/// Clé composite stable de détection de doublon ligne-par-ligne (Story
/// 8-3 FR43 partie 2).
///
/// La clé compose `(booking_date, amount, reference_normalized,
/// bank_account_id)`, où `reference_normalized` est obtenue via
/// `trim().to_lowercase()` appliqué au premier identifiant non-vide
/// parmi `reference`, `end_to_end_id`, `transaction_id` (sinon chaîne
/// vide). Cf. spec §dedup-key.
///
/// Pourquoi pas de tolérance sur `booking_date` ni sur `amount` :
/// décision R1 epic-8 — les imports CAMT.053 et CSV publient des
/// dates exactes (XSD CAMT, formats CSV bien définis), une tolérance
/// invitee des faux positifs sans gain. Pour les écarts d'arrondi,
/// la valeur est remontée telle quelle (pas de `round_to_centimes`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DuplicateKey {
    pub booking_date: NaiveDate,
    pub amount: Decimal,
    pub reference_normalized: String,
    pub bank_account_id: i64,
}

impl fmt::Display for DuplicateKey {
    /// Forme `"yyyy-mm-dd|amount|ref|account_id"` utilisée par
    /// [`DuplicateLine::key`] pour le debug et l'affichage UI.
    ///
    /// **L-2 (Pass 2 review)** : la référence peut théoriquement
    /// contenir le séparateur `|`. On l'échappe en `\|` pour éviter
    /// que le frontend qui re-parse cette clé pour des affichages
    /// debug ne confonde un délimiteur avec un caractère de
    /// référence (cas rare CAMT.053 / CSV mais possible).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let escaped_ref = self.reference_normalized.replace('|', "\\|");
        write!(
            f,
            "{}|{}|{}|{}",
            self.booking_date, self.amount, escaped_ref, self.bank_account_id
        )
    }
}

/// Construit une [`DuplicateKey`] depuis un brouillon de transaction.
///
/// Utilisé par `kesh-api` côté nouvel import (pré-INSERT) pour calculer
/// les clés des transactions candidates et les comparer aux clés
/// existantes en base via [`detect_duplicate_lines`].
pub fn dedup_key_from_draft(t: &BankTransactionDraft, bank_account_id: i64) -> DuplicateKey {
    DuplicateKey {
        booking_date: t.booking_date,
        // M4 (Pass 1 review) — `Decimal::normalize()` removes trailing zeros so that
        // 1.50 and 1.5 produce identical Hash + Eq. Without it, sqlx may return DB
        // rows with a different scale than the parsed file, breaking the HashMap match.
        amount: t.amount.amount().normalize(),
        reference_normalized: normalize_reference_fallback(
            t.reference.as_deref(),
            t.end_to_end_id.as_deref(),
            t.transaction_id.as_deref(),
        ),
        bank_account_id,
    }
}

/// Construit une [`DuplicateKey`] depuis des scalars — utilisé par
/// `kesh-api` pour mapper les `BankTransaction` chargés via
/// `kesh-db::repositories::bank_transactions::find_in_dedup_window`
/// sans introduire de dépendance `kesh-core → kesh-db`.
pub fn dedup_key_scalar(
    booking_date: NaiveDate,
    amount: Decimal,
    reference: Option<&str>,
    end_to_end_id: Option<&str>,
    transaction_id: Option<&str>,
    bank_account_id: i64,
) -> DuplicateKey {
    DuplicateKey {
        booking_date,
        // M4 — see dedup_key_from_draft: scale-stable Hash via .normalize().
        amount: amount.normalize(),
        reference_normalized: normalize_reference_fallback(
            reference,
            end_to_end_id,
            transaction_id,
        ),
        bank_account_id,
    }
}

/// `trim().to_lowercase()` sur le premier `Some(s)` non-vide de la
/// chaîne `reference → end_to_end_id → transaction_id`, sinon retourne
/// la chaîne vide. Le cas chaîne vide est conservateur : deux
/// transactions sans aucun identifiant et même date/montant/compte
/// matchent comme doublons (l'utilisateur peut override via
/// `confirmDuplicateLines=import` si c'est un faux positif).
///
/// Un identifiant de bout en bout `NOTPROVIDED` — ce que la norme ISO 20022 fait
/// écrire quand le payeur n'en donne pas — ne désigne aucun paiement : il ne compte
/// pas, et l'identifiant de transaction de la banque le remplace.
fn normalize_reference_fallback(
    reference: Option<&str>,
    end_to_end_id: Option<&str>,
    transaction_id: Option<&str>,
) -> String {
    let raw = reference
        .filter(|s| !s.trim().is_empty())
        .or_else(|| end_to_end_id.filter(|s| !s.trim().is_empty() && !is_not_provided(s)))
        .or_else(|| transaction_id.filter(|s| !s.trim().is_empty()))
        .unwrap_or("");
    raw.trim().to_lowercase()
}

/// Résultat d'une détection de doublon ligne-par-ligne — pointe une
/// transaction du nouvel import (`new_index`) qui matche une
/// transaction existante en base (`existing_transaction_id`).
///
/// Le champ `key` contient la forme texte de [`DuplicateKey`] pour
/// debug et affichage UI.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct DuplicateLine {
    pub new_index: usize,
    pub existing_transaction_id: i64,
    pub key: String,
    /// L'opération est en base avec un autre montant ou un autre découpage, lue par
    /// une version antérieure ; `None` pour un doublon ordinaire.
    pub previous: Option<PreviousReading>,
}

/// Ce qu'une version antérieure a enregistré d'une opération que Kesh lit autrement
/// depuis : le nombre de ses lignes en base, et leur somme.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviousReading {
    pub line_count: usize,
    pub amount: Decimal,
}

/// Largeur de `bank_transactions.reference`, `end_to_end_id`, `transaction_id`
/// et `counterparty_name` : `VARCHAR(255)`, en caractères
/// (`20260504000001_bank_imports.sql`).
const TEXT_COLUMN_CHARS: usize = 255;
/// Largeur de `bank_transactions.counterparty_iban` : `VARCHAR(34)`.
const IBAN_COLUMN_CHARS: usize = 34;
/// Largeur de `bank_transactions.details` : `TEXT`, en octets.
const DETAILS_COLUMN_BYTES: usize = 65_535;

/// Les **sept textes** qu'une ligne porte en base en dehors de sa clé, et qui ne
/// changent plus après l'import (33-2, C-e332-3). Sans `currency` : son calcul a
/// changé depuis les premières versions (e04122dc), une ligne ancienne ne l'égale
/// donc pas forcément.
#[derive(Clone, Debug)]
pub struct LineTexts {
    pub value_date: Option<NaiveDate>,
    pub reference: Option<String>,
    pub end_to_end_id: Option<String>,
    pub transaction_id: Option<String>,
    pub counterparty_iban: Option<String>,
    pub counterparty_name: Option<String>,
    pub details: String,
}

impl LineTexts {
    /// Les textes d'un brouillon, tels qu'il les porte.
    pub fn from_draft(t: &BankTransactionDraft) -> Self {
        Self {
            value_date: t.value_date,
            reference: t.reference.clone(),
            end_to_end_id: t.end_to_end_id.clone(),
            transaction_id: t.transaction_id.clone(),
            counterparty_iban: t.counterparty_iban.clone(),
            counterparty_name: t.counterparty_name.clone(),
            details: t.details.clone(),
        }
    }

    /// Les mêmes textes, coupés à la largeur de leur colonne : ce qu'un serveur sans
    /// mode strict en aurait gardé à l'écriture (33-2, AC-F4).
    fn cut_to_column_width(self) -> Self {
        let cut = |s: Option<String>, chars: usize| s.map(|s| cut_to_chars(s, chars));
        let mut details = self.details;
        details.truncate(details.floor_char_boundary(DETAILS_COLUMN_BYTES));
        Self {
            value_date: self.value_date,
            reference: cut(self.reference, TEXT_COLUMN_CHARS),
            end_to_end_id: cut(self.end_to_end_id, TEXT_COLUMN_CHARS),
            transaction_id: cut(self.transaction_id, TEXT_COLUMN_CHARS),
            counterparty_iban: cut(self.counterparty_iban, IBAN_COLUMN_CHARS),
            counterparty_name: cut(self.counterparty_name, TEXT_COLUMN_CHARS),
            details,
        }
    }
}

impl LineTexts {
    /// Les recherches par identifiants qui trouvent cette ligne.
    fn identifier_patterns(&self) -> [(Sought<'_>, Sought<'_>); 3] {
        let e2e = Sought::Is(self.end_to_end());
        let bank = Sought::Is(given(&self.transaction_id));
        [(e2e, bank), (e2e, Sought::Any), (Sought::Any, bank)]
    }

    /// L'identifiant que le payeur a donné.
    fn end_to_end(&self) -> Option<&str> {
        given(&self.end_to_end_id).filter(|s| !is_not_provided(s))
    }

    /// Le payeur n'a pas donné d'identifiant, et aucune référence ne le remplace.
    fn is_not_provided(&self) -> bool {
        self.reference
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
            && self.end_to_end_id.as_deref().is_some_and(is_not_provided)
    }

    /// Les textes d'une ligne `NOTPROVIDED`, sans la référence de la banque.
    fn without_bank_reference(&self) -> Option<Self> {
        self.is_not_provided().then(|| Self {
            transaction_id: None,
            ..self.clone()
        })
    }
}

/// Un texte qui n'est pas vide, sans ses blancs extérieurs.
fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

/// `NOTPROVIDED`, ce que la norme ISO 20022 fait écrire à la place d'un identifiant que
/// le payeur n'a pas donné.
fn is_not_provided(end_to_end_id: &str) -> bool {
    end_to_end_id.trim().eq_ignore_ascii_case("NOTPROVIDED")
}

/// Les `chars` premiers caractères de `s`.
fn cut_to_chars(mut s: String, chars: usize) -> String {
    if let Some((end, _)) = s.char_indices().nth(chars) {
        s.truncate(end);
    }
    s
}

/// Égalité stricte des sept textes. **Écrite à la main**, par destructuration
/// exhaustive : un champ ajouté à [`LineTexts`] ne compile pas sans être nommé ici.
impl PartialEq for LineTexts {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            value_date,
            reference,
            end_to_end_id,
            transaction_id,
            counterparty_iban,
            counterparty_name,
            details,
        } = self;
        *value_date == other.value_date
            && *reference == other.reference
            && *end_to_end_id == other.end_to_end_id
            && *transaction_id == other.transaction_id
            && *counterparty_iban == other.counterparty_iban
            && *counterparty_name == other.counterparty_name
            && *details == other.details
    }
}

impl Eq for LineTexts {}

/// Les mêmes sept textes que l'égalité.
impl std::hash::Hash for LineTexts {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let Self {
            value_date,
            reference,
            end_to_end_id,
            transaction_id,
            counterparty_iban,
            counterparty_name,
            details,
        } = self;
        value_date.hash(state);
        for text in [
            reference,
            end_to_end_id,
            transaction_id,
            counterparty_iban,
            counterparty_name,
        ] {
            text.hash(state);
        }
        details.hash(state);
    }
}

/// Ce que la lecture de la 0.17.3 donnait d'une ligne dont la clé a changé depuis
/// (#819, 33-2) : ses textes coupés à la largeur de leur colonne, et la clé qui en
/// dérive, ce qui les rend comparables à une ligne stockée quel que soit le `sql_mode`
/// du serveur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacyLine {
    key: DuplicateKey,
    texts: LineTexts,
}

impl LegacyLine {
    /// La ligne que porte le brouillon d'une lecture héritée. La coupe se fait ici, une
    /// seule fois : l'égalité de [`LineTexts`] reste stricte. La clé se calcule **après**
    /// la coupe : une clé stockée dérive d'un identifiant déjà coupé (revue P1, E-3). Le
    /// montant s'arrondit au centime, comme la base l'a fait (`DECIMAL(18,2)`, demi au
    /// plus loin de zéro) : un montant d'origine peut avoir trois décimales.
    pub fn from_draft(t: &BankTransactionDraft, bank_account_id: i64) -> Self {
        let texts = LineTexts::from_draft(t).cut_to_column_width();
        let key = dedup_key_scalar(
            t.booking_date,
            round_for_display(t.amount.amount()),
            texts.reference.as_deref(),
            texts.end_to_end_id.as_deref(),
            texts.transaction_id.as_deref(),
            bank_account_id,
        );
        Self { key, texts }
    }

    /// La clé de doublon que la ligne porte en base si la 0.17.3 l'a importée.
    pub fn key(&self) -> &DuplicateKey {
        &self.key
    }
}

/// Une ligne qui ressemble à une ligne existante sans qu'on puisse dire si c'est la
/// même : ni doublon ni silence. Elle s'importe, et l'aperçu la signale. Sept cas :
///
/// - son alias égale la clé d'une ligne existante, **sans** en porter les textes
///   (33-2, C-e332-4) ;
/// - la 0.33.0 ou la 0.17.3 en aurait enregistré une ligne dont la clé, mais non les
///   textes, est celle d'une ligne existante, et cette clé n'a pas de référence sûre ;
/// - c'est un groupe, dont la base ne porte qu'une partie des lignes de la 0.33.0 ;
/// - sa clé est celle d'une ligne existante qu'une autre ligne neuve a déjà prise : le
///   relevé en porte plus que la base ;
/// - elle est `NOTPROVIDED`, et égale une ligne existante en tout sauf la référence de
///   la banque, à son montant d'aujourd'hui ou d'origine ;
/// - c'est un groupe réduit à son total ([`GroupLabel`]), et seule sa clé est celle d'une
///   ligne existante ;
/// - la 0.33.0 en aurait enregistré une ligne de même clé qu'une ligne existante, mais
///   l'opération va dans l'autre sens (une extourne), ou l'identifiant de bout en bout ou
///   la référence de la banque diffère.
///
/// Sauf pour l'alias et la clé d'aujourd'hui, seule compte une ligne existante encore
/// **libre** : de deux opérations égales à l'ancien montant, pour une seule en base, la
/// seconde est neuve et ne se signale pas.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UncertainLegacyLine {
    pub new_index: usize,
    /// Le plus petit `id` des lignes existantes de cette clé.
    pub existing_transaction_id: i64,
}

/// Une ligne neuve qui est un groupe de paiements réduit à son total : ses champs ne
/// portent plus les références de ses détails, seul son libellé les cite. L'égalité de
/// clé, faite d'une date, d'un montant et au mieux d'une référence de l'écriture, n'y
/// prouve donc rien : deux lots de même total, le même jour, l'ont aussi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupLabel {
    /// Le libellé cite tous les détails.
    Whole,
    /// Il ne les cite pas tous : deux groupes différents peuvent avoir le même.
    Cut,
}

/// Le résultat de [`detect_already_imported_lines`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DuplicateLines {
    pub duplicates: Vec<DuplicateLine>,
    pub uncertain: Vec<UncertainLegacyLine>,
}

/// Détecte les doublons ligne-par-ligne entre un nouvel import et les
/// transactions existantes (Story 8-3 FR43 partie 2).
///
/// Compare en `O(N + M)` via un index par [`DuplicateKey`]
/// construit sur les transactions existantes. Pour chaque transaction
/// nouvelle, retourne un [`DuplicateLine`] si la clé matche.
///
/// Le caller (`kesh-api`) construit `existing_keys` via :
/// ```ignore
/// existing.iter().map(|t| (t.id, dedup_key_scalar(
///     t.booking_date, t.amount,
///     t.reference.as_deref(), t.end_to_end_id.as_deref(),
///     t.transaction_id.as_deref(), t.bank_account_id))).collect()
/// ```
///
/// **Hors-scope helper** : la fenêtre `period_from..period_to` est
/// filtrée en amont par
/// `kesh-db::repositories::bank_transactions::find_in_dedup_window`.
/// Le helper n'applique aucun filtrage de date supplémentaire — si un
/// caller passe des keys hors-fenêtre, les matchs sont retournés.
///
/// Sert la saisie d'un relevé à la main, où l'avertissement n'écarte aucune ligne :
/// une ligne existante y signale **toutes** les lignes neuves de sa clé. L'import d'un
/// fichier passe par [`detect_already_imported_lines`], qui les compte.
///
/// **Hors-scope helper** : doublons intra-import (`new vs new`) non
/// détectés en v0.1. Cf. Limitations connues v0.1 L15.
pub fn detect_duplicate_lines(
    new: &[BankTransactionDraft],
    bank_account_id: i64,
    existing_keys: &[(i64, DuplicateKey)],
) -> Vec<DuplicateLine> {
    let mut smallest: HashMap<&DuplicateKey, i64> = HashMap::with_capacity(existing_keys.len());
    for (id, key) in existing_keys {
        let kept = smallest.entry(key).or_insert(*id);
        *kept = (*kept).min(*id);
    }
    new.iter()
        .enumerate()
        .filter_map(|(new_index, tx)| {
            let key = dedup_key_from_draft(tx, bank_account_id);
            let existing_transaction_id = *smallest.get(&key)?;
            Some(DuplicateLine {
                new_index,
                existing_transaction_id,
                key: key.to_string(),
                previous: None,
            })
        })
        .collect()
}

/// Les lignes d'un fichier qui sont déjà en base. **Une ligne existante n'écarte
/// qu'une ligne neuve** : deux paiements égaux dans le fichier pour un seul en base, le
/// second est neuf.
///
/// `aliases` et `former`, alignés par index sur `new` (plus courts, ou vides en CSV,
/// ils valent « rien » pour les lignes restantes) :
///
/// - `aliases` : ce que la 0.17.3 lisait d'une ligne dont la référence a changé
///   (0.17.4, #819 ; 33-2, #915) : elle ne gardait de `REF &amp; Co` que son dernier
///   morceau ;
/// - `former` : les lignes que la 0.33.0 enregistrait, une ou plusieurs lectures
///   possibles par ligne neuve, chacune de une ou plusieurs lignes (un groupe) ;
/// - `groups` : les lignes neuves qui sont un groupe réduit à son total. Si ce fichier
///   même est déjà importé, [`GroupLabel::Whole`] : il donne les mêmes libellés.
///
/// Les égalités de textes passent toutes avant les égalités de clé seule : une ligne
/// existante va d'abord à celle dont elle porte les textes. Chaque étape parcourt tout
/// le fichier et ne prend que des lignes existantes encore libres ; à égalité, le plus
/// petit `id` :
///
/// 1. même clé et mêmes sept textes ([`LineTexts`]), lus aujourd'hui ou autrefois ;
/// 2. même clé d'alias et mêmes textes ;
/// 3. les lignes de `former`, même clé et mêmes textes ;
/// 4. même clé, quels que soient les textes (« le libellé n'en fait pas partie ») ;
/// 5. les lignes de `former`, même clé seule : seulement la lecture du texte entier, et
///    si la clé porte une référence. La référence tronquée de la 0.17.3, ou aucune,
///    ne prouve rien (33-2, #915).
///
/// Aux étapes 3 et 5, le montant ou le découpage diffère : doublon, avec
/// [`DuplicateLine::previous`]. Un groupe n'y est reconnu que si **toutes** ses lignes
/// sont retrouvées ; sinon elles redeviennent libres, et il est incertain.
///
/// Ces deux étapes ne reconnaissent pas une opération dont le **signe** a changé, celui
/// de la somme de ses lignes ([`same_sign`]) : une
/// extourne garde à son détail le sens du paiement qu'elle annule, et se lisait donc
/// comme lui. À l'étape 5, une référence de la banque ou un identifiant de bout en bout
/// différent suffit aussi à séparer deux opérations. Elles sont alors incertaines.
///
/// Un groupe réduit à son total ([`GroupLabel`]) ne se reconnaît jamais à sa seule clé.
/// Il lui faut, à l'étape 1, ses textes d'aujourd'hui, et la référence que la banque
/// donne à l'écriture si son libellé ne les cite pas tous ; l'étape 4 ne le concerne pas ; à
/// l'étape 5, chacune de ses anciennes lignes doit partager avec celle de la base un
/// identifiant de bout en bout ou une référence de la banque.
///
/// Ce qui reste est neuf, ou incertain ([`UncertainLegacyLine`]). [`DuplicateLine::key`]
/// porte la clé qui a égalé. **Limite (AC-F5)** : une ligne neuve dont les sept textes,
/// lus à l'ancienne, égalent ceux d'une ligne existante reste un doublon.
pub fn detect_already_imported_lines(
    new: &[BankTransactionDraft],
    bank_account_id: i64,
    existing: &[(i64, DuplicateKey, LineTexts)],
    aliases: &[Option<LegacyLine>],
    former: &[Vec<Vec<LegacyLine>>],
    groups: &[Option<GroupLabel>],
) -> DuplicateLines {
    let mut rows = ExistingRows::new(existing);
    let lines: Vec<(DuplicateKey, LineTexts)> = new
        .iter()
        .map(|t| {
            (
                dedup_key_from_draft(t, bank_account_id),
                LineTexts::from_draft(t).cut_to_column_width(),
            )
        })
        .collect();
    let alias_of = |i: usize| aliases.get(i).and_then(Option::as_ref);
    let former_of = |i: usize| former.get(i).map_or(&[][..], Vec::as_slice);
    let group_of = |i: usize| groups.get(i).copied().flatten();
    // Les textes de la ligne, lus aujourd'hui, puis selon les versions antérieures.
    let all_texts = |i: usize| {
        let past = former_of(i).iter().flatten().chain(alias_of(i));
        std::iter::once(&lines[i].1).chain(past.map(|l| &l.texts))
    };
    // Par ligne neuve, la ligne existante qui l'écarte.
    let mut found: Vec<Option<usize>> = (0..new.len())
        .map(|i| {
            let (key, texts) = &lines[i];
            match group_of(i) {
                None => all_texts(i).find_map(|t| rows.take_equal(key, t)),
                Some(GroupLabel::Cut) if given(&texts.transaction_id).is_none() => None,
                Some(_) => rows.take_equal(key, texts),
            }
        })
        .collect();
    for (i, row) in found.iter_mut().enumerate() {
        if row.is_none()
            && let Some(alias) = alias_of(i)
        {
            *row = rows.take_equal(&alias.key, &alias.texts);
        }
    }
    let mut former_rows: Vec<FormerRows> = Vec::with_capacity(new.len());
    for (i, row) in found.iter_mut().enumerate() {
        let (key, readings) = (&lines[i].0, former_of(i));
        let ordinary = group_of(i).is_none().then_some(key);
        let mut claim = FormerRows::default();
        for (n, reading) in readings.iter().enumerate() {
            if !same_sign(reading, key) {
                continue;
            }
            let mut tried = FormerRows::start(n, reading, ordinary, *row, existing);
            tried.complete(reading, &mut rows, |rows, l| {
                rows.take_equal(&l.key, &l.texts)
            });
            if tried.is_whole() {
                claim = tried;
                break;
            }
            // Une partie seulement : elle ne sert qu'à dire ce que la base porte d'une
            // opération déjà reconnue, par la lecture qui en retrouve le plus.
            rows.release(&tried.taken);
            if row.is_some() && tried.count() > claim.count() {
                claim = tried;
            }
        }
        rows.retake(&claim.taken);
        *row = row.or(claim.first());
        former_rows.push(claim);
    }
    for (i, row) in found.iter_mut().enumerate() {
        if row.is_none() && group_of(i).is_none() {
            *row = rows.take_key(&lines[i].0);
        }
    }
    for (i, row) in found.iter_mut().enumerate() {
        let (key, claim) = (&lines[i].0, &mut former_rows[i]);
        let Some(reading) = former_of(i).first().filter(|r| same_sign(r, key)) else {
            continue;
        };
        let ordinary = group_of(i).is_none().then_some(key);
        if claim.rows.is_empty() {
            *claim = FormerRows::start(0, reading, ordinary, *row, existing);
        } else if claim.reading != 0 {
            continue;
        }
        claim.complete(reading, &mut rows, |rows, l| {
            let sure = !l.key.reference_normalized.is_empty();
            let equal = rows.take_equal(&l.key, &l.texts);
            let shared = ordinary.is_none();
            let compatible =
                |rows: &mut ExistingRows| rows.take_compatible(&l.key, &l.texts, shared);
            equal.or_else(|| sure.then(|| compatible(rows)).flatten())
        });
        if row.is_none() && !claim.is_whole() {
            rows.release(&claim.taken);
            *claim = FormerRows::default();
        }
        *row = row.or(claim.first());
    }

    let mut result = DuplicateLines::default();
    for (new_index, (key, texts)) in lines.iter().enumerate() {
        if let Some(row) = found[new_index] {
            result.duplicates.push(DuplicateLine {
                new_index,
                existing_transaction_id: existing[row].0,
                key: existing[row].1.to_string(),
                previous: former_rows[new_index].previous(key, existing),
            });
            continue;
        }
        let row = rows
            .first(key)
            .or_else(|| rows.first(&alias_of(new_index)?.key))
            .or_else(|| {
                let mut past = former_of(new_index).iter().flatten();
                past.find_map(|l| rows.first_free(&l.key))
            })
            .or_else(|| rows.same_but_bank_reference(key, texts))
            .or_else(|| {
                // À l'ancien montant, qui peut différer de celui d'aujourd'hui.
                let past = former_of(new_index).iter().flatten();
                past.chain(alias_of(new_index))
                    .find_map(|l| rows.same_but_bank_reference(&l.key, &l.texts))
            });
        if let Some(row) = row {
            result.uncertain.push(UncertainLegacyLine {
                new_index,
                existing_transaction_id: existing[row].0,
            });
        }
    }
    result
}

/// Une lecture ancienne va-t-elle dans le sens de la ligne d'aujourd'hui ? C'est sa somme
/// qui le dit : un règlement net peut contenir un remboursement. Si elle est nulle, ou
/// trop grande pour se calculer, chaque ligne doit y aller. Un montant nul n'a pas de
/// sens.
fn same_sign(reading: &[LegacyLine], key: &DuplicateKey) -> bool {
    let now = key.amount;
    let against = |then: Decimal| {
        !then.is_zero() && !now.is_zero() && then.is_sign_negative() != now.is_sign_negative()
    };
    let mut amounts = reading.iter().map(|l| l.key.amount);
    match amounts.try_fold(Decimal::ZERO, |sum, a| sum.checked_add(a)) {
        Some(sum) if !sum.is_zero() => !against(sum),
        _ => !reading.iter().any(|l| against(l.key.amount)),
    }
}

/// Les lignes existantes qu'une lecture ancienne ([`detect_already_imported_lines`],
/// `former`) reconnaît, une place par ligne de cette lecture.
#[derive(Default)]
struct FormerRows {
    /// Le rang de la lecture : 0 pour le texte entier, 1 pour celle de la 0.17.3.
    reading: usize,
    rows: Vec<Option<usize>>,
    /// Les lignes que cette lecture a prises elle-même, dans l'ordre des prises.
    taken: Vec<usize>,
}

impl FormerRows {
    /// Commence une lecture. `found`, la ligne existante déjà prise, y compte pour la
    /// ligne de même clé. Rien à chercher, donc aucune place, si la lecture n'a qu'une
    /// ligne et que celle-ci est celle d'aujourd'hui (`key`, `None` pour un groupe) ou
    /// que l'opération est déjà reconnue.
    fn start(
        reading: usize,
        lines: &[LegacyLine],
        key: Option<&DuplicateKey>,
        found: Option<usize>,
        existing: &[(i64, DuplicateKey, LineTexts)],
    ) -> Self {
        let mut rows = vec![None; lines.len()];
        if let [line] = lines
            && (found.is_some() || Some(&line.key) == key)
        {
            rows.clear();
        }
        if let Some(row) = found
            && let Some(i) = lines.iter().position(|l| l.key == existing[row].1)
            && let Some(place) = rows.get_mut(i)
        {
            *place = Some(row);
        }
        let taken = Vec::new();
        Self {
            reading,
            rows,
            taken,
        }
    }

    /// Cherche les places vides.
    fn complete(
        &mut self,
        lines: &[LegacyLine],
        existing: &mut ExistingRows<'_>,
        take: impl Fn(&mut ExistingRows<'_>, &LegacyLine) -> Option<usize>,
    ) {
        for (place, line) in self.rows.iter_mut().zip(lines) {
            if place.is_none() {
                *place = take(existing, line);
                self.taken.extend(*place);
            }
        }
    }

    fn count(&self) -> usize {
        self.rows.iter().flatten().count()
    }

    /// Toutes les lignes de la lecture sont retrouvées : seule preuve, pour un groupe,
    /// que la base porte l'opération.
    fn is_whole(&self) -> bool {
        !self.rows.is_empty() && self.count() == self.rows.len()
    }

    fn first(&self) -> Option<usize> {
        self.rows.iter().flatten().copied().next()
    }

    /// Ce que la base porte de l'opération ; rien si c'est une seule ligne, au montant
    /// d'aujourd'hui : un doublon ordinaire.
    fn previous(
        &self,
        key: &DuplicateKey,
        existing: &[(i64, DuplicateKey, LineTexts)],
    ) -> Option<PreviousReading> {
        let taken: Vec<&DuplicateKey> = self
            .rows
            .iter()
            .flatten()
            .map(|&r| &existing[r].1)
            .collect();
        if taken.is_empty() || matches!(&taken[..], [k] if k.amount == key.amount) {
            return None;
        }
        let mut amount: Decimal = taken.iter().map(|k| k.amount).sum();
        if amount.scale() < 2 {
            amount.rescale(2);
        }
        Some(PreviousReading {
            line_count: taken.len(),
            amount,
        })
    }
}

/// Les lignes existantes, désignées par leur rang, et celles qu'une ligne neuve a déjà
/// prises. L'ordre de lecture ne compte pas : les files se trient ici.
struct ExistingRows<'a> {
    existing: &'a [(i64, DuplicateKey, LineTexts)],
    /// Le plus petit `id` de chaque clé, libre ou pris.
    first: HashMap<&'a DuplicateKey, usize>,
    /// Les files de lignes, par `id` croissant ; les cartes ci-dessous les désignent
    /// par leur rang.
    queues: Vec<VecDeque<usize>>,
    by_key: HashMap<&'a DuplicateKey, usize>,
    by_texts: HashMap<(&'a DuplicateKey, &'a LineTexts), usize>,
    /// Par clé, identifiant de bout en bout et référence de la banque.
    by_identifiers: HashMap<(&'a DuplicateKey, Sought<'a>, Sought<'a>), usize>,
    /// Les lignes `NOTPROVIDED`, par date, montant et textes sans la référence de la
    /// banque.
    not_provided: HashMap<(NaiveDate, Decimal, LineTexts), usize>,
    taken: Vec<bool>,
}

impl<'a> ExistingRows<'a> {
    fn new(existing: &'a [(i64, DuplicateKey, LineTexts)]) -> Self {
        let mut rows = Self {
            existing,
            first: HashMap::new(),
            queues: Vec::new(),
            by_key: HashMap::new(),
            by_texts: HashMap::new(),
            by_identifiers: HashMap::new(),
            not_provided: HashMap::new(),
            taken: vec![false; existing.len()],
        };
        let mut order: Vec<usize> = (0..existing.len()).collect();
        order.sort_by_key(|&i| existing[i].0);
        for i in order {
            let (_, key, texts) = &existing[i];
            rows.first.entry(key).or_insert(i);
            enqueue(&mut rows.queues, rows.by_key.entry(key), i);
            enqueue(&mut rows.queues, rows.by_texts.entry((key, texts)), i);
            for (e2e, bank) in texts.identifier_patterns() {
                let entry = rows.by_identifiers.entry((key, e2e, bank));
                enqueue(&mut rows.queues, entry, i);
            }
            if let Some(texts) = texts.without_bank_reference() {
                let same_day = (key.booking_date, key.amount, texts);
                enqueue(&mut rows.queues, rows.not_provided.entry(same_day), i);
            }
        }
        rows
    }

    /// La première ligne libre d'une file, dont les lignes prises sortent.
    fn free(&mut self, queue: usize) -> Option<usize> {
        let queue = &mut self.queues[queue];
        while queue.front().is_some_and(|&row| self.taken[row]) {
            queue.pop_front();
        }
        queue.front().copied()
    }

    fn take(&mut self, queue: usize) -> Option<usize> {
        let row = self.free(queue)?;
        self.taken[row] = true;
        Some(row)
    }

    /// Rend des lignes prises, quel que soit l'ordre des prises. Du plus grand `id` au
    /// plus petit, pour qu'une ligne sortie de sa file y revienne à sa place.
    fn release(&mut self, taken: &[usize]) {
        let mut taken = taken.to_vec();
        taken.sort_by_key(|&row| std::cmp::Reverse(self.existing[row].0));
        for row in taken {
            self.taken[row] = false;
            let (id, key, texts) = &self.existing[row];
            let mut queues = vec![self.by_key[key], self.by_texts[&(key, texts)]];
            for (e2e, bank) in texts.identifier_patterns() {
                queues.push(self.by_identifiers[&(key, e2e, bank)]);
            }
            if let Some(texts) = texts.without_bank_reference() {
                queues.push(self.not_provided[&(key.booking_date, key.amount, texts)]);
            }
            for queue in queues {
                let queue = &mut self.queues[queue];
                if queue
                    .front()
                    .is_none_or(|&next| self.existing[next].0 > *id)
                {
                    queue.push_front(row);
                }
            }
        }
    }

    /// Reprend des lignes rendues.
    fn retake(&mut self, rows: &[usize]) {
        for &row in rows {
            self.taken[row] = true;
        }
    }

    /// Prend la première ligne libre de cette clé et de ces textes.
    fn take_equal(&mut self, key: &DuplicateKey, texts: &LineTexts) -> Option<usize> {
        let queue = *self.by_texts.get(&(key, texts))?;
        self.take(queue)
    }

    /// Prend la première ligne libre de cette clé.
    fn take_key(&mut self, key: &DuplicateKey) -> Option<usize> {
        let queue = *self.by_key.get(key)?;
        self.take(queue)
    }

    /// Prend une ligne libre de cette clé, dont l'identifiant de bout en bout et la
    /// référence de la banque, s'ils sont donnés des deux côtés, sont ceux de `texts`. Un
    /// identifiant commun passe d'abord ; `shared` en exige un.
    fn take_compatible(
        &mut self,
        key: &DuplicateKey,
        texts: &LineTexts,
        shared: bool,
    ) -> Option<usize> {
        use Sought::{Any, Is};
        let none = Is(None);
        let (e2e, bank) = (texts.end_to_end(), given(&texts.transaction_id));
        let (common, other) = match (e2e.is_some(), bank.is_some()) {
            (true, true) => (
                vec![(Is(e2e), Is(bank)), (Is(e2e), none), (none, Is(bank))],
                (none, none),
            ),
            (true, false) => (vec![(Is(e2e), Any)], (none, Any)),
            (false, true) => (vec![(Any, Is(bank))], (Any, none)),
            (false, false) => (vec![], (Any, Any)),
        };
        let other = (!shared).then_some(other);
        common.into_iter().chain(other).find_map(|(e2e, bank)| {
            let queue = match (e2e, bank) {
                (Any, Any) => *self.by_key.get(key)?,
                _ => *self.by_identifiers.get(&(key, e2e, bank))?,
            };
            self.take(queue)
        })
    }

    /// La première ligne de cette clé, libre ou prise.
    fn first(&self, key: &DuplicateKey) -> Option<usize> {
        self.first.get(key).copied()
    }

    fn first_free(&mut self, key: &DuplicateKey) -> Option<usize> {
        let queue = *self.by_key.get(key)?;
        self.free(queue)
    }

    /// La première ligne libre `NOTPROVIDED`, du jour et du montant de `key`, égale à
    /// `texts` en tout sauf la référence de la banque.
    fn same_but_bank_reference(&mut self, key: &DuplicateKey, texts: &LineTexts) -> Option<usize> {
        let texts = texts.without_bank_reference()?;
        let same_day = (key.booking_date, key.amount, texts);
        let queue = *self.not_provided.get(&same_day)?;
        self.free(queue)
    }
}

/// Un identifiant cherché : n'importe lequel, ou celui-ci, `None` s'il n'est pas donné.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Sought<'a> {
    Any,
    Is(Option<&'a str>),
}

/// Ajoute une ligne à la file de `entry`, créée au besoin.
fn enqueue<K>(queues: &mut Vec<VecDeque<usize>>, entry: Entry<'_, K, usize>, row: usize) {
    let queue = *entry.or_insert_with(|| {
        queues.push(VecDeque::new());
        queues.len() - 1
    });
    queues[queue].push_back(row);
}

/// Vérifie que la devise du relevé importé est supportée par le
/// périmètre de cette version (CHF uniquement).
///
/// Le rejet vit côté `kesh-core` plutôt que côté `kesh-import` pour
/// conserver le parseur agnostique du périmètre fonctionnel (un autre
/// produit consommant `kesh-import` pourrait accepter EUR ou USD).
///
/// # Erreurs
///
/// Retourne [`CoreError::BankImportUnsupportedCurrency`] avec le code
/// devise rencontré pour toute devise autre que `"CHF"` : celle du relevé, ou celle
/// d'une écriture d'un CAMT.053, dont le montant n'est alors pas celui du compte. Un
/// code qui n'est pas de trois lettres ne désigne aucune devise et ne refuse rien, non
/// plus qu'une écriture de 0.00.
pub fn validate_currency_supported_v0_1(stmt: &ImportedStatement) -> Result<(), CoreError> {
    if stmt.currency != "CHF" {
        return Err(CoreError::BankImportUnsupportedCurrency(
            stmt.currency.clone(),
        ));
    }
    let foreign = |c: &str| {
        c.len() == 3
            && c.bytes().all(|b| b.is_ascii_alphabetic())
            && !c.eq_ignore_ascii_case(&stmt.currency)
    };
    if matches!(stmt.source_format, SourceFormat::Camt053 { .. })
        && let Some(t) = stmt
            .transactions
            .iter()
            .find(|t| !t.amount.is_zero() && foreign(&t.currency))
    {
        return Err(CoreError::BankImportUnsupportedCurrency(t.currency.clone()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn fixture() -> ImportedTransaction {
        ImportedTransaction {
            booking_date: NaiveDate::from_ymd_opt(2026, 5, 2).unwrap(),
            value_date: Some(NaiveDate::from_ymd_opt(2026, 5, 3).unwrap()),
            amount: dec!(1234.56),
            currency: "CHF".to_string(),
            reference: Some("RF18539007547034".to_string()),
            details: "Loyer mai 2026".to_string(),
            end_to_end_id: None,
            transaction_id: Some("BANK-TX-42".to_string()),
            counterparty_iban: Some("CH9300762011623852957".to_string()),
            counterparty_name: Some("Acme SA".to_string()),
        }
    }

    #[test]
    fn from_owned_imported_transaction() {
        let tx = fixture();
        let draft: BankTransactionDraft = tx.into();
        assert_eq!(
            draft.booking_date,
            NaiveDate::from_ymd_opt(2026, 5, 2).unwrap()
        );
        assert_eq!(draft.amount, Money::new(dec!(1234.56)));
        assert_eq!(draft.currency, "CHF");
        assert_eq!(draft.reference.as_deref(), Some("RF18539007547034"));
        assert_eq!(draft.transaction_id.as_deref(), Some("BANK-TX-42"));
    }

    #[test]
    fn from_borrowed_imported_transaction_does_not_consume() {
        let tx = fixture();
        let draft: BankTransactionDraft = (&tx).into();
        // tx still usable after the conversion.
        assert_eq!(tx.amount, dec!(1234.56));
        assert_eq!(draft.amount, Money::new(dec!(1234.56)));
    }

    #[test]
    fn negative_amount_preserved_as_signed_money() {
        let tx = ImportedTransaction {
            amount: dec!(-50.00),
            ..fixture()
        };
        let draft: BankTransactionDraft = tx.into();
        assert!(draft.amount.is_negative());
        assert_eq!(draft.amount, Money::new(dec!(-50.00)));
    }

    #[test]
    fn missing_optional_fields_propagate_as_none() {
        let tx = ImportedTransaction {
            value_date: None,
            reference: None,
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: None,
            ..fixture()
        };
        let draft: BankTransactionDraft = tx.into();
        assert!(draft.value_date.is_none());
        assert!(draft.reference.is_none());
        assert!(draft.end_to_end_id.is_none());
        assert!(draft.transaction_id.is_none());
        assert!(draft.counterparty_iban.is_none());
        assert!(draft.counterparty_name.is_none());
    }

    fn statement_fixture(opening: Option<Decimal>, closing: Option<Decimal>) -> ImportedStatement {
        ImportedStatement {
            statement_id: Some("STMT-TEST".into()),
            set_aside: Default::default(),
            account_iban: "CH4431999123000889012".into(),
            currency: "CHF".into(),
            opening_balance: opening,
            closing_balance: closing,
            period_from: NaiveDate::from_ymd_opt(2026, 5, 1).unwrap(),
            period_to: NaiveDate::from_ymd_opt(2026, 5, 31).unwrap(),
            transactions: vec![ImportedTransaction {
                amount: dec!(100.00),
                ..fixture()
            }],
            source_format: SourceFormat::Camt053 {
                version: "001.04".into(),
            },
            unread_fee_columns: Vec::new(),
            all_fees_negative: false,
            unread_state_columns: Vec::new(),
        }
    }

    #[test]
    fn validate_balance_passes_when_within_tolerance() {
        // Test du chemin Ok pour deux valeurs de diff sous la borne :
        //   - diff = 0    (cas idéal : opening + Σ = closing)
        //   - diff = 0.005 (sous tolérance, pas à la borne)
        //
        // **Note review code Pass 2 finding F17** : ce test seul est
        // vacuux (une impl `Ok(())` constante le passerait). Il faut
        // le lire en paire avec :
        //   - `validate_balance_passes_at_exactly_one_cent` (borne =)
        //   - `validate_balance_fails_just_above_one_cent` (borne +ε)
        //   - `validate_balance_fails_when_diff_exceeds_one_cent` (loin)
        // Ensemble, ces 4 tests verrouillent la sémantique `> 0.01`
        // strict avec la borne incluse.

        // opening 1000.00 + Σ 100.00 = closing 1100.00 → diff 0
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.00)));
        validate_balance(&stmt).expect("balance check passes");

        // diff = 0.005 < 0.01 tolerance
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.005)));
        validate_balance(&stmt).expect("balance check passes within tolerance");
    }

    #[test]
    fn validate_balance_fails_when_diff_exceeds_one_cent() {
        // opening 1000 + 100 = 1100, but closing = 1500 → diff 400
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1500.00)));
        let err = validate_balance(&stmt).expect_err("balance check fails");
        match err {
            CoreError::BankImportBalanceMismatch {
                opening,
                closing,
                sum,
                diff,
            } => {
                assert_eq!(opening, Money::new(dec!(1000.00)));
                assert_eq!(closing, Money::new(dec!(1500.00)));
                assert_eq!(sum, Money::new(dec!(100.00)));
                assert_eq!(diff, Money::new(dec!(400.00)));
            }
            other => panic!("attendu BankImportBalanceMismatch, obtenu {other:?}"),
        }
    }

    /// Un total hors de portée du calcul : un refus nommé.
    #[test]
    fn un_total_hors_plage_se_refuse_par_son_nom() {
        let mut stmt = statement_fixture(Some(Decimal::ONE), Some(Decimal::ONE));
        let t = ImportedTransaction {
            amount: Decimal::MAX,
            ..fixture()
        };
        stmt.transactions = vec![t.clone(), t];
        let err = validate_balance(&stmt).unwrap_err();
        assert_eq!(err.error_code(), "BANK_IMPORT_AMOUNT_OUT_OF_RANGE");
        stmt.transactions.clear();
        stmt.closing_balance = Some(Decimal::MIN);
        stmt.opening_balance = Some(Decimal::MAX);
        assert!(validate_balance(&stmt).is_err());
    }

    #[test]
    fn validate_balance_skipped_when_balances_missing() {
        // opening absent → skip
        let stmt = statement_fixture(None, Some(dec!(1100.00)));
        validate_balance(&stmt).expect("skip silencieux si opening absent");

        // closing absent → skip
        let stmt = statement_fixture(Some(dec!(1000.00)), None);
        validate_balance(&stmt).expect("skip silencieux si closing absent");

        // les deux absents → skip
        let stmt = statement_fixture(None, None);
        validate_balance(&stmt).expect("skip silencieux si les deux absents");
    }

    #[test]
    fn validate_balance_passes_at_exactly_one_cent() {
        // Régression review code Pass 1 finding F10 : la borne `> 0.01`
        // (strict) accepte un écart **exactement** égal à 0.01. Ce test
        // verrouille la sémantique inclusive de la tolérance contre une
        // régression `>` → `>=`.
        // opening 1000 + Σ 100 = 1100, closing = 1100.01 → diff = 0.01
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.01)));
        validate_balance(&stmt)
            .expect("écart de 0.01 exactement doit passer (tolérance inclusive)");
    }

    #[test]
    fn validate_balance_fails_just_above_one_cent() {
        // Régression review code Pass 1 finding F10 : juste au-dessus
        // de 0.01 (0.011) doit échouer. Verrouille la sémantique
        // contre une régression `>` → `<`.
        // opening 1000 + Σ 100 = 1100, closing = 1100.011 → diff = 0.011
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.011)));
        let err = validate_balance(&stmt).expect_err("écart de 0.011 doit échouer");
        match err {
            CoreError::BankImportBalanceMismatch { diff, .. } => {
                assert_eq!(diff, Money::new(dec!(0.011)));
            }
            other => panic!("attendu BankImportBalanceMismatch, obtenu {other:?}"),
        }
    }

    #[test]
    fn validate_balance_handles_signed_mix_correctly() {
        // Régression review code Pass 2 finding F19 : verrouille la
        // somme signée des transactions (CRDT positif + DBIT négatif).
        // Sans ça, un bug de `sum_transactions` qui sommerait des
        // valeurs absolues au lieu des valeurs signées resterait
        // invisible — tous les autres tests utilisent uniquement
        // amount = +100.
        // opening 1000 + (+200) + (-50) + (+30) = 1180 = closing 1180 → diff 0
        let mut stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1180.00)));
        stmt.transactions = vec![
            ImportedTransaction {
                amount: dec!(200.00),
                ..fixture()
            },
            ImportedTransaction {
                amount: dec!(-50.00),
                ..fixture()
            },
            ImportedTransaction {
                amount: dec!(30.00),
                ..fixture()
            },
        ];
        validate_balance(&stmt)
            .expect("somme signée 200 + (-50) + 30 = 180 doit aligner avec 1000 → 1180");
    }

    #[test]
    fn validate_balance_detects_balance_mismatch_fixture() {
        // Régression review code Pass 2 finding F16 (verdict NO-GO
        // conditionnel Auditor) : la fixture `v04_balance_mismatch.xml`
        // était orpheline — aucun test d'intégration ne la chargeait,
        // ce qui rendait AC #9 PARTIAL. Ce test parse la fixture via
        // `kesh-import` et vérifie que `validate_balance` détecte
        // l'incohérence (opening 1000 + Σ 100 = 1100 ≠ closing 1500
        // → diff 400).
        let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../kesh-import/tests/fixtures/camt053/v04_balance_mismatch.xml");
        let xml = std::fs::read(&fixture_path)
            .unwrap_or_else(|e| panic!("fixture {} introuvable : {e}", fixture_path.display()));
        let stmts = kesh_import::parse_camt053(&xml).expect("parse OK");
        assert_eq!(stmts.len(), 1);
        let s = &stmts[0];
        assert_eq!(s.opening_balance, Some(dec!(1000.00)));
        assert_eq!(s.closing_balance, Some(dec!(1500.00)));
        assert_eq!(s.transactions.len(), 1);
        assert_eq!(s.transactions[0].amount, dec!(100.00));

        let err = validate_balance(s).expect_err("balance check doit fail");
        match err {
            CoreError::BankImportBalanceMismatch { diff, .. } => {
                assert_eq!(diff, Money::new(dec!(400.00)));
            }
            other => panic!("attendu BankImportBalanceMismatch, obtenu {other:?}"),
        }
    }

    #[test]
    fn validate_currency_chf_passes() {
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.00)));
        validate_currency_supported_v0_1(&stmt).expect("CHF accepté");
    }

    #[test]
    fn validate_currency_eur_rejected_v0_1() {
        let mut stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.00)));
        stmt.currency = "EUR".into();
        let err = validate_currency_supported_v0_1(&stmt).expect_err("EUR rejeté v0.1");
        match err {
            CoreError::BankImportUnsupportedCurrency(c) => assert_eq!(c, "EUR"),
            other => panic!("attendu BankImportUnsupportedCurrency, obtenu {other:?}"),
        }
    }

    #[test]
    fn from_imported_injects_fk() {
        let stmt = statement_fixture(Some(dec!(1000.00)), Some(dec!(1100.00)));
        let imported_at = NaiveDate::from_ymd_opt(2026, 5, 4)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap();
        let (draft, txs) = from_imported(
            &stmt,
            42, // bank_account_id
            7,  // company_id
            "abcdef0123456789".into(),
            "stmt.xml".into(),
            imported_at,
            13, // imported_by_user_id
        )
        .expect("conversion OK");

        assert_eq!(draft.bank_account_id, 42);
        assert_eq!(draft.company_id, 7);
        assert_eq!(draft.file_hash, "abcdef0123456789");
        assert_eq!(draft.filename, "stmt.xml");
        assert_eq!(draft.imported_at, imported_at);
        assert_eq!(draft.imported_by_user_id, 13);
        assert_eq!(draft.source_format, SourceFormatTag::Camt053V04);
        assert_eq!(draft.source_format.as_db_str(), "CAMT053_V04");
        assert_eq!(draft.statement_id.as_deref(), Some("STMT-TEST"));
        assert_eq!(draft.opening_balance, Some(Money::new(dec!(1000.00))));
        assert_eq!(draft.closing_balance, Some(Money::new(dec!(1100.00))));
        assert_eq!(draft.transaction_count, 1);
        assert_eq!(txs.len(), 1);
    }

    #[test]
    fn from_imported_returns_one_draft_per_transaction() {
        let mut stmt = statement_fixture(None, None);
        stmt.transactions = vec![
            ImportedTransaction {
                amount: dec!(10.00),
                ..fixture()
            },
            ImportedTransaction {
                amount: dec!(20.00),
                ..fixture()
            },
            ImportedTransaction {
                amount: dec!(-5.00),
                ..fixture()
            },
        ];
        let (draft, txs) = from_imported(
            &stmt,
            1,
            1,
            String::new(),
            String::new(),
            NaiveDate::from_ymd_opt(2026, 5, 4)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
            1,
        )
        .expect("conversion OK");

        assert_eq!(txs.len(), 3);
        assert_eq!(draft.transaction_count, 3);
        assert_eq!(txs[0].amount, Money::new(dec!(10.00)));
        assert_eq!(txs[1].amount, Money::new(dec!(20.00)));
        assert_eq!(txs[2].amount, Money::new(dec!(-5.00)));
    }

    #[test]
    fn from_imported_unknown_version_returns_err() {
        let mut stmt = statement_fixture(None, None);
        stmt.source_format = SourceFormat::Camt053 {
            version: "001.99".into(),
        };
        let err = from_imported(
            &stmt,
            1,
            1,
            String::new(),
            String::new(),
            NaiveDate::from_ymd_opt(2026, 5, 4)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
            1,
        )
        .expect_err("version inconnue rejetée");
        match err {
            CoreError::BankImportUnknownVersion(v) => assert_eq!(v, "001.99"),
            other => panic!("attendu BankImportUnknownVersion, obtenu {other:?}"),
        }
    }

    #[test]
    fn from_imported_v08_maps_to_correct_tag() {
        let mut stmt = statement_fixture(None, None);
        stmt.source_format = SourceFormat::Camt053 {
            version: "001.08".into(),
        };
        let (draft, _) = from_imported(
            &stmt,
            1,
            1,
            String::new(),
            String::new(),
            NaiveDate::from_ymd_opt(2026, 5, 4)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
            1,
        )
        .expect("v08 OK");
        assert_eq!(draft.source_format, SourceFormatTag::Camt053V08);
        assert_eq!(draft.source_format.as_db_str(), "CAMT053_V08");
    }

    // ── Story 8-3 — détection de doublons ligne-par-ligne (T2.2) ────

    fn draft(
        booking_date: NaiveDate,
        amount: Decimal,
        reference: Option<&str>,
        end_to_end_id: Option<&str>,
        transaction_id: Option<&str>,
    ) -> BankTransactionDraft {
        BankTransactionDraft {
            booking_date,
            value_date: None,
            amount: Money::new(amount),
            currency: "CHF".into(),
            reference: reference.map(|s| s.to_string()),
            details: String::new(),
            end_to_end_id: end_to_end_id.map(|s| s.to_string()),
            transaction_id: transaction_id.map(|s| s.to_string()),
            counterparty_iban: None,
            counterparty_name: None,
        }
    }

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn detect_duplicate_lines_finds_match_on_full_key() {
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            Some("REF-ABC"),
            None,
            None,
        )];
        let existing = vec![(
            42,
            dedup_key_scalar(
                date(2026, 5, 15),
                dec!(150.00),
                Some("REF-ABC"),
                None,
                None,
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].new_index, 0);
        assert_eq!(result[0].existing_transaction_id, 42);
        // M4 (Pass 1 review) — Decimal::normalize() strips trailing zeros,
        // so "150.00" formats as "150" via DuplicateKey::Display.
        assert_eq!(result[0].key, "2026-05-15|150|ref-abc|17");
    }

    // ── Story v0174-correctifs-1 (#819, AC-1.6) — l'alias de clé ────

    /// La détection sans lecture de la 0.33.0, que ces essais ne regardent pas.
    fn detect_duplicate_lines_with_aliases(
        new: &[BankTransactionDraft],
        bank_account_id: i64,
        existing: &[(i64, DuplicateKey, LineTexts)],
        aliases: &[Option<LegacyLine>],
    ) -> DuplicateLines {
        detect_already_imported_lines(new, bank_account_id, existing, aliases, &[], &[])
    }

    fn key(reference: &str) -> DuplicateKey {
        dedup_key_scalar(
            date(2026, 10, 10),
            dec!(10.00),
            Some(reference),
            None,
            None,
            17,
        )
    }

    /// Des textes de référence : tous remplis, pour qu'une colonne qui diffère se voie.
    fn texts() -> LineTexts {
        LineTexts {
            value_date: Some(date(2026, 10, 11)),
            reference: Some("Co".into()),
            end_to_end_id: Some("E2E".into()),
            transaction_id: Some("TX".into()),
            counterparty_iban: Some("CH00".into()),
            counterparty_name: Some("Fils".into()),
            details: "solde".into(),
        }
    }

    fn existing_row(id: i64, reference: &str, t: LineTexts) -> (i64, DuplicateKey, LineTexts) {
        (id, key(reference), t)
    }

    fn alias(reference: &str, t: LineTexts) -> Option<LegacyLine> {
        Some(LegacyLine {
            key: key(reference),
            texts: t.cut_to_column_width(),
        })
    }

    fn new_line() -> Vec<BankTransactionDraft> {
        vec![draft(
            date(2026, 10, 10),
            dec!(10.00),
            Some("REF & Co"),
            None,
            None,
        )]
    }

    /// Des alias vides rendent exactement ce que rend `detect_duplicate_lines`.
    #[test]
    fn aliases_empty_behaves_like_detect_duplicate_lines_819() {
        let new = vec![
            draft(date(2026, 10, 10), dec!(10.00), Some("A"), None, None),
            draft(date(2026, 10, 10), dec!(10.00), Some("B"), None, None),
        ];
        let plain = detect_duplicate_lines(&new, 17, &[(42, key("b"))]);
        let existing = vec![existing_row(42, "b", texts())];
        for aliases in [&[][..], &[None, None][..]] {
            let r = detect_duplicate_lines_with_aliases(&new, 17, &existing, aliases);
            assert_eq!(r.duplicates, plain);
            assert!(r.uncertain.is_empty());
        }
        assert_eq!(plain.len(), 1);
    }

    /// Un alias qui égale une clé existante, aux mêmes textes, fait un doublon, sous
    /// la clé de l'alias.
    #[test]
    fn alias_with_equal_texts_is_a_duplicate_819() {
        let new = new_line();
        assert!(detect_duplicate_lines(&new, 17, &[(42, key("Co"))]).is_empty());
        let existing = vec![existing_row(42, "Co", texts())];
        let r = detect_duplicate_lines_with_aliases(&new, 17, &existing, &[alias("Co", texts())]);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].new_index, 0);
        assert_eq!(r.duplicates[0].existing_transaction_id, 42);
        assert_eq!(r.duplicates[0].key, key("Co").to_string());
        assert!(r.uncertain.is_empty());
    }

    /// AC-S4 — un alias égal à la clé neuve n'est pas compté deux fois, et la clé
    /// directe ne regarde pas les textes (« le libellé n'en fait pas partie »).
    #[test]
    fn direct_key_is_a_duplicate_whatever_its_texts_819() {
        let new = vec![draft(
            date(2026, 10, 10),
            dec!(10.00),
            Some("A"),
            None,
            None,
        )];
        let other = LineTexts {
            details: "autre libellé".into(),
            ..texts()
        };
        let existing = vec![existing_row(42, "a", other)];
        let r = detect_duplicate_lines_with_aliases(&new, 17, &existing, &[alias("a", texts())]);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].key, key("a").to_string());
        assert!(r.uncertain.is_empty());
    }

    /// AC-F4 — **chacune** des sept colonnes, seule à différer, fait passer de doublon
    /// à incertain.
    #[test]
    fn each_of_the_seven_columns_counts_915() {
        type Change = fn(&mut LineTexts);
        let cases: [(&str, Change); 7] = [
            ("value_date", |t| t.value_date = None),
            ("reference", |t| t.reference = Some("Autre".into())),
            ("end_to_end_id", |t| t.end_to_end_id = None),
            ("transaction_id", |t| t.transaction_id = None),
            ("counterparty_iban", |t| t.counterparty_iban = None),
            ("counterparty_name", |t| t.counterparty_name = None),
            ("details", |t| t.details = "autre".into()),
        ];
        let new = new_line();
        for (column, change) in cases {
            let mut stored = texts();
            change(&mut stored);
            let existing = vec![existing_row(42, "Co", stored)];
            let r =
                detect_duplicate_lines_with_aliases(&new, 17, &existing, &[alias("Co", texts())]);
            assert!(r.duplicates.is_empty(), "{column} : {r:?}");
            assert_eq!(
                r.uncertain,
                vec![UncertainLegacyLine {
                    new_index: 0,
                    existing_transaction_id: 42
                }],
                "{column}"
            );
        }
    }

    /// AC-S3 — une clé portée par plusieurs lignes : celle qui a les mêmes textes est
    /// désignée, où qu'elle soit dans la lecture.
    #[test]
    fn alias_finds_the_row_with_equal_texts_915() {
        let other = LineTexts {
            details: "autre".into(),
            ..texts()
        };
        let existing = vec![
            existing_row(50, "Co", other.clone()),
            existing_row(60, "Co", texts()),
            existing_row(40, "Co", other),
        ];
        let r = detect_duplicate_lines_with_aliases(
            &new_line(),
            17,
            &existing,
            &[alias("Co", texts())],
        );
        assert_eq!(r.duplicates[0].existing_transaction_id, 60);
    }

    /// AC-S3 — plusieurs lignes ont les mêmes textes, ou aucune : le plus petit `id`
    /// de la clé, quel que soit l'ordre de lecture (la requête ne trie pas).
    #[test]
    fn smallest_id_when_several_or_none_have_the_texts_915() {
        let existing = vec![
            existing_row(60, "Co", texts()),
            existing_row(40, "Co", texts()),
        ];
        let r = detect_duplicate_lines_with_aliases(
            &new_line(),
            17,
            &existing,
            &[alias("Co", texts())],
        );
        assert_eq!(r.duplicates[0].existing_transaction_id, 40);

        let other = LineTexts {
            details: "lu autrement".into(),
            ..texts()
        };
        let r =
            detect_duplicate_lines_with_aliases(&new_line(), 17, &existing, &[alias("Co", other)]);
        assert!(r.duplicates.is_empty());
        assert_eq!(r.uncertain[0].existing_transaction_id, 40);
    }

    /// AC-S3 (revue P1, L-A1, C-e332-27) — un doublon désigne une ligne qui a vraiment
    /// les mêmes textes : le plus petit `id` parmi elles, non le plus petit de la clé.
    #[test]
    fn duplicate_designates_the_smallest_id_among_equal_texts_915() {
        let other = LineTexts {
            details: "autre".into(),
            ..texts()
        };
        let existing = vec![
            existing_row(40, "Co", other),
            existing_row(60, "Co", texts()),
            existing_row(50, "Co", texts()),
        ];
        let r = detect_duplicate_lines_with_aliases(
            &new_line(),
            17,
            &existing,
            &[alias("Co", texts())],
        );
        assert_eq!(r.duplicates[0].existing_transaction_id, 50);
    }

    /// Un alias qui n'égale aucune clé existante : ligne neuve, ni doublon ni incertaine.
    #[test]
    fn alias_without_a_matching_key_is_nothing_915() {
        let existing = vec![existing_row(42, "autre", texts())];
        let r = detect_duplicate_lines_with_aliases(
            &new_line(),
            17,
            &existing,
            &[alias("Co", texts())],
        );
        assert_eq!(r, DuplicateLines::default());
    }

    /// AC-F4 — un serveur sans mode strict a tronqué le texte à l'écriture : les
    /// 255 premiers caractères stockés égalent les 300 lus ; les 254 premiers, non. Pur :
    /// aucun test ne dépend du `sql_mode`.
    #[test]
    fn stored_text_is_compared_modulo_the_column_width_915() {
        let lu = "é".repeat(300);
        let with_name = |name: String| LineTexts {
            counterparty_name: Some(name),
            ..texts()
        };
        let read = alias("Co", with_name(lu.clone()));
        let run = |stored: LineTexts| {
            detect_duplicate_lines_with_aliases(
                &new_line(),
                17,
                &[existing_row(42, "Co", stored)],
                std::slice::from_ref(&read),
            )
        };
        let r = run(with_name("é".repeat(255)));
        assert_eq!(r.duplicates.len(), 1, "{r:?}");
        let r = run(with_name("é".repeat(254)));
        assert_eq!(r.uncertain.len(), 1, "{r:?}");
    }

    /// AC-F4 — les largeurs : 255 caractères, 34 pour l'IBAN, 65 535 octets pour le
    /// libellé, à une frontière de caractère ; un texte plus court ne change pas.
    #[test]
    fn legacy_line_cuts_each_text_to_its_column_915() {
        let long = BankTransactionDraft {
            reference: Some("r".repeat(256)),
            end_to_end_id: Some("e".repeat(256)),
            transaction_id: Some("t".repeat(256)),
            counterparty_iban: Some("I".repeat(35)),
            counterparty_name: Some("n".repeat(256)),
            // 2 octets par « é » : le 65 535e octet tombe au milieu d'un caractère.
            details: "é".repeat(40_000),
            ..draft(date(2026, 10, 10), dec!(10.00), None, None, None)
        };
        let cut = LegacyLine::from_draft(&long, 17).texts;
        assert_eq!(cut.reference.unwrap().chars().count(), 255);
        assert_eq!(cut.end_to_end_id.unwrap().chars().count(), 255);
        assert_eq!(cut.transaction_id.unwrap().chars().count(), 255);
        assert_eq!(cut.counterparty_iban.unwrap().chars().count(), 34);
        assert_eq!(cut.counterparty_name.unwrap().chars().count(), 255);
        assert_eq!(cut.details.len(), 65_534);

        // Exactement la largeur : rien ne change.
        let exact = BankTransactionDraft {
            reference: Some("r".repeat(255)),
            counterparty_iban: Some("I".repeat(34)),
            details: "d".repeat(65_535),
            ..draft(date(2026, 10, 10), dec!(10.00), None, None, None)
        };
        let kept = LegacyLine::from_draft(&exact, 17).texts;
        assert_eq!(kept, LineTexts::from_draft(&exact));
    }

    /// Revue P1 (E-3, B2) — la clé de l'alias se calcule sur les textes coupés : un
    /// identifiant de plus de 255 caractères, tronqué à l'écriture par un serveur sans
    /// mode strict, reste reconnu, qu'il soit la référence ou un de ses replis.
    #[test]
    fn alias_key_comes_from_the_cut_texts_915() {
        let cases: [fn(String) -> BankTransactionDraft; 3] = [
            |s| BankTransactionDraft {
                reference: Some(s),
                ..draft(date(2026, 10, 10), dec!(10.00), None, None, None)
            },
            |s| BankTransactionDraft {
                end_to_end_id: Some(s),
                ..draft(date(2026, 10, 10), dec!(10.00), None, None, None)
            },
            |s| BankTransactionDraft {
                transaction_id: Some(s),
                ..draft(date(2026, 10, 10), dec!(10.00), None, None, None)
            },
        ];
        for build in cases {
            let read = build("x".repeat(300));
            let stored = build("x".repeat(255));
            let existing = vec![(
                42,
                dedup_key_from_draft(&stored, 17),
                LineTexts::from_draft(&stored),
            )];
            let alias = LegacyLine::from_draft(&read, 17);
            let r = detect_duplicate_lines_with_aliases(
                std::slice::from_ref(&read),
                17,
                &existing,
                &[Some(alias)],
            );
            assert_eq!(r.duplicates.len(), 1, "{r:?}");
            assert!(r.uncertain.is_empty(), "{r:?}");
        }
    }

    /// `detect_duplicate_lines` rend le plus petit `id` quel que soit l'ordre d'entrée.
    #[test]
    fn plain_detection_gives_the_smallest_id_915() {
        let new = vec![draft(
            date(2026, 10, 10),
            dec!(10.00),
            Some("A"),
            None,
            None,
        )];
        let r = detect_duplicate_lines(&new, 17, &[(60, key("a")), (40, key("a"))]);
        assert_eq!(r[0].existing_transaction_id, 40);
    }

    #[test]
    fn detect_duplicate_lines_uses_end_to_end_id_when_reference_null() {
        // AC #8 — fallback `coalesce(reference, end_to_end_id, transaction_id, "")`
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            None,
            Some("EID-42"),
            None,
        )];
        let existing = vec![(
            7,
            dedup_key_scalar(
                date(2026, 5, 15),
                dec!(150.00),
                None,
                Some("EID-42"),
                None,
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].existing_transaction_id, 7);
        assert!(result[0].key.contains("eid-42"));
    }

    #[test]
    fn detect_duplicate_lines_uses_transaction_id_when_eid_null() {
        // Fallback chain : reference -> end_to_end_id -> transaction_id
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            None,
            None,
            Some("TX-99"),
        )];
        let existing = vec![(
            8,
            dedup_key_scalar(
                date(2026, 5, 15),
                dec!(150.00),
                None,
                None,
                Some("TX-99"),
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing);
        assert_eq!(result.len(), 1);
        assert!(result[0].key.contains("tx-99"));
    }

    #[test]
    fn detect_duplicate_lines_normalizes_reference_whitespace_and_case() {
        // AC #9 — `"  ABC-123  "` doit matcher `"abc-123"`.
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            Some("  ABC-123  "),
            None,
            None,
        )];
        let existing = vec![(
            9,
            dedup_key_scalar(
                date(2026, 5, 15),
                dec!(150.00),
                Some("abc-123"),
                None,
                None,
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing);
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn detect_duplicate_lines_treats_empty_string_as_distinct_from_null() {
        // Note edge case : `coalesce(reference="", end_to_end_id=Some("X"))`
        // — `reference` est filtrée par `!s.trim().is_empty()` donc `""` est
        // ignoré et le fallback prend `end_to_end_id`. Documenter via test.
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            Some(""),
            Some("X"),
            None,
        )];
        let existing = vec![(
            10,
            dedup_key_scalar(date(2026, 5, 15), dec!(150.00), None, Some("X"), None, 17),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing);
        assert_eq!(result.len(), 1, "ref vide doit fallback sur end_to_end_id");
    }

    #[test]
    fn detect_duplicate_lines_does_not_filter_by_date() {
        // AC #11 (T2.2#6) — la fenêtre est filtrée côté SQL par
        // `find_in_dedup_window`. Si le caller passe des keys
        // hors-fenêtre, le helper retourne quand même les matchs.
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            Some("REF-A"),
            None,
            None,
        )];
        // Même clé sauf la date — pas de match (booking_date fait partie de la clé).
        let existing_diff_date = vec![(
            42,
            dedup_key_scalar(
                date(2025, 1, 1),
                dec!(150.00),
                Some("REF-A"),
                None,
                None,
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing_diff_date);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn detect_duplicate_lines_finds_match_when_existing_key_in_input() {
        // AC #11 (T2.2#7) — symétrique : keys dans la fenêtre → matchs.
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            Some("REF-A"),
            None,
            None,
        )];
        let existing_in_window = vec![(
            55,
            dedup_key_scalar(
                date(2026, 5, 15),
                dec!(150.00),
                Some("REF-A"),
                None,
                None,
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing_in_window);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].existing_transaction_id, 55);
    }

    #[test]
    fn detect_duplicate_lines_returns_empty_when_no_match() {
        let new = vec![draft(
            date(2026, 5, 15),
            dec!(150.00),
            Some("REF-A"),
            None,
            None,
        )];
        let existing = vec![(
            1,
            dedup_key_scalar(
                date(2026, 5, 16),
                dec!(150.00),
                Some("REF-B"),
                None,
                None,
                17,
            ),
        )];
        let result = detect_duplicate_lines(&new, 17, &existing);
        assert!(result.is_empty());
    }

    #[test]
    fn detect_duplicate_lines_handles_n_to_m_in_o_n_plus_m() {
        // Perf smoke : new=1000, existing=5000, < 50ms via HashSet.
        let mut new = Vec::with_capacity(1000);
        for i in 0..1000 {
            new.push(draft(
                date(2026, 5, 15),
                Decimal::new(i, 2),
                Some(&format!("REF-NEW-{i}")),
                None,
                None,
            ));
        }
        let mut existing = Vec::with_capacity(5000);
        for i in 0..5000 {
            existing.push((
                i + 100_000,
                dedup_key_scalar(
                    date(2026, 5, 15),
                    Decimal::new(i, 2),
                    Some(&format!("REF-EXISTING-{i}")),
                    None,
                    None,
                    17,
                ),
            ));
        }
        // Inject 3 colliding refs at known indexes so we know how many to expect.
        for i in [10_i64, 500, 999] {
            existing.push((
                900_000 + i,
                dedup_key_scalar(
                    date(2026, 5, 15),
                    Decimal::new(i, 2),
                    Some(&format!("REF-NEW-{i}")),
                    None,
                    None,
                    17,
                ),
            ));
        }

        let start = std::time::Instant::now();
        let result = detect_duplicate_lines(&new, 17, &existing);
        let elapsed = start.elapsed();

        assert_eq!(result.len(), 3, "3 collisions injectées attendues");
        assert!(
            elapsed.as_millis() < 200,
            "performance dégradée : {elapsed:?} > 200ms (cible smoke 50ms)"
        );
    }

    #[test]
    fn dedup_key_display_escapes_pipe_in_reference() {
        // L-2 (Pass 2 review) — une référence contenant le séparateur
        // `|` doit être échappée en `\|` dans la forme texte.
        let key = dedup_key_scalar(
            date(2026, 5, 15),
            dec!(150.00),
            Some("REF|PIPE"),
            None,
            None,
            17,
        );
        // normalize_reference_fallback fait trim+lowercase → "ref|pipe"
        // → escape pipe → "ref\\|pipe"
        assert_eq!(key.to_string(), "2026-05-15|150|ref\\|pipe|17");
    }

    #[test]
    fn dedup_key_zero_amount_scale_invariant() {
        // E11 (Pass 3 review) — `Decimal::ZERO` peut prendre plusieurs
        // scales (`Decimal::new(0, 0)` vs `Decimal::new(0, 4)`) ; après
        // `normalize()` les deux doivent produire la même clé Hash + Eq
        // pour ne pas créer de faux négatifs sur les transactions à
        // montant 0 (rare mais possible : compensation, virement à 0
        // CHF pour mise à jour de référence).
        let key_zero_no_scale = dedup_key_scalar(
            date(2026, 5, 15),
            Decimal::new(0, 0),
            Some("REF-A"),
            None,
            None,
            17,
        );
        let key_zero_with_scale = dedup_key_scalar(
            date(2026, 5, 15),
            Decimal::new(0, 4),
            Some("REF-A"),
            None,
            None,
            17,
        );
        assert_eq!(
            key_zero_no_scale, key_zero_with_scale,
            "Decimal::ZERO scale 0 vs scale 4 must compare equal post-normalize"
        );

        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h1 = DefaultHasher::new();
        key_zero_no_scale.hash(&mut h1);
        let mut h2 = DefaultHasher::new();
        key_zero_with_scale.hash(&mut h2);
        assert_eq!(
            h1.finish(),
            h2.finish(),
            "Decimal::ZERO scales must hash identically post-normalize"
        );
    }

    #[test]
    fn dedup_key_normalizes_decimal_scale() {
        // M4 (Pass 1 review) — `Decimal::normalize()` strips trailing zeros so
        // 1.50 (scale 2) and 1.5 (scale 1) hash + compare as equal in `DuplicateKey`.
        // Without normalization, sqlx returning a different scale than the parsed
        // file would silently miss the duplicate.
        let key_scale_2 = dedup_key_scalar(
            date(2026, 5, 15),
            Decimal::new(150, 2), // 1.50
            Some("REF-A"),
            None,
            None,
            17,
        );
        let key_scale_1 = dedup_key_scalar(
            date(2026, 5, 15),
            Decimal::new(15, 1), // 1.5
            Some("REF-A"),
            None,
            None,
            17,
        );
        assert_eq!(key_scale_2, key_scale_1, "Eq must hold across scales");

        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut h1 = DefaultHasher::new();
        key_scale_2.hash(&mut h1);
        let mut h2 = DefaultHasher::new();
        key_scale_1.hash(&mut h2);
        assert_eq!(h1.finish(), h2.finish(), "Hash must hold across scales");
    }

    /// Pass 1 review G1 AA-1 : Story 8-2 T5.0.b — vérifie que le branch
    /// `SourceFormat::Csv { .. }` retourne `Ok(SourceFormatTag::Csv)`
    /// (vs ancien `Err(BankImportUnknownVersion("csv"))` du 8-1a).
    #[test]
    fn from_imported_csv_maps_to_csv_tag() {
        let mut stmt = statement_fixture(None, None);
        stmt.source_format = SourceFormat::Csv {
            encoding: "UTF-8".into(),
            profile_name: Some("UBS".into()),
        };
        let (draft, _) = from_imported(
            &stmt,
            1,
            1,
            String::new(),
            String::new(),
            NaiveDate::from_ymd_opt(2026, 5, 4)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
            1,
        )
        .expect("csv branch OK");
        assert_eq!(draft.source_format, SourceFormatTag::Csv);
        assert_eq!(draft.source_format.as_db_str(), "CSV");
    }

    /// Deux paiements du même jour et du même montant dont le payeur n'a pas donné
    /// d'identifiant : la référence de la banque les distingue, et un relevé qui
    /// reprend l'un reste reconnu.
    #[test]
    fn notprovided_ne_sert_pas_de_reference_de_doublon() {
        let cle = |e2e: &str, banque: Option<&str>| {
            dedup_key_scalar(
                NaiveDate::from_ymd_opt(2026, 10, 5).unwrap(),
                Decimal::from(100),
                None,
                Some(e2e),
                banque,
                1,
            )
        };
        assert_ne!(
            cle("NOTPROVIDED", Some("B-1")),
            cle("NOTPROVIDED", Some("B-2"))
        );
        assert_eq!(cle("NOTPROVIDED", Some("B-1")), cle("", Some("B-1")));
        assert_eq!(cle("notprovided", None), cle("NOTPROVIDED", None));
        assert_eq!(cle("E-1", Some("B-1")), cle("E-1", Some("B-2")));
    }

    /// Une ligne en base n'écarte qu'une ligne neuve de même clé, celle qui a ses
    /// textes ; l'autre s'importe et se signale.
    #[test]
    fn une_ligne_en_base_n_ecarte_qu_une_ligne_neuve() {
        let ligne = |nom: &str| BankTransactionDraft {
            counterparty_name: Some(nom.into()),
            ..draft(date(2026, 10, 5), dec!(50.00), Some("R-1"), None, None)
        };
        let new = [ligne("A"), ligne("B")];
        let en_base = |id, nom: &str| {
            let t = ligne(nom);
            (id, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t))
        };
        let r = detect_already_imported_lines(&new, 17, &[en_base(42, "B")], &[], &[], &[]);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].new_index, 1, "celle qui a les mêmes textes");
        assert_eq!(r.uncertain.len(), 1);
        assert_eq!(r.uncertain[0].new_index, 0);

        let existing = [en_base(43, "C"), en_base(42, "B")];
        let r = detect_already_imported_lines(&new, 17, &existing, &[], &[], &[]);
        assert_eq!(r.duplicates.len(), 2);
        assert!(r.uncertain.is_empty());
    }

    /// Un paiement `NOTPROVIDED` dont seule la référence de la banque diffère : signalé,
    /// ni écarté ni ajouté en silence. Un texte différent, ou une ligne déjà reconnue
    /// par une autre : rien.
    #[test]
    fn notprovided_egal_sauf_la_reference_de_la_banque_est_signale() {
        let ligne = |banque: &str, motif: &str| BankTransactionDraft {
            details: motif.into(),
            ..draft(
                date(2026, 10, 5),
                dec!(50.00),
                None,
                Some("NOTPROVIDED"),
                Some(banque),
            )
        };
        let t = ligne("N-1", "Don");
        let existing = [(42, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t))];
        let lire = |new: &[BankTransactionDraft]| {
            let r = detect_already_imported_lines(new, 17, &existing, &[], &[], &[]);
            (r.duplicates.len(), r.uncertain.len())
        };
        assert_eq!(lire(&[ligne("D-1", "Don")]), (0, 1));
        assert_eq!(lire(&[ligne("D-1", "Autre")]), (0, 0));
        assert_eq!(lire(&[ligne("N-1", "Don"), ligne("N-2", "Don")]), (1, 0));
    }

    /// Montant corrigé et autre référence de la banque : l'ancienne ligne se cherche à
    /// son propre montant.
    #[test]
    fn notprovided_au_montant_d_origine_est_signale() {
        let ligne = |montant, banque| {
            draft(
                date(2026, 10, 5),
                montant,
                None,
                Some("NOTPROVIDED"),
                Some(banque),
            )
        };
        let t = ligne(dec!(-56.00), "N-1");
        let existing = [(42, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t))];
        let former = [vec![vec![LegacyLine::from_draft(
            &ligne(dec!(-56.00), "D-1"),
            17,
        )]]];
        let new = [ligne(dec!(-54.20), "D-1")];
        let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &[]);
        assert_eq!((r.duplicates.len(), r.uncertain.len()), (0, 1));
    }

    /// Un groupe dont la base n'a pas toutes les lignes n'est pas écarté ; les lignes
    /// essayées redeviennent libres pour les autres opérations.
    #[test]
    fn un_groupe_incomplet_est_signale_sans_etre_ecarte() {
        let ligne = |montant, e2e: &str, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), montant, None, Some(e2e), None)
        };
        let anciennes = |libelle: &str| {
            vec![vec![
                LegacyLine::from_draft(&ligne(dec!(100), "a", libelle), 17),
                LegacyLine::from_draft(&ligne(dec!(100), "b", libelle), 17),
            ]]
        };
        let en_base = |id, e2e: &str| {
            let t = ligne(dec!(100), e2e, "Loyer");
            (id, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t))
        };
        let groupe = draft(date(2026, 10, 5), dec!(195), None, None, Some("LOT"));
        let lire = |new: &[BankTransactionDraft], existing: &[_], libelle: &str| {
            let former = [anciennes(libelle)];
            let r = detect_already_imported_lines(new, 17, existing, &[], &former, &[]);
            let ecartees: Vec<usize> = r.duplicates.iter().map(|d| d.new_index).collect();
            let signalees: Vec<usize> = r.uncertain.iter().map(|u| u.new_index).collect();
            (ecartees, signalees)
        };
        let seul = [groupe.clone()];
        for libelle in ["Loyer", "Autre"] {
            let une = [en_base(40, "a")];
            assert_eq!(lire(&seul, &une, libelle), (vec![], vec![0]), "{libelle}");
            let deux = [en_base(40, "a"), en_base(41, "b")];
            assert_eq!(lire(&seul, &deux, libelle), (vec![0], vec![]), "{libelle}");
        }
        // La ligne en base est celle d'une autre opération du fichier.
        let avec = [groupe, ligne(dec!(100), "a", "Autre libellé")];
        let une = [en_base(40, "a")];
        assert_eq!(lire(&avec, &une, "Loyer"), (vec![1], vec![]));
    }

    /// Un groupe importé par la 0.17.3, dont une ligne se lit pareil aujourd'hui : la
    /// lecture qui retrouve toutes les lignes l'emporte, et l'avis reste.
    #[test]
    fn la_lecture_qui_retrouve_tout_le_groupe_l_emporte() {
        let ligne = |libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(-300), None, None, None)
        };
        let lecture = |l: [&str; 3]| l.map(|t| LegacyLine::from_draft(&ligne(t), 17)).to_vec();
        let (entier, tronque) = (["Ordre 1", "A & B", "C & D"], ["Ordre 1", "B", "D"]);
        let existing: Vec<_> = (40..)
            .zip(tronque.map(ligne))
            .map(|(id, t)| (id, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t)))
            .collect();
        let former = [vec![lecture(entier), lecture(tronque)]];
        // Un groupe sans référence a la clé de ses anciennes lignes, ou une autre.
        for banque in [None, Some("LOT-1")] {
            let new = [draft(date(2026, 10, 5), dec!(-300), None, None, banque)];
            let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &[]);
            let previous = r.duplicates[0].previous.as_ref().expect("l'avis reste");
            assert_eq!((previous.line_count, previous.amount), (3, dec!(-900)));
        }
    }

    /// Ce que la base rend après une prise annulée : les mêmes lignes, dans l'ordre.
    #[test]
    fn une_ligne_rendue_reprend_sa_place() {
        let t = draft(date(2026, 10, 5), dec!(1), None, Some("a"), None);
        let (key, texts) = (dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t));
        let existing: Vec<_> = [43, 41, 42]
            .map(|id| (id, key.clone(), texts.clone()))
            .to_vec();
        let mut rows = ExistingRows::new(&existing);
        let prises: Vec<usize> = (0..3).filter_map(|_| rows.take_key(&key)).collect();
        assert_eq!(rows.first_free(&key), None);
        rows.release(&prises);
        let encore: Vec<usize> = (0..3).filter_map(|_| rows.take_key(&key)).collect();
        assert_eq!((prises, encore), (vec![1, 2, 0], vec![1, 2, 0]));
    }

    /// Une prise par les textes, puis par la clé : la seconde ligne a un `id` plus petit.
    /// Rendues, les deux se retrouvent par leur clé.
    #[test]
    fn des_lignes_prises_dans_un_autre_ordre_reprennent_leur_place() {
        let ligne = |libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(100), Some("n-1"), None, None)
        };
        let existing = [(40, "Autre"), (42, "Ordre A")].map(|(id, libelle)| {
            let t = ligne(libelle);
            (id, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t))
        });
        let key = &existing[0].1;
        let mut rows = ExistingRows::new(&existing);
        let prises = [rows.take_equal(key, &existing[1].2), rows.take_key(key)];
        assert_eq!(prises, [Some(1), Some(0)]);
        assert_eq!(rows.take_key(key), None);
        rows.release(&prises.map(Option::unwrap));
        let encore = [rows.take_key(key), rows.take_key(key)];
        assert_eq!(encore, [Some(0), Some(1)]);
    }

    /// Une référence tronquée par la 0.17.3, ou un ancien montant sans référence, n'écarte
    /// pas une opération qui n'a pas les textes de la ligne en base : elle entre et se
    /// signale. Avec les mêmes textes, ou une référence entière, elle est reconnue.
    #[test]
    fn une_ancienne_cle_seule_n_ecarte_pas_une_operation_neuve() {
        let ligne = |montant, e2e: Option<&str>, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 10), montant, None, e2e, None)
        };
        let lire = |neuve: &BankTransactionDraft,
                    autrefois: &[&BankTransactionDraft],
                    alias: Option<&BankTransactionDraft>,
                    en_base: &BankTransactionDraft| {
            let ancienne = |t: &&BankTransactionDraft| LegacyLine::from_draft(t, 17);
            let r = detect_already_imported_lines(
                std::slice::from_ref(neuve),
                17,
                &[(
                    42,
                    dedup_key_from_draft(en_base, 17),
                    LineTexts::from_draft(en_base),
                )],
                &[alias.as_ref().map(ancienne)],
                &[autrefois.iter().map(|t| vec![ancienne(t)]).collect()],
                &[],
            );
            (r.duplicates.len(), r.uncertain.len())
        };
        // `REF & Co <1>`, lue « 1 » par la 0.17.3.
        let neuve = ligne(dec!(100), Some("REF & Co <1>"), "B");
        let tronquee = ligne(dec!(100), Some("1"), "B");
        let autre = ligne(dec!(100), Some("1"), "A");
        let lectures = [&neuve, &tronquee];
        assert_eq!(lire(&neuve, &lectures, Some(&tronquee), &autre), (0, 1));
        assert_eq!(lire(&neuve, &lectures, Some(&tronquee), &tronquee), (1, 0));
        // 54.20 au compte, 56.00 à l'origine.
        for (e2e, attendu) in [(None, (0, 1)), (Some("E-1"), (1, 0))] {
            let neuve = ligne(dec!(-54.20), e2e, "Carte (56.00 EUR)");
            let origine = ligne(dec!(-56), e2e, "Carte");
            let etrangere = ligne(dec!(-56), e2e, "Autre achat");
            assert_eq!(lire(&neuve, &[&origine], None, &etrangere), attendu);
            assert_eq!(lire(&neuve, &[&origine], None, &origine), (1, 0));
        }
    }

    /// Une ligne reconnue par ses textes n'en prend pas une seconde par son ancienne clé.
    #[test]
    fn une_ligne_reconnue_n_a_pas_de_lecture_ancienne_sans_objet() {
        let ligne = |e2e: &str| draft(date(2026, 10, 10), dec!(100), None, Some(e2e), None);
        let (neuve, tronquee) = (ligne("REF & Co <1>"), ligne("1"));
        let existing: Vec<_> = (42..)
            .zip([&neuve, &tronquee])
            .map(|(id, t)| (id, dedup_key_from_draft(t, 17), LineTexts::from_draft(t)))
            .collect();
        let ancienne = LegacyLine::from_draft(&tronquee, 17);
        let former = vec![vec![
            vec![LegacyLine::from_draft(&neuve, 17)],
            vec![ancienne.clone()],
        ]];
        let new = std::slice::from_ref(&neuve);
        let r = detect_already_imported_lines(new, 17, &existing, &[Some(ancienne)], &former, &[]);
        assert_eq!(r.duplicates[0].existing_transaction_id, 42);
        assert_eq!(r.duplicates[0].previous, None);
    }

    /// La ligne en base va à la reprise qui en a les textes, non à la ligne neuve qui
    /// n'en a que la clé.
    #[test]
    fn les_textes_passent_avant_la_cle_seule() {
        let ligne = |e2e: &str, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 10), dec!(100), None, Some(e2e), None)
        };
        let en_base = ligne("1", "B");
        let new = [ligne("1", "A"), ligne("REF & Co <1>", "B")];
        let existing = [(
            42,
            dedup_key_from_draft(&en_base, 17),
            LineTexts::from_draft(&en_base),
        )];
        let alias = [None, Some(LegacyLine::from_draft(&en_base, 17))];
        let r = detect_already_imported_lines(&new, 17, &existing, &alias, &[], &[]);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].new_index, 1);
        assert_eq!(r.uncertain[0].new_index, 0);
    }

    /// Les textes lus autrefois passent avant la clé seule : la ligne en base qui les
    /// porte est la bonne, même si une autre de même clé a un `id` plus petit.
    #[test]
    fn les_textes_lus_autrefois_passent_avant_la_cle_seule() {
        let ligne = |libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 10), dec!(100), None, Some("E-1"), None)
        };
        let (neuve, ancienne) = (ligne("A & B"), ligne("B"));
        let existing = [(40, ligne("Autre")), (42, ancienne.clone())]
            .map(|(id, t)| (id, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t)));
        let ancienne = LegacyLine::from_draft(&ancienne, 17);
        let former = [vec![
            vec![LegacyLine::from_draft(&neuve, 17)],
            vec![ancienne],
        ]];
        let r = detect_already_imported_lines(&[neuve], 17, &existing, &[], &former, &[]);
        assert_eq!(r.duplicates[0].existing_transaction_id, 42);
        assert_eq!(r.duplicates[0].previous, None, "même montant : ordinaire");
    }

    /// Un groupe reconnu en partie par la lecture de la 0.17.3 ne se complète pas par
    /// clé seule : une ligne de même référence, d'un autre texte, n'est pas des siennes.
    #[test]
    fn la_lecture_de_la_0173_ne_se_complete_pas_par_la_cle() {
        let ligne = |libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(-300), Some("N-1"), None, None)
        };
        let lecture = |l: [&str; 3]| l.map(|t| LegacyLine::from_draft(&ligne(t), 17)).to_vec();
        let former = [vec![
            lecture(["A & B", "C & D", "E & F"]),
            lecture(["B", "D", "F"]),
        ]];
        let existing: Vec<_> = (40..)
            .zip(["Groupe", "B", "D", "Autre"].map(ligne))
            .map(|(id, t)| (id, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t)))
            .collect();
        let new = [ligne("Groupe"), ligne("Neuve 1"), ligne("Neuve 2")];
        let lire =
            |new| detect_already_imported_lines(new, 17, &existing, &[], &former, &[]).duplicates;
        let seul = lire(&new[..1]);
        assert_eq!(seul[0].existing_transaction_id, 40);
        let previous = seul[0].previous.as_ref().unwrap();
        assert_eq!(previous.line_count, 2, "« Autre » n'en est pas");
        // « D » (42) est au groupe : elle n'est plus libre pour une autre.
        let ids: Vec<i64> = lire(&new)
            .iter()
            .map(|d| d.existing_transaction_id)
            .collect();
        assert_eq!(ids, [40, 41, 43]);
    }

    /// Un groupe réduit à son total : sa clé (ici `NtryRef` « 1 ») ne prouve rien. Ses
    /// textes le reconnaissent, avec la référence de la banque si le libellé est coupé.
    #[test]
    fn un_groupe_ne_se_reconnait_pas_a_sa_seule_cle() {
        use GroupLabel::{Cut, Whole};
        let ligne = |banque: Option<&str>, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(-300), Some("1"), None, banque)
        };
        for (groupe, neuve, en_base, reconnu) in [
            (None, ligne(None, "E ; F"), ligne(None, "G ; H"), true),
            (
                Some(Whole),
                ligne(None, "E ; F"),
                ligne(None, "G ; H"),
                false,
            ),
            (
                Some(Whole),
                ligne(None, "E ; F"),
                ligne(None, "E ; F"),
                true,
            ),
            (Some(Cut), ligne(None, "E ; …"), ligne(None, "E ; …"), false),
            (
                Some(Cut),
                ligne(Some("B"), "E ; …"),
                ligne(Some("C"), "E ; …"),
                false,
            ),
            (
                Some(Cut),
                ligne(Some("B"), "E ; …"),
                ligne(Some("B"), "E ; …"),
                true,
            ),
        ] {
            let existing = [(
                42,
                dedup_key_from_draft(&en_base, 17),
                LineTexts::from_draft(&en_base),
            )];
            let r = detect_already_imported_lines(&[neuve], 17, &existing, &[], &[], &[groupe]);
            let vus = (r.duplicates.len(), r.uncertain.len());
            let attendu = if reconnu { (1, 0) } else { (0, 1) };
            assert_eq!(vus, attendu, "{groupe:?} {en_base:?}");
        }
    }

    /// Les anciennes lignes d'un groupe, de textes un peu différents : chacune doit
    /// partager avec la base un identifiant de bout en bout ou une référence de la banque.
    #[test]
    fn les_anciennes_lignes_d_un_groupe_veulent_un_identifiant_commun() {
        let ligne = |e2e: Option<&str>, banque: Option<&str>, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(-100), Some("1"), e2e, banque)
        };
        for (e2e, banque, reconnu) in [
            (None, None, false),
            (Some("NOTPROVIDED"), None, false),
            (Some("E"), None, true),
            (None, Some("B"), true),
        ] {
            let en_base = ligne(e2e, banque, "ancien");
            let existing = [(
                42,
                dedup_key_from_draft(&en_base, 17),
                LineTexts::from_draft(&en_base),
            )];
            let former = [vec![vec![LegacyLine::from_draft(
                &ligne(e2e, banque, "relu"),
                17,
            )]]];
            let neuve = BankTransactionDraft {
                amount: Money::new(dec!(-300)),
                ..ligne(None, None, "E ; F")
            };
            let groups = [Some(GroupLabel::Whole)];
            let r = detect_already_imported_lines(&[neuve], 17, &existing, &[], &former, &groups);
            let vus = (r.duplicates.len(), r.uncertain.len());
            let attendu = if reconnu { (1, 0) } else { (0, 1) };
            assert_eq!(vus, attendu, "{e2e:?} {banque:?}");
        }
    }

    /// Une opération dont le signe a changé, ou dont un identifiant donné des deux côtés
    /// diffère, n'est pas celle qui est en base : elle est incertaine.
    #[test]
    fn une_extourne_n_est_pas_l_operation_qu_elle_annule() {
        let ligne = |montant, banque: Option<&str>, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), montant, Some("N-1"), None, banque)
        };
        for (montant, banque, libelle, reconnu) in [
            (dec!(-54.20), None, "ancien", true),
            (dec!(-54.20), None, "relu", true),
            (dec!(-54.20), Some("B"), "relu", true),
            (dec!(-54.20), Some("C"), "relu", false),
            (dec!(0), None, "relu", true),
            (dec!(54.20), None, "ancien", false),
            (dec!(54.20), Some("B"), "relu", false),
        ] {
            let en_base = ligne(dec!(-56), Some("B"), "ancien");
            let existing = [(
                42,
                dedup_key_from_draft(&en_base, 17),
                LineTexts::from_draft(&en_base),
            )];
            let autrefois = ligne(
                dec!(-56),
                banque.or(en_base.transaction_id.as_deref()),
                libelle,
            );
            let former = [vec![vec![LegacyLine::from_draft(&autrefois, 17)]]];
            let new = [ligne(montant, banque, "aujourd'hui")];
            let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &[]);
            let vus = (r.duplicates.len(), r.uncertain.len());
            let attendu = if reconnu { (1, 0) } else { (0, 1) };
            assert_eq!(vus, attendu, "{montant} {banque:?} {libelle}");
        }
    }

    /// Un règlement net contient un remboursement : ses anciennes lignes ne vont pas toutes
    /// dans le même sens, et c'est leur somme qui le donne. Nulle ou trop grande, chaque
    /// ligne compte.
    #[test]
    fn un_reglement_net_a_le_sens_de_la_somme_de_ses_lignes() {
        for (anciennes, montant, reconnu) in [
            ([dec!(100), dec!(-20)], dec!(78.50), true),
            ([dec!(100), dec!(-20)], dec!(-78.50), false),
            ([dec!(-20), dec!(100)], dec!(78.50), true),
            ([dec!(-100), dec!(20)], dec!(-81.50), true),
            ([dec!(100), dec!(-100)], dec!(78.50), false),
        ] {
            let lignes = [("E-1", anciennes[0]), ("E-2", anciennes[1])]
                .map(|(e, m)| draft(date(2026, 10, 5), m, None, Some(e), None));
            let existing: Vec<_> = (40..)
                .zip(&lignes)
                .map(|(id, t)| (id, dedup_key_from_draft(t, 17), LineTexts::from_draft(t)))
                .collect();
            let former = [vec![
                lignes
                    .iter()
                    .map(|t| LegacyLine::from_draft(t, 17))
                    .collect::<Vec<_>>(),
            ]];
            let new = [draft(date(2026, 10, 5), montant, None, None, None)];
            let groups = [Some(GroupLabel::Whole)];
            let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &groups);
            let vus = (r.duplicates.len(), r.uncertain.len());
            let attendu = if reconnu { (1, 0) } else { (0, 1) };
            assert_eq!(vus, attendu, "{anciennes:?} {montant}");
        }
        // Une telle ligne n'est jamais en base : seul le sens se calcule.
        let grande = draft(date(2026, 10, 5), Decimal::MAX, None, Some("E-1"), None);
        let grande = LegacyLine::from_draft(&grande, 17);
        for (montant, attendu) in [(dec!(78.50), true), (dec!(-78.50), false)] {
            let neuve = draft(date(2026, 10, 5), montant, None, None, None);
            let lecture = [grande.clone(), grande.clone()];
            assert_eq!(
                same_sign(&lecture, &dedup_key_from_draft(&neuve, 17)),
                attendu
            );
        }
    }

    /// Des lignes de même clé et de textes changés : celle qui porte l'identifiant cherché
    /// n'est pas cachée par une autre, d'un `id` plus petit.
    #[test]
    fn une_ancienne_ligne_se_trouve_derriere_une_autre_de_meme_cle() {
        let ligne = |e2e: Option<&str>, banque: Option<&str>, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(-100), Some("1"), e2e, banque)
        };
        let (e1, e2, b1, b2) = (Some("E-1"), Some("E-2"), Some("B-1"), Some("B-2"));
        for (cachante, cherchee, relue, groupe) in [
            ((e1, None), (e2, None), (e2, None), true),
            ((None, b1), (None, b2), (None, b2), true),
            ((e1, b2), (e2, b2), (e2, b2), true),
            ((e1, b1), (e2, None), (e2, b2), true),
            ((e1, b1), (None, b2), (e2, b2), true),
            ((e1, b1), (e2, b1), (e2, None), true),
            ((e1, b1), (e1, b2), (None, b2), true),
            ((e1, b1), (None, None), (e2, b2), false),
            ((e1, b1), (None, b1), (e2, None), false),
            ((e1, b1), (e1, None), (None, b2), false),
        ] {
            let existing: Vec<_> = [(40, cachante), (41, cherchee)]
                .map(|(id, (e, b))| (id, ligne(e, b, "ancien")))
                .iter()
                .map(|(id, t)| (*id, dedup_key_from_draft(t, 17), LineTexts::from_draft(t)))
                .collect();
            let relue = ligne(relue.0, relue.1, "relu");
            let former = [vec![vec![LegacyLine::from_draft(&relue, 17)]]];
            let new = [draft(date(2026, 10, 5), dec!(-54.20), None, None, None)];
            for groupes in [vec![], vec![Some(GroupLabel::Whole)]] {
                let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &groupes);
                let vus: Vec<i64> = r
                    .duplicates
                    .iter()
                    .map(|d| d.existing_transaction_id)
                    .collect();
                // Un groupe veut un identifiant commun.
                let attendu = if groupes.is_empty() || groupe {
                    vec![41]
                } else {
                    vec![]
                };
                assert_eq!(vus, attendu, "{cachante:?} {cherchee:?} {relue:?}");
            }
        }
    }

    /// Une écriture de 0.00 en devise étrangère ne fausse rien : le relevé s'importe.
    #[test]
    fn une_ecriture_nulle_en_autre_devise_ne_fait_rien_refuser() {
        for (montant, refuse) in [(dec!(0), false), (dec!(0.01), true), (dec!(-1), true)] {
            let mut stmt = statement_fixture(None, None);
            stmt.transactions = vec![ImportedTransaction {
                amount: montant,
                currency: "EUR".into(),
                ..fixture()
            }];
            let r = validate_currency_supported_v0_1(&stmt);
            assert_eq!(r.is_err(), refuse, "{montant}");
        }
    }

    /// Le refus d'une ligne dans une autre devise ne vaut que pour un CAMT.053 : un CSV a
    /// ses propres contrôles, et sa devise est celle du relevé.
    #[test]
    fn la_devise_d_une_ligne_ne_refuse_rien_dans_un_csv() {
        let mut stmt = statement_fixture(None, None);
        stmt.transactions[0].currency = "EUR".into();
        assert!(validate_currency_supported_v0_1(&stmt).is_err());
        stmt.source_format = SourceFormat::Csv {
            encoding: "UTF-8".into(),
            profile_name: None,
        };
        assert!(validate_currency_supported_v0_1(&stmt).is_ok());
        stmt.currency = "EUR".into();
        assert!(validate_currency_supported_v0_1(&stmt).is_err());
    }

    /// Une seule ligne en base au montant d'aujourd'hui est un doublon ordinaire, même
    /// reconnue par une référence lue autrement.
    #[test]
    fn un_doublon_au_meme_montant_ne_parle_pas_d_une_autre_lecture() {
        let ligne = |montant, e2e| draft(date(2026, 10, 5), montant, None, Some(e2e), None);
        for (ancien, attendu) in [(dec!(-54.20), None), (dec!(-56), Some(1))] {
            let t = ligne(ancien, "E-0");
            let existing = [(42, dedup_key_from_draft(&t, 17), LineTexts::from_draft(&t))];
            let former = [vec![vec![LegacyLine::from_draft(&t, 17)]]];
            let new = [ligne(dec!(-54.20), "E-1")];
            let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &[]);
            let previous = r.duplicates[0].previous.as_ref();
            assert_eq!(previous.map(|p| p.line_count), attendu);
        }
    }

    /// Une opération déjà reconnue par ses textes ne prend pas une seconde ligne de la
    /// base, celle de son ancien montant : une autre opération du fichier l'y trouve.
    #[test]
    fn une_operation_reconnue_laisse_la_ligne_de_son_ancien_montant() {
        let ligne = |montant, libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), montant, Some("R-1"), None, None)
        };
        let (neuve, ancienne) = (ligne(dec!(54.20), "Hôtel"), ligne(dec!(56), "Hôtel"));
        let existing = [(42, &neuve), (43, &ancienne)]
            .map(|(id, t)| (id, dedup_key_from_draft(t, 17), LineTexts::from_draft(t)));
        let former = [vec![vec![LegacyLine::from_draft(&ancienne, 17)]]];
        let new = [neuve, ligne(dec!(56), "Repas")];
        let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &[]);
        let trouvees = r
            .duplicates
            .iter()
            .map(|d| (d.new_index, d.existing_transaction_id));
        assert_eq!(trouvees.collect::<Vec<_>>(), [(0, 42), (1, 43)]);
        assert!(r.duplicates.iter().all(|d| d.previous.is_none()));
        assert!(r.uncertain.is_empty());
    }

    /// Un groupe de la 0.33.0 dont toutes les lignes portent la référence de l'écriture,
    /// qui est aussi celle de la ligne d'aujourd'hui.
    #[test]
    fn un_groupe_de_la_0330_sous_une_seule_reference() {
        let ligne = |libelle: &str| BankTransactionDraft {
            details: libelle.into(),
            ..draft(date(2026, 10, 5), dec!(-300), Some("N-1"), None, None)
        };
        let lignes = ["Ordre 1", "Ordre 2", "Ordre 3"].map(ligne);
        let existing: Vec<_> = (40..)
            .zip(&lignes)
            .map(|(id, t)| (id, dedup_key_from_draft(t, 17), LineTexts::from_draft(t)))
            .collect();
        let former = vec![vec![
            lignes
                .iter()
                .map(|t| LegacyLine::from_draft(t, 17))
                .collect::<Vec<_>>(),
        ]];
        let new = [ligne("Ordre 1 ; Ordre 2 ; Ordre 3")];
        let r = detect_already_imported_lines(&new, 17, &existing, &[], &former, &[]);
        assert_eq!(r.duplicates.len(), 1);
        let previous = r.duplicates[0].previous.as_ref().unwrap();
        assert_eq!((previous.line_count, previous.amount), (3, dec!(-900)));
    }

    /// Un groupe que la 0.33.0 enregistrait trois fois au total : ses trois lignes en
    /// base n'en font qu'une neuve, déjà importée. Une seule ligne juste en base est un
    /// doublon ordinaire.
    #[test]
    fn un_groupe_de_la_0330_est_reconnu_par_ses_lignes() {
        let detail = |e2e: &str| draft(date(2026, 10, 5), dec!(-300), None, Some(e2e), None);
        let neuve = draft(date(2026, 10, 5), dec!(-300), None, None, Some("LOT-1"));
        let en_base = |id, t: &BankTransactionDraft| {
            (id, dedup_key_from_draft(t, 17), LineTexts::from_draft(t))
        };
        let ids = ["e-1", "e-2", "e-3"];
        let former = vec![vec![
            ids.iter()
                .map(|e| LegacyLine::from_draft(&detail(e), 17))
                .collect::<Vec<_>>(),
        ]];
        let existing: Vec<_> = (40..)
            .zip(ids)
            .map(|(id, e)| en_base(id, &detail(e)))
            .collect();
        let new = std::slice::from_ref(&neuve);
        let r = detect_already_imported_lines(new, 17, &existing, &[], &former, &[]);
        assert_eq!(r.duplicates.len(), 1);
        assert_eq!(r.duplicates[0].existing_transaction_id, 40);
        assert_eq!(
            r.duplicates[0].previous,
            Some(PreviousReading {
                line_count: 3,
                amount: dec!(-900.00)
            })
        );

        let r = detect_already_imported_lines(new, 17, &[en_base(50, &neuve)], &[], &former, &[]);
        assert_eq!(r.duplicates[0].existing_transaction_id, 50);
        assert_eq!(r.duplicates[0].previous, None);
    }
}
