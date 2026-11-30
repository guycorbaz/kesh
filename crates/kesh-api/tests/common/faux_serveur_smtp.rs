//! Story 66-1a (#1771, AC10, AC11, AC14) — un faux serveur SMTP **scripté par connexion**,
//! pour obtenir de **vraies** erreurs de lettre.
//!
//! Un e-mail d'essai ouvre deux connexions successives : la phase A (`test_connection` :
//! bannière, EHLO, AUTH, `NOOP`, `QUIT`) puis la phase B (`send` : bannière, EHLO, AUTH,
//! `MAIL`, `RCPT`, `DATA`, `QUIT`). Chaque connexion acceptée suit le [`Script`] de son rang
//! (le dernier se répète). Chaque commande reçue est consignée, avec le contenu du `DATA`,
//! pour les sondes positives côté serveur.
//!
//! Écoute sur `127.0.0.1:0` ; aucune ressource extérieure.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// Une réponse du faux serveur à une étape.
#[derive(Debug, Clone)]
pub enum Reponse {
    /// Une ou plusieurs lignes, écrites telles quelles (`\r\n` ajouté à chacune).
    Lignes(Vec<String>),
    /// Ne rien répondre, tenir la connexion (le client attend).
    Silence,
    /// Fermer la connexion sans répondre.
    Ferme,
    /// Répondre `<préfixe> <la ligne AUTH reçue plus tôt sur cette connexion ou une
    /// précédente>` : un serveur qui renvoie le secret dans sa réponse (AC11).
    RenvoieAuth(String),
    /// Pour `STARTTLS` : accepter (`220`), puis envoyer des octets qui ne sont pas du TLS.
    NonTls,
    /// Attendre, puis répondre.
    Apres(Duration, Box<Reponse>),
}

impl Reponse {
    /// Une seule ligne.
    pub fn ligne(s: &str) -> Self {
        Reponse::Lignes(vec![s.to_string()])
    }
}

/// Le script d'une connexion.
#[derive(Debug, Clone)]
pub struct Script {
    pub banniere: Reponse,
    /// Les extensions annoncées à `EHLO` (sans le `250-`).
    pub extensions: Vec<String>,
    pub starttls: Reponse,
    pub auth: Reponse,
    pub noop: Reponse,
    pub mail: Reponse,
    pub rcpt: Reponse,
    /// La réponse à `DATA` (avant le contenu).
    pub data: Reponse,
    /// La réponse après le `.` final du contenu.
    pub data_fin: Reponse,
    pub quit: Reponse,
}

impl Default for Script {
    /// Tout est accepté ; `AUTH PLAIN LOGIN` annoncé, sans `STARTTLS`.
    fn default() -> Self {
        Self {
            banniere: Reponse::ligne("220 faux.test ESMTP"),
            extensions: vec!["AUTH PLAIN LOGIN".to_string()],
            starttls: Reponse::ligne("454 TLS non pris en charge"),
            auth: Reponse::ligne("235 2.7.0 Authentication successful"),
            noop: Reponse::ligne("250 2.0.0 OK"),
            mail: Reponse::ligne("250 2.1.0 OK"),
            rcpt: Reponse::ligne("250 2.1.5 OK"),
            data: Reponse::ligne("354 Go ahead"),
            data_fin: Reponse::ligne("250 2.0.0 Queued"),
            quit: Reponse::ligne("221 2.0.0 Bye"),
        }
    }
}

/// Ce que le faux serveur a reçu.
#[derive(Debug, Default)]
struct Recu {
    /// Les commandes reçues, une liste par connexion, dans l'ordre d'acceptation.
    connexions: Vec<Vec<String>>,
    /// Le contenu de chaque `DATA` reçu.
    donnees: Vec<String>,
    /// La dernière ligne `AUTH` reçue (et sa suite éventuelle).
    derniere_auth: Option<String>,
}

/// Un faux serveur SMTP en cours d'écoute.
pub struct FauxServeurSmtp {
    pub adresse: SocketAddr,
    recu: Arc<Mutex<Recu>>,
}

impl FauxServeurSmtp {
    /// Démarre un serveur dont la connexion de rang `i` suit `scripts[i]` (le dernier se
    /// répète au-delà).
    pub async fn demarrer(scripts: Vec<Script>) -> Self {
        assert!(!scripts.is_empty(), "au moins un script");
        let ecoute = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let adresse = ecoute.local_addr().expect("adresse");
        let recu = Arc::new(Mutex::new(Recu::default()));
        let recu_tache = recu.clone();
        tokio::spawn(async move {
            let mut rang = 0usize;
            while let Ok((flux, _)) = ecoute.accept().await {
                let script = scripts[rang.min(scripts.len() - 1)].clone();
                let index = {
                    let mut r = recu_tache.lock().unwrap();
                    r.connexions.push(Vec::new());
                    r.connexions.len() - 1
                };
                rang += 1;
                let recu_cnx = recu_tache.clone();
                tokio::spawn(async move {
                    let _ = servir(flux, script, recu_cnx, index).await;
                });
            }
        });
        Self { adresse, recu }
    }

    /// Un serveur où la phase A et la phase B suivent chacune leur script.
    pub async fn deux_phases(a: Script, b: Script) -> Self {
        Self::demarrer(vec![a, b]).await
    }

    /// Le port d'écoute.
    pub fn port(&self) -> u16 {
        self.adresse.port()
    }

    /// Les commandes reçues, par connexion.
    pub fn connexions(&self) -> Vec<Vec<String>> {
        self.recu.lock().unwrap().connexions.clone()
    }

    /// Les contenus `DATA` reçus.
    pub fn donnees(&self) -> Vec<String> {
        self.recu.lock().unwrap().donnees.clone()
    }

    /// Toutes les commandes reçues, connexions à la suite.
    pub fn commandes(&self) -> Vec<String> {
        self.connexions().into_iter().flatten().collect()
    }
}

/// Un port sur lequel personne n'écoute : un écouteur lié puis relâché.
pub async fn port_ferme() -> u16 {
    let ecoute = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port = ecoute.local_addr().unwrap().port();
    drop(ecoute);
    port
}

/// Le résultat d'une écriture : `false` si la connexion doit se clore.
async fn repondre(
    ecriture: &mut tokio::net::tcp::OwnedWriteHalf,
    reponse: &Reponse,
    recu: &Arc<Mutex<Recu>>,
) -> std::io::Result<bool> {
    let mut reponse = reponse.clone();
    loop {
        match reponse {
            Reponse::Apres(duree, suite) => {
                tokio::time::sleep(duree).await;
                reponse = *suite;
            }
            Reponse::Lignes(lignes) => {
                for l in lignes {
                    ecriture.write_all(format!("{l}\r\n").as_bytes()).await?;
                }
                ecriture.flush().await?;
                return Ok(true);
            }
            Reponse::Silence => {
                tokio::time::sleep(Duration::from_secs(3600)).await;
                return Ok(false);
            }
            Reponse::Ferme => return Ok(false),
            Reponse::RenvoieAuth(prefixe) => {
                let auth = recu
                    .lock()
                    .unwrap()
                    .derniere_auth
                    .clone()
                    .unwrap_or_default();
                ecriture
                    .write_all(format!("{prefixe} {auth}\r\n").as_bytes())
                    .await?;
                ecriture.flush().await?;
                return Ok(true);
            }
            Reponse::NonTls => {
                ecriture
                    .write_all(b"220 2.0.0 Ready to start TLS\r\n")
                    .await?;
                ecriture.flush().await?;
                // Laisser le client entamer la poignée de main, puis répondre n'importe quoi.
                tokio::time::sleep(Duration::from_millis(50)).await;
                ecriture
                    .write_all(b"CECI N'EST PAS DU TLS\r\nCECI N'EST PAS DU TLS\r\n")
                    .await?;
                ecriture.flush().await?;
                tokio::time::sleep(Duration::from_secs(3600)).await;
                return Ok(false);
            }
        }
    }
}

async fn servir(
    flux: TcpStream,
    script: Script,
    recu: Arc<Mutex<Recu>>,
    index: usize,
) -> std::io::Result<()> {
    let (lecture, mut ecriture) = flux.into_split();
    let mut lecture = BufReader::new(lecture);
    if !repondre(&mut ecriture, &script.banniere, &recu).await? {
        return Ok(());
    }
    let mut ligne = String::new();
    loop {
        ligne.clear();
        if lecture.read_line(&mut ligne).await? == 0 {
            return Ok(());
        }
        let commande = ligne.trim_end_matches(['\r', '\n']).to_string();
        recu.lock().unwrap().connexions[index].push(commande.clone());
        let verbe = commande
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        let suite = match verbe.as_str() {
            "EHLO" | "HELO" => {
                let mut lignes = vec!["250-faux.test".to_string()];
                for (i, ext) in script.extensions.iter().enumerate() {
                    let sep = if i + 1 == script.extensions.len() {
                        ' '
                    } else {
                        '-'
                    };
                    lignes.push(format!("250{sep}{ext}"));
                }
                if script.extensions.is_empty() {
                    lignes = vec!["250 faux.test".to_string()];
                }
                repondre(&mut ecriture, &Reponse::Lignes(lignes), &recu).await?
            }
            "STARTTLS" => repondre(&mut ecriture, &script.starttls, &recu).await?,
            "AUTH" => {
                recu.lock().unwrap().derniere_auth = Some(commande.clone());
                repondre(&mut ecriture, &script.auth, &recu).await?
            }
            "NOOP" => repondre(&mut ecriture, &script.noop, &recu).await?,
            "MAIL" => repondre(&mut ecriture, &script.mail, &recu).await?,
            "RCPT" => repondre(&mut ecriture, &script.rcpt, &recu).await?,
            "RSET" => repondre(&mut ecriture, &Reponse::ligne("250 OK"), &recu).await?,
            "DATA" => {
                let continuer = repondre(&mut ecriture, &script.data, &recu).await?;
                if continuer
                    && matches!(&script.data, Reponse::Lignes(l) if l.last().is_some_and(|x| x.starts_with("354")))
                {
                    let mut contenu = String::new();
                    loop {
                        let mut l = String::new();
                        if lecture.read_line(&mut l).await? == 0 {
                            return Ok(());
                        }
                        if l == ".\r\n" || l == ".\n" {
                            break;
                        }
                        contenu.push_str(&l);
                    }
                    recu.lock().unwrap().donnees.push(contenu);
                    repondre(&mut ecriture, &script.data_fin, &recu).await?
                } else {
                    continuer
                }
            }
            "QUIT" => {
                repondre(&mut ecriture, &script.quit, &recu).await?;
                false
            }
            _ => {
                // Suite d'un échange AUTH LOGIN (réponse en base64 à un défi) : consignée
                // comme une suite de l'AUTH.
                if let Some(auth) = recu.lock().unwrap().derniere_auth.as_mut() {
                    auth.push(' ');
                    auth.push_str(&commande);
                }
                repondre(&mut ecriture, &Reponse::ligne("235 2.7.0 OK"), &recu).await?
            }
        };
        if !suite {
            return Ok(());
        }
    }
}
