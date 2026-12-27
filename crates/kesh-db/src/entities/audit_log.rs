//! Entité `AuditLogEntry` — journal d'audit des actions utilisateurs.
//!
//! Aucune méthode `delete` au repository, et aucune route ne modifie ni ne
//! supprime une entrée.
//!
//! ⚠️ **Ce paragraphe affirmait que les entrées étaient « inamovibles » et que la
//! FK `users.id ON DELETE RESTRICT` l'y aidait. Les deux sont faux depuis la
//! Story 25-1a (#376), et la première l'était déjà avant.** La FK a été
//! **retirée** — `user_id` est un pointeur logique, comme `actor_api_key_id` —
//! afin que la piste survive au remplacement de `users` par un import de
//! sauvegarde ; c'est [`AuditLogEntry::actor_label`] qui porte désormais
//! l'attribution.
//!
//! **L'état réel des chemins d'effacement est documenté à un seul endroit** :
//! l'en-tête de `crate::repositories::audit_log`. Ne pas le dupliquer ici — deux
//! énoncés de la même garantie divergent, et c'est ainsi que celui-ci est devenu
//! faux.
//!
//! Scope v0.1 (story 3.3) : `journal_entry.updated`, `journal_entry.deleted`.
//! Depuis, les écritures se sont étendues à tout le domaine, et la Story
//! 25-1c-a livre la **consultation** — `repositories::audit_log::list_by_company_paginated`,
//! scopée par société et paginée.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{Decode, Encode, MySql, Type, encode::IsNull, error::BoxDynError, mysql::MySqlTypeInfo};

/// Type d'acteur d'une entrée d'audit (Story 17-2a, DC5).
///
/// Stocké en DB en kebab/snake-case : `"user"`, `"api_key"`.
/// - `User` : action exécutée par un humain via l'UI web (chemin JWT). C'est
///   la sémantique **historique** — toute entrée d'audit pré-17-2a est `User`,
///   et la migration met `DEFAULT 'user'` (non-breaking).
/// - `ApiKey` : mutation exécutée via un PAT (`Authorization: Bearer
///   kesh_pat_…`). Dans ce cas `actor_api_key_id = Some(<id clé>)` et
///   `user_id = créateur de la clé` (imputabilité conservée).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ActorType {
    #[default]
    User,
    ApiKey,
}

impl ActorType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::ApiKey => "api_key",
        }
    }
}

impl std::str::FromStr for ActorType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "user" => Ok(Self::User),
            "api_key" => Ok(Self::ApiKey),
            other => Err(format!("ActorType inconnu : {other}")),
        }
    }
}

impl Type<MySql> for ActorType {
    fn type_info() -> MySqlTypeInfo {
        <String as Type<MySql>>::type_info()
    }
    fn compatible(ty: &MySqlTypeInfo) -> bool {
        <String as Type<MySql>>::compatible(ty) || <str as Type<MySql>>::compatible(ty)
    }
}

impl<'q> Encode<'q, MySql> for ActorType {
    fn encode_by_ref(
        &self,
        buf: &mut <MySql as sqlx::Database>::ArgumentBuffer<'q>,
    ) -> Result<IsNull, BoxDynError> {
        <&str as Encode<MySql>>::encode_by_ref(&self.as_str(), buf)
    }
}

impl<'r> Decode<'r, MySql> for ActorType {
    fn decode(value: <MySql as sqlx::Database>::ValueRef<'r>) -> Result<Self, BoxDynError> {
        let s = <String as Decode<MySql>>::decode(value)?;
        s.parse().map_err(Into::into)
    }
}

/// Sentinelle `entity_id` pour les actions audit sans entité concrète
/// (rapports, consultations agrégées, exports, etc. — Story 9-1).
///
/// Garantie d'unicité sémantique : les `id` réels d'entités sont en `AUTO_INCREMENT`
/// qui démarre à 1 — `0` ne correspond à aucune entité réelle.
///
/// **IMPORTANT — utilisation correcte** : pour distinguer plusieurs actions audit
/// avec `entity_id = 0`, **toujours filtrer sur la combinaison `(entity_type, entity_id)`**,
/// jamais sur `entity_id` seul. Exemple :
///   SELECT * FROM audit_log WHERE entity_type = 'report' AND entity_id = AUDIT_ENTITY_ID_NONE;
pub const AUDIT_ENTITY_ID_NONE: i64 = 0;

/// Entrée du journal d'audit persistée en base.
///
/// Story 17-2a (DC5) : `actor_type` + `actor_api_key_id` distinguent une
/// action UI web (`User`) d'une action via PAT (`ApiKey`) : mutation, ou lecture d'un
/// rapport depuis la Story 33-7. `user_id` reste
/// **toujours** renseigné (NOT NULL) — même via PAT, il porte le créateur de
/// la clé (imputabilité conservée).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AuditLogEntry {
    pub id: i64,
    pub user_id: i64,
    pub action: String,
    pub entity_type: String,
    pub entity_id: i64,
    pub details_json: Option<serde_json::Value>,
    /// Story 17-2a (DC5) — `User` (UI web / JWT) ou `ApiKey` (action via PAT).
    pub actor_type: ActorType,
    /// Story 17-2a (DC5) — id de la clé API si `actor_type = ApiKey`, sinon `None`.
    /// Pas de FK (pointeur logique — l'audit survit 10 ans à la révocation/suppression de la clé).
    pub actor_api_key_id: Option<i64>,
    /// Story 25-1a (#376) — nom de l'acteur **au moment de l'écriture**.
    ///
    /// ⚠️ **Un instantané, pas une jointure** : il ne suit pas les renommages
    /// ultérieurs, et c'est voulu — une piste de contrôle dit qui a agi *sous quel
    /// nom à l'instant de l'acte*, non sous quel nom cette personne s'appelle
    /// aujourd'hui.
    ///
    /// C'est lui qui tient l'attribution quand `user_id` ne le peut plus :
    /// depuis la 25-1a la FK est retirée, la piste survivant au remplacement de
    /// `users` par un import de sauvegarde.
    pub actor_label: String,
    /// Story 25-1c-zero (refs #378) — société de l'acteur **au moment de
    /// l'écriture**, posée par sous-SELECT sur `users.company_id`.
    ///
    /// **Pointeur logique, sans clé étrangère** : `companies` est remplacée au
    /// restore alors que les entrées d'audit locales sont conservées, comme
    /// `user_id` et `actor_api_key_id`.
    ///
    /// ⛔ **`None` signifie « société indéterminable » — l'acteur n'existe pas —,
    /// et c'est PERMANENT.** Ni `COALESCE` à l'écriture, ni rejeu après import :
    /// `NULL` n'est pas une sentinelle, et un rattrapage ne distinguerait pas une
    /// entrée d'archive d'une entrée locale dont le `user_id` désigne, après un
    /// restore, quelqu'un de l'instance source.
    pub company_id: Option<i64>,
    pub created_at: NaiveDateTime,
}

/// **Qui agit** : l'utilisateur et, quand il agit par une clé d'API REST, la
/// clé (Story 35-8a1, #431, C-e350-39).
///
/// Un dépôt qui reçoit un `user_id: i64` nu ne peut pas savoir qu'une clé agit,
/// et écrit [`NewAuditLogEntry::user`] : l'action d'une intégration est alors
/// journalisée comme celle d'une personne. Une fonction qui prend un `Acteur`
/// à la place transmet la clé jusqu'à la trace ([`NewAuditLogEntry::par`]) et
/// jusqu'aux sous-gestes (suppression d'écriture, délettrage).
///
/// - `user_id` : l'utilisateur — pour une clé, son **créateur** (imputabilité,
///   Story 17-2a) ;
/// - `api_key_id` : la clé, `None` pour une session.
///
/// ⛔ Le seul constructeur **nommé** sans clé est [`Acteur::utilisateur`]. Les
/// champs sont publics : un littéral `Acteur { …, api_key_id: None }` — ou
/// `letterings::Actor { …, api_key_id: None }`, son alias — construit aussi un
/// acteur sans clé. La garde `crates/kesh-api/tests/audit_acteur_garde.rs`
/// compte ces formes (motifs 2 et 3), site par site, avec leur raison, et
/// refuse (motif 6) un écrivain neuf qui ne prendrait qu'un `user_id: i64`.
/// Côté HTTP, l'acteur se tire du `CurrentUser` : `current_user.acteur()`
/// (`kesh-api/src/audit.rs`, Story 110-2).
///
/// `letterings::Actor` en est un alias : le lettrage portait ce couple depuis
/// la Story 15-1a.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acteur {
    pub user_id: i64,
    pub api_key_id: Option<i64>,
}

impl Acteur {
    /// Un utilisateur **sans clé** : session, démarrage, ou appelant qui n'a pas
    /// d'acteur HTTP. Chaque appel de production est compté par la garde des
    /// acteurs, avec sa raison.
    pub fn utilisateur(user_id: i64) -> Self {
        Self {
            user_id,
            api_key_id: None,
        }
    }
}

/// Données de création d'une entrée d'audit.
///
/// **Ne pas construire par struct literal** : utiliser les constructeurs
/// [`NewAuditLogEntry::user`] (sémantique historique, `actor_type=User`) ou
/// [`NewAuditLogEntry::api_key`] (mutation via PAT). Le helper kesh-api
/// `NewAuditLogEntry::from_current_user` (trait `crate::audit::AuditActor`)
/// choisit l'un ou l'autre selon `CurrentUser.api_key_id` (Story 17-2a, DC5).
/// Dans un dépôt qui reçoit un [`Acteur`], [`NewAuditLogEntry::par`] (Story
/// 35-8a1) : c'est la forme qui ne peut pas oublier la clé.
#[derive(Debug, Clone)]
pub struct NewAuditLogEntry {
    pub user_id: i64,
    pub action: String,
    pub entity_type: String,
    pub entity_id: i64,
    pub details_json: Option<serde_json::Value>,
    /// Story 17-2a (DC5).
    pub actor_type: ActorType,
    /// Story 17-2a (DC5).
    pub actor_api_key_id: Option<i64>,
}

impl NewAuditLogEntry {
    /// Constructeur **historique** : action exécutée par un utilisateur (UI web).
    /// `actor_type = User`, `actor_api_key_id = None`. Sémantique strictement
    /// identique au comportement pré-17-2a (invariant de non-régression).
    pub fn user(
        user_id: i64,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: i64,
        details_json: Option<serde_json::Value>,
    ) -> Self {
        Self {
            user_id,
            action: action.into(),
            entity_type: entity_type.into(),
            entity_id,
            details_json,
            actor_type: ActorType::User,
            actor_api_key_id: None,
        }
    }

    /// Constructeur « threadé » pour les call-sites *helper* (catégorie (ii),
    /// F-OPUS-1) qui ne disposent pas d'un `&CurrentUser` mais reçoivent
    /// `user_id: i64` + un `actor_api_key_id: Option<i64>` propagé depuis le
    /// handler appelant. `Some(id)` → [`Self::api_key`], `None` → [`Self::user`].
    pub fn for_actor(
        user_id: i64,
        actor_api_key_id: Option<i64>,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: i64,
        details_json: Option<serde_json::Value>,
    ) -> Self {
        match actor_api_key_id {
            Some(api_key_id) => Self::api_key(
                api_key_id,
                user_id,
                action,
                entity_type,
                entity_id,
                details_json,
            ),
            None => Self::user(user_id, action, entity_type, entity_id, details_json),
        }
    }

    /// Constructeur **par acteur** (Story 35-8a1, #431) : l'entrée porte la clé
    /// d'API quand l'[`Acteur`] en a une, l'utilisateur seul sinon — délègue à
    /// [`Self::for_actor`]. C'est la forme à employer dans toute fonction qui
    /// reçoit un `Acteur` : elle ne peut pas oublier la clé.
    pub fn par(
        acteur: Acteur,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: i64,
        details_json: Option<serde_json::Value>,
    ) -> Self {
        Self::for_actor(
            acteur.user_id,
            acteur.api_key_id,
            action,
            entity_type,
            entity_id,
            details_json,
        )
    }

    /// Constructeur pour une mutation exécutée **via un PAT** (Story 17-2a, DC5).
    /// `actor_type = ApiKey`, `actor_api_key_id = Some(api_key_id)`,
    /// `user_id = creator_user_id` (le créateur de la clé — imputabilité).
    pub fn api_key(
        api_key_id: i64,
        creator_user_id: i64,
        action: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: i64,
        details_json: Option<serde_json::Value>,
    ) -> Self {
        Self {
            user_id: creator_user_id,
            action: action.into(),
            entity_type: entity_type.into(),
            entity_id,
            details_json,
            actor_type: ActorType::ApiKey,
            actor_api_key_id: Some(api_key_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn actor_type_roundtrip_str() {
        // Doit correspondre exactement aux valeurs de l'ENUM SQL
        // `actor_type ENUM('user','api_key')` (migration 20260605000002).
        assert_eq!(ActorType::User.as_str(), "user");
        assert_eq!(ActorType::ApiKey.as_str(), "api_key");
        assert_eq!(ActorType::from_str("user").unwrap(), ActorType::User);
        assert_eq!(ActorType::from_str("api_key").unwrap(), ActorType::ApiKey);
        // Valeurs invalides rejetées (fail-loud au décodage sqlx).
        assert!(ActorType::from_str("apikey").is_err());
        assert!(ActorType::from_str("User").is_err());
        assert!(ActorType::from_str("").is_err());
        // `Default` = User (rend la migration non-breaking, DC5).
        assert_eq!(ActorType::default(), ActorType::User);
    }

    #[test]
    fn constructors_set_actor_fields() {
        let u = NewAuditLogEntry::user(7, "x.created", "x", 1, None);
        assert_eq!(u.actor_type, ActorType::User);
        assert_eq!(u.actor_api_key_id, None);
        assert_eq!(u.user_id, 7);

        // `::api_key(api_key_id, creator_user_id, …)` : imputabilité = créateur.
        let k = NewAuditLogEntry::api_key(42, 7, "x.created", "x", 1, None);
        assert_eq!(k.actor_type, ActorType::ApiKey);
        assert_eq!(k.actor_api_key_id, Some(42));
        assert_eq!(k.user_id, 7);
    }
}
