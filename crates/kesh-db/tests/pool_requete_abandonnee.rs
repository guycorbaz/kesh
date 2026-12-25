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
//! Le montage gèle la réponse du serveur par un relais TCP, pour abandonner la
//! requête à coup sûr dans cette fenêtre.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use kesh_db::pool::{DELAI_REMISE_A_ZERO, avec_remise_a_zero_de_session};
use sqlx::MySqlPool;
use sqlx::mysql::MySqlPoolOptions;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Relais TCP vers le serveur de `pool` : tant que `gel` est vrai, les octets
/// du serveur ne sont pas remis au client. Rend le port d'écoute.
async fn relais_gelable(pool: &MySqlPool, gel: Arc<AtomicBool>) -> u16 {
    let options = pool.connect_options();
    let cible = format!("{}:{}", options.get_host(), options.get_port());
    let ecoute = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
    let port = ecoute.local_addr().expect("adresse").port();
    tokio::spawn(async move {
        while let Ok((client, _)) = ecoute.accept().await {
            let serveur = TcpStream::connect(&cible).await.expect("serveur");
            let (mut lecture_client, mut ecriture_client) = client.into_split();
            let (mut lecture_serveur, mut ecriture_serveur) = serveur.into_split();
            tokio::spawn(async move {
                let _ = tokio::io::copy(&mut lecture_client, &mut ecriture_serveur).await;
            });
            let gel = gel.clone();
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
    let gel = Arc::new(AtomicBool::new(false));
    let port = relais_gelable(pool, gel.clone()).await;
    let options = MySqlPoolOptions::new().max_connections(1);
    let options = if avec_crochet {
        avec_remise_a_zero_de_session(options)
    } else {
        options
    };
    let p1 = options
        .connect_with(
            (*pool.connect_options())
                .clone()
                .host("127.0.0.1")
                .port(port),
        )
        .await
        .expect("pool d'une connexion");

    let mut conn = p1.acquire().await.expect("acquisition");
    let abandonnee = id_de_connexion(&mut conn).await;
    gel.store(true, Ordering::SeqCst);
    {
        // Jamais vue de cette connexion : `COM_STMT_PREPARE` part, sa réponse
        // est gelée, la future est lâchée.
        let requete = sqlx::query("SELECT ? AS a, 2 AS b, 3 AS c, 4 AS d")
            .bind(1i64)
            .fetch_all(&mut *conn);
        assert!(
            tokio::time::timeout(Duration::from_millis(100), requete)
                .await
                .is_err(),
            "montage : la requête devait attendre la réponse gelée"
        );
    }
    drop(conn);
    tokio::time::sleep(Duration::from_millis(50)).await;
    gel.store(false, Ordering::SeqCst);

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
    assert!(
        !session_ouverte(&pool, abandonnee).await,
        "la session abandonnée est fermée sur le serveur"
    );
}

/// Témoin — sans crochet, sqlx ferme de lui-même la connexion (son `ping` de
/// restitution échoue) et le pool en rouvre une aussitôt. Si ce test rougit
/// après une montée de sqlx, relire la restitution (`pool/connection.rs`,
/// `return_to_pool`).
#[sqlx::test(migrations = "./test-schema")]
async fn temoin_sans_crochet_sqlx_remplace_la_connexion(pool: MySqlPool) {
    let (abandonnee, reprise) =
        abandon_pendant_la_preparation(&pool, false, Duration::from_secs(2)).await;
    assert_ne!(
        reprise.expect("sans crochet, le pool sert de nouveau"),
        abandonnee,
        "sans crochet, la connexion désynchronisée est fermée et remplacée"
    );
}
