//! Erreur centrale de l'application et mapping HTTP.
//!
//! Toutes les fonctions du crate retournent `Result<T, AppError>`.
//! Le mapping `IntoResponse` transforme chaque variante en réponse
//! HTTP avec un code d'erreur structuré et un message générique côté
//! client (les détails internes vont exclusivement au logger).

use std::sync::RwLock;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use kesh_db::errors::{
    AccountGroupReason, AccountIsMirrorReason, DbError, FxAccountField, FxAccountReason,
    MirrorReason, MirrorSourceAccount, ModificationGuard, ParentDesignation,
    RejectedRevenueAccount, RevenueAccountRejection, ReversalBlocker, SettlementCancelBlocker,
    UnvalidationBlocker,
};
use kesh_i18n::{FluentArgs, I18nBundle, Locale};
use serde::Serialize;
use thiserror::Error;

/// Bundle i18n global pour les messages d'erreur.
/// `RwLock` au lieu de `OnceLock` pour permettre la réinitialisation en tests.
static I18N: RwLock<Option<(std::sync::Arc<I18nBundle>, Locale)>> = RwLock::new(None);

/// Initialise (ou remplace) le bundle i18n global pour les messages d'erreur.
pub fn init_error_i18n(bundle: std::sync::Arc<I18nBundle>, locale: Locale) {
    let mut guard = I18N.write().expect("I18N write lock");
    *guard = Some((bundle, locale));
}

/// La réponse d'un refus, à laquelle s'ajoute `details.<cle> = valeur` — le
/// rang de l'élément visé d'un corps à plusieurs entrées. **Mécanisme
/// commun** (conversion : `details.entry`, Story 37-3b ; acquittement des
/// corrections de cours : `details.notice`, revue d'intégration de l'équipe de
/// Guy) : un refus sans `details` en reçoit (`{ cle: valeur }`), un refus qui en
/// porte les garde et y ajoute la clé. Le corps produit par l'erreur est relu,
/// complété et réécrit ; statut et en-têtes sont gardés (hors
/// `Content-Length`). Un corps qui n'est pas du JSON est rendu tel quel.
pub(crate) async fn refus_avec_detail(
    err: AppError,
    cle: &str,
    valeur: serde_json::Value,
) -> Response {
    let (mut parts, body) = err.into_response().into_parts();
    let bytes = match axum::body::to_bytes(body, 1 << 20).await {
        Ok(b) => b,
        Err(_) => {
            return AppError::Internal("corps d'un refus illisible".into()).into_response();
        }
    };
    let mut value: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => return Response::from_parts(parts, axum::body::Body::from(bytes)),
    };
    if let Some(error) = value.get_mut("error").and_then(|e| e.as_object_mut()) {
        let details = error
            .entry("details")
            .or_insert_with(|| serde_json::json!({}));
        if !details.is_object() {
            *details = serde_json::json!({});
        }
        if let Some(map) = details.as_object_mut() {
            map.insert(cle.into(), valeur);
        }
    }
    parts.headers.remove(axum::http::header::CONTENT_LENGTH);
    let body = serde_json::to_vec(&value).unwrap_or_else(|_| bytes.to_vec());
    Response::from_parts(parts, axum::body::Body::from(body))
}

/// Résout un message d'erreur via i18n, avec fallback sur le message par défaut.
///
/// Exposé `pub(crate)` pour permettre aux handlers de construire des messages
/// d'erreur localisés à la volée (ex. `InvoiceNotPdfReady` qui transporte un
/// message pré-rendu dans son payload).
pub(crate) fn t(key: &str, default: &str) -> String {
    let guard = I18N.read().expect("I18N read lock");
    match guard.as_ref() {
        Some((bundle, locale)) => bundle.format(locale, key, None),
        None => default.to_string(),
    }
}

/// Résout un message i18n avec arguments Fluent, fallback sur `default`.
///
/// ⚠️ Fluent entoure chaque variable interpolée de marques d'isolation BiDi
/// (U+2068 / U+2069), invisibles à l'écran mais **copiées** avec le texte. Un
/// message d'erreur se lit, et parfois se copie : celui du PDF figé manquant
/// (Story 25-6-b) nomme le fichier `{empreinte}.pdf` à chercher dans une
/// sauvegarde — copié avec ses marques, il ne trouverait rien. Elles sont donc
/// retirées (précédent : `routes/contacts.rs`, libellé des conditions).
/// La locale des messages de l'installation (celle de [`t_args`]), `fr-CH` sans
/// catalogue chargé : elle choisit aussi le séparateur décimal d'un taux écrit dans
/// un message (`kesh_core::accounting::vat::taux_court`).
pub(crate) fn locale_de_l_installation() -> &'static str {
    locale_des_messages().dir_name()
}

/// La [`Locale`] des messages de l'installation (celle de [`t_args`]), `FrCh`
/// sans catalogue chargé. Elle sert à écrire un pourcentage d'une notice par
/// [`kesh_core::accounting::vat_lines::format_vat_rate`] et
/// [`crate::helpers::langue_taux`] (Story 87-5a, `services::acomptes_tva`), et
/// la langue des taux du refus `VAT_NET_RATE_TECHNICAL_MISMATCH` (Story 86-1b),
/// écrits par [`taux_d_un_message`] : le nombre seul par `taux_court`, comme les
/// refus de taux hors vigueur (Story 85-9), le « % » au gabarit.
pub(crate) fn locale_des_messages() -> Locale {
    I18N.read()
        .expect("I18N read lock")
        .as_ref()
        .map(|(_, l)| *l)
        .unwrap_or(Locale::FrCh)
}

pub(crate) fn t_args(key: &str, default: &str, args: &FluentArgs<'_>) -> String {
    let guard = I18N.read().expect("I18N read lock");
    match guard.as_ref() {
        Some((bundle, locale)) => bundle
            .format(locale, key, Some(args))
            .replace(['\u{2068}', '\u{2069}'], ""),
        None => default.to_string(),
    }
}

/// Story 87-1a (AC-12) — le message d'un refus du compte différé, qui nomme le
/// rôle par son libellé de l'écran (`account-role-…`).
fn message_compte_differe(
    key: &str,
    default: &str,
    role: kesh_core::chart_of_accounts::AccountRole,
) -> String {
    let libelle = match role {
        kesh_core::chart_of_accounts::AccountRole::VatRecoverableDeferred => t(
            "account-role-vat-recoverable-deferred",
            "Impôt préalable sur dettes ouvertes",
        ),
        _ => t(
            "account-role-vat-payable-deferred",
            "TVA due sur créances ouvertes",
        ),
    };
    let mut args = FluentArgs::new();
    args.set("role", libelle);
    t_args(key, default, &args)
}

/// Story 87-2a (AC-12) — **les** `details` du refus
/// `VAT_DEFERRED_BALANCE_INCONSISTENT`, construits une fois pour la réponse HTTP
/// (règlement, solde), le `failed[]` du rapprochement et le refus du groupe :
/// `{ invoiceId | supplierInvoiceId, vatCodeId, vatCode, taxRemaining,
/// baseRemaining, reason }`, montants en chaînes décimales.
pub(crate) fn vat_deferred_balance_details(
    piece_key: &str,
    piece_id: i64,
    vat_code_id: i64,
    vat_code: &str,
    tax_remaining: rust_decimal::Decimal,
    base_remaining: rust_decimal::Decimal,
    reason: &str,
) -> serde_json::Value {
    let mut v = serde_json::json!({
        "vatCodeId": vat_code_id,
        "vatCode": vat_code,
        "taxRemaining": tax_remaining.to_string(),
        "baseRemaining": base_remaining.to_string(),
        "reason": reason,
    });
    if let Some(o) = v.as_object_mut() {
        o.insert(piece_key.to_string(), piece_id.into());
    }
    v
}

/// Story 87-6a1 (AC-1) — la clé et le repli du message de
/// `VAT_DEFERRED_BALANCE_INCONSISTENT`, aiguillés sur la pièce **et** le motif
/// (`MotifIncoherence::as_str`) : six motifs pour une facture client, quatre pour
/// une facture fournisseur (`grouped_settlement` et `wrong_side` ne s'y
/// produisent pas : `cote_de_la_ligne` range tout compte au côté de l'achat, et
/// un paiement fournisseur n'entre pas dans les restes). Un motif inconnu rend le
/// texte général de la pièce. `{ $code }` est le code lisible.
pub(crate) fn texte_differe_incoherent(
    piece: kesh_db::repositories::vat_transfert::PieceRef,
    reason: &str,
) -> (&'static str, &'static str) {
    use kesh_db::repositories::vat_transfert::PieceRef;
    match (piece, reason) {
        (PieceRef::Invoice(_), "negative_remaining") => (
            "invoices-settlement-vat-deferred-inconsistent-negative-remaining",
            "Le différé de TVA de cette facture est négatif (code { $code }) : plus de TVA a été sortie du compte différé que la facture n'en portait, et Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
        ),
        (PieceRef::Invoice(_), "tax_without_base") => (
            "invoices-settlement-vat-deferred-inconsistent-tax-without-base",
            "Il reste de la TVA différée sans base différée sur cette facture (code { $code }) : Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
        ),
        (PieceRef::Invoice(_), "base_without_tax") => (
            "invoices-settlement-vat-deferred-inconsistent-base-without-tax",
            "Il reste une base différée sans TVA différée sur cette facture (code { $code }) : Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
        ),
        (PieceRef::Invoice(_), "several_deferred_accounts") => (
            "invoices-settlement-vat-deferred-inconsistent-several-deferred-accounts",
            "La TVA différée de cette facture (code { $code }) est portée par plusieurs comptes qui ont le rôle « TVA due sur créances ouvertes » : Kesh ne sait pas lequel solder. Dans le Plan comptable (champ Rôle du compte), gardez ce rôle au compte qui porte la TVA différée de vos autres factures et retirez-le aux autres comptes ; puis, si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la et revalidez-la : Kesh réécrit ses lignes différées sur ce compte. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
        ),
        (PieceRef::Invoice(_), "wrong_side") => (
            "invoices-settlement-vat-deferred-inconsistent-wrong-side",
            "Le compte de la TVA différée de cette facture (code { $code }) n'a plus le rôle « TVA due sur créances ouvertes » : Kesh ne peut pas écrire la TVA de ce règlement. Rendez ce rôle au compte dans le Plan comptable (champ Rôle du compte), puis réglez la facture.",
        ),
        (PieceRef::Invoice(_), "grouped_settlement") => (
            "invoices-settlement-vat-deferred-inconsistent-grouped-settlement",
            "Cette facture est réglée en partie par un règlement de plusieurs factures, dont Kesh ne sait pas attribuer la TVA différée (code { $code }). Défaites ce règlement de plusieurs factures avant de régler la facture.",
        ),
        (PieceRef::Invoice(_), _) => (
            "invoices-settlement-vat-deferred-inconsistent",
            "Le différé de TVA de cette facture ne se solde pas (code { $code }) : Kesh ne peut pas écrire la TVA de ce règlement. Si la facture n'a encore ni règlement, ni avoir, ni rappel, ni envoi par courriel, ni rapprochement bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni contre-passée, ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, dévalidez-la puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la régler.",
        ),
        (PieceRef::SupplierInvoice(_), "negative_remaining") => (
            "supplier-invoices-pay-vat-deferred-inconsistent-negative-remaining",
            "Le différé de TVA de cette facture fournisseur est négatif (code { $code }) : plus d'impôt préalable a été sorti du compte différé que la facture n'en portait, et Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
        ),
        (PieceRef::SupplierInvoice(_), "tax_without_base") => (
            "supplier-invoices-pay-vat-deferred-inconsistent-tax-without-base",
            "Il reste de l'impôt préalable différé sans base différée sur cette facture fournisseur (code { $code }) : Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
        ),
        (PieceRef::SupplierInvoice(_), "base_without_tax") => (
            "supplier-invoices-pay-vat-deferred-inconsistent-base-without-tax",
            "Il reste une base différée sans impôt préalable différé sur cette facture fournisseur (code { $code }) : Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
        ),
        (PieceRef::SupplierInvoice(_), "several_deferred_accounts") => (
            "supplier-invoices-pay-vat-deferred-inconsistent-several-deferred-accounts",
            "L'impôt préalable différé de cette facture fournisseur (code { $code }) est porté par plusieurs comptes qui ont le rôle « Impôt préalable sur dettes ouvertes » : Kesh ne sait pas lequel solder. Dans le Plan comptable (champ Rôle du compte), gardez ce rôle au compte qui porte l'impôt préalable différé de vos autres factures fournisseur et retirez-le aux autres comptes ; puis, si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon et revalidez-la : Kesh réécrit ses lignes différées sur ce compte. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
        ),
        (PieceRef::SupplierInvoice(_), _) => (
            "supplier-invoices-pay-vat-deferred-inconsistent",
            "Le différé de TVA de cette facture fournisseur ne se solde pas (code { $code }) : Kesh ne peut pas écrire l'impôt préalable de ce paiement. Si la facture n'est ni retenue par un lot de paiement, ni rapprochée d'une transaction bancaire, qu'aucun changement entre contre-prestations convenues et reçues ne l'a reprise, et que son écriture n'est ni dans un exercice clos ou antérieur à un exercice clos, ni dans une période verrouillée ou déposée au décompte TVA, repassez-la en brouillon puis revalidez-la : Kesh réécrit ses lignes différées. Sinon, ou si Kesh refuse ce geste, faites vérifier ce point avant de la payer.",
        ),
    }
}

/// Code stable d'une raison de refus de compte de produit, exposé dans
/// `details.rejected[].reason` (Story 16-1a). Non traduit — c'est un
/// discriminant machine, le texte lisible est dans `message`.
fn revenue_account_rejection_code(reason: RevenueAccountRejection) -> &'static str {
    match reason {
        RevenueAccountRejection::UnknownOrCrossCompany => "UNKNOWN_OR_CROSS_COMPANY",
        RevenueAccountRejection::Inactive => "INACTIVE",
        RevenueAccountRejection::NotRevenue => "NOT_REVENUE",
        RevenueAccountRejection::NotPostable => "NOT_POSTABLE",
    }
}

/// Compose la partie variable du message d'erreur des comptes de produit de
/// ligne (Story 16-1a, D6) : un fragment localisé **par site en défaut**,
/// joints par « ; ».
///
/// Chaque fragment nomme son sujet — « Ligne 3 », ou « le compte de produit par
/// défaut de la société » quand aucune ligne ne porte le compte (AC8-bis) —
/// puis la raison. Tous les sites sont listés : quand un compte partagé est
/// archivé, plusieurs lignes tombent ensemble, et n'en nommer qu'une imposerait
/// autant d'allers-retours que de lignes fautives.
fn format_rejected_revenue_accounts(rejected: &[RejectedRevenueAccount]) -> String {
    rejected
        .iter()
        .map(|r| {
            let subject = match r.line_number {
                Some(n) => {
                    let fallback = format!("Ligne {n}");
                    let mut args = FluentArgs::new();
                    args.set("line", n);
                    t_args("invoice-line-account-subject-line", &fallback, &args)
                }
                None => t(
                    "invoice-line-account-subject-default",
                    "le compte de produit par défaut de la société",
                ),
            };
            let number = r.account_number.clone().unwrap_or_default();
            let (key, fallback) = match r.reason {
                RevenueAccountRejection::UnknownOrCrossCompany => (
                    "invoice-line-account-unknown",
                    format!(
                        "{subject} : le compte sélectionné est introuvable ou n'appartient pas à cette société"
                    ),
                ),
                RevenueAccountRejection::Inactive => (
                    "invoice-line-account-inactive",
                    format!("{subject} : le compte {number} est archivé"),
                ),
                RevenueAccountRejection::NotRevenue => (
                    "invoice-line-account-not-revenue",
                    format!("{subject} : le compte {number} n'est pas un compte de produit"),
                ),
                // La condition du variant est « non imputable **et** différent
                // du compte par défaut » (exemption D3-bis). Ne PAS mentionner
                // le défaut dans le message : « n'est plus le défaut »
                // présupposerait qu'il l'a été, ce qui est faux dans le cas
                // courant — un compte que l'utilisateur vient de choisir et qui
                // n'a jamais été le défaut de la société.
                RevenueAccountRejection::NotPostable => (
                    "invoice-line-account-not-postable",
                    format!(
                        "{subject} : le compte {number} n'est pas imputable — choisissez un autre compte"
                    ),
                ),
            };
            let mut args = FluentArgs::new();
            args.set("subject", subject.clone());
            args.set("number", number);
            t_args(key, &fallback, &args)
        })
        .collect::<Vec<_>>()
        .join(" ; ")
}

/// Pourquoi un PDF figé disparu ne se rend pas, et ce qui le répare : un message
/// par cas (Stories 25-6-b et 115-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifPdfDisparu {
    /// PDF de Kesh, facture validée : restaurer, ou refiger.
    Refigeable,
    /// PDF de Kesh, facture annulée : restaurer seulement.
    Annulee,
    /// PDF d'origine : restaurer, ou joindre de nouveau le même fichier.
    Original,
}

impl MotifPdfDisparu {
    fn message(self, sha256: String) -> String {
        let (key, fallback) = match self {
            Self::Refigeable => (
                "error-invoice-pdf-gone",
                format!(
                    "Le PDF émis de cette facture est introuvable : le fichier {sha256}.pdf manque dans le répertoire des documents (KESH_DOCUMENTS_DIR). Un administrateur peut le restaurer depuis la sauvegarde de ce répertoire ; à défaut, il peut refiger la facture."
                ),
            ),
            Self::Annulee => (
                "error-invoice-pdf-gone-cancelled",
                format!(
                    "Le PDF émis de cette facture annulée est introuvable : le fichier {sha256}.pdf manque dans le répertoire des documents (KESH_DOCUMENTS_DIR). Seule sa restauration depuis la sauvegarde de ce répertoire le répare."
                ),
            ),
            Self::Original => (
                "error-invoice-pdf-gone-original",
                format!(
                    "Le PDF d’origine de cette facture est introuvable : le fichier {sha256}.pdf manque dans le répertoire des documents (KESH_DOCUMENTS_DIR). Un administrateur peut le restaurer depuis la sauvegarde ; un comptable ou un administrateur peut aussi joindre de nouveau le même fichier (un brouillon se valide d’abord)."
                ),
            ),
        };
        let mut args = FluentArgs::new();
        args.set("sha256", sha256);
        t_args(key, &fallback, &args)
    }
}

/// Le geste refusé par un gel et sa cause (Story 41-4a) : un message par cas,
/// qui dit quoi faire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotifGelPiece {
    /// Joindre ou rattacher : un compte de l'écriture est gelé complètement.
    JoindreCompteGele {
        compte: String,
        jusqu_au: chrono::NaiveDate,
    },
    EffacerExerciceClos {
        exercice: String,
    },
    EffacerExercicePosterieurClos {
        exercice: String,
    },
    EffacerPeriodeVerrouillee {
        jusqu_au: chrono::NaiveDate,
    },
    EffacerCompteGele {
        compte: String,
        jusqu_au: chrono::NaiveDate,
    },
}

impl MotifGelPiece {
    /// Le message, dates en forme suisse.
    fn message(&self) -> String {
        let mut args = FluentArgs::new();
        match self {
            Self::JoindreCompteGele { compte, jusqu_au } => {
                let jour = kesh_i18n::format_date(jusqu_au);
                let fallback = format!(
                    "Le compte {compte} est gelé complètement jusqu’au {jour} : aucune pièce ne se joint à une écriture qui le porte, ni à sa facture. Un administrateur peut lever le gel."
                );
                args.set("account", compte.clone());
                args.set("through", jour);
                t_args(
                    "error-journal-entry-document-frozen-attach-account",
                    &fallback,
                    &args,
                )
            }
            Self::EffacerExerciceClos { exercice } => {
                let fallback = format!(
                    "« {exercice} » est clôturé : cette pièce ne s’efface plus, ni ne se remplace. Pour le permettre, un administrateur rouvre d’abord les exercices clôturés jusqu’à celui-ci, en commençant par le plus récent."
                );
                args.set("name", exercice.clone());
                t_args(
                    "error-journal-entry-document-frozen-delete-fiscal-year",
                    &fallback,
                    &args,
                )
            }
            Self::EffacerExercicePosterieurClos { exercice } => {
                let fallback = format!(
                    "« {exercice} », exercice postérieur, est clôturé : cette pièce ne s’efface plus, ni ne se remplace. Pour le permettre, un administrateur rouvre d’abord les exercices postérieurs clôturés, en commençant par le plus récent."
                );
                args.set("name", exercice.clone());
                t_args(
                    "error-journal-entry-document-frozen-delete-later-fiscal-year",
                    &fallback,
                    &args,
                )
            }
            Self::EffacerPeriodeVerrouillee { jusqu_au } => {
                let jour = kesh_i18n::format_date(jusqu_au);
                let fallback = format!(
                    "Les écritures sont verrouillées jusqu’au {jour} : cette pièce ne s’efface plus, ni ne se remplace. Pour le permettre, un administrateur déverrouille d’abord la période."
                );
                args.set("through", jour);
                t_args(
                    "error-journal-entry-document-frozen-delete-period",
                    &fallback,
                    &args,
                )
            }
            Self::EffacerCompteGele { compte, jusqu_au } => {
                let jour = kesh_i18n::format_date(jusqu_au);
                let fallback = format!(
                    "Le compte {compte} est gelé complètement jusqu’au {jour} : cette pièce ne s’efface plus, ni ne se remplace. Pour le permettre, un administrateur lève d’abord le gel."
                );
                args.set("account", compte.clone());
                args.set("through", jour);
                t_args(
                    "error-journal-entry-document-frozen-delete-account",
                    &fallback,
                    &args,
                )
            }
        }
    }
}

/// Ce qui rend un formulaire de pièce irrecevable (Story 41-4a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotifPieceInvalide {
    /// Le fichier n'a aucun octet.
    Vide,
    /// Le champ `file` manque.
    Absent,
    /// Le champ `file` est donné plus d'une fois.
    Repete,
    /// Un autre champ que `file` ; `None` s'il n'a pas de nom.
    ChampInconnu(Option<String>),
    /// `multipart` absent ou illisible.
    Illisible,
}

impl MotifPieceInvalide {
    /// Le champ en cause, pour `details.field`.
    fn champ(&self) -> Option<&str> {
        match self {
            Self::Vide | Self::Absent | Self::Repete => Some("file"),
            Self::ChampInconnu(nom) => nom.as_deref(),
            Self::Illisible => None,
        }
    }

    fn message(&self) -> String {
        match self {
            Self::Vide => t(
                "error-journal-entry-document-invalid-empty",
                "Le fichier est vide : choisissez un autre fichier.",
            ),
            Self::Absent => t(
                "error-journal-entry-document-invalid-missing",
                "Aucun fichier reçu : la requête doit porter un fichier, dans le champ « file ».",
            ),
            Self::Repete => t(
                "error-journal-entry-document-invalid-repeated",
                "Plusieurs fichiers reçus : n’en joignez qu’un à la fois.",
            ),
            Self::ChampInconnu(_) => t(
                "error-journal-entry-document-invalid-unknown-field",
                "La requête porte un champ inconnu : seul le champ « file » est attendu.",
            ),
            Self::Illisible => t(
                "error-journal-entry-document-invalid-unreadable",
                "Le fichier n’a pas pu être lu dans la requête : envoyez-le de nouveau.",
            ),
        }
    }
}

/// Erreurs applicatives de kesh-api.
#[derive(Debug, Error)]
pub enum AppError {
    /// Identifiants invalides au login (username inconnu, mot de passe
    /// incorrect, user inactif) — message générique pour éviter toute
    /// énumération d'utilisateurs.
    #[error("Identifiants invalides")]
    InvalidCredentials,

    /// JWT manquant, mal formé, expiré ou signature invalide.
    /// Le `String` porte le détail pour les logs, jamais le client.
    #[error("Non authentifié : {0}")]
    Unauthenticated(String),

    /// Erreur de validation des données entrantes (400).
    #[error("Validation : {0}")]
    Validation(String),

    /// Erreur interne du serveur (bug, PHC mal formé, config invalide).
    #[error("Erreur interne : {0}")]
    Internal(String),

    /// Erreur remontée depuis la couche de persistance `kesh-db`.
    ///
    /// Le `#[from]` est légitime ici : la classification
    /// sqlx::Error → DbError a déjà eu lieu au niveau kesh-db. On se
    /// contente de wrapper pour le mapping HTTP.
    #[error("Erreur base de données : {0}")]
    Database(#[from] DbError),

    // --- Story 1.7 ---
    /// Accès interdit — rôle insuffisant (403).
    #[error("Accès interdit")]
    Forbidden,

    // --- Story 14-2 ---
    /// Transition d'état métier interdite avec **message client distinct** (409
    /// `ILLEGAL_STATE_TRANSITION`). Contrairement à
    /// `AppError::Database(DbError::IllegalStateTransition)` — dont le `Display`
    /// est log-only et produit un message générique figé —, le `String` porté
    /// ici est **déjà localisé** (construit via `t(...)` au mapper) et rendu
    /// tel quel au client. Cohérent avec le précédent `AppError::Validation`
    /// (que `map_create_error` construit déjà via `Validation(t(...))`).
    ///
    /// Utilisé par `map_reopen_error` (Story 14-2, D7) pour distinguer les deux
    /// conflits de réouverture (« déjà ouvert » vs garde LIFO) qui partagent le
    /// code machine mais ont des messages utilisateur distincts.
    #[error("Transition d'état interdite : {0}")]
    IllegalState(String),

    // --- Story 17-2a — API externe à clé PAT (#100) ---
    /// Une clé API `scope='read'` tente une méthode HTTP mutante
    /// (POST/PUT/PATCH/DELETE) → `403` code `API_KEY_READ_ONLY` (DC3/AC6).
    /// Rejet global en amont (méthode HTTP) — jamais encapsulé en
    /// `FailedProposal` sur les endpoints batch (F-OPUS-7, exception
    /// « 403 RBAC global » du §Pattern batch).
    #[error("Clé API en lecture seule")]
    ApiKeyReadOnly,

    /// Une requête authentifiée par PAT tente d'accéder aux routes de gestion
    /// des clés (`/settings/api-keys`) → `403` code
    /// `API_KEY_MANAGEMENT_FORBIDDEN` (DC6/AC7). Même une clé `read-write` ne
    /// peut pas lister/créer/révoquer des clés (anti auto-propagation d'une
    /// clé fuitée). Gestion réservée à la session JWT cookie (UI web).
    #[error("Gestion des clés API interdite via clé API")]
    ApiKeyManagementForbidden,

    // --- Story 22-4a — un PAT n'atteint aucune route d'administration (#167) ---
    /// Une requête authentifiée par PAT atteint une route `require_admin_role`
    /// → `403` code `API_KEY_ADMIN_FORBIDDEN`.
    ///
    /// **Distincte de [`AppError::ApiKeyManagementForbidden`] à dessein** (D2) :
    /// réutiliser celle-ci pour « vous ne pouvez pas rouvrir un exercice avec un
    /// jeton » mentirait à l'appelant, son message parlant de gestion de clés.
    /// Les deux coexistent — la gestion des clés vit dans `comptable_routes` et
    /// garde son propre code (D5).
    ///
    /// Rendue par la couche `require_not_pat` posée sur `admin_routes`, donc
    /// **avant** le handler, quel que soit le rôle du créateur de la clé (D6).
    #[error("Administration interdite via clé API")]
    ApiKeyAdminForbidden,

    // --- Story 27-1 — une opération fermée aux clés d'API (#632) ---
    /// Une requête authentifiée par clé d'API (`read-write` : une clé `read`
    /// est arrêtée avant, `API_KEY_READ_ONLY`) atteint une opération réservée
    /// aux sessions ouvertes dans le navigateur → `403` code
    /// `API_KEY_OPERATION_FORBIDDEN`. Aujourd'hui : la suppression d'un import
    /// bancaire (`DELETE /api/v1/bank-imports/{id}`, décision du Project Lead
    /// du 2026-10-12, C-27-1-16), qui se fait à l'interface web, et le
    /// changement de mot de passe (`PUT /api/v1/auth/password`, Story 33-7,
    /// décision du 2026-11-06), qui n'a pas encore d'écran, et la création de
    /// groupes du plan (`POST /api/v1/accounts/groups`, Story 46-5a, décision
    /// du 2026-11-22, Q9), qui se fait à l'écran du plan, de même que la pose en
    /// lot des codes TVA par défaut (`POST /api/v1/accounts/vat-defaults`, Story
    /// 82-3a : elle reste réservée à la session) ; et le téléchargement
    /// par l'API des transactions PayPal (`/api/v1/paypal-downloads*`, Epic 38)
    /// et des versements Stripe (`/api/v1/stripe-downloads*`, Epic 40), qui
    /// servent un secret de l'Administrateur à sa seule session. D'où un message
    /// qui ne renvoie pas à l'interface web (revue P2 de la 33-7, M1).
    ///
    /// **Distincte des deux précédentes à dessein** (doctrine D2 de la 22-4a) :
    /// [`AppError::ApiKeyManagementForbidden`] parle de gestion de clés,
    /// [`AppError::ApiKeyAdminForbidden`] de routes d'administration — or ces
    /// opérations n'en sont pas. Rendue par le handler lui-même
    /// (pas de `require_not_pat`, dont la garde d'`admin_pat_denied_e2e`
    /// interdit un second consommateur).
    #[error("Opération interdite via clé API")]
    ApiKeyOperationForbidden,

    /// L'administrateur tente de désactiver son propre compte (400).
    #[error("Impossible de désactiver son propre compte")]
    CannotDisableSelf,

    /// Tentative de désactivation du dernier administrateur actif (400).
    #[error("Impossible de désactiver le dernier administrateur")]
    CannotDisableLastAdmin,

    // --- Story v011-5 — onboarding self-service ---
    /// **Story v011-5 (AC #13 / 423 Locked)** : la table `users` est vide,
    /// le frontend doit rediriger vers `/setup` pour créer le 1er admin.
    /// Émis par `require_auth` middleware quand `state.users_exist.load() == false`.
    /// Code client `SETUP_REQUIRED`, HTTP 423 Locked (distinct du 401 « pas
    /// authentifié » — permet au frontend de distinguer « pas connecté » de
    /// « pas encore configuré »).
    #[error("Configuration initiale requise")]
    SetupRequired,

    /// **Story v011-5 (AC #10 / 410 Gone)** : `POST /api/v1/setup/admin`
    /// appelé après qu'un admin a déjà été créé (auto-disable). Code client
    /// `SETUP_ALREADY_COMPLETE`, HTTP 410 Gone. Le frontend redirige vers
    /// `/login` à la réception (cf. AC #17).
    #[error("Compte administrateur déjà créé")]
    SetupAlreadyComplete,

    // --- Story 16-2a (#144) ---
    /// Compte de produit invalide sur une **fiche produit** du catalogue.
    ///
    /// Variante dédiée, et non `AppError::Validation` — décision **D10**.
    /// Deux raisons, chacune suffisante :
    ///
    /// 1. `Validation` rend un code **figé** à `VALIDATION_ERROR`
    ///    (cf. son bras d'`IntoResponse`), il n'y a nulle part où glisser
    ///    `PRODUCT_REVENUE_ACCOUNT_INVALID` qu'exige l'AC-A3 ;
    /// 2. la seule autre voie du dépôt vers un code spécifique sur ce sujet
    ///    passe par `DbError::InvalidRevenueAccounts` — c'est-à-dire la couche
    ///    repository, que **D4** interdit puisque la validation doit rester à
    ///    la route pour disposer de l'état antérieur.
    ///
    /// Le motif réutilise [`RevenueAccountRejection`] : l'enum n'est jamais
    /// dupliquée. Le sujet, lui, est propre à cette variante — le formateur
    /// `format_rejected_revenue_accounts` choisit le sien par `match` sur un
    /// `Option<i32>`, structure qui n'admet pas de troisième cas.
    #[error("Compte de produit invalide sur la fiche produit")]
    ProductRevenueAccountInvalid(RevenueAccountRejection),

    /// Story 80-1a — **la** variante de tous les refus de la fiche de bail
    /// (codes `LEASE_*`), qu'ils viennent de `kesh-core`, de la route ou du
    /// dépôt ([`LeaseError`]).
    #[error("Fiche de bail refusée : {0:?}")]
    Lease(LeaseError),

    /// Story 80-4a — un champ d'un immeuble ou d'un objet hors de ses bornes
    /// (`BUILDING_FIELD_INVALID`, `BUILDING_UNIT_FIELD_INVALID`).
    #[error("Champ d'un immeuble ou d'un objet refusé : {0:?}")]
    BuildingRule(kesh_core::buildings::BuildingRuleError),

    /// Story 70-1a (#1832, F7) — `productType` n'est pas un code de
    /// `kesh_core::products::ProductType` (400 `PRODUCT_TYPE_UNKNOWN`). Le
    /// `String` porte le code reçu, pour les logs.
    #[error("Type d'article inconnu : {0}")]
    ProductTypeUnknown(String),

    // --- Story 1.6 ---
    /// Rate limiting déclenché : trop de tentatives de login depuis cette IP.
    /// `retry_after` = secondes avant déblocage, transmis dans le header `Retry-After`.
    #[error("Rate limited, retry after {retry_after}s")]
    RateLimited { retry_after: u64 },

    /// Refresh token invalide (expiré, révoqué, inconnu, user inactif).
    /// Code client unique `INVALID_REFRESH_TOKEN` (anti-enumeration).
    /// Le `String` porte le détail pour les logs serveur.
    #[error("Refresh token invalide : {0}")]
    InvalidRefreshToken(String),

    // --- Story 2.2 ---
    /// Tentative de progression sur un step d'onboarding déjà complété (400).
    #[error("Étape d'onboarding déjà complétée")]
    OnboardingStepAlreadyCompleted,

    /// Reset d'onboarding refusé par policy : démonstration au-delà de l'étape 2
    /// sans le drapeau `KESH_PRODUCTION_RESET` (sortir d'une démonstration
    /// l'exige), ou installation de production au-delà de l'étape 2 (drapeau
    /// posé ou non). Distinct de `OnboardingStepAlreadyCompleted`
    /// pour donner un signal actionnable au client (cf. Story 7-1, P6-L8).
    /// HTTP 403 Forbidden — code unique `ONBOARDING_RESET_FORBIDDEN`.
    #[error("Reset d'onboarding refusé par la configuration (production)")]
    OnboardingResetForbidden,

    // --- Story 3.2 ---
    /// Écriture comptable déséquilibrée (FR21).
    /// Les totaux (format string décimal) sont inclus dans le message
    /// client pour respecter exactement le wording du PRD.
    #[error("Écriture déséquilibrée : débits={debit}, crédits={credit}")]
    EntryUnbalanced {
        /// Total des débits formaté en string décimal.
        debit: String,
        /// Total des crédits formaté en string décimal.
        credit: String,
    },

    /// Aucun exercice comptable n'existe pour la date fournie.
    /// À distinguer de `FiscalYearClosed` pour l'UX : le message invite
    /// l'utilisateur à créer un exercice plutôt qu'à chercher un exercice
    /// existant fermé.
    #[error("Aucun exercice pour la date {date}")]
    NoFiscalYear {
        /// Date au format ISO (YYYY-MM-DD).
        date: String,
    },

    /// L'exercice pour cette date est clôturé (FR24, CO art. 957-964).
    /// Aucune écriture ne peut être ajoutée ou modifiée dans un exercice clos.
    #[error("Exercice clôturé pour la date {date}")]
    FiscalYearClosed {
        /// Date au format ISO (YYYY-MM-DD).
        date: String,
    },

    /// La nouvelle date d'une écriture ne tombe pas dans l'exercice courant
    /// de l'entité (story 3.3). Empêche le déplacement cross-exercice via
    /// simple édition.
    #[error("Date hors exercice courant : {date}")]
    DateOutsideFiscalYear {
        /// Date au format ISO (YYYY-MM-DD).
        date: String,
    },

    /// Story 15-12a (#543, choix C-15-12a-1) — la **création** d'un exercice est
    /// refusée : un exercice postérieur à sa date de début est clôturé. Même
    /// code, même statut et mêmes `details` que `DbError::LaterFiscalYearClosed`
    /// (`400 LATER_FISCAL_YEAR_CLOSED`), mais un message **propre à la création**
    /// (`error-fiscal-year-create-later-closed`) : celui des écritures conseille
    /// une contre-passation, qui n'a pas d'objet ici. Produite par
    /// `routes::fiscal_years::map_create_error`.
    #[error("Exercice postérieur {fiscal_year_name} clôturé — création refusée")]
    FiscalYearBeforeClosedYear {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },

    /// Story 37-1 (D-CR7-2) — la **création** d'un exercice est refusée, dans
    /// une société multi-devises : un exercice postérieur est mono-devise
    /// (clos à l'activation). `400 LATER_FISCAL_YEAR_MONO_CURRENCY`, mêmes
    /// `details` que [`AppError::FiscalYearBeforeClosedYear`] (même gabarit de
    /// réponse), message `error-fiscal-year-create-later-mono-currency`.
    /// Produite par `routes::fiscal_years::map_create_error`.
    #[error("Exercice postérieur {fiscal_year_name} mono-devise — création refusée")]
    FiscalYearBeforeMonoCurrencyYear {
        fiscal_year_id: i64,
        fiscal_year_name: String,
    },

    // --- Story 4.1 ---
    /// Un contact avec ce numéro IDE (CHE) existe déjà dans la même company.
    /// Code client dédié (`IDE_ALREADY_EXISTS`) pour UX précise côté form,
    /// distinct du générique `RESOURCE_CONFLICT` (autres UniqueConstraintViolation).
    /// Le `String` porte le message i18n prêt à afficher.
    #[error("{0}")]
    IdeAlreadyExists(String),

    // --- Story 16-3b (#151) ---
    /// Un contact ACTIF de la même company porte déjà ce numéro de client.
    /// Même nature que `IdeAlreadyExists` — unicité par société sur la même
    /// table — donc **même code HTTP (409)**, avec son propre code client pour
    /// que le formulaire puisse afficher un message dédié.
    #[error("{0}")]
    ClientNumberAlreadyExists(String),

    // --- Story 5.3 — génération PDF QR Bill ---
    /// La facture n'est pas validée : pas de PDF émis, d'envoi, de rappel ni de
    /// PDF d'origine (400). Le message vaut pour tous ces gestes.
    #[error("Facture non validée")]
    InvoiceNotValidated,

    // --- Story 25-6-b (#387) — le PDF figé ---
    /// La facture est annulée par un avoir — pendant le rendu de son PDF, ou
    /// avant un refigeage : rien n'a été figé (400, sur le patron
    /// d'[`Self::InvoiceNotValidated`]).
    #[error("Facture annulée")]
    InvoiceCancelled,

    /// Le PDF figé est référencé mais son fichier manque sous
    /// `KESH_DOCUMENTS_DIR` (410). Jamais régénéré en silence : ce serait
    /// fabriquer une pièce qui n'a pas été émise. Porte l'empreinte, que le
    /// message nomme.
    #[error("PDF figé introuvable : {sha256}.pdf")]
    InvoicePdfGone {
        sha256: String,
        /// Ce qui le répare : le message ne propose que cela.
        motif: MotifPdfDisparu,
    },

    // --- Story 115-1 (#1609) — le PDF d'origine ---
    /// Le fichier donné comme PDF d'origine n'est pas un PDF (400).
    #[error("PDF d'origine : le fichier n'est pas un PDF")]
    InvoiceOriginalPdfInvalid,

    /// Kesh a envoyé la facture par e-mail (409) : le PDF envoyé est le document
    /// émis, un autre le contredirait.
    #[error("PDF d'origine refusé : facture envoyée par Kesh")]
    InvoiceOriginalPdfEmailed,

    /// La facture a déjà un autre PDF, et son remplacement n'est pas demandé (409).
    #[error("PDF d'origine refusé : un autre PDF est présent")]
    InvoiceOriginalPdfDifferent,

    /// Kesh devrait rendre le PDF d'une facture émise hors de Kesh (409) : il
    /// ne le fait jamais.
    #[error("PDF d'origine absent")]
    InvoiceOriginalPdfMissing,

    // --- Story 115-3b (#1609) — créer une facture émise ailleurs ---
    /// Le numéro donné est hors de sa règle : longueur, caractère invisible, chiffre
    /// autre que 0 à 9, signe refusé par la QR-facture (400). Porte la phrase montrée,
    /// que l'écran place sous le champ du numéro.
    #[error("{0}")]
    InvoiceExternalNumberInvalid(String),

    /// Le numéro donné est celui d'une facture de Kesh, ou d'une autre demande
    /// (409). La même demande n'y arrive pas : elle rend sa facture, `200`.
    #[error("numéro déjà pris par la facture {invoice_id}")]
    InvoiceExternalNumberTaken { invoice_id: i64 },

    /// Le format de Kesh donnerait ce numéro à une prochaine facture (409) :
    /// l'accepter arrêterait la facturation le jour où Kesh y arrive.
    #[error("numéro {number} dans la suite du format {format}")]
    InvoiceExternalNumberInSequence { number: String, format: String },

    /// La facture a changé deux fois de suite pendant le rendu de son PDF
    /// (409) : rien n'a été figé, l'utilisateur réessaie.
    #[error("Facture modifiée pendant le rendu du PDF")]
    InvoiceChanged,

    /// Refigeage refusé : le fichier du PDF figé est présent (409) — on ne
    /// remplace pas un document qui existe.
    #[error("PDF figé présent")]
    InvoicePdfPresent,

    /// Refigeage refusé : la facture n'a pas de PDF figé (409) — son
    /// prochain rendu la figera.
    #[error("PDF non figé")]
    InvoicePdfNotFrozen,

    /// Refigeage refusé : le fichier est présent mais son empreinte ne
    /// correspond plus (409). Un fichier altéré se diagnostique, il ne se
    /// recouvre pas d'un nouveau document. À la **lecture**, la même
    /// altération répond 500 (`Internal`), rien n'est servi.
    #[error("PDF figé altéré")]
    InvoicePdfIntegrity,

    /// Un pré-requis applicatif manque pour générer le PDF : adresse contact,
    /// compte bancaire primary, IBAN invalide, etc. Le `String` contient la
    /// description i18n renvoyée au client.
    #[error("Facture non prête pour PDF : {0}")]
    InvoiceNotPdfReady(String),

    /// fix-1374 (#1374, D9 à D11) — refus **au rendu** (`400 INVOICE_TOO_MANY_LINES_FOR_PDF`)
    /// du seul cas que la pagination ne sait pas traiter : une ligne plus haute qu'une page
    /// entière (un commentaire fait surtout de lignes vides, ou une désignation). Une ligne ne se coupe jamais
    /// entre deux pages. La phrase est **neutre** (ni numéro, ni extrait, ni mention facture
    /// ou avoir : elle sert la facture, le rappel et l'avoir) ; `details { line, rowsNeeded,
    /// rowsAvailable }` porte le diagnostic.
    #[error("Ligne {ligne} plus haute qu'une page du PDF : {besoin} lignes, {place} offertes")]
    InvoiceTooManyLinesForPdf {
        /// Rang de la ligne dans la pièce, 1 = la première.
        ligne: usize,
        /// Lignes imprimées qu'elle demande.
        besoin: usize,
        /// Lignes imprimées qu'offre une page de suite.
        place: usize,
    },

    /// Story 49-4a (#1364, D3), réduite par fix-1374 (D10, D11) — refus **à la validation**
    /// d'un brouillon dont une ligne est plus haute qu'une page de son PDF (`400
    /// INVOICE_LINES_DO_NOT_FIT_PDF`), quand il se corrige encore. La phrase nomme la ligne
    /// (`ligne`) et le début de son texte (`extrait`), que l'éditeur ne numérote pas ;
    /// `details { line, rowsNeeded, rowsAvailable }` comme au rendu.
    #[error("Ligne {ligne} hors de la page du PDF : {besoin} lignes demandées, {place} offertes")]
    InvoiceLinesDoNotFitPdf {
        /// Rang de la ligne dans la pièce, 1 = la première.
        ligne: usize,
        /// Début du texte de la ligne (première ligne non vide, 30 caractères au plus).
        extrait: String,
        /// Lignes imprimées qu'elle demande.
        besoin: usize,
        /// Lignes imprimées qu'offre une page de suite.
        place: usize,
    },

    /// En-tête du PDF (émetteur + destinataire) débordant sur le tableau des
    /// lignes — Story 16-3a (#151).
    ///
    /// ⚠️ **Variante DÉDIÉE, et non `Validation`.** L'écran de facture résout le
    /// message par une **liste blanche fermée de codes** (`PDF_ERROR_KEYS`) :
    /// un `VALIDATION_ERROR` n'y figure pas et retombe sur « Erreur lors du
    /// téléchargement du PDF », **jetant le message soigné**. C'est le patron
    /// d'`InvoiceTooManyLinesForPdf` ci-dessus qu'il faut suivre — sans quoi les
    /// quatre traductions sont mortes sur ce chemin, alors que le manuel promet
    /// un message explicite. *(Revue de code, passe 3.)*
    #[error("En-tête du PDF trop haut pour la page")]
    InvoicePdfHeaderOverflow,

    /// Échec interne de la génération PDF (bug crate, I/O). Le détail est
    /// loggé mais jamais exposé au client (500).
    #[error("Échec génération PDF : {0}")]
    PdfGenerationFailed(String),

    /// Story 9-2a + Pass 1 code-review H1 — Échec interne de la génération CSV
    /// (bug crate `csv`, I/O flush, BOM write). Variant dédié pour i18n message
    /// client utile (« Échec génération CSV » au lieu du « Échec génération PDF »
    /// affiché à tort par le mapping initial). Code HTTP 500, i18n key
    /// `error-csv-generation-failed`. Le détail est loggé mais jamais exposé
    /// au client.
    #[error("Échec génération CSV : {0}")]
    CsvGenerationFailed(String),

    /// Story 9-2b §error-variant — Échec interne du packaging ZIP de l'export
    /// global souveraineté (sérialisation CSV per-table, calcul SHA-256,
    /// écriture ZIP, panne pool DB). Distinct de [`AppError::CsvGenerationFailed`]
    /// car la sémantique côté client est différente (export ZIP ≠ export CSV
    /// d'un rapport). HTTP 500, i18n key `error-global-export-failed`. Le
    /// détail est loggé (ops debug) mais jamais exposé en HTTP body (UX-DR38 :
    /// message client générique actionable + diagnostic serveur).
    #[error("Échec génération export global : {0}")]
    GlobalExportFailed(String),

    /// Story 17-3a — échec de génération du `.keshbackup` (export complet
    /// d'installation : sérialisation NDJSON des 22 tables, SHA-256, ZIP,
    /// panne pool DB, IO fichier temporaire). HTTP 500, i18n key
    /// `error-admin-full-export-failed`. Détail loggé, jamais exposé en HTTP body.
    #[error("Échec génération export installation : {0}")]
    AdminFullExportFailed(String),

    /// Story 17-3c — échec de l'**import** complet d'installation **après**
    /// l'écriture réussie de la sauvegarde pré-import (écriture des pièces
    /// dans le dossier des documents — Story 31-1a, avant tout remplacement
    /// des tables —, panne DB pendant le restore transactionnel, rejeu des
    /// backfills, dataset source sans aucun compte Admin, commit). HTTP 500 ;
    /// la destination reste intacte
    /// (rollback) et la sauvegarde pré-import existe. Story 15-13b (#576) : un
    /// échec **antérieur** à la sauvegarde rend `AdminPreImportBackupFailed`.
    /// ⚠️ Cette variante est encore **construite** avant la sauvegarde par
    /// `admin_backup::import::check_schema_compat` (lecture du schéma) : c'est
    /// la **conversion à l'appel** (`routes::admin::avant_sauvegarde`) qui la
    /// change en `AdminPreImportBackupFailed` — tout nouvel appelant d'avant
    /// sauvegarde doit la reprendre (revue P1, A-3).
    /// Détail loggé, jamais exposé en HTTP body.
    #[error("Échec import installation : {0}")]
    AdminFullImportFailed(String),

    /// Story 15-13b (#576) — échec de l'import d'installation **avant** que la
    /// sauvegarde de sécurité soit sur disque : transaction, verrou, lecture du
    /// schéma ou des données, création du dossier, écriture du fichier — et,
    /// depuis la Story 31-1a, réception de l'envoi dans le dossier. Rien
    /// n'a été supprimé et **aucune sauvegarde n'existe** : le message ne la
    /// promet pas, et nomme les deux pistes (dossier de sauvegarde, base de
    /// données). HTTP 500, code `ADMIN_PRE_IMPORT_BACKUP_FAILED`, clé
    /// `error-admin-pre-import-backup-failed`. Détail loggé, jamais exposé.
    #[error("Échec sauvegarde pré-import : {0}")]
    AdminPreImportBackupFailed(String),

    /// Story 31-1c (#503, AC27, AC32) — « Sauvegarder maintenant » alors
    /// qu'une autre sauvegarde (automatique, export manuel) ou un import tient
    /// le verrou des sauvegardes (`AppState::backup_lock`) : rien n'a été
    /// écrit. HTTP 409, code `BACKUP_IN_PROGRESS`, clé
    /// `error-backup-in-progress`.
    #[error("Une sauvegarde est déjà en cours")]
    BackupInProgress,

    /// Story 37-2 (AC-5) — `POST /exchange-rates/fetch` d'un mois ou d'un
    /// jour que la source n'a pas encore publié (racine vide, ou 404 de
    /// `xmldaily`). HTTP 404, code `RATE_NOT_PUBLISHED`, clé
    /// `error-rate-not-published`.
    #[error("Cours pas encore publiés")]
    RateNotPublished,

    /// Story 37-2 (AC-5) — la source des cours est injoignable ou a répondu
    /// inutilisablement (`timeout`, `connect`, `http_status:<n>`, `too_large`,
    /// `malformed`, `month_mismatch`, `date_mismatch`, `no_valid_rate`). HTTP
    /// **503** (jamais 500 ni 502 : le frontend lit 502 et 504 comme une issue
    /// inconnue), code `RATE_SOURCE_UNAVAILABLE`, clé
    /// `error-rate-source-unavailable`. Le code classé est journalisé et écrit
    /// dans `_kesh_exchange_rate_fetch`, jamais rendu (ni URL ni trace).
    #[error("Source des cours indisponible : {0}")]
    RateSourceUnavailable(String),

    /// Story 37-2 (AC-5) — un cours saisi (par unité) hors des bornes d'un
    /// cours seul (`kesh_core::exchange_rates::check_rate_bounds` : nul ou
    /// négatif, plus de 10 décimales, au-delà de 10⁶). HTTP 400, code
    /// `FX_RATE_INVALID`, `details: { currency }`, clé `error-fx-rate-invalid`.
    /// Réutilisé par 37-5 pour les cours de sa requête.
    #[error("Cours de change invalide pour {currency}")]
    FxRateInvalid {
        /// La devise du cours refusé.
        currency: String,
    },

    /// Story 37-5 (AC-4) — plus de 100 devises dans les cours d'une
    /// réévaluation : HTTP 400 `FX_RATE_INVALID`, `details: { reason:
    /// "tooMany" }`, sans devise fautive.
    #[error("Trop de cours de change dans la requête")]
    FxRateTooMany,

    /// Story 37-3a (AC-3, AC-6) — refus d'une ligne en devise par `kesh-core`
    /// ou par l'analyse de `foreign` : HTTP 400, code
    /// `FX_VALUE_OUT_OF_RANGE`, `FX_LINE_ROUNDS_TO_ZERO` ou
    /// `FX_AMOUNT_MISMATCH`, `details: { line[, expected, provided] }`.
    #[error("Ligne en devise refusée : {0}")]
    FxLine(kesh_core::errors::CoreError),

    /// Le montant CHF d'une ligne en devise en conflit avec un **autre** champ
    /// que le cours saisi (#1290, #1293) : HTTP 400 `FX_AMOUNT_MISMATCH`, mêmes
    /// `details` que [`Self::FxLine`] (`{ line, expected, provided }`), message
    /// propre à la cause.
    #[error("Ligne {line} : montant CHF refusé ({cause:?})")]
    FxChfConflict {
        /// Rang 1-based de la ligne.
        line: usize,
        /// Ce qui contredit le montant.
        cause: FxChfConflict,
        /// CHF attendu : `foreign.chf`, ou le CHF du cours arrondi.
        expected: rust_decimal::Decimal,
        /// CHF fourni : `debit` + `credit`, ou le CHF dont le cours se déduit.
        provided: rust_decimal::Decimal,
    },

    /// Story 37-2 (AC-5) — `GET /exchange-rates/lookup?kind=day` sans cours
    /// retenu par la société pour ce jour : HTTP 404 `RATE_UNAVAILABLE`, la
    /// forme du cours mensuel (`DbError::RateUnavailable`, `details {currency,
    /// month}`) **plus** `date`. Construite par le handler, la variante de
    /// `DbError` restant à deux champs.
    #[error("Aucun cours journalier {currency} au {date}")]
    RateUnavailableDay {
        /// Code ISO 4217.
        currency: String,
        /// Le jour demandé.
        date: chrono::NaiveDate,
    },

    /// Story 37-3b (AC-2 bis) — le compte de conversion ne revient pas à zéro
    /// entre les deux écritures d'une conversion : HTTP 400
    /// `FX_CONVERSION_TRANSIT_UNBALANCED`, `details: { entry1, entry2 }` (solde
    /// net, débit − crédit, du compte de conversion dans chaque écriture).
    #[error("Compte de conversion déséquilibré ({entry1} / {entry2})")]
    FxConversionTransitUnbalanced {
        /// Solde net dans l'écriture 1 du corps.
        entry1: String,
        /// Solde net dans l'écriture 2 du corps.
        entry2: String,
    },

    /// Story 37-3b (AC-2 bis) — refus de forme d'une conversion qui vise une
    /// ligne : HTTP 400 `VALIDATION_ERROR`, comme [`AppError::Validation`],
    /// avec `details: { line }` quand une ligne est visée.
    #[error("Requête invalide : {message}")]
    ValidationAtLine {
        /// Message traduit, ou littéral en français pour un refus de forme de
        /// la route (attributs TVA d'une ligne, Story tva1-4a), comme
        /// [`AppError::Validation`].
        message: String,
        /// Rang 1-based de la ligne dans le corps de l'écriture.
        line: Option<usize>,
    },

    /// Story 37-3b (AC-2 bis) — un refus qui vise l'une des deux écritures
    /// d'une conversion (`entry`, 1 ou 2, rang dans le corps). La réponse est
    /// celle de `error`, à laquelle le handler de la route ajoute
    /// `details.entry` (`routes::journal_entries::conversion_refusal`, qui lit
    /// le corps produit) ; rendue seule, elle est celle de `error`, inchangée.
    #[error("Écriture {entry} de la conversion : {error}")]
    ConversionEntry {
        /// Rang de l'écriture visée dans le corps.
        entry: usize,
        /// Le refus de cette écriture.
        error: Box<AppError>,
    },

    /// Story 46-5a (AC-3) — un refus de l'étape `group_index` (et du compte
    /// `account_id`, quand l'étape en vise un) de la route groupée du plan
    /// (`POST /api/v1/accounts/groups`). La réponse est celle de `error`, à
    /// laquelle le handler ajoute `details.groupStep: { groupIndex, accountId? }`
    /// après le rejeu (`routes::accounts::group_step_refusal`, par
    /// [`refus_avec_detail`]) ; rendue seule, elle est celle de `error`,
    /// inchangée — même mécanique que [`AppError::ConversionEntry`].
    #[error("Proposition {group_index} des groupes du plan : {error}")]
    AccountGroupStep {
        /// Rang de la proposition dans `groups` (à partir de 0).
        group_index: usize,
        /// Le compte de l'étape, s'il y en a un.
        account_id: Option<i64>,
        /// Le refus de cette étape.
        error: Box<AppError>,
    },

    /// Story 17-4b — échec d'envoi d'un email transactionnel via SMTP
    /// (connexion SMTP, auth, build du message, panne réseau). HTTP 500, i18n
    /// key `error-smtp-send-failed`. Détail loggé `tracing::error!`, jamais
    /// exposé en HTTP body. **Note 17-4c** : sur le flux forgot-password,
    /// l'envoi est fire-and-forget (`tokio::spawn` détaché, DC4) — ce variant y
    /// est seulement loggé côté serveur, jamais propagé au client (anti-énum).
    #[error("Échec envoi email SMTP : {0}")]
    SmtpSendFailed(String),

    /// Story 71-1a (#1784) — l'envoi d'un e-mail a dépassé l'échéance de Kesh
    /// (`ECHEANCE_ENVOI_COMPLET`) : même réponse que [`AppError::SmtpSendFailed`] (HTTP 500,
    /// `SMTP_SEND_FAILED`, détail journalisé, jamais exposé), mais reconnaissable sans
    /// recherche de sous-chaîne — l'envoi par lot s'arrête à la première échéance.
    /// **Angle mort assumé** : l'e-mail peut être parti malgré l'échéance.
    #[error("Échéance de l'envoi email SMTP : {0}")]
    SmtpSendTimeout(String),

    /// Story 20-3b1 — le transport SMTP n'est pas configuré/prêt
    /// (`AppState.smtp_ready == false`) : l'envoi d'e-mails métier est
    /// indisponible. HTTP 412 `SMTP_NOT_CONFIGURED`, i18n key
    /// `error-smtp-not-configured`. Garde impérative : sans elle, le
    /// `NoopMailer` retournerait Ok et la facture serait marquée « envoyée »
    /// à tort.
    #[error("SMTP non configuré — envoi d'e-mails indisponible")]
    SmtpNotConfigured,

    /// Story 20-3b1 — le contact de la facture n'a pas d'adresse e-mail
    /// (destinataire verrouillé = `contacts.email`, décision #13 epic-20).
    /// HTTP 400 `CONTACT_EMAIL_MISSING`, i18n key `error-contact-email-missing`.
    #[error("Le contact n'a pas d'adresse e-mail")]
    ContactEmailMissing,

    /// Story 20-3b1 — objet ou corps vide (après trim) au moment de l'envoi
    /// manuel. HTTP 422 `INVOICE_EMAIL_EMPTY_CONTENT`, i18n key
    /// `error-invoice-email-empty-content`.
    #[error("Objet ou corps de l'e-mail vide")]
    InvoiceEmailEmptyContent,

    /// Story 21-5a — enregistrement d'un rappel sur une facture déjà payée. 422.
    #[error("Facture déjà payée")]
    InvoiceAlreadyPaid,
    /// Story 21-5a — niveau de rappel demandé absent de la configuration. 422.
    #[error("Niveau de rappel inexistant")]
    DunningLevelNotFound,
    /// fix-2071 (#2071) — suppression d'un niveau de rappel dont dépendent des modèles
    /// d'e-mail propres à ce niveau ou à un suivant, ou des factures impayées déjà
    /// rappelées à ce niveau ou à un suivant (le dernier niveau excepté). 409
    /// `DUNNING_LEVEL_IN_USE`, `details: { templateCount, invoiceCount }`.
    #[error("Niveau de rappel en usage")]
    DunningLevelInUse {
        template_count: i64,
        invoice_count: i64,
    },
    /// Story 21-5a — date d'envoi d'un rappel manuel dans le futur. 422.
    #[error("Date de rappel dans le futur")]
    ReminderDateInFuture,
    /// Story 67-1a (D29) — un rappel manuel daté (jour de Zurich) d'avant le dernier
    /// rappel non annulé de son niveau. 422 `REMINDER_SENT_BEFORE_LAST`, `details` :
    /// `{ levelNumber, lastSentAt }` (instant UTC sans fuseau, tel que stocké).
    #[error("Rappel daté d'avant le dernier rappel de son niveau")]
    ReminderSentBeforeLast {
        level_number: i16,
        last_sent_at: chrono::NaiveDateTime,
    },
    /// Story 67-1a (H-P2-1) — les frais saisis d'un rappel unitaire sont hors de
    /// `[0 ; frais du niveau]` ou au-delà du centime. 400
    /// `REMINDER_FEE_AMOUNT_INVALID`, `details` : `{ levelFee }`.
    #[error("Frais du rappel invalides")]
    ReminderFeeAmountInvalid { level_fee: rust_decimal::Decimal },
    /// Story 21-5a — reprise d'une facture non suspendue. 422.
    #[error("Facture non suspendue")]
    InvoiceNotPaused,
    /// Story 21-5b — rappel sur une facture aux rappels suspendus. 422.
    #[error("Rappels suspendus pour cette facture")]
    DunningPaused,
    /// Story 25-4-b2 (#416) — rappel d'une facture dont le reste dû, arrondi au
    /// centime, est nul ou négatif (état hérité : trop-perçu d'avant la 0.12.1).
    /// Refus NOMMÉ plutôt qu'un `INVOICE_NOT_PDF_READY` trompeur (la QR refuse
    /// un montant ≤ 0). 422.
    #[error("Rien à réclamer sur cette facture")]
    ReminderNothingDue,
    /// Story 25-4-b2 (#416) — les montants d'un rappel ont changé entre l'aperçu et
    /// l'envoi (un règlement est arrivé) : le texte validé ne correspond plus à la
    /// QR. Rien n'est envoyé ; rouvrir l'aperçu. 409.
    #[error("Montants du rappel modifiés depuis l'aperçu")]
    ReminderAmountsChanged,
    /// Story 21-5b — envoi d'un niveau de rappel > prochain attendu (saut interdit,
    /// ou niveau déjà couvert par un envoi concurrent). 409.
    #[error("Niveau de rappel déjà couvert")]
    LevelAlreadySent,
    /// Story 21-5b — l'e-mail de rappel est PARTI mais la facture a **réellement
    /// disparu** avant l'enregistrement (#219). 409 — le fait est tracé best-effort
    /// (audit). Réservé au cas `NotFound` : toute autre panne d'enregistrement
    /// utilise [`AppError::ReminderSentButNotRecorded`] (review Pass 3 — annoncer
    /// une facture disparue sur un simple hoquet DB envoyait chercher une
    /// suppression qui n'avait pas eu lieu).
    #[error("Rappel envoyé mais facture disparue")]
    ReminderSentButInvoiceGone,
    /// Story 21-5b (code review Pass 3) — l'e-mail de rappel est PARTI mais son
    /// enregistrement a échoué pour une raison **autre** qu'une facture disparue
    /// (deadlock, timeout de pool, panne au commit). 409 — tracé best-effort.
    /// Pendant unitaire du code per-facture `RECORD_FAILED_EMAIL_SENT` du lot.
    #[error("Rappel envoyé mais non enregistré")]
    ReminderSentButNotRecorded,
    /// Story 21-5b — envoi par lot dépassant le cap dur (20). 422.
    #[error("Lot de rappels trop volumineux")]
    BatchTooLarge,
    /// Story 21-5b (code review Pass 3) — le lot dépasse le quota d'envoi par
    /// fenêtre du rate-limiter. 422 et non 429 : aucune attente ne peut le rendre
    /// acceptable (la fenêtre ne libère jamais plus de `max_attempts` slots).
    #[error("Lot supérieur au quota d'envoi ({max})")]
    BatchExceedsSendQuota { max: u32 },

    /// Story 20-3b1 (code review Pass 1 ECH-1) — le contact de la facture est
    /// archivé (`active = false`) : le carnet d'adresses le considère « à ne
    /// plus utiliser », on n'envoie pas de facture à son adresse. HTTP 400
    /// `CONTACT_ARCHIVED`, i18n key `error-contact-archived`.
    #[error("Le contact de la facture est archivé")]
    ContactArchived,

    /// Story 20-3b1 (code review Pass 1 ECH-1/BH-3) — l'e-mail a été REMIS au
    /// relay SMTP, mais la facture a disparu (supprimée #219) entre l'envoi et
    /// le marquage `emailed_at`. Le message dit explicitement que l'e-mail est
    /// parti pour dissuader un renvoi en double. HTTP 409
    /// `EMAIL_SENT_INVOICE_GONE`, i18n key `error-email-sent-invoice-gone`.
    #[error("E-mail envoyé mais facture disparue avant le marquage")]
    EmailSentInvoiceGone,

    /// Story 17-4c — lien de réinitialisation de mot de passe invalide ou expiré.
    /// HTTP 400 `INVALID_OR_EXPIRED_TOKEN`, i18n key `error-invalid-or-expired-token`.
    /// **Anti-fuite (DC4)** : couvre de manière indistincte les trois cas
    /// (token inconnu / expiré / déjà utilisé) ainsi que la perte de course
    /// concurrente sur `mark_used` (`DbError::NotFound`). Message générique, pas
    /// de signal permettant de distinguer ces cas.
    #[error("Lien de réinitialisation invalide ou expiré")]
    InvalidOrExpiredToken,

    /// Story 17-3c — `.keshbackup` structurellement invalide ou corrompu :
    /// ZIP malformé, `manifest.json` absent/illisible, `formatVersion > 2`,
    /// NDJSON d'une table absent, ou SHA-256 d'une table ne correspondant pas
    /// au manifeste (tamper). Story 31-1a (#503) : `files/` non vide dans un
    /// format 1 ; dans un format 2, pièce au nom invalide, entrée inattendue,
    /// pièce plus grande que sa taille déclarée ou d'une autre empreinte, pièce
    /// sans ligne de la base ou référencée sans être déclarée ; entrée au-delà
    /// des bornes de lecture. HTTP 400 — refusé **avant tout DELETE** (la DB
    /// n'est jamais mutée).
    #[error("Backup invalide : {0}")]
    InvalidBackupStructure(String),

    /// Story 22-1 (#294/#295) — le backup porte des numéros de client dont les
    /// formes canoniques se percutent : le backfill D6 refuse, l'import est
    /// rejeté **avant COMMIT** (l'état précédent est préservé). HTTP 400
    /// `IMPORT_CLIENT_NUMBER_COLLISION` avec `details.report` — le rapport
    /// nominatif (société, ids, valeurs affichées, invisibles échappés) est
    /// l'outil de réparation : un backup en collision ne s'installe pas, il se
    /// répare d'abord.
    #[error("Collisions de numéros de client dans le backup")]
    ImportClientNumberCollision { report: String },

    /// Story 17-3c — incompatibilité de schéma source↔destination (AC12c) :
    /// colonne source inconnue de la destination (`unknown_columns`) ou colonne
    /// destination `NOT NULL` sans défaut absente de la source
    /// (`missing_required_columns`). HTTP 400 `IMPORT_SCHEMA_MISMATCH` avec
    /// `details: { table, unknownColumns, missingRequiredColumns }`.
    #[error("Schéma incompatible (table {table})")]
    ImportSchemaMismatch {
        table: String,
        unknown_columns: Vec<String>,
        missing_required_columns: Vec<String>,
    },

    /// Story 17-3c — la version minimale requise du backup est plus récente que
    /// le binaire destination (downgrade impossible, DC4 = sémantique 10-2).
    /// HTTP 409 `IMPORT_VERSION_INCOMPATIBLE` avec `details: { sourceMinRequired,
    /// binaryVersion }`.
    #[error(
        "Version incompatible : source exige >= {source_min_required}, binaire {binary_version}"
    )]
    ImportVersionIncompatible {
        source_min_required: String,
        binary_version: String,
    },

    // --- Story 5.4 — Échéancier factures ---
    /// Dépassement du plafond d'export (> 10'000 lignes en v0.1) — 400.
    /// Code client dédié pour permettre au frontend de proposer un raffinage
    /// des filtres (distinct de `VALIDATION_ERROR` générique).
    #[error("Résultat trop volumineux : {0}")]
    ResultTooLarge(String),

    // --- Story 8-1b — Import bancaire CAMT.053 (T6.4) ---
    /// Fichier upload > `KESH_BANK_IMPORT_MAX_MB` MiB → `413`.
    #[error("Fichier trop volumineux")]
    BankImportTooLarge,

    /// XML CAMT.053 mal formé / version inconnue / champ requis manquant /
    /// montant ou date invalide. Le `String` porte le détail (chemin
    /// indexé `stmt[i].ntry[j].field` pour `MissingRequiredField`).
    /// Mappe toutes les variantes `CamtError` vers un seul code HTTP `400`
    /// avec un sous-code dans `details.kind`.
    #[error("Fichier CAMT.053 invalide : {kind} — {message}")]
    BankImportParseFailed {
        /// Sous-code (`MALFORMED_XML`, `UNSUPPORTED_VERSION`,
        /// `MISSING_FIELD`, `INVALID_AMOUNT`, `INVALID_DATE`).
        kind: &'static str,
        message: String,
    },

    /// Relevé CAMT.053 de plus de lignes que Kesh n'en lit par fichier → `422
    /// BANK_IMPORT_TOO_MANY_LINES`, `details.max`, à l'aperçu comme à la création.
    #[error("Relevé de plus de {max} lignes")]
    BankImportTooManyLines { max: usize },

    /// Solde déclaré incohérent (CR-010 #62, sans `confirmBalanceMismatch`)
    /// → `422`. Les 4 montants sont exposés en `details` pour permettre à
    /// l'UX d'afficher le delta.
    #[error("Solde de clôture incohérent (écart {diff})")]
    BankImportBalanceMismatch {
        opening: String,
        closing: String,
        sum: String,
        diff: String,
    },

    /// Devise non supportée (autre que CHF) → `422` — CAMT.053, et CSV
    /// dont le profil lit la colonne Devise (Story 27-2, #624).
    #[error("Devise non supportée : {0}")]
    BankImportUnsupportedCurrency(String),

    /// Aucun `<Stmt>` du fichier ne matche l'IBAN du `bankAccountId`
    /// sélectionné (multi-stmt, F4 validate Pass 1) → `422`.
    /// `found_ibans` aide l'utilisateur à corriger le compte cible.
    #[error("Aucun statement ne correspond au compte sélectionné")]
    BankImportNoMatchingStatement { found_ibans: Vec<String> },

    /// Story 34-11a1 (#972, C-e341-18) — relevé CAMT.053 sur un compte **sans
    /// IBAN** (carte de crédit) → `422 BANK_IMPORT_CAMT_NEEDS_IBAN`,
    /// `details.bankAccountId`. Le relevé CAMT se choisit par l'IBAN du compte :
    /// sans IBAN, aucun relevé n'est le sien. Refus placé après la détection du
    /// format (un CSV sur le même compte est accepté ; la détection flaire déjà les
    /// octets) et avant le hash, l'empreinte et l'analyse du fichier. Fondé sur
    /// `iban IS NULL`, jamais sur le type du compte.
    #[error("Import CAMT impossible : le compte n'a pas d'IBAN (id={bank_account_id})")]
    BankImportCamtNeedsIban { bank_account_id: i64 },

    /// Story 33-2 (#922, C-e332-6) — un relevé CAMT.053 que Kesh ne sait pas relire
    /// comme la 0.17.3 : impossible de vérifier qu'il ne reprend pas une ligne déjà
    /// importée → `422`, sans écriture ni confirmation possible. `cause` :
    /// `reading`, `selection`, `line_count` ou `misaligned`.
    #[error("Relecture héritée du relevé impossible : {cause}")]
    BankImportLegacyRereadFailed { cause: &'static str },

    /// Story 8-3 — fichier déjà importé pour cette company sans
    /// `confirmDuplicateFile=true`. **Code HTTP changé 8-3 : 409 → 422**
    /// (cohérence avec autres `BankImport*` qui sont aussi des refus
    /// métier, cf. §confirm-flags). Le check applicatif via
    /// `bank_imports::find_by_company_and_hash` (transaction-bound)
    /// remplace la contrainte UNIQUE retirée par la migration
    /// `20260507000001_bank_imports_relax_hash_unique.sql`.
    #[error("Fichier déjà importé")]
    BankImportDuplicateFile {
        existing_import_id: i64,
        existing_filename: String,
    },

    /// Story 27-1 (#632) — suppression d'un import refusée : au moins une de
    /// ses transactions est rapprochée (`status <> 'pending'` ou
    /// `matched_entry_id` posé, cf. `bank_imports::is_reconciled`) → `409`
    /// code `BANK_IMPORT_HAS_RECONCILED_TRANSACTIONS`, `details` portant
    /// `reconciledCount` et `transactionCount` (comptés sous verrou).
    #[error("Import portant des transactions rapprochées")]
    BankImportHasReconciledTransactions {
        reconciled_count: i64,
        transaction_count: i64,
    },

    /// Le `bankAccountId` fourni n'existe pas / appartient à une autre
    /// company → `404` (jamais `403`, pattern KF-002 anti-énumération).
    ///
    /// Story 8-5a-zero (F4''') : variant réutilisé pour le PATCH
    /// `/bank-accounts/{id}`. Le code HTTP `BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND`
    /// est ancré sémantiquement « bank-imports » mais émis aussi sur PATCH
    /// `/bank-accounts/{id}` v0.1 (dette de naming L64 documentée). v0.2 :
    /// renommer le code en `BANK_ACCOUNT_NOT_FOUND` (breaking client) ou
    /// créer un variant dédié si le frontend distingue les contextes.
    #[error("Compte bancaire non trouvé")]
    BankAccountNotFound,

    // ----- Story 8-5a-zero — bank_account.journal_account_id link -----
    /// Le compte du plan comptable référencé par `journalAccountId` n'existe
    /// pas, est archivé, ou appartient à une autre company → `404`
    /// `ACCOUNT_NOT_FOUND` (anti-énumération KF-002 — jamais 403).
    ///
    /// **Story 8-5a-bis (F1''' Pass 3 Opus)** : extension `missing_account_ids`
    /// pour le cas batch (split N comptes contreparties). Quand `Some(vec)`,
    /// `account_id` est le premier id de `vec` trié et `details.missingAccountIds`
    /// est inclus dans le body JSON (cohérent §validation-handler-side-split
    /// step 5). Quand `None` (manual + bank-accounts PATCH), seul
    /// `details.accountId` est inclus — rétro-compat 8-5a-zero / 8-5a-base.
    #[error("Compte du plan comptable non trouvé : id={account_id}")]
    AccountNotFound {
        account_id: i64,
        missing_account_ids: Option<Vec<i64>>,
    },

    /// Le compte référencé n'est pas de type Asset ou Liability → `400`
    /// `INVALID_ACCOUNT_TYPE`. Un bank_account ne peut être lié qu'à un
    /// compte d'actif (1010 Poste, 1020 Banque) ou de passif rare (2100
    /// Dettes bancaires à court terme, découvert chronique). Revenue/Expense rejetés (cf. §validation-account-type).
    #[error("Type de compte invalide : {account_type} (Asset|Liability requis)")]
    InvalidAccountType {
        account_id: i64,
        account_type: String,
    },

    // ----- Story 38-11b (Epic 38) — le compte d'un prestataire (PayPal) -----
    // Codes `PROVIDER_*` génériques (Q-39-10) : Wise et Stripe les reprennent
    // tels quels ; leurs messages ne nomment aucun prestataire.
    /// Compte d'un prestataire sans compte du plan lié → `400
    /// PROVIDER_LEDGER_REQUIRED` : la devise du compte du plan **est** celle du
    /// solde.
    #[error("Le compte d'un prestataire exige un compte du plan lié")]
    ProviderLedgerRequired,

    /// Un autre compte bancaire non archivé du même compte du prestataire est
    /// déjà le solde de cette devise → `409 PROVIDER_CURRENCY_DUPLICATE`,
    /// `details: { account, currency, bankAccountId }`. Rendu aussi par
    /// l'import, quand deux comptes visent une même devise (course de la
    /// création, non sérialisée).
    #[error("Le compte {account} a déjà un compte bancaire en {currency}")]
    ProviderCurrencyDuplicate {
        account: String,
        currency: String,
        bank_account_id: i64,
    },

    /// Compte de frais refusé → `400 PROVIDER_FEE_ACCOUNT_INVALID`, `details:
    /// { accountId, reason }`, `reason` ∈ `not_found`, `not_postable`,
    /// `not_expense`, `currency`.
    #[error("Compte de frais refusé ({reason})")]
    ProviderFeeAccountInvalid {
        account_id: i64,
        reason: &'static str,
    },

    /// Retirer les réglages, changer le libellé ou le compte du plan d'un compte
    /// de prestataire qui porte déjà une transaction → `409
    /// PROVIDER_ACCOUNT_IN_USE`, `details: { bankAccountId }`.
    #[error("Le compte bancaire {bank_account_id} porte déjà des transactions")]
    ProviderAccountInUse { bank_account_id: i64 },

    /// #1476 — déclarer chez un prestataire un compte bancaire **ordinaire** qui
    /// porte une transaction ou un lot de paiement → même code `409
    /// PROVIDER_ACCOUNT_IN_USE`, mêmes `details: { bankAccountId }`, mais un
    /// message qui dit quoi faire : créer un nouveau compte.
    #[error("Le compte bancaire {bank_account_id} a déjà servi : il ne devient pas un prestataire")]
    OrdinaryAccountInUse { bank_account_id: i64 },

    /// Story tva1-1a (AC-11) — code TVA déjà pris dans la société (à la casse et
    /// au remplissage près) → `409 VAT_CODE_DUPLICATE`, `details: { code }`.
    #[error("Le code TVA {code} existe déjà")]
    VatCodeDuplicate { code: String },

    /// Story tva1-1a (AC-11) — code TVA employé : il ne se supprime pas, et ne
    /// change ni de genre, ni de chiffre, ni de catégorie, ni de méthodes, ni
    /// d'activité (Story 86-1b) → `409 VAT_CODE_IN_USE`, `details: { id }`.
    #[error("Le code TVA {id} est employé")]
    VatCodeInUse { id: i64 },

    /// Story 86-1b (AC-4) — activité refusée par `valider_activite` → `400
    /// VAT_ACTIVITY_INVALID`, `details: { field, reason }`.
    #[error("Activité TVA invalide ({field} : {reason})")]
    VatActivityInvalid {
        field: &'static str,
        reason: &'static str,
    },

    /// Story 86-1b (AC-4, C-1-9) — numéro d'activité déjà pris dans la société →
    /// `409 VAT_ACTIVITY_DUPLICATE`, `details: { activityNumber }`.
    #[error("Le numéro d'activité {activity_number} existe déjà")]
    VatActivityDuplicate { activity_number: String },

    /// Story 86-1b (AC-4, C-1-9) — activité absente ou d'une autre société →
    /// `404 VAT_ACTIVITY_NOT_FOUND`.
    #[error("Activité TVA introuvable")]
    VatActivityNotFound,

    /// Story 86-1b (AC-4, Q-1-3) — `DELETE` d'une activité employée, ou `PUT`
    /// qui change le numéro d'une activité employée → `409 VAT_ACTIVITY_IN_USE`,
    /// `details: { id }`.
    #[error("L'activité TVA {id} est employée")]
    VatActivityInUse { id: i64 },

    /// Story 86-1b (AC-4) — taux net refusé par `valider_taux_net` → `400
    /// VAT_NET_RATE_INVALID`, `details: { field, reason }`.
    #[error("Taux net invalide ({field} : {reason})")]
    VatNetRateInvalid {
        field: &'static str,
        reason: &'static str,
    },

    /// Story 86-1b (AC-4, C-1-3) — taux d'un code technique différent de celui
    /// de la norme → `400 VAT_NET_RATE_TECHNICAL_MISMATCH`, `details: {
    /// activityNumber, expectedRate, rate }` (chaînes décimales en pour-cent).
    #[error("Le code technique {activity_number} porte le taux {expected_rate} %")]
    VatNetRateTechnicalMismatch {
        activity_number: String,
        expected_rate: rust_decimal::Decimal,
        rate: rust_decimal::Decimal,
    },

    /// Story 83-1b (AC-2, C-1-3) — le formulaire de décompte de la TVA (ou la
    /// liste des périodes) n'est pas servi pour cette année ou cette période :
    /// `409 VAT_FORM_UNAVAILABLE`, `details: { reason, year, period }` (et
    /// `method` pour `method_not_served`). `reason` est la chaîne de
    /// [`MotifFormulaireIndisponible`](kesh_core::accounting::vat_form::MotifFormulaireIndisponible) ;
    /// `period` est le segment du chemin tel qu'écrit, `None` pour la liste.
    /// Pas de formulaire vide : il se lirait comme « rien à déclarer ».
    #[error("Formulaire de TVA indisponible ({reason})")]
    VatFormUnavailable {
        reason: kesh_core::accounting::vat_form::MotifFormulaireIndisponible,
        year: i32,
        period: Option<String>,
        method: Option<&'static str>,
    },

    /// Story 83-1b (AC-2) — numéro de période illisible ou hors de `1..=count`
    /// pour la périodicité de l'année : `404 VAT_PERIOD_NOT_FOUND`, `details: {
    /// year, period, periodicity, count }` (`period` tel qu'écrit, en chaîne).
    #[error("Période de TVA introuvable : {year}/{period}")]
    VatPeriodNotFound {
        year: i32,
        period: String,
        periodicity: &'static str,
        count: u32,
    },

    /// Story 83-5b (C-5b-4) — le type de dépôt 3 (concordance annuelle, un
    /// delta contre les décomptes déposés) n'est pas servi par la route du
    /// grand livre : `409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, `details: {
    /// submissionType, reason: "needs_filed_returns" }`. Story 84-5 (AC-14.2,
    /// C-5-10) : le type 3 se produit depuis une concordance annuelle ;
    /// `details.annualReconciliation` en donne la route quand l'année se lit.
    #[error("Type de dépôt {submission_type} non servi")]
    VatXmlSubmissionTypeNotServed {
        submission_type: u8,
        year: Option<i32>,
    },

    /// Story 84-5 (AC-11, C-5-4) — la concordance annuelle ne peut pas encore se
    /// préparer : `409 VAT_ANNUAL_RECONCILIATION_NOT_READY`, `details: { reason,
    /// periods: [{ period, reason, returnId? }] }`, `reason` ∈
    /// `period_not_filed`, `period_draft_pending`, `no_difference`.
    #[error("Concordance annuelle non préparable ({reason})")]
    VatAnnualReconciliationNotReady {
        reason: &'static str,
        periods: Vec<serde_json::Value>,
    },

    /// Story 84-5 (AC-12.2, C-5-7) — le dépôt d'une concordance annuelle exige
    /// l'accusé d'irréversibilité : `409 VAT_ANNUAL_IRREVERSIBLE`, `details: {
    /// year }`.
    #[error("Concordance annuelle : accusé d'irréversibilité requis ({year})")]
    VatAnnualIrreversible { year: i32 },

    /// Story 86-9 (revue P1 du point bloquant ; **provisoire**, à confirmer par le
    /// décideur TVA) — le décompte ne compte pas des lignes que Kesh ne sait pas
    /// faire compter, et le dépôt n'en porte pas la confirmation : `409
    /// VAT_RETURN_LINES_NOT_COUNTED`, `details: { lines: [avertissement],
    /// turnoverTooLow, turnoverNotReduced }`
    /// (`entryId`, `entryNumber`, `lineId`, `amount`, `turnoverGap`, `reason`,
    /// `obstacles`…), `turnoverTooLow`, `turnoverNotReduced`. Le fichier XML d'une
    /// période rend le même refus.
    #[error("Décompte de TVA : {} ligne(s) non comptée(s) à confirmer", .lines.len())]
    VatReturnLinesNotCounted {
        lines: Vec<kesh_core::accounting::vat_returns::AvertissementInstantane>,
    },

    /// Story 83-5b (AC-3) — le formulaire porte au moins un avertissement
    /// bloquant : `409 VAT_XML_FORM_NOT_FILEABLE`, `details: { warnings: [{
    /// code, title, lineId, count }] }` (une entrée par code).
    #[error("Formulaire de TVA non déposable")]
    VatXmlFormNotFileable { warnings: Vec<serde_json::Value> },

    /// Story 83-5b (AC-5) — refus de la conversion du formulaire ou de la crate
    /// `kesh-vat`, tous réunis : `422 VAT_XML_REJECTED`, `details: { errors:
    /// [{ code, message, params }], warnings: [...] }`.
    #[error("Fichier XML de la TVA refusé")]
    VatXmlRejected {
        errors: Vec<crate::services::vat_xml::ConstatRendu>,
        warnings: Vec<crate::services::vat_xml::ConstatRendu>,
    },

    /// Story 87-3a (AC-7, C-3a-17) — aucune transition convenu ↔ reçu ne se
    /// confirme pour l'année : `400 VAT_TRANSITION_NOT_APPLICABLE`, `details {
    /// reason }` (`year_not_set`, `previous_year_not_set`, `same_consideration`,
    /// `method_not_served`, `not_registered_at_date`).
    #[error("Transition de mode de TVA non applicable : {reason}")]
    VatTransitionNotApplicable { reason: &'static str },

    /// Story 87-3a (AC-7, C-3a-12) — confirmation avant le 1er janvier de
    /// l'année : `409 VAT_TRANSITION_NOT_YET_DUE`, `details { year, entryDate }`.
    #[error("Transition de mode de TVA pas encore due : {year}")]
    VatTransitionNotYetDue {
        year: i32,
        entry_date: chrono::NaiveDate,
    },

    /// Story 87-3a (AC-7, C-3a-5) — une transition est déjà active pour
    /// l'année : `409 VAT_TRANSITION_ALREADY_POSTED`, `details { year, entries }`.
    #[error("Transition de mode de TVA déjà passée : {year}")]
    VatTransitionAlreadyPosted {
        year: i32,
        entries: serde_json::Value,
    },

    /// Les transitions se confirment dans l'ordre des années : `409
    /// VAT_TRANSITION_OUT_OF_ORDER`, `details { year, blockingYear, reason, pieces }`
    /// (`earlier_transition_pending` : confirmer d'abord celle de `blockingYear` ;
    /// `later_transition_posted` : contre-passer d'abord la sienne).
    #[error("Transition de mode de TVA hors ordre : {year}, {blocking_year}")]
    VatTransitionOutOfOrder {
        year: i32,
        blocking_year: i32,
        reason: &'static str,
        /// Les pièces que les deux transitions concernent.
        pieces: Vec<crate::services::transition_tva::PieceNommee>,
    },

    /// Story 87-3a (AC-7, C-3a-7) — la proposition a changé depuis sa lecture
    /// (empreinte différente) : `409 VAT_TRANSITION_PROPOSAL_CHANGED`, `details {
    /// year }`.
    #[error("Proposition de transition changée : {year}")]
    VatTransitionProposalChanged { year: i32 },

    /// Story 84-3a (AC-14, C-3a-15, C-0-10) — décompte de TVA introuvable, ou
    /// d'une autre société (aucune fuite d'existence) : `404
    /// VAT_RETURN_NOT_FOUND`, `details: { vatReturnId }`. 84-6a la réemploie.
    #[error("Décompte de TVA introuvable : {vat_return_id}")]
    VatReturnNotFound { vat_return_id: i64 },

    /// Story 84-3a (AC-14) — une version de la période est déjà déposée (création
    /// d'un décompte initial), ou le décompte visé n'est plus un brouillon
    /// (dépôt) : `409 VAT_RETURN_ALREADY_FILED`, `details: { existingId, status,
    /// revision }`.
    #[error("Décompte de TVA déjà déposé : {existing_id}")]
    VatReturnAlreadyFiled {
        existing_id: i64,
        status: &'static str,
        revision: i32,
    },

    /// Story 84-3a (AC-14, C-3a-4) — un brouillon existe déjà pour la période :
    /// `409 VAT_RETURN_DRAFT_EXISTS`, `details: { existingId }`.
    #[error("Un brouillon de décompte existe déjà : {existing_id}")]
    VatReturnDraftExists { existing_id: i64 },

    /// Story 84-3a (AC-14, C-3a-3) — la période n'est pas terminée : `409
    /// VAT_RETURN_PERIOD_NOT_ENDED`, `details: { year, period, till }`.
    #[error("Période de TVA non terminée : {year}/{period}")]
    VatReturnPeriodNotEnded {
        year: i32,
        period: u32,
        till: chrono::NaiveDate,
    },

    /// Story 84-3a (AC-10, C-0-15 amendé par C-0-20) — le brouillon diffère du
    /// grand livre ou du réglage de l'année : `409 VAT_RETURN_STALE`, `details` =
    /// les écarts et `acknowledgeable` — vrai si seul le grand livre a changé (le
    /// dépôt se fait alors avec `acknowledgeStale: true`), faux si le réglage de
    /// l'année a changé ou disparu (`reason.code` `settings_changed`, refus de
    /// certitude).
    #[error("Brouillon de décompte périmé")]
    VatReturnStale(Box<crate::services::depots_tva::Ecarts>),

    /// Story 84-3a (AC-14, AC-13) — le décompte n'est pas un brouillon : il ne se
    /// supprime pas (art. 70 LTVA) : `409 VAT_RETURN_IMMUTABLE`, `details: {
    /// status }`. 84-6a la réemploie.
    #[error("Décompte de TVA non modifiable ({status})")]
    VatReturnImmutable { status: &'static str },

    /// Story 84-6a (AC-4, C-6a-3) — une pièce ne se joint pas à un brouillon :
    /// `409 VAT_RETURN_NOT_FILED`, `details: { vatReturnId, status }`. Story
    /// tva4b-1 la réemploie, élargie : un décompte `draft`, `reopened` ou
    /// `superseded` jamais comptabilisé ne se comptabilise pas (`status` porte
    /// la valeur réelle). Story tva4b-3 la réemploie pour le paiement d'un
    /// brouillon. Le code reste le même ; le message dépend de la route
    /// ([`RouteNonDepose`] : la pièce, la comptabilisation, le paiement) et,
    /// pour la comptabilisation, du `status` (Story tva4b-7 : brouillon,
    /// rouvert, remplacé).
    #[error("Décompte de TVA non déposé : {vat_return_id}")]
    VatReturnNotFiled {
        vat_return_id: i64,
        status: &'static str,
        route: RouteNonDepose,
    },

    /// Story tva4b-1 (AC-11 à AC-13) — un refus de la comptabilisation d'un
    /// décompte ou de son annulation : statut, code, message et `details` tirés
    /// de [`crate::services::decompte_ecriture::RefusComptabilisation`] (une
    /// table).
    #[error("Comptabilisation du décompte refusée : {}", .0.code())]
    VatSettlementRefused(Box<crate::services::decompte_ecriture::RefusComptabilisation>),

    /// Story tva4b-3 (AC-5, AC-19) — la référence RF du `PUT …/payment` n'est
    /// pas une référence ISO 11649 : `400 VAT_RF_REFERENCE_INVALID`, `details:
    /// { reason }` (`format`, `length`, `check_digits`, `checksum`).
    #[error("Référence RF refusée : {reason}")]
    VatRfReferenceInvalid { reason: &'static str },

    /// Story tva4b-3 (AC-5, AC-19 ; Q-0-2) — le paiement du décompte est
    /// rapproché : sa référence et son montant ne se changent plus : `409
    /// VAT_RETURN_PAID`, `details: { paymentEntryId }`.
    #[error("Décompte de TVA payé : {payment_entry_id}")]
    VatReturnPaid { payment_entry_id: i64 },

    /// Story 87-5a (AC-9) — acompte de TVA introuvable, ou d'une autre société
    /// (aucune fuite d'existence) : `404 VAT_INSTALMENT_NOT_FOUND`, `details:
    /// { vatInstalmentId }`.
    #[error("Acompte de TVA introuvable : {vat_instalment_id}")]
    VatInstalmentNotFound { vat_instalment_id: i64 },

    /// Story 87-5a (AC-9, C-5a-5) — l'acompte est payé (son paiement est
    /// rapproché) : sa suppression et la modification de son échéance, de son
    /// montant ou de sa référence sont refusées, la note seule reste
    /// modifiable : `409 VAT_INSTALMENT_PAID`, `details: { vatInstalmentId,
    /// paymentEntryId }`.
    #[error("Acompte de TVA payé : {vat_instalment_id}")]
    VatInstalmentPaid {
        vat_instalment_id: i64,
        payment_entry_id: i64,
    },

    /// Story 87-5a (AC-8, C-5a-6) — un acompte de la même année porte déjà ce
    /// numéro : `409 VAT_INSTALMENT_SEQUENCE_TAKEN`, `details: { year,
    /// sequence, existingId }`.
    #[error("Acompte de TVA déjà saisi : {year} n° {sequence}")]
    VatInstalmentSequenceTaken {
        year: i32,
        sequence: u32,
        existing_id: Option<i64>,
    },

    /// Story tva4b-3 (revue de code P2, L9) — un rectificatif dont la version
    /// remplacée manque (un invariant rompu) n'a pas de montant de comparaison :
    /// la proposition et le `PUT …/payment` le refusent, `409
    /// VAT_RETURN_SUPERSEDED_MISSING`, `details: { vatReturnId }` — au lieu d'un
    /// `500`. Le détail, lui, se rend (paiement `null`).
    #[error("Version remplacée introuvable : {vat_return_id}")]
    VatReturnSupersededMissing { vat_return_id: i64 },

    /// Story 84-6a (AC-2) — pièce au-delà de `VAT_DOCUMENT_MAX_BYTES`, vue par
    /// la couche `DefaultBodyLimit` ou par le handler : `413
    /// VAT_DOCUMENT_TOO_LARGE`, `details: { maxBytes }`.
    #[error("Pièce de décompte trop grande")]
    VatDocumentTooLarge { max_bytes: usize },

    /// Story 84-6a (AC-3) — le contenu de la pièce n'est pas celui que son
    /// genre exige (contrôlé aux octets, jamais au nom ni au `Content-Type`) :
    /// `400 VAT_DOCUMENT_INVALID_TYPE`, `details: { kind, detected }`.
    #[error("Type de pièce refusé ({kind}, {detected})")]
    VatDocumentInvalidType {
        kind: &'static str,
        detected: &'static str,
    },

    /// Story 84-6a (AC-10, AC-14) — pièce inconnue, d'un autre décompte ou
    /// d'une autre société : `404 VAT_RETURN_DOCUMENT_NOT_FOUND`, `details: {
    /// vatReturnId, documentId }`.
    #[error("Pièce de décompte introuvable : {document_id}")]
    VatReturnDocumentNotFound {
        vat_return_id: i64,
        document_id: i64,
    },

    /// Story 84-6a (AC-10, C-6a-13) — la ligne existe, mais le fichier est
    /// absent du dossier des documents ou n'a plus l'empreinte conservée :
    /// `410 VAT_RETURN_DOCUMENT_GONE`, `details: { documentId }`, jamais 500.
    #[error("Pièce de décompte non disponible : {document_id}")]
    VatReturnDocumentGone { document_id: i64 },

    // -------------------------------------------------------------------
    // Story 41-4a (Epic 41, refs #235) — les pièces jointes à une écriture
    // -------------------------------------------------------------------
    /// Pièce inconnue ou d'une autre société : `404
    /// JOURNAL_ENTRY_DOCUMENT_NOT_FOUND`, `details: { documentId }`.
    #[error("Pièce d'écriture introuvable : {document_id}")]
    JournalEntryDocumentNotFound { document_id: i64 },

    /// Fichier absent du dossier des documents, ou d'une autre empreinte : `410
    /// JOURNAL_ENTRY_DOCUMENT_GONE`, `details: { documentId }`.
    #[error("Fichier de pièce d'écriture absent ou altéré : {document_id}")]
    JournalEntryDocumentGone { document_id: i64 },

    /// Un gel refuse de joindre, de rattacher ou d'effacer : `409
    /// JOURNAL_ENTRY_DOCUMENT_FROZEN`, `details: { cause }`, la cause ayant la
    /// forme de celles d'`editPermission`.
    #[error("Pièce d'écriture figée : {motif:?}")]
    JournalEntryDocumentFrozen {
        motif: MotifGelPiece,
        cause: serde_json::Value,
    },

    /// Rattacher une pièce qui a une écriture : `409
    /// JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED`, `details: { documentId,
    /// journalEntryId }`.
    #[error("Pièce {document_id} déjà jointe à l'écriture {journal_entry_id}")]
    JournalEntryDocumentAlreadyAttached {
        document_id: i64,
        journal_entry_id: i64,
    },

    /// L'écriture a déjà le nombre de pièces admis : `409
    /// JOURNAL_ENTRY_DOCUMENT_LIMIT`, `details: { limit }`.
    #[error("Écriture au nombre maximal de pièces ({limit})")]
    JournalEntryDocumentLimit { limit: i64 },

    /// Pièce trop grande, vue par la couche `DefaultBodyLimit` ou par le
    /// handler : `413 JOURNAL_ENTRY_DOCUMENT_TOO_LARGE`, `details: { maxBytes }`.
    #[error("Pièce d'écriture trop grande")]
    JournalEntryDocumentTooLarge { max_bytes: usize },

    /// Formulaire refusé : `400 JOURNAL_ENTRY_DOCUMENT_INVALID`, `details: {
    /// field }`, `null` si aucun champ n'est en cause.
    #[error("Formulaire de pièce d'écriture refusé : {0:?}")]
    JournalEntryDocumentInvalid(MotifPieceInvalide),

    /// Story 84-3a (AC-14, validation P4) — au dépôt d'un rectificatif, la
    /// version remplacée n'est plus rouverte : `409 VAT_RETURN_NOT_CORRECTABLE`,
    /// `details: { reason: "not_reopened", status, kind, revision }` (corps de
    /// 84-4a AC-8 (3), qui la réemploie à la création d'un rectificatif).
    /// Story 84-7 (AC-10) : `annual` — identifiant et année de la concordance
    /// qui a regelé la version remplacée (brouillon devenu orphelin) ; ajoute
    /// `details.annualReturnId` et le message qui nomme la concordance.
    #[error("Version de décompte non corrigeable")]
    VatReturnNotCorrectable {
        reason: &'static str,
        status: Option<&'static str>,
        kind: Option<&'static str>,
        revision: Option<i32>,
        annual: Option<(i64, i16)>,
    },

    /// Story 84-4a (AC-3) — la version visée ne se rouvre pas : `409
    /// VAT_RETURN_NOT_REOPENABLE`, `details: { reason, year, period, revision }`,
    /// `reason` dans la liste close `not_filed`, `already_reopened`,
    /// `superseded`, `annual_not_correctable` ; message traduit par raison.
    /// `derniere_revision` (pour `superseded`) : la version à rouvrir, nommée
    /// par le message seulement, hors des `details`.
    #[error("Décompte de TVA non rouvrable ({reason})")]
    VatReturnNotReopenable {
        reason: &'static str,
        year: i16,
        period: i16,
        revision: i32,
        derniere_revision: Option<i32>,
    },

    /// Story tva1-4a (AC-5, C-4-8) — rôle TVA différé (`base_deferred`,
    /// `tax_deferred`) d'une ligne d'écriture saisie ou de ses attributs : refusé
    /// (Story 87-1a, C-1a-9 : les rôles différés ne sont écrits que par Kesh, à la
    /// validation des pièces d'une année en contre-prestations reçues) → `400
    /// VAT_ROLE_DEFERRED_NOT_SUPPORTED`, `details: { line }` (rang 1-based).
    #[error("Rôle TVA différé refusé à la saisie (ligne {line})")]
    VatRoleDeferredNotSupported { line: usize },

    /// Story tva1-3 (AC-12) — refus de droit d'un réglage TVA :
    /// `400 VAT_PERIODICITY_INCOMPATIBLE`, `400 VAT_FLAT_RATE_NOT_ALLOWED`,
    /// `409 VAT_REGISTRATION_OVERLAP`, `409 VAT_YEAR_FILED`. Message en français
    /// littéral (la règle et sa source), comme `routes/vat.rs` ; l'écran traduit
    /// par le code.
    #[error("Réglage TVA refusé : {0}")]
    VatSettingsRefused(kesh_core::accounting::vat_settings::Refus),

    /// Story tva1-3 (AC-11) — une mutation réelle dont un avertissement rendu est
    /// de nature `exception` exige un motif → `400 VAT_SETTINGS_REASON_REQUIRED`,
    /// `details: { warnings }`.
    #[error("Un motif est exigé")]
    VatSettingsReasonRequired { warnings: serde_json::Value },

    /// Story 82-1a (AC-4) — un refus de l'assistant de TVA
    /// (`POST /journal-entries/vat-assistant`), rendu par **une** table,
    /// [`vat_assistant_refusal`] : `400`, son code, son message traduit et ses
    /// `details`.
    #[error("Assistant de TVA : refus {0:?}")]
    VatAssistantRefused(VatAssistantRefusal),

    /// Import : aucun compte bancaire non archivé n'est le solde de ce compte du
    /// prestataire → `404 PROVIDER_ACCOUNT_NOT_FOUND`, `details: { account }`.
    #[error("Aucun compte bancaire pour le compte {account}")]
    ProviderAccountNotFound { account: String },

    /// Import : des devises du fichier n'ont pas de compte bancaire de ce compte
    /// du prestataire → `422 PROVIDER_CURRENCY_ACCOUNT_MISSING`, `details: {
    /// currencies }` (toutes, triées). Un solde n'est jamais créé d'office.
    #[error("Devises sans compte bancaire : {}", currencies.join(", "))]
    ProviderCurrencyAccountMissing { currencies: Vec<String> },

    /// Import : le fichier PayPal est refusé par le lecteur (38-11a) → `422
    /// PAYPAL_CSV_INVALID`, `details: { reason, … }` — `reason` est le code du
    /// lecteur (`PAYPAL_CSV_MISSING_COLUMNS`, `PAYPAL_CSV_LINES`, …), avec
    /// `columns` (colonnes manquantes) ou `lines` (erreurs de ligne, forme
    /// `{ line, field, code, value }`).
    #[error("Fichier PayPal refusé : {reason}")]
    PaypalCsvInvalid {
        reason: &'static str,
        details: serde_json::Value,
    },

    // ----- Story 39-11b (Epic 39) — l'import des relevés Wise -----
    /// Import Wise : un fichier est refusé par le lecteur (39-11a) → `422
    /// WISE_CSV_INVALID`, `details: { filename, archive, reason, … }` —
    /// `archive` = le zip d'où vient le fichier, `null` pour un fichier envoyé
    /// à part (Story 39-11d, revue P1, M2) ; `reason` est le
    /// code fermé du lecteur (`WISE_CSV_MISSING_COLUMNS`, `WISE_CSV_LINES`, …),
    /// avec `columns`, `lines` (forme `{ line, field, code, value }`),
    /// `currencies`, `id` et `lines`, ou `line`, `expected`, `found` selon le
    /// motif. Rien n'est importé, d'aucun fichier.
    #[error("Fichier Wise {filename} refusé : {reason}")]
    WiseCsvInvalid {
        filename: String,
        reason: &'static str,
        details: serde_json::Value,
    },

    /// Import Stripe : le fichier est refusé par le lecteur (40-7a) → `422
    /// STRIPE_CSV_INVALID`, `details: { reason, … }` — `reason` est le code du
    /// lecteur, avec `columns` (colonnes manquantes ; `source_id|charge_id`
    /// s'accompagne de la marche à suivre dans Stripe) ou `lines` (erreurs de
    /// ligne, forme `{ line, field, code, value }`).
    #[error("Fichier Stripe refusé : {reason}")]
    StripeCsvInvalid {
        reason: &'static str,
        details: serde_json::Value,
    },

    /// Import Wise : un relevé a été exporté sans l'option « frais indiqués
    /// séparément » (Story 39-11e, D5) → `422 WISE_CSV_FEES_NOT_SEPARATED`,
    /// `details: { filename, archive, lines, count }` — `archive` = le zip
    /// d'où vient le fichier, `null` pour un fichier envoyé à part ; `lines` =
    /// les lignes à frais sans leur ligne `FEE-` (au plus 100), `count` = leur
    /// nombre. Code propre, et non `WISE_CSV_INVALID`, pour que le message
    /// soit une consigne. Rien n'est importé.
    #[error("Fichier Wise {filename} exporté sans les frais séparés")]
    WiseCsvFeesNotSeparated {
        filename: String,
        archive: Option<String>,
        lines: Vec<usize>,
        count: usize,
    },

    /// Import Wise : un zip du formulaire est refusé (Story 39-11e, D3 et D4)
    /// → `422 WISE_ZIP_INVALID`, `details: { filename, reason, entry? }` et,
    /// selon la raison, `max` (`TOO_MANY_ENTRIES`) ou `maxBytes`
    /// (`TOO_LARGE`) ; `reason` ∈ `UNREADABLE`, `TOO_MANY_ENTRIES`,
    /// `TOO_LARGE`, `UNSAFE_PATH`, `ENCRYPTED`, `UNSUPPORTED_COMPRESSION`,
    /// `NO_CSV`. Rien n'est importé.
    #[error("Archive Wise {filename} refusée : {reason}")]
    WiseZipInvalid {
        filename: String,
        reason: &'static str,
        entry: Option<String>,
        extra: serde_json::Value,
    },

    /// Import Wise : deux fichiers portent la même devise → `422
    /// WISE_DUPLICATE_CURRENCY_FILE`, `details: { currency, filenames }`.
    #[error("Deux fichiers Wise en {currency}")]
    WiseDuplicateCurrencyFile {
        currency: String,
        filenames: Vec<String>,
    },

    /// Compte de versement d'un compte Stripe refusé → `400
    /// STRIPE_PAYOUT_ACCOUNT_INVALID`, `details: { bankAccountId, reason }`,
    /// `reason` ∈ `not_found`, `archived`, `closed`, `credit_card`, `stripe`,
    /// `paypal`, `currency`.
    #[error("Compte de versement refusé ({reason})")]
    StripePayoutAccountInvalid {
        bank_account_id: i64,
        reason: &'static str,
    },

    // ----- Story 38-12a (socle S4) — téléchargement par l'API d'un prestataire -----
    /// Période d'un téléchargement refusée → `400 PROVIDER_PERIOD_INVALID`,
    /// `details: { provider, reason, historyYears }`, `reason` ∈
    /// `from_after_to`, `future`, `too_old` ; `historyYears` est la profondeur
    /// d'historique du prestataire (3 pour PayPal, 30 pour Stripe), que le texte
    /// du refus `too_old` dit à l'écran.
    #[error("Période refusée ({reason})")]
    ProviderPeriodInvalid {
        provider: &'static str,
        reason: &'static str,
        history_years: u32,
    },
    /// Aucune série d'identifiants pour ce libellé → `422
    /// PROVIDER_API_NOT_CONFIGURED`, `details: { provider, account }`.
    #[error("API non configurée pour le compte {account}")]
    ProviderApiNotConfigured {
        provider: &'static str,
        account: String,
    },
    /// Un téléchargement tourne déjà pour ce compte, quelle que soit sa
    /// période → `409 PROVIDER_DOWNLOAD_RUNNING`, `details: { provider, jobId,
    /// from, to }` (`from`/`to` : la période de la tâche en cours, `AAAA-MM-JJ`,
    /// sa fin étant la fin lue).
    #[error("Téléchargement déjà en cours ({job_id})")]
    ProviderDownloadRunning {
        provider: &'static str,
        job_id: u64,
        from: chrono::NaiveDate,
        to: chrono::NaiveDate,
    },
    /// Identifiants refusés par le prestataire (jeton refusé, ou 401 après
    /// renouvellement) → `PROVIDER_AUTH_FAILED` (502 ; issue d'une tâche).
    #[error("Identifiants refusés par le prestataire")]
    ProviderAuthFailed { provider: &'static str },
    /// L'application du prestataire n'a pas le droit demandé (403) →
    /// `PROVIDER_PERMISSION_DENIED` (502).
    #[error("Droits insuffisants chez le prestataire")]
    ProviderPermissionDenied { provider: &'static str },
    /// Six essais limités en débit (429) → `PROVIDER_RATE_LIMITED` (503),
    /// `details: { provider, window?, page? }`.
    #[error("Débit limité par le prestataire")]
    ProviderRateLimited {
        provider: &'static str,
        window: Option<String>,
        page: Option<u32>,
    },
    /// Six essais en 5xx ou délai dépassé → `PROVIDER_UNAVAILABLE` (503),
    /// `details: { provider, window?, page? }`.
    #[error("Prestataire indisponible")]
    ProviderUnavailable {
        provider: &'static str,
        window: Option<String>,
        page: Option<u32>,
    },
    /// Réponse du prestataire illisible, trop grande, ou dont les transactions
    /// sont refusées → `PROVIDER_RESPONSE_INVALID` (502), `details: { provider,
    /// … }` (`lines`, `transactionId`, `reason`).
    #[error("Réponse du prestataire refusée")]
    ProviderResponseInvalid {
        provider: &'static str,
        details: serde_json::Value,
    },
    /// Tout autre refus du prestataire → `PROVIDER_API_ERROR` (502),
    /// `details: { provider, window?, page? }`. Jamais le texte du prestataire.
    #[error("Refus du prestataire")]
    ProviderApiError {
        provider: &'static str,
        window: Option<String>,
        page: Option<u32>,
    },

    // ----- Story 34-11a2 (#972) — la carte de crédit -----
    /// Le nom ou la description d'un compte bancaire porte un **numéro de carte
    /// complet** (`kesh_core::card_number`, C-e341-15) → `400
    /// CARD_NUMBER_NOT_ALLOWED`, `details.field` (`bankName` | `description` |
    /// `cardLast4` — un numéro complet collé dans le champ des quatre chiffres).
    /// Kesh ne garde que les quatre derniers chiffres.
    #[error("Numéro de carte complet refusé dans le champ {field}")]
    CardNumberNotAllowed { field: &'static str },

    /// Une carte de crédit sans compte lié, ou liée à un compte qui n'est pas un
    /// **passif** (C-e341-16) → `400 CREDIT_CARD_LEDGER_MUST_BE_LIABILITY`,
    /// `details.accountId` (`null` sans lien). Création, `PUT`, `PATCH`.
    #[error("Une carte de crédit se lie à un compte de passif")]
    CreditCardLedgerMustBeLiability { account_id: Option<i64> },

    /// `PUT` qui demande un autre type que celui du compte (C-e341-30) → `400
    /// BANK_ACCOUNT_KIND_IMMUTABLE`. Un `accountKind` absent vaut le type
    /// courant.
    #[error("Le type d'un compte bancaire ne se change pas")]
    BankAccountKindImmutable,

    /// IBAN, QR-IBAN ou `isPrimary` fournis pour une carte de crédit → `400
    /// CREDIT_CARD_FIELD_NOT_ALLOWED`, `details.field`.
    #[error("Champ refusé pour une carte de crédit : {field}")]
    CreditCardFieldNotAllowed { field: &'static str },

    /// `cardLast4` fourni pour un compte bancaire (C-e341-42) → `400
    /// BANK_ACCOUNT_FIELD_NOT_ALLOWED`, `details.field` — au lieu du `500` du
    /// `CHECK` de `card_last4`.
    #[error("Champ refusé pour un compte bancaire : {field}")]
    BankAccountFieldNotAllowed { field: &'static str },

    // ----- Story 8-2 — Bank profiles + CSV import -----
    /// Profil CSV introuvable / cross-tenant (pattern KF-002) → `404`.
    /// Aussi utilisé pour `auto-match aucun profil ne matche le filename`
    /// (cf. §profile-matching).
    #[error("Profil bancaire introuvable")]
    BankCsvProfileNotFound {
        available_profiles: Vec<BankProfileSummary>,
    },

    /// Story 27-3 (#626) — l'empreinte d'aperçu envoyée à la création
    /// (`previewFingerprint`) ne correspond plus aux entrées de la création :
    /// le profil, le compte ou le fichier a changé depuis l'aperçu → `409`
    /// `BANK_IMPORT_PREVIEW_STALE`, aucun import.
    #[error("Aperçu d'import périmé")]
    BankImportPreviewStale,

    // ----- Story v016-2a (#816) — relevé saisi à la main -----
    /// Une règle du relevé saisi (AC-4, règles 1 à 5) est violée, ou une chaîne
    /// est absente, vide ou mal formée → `400 BANK_STATEMENT_INVALID`.
    /// `field` et `reason` sont pris dans les ensembles **fermés**
    /// `ManualStatementField` / `ManualStatementReason` de kesh-core ; `line`
    /// est le rang 1-based dans le tableau envoyé, `None` pour l'entête.
    #[error("Relevé saisi invalide ({field} : {reason})")]
    BankStatementInvalid {
        line: Option<usize>,
        field: &'static str,
        reason: &'static str,
    },

    /// `départ + crédits − débits ≠ arrivée`, égalité exacte, sans
    /// confirmation possible (C-v016-2-4) → `422 BANK_STATEMENT_UNBALANCED`.
    #[error("Relevé saisi déséquilibré (écart {diff})")]
    BankStatementUnbalanced {
        opening: String,
        closing: String,
        computed_closing: String,
        diff: String,
    },

    /// Lignes du relevé saisi qui ont une transaction existante de même
    /// empreinte, sans `confirmDuplicateLines` → `422
    /// BANK_STATEMENT_DUPLICATE_LINES`. `lines` : `(rang 1-based,
    /// transaction existante)`. Aucune option « ignorer » (C-v016-2-6).
    #[error("Lignes déjà présentes")]
    BankStatementDuplicateLines { lines: Vec<(usize, i64)> },

    /// Solde de départ ≠ clôture du relevé précédent à solde, sans
    /// `confirmOpeningBalanceGap` → `422 BANK_STATEMENT_OPENING_BALANCE_GAP`
    /// (C-v016-2-5).
    #[error("Solde de départ différent de la clôture du relevé précédent")]
    BankStatementOpeningBalanceGap {
        expected: String,
        entered: String,
        previous_import_id: i64,
        previous_period_to: chrono::NaiveDate,
    },

    /// Encoding détecté n'est pas dans `{UTF-8, ISO-8859-1}` v0.1 → `422`.
    #[error("Encoding non supporté v0.1")]
    BankCsvUnsupportedEncoding { detected: Option<String> },

    /// Encoding détecté diverge de celui du profil sans
    /// `confirmEncodingMismatch=true` → `422` (Pass 1 H5).
    #[error("Encoding mismatch profil vs détecté")]
    BankCsvEncodingMismatch { profile: String, detected: String },

    /// Au moins une ligne du CSV échoue au parsing → `422` strict reject
    /// FR51. Liste les erreurs (cap 100, Pass 2 H'1).
    ///
    /// Story 8-3 — `reason` optionnel discrimine le cas
    /// `"no_valid_lines_to_commit"` (`confirmPartialImport=true` sur
    /// CSV avec 0 lignes valides — AC #16).
    #[error("Échec parsing CSV partiel")]
    BankCsvParsePartialFailure {
        lines: Vec<CsvLineErrorPayload>,
        total_errors: usize,
        truncated: bool,
        reason: Option<&'static str>,
    },

    /// Validation profil failed (XOR, séparateurs distincts, regex
    /// invalide, chrono format, longueurs, etc.) → `422`.
    #[error("Profil bancaire invalide : {0}")]
    BankCsvProfileValidation(String),

    /// UNIQUE `(company_id, bank_name)` violation → `409`.
    #[error("Profil bancaire dupliqué (bank_name déjà utilisé)")]
    BankCsvProfileDuplicate,

    /// Profil DB corrompu (column_mapping JSON invalide ou indices
    /// hors-borne sur le 1er record) → `500` (jamais utilisateur).
    #[error("Profil bancaire mal configuré : {0}")]
    BankCsvProfileMisconfigured(String),

    /// Fichier CSV vide ou 0 lignes de données après header skip → `422`.
    #[error("Fichier CSV vide : {reason}")]
    BankCsvEmptyFile { reason: String },

    /// Au moins une ligne porte un montant de signe contraire à sa colonne
    /// (Story 26-1, #620) → `422 BANK_CSV_AMOUNT_SIGN_MISMATCH`. **Refus
    /// entier, non confirmable** : `confirmPartialImport` ne s'y applique
    /// pas (importer les seules lignes « valides » reproduirait #620). Rendu
    /// en preview comme en import.
    ///
    /// `whole_debit_column` choisit le message : vrai (au moins deux débits
    /// lus, tous en défaut) → « réglez le sens des débits du profil » ; faux
    /// → une ou quelques lignes (une extourne, par exemple), listées.
    #[error("Montant de signe contraire à sa colonne")]
    BankCsvAmountSignMismatch {
        lines: Vec<CsvLineErrorPayload>,
        total_errors: usize,
        truncated: bool,
        whole_debit_column: bool,
    },

    /// La dernière ligne ignorée du profil porte déjà une date : le nombre
    /// de lignes à ignorer est trop grand (Story 26-1, #621) →
    /// `422 BANK_CSV_HEADER_SKIPS_DATA`, `details.line`.
    #[error("Ligne {line} ignorée mais datée : trop de lignes à ignorer")]
    BankCsvHeaderSkipsData { line: usize },

    /// Le relevé CSV porte plusieurs devises parmi ses lignes valides
    /// (Story 27-2, #624) → `422 BANK_CSV_MIXED_CURRENCIES`,
    /// `details.currencies` (triées, au plus 10). Non confirmable.
    #[error("Relevé CSV à plusieurs devises : {}", currencies.join(", "))]
    BankCsvMixedCurrencies { currencies: Vec<String> },

    /// Format de fichier non supporté (ni CAMT ni CSV) → `415`.
    #[error("Format de fichier non supporté")]
    BankImportUnsupportedFormat,

    // ----- Story 8-4 — Reconciliation -----
    /// Advisory lock `GET_LOCK('reconcile:{base}:{company}:{account}', timeout)`
    /// non acquis dans les `timeout_secs` secondes → `409`.
    #[error("Compte verrouillé par une autre opération de réconciliation")]
    ReconciliationAccountLocked {
        bank_account_id: i64,
        timeout_secs: u32,
    },

    /// `RELEASE_LOCK` failure (HP3-1 Pass 3 + HP4-1/HP5-1 Pass 4-5
    /// caller pattern correction) → `500`. Le lock advisory est rendu au
    /// retour de la connexion au pool (`kesh_db::pool::avec_remise_a_zero_de_session`,
    /// 0.17.4, #842).
    #[error("Échec de libération du verrou de réconciliation")]
    ReconciliationLockReleaseFailed { bank_account_id: i64 },

    /// Story 25-4-c2 (#480) — la transaction d'un lot d'acceptation a été
    /// annulée par InnoDB (interblocage). **Rejouable** : `post_accept` la
    /// rejoue ; elle n'arrive au client, en `500`, qu'une fois les tentatives
    /// épuisées.
    #[error("Transaction de réconciliation annulée par un interblocage")]
    ReconciliationTransactionAborted,

    // ----- Story 8-5a-base — réconciliation manuelle FR45 -----
    /// Le `bank_account` ciblé n'a pas de `journal_account_id`
    /// configuré (8-5a-zero foundation). Le user doit configurer le
    /// compte comptable lié via la page `/bank-accounts` avant
    /// d'utiliser le manual match → `412 Precondition Failed`,
    /// code `BANK_ACCOUNT_NOT_CONFIGURED`. Body inclut
    /// `details.bankAccountId` + `details.hint` lien UX.
    #[error("Compte bancaire non configuré (journal_account_id manquant) : id={bank_account_id}")]
    BankAccountNotConfigured { bank_account_id: i64 },

    // ----- Story v014-1 — CRUD bank_accounts post-onboarding -----
    /// Tentative d'archivage d'un compte bancaire qui a encore des
    /// `bank_transactions` associées → `412 Precondition Failed`, code
    /// `BANK_ACCOUNT_HAS_TRANSACTIONS`, body inclut `details.transactionCount`.
    /// Story v014-1 AC#8 — refus inconditionnel toutes statuts confondus
    /// (auditabilité CO Art. 958f).
    #[error("Compte bancaire avec {transaction_count} transaction(s) — archivage refusé")]
    BankAccountHasTransactions { transaction_count: i64 },

    /// Tentative d'archivage du compte principal alors qu'au moins un autre
    /// compte ni archivé ni clos existe (Story 28-4a) → `412 Precondition Failed`, code
    /// `BANK_ACCOUNT_CANNOT_ARCHIVE_PRIMARY`. AC#9 — l'utilisateur doit
    /// d'abord transférer le primary à un autre compte.
    #[error("Compte principal — définir un autre compte comme principal avant d'archiver celui-ci")]
    BankAccountCannotArchivePrimary,

    // ----- Story 28-4a (#642) — le compte bancaire clos -----
    /// Le compte visé est clos (lecture seule) → `409 BANK_ACCOUNT_CLOSED`,
    /// `details.bankAccountId`. Produite par les **pré-vols** de route ; les
    /// chemins de dépôt remontent `DbError::BankAccountClosed` dans
    /// `AppError::Database`, rendu par la **même** fonction
    /// (`bank_account_closed_response`).
    #[error("Compte bancaire clos — lecture seule : id={bank_account_id}")]
    BankAccountClosed { bank_account_id: i64 },

    /// Réouverture d'un compte qui n'est pas clos → `409 BANK_ACCOUNT_NOT_CLOSED`.
    #[error("Compte bancaire non clos")]
    BankAccountNotClosed,

    /// Clôture du compte principal → `412 BANK_ACCOUNT_CANNOT_CLOSE_PRIMARY`.
    #[error("Compte principal — désigner un autre compte principal avant de le clore")]
    BankAccountCannotClosePrimary,

    /// Clôture d'un compte qui porte des transactions non rapprochées
    /// (rejetées comprises) → `412 BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS`,
    /// `details.pendingCount`.
    #[error(
        "Compte bancaire avec {pending_count} transaction(s) non rapprochée(s) — clôture refusée"
    )]
    BankAccountHasPendingTransactions { pending_count: i64 },

    /// Clôture d'un compte qui porte un lot de paiement généré, ni confirmé ni
    /// annulé → `412 BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES`, `details.batchCount`.
    #[error("Compte bancaire avec {batch_count} lot(s) de paiement ouvert(s) — clôture refusée")]
    BankAccountHasOpenPaymentBatches { batch_count: i64 },

    /// Tentative d'utiliser le CRUD `/api/v1/bank-accounts` pendant
    /// l'onboarding (step < 7) → `412 Precondition Failed`, code
    /// `ONBOARDING_NOT_COMPLETE`. Story v014-1 AC#2 — pendant l'onboarding,
    /// utiliser `POST /api/v1/onboarding/bank-account`.
    #[error("L'onboarding doit être terminé avant de gérer les comptes bancaires")]
    OnboardingNotComplete,

    /// L'exercice fiscal couvrant `entry_date` est inexistant ou
    /// `Closed` lors du flow `/reconciliation/manual` (8-5a-base) →
    /// `409 RECONCILIATION_FISCAL_YEAR_CLOSED`.
    ///
    /// **Distinct de `AppError::FiscalYearClosed { date: String }`**
    /// (Story 3-4 — variant générique journal_entries, mappe → 400
    /// avec code `FISCAL_YEAR_CLOSED`). Le variant reconciliation
    /// utilise `entry_date: NaiveDate` (pas String) cohérent avec
    /// `ReconciliationError::FiscalYearClosed { entry_date }` qui
    /// remonte directement depuis la closure `with_account_lock_past_commit`.
    #[error("Exercice fiscal clos pour la date {entry_date}")]
    ReconciliationFiscalYearClosed { entry_date: chrono::NaiveDate },

    /// Le `bank_transaction` ciblé n'est pas (ou plus) en status
    /// `pending` — couvre 4 cas distincts en un code
    /// (`find_strictly_pending_by_id_for_account` retourne `None`) :
    /// (a) tx introuvable, (b) tx déjà `reconciled`, (c) tx
    /// cross-tenant, (d) tx cross-account. → `404
    /// RECONCILIATION_TRANSACTION_NOT_PENDING` (anti-énumération
    /// KF-002 — pas 409 puisque le helper ne distingue pas les causes).
    #[error("Transaction bancaire non pending : id={bank_transaction_id}")]
    ReconciliationTransactionNotPending { bank_transaction_id: i64 },

    /// Story 28-5a (#526) — l'annulation d'un rejet
    /// (`POST /reconciliation/transactions/{id}/unreject`) vise une transaction
    /// qui n'est pas rejetée : jamais rejetée, rejet déjà annulé, ou
    /// rapprochée au sens d'`is_reconciled` (marquée ou non) →
    /// `409 RECONCILIATION_TRANSACTION_NOT_REJECTED`, `details.bankTransactionId`.
    /// Une transaction introuvable rend `404 NOT_FOUND`, pas ce code.
    #[error("Transaction bancaire non rejetée : id={bank_transaction_id}")]
    ReconciliationTransactionNotRejected { bank_transaction_id: i64 },

    /// Story 29-8 (#670) — le rattachement
    /// (`POST /reconciliation/transactions/{id}/link`) vise un règlement que la
    /// règle n'admet pas : la transaction n'est pas un crédit en CHF, ou le
    /// règlement n'est pas un virement sur ce compte bancaire (compte interne
    /// ou solde compris), son montant ne correspond pas, son écriture est déjà
    /// rapprochée ou passée sur un ancien compte du grand livre — **un seul
    /// code** pour les conditions 1 à 4 (C-29-8-10). L'écran n'offre que des
    /// candidats : ce
    /// refus ne se voit que par une course ou un appel direct ; relire la
    /// liste. → `409 RECONCILIATION_SETTLEMENT_NOT_LINKABLE`,
    /// `details.bankTransactionId` et `details.settlementId`.
    #[error(
        "Règlement non rattachable : transaction={bank_transaction_id}, règlement={settlement_id}"
    )]
    ReconciliationSettlementNotLinkable {
        bank_transaction_id: i64,
        settlement_id: i64,
    },

    /// Story v017-3a (#671) — le rattachement à une écriture déjà passée
    /// (`POST /reconciliation/transactions/{id}/link-entry`) vise une écriture
    /// que la règle n'admet pas : la transaction n'est pas en CHF ou son
    /// montant est nul, ou le mouvement de l'écriture sur le compte du grand
    /// livre de la banque n'égale pas le montant, ou l'écriture est déjà
    /// rapprochée, contre-passée ou contre-passation, ou c'est un règlement
    /// client par virement sur ce compte bancaire (rattaché par `…/link`) —
    /// **un seul code** pour les conditions 1 à 6. L'écran n'offre que des
    /// candidates : ce refus ne se voit que par une course ou un appel direct ;
    /// relire les listes. → `409 RECONCILIATION_ENTRY_NOT_LINKABLE`,
    /// `details.bankTransactionId` et `details.journalEntryId`.
    #[error(
        "Écriture non rattachable : transaction={bank_transaction_id}, écriture={journal_entry_id}"
    )]
    ReconciliationEntryNotLinkable {
        bank_transaction_id: i64,
        journal_entry_id: i64,
    },

    // ----- Story 8-5a-bis — split FR48 -----
    /// `sum(splits) != tx.amount.abs()` (Decimal exact, pas de tolérance)
    /// → `400 RECONCILIATION_SPLIT_IMBALANCE`. Body `details = {
    /// expected, actual, difference }` (string Decimal cohérent AC #95).
    #[error(
        "Éclatement de transaction non équilibré : attendu {expected}, reçu {actual}, écart {difference}"
    )]
    ReconciliationSplitImbalance {
        expected: rust_decimal::Decimal,
        actual: rust_decimal::Decimal,
        difference: rust_decimal::Decimal,
    },
    //
    // M6 Pass 1 code review — variants supprimés :
    // - `ReconciliationAlreadyReconciled { bank_transaction_id }` :
    //   le cas est représenté par `FailedProposal { error_code:
    //   "RECONCILIATION_ALREADY_RECONCILED" }` per-proposal au lieu
    //   de remonter en `AppError` global → variant dead code.
    // - `ReconciliationInvoiceNotEligible { invoice_id, reason }` :
    //   idem, le 409 invoice-eligibility est représenté en
    //   `FailedProposal` per-proposal (4 reasons enum dans
    //   `details.reason`).

    // ----- Story 8-5b — rules engine FR47 -----
    /// `reconciliation_rule` ciblée par `find_by_id_for_company`
    /// retourne `None` OU rule archivée (active=false) lors du flow
    /// `accept-with-rule` step 2 ou des handlers PATCH/DELETE /rules
    /// → `404 RECONCILIATION_RULE_NOT_FOUND`.
    #[error("Règle de réconciliation introuvable : id={rule_id}")]
    ReconciliationRuleNotFound { rule_id: i64 },

    /// Création/réactivation d'une rule active avec mêmes `(company_id,
    /// match_type, match_value)` qu'une autre rule active existante
    /// (violation `uq_reconciliation_rules_match_active`). Détecté via
    /// [`kesh_db::repositories::reconciliation_rules::is_duplicate_rule_constraint`]
    /// → `409 RECONCILIATION_RULE_DUPLICATE`. Body inclut
    /// `details.matchType` + `details.matchValue`.
    #[error(
        "Règle de réconciliation déjà existante : match_type={match_type}, match_value={match_value}"
    )]
    ReconciliationRuleDuplicate {
        match_type: String,
        match_value: String,
    },

    /// **Pass 4 LOW#6 annotation** : variant défini pour complétude
    /// `From<ReconciliationError>` mais **jamais émis comme HTTP 400
    /// global** — `accept_one_rule` retourne `Err(FailedProposal {
    /// error_code: "RECONCILIATION_RULE_MISMATCH" })` per-proposal.
    /// Garder le variant pour conversion exhaustive ; il est en
    /// pratique unreachable côté handler global.
    #[error("Règle de réconciliation : compte mismatch (rule_id={rule_id})")]
    ReconciliationRuleMismatch { rule_id: i64 },

    /// Idem `ReconciliationRuleMismatch` — variant exhaustif jamais
    /// émis comme HTTP global. `accept_one_rule` retourne
    /// `FailedProposal { error_code: "RECONCILIATION_RULE_NO_LONGER_MATCHES" }`
    /// per-proposal.
    #[error("Règle de réconciliation : ne match plus la transaction (rule_id={rule_id})")]
    ReconciliationRuleNoLongerMatches { rule_id: i64 },

    // --- Story 9-1 (Rapports comptables) ---
    /// L'exercice fiscal demandé n'existe pas (ou n'appartient pas à la company
    /// du current user). 404 `FISCAL_YEAR_NOT_FOUND`.
    #[error("Exercice fiscal introuvable (fiscal_year_id={fiscal_year_id})")]
    ReportFiscalYearNotFound { fiscal_year_id: i64 },

    /// La période demandée dépasse les bornes de l'exercice fiscal. Body 400
    /// avec `details: { fyStart, fyEnd, requestedStart, requestedEnd }`.
    ///
    /// Pass 3 BH3-03 : ce variant utilise un body JSON ad-hoc divergent du
    /// pattern `build_response` standard car `ErrorBody` n'a pas de champ
    /// `details`. Refactor v0.2 (L69 dette tracée).
    #[error(
        "Période hors exercice : start={requested_start} end={requested_end} \
         fy=[{fy_start};{fy_end}]"
    )]
    ReportPeriodOutOfFiscalYear {
        fy_start: chrono::NaiveDate,
        fy_end: chrono::NaiveDate,
        requested_start: chrono::NaiveDate,
        requested_end: chrono::NaiveDate,
    },

    // --- Story 12-5c — import répertoire de factures (#194) ---
    /// Un import du répertoire inbox est **déjà en cours** (verrou de run F6 non
    /// acquis) → `409 INBOX_IMPORT_ALREADY_RUNNING`. Exception globale du pattern
    /// batch (un refus en amont du traitement per-fichier) — distinct d'un rapport
    /// `{accepted, failed}` partiel, pour que 12-5d le discrimine dans son `catch`.
    #[error("Un import du répertoire est déjà en cours")]
    InboxImportAlreadyRunning,

    /// `POST /imported-supplier-invoices/{id}/complete` (ou `/discard`) sur une
    /// row dont le `status != 'to_complete'` → `409 IMPORT_NOT_PENDING_COMPLETION`,
    /// `details: { currentStatus }`. Permet à 12-5d de distinguer « déjà
    /// complétée/écartée » d'une erreur serveur 500.
    #[error("Facture importée non en attente de complétion (statut : {current_status})")]
    ImportNotPendingCompletion { current_status: String },

    /// Rejet métier d'une complétion (steps 3/4/6 pré-`create_in_tx`) → `400`
    /// avec un `error_code` **canonique distinct** (`CURRENCY_NOT_SUPPORTED`,
    /// `IBAN_REFERENCE_MISMATCH`, `AMOUNT_MISMATCH`) pour que 12-5d guide
    /// l'utilisateur sans parser le message. Mono-item (pas un `FailedProposal`).
    /// `details` optionnel (ex. montants de la réconciliation).
    #[error("Complétion refusée [{error_code}] : {message}")]
    ImportCompletionRejected {
        error_code: &'static str,
        message: String,
        details: Option<serde_json::Value>,
    },

    /// Story 30-2b (AC12-bis, C-30-2-20) — coordonnées de paiement refusées par
    /// la conversion commune de `POST /supplier-invoices` et de la complétion
    /// sans QR → `400 INVALID_PAYMENT_DETAILS`, `details: { field, reason }`.
    ///
    /// `field` ∈ {`creditorIban`, `creditorQrIban`, `paymentReference`} ;
    /// `reason` est un **code** (sept motifs : `INVALID_IBAN`,
    /// `QR_IBAN_IN_IBAN_FIELD`, `NOT_A_QR_IBAN`, `BOTH_IBANS`, `QRR_REQUIRED`,
    /// `INVALID_QRR`, `REFERENCE_TOO_LONG`), jamais une phrase : l'écran affiche
    /// le libellé du motif sous le champ nommé.
    #[error("Coordonnées de paiement invalides [{field} : {reason}]")]
    InvalidPaymentDetails {
        field: &'static str,
        reason: &'static str,
    },

    /// Story 30-2b (AC11, C-30-2-9) — la complétion d'un document **avec** QR
    /// reçoit un corps qui porte IBAN, QR-IBAN, référence ou montant attendu :
    /// ces valeurs viennent du document et ne se modifient pas →
    /// `400 QR_FIELDS_FROM_DOCUMENT`. Un écart silencieux entre ce qui a été
    /// saisi et ce qui est enregistré serait muet.
    #[error("Coordonnées de paiement fournies pour un document à QR-code")]
    QrFieldsFromDocument,

    /// Story v017-4a (#853, AC-14) — l'échéance d'une facture fournisseur
    /// précède sa date → `400 SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE`,
    /// `details { invoiceDate, dueDate }` (`AAAA-MM-JJ`). Création, complétion
    /// et `PUT` ; une facture existante ainsi datée reste lisible et payable.
    #[error("Échéance antérieure à la date de la facture")]
    SupplierInvoiceDueBeforeInvoiceDate {
        invoice_date: chrono::NaiveDate,
        due_date: chrono::NaiveDate,
    },

    /// Contrôle de forme refusé sur `POST /api/v1/opening-balances/complete`
    /// (Story 25-7, #445) → **400** avec un code `OPENING_COMPLEMENT_*` par
    /// cause (aucune ligne, trop de lignes, montant, compte en double).
    #[error("Complément des soldes de départ refusé [{error_code}] : {message}")]
    OpeningComplementInvalid {
        error_code: &'static str,
        message: String,
    },

    /// `GET .../source-document` : la facture n'a **pas** de justificatif stocké
    /// (row absente, ou facture créée directement 12-2 sans import — L5) →
    /// `404 SOURCE_DOCUMENT_NOT_FOUND`. JAMAIS 500.
    #[error("Justificatif introuvable")]
    SourceDocumentNotFound,

    /// `POST .../complete` ou `.../discard` : la facture **importée** (staging)
    /// n'existe pas pour la company courante (id inconnu ou cross-company IDOR) →
    /// `404 IMPORTED_INVOICE_NOT_FOUND`. Distinct de `SourceDocumentNotFound`
    /// (download d'un justificatif) — un même code sur deux endpoints sémantiques
    /// différents tromperait le `catch` du frontend 12-5d (code-review 12-5c
    /// EC1/BH2/AA4, consensus 3 reviewers).
    #[error("Facture importée introuvable")]
    ImportedInvoiceNotFound,

    /// `GET .../source-document` : la **métadonnée** existe mais le fichier sur
    /// disque est absent (restore métadonnée-seule L1/F7), ou n'a plus l'empreinte
    /// enregistrée (Story 120-7c, #2283) → `410 SOURCE_DOCUMENT_GONE`.
    #[error("Fichier du justificatif absent ou altéré")]
    SourceDocumentGone,

    /// Story 30-2c (AC19) — `POST /supplier-invoices/{id}/source-document` vers
    /// une facture qui a **déjà** un document (violation de l'unicité de
    /// `supplier_invoice_id`) → `409 SOURCE_DOCUMENT_ALREADY_ATTACHED`.
    #[error("La facture a déjà un document")]
    SourceDocumentAlreadyAttached,

    // --- Story 20-1 — socle templates d'e-mail (#224) ---
    /// `PUT /admin/email-templates/{type}/{language}` : `subject`/`body`
    /// référencent un ou plusieurs tokens `{var}` hors de
    /// `EmailTemplateType::allowed_variables()` → `422`. Les tokens
    /// inconnus sont exposés en `details.unknownVariables` pour que le
    /// futur éditeur Admin (Story 20-2) les surligne sans parser le message.
    #[error("Template invalide : variables inconnues {unknown_vars:?}")]
    EmailTemplateUnknownVariables { unknown_vars: Vec<String> },
}

// --- Story 9-1 : From<ReportError> for AppError ---

impl From<kesh_report::errors::ReportError> for AppError {
    fn from(err: kesh_report::errors::ReportError) -> Self {
        use kesh_report::errors::ReportError;
        match err {
            ReportError::Db(db_err) => AppError::Database(db_err),
            ReportError::FiscalYearNotFound { fiscal_year_id } => {
                AppError::ReportFiscalYearNotFound { fiscal_year_id }
            }
            // Story 19-6a — projet inconnu/cross-company → 404 (cohérent
            // routes/projects.rs qui mappe get_for_company None → DbError::NotFound).
            ReportError::ProjectNotFound { .. } => {
                AppError::Database(kesh_db::errors::DbError::NotFound)
            }
            ReportError::PeriodInvalid { reason } => AppError::Validation(reason),
            ReportError::PeriodOutOfFiscalYear {
                fy_start,
                fy_end,
                requested_start,
                requested_end,
            } => AppError::ReportPeriodOutOfFiscalYear {
                fy_start,
                fy_end,
                requested_start,
                requested_end,
            },
            // Story 25-4-d2c — même traitement qu'un invariant cassé : journalisé,
            // 500, jamais un rapport faux.
            ReportError::CorruptData(detail) => {
                tracing::error!(%detail, "rapport : donnée corrompue — invariant cassé");
                AppError::Internal(format!("corrupt data: {detail}"))
            }
            ReportError::TrialBalanceUnbalanced {
                total_debit,
                total_credit,
            } => {
                tracing::error!(
                    %total_debit,
                    %total_credit,
                    "trial_balance unbalanced — invariant cassé"
                );
                AppError::Internal(format!(
                    "trial balance unbalanced: debit={total_debit} credit={total_credit}"
                ))
            }
            // Story 9-2a T2.0 + Pass 3 ECH3-H2 : variant dédié pour i18n message
            // client utile (cohérent kesh-qrbill::QrBillError::PdfGeneration mapping
            // dans invoice_pdf_service.rs).
            ReportError::PdfGeneration(detail) => AppError::PdfGenerationFailed(detail),
            // Story 9-2a + Pass 1 code-review H1 : variant dédié — sinon un
            // échec CSV se présentait à tort comme un échec PDF côté UI.
            ReportError::CsvGeneration(detail) => {
                tracing::error!(%detail, "CSV generation failed");
                AppError::CsvGenerationFailed(detail)
            }
        }
    }
}

/// `409 BANK_ACCOUNT_CLOSED` — Story 28-4a (#642). **Seul** rendu du refus
/// « compte clos » : le bras `AppError::BankAccountClosed` (pré-vols de route)
/// et le bras `DbError::BankAccountClosed` d'`AppError::Database` (chemins de
/// dépôt) l'appellent tous deux — deux rendus écrits à la main dériveraient.
pub(crate) fn bank_account_closed_response(bank_account_id: i64) -> Response {
    let msg = t(
        "bank-accounts-errors-closed",
        "Ce compte bancaire est clos : il est en lecture seule. Pour y enregistrer \
         une opération, rouvrez d'abord le compte (Administration → Comptes bancaires).",
    );
    let body = serde_json::json!({
        "error": {
            "code": "BANK_ACCOUNT_CLOSED",
            "message": msg,
            "details": { "bankAccountId": bank_account_id },
        }
    });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

/// Résumé d'un profil pour le payload `BankCsvProfileNotFound`
/// (cap 50 entrées par §profile-matching Pass 1 M11).
#[derive(Debug, Clone, Serialize)]
pub struct BankProfileSummary {
    pub id: i64,
    #[serde(rename = "bankName")]
    pub bank_name: String,
}

/// Payload structuré pour `BankCsvParsePartialFailure.lines`.
/// Sérialisé directement dans `details.lines` du JSON 422.
#[derive(Debug, Clone, Serialize)]
pub struct CsvLineErrorPayload {
    pub line: usize,
    pub code: String,
    pub value: Option<String>,
    #[serde(rename = "messageI18nKey")]
    pub message_i18n_key: String,
}

/// Structure de la réponse d'erreur JSON renvoyée au client.
#[derive(Debug, Serialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(Debug, Serialize)]
struct ErrorDetail {
    code: &'static str,
    message: String,
}

/// La cause d'un [`AppError::FxChfConflict`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FxChfConflict {
    /// `foreign.chf` diffère de `debit` + `credit` (#1293).
    DebitCredit,
    /// Aucun cours à dix décimales ne redonne le CHF, sans cours saisi (#1290).
    NoExactRate,
}

/// Statut, code, message traduit et `details` d'un refus d'une ligne en devise
/// par `kesh-core` — partagés par [`AppError::FxLine`] et par
/// [`DbError::FxLine`] (#1294). `None` pour une erreur sans rapport.
fn fx_line_refusal(
    core: &kesh_core::errors::CoreError,
) -> Option<(StatusCode, &'static str, String, serde_json::Value)> {
    use kesh_core::errors::CoreError;
    let (message, details) = match core {
        CoreError::FxValueOutOfRange { line } => (
            line_message(
                "error-fx-value-out-of-range",
                *line,
                "montant en devise, cours ou montant CHF hors des limites (montant à 4 décimales au plus, cours à 10 décimales et 1 000 000 au plus, montants positifs).",
            ),
            serde_json::json!({ "line": line }),
        ),
        CoreError::FxLineRoundsToZero { line } => (
            line_message(
                "error-fx-line-rounds-to-zero",
                *line,
                "le montant en CHF calculé s’arrondit à zéro.",
            ),
            serde_json::json!({ "line": line }),
        ),
        CoreError::FxAmountMismatch {
            line,
            expected,
            provided,
        } => {
            let (expected, provided) = (chf_text(*expected), chf_text(*provided));
            fx_amounts_refusal(
                "error-fx-amount-mismatch",
                &format!(
                    "Ligne {line} : le montant CHF ({provided}) ne correspond pas au montant en devise multiplié par le cours ({expected})."
                ),
                *line,
                expected,
                provided,
            )
        }
        _ => return None,
    };
    Some((StatusCode::BAD_REQUEST, core.error_code(), message, details))
}

/// Message (arguments `line`, `expected`, `provided`) et `details` d'un refus
/// `FX_AMOUNT_MISMATCH`.
fn fx_amounts_refusal(
    key: &str,
    fallback: &str,
    line: usize,
    expected: String,
    provided: String,
) -> (String, serde_json::Value) {
    let mut args = FluentArgs::new();
    args.set("line", line as i64);
    args.set("expected", expected.clone());
    args.set("provided", provided.clone());
    (
        t_args(key, fallback, &args),
        serde_json::json!({ "line": line, "expected": expected, "provided": provided }),
    )
}

/// Un montant CHF d'un refus `FX_AMOUNT_MISMATCH`, **sans arrondi** : la valeur
/// normalisée, portée à deux décimales si elle en a moins (revue de code P1 de
/// la 37-3a — un `{:.2}` rendait « 9.12 » pour un CHF fourni de `9.1201` et le
/// refus affichait deux valeurs égales).
fn chf_text(d: rust_decimal::Decimal) -> String {
    let mut n = d.normalize();
    if n.scale() < 2 {
        n.rescale(2);
    }
    n.to_string()
}

/// Story 37-3a (AC-4, AC-6, AC-7) — statut, code, message traduit et `details`
/// d'un refus du contrôle central des lignes en devise. `None` pour toute autre
/// variante. Partagée par la réponse HTTP et par les correspondances
/// `FailedProposal` des lots de rapprochement (AC-5) : un code, un message,
/// une forme de `details`, où qu'il sorte.
pub(crate) fn fx_db_refusal(
    e: &DbError,
) -> Option<(StatusCode, &'static str, String, serde_json::Value)> {
    Some(match e {
        DbError::FxMultipleCurrencies { currencies } => {
            let liste = currencies.join(", ");
            let mut args = FluentArgs::new();
            args.set("currencies", liste.clone());
            (
                StatusCode::BAD_REQUEST,
                "FX_MULTIPLE_CURRENCIES",
                t_args(
                    "error-fx-multiple-currencies",
                    &format!(
                        "Une écriture ne porte qu’une devise étrangère (ici : {liste}). Passez une conversion entre devises par le compte de conversion, en deux écritures."
                    ),
                    &args,
                ),
                serde_json::json!({ "currencies": currencies }),
            )
        }
        DbError::FxLine(core) => return fx_line_refusal(core),
        DbError::AccountRequiresCurrency { line } => (
            StatusCode::BAD_REQUEST,
            "ACCOUNT_REQUIRES_CURRENCY",
            line_message(
                "error-account-requires-currency",
                *line,
                "le compte est tenu en devise, saisissez le montant en devise et le cours.",
            ),
            serde_json::json!({ "line": line }),
        ),
        DbError::FxAccountInChf { line } => (
            StatusCode::BAD_REQUEST,
            "FX_ACCOUNT_IN_CHF",
            line_message(
                "error-fx-account-in-chf",
                *line,
                "le compte est tenu en CHF, la ligne ne peut pas porter de montant en devise.",
            ),
            serde_json::json!({ "line": line }),
        ),
        DbError::FxCurrencyMismatch {
            line,
            expected,
            provided,
        } => {
            let mut args = FluentArgs::new();
            args.set("line", *line as i64);
            args.set("expected", expected.clone());
            args.set("provided", provided.clone());
            (
                StatusCode::BAD_REQUEST,
                "FX_CURRENCY_MISMATCH",
                t_args(
                    "error-fx-currency-mismatch",
                    &format!(
                        "Ligne {line} : le compte est tenu en {expected}, la ligne annonce {provided}. Rechargez le formulaire."
                    ),
                    &args,
                ),
                serde_json::json!({ "line": line, "expected": expected, "provided": provided }),
            )
        }
        DbError::FxRateNotAfc {
            line,
            expected_rate,
        } => {
            let attendu = expected_rate.map(|r| r.normalize().to_string());
            let message = match &attendu {
                Some(cours) => {
                    let mut args = FluentArgs::new();
                    args.set("line", *line as i64);
                    args.set("rate", cours.clone());
                    t_args(
                        "error-fx-rate-not-afc",
                        &format!(
                            "Ligne {line} : ce n’est pas le cours AFC retenu pour ce mois ({cours}). Reprenez ce cours, ou gardez le vôtre comme cours saisi."
                        ),
                        &args,
                    )
                }
                None => line_message(
                    "error-fx-rate-not-afc-manual",
                    *line,
                    "le cours retenu pour ce mois est un cours saisi, non un cours AFC. Gardez la ligne comme cours saisi.",
                ),
            };
            (
                StatusCode::BAD_REQUEST,
                "FX_RATE_NOT_AFC",
                message,
                serde_json::json!({ "line": line, "expectedRate": attendu }),
            )
        }
        DbError::EntryIsFxRevaluation => (
            StatusCode::CONFLICT,
            "ENTRY_IS_FX_REVALUATION",
            t(
                "error-entry-is-fx-revaluation",
                "Une écriture de réévaluation ne se modifie pas : supprimez-la et réévaluez de nouveau.",
            ),
            serde_json::json!({}),
        ),
        _ => return None,
    })
}

/// Ce que dirait la réponse HTTP d'une erreur ([`corps_d_erreur`]).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CorpsDErreur {
    /// Le statut HTTP.
    pub status: StatusCode,
    /// Le code de l'erreur.
    pub code: String,
    /// Le message du serveur, traduit.
    pub message: String,
    /// Les détails, `null` si l'erreur n'en porte pas.
    pub details: serde_json::Value,
}

/// Le `(code, message, details)` qu'une erreur rendrait, lu de **sa réponse** : une
/// erreur portée hors d'une réponse d'erreur (`blockers[]` d'un aperçu, `failed[]`
/// d'un lot) garde ainsi son texte, sans seconde table des codes. Un corps
/// illisible, qui ne devrait pas arriver, rend des champs vides et le dit au journal.
pub(crate) async fn corps_d_erreur(err: AppError) -> CorpsDErreur {
    let response = err.into_response();
    let status = response.status();
    let bytes = match axum::body::to_bytes(response.into_body(), 64 * 1024).await {
        Ok(b) => b,
        Err(e) => {
            tracing::error!(error = %e, "corps d'erreur illisible");
            Default::default()
        }
    };
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        tracing::error!(error = %e, "corps d'erreur non JSON");
        serde_json::Value::Null
    });
    let e = &value["error"];
    CorpsDErreur {
        status,
        code: e["code"].as_str().unwrap_or_default().to_string(),
        message: e["message"].as_str().unwrap_or_default().to_string(),
        details: e["details"].clone(),
    }
}

/// Message « Ligne N : … » d'un refus par ligne (Story 37-3a) : clé i18n à un
/// argument `line`.
fn line_message(key: &str, line: usize, suite: &str) -> String {
    let mut args = FluentArgs::new();
    args.set("line", line as i64);
    t_args(key, &format!("Ligne {line} : {suite}"), &args)
}

/// `details.reason` de `VAT_CODE_NOT_VALID_FOR_METHOD` et de
/// `VAT_TAX_LINE_NOT_ALLOWED` quand l'écriture refusée règle ou solde une pièce en
/// attente (`RefusTva::piece_en_attente`) ; lu par `failed-proposal-label.ts`.
const REASON_DEFERRED_DOCUMENT: &str = "deferred_document";

/// Story tva1-4b (AC-4) — statut, code, message traduit et `details` d'un refus
/// de fond d'une écriture codée ([`DbError::VatLineRefused`]). `None` pour
/// toute autre variante. Une seule table pour la réponse HTTP et pour un futur
/// `FailedProposal` (patron de [`fx_db_refusal`]).
///
/// `details` : `{ line }`, plus `group` pour les refus de groupe (rangs 9 et
/// 10) et `reason` (`not_registered` / `year_not_set`) pour le rang 3, qui a
/// deux messages (C-4b-v1-2) : une société inscrite dont l'année n'est pas
/// réglée ne doit pas lire qu'elle n'est pas assujettie ; `reason` =
/// `deferred_document` aux rangs 4 et 5 pour une pièce en attente.
pub(crate) fn vat_line_db_refusal(
    e: &DbError,
) -> Option<(StatusCode, &'static str, String, serde_json::Value)> {
    use kesh_core::accounting::vat_lines::CodeRefusTva as C;
    use kesh_core::accounting::vat_settings::MotifNonAssujetti;
    let DbError::VatLineRefused(r) = e else {
        return None;
    };
    let line = r.ligne;
    let mut details = serde_json::json!({ "line": line });
    // Règlement ou solde d'une pièce en attente (contre-prestations reçues) dans
    // une année en TDFN ou au taux forfaitaire : ni le code ni la ligne ne sont du
    // ressort de l'utilisateur ; le message dit la marche à suivre. Code inchangé.
    if r.piece_en_attente {
        details["reason"] = REASON_DEFERRED_DOCUMENT.into();
        let message = t(
            "error-vat-line-deferred-document",
            "Cette facture a été écrite en contre-prestations reçues et sa TVA attend encore son règlement : Kesh ne la règle pas et ne solde pas son reste à une date d’une année au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire. Datez le règlement au plus tard du dernier jour de la dernière année en méthode effective : pour tout le reste dû, par un compte interne de bilan créé pour cela ; l’argent reçu ou payé ensuite se passe contre ce compte. Un escompte ou une perte se date de même. Une facture prise dans un lot de paiement en sort d’abord : lot annulé, ou facture libérée par un administrateur. Voir le manuel, « Limites connues des contre-prestations reçues ».",
        );
        return Some((StatusCode::BAD_REQUEST, r.code.as_str(), message, details));
    }
    let par_ligne = |key: &str, suite: &str| line_message(key, line, suite);
    let message = match r.code {
        C::CodeNotFound => par_ligne(
            "error-vat-line-code-not-found",
            "code TVA inconnu dans la société.",
        ),
        C::CodeInactive => par_ligne("error-vat-line-code-inactive", "ce code TVA est désactivé."),
        C::NotRegistered => {
            let motif = r
                .motif_non_assujetti
                .unwrap_or(MotifNonAssujetti::HorsInscription);
            details["reason"] = motif.as_str().into();
            match motif {
                MotifNonAssujetti::HorsInscription => par_ligne(
                    "error-vat-line-not-registered",
                    "la société n’est pas assujettie à la TVA à cette date ; ce code TVA ne s’y emploie pas.",
                ),
                MotifNonAssujetti::AnneeNonReglee => par_ligne(
                    "error-vat-line-year-not-set",
                    "l’année n’est pas réglée dans Paramètres → TVA ; ce code TVA ne s’y emploie pas.",
                ),
            }
        }
        C::NotValidForMethod => par_ligne(
            "error-vat-line-code-not-valid-for-method",
            "ce code TVA n’est pas valide pour la méthode de décompte de l’année.",
        ),
        C::TaxLineNotAllowed => par_ligne(
            "error-vat-line-tax-line-not-allowed",
            "la méthode de décompte de l’année (TDFN ou taux forfaitaire) n’admet pas de ligne de TVA.",
        ),
        C::TaxLineNotOnVatAccount => par_ligne(
            "error-vat-line-tax-line-not-on-vat-account",
            "une ligne de TVA se passe sur un compte de TVA due ou d’impôt préalable de la juridiction de son code.",
        ),
        // Story 81-1c (AC-7.6) — rang 6 bis.
        C::TaxLineJurisdictionMismatch => par_ligne(
            "error-vat-line-tax-line-jurisdiction-mismatch",
            "une ligne de TVA se passe sur un compte de TVA de la même juridiction que son code (TVA suisse ou TVA étrangère).",
        ),
        C::BaseLineOnVatAccount => par_ligne(
            "error-vat-line-base-line-on-vat-account",
            "une ligne de base ne se passe pas sur un compte de TVA.",
        ),
        C::SaleCodeOnExpenseDebit => par_ligne(
            "error-vat-line-sale-code-on-expense-debit",
            "un code de vente ne s’emploie pas au débit d’un compte de charges.",
        ),
        C::GroupMixedCodes | C::TaxLineWithoutBase => {
            let group = r.groupe.unwrap_or_default();
            details["group"] = group.into();
            let (key, suite) = if r.code == C::GroupMixedCodes {
                (
                    "error-vat-line-group-mixed-codes",
                    "les lignes d’un même groupe portent le même code TVA.",
                )
            } else {
                (
                    "error-vat-line-tax-line-without-base",
                    "la ligne de TVA d’un groupe sans ligne de base doit déclarer sa base (baseAmount).",
                )
            };
            let mut args = FluentArgs::new();
            args.set("line", line as i64);
            args.set("group", group as i64);
            t_args(
                key,
                &format!("Groupe {group}, ligne {line} : {suite}"),
                &args,
            )
        }
        // Story 86-3b (AC-3) — l'activité d'une ligne d'exportation : trois
        // raisons, un message chacune, `details.reason`.
        C::LineActivityNotAllowed => {
            use kesh_core::accounting::vat_lines::MotifActivite;
            let motif = r.motif_activite.unwrap_or(MotifActivite::Code);
            details["reason"] = motif.as_str().into();
            match motif {
                MotifActivite::Role => par_ligne(
                    "error-vat-line-activity-role",
                    "seule la ligne de base d’une exportation porte une activité.",
                ),
                MotifActivite::Code => par_ligne(
                    "error-vat-line-activity-code",
                    "une activité ne se pose que sur une vente au chiffre 220 (prestations exonérées, exportations).",
                ),
                MotifActivite::Methode => par_ligne(
                    "error-vat-line-activity-method",
                    "une activité ne se pose qu’en TDFN ou au taux forfaitaire.",
                ),
            }
        }
        // Story 86-3b (AC-3) — l'activité n'est pas une activité de la société :
        // le code de 86-1b, en 404, `details { line, id }`.
        C::ActivityNotFound => {
            details["id"] = r.activite.into();
            return Some((
                StatusCode::NOT_FOUND,
                r.code.as_str(),
                par_ligne(
                    "error-vat-line-activity-not-found",
                    "cette activité TVA n’existe pas.",
                ),
                details,
            ));
        }
    };
    Some((StatusCode::BAD_REQUEST, r.code.as_str(), message, details))
}

/// La route qui refuse un décompte non déposé
/// ([`AppError::VatReturnNotFiled`]) : une liste fermée, qui choisit le
/// message ; le code (`VAT_RETURN_NOT_FILED`), le statut et les `details` ne
/// changent pas (intégration de tva4b-3, C-0-20 de l'epic TVA-4b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteNonDepose {
    /// `POST /vat-returns/{id}/documents` : une pièce ne se joint pas à un
    /// brouillon (Story 84-6a).
    Piece,
    /// `GET`, `POST /vat-returns/{id}/settlement` : seul un décompte déposé se
    /// comptabilise (Story tva4b-1).
    Comptabilisation,
    /// `PUT /vat-returns/{id}/payment`, `GET …/payment/proposal` : la
    /// référence de paiement et le montant d'un brouillon ne se posent pas
    /// (Story tva4b-3).
    Paiement,
}

impl RouteNonDepose {
    /// La clé i18n du message et son repli (identique au français). La
    /// comptabilisation suit aussi le `status` refusé (Story tva4b-7, solde) :
    /// une version rouverte ou remplacée **a été** déposée, le message ne dit
    /// donc pas « n’est pas déposé » ; code et `details` ne changent pas.
    fn message(self, status: &str) -> (&'static str, &'static str) {
        use kesh_core::accounting::vat_returns::VatReturnStatus;
        match self {
            Self::Piece => (
                "error-vat-return-not-filed",
                "Ce décompte est un brouillon : une pièce ne se joint qu’à un décompte déposé.",
            ),
            Self::Comptabilisation if status == VatReturnStatus::Reopened.as_str() => (
                "error-vat-return-not-filed-settlement-reopened",
                "Ce décompte est rouvert : il ne se comptabilise pas ; préparez puis déposez son rectificatif, c’est lui qui se comptabilise.",
            ),
            Self::Comptabilisation if status == VatReturnStatus::Superseded.as_str() => (
                "error-vat-return-not-filed-settlement-superseded",
                "Ce décompte est remplacé par un rectificatif : c’est le rectificatif déposé qui se comptabilise.",
            ),
            Self::Comptabilisation => (
                "error-vat-return-not-filed-settlement",
                "Ce décompte n’est pas déposé : seul un décompte déposé se comptabilise.",
            ),
            Self::Paiement => (
                "error-vat-return-not-filed-payment",
                "Ce décompte est un brouillon : sa référence de paiement et son montant se posent une fois déposé.",
            ),
        }
    }
}

/// Story 82-1a (AC-4) — un refus de l'assistant de TVA, avant sa mise en forme
/// par [`vat_assistant_refusal`].
#[derive(Debug, Clone)]
pub enum VatAssistantRefusal {
    /// Un refus de la fonction pure `proposer_lignes` ; `genre` : celui de la
    /// pièce (le message du compte de TVA manquant le nomme).
    Assistant {
        refus: kesh_core::accounting::vat_assistant::RefusAssistant,
        genre: kesh_core::accounting::vat_assistant::GenreAssistant,
    },
    /// `vatCodeId` inconnu ou d'une autre société (`VAT_CODE_NOT_FOUND`, sans
    /// ligne : aucune n'existe encore).
    CodeNotFound,
    /// Un des deux comptes est le compte de TVA que les réglages désignent pour
    /// le genre ; `field` : `accountId` ou `counterpartyAccountId`.
    TaxAccountAsLine { field: &'static str },
    /// Un refus de 81-4b sur les lignes proposées ; `part` : celle de la ligne.
    Line {
        refus: kesh_core::accounting::vat_lines::RefusTva,
        part: kesh_core::accounting::vat_assistant::Part,
    },
}

/// Story 82-3b (AC-4, AC-6) — statut, code, message traduit et `details` d'un
/// refus du recodage ([`DbError::VatRecodingRefused`]) ; `None` pour toute
/// autre variante. **Une** table pour la réponse HTTP (le `400` de la lecture
/// hors borne, et la défense d'un refus d'élément qui s'échapperait) et pour le
/// `failed[]` du lot ([`details_d_element`]).
pub(crate) fn vat_recoding_db_refusal(
    e: &DbError,
) -> Option<(StatusCode, &'static str, String, serde_json::Value)> {
    use kesh_db::errors::RefusRecodage as R;
    let DbError::VatRecodingRefused(r) = e else {
        return None;
    };
    Some(match r {
        R::BeforeFirstYear { year } => {
            let mut args = FluentArgs::new();
            let message = match year {
                Some(y) => {
                    args.set("year", y.to_string());
                    t_args(
                        "error-vat-recoding-before-first-year",
                        &format!(
                            "Le recodage commence au 1er janvier {y}, première année de TVA réglée : choisissez une période à partir de cette date."
                        ),
                        &args,
                    )
                }
                None => {
                    args.set("year", "none");
                    t_args(
                        "error-vat-recoding-before-first-year",
                        "Aucune année de TVA n’est réglée : réglez d’abord une année dans Paramètres → TVA.",
                        &args,
                    )
                }
            };
            (
                StatusCode::BAD_REQUEST,
                r.code(),
                message,
                serde_json::json!({ "firstAssessedYear": year }),
            )
        }
        R::LineAlreadyCoded { line_id } => (
            StatusCode::CONFLICT,
            r.code(),
            t(
                "error-vat-recoding-line-already-coded",
                "Cette ligne porte déjà un code TVA : elle ne se recode pas ici.",
            ),
            serde_json::json!({ "lineId": line_id }),
        ),
        R::ReceivedMode => (
            StatusCode::CONFLICT,
            r.code(),
            t(
                "error-vat-recoding-received-mode",
                "L’année est décomptée selon les contre-prestations reçues : ses écritures ne se recodent pas ici.",
            ),
            serde_json::json!({}),
        ),
        R::NetRateVatLine { method } => (
            StatusCode::CONFLICT,
            r.code(),
            t(
                "error-vat-recoding-net-rate-vat-line",
                "En TDFN ou au taux forfaitaire, une écriture qui porte une ligne de TVA se corrige d’abord : modifiez-la, puis recodez-la.",
            ),
            serde_json::json!({ "method": method.as_str() }),
        ),
        // Story 82-4a (AC-4, AC-6) — élément de `failed[]` du lot d'appariement
        // (la route répond `200`) ; le statut `409` est celui du tableau du § 10.
        R::PairingNoLongerMatches { tax_line_id } => (
            StatusCode::CONFLICT,
            r.code(),
            t(
                "error-vat-pairing-no-longer-matches",
                "Ce lien entre la TVA et sa base n’est plus celui que Kesh propose : relisez l’écriture avant de confirmer.",
            ),
            serde_json::json!({ "taxLineId": tax_line_id }),
        ),
    })
}

/// Story 84-1 (AC-7, C-1-17) — statut, code, message et `details` **de base**
/// d'un refus de décompte de TVA ([`DbError::VatReturnRefused`]) ; `None` pour
/// toute autre variante. **Une** table : `409`, `code` = `refus.as_str()`,
/// `details` tirés des données du refus (`existingId`, `status`, `kind`,
/// `revision`, en camelCase), message par la clé existante `error-illegal-state`.
/// Les routes (84-3a, 84-4a) démêlent avant ce bras les refus dont leur fiche
/// fixe le message et les `details` complémentaires.
pub(crate) fn vat_return_db_refusal(
    e: &DbError,
) -> Option<(StatusCode, &'static str, String, serde_json::Value)> {
    use kesh_core::accounting::vat_returns::RefusDecompte as R;
    let DbError::VatReturnRefused(r) = e else {
        return None;
    };
    let details = match r {
        R::GenreIncompatible | R::PeriodeDifferente | R::MotifRequis => serde_json::json!({}),
        R::DejaDepose {
            existing_id,
            status,
            revision,
        } => serde_json::json!({
            "existingId": existing_id,
            "status": status.as_str(),
            "revision": revision,
        }),
        R::NonCorrigeable {
            status,
            kind,
            revision,
        } => serde_json::json!({
            "status": status.map(|s| s.as_str()),
            "kind": kind.map(|k| k.as_str()),
            "revision": revision,
        }),
        R::BrouillonExistant { existing_id } => serde_json::json!({ "existingId": existing_id }),
        R::Immuable { status } => serde_json::json!({ "status": status.as_str() }),
        R::NonRouvrable { status, kind } => serde_json::json!({
            "status": status.as_str(),
            "kind": kind.as_str(),
        }),
    };
    Some((
        StatusCode::CONFLICT,
        r.as_str(),
        t("error-illegal-state", "Transition d'état interdite"),
        details,
    ))
}

/// Story 85-4a — statut, code, message traduit et `details` d'un refus d'un
/// **document de vente codé** ([`DbError::VatDocumentRefused`]). `None` pour
/// toute autre variante. Une seule table pour la réponse HTTP. `details.line`
/// est la position 1-based de la ligne de facture (absente pour un article).
pub(crate) fn vat_document_refusal(
    e: &DbError,
) -> Option<(StatusCode, &'static str, String, serde_json::Value)> {
    use kesh_db::errors::RefusDocumentTva as R;
    let DbError::VatDocumentRefused(r) = e else {
        return None;
    };
    // Le message d'un refus de code sur une LIGNE est celui des rangs 1 et 2 de
    // l'Epic 81 (une seule écriture du texte, `vat_line_db_refusal`) ; sans ligne
    // (un article), le message propre au document.
    let message_de_rang = |code, line: usize| {
        let refus = DbError::VatLineRefused(kesh_core::accounting::vat_lines::RefusTva {
            code,
            ligne: line,
            groupe: None,
            motif_non_assujetti: None,
            motif_activite: None,
            activite: None,
            piece_en_attente: false,
        });
        vat_line_db_refusal(&refus).map(|r| r.2).unwrap_or_default()
    };
    let code_et_ligne = |line: &Option<usize>, vat_code_id: &i64| match line {
        Some(l) => serde_json::json!({ "line": l, "vatCodeId": vat_code_id }),
        None => serde_json::json!({ "vatCodeId": vat_code_id }),
    };
    use kesh_core::accounting::vat_lines::CodeRefusTva;
    let (message, details) = match r {
        R::CodeNotFound { line, vat_code_id } => (
            match line {
                Some(l) => message_de_rang(CodeRefusTva::CodeNotFound, *l),
                None => t(
                    "error-vat-document-code-not-found",
                    "Le code TVA de l’article est inconnu dans la société.",
                ),
            },
            code_et_ligne(line, vat_code_id),
        ),
        R::CodeInactive { line, vat_code_id } => (
            match line {
                Some(l) => message_de_rang(CodeRefusTva::CodeInactive, *l),
                None => t(
                    "error-vat-document-code-inactive",
                    "Le code TVA choisi pour l’article est désactivé.",
                ),
            },
            code_et_ligne(line, vat_code_id),
        ),
        R::SaleCodeExpected { line, vat_code_id } => (
            match line {
                Some(l) => line_message(
                    "error-vat-line-sale-code-expected",
                    *l,
                    "ce code TVA n’est pas un code de vente : un article ou une ligne de facture porte un code de vente ou hors champ, suisse, jamais un code d’achat ni de diminution.",
                ),
                None => t(
                    "error-vat-sale-code-expected",
                    "Ce code TVA n’est pas un code de vente : un article ou une ligne de facture porte un code de vente ou hors champ, suisse, jamais un code d’achat ni de diminution.",
                ),
            },
            code_et_ligne(line, vat_code_id),
        ),
        R::ProductNotFound { line, product_id } => (
            line_message(
                "error-invoice-line-product-not-found",
                *line,
                "article introuvable dans la société.",
            ),
            serde_json::json!({ "line": line, "productId": product_id }),
        ),
        R::PriceTypeNotServed { line } => (
            match line {
                Some(l) => line_message(
                    "error-line-price-type-not-served",
                    *l,
                    "les prix saisis TVA comprise ne sont pas encore pris en charge ; saisissez le prix hors taxe.",
                ),
                None => t(
                    "error-price-type-not-served",
                    "Les prix saisis TVA comprise ne sont pas encore pris en charge ; saisissez le prix hors taxe.",
                ),
            },
            match line {
                Some(l) => serde_json::json!({ "line": l, "priceType": "gross" }),
                None => serde_json::json!({ "priceType": "gross" }),
            },
        ),
        R::CodeRequired { lines } => {
            let positions: Vec<String> = lines.iter().map(|l| l.position.to_string()).collect();
            let mut args = FluentArgs::new();
            args.set("lines", positions.join(", "));
            (
                t_args(
                    "error-vat-code-required",
                    &format!(
                        "Ligne(s) {} : un code TVA est exigé à cette date ; choisissez le code de chaque ligne avant de valider.",
                        positions.join(", ")
                    ),
                    &args,
                ),
                serde_json::json!({
                    "lines": lines.iter().map(|l| serde_json::json!({
                        "position": l.position,
                        "proposedVatCodeId": l.proposed_vat_code_id,
                        "proposedSource": l.proposed_source,
                    })).collect::<Vec<_>>(),
                }),
            )
        }
        // Story 86-4c (AC-5) — le code nommé, et le remède (où donner une
        // activité au code).
        R::CodeWithoutActivity {
            line,
            vat_code_id,
            vat_code,
        } => {
            let mut args = FluentArgs::new();
            args.set("line", *line as i64);
            args.set("code", vat_code.clone());
            (
                t_args(
                    "error-vat-line-code-without-activity",
                    &format!(
                        "Ligne {line} : le code TVA « {vat_code} » est une vente imposable sans activité ; au taux de la dette fiscale nette ou au taux forfaitaire, une vente imposable se comptabilise par le code de son activité. Choisissez un code d’activité ; s’il manque, un administrateur le crée dans Paramètres → Codes TVA."
                    ),
                    &args,
                ),
                serde_json::json!({
                    "line": line,
                    "vatCodeId": vat_code_id,
                    "vatCode": vat_code,
                    "reason": "activity_missing",
                }),
            )
        }
        // Story 86-4c (AC-16, art. 77 al. 3 et 97 al. 3 OTVA) — l'option.
        R::OptionNotAllowed {
            line,
            vat_code_id,
            vat_code,
        } => {
            let mut args = FluentArgs::new();
            args.set("line", *line as i64);
            args.set("code", vat_code.clone());
            (
                t_args(
                    "error-vat-line-option-not-allowed",
                    &format!(
                        "Ligne {line} : le code TVA « {vat_code} » est une vente imposée par option ; Kesh n’admet pas l’option sous la méthode des taux de la dette fiscale nette ni sous celle des taux forfaitaires ; choisissez un code sans option."
                    ),
                    &args,
                ),
                serde_json::json!({
                    "line": line,
                    "vatCodeId": vat_code_id,
                    "vatCode": vat_code,
                    "reason": "option_not_allowed",
                }),
            )
        }
        R::UnpricedLineField { line, field } => {
            let mut args = FluentArgs::new();
            args.set("line", *line as i64);
            args.set("field", *field);
            (
                t_args(
                    "error-invoice-unpriced-line-vat-field",
                    &format!(
                        "Ligne {line} : une ligne de commentaire ou de titre ne porte pas de champ {field}."
                    ),
                    &args,
                ),
                serde_json::json!({ "line": line, "field": field }),
            )
        }
        // Revues de code P1 (M1), P3 (L-1) : une phrase par cause, traduite, sans
        // texte de `kesh-core` ; `details.reason` est la valeur de la cause
        // (`as_str`), écrite une seule fois, dans `kesh-core`.
        R::ContactVatNumberInvalid { cause } => {
            use kesh_core::accounting::vat_settings::NumeroTvaContactInvalide as N;
            let message = match cause {
                N::FormeSuisse => t(
                    "error-contact-vat-number-invalid-swiss",
                    "Numéro TVA suisse invalide : il s’écrit CHE suivi de neuf chiffres (CHE-123.456.789), avec un chiffre de contrôle juste.",
                ),
                N::FormeEtrangere => t(
                    "error-contact-vat-number-invalid-foreign",
                    "Numéro TVA invalide : il compte de 2 à 20 lettres ou chiffres, espaces, points et tirets non comptés.",
                ),
            };
            (
                message,
                serde_json::json!({ "field": "vatNumber", "reason": cause.as_str() }),
            )
        }
        // Story 85-7a — les refus d'une facture fournisseur codée.
        R::SupplierLineVatNotBelowGross { line } => (
            line_message(
                "error-supplier-line-vat-not-below-gross",
                *line,
                "la TVA facturée doit être inférieure au montant TVA comprise de la ligne.",
            ),
            serde_json::json!({ "line": line }),
        ),
        R::SupplierLineVatNotAllowed { line } => (
            line_message(
                "error-supplier-line-vat-not-allowed",
                *line,
                "une ligne d’acquisition ou de TVA seule ne porte pas de TVA facturée.",
            ),
            serde_json::json!({ "line": line, "field": "vatAmount" }),
        ),
        // Revue de code P3 (HIGH-1) : une ligne « sans impôt préalable » ne porte
        // jamais de TVA.
        R::SupplierLineNoInputTaxCarriesVat { line, field } => (
            line_message(
                "error-supplier-line-no-input-tax-carries-vat",
                *line,
                "un code d’achat sans impôt préalable ne porte pas de TVA ; une TVA facturée à déduire appelle un code d’impôt préalable.",
            ),
            serde_json::json!({ "line": line, "field": field }),
        ),
        R::SupplierLineField { line, field } => {
            let mut args = FluentArgs::new();
            args.set("line", *line as i64);
            args.set("field", *field);
            (
                t_args(
                    "error-supplier-line-field",
                    &format!(
                        "Ligne {line} : le champ {field} n’a pas une valeur admise pour cette ligne."
                    ),
                    &args,
                ),
                serde_json::json!({ "line": line, "field": field }),
            )
        }
        R::SupplierLineVatCodeKind {
            line,
            vat_code_id,
            kind,
            jurisdiction,
        } => (
            line_message(
                "error-supplier-line-vat-code-kind",
                *line,
                "une facture fournisseur porte un code d’impôt préalable ou d’impôt sur les acquisitions, suisse ; une ligne de TVA seule, un code d’impôt préalable.",
            ),
            serde_json::json!({
                "line": line,
                "vatCodeId": vat_code_id,
                "kind": kind,
                "jurisdiction": jurisdiction,
            }),
        ),
        R::AcquisitionRateMissing {
            line,
            vat_code_id,
            date,
        } => {
            let date_ch = date.format("%d.%m.%Y").to_string();
            let mut args = FluentArgs::new();
            args.set("line", *line as i64);
            args.set("date", date_ch.clone());
            (
                t_args(
                    "error-vat-acquisition-rate-missing",
                    &format!(
                        "Ligne {line} : le code d’acquisition n’a aucun taux en vigueur le {date_ch} ; l’impôt sur les acquisitions ne peut pas être calculé."
                    ),
                    &args,
                ),
                serde_json::json!({
                    "line": line,
                    "vatCodeId": vat_code_id,
                    "date": date.to_string(),
                }),
            )
        }
        // Revue de code P1 (M2) — patron #1924 : un constat, puis l'administrateur
        // et la page ; une clé par réglage, le compte nommé.
        // Revue de code P2 (LOW-3) : la clé se choisit sur l'énumération du
        // compte, `match` exhaustif, jamais sur une chaîne.
        R::SupplierVatAccountInvalid {
            compte,
            account_number,
        } => {
            use kesh_core::accounting::purchase::CompteTvaAchat;
            let (role, setting) = R::role_et_reglage_du_compte_d_achat(*compte);
            let mut args = FluentArgs::new();
            args.set("account", account_number.clone());
            let message = match compte {
                CompteTvaAchat::TvaDue => t_args(
                    "error-supplier-vat-account-invalid-payable",
                    &format!(
                        "Le compte {account_number}, désigné comme compte de TVA due dans Administration → Facturation, ne porte pas le rôle de TVA due au plan comptable ; une acquisition y écrit l’impôt dû : un administrateur doit corriger ce réglage avant la validation de la facture fournisseur."
                    ),
                    &args,
                ),
                CompteTvaAchat::ImpotPrealable => t_args(
                    "error-supplier-vat-account-invalid-recoverable",
                    &format!(
                        "Le compte {account_number}, désigné comme compte d’impôt préalable dans Administration → Facturation, ne porte pas le rôle d’impôt préalable au plan comptable : un administrateur doit corriger ce réglage avant la validation de la facture fournisseur."
                    ),
                    &args,
                ),
            };
            (
                message,
                serde_json::json!({
                    "role": role,
                    "setting": setting.api_value(),
                    "reason": "wrong_role",
                }),
            )
        }
        R::AmountMismatch { expected, actual } => {
            let mut args = FluentArgs::new();
            args.set("actual", actual.to_string());
            args.set("expected", expected.to_string());
            (
                t_args(
                    "error-supplier-amount-mismatch",
                    &format!(
                        "Le total des lignes ({actual}) ne correspond pas au montant du QR ({expected})."
                    ),
                    &args,
                ),
                serde_json::json!({
                    "expected": expected.to_string(),
                    "actual": actual.to_string(),
                }),
            )
        }
    };
    Some((StatusCode::BAD_REQUEST, r.code(), message, details))
}

/// Story 82-3b (AC-4, C-82-3b-6) — les `details` d'un **élément refusé** du lot
/// de recodage, pris à la **même** source que la réponse d'erreur unitaire de
/// chaque code : aucune table recopiée (`PERIOD_LOCKED` compris depuis l'Epic
/// 84, le code TVA figé sous verrou). `None` pour un refus sans `details`
/// (`NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT`, `FISCAL_YEAR_CLOSED`) et pour toute
/// variante qui n'est pas un refus d'élément.
pub(crate) fn details_d_element(e: &DbError) -> Option<serde_json::Value> {
    match e {
        DbError::LaterFiscalYearClosed {
            fiscal_year_id,
            fiscal_year_name,
        } => Some(later_fiscal_year_details(*fiscal_year_id, fiscal_year_name)),
        DbError::AccountFrozen {
            account_id,
            account_number,
            level,
            frozen_through,
            attempted,
        } => Some(account_frozen_details(
            *account_id,
            account_number,
            *level,
            *frozen_through,
            *attempted,
        )),
        DbError::LineAttributesClosedPeriod(exposure)
        | DbError::LineAttributesClosedPeriodAdminOnly(exposure) => {
            Some(closed_period_details(exposure))
        }
        DbError::LineAttributesUnknownLine { position } => Some(unknown_line_details(*position)),
        DbError::EntryIsFxRevaluation => fx_db_refusal(e).map(|r| r.3),
        DbError::VatLineRefused(_) => vat_line_db_refusal(e).map(|r| r.3),
        DbError::VatDocumentRefused(_) => vat_document_refusal(e).map(|r| r.3),
        DbError::VatRecodingRefused(_) => vat_recoding_db_refusal(e).map(|r| r.3),
        DbError::VatReturnFrozen { .. } | DbError::VatPeriodFiled { .. } => vat_freeze_details(e),
        // Story tva4b-1 (revue de code P1, H1) — l'écriture de décompte : les
        // `details` du 409 unitaire (`documentId` = le décompte de TVA).
        DbError::EntryNotModifiable(
            guard @ ModificationGuard::Owned {
                blocker: ReversalBlocker::OwnedByVatReturn,
                ..
            },
        ) => Some(document_refusal_details(guard.document_id(), guard.label())),
        // Epic 84, décision du mainteneur — le code TVA figé sous verrou de période :
        // les `details` de la réponse unitaire `PERIOD_LOCKED`.
        DbError::PeriodLocked {
            locked_through,
            attempted,
        } => Some(period_locked_details(*locked_through, *attempted)),
        _ => None,
    }
}

/// Les `details` d'un refus `PERIOD_LOCKED` (#869) : la borne du verrou et la
/// date refusée, en ISO — une source, lue par la réponse unitaire et par les
/// éléments refusés du lot de recodage.
fn period_locked_details(
    locked_through: chrono::NaiveDate,
    attempted: chrono::NaiveDate,
) -> serde_json::Value {
    serde_json::json!({
        "lockedThrough": locked_through.to_string(),
        "attempted": attempted.to_string(),
    })
}

/// Les `details` du refus d'un `lineId` qui n'est pas une ligne de l'écriture
/// (Story 82-2a) : `{ line }`, rang de l'élément dans la requête.
fn unknown_line_details(position: usize) -> serde_json::Value {
    serde_json::json!({ "line": position })
}

/// Story 82-1a (AC-4) — statut, code, message traduit et `details` d'un refus de
/// l'assistant de TVA : **une** table (patron [`vat_line_db_refusal`]).
///
/// Un refus de 81-4b (`Line`) garde le code et les `details` de
/// [`vat_line_db_refusal`] (`line` = rang dans les lignes que la réponse aurait
/// portées), plus `details.part` ; son message s'écrit **sans rang** pour les
/// rangs qu'une proposition peut produire (2, 3, 4, 7 — C-82-1a-7), puisque
/// l'utilisateur ne voit pas ces lignes. Les autres rangs, inatteignables par
/// construction, gardent le message de 81-4b.
pub(crate) fn vat_assistant_refusal(
    r: &VatAssistantRefusal,
) -> (StatusCode, &'static str, String, serde_json::Value) {
    use kesh_core::accounting::vat_assistant::RefusAssistant as R;
    use kesh_core::accounting::vat_assistant::{GenreAssistant, MotifCompteTva, MotifSansTva};
    use kesh_core::accounting::vat_lines::CodeRefusTva as C;
    use kesh_core::accounting::vat_settings::MotifNonAssujetti;
    let bad = StatusCode::BAD_REQUEST;
    let rien = serde_json::json!({});
    match r {
        VatAssistantRefusal::CodeNotFound => (
            bad,
            "VAT_CODE_NOT_FOUND",
            t(
                "error-vat-assistant-code-not-found",
                "Code TVA inconnu dans la société.",
            ),
            serde_json::json!({ "field": "vatCodeId" }),
        ),
        VatAssistantRefusal::TaxAccountAsLine { field } => (
            bad,
            "VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE",
            t(
                "error-vat-assistant-tax-account-as-line",
                "Le compte de TVA désigné ne se choisit ni comme charge ou produit, ni comme contrepartie : l’assistant y passe lui-même la TVA.",
            ),
            serde_json::json!({ "field": field }),
        ),
        VatAssistantRefusal::Assistant { refus, genre } => match refus {
            R::CodeRequired => (
                bad,
                "VAT_ASSISTANT_CODE_REQUIRED",
                t(
                    "error-vat-assistant-code-required",
                    "La méthode effective exige un code TVA : choisissez-en un, ou donnez un code TVA par défaut au compte.",
                ),
                rien,
            ),
            R::CodeKindMismatch { attendu } => (
                bad,
                "VAT_ASSISTANT_CODE_KIND_MISMATCH",
                match attendu {
                    GenreAssistant::Achat => t(
                        "error-vat-assistant-code-kind-mismatch-purchase",
                        "Ce code TVA n’est pas un code d’achat (impôt préalable) : choisissez un code d’achat.",
                    ),
                    GenreAssistant::Vente => t(
                        "error-vat-assistant-code-kind-mismatch-sale",
                        "Ce code TVA n’est pas un code de vente : choisissez un code de vente.",
                    ),
                },
                serde_json::json!({ "expected": attendu.as_str() }),
            ),
            R::NoTaxLine { motif } => (
                bad,
                "VAT_ASSISTANT_NO_TAX_LINE",
                match motif {
                    MotifSansTva::HorsInscription => t(
                        "error-vat-assistant-no-tax-line-not-registered",
                        "La société n’est pas assujettie à la TVA à cette date : la pièce ne porte pas de TVA à saisir.",
                    ),
                    MotifSansTva::AnneeNonReglee => t(
                        "error-vat-assistant-no-tax-line-year-not-set",
                        "L’année n’est pas réglée dans Paramètres → TVA : aucune TVA ne se saisit à cette date.",
                    ),
                    MotifSansTva::Methode => t(
                        "error-vat-assistant-no-tax-line-method",
                        "La méthode de décompte de l’année (TDFN ou taux forfaitaire) ne passe pas de ligne de TVA : saisissez le montant TVA comprise, sans TVA facturée.",
                    ),
                    MotifSansTva::SansCategorie => t(
                        "error-vat-assistant-no-tax-line-no-rate-category",
                        "Ce code TVA n’a pas de taux (opération exonérée ou exportée) : la pièce ne porte pas de TVA.",
                    ),
                },
                serde_json::json!({ "reason": motif.as_str() }),
            ),
            R::RateMissing { categorie } => {
                let mut args = FluentArgs::new();
                args.set("category", categorie.clone());
                (
                    bad,
                    "VAT_ASSISTANT_RATE_MISSING",
                    t_args(
                        "error-vat-assistant-rate-missing",
                        &format!(
                            "Aucun taux de TVA de la catégorie « {categorie} » à cette date : saisissez la TVA facturée, ou ajoutez le taux dans Paramètres → TVA."
                        ),
                        &args,
                    ),
                    serde_json::json!({ "category": categorie }),
                )
            }
            R::VatNotBelowGross => (
                bad,
                "VAT_ASSISTANT_VAT_NOT_BELOW_GROSS",
                t(
                    "error-vat-assistant-vat-not-below-gross",
                    "La TVA doit être inférieure au montant TVA comprise.",
                ),
                rien,
            ),
            R::TaxAccountMissing { motif } => (
                bad,
                "VAT_ASSISTANT_TAX_ACCOUNT_MISSING",
                match (motif, genre) {
                    (MotifCompteTva::NonConfigure, GenreAssistant::Achat) => t(
                        "error-vat-assistant-tax-account-not-configured-purchase",
                        "Aucun compte d’impôt préalable n’est désigné dans les paramètres de facturation.",
                    ),
                    (MotifCompteTva::NonConfigure, GenreAssistant::Vente) => t(
                        "error-vat-assistant-tax-account-not-configured-sale",
                        "Aucun compte de TVA due n’est désigné dans les paramètres de facturation.",
                    ),
                    (MotifCompteTva::MauvaisRole, GenreAssistant::Achat) => t(
                        "error-vat-assistant-tax-account-wrong-role-purchase",
                        "Le compte d’impôt préalable désigné dans les paramètres de facturation n’a pas le rôle d’impôt préalable.",
                    ),
                    (MotifCompteTva::MauvaisRole, GenreAssistant::Vente) => t(
                        "error-vat-assistant-tax-account-wrong-role-sale",
                        "Le compte de TVA due désigné dans les paramètres de facturation n’a pas le rôle de TVA due.",
                    ),
                },
                serde_json::json!({ "reason": motif.as_str() }),
            ),
        },
        VatAssistantRefusal::Line { refus, part } => {
            let db = DbError::VatLineRefused(refus.clone());
            let (status, code, message_81_4b, mut details) =
                vat_line_db_refusal(&db).expect("vat_line_db_refusal couvre VatLineRefused");
            details["part"] = part.as_str().into();
            let message = match refus.code {
                C::CodeInactive => t(
                    "error-vat-assistant-line-code-inactive",
                    "Ce code TVA est désactivé.",
                ),
                C::NotRegistered => match refus
                    .motif_non_assujetti
                    .unwrap_or(MotifNonAssujetti::HorsInscription)
                {
                    MotifNonAssujetti::HorsInscription => t(
                        "error-vat-assistant-line-not-registered",
                        "La société n’est pas assujettie à la TVA à cette date ; ce code TVA ne s’y emploie pas.",
                    ),
                    MotifNonAssujetti::AnneeNonReglee => t(
                        "error-vat-assistant-line-year-not-set",
                        "L’année n’est pas réglée dans Paramètres → TVA ; ce code TVA ne s’y emploie pas.",
                    ),
                },
                C::NotValidForMethod => t(
                    "error-vat-assistant-line-code-not-valid-for-method",
                    "Ce code TVA n’est pas valide pour la méthode de décompte de l’année.",
                ),
                C::BaseLineOnVatAccount => t(
                    "error-vat-assistant-line-base-line-on-vat-account",
                    "Un compte de TVA ne se choisit pas comme charge ou produit.",
                ),
                // Inatteignables par construction (C-82-1a-7) : le message de 81-4b.
                C::CodeNotFound
                | C::TaxLineNotAllowed
                | C::TaxLineNotOnVatAccount
                | C::SaleCodeOnExpenseDebit
                | C::GroupMixedCodes
                | C::TaxLineWithoutBase => message_81_4b,
                // Story 86-3b : l'assistant ne pose jamais d'activité.
                C::LineActivityNotAllowed | C::ActivityNotFound => message_81_4b,
                // Story 81-1c (fusion dans l'Epic 82) : un code d'une autre
                // juridiction que `CH` — qui n'existe aujourd'hui qu'en fixture —
                // recevrait le compte de TVA suisse désigné ; le refus de 81-4b
                // et son message, en attendant que l'assistant connaisse les
                // comptes de TVA étrangère.
                C::TaxLineJurisdictionMismatch => message_81_4b,
            };
            (status, code, message, details)
        }
    }
}

/// Message traduit d'un refus de forme d'une conversion entre devises (Story
/// 37-3b, AC-2 bis), rendu en `VALIDATION_ERROR` avec `details.line`.
pub(crate) fn conversion_validation_message(
    reason: &kesh_db::repositories::journal_entry_conversions::ConversionValidation,
) -> String {
    use kesh_db::repositories::journal_entry_conversions::ConversionValidation as V;
    match reason {
        V::DifferenceLineAndComplete => t(
            "error-conversion-difference-line-and-complete",
            "L’écriture porte déjà une ligne de différence de change : retirez-la, ou ne demandez pas au serveur de la calculer (completeDifference).",
        ),
        V::FeeOnCredit { currency } => {
            let mut args = FluentArgs::new();
            args.set("currency", currency.clone());
            t_args(
                "error-conversion-fee-on-credit",
                &format!(
                    "Un frais de conversion se passe au débit d’un compte de charge de la devise {currency}."
                ),
                &args,
            )
        }
        V::DifferenceLineWithoutPair => t(
            "error-conversion-difference-without-pair",
            "La ligne de différence de change exige un seul compte en devise dans l’écriture (hors comptes de charge) : ses comptes de différence en dépendent.",
        ),
        V::DifferenceLineOffPair { account_number } => {
            let mut args = FluentArgs::new();
            args.set("account", account_number.clone());
            t_args(
                "error-conversion-difference-off-pair",
                &format!(
                    "La différence de change va sur les comptes du compte en devise {account_number} : le compte de gains au crédit, ou le compte de pertes au débit."
                ),
                &args,
            )
        }
        V::SameCurrency { currency } => {
            let mut args = FluentArgs::new();
            args.set("currency", currency.clone());
            t_args(
                "error-conversion-same-currency",
                &format!(
                    "Les deux écritures sont dans la même devise ({currency}) : ce n’est pas une conversion, passez deux écritures ordinaires."
                ),
                &args,
            )
        }
        V::TooManyLines => t(
            "error-conversion-too-many-lines",
            "Trop de lignes dans l’écriture : la ligne de différence de change ne peut pas s’y ajouter.",
        ),
    }
}

/// La clé i18n et le message de repli (`{position}` : rang 1-based de la
/// proposition) d'un motif `ACCOUNT_GROUP_INVALID` (Story 46-5a, AC-3).
fn account_group_invalid_message(reason: AccountGroupReason) -> (&'static str, &'static str) {
    match reason {
        AccountGroupReason::MixedTypes => (
            "error-account-group-invalid-mixed-types",
            "Proposition {position} : les comptes à ranger sont de types différents ; un groupe ne réunit que des comptes d'un même type.",
        ),
        AccountGroupReason::GroupTypeMismatch => (
            "error-account-group-invalid-group-type-mismatch",
            "Proposition {position} : le compte de groupe est d'un autre type que les comptes à y ranger.",
        ),
        AccountGroupReason::NumberTaken => (
            "error-account-group-invalid-number-taken",
            "Proposition {position} : ce numéro est déjà porté par un compte, archivé compris, ou demandé deux fois ; choisissez un autre numéro.",
        ),
        AccountGroupReason::NotAGroup => (
            "error-account-group-invalid-not-a-group",
            "Proposition {position} : ce compte n'est pas un compte de groupe (il est archivé ou n'a aucun sous-compte actif).",
        ),
        AccountGroupReason::NotReusable => (
            "error-account-group-invalid-not-reusable",
            "Proposition {position} : ce compte ne peut pas devenir un groupe (il est archivé ou a déjà des sous-comptes actifs).",
        ),
        AccountGroupReason::AccountInTwoGroups => (
            "error-account-group-invalid-account-in-two-groups",
            "Proposition {position} : un compte figure deux fois dans la demande ; un compte ne se range que sous un seul groupe.",
        ),
        AccountGroupReason::GroupIsMember => (
            "error-account-group-invalid-group-is-member",
            "Proposition {position} : le compte de groupe est aussi un compte à ranger dans la demande ; rangez un niveau à la fois.",
        ),
        AccountGroupReason::GroupInTwoProposals => (
            "error-account-group-invalid-group-in-two-proposals",
            "Proposition {position} : ce compte de groupe est déjà visé par une autre proposition de la demande ; réunissez ses comptes en une seule proposition.",
        ),
        AccountGroupReason::MemberIsOwnGroup => (
            "error-account-group-invalid-member-is-own-group",
            "Proposition {position} : un compte ne peut pas être rangé sous lui-même.",
        ),
        AccountGroupReason::Empty => (
            "error-account-group-invalid-empty",
            "Proposition {position} : aucun compte à ranger.",
        ),
        AccountGroupReason::TooMany => (
            "error-account-group-invalid-too-many",
            "Demande trop grande : au plus 100 propositions et 1000 comptes à ranger.",
        ),
    }
}

/// Le refus d'une référence à un code TVA (Story tva1-4a, AC-4, AC-7) :
/// `400 VALIDATION_ERROR`, message i18n nommant le champ (`defaultVatCodeId`,
/// `lines[].vat.codeId`) — code inconnu, d'une autre société ou supprimé
/// entre-temps, ou code inactif. Partagé par la traduction des
/// [`DbError::VatCodeReferenceRefused`] et des 1452 sur `fk_jel_vat_code` et
/// `fk_accounts_default_vat_code`.
fn vat_code_reference_response(
    field: &str,
    reason: kesh_db::errors::VatCodeReferenceReason,
) -> Response {
    use kesh_db::errors::VatCodeReferenceReason as R;
    let mut args = FluentArgs::new();
    args.set("field", field.to_string());
    let message = match reason {
        R::Unknown => t_args(
            "error-vat-code-reference-unknown",
            &format!("{field} : code TVA inconnu dans la société."),
            &args,
        ),
        R::Inactive => t_args(
            "error-vat-code-reference-inactive",
            &format!("{field} : ce code TVA est désactivé."),
            &args,
        ),
    };
    build_response(StatusCode::BAD_REQUEST, "VALIDATION_ERROR", &message)
}

/// Story 83-1b (AC-2, D-1b-2) — la clé Fluent et le repli français du message
/// de `409 VAT_FORM_UNAVAILABLE`, **un par motif** (quatre locales,
/// `error-vat-form-unavailable-<motif avec tirets>`). Exhaustif sur
/// [`MotifFormulaireIndisponible`](kesh_core::accounting::vat_form::MotifFormulaireIndisponible) :
/// un motif ajouté sans message ne compile pas.
pub fn message_formulaire_indisponible(
    motif: kesh_core::accounting::vat_form::MotifFormulaireIndisponible,
) -> (&'static str, &'static str) {
    use kesh_core::accounting::vat_form::MotifFormulaireIndisponible as M;
    match motif {
        M::YearNotSet => (
            "error-vat-form-unavailable-year-not-set",
            "Cette année n’est pas réglée dans les paramètres TVA : réglez sa méthode et sa périodicité avant de lire son décompte.",
        ),
        M::NotRegistered => (
            "error-vat-form-unavailable-not-registered",
            "Aucun jour de cette période n’est couvert par une inscription au registre des assujettis : il n’y a pas de décompte à établir.",
        ),
        M::MethodNotServed => (
            "error-vat-form-unavailable-method-not-served",
            "Le décompte selon la méthode des taux forfaitaires n’est pas encore pris en charge : Kesh établit le décompte selon la méthode effective et selon la méthode des taux de la dette fiscale nette (TDFN).",
        ),
        M::ConsiderationNotServed => (
            "error-vat-form-unavailable-consideration-not-served",
            "Le décompte selon la méthode des taux de la dette fiscale nette (TDFN) n’est établi que selon les contre-prestations convenues : selon les contre-prestations reçues, il n’est pas encore pris en charge.",
        ),
    }
}

/// Une `Response` JSON structurée **avec** `details` :
/// `{ "error": { code, message, details } }` (Story 37-1, refus de la devise
/// d'un compte).
fn coded_response(
    status: StatusCode,
    code: &'static str,
    message: String,
    details: serde_json::Value,
) -> Response {
    let body = serde_json::json!({
        "error": { "code": code, "message": message, "details": details }
    });
    (status, Json(body)).into_response()
}

/// Un champ d'un immeuble ou d'un objet hors de ses bornes (Story 80-4a, AC-6) :
/// 400, `details.field` nomme le champ JSON.
fn building_rule_response(error: kesh_core::buildings::BuildingRuleError) -> Response {
    use kesh_core::buildings::BuildingRuleError as R;
    let message = match error {
        R::Building { .. } => t(
            "error-building-field-invalid",
            "Un champ de l’immeuble sort de ses bornes : nom (1 à 150 caractères) ou adresse (500 caractères au plus).",
        ),
        R::Unit { .. } => t(
            "error-building-unit-field-invalid",
            "Un champ de l’objet sort de ses bornes : libellé (1 à 150 caractères), usage, description (500 caractères au plus), surface ou volume (supérieurs à zéro, au plus 9 999 999.99 m² et 99 999 999.99 m³, deux décimales au plus).",
        ),
    };
    let body = serde_json::json!({
        "error": {
            "code": error.code(),
            "message": message,
            "details": { "field": error.field() }
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Un refus d'un immeuble ou d'un objet décidé par le dépôt (Story 80-4a, AC-7,
/// AC-10, AC-11) : toujours 409.
fn building_refusal_response(refusal: kesh_db::errors::BuildingRefusal) -> Response {
    use kesh_db::errors::BuildingRefusal as R;
    let (message, details) = match refusal {
        R::NameTaken => (
            t(
                "error-building-name-taken",
                "Un immeuble de la société, actif ou archivé, porte déjà ce nom (majuscules et accents ne comptent pas).",
            ),
            serde_json::json!({ "field": "name" }),
        ),
        R::LabelTaken => (
            t(
                "error-building-unit-label-taken",
                "Un objet de cet immeuble, actif ou archivé, porte déjà ce libellé (majuscules et accents ne comptent pas).",
            ),
            serde_json::json!({ "field": "label" }),
        ),
        R::BuildingArchived => (
            t(
                "error-building-archived",
                "Cet immeuble est archivé : il ne se modifie pas, et aucun de ses objets ne s’ajoute, ne se modifie ni ne se réactive. Réactivez-le d’abord.",
            ),
            serde_json::json!({}),
        ),
        R::BuildingNotArchived => (
            t(
                "error-building-not-archived",
                "Cet immeuble est actif : seul un immeuble archivé se réactive.",
            ),
            serde_json::json!({}),
        ),
        R::UnitArchived => (
            t(
                "error-building-unit-archived",
                "Cet objet est archivé : il ne se modifie pas et ne s’archive pas de nouveau. Réactivez-le d’abord.",
            ),
            serde_json::json!({}),
        ),
        R::UnitNotArchived => (
            t(
                "error-building-unit-not-archived",
                "Cet objet est actif : seul un objet archivé se réactive.",
            ),
            serde_json::json!({}),
        ),
        R::InUse { unit_count } => (
            t(
                "error-building-in-use",
                "Cet immeuble a des objets, même archivés : il ne se supprime pas. Supprimez d’abord ses objets, ou archivez l’immeuble.",
            ),
            serde_json::json!({ "unitCount": unit_count }),
        ),
        R::UnitInUse { lease_id } => (
            t(
                "error-building-unit-in-use",
                "Un bail, même archivé, porte sur cet objet : il ne se supprime pas. Archivez l’objet.",
            ),
            serde_json::json!({ "leaseId": lease_id }),
        ),
    };
    let body = serde_json::json!({
        "error": { "code": refusal.code(), "message": message, "details": details }
    });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

/// Les refus de la fiche de bail (Story 80-1a, AC-9) — tous portés par
/// [`AppError::Lease`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaseError {
    /// Une règle de `kesh-core`.
    Rule(kesh_core::leases::LeaseRuleError),
    /// Locataire introuvable ou d'une autre société (`POST`).
    TenantInvalid,
    /// Locataire archivé (`POST`).
    TenantArchived,
    /// Un `PUT` qui change le locataire (Story 80-4b).
    TenantImmutable,
    /// Un `PUT` qui change l'objet (Story 80-4b).
    UnitImmutable,
    /// Le code TVA de la fiche refusé à la saisie (Story 80-1c) : les codes
    /// d'erreur de TVA existants, avec les messages propres au bail.
    VatCode {
        refusal: LeaseVatCodeRefusal,
        vat_code_id: i64,
    },
    /// Un mois hors de ceux qui se préparent (Story 80-5a) : avant l'an 1000, ou
    /// après le mois suivant. Les deux dates sont des premiers jours de mois.
    MonthNotAllowed {
        /// Le mois demandé.
        month: chrono::NaiveDate,
        /// Le dernier mois admis.
        last_month: chrono::NaiveDate,
    },
    /// Un `PUT` sans un des champs des personnes du bail (Story 116-3) : `parties`,
    /// `familyHome` ou `jointLiability`.
    FieldMissing {
        /// Nom JSON du champ.
        field: &'static str,
    },
    /// Le rôle d'une personne du bail est inconnu (Story 116-3).
    PartyRoleInvalid {
        /// Rang de la personne dans la liste reçue, à partir de 0.
        index: usize,
    },
    /// Une personne **ajoutée** est un contact archivé (Story 116-3).
    PartyArchived {
        /// Rang de la personne dans la liste reçue, à partir de 0.
        index: usize,
    },
    /// Une personne est le destinataire des factures (Story 116-3).
    PartyIsTenant {
        /// Rang de la personne dans la liste reçue, à partir de 0.
        index: usize,
    },
    /// Plus de 20 personnes (Story 116-3).
    PartyTooMany,
    /// Aucune facture de loyer du mois ne s'imprime (Story 80-5b).
    BatchPdfEmpty,
    /// Trop de factures à réunir en un PDF (Story 80-5b).
    BatchPdfTooLarge,
    /// Le PDF de ce loyer vient d'un autre outil : il ne se réunit pas à ceux du mois.
    BatchPdfExternalOriginal,
    /// Un refus du dépôt (fiche archivée ou active, ligne en double, compte du
    /// loyer ou objet refusé, chevauchement, champ d'une facture de bail).
    Refused(kesh_db::errors::LeaseRefusal),
}

/// Les trois refus du code TVA d'une fiche de bail (Story 80-1c, AC-6) : ceux du
/// contrôle commun d'un code de vente (`vat_lines::controler_code_de_vente`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseVatCodeRefusal {
    /// Code inconnu ou d'une autre société (`VAT_CODE_NOT_FOUND`).
    NotFound,
    /// Code désactivé (`VAT_CODE_INACTIVE`).
    Inactive,
    /// Code qui n'est pas un code de vente (`VAT_SALE_CODE_EXPECTED`).
    SaleExpected,
}

impl LeaseError {
    /// Le refus du code TVA d'un bail tiré d'un refus de `kesh-db` ; `None` pour
    /// tout autre refus, que l'appelant propage tel quel.
    pub fn du_code_tva(refus: &kesh_db::errors::RefusDocumentTva) -> Option<Self> {
        use kesh_db::errors::RefusDocumentTva as R;
        let (refusal, vat_code_id) = match refus {
            R::CodeNotFound { vat_code_id, .. } => (LeaseVatCodeRefusal::NotFound, *vat_code_id),
            R::CodeInactive { vat_code_id, .. } => (LeaseVatCodeRefusal::Inactive, *vat_code_id),
            R::SaleCodeExpected { vat_code_id, .. } => {
                (LeaseVatCodeRefusal::SaleExpected, *vat_code_id)
            }
            _ => return None,
        };
        Some(Self::VatCode {
            refusal,
            vat_code_id,
        })
    }
}

/// `{ field, rentIndex, validFrom }` d'un refus de ligne d'historique.
fn lease_rent_details(
    field: &str,
    rent_index: usize,
    valid_from: chrono::NaiveDate,
) -> serde_json::Value {
    serde_json::json!({ "field": field, "rentIndex": rent_index, "validFrom": valid_from })
}

/// `{ field, partyIndex }` d'un refus sur une personne du bail (Story 116-3).
fn lease_party_details(field: &str, index: usize) -> serde_json::Value {
    serde_json::json!({ "field": field, "partyIndex": index })
}

/// La réponse d'un refus de la fiche de bail : 409 quand l'état refuse (fiche
/// archivée ou active, locataire ou objet qui ne se change pas, chevauchement,
/// objet archivé à la réactivation), 400 sinon ; une clé de message par code (et, pour le compte du
/// loyer, par raison) ; `details.field` nomme le champ JSON, pour que l'écran
/// place le refus près de lui.
fn lease_error_response(error: &LeaseError) -> Response {
    use kesh_core::leases::LeaseRuleError as R;
    use kesh_db::errors::{LeaseAccountReason as A, LeaseRefusal as F};
    let field = |f: &str| serde_json::json!({ "field": f });
    let (status, code, message, details) = match error {
        LeaseError::Rule(rule) => {
            let (message, details) = match rule {
                R::FieldInvalid { field: f } => (
                    t(
                        "error-lease-field-invalid",
                        "Un champ de la fiche de bail sort de ses bornes : longueur, préavis (0 à 24 mois), taux de référence (0 à 20, deux décimales), montant de la garantie (0 à 1 000 000 000, deux décimales), périodicité (1, 3, 6 ou 12 mois), mois d’ancrage (1 à 12) ou charges (régime inconnu, ou montant sans régime qui en porte).",
                    ),
                    field(f),
                ),
                R::EndBeforeStart => (
                    t(
                        "error-lease-end-before-start",
                        "La date de fin du bail précède sa date d’entrée.",
                    ),
                    field("endDate"),
                ),
                R::FixedTermWithoutEnd => (
                    t(
                        "error-lease-fixed-term-without-end",
                        "Un bail de durée fixe doit avoir une date de fin.",
                    ),
                    field("endDate"),
                ),
                R::RentsEmpty => (
                    t(
                        "error-lease-rents-empty",
                        "L’historique du loyer doit compter au moins une ligne, datée de l’entrée.",
                    ),
                    field("amounts"),
                ),
                R::RentsTooMany => (
                    t(
                        "error-lease-rents-too-many",
                        "L’historique du loyer compte plus de 120 lignes.",
                    ),
                    field("amounts"),
                ),
                R::FirstRentNotAtStart {
                    rent_index,
                    valid_from,
                } => (
                    t(
                        "error-lease-first-rent-not-at-start",
                        "La ligne la plus ancienne de l’historique du loyer doit être datée de l’entrée, et aucune ligne ne peut la précéder.",
                    ),
                    lease_rent_details("validFrom", *rent_index, *valid_from),
                ),
                R::RentDateDuplicate {
                    rent_index,
                    valid_from,
                } => (
                    t(
                        "error-lease-rent-date-duplicate",
                        "Deux lignes de l’historique du loyer portent la même date.",
                    ),
                    lease_rent_details("validFrom", *rent_index, *valid_from),
                ),
                R::RentAfterEnd {
                    rent_index,
                    valid_from,
                } => (
                    t(
                        "error-lease-rent-after-end",
                        "Une ligne de l’historique du loyer est datée après la fin du bail.",
                    ),
                    lease_rent_details("validFrom", *rent_index, *valid_from),
                ),
                R::AmountInvalid {
                    rent_index,
                    valid_from,
                } => (
                    t(
                        "error-lease-amount-invalid",
                        "Un loyer doit être supérieur à zéro et d’au plus 1 000 000 000, avec deux décimales au plus.",
                    ),
                    lease_rent_details("rentAmount", *rent_index, *valid_from),
                ),
                R::AmountFieldInvalid {
                    field: f,
                    rent_index,
                } => (
                    t(
                        "error-lease-field-invalid",
                        "Un champ de la fiche de bail sort de ses bornes : longueur, préavis (0 à 24 mois), taux de référence (0 à 20, deux décimales), montant de la garantie (0 à 1 000 000 000, deux décimales), périodicité (1, 3, 6 ou 12 mois), mois d’ancrage (1 à 12) ou charges (régime inconnu, ou montant sans régime qui en porte).",
                    ),
                    serde_json::json!({ "field": f, "rentIndex": rent_index }),
                ),
                R::ChargesRegimeNotAvailable { rent_index, regime } => (
                    t(
                        "error-lease-charges-regime-not-available",
                        "Le forfait et l’acompte de charges ne sont pas encore offerts : choisissez « comprises » ou « au décompte ».",
                    ),
                    serde_json::json!({
                        "field": "chargesRegime",
                        "rentIndex": rent_index,
                        "regime": regime.as_str(),
                    }),
                ),
                R::DepositInconsistent => (
                    t(
                        "error-lease-deposit-inconsistent",
                        "Sans garantie, le montant, la banque et la date de la garantie restent vides.",
                    ),
                    field("depositHeld"),
                ),
            };
            (StatusCode::BAD_REQUEST, rule.code(), message, details)
        }
        LeaseError::TenantInvalid => (
            StatusCode::BAD_REQUEST,
            "LEASE_TENANT_INVALID",
            t(
                "error-lease-tenant-invalid",
                "Le locataire est introuvable.",
            ),
            field("contactId"),
        ),
        LeaseError::TenantArchived => (
            StatusCode::BAD_REQUEST,
            "LEASE_TENANT_ARCHIVED",
            t(
                "error-lease-tenant-archived",
                "Le locataire est un contact archivé : réactivez-le ou choisissez-en un autre.",
            ),
            field("contactId"),
        ),
        LeaseError::TenantImmutable => (
            StatusCode::CONFLICT,
            "LEASE_TENANT_IMMUTABLE",
            t(
                "error-lease-tenant-immutable",
                "Le locataire d’un bail ne se change pas. Pour un nouveau locataire, posez la fin de ce bail et créez-en un autre ; pour une erreur de saisie, archivez la fiche et créez-en une autre.",
            ),
            field("contactId"),
        ),
        LeaseError::UnitImmutable => (
            StatusCode::CONFLICT,
            "LEASE_UNIT_IMMUTABLE",
            t(
                "error-lease-unit-immutable",
                "L’objet d’un bail ne se change pas. Pour un déménagement, posez la fin de ce bail et créez-en un autre ; pour une erreur de saisie, archivez la fiche et créez-en une autre.",
            ),
            field("unitId"),
        ),
        LeaseError::VatCode {
            refusal,
            vat_code_id,
        } => {
            let (code, message) = match refusal {
                LeaseVatCodeRefusal::NotFound => (
                    "VAT_CODE_NOT_FOUND",
                    t(
                        "error-lease-vat-code-not-found",
                        "Ce code TVA est inconnu dans la société.",
                    ),
                ),
                LeaseVatCodeRefusal::Inactive => (
                    "VAT_CODE_INACTIVE",
                    t(
                        "error-lease-vat-code-inactive",
                        "Ce code TVA est désactivé : choisissez un code actif.",
                    ),
                ),
                LeaseVatCodeRefusal::SaleExpected => (
                    "VAT_SALE_CODE_EXPECTED",
                    t(
                        "error-lease-vat-code-sale-expected",
                        "Ce code TVA n’est pas un code de vente : un bail porte un code de vente ou hors champ.",
                    ),
                ),
            };
            (
                StatusCode::BAD_REQUEST,
                code,
                message,
                serde_json::json!({ "field": "vatCodeId", "vatCodeId": vat_code_id }),
            )
        }
        LeaseError::MonthNotAllowed { month, last_month } => {
            let demande = month.format("%m.%Y").to_string();
            let last = last_month.format("%m.%Y").to_string();
            let mut args = FluentArgs::new();
            args.set("month", demande.clone());
            args.set("last", last.clone());
            (
                StatusCode::BAD_REQUEST,
                "LEASE_MONTH_NOT_ALLOWED",
                t_args(
                    "error-lease-month-not-allowed",
                    &format!(
                        "Les factures de loyer de {demande} ne se préparent pas : le dernier mois admis est {last}."
                    ),
                    &args,
                ),
                serde_json::json!({
                    "month": month.format("%Y-%m").to_string(),
                    "lastMonth": last_month.format("%Y-%m").to_string(),
                }),
            )
        }
        LeaseError::FieldMissing { field: f } => {
            let mut args = FluentArgs::new();
            args.set("field", *f);
            (
                StatusCode::BAD_REQUEST,
                "LEASE_FIELD_INVALID",
                t_args(
                    "error-lease-field-missing",
                    &format!(
                        "Le champ « {f} » est obligatoire pour modifier une fiche de bail : renvoyez la valeur lue."
                    ),
                    &args,
                ),
                field(f),
            )
        }
        LeaseError::PartyRoleInvalid { index } => (
            StatusCode::BAD_REQUEST,
            "LEASE_FIELD_INVALID",
            t(
                "error-lease-party-role-invalid",
                "Le rôle d’une personne du bail est inconnu.",
            ),
            lease_party_details("role", *index),
        ),
        LeaseError::PartyArchived { index } => (
            StatusCode::BAD_REQUEST,
            "LEASE_PARTY_ARCHIVED",
            t(
                "leases-party-archived",
                "Ce contact est archivé : réactivez-le pour l’ajouter.",
            ),
            lease_party_details("contactId", *index),
        ),
        LeaseError::PartyIsTenant { index } => (
            StatusCode::BAD_REQUEST,
            "LEASE_PARTY_IS_TENANT",
            t(
                "leases-party-is-tenant",
                "Cette personne est déjà le destinataire des factures.",
            ),
            lease_party_details("contactId", *index),
        ),
        LeaseError::PartyTooMany => (
            StatusCode::BAD_REQUEST,
            "LEASE_PARTY_TOO_MANY",
            t(
                "leases-party-too-many",
                "Une fiche admet 20 personnes au plus.",
            ),
            field("parties"),
        ),
        LeaseError::Refused(F::PartyDuplicate { index }) => (
            StatusCode::BAD_REQUEST,
            "LEASE_PARTY_DUPLICATE",
            t(
                "leases-party-duplicate",
                "Cette personne figure déjà dans la liste.",
            ),
            lease_party_details("contactId", *index),
        ),
        LeaseError::Refused(F::PartyInvalid { index }) => (
            StatusCode::BAD_REQUEST,
            "LEASE_PARTY_INVALID",
            t(
                "leases-party-invalid",
                "Ce contact n’existe pas dans cette société.",
            ),
            lease_party_details("contactId", *index),
        ),
        LeaseError::BatchPdfEmpty => (
            StatusCode::CONFLICT,
            "LEASE_BATCH_PDF_EMPTY",
            t(
                "error-lease-batch-pdf-empty",
                "Aucune facture de loyer à imprimer pour ce mois.",
            ),
            serde_json::json!({}),
        ),
        LeaseError::BatchPdfTooLarge => (
            StatusCode::BAD_REQUEST,
            "LEASE_BATCH_PDF_TOO_LARGE",
            t(
                "error-lease-batch-pdf-too-large",
                "Le PDF du mois porte au plus 500 factures : téléchargez chaque facture depuis sa fiche.",
            ),
            serde_json::json!({}),
        ),
        LeaseError::BatchPdfExternalOriginal => (
            StatusCode::CONFLICT,
            "LEASE_BATCH_PDF_EXTERNAL_ORIGINAL",
            t(
                "error-lease-batch-pdf-external-original",
                "son PDF vient d’un autre outil : imprimez-le depuis la fiche de la facture.",
            ),
            serde_json::json!({}),
        ),
        LeaseError::Refused(F::InvoiceFieldLocked { field, line }) => (
            StatusCode::CONFLICT,
            "LEASE_INVOICE_FIELD_LOCKED",
            t(
                "error-lease-invoice-field-locked",
                "Cette facture vient d’un bail : sur son brouillon, seuls le montant et la désignation des lignes se modifient. Une ligne sans code TVA peut aussi en recevoir un.",
            ),
            serde_json::json!({ "field": field, "line": line }),
        ),
        LeaseError::Refused(F::PeriodicityNotAtBoundary { invoiced_through }) => {
            let date = invoiced_through.format("%d.%m.%Y").to_string();
            let mut args = FluentArgs::new();
            args.set("date", date.clone());
            (
                StatusCode::CONFLICT,
                "LEASE_PERIODICITY_NOT_AT_BOUNDARY",
                t_args(
                    "error-lease-periodicity-not-at-boundary",
                    &format!(
                        "Ce bail est facturé jusqu’au {date} : la nouvelle périodicité doit commencer une période le lendemain. Choisissez une autre valeur sous « Premier mois d’une période », ou préparez d’abord les factures des mois suivants."
                    ),
                    &args,
                ),
                serde_json::json!({ "invoicedThrough": invoiced_through }),
            )
        }
        LeaseError::Refused(F::Archived) => (
            StatusCode::CONFLICT,
            "LEASE_ARCHIVED",
            t(
                "error-lease-archived",
                "Cette fiche de bail est archivée : elle ne se modifie pas et ne s’archive pas de nouveau.",
            ),
            serde_json::json!({}),
        ),
        LeaseError::Refused(F::NotArchived) => (
            StatusCode::CONFLICT,
            "LEASE_NOT_ARCHIVED",
            t(
                "error-lease-not-archived",
                "Cette fiche de bail est active : seule une fiche archivée se réactive.",
            ),
            serde_json::json!({}),
        ),
        LeaseError::Refused(F::RentDateDuplicate) => (
            StatusCode::BAD_REQUEST,
            "LEASE_RENT_DATE_DUPLICATE",
            t(
                "error-lease-rent-date-duplicate",
                "Deux lignes de l’historique du loyer portent la même date.",
            ),
            field("validFrom"),
        ),
        LeaseError::Refused(F::UnitInvalid) => (
            StatusCode::BAD_REQUEST,
            "LEASE_UNIT_INVALID",
            t(
                "error-lease-unit-invalid",
                "L’objet à louer est introuvable.",
            ),
            field("unitId"),
        ),
        // Deux statuts : à la création, le corps désigne un objet archivé ; à la
        // réactivation, c'est l'état de la fiche qui refuse.
        LeaseError::Refused(refusal @ (F::UnitArchived | F::ReactivationUnitArchived { .. })) => {
            let (status, details) = match refusal {
                F::ReactivationUnitArchived { unit_id } => (
                    StatusCode::CONFLICT,
                    serde_json::json!({ "unitId": unit_id }),
                ),
                _ => (StatusCode::BAD_REQUEST, field("unitId")),
            };
            (
                status,
                "LEASE_UNIT_ARCHIVED",
                t(
                    "error-lease-unit-archived",
                    "L’objet du bail, ou son immeuble, est archivé : réactivez-le d’abord.",
                ),
                details,
            )
        }
        LeaseError::Refused(F::UnitOverlap(o)) => {
            let tenant = &o.tenant_name;
            let start = o.start_date.format("%d.%m.%Y").to_string();
            let mut args = FluentArgs::new();
            args.set("tenant", tenant.clone());
            args.set("start", start.clone());
            let message = match o.end_date {
                _ if o.archived_invoice_id.is_some() => t_args(
                    "error-lease-unit-overlap-archived",
                    &format!(
                        "Le bail archivé de {tenant}, entré le {start}, occupe encore cet objet : il a une facture de loyer qui n’est pas annulée. Si ce bail est juste, réactivez-le, posez sa date de fin, puis archivez-le de nouveau. Si la facture est une erreur, faites effacer le brouillon par un administrateur, ou annulez la facture par un avoir."
                    ),
                    &args,
                ),
                Some(end) => {
                    let end = end.format("%d.%m.%Y").to_string();
                    args.set("end", end.clone());
                    t_args(
                        "error-lease-unit-overlap",
                        &format!(
                            "Cet objet est déjà loué à {tenant} du {start} au {end} : deux baux d’un même objet ne se chevauchent pas, pas même d’un jour."
                        ),
                        &args,
                    )
                }
                None => t_args(
                    "error-lease-unit-overlap-open",
                    &format!(
                        "Cet objet est déjà loué à {tenant} dès le {start}, sans date de fin : le premier de ces deux baux doit finir avant que l’autre commence."
                    ),
                    &args,
                ),
            };
            (
                StatusCode::CONFLICT,
                "LEASE_UNIT_OVERLAP",
                message,
                serde_json::json!({
                    "leaseId": o.lease_id,
                    "tenantName": o.tenant_name,
                    "startDate": o.start_date,
                    "endDate": o.end_date,
                    "archived": o.archived_invoice_id.is_some(),
                    "invoiceId": o.archived_invoice_id,
                }),
            )
        }
        LeaseError::Refused(F::AccountInvalid(reason)) => {
            let mut details = serde_json::json!({
                "field": "rentAccountId",
                "reason": reason.code(),
            });
            let message = match reason {
                A::Rejection(RevenueAccountRejection::UnknownOrCrossCompany) => t(
                    "error-lease-account-invalid-unknown-or-cross-company",
                    "Le compte du loyer est introuvable.",
                ),
                A::Rejection(RevenueAccountRejection::Inactive) => t(
                    "error-lease-account-invalid-inactive",
                    "Le compte du loyer est archivé.",
                ),
                A::Rejection(RevenueAccountRejection::NotRevenue) => t(
                    "error-lease-account-invalid-not-revenue",
                    "Le compte du loyer n’est pas un compte de produit.",
                ),
                A::Rejection(RevenueAccountRejection::NotPostable) => t(
                    "error-lease-account-invalid-not-postable",
                    "Le compte du loyer n’est pas imputable : c’est un compte de regroupement.",
                ),
                A::ForeignCurrency => t(
                    "error-lease-account-invalid-foreign-currency",
                    "Le compte du loyer est tenu en devise étrangère : un loyer se comptabilise en CHF.",
                ),
                A::FxDifference {
                    designation,
                    holder,
                } => {
                    details["designation"] = serde_json::json!(designation.as_str());
                    match holder {
                        Some((id, number)) => {
                            details["holderAccountId"] = serde_json::json!(id);
                            details["holderNumber"] = serde_json::json!(number);
                            let mut args = FluentArgs::new();
                            args.set("number", number.clone());
                            t_args(
                                "error-lease-account-invalid-fx-difference-account-own",
                                &format!(
                                    "Le compte du loyer est un compte de gains ou de pertes de change du compte en devise {number} : un loyer n’est pas un gain de change."
                                ),
                                &args,
                            )
                        }
                        None => t(
                            "error-lease-account-invalid-fx-difference-account",
                            "Le compte du loyer est un compte de gains ou de pertes de change de la société : un loyer n’est pas un gain de change.",
                        ),
                    }
                }
            };
            (
                StatusCode::BAD_REQUEST,
                "LEASE_ACCOUNT_INVALID",
                message,
                details,
            )
        }
    };
    coded_response(status, code, message, details)
}

/// Helper pour construire une `Response` JSON structurée.
fn build_response(status: StatusCode, code: &'static str, message: &str) -> Response {
    (
        status,
        Json(ErrorBody {
            error: ErrorDetail {
                code,
                message: message.to_string(),
            },
        }),
    )
        .into_response()
}

/// Les `details` du refus `ACCOUNT_FROZEN` (Story 88-1b, AC-2), **une**
/// forme pour la réponse HTTP et pour le `failed[]` des lots
/// (`routes::reconciliation::account_frozen_failed_proposal`) : dates en ISO.
pub(crate) fn account_frozen_details(
    account_id: i64,
    account_number: &str,
    level: kesh_core::accounting::freezes::FreezeLevel,
    frozen_through: chrono::NaiveDate,
    attempted: chrono::NaiveDate,
) -> serde_json::Value {
    serde_json::json!({
        "accountId": account_id,
        "accountNumber": account_number,
        "level": level.as_str(),
        "frozenThrough": frozen_through.to_string(),
        "attempted": attempted.to_string(),
    })
}

/// Le message traduit du refus `ACCOUNT_FROZEN` (Story 88-1b, AC-2) : le
/// compte, la borne et la date de l'état gelé en forme suisse, et ce que le
/// niveau laisse faire. Deux clés (`journal-entries-account-frozen-full`,
/// `-amounts`), dont les replis égalent la valeur fr-CH (garde G9 de
/// `textes_coherents.rs`).
fn account_frozen_message(
    account_number: &str,
    level: kesh_core::accounting::freezes::FreezeLevel,
    frozen_through: chrono::NaiveDate,
    attempted: chrono::NaiveDate,
) -> String {
    use kesh_core::accounting::freezes::FreezeLevel;
    let numero = account_number;
    let borne = kesh_i18n::format_date(&frozen_through);
    let tentee = kesh_i18n::format_date(&attempted);
    let mut args = FluentArgs::new();
    args.set("accountNumber", numero.to_string());
    args.set("frozenThrough", borne.clone());
    args.set("attempted", tentee.clone());
    match level {
        FreezeLevel::Full => t_args(
            "journal-entries-account-frozen-full",
            &format!(
                "Le compte {numero} est gelé jusqu'au {borne} : aucune écriture datée du {tentee} ne peut le toucher, ni se créer, ni se modifier, ni se supprimer."
            ),
            &args,
        ),
        FreezeLevel::Amounts => t_args(
            "journal-entries-account-frozen-amounts",
            &format!(
                "Les montants du compte {numero} sont gelés jusqu'au {borne} : une écriture datée du {tentee} ne s'y crée ni ne s'y supprime, et n'en change ni la date, ni le compte, ni les montants ; seuls son journal, son libellé, ses codes TVA et ses comptes analytiques restent modifiables."
            ),
            &args,
        ),
    }
}

/// Story 84-2 (AC-7, AC-9) — les `details` d'un refus de décompte de TVA
/// déposé (`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN`), dates
/// en ISO : **la seule source** des `details` pour la réponse HTTP, le lot du
/// recodage ([`details_d_element`]) et les lots de rapprochement
/// (`routes::reconciliation::vat_freeze_failed_proposal`). `None` pour toute
/// autre variante.
pub(crate) fn vat_freeze_details(e: &DbError) -> Option<serde_json::Value> {
    match e {
        DbError::VatReturnFrozen {
            vat_return_id,
            period_start,
            period_end,
        } => Some(serde_json::json!({
            "vatReturnId": vat_return_id,
            "periodStart": period_start.to_string(),
            "periodEnd": period_end.to_string(),
        })),
        DbError::VatPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            attempted,
        }
        | DbError::VatTransitionPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            attempted,
        } => Some(serde_json::json!({
            "vatReturnId": vat_return_id,
            "periodStart": period_start.to_string(),
            "periodEnd": period_end.to_string(),
            "attempted": attempted.to_string(),
        })),
        DbError::VatRateFrozen {
            vat_rate_id,
            vat_return_id,
            period_start,
            period_end,
            entry_date,
        } => Some(serde_json::json!({
            "vatRateId": vat_rate_id,
            "vatReturnId": vat_return_id,
            "periodStart": period_start.to_string(),
            "periodEnd": period_end.to_string(),
            "entryDate": entry_date.to_string(),
        })),
        _ => None,
    }
}

/// Story 84-2 (AC-12) — le message traduit d'un refus de décompte de TVA
/// déposé, dates en forme suisse ; `None` pour toute autre variante. Trois
/// clés (`journal-entries-vat-return-frozen`, `journal-entries-vat-period-filed`,
/// `vat-rate-frozen`), dont les replis égalent la valeur fr-CH (garde G9 de
/// `textes_coherents.rs`).
fn vat_freeze_message(e: &DbError) -> Option<String> {
    let mut args = FluentArgs::new();
    match e {
        DbError::VatReturnFrozen {
            period_start,
            period_end,
            ..
        } => {
            let (debut, fin) = (
                kesh_i18n::format_date(period_start),
                kesh_i18n::format_date(period_end),
            );
            args.set("periodStart", debut.clone());
            args.set("periodEnd", fin.clone());
            Some(t_args(
                "journal-entries-vat-return-frozen",
                &format!(
                    "Cette écriture est comptée dans le décompte de TVA déposé du {debut} au {fin} : ni ses montants ni ses codes TVA ne se modifient, et elle ne se supprime pas. Corrigez par une écriture datée d'une période ouverte, ou faites rouvrir le décompte par un administrateur."
                ),
                &args,
            ))
        }
        DbError::VatPeriodFiled {
            period_start,
            period_end,
            attempted,
            ..
        } => {
            let (debut, fin, tentee) = (
                kesh_i18n::format_date(period_start),
                kesh_i18n::format_date(period_end),
                kesh_i18n::format_date(attempted),
            );
            args.set("periodStart", debut.clone());
            args.set("periodEnd", fin.clone());
            args.set("attempted", tentee.clone());
            Some(t_args(
                "journal-entries-vat-period-filed",
                &format!(
                    "La période de TVA du {debut} au {fin} est déposée : aucune ligne codée datée du {tentee} ne s'y crée, ne s'y modifie, ne s'y supprime ni ne s'y recode. Datez la correction dans une période ouverte, ou faites rouvrir le décompte par un administrateur."
                ),
                &args,
            ))
        }
        // Story 87-7a (AC-1) — au contre-passer d'une transition, dater la
        // correction ailleurs n'est pas possible : le texte dit la réouverture.
        DbError::VatTransitionPeriodFiled {
            period_start,
            period_end,
            ..
        } => {
            let (debut, fin) = (
                kesh_i18n::format_date(period_start),
                kesh_i18n::format_date(period_end),
            );
            args.set("periodStart", debut.clone());
            args.set("periodEnd", fin.clone());
            Some(t_args(
                "journal-entries-reverse-transition-period-filed",
                &format!(
                    "Le décompte de la période du {debut} au {fin} est déposé. Un administrateur doit d'abord le rouvrir ; contre-passez ensuite la transition, puis déposez un rectificatif."
                ),
                &args,
            ))
        }
        DbError::VatRateFrozen {
            period_start,
            period_end,
            entry_date,
            ..
        } => {
            let (debut, fin, jour) = (
                kesh_i18n::format_date(period_start),
                kesh_i18n::format_date(period_end),
                kesh_i18n::format_date(entry_date),
            );
            args.set("periodStart", debut.clone());
            args.set("periodEnd", fin.clone());
            args.set("entryDate", jour.clone());
            Some(t_args(
                "vat-rate-frozen",
                &format!(
                    "Ce taux sert à une ligne comptée dans le décompte de TVA déposé du {debut} au {fin} (écriture du {jour}) : ce changement modifierait ce décompte."
                ),
                &args,
            ))
        }
        _ => None,
    }
}

/// Le geste dont [`closed_period_response`] rend le refus de période close.
#[derive(Debug, Clone, Copy)]
enum ClosedPeriodRefusal {
    /// Changement de compte analytique d'une facture (Story 36-16a).
    ProjectReassignment,
    /// Attributs de ligne d'une écriture (Story 82-2a).
    LineAttributes,
}

impl ClosedPeriodRefusal {
    /// `(code, clé, repli)` du refus `403` (auteur qui n'est pas un
    /// Administrateur en session).
    fn admin_only(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::ProjectReassignment => (
                "PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY",
                "error-project-reassignment-closed-period-admin-only",
                // Revue P1, B-3 : le même refus sert le Comptable en session et
                // la clé d'API ; il dit qui peut agir, sans renvoyer le Comptable
                // vers l'interface où il est déjà.
                "Seul un Administrateur connecté à l'interface web peut changer le compte \
                 analytique d'un exercice clos ou d'une période verrouillée : demandez-le à un \
                 Administrateur.",
            ),
            Self::LineAttributes => (
                "LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY",
                "error-line-attributes-closed-period-admin-only",
                "Seul un Administrateur connecté à l'interface web peut modifier les attributs \
                 d'une écriture d'un exercice clos ou d'une période verrouillée : demandez-le à \
                 un Administrateur.",
            ),
        }
    }

    /// `(code, clé, repli)` du refus `409` (Administrateur sans accusé).
    fn unacknowledged(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::ProjectReassignment => (
                "PROJECT_REASSIGNMENT_CLOSED_PERIOD",
                "error-project-reassignment-closed-period",
                "Changer le compte analytique modifierait des écritures d'un exercice clos ou \
                 d'une période verrouillée. Confirmez pour continuer.",
            ),
            Self::LineAttributes => (
                "LINE_ATTRIBUTES_CLOSED_PERIOD",
                "error-line-attributes-closed-period",
                "Modifier ces attributs toucherait des écritures d'un exercice clos ou d'une \
                 période verrouillée. Confirmez pour continuer.",
            ),
        }
    }
}

/// Corps des deux refus de période close d'un changement de compte analytique
/// (Story 36-16a, #1167) : `409 PROJECT_REASSIGNMENT_CLOSED_PERIOD` pour un
/// Administrateur en session sans accusé, `403
/// PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY` pour tout autre auteur. Les
/// mêmes `details { entryCount, fiscalYears, lockedThrough }`, pour que l'écran
/// nomme l'exercice, la borne du verrou et le nombre d'écritures.
///
/// Story 82-2a (AC-5, C-82-2-6) — **généralisée** par le geste : [`ClosedPeriodRefusal`]
/// porte le code, la clé et le repli de chaque refus ; le corps (statut, `details`,
/// argument `entryCount`) est le même pour la réaffectation analytique et pour le
/// geste « attributs de ligne ». Les deux codes de la 36-16a gardent leurs octets.
fn closed_period_response(
    exposure: &kesh_db::errors::ClosedPeriodExposure,
    refus: ClosedPeriodRefusal,
    admin_only: bool,
) -> Response {
    let (status, (code, key, fallback)) = if admin_only {
        (StatusCode::FORBIDDEN, refus.admin_only())
    } else {
        (StatusCode::CONFLICT, refus.unacknowledged())
    };
    let mut args = FluentArgs::new();
    args.set("entryCount", exposure.entry_count as i64);
    let body = serde_json::json!({
        "error": {
            "code": code,
            "message": t_args(key, fallback, &args),
            "details": closed_period_details(exposure),
        }
    });
    (status, Json(body)).into_response()
}

/// Les `details` d'un refus de période close ([`closed_period_response`]) —
/// **une** forme pour la réponse unitaire et pour le `failed[]` du lot de
/// recodage (Story 82-3b, [`details_d_element`]).
fn closed_period_details(exposure: &kesh_db::errors::ClosedPeriodExposure) -> serde_json::Value {
    serde_json::json!({
        "entryCount": exposure.entry_count,
        "fiscalYears": exposure.fiscal_years,
        "lockedThrough": exposure.locked_through.map(|d| d.to_string()),
    })
}

/// Corps `400` d'un refus qui nomme un exercice **postérieur** (Stories 15-8a,
/// 15-12a, 37-1) : un seul gabarit pour les trois messages — celui des
/// écritures (`error-later-fiscal-year-closed`) et celui de la création d'un
/// exercice (`error-fiscal-year-create-later-closed`), sous le code
/// `LATER_FISCAL_YEAR_CLOSED`, et celui de la création avant un exercice
/// mono-devise (`error-fiscal-year-create-later-mono-currency`, Story 37-1),
/// sous le code `LATER_FISCAL_YEAR_MONO_CURRENCY` —, pour que leurs `details`
/// (`fiscalYearId`, `fiscalYearName`) ne divergent jamais.
fn later_fiscal_year_closed_response(
    code: &str,
    fiscal_year_id: i64,
    fiscal_year_name: &str,
    key: &str,
    fallback: &str,
) -> Response {
    let mut args = FluentArgs::new();
    args.set("name", fiscal_year_name.to_string());
    let message = t_args(key, fallback, &args);
    let body = serde_json::json!({
        "error": {
            "code": code,
            "message": message,
            "details": later_fiscal_year_details(fiscal_year_id, fiscal_year_name),
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Les `details` d'un refus qui nomme un exercice postérieur
/// ([`later_fiscal_year_closed_response`]) — partagés avec le `failed[]` du lot
/// de recodage (Story 82-3b, [`details_d_element`]).
fn later_fiscal_year_details(fiscal_year_id: i64, fiscal_year_name: &str) -> serde_json::Value {
    serde_json::json!({
        "fiscalYearId": fiscal_year_id,
        "fiscalYearName": fiscal_year_name,
    })
}

/// Corps `400 LATER_FISCAL_YEAR_MONO_CURRENCY` (Story 37-1, D-CR7-2) — un seul
/// site pour le message et son repli, partagé par
/// `AppError::FiscalYearBeforeMonoCurrencyYear` et
/// `DbError::LaterFiscalYearMonoCurrency`.
fn later_fiscal_year_mono_currency_response(
    fiscal_year_id: i64,
    fiscal_year_name: &str,
) -> Response {
    let fallback = format!(
        "« {fiscal_year_name} », postérieur, est mono-devise (clos avant l’activation du multi-devises) : aucun exercice ne peut être créé avant lui."
    );
    later_fiscal_year_closed_response(
        "LATER_FISCAL_YEAR_MONO_CURRENCY",
        fiscal_year_id,
        fiscal_year_name,
        "error-fiscal-year-create-later-mono-currency",
        &fallback,
    )
}

/// Corps `400 FX_ACCOUNT_INVALID` (Story 37-1, AC-3, AC-4 bis) : un compte de
/// différence de change refusé. `details` : `field` (`fxGainAccountId` |
/// `fxLossAccountId` | `fxTransitAccountId`), `reason` (liste close de
/// [`FxAccountReason`]) et, pour les comptes propres d'un compte en devise,
/// `holderAccountId`. Le message nomme le champ puis la raison ; l'écran
/// l'affiche tel quel sous le sélecteur désigné par `details.field`.
fn fx_account_invalid_response(
    field: FxAccountField,
    reason: FxAccountReason,
    holder_account_id: Option<i64>,
) -> Response {
    let (subject_key, subject_fallback) = match field {
        FxAccountField::Gain => (
            "error-fx-account-subject-gain",
            "Le compte des gains de change",
        ),
        FxAccountField::Loss => (
            "error-fx-account-subject-loss",
            "Le compte des pertes de change",
        ),
        FxAccountField::Transit => (
            "error-fx-account-subject-transit",
            "Le compte de conversion",
        ),
    };
    let subject = t(subject_key, subject_fallback);
    let (key, fallback) = match reason {
        FxAccountReason::Missing => (
            "error-fx-account-missing",
            format!("{subject} est obligatoire en mode multi-devises."),
        ),
        // Revue de code P2 (37-1-CR-P2-3) : comptes propres sur un compte qui
        // reste ou devient CHF, dans une société multi-devises — « mode
        // multi-devises » y serait faux.
        FxAccountReason::Unexpected if holder_account_id.is_some() => (
            "error-fx-account-unexpected-own",
            format!(
                "{subject} propre ne se désigne que sur un compte en devise : retirez la devise et les comptes propres ensemble."
            ),
        ),
        // #1281 : la création n'a pas de détenteur à nommer.
        FxAccountReason::UnexpectedOnCreate => (
            "error-fx-account-unexpected-create",
            format!(
                "{subject} propre ne se désigne que sur un compte en devise : donnez une devise au compte, ou retirez ses comptes propres."
            ),
        ),
        FxAccountReason::Unexpected => (
            "error-fx-account-unexpected",
            format!("{subject} ne se désigne qu’en mode multi-devises."),
        ),
        FxAccountReason::Unknown => (
            "error-fx-account-unknown",
            format!("{subject} est introuvable ou n’appartient pas à cette société."),
        ),
        FxAccountReason::Archived => (
            "error-fx-account-archived",
            format!("{subject} est archivé."),
        ),
        FxAccountReason::NotPostable => (
            "error-fx-account-not-postable",
            format!("{subject} n’est pas imputable."),
        ),
        FxAccountReason::AccountType if field == FxAccountField::Transit => (
            "error-fx-account-account-type-transit",
            format!("{subject} doit être un compte de bilan (actif ou passif)."),
        ),
        FxAccountReason::AccountType => (
            "error-fx-account-account-type",
            format!("{subject} doit être un compte de charges ou de produits."),
        ),
        FxAccountReason::ForeignCurrency => (
            "error-fx-account-foreign-currency",
            format!("{subject} doit être tenu en CHF, sans devise."),
        ),
        FxAccountReason::RevenueAccount => (
            "error-fx-account-revenue-account",
            format!(
                "{subject} ne peut pas être un compte de chiffre d’affaires (compte de produit par défaut des factures ou d’un article, ou compte du loyer d’un bail)."
            ),
        ),
    };
    let mut args = FluentArgs::new();
    args.set("subject", subject);
    let message = t_args(key, &fallback, &args);
    let mut details = serde_json::json!({
        "field": field.as_api_field(),
        "reason": reason.as_str(),
    });
    if let Some(holder) = holder_account_id {
        details["holderAccountId"] = serde_json::json!(holder);
    }
    let body = serde_json::json!({
        "error": { "code": "FX_ACCOUNT_INVALID", "message": message, "details": details }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Clé i18n et repli du refus `MIRROR_ACCOUNT_INVALID` pour une raison (Story
/// 47-1, AC-9) — `match` **sans cas par défaut** : une raison ajoutée à la liste
/// close ne compile pas sans sa clé. `number` : le compte en cause (`chain`).
pub(crate) fn mirror_account_invalid_message(
    reason: MirrorReason,
    number: &str,
) -> (&'static str, String) {
    match reason {
        MirrorReason::SelfLink => (
            "error-mirror-account-self",
            "Un compte ne peut pas être son propre compte miroir.".to_string(),
        ),
        MirrorReason::Unknown => (
            "error-mirror-account-unknown",
            "Le compte miroir est introuvable ou n’appartient pas à cette société.".to_string(),
        ),
        MirrorReason::Archived => (
            "error-mirror-account-archived",
            "Le compte miroir est archivé.".to_string(),
        ),
        MirrorReason::AccountType => (
            "error-mirror-account-account-type",
            "Le compte miroir doit être de l’autre côté du même rapport : un passif pour un actif, un actif pour un passif, une charge pour un produit, un produit pour une charge.".to_string(),
        ),
        MirrorReason::Equity => (
            "error-mirror-account-equity",
            "Un compte de fonds propres (capital, autres fonds propres, bénéfice reporté, résultat de l’exercice) ne désigne pas de compte miroir.".to_string(),
        ),
        MirrorReason::NotPresentationAccount => (
            "error-mirror-account-not-presentation",
            "Le compte miroir doit être un compte de présentation : non imputable, sans rôle et sans écriture.".to_string(),
        ),
        MirrorReason::HasChildren => (
            "error-mirror-account-has-children",
            "Le compte miroir ne peut pas être un compte de groupe : il a des sous-comptes.".to_string(),
        ),
        MirrorReason::Chain => (
            "error-mirror-account-chain",
            format!(
                "Les comptes miroirs ne s’enchaînent pas : le compte {number} est déjà lié par un miroir."
            ),
        ),
    }
}

/// Corps `400 MIRROR_ACCOUNT_INVALID` (Story 47-1, AC-4, AC-9) : `details`
/// `{ reason[, linkedAccountNumber] }`, message traduit qui nomme le compte en
/// cause.
fn mirror_account_invalid_response(
    reason: MirrorReason,
    linked_account_number: Option<String>,
) -> Response {
    let number = linked_account_number.clone().unwrap_or_default();
    let (key, fallback) = mirror_account_invalid_message(reason, &number);
    let mut args = FluentArgs::new();
    args.set("number", number);
    let message = t_args(key, &fallback, &args);
    let mut details = serde_json::json!({ "reason": reason.as_str() });
    if let Some(number) = linked_account_number {
        details["linkedAccountNumber"] = serde_json::json!(number);
    }
    coded_response(
        StatusCode::BAD_REQUEST,
        "MIRROR_ACCOUNT_INVALID",
        message,
        details,
    )
}

/// Clé i18n et repli du refus `ACCOUNT_IS_MIRROR` pour un geste (Story 47-1,
/// AC-9) — `match` sans cas par défaut. `sources` : les comptes qui désignent
/// le miroir, « numéro nom », séparés par des virgules.
pub(crate) fn account_is_mirror_message(
    reason: AccountIsMirrorReason,
    sources: &str,
) -> (&'static str, String) {
    match reason {
        AccountIsMirrorReason::Archive => (
            "error-account-is-mirror-archive",
            format!(
                "Ce compte est le compte miroir de {sources} : il ne s’archive qu’une fois le lien retiré."
            ),
        ),
        AccountIsMirrorReason::Postable => (
            "error-account-is-mirror-postable",
            format!(
                "Ce compte est le compte miroir de {sources} : il reste non imputable tant que le lien demeure."
            ),
        ),
        AccountIsMirrorReason::AccountType => (
            "error-account-is-mirror-account-type",
            format!(
                "Ce compte est le compte miroir de {sources} : il ne change pas de type tant que le lien demeure."
            ),
        ),
        AccountIsMirrorReason::Role => (
            "error-account-is-mirror-role",
            format!(
                "Ce compte est le compte miroir de {sources} : il ne reçoit pas de rôle tant que le lien demeure."
            ),
        ),
        AccountIsMirrorReason::Child => (
            "error-account-is-mirror-child",
            format!(
                "Ce compte est le compte miroir de {sources} : il ne reçoit pas de sous-compte tant que le lien demeure."
            ),
        ),
    }
}

/// Clé i18n et repli de la phrase ajoutée quand une ou plusieurs sources sont
/// archivées (Story 47-1, AC-5, AC-9) : une clé pour une source, une pour
/// plusieurs (Story 47-5, accord au pluriel). `archived` : les sources archivées,
/// « numéro nom », séparées par des virgules ; `count` : leur nombre.
fn account_is_mirror_reactivate_message(archived: &str, count: usize) -> (&'static str, String) {
    if count > 1 {
        (
            "error-account-is-mirror-reactivate-first-many",
            format!(
                "{archived} sont archivés : réactivez-les d’abord, puis retirez leur compte miroir."
            ),
        )
    } else {
        (
            "error-account-is-mirror-reactivate-first",
            format!(
                "{archived} est archivé : réactivez-le d’abord, puis retirez son compte miroir."
            ),
        )
    }
}

/// Corps `409 ACCOUNT_IS_MIRROR` (Story 47-1, AC-5, AC-9) : `details`
/// `{ reason, sources: [{ id, number, name, active }] }`. Le message nomme les
/// sources et, si l'une est archivée, dit de la réactiver d'abord.
fn account_is_mirror_response(
    reason: AccountIsMirrorReason,
    sources: Vec<MirrorSourceAccount>,
) -> Response {
    let nommer = |list: &mut dyn Iterator<Item = &MirrorSourceAccount>| -> String {
        list.map(|s| format!("{} {}", s.number, s.name))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let all = nommer(&mut sources.iter());
    let (key, fallback) = account_is_mirror_message(reason, &all);
    let mut args = FluentArgs::new();
    args.set("sources", all);
    let mut message = t_args(key, &fallback, &args);
    let count = sources.iter().filter(|s| !s.active).count();
    if count > 0 {
        let archived = nommer(&mut sources.iter().filter(|s| !s.active));
        let (key, fallback) = account_is_mirror_reactivate_message(&archived, count);
        let mut args = FluentArgs::new();
        args.set("archived", archived);
        message.push(' ');
        message.push_str(&t_args(key, &fallback, &args));
    }
    coded_response(
        StatusCode::CONFLICT,
        "ACCOUNT_IS_MIRROR",
        message,
        serde_json::json!({ "reason": reason.as_str(), "sources": sources }),
    )
}

/// Clé i18n et repli d'un motif de contre-passation (Story 24-4a), partagés
/// par le refus de contre-passation et le refus de modification (Story 15-8a,
/// D2 — mêmes codes, mêmes messages : ils nomment déjà le chemin de la pièce).
fn reversal_blocker_message(blocker: ReversalBlocker) -> (&'static str, &'static str) {
    match blocker {
        ReversalBlocker::IsAReversal => (
            "journal-entries-reverse-blocked-is-a-reversal",
            "Cette écriture est elle-même une contre-passation.",
        ),
        ReversalBlocker::AlreadyReversed => (
            "journal-entries-reverse-blocked-already-reversed",
            "Cette écriture a déjà été contre-passée.",
        ),
        ReversalBlocker::OwnedByInvoice => (
            "journal-entries-reverse-blocked-invoice",
            "Cette écriture appartient à une facture client : dévalidez la facture, ou corrigez-la par un avoir.",
        ),
        ReversalBlocker::OwnedByCreditNote => (
            "journal-entries-reverse-blocked-credit-note",
            "Cette écriture est celle d'un avoir, qui est déjà une contre-passation.",
        ),
        ReversalBlocker::OwnedBySupplierInvoice => (
            "journal-entries-reverse-blocked-supplier-invoice",
            "Cette écriture appartient à une facture fournisseur : elle se corrige depuis la fiche de la facture, qui indique ce qui est possible.",
        ),
        ReversalBlocker::OwnedBySettlement => (
            "journal-entries-reverse-blocked-settlement",
            "Cette écriture est un règlement de facture : annulez le règlement depuis la fiche de la facture, qui indique si c'est possible.",
        ),
        ReversalBlocker::MatchedBankTransaction => (
            "journal-entries-reverse-blocked-bank-match",
            "Cette écriture est rapprochée d'une transaction bancaire : annulez le rapprochement depuis le détail de l'import bancaire.",
        ),
        // Story tva4b-1 (AC-19).
        ReversalBlocker::OwnedByVatReturn => (
            "journal-entries-reverse-blocked-vat-return",
            "Cette écriture est l'écriture de décompte d'un décompte de TVA : annulez la comptabilisation depuis le décompte, qui indique si c'est possible.",
        ),
        // ⚠️ **Aucun chemin ne construit ce cas aujourd'hui** :
        // l'écriture l'exclut délibérément pour atteindre
        // `ReversalAccountsArchived`, un 400 qui NOMME tous les
        // comptes. La branche existe pour que le `match` reste
        // exhaustif. *(Le commentaire précédent la disait servie
        // par la lecture : c'était faux, la lecture ne construit
        // aucun `DbError`. Passe 2 de revue.)*
        ReversalBlocker::AccountArchived => (
            "journal-entries-reverse-blocked-account-archived",
            "Un compte de cette écriture a été archivé : réactivez-le pour pouvoir la contre-passer.",
        ),
    }
}

/// Réponse **409** d'une écriture qu'une pièce (ou un état) empêche de toucher —
/// contre-passation (24-4a) ou modification (15-8a) : code du motif, message
/// traduit suffixé du **numéro** de la pièce quand elle en a un, et
/// `details.documentId` / `details.documentNumber`.
///
/// ⚠️ Le numéro est suffixé au message : l'utilisateur ne connaît pas les
/// identifiants de la base, il connaît le numéro sur son document.
fn entry_document_refusal_response(
    code: &'static str,
    fallback_key: &'static str,
    fallback: &'static str,
    document_id: Option<i64>,
    document_label: Option<String>,
) -> Response {
    let details = document_refusal_details(document_id, document_label.clone());
    refusal_409(code, fallback_key, fallback, document_label, details)
}

/// Les `details` d'un refus nommant une pièce : `documentId`, `documentNumber`
/// — source unique du 409 unitaire et de l'élément refusé d'un lot
/// ([`details_d_element`]).
fn document_refusal_details(
    document_id: Option<i64>,
    document_label: Option<String>,
) -> serde_json::Value {
    serde_json::json!({
        "documentId": document_id,
        "documentNumber": document_label,
    })
}

/// Le **409** commun : message traduit, suffixé de l'étiquette entre
/// parenthèses quand il y en a une, et `details` fourni par l'appelant —
/// [`entry_document_refusal_response`] (numéro de pièce) ou la marque de
/// lettrage (`letteringCode`, Story 15-1a-ii).
fn refusal_409(
    code: &'static str,
    fallback_key: &'static str,
    fallback: &'static str,
    label: Option<String>,
    details: serde_json::Value,
) -> Response {
    let base = t(fallback_key, fallback);
    let message = match label.as_deref() {
        Some(etiquette) => format!("{base} ({etiquette})"),
        None => base,
    };
    let body = serde_json::json!({
        "error": {
            "code": code,
            "message": message,
            "details": details,
        }
    });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

/// Réponse **400 `ACCOUNT_NOT_POSTABLE`** commune aux deux variantes qui la
/// portent — [`DbError::AccountsNotPostable`] (Story 15-5a) et
/// [`DbError::DesignatedAccountsNotPostable`] (Story 15-5d) : même code, même
/// détail ([`kesh_db::errors::NonPostableAccounts::details`], choix C29), seul
/// le **message** diffère (`key`).
///
/// ⚠️ `count` est passé comme NOMBRE Fluent : en chaîne, le sélecteur `[one]`
/// ne s'appliquerait jamais. Chaque `key` est inscrite à
/// `SELECTEURS_RESOLUS_COTE_SERVEUR` (kesh-i18n).
fn account_not_postable_response(
    key: &str,
    fallback: &str,
    accounts: &kesh_db::errors::NonPostableAccounts,
) -> Response {
    let mut args = FluentArgs::new();
    args.set("numbers", accounts.numbers().join(", "));
    args.set("count", accounts.len());
    let msg = t_args(key, fallback, &args);
    let body = serde_json::json!({
        "error": {
            "code": "ACCOUNT_NOT_POSTABLE",
            "message": msg,
            "details": accounts.details(),
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Libellé d'un réglage de facturation dans la phrase du refus
/// `DESIGNATED_ACCOUNT_WRONG_TYPE` (Story 35-3, #537) : le libellé du champ de
/// *Administration → Facturation*, en minuscule (« compte créance client »…),
/// pour que l'administrateur retrouve le champ à corriger (choix C-e353-2).
///
/// Un littéral de repli par clé, écrit en entier : la garde G9
/// (`textes_coherents.rs`) ne compare que des littéraux.
fn designated_setting_label(setting: kesh_db::errors::DesignatedSetting) -> String {
    use kesh_db::errors::DesignatedSetting as S;
    match setting {
        S::Receivable => t(
            "error-designated-account-setting-receivable",
            "compte créance client",
        ),
        S::VatPayable => t(
            "error-designated-account-setting-vat-payable",
            "compte TVA due",
        ),
        S::Payable => t(
            "error-designated-account-setting-payable",
            "compte créanciers",
        ),
        S::VatRecoverable => t(
            "error-designated-account-setting-vat-recoverable",
            "compte TVA récupérable",
        ),
    }
}

/// Un type de compte en mots, au singulier, dans la phrase du refus
/// `DESIGNATED_ACCOUNT_WRONG_TYPE` (Story 35-3, #537) : « compte d’actif »… Les
/// libellés `account-type-*` du catalogue (« Actif ») ne se déclinent pas dans
/// une phrase.
fn designated_account_type_label(account_type: kesh_db::entities::AccountType) -> String {
    use kesh_db::entities::AccountType as T;
    match account_type {
        T::Asset => t("error-designated-account-type-asset", "compte d’actif"),
        T::Liability => t(
            "error-designated-account-type-liability",
            "compte de passif",
        ),
        T::Revenue => t("error-designated-account-type-revenue", "compte de produit"),
        T::Expense => t("error-designated-account-type-expense", "compte de charge"),
    }
}

/// Réponse **400 `DESIGNATED_ACCOUNT_WRONG_TYPE`** (Story 35-3, #537) : une
/// phrase par compte refusé, dans l'ordre de la liste (par numéro), puis une
/// phrase d'action, jointes par une espace. Aucun sélecteur de pluriel : la
/// phrase d'action vaut aux deux nombres (« le réglage concerné »). Détail
/// [`kesh_db::errors::WrongTypeDesignatedAccounts::details`].
fn designated_account_wrong_type_response(
    accounts: &kesh_db::errors::WrongTypeDesignatedAccounts,
) -> Response {
    let mut phrases: Vec<String> = accounts
        .iter()
        .map(|a| {
            let compte = a.account_number.clone();
            let reglage = designated_setting_label(a.setting);
            // Story 85-4a (Q-4a-3) : un compte du bon type sans le rôle que
            // l'écriture codée exige (TVA due) — phrase propre, qui nomme le compte.
            if a.role.is_some() {
                let mut args = FluentArgs::new();
                args.set("account", compte.clone());
                args.set("setting", reglage.clone());
                return t_args(
                    "error-designated-account-wrong-role",
                    &format!(
                        "Le compte {compte}, désigné comme {reglage} dans Administration → Facturation, ne porte pas le rôle de TVA due au plan comptable ; une facture codée y écrit sa TVA."
                    ),
                    &args,
                );
            }
            let reel = designated_account_type_label(a.actual_type);
            let attendu = designated_account_type_label(a.expected_type);
            let fallback = format!(
                "Le compte {compte}, désigné comme {reglage} dans Administration → Facturation, est un {reel} ; ce réglage demande un {attendu}."
            );
            let mut args = FluentArgs::new();
            args.set("account", compte);
            args.set("setting", reglage);
            args.set("actual", reel);
            args.set("expected", attendu);
            t_args("error-designated-account-wrong-type", &fallback, &args)
        })
        .collect();
    // Story 85-8b (AC-2, C-8b-3) — la phrase d'action parle du rôle de TVA due
    // quand tous les comptes refusés le sont pour **ce** rôle (`expected` lu, la
    // phrase le nomme) ; sinon (type seul, autre rôle, ou liste mêlée) celle du
    // type. Un littéral de repli entier par clé (garde G9).
    let action = if accounts.iter().all(|a| {
        a.role
            .as_ref()
            .is_some_and(|r| r.expected == kesh_db::entities::AccountRole::VatPayable.as_str())
    }) {
        t(
            "error-designated-account-wrong-role-action",
            "Rien n’a été enregistré. Un administrateur doit corriger le réglage concerné — désigner un compte de passif qui porte le rôle de TVA due, ou rendre ce rôle au compte, au plan comptable —, puis l’opération pourra être relancée telle quelle.",
        )
    } else {
        t(
            "error-designated-account-wrong-type-action",
            "Rien n’a été enregistré. Un administrateur doit désigner, dans le réglage concerné, un compte du bon type — ou, si ce compte a changé de type depuis sa désignation, lui rendre son type d’origine —, puis l’opération pourra être relancée telle quelle.",
        )
    };
    phrases.push(action);
    let body = serde_json::json!({
        "error": {
            "code": "DESIGNATED_ACCOUNT_WRONG_TYPE",
            "message": phrases.join(" "),
            "details": accounts.details(),
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Les taux d'un message, **le nombre seul**, écrits chacun par
/// [`kesh_core::accounting::vat::taux_court`] au séparateur décimal de la
/// langue du message (« 8,1 » en français, « 8.1 » ailleurs, sans zéro final),
/// et joints par « ; » en français (la virgule y est décimale), par « , »
/// ailleurs. Le « % » est au gabarit, précédé d'une espace, dans les quatre
/// langues : la forme de la Story 85-9 (#2053), celle des refus de taux hors
/// vigueur. Employé par le refus `VAT_NET_RATE_TECHNICAL_MISMATCH` (Story
/// 86-1b ; forme alignée sur 85-9, C-0-30 révisé).
fn taux_d_un_message(rates: &[rust_decimal::Decimal], locale: Locale) -> String {
    rates
        .iter()
        .map(|r| kesh_core::accounting::vat::taux_court(*r, locale.dir_name()))
        .collect::<Vec<_>>()
        .join(if locale == Locale::FrCh { " ; " } else { ", " })
}

/// Un taux en pour-cent, chaîne décimale à deux décimales (`"3.00"`, `"7.80"`),
/// forme des taux nets de l'API (Story 86-1b, AC-4).
pub(crate) fn pourcent_deux_decimales(d: &rust_decimal::Decimal) -> String {
    let mut x = d.round_dp(2);
    x.rescale(2);
    x.to_string()
}

/// Réponse **400 `VAT_RATE_NOT_VALID_AT_DATE`** (Story tva1-2a, #395) : un ou
/// plusieurs taux de TVA hors vigueur à la date qui les juge. `details { date,
/// rates, basis }` — la date en ISO, les taux normalisés
/// ([`kesh_db::errors::taux_affiche`]), la base (`documentDate`, `invoiceDate`,
/// `today`) ; le message dit la date au format suisse et un remède par base.
/// Aucun sélecteur de pluriel : les phrases valent pour un ou plusieurs taux.
///
/// Un littéral de repli par clé, écrit en entier : la garde G9
/// (`textes_coherents.rs`) ne compare que des littéraux.
fn vat_rate_not_valid_at_date_response(
    date: chrono::NaiveDate,
    rates: &[rust_decimal::Decimal],
    basis: kesh_db::errors::VatRateBasis,
) -> Response {
    use kesh_db::errors::VatRateBasis as B;
    let ecrits: Vec<String> = rates.iter().map(kesh_db::errors::taux_affiche).collect();
    // Le message écrit chaque taux au séparateur de la langue de l'instance (« 8,1 »
    // en français, « 8.1 » ailleurs, sans zéro final : `taux_court`) ; `details.rates`
    // garde la forme normalisée de l'API (`taux_affiche`, « 8.10 »). Sans catalogue
    // chargé, le repli est français.
    let locale = locale_de_l_installation();
    let rates = rates
        .iter()
        .map(|r| kesh_core::accounting::vat::taux_court(*r, locale))
        .collect::<Vec<_>>()
        // En français, la virgule décimale demande un autre séparateur de liste.
        .join(if locale.starts_with("fr") {
            " ; "
        } else {
            ", "
        });
    let date_suisse = kesh_i18n::format_date(&date);
    let mut args = FluentArgs::new();
    args.set("rates", rates.clone());
    args.set("date", date_suisse.clone());
    let message = {
        let date = &date_suisse;
        match basis {
            B::DocumentDate => t_args(
                "error-vat-rate-not-valid-at-date",
                &format!(
                    "Taux de TVA hors vigueur au {date} : {rates} %. Choisissez un taux valide à cette date ; pour une date de 2018 à 2023, l’administrateur installe le jeu suisse de codes TVA (Paramètres → Codes TVA → Installer le jeu suisse), qui en pose les taux ; sinon (dont une date d’avant 2018, que le jeu ne couvre pas) il saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne chevauche pas."
                ),
                &args,
            ),
            B::InvoiceDate => t_args(
                "error-vat-rate-not-valid-at-invoice-date",
                &format!(
                    "L’avoir reprend les taux de la facture du {date}. Taux refusés : {rates} % (non en vigueur à cette date, ou désactivés depuis). Pour une date de 2018 à 2023, l’administrateur installe le jeu suisse de codes TVA (Paramètres → Codes TVA → Installer le jeu suisse), qui en pose les taux ; pour une date d’avant 2018 ou un taux jamais défini, il saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne chevauche pas ; un taux désactivé ne se réactive pas depuis l’écran : seule une requête d’Administrateur en session à l’API le rétablit (PUT sur /api/v1/vat-rates/ suivi de l’identifiant du taux, actif à vrai, en renvoyant son libellé, sa fin de validité et sa version actuels)."
                ),
                &args,
            ),
            B::Today => t_args(
                "error-vat-rate-not-valid-today",
                &format!(
                    "Taux de TVA non valable : {rates} % (échu, désactivé ou inconnu de la société). Un article ne peut porter qu’un taux valide aujourd’hui ou plus tard ; choisissez un taux en vigueur."
                ),
                &args,
            ),
        }
    };
    let body = serde_json::json!({
        "error": {
            "code": "VAT_RATE_NOT_VALID_AT_DATE",
            "message": message,
            "details": {
                "date": date.to_string(),
                "rates": ecrits,
                "basis": basis.as_str(),
            },
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Réponse **400 `NUMBER_FORMAT_UNRENDERABLE`** (Story 35-1, #948, D4, D5) : une
/// phrase sur la pièce (facture ou avoir), une sur la cause — qui nomme le
/// format, l'exercice, et dit où corriger —, `details { document, cause }` ; un
/// numéro déjà attribué y est nommé, au message et à `details.number` (115-3a).
///
/// Un littéral de repli par clé, écrit en entier : la garde G9
/// (`textes_coherents.rs`) ne compare que des littéraux.
fn number_format_unrenderable_response(
    document: kesh_db::errors::NumberedDocument,
    cause: kesh_db::errors::NumberFormatCause,
    format: &str,
    fiscal_year_name: &str,
    number: Option<&str>,
) -> Response {
    use kesh_db::errors::{NumberFormatCause as C, NumberedDocument as D};
    let lead = match document {
        D::Invoice => t(
            "error-number-format-unrenderable-invoice",
            "Cette facture ne peut pas être validée : son numéro ne peut pas être produit. Rien n’a été enregistré, aucun numéro n’a été consommé.",
        ),
        D::CreditNote => t(
            "error-number-format-unrenderable-credit-note",
            "Cet avoir ne peut pas être créé : son numéro ne peut pas être produit. Rien n’a été enregistré, aucun numéro n’a été consommé.",
        ),
    };
    let mut args = FluentArgs::new();
    args.set("format", format.to_string());
    args.set("fiscalYear", fiscal_year_name.to_string());
    let numero = number.unwrap_or_default();
    args.set("number", numero.to_string());
    let reason = match cause {
        C::TooLong => t_args(
            "error-number-format-unrenderable-too-long",
            &format!(
                "Le format « {format} » donne, dans « {fiscal_year_name} », un numéro trop long (plus de 64 octets ; une lettre accentuée en compte deux, « – » ou « € » trois, un emoji quatre) : un administrateur doit raccourcir le format dans Administration → Facturation, et le nom de l’exercice s’il reprend {{FY}}."
            ),
            &args,
        ),
        C::BraceInFiscalYearName => t_args(
            "error-number-format-unrenderable-brace",
            &format!(
                "Le nom « {fiscal_year_name} » de l’exercice contient une accolade, que le format « {format} » reprendrait dans le numéro : un administrateur doit renommer l’exercice, ou retirer {{FY}} du format dans Administration → Facturation."
            ),
            &args,
        ),
        // Story 115-3b : le numéro d'une facture peut être pris par une facture émise
        // ailleurs ; celui d'un avoir, non.
        C::Duplicate if document == D::Invoice => t_args(
            "error-number-format-unrenderable-duplicate-invoice",
            &format!(
                "Le numéro « {numero} », que le format « {format} » produit dans « {fiscal_year_name} », est déjà attribué dans la société — dans cet exercice, dans un autre, sous un format précédent, ou sur une facture émise ailleurs : chaque pièce doit avoir un numéro distinct. Un compteur ({{SEQ}}) repart à chaque exercice ; pour distinguer les exercices il faut {{FY}}, ou {{YEAR}} si deux exercices ne commencent jamais la même année. Un administrateur doit le corriger dans Administration → Facturation."
            ),
            &args,
        ),
        C::Duplicate => t_args(
            "error-number-format-unrenderable-duplicate",
            &format!(
                "Le numéro « {numero} », que le format « {format} » produit dans « {fiscal_year_name} », est déjà attribué dans la société — dans cet exercice, dans un autre, ou sous un format précédent : chaque pièce doit avoir un numéro distinct. Un compteur ({{SEQ}}) repart à chaque exercice ; pour distinguer les exercices il faut {{FY}}, ou {{YEAR}} si deux exercices ne commencent jamais la même année. Un administrateur doit le corriger dans Administration → Facturation."
            ),
            &args,
        ),
        C::InvalidFormat => t_args(
            "error-number-format-unrenderable-invalid",
            &format!(
                "Le format « {format} » enregistré n’est pas valide : un administrateur doit le corriger dans Administration → Facturation."
            ),
            &args,
        ),
    };
    let mut details = serde_json::json!({
        "document": document.api_value(),
        "cause": cause.api_value(),
    });
    if let Some(number) = number {
        details["number"] = number.into();
    }
    let body = serde_json::json!({
        "error": {
            "code": "NUMBER_FORMAT_UNRENDERABLE",
            "message": format!("{lead} {reason}"),
            "details": details,
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Réponse **400** d'une facture émise ailleurs dont un montant s'écarte trop du
/// calcul de Kesh (Story 115-3b) : `INVOICE_EXTERNAL_VAT_MISMATCH` ou
/// `INVOICE_EXTERNAL_TOTAL_MISMATCH`, les quatre montants en `details`.
fn invoice_external_mismatch_response(
    c: &kesh_core::accounting::piece_externe::ComparaisonExterne,
) -> Response {
    use kesh_core::accounting::piece_externe::RefusExterne;
    // Deux décimales, ou toutes celles d'un total dont les prix en ont davantage.
    let montant = |d: rust_decimal::Decimal| {
        let d = d.normalize();
        if d.scale() > 2 {
            d.to_string()
        } else {
            kesh_core::types::format_two_decimals(d)
        }
    };
    let (total, total_calcule) = (montant(c.total_original), montant(c.total_calcule));
    let (tva, tva_calculee) = (montant(c.tva_originale), montant(c.tva_calculee));
    let mut args = FluentArgs::new();
    let (code, message) = if c.refus == Some(RefusExterne::Tva) {
        args.set("vat", tva.clone());
        args.set("computed", tva_calculee.clone());
        (
            "INVOICE_EXTERNAL_VAT_MISMATCH",
            t_args(
                "error-invoice-external-vat-mismatch",
                &format!(
                    "La TVA de la facture d’origine, CHF {tva}, s’écarte trop de celle que donnent ses lignes, CHF {tva_calculee}. Vérifiez d’abord vatRounding : per_line si l’original arrondit la TVA à chaque ligne, per_rate s’il l’arrondit une fois par taux. Vérifiez ensuite les taux des lignes."
                ),
                &args,
            ),
        )
    } else {
        args.set("total", total.clone());
        args.set("computed", total_calcule.clone());
        (
            "INVOICE_EXTERNAL_TOTAL_MISMATCH",
            t_args(
                "error-invoice-external-total-mismatch",
                &format!(
                    "Le total de la facture d’origine, CHF {total}, s’écarte de plus de 5 centimes de celui que donnent ses lignes et leur TVA, CHF {total_calcule}. Vérifiez les quantités, les prix et les lignes."
                ),
                &args,
            ),
        )
    };
    let body = serde_json::json!({
        "error": {
            "code": code,
            "message": message,
            "details": {
                "totalInclVat": total,
                "computedTotal": total_calcule,
                "vatTotal": tva,
                "computedVat": tva_calculee,
            },
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Réponse d'un refus de complément des soldes de départ (Story 25-7, AC 5) :
/// statut, code et message **par cause**. Les refus qui portent sur un compte le
/// nomment par son numéro — un identifiant de base ne se comprend pas.
fn opening_complement_refusal_response(
    reason: kesh_db::repositories::opening_complement::OpeningComplementRefusal,
    account_number: Option<&str>,
) -> Response {
    use kesh_db::repositories::opening_complement::OpeningComplementRefusal as R;
    let account = account_number.unwrap_or("?");
    let mut args = FluentArgs::new();
    args.set("account", account.to_string());
    let (status, key, fallback) = match reason {
        R::NoEntries => (
            StatusCode::CONFLICT,
            "error-opening-complement-no-entries",
            "La société n'a encore aucune écriture : saisissez les soldes de départ avec la génération du bilan d'ouverture.".to_string(),
        ),
        R::NoOpenFiscalYear => (
            StatusCode::CONFLICT,
            "error-opening-complement-no-open-fiscal-year",
            "Aucun exercice ouvert ne couvre la date du jour : le complément ne peut pas être daté.".to_string(),
        ),
        R::DateLocked => (
            StatusCode::CONFLICT,
            "error-opening-complement-date-locked",
            "La date du jour tombe dans la période verrouillée : le complément ne peut pas être daté.".to_string(),
        ),
        R::NoRetainedEarnings => (
            StatusCode::CONFLICT,
            "error-opening-complement-no-retained-earnings",
            "Aucun compte en service ne porte le rôle « Bénéfice/perte reporté » : attribuez-le dans le plan comptable, la contrepartie du complément y est portée.".to_string(),
        ),
        R::RetainedEarningsNotPostable => (
            StatusCode::CONFLICT,
            "error-opening-complement-retained-earnings-not-postable",
            "Le compte de bénéfice reporté n'est pas imputable : rendez-le imputable dans le plan comptable.".to_string(),
        ),
        R::AccountInvalid => (
            StatusCode::BAD_REQUEST,
            "error-opening-complement-account-invalid",
            format!("Le compte {account} est inconnu, archivé ou non imputable."),
        ),
        R::RetainedEarningsLine => (
            StatusCode::BAD_REQUEST,
            "error-opening-complement-retained-earnings-line",
            // Passe de textes de la 0.17.6 (#1029) : une phrase vraie sur les deux
            // routes qui la rendent (Soldes de départ, solde d'un compte bancaire).
            format!("Le compte {account} est le compte de bénéfice reporté : Kesh y passe lui-même la contrepartie des soldes d’ouverture, il ne reçoit pas de solde saisi."),
        ),
        R::NotBalanceAccount => (
            StatusCode::BAD_REQUEST,
            "error-opening-complement-not-balance-account",
            format!("Le compte {account} est un compte de résultat : seuls les comptes de bilan se complètent."),
        ),
        R::AccountMoved => (
            StatusCode::CONFLICT,
            "error-opening-complement-account-moved",
            format!("Le compte {account} a déjà des mouvements : corrigez-le dans le journal, en modifiant l'écriture, par une contre-passation ou une écriture de correction."),
        ),
    };
    build_response(status, reason.code(), &t_args(key, &fallback, &args))
}

/// La phrase du refus [`AppError::InvoiceTooManyLinesForPdf`] — dans la langue de
/// l'installation, destinée à l'utilisateur. Seule source de cette phrase : la
/// réponse `400 INVOICE_TOO_MANY_LINES_FOR_PDF` et le `details.message` du lot de
/// rappels (Story 35-2b, #955, C-e350-46) l'appellent tous deux.
///
/// fix-1374 (D11, décision de Guy du 2026-12-12) : une phrase **neutre, sans argument** —
/// elle sert la facture, le rappel et l'avoir, au regel comme à l'envoi ; ni numéro de
/// ligne, ni extrait, ni mention du document. Le diagnostic est dans `details`.
pub(crate) fn message_trop_de_lignes_pdf() -> String {
    t(
        "error-invoice-too-many-lines-for-pdf",
        "Une ligne de ce document est trop longue pour tenir sur une page ; le PDF ne peut pas être produit.",
    )
}

/// La phrase du refus [`AppError::InvoiceLinesDoNotFitPdf`] (Story 49-4a, D3 ; fix-1374, D11),
/// dans la langue de l'installation : la ligne fautive, par son rang et le début de son texte
/// (l'éditeur de facture ne numérote pas ses lignes), ses lignes imprimées et celles d'une
/// page, et ce qui est possible sur un brouillon.
pub(crate) fn message_lignes_hors_page(
    ligne: usize,
    extrait: &str,
    besoin: usize,
    place: usize,
) -> String {
    let fallback = format!(
        "La ligne {ligne} de cette facture (« {extrait} ») ne tient pas sur une page de son PDF : elle demande {besoin} lignes imprimées, une page en offre {place}. Raccourcissez-la, ou répartissez son texte sur plusieurs lignes de commentaire. La facture reste un brouillon."
    );
    let mut args = FluentArgs::new();
    args.set("ligne", ligne as i64);
    args.set("extrait", extrait.to_string());
    args.set("besoin", besoin as i64);
    args.set("place", place as i64);
    t_args("error-invoice-lines-do-not-fit-pdf", &fallback, &args)
}

/// Les `details` des deux refus de la ligne plus haute qu'une page (fix-1374, D11) : clés en
/// anglais, en camelCase, comme le reste des `details` de l'API.
fn details_ligne_hors_page(ligne: usize, besoin: usize, place: usize) -> serde_json::Value {
    serde_json::json!({ "line": ligne, "rowsNeeded": besoin, "rowsAvailable": place })
}

/// La phrase du refus [`AppError::InvoicePdfHeaderOverflow`] — même rôle que
/// [`message_trop_de_lignes_pdf`] : seule source, pour la réponse
/// `400 INVOICE_PDF_HEADER_OVERFLOW` et pour le lot de rappels (Story 35-2b).
pub(crate) fn message_entete_pdf_deborde() -> String {
    t(
        "error-invoice-pdf-header-overflow",
        "L'en-tête du document ne tient pas sur la page. Supprimez une \
         coordonnée — téléphone, e-mail ou site web — dans les Paramètres : \
         les raccourcir ne libère aucune place, chaque coordonnée occupe \
         une ligne entière. Ou réduisez le nombre de lignes de l'adresse \
         du destinataire.",
    )
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::InvalidCredentials => build_response(
                StatusCode::UNAUTHORIZED,
                "INVALID_CREDENTIALS",
                &t("error-invalid-credentials", "Identifiants invalides"),
            ),

            AppError::Unauthenticated(detail) => {
                tracing::warn!("unauth: {detail}");
                build_response(
                    StatusCode::UNAUTHORIZED,
                    "UNAUTHENTICATED",
                    &t("error-unauthenticated", "Non authentifié"),
                )
            }

            AppError::Validation(msg) => {
                build_response(StatusCode::BAD_REQUEST, "VALIDATION_ERROR", &msg)
            }

            // Story 37-3b (AC-2 bis) — conversion entre devises.
            AppError::ValidationAtLine { message, line } => coded_response(
                StatusCode::BAD_REQUEST,
                "VALIDATION_ERROR",
                message,
                match line {
                    Some(line) => serde_json::json!({ "line": line }),
                    None => serde_json::json!({}),
                },
            ),
            AppError::FxConversionTransitUnbalanced { entry1, entry2 } => {
                let mut args = FluentArgs::new();
                args.set("entry1", entry1.clone());
                args.set("entry2", entry2.clone());
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "FX_CONVERSION_TRANSIT_UNBALANCED",
                    t_args(
                        "error-fx-conversion-transit-unbalanced",
                        &format!(
                            "Le compte de conversion ne revient pas à zéro : il doit être débité dans une écriture et crédité du même montant dans l’autre (soldes : {entry1} et {entry2})."
                        ),
                        &args,
                    ),
                    serde_json::json!({ "entry1": entry1, "entry2": entry2 }),
                )
            }
            AppError::ConversionEntry { error, .. } => error.into_response(),
            AppError::AccountGroupStep { error, .. } => error.into_response(),

            // Story 16-2a (#144) — D10. Le sujet désigne **l'article**, jamais
            // le réglage société : réutiliser le formateur de 16-1a ferait lire,
            // à qui édite une fiche produit, un message pointant un autre objet.
            AppError::ProductRevenueAccountInvalid(reason) => {
                let (key, fallback) = match reason {
                    RevenueAccountRejection::UnknownOrCrossCompany => (
                        "product-revenue-account-unknown",
                        "Le compte de produit de cet article est introuvable ou n'appartient pas à cette société.",
                    ),
                    RevenueAccountRejection::Inactive => (
                        "product-revenue-account-inactive",
                        "Le compte de produit de cet article est archivé.",
                    ),
                    RevenueAccountRejection::NotRevenue => (
                        "product-revenue-account-not-revenue",
                        // ⚠️ Le sujet est « le compte DE cet article », pas « le
                        // compte DE PRODUIT de cet article » : la seconde forme
                        // énonce « X n'est pas X ». Les trois autres locales
                        // nomment correctement le sujet depuis l'origine ; le FR
                        // — la langue de service — était le seul à boucler.
                        "Le compte de cet article n'est pas un compte de produit.",
                    ),
                    // D3 exclut délibérément `postable` de la validation de la
                    // fiche article : aucun des quatre sites de construction de
                    // cette variante (`routes/products.rs:318`, `:323`, `:330`,
                    // `:337`) ne produit `NotPostable`. Le bras subsiste pour
                    // l'exhaustivité du `match` — un `unreachable!()` tuerait la
                    // task sans laisser de trace, ce que le garde-fou défensif
                    // du CLAUDE.md proscrit — mais il CRIE et retombe sur un
                    // message générique **déjà traduit ailleurs**.
                    //
                    // ⚠️ Ne PAS y remettre une clé `product-revenue-account-not-postable`
                    // dédiée : ses quatre traductions ont été retirées en passe 1
                    // de revue précisément parce qu'aucun chemin ne les atteint.
                    // Si ce bras s'exécute un jour, c'est qu'un quatrième critère
                    // a été ajouté à `validate_revenue_account` sans son message.
                    RevenueAccountRejection::NotPostable => {
                        tracing::error!(
                            "ProductRevenueAccountInvalid(NotPostable) émis alors que D3 exclut `postable` — un critère a-t-il été ajouté sans son message ?"
                        );
                        (
                            "common-account-invalid",
                            "Compte invalide — non imputable, archivé ou de type inattendu",
                        )
                    }
                };
                let msg = t(key, fallback);
                let body = serde_json::json!({
                    "error": {
                        "code": "PRODUCT_REVENUE_ACCOUNT_INVALID",
                        "message": msg,
                        // `revenue_account_rejection_code` est RÉUTILISÉ, jamais
                        // réécrit : un second `match` sur le même enum
                        // divergerait au premier variant ajouté.
                        "details": { "reason": revenue_account_rejection_code(reason) },
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            // Story 70-1a (#1832, F7) — code de type d'article inconnu.
            AppError::ProductTypeUnknown(code) => {
                tracing::debug!(code = %code, "productType inconnu refusé");
                build_response(
                    StatusCode::BAD_REQUEST,
                    "PRODUCT_TYPE_UNKNOWN",
                    &t("error-product-type-unknown", "Type d’article inconnu."),
                )
            }

            // Story v011-5 — onboarding self-service.
            AppError::SetupRequired => build_response(
                StatusCode::LOCKED,
                "SETUP_REQUIRED",
                &t(
                    "error-setup-required",
                    "Configuration initiale requise. Créer le compte administrateur via /setup.",
                ),
            ),

            AppError::SetupAlreadyComplete => build_response(
                StatusCode::GONE,
                "SETUP_ALREADY_COMPLETE",
                &t(
                    "error-setup-already-complete",
                    "Le compte administrateur a déjà été créé.",
                ),
            ),

            AppError::Forbidden => build_response(
                StatusCode::FORBIDDEN,
                "FORBIDDEN",
                &t("error-forbidden", "Accès interdit"),
            ),

            // Story 14-2 (D7) — 409 avec message déjà localisé (distinct du
            // générique DbError::IllegalStateTransition, log-only).
            AppError::IllegalState(msg) => {
                build_response(StatusCode::CONFLICT, "ILLEGAL_STATE_TRANSITION", &msg)
            }

            // Story 17-2a — clé API en lecture seule (DC3/AC6).
            AppError::ApiKeyReadOnly => build_response(
                StatusCode::FORBIDDEN,
                "API_KEY_READ_ONLY",
                &t(
                    "error-api-key-read-only",
                    "Cette clé API est en lecture seule (scope read). Seules les requêtes GET sont autorisées.",
                ),
            ),

            // Story 17-2a — gestion des clés interdite via PAT (DC6/AC7).
            AppError::ApiKeyManagementForbidden => build_response(
                StatusCode::FORBIDDEN,
                "API_KEY_MANAGEMENT_FORBIDDEN",
                &t(
                    "error-api-key-management-forbidden",
                    "La gestion des clés API n'est pas autorisée via une clé API. Utilisez l'interface web.",
                ),
            ),

            // Story 22-4a — administration interdite via PAT (#167).
            AppError::ApiKeyAdminForbidden => build_response(
                StatusCode::FORBIDDEN,
                "API_KEY_ADMIN_FORBIDDEN",
                &t(
                    "error-api-key-admin-forbidden",
                    "Les routes d'administration ne sont pas accessibles via une clé API, quel que soit le rôle de son créateur. Utilisez l'interface web.",
                ),
            ),

            // Story 27-1 (#632), Story 33-7 — opération fermée aux clés d'API.
            AppError::ApiKeyOperationForbidden => build_response(
                StatusCode::FORBIDDEN,
                "API_KEY_OPERATION_FORBIDDEN",
                &t(
                    "error-api-key-operation-forbidden",
                    "Opération réservée à une session ouverte dans le navigateur ; une clé d'API ne peut pas l'effectuer.",
                ),
            ),

            AppError::CannotDisableSelf => build_response(
                StatusCode::BAD_REQUEST,
                "CANNOT_DISABLE_SELF",
                &t(
                    "error-cannot-disable-self",
                    "Impossible de désactiver son propre compte",
                ),
            ),

            AppError::CannotDisableLastAdmin => build_response(
                StatusCode::BAD_REQUEST,
                "CANNOT_DISABLE_LAST_ADMIN",
                &t(
                    "error-cannot-disable-last-admin",
                    "Impossible de désactiver le dernier administrateur",
                ),
            ),

            AppError::Internal(detail) => {
                tracing::error!("internal: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    &t("error-internal", "Erreur interne"),
                )
            }

            AppError::RateLimited { retry_after } => {
                let mut resp = build_response(
                    StatusCode::TOO_MANY_REQUESTS,
                    "RATE_LIMITED",
                    &t("error-rate-limited", "Trop de tentatives"),
                );
                resp.headers_mut().insert(
                    "Retry-After",
                    axum::http::HeaderValue::from_str(&retry_after.to_string())
                        .unwrap_or_else(|_| axum::http::HeaderValue::from_static("60")),
                );
                resp
            }

            AppError::InvalidRefreshToken(detail) => {
                tracing::warn!("invalid refresh token: {detail}");
                build_response(
                    StatusCode::UNAUTHORIZED,
                    "INVALID_REFRESH_TOKEN",
                    &t("error-invalid-refresh-token", "Session expirée"),
                )
            }

            AppError::OnboardingStepAlreadyCompleted => build_response(
                StatusCode::BAD_REQUEST,
                "ONBOARDING_STEP_ALREADY_COMPLETED",
                &t(
                    "error-onboarding-step-already-completed",
                    "Cette étape de configuration a déjà été complétée",
                ),
            ),

            AppError::OnboardingResetForbidden => build_response(
                StatusCode::FORBIDDEN,
                "ONBOARDING_RESET_FORBIDDEN",
                &t(
                    "error-onboarding-reset-forbidden",
                    "Le reset de l'onboarding n'est pas autorisé sur cette instance.",
                ),
            ),

            AppError::EntryUnbalanced { debit, credit } => {
                // FR21 : le wording exact vient du PRD. La version i18n
                // inclut les placeholders via Fluent ; à défaut, on
                // construit la version française à la volée.
                let fallback = format!(
                    "Écriture déséquilibrée — le total des débits ({debit}) ne correspond pas au total des crédits ({credit})"
                );
                build_response(StatusCode::BAD_REQUEST, "ENTRY_UNBALANCED", &fallback)
            }

            AppError::NoFiscalYear { date } => {
                let fallback = format!(
                    "Aucun exercice n'existe pour la date {date}. Créez un exercice comptable avant de saisir des écritures."
                );
                build_response(StatusCode::BAD_REQUEST, "NO_FISCAL_YEAR", &fallback)
            }

            AppError::FiscalYearClosed { date } => {
                let fallback = format!(
                    "L'exercice pour la date {date} est clôturé — aucune écriture ne peut y être ajoutée ou modifiée (CO art. 957-964)."
                );
                build_response(StatusCode::BAD_REQUEST, "FISCAL_YEAR_CLOSED", &fallback)
            }

            AppError::FiscalYearBeforeClosedYear {
                fiscal_year_id,
                fiscal_year_name,
            } => {
                let fallback = format!(
                    "« {fiscal_year_name} », postérieur, est clôturé (le plus proche), et son bilan reprend tout ce qui le précède : aucun exercice ne peut être créé avant sa date de début tant qu’il l’est. Pour créer celui-ci, un administrateur rouvre d’abord les exercices postérieurs clôturés, en commençant par le plus récent."
                );
                later_fiscal_year_closed_response(
                    "LATER_FISCAL_YEAR_CLOSED",
                    fiscal_year_id,
                    &fiscal_year_name,
                    "error-fiscal-year-create-later-closed",
                    &fallback,
                )
            }

            AppError::FiscalYearBeforeMonoCurrencyYear {
                fiscal_year_id,
                fiscal_year_name,
            } => later_fiscal_year_mono_currency_response(fiscal_year_id, &fiscal_year_name),

            AppError::DateOutsideFiscalYear { date } => {
                let fallback =
                    format!("La date {date} n'est pas dans l'exercice courant de cette écriture.");
                build_response(
                    StatusCode::BAD_REQUEST,
                    "DATE_OUTSIDE_FISCAL_YEAR",
                    &fallback,
                )
            }

            // Story 4.1 : code dédié pour l'unicité IDE par company.
            AppError::IdeAlreadyExists(msg) => {
                build_response(StatusCode::CONFLICT, "IDE_ALREADY_EXISTS", &msg)
            }

            // Story 16-3b : contrainte jumelle de l'IDE → même 409.
            AppError::ClientNumberAlreadyExists(msg) => {
                build_response(StatusCode::CONFLICT, "CLIENT_NUMBER_ALREADY_EXISTS", &msg)
            }

            // Story 20-3b1 — envoi de facture par e-mail.
            AppError::SmtpNotConfigured => build_response(
                StatusCode::PRECONDITION_FAILED,
                "SMTP_NOT_CONFIGURED",
                &t(
                    "error-smtp-not-configured",
                    "L'envoi d'e-mails n'est pas configuré sur cette instance (variables KESH_SMTP_*).",
                ),
            ),
            AppError::ContactEmailMissing => build_response(
                StatusCode::BAD_REQUEST,
                "CONTACT_EMAIL_MISSING",
                &t(
                    "error-contact-email-missing",
                    "Le contact de la facture n'a pas d'adresse e-mail. Renseignez-la sur la fiche contact.",
                ),
            ),
            AppError::InvoiceAlreadyPaid => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVOICE_ALREADY_PAID",
                &t(
                    "error-invoice-already-paid",
                    "La facture est déjà payée — aucun rappel ne peut être enregistré.",
                ),
            ),
            AppError::DunningLevelNotFound => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "DUNNING_LEVEL_NOT_FOUND",
                &t(
                    "error-dunning-level-not-found",
                    "Le niveau de rappel demandé n'existe pas dans la configuration.",
                ),
            ),
            AppError::DunningLevelInUse {
                template_count,
                invoice_count,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "DUNNING_LEVEL_IN_USE",
                        "message": t(
                            "error-dunning-level-in-use",
                            "Ce niveau de rappel ne peut pas être supprimé : un modèle d'e-mail \
                             propre à ce niveau ou à un niveau suivant, ou une facture impayée \
                             déjà rappelée à ce niveau ou à un niveau suivant (le dernier niveau \
                             excepté), en dépend. Supprimer un niveau décale les suivants ; les \
                             modèles et les rappels déjà envoyés ne suivraient pas. Rétablissez \
                             d'abord le modèle par défaut de ce niveau et des suivants, ou \
                             attendez que ces factures soient réglées.",
                        ),
                        "details": {
                            "templateCount": template_count,
                            "invoiceCount": invoice_count,
                        },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::ReminderDateInFuture => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "REMINDER_DATE_IN_FUTURE",
                &t(
                    "error-reminder-date-in-future",
                    "La date d'un rappel ne peut pas être dans le futur.",
                ),
            ),
            // Story 67-1a (D29) — le message nomme le JOUR DE ZURICH du rappel
            // existant, celui que l'historique affiche ; `lastSentAt` reste
            // l'instant stocké.
            AppError::ReminderSentBeforeLast {
                level_number,
                last_sent_at,
            } => {
                let day = kesh_i18n::format_date(&kesh_core::horloge::jour_suisse(
                    last_sent_at.and_utc(),
                ));
                let mut args = FluentArgs::new();
                args.set("level", level_number);
                args.set("date", day.clone());
                let body = serde_json::json!({
                    "error": {
                        "code": "REMINDER_SENT_BEFORE_LAST",
                        "message": t_args(
                            "error-reminder-sent-before-last",
                            &format!(
                                "Un rappel de niveau {level_number} est déjà enregistré au {day} : \
                                 un rappel de ce niveau ne peut pas être daté d'avant."
                            ),
                            &args,
                        ),
                        "details": {
                            "levelNumber": level_number,
                            "lastSentAt": last_sent_at,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::ReminderFeeAmountInvalid { level_fee } => {
                // Les frais d'un niveau sont tenus au centime (`DECIMAL(7,2)`) :
                // `rescale(2)` ne fait que fixer l'échelle, sans arrondi qui compte.
                let fee = {
                    let mut f = level_fee;
                    f.rescale(2);
                    f.to_string()
                };
                let mut args = FluentArgs::new();
                args.set("max", fee.clone());
                let body = serde_json::json!({
                    "error": {
                        "code": "REMINDER_FEE_AMOUNT_INVALID",
                        "message": t_args(
                            "error-reminder-fee-amount-invalid",
                            &format!(
                                "Les frais du rappel doivent être compris entre 0 et {fee} \
                                 (les frais du niveau), au centime."
                            ),
                            &args,
                        ),
                        "details": { "levelFee": fee }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            AppError::InvoiceNotPaused => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVOICE_NOT_PAUSED",
                &t(
                    "error-invoice-not-paused",
                    "Cette facture n'est pas suspendue.",
                ),
            ),
            AppError::DunningPaused => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "DUNNING_PAUSED",
                &t(
                    "error-dunning-paused",
                    "Les rappels sont suspendus pour cette facture.",
                ),
            ),
            AppError::ReminderAmountsChanged => build_response(
                StatusCode::CONFLICT,
                "REMINDER_AMOUNTS_CHANGED",
                &t(
                    "error-reminder-amounts-changed",
                    "Le montant dû a changé depuis l'aperçu (un règlement est arrivé) : rouvrez l'aperçu avant d'envoyer.",
                ),
            ),
            AppError::ReminderNothingDue => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "REMINDER_NOTHING_DUE",
                &t(
                    "error-reminder-nothing-due",
                    "Il ne reste rien à réclamer sur cette facture : aucun rappel à envoyer.",
                ),
            ),
            AppError::LevelAlreadySent => build_response(
                StatusCode::CONFLICT,
                "LEVEL_ALREADY_SENT",
                &t(
                    "error-level-already-sent",
                    "Ce niveau de rappel a déjà été traité (envoi concurrent ou saut de niveau interdit).",
                ),
            ),
            AppError::ReminderSentButInvoiceGone => build_response(
                StatusCode::CONFLICT,
                "REMINDER_SENT_BUT_INVOICE_GONE",
                &t(
                    "error-reminder-sent-but-invoice-gone",
                    "Le rappel a été envoyé mais la facture a disparu avant l'enregistrement.",
                ),
            ),
            AppError::ReminderSentButNotRecorded => build_response(
                StatusCode::CONFLICT,
                "REMINDER_SENT_BUT_NOT_RECORDED",
                &t(
                    "error-reminder-sent-but-not-recorded",
                    "Le rappel a été envoyé mais n'a pas pu être enregistré. \
                     L'envoi est tracé dans le journal d'audit.",
                ),
            ),
            AppError::BatchTooLarge => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "BATCH_TOO_LARGE",
                &t(
                    "error-batch-too-large",
                    "Trop de factures dans le lot (maximum 20).",
                ),
            ),
            AppError::BatchExceedsSendQuota { max } => {
                // #1348 (0.20.0) — `t_args`, non `t` : la valeur du catalogue porte
                // `{ $max }`, qu'un appel sans arguments rendrait sans son nombre.
                let mut args = FluentArgs::new();
                args.set("max", max);
                build_response(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "BATCH_EXCEEDS_SEND_QUOTA",
                    &t_args(
                        "error-batch-exceeds-send-quota",
                        &format!("Le lot dépasse le quota d'envoi ({max} e-mails par fenêtre)."),
                        &args,
                    ),
                )
            }
            AppError::InvoiceEmailEmptyContent => build_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVOICE_EMAIL_EMPTY_CONTENT",
                &t(
                    "error-invoice-email-empty-content",
                    "L'objet et le corps de l'e-mail ne peuvent pas être vides.",
                ),
            ),
            AppError::ContactArchived => build_response(
                StatusCode::BAD_REQUEST,
                "CONTACT_ARCHIVED",
                &t(
                    "error-contact-archived",
                    "Le contact de la facture est archivé. Réactivez-le avant d'envoyer la facture par e-mail.",
                ),
            ),
            AppError::EmailSentInvoiceGone => build_response(
                StatusCode::CONFLICT,
                "EMAIL_SENT_INVOICE_GONE",
                &t(
                    "error-email-sent-invoice-gone",
                    "L'e-mail a bien été envoyé au contact, mais la facture a été supprimée entre-temps — elle n'a pas pu être marquée « envoyée ». Ne renvoyez pas l'e-mail.",
                ),
            ),

            // Story 5.3 — erreurs PDF QR Bill.
            AppError::InvoiceNotValidated => build_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_NOT_VALIDATED",
                &t(
                    "error-invoice-not-validated",
                    "Cette action demande une facture validée : un brouillon se valide d’abord.",
                ),
            ),
            AppError::InvoiceNotPdfReady(msg) => {
                build_response(StatusCode::BAD_REQUEST, "INVOICE_NOT_PDF_READY", &msg)
            }

            // Story 25-6-b (#387) — le PDF figé.
            AppError::InvoiceCancelled => build_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_CANCELLED",
                &t(
                    "error-invoice-cancelled",
                    "La facture est annulée par un avoir : son PDF ne peut pas être produit, et aucun document n'a été figé.",
                ),
            ),
            AppError::InvoicePdfGone { sha256, motif } => {
                build_response(StatusCode::GONE, "INVOICE_PDF_GONE", &motif.message(sha256))
            }
            // Story 115-1 (#1609) — le PDF d'origine.
            AppError::InvoiceOriginalPdfInvalid => build_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_ORIGINAL_PDF_INVALID",
                &t(
                    "error-invoice-original-pdf-invalid",
                    "Ce fichier n’est pas un PDF : choisissez le PDF d’origine de la facture.",
                ),
            ),
            AppError::InvoiceOriginalPdfEmailed => build_response(
                StatusCode::CONFLICT,
                "INVOICE_ORIGINAL_PDF_EMAILED",
                &t(
                    "error-invoice-original-pdf-emailed",
                    "Kesh a déjà envoyé cette facture par e-mail : le PDF envoyé reste celui de la facture. Un autre document se joint à l’écriture de la facture.",
                ),
            ),
            AppError::InvoiceOriginalPdfDifferent => build_response(
                StatusCode::CONFLICT,
                "INVOICE_ORIGINAL_PDF_DIFFERENT",
                &t(
                    "error-invoice-original-pdf-different",
                    "Cette facture a déjà un autre PDF. Pour le remplacer, demandez-le expressément. Un autre document se joint à l’écriture de la facture.",
                ),
            ),
            AppError::InvoiceOriginalPdfMissing => build_response(
                StatusCode::CONFLICT,
                "INVOICE_ORIGINAL_PDF_MISSING",
                &t(
                    "error-invoice-original-pdf-missing",
                    "Cette facture a été émise hors de Kesh : Kesh ne produit pas son PDF. Un comptable ou un administrateur peut lui joindre son PDF d’origine ; s’il a disparu, un administrateur peut aussi le restaurer depuis la sauvegarde.",
                ),
            ),
            // Story 115-3b (#1609) — une facture émise ailleurs.
            AppError::InvoiceExternalNumberInvalid(message) => build_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_EXTERNAL_NUMBER_INVALID",
                &message,
            ),
            AppError::InvoiceExternalNumberTaken { invoice_id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "INVOICE_EXTERNAL_NUMBER_TAKEN",
                        "message": t(
                            "error-invoice-external-number-taken",
                            "Ce numéro est déjà celui d’une autre facture de la société. Rien n’a été enregistré. Pour refaire un brouillon, un administrateur le supprime d’abord.",
                        ),
                        "details": { "invoiceId": invoice_id },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::InvoiceExternalNumberInSequence { number, format } => {
                let mut args = FluentArgs::new();
                args.set("number", number.clone());
                args.set("format", format.clone());
                let message = t_args(
                    "error-invoice-external-number-in-sequence",
                    &format!(
                        "Le numéro « {number} » suit le format de Kesh, « {format} », qui l’attribuerait à une prochaine facture. Donnez un préfixe propre aux factures de l’autre outil, ou faites changer le format par un administrateur dans Administration → Facturation."
                    ),
                    &args,
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "INVOICE_EXTERNAL_NUMBER_IN_SEQUENCE",
                        "message": message,
                        "details": { "number": number, "format": format },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::InvoiceChanged => build_response(
                StatusCode::CONFLICT,
                "INVOICE_CHANGED",
                &t(
                    "error-invoice-changed",
                    "La facture a été modifiée pendant la préparation de son PDF. Réessayez.",
                ),
            ),
            AppError::InvoicePdfPresent => build_response(
                StatusCode::CONFLICT,
                "INVOICE_PDF_PRESENT",
                &t(
                    "error-invoice-pdf-present",
                    "Le PDF émis de cette facture est présent : il n'y a rien à refiger.",
                ),
            ),
            AppError::InvoicePdfNotFrozen => build_response(
                StatusCode::CONFLICT,
                "INVOICE_PDF_NOT_FROZEN",
                &t(
                    "error-invoice-pdf-not-frozen",
                    "Cette facture n'a pas encore de PDF figé : son prochain téléchargement le figera.",
                ),
            ),
            AppError::InvoicePdfIntegrity => build_response(
                StatusCode::CONFLICT,
                "INVOICE_PDF_INTEGRITY",
                &t(
                    "error-invoice-pdf-integrity",
                    "Le fichier du PDF émis a été altéré : son empreinte ne correspond plus. Restaurez-le depuis la sauvegarde, ou écartez-le du répertoire des documents avant de refiger.",
                ),
            ),
            AppError::InvoiceTooManyLinesForPdf {
                ligne,
                besoin,
                place,
            } => coded_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_TOO_MANY_LINES_FOR_PDF",
                message_trop_de_lignes_pdf(),
                details_ligne_hors_page(ligne, besoin, place),
            ),
            AppError::InvoiceLinesDoNotFitPdf {
                ligne,
                extrait,
                besoin,
                place,
            } => coded_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_LINES_DO_NOT_FIT_PDF",
                message_lignes_hors_page(ligne, &extrait, besoin, place),
                details_ligne_hors_page(ligne, besoin, place),
            ),
            AppError::InvoicePdfHeaderOverflow => build_response(
                StatusCode::BAD_REQUEST,
                "INVOICE_PDF_HEADER_OVERFLOW",
                &message_entete_pdf_deborde(),
            ),
            // Story 5.4 — overflow export CSV.
            AppError::ResultTooLarge(msg) => {
                build_response(StatusCode::BAD_REQUEST, "RESULT_TOO_LARGE", &msg)
            }

            AppError::PdfGenerationFailed(detail) => {
                tracing::error!("pdf generation failed: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "PDF_GENERATION_FAILED",
                    &t(
                        "error-pdf-generation-failed",
                        "Échec de la génération du PDF.",
                    ),
                )
            }

            // Story 9-2a + Pass 1 code-review H1 — variant dédié CSV (sinon un
            // échec d'export CSV se présentait côté UI comme un échec PDF).
            AppError::CsvGenerationFailed(detail) => {
                tracing::error!("csv generation failed: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "CSV_GENERATION_FAILED",
                    &t(
                        "error-csv-generation-failed",
                        "Échec de la génération du CSV.",
                    ),
                )
            }

            // Story 9-2b §error-variant + Pass 3 ECH3-C2 — variant dédié export
            // global ZIP. Pattern strictement aligné avec `PdfGenerationFailed`
            // / `CsvGenerationFailed` ground-truth (build_response = 3 args).
            AppError::GlobalExportFailed(detail) => {
                tracing::error!("global export failed: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "GLOBAL_EXPORT_FAILED",
                    &t(
                        "error-global-export-failed",
                        "Échec de la génération de l'export global. Réessayez dans quelques instants.",
                    ),
                )
            }

            // Story 17-3a — export complet d'installation (.keshbackup).
            AppError::AdminFullExportFailed(detail) => {
                tracing::error!("admin full export failed: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ADMIN_FULL_EXPORT_FAILED",
                    &t(
                        "error-admin-full-export-failed",
                        "Échec de la génération de l'export d'installation. Réessayez dans quelques instants.",
                    ),
                )
            }

            // Story 17-3c — import complet d'installation (.keshbackup).
            AppError::AdminFullImportFailed(detail) => {
                // `{:?}` : une erreur de la base cite des valeurs de l'archive.
                tracing::error!("admin full import failed: {detail:?}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ADMIN_FULL_IMPORT_FAILED",
                    &t(
                        "error-admin-full-import-failed",
                        "Échec de l'import de l'installation. L'état précédent a été préservé ; \
                         une sauvegarde de sécurité a été écrite avant l'opération.",
                    ),
                )
            }

            // Story 15-13b (#576) — échec antérieur à la sauvegarde pré-import.
            AppError::AdminPreImportBackupFailed(detail) => {
                tracing::error!("admin pre-import backup failed: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ADMIN_PRE_IMPORT_BACKUP_FAILED",
                    &t(
                        "error-admin-pre-import-backup-failed",
                        "L'import de l'installation a échoué avant ou pendant l'écriture de la \
                         sauvegarde de sécurité : aucune sauvegarde n'a été créée et rien n'a été \
                         supprimé. Vérifiez que le dossier de sauvegarde est inscriptible et que la \
                         base de données est joignable (les journaux du serveur indiquent la cause), \
                         puis réessayez.",
                    ),
                )
            }

            // Story 31-1c (#503) — une autre sauvegarde tient le verrou.
            AppError::BackupInProgress => build_response(
                StatusCode::CONFLICT,
                "BACKUP_IN_PROGRESS",
                &t(
                    "error-backup-in-progress",
                    "Une sauvegarde ou une restauration est déjà en cours. Réessayez dans quelques \
                     instants.",
                ),
            ),

            // Story 37-2 (AC-5) — cours pas encore publiés.
            AppError::RateNotPublished => build_response(
                StatusCode::NOT_FOUND,
                "RATE_NOT_PUBLISHED",
                &t(
                    "error-rate-not-published",
                    "Ces cours ne sont pas encore publiés par l'AFC. Réessayez plus tard.",
                ),
            ),

            // Story 37-2 (AC-5) — source des cours indisponible : 503, le code
            // classé au journal seulement.
            AppError::RateSourceUnavailable(code) => {
                tracing::warn!(code = %code, "source des cours indisponible");
                build_response(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "RATE_SOURCE_UNAVAILABLE",
                    &t(
                        "error-rate-source-unavailable",
                        "La source des cours de change (AFC) ne répond pas ou a rendu une réponse \
                         inutilisable. Réessayez plus tard, ou saisissez le cours.",
                    ),
                )
            }

            // Story 37-2 (AC-5) — cours saisi hors bornes.
            AppError::FxRateInvalid { currency } => {
                let mut args = FluentArgs::new();
                args.set("currency", currency.clone());
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "FX_RATE_INVALID",
                    t_args(
                        "error-fx-rate-invalid",
                        &format!(
                            "Cours {currency} invalide : il doit être strictement positif, \
                             par unité, avec au plus 10 décimales et au plus 1 000 000."
                        ),
                        &args,
                    ),
                    serde_json::json!({ "currency": currency }),
                )
            }

            // Story 37-5 (AC-4) — plus de 100 devises dans `rates`.
            AppError::FxRateTooMany => coded_response(
                StatusCode::BAD_REQUEST,
                "FX_RATE_INVALID",
                t(
                    "error-fx-rate-too-many",
                    "Une réévaluation porte au plus 100 cours de change.",
                ),
                serde_json::json!({ "reason": "tooMany" }),
            ),

            // Story 37-3a (AC-3, AC-6) — refus d'une ligne en devise.
            AppError::FxLine(core) => match fx_line_refusal(&core) {
                Some((status, code, message, details)) => {
                    coded_response(status, code, message, details)
                }
                None => {
                    AppError::Internal(format!("AppError::FxLine porte une erreur non FX : {core}"))
                        .into_response()
                }
            },

            // #1290, #1293 — le CHF en conflit avec un autre champ que le cours.
            AppError::FxChfConflict {
                line,
                cause,
                expected,
                provided,
            } => {
                let (expected, provided) = (chf_text(expected), chf_text(provided));
                let (key, fallback) = match cause {
                    FxChfConflict::DebitCredit => (
                        "error-fx-chf-differs-from-debit-credit",
                        format!(
                            "Ligne {line} : le montant CHF ({expected}) diffère du débit ou du crédit de la ligne ({provided})."
                        ),
                    ),
                    FxChfConflict::NoExactRate => (
                        "error-fx-chf-no-exact-rate",
                        format!(
                            "Ligne {line} : aucun cours à dix décimales ne redonne le montant CHF ({provided}) ; le plus proche donne {expected}. Corrigez le montant CHF, ou saisissez le cours."
                        ),
                    ),
                };
                let (message, details) =
                    fx_amounts_refusal(key, &fallback, line, expected, provided);
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "FX_AMOUNT_MISMATCH",
                    message,
                    details,
                )
            }

            // Story 37-2 (AC-5) — aucun cours journalier retenu : la forme du
            // cours mensuel, plus `date`.
            AppError::RateUnavailableDay { currency, date } => {
                let mut args = FluentArgs::new();
                args.set("currency", currency.clone());
                args.set("date", date.format("%d.%m.%Y").to_string());
                coded_response(
                    StatusCode::NOT_FOUND,
                    "RATE_UNAVAILABLE",
                    t_args(
                        "error-rate-unavailable-day",
                        &format!(
                            "Aucun cours de change {currency} pour le {} : récupérez les cours ou saisissez-en un.",
                            date.format("%d.%m.%Y")
                        ),
                        &args,
                    ),
                    serde_json::json!({
                        "currency": currency,
                        "month": date.format("%Y-%m-01").to_string(),
                        "date": date.format("%Y-%m-%d").to_string(),
                    }),
                )
            }

            // Story 17-4b — échec envoi email SMTP (recovery). Détail loggé,
            // jamais exposé. (17-4c : fire-and-forget, n'atteint pas le client.)
            AppError::SmtpSendFailed(detail) | AppError::SmtpSendTimeout(detail) => {
                tracing::error!("smtp send failed: {detail}");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SMTP_SEND_FAILED",
                    &t(
                        "error-smtp-send-failed",
                        "L'envoi de l'email a échoué. Si le serveur d'envoi a tardé à répondre, le message a pu partir : vérifiez avant de renvoyer.",
                    ),
                )
            }

            // Story 17-4c — token reset invalide/expiré/utilisé (DC4 anti-fuite).
            // Message générique : ne distingue pas les trois cas.
            AppError::InvalidOrExpiredToken => build_response(
                StatusCode::BAD_REQUEST,
                "INVALID_OR_EXPIRED_TOKEN",
                &t(
                    "error-invalid-or-expired-token",
                    "Lien de réinitialisation invalide ou expiré.",
                ),
            ),

            AppError::InvalidBackupStructure(detail) => {
                // `{:?}` : le détail cite des valeurs de l'archive (Story 120-7a).
                tracing::warn!("invalid backup structure: {detail:?}");
                build_response(
                    StatusCode::BAD_REQUEST,
                    "INVALID_BACKUP_STRUCTURE",
                    &t(
                        "error-invalid-backup-structure",
                        "Le fichier de sauvegarde est invalide ou corrompu.",
                    ),
                )
            }

            AppError::ImportClientNumberCollision { report } => {
                tracing::warn!("import refused, client number collisions:\n{report}");
                let body = serde_json::json!({
                    "error": {
                        "code": "IMPORT_CLIENT_NUMBER_COLLISION",
                        "message": t(
                            "error-import-client-number-collision",
                            "Le backup contient des numéros de client en collision. Corrigez les fiches nommées dans le rapport, ré-exportez, puis réessayez.",
                        ),
                        "details": { "report": report }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            AppError::ImportSchemaMismatch {
                table,
                unknown_columns,
                missing_required_columns,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "IMPORT_SCHEMA_MISMATCH",
                        "message": t(
                            "error-import-schema-mismatch",
                            "Le schéma du backup est incompatible avec cette version de Kesh.",
                        ),
                        "details": {
                            "table": table,
                            "unknownColumns": unknown_columns,
                            "missingRequiredColumns": missing_required_columns,
                        }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            AppError::ImportVersionIncompatible {
                source_min_required,
                binary_version,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "IMPORT_VERSION_INCOMPATIBLE",
                        "message": t(
                            "error-import-version-incompatible",
                            "Ce backup requiert une version de Kesh plus récente que celle installée.",
                        ),
                        "details": {
                            "sourceMinRequired": source_min_required,
                            "binaryVersion": binary_version,
                        }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            // --- Story 8-1b — Import bancaire CAMT.053 (T6.4) ---
            AppError::BankImportTooLarge => build_response(
                StatusCode::PAYLOAD_TOO_LARGE,
                "BANK_IMPORT_TOO_LARGE",
                &t(
                    "bank-import-errors-too-large",
                    "Fichier trop volumineux (>10 MiB).",
                ),
            ),

            AppError::BankImportParseFailed { kind, message } => {
                tracing::warn!("bank import parse failed: {kind} — {message}");
                let (code, default) = match kind {
                    "MALFORMED_XML" => (
                        "BANK_IMPORT_MALFORMED_XML",
                        "Fichier XML mal formé ou tronqué.",
                    ),
                    "UNSUPPORTED_VERSION" => (
                        "BANK_IMPORT_UNSUPPORTED_VERSION",
                        "Version CAMT.053 non supportée.",
                    ),
                    "MISSING_FIELD" => (
                        "BANK_IMPORT_MISSING_FIELD",
                        "Champ requis manquant dans le fichier.",
                    ),
                    "INVALID_AMOUNT" => (
                        "BANK_IMPORT_INVALID_AMOUNT",
                        "Montant invalide dans le fichier.",
                    ),
                    "INVALID_DATE" => {
                        ("BANK_IMPORT_INVALID_DATE", "Date invalide dans le fichier.")
                    }
                    _ => ("BANK_IMPORT_PARSE_FAILED", "Fichier CAMT.053 invalide."),
                };
                let key = match code {
                    "BANK_IMPORT_MALFORMED_XML" => "bank-import-errors-malformed-xml",
                    "BANK_IMPORT_UNSUPPORTED_VERSION" => "bank-import-errors-unsupported-version",
                    "BANK_IMPORT_MISSING_FIELD" => "bank-import-errors-missing-field",
                    "BANK_IMPORT_INVALID_AMOUNT" => "bank-import-errors-invalid-amount",
                    "BANK_IMPORT_INVALID_DATE" => "bank-import-errors-invalid-date",
                    _ => "bank-import-errors-parse-failed",
                };
                // Review code Pass 1 M14 : `code` est `&'static str` donc
                // déjà serialisé en string par `serde_json::json!`. Le
                // bloc `if let Some(err_obj) = body.get_mut(...)` qui
                // re-posait la même valeur était du dead code.
                let body = serde_json::json!({
                    "error": {
                        "code": code,
                        "message": t(key, default),
                        "details": { "kind": kind, "message": message }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            AppError::BankImportTooManyLines { max } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_TOO_MANY_LINES",
                        "message": t(
                            "bank-import-errors-too-many-lines",
                            "Ce fichier a trop de lignes : Kesh en lit au plus 20 000 par fichier CAMT.053. Demandez à votre banque des relevés sur une période plus courte.",
                        ),
                        "details": { "max": max }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportBalanceMismatch {
                opening,
                closing,
                sum,
                diff,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_BALANCE_MISMATCH",
                        "message": t(
                            "bank-import-errors-balance-mismatch",
                            "Solde de clôture incohérent.",
                        ),
                        "details": {
                            "opening": opening,
                            "closing": closing,
                            "sum": sum,
                            "diff": diff,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportUnsupportedCurrency(currency) => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_UNSUPPORTED_CURRENCY",
                        "message": t(
                            "bank-import-errors-unsupported-currency",
                            "Devise non supportée. Seul le franc suisse (CHF) est pris en charge dans cette version. Si ce compte est en francs, demandez à la banque un relevé en francs.",
                        ),
                        "details": { "currency": currency }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportNoMatchingStatement { found_ibans } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_NO_MATCHING_STATEMENT",
                        "message": t(
                            "bank-import-errors-no-matching-statement",
                            "Aucun statement ne correspond au compte sélectionné.",
                        ),
                        "details": { "foundIbans": found_ibans }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportCamtNeedsIban { bank_account_id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_CAMT_NEEDS_IBAN",
                        "message": t(
                            "bank-import-errors-camt-needs-iban",
                            "Ce compte n'a pas d'IBAN : un relevé CAMT.053 ne peut pas lui être attribué. Importez un fichier CSV ou saisissez le relevé à la main.",
                        ),
                        "details": { "bankAccountId": bank_account_id }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportLegacyRereadFailed { cause } => {
                // La cause seule : aucun contenu du fichier dans les journaux.
                tracing::warn!(
                    cause,
                    "relevé CAMT.053 refusé : relecture héritée impossible"
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_LEGACY_REREAD_FAILED",
                        "message": t(
                            "bank-import-errors-legacy-reread-failed",
                            "Kesh ne peut pas vérifier que ce relevé ne reprend pas des lignes déjà importées par une version antérieure : il n'a rien enregistré. Demandez à votre banque un nouvel export de ce relevé ; à défaut, vérifiez dans les imports du compte quelles lignes y figurent déjà, et saisissez les autres avec un relevé saisi à la main.",
                        ),
                        "details": { "cause": cause }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportDuplicateFile {
                existing_import_id,
                existing_filename,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_DUPLICATE_FILE",
                        "message": t(
                            "bank-import-errors-duplicate-file",
                            "Ce fichier a déjà été importé.",
                        ),
                        "details": {
                            "existingImportId": existing_import_id,
                            "existingFilename": existing_filename,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            // Story 27-1 — suppression refusée, transactions rapprochées (#632).
            AppError::BankImportHasReconciledTransactions {
                reconciled_count,
                transaction_count,
            } => {
                let mut args = FluentArgs::new();
                args.set("count", reconciled_count);
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_HAS_RECONCILED_TRANSACTIONS",
                        "message": t_args(
                            "bank-import-errors-has-reconciled-transactions",
                            &format!(
                                "{reconciled_count} transaction(s) de cet import sont rapprochées : \
                                 il ne peut pas être supprimé. Avant d'annuler un \
                                 rapprochement, lisez le manuel, « Supprimer un import »."
                            ),
                            &args,
                        ),
                        "details": {
                            "reconciledCount": reconciled_count,
                            "transactionCount": transaction_count,
                        }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            AppError::BankAccountNotFound => build_response(
                StatusCode::NOT_FOUND,
                "BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND",
                &t(
                    "bank-import-errors-bank-account-not-found",
                    "Compte bancaire non trouvé.",
                ),
            ),

            // ----- Story 8-5a-zero — bank_account.journal_account_id link -----
            // F1''' Pass 3 Opus : `missing_account_ids` optionnel pour batch split.
            AppError::AccountNotFound {
                account_id,
                missing_account_ids,
            } => {
                let mut details = serde_json::json!({ "accountId": account_id });
                if let Some(ids) = missing_account_ids {
                    details["missingAccountIds"] = serde_json::json!(ids);
                }
                let body = serde_json::json!({
                    "error": {
                        "code": "ACCOUNT_NOT_FOUND",
                        "message": t(
                            "bank-accounts-errors-account-not-found",
                            "Compte du plan comptable non trouvé.",
                        ),
                        "details": details
                    }
                });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }

            AppError::InvalidAccountType {
                account_id,
                account_type,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "INVALID_ACCOUNT_TYPE",
                        "message": t(
                            "bank-accounts-errors-invalid-account-type",
                            "Type de compte invalide (Actif ou Passif requis).",
                        ),
                        "details": {
                            "accountId": account_id,
                            "accountType": account_type,
                            "allowedTypes": ["Asset", "Liability"],
                        }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            // ----- Story 34-11a2 (#972) — la carte de crédit -----
            AppError::CardNumberNotAllowed { field } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "CARD_NUMBER_NOT_ALLOWED",
                        "message": t(
                            "bank-accounts-errors-card-number-not-allowed",
                            "Ce texte ressemble à un numéro de carte complet : Kesh ne garde que les quatre derniers chiffres. Retirez le numéro.",
                        ),
                        "details": { "field": field }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            AppError::CreditCardLedgerMustBeLiability { account_id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "CREDIT_CARD_LEDGER_MUST_BE_LIABILITY",
                        "message": t(
                            "bank-accounts-errors-credit-card-ledger-must-be-liability",
                            "Une carte de crédit se lie à un compte de passif (sa dette), obligatoirement.",
                        ),
                        "details": {
                            "accountId": account_id,
                            "allowedTypes": ["Liability"],
                        }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            AppError::BankAccountKindImmutable => build_response(
                StatusCode::BAD_REQUEST,
                "BANK_ACCOUNT_KIND_IMMUTABLE",
                &t(
                    "bank-accounts-errors-kind-immutable",
                    "Le type d'un compte ne se change pas : créez un nouveau compte.",
                ),
            ),
            AppError::CreditCardFieldNotAllowed { field } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "CREDIT_CARD_FIELD_NOT_ALLOWED",
                        "message": t(
                            "bank-accounts-errors-credit-card-field-not-allowed",
                            "Une carte de crédit n'a ni IBAN, ni QR-IBAN, et n'est jamais le compte principal.",
                        ),
                        "details": { "field": field }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            AppError::BankAccountFieldNotAllowed { field } => {
                // Story 38-11b — le message suit le champ : les quatre chiffres
                // d'une carte (34-11a2), ou un champ que le compte d'un
                // prestataire n'admet pas (QR-IBAN, principal, lien par `PATCH`).
                let message = match field {
                    "qrIban" | "isPrimary" => t(
                        "bank-accounts-errors-provider-field-not-allowed",
                        "Le compte d'un prestataire de paiement n'a pas de QR-IBAN et n'est jamais le compte principal.",
                    ),
                    "journalAccountId" => t(
                        "bank-accounts-errors-provider-link-by-put",
                        "Le compte du plan d'un compte de prestataire se change par la modification du compte, non par ce lien.",
                    ),
                    _ => t(
                        "bank-accounts-errors-bank-account-field-not-allowed",
                        "Les quatre derniers chiffres ne concernent qu'une carte de crédit.",
                    ),
                };
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_ACCOUNT_FIELD_NOT_ALLOWED",
                        "message": message,
                        "details": { "field": field }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            // ----- Story 38-11b — le compte d'un prestataire -----
            AppError::ProviderLedgerRequired => build_response(
                StatusCode::BAD_REQUEST,
                "PROVIDER_LEDGER_REQUIRED",
                &t(
                    "error-provider-ledger-required",
                    "Le compte d'un prestataire de paiement exige un compte du plan lié : sa devise est celle du solde.",
                ),
            ),
            AppError::ProviderCurrencyDuplicate {
                account,
                currency,
                bank_account_id,
            } => {
                let mut args = FluentArgs::new();
                args.set("account", account.clone());
                args.set("currency", currency.clone());
                let fallback = format!(
                    "Le compte « {account} » a déjà un compte bancaire en {currency} : un seul compte bancaire par devise."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "PROVIDER_CURRENCY_DUPLICATE",
                        "message": t_args("error-provider-currency-duplicate", &fallback, &args),
                        "details": {
                            "account": account,
                            "currency": currency,
                            "bankAccountId": bank_account_id,
                        }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::ProviderFeeAccountInvalid { account_id, reason } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "PROVIDER_FEE_ACCOUNT_INVALID",
                        "message": t(
                            "error-provider-fee-account-invalid",
                            "Le compte de frais doit être un compte de charge actif et imputable, en CHF ou dans la devise du solde.",
                        ),
                        "details": { "accountId": account_id, "reason": reason }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            AppError::ProviderAccountInUse { bank_account_id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "PROVIDER_ACCOUNT_IN_USE",
                        "message": t(
                            "error-provider-account-in-use",
                            "Ce compte porte déjà des transactions : son compte de prestataire et son compte du plan ne se changent plus (le compte de frais, si).",
                        ),
                        "details": { "bankAccountId": bank_account_id }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::OrdinaryAccountInUse { bank_account_id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "PROVIDER_ACCOUNT_IN_USE",
                        "message": t(
                            "error-ordinary-account-in-use",
                            "Ce compte bancaire porte déjà une transaction ou un lot de paiement : il ne peut pas devenir un compte PayPal, Stripe ou Wise. Créez un nouveau compte bancaire pour ce prestataire.",
                        ),
                        "details": { "bankAccountId": bank_account_id }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            // ----- Story tva1-1a — les codes TVA -----
            AppError::VatCodeDuplicate { code } => {
                let mut args = FluentArgs::new();
                args.set("code", code.clone());
                let fallback = format!("Le code TVA « {code} » existe déjà dans la société.");
                let body = serde_json::json!({
                    "error": {
                        "code": "VAT_CODE_DUPLICATE",
                        "message": t_args("error-vat-code-duplicate", &fallback, &args),
                        "details": { "code": code }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::VatCodeInUse { id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "VAT_CODE_IN_USE",
                        "message": t(
                            "error-vat-code-in-use",
                            "Ce code TVA est employé : il ne se supprime pas, et ne change ni de genre, ni de chiffre, ni de catégorie, ni de méthodes, ni d'activité (il se désactive).",
                        ),
                        "details": { "id": id }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            // ----- Story 86-1b — les activités TVA et leurs taux nets -----
            AppError::VatActivityInvalid { field, reason } => {
                let mut args = FluentArgs::new();
                args.set("reason", reason);
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_ACTIVITY_INVALID",
                    t_args(
                        "error-vat-activity-invalid",
                        "L’activité TVA est invalide : le numéro a cinq chiffres (ou T suivi de quatre chiffres, code technique connu de la norme), le libellé est requis et compte au plus 128 caractères.",
                        &args,
                    ),
                    serde_json::json!({ "field": field, "reason": reason }),
                )
            }
            AppError::VatActivityDuplicate { activity_number } => {
                let mut args = FluentArgs::new();
                args.set("number", activity_number.clone());
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_ACTIVITY_DUPLICATE",
                    t_args(
                        "error-vat-activity-duplicate",
                        &format!(
                            "L’activité numéro {activity_number} existe déjà dans la société."
                        ),
                        &args,
                    ),
                    serde_json::json!({ "activityNumber": activity_number }),
                )
            }
            AppError::VatActivityNotFound => coded_response(
                StatusCode::NOT_FOUND,
                "VAT_ACTIVITY_NOT_FOUND",
                t(
                    "error-vat-activity-not-found",
                    "Cette activité TVA n’existe pas.",
                ),
                serde_json::json!({}),
            ),
            AppError::VatActivityInUse { id } => coded_response(
                StatusCode::CONFLICT,
                "VAT_ACTIVITY_IN_USE",
                t(
                    "error-vat-activity-in-use",
                    "Cette activité TVA est employée par un code TVA ou une ligne d’écriture : elle ne se supprime pas et son numéro ne change pas (elle se désactive).",
                ),
                serde_json::json!({ "id": id }),
            ),
            AppError::VatNetRateInvalid { field, reason } => {
                let mut args = FluentArgs::new();
                args.set("reason", reason);
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_NET_RATE_INVALID",
                    t_args(
                        "error-vat-net-rate-invalid",
                        "Le taux net est invalide : méthode net_tax_rate ou flat_rate, taux supérieur à 0 et au plus 100, deux décimales au plus.",
                        &args,
                    ),
                    serde_json::json!({ "field": field, "reason": reason }),
                )
            }
            AppError::VatNetRateTechnicalMismatch {
                activity_number,
                expected_rate,
                rate,
            } => {
                // Forme de 85-9 (C-0-30 révisé) : le nombre seul, au
                // séparateur de la langue du message, le « % » au gabarit ;
                // `details` garde les chaînes décimales de l'API (`"3.00"`).
                let locale = locale_des_messages();
                let attendu = taux_d_un_message(&[expected_rate], locale);
                let recu = taux_d_un_message(&[rate], locale);
                let mut args = FluentArgs::new();
                args.set("number", activity_number.clone());
                args.set("expected", attendu.clone());
                args.set("rate", recu.clone());
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_NET_RATE_TECHNICAL_MISMATCH",
                    t_args(
                        "error-vat-net-rate-technical-mismatch",
                        &format!(
                            "Le code technique {activity_number} porte le taux fixé par la norme, {attendu} %, et non {recu} %."
                        ),
                        &args,
                    ),
                    serde_json::json!({
                        "activityNumber": activity_number,
                        "expectedRate": pourcent_deux_decimales(&expected_rate),
                        "rate": pourcent_deux_decimales(&rate),
                    }),
                )
            }
            // ----- Story 83-1b — le formulaire de décompte -----
            AppError::VatFormUnavailable {
                reason,
                year,
                period,
                method,
            } => {
                let (cle, repli) = message_formulaire_indisponible(reason);
                let mut details = serde_json::json!({
                    "reason": reason.as_str(),
                    "year": year,
                    "period": period,
                });
                if let Some(m) = method {
                    details["method"] = serde_json::json!(m);
                }
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_FORM_UNAVAILABLE",
                    t(cle, repli),
                    details,
                )
            }
            AppError::VatPeriodNotFound {
                year,
                period,
                periodicity,
                count,
            } => coded_response(
                StatusCode::NOT_FOUND,
                "VAT_PERIOD_NOT_FOUND",
                t(
                    "error-vat-period-not-found",
                    "Cette période de TVA n’existe pas pour la périodicité de l’année.",
                ),
                serde_json::json!({
                    "year": year,
                    "period": period,
                    "periodicity": periodicity,
                    "count": count,
                }),
            ),
            // ----- Story 83-5b — le fichier XML du décompte -----
            AppError::VatXmlSubmissionTypeNotServed {
                submission_type,
                year,
            } => {
                let mut details = serde_json::json!({
                    "submissionType": submission_type,
                    "reason": "needs_filed_returns",
                });
                if let Some(y) = year {
                    details["annualReconciliation"] = serde_json::json!(format!(
                        "/api/v1/vat-returns/annual-reconciliation?year={y}"
                    ));
                }
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_XML_SUBMISSION_TYPE_NOT_SERVED",
                    t(
                        "error-vat-xml-submission-type-not-served",
                        "La concordance annuelle (type 3) ne se tire pas du grand livre d’une période : préparez-la depuis la concordance annuelle de l’année, qui compare les décomptes déposés.",
                    ),
                    details,
                )
            }
            AppError::VatAnnualReconciliationNotReady { reason, periods } => {
                let (cle, repli) = match reason {
                    "period_not_filed" => (
                        "error-vat-annual-reconciliation-not-ready-period-not-filed",
                        "La concordance annuelle ne se prépare pas encore : une période de l’année n’a aucun décompte déposé. Déposez d’abord le décompte de chaque période.",
                    ),
                    "period_draft_pending" => (
                        "error-vat-annual-reconciliation-not-ready-period-draft-pending",
                        "La concordance annuelle ne se prépare pas encore : un brouillon de décompte attend dans une période de l’année. Déposez-le ou supprimez-le d’abord.",
                    ),
                    _ => (
                        "error-vat-annual-reconciliation-not-ready-no-difference",
                        "Aucune différence entre les décomptes déposés et le grand livre de l’année : il n’y a rien à déposer.",
                    ),
                };
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_ANNUAL_RECONCILIATION_NOT_READY",
                    t(cle, repli),
                    serde_json::json!({ "reason": reason, "periods": periods }),
                )
            }
            AppError::VatAnnualIrreversible { year } => {
                let mut args = FluentArgs::new();
                args.set("year", year);
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_ANNUAL_IRREVERSIBLE",
                    t_args(
                        "error-vat-annual-irreversible",
                        &format!(
                            "Une concordance annuelle ne se corrige plus : confirmez que vous avez compris (acknowledgeIrreversible) avant d’enregistrer le dépôt de la concordance {year}."
                        ),
                        &args,
                    ),
                    serde_json::json!({ "year": year }),
                )
            }
            AppError::VatReturnLinesNotCounted { lines } => {
                let mut args = FluentArgs::new();
                args.set("count", lines.len());
                let omission =
                    kesh_core::accounting::vat_form::OmissionDuChiffreDAffaires::des_ecarts(
                        lines.iter().map(|l| l.turnover_gap),
                    );
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_RETURN_LINES_NOT_COUNTED",
                    t_args(
                        "error-vat-return-lines-not-counted",
                        &format!(
                            "Ce décompte ne compte pas {} ligne(s) : confirmez-le pour continuer.",
                            lines.len()
                        ),
                        &args,
                    ),
                    serde_json::json!({
                        "turnoverTooLow": omission.turnover_too_low,
                        "turnoverNotReduced": omission.turnover_not_reduced,
                        "lines": lines,
                    }),
                )
            }
            AppError::VatXmlFormNotFileable { warnings } => coded_response(
                StatusCode::CONFLICT,
                "VAT_XML_FORM_NOT_FILEABLE",
                t(
                    "error-vat-xml-form-not-fileable",
                    "Le formulaire laisse des lignes non comptées : corrigez-les (détail à l’écran du décompte) avant de produire le fichier XML.",
                ),
                serde_json::json!({ "warnings": warnings }),
            ),
            AppError::VatXmlRejected { errors, warnings } => coded_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "VAT_XML_REJECTED",
                t(
                    "error-vat-xml-rejected",
                    "Le fichier XML ne peut pas être produit : l’AFC le refuserait pour les raisons listées.",
                ),
                serde_json::json!({ "errors": errors, "warnings": warnings }),
            ),
            // ----- Story 87-3a — la transition convenu ↔ reçu -----
            AppError::VatTransitionNotApplicable { reason } => {
                let (key, fallback) = vat_transition_not_applicable_text(reason);
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_TRANSITION_NOT_APPLICABLE",
                    t(key, fallback),
                    serde_json::json!({ "reason": reason }),
                )
            }
            AppError::VatTransitionNotYetDue { year, entry_date } => coded_response(
                StatusCode::CONFLICT,
                "VAT_TRANSITION_NOT_YET_DUE",
                t(
                    "vat-transitions-not-yet-due",
                    "Les corrections du changement de mode se confirment à partir du 1er janvier de l’année : Kesh les propose dès maintenant, sans les écrire.",
                ),
                serde_json::json!({ "year": year, "entryDate": entry_date }),
            ),
            AppError::VatTransitionAlreadyPosted { year, entries } => coded_response(
                StatusCode::CONFLICT,
                "VAT_TRANSITION_ALREADY_POSTED",
                t(
                    "vat-transitions-already-posted",
                    "Les corrections du changement de mode de cette année sont déjà passées : pour les refaire, contre-passez d’abord leurs écritures.",
                ),
                serde_json::json!({ "year": year, "entries": entries }),
            ),
            AppError::VatTransitionOutOfOrder {
                year,
                blocking_year,
                reason,
                pieces,
            } => {
                let noms = crate::services::transition_tva::noms_des_pieces(&pieces);
                let mut args = FluentArgs::new();
                args.set("year", year.to_string());
                args.set("blockingYear", blocking_year.to_string());
                args.set("pieces", noms.clone());
                let message = if reason == crate::services::transition_tva::BLOCKER_ANTERIEURE {
                    t_args(
                        "vat-transitions-earlier-pending",
                        &format!(
                            "Les corrections du changement de mode de {blocking_year} ne sont pas passées, et elles concernent aussi : {noms}. Confirmez-les d’abord, celles de {year} en dépendent."
                        ),
                        &args,
                    )
                } else {
                    t_args(
                        "vat-transitions-later-posted",
                        &format!(
                            "Les corrections du changement de mode de {blocking_year} sont déjà passées, et elles dépendent de celles de {year} pour : {noms}. Contre-passez d’abord leurs écritures, confirmez {year}, puis confirmez de nouveau {blocking_year}."
                        ),
                        &args,
                    )
                };
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_TRANSITION_OUT_OF_ORDER",
                    message,
                    serde_json::json!({
                        "year": year,
                        "blockingYear": blocking_year,
                        "reason": reason,
                        "pieces": pieces,
                    }),
                )
            }
            AppError::VatTransitionProposalChanged { year } => coded_response(
                StatusCode::CONFLICT,
                "VAT_TRANSITION_PROPOSAL_CHANGED",
                t(
                    "vat-transitions-proposal-changed",
                    "La proposition a changé depuis son affichage (un règlement, une pièce ou un compte a bougé) : relisez-la avant de confirmer.",
                ),
                serde_json::json!({ "year": year }),
            ),
            // ----- Story 84-3a — les décomptes déposés -----
            AppError::VatReturnNotFound { vat_return_id } => coded_response(
                StatusCode::NOT_FOUND,
                "VAT_RETURN_NOT_FOUND",
                t(
                    "error-vat-return-not-found",
                    "Ce décompte de TVA n’existe pas.",
                ),
                serde_json::json!({ "vatReturnId": vat_return_id }),
            ),
            AppError::VatReturnAlreadyFiled {
                existing_id,
                status,
                revision,
            } => coded_response(
                StatusCode::CONFLICT,
                "VAT_RETURN_ALREADY_FILED",
                t(
                    "error-vat-return-already-filed",
                    "Ce décompte de TVA est déjà déposé ; pour le corriger, un administrateur le rouvre.",
                ),
                serde_json::json!({
                    "existingId": existing_id,
                    "status": status,
                    "revision": revision,
                }),
            ),
            AppError::VatReturnDraftExists { existing_id } => coded_response(
                StatusCode::CONFLICT,
                "VAT_RETURN_DRAFT_EXISTS",
                t(
                    "error-vat-return-draft-exists",
                    "Un brouillon de décompte existe déjà pour cette période. Supprimez le brouillon et recréez-le pour reprendre les chiffres du grand livre.",
                ),
                serde_json::json!({ "existingId": existing_id }),
            ),
            AppError::VatReturnPeriodNotEnded { year, period, till } => {
                let date = kesh_i18n::format_date(&till);
                let mut args = FluentArgs::new();
                args.set("year", year);
                args.set("period", period);
                args.set("till", date.clone());
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_RETURN_PERIOD_NOT_ENDED",
                    t_args(
                        "error-vat-return-period-not-ended",
                        &format!(
                            "La période {period} de {year} n’est pas terminée : son décompte se dépose après le {date}."
                        ),
                        &args,
                    ),
                    serde_json::json!({
                        "year": year,
                        "period": period,
                        "till": till.to_string(),
                    }),
                )
            }
            AppError::VatReturnStale(ecarts) => {
                let mut details =
                    serde_json::to_value(&*ecarts).unwrap_or_else(|_| serde_json::json!({}));
                details["acknowledgeable"] = serde_json::json!(ecarts.acknowledgeable());
                let message = if ecarts.acknowledgeable() {
                    t(
                        "error-vat-return-stale",
                        "Vos livres ont changé depuis le brouillon : vérifiez les écarts, puis enregistrez le dépôt avec l’accusé, ou supprimez le brouillon et recréez-le pour reprendre les chiffres du grand livre.",
                    )
                } else {
                    t(
                        "error-vat-return-stale-settings-changed",
                        "Le réglage TVA de l’année a changé depuis le brouillon : rétablissez-le avant de déposer, ou supprimez le brouillon et recréez-le selon le réglage actuel.",
                    )
                };
                coded_response(StatusCode::CONFLICT, "VAT_RETURN_STALE", message, details)
            }
            AppError::VatReturnImmutable { status } => coded_response(
                StatusCode::CONFLICT,
                "VAT_RETURN_IMMUTABLE",
                t(
                    "error-vat-return-immutable",
                    "Un décompte déposé ne se supprime pas ; pour le corriger, un administrateur le rouvre.",
                ),
                serde_json::json!({ "status": status }),
            ),
            // ----- Story 84-6a — les pièces du dépôt -----
            AppError::VatReturnNotFiled {
                vat_return_id,
                status,
                route,
            } => coded_response(
                StatusCode::CONFLICT,
                "VAT_RETURN_NOT_FILED",
                {
                    let (cle, repli) = route.message(status);
                    t(cle, repli)
                },
                serde_json::json!({ "vatReturnId": vat_return_id, "status": status }),
            ),
            // ----- Story tva4b-1 — l'écriture de décompte -----
            AppError::VatSettlementRefused(r) => coded_response(
                StatusCode::from_u16(r.status()).unwrap_or(StatusCode::CONFLICT),
                r.code(),
                r.message(),
                r.details(),
            ),
            // ----- Story tva4b-3 — la référence RF et le montant à payer -----
            AppError::VatRfReferenceInvalid { reason } => {
                let message = match reason {
                    "format" => t(
                        "error-vat-rf-reference-invalid-format",
                        "La référence RF doit commencer par RF, suivi de deux chiffres de contrôle, puis de lettres ou de chiffres seulement.",
                    ),
                    "length" => t(
                        "error-vat-rf-reference-invalid-length",
                        "La référence RF compte de 5 à 25 caractères, blancs non comptés.",
                    ),
                    "check_digits" => t(
                        "error-vat-rf-reference-invalid-check-digits",
                        "Les chiffres de contrôle d’une référence RF valent de 02 à 98 : vérifiez la référence recopiée.",
                    ),
                    _ => t(
                        "error-vat-rf-reference-invalid-checksum",
                        "La référence RF ne passe pas son contrôle (ISO 11649) : vérifiez-la dans la partie paiement du PDF du portail.",
                    ),
                };
                coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_RF_REFERENCE_INVALID",
                    message,
                    serde_json::json!({ "reason": reason }),
                )
            }
            AppError::VatReturnPaid { payment_entry_id } => coded_response(
                StatusCode::CONFLICT,
                "VAT_RETURN_PAID",
                t(
                    "error-vat-return-paid",
                    "Le paiement de ce décompte est rapproché : sa référence et son montant ne se changent plus. Annulez d’abord le rapprochement du paiement.",
                ),
                serde_json::json!({ "paymentEntryId": payment_entry_id }),
            ),
            // ----- Story 87-5a — les acomptes -----
            AppError::VatInstalmentNotFound { vat_instalment_id } => coded_response(
                StatusCode::NOT_FOUND,
                "VAT_INSTALMENT_NOT_FOUND",
                t(
                    "error-vat-instalment-not-found",
                    "Cet acompte de TVA n’existe pas.",
                ),
                serde_json::json!({ "vatInstalmentId": vat_instalment_id }),
            ),
            AppError::VatInstalmentPaid {
                vat_instalment_id,
                payment_entry_id,
            } => coded_response(
                StatusCode::CONFLICT,
                "VAT_INSTALMENT_PAID",
                t(
                    "error-vat-instalment-paid",
                    "Le paiement de cet acompte est rapproché : il ne se supprime plus, et son échéance, son montant et sa référence ne se changent plus (la note reste modifiable). Annulez d’abord le rapprochement du paiement.",
                ),
                serde_json::json!({
                    "vatInstalmentId": vat_instalment_id,
                    "paymentEntryId": payment_entry_id,
                }),
            ),
            AppError::VatInstalmentSequenceTaken {
                year,
                sequence,
                existing_id,
            } => {
                let mut args = FluentArgs::new();
                args.set("year", year.to_string());
                args.set("sequence", sequence.to_string());
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_INSTALMENT_SEQUENCE_TAKEN",
                    t_args(
                        "error-vat-instalment-sequence-taken",
                        &format!(
                            "L’acompte n° {sequence} de {year} est déjà saisi : modifiez-le, ou supprimez-le avant d’en saisir un autre."
                        ),
                        &args,
                    ),
                    serde_json::json!({
                        "year": year,
                        "sequence": sequence,
                        "existingId": existing_id,
                    }),
                )
            }
            AppError::VatReturnSupersededMissing { vat_return_id } => coded_response(
                StatusCode::CONFLICT,
                "VAT_RETURN_SUPERSEDED_MISSING",
                t(
                    "error-vat-return-superseded-missing",
                    "La version que ce rectificatif remplace est introuvable : Kesh ne peut pas calculer le montant à comparer. Contactez l’administrateur.",
                ),
                serde_json::json!({ "vatReturnId": vat_return_id }),
            ),
            // Story 41-4a (Epic 41) — les pièces jointes à une écriture.
            AppError::JournalEntryDocumentNotFound { document_id } => coded_response(
                StatusCode::NOT_FOUND,
                "JOURNAL_ENTRY_DOCUMENT_NOT_FOUND",
                t(
                    "error-journal-entry-document-not-found",
                    "Cette pièce n’existe pas ou n’existe plus.",
                ),
                serde_json::json!({ "documentId": document_id }),
            ),
            AppError::JournalEntryDocumentGone { document_id } => coded_response(
                StatusCode::GONE,
                "JOURNAL_ENTRY_DOCUMENT_GONE",
                t(
                    "error-journal-entry-document-gone",
                    "Le fichier de cette pièce est absent ou altéré dans le dossier des documents : un comptable ou un administrateur peut joindre de nouveau le même fichier à une écriture ; un administrateur peut aussi le recopier depuis une sauvegarde.",
                ),
                serde_json::json!({ "documentId": document_id }),
            ),
            AppError::JournalEntryDocumentFrozen { motif, cause } => coded_response(
                StatusCode::CONFLICT,
                "JOURNAL_ENTRY_DOCUMENT_FROZEN",
                motif.message(),
                serde_json::json!({ "cause": cause }),
            ),
            AppError::JournalEntryDocumentAlreadyAttached {
                document_id,
                journal_entry_id,
            } => coded_response(
                StatusCode::CONFLICT,
                "JOURNAL_ENTRY_DOCUMENT_ALREADY_ATTACHED",
                t(
                    "error-journal-entry-document-already-attached",
                    "Cette pièce est déjà jointe à une écriture : elle ne peut pas être rattachée à une autre.",
                ),
                serde_json::json!({
                    "documentId": document_id,
                    "journalEntryId": journal_entry_id,
                }),
            ),
            AppError::JournalEntryDocumentLimit { limit } => {
                let fallback = format!(
                    "Cette écriture a déjà {limit} pièces, le maximum : effacez-en une, ou réunissez plusieurs fichiers en un seul."
                );
                let mut args = FluentArgs::new();
                args.set("limit", limit);
                coded_response(
                    StatusCode::CONFLICT,
                    "JOURNAL_ENTRY_DOCUMENT_LIMIT",
                    t_args("error-journal-entry-document-limit", &fallback, &args),
                    serde_json::json!({ "limit": limit }),
                )
            }
            AppError::JournalEntryDocumentTooLarge { max_bytes } => {
                let mib = max_bytes / (1024 * 1024);
                let fallback = format!("Le fichier dépasse la taille maximale de {mib} Mio.");
                let mut args = FluentArgs::new();
                args.set("maxMib", mib);
                coded_response(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "JOURNAL_ENTRY_DOCUMENT_TOO_LARGE",
                    t_args("error-journal-entry-document-too-large", &fallback, &args),
                    serde_json::json!({ "maxBytes": max_bytes }),
                )
            }
            AppError::JournalEntryDocumentInvalid(motif) => coded_response(
                StatusCode::BAD_REQUEST,
                "JOURNAL_ENTRY_DOCUMENT_INVALID",
                motif.message(),
                serde_json::json!({ "field": motif.champ() }),
            ),
            AppError::VatDocumentTooLarge { max_bytes } => {
                // La borne vient de la constante, jamais écrite dans le texte
                // (revue P1, L3) : `{ $maxMib }`.
                let mib = max_bytes / (1024 * 1024);
                let fallback = format!("La pièce dépasse la taille maximale de {mib} Mio.");
                let mut args = FluentArgs::new();
                args.set("maxMib", mib);
                coded_response(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "VAT_DOCUMENT_TOO_LARGE",
                    t_args("error-vat-document-too-large", &fallback, &args),
                    serde_json::json!({ "maxBytes": max_bytes }),
                )
            }
            AppError::VatDocumentInvalidType { kind, detected } => coded_response(
                StatusCode::BAD_REQUEST,
                "VAT_DOCUMENT_INVALID_TYPE",
                t(
                    "error-vat-document-invalid-type",
                    "Le contenu de la pièce ne correspond pas à son genre : le XML envoyé doit être un XML bien formé, le PDF du portail un PDF, une autre pièce un PDF, une image PNG ou JPEG, ou un XML bien formé.",
                ),
                serde_json::json!({ "kind": kind, "detected": detected }),
            ),
            AppError::VatReturnDocumentNotFound {
                vat_return_id,
                document_id,
            } => coded_response(
                StatusCode::NOT_FOUND,
                "VAT_RETURN_DOCUMENT_NOT_FOUND",
                t(
                    "error-vat-return-document-not-found",
                    "Cette pièce n’existe pas pour ce décompte.",
                ),
                serde_json::json!({ "vatReturnId": vat_return_id, "documentId": document_id }),
            ),
            AppError::VatReturnDocumentGone { document_id } => coded_response(
                StatusCode::GONE,
                "VAT_RETURN_DOCUMENT_GONE",
                t(
                    "error-vat-return-document-gone",
                    "Le fichier de cette pièce est absent ou altéré dans le dossier des documents : un administrateur peut le recopier depuis une sauvegarde.",
                ),
                serde_json::json!({ "documentId": document_id }),
            ),
            AppError::VatReturnNotCorrectable {
                reason,
                status,
                kind,
                revision,
                annual,
            } => {
                let mut details = serde_json::json!({
                    "reason": reason,
                    "status": status,
                    "kind": kind,
                    "revision": revision,
                });
                // Story 84-7 (AC-10) : la version remplacée a été regelée par la
                // concordance de l'année — le message la nomme, `details` porte
                // son identifiant ; ailleurs, message et `details` inchangés.
                let message = match annual {
                    Some((annual_id, year)) => {
                        details["annualReturnId"] = serde_json::json!(annual_id);
                        let mut args = FluentArgs::new();
                        // En texte : un nombre Fluent porterait le séparateur
                        // des milliers (« 2’025 »).
                        args.set("year", year.to_string());
                        t_args(
                            "error-vat-return-not-correctable-annual",
                            &format!(
                                "La concordance annuelle {year} a déclaré les corrections de cette période et l’a regelée : ce brouillon rectificatif ne se dépose plus. Supprimez-le ; si une correction reste à faire, rouvrez la période."
                            ),
                            &args,
                        )
                    }
                    None => t(
                        "error-vat-return-not-correctable",
                        "La version que ce décompte rectificatif remplace n’est plus rouverte : rouvrez-la de nouveau avant de déposer une correction.",
                    ),
                };
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_RETURN_NOT_CORRECTABLE",
                    message,
                    details,
                )
            }
            // ----- Story 84-4a — la réouverture -----
            AppError::VatReturnNotReopenable {
                reason,
                year,
                period,
                revision,
                derniere_revision,
            } => {
                // `superseded` avec la dernière version connue : le message la
                // nomme (« rouvrez la version N », revue P1, L5).
                let message_nomme = match (reason, derniere_revision) {
                    ("superseded", Some(n)) => {
                        let mut args = FluentArgs::new();
                        args.set("revision", n);
                        Some(t_args(
                            "error-vat-return-not-reopenable-superseded-latest",
                            &format!(
                                "Cette version a été remplacée par un rectificatif : rouvrez la version {n}, la dernière déposée de la période."
                            ),
                            &args,
                        ))
                    }
                    _ => None,
                };
                let (cle, defaut) = match reason {
                    "not_filed" => (
                        "error-vat-return-not-reopenable-not-filed",
                        "Un brouillon ne se rouvre pas : modifiez-le ou supprimez-le.",
                    ),
                    "already_reopened" => (
                        "error-vat-return-not-reopenable-already-reopened",
                        "Ce décompte est déjà rouvert : préparez son décompte rectificatif.",
                    ),
                    "superseded" => (
                        "error-vat-return-not-reopenable-superseded",
                        "Cette version a été remplacée par un rectificatif : rouvrez la dernière version déposée de la période.",
                    ),
                    _ => (
                        "error-vat-return-not-reopenable-annual-not-correctable",
                        "Une concordance annuelle déposée ne se rouvre ni ne se corrige ; corrigez la période concernée par un décompte rectificatif.",
                    ),
                };
                coded_response(
                    StatusCode::CONFLICT,
                    "VAT_RETURN_NOT_REOPENABLE",
                    message_nomme.unwrap_or_else(|| t(cle, defaut)),
                    serde_json::json!({
                        "reason": reason,
                        "year": year,
                        "period": period,
                        "revision": revision,
                    }),
                )
            }
            // ----- Story tva1-4a — la ligne codée -----
            AppError::VatRoleDeferredNotSupported { line } => coded_response(
                StatusCode::BAD_REQUEST,
                "VAT_ROLE_DEFERRED_NOT_SUPPORTED",
                t(
                    "error-vat-role-deferred-not-supported",
                    "Les rôles TVA différés (base_deferred, tax_deferred) sont écrits par Kesh seul, à la validation des pièces d'une année en contre-prestations reçues : employez base ou tax.",
                ),
                serde_json::json!({ "line": line }),
            ),
            // ----- Story 82-1a — l'assistant de TVA -----
            AppError::VatAssistantRefused(r) => {
                let (status, code, message, details) = vat_assistant_refusal(&r);
                coded_response(status, code, message, details)
            }
            // ----- Story tva1-3 — les réglages TVA -----
            AppError::VatSettingsRefused(refus) => {
                use kesh_core::accounting::vat_settings::Refus;
                let (status, details) = match &refus {
                    Refus::PeriodiciteIncompatible {
                        method,
                        periodicity,
                    } => (
                        StatusCode::BAD_REQUEST,
                        serde_json::json!({
                            "method": method.as_str(),
                            "periodicity": periodicity.as_str(),
                        }),
                    ),
                    Refus::TauxForfaitaireRefuse => {
                        (StatusCode::BAD_REQUEST, serde_json::json!({}))
                    }
                    Refus::ChevauchementInscription { autre } => (
                        StatusCode::CONFLICT,
                        serde_json::json!({ "otherRegistrationId": autre }),
                    ),
                    Refus::AnneeDeposee { year } => {
                        (StatusCode::CONFLICT, serde_json::json!({ "year": year }))
                    }
                };
                let texte = refus.to_string();
                let mut lettres = texte.chars();
                let message: String = lettres
                    .next()
                    .map(|p| p.to_uppercase().chain(lettres).collect())
                    .unwrap_or_default();
                let body = serde_json::json!({
                    "error": {
                        "code": refus.code(),
                        "message": format!("{message}."),
                        "details": details,
                    }
                });
                (status, Json(body)).into_response()
            }
            AppError::VatSettingsReasonRequired { warnings } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "VAT_SETTINGS_REASON_REQUIRED",
                        "message": "Un motif est exigé : l'enregistrement s'écarte d'une règle \
                                    (exception, art. 80 et 81 al. 2 OTVA).",
                        "details": { "warnings": warnings },
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            AppError::ProviderAccountNotFound { account } => {
                let mut args = FluentArgs::new();
                args.set("account", account.clone());
                let fallback = format!(
                    "Aucun compte bancaire n'est le solde du compte « {account} » : créez-en un par devise dans les comptes bancaires."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "PROVIDER_ACCOUNT_NOT_FOUND",
                        "message": t_args("error-provider-account-not-found", &fallback, &args),
                        "details": { "account": account }
                    }
                });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }
            AppError::ProviderCurrencyAccountMissing { currencies } => {
                let list = currencies.join(", ");
                let mut args = FluentArgs::new();
                args.set("currencies", list.clone());
                let fallback = format!(
                    "Le fichier porte des mouvements en {list}, sans compte bancaire de ce compte pour ces devises : créez-les, puis importez de nouveau. Rien n'a été importé."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "PROVIDER_CURRENCY_ACCOUNT_MISSING",
                        "message": t_args("error-provider-currency-account-missing", &fallback, &args),
                        "details": { "currencies": currencies }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::PaypalCsvInvalid { reason, details } => {
                let mut details = details.clone();
                if let serde_json::Value::Object(map) = &mut details {
                    map.insert("reason".into(), serde_json::json!(reason));
                }
                let body = serde_json::json!({
                    "error": {
                        "code": "PAYPAL_CSV_INVALID",
                        "message": t(
                            "error-paypal-csv-invalid",
                            "Ce fichier n'est pas un relevé PayPal « Balance affecting transactions » lisible. Rien n'a été importé.",
                        ),
                        "details": details,
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::WiseCsvInvalid {
                filename,
                reason,
                details,
            } => {
                let mut details = details.clone();
                if let serde_json::Value::Object(map) = &mut details {
                    map.insert("filename".into(), serde_json::json!(filename));
                    map.insert("reason".into(), serde_json::json!(reason));
                }
                let mut args = FluentArgs::new();
                args.set("filename", filename.clone());
                let fallback = format!(
                    "Le fichier « {filename} » n'est pas un relevé CSV de Wise lisible. Rien n'a été importé."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "WISE_CSV_INVALID",
                        "message": t_args("error-wise-csv-invalid", &fallback, &args),
                        "details": details,
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::WiseZipInvalid {
                filename,
                reason,
                entry,
                extra,
            } => {
                let mut details = serde_json::json!({ "filename": filename, "reason": reason });
                if let serde_json::Value::Object(map) = &mut details {
                    if let Some(entry) = entry {
                        map.insert("entry".into(), serde_json::json!(entry));
                    }
                    if let serde_json::Value::Object(more) = extra {
                        map.extend(more.clone());
                    }
                }
                let mut args = FluentArgs::new();
                args.set("filename", filename.clone());
                let message = if reason == "NO_CSV" {
                    t_args(
                        "error-wise-zip-no-csv",
                        &format!(
                            "L'archive « {filename} » ne contient aucun relevé CSV : exportez de Wise le relevé au format CSV. Rien n'a été importé."
                        ),
                        &args,
                    )
                } else {
                    t_args(
                        "error-wise-zip-invalid",
                        &format!(
                            "L'archive « {filename} » n'est pas un zip de relevés Wise que Kesh peut lire. Rien n'a été importé."
                        ),
                        &args,
                    )
                };
                let body = serde_json::json!({
                    "error": {
                        "code": "WISE_ZIP_INVALID",
                        "message": message,
                        "details": details,
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::WiseCsvFeesNotSeparated {
                filename,
                archive,
                lines,
                count,
            } => {
                let mut args = FluentArgs::new();
                args.set("filename", filename.clone());
                let fallback = format!(
                    "Le relevé « {filename} » a été exporté sans l'option « Afficher les transactions dont les frais sont indiqués séparément » : ses montants comprennent les frais. Exportez-le de nouveau depuis Wise en cochant cette option. Rien n'a été importé."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "WISE_CSV_FEES_NOT_SEPARATED",
                        "message": t_args("error-wise-csv-fees-not-separated", &fallback, &args),
                        "details": {
                            "filename": filename,
                            "archive": archive,
                            "lines": lines,
                            "count": count,
                        },
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::WiseDuplicateCurrencyFile {
                currency,
                filenames,
            } => {
                let mut args = FluentArgs::new();
                args.set("currency", currency.clone());
                let fallback = format!(
                    "Plusieurs fichiers portent le relevé en {currency} : un seul fichier par devise. Rien n'a été importé."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "WISE_DUPLICATE_CURRENCY_FILE",
                        "message": t_args("error-wise-duplicate-currency-file", &fallback, &args),
                        "details": { "currency": currency, "filenames": filenames },
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::StripeCsvInvalid { reason, details } => {
                let mut details = details.clone();
                if let serde_json::Value::Object(map) = &mut details {
                    map.insert("reason".into(), serde_json::json!(reason));
                }
                let body = serde_json::json!({
                    "error": {
                        "code": "STRIPE_CSV_INVALID",
                        "message": t(
                            "error-stripe-csv-invalid",
                            "Ce fichier n'est pas un rapport Stripe « Itemized payout reconciliation » lisible. Rien n'a été importé.",
                        ),
                        "details": details,
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }
            AppError::StripePayoutAccountInvalid {
                bank_account_id,
                reason,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "STRIPE_PAYOUT_ACCOUNT_INVALID",
                        "message": t(
                            "error-stripe-payout-account-invalid",
                            "Le compte de versement doit être un compte bancaire de la société, ouvert, ni une carte de crédit, ni un compte Stripe ou PayPal, dans la même devise que le solde Stripe.",
                        ),
                        "details": { "bankAccountId": bank_account_id, "reason": reason }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            // ----- Story 38-12a (socle S4) — téléchargement par l'API -----
            AppError::ProviderPeriodInvalid {
                provider,
                reason,
                history_years,
            } => coded_response(
                StatusCode::BAD_REQUEST,
                "PROVIDER_PERIOD_INVALID",
                t(
                    "error-provider-period-invalid",
                    "Période refusée : le début doit précéder la fin, ne pas être dans le futur, et ne pas remonter plus loin que l'historique du prestataire.",
                ),
                serde_json::json!({
                    "provider": provider,
                    "reason": reason,
                    "historyYears": history_years
                }),
            ),
            AppError::ProviderApiNotConfigured { provider, account } => coded_response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "PROVIDER_API_NOT_CONFIGURED",
                t(
                    "error-provider-api-not-configured",
                    "Le téléchargement n'est pas configuré pour ce compte : l'administrateur pose ses identifiants dans l'environnement du serveur. L'import du fichier reste possible.",
                ),
                serde_json::json!({ "provider": provider, "account": account }),
            ),
            AppError::ProviderDownloadRunning {
                provider,
                job_id,
                from,
                to,
            } => coded_response(
                StatusCode::CONFLICT,
                "PROVIDER_DOWNLOAD_RUNNING",
                t(
                    "error-provider-download-running",
                    "Un téléchargement est déjà en cours pour ce compte : attendez qu'il se termine.",
                ),
                serde_json::json!({
                    "provider": provider,
                    "jobId": job_id,
                    "from": from.format("%Y-%m-%d").to_string(),
                    "to": to.format("%Y-%m-%d").to_string(),
                }),
            ),
            AppError::ProviderAuthFailed { provider } => coded_response(
                StatusCode::BAD_GATEWAY,
                "PROVIDER_AUTH_FAILED",
                t(
                    "error-provider-auth-failed",
                    "Le prestataire refuse les identifiants de ce compte : l'administrateur doit les vérifier. Rien n'a été importé.",
                ),
                serde_json::json!({ "provider": provider }),
            ),
            AppError::ProviderPermissionDenied { provider } => coded_response(
                StatusCode::BAD_GATEWAY,
                "PROVIDER_PERMISSION_DENIED",
                t(
                    "error-provider-permission-denied",
                    "L'application du prestataire n'a pas le droit de lire les transactions : l'administrateur doit lui donner cette fonction. Rien n'a été importé.",
                ),
                serde_json::json!({ "provider": provider }),
            ),
            AppError::ProviderRateLimited {
                provider,
                window,
                page,
            } => coded_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "PROVIDER_RATE_LIMITED",
                t(
                    "error-provider-rate-limited",
                    "Le prestataire limite le nombre de demandes : réessayez plus tard. Rien n'a été importé.",
                ),
                serde_json::json!({ "provider": provider, "window": window, "page": page }),
            ),
            AppError::ProviderUnavailable {
                provider,
                window,
                page,
            } => coded_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "PROVIDER_UNAVAILABLE",
                t(
                    "error-provider-unavailable",
                    "Le prestataire ne répond pas : réessayez plus tard. Rien n'a été importé.",
                ),
                serde_json::json!({ "provider": provider, "window": window, "page": page }),
            ),
            AppError::ProviderResponseInvalid { provider, details } => {
                let mut details = details;
                if let serde_json::Value::Object(map) = &mut details {
                    map.insert("provider".into(), serde_json::json!(provider));
                } else {
                    details = serde_json::json!({ "provider": provider });
                }
                coded_response(
                    StatusCode::BAD_GATEWAY,
                    "PROVIDER_RESPONSE_INVALID",
                    t(
                        "error-provider-response-invalid",
                        "La réponse du prestataire n'a pas pu être lue. Rien n'a été importé.",
                    ),
                    details,
                )
            }
            AppError::ProviderApiError {
                provider,
                window,
                page,
            } => coded_response(
                StatusCode::BAD_GATEWAY,
                "PROVIDER_API_ERROR",
                t(
                    "error-provider-api-error",
                    "Le prestataire a refusé la demande. Rien n'a été importé.",
                ),
                serde_json::json!({ "provider": provider, "window": window, "page": page }),
            ),

            // ----- Story 8-2 — bank profiles + CSV import -----
            AppError::BankCsvProfileNotFound { available_profiles } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_NO_PROFILE_MATCH",
                        "message": t(
                            "bank-import-csv-errors-no-profile-match",
                            "Aucun profil bancaire ne matche ce fichier.",
                        ),
                        "details": {
                            "availableProfiles": available_profiles,
                        }
                    }
                });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }

            // Story 27-3 (#626) — empreinte d'aperçu périmée.
            AppError::BankImportPreviewStale => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_IMPORT_PREVIEW_STALE",
                        "message": t(
                            "bank-import-errors-preview-stale",
                            "Le profil, le fichier ou le compte a changé depuis la prévisualisation : recalculez-la avant d'importer.",
                        ),
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            // Story v016-2a (#816) — relevé saisi à la main.
            AppError::BankStatementInvalid {
                line,
                field,
                reason,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_STATEMENT_INVALID",
                        "message": t(
                            "bank-import-manual-errors-invalid",
                            "Le relevé saisi contient une valeur absente ou invalide.",
                        ),
                        "details": { "line": line, "field": field, "reason": reason }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            AppError::BankStatementUnbalanced {
                opening,
                closing,
                computed_closing,
                diff,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_STATEMENT_UNBALANCED",
                        "message": t(
                            "bank-import-manual-errors-unbalanced",
                            "Le solde de départ, augmenté des crédits et diminué des débits, ne donne pas le solde d'arrivée.",
                        ),
                        "details": {
                            "opening": opening,
                            "closing": closing,
                            "computedClosing": computed_closing,
                            "diff": diff,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankStatementDuplicateLines { lines } => {
                let lines: Vec<serde_json::Value> = lines
                    .iter()
                    .map(|(line, existing)| {
                        serde_json::json!({ "line": line, "existingTransactionId": existing })
                    })
                    .collect();
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_STATEMENT_DUPLICATE_LINES",
                        "message": t(
                            "bank-import-manual-errors-duplicate-lines",
                            "Des lignes de ce relevé existent déjà sur ce compte. Corrigez-les, ou confirmez pour les enregistrer quand même.",
                        ),
                        "details": { "lines": lines }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankStatementOpeningBalanceGap {
                expected,
                entered,
                previous_import_id,
                previous_period_to,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_STATEMENT_OPENING_BALANCE_GAP",
                        "message": t(
                            "bank-import-manual-errors-opening-balance-gap",
                            "Le solde de départ diffère du solde d'arrivée du relevé précédent. Vérifiez-le, ou confirmez pour l'enregistrer quand même.",
                        ),
                        "details": {
                            "expected": expected,
                            "entered": entered,
                            "previousImportId": previous_import_id,
                            "previousPeriodTo": previous_period_to,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvUnsupportedEncoding { detected } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_UNSUPPORTED_ENCODING",
                        "message": t(
                            "bank-import-csv-errors-unsupported-encoding",
                            "Encoding du fichier non supporté (UTF-8 ou ISO-8859-1 attendu).",
                        ),
                        "details": { "detected": detected }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvEncodingMismatch { profile, detected } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_ENCODING_MISMATCH",
                        "message": t(
                            "bank-import-csv-errors-encoding-mismatch",
                            "L'encoding détecté diffère du profil. Confirmez via confirmEncodingMismatch=true.",
                        ),
                        "details": {
                            "profileEncoding": profile,
                            "detectedEncoding": detected,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvParsePartialFailure {
                lines,
                total_errors,
                truncated,
                reason,
            } => {
                let mut details = serde_json::json!({
                    "lines": lines,
                    "totalErrors": total_errors,
                    "truncated": truncated,
                });
                if let Some(r) = reason {
                    details["reason"] = serde_json::Value::String(r.to_string());
                }
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_PARTIAL_FAILURE",
                        "message": t(
                            "bank-import-csv-errors-partial-failure",
                            "Certaines lignes du CSV n'ont pas pu être parsées.",
                        ),
                        "details": details
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvProfileValidation(reason) => {
                // Story 71-2b (#1339, revue P1 M1) : le catalogue porte `{ $reason }` — la
                // cause (champ et borne) arrive à l'écran, qui affiche `message` tel quel. Elle
                // reste en français dans les quatre langues (#710).
                let mut args = FluentArgs::new();
                args.set("reason", reason.clone());
                build_response(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "BANK_CSV_PROFILE_INVALID",
                    &t_args(
                        "bank-import-csv-errors-profile-invalid",
                        &format!("Profil bancaire invalide : {reason}"),
                        &args,
                    ),
                )
            }

            AppError::BankCsvProfileDuplicate => build_response(
                StatusCode::CONFLICT,
                "BANK_CSV_PROFILE_DUPLICATE",
                &t(
                    "bank-import-csv-errors-profile-duplicate",
                    "Un profil avec ce nom de banque existe déjà.",
                ),
            ),

            AppError::BankCsvProfileMisconfigured(reason) => {
                // Pass 1 review G2-BH-5 + G2-EH-4 : ne pas exposer la `reason`
                // interne au client (peut contenir byte_offset DB, paths,
                // etc.). Logger côté serveur, retourner un message générique.
                tracing::error!("bank_csv profile misconfigured: {}", reason);
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "BANK_CSV_PROFILE_MISCONFIGURED",
                    &t(
                        "bank-import-csv-errors-profile-misconfigured",
                        "Profil bancaire mal configuré.",
                    ),
                )
            }

            AppError::BankCsvEmptyFile { reason } => {
                // #2372 : le fichier a des opérations, aucune n'est exécutée.
                let message = if reason == "all_rows_set_aside" {
                    t(
                        "bank-import-csv-errors-all-set-aside",
                        "Rien à importer : toutes les opérations du fichier sont annulées, refusées ou en attente.",
                    )
                } else {
                    t(
                        "bank-import-csv-errors-empty-file",
                        "Fichier CSV vide ou aucune ligne de données.",
                    )
                };
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_EMPTY_FILE",
                        "message": message,
                        "details": { "reason": reason }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvAmountSignMismatch {
                lines,
                total_errors,
                truncated,
                whole_debit_column,
            } => {
                let message = if whole_debit_column {
                    t(
                        "bank-import-csv-errors-amount-sign-refused-profile",
                        "Tous les débits lus dans le fichier ont un signe contraire au réglage du profil. Réglez le sens des débits du profil (Administration → Profils bancaires), puis redéposez le fichier.",
                    )
                } else {
                    let mut args = FluentArgs::new();
                    args.set("count", total_errors);
                    t_args(
                        "bank-import-csv-errors-amount-sign-refused-lines",
                        &format!(
                            "{total_errors} ligne(s) portent un montant de signe contraire à leur colonne (une extourne, par exemple) : ce relevé ne peut pas être importé tel quel dans cette version. Les lignes en cause sont listées ci-dessous."
                        ),
                        &args,
                    )
                };
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_AMOUNT_SIGN_MISMATCH",
                        "message": message,
                        "details": {
                            "lines": lines,
                            "totalErrors": total_errors,
                            "truncated": truncated,
                            "wholeDebitColumn": whole_debit_column,
                        }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvHeaderSkipsData { line } => {
                let mut args = FluentArgs::new();
                args.set("line", line);
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_HEADER_SKIPS_DATA",
                        "message": t_args(
                            "bank-import-csv-errors-header-skips-data",
                            &format!(
                                "La ligne {line}, qui devrait être ignorée, porte déjà une date : le nombre de lignes à ignorer du profil est trop grand, une transaction aurait disparu."
                            ),
                            &args,
                        ),
                        "details": { "line": line }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankCsvMixedCurrencies { currencies: list } => {
                // La variable du repli s'appelle comme celle du catalogue
                // (`{ $currencies }`) : la garde G9 compare octet pour octet.
                let currencies = list.join(", ");
                let mut args = FluentArgs::new();
                args.set("currencies", currencies.clone());
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_CSV_MIXED_CURRENCIES",
                        "message": t_args(
                            "bank-import-csv-errors-mixed-currencies",
                            &format!(
                                "Le relevé porte plusieurs devises ({currencies}) : un relevé CSV doit être dans une seule devise. Rien n'a été importé."
                            ),
                            &args,
                        ),
                        "details": { "currencies": list }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::BankImportUnsupportedFormat => build_response(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "BANK_IMPORT_UNSUPPORTED_FORMAT",
                &t(
                    "bank-import-errors-unsupported-format",
                    "Format de fichier non supporté (CAMT.053 XML ou CSV attendus).",
                ),
            ),

            // ----- Story 8-4 — Reconciliation -----
            AppError::ReconciliationAccountLocked {
                bank_account_id,
                timeout_secs,
            } => {
                let msg = t(
                    "reconciliation-errors-account-locked",
                    "Un compte bancaire concerné par cette opération est occupé par un autre traitement. Réessayez dans quelques secondes.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_ACCOUNT_LOCKED",
                        "message": msg,
                        "details": { "bankAccountId": bank_account_id, "retryAfterSeconds": timeout_secs },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            AppError::ReconciliationTransactionAborted => {
                tracing::error!("reconciliation accept: transaction aborted, retries exhausted");
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    &t("error-internal", "Erreur interne"),
                )
            }
            AppError::ReconciliationLockReleaseFailed { bank_account_id } => {
                let msg = t(
                    "reconciliation-errors-lock-release-failed",
                    "Échec interne de libération du verrou. Réessayez.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_LOCK_RELEASE_FAILED",
                        "message": msg,
                        "details": { "bankAccountId": bank_account_id },
                    }
                });
                (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
            }

            // ----- Story v014-1 — CRUD bank_accounts post-onboarding -----
            AppError::BankAccountHasTransactions { transaction_count } => {
                let msg = t(
                    "bank-accounts-errors-has-transactions",
                    "Le compte bancaire contient des transactions — \
                     archivage refusé pour préserver l'audit comptable. \
                     Les imports dont aucune transaction n'est rapprochée peuvent être \
                     supprimés (Quotidien → Importer des relevés). Sinon, pour retirer \
                     le compte de l'usage, clore le compte : il passe en lecture seule \
                     et garde son historique.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_ACCOUNT_HAS_TRANSACTIONS",
                        "message": msg,
                        "details": {
                            "transactionCount": transaction_count,
                        },
                    }
                });
                (StatusCode::PRECONDITION_FAILED, Json(body)).into_response()
            }

            AppError::BankAccountCannotArchivePrimary => {
                let msg = t(
                    "bank-accounts-errors-cannot-archive-primary",
                    "Le compte principal ne peut pas être archivé tant qu'un \
                     autre compte ni archivé ni clos existe. Définissez d'abord un autre \
                     compte comme principal, puis archivez celui-ci.",
                );
                build_response(
                    StatusCode::PRECONDITION_FAILED,
                    "BANK_ACCOUNT_CANNOT_ARCHIVE_PRIMARY",
                    &msg,
                )
            }

            // ----- Story 28-4a (#642) — le compte bancaire clos -----
            // ⛔ Le pré-vol (ce bras) et le dépôt (`DbError::BankAccountClosed`,
            // dans `AppError::Database`) rendent par la MÊME fonction.
            AppError::BankAccountClosed { bank_account_id } => {
                bank_account_closed_response(bank_account_id)
            }

            AppError::BankAccountNotClosed => build_response(
                StatusCode::CONFLICT,
                "BANK_ACCOUNT_NOT_CLOSED",
                &t(
                    "bank-accounts-errors-not-closed",
                    "Ce compte bancaire n'est pas clos.",
                ),
            ),

            AppError::BankAccountCannotClosePrimary => build_response(
                StatusCode::PRECONDITION_FAILED,
                "BANK_ACCOUNT_CANNOT_CLOSE_PRIMARY",
                &t(
                    "bank-accounts-errors-cannot-close-primary",
                    "Le compte principal ne peut pas être clos : désignez d'abord \
                     un autre compte comme principal (c'est lui que porte la QR-facture).",
                ),
            ),

            AppError::BankAccountHasPendingTransactions { pending_count } => {
                let msg = t(
                    "bank-accounts-errors-has-pending-transactions",
                    // Story v016-2a (#816) : « importées » → « de relevés, importés
                    // ou saisis » — un relevé saisi à la main porte aussi des
                    // transactions, et se supprime par la même route.
                    "Ce compte porte des transactions de relevés, importés ou saisis, \
                     qui ne sont pas rapprochées. Rapprochez-les, ou supprimez le relevé \
                     s'il ne contient aucune transaction rapprochée, avant de clore le compte.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_ACCOUNT_HAS_PENDING_TRANSACTIONS",
                        "message": msg,
                        "details": { "pendingCount": pending_count },
                    }
                });
                (StatusCode::PRECONDITION_FAILED, Json(body)).into_response()
            }

            AppError::BankAccountHasOpenPaymentBatches { batch_count } => {
                let msg = t(
                    "bank-accounts-errors-has-open-payment-batches",
                    "Un lot de paiement généré sur ce compte n'est ni confirmé ni \
                     annulé. Confirmez-le, ou annulez-le s'il n'a pas été téléchargé (sinon, \
                     un administrateur libère ses factures ou l'annule), avant de clore le compte.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_ACCOUNT_HAS_OPEN_PAYMENT_BATCHES",
                        "message": msg,
                        "details": { "batchCount": batch_count },
                    }
                });
                (StatusCode::PRECONDITION_FAILED, Json(body)).into_response()
            }

            AppError::OnboardingNotComplete => {
                let msg = t(
                    "bank-accounts-errors-onboarding-not-complete",
                    "L'onboarding doit être terminé (étape 7 complétée) avant de \
                     pouvoir gérer les comptes bancaires.",
                );
                build_response(
                    StatusCode::PRECONDITION_FAILED,
                    "ONBOARDING_NOT_COMPLETE",
                    &msg,
                )
            }

            // ----- Story 8-5a-base — réconciliation manuelle FR45 -----
            AppError::BankAccountNotConfigured { bank_account_id } => {
                let msg = t(
                    "reconciliation-manual-bank-account-not-configured",
                    "Le compte bancaire n'est pas configuré. Configurer le compte \
                     comptable lié dans /bank-accounts.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "BANK_ACCOUNT_NOT_CONFIGURED",
                        "message": msg,
                        "details": {
                            "bankAccountId": bank_account_id,
                            "hint": "Configurer le compte comptable lié via /bank-accounts",
                        },
                    }
                });
                (StatusCode::PRECONDITION_FAILED, Json(body)).into_response()
            }

            AppError::ReconciliationFiscalYearClosed { entry_date } => {
                let msg = t(
                    "reconciliation-errors-fiscal-year-closed",
                    "Réconciliation impossible : l'exercice comptable n'est pas \
                     ouvert pour cette date.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_FISCAL_YEAR_CLOSED",
                        "message": msg,
                        "details": { "entryDate": entry_date.to_string() },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            AppError::ReconciliationTransactionNotPending {
                bank_transaction_id,
            } => {
                let msg = t(
                    "reconciliation-errors-transaction-not-pending",
                    "Transaction bancaire introuvable ou déjà réconciliée.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_TRANSACTION_NOT_PENDING",
                        "message": msg,
                        "details": { "bankTransactionId": bank_transaction_id },
                    }
                });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }

            // Story 28-5a (#526) — annulation d'un rejet sur une transaction
            // non rejetée. Repli égal mot pour mot au catalogue fr-CH (G9).
            AppError::ReconciliationTransactionNotRejected {
                bank_transaction_id,
            } => {
                let msg = t(
                    "reconciliation-errors-transaction-not-rejected",
                    "Cette transaction n'est pas rejetée : son rejet a peut-être déjà été annulé, ou elle a été rapprochée.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_TRANSACTION_NOT_REJECTED",
                        "message": msg,
                        "details": { "bankTransactionId": bank_transaction_id },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            // Story 29-8 (#670) — rattachement refusé par la règle. Repli égal
            // mot pour mot au catalogue fr-CH (G9).
            AppError::ReconciliationSettlementNotLinkable {
                bank_transaction_id,
                settlement_id,
            } => {
                let msg = t(
                    "reconciliation-errors-settlement-not-linkable",
                    "Ce règlement ne peut pas être rattaché à cette transaction : la transaction n'est pas un crédit en CHF, ou le règlement n'est pas un virement sur ce compte bancaire (un règlement par espèces ou autre compte, ou un solde, ne l'est pas), son montant ne correspond pas, il est déjà rapproché, ou il a été passé sur un ancien compte du grand livre.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_SETTLEMENT_NOT_LINKABLE",
                        "message": msg,
                        "details": {
                            "bankTransactionId": bank_transaction_id,
                            "settlementId": settlement_id,
                        },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            // Story v017-3a (#671) — rattachement à une écriture refusé par la
            // règle. Repli égal mot pour mot au catalogue fr-CH (G9).
            AppError::ReconciliationEntryNotLinkable {
                bank_transaction_id,
                journal_entry_id,
            } => {
                let msg = t(
                    "reconciliation-errors-entry-not-linkable",
                    "Cette écriture ne peut pas être rattachée à cette transaction : la transaction n'est pas en CHF ou son montant est nul, ou le mouvement de l'écriture sur le compte de la banque n'égale pas le montant de la transaction, ou elle est déjà rapprochée, contre-passée, ou c'est un règlement de facture client à rattacher comme tel.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_ENTRY_NOT_LINKABLE",
                        "message": msg,
                        "details": {
                            "bankTransactionId": bank_transaction_id,
                            "journalEntryId": journal_entry_id,
                        },
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            // Story 8-5a-bis FR48 — split imbalance → 400 avec body Decimal stringifié.
            // P5 Pass 1 code-review (BH-M4+ECH-07+AA-F3) — `Decimal::rescale(2)`
            // force scale 2 ("10500" → "10500.00") cohérent total_amount audit log.
            // round_dp(2) ne padd pas les zéros trailing si scale d'entrée < 2.
            AppError::ReconciliationSplitImbalance {
                expected,
                actual,
                difference,
            } => {
                let msg = t(
                    "reconciliation-split-error-imbalance",
                    "L'éclatement n'équilibre pas le montant de la transaction.",
                );
                let mut expected_s = expected;
                let mut actual_s = actual;
                let mut difference_s = difference;
                expected_s.rescale(2);
                actual_s.rescale(2);
                difference_s.rescale(2);
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_SPLIT_IMBALANCE",
                        "message": msg,
                        "details": {
                            "expected": expected_s.to_string(),
                            "actual": actual_s.to_string(),
                            "difference": difference_s.to_string(),
                        }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            // M6 Pass 1 code review : variants `ReconciliationAlreadyReconciled` et
            // `ReconciliationInvoiceNotEligible` supprimés (jamais émis comme
            // `AppError` global, représentés en `FailedProposal` per-proposal).

            // Story 8-5b — rules engine FR47 (4 variants).
            AppError::ReconciliationRuleNotFound { rule_id } => {
                let msg = t(
                    "reconciliation-rules-error-not-found",
                    "Règle de réconciliation introuvable.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_RULE_NOT_FOUND",
                        "message": msg,
                        "details": { "ruleId": rule_id },
                    }
                });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }
            AppError::ReconciliationRuleDuplicate {
                match_type,
                match_value,
            } => {
                let msg = t(
                    "reconciliation-rules-error-duplicate",
                    "Une règle active existe déjà pour cette combinaison type/valeur.",
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "RECONCILIATION_RULE_DUPLICATE",
                        "message": msg,
                        "details": {
                            "matchType": match_type,
                            "matchValue": match_value,
                        }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }
            // Pass 4 LOW#6 : ces 2 variants existent pour complétude du
            // From<ReconciliationError>; jamais émis comme HTTP global
            // (accept_one_rule retourne FailedProposal per-proposal).
            // Fallback défensif : 500 si jamais reached.
            AppError::ReconciliationRuleMismatch { rule_id } => {
                tracing::error!(
                    "ReconciliationRuleMismatch reached as HTTP global (rule_id={rule_id}) — \
                     should have been per-proposal FailedProposal"
                );
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "RECONCILIATION_RULE_MISMATCH",
                    "Variant Rule jamais émis comme erreur globale (bug interne)",
                )
            }
            AppError::ReconciliationRuleNoLongerMatches { rule_id } => {
                tracing::error!(
                    "ReconciliationRuleNoLongerMatches reached as HTTP global (rule_id={rule_id}) — \
                     should have been per-proposal FailedProposal"
                );
                build_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "RECONCILIATION_RULE_NO_LONGER_MATCHES",
                    "Variant Rule jamais émis comme erreur globale (bug interne)",
                )
            }

            // --- Story 9-1 : Rapports comptables ---
            AppError::ReportFiscalYearNotFound { fiscal_year_id } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "FISCAL_YEAR_NOT_FOUND",
                        "message": "Exercice comptable introuvable pour cette company.",
                        "details": { "fiscalYearId": fiscal_year_id },
                    }
                });
                (StatusCode::NOT_FOUND, Json(body)).into_response()
            }

            // Pass 3 BH3-03 : variant ad-hoc JSON divergent (ErrorBody standard n'a pas
            // de champ `details`). L69 dette refactor v0.2.
            AppError::ReportPeriodOutOfFiscalYear {
                fy_start,
                fy_end,
                requested_start,
                requested_end,
            } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "REPORT_PERIOD_OUT_OF_FISCAL_YEAR",
                        "message": "La période sélectionnée dépasse les bornes de l'exercice.",
                        "details": {
                            "fyStart": fy_start.format("%Y-%m-%d").to_string(),
                            "fyEnd": fy_end.format("%Y-%m-%d").to_string(),
                            "requestedStart": requested_start.format("%Y-%m-%d").to_string(),
                            "requestedEnd": requested_end.format("%Y-%m-%d").to_string(),
                        },
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            // Sous-match exhaustif sur DbError : pas de `_ =>` catch-all,
            // l'ajout futur d'une variante kesh-db casse la compilation
            // ici (propriété désirée).
            // --- Story 12-5c — import répertoire de factures (#194) ---
            AppError::InboxImportAlreadyRunning => build_response(
                StatusCode::CONFLICT,
                "INBOX_IMPORT_ALREADY_RUNNING",
                &t(
                    "error-inbox-import-already-running",
                    "Un import du répertoire est déjà en cours. Réessayez dans quelques instants.",
                ),
            ),

            AppError::ImportNotPendingCompletion { current_status } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "IMPORT_NOT_PENDING_COMPLETION",
                        "message": t(
                            "error-import-not-pending-completion",
                            "Cette facture importée n'est plus en attente de complétion.",
                        ),
                        "details": { "currentStatus": current_status }
                    }
                });
                (StatusCode::CONFLICT, Json(body)).into_response()
            }

            AppError::ImportCompletionRejected {
                error_code,
                message,
                details,
            } => {
                let mut error = serde_json::json!({
                    "code": error_code,
                    "message": message,
                });
                if let Some(d) = details {
                    error["details"] = d;
                }
                (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": error })),
                )
                    .into_response()
            }

            AppError::InvalidPaymentDetails { field, reason } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "INVALID_PAYMENT_DETAILS",
                        "message": t(
                            "error-invalid-payment-details",
                            "Coordonnées de paiement invalides.",
                        ),
                        "details": { "field": field, "reason": reason }
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            AppError::QrFieldsFromDocument => build_response(
                StatusCode::BAD_REQUEST,
                "QR_FIELDS_FROM_DOCUMENT",
                &t(
                    "error-qr-fields-from-document",
                    "Les coordonnées de paiement viennent du QR-code du document : elles ne se saisissent pas.",
                ),
            ),

            AppError::SupplierInvoiceDueBeforeInvoiceDate {
                invoice_date,
                due_date,
            } => {
                let mut args = FluentArgs::new();
                args.set("dueDate", due_date.to_string());
                args.set("invoiceDate", invoice_date.to_string());
                let fallback = format!(
                    "L'échéance ({due_date}) précède la date de la facture ({invoice_date})."
                );
                let body = serde_json::json!({
                    "error": {
                        "code": "SUPPLIER_INVOICE_DUE_BEFORE_INVOICE_DATE",
                        "message": t_args(
                            "error-supplier-invoice-due-before-invoice-date",
                            &fallback,
                            &args,
                        ),
                        "details": {
                            "invoiceDate": invoice_date.to_string(),
                            "dueDate": due_date.to_string(),
                        },
                    }
                });
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }

            AppError::OpeningComplementInvalid {
                error_code,
                message,
            } => build_response(StatusCode::BAD_REQUEST, error_code, &message),

            AppError::SourceDocumentNotFound => build_response(
                StatusCode::NOT_FOUND,
                "SOURCE_DOCUMENT_NOT_FOUND",
                &t(
                    "error-source-document-not-found",
                    "Cette facture n'a pas de justificatif stocké.",
                ),
            ),

            AppError::ImportedInvoiceNotFound => build_response(
                StatusCode::NOT_FOUND,
                "IMPORTED_INVOICE_NOT_FOUND",
                &t(
                    "error-imported-invoice-not-found",
                    "Cette facture importée est introuvable.",
                ),
            ),

            AppError::SourceDocumentGone => build_response(
                StatusCode::GONE,
                "SOURCE_DOCUMENT_GONE",
                &t(
                    "error-source-document-gone",
                    "Le fichier de ce document manque ou n’est plus celui d’origine : un administrateur peut le recopier depuis une sauvegarde.",
                ),
            ),

            AppError::SourceDocumentAlreadyAttached => build_response(
                StatusCode::CONFLICT,
                "SOURCE_DOCUMENT_ALREADY_ATTACHED",
                &t(
                    "error-source-document-already-attached",
                    "Cette facture a déjà un document. Détachez-le d'abord pour en joindre un autre.",
                ),
            ),

            AppError::EmailTemplateUnknownVariables { unknown_vars } => {
                let body = serde_json::json!({
                    "error": {
                        "code": "EMAIL_TEMPLATE_UNKNOWN_VARIABLES",
                        "message": t(
                            "error-email-template-unknown-variables",
                            "Le template contient des variables inconnues.",
                        ),
                        "details": { "unknownVariables": unknown_vars }
                    }
                });
                (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
            }

            AppError::Lease(error) => lease_error_response(&error),
            AppError::BuildingRule(error) => building_rule_response(error),

            AppError::Database(db_err) => match db_err {
                // Story 80-1a — les refus de la fiche de bail décidés dans la
                // transaction du dépôt : même réponse que `AppError::Lease`.
                DbError::Lease(refusal) => lease_error_response(&LeaseError::Refused(refusal)),
                // Story 80-4a — les refus d'un immeuble ou d'un objet.
                DbError::Building(refusal) => building_refusal_response(refusal),
                DbError::OpeningComplementRefused {
                    reason,
                    account_id,
                    account_number,
                } => {
                    // Le numéro quand le compte est de la société ; sinon
                    // l'identifiant que le client a lui-même envoyé (rien n'est
                    // révélé d'une autre société).
                    let label = account_number.or_else(|| account_id.map(|id| format!("#{id}")));
                    opening_complement_refusal_response(reason, label.as_deref())
                }
                DbError::NotFound => build_response(
                    StatusCode::NOT_FOUND,
                    "NOT_FOUND",
                    &t("error-not-found", "Ressource introuvable"),
                ),
                // Story 28-4a (#642) — le refus d'un chemin de dépôt sur un
                // compte clos ; même rendu que le pré-vol de route.
                DbError::BankAccountClosed { bank_account_id } => {
                    bank_account_closed_response(bank_account_id)
                }
                // Story 34-11a1 (#972, C-e341-18) — **409** : la requête est
                // valide, c'est le compte (sans IBAN) qui ne peut pas débiter un
                // `pain.001`. Rendu à la création du lot comme à sa génération.
                DbError::PaymentBatchAccountHasNoIban { bank_account_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN",
                            "message": t(
                                "payment-batches-errors-account-has-no-iban",
                                "Ce compte n'a pas d'IBAN : il ne peut pas servir de compte débité d'un lot de paiement.",
                            ),
                            "details": { "bankAccountId": bank_account_id }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 101-1 (#1843) — **409** à la création du lot : le compte
                // débité n'a pas d'IBAN suisse ou liechtensteinois, ou a un QR-IBAN.
                DbError::PaymentBatchAccountNotSwiss { bank_account_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_ACCOUNT_NOT_SWISS",
                            "message": t(
                                "payment-batches-errors-account-not-swiss",
                                "Ce compte n'a pas d'IBAN suisse ou liechtensteinois : il ne peut pas servir de compte débité d'un lot de paiement.",
                            ),
                            "details": { "bankAccountId": bank_account_id }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchAccountIsQrIban { bank_account_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN",
                            "message": t(
                                "payment-batches-errors-account-is-qr-iban",
                                "Ce compte a un QR-IBAN : saisissez son IBAN ordinaire pour l'utiliser comme compte débité d'un lot de paiement.",
                            ),
                            "details": { "bankAccountId": bank_account_id }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 89-1 (#1873, #1913) — les refus des lots téléchargés,
                // tous en **409** : la requête est valide, c'est l'état du lot
                // (fichier téléchargé, ligne libérée, lot annulé) qui la refuse.
                DbError::PaymentBatchFileDownloaded {
                    payment_batch_id,
                    downloaded_at,
                    file_state,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_FILE_DOWNLOADED",
                            "message": t(
                                "payment-batches-errors-file-downloaded",
                                "Le fichier de ce lot a été téléchargé : le lot ne s'annule plus par ce geste. Un administrateur peut libérer ses factures ou l'annuler depuis la fiche du lot.",
                            ),
                            "details": {
                                "paymentBatchId": payment_batch_id,
                                "downloadedAt": downloaded_at,
                                "fileState": file_state,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchFileNotDownloaded { payment_batch_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_FILE_NOT_DOWNLOADED",
                            "message": t(
                                "payment-batches-errors-file-not-downloaded",
                                "Le fichier de ce lot n'a jamais été téléchargé : annulez-le par le geste ordinaire.",
                            ),
                            "details": { "paymentBatchId": payment_batch_id }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchCancelled { payment_batch_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_CANCELLED",
                            "message": t(
                                "payment-batches-errors-cancelled",
                                "Ce lot est annulé : son fichier ne se télécharge plus.",
                            ),
                            "details": { "paymentBatchId": payment_batch_id }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchFilePartlyReleased {
                    payment_batch_id,
                    released_count,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_FILE_PARTLY_RELEASED",
                            "message": t(
                                "payment-batches-errors-file-partly-released",
                                "Une ou plusieurs factures de ce lot ont été libérées : le fichier de ce lot ne se télécharge plus. Si vous en gardez une copie, elle contient encore ces factures : ne la déposez pas à votre banque.",
                            ),
                            "details": {
                                "paymentBatchId": payment_batch_id,
                                "releasedCount": released_count,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchCompanyNameTooLong {
                    payment_batch_id,
                    length,
                    max_length,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_COMPANY_NAME_TOO_LONG",
                            "message": t(
                                "payment-batches-errors-company-name-too-long",
                                "Le nom de votre société dépasse 70 caractères, la limite de la banque. Un administrateur doit le raccourcir dans Paramètres → Organisation, puis téléchargez de nouveau.",
                            ),
                            "details": {
                                "paymentBatchId": payment_batch_id,
                                "length": length,
                                "maxLength": max_length,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchCreditorNameTooLong {
                    payment_batch_id,
                    max_length,
                    creditors,
                } => {
                    // « ; » : une raison sociale peut contenir une virgule.
                    let names = creditors
                        .iter()
                        .map(|c| c.contact_name.as_str())
                        .collect::<Vec<_>>()
                        .join(" ; ");
                    let mut args = FluentArgs::new();
                    args.set("names", names.clone());
                    let creditors: Vec<_> = creditors
                        .iter()
                        .map(|c| {
                            serde_json::json!({
                                "contactId": c.contact_id,
                                "contactName": c.contact_name,
                                "length": c.length,
                            })
                        })
                        .collect();
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_CREDITOR_NAME_TOO_LONG",
                            "message": t_args(
                                "payment-batches-errors-creditor-name-too-long",
                                &format!("Le fichier ne peut pas être produit : un nom de fournisseur compte 70 caractères au plus, la limite de la banque. Raccourcissez dans le carnet d'adresses chaque nom cité ici ({names}), puis téléchargez de nouveau."),
                                &args,
                            ),
                            "details": {
                                "paymentBatchId": payment_batch_id,
                                "maxLength": max_length,
                                "creditors": creditors,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::PaymentBatchItemNotReleasable {
                    payment_batch_id,
                    supplier_invoice_id,
                    reason,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PAYMENT_BATCH_ITEM_NOT_RELEASABLE",
                            "message": t(
                                "payment-batches-errors-item-not-releasable",
                                "Cette facture ne peut pas être libérée de ce lot.",
                            ),
                            "details": {
                                "paymentBatchId": payment_batch_id,
                                "supplierInvoiceId": supplier_invoice_id,
                                "reason": reason,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::OptimisticLockConflict => build_response(
                    StatusCode::CONFLICT,
                    "OPTIMISTIC_LOCK_CONFLICT",
                    &t(
                        "error-optimistic-lock",
                        "Conflit de version — la ressource a été modifiée",
                    ),
                ),
                // Story 70-1a (#1832, F4) : la dernière entrée de l'historique des
                // prix d'un article ne se retire pas.
                DbError::ProductPriceLastEntry => build_response(
                    StatusCode::CONFLICT,
                    "PRODUCT_PRICE_LAST_ENTRY",
                    &t(
                        "error-product-price-last-entry",
                        "Ce prix est le seul de l’article : un article garde toujours un prix.",
                    ),
                ),
                // Story 70-1c (#1832, DP18, F3) : **403**, car l'Administrateur a ce
                // geste et le rôle de l'appelant ne l'a pas (critère M6). Le message dit
                // le geste permis.
                DbError::ProductPricePastForbidden => build_response(
                    StatusCode::FORBIDDEN,
                    "PRODUCT_PRICE_PAST_FORBIDDEN",
                    &t(
                        "error-product-price-past-forbidden",
                        "Seul un administrateur connecté (pas une clé d’API) ajoute un prix daté d’une date passée. Vous pouvez ajouter un prix à partir d’aujourd’hui.",
                    ),
                ),
                // Story 70-1c (#1832, DP18, F4) : le `PUT` de l'article ne remplace le
                // prix du jour déjà fixé que pour un administrateur connecté. Le message
                // s'adresse au client d'API (l'écran écrit le sien) : aucun nom de bouton, il
                // renvoie à l'entrée du jour, que remplace la route de la Story 70-1b-4.
                DbError::ProductPriceTodayLocked => build_response(
                    StatusCode::FORBIDDEN,
                    "PRODUCT_PRICE_TODAY_LOCKED",
                    &t(
                        "error-product-price-today-locked",
                        "Un prix est déjà fixé pour aujourd’hui ; rien n’a été enregistré. Remplacez l’entrée datée d’aujourd’hui dans l’historique des prix de l’article, ou ajoutez un prix à une date future.",
                    ),
                ),
                // Story 70-1b-4 (#1832, G1, F3) : **409**, car l'Administrateur subit
                // aussi ce refus (critère M6).
                DbError::ProductPriceNotToday => build_response(
                    StatusCode::CONFLICT,
                    "PRODUCT_PRICE_NOT_TODAY",
                    &t(
                        "error-product-price-not-today",
                        "Seul le prix daté d’aujourd’hui se remplace ; rien n’a été enregistré. Pour changer le prix, ajoutez-en un à une date libre.",
                    ),
                ),
                // Story 33-8 (#486) : le même patron que `AccountHasEntries` ci-dessous,
                // le refus nomme les réglages.
                DbError::AccountDesignatedInSettings { settings } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "ACCOUNT_DESIGNATED_IN_SETTINGS",
                            "message": t(
                                "error-account-designated-in-settings",
                                "Ce compte est désigné dans les paramètres de facturation : confirmez pour l’archiver quand même.",
                            ),
                            "details": { "settings": settings }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 34-11a2 (#972, C-e341-31) — 409 : l'état du compte (son
                // lien à un compte bancaire) s'oppose au retypage ; le refus nomme
                // le compte bancaire.
                DbError::AccountLinkedToBankAccount {
                    bank_account_id,
                    bank_account_name,
                } => {
                    let fallback = format!(
                        "Ce compte est lié au compte bancaire « {bank_account_name} », qui n'admet pas ce type. Changez d'abord le compte lié de « {bank_account_name} »."
                    );
                    let mut args = FluentArgs::new();
                    args.set("name", bank_account_name.clone());
                    let msg = t_args("error-account-linked-to-bank-account", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "ACCOUNT_LINKED_TO_BANK_ACCOUNT",
                            "message": msg,
                            "details": {
                                "bankAccountId": bank_account_id,
                                "bankAccountName": bank_account_name,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 38-11b (AC-3) — 409 : l'état du compte (solde d'un
                // prestataire) s'oppose au geste.
                DbError::BankAccountIsProvider { bank_account_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "BANK_ACCOUNT_IS_PROVIDER",
                            "message": t(
                                "error-bank-account-is-provider",
                                "Ce compte est le solde d'un prestataire de paiement : il ne reçoit ni relevé bancaire ni règlement de facture. Importez son relevé par sa route, et réglez la facture par un compte interne ou une écriture, puis rattachez la transaction.",
                            ),
                            "details": { "bankAccountId": bank_account_id }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 74-2 (#1596) — 409 : la réception d'un versement de
                // prestataire est déjà comptabilisée ; le remède est le
                // rattachement à l'écriture nommée.
                DbError::BankTransactionPostedByProvider {
                    bank_transaction_id,
                    journal_entry_id,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER",
                            "message": t(
                                "error-reconciliation-already-posted-by-provider",
                                REPLI_DEJA_PASSE_PAR_PRESTATAIRE,
                            ),
                            "details": {
                                "bankTransactionId": bank_transaction_id,
                                "journalEntryId": journal_entry_id,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // #2370 — 409 : une écriture semblable existe, que la demande ne
                // nomme pas ; elle se confirme en renvoyant cette liste.
                DbError::BankTransactionPossiblyBooked {
                    bank_transaction_id,
                    journal_entry_ids,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "RECONCILIATION_POSSIBLY_ALREADY_BOOKED",
                            "message": t(
                                "reconciliation-failed-possibly-already-booked",
                                REPLI_PEUT_ETRE_DEJA_COMPTABILISEE,
                            ),
                            "details": {
                                "bankTransactionId": bank_transaction_id,
                                "journalEntryIds": journal_entry_ids,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 34-11a2 (#972, C-e341-41).
                DbError::SettlementAccountIsCreditCard { bank_account_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD",
                            "message": t(
                                "error-settlement-account-is-credit-card",
                                "Un règlement client n'entre pas sur une carte de crédit : choisissez un compte bancaire.",
                            ),
                            "details": { "bankAccountId": bank_account_id }
                        }
                    });
                    (StatusCode::BAD_REQUEST, Json(body)).into_response()
                }
                // Story 25-2-a ([#382], [#274]) — **409 et non 400** : le payload
                // est valide, c'est l'ÉTAT du compte qui s'y oppose. Même lecture
                // que `OptimisticLockConflict` ci-dessus, et symétrique inverse de
                // `ReversalAccountsArchived`, qui reste un 400 parce qu'un compte
                // archivé y est une donnée d'entrée invalide.
                //
                // ⛔ **Le refus NOMME l'ampleur**, sans quoi il ne serait qu'un
                // obstacle à contourner : l'écran doit pouvoir écrire « douze
                // écritures, dont l'exercice 2025 qui est clos » AVANT de demander
                // la confirmation. C'est tout l'écart entre un avertissement
                // bloquant et un refus sec.
                DbError::AccountHasEntries {
                    entry_count,
                    closed_fiscal_years,
                    from_type,
                    to_type,
                } => {
                    let fallback = format!(
                        "Ce compte porte {entry_count} écriture(s) : changer son type reclasserait tout son historique, exercices clos compris."
                    );
                    let mut args = FluentArgs::new();
                    args.set("count", entry_count);
                    let msg = t_args("error-account-has-entries", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "ACCOUNT_HAS_ENTRIES",
                            "message": msg,
                            "details": {
                                "entryCount": entry_count,
                                "closedFiscalYears": closed_fiscal_years,
                                "fromType": from_type,
                                "toType": to_type,
                            }
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::UniqueConstraintViolation(m) => {
                    tracing::warn!("unique violation: {m}");
                    // Course perdue sur un rôle singleton : deux requêtes
                    // concurrentes passent le pré-SELECT du repository, la
                    // seconde heurte la contrainte. Le message MariaDB porte le
                    // nom de la contrainte → on renvoie le code métier plutôt
                    // que « Ressource déjà existante », qui ferait afficher au
                    // formulaire « ce numéro existe déjà ». On ne peut pas
                    // nommer le compte détenteur ici (l'info n'est pas dans
                    // l'erreur), d'où le message sans argument.
                    // Story 24-4a (#380) : deux contre-passations concurrentes
                    // de la MÊME écriture. L'`UNIQUE` porte l'idempotence
                    // structurellement ; il reste à la nommer à l'utilisateur.
                    if m.contains("uq_journal_entries_reverses") {
                        return build_response(
                            StatusCode::CONFLICT,
                            "ALREADY_REVERSED",
                            &t(
                                "journal-entries-reverse-blocked-already-reversed",
                                "Cette écriture a déjà été contre-passée.",
                            ),
                        );
                    }
                    // Story 70-1a (#1832, F4) : une date déjà portée par
                    // l'historique des prix de l'article. La contrainte nommée
                    // porte seule le refus, deux ajouts concurrents compris.
                    if m.contains("uq_product_prices_product_date") {
                        return build_response(
                            StatusCode::CONFLICT,
                            "PRODUCT_PRICE_DATE_TAKEN",
                            &t(
                                "error-product-price-date-taken",
                                "Cet article a déjà un prix à cette date. Choisissez une autre date. Le prix d’aujourd’hui se corrige par « Remplacer », un autre par un administrateur connecté.",
                            ),
                        );
                    }
                    if m.contains("uq_accounts_company_singleton_role") {
                        build_response(
                            StatusCode::CONFLICT,
                            "ACCOUNT_ROLE_ALREADY_ASSIGNED",
                            &t(
                                "accounts-role-conflict-generic",
                                "Ce rôle vient d'être attribué à un autre compte. Rechargez la page.",
                            ),
                        )
                    } else {
                        build_response(
                            StatusCode::CONFLICT,
                            "RESOURCE_CONFLICT",
                            &t("error-conflict", "Ressource déjà existante"),
                        )
                    }
                }
                // Story 14-3a : code client dédié, distinct du générique
                // RESOURCE_CONFLICT, pour que le formulaire puisse NOMMER le
                // compte qui porte déjà le rôle (le mapping 1062 générique
                // renvoie un message fixe et jette le détail). Même motivation
                // que `IdeAlreadyExists`.
                DbError::AccountRoleAlreadyAssigned {
                    role,
                    account_id,
                    account_number,
                    account_name,
                } => {
                    let fallback = format!(
                        "Le rôle est déjà attribué au compte {account_number} — {account_name}. Retirez-le d'abord de ce compte."
                    );
                    let mut args = FluentArgs::new();
                    args.set("number", account_number.clone());
                    args.set("name", account_name.clone());
                    let msg = t_args("accounts-role-conflict", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "ACCOUNT_ROLE_ALREADY_ASSIGNED",
                            "message": msg,
                            "details": {
                                "role": role,
                                "accountId": account_id,
                                "accountNumber": account_number,
                                "accountName": account_name,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 14-3a / code review : ces deux cas passaient par des
                // variantes génériques (`ILLEGAL_STATE_TRANSITION` → « Transition
                // d'état interdite », `CHECK_CONSTRAINT_VIOLATION` → « Valeur
                // invalide »), qui ne disent pas à l'utilisateur quoi corriger.
                DbError::AccountParentArchived { parent_number } => {
                    let fallback = format!(
                        "Le compte parent {parent_number} est archivé. Réactivez-le d'abord."
                    );
                    let mut args = FluentArgs::new();
                    args.set("number", parent_number.clone());
                    build_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_PARENT_ARCHIVED",
                        &t_args("accounts-parent-archived", &fallback, &args),
                    )
                }
                // Correctif `fix-api-parent-compte` : le `PUT` d'un compte
                // accepte `parentId`. Le cycle a son code ; le parent introuvable
                // relu sous verrou rend la réponse de la création (400).
                DbError::AccountParentCycle { parent_number } => {
                    let fallback = format!(
                        "Le compte {parent_number} est ce compte ou l'un de ses sous-comptes : un compte ne peut pas être rangé sous lui-même."
                    );
                    let mut args = FluentArgs::new();
                    args.set("number", parent_number.clone());
                    build_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_PARENT_CYCLE",
                        &t_args("error-account-parent-cycle", &fallback, &args),
                    )
                }
                // #1431 : refusé aussi à la création d'un sous-compte et à la
                // réactivation, dont le message nomme le sous-compte archivé.
                DbError::AccountParentHasEntries {
                    parent_account_id,
                    parent_number,
                    reactivated_number,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("number", parent_number.clone());
                    let message = match reactivated_number {
                        Some(child) => {
                            args.set("child", child.clone());
                            t_args(
                                "error-account-reactivate-parent-has-entries",
                                &format!(
                                    "Le compte {child} ne peut pas être réactivé : son compte parent {parent_number} porte des écritures ; un compte de groupe n'est pas imputable, et ce solde ne pourrait plus être corrigé. Le compte {child} reste archivé. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                                ),
                                &args,
                            )
                        }
                        None => t_args(
                            "error-account-parent-has-entries",
                            &format!(
                                "Le compte {parent_number} porte des écritures : un compte de groupe n'est pas imputable, et ce solde ne pourrait plus être corrigé. Choisissez un compte de groupe sans écriture. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                            ),
                            &args,
                        ),
                    };
                    coded_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_PARENT_HAS_ENTRIES",
                        message,
                        serde_json::json!({
                            "parentAccountId": parent_account_id,
                            "parentNumber": parent_number,
                        }),
                    )
                }
                // #1431 : un compte que la facturation emploie (réglages de
                // facturation, compte de produit d'un article, compte du loyer
                // d'un bail — Story 80-1a) ne devient pas parent — il passerait
                // non imputable.
                DbError::AccountParentDesignated {
                    parent_account_id,
                    parent_number,
                    designation,
                    reactivated_number,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("number", parent_number.clone());
                    let message = match (&designation, &reactivated_number) {
                        (ParentDesignation::InvoiceSettings(_), None) => t_args(
                            "error-account-parent-designated-settings",
                            &format!(
                                "Le compte {parent_number} est désigné dans les paramètres de facturation : il doit rester imputable, ce qu'un compte de groupe n'est pas. Choisissez un autre compte de groupe, ou désignez d'abord un autre compte dans Administration → Facturation. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                            ),
                            &args,
                        ),
                        (ParentDesignation::InvoiceSettings(_), Some(child)) => {
                            args.set("child", child.clone());
                            t_args(
                                "error-account-reactivate-parent-designated-settings",
                                &format!(
                                    "Le compte {child} ne peut pas être réactivé : son compte parent {parent_number} est désigné dans les paramètres de facturation et doit rester imputable, ce qu'un compte de groupe n'est pas. Le compte {child} reste archivé. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                                ),
                                &args,
                            )
                        }
                        (ParentDesignation::Product { product_name, .. }, None) => {
                            args.set("product", product_name.clone());
                            t_args(
                                "error-account-parent-designated-product",
                                &format!(
                                    "Le compte {parent_number} est le compte de produit de l'article « {product_name} » : il doit rester imputable, ce qu'un compte de groupe n'est pas. Choisissez un autre compte de groupe, ou changez d'abord le compte de produit de l'article. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                                ),
                                &args,
                            )
                        }
                        (ParentDesignation::Product { product_name, .. }, Some(child)) => {
                            args.set("product", product_name.clone());
                            args.set("child", child.clone());
                            t_args(
                                "error-account-reactivate-parent-designated-product",
                                &format!(
                                    "Le compte {child} ne peut pas être réactivé : son compte parent {parent_number} est le compte de produit de l'article « {product_name} » et doit rester imputable, ce qu'un compte de groupe n'est pas. Le compte {child} reste archivé. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                                ),
                                &args,
                            )
                        }
                        // Story 80-1a (F18) — le compte du loyer d'un bail, nommé
                        // par son objet et son locataire ; la marche dépend de
                        // l'état de la fiche (une fiche archivée ne se modifie pas).
                        (ParentDesignation::Lease(lease), None) => {
                            let (object_label, tenant_name) =
                                (&lease.object_label, &lease.tenant_name);
                            args.set("lease", object_label.clone());
                            args.set("tenant", tenant_name.clone());
                            t_args(
                                "error-account-parent-designated-lease",
                                &format!(
                                    "Le compte {parent_number} est le compte du loyer du bail « {object_label} » de {tenant_name} : il doit rester imputable, ce qu’un compte de groupe n’est pas. Choisissez un autre compte de groupe, ou changez d’abord le compte du loyer du bail — si sa fiche est archivée : la réactiver, changer son compte, l’archiver de nouveau ; sinon, changer son compte. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                                ),
                                &args,
                            )
                        }
                        (ParentDesignation::Lease(lease), Some(child)) => {
                            let (object_label, tenant_name) =
                                (&lease.object_label, &lease.tenant_name);
                            args.set("lease", object_label.clone());
                            args.set("tenant", tenant_name.clone());
                            args.set("child", child.clone());
                            t_args(
                                "error-account-reactivate-parent-designated-lease",
                                &format!(
                                    "Le compte {child} ne peut pas être réactivé : son compte parent {parent_number} est le compte du loyer du bail « {object_label} » de {tenant_name} et doit rester imputable, ce qu’un compte de groupe n’est pas. Le compte {child} reste archivé. Marche à suivre : manuel utilisateur, § « Réorganiser le plan comptable »."
                                ),
                                &args,
                            )
                        }
                    };
                    let mut details = designation.details();
                    details["parentAccountId"] = serde_json::json!(parent_account_id);
                    details["parentNumber"] = serde_json::json!(parent_number);
                    coded_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_PARENT_DESIGNATED",
                        message,
                        details,
                    )
                }
                // Epic 46, décision du mainteneur du 2026-11-26 : un compte
                // désigné par un compte bancaire ne devient pas parent.
                DbError::AccountParentBankLinked {
                    parent_account_id,
                    parent_number,
                    bank_account_id,
                    bank_name,
                    reactivated_number,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("number", parent_number.clone());
                    args.set("bank", bank_name.clone());
                    // Revue d'intégration de la PR de l'Epic 46 (H1) : à la
                    // réactivation, il n'y a pas d'autre groupe à choisir — le
                    // message dit ce qui est refusé, mêmes code et `details`.
                    let message = match reactivated_number {
                        Some(child) => {
                            args.set("child", child.clone());
                            t_args(
                                "error-account-reactivate-parent-bank-linked",
                                &format!(
                                    "Le compte {child} ne peut pas être réactivé : son compte parent {parent_number} est désigné par le compte bancaire « {bank_name} » et reçoit des écritures automatiques ; il ne peut pas redevenir un compte de groupe. Le compte {child} reste archivé."
                                ),
                                &args,
                            )
                        }
                        None => t_args(
                            "error-account-parent-bank-linked",
                            &format!(
                                "Le compte {parent_number} est désigné par le compte bancaire « {bank_name} » : il reçoit des écritures automatiques et ne peut pas devenir un compte de groupe. Choisissez un autre compte de groupe."
                            ),
                            &args,
                        ),
                    };
                    coded_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_PARENT_BANK_LINKED",
                        message,
                        serde_json::json!({
                            "parentAccountId": parent_account_id,
                            "parentNumber": parent_number,
                            "bankAccountId": bank_account_id,
                            "bankName": bank_name,
                        }),
                    )
                }
                // Story 46-5a (AC-3) — un refus propre à la route groupée du plan.
                DbError::AccountGroupInvalid {
                    group_index,
                    reason,
                    account_id,
                } => {
                    let (key, fallback) = account_group_invalid_message(reason);
                    let mut args = FluentArgs::new();
                    args.set("position", (group_index + 1) as i64);
                    let mut details = serde_json::json!({
                        "groupIndex": group_index,
                        "reason": reason.as_str(),
                    });
                    if let Some(id) = account_id {
                        details["accountId"] = serde_json::json!(id);
                    }
                    coded_response(
                        StatusCode::BAD_REQUEST,
                        "ACCOUNT_GROUP_INVALID",
                        t_args(
                            key,
                            &fallback.replace("{position}", &(group_index + 1).to_string()),
                            &args,
                        ),
                        details,
                    )
                }
                DbError::AccountParentNotFound => build_response(
                    StatusCode::BAD_REQUEST,
                    "VALIDATION_ERROR",
                    "parent account not found",
                ),
                DbError::AccountRoleInvalidForType { role, account_type } => {
                    let fallback = format!(
                        "Le rôle {role} ne peut pas être attribué à un compte de type {account_type}."
                    );
                    let mut args = FluentArgs::new();
                    args.set("role", role.clone());
                    args.set("type", account_type.clone());
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "ACCOUNT_ROLE_INVALID_FOR_TYPE",
                        &t_args("accounts-role-invalid-for-type", &fallback, &args),
                    )
                }
                DbError::ForeignKeyViolation(m) => {
                    tracing::warn!("fk violation: {m}");
                    // Cas spécifique : suppression d'une écriture comptable encore
                    // référencée par une facture validée (`invoices.journal_entry_id`,
                    // contrainte `fk_invoices_journal_entry`, ON DELETE RESTRICT).
                    // Le message MySQL porté par `m` contient le nom de la contrainte
                    // → on renvoie un message actionable plutôt que le générique. (#184)
                    // On exige le préfixe « Cannot delete » (erreur 1451) pour ne PAS
                    // déclencher ce message sur une 1452 (insertion d'un enfant
                    // invalide), qui partage le même variant mais un sens opposé.
                    // Story tva1-4a (AC-7) — une ligne ou un compte qui vise un
                    // code TVA inexistant ou supprimé entre-temps (1452) : le
                    // 400 nommant le champ. Nom de contrainte ET préfixe du
                    // message (« Cannot add or update a child row »), patron
                    // #184 : une 1451 sur ces contraintes, hors de la route du
                    // `DELETE` d'un code, reste le générique.
                    let enfant = m.contains("Cannot add or update a child row");
                    if enfant && m.contains("fk_jel_vat_code") {
                        vat_code_reference_response(
                            "lines[].vat.codeId",
                            kesh_db::errors::VatCodeReferenceReason::Unknown,
                        )
                    } else if enfant && m.contains("fk_accounts_default_vat_code") {
                        vat_code_reference_response(
                            "defaultVatCodeId",
                            kesh_db::errors::VatCodeReferenceReason::Unknown,
                        )
                    } else if m.contains("fk_invoices_journal_entry") && m.contains("Cannot delete")
                    {
                        build_response(
                            StatusCode::CONFLICT,
                            "JOURNAL_ENTRY_LINKED_TO_INVOICE",
                            &t(
                                "error-journal-entry-linked-to-invoice",
                                "Cette écriture comptable a été générée par une facture validée et ne peut pas être supprimée directement. Dévalidez d'abord la facture concernée, ou corrigez-la par un avoir.",
                            ),
                        )
                    } else {
                        build_response(
                            StatusCode::BAD_REQUEST,
                            "FOREIGN_KEY_VIOLATION",
                            &t("error-foreign-key", "Référence invalide"),
                        )
                    }
                }
                DbError::CheckConstraintViolation(m) => {
                    tracing::warn!("check violation: {m}");
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "CHECK_CONSTRAINT_VIOLATION",
                        &t("error-check-constraint", "Valeur invalide"),
                    )
                }
                // Story 24-4a (#380) — la contre-passation.
                //
                // ⚠️ Le code exposé est celui du `ReversalBlocker`, PAS un code
                // générique : l'écran doit pouvoir dire POURQUOI le bouton est
                // absent, et vers quelle correction se tourner.
                DbError::EntryNotReversable {
                    blocker,
                    document_id,
                    document_label,
                } => {
                    let (fallback_key, fallback) = reversal_blocker_message(blocker);
                    entry_document_refusal_response(
                        blocker.code(),
                        fallback_key,
                        fallback,
                        document_id,
                        document_label,
                    )
                }
                // Story 15-8a (#532, D2) — la modification refusée. ⛔ DRY : pour
                // un motif de pièce, EXACTEMENT la réponse de la contre-passation
                // (même code, mêmes clés, mêmes `details`).
                DbError::EntryNotModifiable(guard) => {
                    let code = guard.code();
                    let document_id = guard.document_id();
                    let document_label = guard.label();
                    let (fallback_key, fallback) = match guard {
                        ModificationGuard::Owned { blocker, .. } => {
                            reversal_blocker_message(blocker)
                        }
                        ModificationGuard::DetachedSupplierSettlement { .. } => (
                            "journal-entries-modify-blocked-detached-settlement",
                            "Ce paiement appartient à une facture fournisseur annulée : l'argent est sorti, il reste figé. Corrigez-le par une contre-passation.",
                        ),
                        // Story 15-1a-ii (AC8) — la marque de lettrage.
                        ModificationGuard::Lettered { .. } => (
                            "journal-entries-modify-blocked-lettered",
                            "Cette écriture est lettrée : délettrez-la d'abord.",
                        ),
                        // Story 87-3a (D-18) — l'écriture de transition TVA.
                        ModificationGuard::VatTransitionEntry { .. } => (
                            "journal-entries-modify-blocked-vat-transition",
                            "Cette écriture appartient à une transition TVA (art. 106 OTVA) : elle ne se modifie ni ne se supprime. Une transition se défait par la contre-passation de ses écritures.",
                        ),
                    };
                    // ⛔ Revue de code P1 (B-5) : la marque ne réemploie PAS
                    // `details.documentNumber`, qui porte un numéro de pièce dans
                    // tous les autres refus — un client qui l'afficherait comme
                    // tel montrerait « AB ». Le code du premier groupe va dans
                    // `details.letteringCode`, sans `documentId` (aucune pièce
                    // n'est en cause). Le message reste suffixé du code.
                    if matches!(guard, ModificationGuard::Lettered { .. }) {
                        let details = serde_json::json!({ "letteringCode": document_label });
                        refusal_409(code, fallback_key, fallback, document_label, details)
                    } else {
                        entry_document_refusal_response(
                            code,
                            fallback_key,
                            fallback,
                            document_id,
                            document_label,
                        )
                    }
                }
                // Story 15-1a-i (#518) — les refus du lettrage. Un code par
                // cause, dans l'ordre des rangs de la primitive (AC3) ; le 404
                // (rang 2) est le `NotFound` générique, sans message dédié (AC11).
                DbError::LetteringTooFewLines => build_response(
                    StatusCode::BAD_REQUEST,
                    "LETTERING_TOO_FEW_LINES",
                    &t(
                        "error-lettering-too-few-lines",
                        "Un lettrage réunit au moins deux lignes distinctes.",
                    ),
                ),
                DbError::LetteringTooManyLines { max } => {
                    // Le plafond voyage dans la variante : le message le lit,
                    // au lieu d'écrire « 200 » en dur (revue P1, E-4).
                    let fallback = format!("Un lettrage réunit au plus {max} lignes.");
                    let mut args = FluentArgs::new();
                    args.set("max", max as i64);
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "LETTERING_TOO_MANY_LINES",
                        &t_args("error-lettering-too-many-lines", &fallback, &args),
                    )
                }
                // Story 15-1b — les propositions refusent au-delà du plafond de
                // candidates, jamais une troncature muette ; le plafond voyage
                // dans la variante (patron du plafond d'un groupe ci-dessus).
                DbError::LetteringProposalsTooManyLines { max } => {
                    let fallback = format!(
                        "Trop de lignes ouvertes sur ce compte pour proposer des rapprochements : au plus {max} lignes lettrables à la main."
                    );
                    let mut args = FluentArgs::new();
                    args.set("max", max as i64);
                    build_response(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "LETTERING_PROPOSALS_TOO_MANY_LINES",
                        &t_args("error-lettering-proposals-too-many-lines", &fallback, &args),
                    )
                }
                DbError::LetteringAccountsDiffer => build_response(
                    StatusCode::CONFLICT,
                    "LETTERING_ACCOUNTS_DIFFER",
                    &t(
                        "error-lettering-accounts-differ",
                        "Les lignes d'un lettrage doivent toutes porter sur le même compte.",
                    ),
                ),
                DbError::LetteringAccountNotLetterable => build_response(
                    StatusCode::CONFLICT,
                    "LETTERING_ACCOUNT_NOT_LETTERABLE",
                    &t(
                        "error-lettering-account-not-letterable",
                        "Ce compte ne se lettre pas : seuls les comptes d'actif et de passif qui ne sont pas des comptes bancaires se lettrent.",
                    ),
                ),
                DbError::LetteringAllLinesInClosedPeriods => build_response(
                    StatusCode::CONFLICT,
                    "LETTERING_ALL_LINES_IN_CLOSED_PERIODS",
                    &t(
                        "error-lettering-all-lines-in-closed-periods",
                        "Toutes ces lignes sont dans une période close — exercice clôturé, exercice suivi d'un exercice clôturé, ou période verrouillée : le lettrage n'y change plus.",
                    ),
                ),
                // ⚠️ Texte NEUTRE (« ne se lettre ni ne se délettre ») : la même
                // clé sert le refus 5 du lettrage et le refus 2 du délettrage
                // (AC5). Mêmes `details` que la contre-passation refusée.
                DbError::LetteringLineOwnedByDocument {
                    document_id,
                    document_label,
                    ..
                } => entry_document_refusal_response(
                    "LETTERING_LINE_OWNED_BY_DOCUMENT",
                    "error-lettering-line-owned-by-document",
                    "Une de ces lignes appartient à une pièce : elle ne se lettre ni ne se délettre à la main.",
                    document_id,
                    document_label,
                ),
                DbError::LetteringLineAlreadyLettered { code } => {
                    let fallback = format!("Une de ces lignes est déjà lettrée (code {code}).");
                    let mut args = FluentArgs::new();
                    args.set("code", code.clone());
                    let body = serde_json::json!({
                        "error": {
                            "code": "LETTERING_LINE_ALREADY_LETTERED",
                            "message": t_args("error-lettering-line-already-lettered", &fallback, &args),
                            "details": { "code": code },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::LetteringUnbalanced { difference } => {
                    // Décimal en chaîne, sans zéros de remplissage (`0.0100` → `0.01`).
                    let difference = difference.normalize().to_string();
                    let fallback = format!("Ces lignes ne se soldent pas : écart de {difference}.");
                    let mut args = FluentArgs::new();
                    args.set("difference", difference.clone());
                    let body = serde_json::json!({
                        "error": {
                            "code": "LETTERING_UNBALANCED",
                            "message": t_args("error-lettering-unbalanced", &fallback, &args),
                            "details": { "difference": difference },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::LetteringIsDocument => build_response(
                    StatusCode::CONFLICT,
                    "LETTERING_IS_DOCUMENT",
                    &t(
                        "error-lettering-is-document",
                        "Ce lettrage est celui d'une pièce : il suit la pièce et ses règlements, et ne se défait pas à la main.",
                    ),
                ),
                // R7 point 4 — un refus MÉTIER (« réessayez »), jamais un 500.
                DbError::LetteringConcurrentChange => build_response(
                    StatusCode::CONFLICT,
                    "LETTERING_CONCURRENT_CHANGE",
                    &t(
                        "error-lettering-concurrent-change",
                        "Le lettrage a changé entre-temps ; réessayez.",
                    ),
                ),
                // Story 15-8a (#532, C-15-8-22) — un exercice POSTÉRIEUR est
                // clos : son bilan cumulatif reprend ce qui le précède. 400, comme
                // `FISCAL_YEAR_CLOSED` : l'état d'un exercice, pas un conflit sur
                // l'objet. Story 15-12a (AC 9) : message neutre, clé
                // `error-later-fiscal-year-closed` — il ne présuppose pas que
                // l'objet visé existe, garde le conseil de contre-passation et
                // ne prescrit jamais de rouvrir l'exercice nommé **seul** (la garde
                // LIFO le refuserait dès qu'un plus récent est clos) : il prescrit
                // les exercices postérieurs clôturés, du plus récent (revue de
                // code P3 de la 15-14a, B3-2). La création
                // d'un exercice a son propre message
                // (`AppError::FiscalYearBeforeClosedYear`). Le texte nomme la
                // saisie, la modification et la suppression : depuis la Story
                // 15-12b (#543), `LaterFiscalYearClosed` garde les trois sur une
                // écriture (`create_in_tx_inner`, `update`, `delete_in_tx`) ; la
                // 15-12a l'avait borné aux deux dernières (revue P1, B-1).
                //
                // Pourquoi deux clés voisines (revue P1, B-5) :
                // `journal-entries-modify-blocked-later-fiscal-year-closed` est
                // l'explication **d'écran**, posée avant tout geste sur une
                // écriture affichée (« cette écriture ») ; celle-ci est la
                // réponse du **serveur**, qui ne présuppose pas que l'objet visé
                // existe. Même prescription dans les deux (contre-passation, puis
                // réouverture en commençant par le plus récent).
                DbError::LaterFiscalYearClosed {
                    fiscal_year_id,
                    fiscal_year_name,
                } => {
                    let fallback = format!(
                        "« {fiscal_year_name} », postérieur, est clôturé (le plus proche), et son bilan reprend tout ce qui le précède : aucune écriture datée avant sa date de début ne peut être enregistrée, modifiée ni supprimée tant qu’il l’est. Une écriture existante se corrige en général par une contre-passation datée du jour, sauf une transition TVA ; sinon, un administrateur rouvre les exercices postérieurs clôturés, en commençant par le plus récent."
                    );
                    later_fiscal_year_closed_response(
                        "LATER_FISCAL_YEAR_CLOSED",
                        fiscal_year_id,
                        &fiscal_year_name,
                        "error-later-fiscal-year-closed",
                        &fallback,
                    )
                }
                // Story 37-1 (D-CR7-2) — normalement converti en
                // `AppError::FiscalYearBeforeMonoCurrencyYear` par
                // `routes::fiscal_years::map_create_error` ; le même corps si
                // une autre route le laissait remonter.
                DbError::LaterFiscalYearMonoCurrency {
                    fiscal_year_id,
                    fiscal_year_name,
                } => later_fiscal_year_mono_currency_response(fiscal_year_id, &fiscal_year_name),
                // Story 37-1 (AC-3, AC-4 bis) — un compte de différence de
                // change refusé : 400, champ et raison en `details`.
                DbError::FxAccountInvalid {
                    field,
                    reason,
                    holder_account_id,
                } => fx_account_invalid_response(field, reason, holder_account_id),
                // Story tva1-4a (AC-4) — le code TVA par défaut d'un compte.
                DbError::VatCodeReferenceRefused { field, reason } => {
                    vat_code_reference_response(field, reason)
                }
                DbError::VatDefaultOnVatAccount { account_id } => {
                    let message = t(
                        "error-vat-default-on-vat-account",
                        "Un compte de TVA ne porte pas de code TVA par défaut.",
                    );
                    let mut error = serde_json::json!({
                        "code": "VAT_DEFAULT_ON_VAT_ACCOUNT",
                        "message": message,
                    });
                    if let Some(id) = account_id {
                        error["details"] = serde_json::json!({ "accountId": id });
                    }
                    (
                        StatusCode::BAD_REQUEST,
                        Json(serde_json::json!({ "error": error })),
                    )
                        .into_response()
                }
                // Story 37-1 (CR-7, A34) — le mode multi-devises ne se
                // désactive pas : 409, `details: {}`.
                DbError::MultiCurrencyIrreversible => {
                    let message = t(
                        "error-multi-currency-irreversible",
                        "Le mode multi-devises est activé et ne se désactive pas.",
                    );
                    let body = serde_json::json!({
                        "error": {
                            "code": "MULTI_CURRENCY_IRREVERSIBLE",
                            "message": message,
                            "details": {},
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 37-1 (AC-4) — devise d'un compte et sites de
                // configuration : 409 quand l'état s'y oppose, 400 quand la
                // donnée d'entrée est invalide.
                DbError::MultiCurrencyDisabled { fiscal_year_id } => {
                    // Story 37-3a (AC-4 rang 2) : refusé sur un exercice, le
                    // message le dit — sans dire pourquoi l'exercice est
                    // mono-devise : la même variante sort aussi des routes des
                    // cours et des genres (37-1, 37-2), dans une société qui
                    // n'a jamais activé le multi-devises (revue de code P1).
                    let (details, message) = match fiscal_year_id {
                        Some(id) => (
                            serde_json::json!({ "fiscalYearId": id }),
                            t(
                                "error-multi-currency-disabled-fiscal-year",
                                "Cet exercice est mono-devise : cette opération en devise n’y est pas possible.",
                            ),
                        ),
                        None => (
                            serde_json::json!({}),
                            t(
                                "error-multi-currency-disabled",
                                "Le mode multi-devises n’est pas activé : un compte ne peut pas recevoir de devise étrangère. Un administrateur l’active dans Paramètres.",
                            ),
                        ),
                    };
                    coded_response(
                        StatusCode::CONFLICT,
                        "MULTI_CURRENCY_DISABLED",
                        message,
                        details,
                    )
                }
                DbError::CurrencyUnknown { value } => {
                    let mut args = FluentArgs::new();
                    args.set("value", value.clone());
                    coded_response(
                        StatusCode::BAD_REQUEST,
                        "CURRENCY_UNKNOWN",
                        t_args(
                            "error-currency-unknown",
                            &format!(
                                "« {value} » n’est pas un code de devise connu (trois lettres, p. ex. USD ou EUR)."
                            ),
                            &args,
                        ),
                        serde_json::json!({ "value": value }),
                    )
                }
                // Story 37-2 (AC-5) — aucun cours retenu par la société pour
                // une devise et un mois : 404, forme unique d'un cours mensuel
                // (`month` au 1er, `AAAA-MM-01`), d'où l'écran tire le
                // `POST /exchange-rates/fetch`.
                DbError::RateUnavailable { currency, month } => {
                    let mois = month.format("%Y-%m-01").to_string();
                    let mut args = FluentArgs::new();
                    args.set("currency", currency.clone());
                    args.set("month", month.format("%m.%Y").to_string());
                    coded_response(
                        StatusCode::NOT_FOUND,
                        "RATE_UNAVAILABLE",
                        t_args(
                            "error-rate-unavailable",
                            &format!(
                                "Aucun cours de change {currency} pour {} : récupérez les cours ou saisissez-en un.",
                                month.format("%m.%Y")
                            ),
                            &args,
                        ),
                        serde_json::json!({ "currency": currency, "month": mois }),
                    )
                }
                DbError::AccountCurrencyLocked => coded_response(
                    StatusCode::CONFLICT,
                    "ACCOUNT_CURRENCY_LOCKED",
                    t(
                        "error-account-currency-locked",
                        "La devise de ce compte ne peut plus changer : il porte des écritures, dont elle est la devise.",
                    ),
                    serde_json::json!({}),
                ),
                DbError::AccountForeignParentHasEntries {
                    parent_account_id,
                    parent_number,
                    currency,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("number", parent_number.clone());
                    args.set("currency", currency.clone());
                    coded_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_FOREIGN_PARENT_HAS_ENTRIES",
                        t_args(
                            "error-account-foreign-parent-has-entries",
                            &format!(
                                "Le compte {parent_number} est tenu en {currency} et porte des écritures : il ne reçoit pas de sous-compte, car un compte de groupe n’est pas imputable et la réévaluation de fin d’exercice ne pourrait plus corriger ce solde. Créez plutôt un compte voisin."
                            ),
                            &args,
                        ),
                        serde_json::json!({
                            "parentAccountId": parent_account_id,
                            "parentNumber": parent_number,
                            "currency": currency,
                        }),
                    )
                }
                DbError::AccountCurrencyInUse { site } => coded_response(
                    StatusCode::CONFLICT,
                    "ACCOUNT_CURRENCY_IN_USE",
                    t(
                        "error-account-currency-in-use",
                        "Ce compte est employé en CHF (rôle, paramètres de facturation, compte bancaire, article, bail ou règle de rapprochement) : il ne peut pas recevoir de devise.",
                    ),
                    site.details(),
                ),
                // Story 38-11b, revue P1 (M3) — 409 : la devise du compte du
                // plan d'un solde de prestataire ne change pas.
                DbError::AccountCurrencyProviderLinked { bank_account_id } => coded_response(
                    StatusCode::CONFLICT,
                    "ACCOUNT_CURRENCY_PROVIDER_LINKED",
                    t(
                        "error-account-currency-provider-linked",
                        "Ce compte est lié au solde d'un prestataire de paiement : sa devise est celle du solde et ne change pas.",
                    ),
                    serde_json::json!({ "bankAccountId": bank_account_id }),
                ),
                DbError::AccountInForeignCurrency {
                    account_id,
                    currency,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("currency", currency.clone());
                    coded_response(
                        StatusCode::BAD_REQUEST,
                        "ACCOUNT_IN_FOREIGN_CURRENCY",
                        t_args(
                            "error-account-in-foreign-currency",
                            &format!(
                                "Ce compte est tenu en {currency} : il ne peut pas servir ici, où Kesh comptabilise en CHF."
                            ),
                            &args,
                        ),
                        serde_json::json!({ "accountId": account_id, "currency": currency }),
                    )
                }
                DbError::AccountIsFxDifferenceAccount {
                    designation,
                    holder_account_id,
                    holder_number,
                } => {
                    let mut details = serde_json::json!({ "designation": designation.as_str() });
                    if let (Some(id), Some(number)) = (holder_account_id, &holder_number) {
                        details["holderAccountId"] = serde_json::json!(id);
                        details["holderNumber"] = serde_json::json!(number);
                    }
                    let message = match &holder_number {
                        Some(number) => {
                            let mut args = FluentArgs::new();
                            args.set("number", number.clone());
                            t_args(
                                "error-account-is-fx-difference-account-own",
                                &format!(
                                    "Ce compte est un compte de différence de change du compte en devise {number} : il ne peut être ni archivé, ni retypé, ni rendu non imputable, ni recevoir de devise, de sous-compte ou de rôle de produit."
                                ),
                                &args,
                            )
                        }
                        // Revue de code P2 (37-1-CR-P2-5) : le compte de
                        // conversion n'est pas un compte de différence.
                        None if designation == kesh_db::errors::FxDesignation::Transit => t(
                            "error-account-is-fx-transit-account",
                            "Ce compte est le compte de conversion de la société : il ne peut être ni archivé, ni retypé hors du bilan, ni rendu non imputable, ni recevoir de devise ou de sous-compte.",
                        ),
                        None => t(
                            "error-account-is-fx-difference-account",
                            "Ce compte est un compte de différence de change de la société : il ne peut être ni archivé, ni retypé, ni rendu non imputable, ni recevoir de devise, de sous-compte ou de rôle de produit.",
                        ),
                    };
                    coded_response(
                        StatusCode::CONFLICT,
                        "ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT",
                        message,
                        details,
                    )
                }
                // Story 47-1 (AC-4, AC-5, AC-9) — le compte miroir.
                DbError::MirrorAccountInvalid {
                    reason,
                    linked_account_number,
                } => mirror_account_invalid_response(reason, linked_account_number),
                DbError::AccountIsMirror { reason, sources } => {
                    account_is_mirror_response(reason, sources)
                }
                // Story 37-3a (AC-4, AC-6, AC-7) — refus du contrôle central des
                // lignes en devise : une table, partagée avec les lots
                // (`FailedProposal`, AC-5).
                e @ (DbError::FxMultipleCurrencies { .. }
                | DbError::FxLine(_)
                | DbError::AccountRequiresCurrency { .. }
                | DbError::FxAccountInChf { .. }
                | DbError::FxCurrencyMismatch { .. }
                | DbError::FxRateNotAfc { .. }
                | DbError::EntryIsFxRevaluation) => {
                    match fx_db_refusal(&e) {
                        Some((status, code, message, details)) => {
                            coded_response(status, code, message, details)
                        }
                        // `DbError::FxLine` admet par son type une erreur non FX.
                        None => AppError::Internal(format!("refus de devise sans réponse : {e}"))
                            .into_response(),
                    }
                }
                // Story tva1-4b (AC-4) — les dix refus de fond d'une écriture
                // codée : une table, `vat_line_db_refusal`.
                e @ DbError::VatLineRefused(_) => {
                    let (status, code, message, details) =
                        vat_line_db_refusal(&e).expect("vat_line_db_refusal couvre VatLineRefused");
                    coded_response(status, code, message, details)
                }
                // Story 85-4a — les refus d'un document de vente codé.
                e @ DbError::VatDocumentRefused(_) => {
                    let (status, code, message, details) = vat_document_refusal(&e)
                        .expect("vat_document_refusal couvre VatDocumentRefused");
                    coded_response(status, code, message, details)
                }
                // Story 15-12a (#543) — la clôture d'un exercice précédé d'un
                // exercice ouvert. 409, comme les autres refus de transition de
                // l'écran des exercices, mais un code DÉDIÉ : l'écran traduit
                // tout `ILLEGAL_STATE_TRANSITION` de la clôture en « déjà
                // clôturé », et une intégration doit pouvoir distinguer les deux.
                DbError::EarlierFiscalYearOpen {
                    fiscal_year_id,
                    fiscal_year_name,
                } => {
                    let fallback = format!(
                        "Clôturez d’abord « {fiscal_year_name} », plus ancien et encore ouvert : le bilan est cumulatif, et un exercice ne se clôt qu’après tous ceux qui le précèdent."
                    );
                    let mut args = FluentArgs::new();
                    args.set("name", fiscal_year_name.clone());
                    let message = t_args("error-fiscal-year-close-earlier-open", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "EARLIER_FISCAL_YEAR_OPEN",
                            "message": message,
                            "details": {
                                "fiscalYearId": fiscal_year_id,
                                "fiscalYearName": fiscal_year_name,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 37-5 (AC-4) — `accountIds` d'une réévaluation refusé :
                // 400, les identifiants tels que reçus.
                DbError::FxRevaluationAccountInvalid {
                    reason,
                    account_ids,
                } => {
                    let message = match reason {
                        kesh_db::repositories::fx_revaluation::RevaluationAccountReason::Empty => t(
                            "error-fx-revaluation-account-empty",
                            "Cochez au moins un compte à réévaluer.",
                        ),
                        kesh_db::repositories::fx_revaluation::RevaluationAccountReason::Duplicate => t(
                            "error-fx-revaluation-account-duplicate",
                            "Un compte figure deux fois dans la sélection de la réévaluation.",
                        ),
                        kesh_db::repositories::fx_revaluation::RevaluationAccountReason::TooMany => t(
                            "error-fx-revaluation-account-too-many",
                            "Une réévaluation porte au plus 498 comptes : passez-la en plusieurs fois.",
                        ),
                        kesh_db::repositories::fx_revaluation::RevaluationAccountReason::NotEligible => t(
                            "error-fx-revaluation-account-not-eligible",
                            "Un compte sélectionné ne se réévalue pas : seuls les comptes de bilan en devise, actifs et imputables, de la société se réévaluent.",
                        ),
                    };
                    coded_response(
                        StatusCode::BAD_REQUEST,
                        "FX_REVALUATION_ACCOUNT_INVALID",
                        message,
                        serde_json::json!({ "reason": reason.as_str(), "accountIds": account_ids }),
                    )
                }
                // Story 37-5 (AC-4) — calcul de la réévaluation hors bornes : le
                // code de la ligne en devise de 37-3a, sans rang de ligne.
                DbError::FxRevaluationValueOutOfRange {
                    currency,
                    account_id,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("currency", currency.clone());
                    coded_response(
                        StatusCode::BAD_REQUEST,
                        "FX_VALUE_OUT_OF_RANGE",
                        t_args(
                            "error-fx-revaluation-value-out-of-range",
                            &format!(
                                "La réévaluation d’un compte en {currency} sort des limites : le montant en CHF dépasserait 10 000 000 000 000."
                            ),
                            &args,
                        ),
                        serde_json::json!({ "currency": currency, "accountId": account_id }),
                    )
                }
                // Story 37-5 (AC-9) — la clôture refusée par K9 : 409, `details`
                // de K9.
                DbError::ForeignAccountsNotRevalued(found) => {
                    let mut args = FluentArgs::new();
                    args.set("count", found.count);
                    coded_response(
                        StatusCode::CONFLICT,
                        "FOREIGN_ACCOUNTS_NOT_REVALUED",
                        t_args(
                            "error-fiscal-year-close-fx-not-revalued",
                            "Réévaluez d’abord les comptes en devise au cours de clôture : un compte de bilan en devise n’est pas réévalué, ou sa devise n’a pas de cours de clôture.",
                            &args,
                        ),
                        serde_json::to_value(&found).unwrap_or_else(|_| serde_json::json!({})),
                    )
                }
                // Story 29-1b (#232) — la contre-passation au début de l'exercice
                // suivant, refusée faute d'exercice suivant. 409, comme
                // `EARLIER_FISCAL_YEAR_OPEN` : l'état des exercices, à corriger
                // sur l'écran des exercices. `details.fiscalYearName` nomme
                // l'exercice DE L'ÉCRITURE, celui que le message cite.
                DbError::NextFiscalYearMissing { fiscal_year_name } => {
                    let fallback = format!(
                        "Aucun exercice ne suit « {fiscal_year_name} » : créez l’exercice suivant, puis recommencez."
                    );
                    let mut args = FluentArgs::new();
                    args.set("name", fiscal_year_name.clone());
                    let message = t_args("error-next-fiscal-year-missing", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "NEXT_FISCAL_YEAR_MISSING",
                            "message": message,
                            "details": {
                                "fiscalYearName": fiscal_year_name,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 29-1b (#232) — l'exercice suivant est clôturé : refus
                // rendu par la confirmation verrouillante de la contre-passation.
                DbError::NextFiscalYearClosed {
                    fiscal_year_id,
                    fiscal_year_name,
                } => {
                    let fallback = format!(
                        "L’exercice suivant, « {fiscal_year_name} », est clôturé : la contre-passation ne peut pas y être datée."
                    );
                    let mut args = FluentArgs::new();
                    args.set("name", fiscal_year_name.clone());
                    let message = t_args("error-next-fiscal-year-closed", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "NEXT_FISCAL_YEAR_CLOSED",
                            "message": message,
                            "details": {
                                "fiscalYearId": fiscal_year_id,
                                "fiscalYearName": fiscal_year_name,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 25-2-b-1 (#440) — la dévalidation refusée.
                //
                // ⛔ **Un code par motif**, jamais le générique : les trois
                // gardes que la suppression de #219 portait rendaient toutes
                // `ILLEGAL_STATE_TRANSITION`, dont le message n'était que
                // journalisé — à l'écran, « transition interdite » ne dit ni ce
                // qui bloque ni quoi faire. Même forme que la contre-passation
                // ci-dessus, jusqu'aux `details`.
                DbError::InvoiceNotUnvalidatable {
                    blocker,
                    document_id,
                    document_label,
                } => {
                    let (fallback_key, fallback) = match blocker {
                        UnvalidationBlocker::Settled => (
                            "error-invoice-unvalidate-blocked-settled",
                            "Cette facture porte un règlement, même partiel : annulez-le d'abord.",
                        ),
                        UnvalidationBlocker::Credited => (
                            "error-invoice-unvalidate-blocked-credited",
                            "Cette facture est créditée par un avoir, qui en est déjà la correction.",
                        ),
                        UnvalidationBlocker::HasReminders => (
                            "error-invoice-unvalidate-blocked-reminders",
                            "Cette facture a un historique de rappels : le dévalider effacerait la preuve du recouvrement.",
                        ),
                        UnvalidationBlocker::Emailed => (
                            "error-invoice-unvalidate-blocked-emailed",
                            "Cette facture a été envoyée au client : corrigez-la par un avoir.",
                        ),
                        UnvalidationBlocker::MatchedBankTransaction => (
                            "error-invoice-unvalidate-blocked-matched",
                            "L'écriture de cette facture est rapprochée d'une transaction bancaire : annulez le rapprochement d'abord.",
                        ),
                    };
                    let base = t(fallback_key, fallback);
                    let message = match document_label.as_deref() {
                        Some(etiquette) => format!("{base} ({etiquette})"),
                        None => base,
                    };
                    let body = serde_json::json!({
                        "error": {
                            "code": blocker.code(),
                            "message": message,
                            "details": {
                                "documentId": document_id,
                                "documentNumber": document_label,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 25-4-a (#456) — l'avoir refusé sur une facture réglée,
                // même en partie. ⛔ Un code et un message propres : l'ancienne
                // garde rendait `ILLEGAL_STATE_TRANSITION`, dont le texte n'était
                // que journalisé. Le numéro de la facture est suffixé, comme
                // pour la dévalidation.
                DbError::CreditNoteBlockedBySettlement {
                    invoice_id,
                    settlement_id,
                    invoice_number,
                } => {
                    let base = t(
                        "error-credit-note-blocked-settled",
                        "Cette facture porte un règlement, même partiel : annulez-le d'abord pour pouvoir émettre un avoir.",
                    );
                    let message = match invoice_number.as_deref() {
                        Some(numero) => format!("{base} ({numero})"),
                        None => base,
                    };
                    let body = serde_json::json!({
                        "error": {
                            "code": "CREDIT_NOTE_INVOICE_SETTLED",
                            "message": message,
                            "details": {
                                "invoiceId": invoice_id,
                                "settlementId": settlement_id,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 85-1 (#525, #1198) — la TVA de la facture ne se retrouve pas
                // sur son écriture de vente : l'avoir et le solde ne peuvent pas la
                // contre-passer. 409 (l'état des livres, non la requête, est en
                // cause) ; le remède est une écriture manuelle.
                DbError::SaleVatNotFound {
                    sale_entry_id,
                    expected,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "SALE_VAT_NOT_FOUND",
                            "message": t(
                                "error-sale-vat-not-found",
                                "La TVA de cette facture ne se retrouve pas sur son écriture de vente sous la forme attendue (écriture retouchée, ou TVA répartie autrement). Corrigez par une écriture manuelle.",
                            ),
                            "details": {
                                "saleEntryId": sale_entry_id,
                                "expected": expected
                                    .iter()
                                    .map(|(rate, amount)| serde_json::json!({
                                        "rate": rate.to_string(),
                                        "amount": amount.to_string(),
                                    }))
                                    .collect::<Vec<_>>(),
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 87-1a (AC-12, registre C-0-3) — le compte différé d'une
                // pièce d'une année en contre-prestations reçues : aucun, ou
                // plusieurs. 400 ; le message nomme le rôle et renvoie au plan
                // comptable.
                DbError::VatDeferredAccountMissing { role } => coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_DEFERRED_ACCOUNT_MISSING",
                    message_compte_differe(
                        "error-vat-deferred-account-missing",
                        "Aucun compte ne porte ce rôle de compte différé : attribuez-le à un seul compte actif, imputable, en CHF (Plan comptable).",
                        role,
                    ),
                    serde_json::json!({ "accountRole": role.as_str() }),
                ),
                DbError::VatDeferredAccountAmbiguous { role, account_ids } => coded_response(
                    StatusCode::BAD_REQUEST,
                    "VAT_DEFERRED_ACCOUNT_AMBIGUOUS",
                    message_compte_differe(
                        "error-vat-deferred-account-ambiguous",
                        "Plusieurs comptes portent ce rôle de compte différé : ne le laissez qu'à un seul compte actif, imputable, en CHF (Plan comptable).",
                        role,
                    ),
                    serde_json::json!({ "accountRole": role.as_str(), "accountIds": account_ids }),
                ),
                // Story 87-3a (AC-11, AC-16, C-3a-10) — un geste qui contre-passe
                // l'origine d'une pièce transitionnée (art. 106 OTVA) : un texte
                // par geste, mêmes clés que l'écran (87-3b).
                DbError::VatTransitionPostedForPiece {
                    geste,
                    piece,
                    journal_entry_ids,
                } => coded_response(
                    StatusCode::CONFLICT,
                    "VAT_TRANSITION_POSTED_FOR_PIECE",
                    vat_transition_posted_message(&geste),
                    vat_transition_posted_details(piece, &journal_entry_ids, geste.avant()),
                ),
                // Story 87-7a (AC-6) — la contre-passation à confirmer.
                DbError::VatTransitionEntrySettled(depuis) => {
                    let mut args = FluentArgs::new();
                    let piece = depuis.piece_label.clone();
                    args.set("piece", piece.clone());
                    coded_response(
                        StatusCode::CONFLICT,
                        "VAT_TRANSITION_ENTRY_SETTLED",
                        t_args(
                            "journal-entries-reverse-transition-settled",
                            &format!(
                                "Depuis cette transition, la facture {piece} a été réglée, soldée, annulée ou reprise. Contre-passer cette écriture seule ferait compter sa TVA ou son montant deux fois, ou pas du tout."
                            ),
                            &args,
                        ),
                        depuis.details(),
                    )
                }
                // Story 87-8 — la validation à confirmer : le texte du cas, montré tel
                // quel dans la fenêtre de validation.
                DbError::VatStatusToConfirm(avis) => {
                    use kesh_core::accounting::vat_settings::MotifNonAssujetti;
                    let montant = format!(
                        "CHF {}",
                        kesh_i18n::formatting::format_money(&avis.vat_amount)
                    );
                    let annee = avis.year.to_string();
                    let (cle, repli) = match avis.reason {
                        MotifNonAssujetti::HorsInscription => (
                            "error-vat-status-not-registered",
                            format!(
                                "Cette facture porte {montant} de TVA, mais selon les réglages TVA de Kesh, votre société n'est pas inscrite à la TVA à cette date. La TVA mentionnée sur une facture est en principe due à l'AFC. Mettez les lignes à 0 %, ou complétez l'inscription dans Paramètres → TVA. Si la prestation date d'avant la fin de l'assujettissement, vous pouvez valider quand même ; mais Kesh ne reporte cette TVA dans aucun décompte : vérifiez qu'elle figure dans votre décompte final, sinon déclarez-la vous-même."
                            ),
                        ),
                        MotifNonAssujetti::AnneeNonReglee => (
                            "error-vat-status-year-not-set",
                            format!(
                                "Votre société est inscrite à la TVA, mais les réglages TVA de {annee} manquent. Si vous validez maintenant, cette facture n'entrera pas dans les chiffres de votre décompte. Complétez d'abord l'année {annee} dans Paramètres → TVA."
                            ),
                        ),
                    };
                    let mut args = FluentArgs::new();
                    args.set("amount", montant);
                    args.set("year", annee);
                    coded_response(
                        StatusCode::CONFLICT,
                        "VAT_STATUS_TO_CONFIRM",
                        t_args(cle, &repli, &args),
                        avis.details(),
                    )
                }
                // Story 87-7b1 (AC-9) — le compte de TVA d'une pièce a perdu son
                // rôle : le code de la garde des lignes, un texte propre.
                DbError::VatTransitionAccountWithoutRole {
                    line,
                    account_number,
                    piece_label,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("account", account_number.clone());
                    args.set("piece", piece_label.clone());
                    coded_response(
                        StatusCode::BAD_REQUEST,
                        "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT",
                        t_args(
                            "error-vat-transition-account-without-role",
                            &format!(
                                "Le compte {account_number} n'a plus le rôle de TVA : la facture {piece_label} ne peut pas être reprise. Rendez-lui ce rôle dans le Plan comptable le temps de confirmer, puis remettez-le au compte actuel."
                            ),
                            &args,
                        ),
                        serde_json::json!({
                            "line": line,
                            "accountNumber": account_number,
                            "pieceLabel": piece_label,
                        }),
                    )
                }
                // Story 87-7a (AC-2) — la route « exercice suivant » : le code de la
                // garde d'écriture, un texte propre.
                DbError::VatTransitionEntryOwnDate => coded_response(
                    StatusCode::CONFLICT,
                    "VAT_TRANSITION_ENTRY",
                    t(
                        "journal-entries-reverse-transition-own-date",
                        "Une écriture de transition TVA se contre-passe à sa propre date : employez « Contre-passer ».",
                    ),
                    serde_json::Value::Null,
                ),
                // Story 87-2a (AC-12, AC-18) — le différé de TVA d'une facture
                // écrite en contre-prestations reçues ne se solde pas au
                // règlement : 409 (l'état des livres est en cause) ; le message
                // nomme le code (`details.vatCode`), le remède est de corriger
                // les lignes différées.
                DbError::VatDeferredBalanceInconsistent {
                    piece,
                    vat_code_id,
                    vat_code,
                    tax_remaining,
                    base_remaining,
                    reason,
                } => {
                    let mut args = FluentArgs::new();
                    args.set("code", vat_code.clone());
                    // Story 87-2b (AC-15) — le texte suit la pièce : la fiche et le
                    // lot d'une facture fournisseur ont le leur. Story 87-6a1
                    // (AC-1) — et le motif : une clé par (pièce, motif).
                    let (cle, repli) = texte_differe_incoherent(piece, reason);
                    let message = t_args(cle, &repli.replace("{ $code }", &vat_code), &args);
                    coded_response(
                        StatusCode::CONFLICT,
                        "VAT_DEFERRED_BALANCE_INCONSISTENT",
                        message,
                        vat_deferred_balance_details(
                            piece.details_key(),
                            piece.id(),
                            vat_code_id,
                            &vat_code,
                            tax_remaining,
                            base_remaining,
                            reason,
                        ),
                    )
                }
                // Story 15-6b (#474) — un règlement viserait le compte qu'il
                // solde. 400 (la donnée proposée est invalide), un code pour les
                // quatre rôles ; le message suit le rôle (le remède diffère).
                DbError::SettlementCounterpartyIsClaimAccount {
                    account_id,
                    account_number,
                    claim,
                    role,
                    batch,
                } => settlement_counterparty_response(
                    account_id,
                    account_number.as_deref(),
                    claim,
                    role,
                    batch.as_ref(),
                ),
                // Story 15-6c (#474) — la configuration qui préparerait
                // l'écriture nulle : un compte bancaire lié au compte de
                // créance, ou un compte de créance lié à un compte bancaire.
                DbError::BankAccountLedgerIsClaimAccount {
                    account_id,
                    account_number,
                    claim,
                } => {
                    claim_configuration_response(account_id, account_number.as_deref(), claim, None)
                }
                DbError::ClaimAccountLinkedToBankAccount {
                    account_id,
                    account_number,
                    claim,
                    bank_account_id,
                    bank_label,
                } => claim_configuration_response(
                    account_id,
                    account_number.as_deref(),
                    claim,
                    Some((bank_account_id, &bank_label)),
                ),
                // Story 25-3-a-1 (#414) — l'annulation d'un règlement refusée.
                //
                // ⚠️ Seuls les rangs que le GESTE refuse lui-même arrivent ici
                // (facture créditée, solde existant, facture fournisseur non
                // payée, exercice clos, lettrage figé par la période — rang
                // 2 bis, Story 15-1a2-0) ; les autres sont refusés
                // par la contre-passation, avec son erreur propre. Les branches
                // restantes gardent le `match` exhaustif. ⛔ **Les clés sont
                // celles de l'écran** : un seul texte par motif.
                DbError::SettlementNotCancellable { blocker } => {
                    let (key, fallback) = match blocker {
                        SettlementCancelBlocker::InvoiceCredited => (
                            "invoices-settlement-cancel-blocked-credited",
                            "Cette facture a été créditée par un avoir : ce règlement reste ouvert au compte débiteurs, il ne s'annule pas.",
                        ),
                        SettlementCancelBlocker::WriteOffExists => (
                            "invoices-settlement-cancel-blocked-written-off",
                            "Le reste de cette facture a été soldé : annulez d'abord le solde.",
                        ),
                        SettlementCancelBlocker::SupplierInvoiceNotPaid => (
                            "supplier-invoices-settlement-cancel-blocked-not-paid",
                            "Cette facture fournisseur n'est pas payée : il n'y a pas de règlement à annuler.",
                        ),
                        SettlementCancelBlocker::FiscalYearClosed => (
                            "settlement-cancel-blocked-fiscal-year-closed",
                            "Ce règlement appartient à un exercice clôturé : pour pouvoir l'annuler, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
                        ),
                        // Rang 2 bis (Story 15-1a2-0) — clé de la QUEUE,
                        // partagée par le règlement client, le solde et le
                        // paiement fournisseur (« sa facture » vaut pour les
                        // deux).
                        SettlementCancelBlocker::DocumentLetteringInClosedPeriods => (
                            "settlement-cancel-blocked-lettering-closed",
                            "Ce règlement est lettré avec sa facture, et toutes les lignes de ce lettrage sont dans une période close : il est figé. Pour pouvoir l'annuler, prenez la date la plus récente du lettrage (en général celle du dernier règlement) : si elle est sous le verrou de période, un administrateur doit faire reculer le verrou avant elle ; et si son exercice est suivi d'un exercice clôturé, ou clôturé lui-même, il doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
                        ),
                        // ⚠️ Inatteignable : aucun des deux gestes
                        // d'annulation d'un règlement ne refuse lui-même ce
                        // rang (le socle le refuse au clic, avec son texte).
                        // Aligné sur le catalogue pour que les deux replis du
                        // même code ne divergent pas (Story 30-1a, AC-a6).
                        SettlementCancelBlocker::MatchedBankTransaction => (
                            "settlement-cancel-blocked-bank-match",
                            "Ce règlement est rapproché d'une transaction bancaire : annulez d'abord le rapprochement, depuis le détail de l'import bancaire — ou, pour une facture client, depuis sa fiche.",
                        ),
                        SettlementCancelBlocker::AccountArchived => (
                            "settlement-cancel-blocked-account-archived",
                            "Un compte de ce règlement a été archivé : réactivez-le pour pouvoir annuler le règlement.",
                        ),
                        // Inatteignable en production depuis la Story 63-1
                        // (D7) : plus aucun geste ne passe `Today` à la queue ;
                        // clé et repli gardés (issue #1759).
                        SettlementCancelBlocker::NoOpenFiscalYearToday => (
                            "settlement-cancel-blocked-no-fiscal-year",
                            "Aucun exercice ouvert ne couvre la date du jour : créez-le pour pouvoir annuler ce règlement.",
                        ),
                        // Story 63-1 (#1752, #1753, D5) — `PeriodLocked`, la clé
                        // de l'écran (queue partagée). ⚠️ Inatteignable ICI :
                        // le `match` de refus de chaque geste est une liste
                        // fermée, et c'est le SOCLE qui refuse ce rang au clic,
                        // avec sa propre erreur (`400 PERIOD_LOCKED`). La lecture
                        // l'annonce (`cancelBlockedBy`), avec ce texte.
                        SettlementCancelBlocker::PeriodLocked => (
                            "settlement-cancel-blocked-period-locked",
                            "Cette écriture est dans une période verrouillée : pour pouvoir l'annuler, un administrateur doit faire reculer le verrou avant sa date.",
                        ),
                        // Story 85-5 (revue de code P3, M1) — même statut que
                        // `PeriodLocked` : inatteignable ICI (le socle le refuse
                        // au clic, `409 VAT_PERIOD_FILED`) ; la lecture l'annonce.
                        SettlementCancelBlocker::VatPeriodFiled => (
                            "settlement-cancel-blocked-vat-period-filed",
                            "Cette écriture porte de la TVA codée dans une période de TVA déposée : elle ne s'annule pas. Corrigez par une écriture datée d'une période ouverte, ou demandez à un administrateur de rouvrir le décompte.",
                        ),
                        // Tête du dé-rapprochement : jamais produite par
                        // l'annulation d'un règlement ; son texte est celui
                        // du dé-rapprochement.
                        SettlementCancelBlocker::BankTransactionNotReconciled => {
                            reconciliation_cancel_blocked_text(blocker)
                        }
                        // Motifs propres à l'annulation d'une FACTURE
                        // fournisseur (25-3-c ; brouillon, v017-4a) : jamais
                        // produits ici.
                        SettlementCancelBlocker::SupplierInvoiceDraft
                        | SettlementCancelBlocker::SupplierInvoiceCancelled
                        | SettlementCancelBlocker::SupplierInvoiceInPaymentBatch
                        | SettlementCancelBlocker::SupplierInvoicePaidWithVatTransfer
                        | SettlementCancelBlocker::VatTransitionPostedForPiece => {
                            supplier_invoice_cancel_blocked_text(blocker)
                        }
                    };
                    build_response(StatusCode::CONFLICT, blocker.code(), &t(key, fallback))
                }
                // Story 25-3-b (#418) — le dé-rapprochement refusé par le geste
                // lui-même (rang 0 : transaction non rapprochée ; rang 2 :
                // exercice clos ; rang 2 bis : lettrage figé par la période,
                // Story 15-1a2-0). ⛔ Ses PROPRES textes : ceux du règlement
                // disent « ce règlement », faux pour un éclatement ou un
                // rapprochement manuel.
                DbError::ReconciliationNotCancellable { blocker } => {
                    let (key, fallback) = reconciliation_cancel_blocked_text(blocker);
                    build_response(StatusCode::CONFLICT, blocker.code(), &t(key, fallback))
                }
                // Story 34-11b (#972, revue P1 E1-1) — la décision confirmée
                // (retrait seul ou contre-passation) ne vaut plus au geste.
                DbError::ReconciliationCancelChanged { .. } => build_response(
                    StatusCode::CONFLICT,
                    "RECONCILIATION_CANCEL_CHANGED",
                    &t(
                        "reconciliation-cancel-changed",
                        "Ce rapprochement a changé depuis l’ouverture de la fenêtre : l’autre côté du virement a été rattaché ou annulé entre-temps. Rien n’a été annulé ; relisez ce qui va se passer, puis confirmez de nouveau.",
                    ),
                ),
                // Story 25-3-c (#454) — l'annulation d'une facture fournisseur
                // refusée par le geste lui-même (déjà annulée, exercice de
                // l'achat clos, lettrage figé par la période — rang 2 bis,
                // Story 15-1a2-0 —, lot en cours). ⛔ Ses PROPRES textes, qui
                // disent « cette facture » : ceux du règlement disent « ce
                // règlement ».
                DbError::SupplierInvoiceNotCancellable { blocker } => {
                    let (key, fallback) = supplier_invoice_cancel_blocked_text(blocker);
                    build_response(StatusCode::CONFLICT, blocker.code(), &t(key, fallback))
                }
                // Story 25-2-b-1 (#440) — un brouillon numéroté qu'on redate
                // hors de son exercice. Conflit d'état → 409.
                DbError::InvoiceNumberFiscalYearMismatch => build_response(
                    StatusCode::CONFLICT,
                    "INVOICE_NUMBER_FISCAL_YEAR_MISMATCH",
                    &t(
                        "error-invoice-number-fiscal-year-mismatch",
                        "Cette facture porte déjà un numéro : sa date ne peut pas sortir de l'exercice qui l'a émis.",
                    ),
                ),
                // Story 25-2-b-2 (#440) — `delete` sur une facture validée.
                // ⚠️ Le message ORIENTE : sans lui, l'utilisateur lit un refus
                // sec sur le seul chemin qui lui reste.
                DbError::InvoiceMustBeUnvalidatedFirst => build_response(
                    StatusCode::CONFLICT,
                    "INVOICE_MUST_BE_UNVALIDATED_FIRST",
                    &t(
                        "error-invoice-must-be-unvalidated-first",
                        "Cette facture est validée : dévalidez-la d'abord, puis supprimez le brouillon.",
                    ),
                ),
                // Story v017-4a (#849, AC-9) — `DELETE` d'une facture
                // fournisseur validée : jumeau du client, le message oriente.
                DbError::SupplierInvoiceMustBeUnvalidatedFirst => build_response(
                    StatusCode::CONFLICT,
                    "SUPPLIER_INVOICE_MUST_BE_UNVALIDATED_FIRST",
                    &t(
                        "error-supplier-invoice-must-be-unvalidated-first",
                        "Cette facture fournisseur est validée : repassez-la d'abord en brouillon, puis supprimez le brouillon.",
                    ),
                ),
                // Story v017-4a (AC-9, limite L8) — un brouillon qui garde
                // l'historique d'un lot ne se supprime pas ; jamais une erreur
                // de clé étrangère.
                DbError::SupplierInvoiceHasPaymentBatchHistory { payment_batch_id } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "SUPPLIER_INVOICE_HAS_PAYMENT_BATCH_HISTORY",
                            "message": t(
                                "error-supplier-invoice-has-payment-batch-history",
                                "Ce brouillon figure dans un lot de paiement, dont l'historique se garde : il ne se supprime pas. Corrigez-le et validez-le ; s'il n'est pas dû, validez-le puis annulez-le.",
                            ),
                            "details": { "paymentBatchId": payment_batch_id },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story v017-4a (AC-11) — le repassage en brouillon
                // (« dévalidation ») d'une facture fournisseur refusé par un
                // empêchement propre à la pièce. Story v0172-annulees (#868,
                // AC-8) : le message nomme ce qu'il faut défaire d'abord (lot,
                // transaction, écriture de paiement) — plus de suffixe du numéro
                // de la facture —, et `details` gagne cinq champs, toujours
                // présents (`null` quand ils ne s'appliquent pas).
                DbError::SupplierInvoiceNotUnvalidatable {
                    blocker,
                    document_id,
                    document_label,
                    hint,
                } => {
                    let message = supplier_unvalidation_message(blocker, &hint);
                    let body = serde_json::json!({
                        "error": {
                            "code": blocker.code(),
                            "message": message,
                            "details": {
                                "documentId": document_id,
                                "documentNumber": document_label,
                                "batchId": hint.batch_id,
                                "transactionDate": hint.transaction_date,
                                "entryId": hint.entry_id,
                                "entryNumber": hint.entry_number,
                                "entryDate": hint.entry_date,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 48-12a (#975, D1, D6bis, D7) — le refus d'une facture
                // fournisseur en double. `details.confirmable` dit si
                // `confirmNotDuplicate: true` le lève : jamais la règle 1 à la
                // saisie, toujours la règle 2, et les deux à la dévalidation d'une
                // annulée — table unique : `DuplicateRule::lifted_by_confirmation`,
                // relue par `supplier_invoice_duplicate_response`. Un seul texte
                // par refus, partagé avec l'écran (48-12b) ; la dévalidation a le
                // sien, sans contournement ni promesse.
                DbError::SupplierInvoiceDuplicate { existing, gesture } => {
                    supplier_invoice_duplicate_response(
                        &existing,
                        gesture,
                        kesh_db::repositories::supplier_invoices::DuplicateRule::SameNumberSameYear,
                    )
                }
                DbError::SupplierInvoiceProbableDuplicate { existing, gesture } => {
                    supplier_invoice_duplicate_response(
                        &existing,
                        gesture,
                        kesh_db::repositories::supplier_invoices::DuplicateRule::SameDateSameTotal,
                    )
                }
                // ⚠️ **400** qui NOMME les comptes : raisons au doc-comment de
                // `archived_accounts_response`.
                DbError::ReversalAccountsArchived(archived) => archived_accounts_response(
                    &archived,
                    "journal-entries-reverse-account-archived",
                    "Impossible de contre-passer",
                ),
                // Story 15-6a (#473, #523 ; C-15-6-25) — la jumelle de l'avoir :
                // même code, même forme ; seul le message parle du geste.
                DbError::CreditNoteAccountsArchived(archived) => archived_accounts_response(
                    &archived,
                    "credit-note-account-archived",
                    "Impossible d'émettre l'avoir",
                ),
                // ⚠️ Refuser est VOULU : supprimer une écriture qu'on a corrigée
                // effacerait la correction. Rendu explicite plutôt que laissé
                // remonter comme une violation de clé étrangère au message opaque.
                // Story 53-1a (#1355, D1, D7) — le refus d'une écriture saisie en
                // double. Toujours levable : `confirmable: true`. Le texte est
                // celui de l'écran (clé `error-journal-entry-probable-duplicate`).
                DbError::JournalEntryProbableDuplicate { existing } => {
                    journal_entry_probable_duplicate_response(&existing)
                }
                DbError::EntryIsReversed => build_response(
                    StatusCode::CONFLICT,
                    "ENTRY_IS_REVERSED",
                    &t(
                        "journal-entries-delete-blocked-reversed",
                        "Cette écriture a été contre-passée : elle ne peut plus être modifiée ni supprimée.",
                    ),
                ),
                // Story tva1-2a (#395) — un taux de TVA hors vigueur à la date
                // qui le juge (facture, validation, avoir, article). Remplace
                // tout refus de taux de ces routes, l'inconnu compris (jusqu'à
                // cette story : `400 VALIDATION_ERROR`, taux non autorisé).
                DbError::VatRatesNotValidAtDate { date, rates, basis } => {
                    vat_rate_not_valid_at_date_response(date, &rates, basis)
                }
                // Story 25-4-e (#495) — la facture sous le montant minimum : le
                // message nomme les deux montants, au centime.
                DbError::InvoiceBelowMinimum { total, minimum } => {
                    let money = |d: rust_decimal::Decimal| {
                        d.round_dp_with_strategy(
                            2,
                            rust_decimal::RoundingStrategy::MidpointAwayFromZero,
                        )
                        .to_string()
                    };
                    let fallback = format!(
                        "Le total de cette facture, CHF {}, est inférieur au montant minimum fixé dans Administration → Facturation, CHF {}.",
                        money(total),
                        money(minimum)
                    );
                    let mut args = FluentArgs::new();
                    args.set("total", money(total));
                    args.set("minimum", money(minimum));
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "INVOICE_BELOW_MINIMUM",
                        &t_args("error-invoice-below-minimum", &fallback, &args),
                    )
                }
                // Story 115-3b (#1609) — les montants de l'original hors des bornes.
                DbError::InvoiceExternalMismatch(c) => invoice_external_mismatch_response(&c),
                // Story v017-3b (#687) — une ligne de facture fournisseur qui n'est
                // pas au centime. **La seule conversion** vers le code : la saisie
                // et la complétion d'une pièce importée la subissent par `?` depuis
                // `purchase_lines_form`. Défaut de saisie → 400. Le montant voyage
                // normalisé (`99.9999`), le rang 1-based.
                DbError::SupplierLineNotInCentimes { line, line_total } => {
                    let line_total = line_total.normalize().to_string();
                    let fallback = format!(
                        "La ligne {line} donne un montant de {line_total}, qui n’est pas au centime. Saisissez la ligne au montant facturé par le fournisseur, au centime."
                    );
                    let mut args = FluentArgs::new();
                    args.set("line", line.to_string());
                    args.set("lineTotal", line_total.clone());
                    let body = serde_json::json!({
                        "error": {
                            "code": "SUPPLIER_INVOICE_LINE_NOT_IN_CENTIMES",
                            "message": t_args(
                                "supplier-invoices-errors-line-not-in-centimes",
                                &fallback,
                                &args,
                            ),
                            "details": { "line": line, "lineTotal": line_total },
                        }
                    });
                    (StatusCode::BAD_REQUEST, Json(body)).into_response()
                }
                // Story 111-1 (#825) — défense en profondeur : un produit `quantité ×
                // prix` que `Decimal` ne représente pas, atteint par un appel direct
                // de `purchase_lines_form` (la route plafonne la ligne avant). Même
                // texte que le plafond de la route (`limits::check_line_total_max`).
                DbError::SupplierLineOutOfRange { line } => {
                    let fallback = format!("Ligne {line} : total de ligne trop élevé");
                    let mut args = FluentArgs::new();
                    args.set("line", line.to_string());
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "VALIDATION_ERROR",
                        &t_args(
                            "supplier-invoices-errors-line-out-of-range",
                            &fallback,
                            &args,
                        ),
                    )
                }
                // Story 111-1 (#825) — le total d'une facture fournisseur dépasse ce
                // que `Decimal` représente (addition contrôlée) : 400, jamais une
                // panique. Même texte que le plafond de total de la route.
                DbError::SupplierInvoiceTotalOutOfRange => build_response(
                    StatusCode::BAD_REQUEST,
                    "VALIDATION_ERROR",
                    &t(
                        "supplier-invoices-errors-total-out-of-range",
                        "Total de la facture trop élevé",
                    ),
                ),
                // ⛔ Story 24-4c (#380) — le verrou de période. **400 et non 409** :
                // ce qui est invalide, c'est la DATE PROPOSÉE, pas l'état de la
                // ressource visée (asymétrie figée par la 24-4a et suivie par la
                // 24-4b).
                //
                // ⚠️ Le message NOMME LES DEUX BORNES — jusqu'où les livres sont
                // fermés, et de quand est l'écriture refusée. Un refus qui ne dit
                // pas où s'arrête le verrou envoie l'utilisateur deviner.
                DbError::PeriodLocked {
                    locked_through,
                    attempted,
                } => {
                    // #908 : le texte dit la date au format suisse `JJ.MM.AAAA` ;
                    // les `details` ci-dessous restent en ISO (contrat client, #869).
                    let verrou = kesh_i18n::format_date(&locked_through);
                    let tentee = kesh_i18n::format_date(&attempted);
                    let fallback = format!(
                        "Les écritures sont verrouillées jusqu'au {verrou} ; celle-ci est datée du {tentee}."
                    );
                    let mut args = FluentArgs::new();
                    args.set("lockedThrough", verrou);
                    args.set("attempted", tentee);
                    // #869 (0.17.4) — les bornes du verrou en `details`, pour que
                    // l'écran les dise ; le message ne change pas. Les mêmes noms
                    // que le `failed[]` de l'acceptation par lot
                    // (`period_locked_failed_proposal`).
                    let body = serde_json::json!({
                        "error": {
                            "code": "PERIOD_LOCKED",
                            "message": t_args("journal-entries-period-locked", &fallback, &args),
                            "details": period_locked_details(locked_through, attempted),
                        }
                    });
                    (StatusCode::BAD_REQUEST, Json(body)).into_response()
                }
                // Story 88-1b (AC-2) — un compte gelé : `409`, l'état du compte
                // refuse le geste (⚠️ non le `400` de `PERIOD_LOCKED`). Le message
                // nomme le compte, la borne et la date de l'état gelé en forme
                // suisse, et dit le niveau ; les `details` restent en ISO, les
                // mêmes que le `failed[]` des lots (`account_frozen_details`).
                DbError::AccountFrozen {
                    account_id,
                    account_number,
                    level,
                    frozen_through,
                    attempted,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "ACCOUNT_FROZEN",
                            "message": account_frozen_message(
                                &account_number,
                                level,
                                frozen_through,
                                attempted,
                            ),
                            "details": account_frozen_details(
                                account_id,
                                &account_number,
                                level,
                                frozen_through,
                                attempted,
                            ),
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 84-2 (AC-7, AC-9) — les décomptes de TVA déposés : `409`,
                // pour tout acteur (aucun accusé ne les lève). Message traduit,
                // dates en forme suisse ; `details` en ISO, la même source que
                // les lots (`vat_freeze_details`).
                e @ (DbError::VatReturnFrozen { .. }
                | DbError::VatPeriodFiled { .. }
                | DbError::VatTransitionPeriodFiled { .. }
                | DbError::VatRateFrozen { .. }) => {
                    let body = serde_json::json!({
                        "error": {
                            "code": e.error_code(),
                            "message": vat_freeze_message(&e).unwrap_or_default(),
                            "details": vat_freeze_details(&e),
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 36-16a (#1167) — changer le compte analytique d'écritures
                // d'une période close : `409` à l'Administrateur en session (il
                // confirme), `403` à tout autre auteur. Les mêmes `details`, pour
                // que l'écran nomme l'exercice, la borne du verrou et le nombre
                // d'écritures.
                DbError::ProjectReassignmentClosedPeriod(exposure) => closed_period_response(
                    &exposure,
                    ClosedPeriodRefusal::ProjectReassignment,
                    false,
                ),
                DbError::ProjectReassignmentClosedPeriodAdminOnly(exposure) => {
                    closed_period_response(
                        &exposure,
                        ClosedPeriodRefusal::ProjectReassignment,
                        true,
                    )
                }
                // Story 82-2a (AC-5) — le geste « attributs de ligne » sur une
                // écriture d'une période close : même régime, mêmes `details`.
                DbError::LineAttributesClosedPeriod(exposure) => {
                    closed_period_response(&exposure, ClosedPeriodRefusal::LineAttributes, false)
                }
                DbError::LineAttributesClosedPeriodAdminOnly(exposure) => {
                    closed_period_response(&exposure, ClosedPeriodRefusal::LineAttributes, true)
                }
                // Story 82-2a (AC-1, AC-5) — un `lineId` qui n'est pas une ligne
                // de l'écriture : refus de forme, jugé sous verrou ; `details.line`
                // = rang de l'élément dans `lines` de la requête.
                DbError::LineAttributesUnknownLine { position } => coded_response(
                    StatusCode::BAD_REQUEST,
                    "VALIDATION_ERROR",
                    format!(
                        "ligne {position} : lines[{}].lineId n'est pas une ligne de cette écriture",
                        position.saturating_sub(1)
                    ),
                    unknown_line_details(position),
                ),
                // Story 82-3b (AC-2, AC-4) — les refus du recodage : le `400` de
                // la lecture hors borne, et la défense d'un refus d'élément qui
                // s'échapperait du lot. Une table, `vat_recoding_db_refusal`.
                e @ DbError::VatRecodingRefused(_) => {
                    let (status, code, message, details) = vat_recoding_db_refusal(&e)
                        .expect("vat_recoding_db_refusal couvre VatRecodingRefused");
                    coded_response(status, code, message, details)
                }
                // Story 84-1 (AC-7, C-1-17) — le bras générique des refus d'un
                // décompte de TVA : une table, `vat_return_db_refusal`.
                e @ DbError::VatReturnRefused(_) => {
                    let (status, code, message, details) = vat_return_db_refusal(&e)
                        .expect("vat_return_db_refusal couvre VatReturnRefused");
                    coded_response(status, code, message, details)
                }
                // Story 43-6 (#823, #1167) — une facture réglée dans un groupe :
                // son écriture porte aussi la banque et les autres factures.
                // Le message vient d'ici ; l'écran l'affiche tel quel.
                DbError::ProjectReassignmentGroupedSettlement {
                    invoice_id,
                    journal_entry_id,
                } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT",
                            "message": t(
                                "error-project-reassignment-grouped-settlement",
                                "Cette facture est réglée par un règlement groupé : son compte analytique ne se change pas. Annulez d’abord le rapprochement de ce règlement.",
                            ),
                            "details": {
                                "invoiceId": invoice_id,
                                "journalEntryId": journal_entry_id,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Story 72-6a (#2083) — un client qui a des factures émises le reste :
                // refus d'état (409) ; le nombre voyage dans `details`, l'écran le
                // dit sous la case.
                DbError::ContactClientHasInvoices { count } => {
                    let body = serde_json::json!({
                        "error": {
                            "code": "CONTACT_CLIENT_HAS_INVOICES",
                            "message": t(
                                "error-contact-client-has-invoices",
                                "Ce contact a des factures émises : il reste client.",
                            ),
                            "details": { "invoiceCount": count },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                // Réactivation d'un contact archivé (#2304) — un contact actif porte son
                // numéro de client : même code que le doublon à la saisie, et le
                // porteur nommé dans le message et dans `details`.
                DbError::ContactClientNumberTaken {
                    contact_id,
                    contact_name,
                    client_number,
                } => {
                    let fallback = format!(
                        "Ce contact ne peut pas être réactivé : le contact actif « {contact_name} » porte le même numéro de client ({client_number}). Utilisez « {contact_name} », ou changez d’abord son numéro."
                    );
                    let mut args = FluentArgs::new();
                    args.set("name", contact_name.clone());
                    args.set("number", client_number.clone());
                    let body = serde_json::json!({
                        "error": {
                            "code": "CLIENT_NUMBER_ALREADY_EXISTS",
                            "message": t_args(
                                "error-contact-reactivate-client-number-taken",
                                &fallback,
                                &args,
                            ),
                            "details": {
                                "contactId": contact_id,
                                "contactName": contact_name,
                                "clientNumber": client_number,
                            },
                        }
                    });
                    (StatusCode::CONFLICT, Json(body)).into_response()
                }
                DbError::IllegalStateTransition(m) => {
                    tracing::warn!("illegal state: {m}");
                    build_response(
                        StatusCode::CONFLICT,
                        "ILLEGAL_STATE_TRANSITION",
                        &t("error-illegal-state", "Transition d'état interdite"),
                    )
                }
                DbError::FiscalYearClosed => build_response(
                    StatusCode::BAD_REQUEST,
                    "FISCAL_YEAR_CLOSED",
                    &t(
                        "error-fiscal-year-closed-generic",
                        "L'exercice comptable est clôturé — aucune écriture ne peut y être ajoutée, modifiée ou supprimée (CO art. 957-964). Pour pouvoir y écrire, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
                    ),
                ),
                DbError::InactiveOrInvalidAccounts => build_response(
                    StatusCode::BAD_REQUEST,
                    "INACTIVE_OR_INVALID_ACCOUNTS",
                    &t(
                        "error-inactive-accounts",
                        "Un ou plusieurs comptes sont archivés ou invalides.",
                    ),
                ),
                // Story 36-19 (#1200, C-36-19-8) — aucune route ne l'atteint : la
                // finalisation convertit elle-même ce refus, en nommant chaque
                // réglage en défaut. Ce bras, exigé par le match exhaustif, rend
                // un message générique traduit, sous le code de ce refus.
                DbError::DefaultInvoiceAccountsUnavailable(_) => build_response(
                    StatusCode::BAD_REQUEST,
                    "VALIDATION_ERROR",
                    &t(
                        "error-default-invoice-accounts-unavailable",
                        "Les comptes par défaut de facturation ne sont pas utilisables : terminez leur désignation dans Administration → Facturation.",
                    ),
                ),
                // Story 15-5a (#429, choix C3/C16/C18/C29) — un compte de la
                // société, actif, mais non imputable. Le message NOMME les
                // comptes et la cause ; le détail est celui du jumeau
                // `ACCOUNT_ARCHIVED`, construit par l'accesseur unique
                // `NonPostableAccounts::details()`.
                //
                // ⚠️ `count` est passé comme NOMBRE Fluent : en chaîne, le
                // sélecteur `[one]` ne s'appliquerait jamais et le singulier
                // retomberait sur `*[other]`. La clé est inscrite à
                // `SELECTEURS_RESOLUS_COTE_SERVEUR` (kesh-i18n) : elle n'est
                // résolue qu'ici, avec ses arguments.
                DbError::AccountsNotPostable(accounts) => {
                    let numbers = accounts.numbers().join(", ");
                    let count = accounts.len();
                    let fallback = if count == 1 {
                        format!(
                            "Le compte {numbers} n’est pas imputable (compte de regroupement, de résultat ou de clôture) : choisissez un compte imputable."
                        )
                    } else {
                        format!(
                            "Les comptes {numbers} ne sont pas imputables (comptes de regroupement, de résultat ou de clôture) : choisissez des comptes imputables."
                        )
                    };
                    account_not_postable_response(
                        "error-account-not-postable",
                        &fallback,
                        &accounts,
                    )
                }
                // Story 15-5d (#429, choix C28, C36) — un compte DÉSIGNÉ dans les
                // réglages de facturation (créance, TVA due, créanciers, TVA
                // récupérable) est devenu non imputable et un flux veut y écrire.
                // Même code et même détail que le bras précédent (un seul contrat
                // pour l'intégrateur) ; le message dit OÙ agir et QUI peut le
                // faire — la validation et la saisie fournisseur sont ouvertes au
                // Comptable, la page des réglages à l'Admin seul.
                //
                // ⚠️ `count` en NOMBRE Fluent, comme ci-dessus ; clé inscrite à
                // `SELECTEURS_RESOLUS_COTE_SERVEUR` (kesh-i18n).
                DbError::DesignatedAccountsNotPostable(accounts) => {
                    let numbers = accounts.numbers().join(", ");
                    let count = accounts.len();
                    let fallback = if count == 1 {
                        format!(
                            "Le compte {numbers}, désigné dans Administration → Facturation, n’est pas imputable (compte de regroupement, de résultat ou de clôture) : un administrateur doit y désigner à sa place un compte imputable."
                        )
                    } else {
                        format!(
                            "Les comptes {numbers}, désignés dans Administration → Facturation, ne sont pas imputables (comptes de regroupement, de résultat ou de clôture) : un administrateur doit y désigner à leur place des comptes imputables."
                        )
                    };
                    account_not_postable_response(
                        "error-designated-account-not-postable",
                        &fallback,
                        &accounts,
                    )
                }
                // Story 35-3 (#537) — un compte DÉSIGNÉ dans les réglages de
                // facturation n'a plus le TYPE que son réglage exige (retypé après
                // sa désignation) et une écriture veut y passer : la validation
                // d'une facture ou d'une facture fournisseur (le solde du reste
                // ne le rend plus depuis la Story 85-1 : il lit la TVA sur
                // l'écriture de vente). Code propre, et non
                // `INACTIVE_OR_INVALID_ACCOUNTS`, anonyme : le compte vient des
                // réglages, non de la requête, et le Comptable qui agit doit
                // savoir lequel et où le faire corriger. Bras générique, quelle
                // que soit la route : la phrase d'action est neutre (D4).
                DbError::DesignatedAccountsWrongType(accounts) => {
                    designated_account_wrong_type_response(&accounts)
                }
                // Story 35-1 (#948, D4, D5) — le numéro d'une facture ou d'un avoir
                // ne peut pas être produit par le format des réglages. Jusqu'à la
                // v0.17.6 : `500 INTERNAL_ERROR` (rendu) ou `409 RESOURCE_CONFLICT`
                // (numéro déjà attribué).
                DbError::NumberFormatUnrenderable {
                    document,
                    cause,
                    format,
                    fiscal_year_name,
                    number,
                } => number_format_unrenderable_response(
                    document,
                    cause,
                    &format,
                    &fiscal_year_name,
                    number.as_deref(),
                ),
                // Story 25-4-c3-b (#476) — un écart d'arrondi à écrire, et pas de
                // compte utilisable pour le recevoir. Le message dit OÙ agir.
                // Story 25-4-c4-a : le message suit le CONTEXTE — une pièce émise
                // arrondie à 5 centimes n'est pas un paiement.
                DbError::RoundingAccountNotConfigured { context } => {
                    let (key, fallback) = match context {
                        kesh_db::errors::RoundingContext::Payment => (
                            "error-rounding-account-not-configured",
                            "Ce paiement solde la facture au centime, mais aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation.",
                        ),
                        kesh_db::errors::RoundingContext::Issuance => (
                            "error-rounding-account-not-configured-issuance",
                            "Le total de cette pièce diffère de la somme de ses lignes (arrondi à 5 centimes, ou montant d’une facture émise ailleurs), mais aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation.",
                        ),
                    };
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "ROUNDING_ACCOUNT_NOT_CONFIGURED",
                        &t(key, fallback),
                    )
                }
                // Story 25-4-d2a (#384) — le compte de la nature d'un solde : un
                // message par nature, qui nomme le réglage à remplir.
                DbError::WriteOffAccountNotConfigured { nature } => {
                    let (key, fallback) = match nature {
                        "discount" => (
                            "error-write-off-account-not-configured-discount",
                            "Aucun compte d'escompte utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation, section Solde du reste.",
                        ),
                        "bank_fees" => (
                            "error-write-off-account-not-configured-bank-fees",
                            "Aucun compte de frais bancaires utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation, section Solde du reste.",
                        ),
                        "bad_debt" => (
                            "error-write-off-account-not-configured-bad-debt",
                            "Aucun compte de pertes sur créances utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation, section Solde du reste.",
                        ),
                        _ => (
                            "error-write-off-account-not-configured-rounding",
                            "Aucun compte de différences d'arrondi utilisable n'est désigné : un administrateur doit en désigner un dans Administration → Facturation.",
                        ),
                    };
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "WRITE_OFF_ACCOUNT_NOT_CONFIGURED",
                        &t(key, fallback),
                    )
                }
                // Story 67-1a (#401) — frais de rappel encaissés : le compte de
                // produit n'est pas désigné (règlement avec excédent), le compte
                // proposé est inutilisable (réglages), ou les frais sont déjà
                // encaissés (annulation d'un rappel).
                DbError::DunningFeeAccountNotConfigured => build_response(
                    StatusCode::BAD_REQUEST,
                    "DUNNING_FEE_ACCOUNT_NOT_CONFIGURED",
                    &t(
                        "error-dunning-fee-account-not-configured",
                        "Ce paiement dépasse le reste dû et porte des frais de rappel, mais aucun compte de produit des frais de rappel utilisable n'est désigné : un administrateur doit en désigner un dans Paramètres → Rappels débiteurs.",
                    ),
                ),
                // Story 90-3 (#1876) — des frais de rappel ne s'enregistrent pas
                // sans compte de produit des frais utilisable (niveaux, effacement).
                DbError::DunningFeeAccountRequired => build_response(
                    StatusCode::BAD_REQUEST,
                    "DUNNING_FEE_ACCOUNT_REQUIRED",
                    &t(
                        "error-dunning-fee-account-required",
                        "Des frais de rappel exigent un compte de produit des frais de rappel utilisable : désignez un compte utilisable dans la section « Compte de produit des frais de rappel », ou ramenez d'abord les frais à 0.00.",
                    ),
                ),
                DbError::DunningFeeAccountInvalid { .. } => build_response(
                    StatusCode::BAD_REQUEST,
                    "DUNNING_FEE_ACCOUNT_INVALID",
                    &t(
                        "error-dunning-fee-account-invalid",
                        "Ce compte ne peut pas recevoir les frais de rappel : il doit être un compte de produit actif, imputable, en francs suisses, et différent du compte de créance.",
                    ),
                ),
                DbError::ReminderFeeCollected { .. } => build_response(
                    StatusCode::CONFLICT,
                    "REMINDER_FEE_COLLECTED",
                    &t(
                        "error-reminder-fee-collected",
                        "Les frais de rappel de cette facture sont encaissés : annulez d'abord l'encaissement, puis le rappel.",
                    ),
                ),
                // Story 16-1a (#152) — comptes de produit de ligne de facture.
                // Le générique `INACTIVE_OR_INVALID_ACCOUNTS` ci-dessus ne nomme
                // aucune ligne ; sur une facture pouvant en porter 200, ce
                // n'est pas actionnable. On compose ici un message qui les
                // nomme toutes, à partir du détail structuré remonté par le
                // repository.
                DbError::InvalidRevenueAccounts(rejected) => {
                    let detail = format_rejected_revenue_accounts(&rejected);
                    let fallback = format!("Compte de produit invalide — {detail}");
                    let mut args = FluentArgs::new();
                    args.set("detail", detail.clone());
                    let msg = t_args("invoice-line-revenue-account-invalid", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "INVOICE_LINE_REVENUE_ACCOUNT_INVALID",
                            "message": msg,
                            "details": {
                                "rejected": rejected.iter().map(|r| serde_json::json!({
                                    "lineNumber": r.line_number,
                                    "accountId": r.account_id,
                                    "accountNumber": r.account_number,
                                    "reason": revenue_account_rejection_code(r.reason),
                                })).collect::<Vec<_>>(),
                            },
                        }
                    });
                    (StatusCode::BAD_REQUEST, Json(body)).into_response()
                }
                // Story 16-1a (D5-bis) — l'avoir ne peut pas contre-passer sur
                // un compte archivé. Message nommant ligne et compte : la
                // correction est de réactiver le compte, l'utilisateur doit
                // savoir lequel.
                DbError::CreditNoteRevenueAccountsArchived(rejected) => {
                    let detail = format_rejected_revenue_accounts(&rejected);
                    let fallback = format!(
                        "Impossible d'émettre l'avoir — {detail}. Réactivez le ou les comptes concernés."
                    );
                    let mut args = FluentArgs::new();
                    args.set("detail", detail.clone());
                    let msg = t_args("credit-note-revenue-account-archived", &fallback, &args);
                    let body = serde_json::json!({
                        "error": {
                            "code": "CREDIT_NOTE_REVENUE_ACCOUNT_ARCHIVED",
                            "message": msg,
                            "details": {
                                // `reason` est exposé ici comme sur le chemin
                                // facture : la structure transportée est la même
                                // (`RejectedRevenueAccount`), et un client qui
                                // écrit un gestionnaire générique sur
                                // `details.rejected[]` doit trouver le même jeu
                                // de clés des deux côtés (revue 16-1a passe 2).
                                "rejected": rejected.iter().map(|r| serde_json::json!({
                                    "lineNumber": r.line_number,
                                    "accountId": r.account_id,
                                    "accountNumber": r.account_number,
                                    "reason": revenue_account_rejection_code(r.reason),
                                })).collect::<Vec<_>>(),
                            },
                        }
                    });
                    (StatusCode::BAD_REQUEST, Json(body)).into_response()
                }
                DbError::DateOutsideFiscalYear => build_response(
                    StatusCode::BAD_REQUEST,
                    "DATE_OUTSIDE_FISCAL_YEAR",
                    &t(
                        "error-date-outside-fiscal-year-generic",
                        "La date n'est pas dans l'exercice courant de cette écriture.",
                    ),
                ),
                DbError::FiscalYearInvalid => build_response(
                    StatusCode::BAD_REQUEST,
                    "FISCAL_YEAR_INVALID",
                    &t(
                        "error-fiscal-year-invalid",
                        "Aucun exercice ouvert ne couvre cette date.",
                    ),
                ),
                DbError::ConfigurationRequired(field) => {
                    tracing::warn!("configuration required: {field}");
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "CONFIGURATION_REQUIRED",
                        &t(
                            "error-configuration-required",
                            "Configuration incomplète : configurez les paramètres de facturation avant de valider.",
                        ),
                    )
                }
                DbError::InvalidInput(code) => {
                    tracing::warn!("invalid input: {code}");
                    // Dispatch vers une clé FTL dédiée selon le code métier.
                    // H2 (review pass 1 G2) : pour les codes connus, on résout
                    // la clé i18n spec.
                    //
                    // ⚠️ **Story 24-3 (#372) : `paidAtBeforeInvoiceDate` →
                    // `settledOnBeforeInvoiceDate`.** L'ancien code n'était émis
                    // que par `mark_as_paid`, supprimé ; le laisser aurait laissé
                    // une branche morte et une clé FTL que personne ne demande —
                    // l'angle mort exact décrit au `CLAUDE.md`, qu'aucune garde
                    // ne voit dans ce sens-là.
                    let (key, default): (String, &str) = match code.as_str() {
                        "settledOnBeforeInvoiceDate" => (
                            // Story 116-1 : un texte vrai pour une facture ordinaire (un
                            // jour) comme pour un loyer (un mois), pour un règlement comme
                            // pour un solde du reste.
                            "invoice-error-settled-on-too-early".to_string(),
                            "La date précède de trop celle de la facture.",
                        ),
                        // Story 25-4-d2a (#384, #490) — le solde du reste.
                        "nothingToWriteOff" => (
                            "invoice-error-nothing-to-write-off".to_string(),
                            "Il ne reste rien à solder sur cette facture.",
                        ),
                        "writeOffRoundingTooLarge" => (
                            "invoice-error-write-off-rounding-too-large".to_string(),
                            "Un reste d'arrondi ne dépasse pas 5 centimes : choisissez une autre nature pour solder ce reste.",
                        ),
                        "invoiceAlreadyPaid" => (
                            "invoice-error-already-paid".to_string(),
                            "Cette facture est déjà payée : il n'y a rien à solder.",
                        ),
                        // N2 (review pass 3 B) : code "paidAtFuture" supprimé —
                        // `paid_at` peut être dans le futur (date d'exécution bancaire).
                        "alreadyUnpaid" => (
                            "invoice-error-already-unpaid".to_string(),
                            "Cette facture n'est pas marquée payée.",
                        ),
                        // Story 16-1a (D4-bis) — pièce entièrement à zéro.
                        // Avant cette story, le cas produisait un 500 SQL sur
                        // `chk_jel_debit_credit_exclusive`.
                        "invoiceTotalZero" => (
                            "invoice-error-total-zero".to_string(),
                            "Cette facture est d'un montant total nul : elle ne peut pas être validée. Renseignez au moins une ligne avec un prix unitaire supérieur à zéro.",
                        ),
                        "creditNoteTotalZero" => (
                            "credit-note-error-total-zero".to_string(),
                            "Cette facture est d'un montant total nul : aucun avoir ne peut être émis.",
                        ),
                        // Story 24-4c (#380) — le verrou de période. ⛔ Sans ces
                        // deux entrées, les refus de `lock_books` / `unlock_books`
                        // retomberaient sur « Entrée invalide » : le geste que la
                        // garde existe pour rattraper recevrait un message qui ne
                        // dit ni la date, ni la raison, ni quoi faire.
                        "booksLockBoundNotPast" => (
                            "settings-books-lock-bound-not-past".to_string(),
                            "La borne du verrou doit être antérieure à aujourd'hui : verrouiller le jour même refuserait toute correction faite aujourd'hui.",
                        ),
                        "booksUnlockMotifRequired" => (
                            "settings-books-lock-motif-required".to_string(),
                            "Un motif est obligatoire pour déverrouiller.",
                        ),
                        // Story 88-1a — les refus de valeur du gel de compte
                        // (`accounts::freeze`, `accounts::unfreeze`).
                        "accountFreezeNothingToDo" => (
                            "accounts-error-freeze-nothing-to-do".to_string(),
                            "Aucune borne à poser ou à lever : indiquez au moins une date.",
                        ),
                        "accountFreezeBoundNotPast" => (
                            "accounts-error-freeze-bound-not-past".to_string(),
                            "La date du gel doit être antérieure à aujourd'hui : geler le jour même refuserait toute correction faite aujourd'hui.",
                        ),
                        "accountUnfreezeMotifRequired" => (
                            "accounts-error-unfreeze-motif-required".to_string(),
                            "Un motif est obligatoire pour lever un gel.",
                        ),
                        // B13 (review pass 1 G2 B) : whitelist stricte —
                        // un code non listé ne doit PAS construire dynamiquement
                        // une clé FTL (potentielle pollution si le code provient
                        // d'une couche non fiable). Fallback sur clé générique.
                        _ => {
                            tracing::warn!("invalid input code unknown to dispatch: {code}");
                            ("error-invalid-input-generic".to_string(), "Entrée invalide")
                        }
                    };
                    build_response(StatusCode::BAD_REQUEST, "INVALID_INPUT", &t(&key, default))
                }
                DbError::ConnectionUnavailable(m) => {
                    tracing::warn!("db connection unavailable: {m}");
                    build_response(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "SERVICE_UNAVAILABLE",
                        &t(
                            "error-service-unavailable",
                            "Service temporairement indisponible",
                        ),
                    )
                }
                DbError::Invariant(m) => {
                    tracing::error!("db invariant violated: {m}");
                    build_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "INTERNAL_ERROR",
                        &t("error-internal", "Erreur interne"),
                    )
                }
                // Story 12-5c (D2) — donnée trop longue / hors plage (MariaDB
                // 1406/1264). Le service d'import 12-5c intercepte ce variant
                // AVANT qu'il devienne une `AppError` (→ `failed[]` per-fichier,
                // HTTP 200). Si malgré tout il atteint le mapping HTTP global
                // (autre chemin), c'est une donnée d'entrée invalide → 400 (PAS
                // un 500 : la requête est en faute, pas le serveur).
                DbError::DataLengthOrRange(m) => {
                    tracing::warn!("data too long / out of range: {m}");
                    build_response(
                        StatusCode::BAD_REQUEST,
                        "DATA_LENGTH_OR_RANGE",
                        &t(
                            "error-data-length-or-range",
                            "Une valeur fournie est trop longue ou hors plage.",
                        ),
                    )
                }
                DbError::Sqlx(e) => {
                    tracing::error!("sqlx: {e}");
                    build_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "INTERNAL_ERROR",
                        &t("error-internal", "Erreur interne"),
                    )
                }
            },
        }
    }
}

/// Story 25-3-b (#418) — le texte d'un motif de dé-rapprochement refusé, un
/// par variante de [`SettlementCancelBlocker`] : clé FTL de la famille
/// `reconciliation-cancel-blocked-*` et repli en dur, **mot pour mot** le FTL
/// fr-CH. ⛔ Les clés sont celles de l'écran (`features/reconciliation/`) : un
/// seul texte par motif.
fn reconciliation_cancel_blocked_text(
    blocker: SettlementCancelBlocker,
) -> (&'static str, &'static str) {
    match blocker {
        SettlementCancelBlocker::BankTransactionNotReconciled => (
            "reconciliation-cancel-blocked-not-reconciled",
            "Cette transaction bancaire n'est pas rapprochée : il n'y a pas de rapprochement à annuler.",
        ),
        SettlementCancelBlocker::InvoiceCredited => (
            "reconciliation-cancel-blocked-credited",
            "La facture de ce rapprochement a été créditée par un avoir : son règlement reste ouvert au compte débiteurs, il ne s'annule pas.",
        ),
        SettlementCancelBlocker::WriteOffExists => (
            "reconciliation-cancel-blocked-written-off",
            "Le reste de la facture de ce rapprochement a été soldé : annulez d'abord le solde.",
        ),
        // Inatteignable : le classement ne reconnaît un règlement fournisseur
        // que sur une facture `paid`, verrouillée par sa lecture (Story 30-1a,
        // AC-a1) — le rang 1 ne peut donc pas naître ici ; le `match` reste
        // exhaustif.
        SettlementCancelBlocker::SupplierInvoiceNotPaid => (
            "supplier-invoices-settlement-cancel-blocked-not-paid",
            "Cette facture fournisseur n'est pas payée : il n'y a pas de règlement à annuler.",
        ),
        SettlementCancelBlocker::FiscalYearClosed => (
            "reconciliation-cancel-blocked-fiscal-year-closed",
            "Ce rapprochement appartient à un exercice clôturé : pour pouvoir l'annuler, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
        ),
        SettlementCancelBlocker::DocumentLetteringInClosedPeriods => (
            "reconciliation-cancel-blocked-lettering-closed",
            "Ce rapprochement est lettré avec sa facture, et toutes les lignes de ce lettrage sont dans une période close : il est figé. Pour pouvoir l'annuler, prenez la date la plus récente du lettrage (en général celle du dernier règlement) : si elle est sous le verrou de période, un administrateur doit faire reculer le verrou avant elle ; et si son exercice est suivi d'un exercice clôturé, ou clôturé lui-même, il doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
        ),
        SettlementCancelBlocker::MatchedBankTransaction => (
            "reconciliation-cancel-blocked-bank-match",
            "L'écriture de ce rapprochement est aussi rapprochée d'une autre transaction bancaire : annulez d'abord cet autre rapprochement.",
        ),
        SettlementCancelBlocker::AccountArchived => (
            "reconciliation-cancel-blocked-account-archived",
            "Un compte de l'écriture de ce rapprochement a été archivé : réactivez-le pour pouvoir annuler le rapprochement.",
        ),
        // Story 53-6a (#1674, D5) — ATTEIGNABLE dans cette famille : les
        // dé-rapprochements groupés (R4, R5) refusent eux-mêmes tout motif de la
        // queue, celui-ci compris (`409 PERIOD_LOCKED`, sans `details`) ; pour
        // les autres bras, c'est le socle qui le refuse au clic (`400`). Sans
        // variable : l'écran ajoute la borne (`cancelBlockedLabel`).
        SettlementCancelBlocker::PeriodLocked => (
            "reconciliation-cancel-blocked-period-locked",
            "L'écriture de ce rapprochement est dans une période verrouillée : pour pouvoir l'annuler, un administrateur doit faire reculer le verrou avant sa date.",
        ),
        // Story 85-5 (revue de code P3, M1) — atteignable comme `PeriodLocked`
        // (les dé-rapprochements groupés refusent eux-mêmes tout motif de la queue).
        SettlementCancelBlocker::VatPeriodFiled => (
            "reconciliation-cancel-blocked-vat-period-filed",
            "L'écriture de ce rapprochement porte de la TVA codée dans une période de TVA déposée : il ne s'annule pas. Corrigez par une écriture datée d'une période ouverte, ou demandez à un administrateur de rouvrir le décompte.",
        ),
        // Inatteignable pour le dé-rapprochement depuis la Story 53-6a : la
        // contre-passation est datée de l'écriture, dont l'exercice, ouvert,
        // couvre la date. Clé et repli conservés, le `match` reste exhaustif
        // (la variante sert encore les gestes depuis la fiche).
        SettlementCancelBlocker::NoOpenFiscalYearToday => (
            "reconciliation-cancel-blocked-no-fiscal-year",
            "Aucun exercice ouvert ne couvre la date du jour : créez-le pour pouvoir annuler ce rapprochement.",
        ),
        // Motifs propres à l'annulation d'une facture fournisseur : jamais
        // produits par un dé-rapprochement ; le `match` reste exhaustif.
        SettlementCancelBlocker::SupplierInvoiceDraft
        | SettlementCancelBlocker::SupplierInvoiceCancelled
        | SettlementCancelBlocker::SupplierInvoiceInPaymentBatch
        | SettlementCancelBlocker::SupplierInvoicePaidWithVatTransfer
        | SettlementCancelBlocker::VatTransitionPostedForPiece => {
            supplier_invoice_cancel_blocked_text(blocker)
        }
    }
}

/// Story 87-3a (AC-16) — clé FTL et repli fr-CH de
/// `VAT_TRANSITION_NOT_APPLICABLE`, un message par valeur de `details.reason`.
fn vat_transition_not_applicable_text(reason: &str) -> (&'static str, &'static str) {
    match reason {
        "year_not_set" => (
            "vat-transitions-not-applicable-year-not-set",
            "L’année n’a pas de réglage TVA : réglez-la d’abord (Paramètres TVA).",
        ),
        "previous_year_not_set" => (
            "vat-transitions-not-applicable-previous-year-not-set",
            "L’année précédente n’a pas de réglage TVA : sans elle, Kesh ne sait pas s’il y a un changement de mode.",
        ),
        "same_consideration" => (
            "vat-transitions-not-applicable-same-consideration",
            "Le mode de décompte est le même que l’année précédente : il n’y a aucune correction à passer.",
        ),
        "method_not_served" => (
            "vat-transitions-not-applicable-method-not-served",
            "Kesh ne propose pas encore les corrections d’un changement de méthode, ni celles d’une année hors méthode effective.",
        ),
        _ => (
            "vat-transitions-not-applicable-not-registered-at-date",
            "La société n’est pas inscrite à la TVA au 1er janvier de l’année : aucune correction ne se confirme.",
        ),
    }
}

/// Story 87-3a (AC-16) — le message du refus `VAT_TRANSITION_POSTED_FOR_PIECE`,
/// **un texte par geste**, chaque clé dans la famille serveur de son geste (les
/// deux premières partagées avec l'écran, 87-3b) ; les replis disent mot pour mot
/// le FTL fr-CH.
fn vat_transition_posted_message(
    geste: &kesh_db::repositories::vat_mode_transitions::GesteSurPiece,
) -> String {
    use kesh_db::repositories::vat_mode_transitions::GesteSurPiece as G;
    let (key, fallback) = match geste {
        G::Reglement(a) => return message_avant_transition(a),
        G::AnnulationFournisseur => supplier_invoice_cancel_blocked_text(
            SettlementCancelBlocker::VatTransitionPostedForPiece,
        ),
        G::BrouillonFournisseur => (
            "error-supplier-invoice-unvalidate-blocked-vat-transition-posted-for-piece",
            "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord.",
        ),
        G::DevalidationFacture => (
            "error-invoice-unvalidate-blocked-vat-transition-posted-for-piece",
            "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture. Émettez un avoir, ou contre-passez d'abord la transition.",
        ),
        G::Avoir(a) => return message_avoir_avant_transition(a),
        G::AvoirSansCode => (
            "error-credit-note-without-code-after-vat-transition",
            "Kesh ne peut pas corriger la TVA de cette facture : à cette date, il écrirait l'avoir sans code TVA. Vérifiez que les codes TVA de la facture sont actifs, que le compte de TVA a son rôle et que la méthode de l'année est la méthode effective ; sinon, faites vérifier ce point.",
        ),
    };
    t(key, fallback)
}

/// Story 87-7c (AC-2) — les `details` de `VAT_TRANSITION_POSTED_FOR_PIECE` : la
/// seule source pour la réponse HTTP, le `failed[]` du rapprochement et le refus
/// d'un groupe. `pieceLabel` et `notBefore` : pour un règlement ou un solde.
pub(crate) fn vat_transition_posted_details(
    piece: kesh_db::repositories::vat_transfert::PieceRef,
    journal_entry_ids: &[i64],
    avant: Option<&kesh_db::repositories::vat_mode_transitions::AvantTransition>,
) -> serde_json::Value {
    let pt = kesh_db::repositories::vat_mode_transitions::piece_transition(piece);
    let mut v = serde_json::json!({
        "pieceKind": pt.genre.as_str(),
        "pieceId": pt.id,
        "journalEntryIds": journal_entry_ids,
    });
    if let (Some(a), Some(o)) = (avant, v.as_object_mut()) {
        o.insert("pieceLabel".into(), a.piece_label.clone().into());
        o.insert("notBefore".into(), a.not_before.to_string().into());
    }
    v
}

/// Story 87-7c (AC-2) — le message d'un règlement ou d'un solde daté d'avant la
/// transition de sa facture.
fn message_avant_transition(
    a: &kesh_db::repositories::vat_mode_transitions::AvantTransition,
) -> String {
    let (piece, date) = (a.piece_label.clone(), kesh_i18n::format_date(&a.not_before));
    let mut args = FluentArgs::new();
    args.set("piece", piece.clone());
    args.set("date", date.clone());
    t_args(
        "error-settlement-before-vat-transition",
        &format!(
            "La facture {piece} a été reprise par la transition TVA du {date}, et cette opération est datée d'avant. Contre-passez d'abord l'écriture de transition de cette facture, puis enregistrez l'opération à sa vraie date."
        ),
        &args,
    )
}

/// Story 87-7b2 (AC-4) — le message d'un avoir daté d'avant la transition.
fn message_avoir_avant_transition(
    a: &kesh_db::repositories::vat_mode_transitions::AvantTransition,
) -> String {
    let date = kesh_i18n::format_date(&a.not_before);
    let mut args = FluentArgs::new();
    args.set("date", date.clone());
    t_args(
        "error-credit-note-before-vat-transition",
        &format!(
            "Une transition TVA du {date} porte sur cette facture : datez l'avoir de ce jour au plus tôt."
        ),
        &args,
    )
}

/// Clé FTL et repli fr-CH d'un motif qui refuse l'**annulation d'une facture
/// fournisseur** (Story 25-3-c, #454). Mêmes clés que l'écran
/// (`features/supplier-invoices/invoice-cancel.ts`) : un seul texte par motif,
/// et les replis disent **mot pour mot** le FTL fr-CH.
fn supplier_invoice_cancel_blocked_text(
    blocker: SettlementCancelBlocker,
) -> (&'static str, &'static str) {
    match blocker {
        // Story v017-4a (#849, AC-13 ; C-v017-4-42) — même clé que l'écran : un
        // seul texte par motif ; il ne prescrit aucune suppression (un Comptable
        // ou une clé `read-write` ne peut pas supprimer).
        SettlementCancelBlocker::SupplierInvoiceDraft => (
            "supplier-invoices-cancel-blocked-draft",
            "Cette facture est un brouillon : elle ne s'annule pas, car rien n'a été passé au journal.",
        ),
        SettlementCancelBlocker::SupplierInvoiceCancelled => (
            "supplier-invoices-cancel-blocked-cancelled",
            "Cette facture fournisseur est déjà annulée.",
        ),
        SettlementCancelBlocker::FiscalYearClosed => (
            "supplier-invoices-cancel-blocked-fiscal-year-closed",
            "Cette facture appartient à un exercice clôturé : pour pouvoir l'annuler, un administrateur doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
        ),
        SettlementCancelBlocker::DocumentLetteringInClosedPeriods => (
            "supplier-invoices-cancel-blocked-lettering-closed",
            "Cette facture est lettrée avec son paiement, et toutes les lignes de ce lettrage sont dans une période close : il est figé. Pour pouvoir l'annuler, prenez la date la plus récente du lettrage (en général celle du paiement) : si elle est sous le verrou de période, un administrateur doit faire reculer le verrou avant elle ; et si son exercice est suivi d'un exercice clôturé, ou clôturé lui-même, il doit rouvrir les exercices clôturés jusqu'à celui-ci, en commençant par le plus récent.",
        ),
        SettlementCancelBlocker::MatchedBankTransaction => (
            "supplier-invoices-cancel-blocked-bank-match",
            "L'écriture d'achat de cette facture est rapprochée d'une transaction bancaire : annulez d'abord ce rapprochement.",
        ),
        SettlementCancelBlocker::AccountArchived => (
            "supplier-invoices-cancel-blocked-account-archived",
            "Un compte de l'écriture d'achat de cette facture a été archivé : réactivez-le pour pouvoir annuler la facture.",
        ),
        // Inatteignable depuis la Story 63-1 (D7) : l'annulation d'une facture
        // est datée de l'achat, dont l'exercice, ouvert, couvre la date ; clé et
        // repli gardés (issue #1759).
        SettlementCancelBlocker::NoOpenFiscalYearToday => (
            "supplier-invoices-cancel-blocked-no-fiscal-year",
            "Aucun exercice ouvert ne couvre la date du jour : créez-le pour pouvoir annuler cette facture.",
        ),
        // Story 63-1 (#1754, D5) — la clé de l'écran. ⚠️ Inatteignable ICI : la
        // liste fermée de `cancel_in_tx` ne l'admet pas, et c'est le SOCLE qui
        // refuse ce rang au clic (`400 PERIOD_LOCKED`) ; la lecture l'annonce
        // (`cancelBlockedBy`), avec ce texte.
        SettlementCancelBlocker::PeriodLocked => (
            "supplier-invoices-cancel-blocked-period-locked",
            "L'écriture d'achat de cette facture est dans une période verrouillée : pour pouvoir l'annuler, un administrateur doit faire reculer le verrou avant sa date.",
        ),
        // Story 85-5 (revue de code P3, M1) — même statut que `PeriodLocked`.
        SettlementCancelBlocker::VatPeriodFiled => (
            "supplier-invoices-cancel-blocked-vat-period-filed",
            "L'écriture d'achat de cette facture porte de la TVA codée dans une période de TVA déposée : elle ne s'annule pas. Corrigez par une écriture datée d'une période ouverte, ou demandez à un administrateur de rouvrir le décompte.",
        ),
        SettlementCancelBlocker::SupplierInvoiceInPaymentBatch => (
            "supplier-invoices-cancel-blocked-in-payment-batch",
            "Cette facture figure dans un lot de paiement en cours : annulez d'abord le lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture du lot.",
        ),
        // Story 87-2b (AC-9, AC-15) — la facture payée en contre-prestations
        // reçues : le paiement a déduit l'impôt préalable ; il s'annule d'abord.
        SettlementCancelBlocker::SupplierInvoicePaidWithVatTransfer => (
            "supplier-invoices-cancel-blocked-paid-with-vat-transfer",
            "Cette facture payée porte de l'impôt préalable déduit par son paiement, ou encore en attente : annulez d'abord ce paiement — ou, s'il est rapproché d'une transaction bancaire, ce rapprochement, et celui du paiement groupé en entier pour un paiement groupé — puis la facture.",
        ),
        // Story 87-3a (AC-11, AC-16) — la facture transitionnée : la clé de
        // l'écran (87-3b, site 7), texte de la fiche.
        SettlementCancelBlocker::VatTransitionPostedForPiece => (
            "supplier-invoices-cancel-blocked-vat-transition-posted-for-piece",
            "Une écriture de transition TVA (art. 106 OTVA) porte sur cette facture : contre-passez-la d'abord.",
        ),
        // Têtes d'autres gestes : jamais produites par l'annulation d'une
        // facture fournisseur ; leurs textes sont les leurs.
        SettlementCancelBlocker::BankTransactionNotReconciled
        | SettlementCancelBlocker::InvoiceCredited
        | SettlementCancelBlocker::WriteOffExists
        | SettlementCancelBlocker::SupplierInvoiceNotPaid => {
            reconciliation_cancel_blocked_text(blocker)
        }
    }
}

/// Story 74-2 (#1596) — repli fr-CH du message du `409
/// RECONCILIATION_ALREADY_POSTED_BY_PROVIDER` (clé
/// `error-reconciliation-already-posted-by-provider`), égal au catalogue.
const REPLI_DEJA_PASSE_PAR_PRESTATAIRE: &str = "La réception de ce versement est déjà comptabilisée : l’écriture du versement, passée par la revue de son prestataire, est rapprochée de son côté prestataire. Rattachez cette transaction à cette écriture (« Rattacher à une écriture existante ») au lieu d’en passer une seconde.";

/// #2370 — repli fr-CH du message du `409 RECONCILIATION_POSSIBLY_ALREADY_BOOKED`
/// (clé `reconciliation-failed-possibly-already-booked`, celle de l'écran), égal
/// au catalogue.
const REPLI_PEUT_ETRE_DEJA_COMPTABILISEE: &str = "Rien n’a été enregistré : une écriture qui ressemble à cette transaction existe déjà. Si c’est le même mouvement, rattachez la transaction à cette écriture (« Rattacher à une écriture existante »). Sinon, refaites le geste depuis sa ligne et confirmez.";

/// Le texte FR (repli) du refus de la **règle 1** à la saisie — clé
/// `error-supplier-invoice-duplicate` (Story 48-12a, D7) : d'abord « si c'est la
/// même facture », puis le contournement « 15-b ». Le même texte s'affiche à
/// l'écran (48-12b).
const SUPPLIER_INVOICE_DUPLICATE_FR: &str = "Une facture de ce fournisseur porte déjà ce numéro pour la même année. Si c’est la même facture, ne l’enregistrez pas une seconde fois. Si le fournisseur a recommencé sa numérotation en cours d’année, ajoutez un caractère au numéro, par exemple « 15-b ».";

/// Le texte FR (repli) du refus de la **règle 2** à la saisie — clé
/// `error-supplier-invoice-probable-duplicate` (Story 48-12a, D7).
const SUPPLIER_INVOICE_PROBABLE_DUPLICATE_FR: &str = "Une facture de ce fournisseur porte déjà la même date et le même montant. Si c’est la même facture, ne l’enregistrez pas une seconde fois ; sinon, confirmez que ce n’est pas un doublon.";

/// Le texte FR (repli) du refus de doublon à la **dévalidation d'une annulée**,
/// pour les deux règles — clé `error-supplier-invoice-duplicate-unvalidate`
/// (Story 48-12a, D6bis, D7) : sans contournement, sans promesse de
/// suppression.
const SUPPLIER_INVOICE_DUPLICATE_UNVALIDATE_FR: &str = "Une facture équivalente non annulée existe. Repasser celle-ci en brouillon en ferait un doublon : ne le faites que pour la retirer ou la corriger ensuite.";

/// La réponse **409** d'un refus de doublon de facture fournisseur (Story
/// 48-12a, #975, D1, D7) : `details : { supplierInvoiceId, internalNumber,
/// status, confirmable }`, la facture **existante** (à la dévalidation, la
/// facture active qui s'oppose). `confirmable` se **relit** de
/// `DuplicateRule::lifted_by_confirmation(gesture)` (Story 50-solde, #1492 :
/// la règle 2 partout, les deux règles à la dévalidation d'une annulée, D6bis) —
/// cette fonction ne tient aucune table ; le code d'erreur se déduit de la règle.
/// C'est sur `confirmable`, non sur le code, que l'écran décide d'offrir un
/// bouton. Le message ne porte pas le numéro de la facture existante : il est
/// dans `details`.
fn supplier_invoice_duplicate_response(
    existing: &kesh_db::errors::ExistingSupplierInvoice,
    gesture: kesh_db::errors::DuplicateGesture,
    rule: kesh_db::repositories::supplier_invoices::DuplicateRule,
) -> Response {
    use kesh_db::errors::DuplicateGesture;
    use kesh_db::repositories::supplier_invoices::DuplicateRule;
    let code = rule.error_code();
    let confirmable = rule.lifted_by_confirmation(gesture);
    let message = match (gesture, rule) {
        (DuplicateGesture::Unvalidation, _) => t(
            "error-supplier-invoice-duplicate-unvalidate",
            SUPPLIER_INVOICE_DUPLICATE_UNVALIDATE_FR,
        ),
        (DuplicateGesture::Entry, DuplicateRule::SameNumberSameYear) => t(
            "error-supplier-invoice-duplicate",
            SUPPLIER_INVOICE_DUPLICATE_FR,
        ),
        (DuplicateGesture::Entry, DuplicateRule::SameDateSameTotal) => t(
            "error-supplier-invoice-probable-duplicate",
            SUPPLIER_INVOICE_PROBABLE_DUPLICATE_FR,
        ),
    };
    let body = serde_json::json!({
        "error": {
            "code": code,
            "message": message,
            "details": {
                "supplierInvoiceId": existing.id,
                "internalNumber": existing.internal_number,
                "status": existing.status,
                "confirmable": confirmable,
            },
        }
    });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

/// Le texte FR (repli) du refus de doublon à la **saisie d'une écriture** — clé
/// `error-journal-entry-probable-duplicate` (Story 53-1a, D7) ; le même texte
/// s'affiche à l'écran de la saisie. La conversion de devises (Story 53-1b)
/// rend le même code, mais son écran a ses propres textes
/// (`journal-entries-conversion-probable-duplicate-debit`, `-credit`), qui
/// nomment la colonne.
const JOURNAL_ENTRY_PROBABLE_DUPLICATE_FR: &str = "Une écriture identique existe déjà à cette date (même journal, même libellé, mêmes comptes et montants). Si c’est la même, ne l’enregistrez pas une seconde fois ; sinon, confirmez que ce n’est pas un doublon.";

/// La réponse **409** d'un refus de doublon à la saisie d'une écriture (Story
/// 53-1a, #1355, D1, D7) : `details : { journalEntryId, entryNumber, entryDate,
/// confirmable }`, l'écriture **existante** ; `confirmable` vaut toujours `true`
/// (Q4 : deux écritures identiques le même jour sont légitimes).
fn journal_entry_probable_duplicate_response(
    existing: &kesh_db::errors::ExistingJournalEntry,
) -> Response {
    let body = serde_json::json!({
        "error": {
            "code": "JOURNAL_ENTRY_PROBABLE_DUPLICATE",
            "message": t(
                "error-journal-entry-probable-duplicate",
                JOURNAL_ENTRY_PROBABLE_DUPLICATE_FR,
            ),
            "details": {
                "journalEntryId": existing.id,
                "entryNumber": existing.entry_number,
                "entryDate": existing.entry_date,
                "confirmable": true,
            },
        }
    });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

/// Le message d'un motif qui refuse le **repassage en brouillon d'une facture
/// fournisseur** (« dévalidation » ; Story v017-4a, #849, AC-11 ; Story
/// v0172-annulees, #868, AC-8) : il dit **quoi faire d'abord**, et nomme
/// l'objet à défaire — le lot, la transaction bancaire par sa date, l'écriture
/// de paiement par son numéro **et** sa date (le numéro repart à 1 à chaque
/// exercice). Les replis disent mot pour mot le FTL fr-CH ; aucun ne nomme
/// l'état validé « ouverte » (règle Q4). Clés **plates**, aucun sélecteur.
///
/// ⚠️ `t_args` rend le repli **tel quel**, sans substituer ses arguments,
/// quand aucun catalogue n'est chargé : le repli est donc construit par
/// `format!`, arguments déjà en place (patron de
/// [`settlement_counterparty_message`] ; test `supplier_unvalidation_fallbacks_substitute_their_arguments`, M13).
fn supplier_unvalidation_message(
    blocker: kesh_db::errors::SupplierUnvalidationBlocker,
    hint: &kesh_db::errors::SupplierUnvalidationHint,
) -> String {
    use kesh_db::errors::SupplierUnvalidationBlocker as B;
    use kesh_i18n::formatting::format_date;
    let date = |d: Option<chrono::NaiveDate>| d.as_ref().map(format_date).unwrap_or_default();
    let tx_date = date(hint.transaction_date);
    let entry_date = date(hint.entry_date);
    let batch = hint.batch_id.map(|b| b.to_string()).unwrap_or_default();
    let entry = hint.entry_number.map(|n| n.to_string()).unwrap_or_default();
    let mut args = FluentArgs::new();
    args.set("date", tx_date.clone());
    args.set("batch", batch.clone());
    args.set("entry", entry.clone());
    args.set("entryDate", entry_date.clone());
    let (key, fallback) = match blocker {
        B::Paid => (
            "error-supplier-invoice-unvalidate-blocked-paid",
            "Cette facture fournisseur est payée : annulez d'abord son règlement (bouton « Annuler le règlement » de cette fiche), puis repassez-la en brouillon.".to_string(),
        ),
        B::PaidReconciled => (
            "error-supplier-invoice-unvalidate-blocked-paid-reconciled",
            format!(
                "Cette facture fournisseur est payée par la transaction bancaire du {tx_date} : annulez d'abord ce rapprochement, depuis le détail de l'import bancaire — elle redeviendra validée —, puis repassez-la en brouillon."
            ),
        ),
        B::InPaymentBatch => (
            "error-supplier-invoice-unvalidate-blocked-in-payment-batch",
            format!(
                "Cette facture figure dans le lot de paiement n° {batch}, en cours : annulez d'abord ce lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture du lot, dans Paiements fournisseurs. Puis repassez-la en brouillon."
            ),
        ),
        B::DetachedPayment if hint.transaction_date.is_some() => (
            "error-supplier-invoice-unvalidate-blocked-detached-payment-reconciled",
            format!(
                "Cette facture a été annulée alors qu'elle était payée : son paiement (écriture n° {entry} du {entry_date}) est rapproché de la transaction bancaire du {tx_date}. Si ce paiement n'a pas eu lieu, annulez d'abord ce rapprochement, depuis le détail de l'import bancaire — il contre-passera le paiement —, puis repassez la facture en brouillon."
            ),
        ),
        B::DetachedPayment => (
            "error-supplier-invoice-unvalidate-blocked-detached-payment",
            format!(
                "Cette facture a été annulée alors qu'elle était payée : son paiement (écriture n° {entry} du {entry_date}) reste au grand livre. Si ce paiement n'a pas eu lieu, contre-passez-le d'abord depuis sa fiche, puis repassez la facture en brouillon."
            ),
        ),
        B::MatchedBankTransaction => (
            "error-supplier-invoice-unvalidate-blocked-matched",
            format!(
                "L'écriture d'achat de cette facture est rapprochée de la transaction bancaire du {tx_date} : annulez d'abord ce rapprochement, depuis le détail de l'import bancaire, puis repassez la facture en brouillon."
            ),
        ),
    };
    t_args(key, &fallback, &args)
}

/// Clé i18n et repli français du refus « contrepartie = compte soldé »
/// (Story 15-6b, AC2) — **un rôle, une clé**, toutes **plates** : un sélecteur
/// Fluent neuf rougirait `no_new_select_expression_reaches_the_frontend_dictionary`
/// (kesh-i18n), et le dictionnaire du frontend le résoudrait sans argument.
///
/// ⚠️ `t_args` rend le repli **tel quel**, sans les arguments : il est donc
/// construit par `format!`, numéro et facture déjà en place.
fn settlement_counterparty_message(
    account: &str,
    claim: kesh_db::errors::ClaimSide,
    role: kesh_db::errors::SettlementAccountRole,
    batch: Option<&kesh_db::errors::SettlementBatchContext>,
) -> String {
    use kesh_db::errors::{ClaimSide, SettlementAccountRole};
    let mut args = FluentArgs::new();
    args.set("account", account.to_string());
    let (key, fallback) = match (role, claim) {
        (SettlementAccountRole::Counterparty, ClaimSide::Payable) => match batch {
            Some(ctx) => {
                let invoice = ctx
                    .supplier_invoice_label
                    .clone()
                    .unwrap_or_else(|| format!("#{}", ctx.supplier_invoice_id));
                args.set("invoice", invoice.clone());
                (
                    "error-settlement-counterparty-is-payable-in-batch",
                    format!(
                        "Le compte bancaire de ce lot est lié au compte {account}, le compte créanciers de la facture {invoice} : le lot ne peut pas être confirmé. Reliez le compte bancaire à son propre compte de banque puis confirmez de nouveau, ou sortez la facture du lot (annulez le lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture) et réglez-la depuis sa fiche."
                    ),
                )
            }
            None => (
                "error-settlement-counterparty-is-payable",
                format!(
                    "Le compte {account} est le compte créanciers de cette facture : un règlement doit éteindre la dette par un autre compte (banque, caisse, compensation…)."
                ),
            ),
        },
        (SettlementAccountRole::Counterparty, ClaimSide::Receivable) => (
            "error-settlement-counterparty-is-receivable",
            format!(
                "Le compte {account} est le compte débiteurs de cette facture : un règlement doit faire sortir la créance vers un autre compte (banque, caisse, compensation…)."
            ),
        ),
        (SettlementAccountRole::Rounding, _) => (
            "error-settlement-rounding-account-is-receivable",
            format!(
                "Le compte {account}, désigné dans les réglages comme compte de différences d'arrondi, est le compte débiteurs de cette facture : un administrateur doit désigner un autre compte dans Administration → Facturation."
            ),
        ),
        (SettlementAccountRole::WriteOffNature, _) => (
            "error-settlement-write-off-account-is-receivable",
            format!(
                "Le compte {account}, désigné dans les réglages comme compte de cette nature de solde, est le compte débiteurs de cette facture : un administrateur doit désigner un autre compte dans Administration → Facturation."
            ),
        ),
        // Story 87-2a (AC-10) — le compte de TVA due du transfert d'un règlement
        // en contre-prestations reçues est la créance de la facture (recréé :
        // retiré par la Story 85-1).
        (SettlementAccountRole::VatPayable, ClaimSide::Receivable) => (
            "error-settlement-vat-payable-account-is-receivable",
            format!(
                "Le compte {account}, désigné dans les réglages comme compte de TVA due, est le compte débiteurs de cette facture : un administrateur doit désigner un autre compte dans Administration → Facturation."
            ),
        ),
        // Story 87-2b (AC-7, C-2b-11) — le compte de TVA due d'une acquisition
        // différée, transférée au paiement d'une facture fournisseur, est la
        // dette de la facture.
        (SettlementAccountRole::VatPayable, ClaimSide::Payable) => (
            "error-settlement-vat-payable-account-is-payable",
            format!(
                "Le compte {account}, désigné dans les réglages comme compte de TVA due, est le compte créanciers de cette facture : un administrateur doit désigner un autre compte dans Administration → Facturation."
            ),
        ),
        // Story 87-2b (AC-7, C-2b-8) — le compte d'impôt préalable du transfert
        // d'un paiement fournisseur est la dette de la facture.
        (SettlementAccountRole::VatRecoverable, _) => (
            "error-settlement-vat-recoverable-account-is-payable",
            format!(
                "Le compte {account}, désigné dans les réglages comme compte d'impôt préalable, est le compte créanciers de cette facture : un administrateur doit désigner un autre compte dans Administration → Facturation."
            ),
        ),
        (SettlementAccountRole::DunningFeeIncome, _) => (
            "error-settlement-dunning-fee-account-is-receivable",
            format!(
                "Le compte {account}, désigné dans les réglages de rappel comme compte de produit des frais, est le compte débiteurs de cette facture : un administrateur doit désigner un autre compte dans les réglages de rappel."
            ),
        ),
    };
    t_args(key, &fallback, &args)
}

/// Réponse **400** des deux refus de configuration de la Story 15-6c (#474 ;
/// AC1) — une seule construction, pour que leurs `details` ne divergent pas :
///
/// - `bank = None` → `BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT` (lien d'un compte
///   bancaire au compte de créance désigné) ;
/// - `bank = Some((id, nom))` → `CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT`
///   (désignation d'un compte lié à ce compte bancaire), `details` enrichis de
///   `bankAccountId` et `bankName`.
///
/// Une clé de message par refus **et** par `claim` (quatre), chacune nommant le
/// bon compte ; `$account` = le numéro, repli `#<id>` (patron de la 15-6b).
fn claim_configuration_response(
    account_id: i64,
    account_number: Option<&str>,
    claim: kesh_db::errors::ClaimSide,
    bank: Option<(i64, &str)>,
) -> Response {
    use kesh_db::errors::ClaimSide;
    let account = account_number
        .map(str::to_string)
        .unwrap_or_else(|| format!("#{account_id}"));
    let mut args = FluentArgs::new();
    args.set("account", account.clone());
    let (code, key, fallback) = match (bank, claim) {
        (None, ClaimSide::Receivable) => (
            "BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT",
            "error-bank-account-ledger-is-receivable",
            format!(
                "Le compte {account} est le compte débiteurs désigné dans Administration → Facturation : un compte bancaire doit être lié à son propre compte de banque."
            ),
        ),
        (None, ClaimSide::Payable) => (
            "BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT",
            "error-bank-account-ledger-is-payable",
            format!(
                "Le compte {account} est le compte créanciers désigné dans Administration → Facturation : un compte bancaire doit être lié à son propre compte de banque."
            ),
        ),
        (Some((_, bank_label)), ClaimSide::Receivable) => {
            args.set("bank", bank_label.to_string());
            (
                "CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT",
                "error-claim-account-linked-to-bank-account-receivable",
                format!(
                    "Le compte {account} est lié au compte bancaire {bank_label} : il ne peut pas servir de compte débiteurs."
                ),
            )
        }
        (Some((_, bank_label)), ClaimSide::Payable) => {
            args.set("bank", bank_label.to_string());
            (
                "CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT",
                "error-claim-account-linked-to-bank-account-payable",
                format!(
                    "Le compte {account} est lié au compte bancaire {bank_label} : il ne peut pas servir de compte créanciers."
                ),
            )
        }
    };
    let message = t_args(key, &fallback, &args);
    let mut details = serde_json::json!({
        "accountId": account_id,
        "accountNumber": account_number,
        "claim": claim.as_str(),
    });
    if let Some((bank_account_id, bank_label)) = bank {
        details["bankAccountId"] = serde_json::json!(bank_account_id);
        // Story 26-2b (C-26-2-23) — la clé reste `bankName`, sa valeur est le
        // nom d'affichage du compte (« UBS — Personnel »).
        details["bankName"] = serde_json::json!(bank_label);
    }
    let body = serde_json::json!({
        "error": {
            "code": code,
            "message": message,
            "details": details,
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Réponse **400** `SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT` (Story 15-6b,
/// AC2). `details` vient de `claim_account_refusal_details` — la forme que
/// partagent le rapprochement et la création d'un lot ; les clés **de lot**
/// (`paymentBatchId`, `supplierInvoiceId`) ne sont ajoutées qu'ici, seul
/// consommateur qui en ait.
fn settlement_counterparty_response(
    account_id: i64,
    account_number: Option<&str>,
    claim: kesh_db::errors::ClaimSide,
    role: kesh_db::errors::SettlementAccountRole,
    batch: Option<&kesh_db::errors::SettlementBatchContext>,
) -> Response {
    let account = account_number
        .map(str::to_string)
        .unwrap_or_else(|| format!("#{account_id}"));
    let message = settlement_counterparty_message(&account, claim, role, batch);
    let mut details = kesh_db::repositories::invoice_settlements::claim_account_refusal_details(
        account_id,
        account_number,
        claim,
        role,
        None,
    );
    if let Some(ctx) = batch {
        details["paymentBatchId"] = serde_json::json!(ctx.payment_batch_id);
        details["supplierInvoiceId"] = serde_json::json!(ctx.supplier_invoice_id);
    }
    let body = serde_json::json!({
        "error": {
            "code": "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT",
            "message": message,
            "details": details,
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

/// Le 400 `ACCOUNT_ARCHIVED` d'une contre-passation dont un compte a été
/// archivé — [`DbError::ReversalAccountsArchived`] et sa jumelle de l'avoir
/// [`DbError::CreditNoteAccountsArchived`] (Story 15-6a) : même code, même
/// `details.rejected[]` (`{ accountId, accountNumber }`), seul le message
/// (`key`, et son repli français commençant par `fallback_lead`) diffère.
///
/// ⚠️ **400**, comme le gabarit `CreditNoteRevenueAccountsArchived` : un compte
/// archivé est une donnée d'entrée invalide, là où un refus de propriété est un
/// conflit d'état. Le refus NOMME les comptes — un « interdit » sec ne serait
/// pas utilisable, la réactivation étant le chemin de sortie
/// (`PUT /api/v1/accounts/{id}/reactivate`).
fn archived_accounts_response(
    archived: &[kesh_db::errors::ArchivedAccount],
    key: &str,
    fallback_lead: &str,
) -> Response {
    let detail = archived
        .iter()
        .map(|a| {
            a.account_number
                .clone()
                .unwrap_or_else(|| a.account_id.to_string())
        })
        .collect::<Vec<_>>()
        .join(", ");
    let fallback = format!(
        "{fallback_lead} — compte(s) archivé(s) : {detail}. Réactivez le ou les comptes concernés."
    );
    let mut args = FluentArgs::new();
    args.set("detail", detail.clone());
    let msg = t_args(key, &fallback, &args);
    let body = serde_json::json!({
        "error": {
            "code": "ACCOUNT_ARCHIVED",
            "message": msg,
            "details": {
                "rejected": archived.iter().map(|a| serde_json::json!({
                    "accountId": a.account_id,
                    "accountNumber": a.account_number,
                })).collect::<Vec<_>>(),
            },
        }
    });
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use http_body_util::BodyExt;

    /// Story 86-1b, forme de 85-9 (C-0-30 révisé, #2053) — le message de
    /// `VAT_NET_RATE_TECHNICAL_MISMATCH` dans les quatre langues, par le chemin
    /// réel : les taux par [`taux_d_un_message`] (le nombre seul), le « % » du
    /// gabarit précédé d'une espace. Texte rendu identique à celui d'avant.
    #[test]
    fn message_du_taux_technique_dans_les_quatre_langues() {
        use rust_decimal::Decimal;
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../kesh-i18n/locales"));
        let bundle = I18nBundle::load(dir).expect("catalogues");
        for (locale, attendu, recu) in [
            (Locale::FrCh, "3", "2,5"),
            (Locale::DeCh, "3", "2.5"),
            (Locale::ItCh, "3", "2.5"),
            (Locale::EnCh, "3", "2.5"),
        ] {
            let e = taux_d_un_message(&[Decimal::new(300, 2)], locale);
            let r = taux_d_un_message(&[Decimal::new(250, 2)], locale);
            assert_eq!((e.as_str(), r.as_str()), (attendu, recu), "{locale:?}");
            let mut args = FluentArgs::new();
            args.set("number", "T0005");
            args.set("expected", e);
            args.set("rate", r);
            let m = bundle
                .format(
                    &locale,
                    "error-vat-net-rate-technical-mismatch",
                    Some(&args),
                )
                .replace(['\u{2068}', '\u{2069}'], "");
            assert!(m.contains("T0005"), "{locale:?} : {m}");
            assert!(
                m.contains(&format!("{attendu} %,")) && m.contains(&format!("{recu} %.")),
                "{locale:?} : {m}"
            );
            assert!(!m.contains("%%") && !m.contains("% %"), "{m}");
        }
        // Le texte français entier, inchangé par le passage du « % » au gabarit.
        let mut args = FluentArgs::new();
        args.set("number", "T0005");
        args.set(
            "expected",
            taux_d_un_message(&[Decimal::new(300, 2)], Locale::FrCh),
        );
        args.set(
            "rate",
            taux_d_un_message(&[Decimal::new(250, 2)], Locale::FrCh),
        );
        assert_eq!(
            bundle
                .format(
                    &Locale::FrCh,
                    "error-vat-net-rate-technical-mismatch",
                    Some(&args)
                )
                .replace(['\u{2068}', '\u{2069}'], ""),
            "Le code technique T0005 porte le taux fixé par la norme, 3 %, et non 2,5 %."
        );
        // Deux taux : « ; » en français, « , » ailleurs.
        let deux = [Decimal::new(810, 2), Decimal::new(260, 2)];
        assert_eq!(taux_d_un_message(&deux, Locale::FrCh), "8,1 ; 2,6");
        assert_eq!(taux_d_un_message(&deux, Locale::EnCh), "8.1, 2.6");
    }

    /// Revue de code P2 de la 37-3a — `chf_text` : jamais d'arrondi, au moins
    /// deux décimales.
    #[test]
    fn chf_text_never_rounds_and_keeps_two_decimals() {
        use rust_decimal::Decimal;
        use std::str::FromStr;
        let t = |s: &str| chf_text(Decimal::from_str(s).unwrap());
        assert_eq!(t("9.1201"), "9.1201");
        assert_eq!(t("100"), "100.00");
        assert_eq!(t("0"), "0.00");
        assert_eq!(t("12.500"), "12.50");
    }

    async fn response_body(resp: Response) -> (StatusCode, serde_json::Value) {
        let (parts, body) = resp.into_parts();
        let bytes = body.collect().await.expect("body collect").to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).expect("body should be JSON");
        (parts.status, json)
    }

    /// Story tva4b-3 (T18) — les deux refus du `PUT …/payment` : statut, code,
    /// `details`, et un message propre à chaque raison de la référence RF.
    #[tokio::test]
    async fn refus_du_paiement_rendent_statut_code_et_details() {
        let mut messages = std::collections::BTreeSet::new();
        for raison in ["format", "length", "check_digits", "checksum"] {
            let (s, b) =
                response_body(AppError::VatRfReferenceInvalid { reason: raison }.into_response())
                    .await;
            assert_eq!(s, StatusCode::BAD_REQUEST);
            assert_eq!(b["error"]["code"], "VAT_RF_REFERENCE_INVALID");
            assert_eq!(
                b["error"]["details"],
                serde_json::json!({ "reason": raison })
            );
            messages.insert(b["error"]["message"].as_str().unwrap().to_string());
        }
        assert_eq!(messages.len(), 4, "un message par raison : {messages:?}");
        let (s, b) = response_body(
            AppError::VatReturnPaid {
                payment_entry_id: 42,
            }
            .into_response(),
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT);
        assert_eq!(b["error"]["code"], "VAT_RETURN_PAID");
        assert_eq!(
            b["error"]["details"],
            serde_json::json!({ "paymentEntryId": 42 })
        );
        let (s, b) = response_body(
            AppError::VatReturnSupersededMissing { vat_return_id: 7 }.into_response(),
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT);
        assert_eq!(b["error"]["code"], "VAT_RETURN_SUPERSEDED_MISSING");
        assert_eq!(
            b["error"]["details"],
            serde_json::json!({ "vatReturnId": 7 })
        );
    }

    /// Intégration de tva4b-3 (C-0-20 de l'epic TVA-4b) — `VAT_RETURN_NOT_FILED` : même code,
    /// même statut, mêmes `details` sur les trois routes, un message par route.
    #[tokio::test]
    async fn non_depose_un_message_par_route() {
        let mut messages = std::collections::BTreeSet::new();
        for route in [
            RouteNonDepose::Piece,
            RouteNonDepose::Comptabilisation,
            RouteNonDepose::Paiement,
        ] {
            let (s, b) = response_body(
                AppError::VatReturnNotFiled {
                    vat_return_id: 7,
                    status: "draft",
                    route,
                }
                .into_response(),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT);
            assert_eq!(b["error"]["code"], "VAT_RETURN_NOT_FILED");
            assert_eq!(
                b["error"]["details"],
                serde_json::json!({ "vatReturnId": 7, "status": "draft" })
            );
            let message = b["error"]["message"].as_str().unwrap().to_string();
            if route == RouteNonDepose::Paiement {
                assert!(
                    message.contains("paiement")
                        && !message.contains("pièce")
                        && !message.contains("comptabilise"),
                    "{message}"
                );
            }
            messages.insert(message);
        }
        assert_eq!(messages.len(), 3, "un message par route : {messages:?}");
    }

    /// Story tva4b-7 (solde, entrée 13 du relevé de la dette) — comptabiliser une version
    /// rouverte ou remplacée, qui **a été** déposée, ne dit pas « n’est pas déposé » : le
    /// message suit le statut ; code, statut HTTP et `details` inchangés.
    #[tokio::test]
    async fn non_depose_comptabilisation_dit_le_statut() {
        use kesh_core::accounting::vat_returns::VatReturnStatus as S;
        let cas = [
            (S::Draft, "n’est pas déposé"),
            // Revue de code P1 (L3) : le rectificatif se prépare avant de se déposer.
            (
                S::Reopened,
                "rouvert : il ne se comptabilise pas ; préparez puis déposez",
            ),
            (S::Superseded, "remplacé"),
        ];
        let mut messages = std::collections::BTreeSet::new();
        for (statut, attendu) in cas {
            let (s, b) = response_body(
                AppError::VatReturnNotFiled {
                    vat_return_id: 7,
                    status: statut.as_str(),
                    route: RouteNonDepose::Comptabilisation,
                }
                .into_response(),
            )
            .await;
            assert_eq!(s, StatusCode::CONFLICT);
            assert_eq!(b["error"]["code"], "VAT_RETURN_NOT_FILED");
            assert_eq!(
                b["error"]["details"],
                serde_json::json!({ "vatReturnId": 7, "status": statut.as_str() })
            );
            let message = b["error"]["message"].as_str().unwrap().to_string();
            assert!(message.contains(attendu), "{statut:?} : {message}");
            if statut != S::Draft {
                assert!(
                    !message.contains("n’est pas déposé"),
                    "{statut:?} a été déposé : {message}"
                );
            }
            messages.insert(message);
        }
        assert_eq!(messages.len(), 3, "un message par statut : {messages:?}");
    }

    /// Story 84-1 (AC-7) — le bras générique de `DbError::VatReturnRefused` :
    /// `409`, le code du refus et ses `details` de base, par refus.
    #[tokio::test]
    async fn vat_return_refused_rend_409_le_code_et_les_details() {
        use kesh_core::accounting::vat_returns::{
            RefusDecompte as R, VatReturnKind as K, VatReturnStatus as S,
        };
        let cas: Vec<(R, &str, serde_json::Value)> = vec![
            (
                R::GenreIncompatible,
                "VAT_RETURN_KIND_MISMATCH",
                serde_json::json!({}),
            ),
            (
                R::DejaDepose {
                    existing_id: 12,
                    status: S::Filed,
                    revision: 2,
                },
                "VAT_RETURN_ALREADY_FILED",
                serde_json::json!({ "existingId": 12, "status": "filed", "revision": 2 }),
            ),
            (
                R::NonCorrigeable {
                    status: Some(S::Filed),
                    kind: Some(K::Initial),
                    revision: Some(1),
                },
                "VAT_RETURN_NOT_CORRECTABLE",
                serde_json::json!({ "status": "filed", "kind": "initial", "revision": 1 }),
            ),
            (
                R::NonCorrigeable {
                    status: None,
                    kind: None,
                    revision: None,
                },
                "VAT_RETURN_NOT_CORRECTABLE",
                serde_json::json!({ "status": null, "kind": null, "revision": null }),
            ),
            (
                R::PeriodeDifferente,
                "VAT_RETURN_PERIOD_MISMATCH",
                serde_json::json!({}),
            ),
            (
                R::BrouillonExistant { existing_id: 5 },
                "VAT_RETURN_DRAFT_EXISTS",
                serde_json::json!({ "existingId": 5 }),
            ),
            (
                R::Immuable {
                    status: S::Superseded,
                },
                "VAT_RETURN_IMMUTABLE",
                serde_json::json!({ "status": "superseded" }),
            ),
            (
                R::NonRouvrable {
                    status: S::Filed,
                    kind: K::Annual,
                },
                "VAT_RETURN_NOT_REOPENABLE",
                serde_json::json!({ "status": "filed", "kind": "annual" }),
            ),
            (
                R::MotifRequis,
                "VAT_RETURN_REOPEN_REASON_REQUIRED",
                serde_json::json!({}),
            ),
        ];
        for (refus, code, details) in cas {
            let db = DbError::VatReturnRefused(refus.clone());
            assert_eq!(db.error_code(), code);
            let (status, json) = response_body(AppError::Database(db).into_response()).await;
            assert_eq!(status, StatusCode::CONFLICT, "{code}");
            assert_eq!(json["error"]["code"], code);
            assert_eq!(json["error"]["details"], details, "{code}");
            assert!(json["error"]["message"].is_string());
        }
    }

    /// Story 84-7 (AC-10) — `VAT_RETURN_NOT_CORRECTABLE` : `annualReturnId` et le
    /// message qui nomme la concordance quand elle a regelé la version remplacée ;
    /// sinon, `details` et message inchangés.
    #[tokio::test]
    async fn not_correctable_nomme_la_concordance_qui_a_regele() {
        let refus = |annual| AppError::VatReturnNotCorrectable {
            reason: "not_reopened",
            status: Some("filed"),
            kind: Some("initial"),
            revision: Some(1),
            annual,
        };
        let (status, json) = response_body(refus(Some((41, 2025))).into_response()).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(json["error"]["code"], "VAT_RETURN_NOT_CORRECTABLE");
        assert_eq!(
            json["error"]["details"],
            serde_json::json!({
                "reason": "not_reopened", "status": "filed", "kind": "initial",
                "revision": 1, "annualReturnId": 41,
            })
        );
        let message = json["error"]["message"].as_str().unwrap();
        assert!(message.contains("concordance annuelle 2025"), "{message}");
        let (_, json) = response_body(refus(None).into_response()).await;
        assert_eq!(
            json["error"]["details"],
            serde_json::json!({
                "reason": "not_reopened", "status": "filed", "kind": "initial", "revision": 1,
            })
        );
        let message = json["error"]["message"].as_str().unwrap();
        assert!(!message.contains("concordance"), "{message}");
    }

    /// Story 72-6a (#2083, M11, M12) — le refus de décocher un client à factures
    /// émises : 409, code constant, `details.invoiceCount`.
    #[tokio::test]
    async fn contact_client_has_invoices_rend_409_et_le_nombre() {
        let resp =
            AppError::Database(DbError::ContactClientHasInvoices { count: 3 }).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "CONTACT_CLIENT_HAS_INVOICES");
        assert_eq!(body["error"]["details"]["invoiceCount"], 3);
        assert!(
            body["error"]["message"]
                .as_str()
                .is_some_and(|m| !m.is_empty())
        );
    }

    /// Réactivation d'un contact (#2304, AC-3) — le numéro de client pris : 409, code
    /// du doublon à la saisie, message et `details` qui nomment le porteur.
    #[tokio::test]
    async fn contact_client_number_taken_rend_409_et_le_porteur() {
        let resp = AppError::Database(DbError::ContactClientNumberTaken {
            contact_id: 42,
            contact_name: "Atelier Exemple".into(),
            client_number: "CLI-7".into(),
        })
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "CLIENT_NUMBER_ALREADY_EXISTS");
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({
                "contactId": 42, "contactName": "Atelier Exemple", "clientNumber": "CLI-7",
            })
        );
        let message = body["error"]["message"].as_str().unwrap();
        assert!(message.contains("Atelier Exemple"), "{message}");
        assert!(message.contains("CLI-7"), "{message}");
    }

    /// Story 50-solde (#1492, AC-2) — le refus de doublon que la couche base
    /// rend pour `(règle, geste)`, sous la variante de `DbError` que ce couple
    /// produit (`guard_duplicates_in_tx`).
    fn duplicate_refusal(
        rule: kesh_db::repositories::supplier_invoices::DuplicateRule,
        gesture: kesh_db::errors::DuplicateGesture,
    ) -> AppError {
        use kesh_db::repositories::supplier_invoices::DuplicateRule;
        let existing = kesh_db::errors::ExistingSupplierInvoice {
            id: 7,
            internal_number: Some("FF-2026-0007".into()),
            status: "open".into(),
        };
        AppError::Database(match rule {
            DuplicateRule::SameNumberSameYear => {
                DbError::SupplierInvoiceDuplicate { existing, gesture }
            }
            DuplicateRule::SameDateSameTotal => {
                DbError::SupplierInvoiceProbableDuplicate { existing, gesture }
            }
        })
    }

    /// #1533 — pour chaque règle et chaque geste, le code de `DbError` (couche base) égale
    /// celui de la réponse HTTP : les deux lisent `DuplicateRule::error_code`.
    #[tokio::test]
    async fn duplicate_code_de_la_base_egale_celui_de_la_reponse() {
        use kesh_db::errors::DuplicateGesture;
        use kesh_db::repositories::supplier_invoices::DuplicateRule;
        for (rule, attendu) in [
            (
                DuplicateRule::SameNumberSameYear,
                "SUPPLIER_INVOICE_DUPLICATE",
            ),
            (
                DuplicateRule::SameDateSameTotal,
                "SUPPLIER_INVOICE_PROBABLE_DUPLICATE",
            ),
        ] {
            assert_eq!(rule.error_code(), attendu);
            for gesture in [DuplicateGesture::Entry, DuplicateGesture::Unvalidation] {
                let AppError::Database(db) = duplicate_refusal(rule, gesture) else {
                    panic!("AppError::Database attendue");
                };
                assert_eq!(db.error_code(), attendu, "code de la base ({rule:?})");
                let (_, body) =
                    response_body(duplicate_refusal(rule, gesture).into_response()).await;
                assert_eq!(body["error"]["code"], attendu, "code HTTP ({rule:?})");
            }
        }
    }

    /// Story 50-solde (#1492, AC-2) — (règle 1, saisie) : code, `confirmable`
    /// relu de la table puis littéral, texte. Les assertions s'enchaînent dans
    /// cet ordre : l'échec nomme la première qui tombe.
    #[tokio::test]
    async fn duplicate_response_regle1_saisie() {
        use kesh_db::errors::DuplicateGesture;
        use kesh_db::repositories::supplier_invoices::DuplicateRule;
        let rule = DuplicateRule::SameNumberSameYear;
        let gesture = DuplicateGesture::Entry;
        let (status, body) = response_body(duplicate_refusal(rule, gesture).into_response()).await;
        assert_eq!(status, StatusCode::CONFLICT, "code (règle 1, Entry)");
        assert_eq!(
            body["error"]["code"], "SUPPLIER_INVOICE_DUPLICATE",
            "code (règle 1, Entry)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"],
            rule.lifted_by_confirmation(gesture),
            "relue (règle 1, Entry)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"], false,
            "littérale (règle 1, Entry)"
        );
        assert_eq!(
            body["error"]["message"], SUPPLIER_INVOICE_DUPLICATE_FR,
            "texte (règle 1, Entry)"
        );
    }

    /// Story 50-solde (#1492, AC-2) — (règle 2, saisie).
    #[tokio::test]
    async fn duplicate_response_regle2_saisie() {
        use kesh_db::errors::DuplicateGesture;
        use kesh_db::repositories::supplier_invoices::DuplicateRule;
        let rule = DuplicateRule::SameDateSameTotal;
        let gesture = DuplicateGesture::Entry;
        let (status, body) = response_body(duplicate_refusal(rule, gesture).into_response()).await;
        assert_eq!(status, StatusCode::CONFLICT, "code (règle 2, Entry)");
        assert_eq!(
            body["error"]["code"], "SUPPLIER_INVOICE_PROBABLE_DUPLICATE",
            "code (règle 2, Entry)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"],
            rule.lifted_by_confirmation(gesture),
            "relue (règle 2, Entry)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"], true,
            "littérale (règle 2, Entry)"
        );
        assert_eq!(
            body["error"]["message"], SUPPLIER_INVOICE_PROBABLE_DUPLICATE_FR,
            "texte (règle 2, Entry)"
        );
    }

    /// Story 50-solde (#1492, AC-2) — (règle 1, dévalidation d'une annulée).
    #[tokio::test]
    async fn duplicate_response_regle1_devalidation() {
        use kesh_db::errors::DuplicateGesture;
        use kesh_db::repositories::supplier_invoices::DuplicateRule;
        let rule = DuplicateRule::SameNumberSameYear;
        let gesture = DuplicateGesture::Unvalidation;
        let (status, body) = response_body(duplicate_refusal(rule, gesture).into_response()).await;
        assert_eq!(status, StatusCode::CONFLICT, "code (règle 1, Unvalidation)");
        assert_eq!(
            body["error"]["code"], "SUPPLIER_INVOICE_DUPLICATE",
            "code (règle 1, Unvalidation)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"],
            rule.lifted_by_confirmation(gesture),
            "relue (règle 1, Unvalidation)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"], true,
            "littérale (règle 1, Unvalidation)"
        );
        assert_eq!(
            body["error"]["message"], SUPPLIER_INVOICE_DUPLICATE_UNVALIDATE_FR,
            "texte (règle 1, Unvalidation)"
        );
    }

    /// Story 50-solde (#1492, AC-2) — (règle 2, dévalidation d'une annulée) :
    /// la case qu'aucun test HTTP ne tient.
    #[tokio::test]
    async fn duplicate_response_regle2_devalidation() {
        use kesh_db::errors::DuplicateGesture;
        use kesh_db::repositories::supplier_invoices::DuplicateRule;
        let rule = DuplicateRule::SameDateSameTotal;
        let gesture = DuplicateGesture::Unvalidation;
        let (status, body) = response_body(duplicate_refusal(rule, gesture).into_response()).await;
        assert_eq!(status, StatusCode::CONFLICT, "code (règle 2, Unvalidation)");
        assert_eq!(
            body["error"]["code"], "SUPPLIER_INVOICE_PROBABLE_DUPLICATE",
            "code (règle 2, Unvalidation)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"],
            rule.lifted_by_confirmation(gesture),
            "relue (règle 2, Unvalidation)"
        );
        assert_eq!(
            body["error"]["details"]["confirmable"], true,
            "littérale (règle 2, Unvalidation)"
        );
        assert_eq!(
            body["error"]["message"], SUPPLIER_INVOICE_DUPLICATE_UNVALIDATE_FR,
            "texte (règle 2, Unvalidation)"
        );
    }

    /// Story 47-1 (AC-9) — chaque raison des deux refus du compte miroir a sa
    /// clé dans les **quatre** catalogues ; la liste close est parcourue, aucune
    /// raison sans clé. (L'égalité des replis à la valeur fr-CH : garde G9.)
    #[test]
    fn mirror_refusals_have_a_key_per_reason_in_the_four_catalogs() {
        let catalogue = |locale: &str| -> String {
            std::fs::read_to_string(format!(
                "{}/../kesh-i18n/locales/{locale}/messages.ftl",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap_or_else(|e| panic!("catalogue {locale} : {e}"))
        };
        let valeur = |texte: &str, cle: &str| -> Option<String> {
            texte
                .lines()
                .find_map(|l| l.strip_prefix(&format!("{cle} = ")))
                .map(str::to_string)
        };
        let mut cles: Vec<(&str, String)> = Vec::new();
        for reason in MirrorReason::ALL {
            let (cle, repli) = mirror_account_invalid_message(reason, "{ $number }");
            cles.push((cle, repli));
        }
        for reason in AccountIsMirrorReason::ALL {
            let (cle, repli) = account_is_mirror_message(reason, "{ $sources }");
            cles.push((cle, repli));
        }
        for count in [1, 2] {
            let (cle, repli) = account_is_mirror_reactivate_message("{ $archived }", count);
            cles.push((cle, repli));
        }
        assert_eq!(
            cles.len(),
            15,
            "huit raisons, cinq gestes, une phrase au singulier et au pluriel"
        );
        let fr = catalogue("fr-CH");
        for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
            let texte = catalogue(locale);
            for (cle, _) in &cles {
                assert!(valeur(&texte, cle).is_some(), "{cle} absente de {locale}");
            }
        }
        // L'égalité de chaque repli à la valeur fr-CH est tenue par la garde commune
        // G9 (`tests/textes_coherents.rs`), qui porte ces treize clés depuis la 47-5.
        // Aucun numéro de compte en dur (G4-bis) : variables Fluent.
        for (cle, _) in &cles {
            let v = valeur(&fr, cle).unwrap();
            assert!(!v.chars().any(|c| c.is_ascii_digit()), "{cle} : {v}");
        }
    }

    /// Story 47-1 (AC-9) — statuts, codes et détails des deux refus ; le
    /// message nomme le compte en cause et, pour une source archivée, dit de la
    /// réactiver d'abord.
    #[tokio::test]
    async fn mirror_refusals_map_to_their_status_code_and_details() {
        let (status, body) = response_body(
            AppError::Database(DbError::MirrorAccountInvalid {
                reason: MirrorReason::Chain,
                linked_account_number: Some("1179".into()),
            })
            .into_response(),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "MIRROR_ACCOUNT_INVALID");
        assert_eq!(body["error"]["details"]["reason"], "chain");
        assert_eq!(body["error"]["details"]["linkedAccountNumber"], "1179");
        assert!(body["error"]["message"].as_str().unwrap().contains("1179"));

        let (_, body) = response_body(
            AppError::Database(DbError::MirrorAccountInvalid {
                reason: MirrorReason::NotPresentationAccount,
                linked_account_number: None,
            })
            .into_response(),
        )
        .await;
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({ "reason": "notPresentationAccount" })
        );

        let (status, body) = response_body(
            AppError::Database(DbError::AccountIsMirror {
                reason: AccountIsMirrorReason::Archive,
                sources: vec![
                    MirrorSourceAccount {
                        id: 3,
                        number: "2260".into(),
                        name: "Source AVS".into(),
                        active: false,
                    },
                    MirrorSourceAccount {
                        id: 4,
                        number: "2270".into(),
                        name: "Source LPP".into(),
                        active: true,
                    },
                ],
            })
            .into_response(),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "ACCOUNT_IS_MIRROR");
        assert_eq!(body["error"]["details"]["reason"], "archive");
        assert_eq!(
            body["error"]["details"]["sources"],
            serde_json::json!([
                { "id": 3, "number": "2260", "name": "Source AVS", "active": false },
                { "id": 4, "number": "2270", "name": "Source LPP", "active": true }
            ])
        );
        let message = body["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("2260 Source AVS, 2270 Source LPP"),
            "{message}"
        );
        assert!(message.contains("réactivez"), "{message}");
        assert!(
            message.ends_with("2260 Source AVS est archivé : réactivez-le d’abord, puis retirez son compte miroir."),
            "{message}"
        );

        // Story 47-5 — deux sources archivées : la phrase passe au pluriel.
        let archivee = |id: i64, number: &str, name: &str| MirrorSourceAccount {
            id,
            number: number.into(),
            name: name.into(),
            active: false,
        };
        let (_, body) = response_body(
            AppError::Database(DbError::AccountIsMirror {
                reason: AccountIsMirrorReason::Archive,
                sources: vec![
                    archivee(3, "2260", "Source AVS"),
                    archivee(4, "2270", "Source LPP"),
                ],
            })
            .into_response(),
        )
        .await;
        let message = body["error"]["message"].as_str().unwrap();
        assert!(
            message.ends_with("2260 Source AVS, 2270 Source LPP sont archivés : réactivez-les d’abord, puis retirez leur compte miroir."),
            "{message}"
        );
    }

    /// Story 15-13b (#576, test 15) — l'échec antérieur à la sauvegarde rend
    /// un 500 `ADMIN_PRE_IMPORT_BACKUP_FAILED` dont le repli (aucun catalogue
    /// n'est chargé dans ces tests) ne promet aucune sauvegarde, dit qu'aucune
    /// n'a été créée et nomme les deux pistes. Témoin : `AdminFullImportFailed`
    /// garde son code et un repli différent.
    #[tokio::test]
    async fn pre_import_backup_failed_maps_to_500_without_promise() {
        let resp =
            AppError::AdminPreImportBackupFailed("détail-interne-xyz".into()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "ADMIN_PRE_IMPORT_BACKUP_FAILED");
        let message = body["error"]["message"].as_str().unwrap().to_string();
        assert!(
            !message.contains("détail-interne-xyz"),
            "détail exposé : {message}"
        );
        assert!(!message.contains("a été préservé"), "promesse : {message}");
        for jeton in [
            "aucune sauvegarde n'a été créée",
            "dossier de sauvegarde",
            "base de données",
        ] {
            assert!(message.contains(jeton), "« {jeton} » absent : {message}");
        }
        let resp = AppError::AdminFullImportFailed("d".into()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "ADMIN_FULL_IMPORT_FAILED");
        assert_ne!(body["error"]["message"].as_str().unwrap(), message);
    }

    /// Story 15-13b (#576, test 16) — les quatre catalogues distinguent l'échec
    /// antérieur à la sauvegarde. Chargés par `I18nBundle::load` sur un chemin
    /// indépendant du répertoire courant, sans toucher au catalogue global.
    #[test]
    fn catalogues_distinguent_l_echec_de_sauvegarde() {
        let dir =
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../kesh-i18n/locales"));
        let bundle = I18nBundle::load(dir).expect("catalogues");
        // (locale, promesse interdite, négation exigée, pistes exigées)
        let attendus = [
            (
                Locale::FrCh,
                "un backup automatique a été créé avant l'opération",
                "aucune sauvegarde n'a été créée",
                ["dossier de sauvegarde", "base de données"],
            ),
            (
                Locale::DeCh,
                "vor dem Vorgang wurde automatisch ein Backup erstellt",
                "Es wurde keine Sicherung erstellt",
                ["Sicherungsordner", "Datenbank"],
            ),
            (
                Locale::EnCh,
                "an automatic backup was created before the operation",
                "No backup was created",
                ["backup folder", "database"],
            ),
            (
                Locale::ItCh,
                "prima dell'operazione è stato creato un backup automatico",
                "Non è stato creato alcun backup",
                ["cartella di backup", "database"],
            ),
        ];
        let neuf_fr = bundle.format(&Locale::FrCh, "error-admin-pre-import-backup-failed", None);
        for (locale, interdit, negation, pistes) in attendus {
            let neuf = bundle.format(&locale, "error-admin-pre-import-backup-failed", None);
            let ancien = bundle.format(&locale, "error-admin-full-import-failed", None);
            // Assertion de montage : l'interdit est bien la promesse de l'ancien
            // texte de SA locale — sinon il serait une coquille et le test
            // passerait à vide.
            assert!(
                ancien.contains(interdit),
                "{locale:?} : interdit absent de l'ancien texte"
            );
            assert_ne!(
                neuf, ancien,
                "{locale:?} : texte neuf = texte d'après sauvegarde"
            );
            if locale != Locale::FrCh {
                assert_ne!(neuf, neuf_fr, "{locale:?} : retombé sur le français");
            }
            assert!(
                !neuf.contains(interdit),
                "{locale:?} : promesse reprise : {neuf}"
            );
            assert!(
                neuf.contains(negation),
                "{locale:?} : négation absente : {neuf}"
            );
            for piste in pistes {
                assert!(
                    neuf.contains(piste),
                    "{locale:?} : piste « {piste} » absente : {neuf}"
                );
            }
        }
    }

    /// Story 36-19 (#1200, AC11) — le bras de
    /// `DbError::DefaultInvoiceAccountsUnavailable` rend `400 VALIDATION_ERROR`
    /// (égal à `error_code()`) et le texte de la clé
    /// `error-default-invoice-accounts-unavailable` du catalogue `fr-CH`. Tue
    /// M12 (autre clé ou autre code). L'égalité du repli et du FTL est aussi la
    /// part de G9 (`textes_coherents.rs`).
    #[tokio::test]
    async fn default_invoice_accounts_unavailable_maps_to_validation_error() {
        use kesh_db::errors::{
            DefaultInvoiceAccountCause, DefaultInvoiceSetting, UnavailableDefaultInvoiceAccount,
        };
        let catalogue = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../kesh-i18n/locales/fr-CH/messages.ftl"
        ))
        .expect("catalogue fr-CH");
        let attendu = catalogue
            .lines()
            .find_map(|l| l.strip_prefix("error-default-invoice-accounts-unavailable = "))
            .expect("clé absente du catalogue")
            .to_string();
        let err =
            DbError::DefaultInvoiceAccountsUnavailable(vec![UnavailableDefaultInvoiceAccount {
                setting: DefaultInvoiceSetting::Receivable,
                cause: DefaultInvoiceAccountCause::NoRoleAccount,
            }]);
        assert_eq!(
            err.error_code(),
            "VALIDATION_ERROR",
            "repli de error_code()"
        );
        let (status, body) = response_body(AppError::Database(err).into_response()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
        assert_eq!(body["error"]["message"], attendu);
    }

    /// Story 15-1a-i (#518) — chaque refus du lettrage a son statut, son code
    /// et son message, et le repli français est **identique au catalogue**
    /// `fr-CH` (variables substituées). `LETTERING_CONCURRENT_CHANGE` n'est
    /// atteignable que par un défaut : ce test est sa seule preuve côté HTTP
    /// (R7 point 4).
    #[tokio::test]
    async fn lettering_refusals_map_to_their_status_code_and_catalog_text() {
        let catalogue = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../kesh-i18n/locales/fr-CH/messages.ftl"
        ))
        .expect("catalogue fr-CH");
        let texte = |cle: &str| -> String {
            catalogue
                .lines()
                .find_map(|l| l.strip_prefix(&format!("{cle} = ")))
                .unwrap_or_else(|| panic!("clé {cle} absente du catalogue"))
                .to_string()
        };
        let sans = String::new;
        let cas: Vec<(DbError, StatusCode, &str, &str, String)> = vec![
            (
                DbError::LetteringTooFewLines,
                StatusCode::BAD_REQUEST,
                "LETTERING_TOO_FEW_LINES",
                "error-lettering-too-few-lines",
                sans(),
            ),
            (
                // Un plafond autre que 200 : le message doit le lire (E-4).
                DbError::LetteringTooManyLines { max: 7 },
                StatusCode::BAD_REQUEST,
                "LETTERING_TOO_MANY_LINES",
                "error-lettering-too-many-lines",
                "7".into(),
            ),
            (
                DbError::LetteringAccountsDiffer,
                StatusCode::CONFLICT,
                "LETTERING_ACCOUNTS_DIFFER",
                "error-lettering-accounts-differ",
                sans(),
            ),
            (
                DbError::LetteringAccountNotLetterable,
                StatusCode::CONFLICT,
                "LETTERING_ACCOUNT_NOT_LETTERABLE",
                "error-lettering-account-not-letterable",
                sans(),
            ),
            (
                DbError::LetteringAllLinesInClosedPeriods,
                StatusCode::CONFLICT,
                "LETTERING_ALL_LINES_IN_CLOSED_PERIODS",
                "error-lettering-all-lines-in-closed-periods",
                sans(),
            ),
            (
                DbError::LetteringLineOwnedByDocument {
                    blocker: ReversalBlocker::OwnedByInvoice,
                    document_id: Some(47),
                    document_label: None,
                },
                StatusCode::CONFLICT,
                "LETTERING_LINE_OWNED_BY_DOCUMENT",
                "error-lettering-line-owned-by-document",
                sans(),
            ),
            (
                DbError::LetteringLineAlreadyLettered { code: "AA".into() },
                StatusCode::CONFLICT,
                "LETTERING_LINE_ALREADY_LETTERED",
                "error-lettering-line-already-lettered",
                "AA".into(),
            ),
            (
                DbError::LetteringUnbalanced {
                    difference: rust_decimal::Decimal::new(100, 4),
                },
                StatusCode::CONFLICT,
                "LETTERING_UNBALANCED",
                "error-lettering-unbalanced",
                "0.01".into(),
            ),
            (
                DbError::LetteringIsDocument,
                StatusCode::CONFLICT,
                "LETTERING_IS_DOCUMENT",
                "error-lettering-is-document",
                sans(),
            ),
            (
                DbError::LetteringConcurrentChange,
                StatusCode::CONFLICT,
                "LETTERING_CONCURRENT_CHANGE",
                "error-lettering-concurrent-change",
                sans(),
            ),
            (
                // Story 15-1b (AC5) — un plafond autre que 2 000 : le message
                // doit le lire.
                DbError::LetteringProposalsTooManyLines { max: 9 },
                StatusCode::UNPROCESSABLE_ENTITY,
                "LETTERING_PROPOSALS_TOO_MANY_LINES",
                "error-lettering-proposals-too-many-lines",
                "9".into(),
            ),
        ];
        assert_eq!(cas.len(), 11, "les onze codes du lettrage (T10 ; 15-1b T4)");
        for (err, statut, code, cle, valeur) in cas {
            assert_eq!(err.error_code(), code, "repli de error_code()");
            let (status, body) = response_body(AppError::Database(err).into_response()).await;
            assert_eq!(status, statut, "{code}");
            assert_eq!(body["error"]["code"], code);
            let attendu = texte(cle)
                .replace("{ $code }", &valeur)
                .replace("{ $difference }", &valeur)
                .replace("{ $max }", &valeur);
            assert_eq!(body["error"]["message"], attendu, "{code}");
        }
    }

    /// Story 15-1a2-0 (#518, AC7 a) — le rang 2 bis rend, dans **chacune** des
    /// trois familles d'annulation, le code réemployé
    /// `LETTERING_ALL_LINES_IN_CLOSED_PERIODS`, un 409, et le texte de **sa**
    /// clé (`*-cancel-blocked-lettering-closed`) — jamais celui d'une autre
    /// famille ni celui du lettrage manuel. L'égalité mot pour mot du repli et
    /// du FTL est la part de G9 (`textes_coherents.rs`).
    #[tokio::test]
    async fn closed_lettering_texts_follow_their_family() {
        let catalogue = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../kesh-i18n/locales/fr-CH/messages.ftl"
        ))
        .expect("catalogue fr-CH");
        let texte = |cle: &str| -> String {
            catalogue
                .lines()
                .find_map(|l| l.strip_prefix(&format!("{cle} = ")))
                .unwrap_or_else(|| panic!("clé {cle} absente du catalogue"))
                .to_string()
        };
        let blocker = SettlementCancelBlocker::DocumentLetteringInClosedPeriods;
        let cas = [
            (
                DbError::SettlementNotCancellable { blocker },
                "settlement-cancel-blocked-lettering-closed",
            ),
            (
                DbError::ReconciliationNotCancellable { blocker },
                "reconciliation-cancel-blocked-lettering-closed",
            ),
            (
                DbError::SupplierInvoiceNotCancellable { blocker },
                "supplier-invoices-cancel-blocked-lettering-closed",
            ),
        ];
        let mut messages = std::collections::BTreeSet::new();
        for (err, cle) in cas {
            let (status, body) = response_body(AppError::Database(err).into_response()).await;
            assert_eq!(status, StatusCode::CONFLICT, "{cle}");
            assert_eq!(
                body["error"]["code"], "LETTERING_ALL_LINES_IN_CLOSED_PERIODS",
                "{cle}"
            );
            assert_eq!(body["error"]["message"], texte(cle), "{cle}");
            assert_ne!(
                body["error"]["message"],
                texte("error-lettering-all-lines-in-closed-periods"),
                "{cle} : le texte du lettrage manuel"
            );
            messages.insert(body["error"]["message"].to_string());
        }
        assert_eq!(messages.len(), 3, "trois familles, trois textes");
    }

    /// Les `details` des refus qui en portent (AC3).
    #[tokio::test]
    async fn lettering_refusals_carry_their_details() {
        let (_, body) = response_body(
            AppError::Database(DbError::LetteringLineOwnedByDocument {
                blocker: ReversalBlocker::OwnedByInvoice,
                document_id: Some(47),
                document_label: Some("F-2026-014".into()),
            })
            .into_response(),
        )
        .await;
        assert_eq!(body["error"]["details"]["documentId"], 47);
        assert_eq!(body["error"]["details"]["documentNumber"], "F-2026-014");
        let (_, body) = response_body(
            AppError::Database(DbError::LetteringLineAlreadyLettered { code: "AB".into() })
                .into_response(),
        )
        .await;
        assert_eq!(body["error"]["details"]["code"], "AB");
        let (_, body) = response_body(
            AppError::Database(DbError::LetteringUnbalanced {
                difference: rust_decimal::Decimal::new(-55000, 4),
            })
            .into_response(),
        )
        .await;
        assert_eq!(body["error"]["details"]["difference"], "-5.5");
    }

    #[tokio::test]
    async fn invalid_credentials_maps_to_401() {
        let resp = AppError::InvalidCredentials.into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["error"]["code"], "INVALID_CREDENTIALS");
        assert_eq!(body["error"]["message"], "Identifiants invalides");
    }

    /// Story 25-4-d2c — un `write_off_vat` de forme fausse rend un 500 générique,
    /// jamais un rapport faux, et le détail interne ne sort pas.
    #[tokio::test]
    async fn report_corrupt_data_maps_to_500_without_leak() {
        let err = kesh_report::errors::ReportError::CorruptData("solde 42 : clé absente".into());
        let resp = AppError::from(err).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "INTERNAL_ERROR");
        let message = body["error"]["message"].as_str().unwrap();
        assert!(!message.contains("solde 42"), "detail leaked: {message}");
    }

    #[tokio::test]
    async fn unauthenticated_maps_to_401_with_generic_message() {
        let resp = AppError::Unauthenticated("detailed internal info".to_string()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["error"]["code"], "UNAUTHENTICATED");
        // Le détail interne ne doit pas leak
        let message = body["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains("detailed internal info"),
            "detail leaked in response: {}",
            message
        );
    }

    #[tokio::test]
    async fn validation_maps_to_400() {
        let resp = AppError::Validation("username must not be empty".into()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    }

    #[tokio::test]
    async fn internal_maps_to_500_with_generic_message() {
        let resp = AppError::Internal("stack trace details".to_string()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "INTERNAL_ERROR");
        let message = body["error"]["message"].as_str().unwrap();
        assert!(!message.contains("stack trace"));
    }

    #[tokio::test]
    async fn db_not_found_maps_to_404() {
        let resp = AppError::Database(DbError::NotFound).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"]["code"], "NOT_FOUND");
    }

    /// #1294 — `DbError::FxLine` : le refus de la ligne en 400 ; une erreur de
    /// `kesh-core` sans rapport avec les devises rend 500, sans paniquer.
    #[tokio::test]
    async fn db_fx_line_rend_le_refus_ou_500() {
        use kesh_core::errors::CoreError;
        for (core, attendu) in [
            (
                CoreError::FxLineRoundsToZero { line: 2 },
                (StatusCode::BAD_REQUEST, "FX_LINE_ROUNDS_TO_ZERO"),
            ),
            (
                CoreError::InvalidIban("x".into()),
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR"),
            ),
        ] {
            let resp = AppError::Database(DbError::FxLine(core)).into_response();
            let (status, body) = response_body(resp).await;
            assert_eq!((status, body["error"]["code"].as_str().unwrap()), attendu);
        }
    }

    /// #908 — `PERIOD_LOCKED` : le message dit les dates au format suisse
    /// `JJ.MM.AAAA`, les `details` restent en ISO. Dates **fixes** (les E2E
    /// dérivent la borne de l'horloge). Sans bundle initialisé, `t_args` rend le
    /// repli : ce test garde la mise en forme du repli, G9 son égalité avec le
    /// catalogue.
    #[tokio::test]
    async fn period_locked_message_uses_swiss_dates_details_stay_iso() {
        let resp = AppError::Database(DbError::PeriodLocked {
            locked_through: chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            attempted: chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
        })
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "PERIOD_LOCKED");
        assert_eq!(
            body["error"]["message"],
            "Les écritures sont verrouillées jusqu'au 31.03.2026 ; celle-ci est datée du 15.01.2026."
        );
        assert_eq!(body["error"]["details"]["lockedThrough"], "2026-03-31");
        assert_eq!(body["error"]["details"]["attempted"], "2026-01-15");
    }

    /// Story 88-1b (AC-2) — `ACCOUNT_FROZEN` : un `409` (⚠️ non le `400` de
    /// `PERIOD_LOCKED`), le message dit le compte, la borne, la date et le
    /// niveau, en dates suisses ; les `details` restent en ISO. Sans bundle,
    /// le repli (G9 garde son égalité avec le catalogue).
    #[tokio::test]
    async fn account_frozen_is_a_409_with_its_details_and_level() {
        use kesh_core::accounting::freezes::FreezeLevel;
        let d = |m, j| chrono::NaiveDate::from_ymd_opt(2026, m, j).unwrap();
        for (level, texte, nom) in [
            (
                FreezeLevel::Full,
                "Le compte 1020 est gelé jusqu'au 31.03.2026 : aucune écriture datée du 15.01.2026 ne peut le toucher, ni se créer, ni se modifier, ni se supprimer.",
                "full",
            ),
            (
                FreezeLevel::Amounts,
                "Les montants du compte 1020 sont gelés jusqu'au 31.03.2026 : une écriture datée du 15.01.2026 ne s'y crée ni ne s'y supprime, et n'en change ni la date, ni le compte, ni les montants ; seuls son journal, son libellé, ses codes TVA et ses comptes analytiques restent modifiables.",
                "amounts",
            ),
        ] {
            let resp = AppError::Database(DbError::AccountFrozen {
                account_id: 7,
                account_number: "1020".into(),
                level,
                frozen_through: d(3, 31),
                attempted: d(1, 15),
            })
            .into_response();
            let (status, body) = response_body(resp).await;
            assert_eq!(status, StatusCode::CONFLICT);
            assert_eq!(body["error"]["code"], "ACCOUNT_FROZEN");
            assert_eq!(body["error"]["message"], texte);
            assert_eq!(
                body["error"]["details"],
                serde_json::json!({
                    "accountId": 7,
                    "accountNumber": "1020",
                    "level": nom,
                    "frozenThrough": "2026-03-31",
                    "attempted": "2026-01-15",
                })
            );
        }
    }

    #[tokio::test]
    async fn db_optimistic_lock_maps_to_409() {
        let resp = AppError::Database(DbError::OptimisticLockConflict).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "OPTIMISTIC_LOCK_CONFLICT");
    }

    #[tokio::test]
    async fn db_fk_violation_generic_maps_to_400() {
        // FK quelconque (contrainte non reconnue) → message générique, 400.
        let resp = AppError::Database(DbError::ForeignKeyViolation(
            "a foreign key constraint fails (`kesh`.`contacts`, CONSTRAINT `fk_x`)".into(),
        ))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "FOREIGN_KEY_VIOLATION");
    }

    /// Story tva1-4a (AC-7) — les 1452 sur `fk_jel_vat_code` et
    /// `fk_accounts_default_vat_code` rendent le `400 VALIDATION_ERROR` nommant
    /// le champ ; une 1451 sur `fk_jel_vat_code` hors de la route du `DELETE`
    /// reste le générique.
    #[tokio::test]
    async fn db_fk_1452_vers_un_code_tva_nomme_le_champ() {
        for (contrainte, champ) in [
            ("fk_jel_vat_code", "lines[].vat.codeId"),
            ("fk_accounts_default_vat_code", "defaultVatCodeId"),
        ] {
            let resp = AppError::Database(DbError::ForeignKeyViolation(format!(
                "Cannot add or update a child row: a foreign key constraint fails \
                 (`k`.`t`, CONSTRAINT `{contrainte}` FOREIGN KEY (`c`) REFERENCES `vat_codes` (`id`))"
            )))
            .into_response();
            let (status, body) = response_body(resp).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
            assert!(
                body["error"]["message"].as_str().unwrap().contains(champ),
                "{body}"
            );
        }
        let resp = AppError::Database(DbError::ForeignKeyViolation(
            "Cannot delete or update a parent row: a foreign key constraint fails \
             (`k`.`journal_entry_lines`, CONSTRAINT `fk_jel_vat_code` …)"
                .into(),
        ))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "FOREIGN_KEY_VIOLATION");
    }

    /// Story tva1-4a (AC-4) — les deux variantes `DbError` du défaut d'un compte.
    #[tokio::test]
    async fn db_vat_default_refusals_map_to_their_responses() {
        use kesh_db::errors::VatCodeReferenceReason as R;
        for reason in [R::Unknown, R::Inactive] {
            let resp = AppError::Database(DbError::VatCodeReferenceRefused {
                field: "defaultVatCodeId",
                reason,
            })
            .into_response();
            let (status, body) = response_body(resp).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
            assert!(
                body["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("defaultVatCodeId"),
                "{body}"
            );
        }
        let resp = AppError::Database(DbError::VatDefaultOnVatAccount {
            account_id: Some(42),
        })
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "VAT_DEFAULT_ON_VAT_ACCOUNT");
        assert_eq!(body["error"]["details"]["accountId"], 42);
        assert!(!body["error"]["message"].as_str().unwrap().is_empty());
        let resp = AppError::Database(DbError::VatDefaultOnVatAccount { account_id: None })
            .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].get("details").is_none(), "{body}");
        let resp = AppError::VatRoleDeferredNotSupported { line: 3 }.into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "VAT_ROLE_DEFERRED_NOT_SUPPORTED");
        assert_eq!(body["error"]["details"]["line"], 3);
    }

    /// Story tva1-4a (AC-8) — les quatre clés de la story, non vides dans les
    /// quatre catalogues ; `field` dans les deux messages de référence.
    #[test]
    fn les_cles_de_la_ligne_codee_existent_en_quatre_locales() {
        for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
            let chemin = format!(
                "{}/../kesh-i18n/locales/{locale}/messages.ftl",
                env!("CARGO_MANIFEST_DIR")
            );
            let texte = std::fs::read_to_string(&chemin).expect("catalogue");
            for cle in [
                "error-vat-role-deferred-not-supported",
                "error-vat-default-on-vat-account",
                "error-vat-code-reference-unknown",
                "error-vat-code-reference-inactive",
            ] {
                let ligne = texte
                    .lines()
                    .find(|l| l.starts_with(&format!("{cle} = ")))
                    .unwrap_or_else(|| panic!("{locale} : {cle} absente"));
                let valeur = ligne.split_once(" = ").unwrap().1.trim();
                assert!(!valeur.is_empty(), "{locale} : {cle} vide");
                if cle.starts_with("error-vat-code-reference") {
                    assert!(valeur.contains("{ $field }"), "{locale} : {cle} sans field");
                }
            }
        }
    }

    #[tokio::test]
    async fn db_fk_violation_journal_entry_linked_to_invoice_maps_to_409_actionable() {
        // #184 : suppression d'une écriture liée à une facture validée → message
        // actionable dédié, 409 (et pas le générique « Référence invalide »).
        let resp = AppError::Database(DbError::ForeignKeyViolation(
            "Cannot delete or update a parent row: a foreign key constraint fails \
             (`kesh`.`invoices`, CONSTRAINT `fk_invoices_journal_entry` FOREIGN KEY \
             (`journal_entry_id`) REFERENCES `journal_entries` (`id`))"
                .into(),
        ))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "JOURNAL_ENTRY_LINKED_TO_INVOICE");
        let message = body["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("facture"),
            "message non actionable: {message}"
        );
    }

    #[tokio::test]
    async fn db_connection_unavailable_maps_to_503() {
        let resp =
            AppError::Database(DbError::ConnectionUnavailable("timeout".into())).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["error"]["code"], "SERVICE_UNAVAILABLE");
    }

    #[tokio::test]
    async fn db_unique_constraint_maps_to_409() {
        let resp =
            AppError::Database(DbError::UniqueConstraintViolation("dup".into())).into_response();
        let (status, _) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn db_check_constraint_maps_to_400() {
        let resp =
            AppError::Database(DbError::CheckConstraintViolation("bad".into())).into_response();
        let (status, _) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    // --- Story 5.3 PDF QR Bill ---

    #[tokio::test]
    async fn invoice_not_validated_maps_to_400() {
        let resp = AppError::InvoiceNotValidated.into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVOICE_NOT_VALIDATED");
    }

    #[tokio::test]
    async fn invoice_not_pdf_ready_maps_to_400() {
        let resp = AppError::InvoiceNotPdfReady("Adresse client manquante".into()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVOICE_NOT_PDF_READY");
        assert_eq!(body["error"]["message"], "Adresse client manquante");
    }

    /// fix-1374 (D11) — le refus au rendu d'une ligne plus haute qu'une page : 400, la phrase
    /// neutre (sans numéro de ligne), `details { line, rowsNeeded, rowsAvailable }`.
    #[tokio::test]
    async fn invoice_too_many_lines_maps_to_400() {
        let resp = AppError::InvoiceTooManyLinesForPdf {
            ligne: 3,
            besoin: 45,
            place: 44,
        }
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVOICE_TOO_MANY_LINES_FOR_PDF");
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({ "line": 3, "rowsNeeded": 45, "rowsAvailable": 44 })
        );
        let message = body["error"]["message"].as_str().unwrap();
        assert!(
            !message.contains('3') && !message.contains("45") && !message.contains("44"),
            "la phrase du rendu ne porte aucun nombre : {message}"
        );
    }

    /// fix-1374 (D11) — le refus à la validation : 400, le rang et l'extrait de la ligne dans
    /// la phrase, les mêmes `details`.
    #[tokio::test]
    async fn invoice_lines_do_not_fit_pdf_names_the_line() {
        let resp = AppError::InvoiceLinesDoNotFitPdf {
            ligne: 2,
            extrait: "Conditions générales".into(),
            besoin: 45,
            place: 44,
        }
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVOICE_LINES_DO_NOT_FIT_PDF");
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({ "line": 2, "rowsNeeded": 45, "rowsAvailable": 44 })
        );
        let message = body["error"]["message"].as_str().unwrap();
        assert_eq!(
            message,
            message_lignes_hors_page(2, "Conditions générales", 45, 44)
        );
        assert!(message.contains("Conditions générales"), "{message}");
    }

    /// Story 35-2b (#955, AC3) — la réponse de la route unitaire garde son statut et
    /// son code, et son `message` est la chaîne de la fonction extraite. Le lot rend
    /// la même chaîne : c'est le second témoin, `invoice_email::tests::
    /// classify_render_error_ne_deguise_pas_un_refus_en_panne` ; l'égalité route = lot
    /// se lit par les deux. Une copie du littéral est gardée par G9 (`textes_coherents.rs`).
    #[tokio::test]
    async fn refus_du_pdf_route_unitaire_rend_la_phrase_de_la_fonction() {
        let resp = AppError::InvoiceTooManyLinesForPdf {
            ligne: 1,
            besoin: 45,
            place: 44,
        }
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVOICE_TOO_MANY_LINES_FOR_PDF");
        assert_eq!(body["error"]["message"], message_trop_de_lignes_pdf());

        let resp = AppError::InvoicePdfHeaderOverflow.into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVOICE_PDF_HEADER_OVERFLOW");
        assert_eq!(body["error"]["message"], message_entete_pdf_deborde());
    }

    #[tokio::test]
    async fn pdf_generation_failed_maps_to_500_without_leaking_detail() {
        let resp = AppError::PdfGenerationFailed("printpdf internal: offset 0xdeadbeef".into())
            .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "PDF_GENERATION_FAILED");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(!msg.contains("0xdeadbeef"), "detail leaked: {msg}");
    }

    // Story 9-2b T6.4 (Pass 1 AA-LOW-03 promu MEDIUM + Pass 3 ECH3-C2) — couvre
    // AC #17 et AC #18 : variant `GlobalExportFailed` → status 500 + code stable
    // `GLOBAL_EXPORT_FAILED` + détail jamais leaké en body (UX-DR38).
    #[tokio::test]
    async fn global_export_failed_maps_to_500_without_leaking_detail() {
        let resp = AppError::GlobalExportFailed("zip finish: stream truncated 0xfeedface".into())
            .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["error"]["code"], "GLOBAL_EXPORT_FAILED");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(!msg.contains("0xfeedface"), "detail leaked: {msg}");
    }

    // -----------------------------------------------------------------------
    // Story 16-1a (#152) — comptes de produit de ligne.
    //
    // Ces tests existent parce que le mapping par défaut de `DbError` remplace
    // tout message venu du repository par un texte fixe. Sans variante dédiée,
    // le détail nommant les lignes n'atteindrait jamais le client — c'est la
    // leçon déjà tirée sur `AccountParentArchived` (14-3a).
    // -----------------------------------------------------------------------

    fn rejected(
        line_number: Option<i32>,
        number: &str,
        reason: RevenueAccountRejection,
    ) -> RejectedRevenueAccount {
        RejectedRevenueAccount {
            line_number,
            account_id: 42,
            account_number: Some(number.into()),
            reason,
        }
    }

    /// Le message nomme **toutes** les lignes en défaut, pas seulement la
    /// première, et le body porte le détail structuré.
    #[tokio::test]
    async fn invalid_revenue_accounts_names_every_offending_line() {
        let resp = AppError::from(DbError::InvalidRevenueAccounts(vec![
            rejected(Some(2), "3200", RevenueAccountRejection::Inactive),
            rejected(Some(5), "4000", RevenueAccountRejection::NotRevenue),
        ]))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["error"]["code"],
            "INVOICE_LINE_REVENUE_ACCOUNT_INVALID"
        );

        let msg = body["error"]["message"].as_str().unwrap();
        // « Ligne N » et pas seulement « N » : le compte de la ligne 2 est
        // `3200`, qui contient déjà un `2`. Un `msg.contains("2")` passerait
        // donc même si le sujet disparaissait entièrement du message — le test
        // ne prouverait plus rien (revue de code 16-1a passe 2).
        assert!(
            msg.contains("Ligne 2"),
            "la ligne 2 doit être nommée : {msg}"
        );
        assert!(
            msg.contains("Ligne 5"),
            "la ligne 5 doit être nommée : {msg}"
        );
        assert!(
            msg.contains("3200"),
            "le compte 3200 doit être nommé : {msg}"
        );
        assert!(
            msg.contains("4000"),
            "le compte 4000 doit être nommé : {msg}"
        );

        let rejected = body["error"]["details"]["rejected"].as_array().unwrap();
        assert_eq!(rejected.len(), 2);
        assert_eq!(rejected[0]["lineNumber"], 2);
        assert_eq!(rejected[0]["reason"], "INACTIVE");
        assert_eq!(rejected[1]["reason"], "NOT_REVENUE");
    }

    /// AC8-bis — le compte par défaut de la société est désigné **en toutes
    /// lettres**, jamais par un numéro de ligne : aucune ligne ne le porte.
    #[tokio::test]
    async fn invalid_revenue_accounts_names_company_default_explicitly() {
        let resp = AppError::from(DbError::InvalidRevenueAccounts(vec![rejected(
            None,
            "3000",
            RevenueAccountRejection::Inactive,
        )]))
        .into_response();
        let (_, body) = response_body(resp).await;
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(
            msg.contains("défaut"),
            "le message doit désigner le compte par défaut de la société : {msg}"
        );
        assert!(
            !msg.contains("Ligne"),
            "aucun numéro de ligne ne doit apparaître : {msg}"
        );
        assert!(body["error"]["details"]["rejected"][0]["lineNumber"].is_null());
    }

    /// D5-bis — l'avoir bloqué a son propre code et nomme le compte à
    /// réactiver.
    #[tokio::test]
    async fn credit_note_archived_account_has_dedicated_code() {
        let resp = AppError::from(DbError::CreditNoteRevenueAccountsArchived(vec![rejected(
            Some(1),
            "3200",
            RevenueAccountRejection::Inactive,
        )]))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["error"]["code"],
            "CREDIT_NOTE_REVENUE_ACCOUNT_ARCHIVED"
        );
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("3200"), "le compte doit être nommé : {msg}");
    }

    /// Story 15-6a (test 18) — le bras de `CreditNoteAccountsArchived` : 400,
    /// code `ACCOUNT_ARCHIVED` (celui de la contre-passation), `details.rejected[]`
    /// par compte (`accountId`, `accountNumber`), et un message du geste de
    /// l'avoir — clé `credit-note-account-archived`, ou son repli français si
    /// l'i18n n'est pas initialisée — qui nomme le compte.
    #[tokio::test]
    async fn credit_note_accounts_archived_is_400_account_archived() {
        let resp = AppError::from(DbError::CreditNoteAccountsArchived(vec![
            kesh_db::errors::ArchivedAccount {
                account_id: 17,
                account_number: Some("1100".into()),
            },
        ]))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "ACCOUNT_ARCHIVED");
        assert_eq!(
            body["error"]["details"]["rejected"],
            serde_json::json!([{ "accountId": 17, "accountNumber": "1100" }])
        );
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(
            msg.contains("1100") && msg.contains("avoir"),
            "le compte et le geste doivent être nommés : {msg}"
        );
    }

    fn claim_refusal(
        role: kesh_db::errors::SettlementAccountRole,
        claim: kesh_db::errors::ClaimSide,
        batch: Option<kesh_db::errors::SettlementBatchContext>,
    ) -> DbError {
        DbError::SettlementCounterpartyIsClaimAccount {
            account_id: 17,
            account_number: Some("1100".into()),
            claim,
            role,
            batch,
        }
    }

    /// Story 15-6b (#474, AC2) — 400, un code, `details` de la forme commune,
    /// et un repli français **formaté** : sans i18n initialisée, `t_args` rend
    /// le repli tel quel, qui ne doit pas laisser fuir le gabarit `{ $account }`.
    #[tokio::test]
    async fn settlement_counterparty_is_claim_account_is_400_with_details() {
        use kesh_db::errors::{ClaimSide, SettlementAccountRole};
        let resp = AppError::from(claim_refusal(
            SettlementAccountRole::Counterparty,
            ClaimSide::Receivable,
            None,
        ))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["error"]["code"],
            "SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT"
        );
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({
                "accountId": 17,
                "accountNumber": "1100",
                "claim": "receivable",
                "role": "counterparty",
            })
        );
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("1100") && msg.contains("débiteurs"), "{msg}");
        assert!(!msg.contains('$'), "gabarit non résolu : {msg}");
    }

    /// Story 15-6c (#474, AC1) — les deux refus de configuration : 400, leur
    /// code, des `details` en camelCase, et un repli français qui nomme le
    /// compte (repli `#<id>` sans numéro) et, au second, le compte bancaire.
    #[tokio::test]
    async fn claim_configuration_refusals_are_400_with_details() {
        use kesh_db::errors::ClaimSide;
        let resp = AppError::from(DbError::BankAccountLedgerIsClaimAccount {
            account_id: 17,
            account_number: Some("1100".into()),
            claim: ClaimSide::Receivable,
        })
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["error"]["code"],
            "BANK_ACCOUNT_LEDGER_IS_CLAIM_ACCOUNT"
        );
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({ "accountId": 17, "accountNumber": "1100", "claim": "receivable" })
        );
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("1100") && msg.contains("débiteurs"), "{msg}");

        let resp = AppError::from(DbError::ClaimAccountLinkedToBankAccount {
            account_id: 18,
            account_number: None,
            claim: ClaimSide::Payable,
            bank_account_id: 4,
            bank_label: "UBS".into(),
        })
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["error"]["code"],
            "CLAIM_ACCOUNT_LINKED_TO_BANK_ACCOUNT"
        );
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({
                "accountId": 18,
                "accountNumber": null,
                "claim": "payable",
                "bankAccountId": 4,
                "bankName": "UBS",
            })
        );
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(
            msg.contains("#18") && msg.contains("UBS") && msg.contains("créanciers"),
            "{msg}"
        );
        assert!(!msg.contains("{ $"), "gabarit non formaté : {msg}");
    }

    /// Story 87-2a (AC-12, AC-18) — `409 VAT_DEFERRED_BALANCE_INCONSISTENT` : la
    /// pièce, le code (lisible, nommé par le message), les restes, le motif.
    #[tokio::test]
    async fn vat_deferred_balance_inconsistent_maps_to_409() {
        let resp = AppError::from(DbError::VatDeferredBalanceInconsistent {
            piece: kesh_db::repositories::vat_transfert::PieceRef::Invoice(12),
            vat_code_id: 7,
            vat_code: "VN".into(),
            tax_remaining: rust_decimal_macros::dec!(0.10),
            base_remaining: rust_decimal::Decimal::ZERO,
            reason: "tax_without_base",
        })
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "VAT_DEFERRED_BALANCE_INCONSISTENT");
        assert_eq!(
            body["error"]["details"],
            serde_json::json!({
                "invoiceId": 12,
                "vatCodeId": 7,
                "vatCode": "VN",
                "taxRemaining": "0.10",
                "baseRemaining": "0",
                "reason": "tax_without_base",
            })
        );
        assert!(
            body["error"]["message"].as_str().unwrap().contains("VN"),
            "{body}"
        );
    }

    /// Story 87-6a1 (AC-1) — un message par (pièce, motif) atteignable : six
    /// motifs pour une facture client, quatre pour une facture fournisseur ; les
    /// messages sont deux à deux distincts, nomment le code, et `wrong_side` dit
    /// le remède (le rôle au Plan comptable) ; `details` inchangé. Mutation :
    /// l'aiguillage sur le motif retiré, la table rougit.
    #[tokio::test]
    async fn vat_deferred_balance_inconsistent_un_message_par_motif() {
        use kesh_db::repositories::vat_transfert::PieceRef;
        let client = [
            "negative_remaining",
            "tax_without_base",
            "base_without_tax",
            "several_deferred_accounts",
            "wrong_side",
            "grouped_settlement",
        ];
        let fournisseur = [
            "negative_remaining",
            "tax_without_base",
            "base_without_tax",
            "several_deferred_accounts",
        ];
        for (piece, motifs) in [
            (PieceRef::Invoice(12), &client[..]),
            (PieceRef::SupplierInvoice(9), &fournisseur[..]),
        ] {
            let mut vus = std::collections::BTreeSet::new();
            for reason in motifs {
                let resp = AppError::from(DbError::VatDeferredBalanceInconsistent {
                    piece,
                    vat_code_id: 7,
                    vat_code: "VN".into(),
                    tax_remaining: rust_decimal::Decimal::ZERO,
                    base_remaining: rust_decimal::Decimal::ZERO,
                    reason,
                })
                .into_response();
                let (status, body) = response_body(resp).await;
                assert_eq!(status, StatusCode::CONFLICT);
                assert_eq!(body["error"]["details"]["reason"], *reason);
                let msg = body["error"]["message"].as_str().unwrap().to_string();
                assert!(
                    msg.contains("VN") && !msg.contains("{ $"),
                    "{reason} : {msg}"
                );
                // Revue P1 de 87-6a1 (M-2) et de 87-6a2 (M-1) : aucun texte ne
                // conseille les attributs de ligne, qui refusent un rôle différé ;
                // hors des deux motifs à geste propre, le geste prouvé (dévalider ou
                // repasser en brouillon, puis revalider) et son repli neutre.
                assert!(!msg.contains("attributs de ligne"), "{reason} : {msg}");
                if !matches!(*reason, "wrong_side" | "grouped_settlement") {
                    assert!(
                        msg.contains("revalidez-la") && msg.contains("faites vérifier ce point"),
                        "{reason} : {msg}"
                    );
                    // Revue P2 (M-1) : les empêchements du geste, et la suite si
                    // Kesh le refuse pour un autre.
                    for empechement in [
                        "contre-prestations convenues et reçues",
                        "bancaire",
                        "exercice clos ou antérieur à un exercice clos",
                        "verrouillée",
                        "déposée au décompte TVA",
                        "si Kesh refuse ce geste",
                    ] {
                        assert!(
                            msg.contains(empechement),
                            "{reason} : {empechement} : {msg}"
                        );
                    }
                }
                // Revue P2 (L-2) : le compte à garder est dit.
                if *reason == "several_deferred_accounts" {
                    let garde = match piece {
                        PieceRef::Invoice(_) => "la TVA différée de vos autres factures et",
                        PieceRef::SupplierInvoice(_) => {
                            "l'impôt préalable différé de vos autres factures fournisseur et"
                        }
                    };
                    assert!(
                        msg.contains(&format!("gardez ce rôle au compte qui porte {garde}")),
                        "{msg}"
                    );
                }
                let (cle, _) = texte_differe_incoherent(piece, reason);
                assert!(cle.ends_with(&reason.replace('_', "-")), "{reason} : {cle}");
                assert!(
                    vus.insert(msg.clone()),
                    "{piece:?} {reason} : message répété {msg}"
                );
                if *reason == "wrong_side" {
                    assert!(
                        msg.contains("Plan comptable")
                            && msg.contains("TVA due sur créances ouvertes")
                            && !msg.contains("attributs de ligne"),
                        "{msg}"
                    );
                }
                if *reason == "grouped_settlement" {
                    assert!(
                        msg.contains("plusieurs factures") && !msg.contains("groupé"),
                        "{msg}"
                    );
                }
            }
        }
        // Un motif inconnu : le texte général de la pièce.
        assert_eq!(
            texte_differe_incoherent(PieceRef::SupplierInvoice(1), "wrong_side").0,
            "supplier-invoices-pay-vat-deferred-inconsistent"
        );
    }

    /// Story 15-6b (AC2) — la clé suit le RÔLE : un compte désigné renvoie à
    /// Administration → Facturation, jamais à « banque, caisse ».
    #[tokio::test]
    async fn settlement_counterparty_message_follows_the_role() {
        use kesh_db::errors::{ClaimSide, SettlementAccountRole};
        for (role, marker) in [
            (SettlementAccountRole::Rounding, "différences d'arrondi"),
            (SettlementAccountRole::WriteOffNature, "nature de solde"),
            // Story 87-2a (AC-10) — recréé.
            (SettlementAccountRole::VatPayable, "TVA due"),
        ] {
            let resp =
                AppError::from(claim_refusal(role, ClaimSide::Receivable, None)).into_response();
            let (_, body) = response_body(resp).await;
            assert_eq!(body["error"]["details"]["role"], role.as_str());
            let msg = body["error"]["message"].as_str().unwrap();
            assert!(msg.contains(marker), "{role:?} : {msg}");
            assert!(
                msg.contains("Administration → Facturation"),
                "{role:?} : {msg}"
            );
            assert!(!msg.contains("banque, caisse"), "{role:?} : {msg}");
        }
        // Story 87-2b (AC-7) — les comptes de TVA du transfert d'un paiement
        // fournisseur, comparés à la dette : « compte créanciers », jamais
        // « débiteurs ».
        for (role, marker) in [
            (
                SettlementAccountRole::VatRecoverable,
                "compte d'impôt préalable",
            ),
            (SettlementAccountRole::VatPayable, "compte de TVA due"),
        ] {
            let resp =
                AppError::from(claim_refusal(role, ClaimSide::Payable, None)).into_response();
            let (_, body) = response_body(resp).await;
            assert_eq!(body["error"]["details"]["role"], role.as_str());
            assert_eq!(body["error"]["details"]["claim"], "payable");
            let msg = body["error"]["message"].as_str().unwrap();
            assert!(msg.contains(marker), "{role:?} : {msg}");
            assert!(msg.contains("est le compte créanciers"), "{role:?} : {msg}");
            assert!(!msg.contains("débiteurs"), "{role:?} : {msg}");
            assert!(
                msg.contains("Administration → Facturation"),
                "{role:?} : {msg}"
            );
        }
        let resp = AppError::from(claim_refusal(
            SettlementAccountRole::Counterparty,
            ClaimSide::Payable,
            None,
        ))
        .into_response();
        let (_, body) = response_body(resp).await;
        assert_eq!(body["error"]["details"]["claim"], "payable");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("créanciers"), "{msg}");
    }

    /// Story 15-6b (AC2, AC6) — à la confirmation d'un lot, le message dit les
    /// deux issues et `details` gagne les clés de lot, et elles seules.
    #[tokio::test]
    async fn settlement_counterparty_in_batch_carries_batch_keys() {
        use kesh_db::errors::{ClaimSide, SettlementAccountRole, SettlementBatchContext};
        let resp = AppError::from(claim_refusal(
            SettlementAccountRole::Counterparty,
            ClaimSide::Payable,
            Some(SettlementBatchContext {
                payment_batch_id: 5,
                supplier_invoice_id: 42,
                supplier_invoice_label: Some("FF-7".into()),
            }),
        ))
        .into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["details"]["paymentBatchId"], 5);
        assert_eq!(body["error"]["details"]["supplierInvoiceId"], 42);
        assert!(body["error"]["details"].get("bankAccountId").is_none());
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(
            msg.contains("FF-7") && msg.contains("1100") && msg.contains("annulez le lot"),
            "{msg}"
        );

        // Sans numéro de facture : repli `#<id>`.
        let resp = AppError::from(claim_refusal(
            SettlementAccountRole::Counterparty,
            ClaimSide::Payable,
            Some(SettlementBatchContext {
                payment_batch_id: 5,
                supplier_invoice_id: 42,
                supplier_invoice_label: None,
            }),
        ))
        .into_response();
        let (_, body) = response_body(resp).await;
        assert!(
            body["error"]["message"].as_str().unwrap().contains("#42"),
            "{body}"
        );
    }

    /// Story 16-3b — le conflit de numéro de client porte **son propre code**,
    /// et pas celui de l'IDE.
    ///
    /// ⚠️ C'est la CHAÎNE qui est l'interface, pas le statut. Le frontend branche
    /// dessus littéralement (`+page.svelte`, `err.code === 'CLIENT_NUMBER_ALREADY_EXISTS'`)
    /// pour choisir le message traduit ; un copier-coller de la variante IDE
    /// voisine — huit lignes plus haut dans le `match` — garderait le 409 et
    /// afficherait « numéro IDE » sur un conflit de numéro de client. Un test
    /// qui n'assert que `StatusCode::CONFLICT` ne voit rien de cette confusion.
    #[tokio::test]
    async fn client_number_conflict_has_its_own_code() {
        let resp =
            AppError::ClientNumberAlreadyExists("CLI-1 est déjà pris".into()).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"]["code"], "CLIENT_NUMBER_ALREADY_EXISTS");
        let msg = body["error"]["message"].as_str().unwrap();
        assert!(msg.contains("CLI-1"), "le numéro doit être nommé : {msg}");
    }

    /// D4-bis — la facture à montant nul répond en **400 métier**, plus en 500
    /// SQL. Le code non listé retomberait sur « Entrée invalide », donc ce test
    /// vérifie aussi que le dispatch de la whitelist connaît le code.
    #[tokio::test]
    async fn zero_total_invoice_maps_to_business_400() {
        let resp = AppError::from(DbError::InvalidInput("invoiceTotalZero".into())).into_response();
        let (status, body) = response_body(resp).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"]["code"], "INVALID_INPUT");
        let msg = body["error"]["message"].as_str().unwrap();
        assert_ne!(
            msg, "Entrée invalide",
            "le code doit être dans la whitelist de dispatch, sinon message générique"
        );
    }

    /// Story v0172-annulees (#868, T7b, AC-8) — sans catalogue chargé (le cas de
    /// ces tests), `t_args` rend le repli **tel quel** : il doit donc être
    /// construit par `format!`, arguments en place — jamais un gabarit
    /// `{ $… }` littéral. Une réponse par motif nommant un objet ; tue M13.
    #[tokio::test]
    async fn supplier_unvalidation_fallbacks_substitute_their_arguments() {
        use kesh_db::errors::{SupplierUnvalidationBlocker as B, SupplierUnvalidationHint};
        let d = |y, m, j| chrono::NaiveDate::from_ymd_opt(y, m, j);
        let cas = [
            (
                B::PaidReconciled,
                SupplierUnvalidationHint {
                    transaction_date: d(2026, 6, 17),
                    ..Default::default()
                },
                "Cette facture fournisseur est payée par la transaction bancaire du 17.06.2026 : annulez d'abord ce rapprochement, depuis le détail de l'import bancaire — elle redeviendra validée —, puis repassez-la en brouillon.",
            ),
            (
                B::InPaymentBatch,
                SupplierUnvalidationHint {
                    batch_id: Some(4),
                    ..Default::default()
                },
                "Cette facture figure dans le lot de paiement n° 4, en cours : annulez d'abord ce lot s'il n'a pas été téléchargé ; sinon, un administrateur libère la facture du lot, dans Paiements fournisseurs. Puis repassez-la en brouillon.",
            ),
            (
                B::DetachedPayment,
                SupplierUnvalidationHint {
                    entry_id: Some(90),
                    entry_number: Some(12),
                    entry_date: d(2026, 6, 18),
                    ..Default::default()
                },
                "Cette facture a été annulée alors qu'elle était payée : son paiement (écriture n° 12 du 18.06.2026) reste au grand livre. Si ce paiement n'a pas eu lieu, contre-passez-le d'abord depuis sa fiche, puis repassez la facture en brouillon.",
            ),
            (
                B::DetachedPayment,
                SupplierUnvalidationHint {
                    transaction_date: d(2026, 6, 19),
                    entry_id: Some(91),
                    entry_number: Some(13),
                    entry_date: d(2026, 6, 18),
                    ..Default::default()
                },
                "Cette facture a été annulée alors qu'elle était payée : son paiement (écriture n° 13 du 18.06.2026) est rapproché de la transaction bancaire du 19.06.2026. Si ce paiement n'a pas eu lieu, annulez d'abord ce rapprochement, depuis le détail de l'import bancaire — il contre-passera le paiement —, puis repassez la facture en brouillon.",
            ),
            (
                B::MatchedBankTransaction,
                SupplierUnvalidationHint {
                    transaction_date: d(2026, 6, 21),
                    ..Default::default()
                },
                "L'écriture d'achat de cette facture est rapprochée de la transaction bancaire du 21.06.2026 : annulez d'abord ce rapprochement, depuis le détail de l'import bancaire, puis repassez la facture en brouillon.",
            ),
        ];
        for (blocker, hint, attendu) in cas {
            let resp = AppError::from(DbError::SupplierInvoiceNotUnvalidatable {
                blocker,
                document_id: Some(1),
                document_label: Some("FF-1".into()),
                hint,
            })
            .into_response();
            let (status, body) = response_body(resp).await;
            assert_eq!(status, StatusCode::CONFLICT);
            let m = body["error"]["message"].as_str().unwrap();
            assert!(!m.contains("{ $"), "M13 : gabarit littéral : {m}");
            assert_eq!(m, attendu, "{blocker:?}");
        }
    }

    /// Revue P2 de la 46-5a (L1) — chaque motif de la liste close
    /// `AccountGroupReason::ALL` a un code d'API distinct, et sa clé i18n est
    /// présente dans les quatre catalogues, avec `{ $position }` partout sauf
    /// pour `tooMany` (qui vise la demande, non une proposition). Sans ce test,
    /// une clé fautive dans une locale retomberait sans bruit sur le repli
    /// français de `I18nBundle::format`.
    #[test]
    fn motifs_de_groupe_ont_leur_cle_dans_les_quatre_catalogues() {
        let codes: std::collections::HashSet<&str> =
            AccountGroupReason::ALL.iter().map(|r| r.as_str()).collect();
        assert_eq!(codes.len(), 11, "codes d'API en double");
        for locale in ["fr-CH", "de-CH", "en-CH", "it-CH"] {
            let chemin = format!(
                "{}/../kesh-i18n/locales/{locale}/messages.ftl",
                env!("CARGO_MANIFEST_DIR")
            );
            let catalogue = std::fs::read_to_string(&chemin).expect("catalogue");
            for reason in AccountGroupReason::ALL {
                let (key, fallback) = account_group_invalid_message(reason);
                let texte = catalogue
                    .lines()
                    .find_map(|l| l.strip_prefix(&format!("{key} = ")))
                    .unwrap_or_else(|| panic!("{locale} : clé {key} absente"));
                let attendu = reason != AccountGroupReason::TooMany;
                assert_eq!(
                    texte.contains("{ $position }"),
                    attendu,
                    "{locale} : {key} et {{ $position }}"
                );
                assert_eq!(
                    fallback.contains("{position}"),
                    attendu,
                    "repli de {key} et {{position}}"
                );
            }
        }
    }

    /// Story 85-8b (AC-2, T-6, C-8b-3) — la phrase d'action du refus
    /// `DESIGNATED_ACCOUNT_WRONG_TYPE` : celle du **rôle** quand tous les comptes
    /// refusés le sont pour leur rôle ; celle du **type** sinon (type seul, ou
    /// liste mêlée, non atteignable aujourd'hui) ; code et `details` inchangés.
    #[tokio::test]
    async fn la_phrase_d_action_suit_la_nature_des_refus() {
        use kesh_db::entities::AccountType;
        use kesh_db::errors::{
            DesignatedSetting, RoleRefuse, WrongTypeDesignatedAccount, WrongTypeDesignatedAccounts,
        };
        let role = WrongTypeDesignatedAccount {
            account_id: 1,
            account_number: "2200".into(),
            setting: DesignatedSetting::VatPayable,
            expected_type: AccountType::Liability,
            actual_type: AccountType::Liability,
            role: Some(RoleRefuse {
                expected: "VatPayable",
                actual: None,
            }),
        };
        let type_seul = WrongTypeDesignatedAccount {
            account_id: 2,
            account_number: "1100".into(),
            setting: DesignatedSetting::Receivable,
            expected_type: AccountType::Asset,
            actual_type: AccountType::Liability,
            role: None,
        };
        // Revue de code P1 (L-5) : un refus de rôle **autre** que la TVA due
        // (non atteignable aujourd'hui) ne reçoit pas la phrase qui la nomme.
        let autre_role = WrongTypeDesignatedAccount {
            account_id: 3,
            account_number: "1170".into(),
            setting: DesignatedSetting::VatRecoverable,
            expected_type: AccountType::Asset,
            actual_type: AccountType::Asset,
            role: Some(RoleRefuse {
                expected: "VatRecoverable",
                actual: None,
            }),
        };
        // #1065 — la voie générale (désigner un compte du bon type) d'abord ; rendre son
        // type d'origine ne vaut que pour un compte retypé depuis sa désignation.
        let phrase_de_type = "un compte du bon type — ou, si ce compte a changé de type depuis sa désignation, lui rendre son type d’origine";
        let phrase_de_role = "qui porte le rôle de TVA due, ou rendre ce rôle au compte";
        for (cas, comptes, de_role) in [
            ("rôle seul", vec![role.clone()], true),
            ("type seul", vec![type_seul.clone()], false),
            ("autre rôle", vec![autre_role], false),
            ("mêlé", vec![role, type_seul], false),
        ] {
            let resp =
                designated_account_wrong_type_response(&WrongTypeDesignatedAccounts::new(comptes));
            let (status, body) = response_body(resp).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{cas}");
            assert_eq!(
                body["error"]["code"], "DESIGNATED_ACCOUNT_WRONG_TYPE",
                "{cas}"
            );
            let message = body["error"]["message"].as_str().unwrap();
            let action = &message[message.rfind("Rien n’a été enregistré").expect(cas)..];
            if de_role {
                assert!(action.contains(phrase_de_role), "{cas} : {message}");
                assert!(!action.contains("type"), "{cas} : {message}");
            } else {
                assert!(action.contains(phrase_de_type), "{cas} : {message}");
                assert!(!action.contains("rôle"), "{cas} : {message}");
            }
        }
    }
}
