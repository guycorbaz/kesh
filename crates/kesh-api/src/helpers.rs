//! Helpers partagés — Story 6.2.
//!
//! Ce module fournit des fonctions utilitaires réutilisables par plusieurs
//! routes. Il est séparé des routes pour éviter la duplication et améliorer
//! la maintenabilité.

use kesh_db::entities::Company;
use kesh_db::repositories::companies;
use sqlx::MySqlPool;

use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;

/// Longueur maximale, en caractères, du **prénom** et du **nom** d'une personne,
/// chacun séparément — la taille des colonnes `first_name` / `last_name`
/// (`VARCHAR(70)`) de `contacts` et de `companies` (migration
/// `20260705000002_person_names.sql`). Story 48-15 (#1334) : sans elle, seul le
/// nom composé était borné et un prénom de 71 caractères butait sur MariaDB
/// (`400 DATA_LENGTH_OR_RANGE`, qui ne nomme pas le champ). La borne **égale** la
/// colonne : aucune valeur déjà enregistrée ne peut être refusée. Sert aux routes
/// des contacts et à l'assistant (`set_coordinates`), avec [`validate_text_len`].
pub const PERSON_NAME_PART_MAX: usize = 70;

/// Rejette (400) un texte dépassant `max` **caractères** — un 400 explicite plutôt
/// qu'une erreur MariaDB brute (1406) au-delà de la borne de la colonne.
///
/// **Choisir `max`** : les colonnes `TEXT` bornent en **octets** (65 535), pas en
/// caractères. Tout `max` passé ici doit donc rester sous `65535 / 4` (pire cas
/// UTF-8, 4 octets/caractère) pour garantir l'insertion quel que soit le contenu.
///
/// Introduit en 21-5b (code review Pass 3) : `send_reminder` écrivait un `subject`
/// et un `body` non bornés dans `invoice_reminders` **après** l'envoi SMTP — un
/// corps trop long partait chez le débiteur puis échouait à l'INSERT, laissant
/// l'envoi sans trace et rejouable à l'identique. `field` nomme le champ dans le
/// message d'erreur (« objet », « corps », « note »).
pub fn validate_text_len(value: &str, max: usize, field: &str) -> Result<(), AppError> {
    if exceeds_len(value, max) {
        // Formulation sans adjectif : « {field} trop long » forcerait un accord que le
        // helper ne peut pas connaître (« note trop longue », « objet trop long »).
        return Err(AppError::Validation(format!(
            "{field} : {max} caractères maximum"
        )));
    }
    Ok(())
}

/// Prédicat de dépassement de longueur, en **caractères** (cf. [`validate_text_len`]
/// pour le choix de `max` face aux colonnes `TEXT`).
///
/// Existe pour que l'envoi par lot — dont l'échec est per-facture (`FailedProposal`)
/// et non une `AppError` — partage la **même** comparaison que la validation 400 de
/// l'envoi unitaire, plutôt que de la ré-implémenter et de dériver au prochain
/// changement de borne (review Pass 4).
pub fn exceeds_len(value: &str, max: usize) -> bool {
    value.chars().count() > max
}

/// Un nom **facultatif à ce niveau** (prénom, nom, raison sociale), jugé sur ce qui
/// se voit — #1343 (0.20.0).
///
/// - `None`, vide ou blanc après `trim` → `Ok(None)` : l'appelant garde sa
///   sémantique d'un champ absent (message « obligatoire » ou repli sur un autre
///   champ) ;
/// - **entièrement invisible** ([`kesh_core::text::is_invisible`] : trait d'union
///   conditionnel U+00AD, espaces de largeur nulle, BOM…) → refus `400` qui nomme
///   `field` et dit le geste — le champ **paraît vide** à l'écran, l'utilisateur ne
///   voit pas ce qu'il doit corriger ;
/// - sinon → `Ok(Some(valeur rognée))`. Un texte qui **mêle** invisible et visible
///   (« Jean\u{AD}Pierre ») passe inchangé, comme dans
///   `routes::contacts::normalize_optional`.
///
/// `str::trim` ne retire pas ces caractères : un prénom fait du seul U+00AD comptait
/// pour renseigné et s'imprimait en espace de tête. Message en français (#710).
pub fn optional_visible(value: Option<&str>, field: &str) -> Result<Option<String>, AppError> {
    let Some(rogne) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    if rogne.chars().all(kesh_core::text::is_invisible) {
        return Err(AppError::Validation(format!(
            "{field} : aucun caractère visible (un trait d'union conditionnel seul, par exemple) — effacez le champ et saisissez-le de nouveau"
        )));
    }
    Ok(Some(rogne.to_string()))
}

/// Récupère la company de l'utilisateur courant.
///
/// Utilisé par les handlers pour charger la Company complète depuis le
/// `company_id` du JWT (via `CurrentUser.company_id`).
///
/// **Sémantique** :
/// - Retourne `Ok(Company)` si la company existe et correspond au JWT.
/// - Retourne `Err(AppError::Internal(...))` si la company n'existe pas : le
///   JWT porte un `company_id` orphelin. `fk_users_company` est `ON DELETE
///   CASCADE` et ne protège rien ici — c'est le cas #528 : une remise à zéro
///   antérieure à la 0.13.0 effaçait la société sous `FOREIGN_KEY_CHECKS=0`.
///   Depuis la Story 15-7b2, la remise à zéro et le choix de la langue
///   rattachent les utilisateurs orphelins, mais un jeton émis **avant** ce
///   rattachement garde l'id mort jusqu'à son renouvellement (`refresh`, ou
///   reconnexion).
///
/// Le 404 du scoping « resource not found in your company » est implémenté
/// par le handler lui-même, pas par ce helper.
pub async fn get_company_for(
    current_user: &CurrentUser,
    pool: &MySqlPool,
) -> Result<Company, AppError> {
    company_for_ids(pool, current_user.company_id, current_user.user_id).await
}

/// Forme de [`get_company_for`] par identifiants, pour la couche de services
/// (Story 32-3), qui ne reçoit pas de `CurrentUser` : même lecture, même erreur
/// `Internal`, même message.
pub async fn company_for_ids(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
) -> Result<Company, AppError> {
    companies::find_by_id(pool, company_id)
        .await?
        .ok_or_else(|| {
            AppError::Internal(format!(
                "company_id {company_id} from JWT not found in DB (user {user_id} orphaned?)"
            ))
        })
}

/// Deserializer « double option » (Story 19-5) : distingue un champ **absent**
/// (→ `None`, inchangé) d'un champ **présent à `null`** (→ `Some(None)`,
/// effacement). Sans ce helper, serde replie `null` sur le `None` externe et
/// un effacement via un corps partiel serait un no-op silencieux (bug HIGH
/// Pass 1 Blind Hunter, 19-5). À combiner avec `#[serde(default)]` pour gérer le
/// cas absent. Partagé par les règles de rapprochement et les réglages de
/// facturation (Story 25-4-c3-a1).
pub(crate) fn double_option<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_user_fields_accessible() {
        let user = CurrentUser {
            user_id: 123,
            role: kesh_db::entities::Role::Admin,
            company_id: 5,
            exp: 9_999_999_999, // Story 10-5 — exp claim added to CurrentUser
            api_key_id: None,   // Story 17-2a — chemin JWT
            idle_exp: None,     // Story v0172-session — jeton sans échéance
            remember: false,    // Story 2067a — session ordinaire
        };
        assert_eq!(user.user_id, 123);
        assert_eq!(user.company_id, 5);
    }

    /// #1343 (story v0200-corrections-mineures, AC11) — `optional_visible`. Rouge : M16.
    #[test]
    fn optional_visible_refuses_only_the_entirely_invisible_1343() {
        for vide in [None, Some(""), Some("  ")] {
            assert!(
                matches!(optional_visible(vide, "Prénom"), Ok(None)),
                "{vide:?}"
            );
        }
        for invisible in ["\u{AD}", "\u{200B}\u{FEFF}", " \u{AD} "] {
            match optional_visible(Some(invisible), "Prénom") {
                Err(AppError::Validation(m)) => assert_eq!(
                    m,
                    "Prénom : aucun caractère visible (un trait d'union conditionnel seul, par exemple) — effacez le champ et saisissez-le de nouveau",
                    "{invisible:?}"
                ),
                autre => panic!("{invisible:?} : refus attendu, obtenu {autre:?}"),
            }
        }
        assert_eq!(
            optional_visible(Some(" Jean "), "Prénom").unwrap(),
            Some("Jean".to_string())
        );
        assert_eq!(
            optional_visible(Some("Jean\u{AD}Pierre"), "Prénom").unwrap(),
            Some("Jean\u{AD}Pierre".to_string())
        );
    }
}
