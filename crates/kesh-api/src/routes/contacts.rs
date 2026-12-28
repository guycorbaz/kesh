//! Routes CRUD pour les contacts du carnet d'adresses (Story 4.1).
//!
//! **Security Note (Story 6.2):** All handlers scope by `current_user.company_id` from JWT.
//! The company_id in JWT can become stale if a user is reassigned to a different company
//! during an active session. See `middleware/auth.rs` for staleness window (proportional to
//! `KESH_JWT_EXPIRY_MINUTES`, default 15 min).
//!
//! Les deux lectures (liste et fiche) passent par `services::carnet`
//! (Story 32-4a) ; les mutations restent ici (C-32-0-4).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use kesh_core::listing::SortDirection;
use kesh_core::text::is_invisible;
use kesh_core::types::CheNumber;
use kesh_db::entities::Language;
use kesh_db::entities::contact::{Contact, ContactType, ContactUpdate, NewContact, Salutation};
use kesh_db::errors::DbError;
use kesh_db::repositories::contacts::{self, ContactSortBy};
use kesh_db::repositories::invoices;

use crate::AppState;
use crate::errors::AppError;
use crate::helpers::{
    PERSON_NAME_PART_MAX, get_company_for, optional_visible, rogner_et_composer, validate_text_len,
};
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::services::acces::ContexteAcces;
use crate::services::carnet;

// ---------------------------------------------------------------------------
// Limites
// ---------------------------------------------------------------------------

/// #2297 (décision de Guy du 2026-12-27) — le nom **complet** d'un contact, prénom et
/// nom ensemble pour une personne : la limite de la QR-facture, qui est aussi celle du
/// fichier de paiement (`Nm`). La colonne reste plus large (`VARCHAR(255)`) : un ancien
/// nom plus long se garde tant qu'il ne change pas.
const MAX_NAME_LEN: usize = kesh_qrbill::validation::NAME_MAX;
/// Taille des colonnes d'e-mail (`contacts.email`, `companies.email`,
/// `VARCHAR(320)`). `pub(crate)` (Story 48-15, #1333) : l'e-mail de la société
/// (`companies::update_company_email`) est borné par la même constante.
pub(crate) const MAX_EMAIL_LEN: usize = 320;
const MAX_PHONE_LEN: usize = 50;
const MAX_PAYMENT_TERMS_LEN: usize = 100;
/// Story 16-3b (#151) — aligné sur la colonne `contacts.client_number`
/// VARCHAR(50). Longueur de STOCKAGE : le PDF, lui, tronque à l'affichage.
const MAX_CLIENT_NUMBER_LEN: usize = kesh_core::text::CLIENT_NUMBER_MAX_CHARS;
/// Borne haute du délai de paiement en jours (#245) — miroir du CHECK SQL
/// `chk_contacts_payment_terms_days` (le CHECK n'est que le filet).
const MAX_PAYMENT_TERMS_DAYS: i32 = 365;
// Les bornes de la liste vivent dans `services::carnet` (Story 32-4a).

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListContactsQuery {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub contact_type: Option<ContactType>,
    #[serde(default)]
    pub is_client: Option<bool>,
    #[serde(default)]
    pub is_supplier: Option<bool>,
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub sort_by: Option<ContactSortBy>,
    #[serde(default)]
    pub sort_direction: Option<SortDirection>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateContactRequest {
    pub contact_type: ContactType,
    pub name: String,
    /// Prénom / nom (#213) — requis si `contact_type == Personne`, sinon ignorés.
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub is_client: bool,
    #[serde(default)]
    pub is_supplier: bool,
    /// Adresse structurée (#213). Bloc vide = pas d'adresse.
    #[serde(default)]
    pub address_structured: crate::address_input::StructuredAddressInput,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub ide_number: Option<String>,
    /// Story 85-4a (AC-11) — numéro TVA du contact (suisse `CHE…` contrôlé,
    /// étranger de 2 à 20 lettres ou chiffres), facultatif ; au `PUT`,
    /// remplacement complet comme les autres champs.
    #[serde(default)]
    pub vat_number: Option<String>,
    /// Numéro de client (Story 16-3b, #151). Absent/null/`""` = non renseigné
    /// — `normalize_optional` effondre le vide en `None`, sans quoi deux
    /// contacts soumis avec `""` percuteraient l'unicité.
    #[serde(default)]
    pub client_number: Option<String>,
    #[serde(default)]
    pub default_payment_terms: Option<String>,
    /// Délai de paiement en jours (#245). Absent/null = non renseigné.
    /// Renseigné → prime sur le texte libre (libellé auto-généré).
    #[serde(default)]
    pub default_payment_terms_days: Option<i32>,
    /// Langue de correspondance (Story 20-3b1). Absent/null = hérite de la
    /// langue d'instance de la société.
    #[serde(default)]
    pub language: Option<Language>,
    /// Civilité (Story 20-3b1). Absent = `Neutre`.
    #[serde(default)]
    pub salutation: Option<Salutation>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateContactRequest {
    pub contact_type: ContactType,
    pub name: String,
    /// Prénom / nom (#213) — requis si `contact_type == Personne`, sinon ignorés.
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub is_client: bool,
    #[serde(default)]
    pub is_supplier: bool,
    /// Adresse structurée (#213). Bloc vide = pas d'adresse.
    #[serde(default)]
    pub address_structured: crate::address_input::StructuredAddressInput,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub ide_number: Option<String>,
    /// Story 85-4a (AC-11) — numéro TVA du contact (suisse `CHE…` contrôlé,
    /// étranger de 2 à 20 lettres ou chiffres), facultatif ; au `PUT`,
    /// remplacement complet comme les autres champs.
    #[serde(default)]
    pub vat_number: Option<String>,
    /// Numéro de client (Story 16-3b, #151). Absent/null/`""` = non renseigné
    /// — `normalize_optional` effondre le vide en `None`, sans quoi deux
    /// contacts soumis avec `""` percuteraient l'unicité.
    #[serde(default)]
    pub client_number: Option<String>,
    #[serde(default)]
    pub default_payment_terms: Option<String>,
    /// Délai de paiement en jours (#245). Absent/null = effacé (PUT full-payload).
    #[serde(default)]
    pub default_payment_terms_days: Option<i32>,
    /// Langue de correspondance (Story 20-3b1). Absent/null = héritage instance.
    #[serde(default)]
    pub language: Option<Language>,
    /// Civilité (Story 20-3b1). Absent = `Neutre`.
    #[serde(default)]
    pub salutation: Option<Salutation>,
    pub version: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveContactRequest {
    pub version: i32,
}

/// Corps de `PUT /contacts/{id}/reactivate` (#2304).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactivateContactRequest {
    pub version: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactResponse {
    pub id: i64,
    pub company_id: i64,
    pub contact_type: ContactType,
    pub name: String,
    /// Prénom / nom (#213) — renseignés pour les Personne.
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub is_client: bool,
    pub is_supplier: bool,
    /// Chaîne d'affichage dérivée (#213).
    pub address: Option<String>,
    /// Adresse structurée (source de vérité éditable côté frontend, #213).
    pub address_structured: crate::address_input::StructuredAddressInput,
    /// `false` si le pays de l'adresse n'est pas un code ISO 3166-1 alpha-2
    /// connu — un contact enregistré avant la 0.17.4 avec « SU », par exemple
    /// (#817) : la QR-facture de ce contact ne pourra pas être produite, et
    /// l'écran le signale. `true` sans adresse.
    pub address_country_known: bool,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// Forme normalisée `"CHE109322551"`. Le frontend la formate pour l'affichage.
    pub ide_number: Option<String>,
    /// Story 85-4a (AC-11) — numéro TVA, forme normalisée (`CHE…` sans suffixe).
    pub vat_number: Option<String>,
    /// Numéro de client attribué par l'émetteur (Story 16-3b, #151).
    pub client_number: Option<String>,
    pub default_payment_terms: Option<String>,
    /// Délai de paiement en jours (#245). `null` = non renseigné.
    pub default_payment_terms_days: Option<i32>,
    /// Libellé localisé des conditions de paiement (#245), généré côté
    /// serveur dans la **langue du contact** (fallback langue d'instance) —
    /// le i18n frontend ne connaît que la locale UI. `null` si `days` absent.
    pub default_payment_terms_label: Option<String>,
    /// Langue de correspondance (Story 20-3b1). `null` = héritage instance.
    pub language: Option<Language>,
    /// Civilité (Story 20-3b1).
    pub salutation: Salutation,
    pub active: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    /// Nombre de factures émises du contact — validées, ou annulées par un avoir
    /// (Story 72-6a, #2083). Au-delà de zéro, un client le reste : la case
    /// « Client » est grisée et `PUT` refuse de la décocher. Absent (omis) là où
    /// la réponse se construit sans lecture (candidats fournisseur).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_invoice_count: Option<i64>,
}

impl From<Contact> for ContactResponse {
    fn from(c: Contact) -> Self {
        let address_country_known = c.structured_address().is_none()
            || crate::address_input::is_known_country(c.address_country.as_deref());
        Self {
            address_country_known,
            id: c.id,
            company_id: c.company_id,
            contact_type: c.contact_type,
            name: c.name,
            first_name: c.first_name,
            last_name: c.last_name,
            is_client: c.is_client,
            is_supplier: c.is_supplier,
            address_structured: crate::address_input::StructuredAddressInput {
                street: c.address_street.unwrap_or_default(),
                building: c.address_building.unwrap_or_default(),
                postal_code: c.address_postal_code.unwrap_or_default(),
                city: c.address_city.unwrap_or_default(),
                country: c.address_country,
            },
            address: c.address,
            email: c.email,
            phone: c.phone,
            // Copie directe — déjà normalisée en base via CheNumber::new().as_str()
            // au moment de l'INSERT. Pas de re-parse CheNumber ici.
            ide_number: c.ide_number,
            vat_number: c.vat_number,
            client_number: c.client_number,
            default_payment_terms: c.default_payment_terms,
            default_payment_terms_days: c.default_payment_terms_days,
            // Le libellé exige la Company (langue d'instance) + I18nBundle —
            // posé par `contact_response_with_label`, jamais par ce From.
            default_payment_terms_label: None,
            language: c.language,
            salutation: c.salutation,
            active: c.active,
            version: c.version,
            created_at: c.created_at,
            updated_at: c.updated_at,
            client_invoice_count: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Validation email caractère-par-caractère (pas de crate `regex` dans le workspace).
///
/// Format minimal RFC 5322 simplifié : `{local}@{domain}.{tld}` sans whitespace.
/// **Limite connue v0.1** : `user@@domain.ch` est faussement accepté (dette
/// intentionnelle documentée dans la spec 4.1).
///
/// `pub(crate)` (Story 17-4a) : réutilisé par `routes/setup` et `routes/users`
/// pour valider l'email optionnel du compte (recovery #122).
pub(crate) fn is_valid_email_simple(s: &str) -> bool {
    let Some(at_pos) = s.find('@') else {
        return false;
    };
    let (local, rest) = s.split_at(at_pos);
    let domain = &rest[1..];
    !local.is_empty()
        && !local.contains(char::is_whitespace)
        && !domain.is_empty()
        && !domain.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

/// Récupère la company courante (v0.1 single-company).
/// Normalise un `Option<String>` en retirant les whitespace et trim ;
/// retourne `None` si vide après trim.
///
/// `pub(crate)` (Story 17-4a) : réutilisé pour normaliser l'email optionnel
/// du compte (vide → `None` = effaçage).
/// ⚠️ **« Vide » se juge sur ce qui MARQUE, pas sur `trim().is_empty()`.**
/// `str::trim` suit la propriété Unicode `White_Space`, qui **n'inclut pas** les
/// caractères de largeur nulle : `U+200B` (ZWSP), `U+FEFF` (BOM) et `U+2060`
/// (word joiner) traversent `trim()` intacts. Une valeur qui n'en contient que
/// de ceux-là est vide **pour l'utilisateur** — le champ paraît vide à l'écran —
/// mais serait stockée comme une valeur ordinaire.
///
/// Le coût est concret sur le numéro de client (16-3b), dont l'unicité est
/// portée par un index : deux fiches où l'utilisateur croit avoir laissé le
/// champ vide se percutent en **409 `CLIENT_NUMBER_ALREADY_EXISTS`**, sur une
/// valeur qu'il ne peut ni voir ni effacer. C'est exactement ce que
/// `empty_client_number_is_stored_as_null_and_never_collides` promet
/// d'empêcher, et que le seul `trim()` ne tenait pas.
///
/// Une valeur qui **mélange** invisible et visible passe inchangée : seule la
/// valeur intégralement invisible est ramenée à `None`.
///
/// Le prédicat vit dans `kesh_core::text` depuis la Story 22-1 : il était
/// écrit **deux fois** (ici et dans `kesh-qrbill/src/pdf.rs`), sur un motif de
/// non-dépendance réfuté en passe 3 de revue de la 16-3b. Les deux couches
/// subsistent — l'une décide ce qui entre en base, l'autre ce qui s'imprime,
/// et le PDF doit tenir même face à une base qui n'est pas passée par cette
/// route — mais elles consultent désormais **la même source**.
pub(crate) fn normalize_optional(s: Option<String>) -> Option<String> {
    s.and_then(|v| {
        let t = v.trim();
        if t.is_empty() || t.chars().all(is_invisible) {
            None
        } else {
            Some(t.to_string())
        }
    })
}

/// Valide + normalise un IDE optionnel via `CheNumber`.
/// Retourne la forme normalisée (12 chars `"CHE123456789"`).
fn validate_optional_ide(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(s) = raw else { return Ok(None) };
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let che = CheNumber::new(trimmed).map_err(|_| {
        AppError::Validation("Numéro IDE suisse invalide (format ou checksum)".into())
    })?;
    Ok(Some(che.as_str().to_string()))
}

/// Story 85-4a (AC-11, C-4a-14) — le numéro TVA optionnel d'un contact, par la
/// fonction pure unique de `kesh-core` (règle des inscriptions) ; vide → `None`.
/// Refus `400 CONTACT_VAT_NUMBER_INVALID`, `details { field: "vatNumber" }`.
fn validate_optional_vat_number(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(s) = raw else { return Ok(None) };
    if s.trim().is_empty() {
        return Ok(None);
    }
    // Revue de code P1 (M1), P2 (L-1) : la cause fermée vient de `kesh-core`
    // (numéro suisse ou étranger), traduite à la réponse.
    kesh_core::accounting::vat_settings::normaliser_numero_tva_contact(&s)
        .map(Some)
        .map_err(|cause| {
            DbError::VatDocumentRefused(
                kesh_db::errors::RefusDocumentTva::ContactVatNumberInvalid { cause },
            )
            .into()
        })
}

/// Validation commune des champs métier (create + update).
struct ValidatedFields {
    contact_type: ContactType,
    /// Nom canonique d'affichage/QR (#213) : raison sociale (Entreprise) ou
    /// « Prénom Nom » recomposé (Personne).
    name: String,
    first_name: Option<String>,
    last_name: Option<String>,
    is_client: bool,
    is_supplier: bool,
    address_structured: Option<kesh_db::entities::address::StructuredAddress>,
    email: Option<String>,
    phone: Option<String>,
    ide_number: Option<String>,
    client_number: Option<String>,
    default_payment_terms: Option<String>,
    default_payment_terms_days: Option<i32>,
}

#[allow(clippy::too_many_arguments)]
fn validate_common(
    contact_type: ContactType,
    name: String,
    first_name: Option<String>,
    last_name: Option<String>,
    is_client: bool,
    is_supplier: bool,
    address_structured: crate::address_input::StructuredAddressInput,
    email: Option<String>,
    phone: Option<String>,
    ide_number: Option<String>,
    client_number: Option<String>,
    default_payment_terms: Option<String>,
    default_payment_terms_days: Option<i32>,
    // #817 (0.17.4) — le pays déjà enregistré (mise à jour), `None` à la
    // création : un pays inchangé est toléré même hors de la liste ISO.
    stored_country: Option<&str>,
    // #2297 — le nom déjà enregistré (mise à jour), `None` à la création : un nom
    // inchangé est toléré même au-delà de `MAX_NAME_LEN`.
    stored_name: Option<&str>,
) -> Result<ValidatedFields, AppError> {
    // #213 — Personne : prénom + nom séparés, `name` recomposé « Prénom Nom ».
    // Entreprise : raison sociale unique (prénom/nom laissés vides).
    // #1343 (0.20.0) — un champ fait de caractères invisibles (U+00AD seul, que
    // `trim` laisse) est refusé en le nommant ; vide, il garde le message d'avant.
    let (trimmed_name, first_name, last_name) = match contact_type {
        ContactType::Personne => match (
            optional_visible(first_name.as_deref(), "Prénom")?,
            optional_visible(last_name.as_deref(), "Nom")?,
        ) {
            (Some(f), Some(l)) => {
                // Story 48-15 (#1334) — chacun borné à sa colonne (`VARCHAR(70)`),
                // avant le nom composé : le refus nomme le champ, au lieu du
                // `DATA_LENGTH_OR_RANGE` générique de MariaDB.
                validate_text_len(&f, PERSON_NAME_PART_MAX, "Prénom")?;
                validate_text_len(&l, PERSON_NAME_PART_MAX, "Nom")?;
                (format!("{f} {l}"), Some(f), Some(l))
            }
            _ => {
                return Err(AppError::Validation(
                    "Le prénom et le nom sont obligatoires pour une personne".into(),
                ));
            }
        },
        ContactType::Entreprise => {
            let Some(n) = optional_visible(Some(&name), "Raison sociale")? else {
                return Err(AppError::Validation(
                    "La raison sociale est obligatoire pour une entreprise".into(),
                ));
            };
            (n, None, None)
        }
    };
    let len = trimmed_name.chars().count();
    // L'ancien nom se compare après la même mise en forme : il a pu s'enregistrer
    // avec des accents décomposés.
    if len > MAX_NAME_LEN && stored_name.map(rogner_et_composer).as_ref() != Some(&trimmed_name) {
        let sujet = match contact_type {
            ContactType::Personne => {
                format!(
                    "Le prénom et le nom ensemble dépassent {MAX_NAME_LEN} caractères, \
                     espace compris ({len})"
                )
            }
            ContactType::Entreprise => format!("Le nom dépasse {MAX_NAME_LEN} caractères ({len})"),
        };
        return Err(AppError::Validation(format!(
            "{sujet} : la QR-facture et la banque n'en admettent pas davantage."
        )));
    }

    // Adresse structurée (#213) : longueurs SIX type S, bloc vide → None ; pays
    // connu de la liste ISO, sauf s'il est inchangé (#817).
    let address_structured = address_structured.validate_optional_keeping(stored_country)?;

    let email = normalize_optional(email);
    if let Some(ref e) = email {
        if e.chars().count() > MAX_EMAIL_LEN {
            return Err(AppError::Validation(format!(
                "L'email doit faire au plus {MAX_EMAIL_LEN} caractères"
            )));
        }
        if !is_valid_email_simple(e) {
            return Err(AppError::Validation("Format d'email invalide".into()));
        }
    }

    let phone = normalize_optional(phone);
    if let Some(ref p) = phone
        && p.chars().count() > MAX_PHONE_LEN
    {
        return Err(AppError::Validation(format!(
            "Le téléphone doit faire au plus {MAX_PHONE_LEN} caractères"
        )));
    }

    let default_payment_terms = normalize_optional(default_payment_terms);
    if let Some(ref t) = default_payment_terms
        && t.chars().count() > MAX_PAYMENT_TERMS_LEN
    {
        return Err(AppError::Validation(format!(
            "Les conditions de paiement doivent faire au plus {MAX_PAYMENT_TERMS_LEN} caractères"
        )));
    }

    // #245 : borne 0..=MAX_PAYMENT_TERMS_DAYS — chaîne FR en dur, cohérent
    // avec les autres messages de validate_common (aucun i18n dans ce fichier).
    if let Some(d) = default_payment_terms_days
        && !(0..=MAX_PAYMENT_TERMS_DAYS).contains(&d)
    {
        return Err(AppError::Validation(format!(
            "Le délai de paiement doit être compris entre 0 et {MAX_PAYMENT_TERMS_DAYS} jours"
        )));
    }

    // Story 16-3b : `normalize_optional` AVANT toute chose — `""` n'est pas
    // `NULL` pour un index UNIQUE, et le cas majoritaire (aucun numéro) se
    // percuterait dès le deuxième contact.
    let client_number = normalize_optional(client_number);
    if let Some(ref cn) = client_number
        && cn.chars().count() > MAX_CLIENT_NUMBER_LEN
    {
        return Err(AppError::Validation(format!(
            "Le numéro de client doit faire au plus {MAX_CLIENT_NUMBER_LEN} caractères"
        )));
    }
    // Story 22-1, revue passe 1 (CRITICAL) : la forme CANONIQUE peut être plus
    // longue que la valeur saisie — NFKC décompose les ligatures (`ﬁ` → `fi`)
    // et `to_lowercase` étend certains caractères (`İ` → `i` + U+0307) : 50
    // caractères saisis peuvent en canoniser 100, au-delà du VARCHAR(50) de la
    // colonne de comparaison. Sans cette garde, l'INSERT échouerait en 1406
    // (mode strict) → un 400 générique au message trompeur pour une saisie qui
    // respecte pourtant la limite affichée. Prouvé par exécution en revue.
    if let Some(ref cn) = client_number
        && kesh_core::text::canonical_key(cn).chars().count() > MAX_CLIENT_NUMBER_LEN
    {
        return Err(AppError::Validation(format!(
            "La forme normalisée du numéro de client (accents et ligatures décomposés) \
             dépasse {MAX_CLIENT_NUMBER_LEN} caractères — raccourcissez-le"
        )));
    }

    let ide_number = validate_optional_ide(ide_number)?;

    Ok(ValidatedFields {
        contact_type,
        name: trimmed_name,
        first_name,
        last_name,
        is_client,
        is_supplier,
        address_structured,
        email,
        phone,
        ide_number,
        client_number,
        default_payment_terms,
        default_payment_terms_days,
    })
}

/// Libellé localisé des conditions de paiement depuis le délai en jours (#245).
///
/// Appelle `bundle.format(&locale, …)` **directement** (PAS `t`/`t_args` de
/// `errors.rs`, qui lisent la locale globale de la *requête*) : le libellé
/// doit être dans la langue du **contact**, indépendante de la locale UI.
///
/// `pub(crate)` : réutilisé par `routes/invoices` (libellé auto copié dans
/// `invoices.payment_terms` à la création).
pub(crate) fn payment_terms_label(
    days: i32,
    locale: kesh_i18n::Locale,
    i18n: &kesh_i18n::I18nBundle,
) -> String {
    let label = if days == 0 {
        // « Payable au comptant » / « Zahlbar sofort » / « Pagabile a vista »
        // / « Due upon receipt »
        i18n.format(&locale, "contact-payment-terms-immediate-label", None)
    } else {
        let mut args = kesh_i18n::FluentArgs::new();
        args.set("days", i64::from(days));
        i18n.format(&locale, "contact-payment-terms-days-label", Some(&args))
    };
    // Fluent entoure les variables interpolées de marques d'isolation BiDi
    // (U+2068 FSI / U+2069 PDI). Ce libellé est copié dans
    // `invoices.payment_terms` et imprimé sur le PDF (Helvetica WinAnsi,
    // aucun glyphe pour ces codepoints) → on les retire, texte 100 % LTR.
    label.replace(['\u{2068}', '\u{2069}'], "")
}

/// Construit la `ContactResponse` en posant le libellé localisé (#245).
///
/// **Tous les handlers qui renvoient un contact passent par ici** (list, get,
/// create, update, archive) — `ContactPicker` du formulaire facture consomme
/// l'endpoint list, un label absent y casserait le pré-remplissage.
fn contact_response_with_label(
    contact: Contact,
    company: &kesh_db::entities::company::Company,
    i18n: &kesh_i18n::I18nBundle,
    client_invoice_count: i64,
) -> ContactResponse {
    let language = crate::routes::invoice_email::resolve_language(&contact, company);
    let label = contact
        .default_payment_terms_days
        .map(|d| payment_terms_label(d, kesh_i18n::Locale::from(language.as_str()), i18n));
    let mut resp = ContactResponse::from(contact);
    resp.default_payment_terms_label = label;
    resp.client_invoice_count = Some(client_invoice_count);
    resp
}

/// Remappe les `UniqueConstraintViolation` de la table `contacts` vers leur code
/// client dédié, selon la contrainte violée :
///
/// - `uq_contacts_company_ide` → `IDE_ALREADY_EXISTS`
/// - `uq_contacts_company_client_number` → `CLIENT_NUMBER_ALREADY_EXISTS` (16-3b)
///
/// Toute autre violation est propagée telle quelle — c'est ce que vérifie
/// `map_contact_error_other_unique_maps_to_generic_conflict`.
///
/// **Note** : on ne matche que le **nom de contrainte** (`uq_contacts_company_ide`),
/// pas le nom de colonne (`ide_number`) — le format du message d'erreur
/// MariaDB peut varier entre versions (10.x vs 11.x, schéma préfixé ou non).
fn map_contact_error(err: DbError) -> AppError {
    if let DbError::UniqueConstraintViolation(ref m) = err
        && m.contains("uq_contacts_company_ide")
    {
        return AppError::IdeAlreadyExists("Un contact avec ce numéro IDE existe déjà".into());
    }
    // Story 16-3b : même nature, même table, donc même code HTTP (409). La
    // contrainte porte sur la colonne GÉNÉRÉE `client_number_uniq`, mais c'est
    // bien son NOM (`uq_contacts_company_client_number`) qui apparaît dans le
    // message MariaDB — et c'est le nom de contrainte qu'on matche, jamais
    // celui de la colonne, pour la raison déjà documentée ci-dessus.
    if let DbError::UniqueConstraintViolation(ref m) = err
        && m.contains("uq_contacts_company_client_number")
    {
        return AppError::ClientNumberAlreadyExists(
            "Un contact avec ce numéro de client existe déjà".into(),
        );
    }
    AppError::from(err)
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// GET /api/v1/contacts — liste paginée avec filtres.
/// Story 6.2: Scoped by current_user.company_id.
pub async fn list_contacts(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListContactsQuery>,
) -> Result<Json<ListResponse<ContactResponse>>, AppError> {
    // Story 32-4a — société d'abord, bornes, défauts du tri et lecture :
    // `services::carnet::lister`. Le libellé reste ici (présentation).
    let demande = carnet::DemandeListeContacts {
        search: params.search,
        contact_type: params.contact_type,
        is_client: params.is_client,
        is_supplier: params.is_supplier,
        include_archived: params.include_archived,
        sort_by: params.sort_by,
        sort_direction: params.sort_direction,
        limit: params.limit,
        offset: params.offset,
    };
    let carnet::PageContacts {
        page: result,
        societe: company,
        nb_factures: counts,
    } = carnet::lister(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        demande,
    )
    .await?;

    Ok(Json(ListResponse {
        items: result
            .items
            .into_iter()
            .map(|c| {
                let n = counts.get(&c.id).copied().unwrap_or(0);
                contact_response_with_label(c, &company, &state.i18n, n)
            })
            .collect(),
        total: result.total,
        limit: result.limit,
        offset: result.offset,
    }))
}

/// GET /api/v1/contacts/{id} — retourne un contact par ID.
/// Story 6.2: Scoped by current_user.company_id.
pub async fn get_contact(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<ContactResponse>, AppError> {
    // Story 32-4a — le contact (scopé à la société, 404 sinon), puis la société
    // pour la langue d'instance (#245) : `services::carnet::detail`.
    let carnet::FicheContact {
        contact,
        societe: company,
        nb_factures,
    } = carnet::detail(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        id,
    )
    .await?;
    Ok(Json(contact_response_with_label(
        contact,
        &company,
        &state.i18n,
        nb_factures,
    )))
}

/// Paramètres de `GET /api/v1/contacts/{id}/account` (Story 72-1) : la page et
/// le sens de la chronologie.
#[derive(Debug, Deserialize)]
pub struct CustomerAccountQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub order: Option<String>,
}

/// GET /api/v1/contacts/{id}/account — le compte d'un client (Story 72-1,
/// #2083) : solde ventilé (ligne de la balance âgée), factures ouvertes, frais
/// de rappel, chronologie. Tout rôle, lecture, sans trace ; `404` pour un
/// contact absent ou d'une autre société. `services::comptes_clients::compte`.
pub async fn get_customer_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Query(q): Query<CustomerAccountQuery>,
) -> Result<Json<crate::services::comptes_clients::CompteClient>, AppError> {
    let compte = crate::services::comptes_clients::compte(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        id,
        crate::services::comptes_clients::DemandeCompteClient {
            limit: q.limit,
            offset: q.offset,
            order: q.order,
        },
    )
    .await?;
    Ok(Json(compte))
}

/// POST /api/v1/contacts — crée un contact.
/// Story 6.2: Scoped by current_user.company_id.
pub async fn create_contact(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateContactRequest>,
) -> Result<(StatusCode, Json<ContactResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;

    let v = validate_common(
        req.contact_type,
        req.name,
        req.first_name,
        req.last_name,
        req.is_client,
        req.is_supplier,
        req.address_structured,
        req.email,
        req.phone,
        req.ide_number,
        req.client_number,
        req.default_payment_terms,
        req.default_payment_terms_days,
        None,
        None,
    )?;

    let a = v.address_structured.as_ref();
    let new = NewContact {
        company_id: company.id,
        contact_type: v.contact_type,
        name: v.name,
        first_name: v.first_name,
        last_name: v.last_name,
        is_client: v.is_client,
        is_supplier: v.is_supplier,
        // `address` (chaîne dérivée) recomposée par le repo depuis les champs structurés.
        address: None,
        address_street: a.map(|s| s.street.clone()),
        address_building: a.map(|s| s.building.clone()),
        address_postal_code: a.map(|s| s.postal_code.clone()),
        address_city: a.map(|s| s.city.clone()),
        address_country: a.map(|s| s.country.clone()),
        email: v.email,
        phone: v.phone,
        ide_number: v.ide_number,
        vat_number: validate_optional_vat_number(req.vat_number)?,
        client_number: v.client_number,
        default_payment_terms: v.default_payment_terms,
        default_payment_terms_days: v.default_payment_terms_days,
        // Story 20-3b1 : enums typés — serde a déjà rejeté toute valeur
        // invalide (400 body parse). Civilité absente = Neutre.
        language: req.language,
        salutation: req.salutation.unwrap_or_default(),
    };

    let contact = contacts::create(&state.pool, current_user.acteur(), new)
        .await
        .map_err(map_contact_error)?;

    Ok((
        StatusCode::CREATED,
        Json({
            let n = invoices::count_issued_by_contact(&state.pool, contact.company_id, contact.id)
                .await?;
            contact_response_with_label(contact, &company, &state.i18n, n)
        }),
    ))
}

/// PUT /api/v1/contacts/{id} — met à jour un contact.
/// Story 6.2: Scoped by current_user.company_id.
pub async fn update_contact(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateContactRequest>,
) -> Result<Json<ContactResponse>, AppError> {
    // Story 6.2: Multi-tenant scoping via find_by_id_in_company (IDOR check)
    let existing = contacts::find_by_id_in_company(&state.pool, id, current_user.company_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    let v = validate_common(
        req.contact_type,
        req.name,
        req.first_name,
        req.last_name,
        req.is_client,
        req.is_supplier,
        req.address_structured,
        req.email,
        req.phone,
        req.ide_number,
        req.client_number,
        req.default_payment_terms,
        req.default_payment_terms_days,
        // #817 — le pays stocké : inchangé, il est toléré même hors liste ISO.
        existing.address_country.as_deref(),
        // #2297 — le nom stocké : inchangé, il est toléré même trop long.
        Some(&existing.name),
    )?;

    let a = v.address_structured.as_ref();
    let changes = ContactUpdate {
        contact_type: v.contact_type,
        name: v.name,
        first_name: v.first_name,
        last_name: v.last_name,
        is_client: v.is_client,
        is_supplier: v.is_supplier,
        address: None,
        address_street: a.map(|s| s.street.clone()),
        address_building: a.map(|s| s.building.clone()),
        address_postal_code: a.map(|s| s.postal_code.clone()),
        address_city: a.map(|s| s.city.clone()),
        address_country: a.map(|s| s.country.clone()),
        email: v.email,
        phone: v.phone,
        ide_number: v.ide_number,
        // Story 85-4a (AC-11) : remplacement complet, comme les autres champs.
        vat_number: validate_optional_vat_number(req.vat_number)?,
        client_number: v.client_number,
        default_payment_terms: v.default_payment_terms,
        default_payment_terms_days: v.default_payment_terms_days,
        // Story 20-3b1 : cf. create_contact — enums typés validés par serde.
        language: req.language,
        salutation: req.salutation.unwrap_or_default(),
    };

    let contact = contacts::update(&state.pool, id, req.version, current_user.acteur(), changes)
        .await
        .map_err(map_contact_error)?;

    // #245 : Company requise pour la langue d'instance (fallback du libellé).
    let company = get_company_for(&current_user, &state.pool).await?;
    Ok(Json({
        let n =
            invoices::count_issued_by_contact(&state.pool, contact.company_id, contact.id).await?;
        contact_response_with_label(contact, &company, &state.i18n, n)
    }))
}

/// PUT /api/v1/contacts/{id}/archive — archive un contact.
/// Story 6.2: Scoped by current_user.company_id via find_by_id_in_company.
pub async fn archive_contact(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<ArchiveContactRequest>,
) -> Result<Json<ContactResponse>, AppError> {
    // Story 6.2: Multi-tenant scoping via find_by_id_in_company (IDOR check)
    let _existing = contacts::find_by_id_in_company(&state.pool, id, current_user.company_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    let contact = contacts::archive(&state.pool, id, req.version, current_user.acteur()).await?;

    // #245 : uniformité API — le libellé est posé sur les 5 endpoints contacts.
    let company = get_company_for(&current_user, &state.pool).await?;
    Ok(Json({
        let n =
            invoices::count_issued_by_contact(&state.pool, contact.company_id, contact.id).await?;
        contact_response_with_label(contact, &company, &state.i18n, n)
    }))
}

/// PUT /api/v1/contacts/{id}/reactivate — réactive un contact archivé (#2304).
///
/// Un contact déjà actif est rendu tel quel. `409 CLIENT_NUMBER_ALREADY_EXISTS`
/// quand un contact actif porte son numéro de client, avec le porteur dans
/// `details`. La société est filtrée par le dépôt : `404` pour celle d'un autre.
pub async fn reactivate_contact(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<ReactivateContactRequest>,
) -> Result<Json<ContactResponse>, AppError> {
    let contact = contacts::reactivate(
        &state.pool,
        current_user.company_id,
        id,
        req.version,
        current_user.acteur(),
    )
    .await
    .map_err(map_contact_error)?;

    let company = get_company_for(&current_user, &state.pool).await?;
    let n = invoices::count_issued_by_contact(&state.pool, contact.company_id, contact.id).await?;
    Ok(Json(contact_response_with_label(
        contact,
        &company,
        &state.i18n,
        n,
    )))
}

// ---------------------------------------------------------------------------
// Tests unitaires
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;

    #[test]
    fn email_valid_cases() {
        assert!(is_valid_email_simple("user@domain.ch"));
        assert!(is_valid_email_simple("user@subdomain.domain.com"));
        assert!(is_valid_email_simple("a@b.co"));
    }

    #[test]
    fn email_invalid_cases() {
        assert!(!is_valid_email_simple("no-at-sign.com"));
        assert!(!is_valid_email_simple("@no-local.com"));
        assert!(!is_valid_email_simple("user@.ch"));
        assert!(!is_valid_email_simple("user@ch"));
        assert!(!is_valid_email_simple("user name@domain.ch"));
        assert!(!is_valid_email_simple("user@domain..ch"));
        assert!(!is_valid_email_simple(""));
        assert!(!is_valid_email_simple("user@"));
    }

    #[test]
    fn validate_ide_normalizes_with_separators() {
        let result = validate_optional_ide(Some("CHE-109.322.551".to_string())).unwrap();
        assert_eq!(result, Some("CHE109322551".to_string()));
    }

    #[test]
    fn validate_ide_normalizes_mwst_suffix() {
        let result = validate_optional_ide(Some("CHE-109.322.551 MWST".to_string())).unwrap();
        assert_eq!(result, Some("CHE109322551".to_string()));
    }

    #[test]
    fn validate_ide_rejects_invalid_checksum() {
        let err = validate_optional_ide(Some("CHE-109.322.552".to_string()));
        assert!(err.is_err());
    }

    #[test]
    fn validate_ide_accepts_valid_zero_checksum() {
        // CHE-000.000.000 est VALIDE (modulo 11 : 0).
        let result = validate_optional_ide(Some("CHE-000.000.000".to_string())).unwrap();
        assert_eq!(result, Some("CHE000000000".to_string()));
    }

    #[test]
    fn validate_ide_empty_is_none() {
        assert_eq!(validate_optional_ide(Some("".to_string())).unwrap(), None);
        assert_eq!(
            validate_optional_ide(Some("   ".to_string())).unwrap(),
            None
        );
        assert_eq!(validate_optional_ide(None).unwrap(), None);
    }

    /// Story 22-1, revue passe 1 (CRITICAL) : une saisie de 50 caractères dont
    /// la forme CANONIQUE en fait 100 (`ﬁ` NFKC → `fi`) est refusée en 400 au
    /// message explicite — sans cette garde, l'INSERT échouait en 1406 brut.
    #[test]
    fn client_number_whose_canonical_form_overflows_is_rejected_with_a_named_message() {
        // 50 ligatures = 50 caractères saisis (borne respectée), 100 canonisés.
        let fifty_ligatures = "\u{FB01}".repeat(50);
        assert_eq!(fifty_ligatures.chars().count(), 50);
        assert_eq!(
            kesh_core::text::canonical_key(&fifty_ligatures)
                .chars()
                .count(),
            100
        );
        let result = validate_common(
            ContactType::Personne,
            "Test Overflow".into(),
            Some("A".into()),
            Some("B".into()),
            true,
            false,
            crate::address_input::StructuredAddressInput::default(),
            None,
            None,
            None,
            Some(fifty_ligatures),
            None,
            None,
            None,
            None,
        );
        let Err(err) = result else {
            panic!("une canonique de 100 caractères doit être refusée");
        };
        match err {
            AppError::Validation(msg) => assert!(
                msg.contains("forme normalisée"),
                "le message doit nommer la cause réelle : {msg}"
            ),
            other => panic!("attendu Validation, obtenu {other:?}"),
        }
    }

    #[test]
    fn map_contact_error_ide_unique_maps_to_dedicated_variant() {
        let err = DbError::UniqueConstraintViolation("uq_contacts_company_ide".into());
        let app_err = map_contact_error(err);
        match app_err {
            AppError::IdeAlreadyExists(_) => {}
            other => panic!("expected IdeAlreadyExists, got {other:?}"),
        }
    }

    /// Story 16-3b : la contrainte jumelle rend la variante dédiée.
    #[test]
    fn map_contact_error_client_number_unique_maps_to_dedicated_variant() {
        let err = DbError::UniqueConstraintViolation("uq_contacts_company_client_number".into());
        match map_contact_error(err) {
            AppError::ClientNumberAlreadyExists(_) => {}
            other => panic!("expected ClientNumberAlreadyExists, got {other:?}"),
        }
    }

    /// Story 16-3b — **non-sur-capture**, dans les DEUX sens.
    ///
    /// `map_contact_error` matche par `contains` : avec deux contraintes sur la
    /// même table, rien ne garantit a priori qu'aucune ne capture l'autre. Une
    /// sur-capture rendrait le mauvais code d'erreur au frontend, qui branche
    /// les codes un par un.
    #[test]
    fn map_contact_error_does_not_confuse_the_two_contact_constraints() {
        match map_contact_error(DbError::UniqueConstraintViolation(
            "Duplicate entry 'CHE109322551' for key 'uq_contacts_company_ide'".into(),
        )) {
            AppError::IdeAlreadyExists(_) => {}
            other => panic!("l'IDE ne doit PAS être capturé par le numéro de client : {other:?}"),
        }
        match map_contact_error(DbError::UniqueConstraintViolation(
            "Duplicate entry '1-CLI-1' for key 'uq_contacts_company_client_number'".into(),
        )) {
            AppError::ClientNumberAlreadyExists(_) => {}
            other => panic!("le numéro de client ne doit PAS être capturé par l'IDE : {other:?}"),
        }
    }

    /// Story 16-3b : la variante rend bien un **409**, et non un 500.
    ///
    /// Le contrôle de la CHAÎNE `CLIENT_NUMBER_ALREADY_EXISTS` — l'interface
    /// réelle avec le frontend — est fait par `client_number_conflict_has_its_own_code`
    /// dans `errors.rs`, seul endroit où le corps de la réponse est lisible
    /// (helper `response_body`). Ce test-ci ne couvre que le statut : son nom le
    /// disait autrefois davantage qu'il ne le vérifiait.
    #[test]
    fn client_number_conflict_renders_409() {
        let response = AppError::ClientNumberAlreadyExists("déjà pris".into()).into_response();
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }

    #[test]
    fn map_contact_error_other_unique_maps_to_generic_conflict() {
        let err = DbError::UniqueConstraintViolation("some_other_constraint".into());
        let app_err = map_contact_error(err);
        // Doit être mappé en AppError::Database (pas IdeAlreadyExists).
        match app_err {
            AppError::Database(_) => {}
            other => panic!("expected Database, got {other:?}"),
        }
    }

    #[test]
    fn normalize_optional_trims_and_collapses_empty_to_none() {
        assert_eq!(
            normalize_optional(Some("  hello  ".into())),
            Some("hello".into())
        );
        assert_eq!(normalize_optional(Some("   ".into())), None);
        assert_eq!(normalize_optional(Some("".into())), None);
        assert_eq!(normalize_optional(None), None);
    }

    /// Une valeur faite **uniquement** de caractères invisibles est vide pour
    /// l'utilisateur, et doit l'être pour la base.
    ///
    /// ⚠️ `trim()` ne suffit pas : la propriété Unicode `White_Space` n'inclut
    /// pas les caractères de largeur nulle. Sans ce traitement, deux fiches où
    /// l'utilisateur croit avoir laissé le numéro de client vide se percutent
    /// en 409 sur une valeur invisible qu'il ne peut ni voir ni effacer.
    #[test]
    fn normalize_optional_collapses_invisible_only_values_to_none() {
        for (label, value) in [
            ("ZWSP U+200B", "\u{200B}"),
            ("BOM U+FEFF", "\u{FEFF}"),
            ("word joiner U+2060", "\u{2060}"),
            ("soft hyphen U+00AD", "\u{00AD}"),
            ("ZWSP entouré d'espaces", "  \u{200B}  "),
            ("plusieurs invisibles", "\u{200B}\u{FEFF}\u{2060}"),
        ] {
            assert_eq!(
                normalize_optional(Some(value.into())),
                None,
                "« {label} » doit être ramené à None"
            );
        }
    }

    /// ⚠️ Le pendant du test précédent, et il est indispensable : une garde trop
    /// large mangerait des valeurs légitimes. Un invisible **entouré de
    /// visible** doit passer INCHANGÉ — c'est du contenu réel, mal collé.
    #[test]
    fn normalize_optional_keeps_values_mixing_visible_and_invisible() {
        assert_eq!(
            normalize_optional(Some("CLI\u{200B}-1".into())),
            Some("CLI\u{200B}-1".into())
        );
        assert_eq!(
            normalize_optional(Some("  CLI-1\u{FEFF}  ".into())),
            Some("CLI-1\u{FEFF}".into())
        );
    }
}
