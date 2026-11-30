//! Story 71-5 (#1807) — le **binaire** s'arrête proprement sur SIGTERM et sur
//! SIGINT : code de sortie 0, en moins de [`DELAI_ARRET`] (plus une marge).
//!
//! `kesh-api` est le PID 1 du conteneur : sans gestionnaire de signal, SIGTERM
//! est ignoré et Docker attend son SIGKILL. Seul un lancement du binaire réel
//! l'établit (`main.rs` installe l'écoute et le `with_graceful_shutdown`).
//!
//! Montage : une base éphémère **vide** (le binaire joue le vrai `MIGRATOR`,
//! fichier inscrit à `ALLOWED_REAL_MIGRATOR_FILES`), un port libre, un dossier
//! de sauvegarde temporaire. Le signal n'est envoyé qu'au PID lancé par le test.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use kesh_api::arret::DELAI_ARRET;
use sqlx::MySqlPool;

/// Secret JWT valide (≥ 32 octets, ni gabarit ni valeur publiée).
const SECRET: &str = "0123456789abcdef0123456789abcdef-71-5-arret";

/// `GET /health` en HTTP brut : `true` si la réponse est un 200.
fn sante_ok(port: u16) -> bool {
    let Ok(mut flux) = TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(500),
    ) else {
        return false;
    };
    let _ = flux.set_read_timeout(Some(Duration::from_secs(2)));
    if flux
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut reponse = String::new();
    let _ = flux.read_to_string(&mut reponse);
    reponse.starts_with("HTTP/1.1 200")
}

/// Un port libre : lié puis relâché (course négligeable en local).
fn port_libre() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .expect("port libre")
        .local_addr()
        .expect("adresse")
        .port()
}

/// Lance le binaire sur la base éphémère de `pool`, attend `/health`, envoie
/// `signal` (`TERM` ou `INT`) **à ce PID seulement**, puis attend la sortie.
/// Rend `(code de sortie, durée entre le signal et la sortie, journal)`.
async fn lancer_et_signaler(pool: &MySqlPool, signal: &str) -> (Option<i32>, Duration, String) {
    let base = pool
        .connect_options()
        .get_database()
        .expect("nom de la base éphémère")
        .to_string();
    let mut url = url::Url::parse(
        &std::env::var("DATABASE_URL").expect("DATABASE_URL obligatoire (MariaDB de test)"),
    )
    .expect("DATABASE_URL lisible");
    url.set_path(&base);

    let dossier = tempfile::tempdir().expect("dossier temporaire");
    let sauvegardes = dossier.path().join("backup");
    let journal = dossier.path().join("sortie.log");
    let locales = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kesh-i18n/locales")
        .canonicalize()
        .expect("locales");
    let port = port_libre();
    let sortie = std::fs::File::create(&journal).expect("fichier de sortie");

    let mut enfant: Child = Command::new(env!("CARGO_BIN_EXE_kesh-api"))
        .current_dir(dossier.path())
        .env_clear()
        .env("NO_COLOR", "1")
        .env("DATABASE_URL", url.as_str())
        .env("KESH_JWT_SECRET", SECRET)
        .env("KESH_HOST", "127.0.0.1")
        .env("KESH_PORT", port.to_string())
        .env("KESH_ADMIN_BACKUP_DIR", &sauvegardes)
        .env("KESH_LOCALES_DIR", &locales)
        .stdout(sortie.try_clone().expect("sortie"))
        .stderr(sortie)
        .stdin(Stdio::null())
        .spawn()
        .expect("lancement du binaire kesh-api");

    let texte = || std::fs::read_to_string(&journal).unwrap_or_default();
    let limite = Instant::now() + Duration::from_secs(90);
    loop {
        if sante_ok(port) {
            break;
        }
        if let Some(statut) = enfant.try_wait().expect("état du processus") {
            panic!(
                "le binaire s'est arrêté avant d'être prêt ({statut}) : {}",
                texte()
            );
        }
        if Instant::now() > limite {
            let _ = enfant.kill();
            panic!("/health jamais prêt en 90 s : {}", texte());
        }
        std::thread::sleep(Duration::from_millis(200));
    }

    // Le signal : à ce PID, et à lui seul.
    let t0 = Instant::now();
    let envoi = Command::new("kill")
        .arg(format!("-{signal}"))
        .arg(enfant.id().to_string())
        .status()
        .expect("commande kill");
    assert!(envoi.success(), "envoi du signal {signal}");

    let limite = Instant::now() + DELAI_ARRET + Duration::from_secs(7);
    let statut = loop {
        if let Some(s) = enfant.try_wait().expect("état du processus") {
            break s;
        }
        if Instant::now() > limite {
            let _ = enfant.kill();
            let _ = enfant.wait();
            panic!("le binaire ne s'est pas arrêté sur {signal} : {}", texte());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    (statut.code(), t0.elapsed(), texte())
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
