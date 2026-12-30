//! Routes CRUD pour les comptes du plan comptable.
//!
//! La lecture du plan (`list_accounts`) passe par la couche de services
//! (`crate::services::plan_comptable`, Story 32-3), qui porte son contrôle
//! d'accès ; les mutations restent ici.

use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

use kesh_core::accounting::vat_defaults::{
    CodeCandidat, CompteAProposer, choisir_code, indication_pour, proposer_defaut,
};
use kesh_db::entities::Acteur;
use kesh_db::entities::account::{
    Account, AccountRole, AccountType, AccountUpdate, CurrencyChange, DefaultVatCodeChange,
    FreezeTarget, GroupKind, GroupMember, GroupProposal, MAX_VAT_DEFAULTS_PER_REQUEST,
    MirrorChange, NewAccount, OwnFxAccounts, OwnFxAccountsChange, ParentChange,
};
use kesh_db::errors::{DbError, FxAccountField, FxAccountReason, GroupStepError, map_db_error};
use kesh_db::repositories::{accounts, letterings};

use crate::AppState;
use crate::dates_recues::borner_opt;
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::services::acces::ContexteAcces;
use crate::services::plan_comptable;

use super::tx::begin;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAccountsQuery {
    #[serde(default)]
    pub include_archived: bool,
}

/// Paramètres de `GET /api/v1/accounts/export` (Story 100-1, #2056).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlanQuery {
    /// `pdf` ou `csv`, minuscules strictes ; contrôlé avant tout accès.
    pub format: Option<String>,
    /// Inclure les comptes archivés (faux par défaut).
    #[serde(default)]
    pub include_archived: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountRequest {
    pub number: String,
    pub name: String,
    pub account_type: AccountType,
    pub parent_id: Option<i64>,
    /// Rôle métier explicite (Story 14-3a) — optionnel, `null` par défaut.
    #[serde(default)]
    pub role: Option<AccountRole>,
    /// Postabilité (Story 14-3a) — optionnel, `true` par défaut.
    #[serde(default = "default_true")]
    pub postable: bool,
    /// Devise (Story 37-1, AC-4), code ISO 4217 ; absente ou `null` = CHF.
    /// `"CHF"` (toute casse) est normalisé en CHF avant tout contrôle.
    #[serde(default)]
    pub currency: Option<String>,
    /// Compte de gains de change propre (Story 37-1, AC-4 bis) ; absent = par
    /// défaut. Va avec [`Self::fx_loss_account_id`].
    #[serde(default)]
    pub fx_gain_account_id: Option<i64>,
    /// Compte de pertes de change propre (Story 37-1, AC-4 bis).
    #[serde(default)]
    pub fx_loss_account_id: Option<i64>,
    /// Compte miroir (Story 47-2, AC-1) : un identifiant = posé ; absent ou
    /// `null` = aucun miroir. Les règles (cible de la société, de l'autre côté,
    /// compte de présentation, pas de chaîne) sont jugées par le dépôt.
    #[serde(default)]
    pub mirror_account_id: Option<i64>,
    /// Code TVA par défaut (Story tva1-4a, AC-4) : un identifiant = posé ;
    /// absent ou `null` = aucun. Jugé par le dépôt (code de la société, actif,
    /// compte qui n'est pas un compte de TVA).
    #[serde(default)]
    pub default_vat_code_id: Option<i64>,
}

fn default_true() -> bool {
    true
}

/// Le contrôle de forme d'un compte parent, **commun à la création et à la
/// modification** (correctif `fix-api-parent-compte`) : il existe, appartient
/// à la société courante et est actif. Sinon `400 VALIDATION_ERROR`.
///
/// Le scope société n'était pas vérifié à l'origine : un `parentId` d'une autre
/// société était accepté (code review 14-3a — d'autant plus sensible que
/// rattacher un enfant modifie la postabilité du parent). Lecture hors
/// transaction : le dépôt relit le parent sous verrou à la modification
/// (`accounts::update`), où il refuse en plus un cycle.
async fn check_parent_in_company(
    state: &AppState,
    parent_id: i64,
    company_id: i64,
) -> Result<(), AppError> {
    match accounts::find_by_id_in_company(&state.pool, parent_id, company_id).await? {
        None => Err(AppError::Validation("parent account not found".into())),
        Some(p) if !p.active => Err(AppError::Validation("parent account is archived".into())),
        Some(_) => Ok(()),
    }
}

/// Le nom d'un compte, `trim`é, non vide et de 255 octets au plus — contrôle
/// commun de la création, de la modification et de la route groupée (Story
/// 46-5a, AC-4). Sinon `400 VALIDATION_ERROR`.
fn checked_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err(AppError::Validation("name must not be empty".into()));
    }
    if trimmed.len() > 255 {
        return Err(AppError::Validation(
            "name must not exceed 255 characters".into(),
        ));
    }
    Ok(trimmed)
}

/// Le numéro et le nom d'un compte à créer, `trim`és : numéro non vide et de 10
/// octets au plus, puis le nom par [`checked_name`] — contrôle commun de
/// `POST /accounts` et de la création d'un groupe par `POST /accounts/groups`
/// (Story 46-5a, AC-4). Sinon `400 VALIDATION_ERROR`.
fn checked_number_and_name(number: &str, name: &str) -> Result<(String, String), AppError> {
    let trimmed_number = number.trim().to_string();
    if trimmed_number.is_empty() {
        return Err(AppError::Validation("number must not be empty".into()));
    }
    if trimmed_number.len() > 10 {
        return Err(AppError::Validation(
            "number must not exceed 10 characters".into(),
        ));
    }
    Ok((trimmed_number, checked_name(name)?))
}

/// Normalise une devise reçue (Story 37-1, AC-4) : `trim`, majuscules ASCII,
/// `CHF` → `None` (devise principale), code hors liste ISO 4217 →
/// `CURRENCY_UNKNOWN` (400). Avant tout autre contrôle de devise.
///
/// La valeur refusée est reprise dans le message et les `details` : elle est
/// **tronquée** à [`CURRENCY_ECHO_MAX`] caractères, une saisie illimitée ne
/// revenant pas deux fois dans la réponse (revue de code P1, 37-1-CR-P1-1).
fn normalize_currency(raw: &str) -> Result<Option<String>, AppError> {
    kesh_core::currency::normalize_foreign_currency(raw)
        .map(|code| code.map(String::from))
        .map_err(|_| {
            AppError::Database(DbError::CurrencyUnknown {
                value: raw.chars().take(CURRENCY_ECHO_MAX).collect(),
            })
        })
}

/// Nombre maximal de caractères d'une devise refusée repris dans la réponse
/// (`CURRENCY_UNKNOWN`) : un code ISO 4217 en compte trois.
const CURRENCY_ECHO_MAX: usize = 32;

/// Le refus de forme des comptes propres (Story 37-1, AC-4 bis) : l'un sans
/// l'autre → `FX_ACCOUNT_INVALID` `missing` sur le champ manquant, avant la
/// transaction.
fn own_fx_missing(missing_gain: bool, holder_account_id: Option<i64>) -> AppError {
    AppError::Database(DbError::FxAccountInvalid {
        field: if missing_gain {
            FxAccountField::Gain
        } else {
            FxAccountField::Loss
        },
        reason: FxAccountReason::Missing,
        holder_account_id,
    })
}

/// Comptes propres d'une création : les deux, ou aucun.
fn own_fx_for_create(
    gain: Option<i64>,
    loss: Option<i64>,
) -> Result<Option<OwnFxAccounts>, AppError> {
    match (gain, loss) {
        (None, None) => Ok(None),
        (Some(gain), Some(loss)) => Ok(Some(OwnFxAccounts { gain, loss })),
        (None, Some(_)) => Err(own_fx_missing(true, None)),
        (Some(_), None) => Err(own_fx_missing(false, None)),
    }
}

/// Comptes propres d'une modification (trois états, Story 37-1, AC-4 bis) :
/// les deux absents = inchangés ; les deux `null` = par défaut ; les deux
/// posés = comptes propres ; toute autre forme → `missing`.
fn own_fx_for_update(
    gain: Option<Option<i64>>,
    loss: Option<Option<i64>>,
    holder_account_id: i64,
) -> Result<OwnFxAccountsChange, AppError> {
    match (gain, loss) {
        (None, None) => Ok(OwnFxAccountsChange::Unchanged),
        (Some(None), Some(None)) => Ok(OwnFxAccountsChange::Company),
        (Some(Some(gain)), Some(Some(loss))) => {
            Ok(OwnFxAccountsChange::Own(OwnFxAccounts { gain, loss }))
        }
        // Le gain posé (perte absente ou `null`), ou le gain `null` et la perte
        // absente : c'est la perte qui manque.
        (Some(Some(_)), _) | (Some(None), None) => {
            Err(own_fx_missing(false, Some(holder_account_id)))
        }
        // Le gain absent, ou `null` face à une perte posée.
        _ => Err(own_fx_missing(true, Some(holder_account_id))),
    }
}

// Story 82-2a : le désérialiseur « absent / `null` / valeur » est partagé
// (`crate::extractors::present_or_null`), employé aussi par le geste
// « attributs de ligne ».
use crate::extractors::present_or_null;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
/// Sémantique **full-replace** — `role` et `postable` sont **obligatoires**.
///
/// `name` et `account_type` le sont déjà : omettre `name` produit un 400 depuis
/// toujours. Rendre les deux nouveaux champs optionnels aurait signifié qu'un
/// client corrigeant un libellé efface silencieusement le rôle du compte (ou
/// rende postable un compte qui ne l'était pas). Une donnée perdue en silence
/// est pire qu'un 400 explicite. Pour retirer un rôle, envoyer `role: null`.
pub struct UpdateAccountRequest {
    pub name: String,
    pub account_type: AccountType,
    /// `None` = champ **absent** du payload (rejeté en 400) ; `Some(None)` =
    /// `"role": null` explicite (retire le rôle) ; `Some(Some(r))` = rôle posé.
    ///
    /// Le double `Option` est indispensable : serde considère un `Option<T>`
    /// manquant comme `None`, donc un simple `Option<AccountRole>` aurait
    /// silencieusement **effacé le rôle** d'un compte dès qu'un client omet le
    /// champ — précisément la perte de donnée que le contrat full-replace veut
    /// empêcher.
    #[serde(default, deserialize_with = "present_or_null")]
    pub role: Option<Option<AccountRole>>,
    /// `None` = champ absent → 400. Optionnel côté serde uniquement pour que
    /// l'absence produise la **même** erreur explicite que `role` (un `bool` nu
    /// serait rejeté par serde en 422, incohérent pour le client).
    #[serde(default)]
    pub postable: Option<bool>,
    /// Story 25-2-a ([#382], [#274]) — autorise le changement d'`account_type`
    /// d'un compte **qui porte des écritures**. Absent ≡ `false`.
    ///
    /// ⚠️ **L'asymétrie avec `role` et `postable` ci-dessus est délibérée, et
    /// elle ne contredit pas le contrat full-replace.** Ces deux champs sont
    /// obligatoires parce que leur omission ferait **perdre une donnée en
    /// silence** — un client corrigeant un libellé effacerait le rôle du compte.
    /// Ici l'effet est inverse : le défaut est le défaut **sûr**, celui qui
    /// refuse. Rendre le champ obligatoire casserait tous les clients existants
    /// sans rien protéger de plus.
    ///
    /// Suit le motif `confirm_*` de `routes/bank_imports.rs` — le seul motif de
    /// confirmation explicite du dépôt, qu'il ne faut pas doubler d'un second.
    #[serde(default)]
    pub confirm_account_retype: bool,
    /// Devise (Story 37-1, AC-4) : `None` = champ **absent** → devise
    /// **inchangée** ; `Some(None)` = `null` → CHF ; `Some(Some(code))` = devise.
    ///
    /// ⚠️ **Pas de 400 sur l'absence, à la différence de `role`** : le motif du
    /// full-replace est d'éviter l'effacement silencieux d'une donnée ; ici
    /// « absent = inchangé » n'efface rien, et un 400 casserait tout client
    /// mono-devise qui ne connaît pas le champ. L'absence se résout dans le
    /// dépôt, sous le `FOR UPDATE` du compte.
    #[serde(default, deserialize_with = "present_or_null")]
    pub currency: Option<Option<String>>,
    /// Compte de gains de change propre (Story 37-1, AC-4 bis), mêmes trois
    /// états que `currency` (absent = inchangé, `null` = par défaut) ; va avec
    /// [`Self::fx_loss_account_id`].
    #[serde(default, deserialize_with = "present_or_null")]
    pub fx_gain_account_id: Option<Option<i64>>,
    /// Compte de pertes de change propre (Story 37-1, AC-4 bis).
    #[serde(default, deserialize_with = "present_or_null")]
    pub fx_loss_account_id: Option<Option<i64>>,
    /// Compte parent (correctif `fix-api-parent-compte`), mêmes trois états
    /// que `currency` : `None` = champ **absent** → parent **inchangé** ;
    /// `Some(None)` = `null` → le compte devient racine ; `Some(Some(id))` =
    /// le nouveau parent. Pas de 400 sur l'absence, pour la même raison que
    /// `currency` : un client qui ne connaît pas le champ ne détache rien.
    #[serde(default, deserialize_with = "present_or_null")]
    pub parent_id: Option<Option<i64>>,
    /// Compte miroir (Story 47-2, AC-1), mêmes trois états que `currency` :
    /// `None` = champ **absent** → miroir **inchangé** (un client qui ne
    /// connaît pas le champ n'efface rien) ; `Some(None)` = `null` → lien
    /// retiré ; `Some(Some(id))` = le miroir posé. Traduit en [`MirrorChange`]
    /// par [`mirror_for_update`], sans lecture préalable : le dépôt juge sous
    /// le `FOR UPDATE` du compte.
    #[serde(default, deserialize_with = "present_or_null")]
    pub mirror_account_id: Option<Option<i64>>,
    /// Code TVA par défaut (Story tva1-4a, AC-4), mêmes trois états que
    /// `mirrorAccountId` : absent = **inchangé** (aucune exigence neuve pour
    /// les clients existants), `null` = retiré, entier = posé. Traduit par
    /// [`default_vat_code_for_update`] ; jugé par le dépôt.
    #[serde(default, deserialize_with = "present_or_null")]
    pub default_vat_code_id: Option<Option<i64>>,
    pub version: i32,
}

/// Traduit les trois états de `defaultVatCodeId` d'un `PUT` (Story tva1-4a,
/// AC-4) en [`DefaultVatCodeChange`] : absent = inchangé, `null` = retiré,
/// entier = posé.
fn default_vat_code_for_update(field: Option<Option<i64>>) -> DefaultVatCodeChange {
    match field {
        None => DefaultVatCodeChange::Unchanged,
        Some(None) => DefaultVatCodeChange::Clear,
        Some(Some(id)) => DefaultVatCodeChange::Set(id),
    }
}

/// Traduit les trois états de `mirrorAccountId` d'un `PUT` (Story 47-2, AC-1)
/// en [`MirrorChange`] : absent = inchangé, `null` = retiré, entier = posé.
fn mirror_for_update(field: Option<Option<i64>>) -> MirrorChange {
    match field {
        None => MirrorChange::Unchanged,
        Some(None) => MirrorChange::Clear,
        Some(Some(id)) => MirrorChange::Set(id),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveAccountRequest {
    pub version: i32,
    /// Archiver un compte désigné dans les paramètres de facturation (Story 33-8,
    /// #486). Absent : `409 ACCOUNT_DESIGNATED_IN_SETTINGS`, qui nomme les réglages.
    #[serde(default)]
    pub confirm_designated: bool,
}

/// Story 14-3a (#269) — réactivation d'un compte archivé.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactivateAccountRequest {
    pub version: i32,
    /// Réactiver **sans** le rôle porté au moment de l'archivage (code review
    /// 14-3a, D4). `false` par défaut : la réactivation échoue en 409 si le rôle
    /// a été repris entre-temps, ce qui reste le comportement voulu quand
    /// l'utilisateur veut récupérer son rôle. Passer `true` est le geste
    /// « réactiver quand même », proposé par l'interface après ce 409.
    #[serde(default)]
    pub clear_role: bool,
}

/// Payload de `POST /api/v1/accounts/{id}/freeze` (Story 88-1a, AC-7) : pose
/// ou avance les bornes de gel. Champ **absent** = ne pas toucher cette borne ;
/// `null` est refusé (`400 VALIDATION_ERROR`) pour qu'un client ne croie pas
/// lever un gel par la pose.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreezeAccountRequest {
    /// Gel complet jusqu'à cette date incluse.
    #[serde(default, deserialize_with = "present_or_null")]
    pub full_through: Option<Option<NaiveDate>>,
    /// Gel des montants jusqu'à cette date incluse.
    #[serde(default, deserialize_with = "present_or_null")]
    pub amounts_through: Option<Option<NaiveDate>>,
}

/// Payload de `POST /api/v1/accounts/{id}/freeze/release` (Story 88-1a,
/// AC-7) : champ **absent** = garder la borne, `null` = la retirer, une date =
/// la reculer. Motif obligatoire.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnfreezeAccountRequest {
    #[serde(default, deserialize_with = "present_or_null")]
    pub full_through: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "present_or_null")]
    pub amounts_through: Option<Option<NaiveDate>>,
    /// ⛔ Obligatoire et non blanc. `#[serde(default)]` : absent, il vaut la
    /// chaîne vide et rend le même `400` que le motif blanc (non le `422` en
    /// texte d'un champ requis manquant).
    #[serde(default)]
    pub motif: String,
}

/// La cible de levée d'un champ reçu : absent → garder, `null` → retirer, une
/// date → reculer.
fn freeze_target(champ: Option<Option<NaiveDate>>) -> FreezeTarget {
    match champ {
        None => FreezeTarget::Keep,
        Some(None) => FreezeTarget::Remove,
        Some(Some(d)) => FreezeTarget::MoveBack(d),
    }
}

/// Un compte à ranger d'une proposition de `POST /accounts/groups` (Story
/// 46-5a), avec la `version` lue à l'aperçu.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct GroupMemberRequest {
    pub id: i64,
    pub version: i32,
}

/// Une proposition de `POST /accounts/groups` (Story 46-5a, contrat commun de
/// la fiche `46-5-aide-groupes-plan.md`) : `kind` dit ce que devient le compte
/// de groupe — créé, rattaché (groupe existant) ou réutilisé (compte sans
/// sous-compte qui devient groupe).
#[derive(Deserialize, Clone)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GroupRequest {
    Create {
        number: String,
        name: String,
        /// Parent du groupe ; absent ou `null` = racine.
        #[serde(default)]
        parent_id: Option<i64>,
        accounts: Vec<GroupMemberRequest>,
    },
    Attach {
        account_id: i64,
        accounts: Vec<GroupMemberRequest>,
    },
    Reuse {
        account_id: i64,
        accounts: Vec<GroupMemberRequest>,
    },
}

/// Corps de `POST /accounts/groups` (Story 46-5a).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyGroupsRequest {
    pub groups: Vec<GroupRequest>,
}

/// Réponse de `POST /accounts/groups` (Story 46-5a) : les groupes créés, les
/// comptes réutilisés comme groupe et les comptes réellement déplacés, au
/// format de `GET /accounts`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyGroupsResponse {
    pub created: Vec<AccountResponse>,
    pub reused: Vec<AccountResponse>,
    pub moved: Vec<AccountResponse>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountResponse {
    pub id: i64,
    pub company_id: i64,
    pub number: String,
    pub name: String,
    pub account_type: AccountType,
    pub parent_id: Option<i64>,
    pub active: bool,
    /// Rôle métier explicite, `null` si aucun (Story 14-3a).
    pub role: Option<AccountRole>,
    /// Postabilité — **indicatif en 14-3a**, appliqué à la saisie par 14-3b.
    pub postable: bool,
    /// Le compte se lettre-t-il (R4 du lettrage, Story 15-1b AC11) : actif ou
    /// passif, et désigné par aucun compte bancaire — archivé compris. Calculé
    /// par la seule règle `letterings::is_letterable`.
    pub letterable: bool,
    /// Devise du compte (Story 37-1, AC-4), code ISO 4217 ; **absente** pour
    /// un compte en CHF (C-37-9 : le JSON reste identique en mono-devise).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// La devise est verrouillée : le compte porte au moins une ligne
    /// d'écriture (Story 37-1, AC-4). **Absent** quand `false`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub currency_locked: bool,
    /// Compte de gains de change propre (Story 37-1, AC-4 bis) ; absent pour
    /// un compte « par défaut ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fx_gain_account_id: Option<i64>,
    /// Compte de pertes de change propre (Story 37-1, AC-4 bis) ; absent pour
    /// un compte « par défaut ».
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fx_loss_account_id: Option<i64>,
    /// Compte miroir (Story 47-2, AC-1) ; **absent** quand le compte n'en a
    /// pas. Le sens inverse (« qui me désigne ») n'est pas rendu : il se
    /// déduit de la liste des comptes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mirror_account_id: Option<i64>,
    /// Code TVA par défaut (Story tva1-4a, AC-4) ; **absent** quand le compte
    /// n'en a pas (C-37-9 : le JSON d'un compte sans défaut ne change pas).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_vat_code_id: Option<i64>,
    /// Gel complet jusqu'à cette date incluse (Story 88-1a, AC-7),
    /// `AAAA-MM-JJ` ; **absent** pour un compte non gelé (C-1a-5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frozen_full_through: Option<NaiveDate>,
    /// Gel des montants jusqu'à cette date incluse (Story 88-1a, AC-7) ;
    /// **absent** sans gel des montants.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frozen_amounts_through: Option<NaiveDate>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl AccountResponse {
    /// `letterable` ne se déduit pas de l'entité seule (un compte bancaire peut
    /// le désigner) : l'appelant le lit par `letterings::is_letterable_account`
    /// (une réponse) ou `letterings::letterable_account_ids` (la liste). De même
    /// `currency_locked` (Story 37-1) : `accounts::is_currency_locked` ou
    /// `accounts::currency_locked_account_ids`.
    pub fn new(a: Account, letterable: bool, currency_locked: bool) -> Self {
        Self {
            id: a.id,
            company_id: a.company_id,
            number: a.number,
            name: a.name,
            account_type: a.account_type,
            parent_id: a.parent_id,
            active: a.active,
            role: a.role,
            postable: a.postable,
            letterable,
            currency: a.currency,
            currency_locked,
            fx_gain_account_id: a.fx_gain_account_id,
            fx_loss_account_id: a.fx_loss_account_id,
            mirror_account_id: a.mirror_account_id,
            default_vat_code_id: a.default_vat_code_id,
            frozen_full_through: a.frozen_full_through,
            frozen_amounts_through: a.frozen_amounts_through,
            version: a.version,
            created_at: a.created_at,
            updated_at: a.updated_at,
        }
    }
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// La réponse d'un compte unique : sa lettrabilité en une requête
/// (`letterings::is_letterable_account`, Story 15-1b AC11) et le verrou de sa
/// devise en une autre (`accounts::is_currency_locked`, Story 37-1).
async fn response(state: &AppState, account: Account) -> Result<AccountResponse, AppError> {
    let mut conn = state.pool.acquire().await.map_err(map_db_error)?;
    let letterable =
        letterings::is_letterable_account(&mut conn, account.company_id, account.id).await?;
    let currency_locked =
        accounts::is_currency_locked(&mut conn, account.company_id, account.id).await?;
    Ok(AccountResponse::new(account, letterable, currency_locked))
}

/// GET /api/v1/accounts — liste les comptes de la company courante.
/// Story 6.2: Scoped by current_user.company_id.
pub async fn list_accounts(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListAccountsQuery>,
) -> Result<Json<Vec<AccountResponse>>, AppError> {
    let acces = ContexteAcces::depuis_api(&current_user);
    let comptes = plan_comptable::lister(&acces, &state.lecture(), params.include_archived).await?;
    Ok(Json(
        comptes
            .into_iter()
            .map(|c| AccountResponse::new(c.compte, c.lettrable, c.devise_verrouillee))
            .collect(),
    ))
}

/// Les libellés du PDF du plan, dans la langue de la comptabilité de la société
/// (Story 100-1, Q2) : clés `accounts-pdf-*` et `account-type-*` du catalogue.
/// Aucun libellé « page » : le pied est celui du moteur PDF, en français (Q5).
fn libelles_pdf_du_plan(state: &AppState, locale_bcp47: &str) -> kesh_report::PlanPdfLabels {
    let locale = kesh_i18n::Locale::from(locale_bcp47);
    let t = |cle: &str| state.i18n.format(&locale, cle, None);
    kesh_report::PlanPdfLabels {
        title: t("accounts-pdf-title"),
        printed_on: t("accounts-pdf-printed-on"),
        filter_active_only: t("accounts-pdf-filter-active"),
        filter_with_archived: t("accounts-pdf-filter-with-archived"),
        col_number: t("accounts-pdf-col-number"),
        col_name: t("accounts-pdf-col-name"),
        col_type: t("accounts-pdf-col-type"),
        type_asset: t("account-type-asset"),
        type_liability: t("account-type-liability"),
        type_revenue: t("account-type-revenue"),
        type_expense: t("account-type-expense"),
        archived_mark: t("accounts-pdf-archived-mark"),
        empty_message: t("accounts-pdf-empty"),
    }
}

/// GET /api/v1/accounts/export?format=pdf|csv&includeArchived=true|false —
/// le plan comptable imprimé (PDF) ou exporté (CSV), dans l'ordre et les groupes
/// de l'écran, sans solde (Story 100-1, #2056).
///
/// Tous rôles, Consultation compris ; **aucune trace d'audit** (décision de Guy
/// du 2026-12-11, Q3). La langue du PDF est celle de la comptabilité de la société
/// (Q2) ; les en-têtes du CSV sont fixes (Q6). Le format est contrôlé avant tout
/// accès.
pub async fn export_plan_comptable(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(query): Query<ExportPlanQuery>,
) -> Result<Response, AppError> {
    use crate::routes::reports::{
        nom_de_fichier_kesh, render_csv_to_vec, reponse_binaire, resolve_type_slug,
    };
    use crate::services::rapports::FormatExport;

    let format = crate::routes::reports::validate_format(&query.format)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let plan = plan_comptable::exporter(&acces, &state.lecture(), query.include_archived).await?;
    let locale = crate::util::map_language_to_bcp47(&plan.langue_comptable);
    let lignes = kesh_report::ordonner_plan(&plan.comptes);

    let body = match format {
        FormatExport::Pdf => {
            let mut ctx = kesh_report::PdfContext::fr_ch_default(plan.nom_societe.clone());
            ctx.locale = locale.to_string();
            kesh_report::render_plan_comptable_pdf(
                &lignes,
                &ctx,
                &libelles_pdf_du_plan(&state, locale),
                plan.date,
                query.include_archived,
            )?
        }
        FormatExport::Csv => {
            render_csv_to_vec(|w| kesh_report::render_plan_comptable_csv(&lignes, w))?
        }
    };

    let filename = nom_de_fichier_kesh(
        &resolve_type_slug(&state, locale, "chart-of-accounts"),
        &plan.nom_societe,
        &plan.date.format("%Y-%m-%d").to_string(),
        format.extension(),
    );
    reponse_binaire(format, body, &filename, locale)
}

/// POST /api/v1/accounts — crée un compte.
/// Story 6.2: Scoped by current_user.company_id.
pub async fn create_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateAccountRequest>,
) -> Result<(axum::http::StatusCode, Json<AccountResponse>), AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;

    let (trimmed_number, trimmed_name) = checked_number_and_name(&req.number, &req.name)?;

    // Story 37-1 (AC-4, AC-4 bis) — forme, avant la transaction : devise
    // normalisée (`CHF` → CHF, code inconnu → `CURRENCY_UNKNOWN`), puis la
    // paire des comptes propres (`missing`).
    let currency = match req.currency.as_deref() {
        Some(raw) => normalize_currency(raw)?,
        None => None,
    };
    let own_fx_accounts = own_fx_for_create(req.fx_gain_account_id, req.fx_loss_account_id)?;

    if let Some(pid) = req.parent_id {
        check_parent_in_company(&state, pid, company.id).await?;
    }

    let new = NewAccount {
        company_id: company.id,
        number: trimmed_number,
        name: trimmed_name,
        account_type: req.account_type,
        parent_id: req.parent_id,
        role: req.role,
        postable: req.postable,
        currency,
        own_fx_accounts,
        mirror_account_id: req.mirror_account_id,
        default_vat_code_id: req.default_vat_code_id,
    };

    // ⚠️ **Rejouée sur interblocage** (Story 37-1, AC-4 bis, 37-1-CR3-P2-1 ;
    // opération `accounts::create`) : un `POST` qui porte des comptes propres
    // tient `companies` `FOR UPDATE`, puis passe le parent à non imputable
    // (verrou exclusif sur sa ligne) ; une écriture CHF sur ce parent le tient
    // en partage puis demande `companies` en partage à son `INSERT` — cycle.
    // Le dépôt ouvre et conclut sa propre transaction à chaque tentative.
    let acteur = current_user.acteur();
    let account = crate::retry::retry_app_on_deadlock("accounts::create", || {
        let new = new.clone();
        let pool = state.pool.clone();
        async move {
            accounts::create(&pool, acteur, new)
                .await
                .map_err(AppError::from)
        }
    })
    .await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(response(&state, account).await?),
    ))
}

/// PUT /api/v1/accounts/{id} — modifie un compte : nom, type, rôle,
/// postabilité, devise, comptes propres, parent (`parentId`, correctif
/// `fix-api-parent-compte` : absent = inchangé, `null` = racine) et compte
/// miroir (`mirrorAccountId`, Story 47-2 : absent = inchangé, `null` = retiré).
/// Story 6.2: Validate company exists (defensive: company_id staleness window).
pub async fn update_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateAccountRequest>,
) -> Result<Json<AccountResponse>, AppError> {
    // Verify account belongs to current user's company (IDOR check).
    //
    // Code review 14-3a : `archive_account` et `reactivate_account` faisaient
    // cette vérification, `update_account` non — l'`UPDATE` du repository ne
    // porte pas de `company_id`, si bien qu'un utilisateur pouvait modifier le
    // compte d'une autre société. Défaut antérieur à la story, mais celle-ci y
    // fait désormais transiter `role` et `postable` : l'impact passe d'un
    // renommage à la corruption de la configuration comptable d'un autre tenant.
    let _existing = accounts::find_by_id_in_company(&state.pool, id, current_user.company_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    let trimmed_name = checked_name(&req.name)?;

    // Contrat full-replace : les deux champs doivent être présents — `role`
    // peut valoir `null` (retire le rôle), mais son absence est une erreur.
    let role = req.role.ok_or_else(|| {
        AppError::Validation(
            "role is required (send `null` to clear it) — full-replace semantics".into(),
        )
    })?;
    let postable = req.postable.ok_or_else(|| {
        AppError::Validation("postable is required — full-replace semantics".into())
    })?;

    // Story 37-1 (AC-4, AC-4 bis) — après le pré-vol existant, avant la
    // transaction : devise normalisée (`CURRENCY_UNKNOWN`), puis la forme des
    // comptes propres (`missing`). Absents = inchangés, résolus par le dépôt.
    let currency = match req.currency {
        None => CurrencyChange::Unchanged,
        Some(None) => CurrencyChange::Base,
        Some(Some(raw)) => match normalize_currency(&raw)? {
            None => CurrencyChange::Base,
            Some(code) => CurrencyChange::Foreign(code),
        },
    };
    let own_fx_accounts = own_fx_for_update(req.fx_gain_account_id, req.fx_loss_account_id, id)?;

    // Correctif `fix-api-parent-compte` — le parent, mêmes contrôles de forme
    // que la création ; le cycle et l'état sous verrou sont jugés par le dépôt.
    let parent = match req.parent_id {
        None => ParentChange::Unchanged,
        Some(None) => ParentChange::Root,
        Some(Some(pid)) => {
            check_parent_in_company(&state, pid, current_user.company_id).await?;
            ParentChange::Under(pid)
        }
    };

    let changes = AccountUpdate {
        name: trimmed_name,
        account_type: req.account_type,
        role,
        postable,
        currency,
        own_fx_accounts,
        mirror: mirror_for_update(req.mirror_account_id),
        parent,
        default_vat_code: default_vat_code_for_update(req.default_vat_code_id),
    };

    // Story 25-2-a : le dépôt refuse en 409 `ACCOUNT_HAS_ENTRIES` si le compte
    // porte des écritures et que le client n'a pas confirmé. L'écran n'a rien à
    // pré-vérifier — il réagit au refus, qui lui dit l'ampleur.
    //
    // ⚠️ **Rejouée sur interblocage** (Story 34-11a2, #972, C-e341-40 ; opération
    // `accounts::update`) : le retypage prend la ligne `accounts` `FOR UPDATE`
    // puis lit les comptes bancaires liés sous verrou partagé ; une création,
    // un `PUT` ou un `PATCH` de compte bancaire tient le type en partagé et
    // l'écrivain d'un `INSERT` concurrent peut fermer un cycle avec lui. Le
    // dépôt ouvre et conclut sa propre transaction à chaque tentative.
    let (version, acteur, confirm) = (
        req.version,
        current_user.acteur(),
        req.confirm_account_retype,
    );
    let account = crate::retry::retry_app_on_deadlock("accounts::update", || {
        let changes = changes.clone();
        let pool = state.pool.clone();
        async move {
            accounts::update(&pool, id, version, acteur, changes, confirm)
                .await
                .map_err(AppError::from)
        }
    })
    .await?;
    Ok(Json(response(&state, account).await?))
}

/// POST /api/v1/accounts/groups — crée des comptes de groupe et y range des
/// comptes, **en une seule opération, tout ou rien** (Story 46-5a ; contrat
/// commun de `46-5-aide-groupes-plan.md`).
///
/// **Réservée à l'interface web** : toute clé d'API est refusée, `403
/// API_KEY_OPERATION_FORBIDDEN` pour une clé `read-write` (en tête du handler ;
/// une clé `read` est arrêtée avant, `API_KEY_READ_ONLY`, par la couche
/// d'authentification) — décision du 2026-11-22, Q9. Rôles : Administrateur
/// et Comptable (`comptable_routes`).
///
/// Ordre des refus avant la transaction : clé d'API → `groups` vide (`400
/// VALIDATION_ERROR`) → forme de la demande (`400 ACCOUNT_GROUP_INVALID`,
/// [`accounts::check_groups_shape`]) → proposition par proposition, numéro et
/// nom d'une création ([`checked_number_and_name`], comme `POST /accounts`)
/// puis son `parentId` ([`check_parent_in_company`]) — ces deux-là en `400
/// VALIDATION_ERROR` avec `details.groupStep`. Puis, sous verrou, ceux de
/// [`accounts::apply_groups`] : une erreur existante de la création ou de la
/// modification garde son code et ses `details`, augmentés de `groupStep:
/// { groupIndex, accountId? }` ([`group_step_refusal`]).
///
/// ⚠️ **Rejouée sur interblocage** (opération `accounts::apply_groups`) : la
/// transaction entière à chaque tentative (verrous de numéros voisins,
/// déplacements croisés). Ce n'est **pas** le motif `{ accepted, failed }` des
/// lots (`CLAUDE.md` § *Pattern batch*), et c'est voulu : un plan à moitié rangé
/// ferait mentir l'aperçu.
pub async fn apply_groups(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<ApplyGroupsRequest>,
) -> Response {
    match apply_groups_checked(&state, &current_user, req).await {
        Ok(body) => Json(body).into_response(),
        Err(err) => group_step_refusal(err).await,
    }
}

/// Le corps de [`apply_groups`], qui rend une [`AppError`] (l'étape est portée
/// par [`AppError::AccountGroupStep`], rendue par [`group_step_refusal`]).
async fn apply_groups_checked(
    state: &AppState,
    current_user: &CurrentUser,
    req: ApplyGroupsRequest,
) -> Result<ApplyGroupsResponse, AppError> {
    // Décision du 2026-11-22 (Q9) : aucune clé d'API ne range le plan par
    // groupes. Une clé `read` est arrêtée avant, par la couche d'authentification.
    if current_user.api_key_id.is_some() {
        return Err(AppError::ApiKeyOperationForbidden);
    }
    let company = get_company_for(current_user, &state.pool).await?;

    if req.groups.is_empty() {
        return Err(AppError::Validation("groups must not be empty".into()));
    }
    let step = |i: usize, error: AppError| AppError::AccountGroupStep {
        group_index: i,
        account_id: None,
        error: Box::new(error),
    };
    let mut groups = Vec::with_capacity(req.groups.len());
    for g in req.groups {
        let (kind, members) = match g {
            GroupRequest::Create {
                number,
                name,
                parent_id,
                accounts,
            } => (
                GroupKind::Create {
                    number,
                    name,
                    parent_id,
                },
                accounts,
            ),
            GroupRequest::Attach {
                account_id,
                accounts,
            } => (GroupKind::Attach { account_id }, accounts),
            GroupRequest::Reuse {
                account_id,
                accounts,
            } => (GroupKind::Reuse { account_id }, accounts),
        };
        groups.push(GroupProposal {
            kind,
            members: members
                .into_iter()
                .map(|m| GroupMember {
                    id: m.id,
                    version: m.version,
                })
                .collect(),
        });
    }
    accounts::check_groups_shape(&groups)?;
    for (i, g) in groups.iter_mut().enumerate() {
        if let GroupKind::Create {
            number,
            name,
            parent_id,
        } = &mut g.kind
        {
            let (n, nm) = checked_number_and_name(number, name).map_err(|e| step(i, e))?;
            (*number, *name) = (n, nm);
            if let Some(pid) = *parent_id {
                check_parent_in_company(state, pid, company.id)
                    .await
                    .map_err(|e| step(i, e))?;
            }
        }
    }

    let (company_id, acteur) = (company.id, current_user.acteur());
    let outcome = crate::retry::retry_app_on_deadlock("accounts::apply_groups", || {
        let pool = state.pool.clone();
        let groups = groups.clone();
        async move {
            accounts::apply_groups(&pool, company_id, acteur, &groups)
                .await
                .map_err(group_step_error)
        }
    })
    .await?;

    // Lettrabilité et devise verrouillée en une requête chacune pour toute la
    // réponse, non par compte.
    let mut conn = state.pool.acquire().await.map_err(map_db_error)?;
    let letterable = letterings::letterable_account_ids(&mut conn, company_id).await?;
    let locked = accounts::currency_locked_account_ids(&mut conn, company_id).await?;
    let to_response = |list: Vec<Account>| -> Vec<AccountResponse> {
        list.into_iter()
            .map(|a| {
                let (l, c) = (letterable.contains(&a.id), locked.contains(&a.id));
                AccountResponse::new(a, l, c)
            })
            .collect()
    };
    Ok(ApplyGroupsResponse {
        created: to_response(outcome.created),
        reused: to_response(outcome.reused),
        moved: to_response(outcome.moved),
    })
}

/// L'erreur d'une tentative de [`accounts::apply_groups`], pour le rejeu : un
/// interblocage reste `AppError::Database` (que `is_app_deadlock` reconnaît et
/// rejoue) ; une erreur rattachée à une proposition devient
/// [`AppError::AccountGroupStep`] ; une autre est rendue telle quelle (dont
/// `ACCOUNT_GROUP_INVALID`, qui porte déjà `groupIndex`).
fn group_step_error(err: GroupStepError) -> AppError {
    if kesh_db::retry::is_deadlock_error(&err.source) {
        return AppError::Database(err.source);
    }
    match err.group_index {
        Some(group_index) => AppError::AccountGroupStep {
            group_index,
            account_id: err.account_id,
            error: Box::new(AppError::from(err.source)),
        },
        None => AppError::from(err.source),
    }
}

/// La réponse d'un refus de [`apply_groups`] : celle de l'erreur, à laquelle un
/// refus rattaché à une proposition ajoute `details.groupStep: { groupIndex,
/// accountId? }` par le mécanisme commun [`crate::errors::refus_avec_detail`]
/// (les autres `details` du code sont gardés ; `details` est créé s'il manque).
async fn group_step_refusal(err: AppError) -> Response {
    let AppError::AccountGroupStep {
        group_index,
        account_id,
        error,
    } = err
    else {
        return err.into_response();
    };
    let mut group_step = serde_json::json!({ "groupIndex": group_index });
    if let Some(id) = account_id {
        group_step["accountId"] = serde_json::json!(id);
    }
    crate::errors::refus_avec_detail(*error, "groupStep", group_step).await
}

/// PUT /api/v1/accounts/{id}/archive — archive un compte.
/// Story 6.2: Scoped by current_user.company_id via find_by_id_in_company.
pub async fn archive_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<ArchiveAccountRequest>,
) -> Result<Json<AccountResponse>, AppError> {
    // Verify account belongs to current user's company (IDOR check)
    let _existing = accounts::find_by_id_in_company(&state.pool, id, current_user.company_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    // **Rejouée sur interblocage, par précaution** (Story 47-2, AC-1 ;
    // opération `accounts::archive`) : l'archivage de T prend sa ligne `FOR
    // UPDATE`, puis lit « qui désigne T » sous verrou, pendant qu'une pose de
    // miroir A → T tient A puis verrouille T. Lue au code, cette paire attend
    // sans cycle : la pose verrouille T (`guard_mirror_update`, puis
    // `guard_mirror_set_in_tx`) **avant** d'écrire le lien de A, si bien que
    // l'archivage, qui tient T, ne lit jamais un lien de A en cours
    // d'écriture ; quand A désigne déjà T, l'archivage prend bien la ligne de A
    // en partage, mais aucun geste qui tient A n'attend alors T (un miroir gardé
    // ou reposé tel quel ne verrouille pas sa cible ; revue P2 de la 47-2,
    // P2-L1). **Aucun interblocage n'est établi ni provoqué par un test**. Un cycle reste
    // possible par d'autres verrous (société, réglages) ; le rejeu est sans
    // risque — le dépôt ouvre et conclut sa propre transaction à chaque
    // tentative et refait tous ses contrôles — et rend alors le refus métier
    // (`ACCOUNT_IS_MIRROR`) plutôt qu'un 500 (revue P1 de la 47-2, L4).
    let (version, acteur, confirm) = (req.version, current_user.acteur(), req.confirm_designated);
    let account = crate::retry::retry_app_on_deadlock("accounts::archive", || {
        let pool = state.pool.clone();
        async move {
            accounts::archive_guarded(&pool, id, version, acteur, confirm)
                .await
                .map_err(AppError::from)
        }
    })
    .await?;
    Ok(Json(response(&state, account).await?))
}

/// PUT /api/v1/accounts/{id}/reactivate — réactive un compte archivé (#269).
///
/// Verbe `PUT` par symétrie **locale** avec `PUT /accounts/{id}/archive` (la
/// feature Projets utilise `POST /unarchive` ; on privilégie ici la cohérence
/// interne de la ressource `accounts`).
///
/// Refus possibles, tous en 409 : parent archivé, parent désigné compte de
/// change (`ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT`) ou par un compte bancaire
/// (`ACCOUNT_PARENT_BANK_LINKED`, revue d'intégration de la PR de l'Epic 46,
/// H1), rôle singleton repris depuis l'archivage, conflit de version.
/// Réactiver un compte déjà actif est un no-op.
///
/// ⚠️ **Rejouée sur interblocage** (#1280), comme l'archivage : `companies` et
/// les réglages de facturation en partage, puis le parent `FOR UPDATE` — un
/// geste qui tient ce parent puis demande `companies` ferme un cycle. Le dépôt
/// ouvre et conclut sa propre transaction à chaque tentative.
pub async fn reactivate_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<ReactivateAccountRequest>,
) -> Result<Json<AccountResponse>, AppError> {
    // Verify account belongs to current user's company (IDOR check)
    let _existing = accounts::find_by_id_in_company(&state.pool, id, current_user.company_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    let (version, acteur, clear_role) = (req.version, current_user.acteur(), req.clear_role);
    let account = crate::retry::retry_app_on_deadlock("accounts::reactivate", || {
        let pool = state.pool.clone();
        async move {
            accounts::reactivate(&pool, id, version, acteur, clear_role)
                .await
                .map_err(AppError::from)
        }
    })
    .await?;
    Ok(Json(response(&state, account).await?))
}

/// POST /api/v1/accounts/{id}/freeze — pose ou **avance** les bornes de gel
/// d'un compte (Story 88-1a, AC-7). Administrateur et Comptable, clé d'API
/// `read-write` admise (l'audit `account.frozen` porte la clé).
///
/// « Aujourd'hui » est le jour de Zurich de l'horloge de la requête, lu une
/// fois (comme `books-lock`). **Rejouée sur interblocage** (opération
/// `accounts::freeze`, C-1a-8) : son verrou exclusif en attente sur le compte
/// peut fermer un cycle avec un écrivain qui lit plusieurs comptes en partagé
/// (88-1b) ; le dépôt ouvre et conclut sa propre transaction à chaque
/// tentative et refait tous ses contrôles.
pub async fn freeze_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<FreezeAccountRequest>,
) -> Result<Json<AccountResponse>, AppError> {
    if matches!(req.full_through, Some(None)) || matches!(req.amounts_through, Some(None)) {
        return Err(AppError::Validation(
            "fullThrough et amountsThrough ne prennent pas null à la pose : \
             lever un gel passe par /freeze/release"
                .into(),
        ));
    }
    let full = req.full_through.flatten();
    let amounts = req.amounts_through.flatten();
    borner_opt(full, "fullThrough")?;
    borner_opt(amounts, "amountsThrough")?;
    let acteur = Acteur::from(&current_user);
    let company_id = current_user.company_id;
    let aujourd_hui = state.horloge.aujourd_hui();
    let account = crate::retry::retry_app_on_deadlock("accounts::freeze", || {
        let pool = state.pool.clone();
        async move {
            accounts::freeze(&pool, acteur, company_id, id, full, amounts, aujourd_hui)
                .await
                .map_err(AppError::from)
        }
    })
    .await?;
    Ok(Json(response(&state, account).await?))
}

/// POST /api/v1/accounts/{id}/freeze/release — **recule ou retire** les bornes
/// de gel d'un compte (Story 88-1a, AC-7). Administrateur seul (route
/// d'administration, fermée aux clés), motif obligatoire. Rejouée sur
/// interblocage (opération `accounts::unfreeze`), pour le même motif que la pose.
pub async fn unfreeze_account(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UnfreezeAccountRequest>,
) -> Result<Json<AccountResponse>, AppError> {
    borner_opt(req.full_through.flatten(), "fullThrough")?;
    borner_opt(req.amounts_through.flatten(), "amountsThrough")?;
    let full = freeze_target(req.full_through);
    let amounts = freeze_target(req.amounts_through);
    let acteur = Acteur::from(&current_user);
    let company_id = current_user.company_id;
    let aujourd_hui = state.horloge.aujourd_hui();
    let motif = req.motif;
    let account = crate::retry::retry_app_on_deadlock("accounts::unfreeze", || {
        let pool = state.pool.clone();
        let motif = motif.clone();
        async move {
            accounts::unfreeze(
                &pool,
                acteur,
                company_id,
                id,
                full,
                amounts,
                motif,
                aujourd_hui,
            )
            .await
            .map_err(AppError::from)
        }
    })
    .await?;
    Ok(Json(response(&state, account).await?))
}

// ---------------------------------------------------------------------------
// Story 82-3a — les codes TVA par défaut proposés pour les comptes
// ---------------------------------------------------------------------------
//
// `GET /api/v1/accounts/vat-defaults/proposals` propose un code par compte qui
// n'en a pas (règle de `kesh_core::accounting::vat_defaults`), sans rien
// écrire ; `POST /api/v1/accounts/vat-defaults` pose, en lot, les codes que
// l'utilisateur a acceptés ou corrigés — patron batch (`{ accepted, failed }`,
// un point de sauvegarde par compte, `CLAUDE.md` § *Pattern batch*).

/// Les comptes comptés mais non listés par la proposition, chacun dans **une**
/// catégorie, la première qui s'applique dans l'ordre `archived`, `vatAccounts`,
/// `notPostable`, `withDefault` (AC-3, C-82-3a-7).
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcludedCounts {
    pub with_default: u32,
    pub vat_accounts: u32,
    pub not_postable: u32,
    pub archived: u32,
}

/// La proposition d'un compte.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatDefaultProposal {
    /// `sale`, `excluded`, `material`, `investment`, `outsideSubsidy`,
    /// `outsideDonation`, `none`.
    pub rule: &'static str,
    /// `plan` ou `type`.
    pub source: &'static str,
    /// Le code de la société qui réalise la règle, `null` s'il n'y en a aucun.
    pub vat_code_id: Option<i64>,
    /// Présent seulement quand `vatCodeId` est `null` : `BALANCE_SHEET`,
    /// `PLAN`, `NO_MATCHING_CODE`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

/// Un compte listé par la proposition.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatDefaultProposalAccount {
    pub account_id: i64,
    pub number: String,
    pub name: String,
    pub account_type: AccountType,
    pub version: i32,
    pub proposal: VatDefaultProposal,
}

/// Réponse de `GET /api/v1/accounts/vat-defaults/proposals`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatDefaultProposalsResponse {
    pub accounts: Vec<VatDefaultProposalAccount>,
    pub excluded: ExcludedCounts,
}

/// Raison d'une proposition sans code alors que la règle en voudrait un :
/// aucun code actif, suisse, valide en méthode effective et déductible à 100 %
/// ne réalise la règle (C-82-3a-13).
const NO_MATCHING_CODE: &str = "NO_MATCHING_CODE";

/// `GET /api/v1/accounts/vat-defaults/proposals` (Story 82-3a, AC-3) —
/// Administrateur et Comptable ; ouverte à toute clé d'API (lecture). Lit la
/// société, ses comptes (archivés compris, pour les compter) et ses codes dans
/// **une** transaction de lecture jamais validée ; n'écrit rien.
///
/// La proposition ne lit ni l'inscription, ni la méthode, ni le mode de la
/// société (C-82-3a-12) : le défaut d'un compte n'est pas daté.
pub async fn list_vat_default_proposals(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<VatDefaultProposalsResponse>, AppError> {
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    let company = kesh_db::repositories::companies::find_by_id_in_tx(&mut tx, company_id)
        .await?
        .ok_or_else(|| {
            AppError::Internal(format!(
                "company_id {company_id} from JWT not found in DB (user {} orphaned?)",
                current_user.user_id
            ))
        })?;
    let comptes = accounts::list_by_company_in_tx(&mut tx, company_id, true).await?;
    let codes =
        kesh_db::repositories::vat_codes::list_by_company_in_tx(&mut tx, company_id, true).await?;
    tx.rollback().await.map_err(map_db_error)?;

    let plan = kesh_core::chart_of_accounts::load_chart(company.org_type.as_str())
        .map_err(|e| AppError::Internal(format!("plan livré illisible : {e}")))?;
    let candidats = codes
        .iter()
        .map(|c| {
            Ok(CodeCandidat {
                id: c.id,
                code: c.code.as_str(),
                form_box: c.form_box_u16(),
                lu: kesh_db::repositories::vat_lines::code_lu(c)?,
            })
        })
        .collect::<Result<Vec<_>, DbError>>()?;

    let mut excluded = ExcludedCounts::default();
    let mut listes = Vec::new();
    for a in comptes {
        let est_compte_de_tva = a.role.is_some_and(|r| r.is_vat_account());
        if !a.active {
            excluded.archived += 1;
            continue;
        }
        if est_compte_de_tva {
            excluded.vat_accounts += 1;
            continue;
        }
        if !a.postable {
            excluded.not_postable += 1;
            continue;
        }
        if a.default_vat_code_id.is_some() {
            excluded.with_default += 1;
            continue;
        }
        let (_, type_core) = kesh_db::repositories::vat_lines::role_et_type(
            a.role.map(|r| r.as_str()),
            a.account_type.as_str(),
        )?;
        let compte = CompteAProposer {
            account_type: type_core,
            postable: a.postable,
            est_compte_de_tva,
        };
        let indication = indication_pour((a.number.as_str(), type_core, a.name.as_str()), &plan);
        let (regle, source, motif) = proposer_defaut(&compte, indication);
        let vat_code_id = regle
            .criteres()
            .and_then(|criteres| choisir_code(&criteres, &candidats));
        let reason = match vat_code_id {
            Some(_) => None,
            None => Some(motif.map(|m| m.as_code()).unwrap_or(NO_MATCHING_CODE)),
        };
        listes.push(VatDefaultProposalAccount {
            account_id: a.id,
            number: a.number,
            name: a.name,
            account_type: a.account_type,
            version: a.version,
            proposal: VatDefaultProposal {
                rule: regle.as_str(),
                source: source.as_str(),
                vat_code_id,
                reason,
            },
        });
    }
    Ok(Json(VatDefaultProposalsResponse {
        accounts: listes,
        excluded,
    }))
}

/// Un élément du lot : le compte, sa `version` lue à l'affichage, le code.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VatDefaultItem {
    pub account_id: i64,
    pub version: i32,
    pub vat_code_id: i64,
}

/// Corps de `POST /api/v1/accounts/vat-defaults`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyVatDefaultsRequest {
    pub accounts: Vec<VatDefaultItem>,
}

impl_validation_extractor!(
    ApplyVatDefaultsBody,
    ApplyVatDefaultsRequest,
    "`accounts` : liste de { `accountId` i64, `version` i32, `vatCodeId` i64 }"
);

/// Un défaut posé.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedVatDefault {
    pub account_id: i64,
    pub version: i32,
    pub default_vat_code_id: Option<i64>,
}

/// Un élément refusé : identifiant métier, code constant, `details` structuré —
/// jamais un message interpolé (`CLAUDE.md` § *Pattern batch*).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedVatDefault {
    pub account_id: i64,
    pub error_code: String,
    pub details: Option<serde_json::Value>,
}

/// Réponse `200` du lot.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyVatDefaultsResponse {
    pub accepted: Vec<AcceptedVatDefault>,
    pub failed: Vec<FailedVatDefault>,
}

/// Code d'un compte qui porte déjà un défaut : le lot pose, il ne remplace pas
/// (retirer ou changer un défaut reste `PUT /accounts/{id}`).
pub const VAT_DEFAULT_ALREADY_SET: &str = "VAT_DEFAULT_ALREADY_SET";

/// Le refus d'un élément du lot.
enum RefusDefaut {
    /// Rangé dans `failed[]`.
    Failed(FailedVatDefault),
    /// Interblocage : remonté pour que l'enveloppe rejoue tout le lot —
    /// **jamais** dans `failed[]`.
    Abort(DbError),
}

/// Une erreur de base d'un élément : un interblocage (1213) a déjà annulé toute
/// la transaction, il remonte **avant** tout `ROLLBACK TO SAVEPOINT` (qui
/// échouerait en 1305, non rejoué : patron `provider_accept::db_refusal`) ;
/// toute autre devient l'élément refusé, `errorCode` par
/// [`DbError::error_code`], aucun message de base recopié.
fn refusal(account_id: i64, e: DbError) -> RefusDefaut {
    if kesh_db::retry::is_deadlock_error(&e) {
        return RefusDefaut::Abort(e);
    }
    let details = match &e {
        DbError::VatCodeReferenceRefused { reason, .. } => Some(serde_json::json!({
            "reason": match reason {
                kesh_db::errors::VatCodeReferenceReason::Unknown => "unknown",
                kesh_db::errors::VatCodeReferenceReason::Inactive => "inactive",
            }
        })),
        DbError::VatDefaultOnVatAccount { .. } => {
            Some(serde_json::json!({ "accountId": account_id }))
        }
        _ => None,
    };
    RefusDefaut::Failed(FailedVatDefault {
        account_id,
        error_code: e.error_code().to_string(),
        details,
    })
}

/// Un élément : relu dans la société ; version comparée à celle de l'élément
/// (la lecture n'est pas verrouillante) ; défaut déjà posé refusé ; puis
/// `set_default_vat_code_in_tx`, qui construit le changement d'après la ligne
/// relue sous le `FOR UPDATE` du compte (revue de code P2, L-3), y juge le code
/// et écrit `account.updated`. Un compte archivé passe directement à la
/// modification, qui le refuse en `ILLEGAL_STATE_TRANSITION` avant la version,
/// comme au `PUT`.
async fn apply_one_vat_default(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    acteur: Acteur,
    item: &VatDefaultItem,
) -> Result<AcceptedVatDefault, RefusDefaut> {
    let id = item.account_id;
    let lu = accounts::find_by_id_in_company(&mut **tx, id, company_id)
        .await
        .map_err(|e| refusal(id, e))?
        .ok_or_else(|| refusal(id, DbError::NotFound))?;
    if lu.active {
        if lu.version != item.version {
            return Err(refusal(id, DbError::OptimisticLockConflict));
        }
        if let Some(existant) = lu.default_vat_code_id {
            return Err(RefusDefaut::Failed(FailedVatDefault {
                account_id: id,
                error_code: VAT_DEFAULT_ALREADY_SET.to_string(),
                details: Some(serde_json::json!({ "defaultVatCodeId": existant })),
            }));
        }
    }
    let apres = accounts::set_default_vat_code_in_tx(
        tx,
        company_id,
        id,
        item.version,
        acteur,
        item.vat_code_id,
    )
    .await
    .map_err(|e| refusal(id, e))?;
    Ok(AcceptedVatDefault {
        account_id: apres.id,
        version: apres.version,
        default_vat_code_id: apres.default_vat_code_id,
    })
}

/// Une tentative du lot : une transaction, les éléments par `accountId`
/// croissant (ordre des verrous), un point de sauvegarde par élément.
///
/// La transaction est en **`READ COMMITTED`** (revue de code P1, M-2) : sous
/// `REPEATABLE READ`, la première lecture sans verrou figeait la vue de tout le
/// lot, et un élément traité plus tard jugeait l'état d'avant le lot — un
/// sous-compte créé entre-temps échappait à la normalisation de `postable`
/// d'`update_in_tx` (compte de regroupement rendu imputable), un code
/// désactivé entre-temps passait. Chaque élément lit ainsi le dernier état
/// validé, comme le `PUT /accounts/{id}` seul. Aucune garde du chemin
/// (défaut du code seul : ni rôle, ni parent, ni devise, ni miroir ne
/// changent) ne repose sur un verrou d'intervalle.
///
/// Le point de sauvegarde est nommé par le **rang** de l'élément, jamais par
/// une donnée reçue (revue de code P1, M-1).
async fn apply_vat_defaults_once(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    acteur: Acteur,
    items: &[VatDefaultItem],
) -> Result<ApplyVatDefaultsResponse, AppError> {
    let mut tx = kesh_db::pool::begin_read_committed(pool).await?;
    let mut reponse = ApplyVatDefaultsResponse {
        accepted: Vec::new(),
        failed: Vec::new(),
    };
    for (rang, item) in items.iter().enumerate() {
        let point = format!("sp_{rang}");
        sqlx::query(sqlx::AssertSqlSafe(format!("SAVEPOINT {point}")))
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;
        match apply_one_vat_default(&mut tx, company_id, acteur, item).await {
            Ok(accepte) => {
                sqlx::query(sqlx::AssertSqlSafe(format!("RELEASE SAVEPOINT {point}")))
                    .execute(&mut *tx)
                    .await
                    .map_err(map_db_error)?;
                reponse.accepted.push(accepte);
            }
            Err(RefusDefaut::Abort(e)) => return Err(AppError::Database(e)),
            Err(RefusDefaut::Failed(f)) => {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "ROLLBACK TO SAVEPOINT {point}"
                )))
                .execute(&mut *tx)
                .await
                .map_err(map_db_error)?;
                reponse.failed.push(f);
            }
        }
    }
    tx.commit().await.map_err(map_db_error)?;
    Ok(reponse)
}

/// `POST /api/v1/accounts/vat-defaults` (Story 82-3a, AC-4) — Administrateur
/// et Comptable ; **fermée à toute clé d'API** (`update_in_tx` trace au nom de
/// l'utilisateur seul : une clé poserait jusqu'à 500 défauts tracés au nom de
/// son créateur, C-82-3a-10). Ordre : authentification (clé `read` → `403`),
/// extraction du corps (`400 VALIDATION_ERROR`, jamais le `422` d'Axum), refus
/// de la clé `read-write` (`403`), refus de forme (`400`), puis le lot, rejoué
/// tout entier sur interblocage.
pub async fn apply_vat_defaults(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    ApplyVatDefaultsBody(req): ApplyVatDefaultsBody,
) -> Result<Json<ApplyVatDefaultsResponse>, AppError> {
    if current_user.api_key_id.is_some() {
        return Err(AppError::ApiKeyOperationForbidden);
    }
    if req.accounts.is_empty() {
        return Err(AppError::Validation("accounts must not be empty".into()));
    }
    if req.accounts.len() > MAX_VAT_DEFAULTS_PER_REQUEST {
        return Err(AppError::Validation(format!(
            "accounts: {MAX_VAT_DEFAULTS_PER_REQUEST} éléments au plus"
        )));
    }
    // Revue de code P1, M-1 : un identifiant nul ou négatif est un défaut de
    // forme du corps, refusé avant toute transaction (patron de
    // `reconciliation::accept_batch`).
    if req.accounts.iter().any(|i| i.account_id <= 0) {
        return Err(AppError::Validation(
            "accounts: accountId doit être un entier positif".into(),
        ));
    }
    let mut items = req.accounts;
    items.sort_by_key(|i| i.account_id);
    if items.windows(2).any(|w| w[0].account_id == w[1].account_id) {
        return Err(AppError::Validation("accounts: accountId en double".into()));
    }
    let company = get_company_for(&current_user, &state.pool).await?;
    let (company_id, acteur) = (company.id, current_user.acteur());
    let reponse = crate::retry::retry_app_on_deadlock("accounts::apply_vat_defaults", || {
        let pool = state.pool.clone();
        let items = items.clone();
        async move { apply_vat_defaults_once(&pool, company_id, acteur, &items).await }
    })
    .await?;
    Ok(Json(reponse))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 37-1-CR-P1-1 : une devise démesurée est refusée, et sa reprise dans la
    /// réponse est bornée ; une saisie courte est reprise telle quelle.
    #[test]
    fn unknown_currency_echo_is_bounded() {
        let long = "é".repeat(5000);
        match normalize_currency(&long) {
            Err(AppError::Database(DbError::CurrencyUnknown { value })) => {
                assert_eq!(value.chars().count(), CURRENCY_ECHO_MAX);
            }
            _ => panic!("devise démesurée non refusée en CURRENCY_UNKNOWN"),
        }
        match normalize_currency("usd1") {
            Err(AppError::Database(DbError::CurrencyUnknown { value })) => {
                assert_eq!(value, "usd1");
            }
            _ => panic!("« usd1 » non refusée en CURRENCY_UNKNOWN"),
        }
        assert!(matches!(normalize_currency(" chf "), Ok(None)));
        assert_eq!(normalize_currency("usd").unwrap().as_deref(), Some("USD"));
    }
}
