//! Repository pour `RefreshToken`.
//!
//! Pattern : requêtes non-macro (`sqlx::query_as::<_, T>`) pour éviter
//! toute dépendance compile-time à une base SQLx. Cohérent avec les
//! autres repositories de `kesh-db`.
//!
//! **Stockage** (Story v0174-session-1, #890) : seule l'**empreinte** du jeton
//! ([`token_digest`]) est en base. Chaque fonction qui reçoit la valeur d'un
//! jeton la hache elle-même avant de la lier (C-v0174s-3) : un appelant passe
//! le jeton clair et ne peut pas oublier de hacher. La colonne s'appelle
//! encore `token` et son commentaire SQL dit encore `'UUID v4 opaque'` ; ils
//! ne se corrigent que par une migration (prochaine migration de la table,
//! issue demandée). Les lignes d'avant la 0.17.4 (jetons clairs) se
//! reconnaissent à [`LEGACY_CLEAR_TOKEN_PREDICATE`] et sont effacées au
//! démarrage et à la restauration complète (C-v0174s-6).

use sha2::{Digest, Sha256};
use sqlx::mysql::MySqlPool;

use crate::entities::{NewRefreshToken, RefreshToken};
use crate::errors::{DbError, map_db_error};

/// Empreinte d'un jeton de renouvellement, seule valeur stockée (#890).
///
/// Les 16 premiers octets de SHA-256(jeton), en hexadécimal minuscule, dont le
/// 13ᵉ chiffre — celui de la version d'un UUID — est forcé à `0`, mis en forme
/// `8-4-4-4-12` : la valeur satisfait `chk_refresh_tokens_token_format` (aucune
/// migration), et ne ressemble jamais à un UUID v4 (`4` à cette place) — ce qui
/// distingue une ligne d'avant la 0.17.4 ([`LEGACY_CLEAR_TOKEN_PREDICATE`]).
/// 124 bits d'empreinte pour 122 bits d'aléa : rien à gagner d'un hachage lent
/// (C-v0174s-5).
pub fn token_digest(clear: &str) -> String {
    let bytes = Sha256::digest(clear.as_bytes());
    let mut hex = String::with_capacity(32);
    for b in &bytes[..16] {
        hex.push_str(&format!("{b:02x}"));
    }
    // 13ᵉ chiffre (index 12) : la version d'un UUID, forcée à `0`.
    hex.replace_range(12..13, "0");
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// Une ligne qui ne porte pas une empreinte : son 15ᵉ caractère (le 13ᵉ
/// chiffre, tirets compris) n'est pas `0` — un jeton clair d'avant la 0.17.4
/// (UUID v4, `4` à cette place). Employé par les deux effacements, jamais
/// réécrit ailleurs.
pub const LEGACY_CLEAR_TOKEN_PREDICATE: &str = "SUBSTRING(token, 15, 1) <> '0'";

const FIND_BY_ID_SQL: &str = "SELECT id, user_id, token, expires_at, created_at, revoked_at, revoked_reason, remember_device \
     FROM refresh_tokens WHERE id = ?";

const FIND_ACTIVE_BY_TOKEN_SQL: &str = "SELECT id, user_id, token, expires_at, created_at, revoked_at, revoked_reason, remember_device \
     FROM refresh_tokens \
     WHERE token = ? AND revoked_at IS NULL AND expires_at > NOW(3)";

const FIND_BY_TOKEN_INCLUDE_REVOKED_SQL: &str = "SELECT id, user_id, token, expires_at, created_at, revoked_at, revoked_reason, remember_device \
     FROM refresh_tokens WHERE token = ?";

/// Story 2067a (S7) — la ligne du cookie d'un battement : par jeton **et** par
/// `user_id`, non révoquée, non échue à `now` (horloge du serveur, jamais
/// `NOW(3)`).
const FIND_ACTIVE_FOR_USER_BY_TOKEN_SQL: &str = "SELECT id, user_id, token, expires_at, created_at, revoked_at, revoked_reason, remember_device \
     FROM refresh_tokens \
     WHERE token = ? AND user_id = ? AND revoked_at IS NULL AND expires_at > ?";

/// Crée un refresh token et retourne l'entité persistée.
///
/// `new.token` est le jeton **clair** ; seule son empreinte est stockée.
///
/// Pattern transaction INSERT+SELECT pour compatibilité MySQL
/// (pas de `RETURNING`) : appelle [`create_in_tx`] dans sa propre transaction.
pub async fn create(pool: &MySqlPool, new: NewRefreshToken) -> Result<RefreshToken, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let token = create_in_tx(&mut tx, new).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(token)
}

/// Story 113-3 (#958) — crée un refresh token dans la transaction de l'appelant
/// (INSERT puis SELECT de la ligne) ; rien n'est validé ici. Une erreur laisse la
/// transaction à l'appelant, dont l'abandon annule l'insertion.
///
/// `new.token` est le jeton **clair** ; seule son empreinte est stockée.
pub async fn create_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    new: NewRefreshToken,
) -> Result<RefreshToken, DbError> {
    let result = sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token, expires_at, remember_device) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(new.user_id)
    .bind(token_digest(&new.token))
    .bind(new.expires_at)
    .bind(new.remember_device)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    if last_id == 0 {
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT refresh_token".into(),
        ));
    }
    let id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    sqlx::query_as::<_, RefreshToken>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| DbError::Invariant(format!("refresh_token {id} introuvable après INSERT")))
}

/// Retrouve un refresh token actif par sa valeur.
///
/// « Actif » = non révoqué (`revoked_at IS NULL`) **et** non expiré
/// (`expires_at > NOW()`). Les tokens expirés ou révoqués retournent `None`.
pub async fn find_active_by_token(
    pool: &MySqlPool,
    token: &str,
) -> Result<Option<RefreshToken>, DbError> {
    sqlx::query_as::<_, RefreshToken>(FIND_ACTIVE_BY_TOKEN_SQL)
        .bind(token_digest(token))
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Story 2067a (S7) — la ligne vivante du cookie d'un battement : filtrée par
/// `user_id`, jugée à `now` (horloge du serveur). Une ligne d'un autre
/// utilisateur, révoquée ou échue se rend comme absente.
pub async fn find_active_for_user_by_token(
    pool: &MySqlPool,
    token: &str,
    user_id: i64,
    now: chrono::NaiveDateTime,
) -> Result<Option<RefreshToken>, DbError> {
    sqlx::query_as::<_, RefreshToken>(FIND_ACTIVE_FOR_USER_BY_TOKEN_SQL)
        .bind(token_digest(token))
        .bind(user_id)
        .bind(now)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Retrouve un refresh token par sa valeur, y compris les tokens révoqués.
///
/// Utilisé par le flux refresh (story 1.6) pour détecter les replays
/// (token révoqué par rotation → détection de vol).
pub async fn find_by_token_include_revoked(
    pool: &MySqlPool,
    token: &str,
) -> Result<Option<RefreshToken>, DbError> {
    sqlx::query_as::<_, RefreshToken>(FIND_BY_TOKEN_INCLUDE_REVOKED_SQL)
        .bind(token_digest(token))
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Instruction de [`revoke_session_in_tx`] (liaisons : motif, `id`, `user_id`,
/// empreinte du jeton). Publique pour que son plan d'exécution se teste
/// (`refresh_tokens_repository.rs`).
///
/// La session est désignée par son identifiant, et l'instruction passe par la
/// clé primaire (`FORCE INDEX (PRIMARY)` : sans lui, l'optimiseur retient un
/// autre index, relevé à l'`EXPLAIN`). Le compte et l'empreinte du jeton sont
/// recontrôlés sur la ligne : un identifiant qui ne serait pas celui de la
/// session lue ne révoque rien.
pub const REVOKE_SESSION_SQL: &str = "UPDATE refresh_tokens \
     FORCE INDEX (PRIMARY) \
     SET revoked_at = NOW(3), revoked_reason = ? \
     WHERE id = ? AND user_id = ? AND token = ? AND revoked_at IS NULL";

/// Story 113-6a (#958) — révoque, **dans la transaction de l'appelant**, la
/// session `session` telle qu'elle vient d'être lue
/// ([`find_by_token_include_revoked`]) : la révocation est validée ou annulée
/// avec ce qui l'accompagne (le renouvellement : la session neuve ; la
/// déconnexion : les autres sessions du compte, quand le jeton est déjà renouvelé).
///
/// Rend `true` si la ligne a été révoquée, `false` si elle ne l'est pas : session
/// déjà révoquée — y compris par une transaction validée pendant que celle-ci
/// attendait la ligne —, ou ligne qui n'est plus celle du compte et du jeton lus.
pub async fn revoke_session_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    session: &RefreshToken,
    reason: &str,
) -> Result<bool, DbError> {
    let rows_affected = sqlx::query(REVOKE_SESSION_SQL)
        .bind(reason)
        .bind(session.id)
        .bind(session.user_id)
        .bind(&session.token_digest)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();

    Ok(rows_affected > 0)
}

/// Story 113-6b (#958) — le motif de fermeture de la session `session`, relu
/// **dans la transaction de l'appelant**, qui retient la ligne jusqu'à la fin de
/// celle-ci (`FOR UPDATE`, par la clé primaire) : le motif rendu est le motif
/// courant, non celui d'une lecture antérieure.
///
/// `None` si la ligne n'existe plus ; `Some(None)` si la session n'a pas de motif
/// (elle n'est pas fermée).
pub async fn revoked_reason_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    session: &RefreshToken,
) -> Result<Option<Option<String>>, DbError> {
    sqlx::query_scalar::<_, Option<String>>(
        "SELECT revoked_reason FROM refresh_tokens FORCE INDEX (PRIMARY) \
         WHERE id = ? FOR UPDATE",
    )
    .bind(session.id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Révoque tous les refresh tokens non révoqués d'un utilisateur avec une raison,
/// échus compris.
///
/// Motifs : `password_change` (mot de passe changé ou réinitialisé),
/// `admin_disable` (désactivation de compte, story 1.7) et `logout` (déconnexion
/// d'un jeton déjà renouvelé, Story 113-6b) ; la détection de vol passe
/// par [`revoke_all_for_user_counting_live`]. Sur le pool, dans sa propre
/// transaction : un geste qui écrit aussi ailleurs appelle
/// [`revoke_all_for_user_in_tx`] dans la sienne.
///
/// Retourne le nombre de **lignes** révoquées, qui peut dépasser celui des sessions
/// vivantes : ses appelants ne s'en servent que pour leur journal de serveur.
///
/// Même instruction que la seconde de [`revoke_all_for_user_counting_live`]
/// ([`REVOKE_REST_FOR_USER_SQL`], index de l'utilisateur imposé), donc même plan, testé
/// par le même `EXPLAIN`.
pub async fn revoke_all_for_user(
    pool: &MySqlPool,
    user_id: i64,
    reason: &str,
) -> Result<u64, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let rows_affected = revoke_all_for_user_in_tx(&mut tx, user_id, reason).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(rows_affected)
}

/// Story 113-3 (#958) — [`revoke_all_for_user`] dans la transaction de l'appelant :
/// la révocation est validée ou annulée avec le geste qui l'accompagne (changement
/// de mot de passe, désactivation, réinitialisation). Même instruction
/// ([`REVOKE_REST_FOR_USER_SQL`]) ; rend le nombre de lignes révoquées.
pub async fn revoke_all_for_user_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: i64,
    reason: &str,
) -> Result<u64, DbError> {
    let rows_affected = sqlx::query(REVOKE_REST_FOR_USER_SQL)
        .bind(reason)
        .bind(user_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
    Ok(rows_affected)
}

/// Première instruction de [`revoke_all_for_user_counting_live`] : révoque et compte
/// les sessions vivantes d'un utilisateur (liaisons : motif, `user_id`). Publique pour
/// que son plan d'exécution se teste (`refresh_tokens_repository.rs`).
///
/// ⚠️ `FORCE INDEX` : sans lui, l'optimiseur retient `idx_refresh_tokens_expires_at`
/// sur une table vide ou presque (relevé à l'`EXPLAIN`, revue P2 de la 33-7, L5), et
/// la transaction verrouillerait jusqu'au commit les sessions vivantes de **tous**
/// les utilisateurs, dont les rotations et connexions attendraient.
///
/// Portée de la mesure : ce plan fautif n'a été relevé que sur une table vide. Sur une
/// table peuplée (5000 lignes synthétiques, 50 utilisateurs, statistiques à jour,
/// MariaDB 10.11, revue P3 de la 33-7, L1), l'optimiseur retient déjà
/// `idx_refresh_tokens_user_id` sans indice. L'indice ne corrige donc pas un plan
/// observé en service : il rend le plan indépendant des statistiques. Le test
/// d'`EXPLAIN` (`refresh_tokens_repository.rs`) établit que l'indice est posé et
/// honoré, non qu'un autre plan serait choisi sans lui.
pub const REVOKE_LIVE_FOR_USER_SQL: &str = "UPDATE refresh_tokens \
     FORCE INDEX (idx_refresh_tokens_user_id) \
     SET revoked_at = NOW(3), revoked_reason = ? \
     WHERE user_id = ? AND revoked_at IS NULL AND expires_at > NOW(3)";

/// Seconde instruction de [`revoke_all_for_user_counting_live`] : révoque ce qui reste
/// d'un utilisateur, les sessions échues (liaisons : motif, `user_id`). Même index
/// imposé que la première, par symétrie. C'est aussi l'instruction unique de
/// [`revoke_all_for_user_in_tx`] (changement de mot de passe, désactivation de compte).
pub const REVOKE_REST_FOR_USER_SQL: &str = "UPDATE refresh_tokens \
     FORCE INDEX (idx_refresh_tokens_user_id) \
     SET revoked_at = NOW(3), revoked_reason = ? \
     WHERE user_id = ? AND revoked_at IS NULL";

/// Story 33-7 (#435) — révoque comme [`revoke_all_for_user`], et rend le nombre de
/// sessions **vivantes** ainsi fermées, non celui des lignes.
///
/// Une session qui prend fin par inactivité n'est pas révoquée : sa ligne reste à
/// `revoked_at IS NULL`, `expires_at` passé, jusqu'à la purge du démarrage. Elle est
/// révoquée ici aussi, sans être comptée : pour le journal d'audit, seule une session
/// qu'on pouvait encore renouveler a été fermée. Deux `UPDATE` dans une transaction,
/// sans lecture verrouillante : le premier compte ([`REVOKE_LIVE_FOR_USER_SQL`]), le
/// second finit le travail ([`REVOKE_REST_FOR_USER_SQL`]).
pub async fn revoke_all_for_user_counting_live(
    pool: &MySqlPool,
    user_id: i64,
    reason: &str,
) -> Result<u64, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let vivantes = revoke_all_for_user_counting_live_in_tx(&mut tx, user_id, reason).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(vivantes)
}

/// Story 113-3 (#958) — [`revoke_all_for_user_counting_live`] dans la transaction
/// de l'appelant, qui y écrit aussi l'entrée du journal : les deux se valident
/// ensemble. Rien n'est validé ici.
pub async fn revoke_all_for_user_counting_live_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    user_id: i64,
    reason: &str,
) -> Result<u64, DbError> {
    let vivantes = sqlx::query(REVOKE_LIVE_FOR_USER_SQL)
        .bind(reason)
        .bind(user_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
    sqlx::query(REVOKE_REST_FOR_USER_SQL)
        .bind(reason)
        .bind(user_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    Ok(vivantes)
}

/// Instruction de [`set_idle_deadline`] (liaisons : échéance, `id`, `user_id`,
/// empreinte du jeton, instant courant). Publique pour que son plan d'exécution se
/// teste (`refresh_tokens_repository.rs`).
///
/// Comme [`REVOKE_SESSION_SQL`] : la session est désignée par son identifiant,
/// l'instruction passe par la clé primaire (`FORCE INDEX (PRIMARY)`), et le compte
/// et l'empreinte du jeton sont recontrôlés sur la ligne.
pub const SET_IDLE_DEADLINE_SQL: &str = "UPDATE refresh_tokens \
     FORCE INDEX (PRIMARY) \
     SET expires_at = ? \
     WHERE id = ? AND user_id = ? AND token = ? AND revoked_at IS NULL AND expires_at > ? \
       AND remember_device = FALSE";

/// Story v0172-session (#876) — écrit l'échéance d'inactivité d'une session
/// (battement d'activité, `POST /api/v1/auth/activity`).
///
/// `session` est la ligne telle qu'elle vient d'être lue
/// ([`find_active_for_user_by_token`]). Une seule instruction, sur le pool
/// ([`SET_IDLE_DEADLINE_SQL`]) : la ligne doit porter cet identifiant, ce compte et
/// ce jeton, n'être ni révoquée ni échue à `now` (horloge du serveur, jamais
/// `NOW(3)`). Rend `false` si elle ne convient plus (session fermée, renouvelée ou
/// échue depuis la lecture) — l'appelant rend 401.
///
/// **Pas de garde de monotonie, délibérément** (#898, S-B3/S-E4 (a)) : un
/// abaissement du réglage raccourcit l'échéance à la prochaine activité
/// (C-v0172s-38), ce qu'un `GREATEST` interdirait ; deux battements
/// réordonnés n'en déplacent l'échéance que de l'écart (a) du manuel
/// d'administration.
///
/// **Story 2067a** : la garde `remember_device = FALSE` rend une ligne marquée
/// « rester connecté » inécrivable — son `expires_at` est l'échéance absolue, que
/// rien ne déplace (défense en profondeur du court-circuit de `activity_with`).
pub async fn set_idle_deadline(
    pool: &MySqlPool,
    session: &RefreshToken,
    deadline: chrono::NaiveDateTime,
    now: chrono::NaiveDateTime,
) -> Result<bool, DbError> {
    let rows_affected = sqlx::query(SET_IDLE_DEADLINE_SQL)
        .bind(deadline)
        .bind(session.id)
        .bind(session.user_id)
        .bind(&session.token_digest)
        .bind(now)
        .execute(pool)
        .await
        .map_err(map_db_error)?
        .rows_affected();
    Ok(rows_affected > 0)
}

/// Story v0172-session (#876, C-v0172s-17) — ce jeton a-t-il été révoqué par
/// **rotation** depuis moins de `secs` secondes ?
///
/// Mesuré à l'horloge de la base, la même qui a écrit `revoked_at = NOW(3)`
/// (`revoke_session_in_tx`) : la grâce de rotation laisse deux onglets présenter
/// le même jeton à quelques secondes d'intervalle sans déclencher la
/// détection de vol.
pub async fn was_rotated_within(pool: &MySqlPool, token: &str, secs: i64) -> Result<bool, DbError> {
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens \
         WHERE token = ? AND revoked_reason = 'rotation' \
           AND revoked_at > NOW(3) - INTERVAL ? SECOND",
    )
    .bind(token_digest(token))
    .bind(secs)
    .fetch_one(pool)
    .await
    .map_err(map_db_error)?;
    Ok(n > 0)
}

/// Story v0172-session (#876, C-v0172s-23) — révoque **toutes** les lignes
/// actives, dans la transaction de la restauration complète.
///
/// Motif imposé par la contrainte `chk_refresh_tokens_revoked_reason` (cinq
/// valeurs) : l'appelant passe `"password_change"`, la distinction étant
/// portée par l'audit `admin.full_import`.
pub async fn revoke_all_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    reason: &str,
) -> Result<u64, DbError> {
    let rows_affected = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3), revoked_reason = ? \
         WHERE revoked_at IS NULL",
    )
    .bind(reason)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    Ok(rows_affected)
}

/// Story 2067a (C8) — révoque, dans la transaction de l'enregistrement du réglage,
/// **toutes les sessions marquées** « rester connecté » (motif imposé par la
/// contrainte `chk_refresh_tokens_revoked_reason` : l'appelant passe
/// `"admin_disable"`, la distinction étant portée par l'audit
/// `admin.remember_device_disabled`).
///
/// Rend le nombre de sessions **vivantes** fermées (`expires_at > now`, horloge du
/// serveur) : une ligne échue mais non révoquée est révoquée aussi, sans
/// entrer dans le compte (comme [`revoke_all_for_user_counting_live`]).
pub async fn revoke_remembered_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    reason: &str,
    now: chrono::NaiveDateTime,
) -> Result<u64, DbError> {
    let vivantes = sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3), revoked_reason = ? \
         WHERE remember_device = TRUE AND revoked_at IS NULL AND expires_at > ?",
    )
    .bind(reason)
    .bind(now)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3), revoked_reason = ? \
         WHERE remember_device = TRUE AND revoked_at IS NULL",
    )
    .bind(reason)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(vivantes)
}

/// Story v0174-session-1 (#890, C-v0174s-6) — efface, dans la transaction de
/// la restauration complète, toute ligne qui ne porte pas une empreinte
/// ([`LEGACY_CLEAR_TOKEN_PREDICATE`]) : une sauvegarde d'avant la 0.17.4 n'y
/// replante aucun jeton clair. Un refus ultérieur de l'import annule aussi
/// l'effacement. Rend le nombre de lignes effacées.
pub async fn delete_clear_tokens_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
) -> Result<u64, DbError> {
    let rows_affected = sqlx::query(sqlx::AssertSqlSafe(format!(
        "DELETE FROM refresh_tokens WHERE {LEGACY_CLEAR_TOKEN_PREDICATE}"
    )))
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    Ok(rows_affected)
}

/// Supprime physiquement les tokens expirés ou révoqués depuis plus de
/// `older_than`, et — depuis la 0.17.4 (#890, C-v0174s-6) — toute ligne d'avant
/// la 0.17.4 qui porte un jeton clair ([`LEGACY_CLEAR_TOKEN_PREDICATE`]).
/// Utilisé au démarrage pour le nettoyage (AC8).
pub async fn delete_expired_and_revoked(
    pool: &MySqlPool,
    older_than: chrono::NaiveDateTime,
) -> Result<u64, DbError> {
    let rows_affected = sqlx::query(sqlx::AssertSqlSafe(format!(
        "DELETE FROM refresh_tokens \
         WHERE (revoked_at IS NOT NULL AND revoked_at < ?) \
            OR (expires_at < ?) \
            OR ({LEGACY_CLEAR_TOKEN_PREDICATE})"
    )))
    .bind(older_than)
    .bind(older_than)
    .execute(pool)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    Ok(rows_affected)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-1 (#890) — le vecteur recalculé hors du code :
    /// `printf '%s' '00000000-0000-4000-8000-000000000000' | sha256sum`
    /// ⇒ `db8055e0e0307d5a016bec4dc338d698…` ; le 13ᵉ chiffre (`7`) est forcé
    /// à `0`.
    #[test]
    fn token_digest_matches_the_vector() {
        assert_eq!(
            token_digest("00000000-0000-4000-8000-000000000000"),
            "db8055e0-e030-0d5a-016b-ec4dc338d698"
        );
    }

    /// AC-1 — sur 1 000 UUID v4 : l'empreinte satisfait la contrainte de la
    /// colonne (`chk_refresh_tokens_token_format`), porte `0` à la position
    /// 15 (le prédicat des lignes d'avant ne la vise jamais) et diffère de
    /// l'entrée.
    #[test]
    fn token_digest_fits_the_column_and_is_never_a_v4_uuid() {
        let re =
            regex::Regex::new("^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
                .unwrap();
        for _ in 0..1_000 {
            let clear = uuid::Uuid::new_v4().to_string();
            let d = token_digest(&clear);
            assert!(re.is_match(&d), "forme de la colonne : {d}");
            assert_eq!(&d[14..15], "0", "position 15 : {d}");
            assert_ne!(d, clear);
            // Le jeton clair, lui, est toujours visé par le prédicat.
            assert_ne!(&clear[14..15], "0");
        }
    }
}
