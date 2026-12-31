//! Configuration du pool de connexions MariaDB via SQLx.

use std::time::Duration;

use sqlx::mysql::{MySqlConnectOptions, MySqlPool, MySqlPoolOptions};
use sqlx::pool::PoolConnection;
use sqlx::{Executor, MySql};

use crate::errors::{DbError, map_db_error};

/// La collation des sessions de Kesh, celle de ses tables.
const COLLATION_DE_SESSION: &str = "utf8mb4_unicode_ci";

/// Les options de connexion de Kesh, lues dans `database_url`.
///
/// Pose la collation de session `utf8mb4_unicode_ci`, que sqlx 0.8 posait de
/// lui-même (`SET NAMES utf8mb4 COLLATE utf8mb4_unicode_ci`). Depuis la 0.9, il
/// n'envoie plus que `SET NAMES 'utf8mb4'` et laisse la collation au serveur :
/// elle dépendrait alors de la version de MariaDB et de son réglage (#1385).
/// Une URL qui nomme sa collation garde son choix. Celle qui nomme un autre jeu
/// de caractères sans collation prend celle du serveur pour ce jeu (la 0.8
/// posait `utf8_unicode_ci` pour `utf8`).
pub fn options_de_connexion(database_url: &str) -> Result<MySqlConnectOptions, sqlx::Error> {
    let options: MySqlConnectOptions = database_url.parse()?;
    if options.get_collation().is_none() && options.get_charset() == "utf8mb4" {
        return Ok(options.collation(COLLATION_DE_SESSION));
    }
    Ok(options)
}

/// Crée un pool SQLx connecté à MariaDB.
///
/// Chaque nouvelle connexion applique automatiquement :
/// - `sql_mode = 'STRICT_ALL_TABLES,NO_ZERO_DATE,NO_ZERO_IN_DATE,NO_ENGINE_SUBSTITUTION'`
///   pour rejeter les troncations silencieuses et les dates invalides
/// - `time_zone = '+00:00'` pour garantir la cohérence UTC avec `NaiveDateTime`
///
/// L'isolation reste celle par défaut de MariaDB (`REPEATABLE READ`), qui est
/// appropriée pour les transactions d'optimistic locking utilisées dans ce crate.
/// Passer à `READ COMMITTED` pourrait être envisagé ultérieurement si le volume
/// de lectures concurrentes pose problème, mais introduirait des phantoms dans
/// les lectures adjacentes aux updates.
///
/// # Arguments
///
/// - `database_url` : URL de connexion (`mysql://user:pass@host:port/db`)
/// - `max_connections` : taille maximale du pool (recommandé : 5 pour le MVP)
/// - `connect_timeout` : timeout d'acquisition d'une connexion (recommandé : 10 secondes)
///
/// La session de chaque connexion est remise à zéro à son retour au pool
/// ([`avec_remise_a_zero_de_session`], #842, #540).
pub async fn create_pool(
    database_url: &str,
    max_connections: u32,
    connect_timeout: Duration,
) -> Result<MySqlPool, DbError> {
    let options = options_de_connexion(database_url).map_err(map_db_error)?;
    avec_remise_a_zero_de_session(MySqlPoolOptions::new())
        .max_connections(max_connections)
        .acquire_timeout(connect_timeout)
        .after_connect(|conn, _meta| {
            Box::pin(async move {
                conn.execute(
                    "SET SESSION sql_mode = 'STRICT_ALL_TABLES,NO_ZERO_DATE,NO_ZERO_IN_DATE,NO_ENGINE_SUBSTITUTION', \
                         time_zone = '+00:00'",
                )
                .await?;
                Ok(())
            })
        })
        .connect_with(options)
        .await
        .map_err(map_db_error)
}

/// Pose sur les options d'un pool un crochet `after_release` qui **remet à zéro
/// l'état de session** de chaque connexion à son retour au pool (0.17.4, #842,
/// #540) : `RELEASE_ALL_LOCKS()` rend tout verrou nommé (`GET_LOCK`) encore
/// tenu, et `SET SESSION foreign_key_checks = 1` rétablit le contrôle des clés
/// étrangères.
///
/// **Pourquoi** : un verrou `GET_LOCK` et `FOREIGN_KEY_CHECKS` sont **de
/// session** ; ils survivent au `ROLLBACK` d'une transaction abandonnée, et le
/// pool garde la session — la « fin de session » qui les libérerait n'arrive
/// pas. Une requête interrompue (client déconnecté : Axum abandonne la future
/// du gestionnaire) pendant qu'elle tenait le verrou d'un compte bancaire
/// (`kesh_reconciliation::mutex`, toutes ses fonctions) laissait ce compte bloqué
/// jusqu'à ce que la connexion soit fermée (jusqu'à une demi-heure, la durée de
/// vie maximale) ; une restauration interrompue rendait sa connexion avec
/// `FOREIGN_KEY_CHECKS = 0`.
///
/// **Ce que fait le crochet, dans l'ordre** (protocole texte, sous une seule
/// borne) :
///
/// 1. `ROLLBACK` (#1666) — annule une transaction que le serveur tient ouverte
///    **à l'insu de sqlx**. Un `BEGIN` abandonné entre son envoi et la lecture
///    de sa réponse (sqlx-mysql 0.9.1, `transaction.rs` : la profondeur de
///    transaction n'est augmentée qu'après `conn.execute("BEGIN").await?`)
///    laisse cette profondeur à 0. Le `Transaction`, construit avant le
///    `BEGIN` depuis la 0.9, est bien lâché, mais son annulation ne fait rien
///    à profondeur 0 (`start_rollback`) : aucun `ROLLBACK` n'est mis en file,
///    et la connexion revenait au pool en transaction. L'emprunteur
///    suivant qui écrivait hors transaction (`execute(&pool)`) écrivait dans
///    celle-ci : rien de visible des autres connexions, puis tout perdu à la
///    fermeture de la connexion (ou validé par le `BEGIN` suivant, qui valide
///    implicitement). Aucune transaction voulue n'est ouverte à la
///    restitution : une `Transaction` possède ou emprunte la connexion, elle
///    est donc lâchée avant elle, et son `Drop` a déjà mis son `ROLLBACK` en
///    file ; aucun code de production n'ouvre de transaction en SQL brut
///    ([`begin_avec_niveau`]). Sans transaction ouverte, `ROLLBACK` n'annule
///    rien, mais il consomme le niveau d'isolation qu'un `SET TRANSACTION`
///    sans `SESSION` aurait posé pour la transaction suivante (constaté sur
///    MariaDB 10.11, voir [`begin_read_committed`]) : sur ce pool, un tel
///    niveau ne survit pas à la restitution. Il vient en tête parce qu'il est
///    ce qui protège les données.
///
///    ⛔ Ne jamais ouvrir un `begin()` imbriqué (un `SAVEPOINT`) : s'il échoue,
///    sqlx 0.9.1 annule la transaction **extérieure**, dont le `commit` rend
///    ensuite `Ok` sans rien envoyer (sqlx-core, `transaction.rs`, `begin`).
/// 2. `DO RELEASE_ALL_LOCKS()` — les verrous nommés sont de session, le
///    `ROLLBACK` ne les rend pas.
/// 3. `SET SESSION foreign_key_checks = 1`.
///
/// Le crochet rend `Ok(true)` (la connexion reste au pool). Une erreur le fait
/// échouer : sqlx ferme alors la connexion (`close_hard`), et la fin de session
/// libère tout. La connexion n'est **pas** fermée à chaque restitution, à la
/// différence du pool du MCP ([`pool_lecture_seule`]) : le pool de l'API
/// rouvrirait une connexion par requête. Coût : trois instructions par
/// restitution. Le `ROLLBACK` à vide coûte comme un `DO 1` (mesuré au client
/// `mariadb` sur la base de dev : 20 000 `ROLLBACK` en 0,24 s, 20 000 `DO 1`
/// en 0,22 s, soit une douzaine de microsecondes chacun), plus un
/// aller-retour avec le serveur. `RELEASE_ALL_LOCKS` existe depuis MariaDB
/// 10.5.
///
/// **Le crochet est borné à [`DELAI_REMISE_A_ZERO`]** (#1666). sqlx ne borne
/// pas `after_release`, et la connexion n'est ni rendue ni fermée tant qu'il
/// n'a pas fini. Or une requête abandonnée **pendant la préparation de son
/// instruction** (sqlx-mysql 0.9.1, `prepare_statement` : `COM_STMT_PREPARE`
/// envoyé, réponse pas encore lue en entier) laisse cette réponse dans le
/// flux sans que sqlx le sache : la première instruction du crochet la prend
/// pour la sienne, puis attend une suite qui ne vient jamais. Sans la borne,
/// chaque abandon de ce genre retirait pour de bon une connexion au pool de
/// cinq ; c'est un mécanisme qui mène à des « pool timed out » en cascade
/// (qu'il soit celui des cascades relevées n'est pas prouvé par rejeu). Passé
/// le délai, le crochet rend une erreur : sqlx ferme la connexion, que le pool
/// remplace, et journalise un avertissement dont le message est, mot pour mot
/// (sqlx-core 0.9.1, `pool/connection.rs`, `return_to_pool`),
/// ``error from `after_release` `` — accents graves compris — suivi du champ
/// `error`, qui porte le texte de Kesh « remise à zéro de la session non
/// terminée dans le délai : connexion fermée ». Pour le trouver :
/// ``grep -F 'error from `after_release`' <journal>``, ou
/// `grep -F 'remise à zéro de la session'`. Le même délai ferme aussi la
/// connexion d'une requête abandonnée dont l'instruction court encore sur le
/// serveur plus longtemps que lui (le crochet commence par en attendre la
/// fin).
///
/// **Angle mort assumé** : un `Executor::prepare` (ou `prepare_with`,
/// `describe`) abandonné. Hors d'une requête, sqlx ne compte pas la réponse
/// attendue : sur une instruction sans paramètre ni colonne, chaque
/// instruction du crochet lirait la réponse de la précédente, et la connexion
/// reviendrait au pool décalée d'une réponse. Aucun code de production ne
/// les appelle (`grep -rnE "\.prepare(_with)?\(|\.describe\(" crates/*/src`
/// ne rend rien) : ⛔ ne jamais les appeler sur une connexion de ce pool.
pub fn avec_remise_a_zero_de_session(options: MySqlPoolOptions) -> MySqlPoolOptions {
    options.after_release(|conn, _meta| {
        Box::pin(async move {
            let remise = async {
                conn.execute("ROLLBACK").await?;
                conn.execute("DO RELEASE_ALL_LOCKS()").await?;
                conn.execute("SET SESSION foreign_key_checks = 1").await?;
                Ok(true)
            };
            match tokio::time::timeout(DELAI_REMISE_A_ZERO, remise).await {
                Ok(resultat) => resultat,
                Err(_) => Err(sqlx::Error::Io(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "remise à zéro de la session non terminée dans le délai : connexion fermée",
                ))),
            }
        })
    })
}

/// Durée maximale du crochet de restitution
/// ([`avec_remise_a_zero_de_session`]) ; au-delà, la connexion est fermée au
/// lieu d'être rendue. Ses trois instructions ne prennent aucun verrou : sur
/// une connexion saine et hors transaction, elles répondent en moins d'une
/// milliseconde.
///
/// Le délai couvre aussi ce que le crochet attend **avant** ses propres
/// instructions : la fin de l'instruction d'une requête abandonnée, et le
/// `ROLLBACK` que `Transaction::drop` met en file sur tout chemin d'erreur,
/// abandon ou non. L'annulation d'une grosse transaction (un import, une
/// saisie par lot) qui dépasse le délai ferme donc la connexion, avec le même
/// avertissement au journal, **sans perte** : le `ROLLBACK` est déjà parti,
/// et la fin de session annule de toute façon.
pub const DELAI_REMISE_A_ZERO: Duration = Duration::from_secs(5);

/// Le pool **en lecture seule** des outils du serveur MCP — Story 32-6a
/// (AC-a25, C-32-6-9, C-32-6-35 ; Q11, tranchée le 2026-10-24).
///
/// Copié de `depuis` (mêmes options de connexion, même délai d'acquisition) ;
/// **aucun autre réglage de session** que ces deux-là, le pool de production
/// n'en ayant pas (#669) : l'API et le MCP lisent la même chose.
///
/// - `after_connect` : `SET SESSION TRANSACTION READ ONLY` — MariaDB refuse
///   alors toute écriture et tout `SELECT … FOR UPDATE` (erreur 1792) ;
/// - `after_connect` encore : `SET SESSION max_statement_time = <delai_instruction>`
///   (secondes, au millième) — **MariaDB interrompt lui-même** toute instruction
///   qui dépasse ce délai (erreur 1969), compté **depuis le début de
///   l'instruction** côté serveur (revue P1 de la 32-6a, E1 = B2 ; test (g)).
///   ⚠️ Cette borne **ne suffit pas** à borner la charge : une instruction dont
///   la connexion est fermée en vol continue côté serveur jusqu'à
///   `delai_instruction` après **son** début — non après l'abandon —, alors que
///   le permis du pool est déjà rendu (revue P2, H1). Le répartiteur du MCP
///   l'évite par construction : l'outil s'exécute dans une tâche qui garde ses
///   connexions jusqu'à la fin de l'instruction (C-32-6-56) ;
/// - `after_release` rend **toujours** `Ok(false)` : **chaque connexion est
///   fermée à sa restitution** (`sqlx-core` 0.9.1, `pool/connection.rs`), si
///   bien que chaque emprunt part d'une connexion neuve, passée par
///   `after_connect`. Aucun état de session ne survit d'un emprunt à l'autre,
///   quelle que soit l'instruction qui l'aurait défait — la forme sans
///   `SESSION`, qui ne vaut que pour la transaction suivante et que `@@session`
///   ne montre pas, comprise. Coût : une connexion par emprunt.
///
/// ⚠️ **Ce que cette fabrique ne ferme pas** : une forme qui défait le mode de
/// session **dans** un emprunt, suivie d'une écriture dans le même emprunt. La
/// garde lexicale `lecture_seule_jamais_defaite`
/// (`kesh-api/tests/mcp_gardes_lexicales.rs`) lit le texte du dépôt ; un SQL
/// composé à l'exécution lui échappe.
///
/// ⚠️ `connect_lazy_with` lance les tâches d'entretien du pool : l'appel exige
/// un runtime Tokio.
///
/// # Panics
///
/// Si `delai_instruction` est nul : `max_statement_time = 0` voudrait dire
/// « aucune limite ».
pub fn pool_lecture_seule(
    depuis: &MySqlPool,
    max_connections: u32,
    delai_instruction: Duration,
) -> MySqlPool {
    let millis = delai_instruction.as_millis();
    assert!(millis > 0, "pool_lecture_seule : délai d'instruction nul");
    let borne = format!(
        "SET SESSION max_statement_time = {}.{:03}",
        millis / 1000,
        millis % 1000
    );
    MySqlPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(depuis.options().get_acquire_timeout())
        .after_connect(move |conn, _meta| {
            let borne = borne.clone();
            Box::pin(async move {
                conn.execute("SET SESSION TRANSACTION READ ONLY").await?;
                conn.execute(sqlx::AssertSqlSafe(borne)).await?;
                Ok(())
            })
        })
        .after_release(|_conn, _meta| Box::pin(async move { Ok(false) }))
        .connect_lazy_with((*depuis.connect_options()).clone())
}

/// Niveau d'isolation de la seule transaction suivante (protocole texte) —
/// [`begin_read_committed`].
const SET_READ_COMMITTED: &str = "SET TRANSACTION ISOLATION LEVEL READ COMMITTED";

/// Ouvre une transaction `READ COMMITTED` sur une connexion du pool — Story
/// 82-3a, revue de code P1 (M-2).
///
/// **Pour quoi** : une transaction qui enchaîne plusieurs modifications
/// indépendantes (un lot, un élément après l'autre) et dont chaque élément doit
/// juger l'état **validé courant**, comme le ferait la même modification seule.
/// Sous le `REPEATABLE READ` par défaut, la **première** lecture non
/// verrouillante fige la vue de toute la transaction : un élément traité plus
/// tard lit, hors de ses lectures verrouillantes, l'état d'avant le lot — p. ex.
/// la normalisation de `postable` de
/// [`crate::repositories::accounts::update_in_tx`], qui compte les sous-comptes
/// actifs sans verrou, ne voyait pas un sous-compte créé pendant le lot et
/// rendait imputable un compte de regroupement. Sous `READ COMMITTED`, chaque
/// lecture non verrouillante voit le dernier état validé : chaque élément
/// retrouve la garantie de la modification seule.
///
/// ⚠️ `READ COMMITTED` ne prend pas de verrous d'intervalle : une garde qui
/// compterait sur eux (unicité vérifiée par une lecture verrouillante d'une
/// ligne absente) n'est plus protégée. À n'employer que pour des
/// modifications qui n'en dépendent pas. Avec la journalisation binaire, le
/// format doit être `ROW` ou `MIXED` (`ROW` est celui du manuel
/// d'administration) : en `STATEMENT`, MariaDB refuse les écritures d'une
/// transaction `READ COMMITTED`.
///
/// `SET TRANSACTION` **sans** `SESSION` ne vaut que pour la transaction
/// suivante. **La connexion est fermée à sa restitution, jamais rendue au
/// pool** (revue de code P2, L-1) : entre le `SET` et le `BEGIN` — échec du
/// `BEGIN`, ou annulation de la future (Axum l'abandonne quand le client se
/// déconnecte) —, le niveau « pour la prochaine transaction » resterait posé,
/// et la transaction suivante de la connexion, sur n'importe quelle route,
/// s'ouvrirait en `READ COMMITTED`. Deux des instructions du crochet de
/// restitution ([`avec_remise_a_zero_de_session`]) ne le consomment pas
/// (constaté sur MariaDB 10.11 : niveau posé, puis `DO RELEASE_ALL_LOCKS()` et
/// `SET SESSION foreign_key_checks = 1`, la transaction suivante lit encore en
/// `READ COMMITTED`). Le `ROLLBACK` que le crochet porte en tête depuis #1666
/// le consomme, lui (constaté au client `mariadb` sur 10.11 : niveau posé,
/// `ROLLBACK`, la transaction suivante lit en `REPEATABLE READ`) ; la
/// fermeture reste, parce qu'elle ne dépend d'aucun crochet (un pool de test
/// n'en a pas). Coût : une connexion rouverte par appel, sur une route rare
/// (le lot des codes TVA par défaut).
pub async fn begin_read_committed(
    pool: &MySqlPool,
) -> Result<sqlx::Transaction<'static, MySql>, DbError> {
    let mut conn = pool.acquire().await.map_err(map_db_error)?;
    conn.close_on_drop();
    begin_avec_niveau(conn, SET_READ_COMMITTED, None).await
}

/// Pose le niveau d'isolation de la **seule transaction suivante**
/// (`set_niveau`, un `SET TRANSACTION …` sans `SESSION`) sur `conn`, puis y
/// ouvre la transaction (`debut`, ou le `BEGIN` de sqlx) — la séquence commune
/// à [`begin_read_committed`] et à [`crate::snapshot::ReadSnapshot`] (revue de
/// code P2, L-2).
///
/// Le `SET` part en protocole texte (`&str` passé à `Executor::execute`), comme
/// le `BEGIN` de sqlx, non en requête préparée. Échec du `SET` : la connexion
/// est marquée pour fermeture, elle ne revient pas au pool dans un état
/// incertain. Échec du `BEGIN` (connexion déjà cédée à sqlx) ou annulation
/// entre les deux : la connexion revient au pool avec le niveau posé pour la
/// transaction suivante. Sur un pool qui porte le crochet de restitution
/// ([`avec_remise_a_zero_de_session`], le pool de l'API), le `ROLLBACK` en
/// tête du crochet le consomme ; sur un pool sans crochet (tests), il reste
/// posé. À l'appelant de marquer la connexion pour fermeture s'il ne veut
/// dépendre d'aucun crochet ([`begin_read_committed`] le fait ; l'instantané
/// s'en passe, son niveau étant celui de session par défaut, C-28-3-19,
/// C-28-3-30). ⛔ Jamais un `START TRANSACTION` brut par `execute` :
/// sqlx ne saurait pas la connexion en transaction et la rendrait au pool
/// ouverte. Dépendance à `sqlx::Transaction::begin` (`#[doc(hidden)]`)
/// documentée dans [`crate::snapshot`].
pub(crate) async fn begin_avec_niveau(
    mut conn: PoolConnection<MySql>,
    set_niveau: &'static str,
    debut: Option<&'static str>,
) -> Result<sqlx::Transaction<'static, MySql>, DbError> {
    if let Err(e) = (&mut *conn).execute(set_niveau).await {
        conn.close_on_drop();
        return Err(map_db_error(e));
    }
    sqlx::Transaction::begin(conn, debut.map(sqlx::SqlSafeStr::into_sql_str))
        .await
        .map_err(map_db_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #1385 : la collation de session ne dépend pas du serveur, et l'URL garde
    /// le dernier mot.
    #[test]
    fn options_de_connexion_posent_la_collation_sauf_choix_de_l_url() {
        let collation = |suffixe: &str| {
            options_de_connexion(&format!("mysql://k:s@localhost/kesh{suffixe}"))
                .expect("URL valide")
                .get_collation()
                .map(str::to_owned)
        };
        assert_eq!(collation("").as_deref(), Some("utf8mb4_unicode_ci"));
        assert_eq!(
            collation("?collation=utf8mb4_bin").as_deref(),
            Some("utf8mb4_bin")
        );
        assert_eq!(collation("?charset=latin1"), None);
        assert!(options_de_connexion("pas une URL").is_err());
    }

    /// #1385 : la même session que sous sqlx 0.8 — jeu de caractères, collation,
    /// fuseau, `PIPES_AS_CONCAT` posé par sqlx.
    ///
    /// L'URL est prise **sans** ses paramètres : celle des tests nomme déjà la
    /// collation, et le test ne prouverait plus que Kesh la pose.
    #[sqlx::test(migrations = "./test-schema")]
    async fn la_session_est_celle_de_sqlx_0_8(pool: MySqlPool) {
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
        let nue = url.split('?').next().expect("URL");
        let sans = nue.parse::<MySqlConnectOptions>().expect("URL lisible");
        assert_eq!(sans.get_collation(), None, "montage : URL sans collation");
        let options = options_de_connexion(nue)
            .expect("options")
            .database(pool.connect_options().get_database().expect("base du test"));
        let p = MySqlPoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .expect("connexion");
        let (client, resultats, connexion, fuseau, pipes): (String, String, String, String, bool) =
            sqlx::query_as(
                "SELECT @@character_set_client, @@character_set_results, @@collation_connection, \
                 @@time_zone, FIND_IN_SET('PIPES_AS_CONCAT', @@sql_mode) > 0",
            )
            .fetch_one(&p)
            .await
            .expect("variables de session");
        assert_eq!(
            (
                client.as_str(),
                resultats.as_str(),
                connexion.as_str(),
                fuseau.as_str(),
                pipes
            ),
            ("utf8mb4", "utf8mb4", "utf8mb4_unicode_ci", "+00:00", true)
        );
        p.close().await;
    }

    /// `CONNECTION_ID()` (`BIGINT UNSIGNED`, d'où le `CAST`).
    async fn id_de_connexion(conn: &mut sqlx::MySqlConnection) -> i64 {
        sqlx::query_scalar("SELECT CAST(CONNECTION_ID() AS SIGNED)")
            .fetch_one(conn)
            .await
            .expect("CONNECTION_ID()")
    }

    /// Revue de code P2, L-1 : la connexion d'une transaction `READ COMMITTED`
    /// n'est jamais rendue au pool — validée ou abandonnée, la connexion
    /// réacquise sur un pool d'une seule connexion est une autre. Sans la
    /// fermeture, elle revenait au pool et, sur une annulation entre le `SET`
    /// et le `BEGIN`, y portait le niveau pour la transaction suivante.
    #[sqlx::test(migrations = "./test-schema")]
    async fn read_committed_ne_rend_jamais_sa_connexion(pool: MySqlPool) {
        let p1 = MySqlPoolOptions::new()
            .max_connections(1)
            .connect_with((*pool.connect_options()).clone())
            .await
            .expect("pool d'une connexion");
        for valider in [true, false] {
            let mut tx = begin_read_committed(&p1).await.expect("transaction");
            let id_tx = id_de_connexion(&mut tx).await;
            if valider {
                tx.commit().await.expect("commit");
            } else {
                drop(tx);
            }
            let mut conn = p1.acquire().await.expect("réacquisition");
            assert_ne!(
                id_de_connexion(&mut conn).await,
                id_tx,
                "⛔ la connexion READ COMMITTED est revenue au pool (validée = {valider})"
            );
        }
        p1.close().await;
    }
}
