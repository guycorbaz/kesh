//! #1666 — une requête **abandonnée pendant la préparation de son
//! instruction** ne doit pas faire perdre sa connexion au pool.
//!
//! Le mécanisme (sqlx-mysql 0.9.1, `connection/executor.rs`) : toute requête
//! `sqlx::query…`, même sans paramètre (la préparation dépend de la présence
//! d'arguments, non de leur nombre ; `execute(&str)` et `raw_sql` partent en texte),
//! envoie `COM_STMT_PREPARE` la première fois qu'une connexion la voit, puis
//! lit la réponse (`prepare_statement`). `run()` inscrit l'attente
//! d'un résultat (`Waiting::Result`) **avant** l'envoi ; si la future est
//! lâchée entre l'envoi et la fin de la lecture — Axum lâche la future du
//! gestionnaire quand le client se déconnecte —, l'attente reste inscrite et la
//! réponse du `COM_STMT_PREPARE` reste dans le flux. À la restitution, la
//! première instruction (le `ping` de sqlx, ou celle du crochet
//! `after_release`) commence par `wait_until_ready()`, qui lit cette réponse
//! comme celle d'une requête ordinaire.
//!
//! **Ce que sqlx fait ensuite dépend de l'identifiant d'instruction que le
//! serveur a rendu.** Le paquet PREPARE-OK (`00 | id(4) | ncols(2) |
//! nparams(2) | 00 | warnings(2)`) commence par `0x00` : sqlx le décode en
//! paquet OK (`protocol/response/ok.rs`) : deux entiers à longueur codée
//! (`affected_rows`, `last_insert_id`), puis l'« état » sur deux octets. Les
//! octets 0 et 1 de l'identifiant tiennent lieu des deux entiers ; tant que
//! chacun est inférieur à `0xFC`, il se lit sur un octet, et l'« état » tombe
//! sur les octets 2 et 3 de l'identifiant (si l'un vaut `0xFC` à `0xFE`, les
//! champs se décalent et l'« état » se lit ailleurs dans le paquet). Si le bit
//! `SERVER_MORE_RESULTS_EXISTS` (`0x0008`, soit l'octet 2 de l'identifiant &
//! `0x08` : le **bit 19**) y est :
//!
//! - **à 0** : l'attente est dépilée, et l'instruction suivante lit la suite de
//!   la réponse du `COM_STMT_PREPARE` comme la sienne. Sans crochet, le `ping`
//!   de restitution échoue dessus, sqlx ferme la connexion et le pool en rouvre
//!   une. Avec le crochet, sa première instruction (`ROLLBACK`) part, puis
//!   prend le paquet suivant de la réponse du `COM_STMT_PREPARE` (la
//!   définition du paramètre, qui commence par `0x03`) pour l'en-tête d'un jeu
//!   de résultats à trois colonnes, et attend jusqu'à l'échéance de la borne
//!   une fin de jeu de résultats (paquet `0xFE`) qui ne vient pas (mesuré :
//!   reprise vers 5,3 s). C'est la forme que jouent les tests : un paramètre,
//!   quatre colonnes ; elle vaut pour toute réponse qui porte au moins un
//!   paquet après PREPARE-OK. Pour une instruction sans paramètre ni colonne, le
//!   PREPARE-OK est le seul paquet : `wait_until_ready` le consomme, le flux
//!   est réaligné et le crochet aboutit sans attendre (lu dans sqlx, non joué
//!   ici) ;
//! - **à 1** : sqlx croit qu'un autre résultat suit, prend la définition du
//!   paramètre pour l'en-tête d'un jeu de résultats, puis attend pour toujours
//!   un paquet qui ne viendra pas. Sans crochet, la restitution ne finit
//!   jamais : la connexion n'est ni rendue ni fermée, et le pool compte une
//!   connexion de moins jusqu'à l'arrêt du serveur.
//!
//! L'identifiant vient d'un compteur du serveur qui grandit avec l'usage : un
//! serveur neuf rend des identifiants dont le bit 19 est à 0, un serveur qui
//! tourne depuis longtemps peut en rendre dont il est à 1 ; et, quel que soit
//! son âge, un peu plus de 2 % des identifiants ont un octet 0 ou 1 de `0xFC`
//! à `0xFE`, où le chemin pris ne se lit plus sur le bit 19. C'est pourquoi le
//! crochet de restitution de Kesh (`avec_remise_a_zero_de_session`) est
//! **borné** à `DELAI_REMISE_A_ZERO` : quel que soit le chemin que prend sqlx,
//! la connexion désynchronisée est fermée au plus tard à l'échéance, et le pool
//! la remplace.
//!
//! Pour qu'aucun test ne dépende de l'état du serveur, le relais du montage
//! **fixe le bit 19** de l'identifiant dans la réponse PREPARE-OK de la
//! requête abandonnée ([`Relais::bit19`]), et ramène ses octets 0 et 1 sous
//! `0xFC` ; chaque cas se joue dans les deux valeurs du bit. Les deux témoins
//! sans crochet décrivent les deux chemins de sqlx ; les deux tests avec
//! crochet établissent que le pool ressert dans les deux.
//!
//! Second mécanisme, même montage : un `BEGIN` abandonné entre son envoi et
//! la lecture de sa réponse laisse une transaction ouverte sur le serveur à
//! l'insu de sqlx ; le crochet l'annule (`ROLLBACK` en tête). Le `BEGIN` part
//! en texte, sans `COM_STMT_PREPARE` (le montage le vérifie) : ce chemin ne
//! dépend pas de l'identifiant d'instruction.
//!
//! Le montage gèle la réponse du serveur par un relais TCP, pour abandonner la
//! requête à coup sûr dans cette fenêtre. La requête n'est lâchée qu'une fois
//! que le relais a vu partir ses octets vers le serveur
//! ([`abandonner_une_fois_envoyee`]) : l'abandon ne dépend d'aucun délai fixe,
//! et une machine chargée ne le fait pas tomber avant l'envoi. Les connexions
//! du relais sont en clair (`ssl_mode = Disabled`) : le relais lit les paquets
//! du protocole.

use std::collections::VecDeque;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kesh_db::pool::{DELAI_REMISE_A_ZERO, avec_remise_a_zero_de_session};
use sqlx::MySqlPool;
use sqlx::mysql::{MySqlPoolOptions, MySqlSslMode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// `COM_STMT_PREPARE`.
const COM_STMT_PREPARE: u8 = 0x16;
/// Commandes du client sans réponse du serveur : `COM_QUIT`,
/// `COM_STMT_SEND_LONG_DATA`, `COM_STMT_CLOSE`.
const COMMANDES_SANS_REPONSE: [u8; 3] = [0x01, 0x18, 0x19];

/// Le relais d'un test : `gel` retient les octets du serveur ; `envoyes`
/// compte ceux que le client a transmis au serveur ; `bit19`, s'il est posé,
/// est la valeur que le relais impose au bit 19 de l'identifiant de la
/// réponse PREPARE-OK à tout `COM_STMT_PREPARE` **envoyé pendant le gel**
/// (ses octets 0 et 1 sont alors ramenés sous `0xFC`) ;
/// `preparations_gelees` compte ces réponses.
///
/// Seules les préparations envoyées pendant le gel sont touchées : en sqlx
/// 0.8, toute requête `sqlx::query…`, même sans paramètre, passe par
/// `COM_STMT_PREPARE` (`execute(&str)` et `raw_sql` partent en texte), et un identifiant
/// réécrit sur une instruction que le client exécute ensuite la rendrait
/// introuvable. L'instruction abandonnée, elle, n'est jamais exécutée.
#[derive(Clone, Default)]
struct Relais {
    gel: Arc<AtomicBool>,
    envoyes: Arc<AtomicUsize>,
    bit19: Option<bool>,
    preparations_gelees: Arc<AtomicUsize>,
}

impl Relais {
    /// Relais qui impose `bit19` au bit 19 des identifiants d'instruction.
    fn avec_bit19(bit19: bool) -> Self {
        Relais {
            bit19: Some(bit19),
            ..Relais::default()
        }
    }
}

/// Retire de `tampon` les paquets complets du protocole (en-tête de 4 octets :
/// longueur sur 3 octets, petit-boutiste, puis numéro de séquence), chacun avec
/// son en-tête ; le reste attend la lecture suivante.
fn paquets_complets(tampon: &mut Vec<u8>) -> Vec<Vec<u8>> {
    let mut paquets = Vec::new();
    loop {
        if tampon.len() < 4 {
            break;
        }
        let longueur =
            usize::from(tampon[0]) | usize::from(tampon[1]) << 8 | usize::from(tampon[2]) << 16;
        if tampon.len() < 4 + longueur {
            break;
        }
        paquets.push(tampon.drain(..4 + longueur).collect());
    }
    paquets
}

/// Relais TCP vers le serveur de `pool` : tant que `relais.gel` est vrai, les
/// octets du serveur ne sont pas remis au client ; ceux du client passent
/// toujours, comptés dans `relais.envoyes`. Rend le port d'écoute.
///
/// Pour reconnaître les réponses au `COM_STMT_PREPARE`, le relais tient, par
/// connexion, la file des commandes envoyées (paquets du client de séquence 0,
/// hors commandes sans réponse), chacune marquée si elle est partie pendant le
/// gel ; chaque paquet du serveur de séquence 1 ouvre la réponse à la
/// commande en tête de file. Limite assumée : une réponse commence à la
/// séquence 1, son 256ᵉ paquet porte 0 et son 257ᵉ de nouveau 1, ce
/// qu'aucune réponse de ces tests n'atteint.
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
            // (commande, envoyée pendant le gel)
            let commandes: Arc<Mutex<VecDeque<(u8, bool)>>> = Arc::default();
            let envoyes = relais.envoyes.clone();
            let file = commandes.clone();
            let gel_client = relais.gel.clone();
            tokio::spawn(async move {
                let mut tampon = [0u8; 16384];
                let mut en_cours = Vec::new();
                while let Ok(n) = lecture_client.read(&mut tampon).await {
                    if n == 0 {
                        break;
                    }
                    // Inscrire les commandes avant de les transmettre : le
                    // serveur ne peut pas répondre avant de les avoir reçues.
                    en_cours.extend_from_slice(&tampon[..n]);
                    for paquet in paquets_complets(&mut en_cours) {
                        if paquet[3] == 0
                            && paquet.len() > 4
                            && !COMMANDES_SANS_REPONSE.contains(&paquet[4])
                        {
                            let gelee = gel_client.load(Ordering::SeqCst);
                            file.lock().expect("file").push_back((paquet[4], gelee));
                        }
                    }
                    if ecriture_serveur.write_all(&tampon[..n]).await.is_err() {
                        break;
                    }
                    envoyes.fetch_add(n, Ordering::SeqCst);
                }
            });
            let gel = relais.gel.clone();
            let bit19 = relais.bit19;
            let preparations = relais.preparations_gelees.clone();
            tokio::spawn(async move {
                let mut tampon = [0u8; 16384];
                let mut en_cours = Vec::new();
                while let Ok(n) = lecture_serveur.read(&mut tampon).await {
                    if n == 0 {
                        break;
                    }
                    en_cours.extend_from_slice(&tampon[..n]);
                    let mut sortie = Vec::new();
                    for mut paquet in paquets_complets(&mut en_cours) {
                        let commande = if paquet[3] == 1 {
                            commandes.lock().expect("file").pop_front()
                        } else {
                            None
                        };
                        // PREPARE-OK : 00 | id(4) | … ; les octets 0 à 2 de
                        // l'id sont les octets 5 à 7 du paquet (4 d'en-tête,
                        // 1 d'état).
                        if commande == Some((COM_STMT_PREPARE, true))
                            && paquet.len() >= 9
                            && paquet[4] == 0x00
                        {
                            preparations.fetch_add(1, Ordering::SeqCst);
                            if let Some(bit19) = bit19 {
                                // Octets 0 et 1 sous 0xFC : sqlx les lit
                                // chacun sur un octet, et l'« état » tombe
                                // sur les octets 2 et 3.
                                paquet[5] &= 0x7f;
                                paquet[6] &= 0x7f;
                                if bit19 {
                                    paquet[7] |= 0x08;
                                } else {
                                    paquet[7] &= !0x08;
                                }
                            }
                        }
                        sortie.extend_from_slice(&paquet);
                    }
                    while gel.load(Ordering::SeqCst) {
                        tokio::time::sleep(Duration::from_millis(2)).await;
                    }
                    if ecriture_client.write_all(&sortie).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    port
}

/// Pool `options` vers le serveur de `pool`, à travers `relais`, en clair.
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
                .port(port)
                .ssl_mode(MySqlSslMode::Disabled),
        )
        .await
        .expect("pool à travers le relais")
}

/// Pilote `requete`, la réponse du serveur étant gelée, jusqu'à ce que le
/// relais ait transmis au serveur de nouveaux octets — la commande est partie
/// —, puis la lâche. Attend un état observable plutôt qu'un délai fixe : une
/// machine chargée retarde l'abandon sans le faire tomber avant l'envoi.
/// L'envoi est attendu au plus 5 s ; au-delà, ou si la requête aboutit malgré
/// le gel, c'est le montage qui est en cause, et le message le dit. Ne dépend
/// pas de l'identifiant d'instruction : le gel retient toute réponse.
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

/// Ce que constate [`abandon_pendant_la_preparation`].
struct Abandon {
    /// Identifiant de la session abandonnée.
    abandonnee: u64,
    /// Identifiant de la session reprise, si le pool a de nouveau servi.
    reprise: Option<u64>,
}

/// Sur un pool d'une connexion passant par un relais qui impose `bit19` aux
/// identifiants d'instruction : abandonne une requête pendant la préparation
/// de son instruction, rend la connexion, puis attend au plus `attente` de
/// pouvoir en reprendre une.
async fn abandon_pendant_la_preparation(
    pool: &MySqlPool,
    avec_crochet: bool,
    bit19: bool,
    attente: Duration,
) -> Abandon {
    let relais = Relais::avec_bit19(bit19);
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
    // Le relais a bien vu passer, et réécrit, la réponse de la préparation
    // abandonnée : sans quoi le bit imposé ne prouverait rien.
    assert_eq!(
        relais.preparations_gelees.load(Ordering::SeqCst),
        1,
        "montage : le relais devait réécrire une réponse PREPARE-OK, celle de la requête abandonnée"
    );
    Abandon {
        abandonnee,
        reprise,
    }
}

/// Avec le crochet du pool de l'API : la connexion désynchronisée est fermée
/// et le pool en rouvre une, et la session abandonnée disparaît du serveur.
///
/// Dans les deux valeurs du bit, la première instruction du crochet reste en
/// attente sur ce qu'elle a lu (mesuré : reprise en 5,3 s environ dans les
/// deux cas), et c'est l'échéance de `DELAI_REMISE_A_ZERO` qui ferme la
/// connexion. Le délai n'est pas affirmé : le test dit que le pool ressert
/// dans la borne, quel que soit le chemin pris par sqlx.
async fn avec_crochet_la_connexion_est_remplacee(pool: &MySqlPool, bit19: bool) {
    let Abandon {
        abandonnee,
        reprise,
    } = abandon_pendant_la_preparation(
        pool,
        true,
        bit19,
        DELAI_REMISE_A_ZERO + Duration::from_secs(3),
    )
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
        while session_ouverte(pool, abandonnee).await {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .is_ok();
    assert!(fermee, "la session abandonnée est fermée sur le serveur");
}

/// Avec le crochet, bit 19 à 0 : la connexion est remplacée. Avant le
/// correctif, la première instruction du crochet attendait une suite qui ne
/// venait pas, et la restitution ne finissait jamais.
///
/// Ce test ne distingue pas le crochet de sqlx seul : crochet retiré, il
/// reste vert (sqlx ferme alors la connexion de lui-même, voir le témoin bit
/// à 0). Il ne rougirait que si le crochet perdait sa **borne** — mutation du
/// code de production, non jouée par ce fichier. Le cas qui exige le crochet
/// est le test « bit 19 à 1 ».
#[sqlx::test(migrations = "./test-schema")]
async fn avec_crochet_bit19_a_zero_la_connexion_est_remplacee(pool: MySqlPool) {
    avec_crochet_la_connexion_est_remplacee(&pool, false).await;
}

/// Avec le crochet, bit 19 à 1 — le chemin où sqlx, seul, ne rend jamais la
/// connexion (voir le témoin) : c'est la borne du crochet qui la ferme, et le
/// pool ressert. C'est le cas d'un serveur de production qui tourne depuis
/// longtemps.
#[sqlx::test(migrations = "./test-schema")]
async fn avec_crochet_bit19_a_un_la_borne_rend_la_connexion(pool: MySqlPool) {
    avec_crochet_la_connexion_est_remplacee(&pool, true).await;
}

/// Témoin — sans crochet, bit 19 à 0 : sqlx ferme de lui-même la connexion
/// (son `ping` de restitution échoue) et le pool en rouvre une. Si ce test
/// rougit après une montée de sqlx, relire la restitution
/// (`pool/connection.rs`, `return_to_pool`) et `wait_until_ready`.
#[sqlx::test(migrations = "./test-schema")]
async fn temoin_sans_crochet_bit19_a_zero_sqlx_remplace_la_connexion(pool: MySqlPool) {
    // Au calme, sqlx rouvre la connexion en quelques millisecondes ; la borne
    // large absorbe une machine chargée. La durée ne fait pas partie de ce que
    // le témoin prouve : il dit seulement que le pool ressert.
    let abandon =
        abandon_pendant_la_preparation(&pool, false, false, Duration::from_secs(15)).await;
    assert_ne!(
        abandon
            .reprise
            .expect("sans crochet, bit 19 à 0, le pool sert de nouveau"),
        abandon.abandonnee,
        "sans crochet, la connexion désynchronisée est fermée et remplacée"
    );
}

/// Témoin — sans crochet, bit 19 à 1 : sqlx prend la réponse du
/// `COM_STMT_PREPARE` pour un résultat suivi d'un autre, attend un paquet qui
/// ne viendra pas, et la restitution ne finit jamais : le pool d'une
/// connexion ne ressert plus. C'est le chemin que la borne du crochet couvre.
/// Si ce test rougit après une montée de sqlx, c'est que sqlx traite
/// désormais le cas : relire `wait_until_ready` (`connection/stream.rs`).
#[sqlx::test(migrations = "./test-schema")]
async fn temoin_sans_crochet_bit19_a_un_le_pool_ne_ressert_plus(pool: MySqlPool) {
    // Bloqué pour toujours : une attente courte suffit, et une machine chargée
    // ne peut que la confirmer.
    let abandon = abandon_pendant_la_preparation(&pool, false, true, Duration::from_secs(2)).await;
    assert_eq!(
        abandon.reprise, None,
        "sans crochet, bit 19 à 1, la restitution de sqlx devait rester bloquée"
    );
    // Une absence de reprise ne suffit pas : un remplacement simplement lent
    // la donnerait aussi. Bloquée, la connexion n'est pas fermée : sa session
    // reste ouverte sur le serveur, vue d'une autre connexion, pendant une
    // seconde encore.
    for _ in 0..10 {
        assert!(
            session_ouverte(&pool, abandon.abandonnee).await,
            "sans crochet, bit 19 à 1, la session abandonnée devait rester ouverte : la \
             connexion a été fermée, non bloquée"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Un `BEGIN` abandonné entre son envoi et la lecture de sa réponse
/// (sqlx-mysql 0.9.1, `transaction.rs` : `transaction_depth` n'est augmenté
/// qu'**après** `conn.execute("BEGIN").await?`) : le `Transaction` lâché
/// n'annule rien à profondeur 0 et sqlx ne met aucun `ROLLBACK` en file, alors que le serveur a ouvert la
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
///
/// Le `BEGIN` part en texte (`COM_QUERY`), sans `COM_STMT_PREPARE` : sa
/// réponse abandonnée est un paquet OK du serveur, dont l'état ne doit rien à
/// un identifiant d'instruction, et le résultat ne dépend pas de l'état du
/// serveur. Le montage vérifie qu'aucune préparation n'est partie pendant le
/// gel.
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
    assert_eq!(
        relais.preparations_gelees.load(Ordering::SeqCst),
        0,
        "montage : le BEGIN abandonné ne devait pas passer par COM_STMT_PREPARE"
    );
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
