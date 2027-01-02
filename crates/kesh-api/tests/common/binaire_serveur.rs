//! Lancement du **binaire réel** `kesh-api` sur la base d'un `#[sqlx::test]`,
//! factorisé de `arret_propre.rs` (Story 106-1) : `spawn`, port libre, sortie
//! dans un fichier `sortie.log`, attente de `/health`, `Drop` qui tue l'enfant
//! (par son seul PID).
//!
//! Inclus par `#[path = "common/binaire_serveur.rs"] mod binaire_serveur;` par
//! `arret_propre.rs` et `demarrage_binaire_numeros_client.rs` **seulement**
//! (module voisin de `binaire.rs`, qui, inclus par trois autres binaires de
//! test, ne reçoit aucun item neuf).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use sqlx::MySqlPool;

/// Secret JWT valide (≥ 32 octets, ni gabarit ni valeur publiée).
const SECRET: &str = "0123456789abcdef0123456789abcdef-binaire-serveur";

/// `GET /health` en HTTP brut : `true` si la réponse est un 200.
pub fn sante_ok(port: u16) -> bool {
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
pub fn port_libre() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .expect("port libre")
        .local_addr()
        .expect("adresse")
        .port()
}

/// Le binaire lancé : le garde tue l'enfant au `drop` (panic d'un test comprise),
/// pour qu'aucun `kesh-api` orphelin ne reste branché à la base éphémère.
pub struct Lance {
    pub enfant: Child,
    pub port: u16,
    pub journal: PathBuf,
    #[allow(dead_code)] // lu par `arret_propre.rs` seulement
    pub sauvegardes: PathBuf,
    _dossier: tempfile::TempDir,
}

impl Drop for Lance {
    fn drop(&mut self) {
        let _ = self.enfant.kill();
        let _ = self.enfant.wait();
    }
}

impl Lance {
    pub fn texte(&self) -> String {
        std::fs::read_to_string(&self.journal).unwrap_or_default()
    }

    /// Attend `/health` (90 s au plus).
    pub fn attendre_pret(&mut self) {
        let limite = Instant::now() + Duration::from_secs(90);
        loop {
            if sante_ok(self.port) {
                return;
            }
            if let Some(statut) = self.enfant.try_wait().expect("état du processus") {
                panic!(
                    "le binaire s'est arrêté avant d'être prêt ({statut}) : {}",
                    self.texte()
                );
            }
            assert!(
                Instant::now() <= limite,
                "/health jamais prêt en 90 s : {}",
                self.texte()
            );
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

/// Lance le binaire sur la base éphémère de `pool` ; `prepare` reçoit le dossier
/// de sauvegarde avant le lancement. Le port vient de `port_libre` : la course
/// entre sa libération et l'écoute du binaire est négligeable en local, et un
/// port pris ferait échouer le test bruyamment (le binaire sort avant `/health`).
pub fn lancer(pool: &MySqlPool, prepare: impl Fn(&std::path::Path)) -> Lance {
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
    // Sans la collation que porte l'URL des tests, comme une installation existante :
    // c'est à Kesh de la poser (`kesh_db::pool::options_de_connexion`).
    let autres: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(cle, _)| cle != "collation")
        .map(|(cle, valeur)| (cle.into_owned(), valeur.into_owned()))
        .collect();
    url.set_query(None);
    if !autres.is_empty() {
        url.query_pairs_mut().extend_pairs(autres);
    }
    let locales = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kesh-i18n/locales")
        .canonicalize()
        .expect("locales");

    let dossier = tempfile::tempdir().expect("dossier temporaire");
    let sauvegardes = dossier.path().join("backup");
    prepare(&sauvegardes);
    let journal = dossier.path().join("sortie.log");
    let port = port_libre();
    let sortie = std::fs::File::create(&journal).expect("fichier de sortie");
    let enfant = Command::new(env!("CARGO_BIN_EXE_kesh-api"))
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
    Lance {
        enfant,
        port,
        journal,
        sauvegardes,
        _dossier: dossier,
    }
}
