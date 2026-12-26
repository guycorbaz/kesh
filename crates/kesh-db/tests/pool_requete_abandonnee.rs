//! #1666 — une requête **abandonnée pendant la préparation de son
//! instruction** ne doit pas faire perdre sa connexion au pool.
//!
//! Le mécanisme (sqlx-mysql 0.8.6, `connection/executor.rs`) : une requête à
//! paramètres envoie `COM_STMT_PREPARE` la première fois qu'une connexion la
//! voit, puis lit la réponse (`prepare_statement`). Si la future est lâchée
//! entre l'envoi et la fin de cette lecture — Axum lâche la future du
//! gestionnaire quand le client se déconnecte —, la réponse reste dans le
//! flux, et sqlx ne sait pas qu'elle y est. À la restitution, la première
//! instruction du crochet `after_release` prend ces paquets pour sa propre
//! réponse, puis attend une suite qui ne viendra jamais : la tâche de
//! restitution ne finit pas, la connexion n'est ni rendue ni fermée, et le
//! pool compte une connexion de moins jusqu'à l'arrêt du serveur. Sans
//! crochet (témoin), le `ping` de sqlx échoue sur ces paquets et la connexion
//! est fermée puis remplacée.
//!
//! Second mécanisme, même montage : un `BEGIN` abandonné entre son envoi et
//! la lecture de sa réponse laisse une transaction ouverte sur le serveur à
//! l'insu de sqlx ; le crochet l'annule (`ROLLBACK` en tête).
//!
//! Le montage gèle la réponse du serveur par un relais TCP, pour abandonner la
//! requête à coup sûr dans cette fenêtre. La requête n'est lâchée qu'une fois
//! que le relais a vu partir ses octets vers le serveur
//! ([`abandonner_une_fois_envoyee`]) : l'abandon ne dépend d'aucun délai fixe,
//! et une machine chargée ne le fait pas tomber avant l'envoi.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use kesh_db::pool::{DELAI_REMISE_A_ZERO, avec_remise_a_zero_de_session};
use sqlx::MySqlPool;
use sqlx::mysql::MySqlPoolOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Le relais d'un test : `gel` retient les octets du serveur ; `envoyes`
/// compte ceux que le client a transmis au serveur.
#[derive(Clone, Default)]
struct Relais {
    gel: Arc<AtomicBool>,
    envoyes: Arc<AtomicUsize>,
}

/// Relais TCP vers le serveur de `pool` : tant que `relais.gel` est vrai, les
/// octets du serveur ne sont pas remis au client ; ceux du client passent
/// toujours, comptés dans `relais.envoyes`. Rend le port d'écoute.
async fn relais_gelable(pool: &MySqlPool, relais: Relais) -> u16 {
    let options = pool.connect_options();
    let cible = format!("{}:{}", options.get_host(), options.get_port());
    let ecoute = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
    let port = ecoute.local_addr().expect("adresse").port();
    tokio::spawn(async move {
        while let Ok((client, _)) = ecoute.accept().await {
            let serveur = TcpStream::connect(&cible).await.expect("serveur");
            let (mut lecture_client, mut ecriture_client) = client.into_split();
            let (mut lecture_serveur, mut ecriture_serveur) = serveur.into_split();
            let envoyes = relais.envoyes.clone();
            tokio::spawn(async move {
                let mut tampon = [0u8; 16384];
                while let Ok(n) = lecture_client.read(&mut tampon).await {
                    if n == 0 || ecriture_serveur.write_all(&tampon[..n]).await.is_err() {
                        break;
                    }
                    envoyes.fetch_add(n, Ordering::SeqCst);
                }
            });
            let gel = relais.gel.clone();
            tokio::spawn(async move {
                let mut tampon = [0u8; 16384];
                while let Ok(n) = lecture_serveur.read(&mut tampon).await {
                    if n == 0 {
                        break;
                    }
                    while gel.load(Ordering::SeqCst) {
                        tokio::time::sleep(Duration::from_millis(2)).await;
                    }
                    if ecriture_client.write_all(&tampon[..n]).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    port
}

/// Pool `options` vers le serveur de `pool`, à travers `relais`.
async fn pool_par_le_relais(
    pool: &MySqlPool,
    relais: Relais,
    options: MySqlPoolOptions,
) -> MySqlPool {
    let port = relais_gelable(pool, relais).await;
    options
        .connect_with(
            (*pool.connect_options())
                .clone()
                .host("127.0.0.1")
                .port(port),
        )
        .await
        .expect("pool à travers le relais")
}

/// Pilote `requete`, la réponse du serveur étant gelée, jusqu'à ce que le
/// relais ait transmis au serveur de nouveaux octets — la commande est partie
/// —, puis la lâche. Attend un état observable plutôt qu'un délai fixe : une
/// machine chargée retarde l'abandon sans le faire tomber avant l'envoi.
/// L'envoi est attendu au plus 5 s ; au-delà, ou si la requête aboutit malgré
/// le gel, c'est le montage qui est en cause, et le message le dit.
async fn abandonner_une_fois_envoyee(requete: impl Future, relais: &Relais, quoi: &str) {
    let avant = relais.envoyes.load(Ordering::SeqCst);
    let envoi = async {
        while relais.envoyes.load(Ordering::SeqCst) == avant {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    tokio::pin!(requete);
    tokio::select! {
        _ = &mut requete => panic!("montage : {quoi} devait attendre la réponse gelée"),
        envoye = tokio::time::timeout(Duration::from_secs(5), envoi) => envoye.unwrap_or_else(|_| {
            panic!("montage : {quoi} n'a rien envoyé au serveur en 5 s (machine saturée ?)")
        }),
    }
}

async fn id_de_connexion(conn: &mut sqlx::MySqlConnection) -> u64 {
    sqlx::query_scalar("SELECT CONNECTION_ID()")
        .fetch_one(conn)
        .await
        .expect("CONNECTION_ID()")
}

/// `true` si la session `id` existe encore sur le serveur.
async fn session_ouverte(observateur: &MySqlPool, id: u64) -> bool {
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM information_schema.processlist WHERE ID = ?")
            .bind(id)
            .fetch_one(observateur)
            .await
            .expect("processlist");
    n > 0
}

/// Sur un pool d'une connexion passant par le relais : abandonne une requête
/// pendant la préparation de son instruction, rend la connexion, puis attend
/// au plus `attente` de pouvoir en reprendre une. Rend l'identifiant de la
/// session abandonnée et, si le pool a de nouveau servi, celui de la session
/// reprise.
async fn abandon_pendant_la_preparation(
    pool: &MySqlPool,
    avec_crochet: bool,
    attente: Duration,
) -> (u64, Option<u64>) {
    let relais = Relais::default();
    let options = MySqlPoolOptions::new().max_connections(1);
    let options = if avec_crochet {
        avec_remise_a_zero_de_session(options)
    } else {
        options
    };
    let p1 = pool_par_le_relais(pool, relais.clone(), options).await;

    let mut conn = p1.acquire().await.expect("acquisition");
    let abandonnee = id_de_connexion(&mut conn).await;
    relais.gel.store(true, Ordering::SeqCst);
    // Jamais vue de cette connexion : `COM_STMT_PREPARE` part, sa réponse est
    // gelée, la future est lâchée.
    abandonner_une_fois_envoyee(
        sqlx::query("SELECT ? AS a, 2 AS b, 3 AS c, 4 AS d")
            .bind(1i64)
            .fetch_all(&mut *conn),
        &relais,
        "la requête",
    )
    .await;
    drop(conn);
    tokio::time::sleep(Duration::from_millis(50)).await;
    relais.gel.store(false, Ordering::SeqCst);

    let reprise = match tokio::time::timeout(attente, p1.acquire()).await {
        Ok(Ok(mut conn)) => Some(id_de_connexion(&mut conn).await),
        Ok(Err(e)) => panic!("acquisition : {e}"),
        Err(_) => None,
    };
    (abandonnee, reprise)
}

/// Avec le crochet du pool de l'API : la connexion désynchronisée est fermée
/// et le pool en rouvre une. Avant le correctif, la restitution ne finissait
/// jamais : le pool d'une connexion ne servait plus personne, et la session
/// restait ouverte sur le serveur, en `Sleep`.
#[sqlx::test(migrations = "./test-schema")]
async fn requete_abandonnee_pendant_sa_preparation_la_connexion_est_remplacee(pool: MySqlPool) {
    let (abandonnee, reprise) =
        abandon_pendant_la_preparation(&pool, true, DELAI_REMISE_A_ZERO + Duration::from_secs(3))
            .await;
    let reprise = reprise.expect(
        "⛔ fuite : la connexion d'une requête abandonnée pendant sa préparation n'est ni \
         rendue ni fermée, le pool ne sert plus",
    );
    assert_ne!(
        reprise, abandonnee,
        "une connexion au flux désynchronisé ne revient pas au pool"
    );
    // Le relais et le serveur ferment la session pendant que le pool rouvre
    // déjà une connexion : on lui laisse le temps de disparaître.
    let fermee = tokio::time::timeout(Duration::from_secs(5), async {
        while session_ouverte(&pool, abandonnee).await {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .is_ok();
    assert!(fermee, "la session abandonnée est fermée sur le serveur");
}

/// Un `BEGIN` abandonné entre son envoi et la lecture de sa réponse
/// (sqlx-mysql 0.8.6, `transaction.rs` : `transaction_depth` n'est augmenté
/// qu'**après** `conn.execute("BEGIN").await?`) : aucun `Transaction` n'existe,
/// sqlx ne met donc aucun `ROLLBACK` en file, alors que le serveur a ouvert la
/// transaction. La connexion ne doit pas revenir au pool avec cette
/// transaction : une écriture faite ensuite hors transaction y entrerait,
/// invisible des autres connexions, et serait perdue à la fermeture de la
/// connexion.
///
/// Rend ce que l'on constate ensuite : si la connexion réempruntée est la
/// même (`CONNECTION_ID()` avant et après), `@@in_transaction` au ré-emprunt,
/// puis le nombre de lignes qu'une **autre** connexion voit d'une écriture faite
/// hors transaction sur le pool, avant et après la fermeture de celui-ci.
///
/// `test_before_acquire(false)` : le `ping` d'acquisition serait gelé lui
/// aussi, et l'abandon tomberait sur lui au lieu du `BEGIN`. Pour la même
/// raison, le gel n'est posé qu'une fois la connexion revenue au pool
/// (restitution finie).
async fn begin_abandonne(pool: &MySqlPool, avec_crochet: bool) -> (bool, i64, i64, i64) {
    sqlx::query("CREATE TABLE sonde_1666 (v INT NOT NULL) ENGINE=InnoDB")
        .execute(pool)
        .await
        .expect("table de sonde");
    let relais = Relais::default();
    let options = MySqlPoolOptions::new()
        .max_connections(1)
        .test_before_acquire(false);
    let options = if avec_crochet {
        avec_remise_a_zero_de_session(options)
    } else {
        options
    };
    let p1 = pool_par_le_relais(pool, relais.clone(), options).await;
    let mut conn = p1.acquire().await.expect("acquisition");
    let avant = id_de_connexion(&mut conn).await;
    drop(conn);
    tokio::time::timeout(Duration::from_secs(5), async {
        while p1.num_idle() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("montage : la connexion devait revenir au pool");

    relais.gel.store(true, Ordering::SeqCst);
    abandonner_une_fois_envoyee(p1.begin(), &relais, "le BEGIN").await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    relais.gel.store(false, Ordering::SeqCst);

    let mut conn = tokio::time::timeout(DELAI_REMISE_A_ZERO + Duration::from_secs(3), p1.acquire())
        .await
        .expect("le pool sert de nouveau")
        .expect("acquisition");
    let meme_connexion = id_de_connexion(&mut conn).await == avant;
    let en_transaction: i64 = sqlx::query_scalar("SELECT CAST(@@in_transaction AS SIGNED)")
        .fetch_one(&mut *conn)
        .await
        .expect("@@in_transaction");
    drop(conn);

    // Une écriture hors transaction, comme en font les routes (`execute(&pool)`).
    sqlx::query("INSERT INTO sonde_1666 (v) VALUES (1)")
        .execute(&p1)
        .await
        .expect("écriture hors transaction");
    // Lue d'une autre connexion, une fois la connexion de l'écriture rendue.
    drop(p1.acquire().await.expect("restitution terminée"));
    let visibles: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sonde_1666")
        .fetch_one(pool)
        .await
        .expect("lecture de la sonde");
    p1.close().await;
    let apres_fermeture: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sonde_1666")
        .fetch_one(pool)
        .await
        .expect("lecture de la sonde");
    (meme_connexion, en_transaction, visibles, apres_fermeture)
}

/// Avec le crochet du pool de l'API : la connexion d'un `BEGIN` abandonné ne
/// revient pas au pool en transaction, et l'écriture suivante est validée.
#[sqlx::test(migrations = "./test-schema")]
async fn begin_abandonne_la_connexion_ne_revient_pas_en_transaction(pool: MySqlPool) {
    assert_eq!(
        begin_abandonne(&pool, true).await,
        (true, 0, 1, 1),
        "⛔ (même connexion, @@in_transaction au ré-emprunt, lignes vues d'une autre connexion, lignes après \
         fermeture du pool) : la connexion d'un BEGIN abandonné est revenue au pool avec sa \
         transaction ouverte, et l'écriture suivante, annoncée réussie, est perdue"
    );
}

/// Témoin du montage — sans crochet, la transaction du `BEGIN` abandonné reste
/// ouverte (le `ping` de restitution de sqlx ne la voit pas) : l'abandon tombe
/// donc bien entre l'envoi du `BEGIN` et la lecture de sa réponse. Si ce test
/// rougit après une montée de sqlx, c'est que sqlx traite désormais le cas :
/// relire `sqlx-mysql`, `transaction.rs`.
#[sqlx::test(migrations = "./test-schema")]
async fn temoin_sans_crochet_le_begin_abandonne_reste_ouvert(pool: MySqlPool) {
    assert_eq!(
        begin_abandonne(&pool, false).await,
        (true, 1, 0, 0),
        "(même connexion, @@in_transaction au ré-emprunt, lignes vues d'une autre connexion, lignes après \
         fermeture du pool)"
    );
}

/// Témoin — sans crochet, sqlx ferme de lui-même la connexion (son `ping` de
/// restitution échoue) et le pool en rouvre une aussitôt. Si ce test rougit
/// après une montée de sqlx, relire la restitution (`pool/connection.rs`,
/// `return_to_pool`).
#[sqlx::test(migrations = "./test-schema")]
async fn temoin_sans_crochet_sqlx_remplace_la_connexion(pool: MySqlPool) {
    // Au calme, sqlx rouvre la connexion en 0,2 à 1,1 s ; sous charge de la machine,
    // deux secondes n'y suffisaient pas (deux rouges au gate). La durée ne fait pas
    // partie de ce que le témoin prouve : il dit seulement que le pool ressert.
    let (abandonnee, reprise) =
        abandon_pendant_la_preparation(&pool, false, Duration::from_secs(15)).await;
    assert_ne!(
        reprise.expect("sans crochet, le pool sert de nouveau"),
        abandonnee,
        "sans crochet, la connexion désynchronisée est fermée et remplacée"
    );
}
