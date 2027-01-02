//! Erreurs métier du crate kesh-core.
//!
//! Chaque variante représente une violation de règle métier détectée
//! lors de la validation des types domaine.

use crate::types::Money;
use thiserror::Error;

/// Erreurs de validation des types métier kesh-core.
///
/// Les messages `Display` sont en français. `kesh-api` mappe certaines
/// variantes vers un code structuré et un message traduit via `kesh-i18n` ;
/// mais les refus de saisie d'un IBAN, d'un QR-IBAN et d'un numéro IDE
/// (`InvalidIban`, `InvalidQrIban`, `InvalidCheNumber`) sont **servis tels
/// quels** comme motif d'un `VALIDATION_ERROR` (assistant d'installation,
/// comptes bancaires), en français quelle que soit la langue (#710). Leur
/// message nomme le champ une fois (« IBAN invalide : … ») : la route ne le
/// préfixe pas une seconde fois (#832).
#[derive(Debug, Error, Clone, PartialEq)]
pub enum CoreError {
    /// L'IBAN fourni est invalide (format, longueur ou checksum incorrect).
    #[error("IBAN invalide : {0}")]
    InvalidIban(String),

    /// Le QR-IBAN fourni est invalide (IBAN invalide ou QR-IID hors plage 30000-31999).
    #[error("QR-IBAN invalide : {0}")]
    InvalidQrIban(String),

    /// Le numéro IDE (CHE) fourni est invalide (format ou checksum incorrect).
    #[error("Numéro IDE invalide : {0}")]
    InvalidCheNumber(String),

    /// Le type d'organisation ne correspond à aucun plan comptable connu.
    #[error("Type d'organisation inconnu pour le plan comptable : {0}")]
    UnknownChartType(String),

    /// Le fichier JSON du plan comptable contient des données invalides.
    #[error("Plan comptable invalide : {0}")]
    InvalidChart(String),

    /// Une écriture doit contenir au moins deux lignes (partie double).
    #[error("Écriture invalide : au moins deux lignes requises")]
    EntryNeedsTwoLines,

    /// Le libellé de l'écriture est vide ou ne contient que des espaces.
    #[error("Écriture invalide : le libellé est obligatoire")]
    EntryDescriptionEmpty,

    /// Une ligne d'écriture contient un montant négatif (non permis en
    /// saisie directe ; les avoirs sont gérés par des écritures de
    /// contre-passation dans la story 3.3 et l'epic 10).
    #[error("Écriture invalide : montant négatif non permis en saisie directe")]
    EntryNegativeAmount,

    /// Une ligne doit avoir EXACTEMENT un des deux montants (débit ou
    /// crédit) strictement positif. Les cas rejetés : les deux à zéro,
    /// les deux positifs simultanément.
    #[error("Écriture invalide : chaque ligne doit avoir soit un débit soit un crédit (exclusif)")]
    EntryLineDebitCreditExclusive,

    /// Le total des débits ne correspond pas au total des crédits.
    ///
    /// FR21 : message utilisateur construit à partir des montants par
    /// `kesh-api` via `AppError::EntryUnbalanced { debit, credit }`.
    #[error("Écriture déséquilibrée : débits={debit}, crédits={credit}")]
    EntryUnbalanced {
        /// Total des débits de l'écriture.
        debit: Money,
        /// Total des crédits de l'écriture.
        credit: Money,
    },

    /// Une écriture dont le total est zéro n'est pas persistée.
    #[error("Écriture invalide : le total ne peut pas être nul")]
    EntryZeroTotal,

    /// Le total des débits ou des crédits d'une écriture dépasse la valeur
    /// représentable (revue de code P3 de la 37-3a) : refusé, jamais paniqué.
    #[error("Écriture invalide : le total des débits ou des crédits dépasse la valeur admise")]
    EntryTotalOutOfRange,

    /// Le total d'une facture fournisseur (HT, TVA ou TTC) dépasse la valeur
    /// représentable : refusé par addition contrôlée, jamais paniqué (Story
    /// 111-1, #825). Même modèle que [`CoreError::EntryTotalOutOfRange`].
    #[error("Facture fournisseur invalide : le total dépasse la valeur admise")]
    SupplierInvoiceTotalOutOfRange,

    /// Le solde de clôture annoncé d'un relevé bancaire ne correspond pas
    /// à la somme `opening + Σ transactions` à la tolérance d'un centime
    /// près. Indique un fichier tronqué ou des transactions filtrées en
    /// amont (CR-010 #62).
    #[error(
        "solde de clôture incohérent : ouverture {opening} + somme {sum} ≠ clôture {closing} (écart {diff})"
    )]
    BankImportBalanceMismatch {
        /// Solde d'ouverture déclaré dans le relevé.
        opening: Money,
        /// Solde de clôture déclaré dans le relevé.
        closing: Money,
        /// Somme algébrique des montants de transactions extraits.
        sum: Money,
        /// Écart absolu entre `opening + sum` et `closing` (toujours positif).
        diff: Money,
    },

    /// La somme des montants d'un relevé importé dépasse ce que le calcul sait tenir.
    #[error("montants du relevé hors plage")]
    BankImportAmountOutOfRange,

    /// La devise du relevé bancaire importé n'est pas supportée par
    /// cette version (seul CHF est accepté). Le rejet vit côté `kesh-core`
    /// pour conserver `kesh-import` agnostique du périmètre fonctionnel.
    #[error("devise non supportée : {0} (seul CHF est accepté)")]
    BankImportUnsupportedCurrency(String),

    /// Le suffixe de version `SourceFormat::Camt053 { version }` ne
    /// correspond à aucune variante connue de `SourceFormatTag`. Indique
    /// un parseur émettant un suffixe inattendu — ne devrait pas survenir
    /// avec le parseur Kesh courant (limité à `001.04` et `001.08`).
    #[error("version CAMT.053 inattendue : {0}")]
    BankImportUnknownVersion(String),

    /// Ligne en devise (Story 37-3a, AC-3) : montant, cours ou CHF hors de
    /// ses bornes (échelle, valeur, signe). `line` est le rang **1-based** de
    /// la ligne dans le corps. Mappé vers HTTP 400 `FX_VALUE_OUT_OF_RANGE`.
    #[error("Ligne {line} : montant en devise, cours ou CHF hors bornes")]
    FxValueOutOfRange {
        /// Rang 1-based de la ligne.
        line: usize,
    },

    /// Ligne en devise dont le CHF calculé s'arrondit à 0 (Story 37-3a,
    /// AC-3). Mappé vers HTTP 400 `FX_LINE_ROUNDS_TO_ZERO`.
    #[error("Ligne {line} : le montant CHF calculé s'arrondit à zéro")]
    FxLineRoundsToZero {
        /// Rang 1-based de la ligne.
        line: usize,
    },

    /// Ligne en devise dont le CHF fourni (`debit + credit`) diffère de
    /// `round(montant × cours, 2)` (Story 37-3a, AC-3). Mappé vers HTTP 400
    /// `FX_AMOUNT_MISMATCH`, `details: { line, expected, provided }`.
    #[error("Ligne {line} : CHF attendu {expected}, fourni {provided}")]
    FxAmountMismatch {
        /// Rang 1-based de la ligne.
        line: usize,
        /// CHF calculé, à deux décimales.
        expected: rust_decimal::Decimal,
        /// CHF fourni.
        provided: rust_decimal::Decimal,
    },
}

impl CoreError {
    /// Retourne le code d'erreur structuré pour le mapping API.
    ///
    /// Utilisé par `kesh-api` pour construire les réponses d'erreur JSON
    /// au format `{ "error": { "code": "INVALID_IBAN", ... } }`.
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::InvalidIban(_) => "INVALID_IBAN",
            Self::InvalidQrIban(_) => "INVALID_QR_IBAN",
            Self::InvalidCheNumber(_) => "INVALID_CHE_NUMBER",
            Self::UnknownChartType(_) => "UNKNOWN_CHART_TYPE",
            Self::InvalidChart(_) => "INVALID_CHART",
            Self::EntryNeedsTwoLines => "ENTRY_NEEDS_TWO_LINES",
            Self::EntryDescriptionEmpty => "ENTRY_DESCRIPTION_EMPTY",
            Self::EntryNegativeAmount => "ENTRY_NEGATIVE_AMOUNT",
            Self::EntryLineDebitCreditExclusive => "ENTRY_LINE_DEBIT_CREDIT_EXCLUSIVE",
            Self::EntryUnbalanced { .. } => "ENTRY_UNBALANCED",
            Self::EntryZeroTotal => "ENTRY_ZERO_TOTAL",
            Self::EntryTotalOutOfRange => "ENTRY_TOTAL_OUT_OF_RANGE",
            Self::SupplierInvoiceTotalOutOfRange => "SUPPLIER_INVOICE_TOTAL_OUT_OF_RANGE",
            Self::BankImportBalanceMismatch { .. } => "BANK_IMPORT_BALANCE_MISMATCH",
            Self::BankImportAmountOutOfRange => "BANK_IMPORT_AMOUNT_OUT_OF_RANGE",
            Self::BankImportUnsupportedCurrency(_) => "BANK_IMPORT_UNSUPPORTED_CURRENCY",
            Self::BankImportUnknownVersion(_) => "BANK_IMPORT_UNKNOWN_VERSION",
            Self::FxValueOutOfRange { .. } => "FX_VALUE_OUT_OF_RANGE",
            Self::FxLineRoundsToZero { .. } => "FX_LINE_ROUNDS_TO_ZERO",
            Self::FxAmountMismatch { .. } => "FX_AMOUNT_MISMATCH",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_are_correct() {
        assert_eq!(
            CoreError::InvalidIban("test".into()).error_code(),
            "INVALID_IBAN"
        );
        assert_eq!(
            CoreError::InvalidQrIban("test".into()).error_code(),
            "INVALID_QR_IBAN"
        );
        assert_eq!(
            CoreError::InvalidCheNumber("test".into()).error_code(),
            "INVALID_CHE_NUMBER"
        );
    }

    #[test]
    fn display_messages_contain_detail() {
        let err = CoreError::InvalidIban("checksum incorrect".into());
        assert!(err.to_string().contains("checksum incorrect"));
    }

    #[test]
    fn errors_are_cloneable_and_comparable() {
        let a = CoreError::InvalidIban("test".into());
        let b = a.clone();
        assert_eq!(a, b);
    }
}
