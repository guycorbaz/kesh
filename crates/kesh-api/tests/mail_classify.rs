//! Story 66-1a (#1771, AC10) — la classification des échecs SMTP (`mail::classify`, F8) sur
//! de **vraies** erreurs de lettre, produites par un faux serveur scripté par connexion
//! (`common::faux_serveur_smtp`). Sans base de données.
//!
//! Chaque test nomme la règle de F8 qu'il exerce. La règle 1 (délai de connexion de lettre)
//! est un angle mort assumé (F8 (b)) : inatteignable dans l'essai tant que le délai de
//! lettre (60 s) dépasse l'échéance de Kesh (10 s), et non portable en CI.
//!
//! Le faux serveur est scripté **par connexion** : un essai ouvre la phase A
//! (`test_connection`) puis la phase B (`send`) ; chaque échec de phase B est précédé d'une
//! phase A complète et réussie (script par défaut).

mod common;

use std::sync::Arc;
use std::time::Duration;

use kesh_api::mail::assainir::base64;
use kesh_api::mail::echec::TEXTE_NOOP_REFUSE;
use kesh_api::mail::{
    Echeances, EmailAttachment, Mailer, OutgoingEmail, SecretsSmtp, SmtpFailure, SmtpFailureKind,
    SmtpMailer, SmtpPhase, assainir, classify,
};
use lettre::transport::smtp::AsyncSmtpTransport;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncTransport, Message, Tokio1Executor};

use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script, port_ferme};

const UTILISATEUR: &str = "kesh-essai";
const MOT_DE_PASSE: &str = "Secret-De-Test-66";
const EXPEDITEUR: &str = "noreply@kesh.test";
const DESTINATAIRE: &str = "dest@example.ch";

fn i18n() -> Arc<kesh_i18n::I18nBundle> {
    Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("locales"),
    )
}

fn courriel() -> OutgoingEmail {
    OutgoingEmail {
        to: DESTINATAIRE.to_string(),
        subject: "[Essai Kesh] Facture".to_string(),
        body: "Essai".to_string(),
        from_display_name: Some("Démo SA".to_string()),
        reply_to: None,
        attachment: Some(EmailAttachment {
            filename: "kesh-specimen.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            bytes: b"%PDF-1.4 essai".to_vec(),
        }),
    }
}

fn echeances_courtes() -> Echeances {
    Echeances {
        connexion: Duration::from_millis(1500),
        envoi: Duration::from_millis(1500),
        ..Echeances::default()
    }
}

fn mailer(port: u16, tls: bool, echeances: Echeances) -> SmtpMailer {
    SmtpMailer::pour_test(
        "127.0.0.1",
        port,
        tls,
        UTILISATEUR,
        MOT_DE_PASSE,
        EXPEDITEUR.parse().unwrap(),
        i18n(),
        30,
        echeances,
    )
    .expect("mailer de test")
}

/// Un essai par `send_test_email`, borné de l'extérieur : une régression qui pendrait
/// rougit au lieu de bloquer la suite.
async fn essayer(port: u16, tls: bool, echeances: Echeances) -> Result<(), SmtpFailure> {
    let m = mailer(port, tls, echeances);
    tokio::time::timeout(Duration::from_secs(10), m.send_test_email(&courriel()))
        .await
        .expect("l'essai doit se terminer (échéance de Kesh)")
        .expect("message construit")
}

async fn essai_scripte(scripts: Vec<Script>, tls: bool) -> (SmtpFailure, FauxServeurSmtp) {
    let serveur = FauxServeurSmtp::demarrer(scripts).await;
    let echec = essayer(serveur.port(), tls, echeances_courtes())
        .await
        .expect_err("un échec est attendu");
    (echec, serveur)
}

/// Phase A réussie (script par défaut), puis phase B scriptée.
async fn echec_en_phase_b(b: Script) -> (SmtpFailure, FauxServeurSmtp) {
    essai_scripte(vec![Script::default(), b], false).await
}

/// Le texte rendu (assaini sans secret connu, pour en lire la forme).
fn texte(echec: &SmtpFailure) -> String {
    assainir(
        echec.server_reply.as_ref().expect("serverReply non nul"),
        &SecretsSmtp::default(),
    )
}

fn secrets() -> SecretsSmtp {
    SecretsSmtp::new(
        Some(UTILISATEUR.to_string()),
        Some(MOT_DE_PASSE.to_string()),
    )
}

// ---------------------------------------------------------------------------
// Cas nominal (M2-P7)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn cas_nominal_deux_connexions_completes_puis_delivered() {
    let serveur = FauxServeurSmtp::demarrer(vec![Script::default()]).await;
    essayer(serveur.port(), false, echeances_courtes())
        .await
        .expect("delivered");
    let cnx = serveur.connexions();
    assert_eq!(cnx.len(), 2, "deux connexions : {cnx:?}");
    let verbes = |c: &Vec<String>| -> Vec<String> {
        c.iter()
            .map(|l| {
                l.split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_uppercase()
            })
            .collect()
    };
    assert_eq!(verbes(&cnx[0]), ["EHLO", "AUTH", "NOOP", "QUIT"], "phase A");
    assert_eq!(
        verbes(&cnx[1]),
        ["EHLO", "AUTH", "MAIL", "RCPT", "DATA", "QUIT"],
        "phase B"
    );
    let commandes = serveur.commandes();
    assert!(
        commandes
            .iter()
            .any(|c| c.starts_with(&format!("MAIL FROM:<{EXPEDITEUR}>"))),
        "{commandes:?}"
    );
    assert!(
        commandes
            .iter()
            .any(|c| c.starts_with(&format!("RCPT TO:<{DESTINATAIRE}>"))),
        "{commandes:?}"
    );
    let donnees = serveur.donnees();
    assert_eq!(donnees.len(), 1);
    assert!(
        donnees[0].contains("kesh-specimen.pdf"),
        "le DATA porte la pièce jointe"
    );
}

// ---------------------------------------------------------------------------
// Règle 7 — injoignable ; échéance de Kesh
// ---------------------------------------------------------------------------

#[tokio::test]
async fn regle_7_port_ferme_rend_unreachable_avec_un_detail() {
    let echec = essayer(port_ferme().await, false, echeances_courtes())
        .await
        .expect_err("port fermé");
    assert_eq!(echec.kind, SmtpFailureKind::Unreachable);
    assert_eq!(echec.phase, Some(SmtpPhase::Connexion));
    assert!(!texte(&echec).is_empty(), "serverReply non nul (F9 (a))");
}

#[tokio::test]
async fn echeance_de_kesh_serveur_muet_en_phase_a_rend_timeout_sans_detail() {
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        banniere: Reponse::Silence,
        ..Script::default()
    }])
    .await;
    let echec = essayer(
        serveur.port(),
        false,
        Echeances {
            connexion: Duration::from_millis(300),
            envoi: Duration::from_millis(300),
            ..Echeances::default()
        },
    )
    .await
    .expect_err("muet");
    assert_eq!(echec.kind, SmtpFailureKind::Timeout);
    assert_eq!(echec.phase, Some(SmtpPhase::Connexion));
    assert_eq!(
        echec.server_reply, None,
        "aucun détail pour un délai de Kesh"
    );
    assert_eq!(echec.smtp_code, None);
}

#[tokio::test]
async fn echeance_de_kesh_serveur_muet_au_mail_from_rend_timeout_de_phase_b() {
    let serveur = FauxServeurSmtp::deux_phases(
        Script::default(),
        Script {
            mail: Reponse::Silence,
            ..Script::default()
        },
    )
    .await;
    let echec = essayer(
        serveur.port(),
        false,
        Echeances {
            connexion: Duration::from_secs(2),
            envoi: Duration::from_millis(300),
            ..Echeances::default()
        },
    )
    .await
    .expect_err("muet en phase B");
    assert_eq!(echec.kind, SmtpFailureKind::Timeout);
    assert_eq!(echec.phase, Some(SmtpPhase::Envoi));
    assert_eq!(echec.server_reply, None);
}

// ---------------------------------------------------------------------------
// Règles 2 et 3 — TLS
// ---------------------------------------------------------------------------

#[tokio::test]
async fn regle_3_starttls_absent_avec_tls_requis_rend_tls() {
    let (echec, _s) = essai_scripte(vec![Script::default()], true).await;
    assert_eq!(echec.kind, SmtpFailureKind::Tls);
    assert!(texte(&echec).contains("STARTTLS"), "{}", texte(&echec));
}

#[tokio::test]
async fn regle_2_octets_non_tls_apres_starttls_rendent_tls_par_la_chaine_rustls() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            extensions: vec!["STARTTLS".to_string(), "AUTH PLAIN LOGIN".to_string()],
            starttls: Reponse::NonTls,
            ..Script::default()
        }],
        true,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Tls, "{}", texte(&echec));
}

#[tokio::test]
async fn regle_3_aucun_mecanisme_d_authentification_rend_tls() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            extensions: vec!["SIZE 1000000".to_string()],
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Tls);
    assert!(texte(&echec).contains("authentication mechanism"));
}

// ---------------------------------------------------------------------------
// Règle 4 — 535 seul
// ---------------------------------------------------------------------------

#[tokio::test]
async fn regle_4_auth_refuse_535_en_phase_a_rend_auth_rejected() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            auth: Reponse::ligne("535 5.7.8 Authentication credentials invalid"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::AuthRejected);
    assert_eq!(echec.smtp_code, Some(535));
    assert!(!echec.temporary);
    let t = texte(&echec);
    assert!(
        !t.starts_with("permanent error"),
        "le texte seul, sans Display : {t}"
    );
    assert!(!t.contains("(535)"), "sans le code répété : {t}");
    assert!(t.contains("Authentication credentials invalid"), "{t}");
}

#[tokio::test]
async fn regle_4_auth_refuse_535_en_phase_b_rend_auth_rejected() {
    let (echec, _s) = echec_en_phase_b(Script {
        auth: Reponse::ligne("535 5.7.8 Authentication credentials invalid"),
        ..Script::default()
    })
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::AuthRejected);
    assert_eq!(echec.phase, Some(SmtpPhase::Envoi));
}

// ---------------------------------------------------------------------------
// Règle 5 — tout autre code
// ---------------------------------------------------------------------------

#[tokio::test]
async fn noop_refuse_rend_server_rejected_au_texte_fixe_de_kesh() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            noop: Reponse::ligne("502 5.5.1 NOOP refusé"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::ServerRejected);
    assert_eq!(echec.smtp_code, None);
    assert!(!echec.temporary);
    assert_eq!(texte(&echec), TEXTE_NOOP_REFUSE);
}

#[tokio::test]
async fn regle_5_mail_from_refuse_553_en_phase_b_rend_send_rejected() {
    let (echec, _s) = echec_en_phase_b(Script {
        mail: Reponse::ligne("553 5.7.1 Sender address rejected: not owned by user"),
        ..Script::default()
    })
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::SendRejected);
    assert_eq!(echec.smtp_code, Some(553));
    assert!(texte(&echec).contains("Sender address rejected"));
}

#[tokio::test]
async fn regle_5_rcpt_refuse_450_rend_send_rejected_temporaire() {
    let (echec, _s) = echec_en_phase_b(Script {
        rcpt: Reponse::ligne("450 4.2.0 Mailbox busy"),
        ..Script::default()
    })
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::SendRejected);
    assert!(echec.temporary);
    assert_eq!(echec.smtp_code, Some(450));
}

#[tokio::test]
async fn regle_5_mail_from_530_en_phase_b_rend_send_rejected_et_non_auth_rejected() {
    let (echec, _s) = echec_en_phase_b(Script {
        mail: Reponse::ligne("530 5.7.0 Authentication required"),
        ..Script::default()
    })
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::SendRejected);
    assert!(texte(&echec).contains("Authentication required"));
}

#[tokio::test]
async fn regle_5_banniere_554_rend_server_rejected() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            banniere: Reponse::ligne("554 5.3.2 Service non disponible"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::ServerRejected);
    assert_eq!(echec.smtp_code, Some(554));
}

#[tokio::test]
async fn regle_5_auth_454_en_phase_a_rend_server_rejected_temporaire_assaini() {
    let (echec, serveur) = essai_scripte(
        vec![Script {
            auth: Reponse::RenvoieAuth("454 4.7.0 Temporary failure, received:".to_string()),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::ServerRejected);
    assert!(echec.temporary);
    // Sonde positive : le serveur a bien reçu AUTH, et sa réponse le renvoie.
    let plain = base64(format!("\0{UTILISATEUR}\0{MOT_DE_PASSE}").as_bytes());
    assert!(
        serveur.commandes().iter().any(|c| c.contains(&plain)),
        "le faux serveur a reçu AUTH PLAIN"
    );
    let assaini = assainir(echec.server_reply.as_ref().unwrap(), &secrets());
    assert!(
        !assaini.contains(&plain),
        "la ligne AUTH est retirée : {assaini}"
    );
    assert!(assaini.contains("Temporary failure"), "{assaini}");
}

#[tokio::test]
async fn regle_5_starttls_refuse_454_en_phase_a_rend_server_rejected_temporaire() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            extensions: vec!["STARTTLS".to_string(), "AUTH PLAIN LOGIN".to_string()],
            starttls: Reponse::ligne("454 4.7.0 TLS not available due to temporary reason"),
            ..Script::default()
        }],
        true,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::ServerRejected);
    assert!(echec.temporary);
}

#[tokio::test]
async fn regle_5_auth_530_must_issue_starttls_en_phase_a_rend_server_rejected() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            auth: Reponse::ligne("530 5.7.0 Must issue a STARTTLS command first"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::ServerRejected);
    assert!(texte(&echec).contains("STARTTLS"));
}

#[tokio::test]
async fn regle_5_rcpt_501_en_phase_b_rend_send_rejected() {
    let (echec, _s) = echec_en_phase_b(Script {
        rcpt: Reponse::ligne("501 5.1.3 Bad recipient address syntax"),
        ..Script::default()
    })
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::SendRejected);
    assert!(texte(&echec).contains("Bad recipient"));
}

#[tokio::test]
async fn regle_5_mail_from_504_en_phase_b_rend_send_rejected() {
    let (echec, _s) = echec_en_phase_b(Script {
        mail: Reponse::ligne("504 5.5.2 Sender address rejected: need fully-qualified address"),
        ..Script::default()
    })
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::SendRejected);
    assert!(texte(&echec).contains("Sender address rejected"));
}

// ---------------------------------------------------------------------------
// Règle 6 — autre
// ---------------------------------------------------------------------------

/// Étape 0 du développement : `AUTH LOGIN` seul annoncé, `334 Rm9v` (« Foo ») →
/// `error::client("Unrecognized challenge")` (lettre 0.11.23, `authentication.rs:115`),
/// genre `Client`, règle 6 par `is_client()`, et non `unreachable`.
#[tokio::test]
async fn regle_6_erreur_cliente_unrecognized_challenge_rend_other() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            extensions: vec!["AUTH LOGIN".to_string()],
            auth: Reponse::ligne("334 Rm9v"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Other);
    assert!(
        texte(&echec).contains("Unrecognized challenge"),
        "{}",
        texte(&echec)
    );
}

/// Variante : `AUTH PLAIN` puis `334 Zm9v` → « This mechanism does not expect a
/// challenge » (`authentication.rs:91`).
#[tokio::test]
async fn regle_6_erreur_cliente_plain_sans_defi_attendu_rend_other() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            extensions: vec!["AUTH PLAIN".to_string()],
            auth: Reponse::ligne("334 Zm9v"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Other);
    assert!(texte(&echec).contains("does not expect a challenge"));
}

#[tokio::test]
async fn regle_6_connexion_fermee_sans_banniere_rend_other_avec_un_detail() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            banniere: Reponse::Ferme,
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Other, "{}", texte(&echec));
    assert!(!texte(&echec).is_empty(), "serverReply non nul");
}

#[tokio::test]
async fn regle_6_reponse_illisible_rend_other() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            banniere: Reponse::ligne("ceci n'est pas une réponse SMTP"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Other);
}

/// La bannière `150` : lettre n'analyse pas un premier chiffre hors de 2 à 5 comme une
/// réponse (`parse_severity`), d'où une erreur `Response`, règle 6 par `is_response()`.
#[tokio::test]
async fn regle_6_banniere_150_rend_other_par_is_response() {
    let (echec, _s) = essai_scripte(
        vec![Script {
            banniere: Reponse::ligne("150 bizarre"),
            ..Script::default()
        }],
        false,
    )
    .await;
    assert_eq!(echec.kind, SmtpFailureKind::Other);
}

// ---------------------------------------------------------------------------
// Règles sans phase (chemin de #1772) : erreurs réelles d'un transport bâti ici
// ---------------------------------------------------------------------------

async fn erreur_sans_phase(script: Script, tls: bool) -> lettre::transport::smtp::Error {
    let serveur = FauxServeurSmtp::demarrer(vec![script]).await;
    let builder = if tls {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay("127.0.0.1").unwrap()
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
    };
    let transport = builder
        .port(serveur.port())
        .credentials(Credentials::new(
            UTILISATEUR.to_string(),
            MOT_DE_PASSE.to_string(),
        ))
        .build();
    let message = Message::builder()
        .from(EXPEDITEUR.parse().unwrap())
        .to(DESTINATAIRE.parse().unwrap())
        .subject("x")
        .body(String::from("y"))
        .unwrap();
    tokio::time::timeout(Duration::from_secs(10), transport.send(message))
        .await
        .expect("borné")
        .expect_err("un échec est attendu")
}

#[tokio::test]
async fn sans_phase_535_rend_auth_rejected() {
    let e = erreur_sans_phase(
        Script {
            auth: Reponse::ligne("535 5.7.8 Authentication credentials invalid"),
            ..Script::default()
        },
        false,
    )
    .await;
    let echec = classify(None, &e);
    assert_eq!(echec.kind, SmtpFailureKind::AuthRejected);
    assert_eq!(echec.phase, None);
}

#[tokio::test]
async fn sans_phase_553_rend_server_rejected_et_non_send_rejected() {
    let e = erreur_sans_phase(
        Script {
            mail: Reponse::ligne("553 5.7.1 Sender address rejected"),
            ..Script::default()
        },
        false,
    )
    .await;
    assert_eq!(classify(None, &e).kind, SmtpFailureKind::ServerRejected);
    // La même erreur réelle, reclassée en phase B, est un refus d'envoi.
    assert_eq!(
        classify(Some(SmtpPhase::Envoi), &e).kind,
        SmtpFailureKind::SendRejected
    );
}

#[tokio::test]
async fn sans_phase_530_rend_server_rejected() {
    let e = erreur_sans_phase(
        Script {
            mail: Reponse::ligne("530 5.7.0 Authentication required"),
            ..Script::default()
        },
        false,
    )
    .await;
    assert_eq!(classify(None, &e).kind, SmtpFailureKind::ServerRejected);
}

#[tokio::test]
async fn sans_phase_aucun_mecanisme_rend_tls() {
    let e = erreur_sans_phase(
        Script {
            extensions: vec!["SIZE 1000".to_string()],
            ..Script::default()
        },
        false,
    )
    .await;
    assert_eq!(classify(None, &e).kind, SmtpFailureKind::Tls);
}

#[tokio::test]
async fn sans_phase_starttls_absent_rend_tls() {
    let e = erreur_sans_phase(Script::default(), true).await;
    assert_eq!(classify(None, &e).kind, SmtpFailureKind::Tls);
}
