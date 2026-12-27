//! Repository CRUD pour `User`.
//!
//! Le `password_hash` est un texte opaque stocké tel quel (le hachage
//! Argon2id est fait dans `kesh-api`, story 1.5). Ce repository ne fait
//! aucune validation ni transformation du hash.

use sqlx::mysql::MySqlPool;
use sqlx::{MySql, Transaction};

use crate::entities::{NewUser, User, UserUpdate};
use crate::errors::{DbError, map_db_error};
use crate::repositories::MAX_LIST_LIMIT;

/// Les colonnes de `users`, dans l'ordre de [`User`] — une seule liste pour
/// toutes les lectures du fichier. Un `macro_rules!` plutôt qu'un `const`, pour
/// rester utilisable dans `concat!` (patron de `accounts.rs`).
macro_rules! user_columns {
    () => {
        "id, username, password_hash, role, active, company_id, email, version, created_at, updated_at"
    };
}

const FIND_BY_ID_SQL: &str = concat!("SELECT ", user_columns!(), " FROM users WHERE id = ?");

/// [`FIND_BY_ID_SQL`], en lecture partagée ([`lock_by_id_shared_in_tx`]).
const LOCK_BY_ID_SHARED_SQL: &str = concat!(
    "SELECT ",
    user_columns!(),
    " FROM users WHERE id = ? LOCK IN SHARE MODE"
);

/// [`FIND_BY_ID_SQL`], en écriture ([`lock_by_id_in_tx`]).
const LOCK_BY_ID_SQL: &str = concat!(
    "SELECT ",
    user_columns!(),
    " FROM users WHERE id = ? FOR UPDATE"
);

const FIND_BY_USERNAME_SQL: &str =
    concat!("SELECT ", user_columns!(), " FROM users WHERE username = ?");

const LIST_SQL: &str = concat!(
    "SELECT ",
    user_columns!(),
    " FROM users ORDER BY id LIMIT ? OFFSET ?"
);

/// Crée un nouvel utilisateur et retourne l'entité persistée.
///
/// Wrapper auto-transactionnel : ouvre sa propre transaction, délègue l'INSERT
/// à [`create_in_tx`] puis committe. Préserve l'API publique historique — tous
/// les call sites existants restent inchangés.
pub async fn create(pool: &MySqlPool, new: NewUser) -> Result<User, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    // Sur erreur, le `?` retourne immédiatement → `tx` est droppé → rollback
    // automatique sqlx (cohérent avec l'ancien rollback explicite, en plus DRY).
    let user = create_in_tx(&mut tx, new).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(user)
}

/// Crée un nouvel utilisateur **à l'intérieur d'une transaction fournie par
/// l'appelant** et retourne l'entité persistée.
///
/// Variant transaction-aware de [`create`] : n'ouvre ni ne committe aucune
/// transaction — l'appelant gère le cycle de vie (`begin`/`commit`/`rollback`).
/// Utilisé par le handler `POST /setup/admin` (Story 17-1) pour fusionner le
/// check `user_count == 0` et l'INSERT du 1er admin dans une seule transaction
/// verrouillée (fermeture de la race TOCTOU). Sur erreur, l'appelant doit
/// rollback (ou laisser la `Transaction` être droppée → rollback automatique
/// sqlx).
///
/// Préserve la gestion `last_insert_id() == 0 → DbError::Invariant` et le
/// mapping `map_db_error` (incl. `UniqueConstraintViolation` code 1062).
pub async fn create_in_tx(tx: &mut Transaction<'_, MySql>, new: NewUser) -> Result<User, DbError> {
    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id, email) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&new.username)
    .bind(&new.password_hash)
    .bind(new.role)
    .bind(new.active)
    .bind(new.company_id)
    .bind(&new.email)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    if last_id == 0 {
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT user".into(),
        ));
    }
    let id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    let user = sqlx::query_as::<_, User>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| DbError::Invariant(format!("user {id} introuvable après INSERT")))?;

    Ok(user)
}

/// Acquiert un verrou exclusif sérialisant sur la row sentinelle globale
/// `_kesh_version (id = 1)` au sein de la transaction fournie (Story 17-1,
/// fermeture race TOCTOU `POST /setup/admin`, issue #133).
///
/// Calque de [`acquire_company_sentinel_lock`](crate::repositories::bank_accounts::acquire_company_sentinel_lock)
/// **avec une divergence critique** : le helper companies retourne `Ok(())`
/// même si la row est absente (acceptable car le `company_id` y est pré-validé
/// en amont). Ici la sentinelle est **globale** et **sans pré-validation** : si
/// la row `_kesh_version id=1` est absente, le `FOR UPDATE` ne verrouille rien
/// et la race TOCTOU persisterait *silencieusement*. On traite donc `None`
/// comme une erreur structurelle d'installation → [`DbError::Invariant`]
/// (mappé `AppError::Internal` → HTTP 500 côté handler).
///
/// # Garanties d'ordonnancement (à respecter par l'appelant)
///
/// - Verrou **install-wide**, relâché automatiquement au `commit`/`rollback`
///   de la transaction (pas de `GET_LOCK`/`RELEASE_LOCK` manuel à gérer).
/// - **DOIT être la PREMIÈRE instruction de la transaction**, avant tout
///   `SELECT` non-locking. Sous l'isolation par défaut InnoDB (REPEATABLE
///   READ), le snapshot MVCC d'une transaction est figé à son premier
///   *consistent read* non-locking. Placer ce `SELECT … FOR UPDATE` (locking
///   read, qui ne fige pas le snapshot consistent) en tête garantit que le
///   `SELECT COUNT(*)` suivant — premier non-locking read — fige son snapshot
///   APRÈS le commit de la transaction concurrente, donc voit les données
///   committées (`user_count == 1`).
/// - `None` (row absente) = bug structurel d'installation (migration
///   `20260522000001` non appliquée ou `DELETE` manuel) → `Invariant`.
pub async fn acquire_setup_sentinel_lock(tx: &mut Transaction<'_, MySql>) -> Result<(), DbError> {
    // `query` (pas `query_as`) + `fetch_optional` : on ne décode AUCUNE colonne,
    // on teste seulement la présence de la row. `_kesh_version.id` est un
    // `TINYINT UNSIGNED` (≠ `companies.id` BIGINT) — un décodage strict en
    // `(i64,)` échouerait (type mismatch). Le `FOR UPDATE` verrouille la row
    // matchée indépendamment de la liste de projection.
    let row = sqlx::query("SELECT id FROM _kesh_version WHERE id = 1 FOR UPDATE")
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;
    if row.is_none() {
        return Err(DbError::Invariant(
            "row _kesh_version id=1 absente — migration 20260522000001 non appliquée ou DELETE manuel".into(),
        ));
    }
    Ok(())
}

/// Retrouve un utilisateur par son id.
pub async fn find_by_id(pool: &MySqlPool, id: i64) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Story 113-6a (#958) — lit le compte `id` **dans la transaction de l'appelant
/// et le retient en lecture partagée** jusqu'à la fin de celle-ci
/// (`LOCK IN SHARE MODE`) : tant que la transaction dure, le compte ne peut être
/// ni modifié ni retenu en écriture par une autre, mais d'autres transactions
/// peuvent le retenir de la même façon. La ligne rendue est la ligne courante,
/// non celle de l'instantané de la transaction.
///
/// Pour qui **crée** une session du compte (le renouvellement, la connexion). Une transaction
/// qui retient le compte ainsi ne l'écrit jamais ensuite.
///
/// `None` si le compte n'existe pas (rien n'est alors retenu).
pub async fn lock_by_id_shared_in_tx(
    tx: &mut Transaction<'_, MySql>,
    id: i64,
) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>(LOCK_BY_ID_SHARED_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)
}

/// Story 113-6a (#958) — lit le compte `id` **dans la transaction de l'appelant
/// et le retient en écriture** jusqu'à la fin de celle-ci (`FOR UPDATE`) : aucune
/// autre transaction ne peut le retenir, ni en lecture partagée
/// ([`lock_by_id_shared_in_tx`]), ni en écriture. La ligne rendue est la ligne
/// courante.
///
/// Pour qui **ferme** des sessions du compte sans écrire le compte lui-même (le
/// rejeu d'un jeton déjà renouvelé, la déconnexion) ; les gestes qui écrivent le compte le
/// retiennent déjà par leur écriture.
///
/// `None` si le compte n'existe pas (rien n'est alors retenu).
pub async fn lock_by_id_in_tx(
    tx: &mut Transaction<'_, MySql>,
    id: i64,
) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>(LOCK_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)
}

/// Retrouve un utilisateur par son nom d'utilisateur.
///
/// Utilisé par la story 1.5 (auth) pour le login.
///
/// # Sémantique de comparaison
///
/// La collation `utf8mb4_unicode_ci` est **case-insensitive**, donc
/// `find_by_username("Alice")` matchera `"alice"`. Documenté ici pour éviter
/// toute surprise côté auth.
///
/// # Sécurité — Enumeration via timing attack
///
/// **Ce repository n'offre AUCUNE protection contre l'énumération d'utilisateurs
/// par timing attack.** Un appel retournant `None` est significativement plus
/// rapide qu'un appel retournant `Some(user)` suivi d'une vérification Argon2id.
/// Un attaquant peut ainsi distinguer les usernames existants des inexistants.
///
/// **Responsabilité story 1.5** : côté `kesh-api`, le handler de login DOIT
/// exécuter un Argon2id `verify` factice (dummy hash) quand `find_by_username`
/// retourne `None`, afin de normaliser les durées de réponse.
pub async fn find_by_username(pool: &MySqlPool, username: &str) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>(FIND_BY_USERNAME_SQL)
        .bind(username)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Retrouve les utilisateurs ayant un email donné (Story 17-4a, recovery).
///
/// Retourne un **`Vec`** car `users.email` est nullable et **NON-unique**
/// (multi-tenant : deux users de companies distinctes peuvent partager un
/// email — DC6). Le flux forgot-password ne procède que si le lookup retourne
/// **exactement 1** match (0 ou >1 → traité comme « pas de match », anti-énum).
///
/// La collation `utf8mb4_unicode_ci` est case-insensitive : `find_by_email`
/// matche indépendamment de la casse.
pub async fn find_by_email(pool: &MySqlPool, email: &str) -> Result<Vec<User>, DbError> {
    sqlx::query_as::<_, User>(concat!(
        "SELECT ",
        user_columns!(),
        " FROM users WHERE email = ?"
    ))
    .bind(email)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Compte le nombre total d'utilisateurs (pour la pagination).
pub async fn count(pool: &MySqlPool) -> Result<i64, DbError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
    Ok(row.0)
}

/// Compte le nombre d'utilisateurs actifs avec un rôle donné.
pub async fn count_active_by_role(
    pool: &MySqlPool,
    role: crate::entities::Role,
) -> Result<i64, DbError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE role = ? AND active = TRUE")
        .bind(role)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;
    Ok(row.0)
}

/// Story 6.2: Compte le nombre d'utilisateurs actifs avec un rôle donné dans une company spécifique.
/// Utilisé pour le guard "ne pas désactiver le dernier admin d'une company".
pub async fn count_active_by_role_in_company(
    pool: &MySqlPool,
    company_id: i64,
    role: crate::entities::Role,
) -> Result<i64, DbError> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM users WHERE company_id = ? AND role = ? AND active = TRUE",
    )
    .bind(company_id)
    .bind(role)
    .fetch_one(pool)
    .await
    .map_err(map_db_error)?;
    Ok(row.0)
}

/// Liste les utilisateurs avec pagination offset/limit.
///
/// `limit` est clampé dans `[0, MAX_LIST_LIMIT]`, `offset` à `>= 0`.
pub async fn list(pool: &MySqlPool, limit: i64, offset: i64) -> Result<Vec<User>, DbError> {
    let limit = limit.clamp(0, MAX_LIST_LIMIT);
    let offset = offset.max(0);
    sqlx::query_as::<_, User>(LIST_SQL)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)
}

/// Story 6.2: Liste les utilisateurs d'une company donnée (multi-tenant scoping).
pub async fn list_by_company(
    pool: &MySqlPool,
    company_id: i64,
    limit: i64,
    offset: i64,
) -> Result<Vec<User>, DbError> {
    let limit = limit.clamp(0, MAX_LIST_LIMIT);
    let offset = offset.max(0);
    sqlx::query_as::<_, User>(concat!(
        "SELECT ",
        user_columns!(),
        " FROM users WHERE company_id = ? ORDER BY id LIMIT ? OFFSET ?"
    ))
    .bind(company_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)
}

/// Story 6.2: Compte les utilisateurs d'une company (pour pagination).
pub async fn count_by_company(pool: &MySqlPool, company_id: i64) -> Result<i64, DbError> {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(pool)
        .await
        .map_err(map_db_error)
}

/// Story 6.2: Retrouve un utilisateur par id dans une company (multi-tenant IDOR protection).
/// Retourne None si l'user existe mais n'appartient pas à la company.
pub async fn find_by_id_in_company(
    pool: &MySqlPool,
    id: i64,
    company_id: i64,
) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>(concat!(
        "SELECT ",
        user_columns!(),
        " FROM users WHERE id = ? AND company_id = ?"
    ))
    .bind(id)
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// SQL partagé entre [`update_password`] et [`update_password_in_tx`] — le bump
/// de `version` (optimistic lock) doit rester identique dans les deux variantes.
const UPDATE_PASSWORD_SQL: &str =
    "UPDATE users SET password_hash = ?, version = version + 1 WHERE id = ?";

/// Met à jour le hash du mot de passe d'un utilisateur (story 1.6).
///
/// Incrémente aussi la `version` (optimistic lock). Retourne une erreur
/// `NotFound` si l'utilisateur n'existe pas.
pub async fn update_password(
    pool: &MySqlPool,
    user_id: i64,
    new_password_hash: &str,
) -> Result<(), DbError> {
    let rows_affected = sqlx::query(UPDATE_PASSWORD_SQL)
        .bind(new_password_hash)
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(map_db_error)?
        .rows_affected();

    if rows_affected == 0 {
        return Err(DbError::NotFound);
    }
    Ok(())
}

/// Variante transactionnelle de [`update_password`] (code review 17-4c Pass 1, P2).
///
/// Même SQL (bump `version` inclus) et même garde `rows_affected == 0 →
/// NotFound`. Utilisée par le reset-password recovery pour rendre atomique
/// consommation-token + update-password + audit dans une seule transaction.
pub async fn update_password_in_tx(
    tx: &mut Transaction<'_, MySql>,
    user_id: i64,
    new_password_hash: &str,
) -> Result<(), DbError> {
    let rows_affected = sqlx::query(UPDATE_PASSWORD_SQL)
        .bind(new_password_hash)
        .bind(user_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();

    if rows_affected == 0 {
        return Err(DbError::NotFound);
    }
    Ok(())
}

/// SQL de [`update_password_if_active_and_unchanged_in_tx`] : les conditions
/// `active = TRUE` et `password_hash = ?` s'évaluent sous le verrou de la ligne,
/// dans la transaction de l'appelant.
const UPDATE_PASSWORD_IF_ACTIVE_AND_UNCHANGED_SQL: &str = "UPDATE users SET password_hash = ?, version = version + 1 \
     WHERE id = ? AND active = TRUE AND password_hash = ?";

/// Comme [`update_password_in_tx`], pour un compte **actif** dont le mot de
/// passe est **toujours** `current_password_hash`, celui que l'appelant a lu et
/// vérifié (Story 113-3, #958).
///
/// Les conditions font partie de l'écriture : elles s'évaluent avec elle. Rend
/// `true` si le mot de passe est écrit, `false` si aucune ligne n'est touchée
/// (compte inactif ou absent, mot de passe changé depuis la lecture) :
/// l'appelant refuse alors le geste et abandonne sa transaction.
pub async fn update_password_if_active_and_unchanged_in_tx(
    tx: &mut Transaction<'_, MySql>,
    user_id: i64,
    current_password_hash: &str,
    new_password_hash: &str,
) -> Result<bool, DbError> {
    let rows_affected = sqlx::query(UPDATE_PASSWORD_IF_ACTIVE_AND_UNCHANGED_SQL)
        .bind(new_password_hash)
        .bind(user_id)
        .bind(current_password_hash)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
    Ok(rows_affected == 1)
}

/// Compare l'état persisté au payload — `true` si aucun champ métier ne diffère
/// (KF-004 : court-circuit no-op pour ne pas bumper version inutilement).
fn is_no_op_change(before: &User, changes: &UserUpdate) -> bool {
    before.role == changes.role && before.active == changes.active && before.email == changes.email
}

/// Met à jour le rôle et/ou l'activation d'un utilisateur avec verrouillage optimiste.
///
/// SELECT before → version check applicatif → court-circuit no-op (KF-004) →
/// UPDATE puis SELECT after, le tout dans une transaction atomique.
///
/// Le `password_hash` et le `username` ne sont PAS modifiables ici — story 1.7
/// introduira des flux dédiés pour ces cas (`change_password`, `rename_user`).
pub async fn update_role_and_active(
    pool: &MySqlPool,
    id: i64,
    version: i32,
    changes: UserUpdate,
) -> Result<User, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let user = update_role_and_active_in_tx(&mut tx, id, version, changes).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(user)
}

/// Variante transaction-aware de [`update_role_and_active`] — Story 25-1b.
///
/// **Pourquoi ce variant existe** : l'appelant doit pouvoir écrire l'entrée
/// d'audit dans la MÊME transaction que la mutation. Deux routes partagent
/// cette fonction (`PUT /users/{id}` et `PUT /users/{id}/disable`) et doivent
/// écrire des libellés DIFFÉRENTS — c'est donc le handler qui décide, pas le
/// repository, et il lui faut la transaction.
///
/// ⚠️ **Le court-circuit no-op de KF-004 est conservé ici** : si rien ne change,
/// la fonction retourne le snapshot `before` SANS incrémenter `version`.
/// L'appelant reconnaît ce cas en comparant `version` avant et après, et
/// n'écrit alors AUCUNE trace — une trace qui affirme un changement qui n'a pas
/// eu lieu est pire qu'une trace absente.
///
/// Ne commite jamais : c'est le contrat.
pub async fn update_role_and_active_in_tx(
    tx: &mut Transaction<'_, MySql>,
    id: i64,
    version: i32,
    changes: UserUpdate,
) -> Result<User, DbError> {
    // Snapshot "before" pour permettre la détection no-op (KF-004).
    let before_opt = sqlx::query_as::<_, User>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;

    let before = match before_opt {
        None => return Err(DbError::NotFound),
        Some(u) if u.version != version => return Err(DbError::OptimisticLockConflict),
        Some(u) => u,
    };

    // KF-004 : court-circuit no-op AVANT toute mutation.
    // NOTE concurrence (KF-004): sous REPEATABLE READ + plain SELECT, si une tx
    // parallèle commit entre notre BEGIN et ce check, on retourne notre snapshot
    // stale au lieu d'un 409. Race acceptée v0.1 (cf. spec 7-3 §race-condition).
    // Mitigation future: SELECT FOR UPDATE partout (non v0.1).
    if is_no_op_change(&before, &changes) {
        return Ok(before);
    }

    let rows_affected = sqlx::query(
        "UPDATE users
         SET role = ?, active = ?, email = ?, version = version + 1
         WHERE id = ? AND version = ?",
    )
    .bind(changes.role)
    .bind(changes.active)
    .bind(&changes.email)
    .bind(id)
    .bind(version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows_affected == 0 {
        // Défensif : ne devrait pas arriver puisque la version-check applicative
        // a déjà validé la version. Race théorique entre le SELECT et l'UPDATE.
        return Err(DbError::OptimisticLockConflict);
    }

    let user_opt = sqlx::query_as::<_, User>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;

    let user = match user_opt {
        Some(u) => u,
        None => {
            return Err(DbError::Invariant(format!(
                "user {id} introuvable après UPDATE réussi"
            )));
        }
    };

    Ok(user)
}
