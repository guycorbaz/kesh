//! Story 71-5 (#1807) — le **binaire** s'arrête proprement sur SIGTERM et sur
//! SIGINT : code de sortie 0, en moins de [`DELAI_ARRET`] (plus une marge).
//!
//! Sous `init: true`, sans gestionnaire de signal, SIGTERM tue le processus
//! tout de suite. Seul un lancement du binaire réel établit que `main.rs` pose
//! l'écoute en tête, mémorise un signal reçu pendant le démarrage (migrations
//! menées à terme, base cohérente, sortie 0 sans servir), laisse finir les
//! requêtes en cours (`with_graceful_shutdown`) et nettoie les `.partial`.
//!
//! Montage : une base éphémère **vide** (le binaire joue le vrai `MIGRATOR`,
//! fichier inscrit à `ALLOWED_REAL_MIGRATOR_FILES`), un port libre, un dossier
//! de sauvegarde temporaire. Le signal n'est envoyé qu'au PID lancé par le test.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Command;
use std::time::{Duration, Instant};

use kesh_api::arret::DELAI_ARRET;
use sqlx::MySqlPool;

#[path = "common/binaire_serveur.rs"]
mod binaire_serveur;

use binaire_serveur::{Lance, lancer, sante_ok};

impl Lance {
    /// Signal envoyé à ce PID, et à lui seul.
    fn signaler(&self, signal: &str) {
        let envoi = Command::new("kill")
            .arg(format!("-{signal}"))
            .arg(self.enfant.id().to_string())
            .status()
            .expect("commande kill");
        assert!(envoi.success(), "envoi du signal {signal}");
    }

    /// Attend que le journal contienne `motif` (le binaire ne doit pas être sorti).
    fn attendre_journal(&mut self, motif: &str) {
        let limite = Instant::now() + Duration::from_secs(60);
        while !self.texte().contains(motif) {
            if let Some(statut) = self.enfant.try_wait().expect("état du processus") {
                panic!("sorti ({statut}) avant « {motif} » : {}", self.texte());
            }
            assert!(
                Instant::now() <= limite,
                "« {motif} » jamais vu : {}",
                self.texte()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Attend la sortie (`delai` au plus) ; rend `(code, durée depuis t0)`.
    fn attendre_sortie(&mut self, t0: Instant, delai: Duration) -> (Option<i32>, Duration) {
        let limite = Instant::now() + delai;
        loop {
            if let Some(s) = self.enfant.try_wait().expect("état du processus") {
                return (s.code(), t0.elapsed());
            }
            assert!(
                Instant::now() <= limite,
                "le binaire ne s'est pas arrêté : {}",
                self.texte()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Lance, attend `/health`, signale, attend la sortie.
async fn lancer_et_signaler(pool: &MySqlPool, signal: &str) -> (Option<i32>, Duration, String) {
    let mut lance = lancer(pool, |_| {});
    lance.attendre_pret();
    let t0 = Instant::now();
    lance.signaler(signal);
    let (code, duree) = lance.attendre_sortie(t0, DELAI_ARRET + Duration::from_secs(7));
    (code, duree, lance.texte())
}

/// Une réponse HTTP lue jusqu'à la fermeture de la connexion.
fn lire_reponse(flux: &mut TcpStream) -> String {
    let _ = flux.set_read_timeout(Some(Duration::from_secs(10)));
    let mut reponse = String::new();
    let _ = flux.read_to_string(&mut reponse);
    reponse
}

/// AC 2 — une requête **en cours** au moment du signal finit : un `POST` dont le
/// corps est incomplet reçoit sa réponse une fois le corps terminé, alors que
/// les connexions neuves sont refusées et que le processus n'est pas sorti.
/// Mutation jouée (`serveur.abort()` après `arret.cancel()`) : ce test rougit.
#[sqlx::test(migrations = false)]
async fn une_requete_en_cours_finit_pendant_l_arret(pool: MySqlPool) {
    let mut lance = lancer(&pool, |_| {});
    lance.attendre_pret();

    let corps = br#"{"username":"x","password":"y"}"#;
    let mut flux = TcpStream::connect(("127.0.0.1", lance.port)).expect("connexion");
    flux.write_all(
        format!(
            "POST /api/v1/auth/login HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            corps.len()
        )
        .as_bytes(),
    )
    .expect("en-tête");
    flux.write_all(&corps[..5]).expect("début du corps");
    flux.flush().expect("flush");
    std::thread::sleep(Duration::from_millis(400));

    let t0 = Instant::now();
    lance.signaler("TERM");
    // Les connexions neuves sont refusées : l'écoute est fermée.
    let limite = Instant::now() + Duration::from_secs(5);
    while TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], lance.port)),
        Duration::from_millis(300),
    )
    .is_ok()
    {
        assert!(
            Instant::now() <= limite,
            "connexion neuve encore acceptée : {}",
            lance.texte()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // La requête en cours n'est pas coupée : le processus est toujours là.
    assert!(
        lance.enfant.try_wait().expect("état").is_none(),
        "sorti avant la fin de la requête en cours : {}",
        lance.texte()
    );
    flux.write_all(&corps[5..]).expect("fin du corps");
    flux.flush().expect("flush");
    let reponse = lire_reponse(&mut flux);
    assert!(
        reponse.starts_with("HTTP/1.1 "),
        "la requête en cours doit recevoir une réponse : {reponse:?} / {}",
        lance.texte()
    );
    let (code, duree) = lance.attendre_sortie(t0, DELAI_ARRET + Duration::from_secs(7));
    assert_eq!(code, Some(0), "{}", lance.texte());
    assert!(
        lance.texte().contains("Arrêt propre terminé"),
        "{}",
        lance.texte()
    );
    assert!(duree < DELAI_ARRET + Duration::from_secs(2), "{duree:?}");
}

/// H1 — un SIGTERM reçu **pendant le démarrage** est mémorisé, jamais traité au
/// milieu : les migrations vont à leur terme (aucune ligne `success = 0`, toutes
/// appliquées), puis sortie 0 sans servir. Les `.partial` laissés dans
/// `pre-upgrade/`, `auto/` et à la racine sont supprimés au démarrage.
#[sqlx::test(migrations = false)]
async fn un_signal_pendant_le_demarrage_laisse_la_base_coherente(pool: MySqlPool) {
    let partiels = |racine: &std::path::Path| {
        [
            racine.join("pre-upgrade/kesh-pre-upgrade-20260101T000000000Z-0.1.0-to-0.2.0.keshbackup.partial"),
            racine.join("auto/kesh-auto-20260101T000000000Z.keshbackup.partial"),
            racine.join("kesh-pre-import-20260101T000000000Z.keshbackup.partial"),
        ]
    };
    let mut lance = lancer(&pool, |racine| {
        std::fs::create_dir_all(racine.join("pre-upgrade")).expect("pre-upgrade");
        std::fs::create_dir_all(racine.join("auto")).expect("auto");
        for p in partiels(racine) {
            std::fs::write(p, b"reste").expect("partiel");
        }
    });
    // L'écoute est posée en tête de `main` ; le signal tombe pendant les
    // migrations (base vide : plusieurs secondes de DDL).
    lance.attendre_journal("Écoute des signaux d'arrêt installée");
    let t0 = Instant::now();
    lance.signaler("TERM");
    let (code, _) = lance.attendre_sortie(t0, Duration::from_secs(120));
    let texte = lance.texte();
    assert_eq!(code, Some(0), "sortie 0 attendue : {texte}");
    let migrations = texte.find("Migrations appliquées").expect(&texte);
    let sortie = texte
        .find("Arrêt demandé pendant le démarrage")
        .unwrap_or_else(|| panic!("{texte}"));
    assert!(
        migrations < sortie,
        "les migrations vont à leur terme : {texte}"
    );
    assert!(!sante_ok(lance.port), "Kesh n'a pas servi");
    for p in partiels(&lance.sauvegardes) {
        assert!(!p.exists(), "{} doit être supprimé", p.display());
    }
    let echecs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 0")
        .fetch_one(&pool)
        .await
        .expect("lecture de _sqlx_migrations");
    let faites: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .expect("décompte");
    assert_eq!(echecs, 0, "aucune migration coupée");
    assert_eq!(
        faites,
        i64::try_from(kesh_db::MIGRATOR.iter().count()).expect("taille"),
        "toutes les migrations sont appliquées"
    );
}

#[sqlx::test(migrations = false)]
async fn sigterm_arrete_proprement(pool: MySqlPool) {
    let (code, duree, texte) = lancer_et_signaler(&pool, "TERM").await;
    assert_eq!(code, Some(0), "code de sortie 0 attendu : {texte}");
    assert!(
        duree < DELAI_ARRET + Duration::from_secs(2),
        "{duree:?} : {texte}"
    );
    assert!(texte.contains("SIGTERM reçu"), "{texte}");
    assert!(texte.contains("Arrêt propre terminé"), "{texte}");
}

#[sqlx::test(migrations = false)]
async fn sigint_arrete_proprement(pool: MySqlPool) {
    let (code, duree, texte) = lancer_et_signaler(&pool, "INT").await;
    assert_eq!(code, Some(0), "code de sortie 0 attendu : {texte}");
    assert!(
        duree < DELAI_ARRET + Duration::from_secs(2),
        "{duree:?} : {texte}"
    );
    assert!(texte.contains("Ctrl-C reçu"), "{texte}");
    assert!(texte.contains("Arrêt propre terminé"), "{texte}");
}
