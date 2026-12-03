//! Story 71-1a (#1784, AC1-AC2) — l'échéance de Kesh autour des **envois métier** :
//! `Mailer::send_email` et `Mailer::send_password_reset` contre un faux serveur SMTP qui se
//! tait (`common::faux_serveur_smtp`). Sans base de données.
//!
//! Sans cette échéance, lettre ne borne que la connexion TCP : un serveur qui accepte puis se
//! tait faisait attendre l'envoi sans fin. Chaque test borne l'appel de l'extérieur : une
//! régression qui pendrait rougit au lieu de bloquer la suite.

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use kesh_api::errors::AppError;
use kesh_api::mail::echeance::{ECHEANCE_ENVOI, ECHEANCE_ENVOI_COMPLET, ECHEANCE_LOT};
use kesh_api::mail::{Echeances, EmailAttachment, Mailer, OutgoingEmail, SmtpMailer};

use common::faux_serveur_smtp::{FauxServeurSmtp, Reponse, Script};

const EXPEDITEUR: &str = "noreply@kesh.test";
const DESTINATAIRE: &str = "dest@example.ch";
/// L'échéance injectée : courte, pour que le test aille vite.
const ECHEANCE_TEST: Duration = Duration::from_millis(300);
/// La borne extérieure : bien au-dessous des 45 s de production, bien au-dessus de l'échéance.
const BORNE_EXTERIEURE: Duration = Duration::from_secs(5);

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
        subject: "Facture".to_string(),
        body: "Bonjour".to_string(),
        from_display_name: Some("Démo SA".to_string()),
        reply_to: None,
        attachment: Some(EmailAttachment {
            filename: "facture.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            bytes: b"%PDF-1.4 essai".to_vec(),
        }),
    }
}

fn mailer(port: u16, echeances: Echeances) -> SmtpMailer {
    SmtpMailer::pour_test(
        "127.0.0.1",
        port,
        false,
        "kesh-essai",
        "Secret-De-Test-71",
        EXPEDITEUR.parse().unwrap(),
        i18n(),
        30,
        echeances,
    )
    .expect("mailer de test")
}

fn echeances_courtes() -> Echeances {
    Echeances {
        envoi_complet: ECHEANCE_TEST,
        ..Echeances::default()
    }
}

/// Un envoi métier contre un serveur muet à l'étape décrite par `script` : il doit rendre
/// `SmtpSendTimeout` dans le délai injecté (et non après l'échéance de production).
async fn envoi_sous_silence(script: Script) {
    let serveur = FauxServeurSmtp::demarrer(vec![script]).await;
    let m = mailer(serveur.port(), echeances_courtes());
    let debut = Instant::now();
    let r = tokio::time::timeout(BORNE_EXTERIEURE, m.send_email(&courriel()))
        .await
        .expect("send_email doit se terminer sous l'échéance de Kesh, non pendre");
    let ecoule = debut.elapsed();
    assert!(
        matches!(r, Err(AppError::SmtpSendTimeout(_))),
        "échéance de Kesh attendue : {r:?}"
    );
    assert!(
        ecoule >= ECHEANCE_TEST && ecoule < BORNE_EXTERIEURE,
        "rendu à l'échéance injectée, mesuré : {ecoule:?}"
    );
}

#[tokio::test]
async fn send_email_banniere_muette_rend_l_echeance() {
    envoi_sous_silence(Script {
        banniere: Reponse::Silence,
        ..Script::default()
    })
    .await;
}

#[tokio::test]
async fn send_email_auth_muette_rend_l_echeance() {
    envoi_sous_silence(Script {
        auth: Reponse::Silence,
        ..Script::default()
    })
    .await;
}

#[tokio::test]
async fn send_email_reponse_finale_de_data_muette_rend_l_echeance() {
    envoi_sous_silence(Script {
        data_fin: Reponse::Silence,
        ..Script::default()
    })
    .await;
}

#[tokio::test]
async fn send_password_reset_banniere_muette_rend_l_echeance() {
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        banniere: Reponse::Silence,
        ..Script::default()
    }])
    .await;
    let m = mailer(serveur.port(), echeances_courtes());
    let r = tokio::time::timeout(
        BORNE_EXTERIEURE,
        m.send_password_reset(
            DESTINATAIRE,
            "https://kesh.test/reset-password?token=abc",
            kesh_i18n::Locale::from("fr"),
        ),
    )
    .await
    .expect("send_password_reset doit se terminer sous l'échéance de Kesh");
    assert!(
        matches!(r, Err(AppError::SmtpSendTimeout(_))),
        "échéance de Kesh attendue : {r:?}"
    );
}

#[tokio::test]
async fn un_serveur_sain_n_est_pas_touche() {
    let serveur = FauxServeurSmtp::demarrer(vec![Script::default()]).await;
    // Échéances de production : un serveur sain répond en quelques millisecondes.
    let m = mailer(serveur.port(), Echeances::default());
    let r = tokio::time::timeout(BORNE_EXTERIEURE, m.send_email(&courriel()))
        .await
        .expect("send_email sain doit se terminer");
    assert!(r.is_ok(), "un serveur sain rend Ok : {r:?}");
    assert!(
        !serveur.donnees().is_empty(),
        "le message est bien arrivé au faux serveur (sonde positive)"
    );
}

#[tokio::test]
async fn un_serveur_lent_mais_repondant_sous_l_echeance_passe() {
    // La réponse finale tarde 200 ms, sous l'échéance injectée de 1,5 s : pas un échec.
    let serveur = FauxServeurSmtp::demarrer(vec![Script {
        data_fin: Reponse::Apres(
            Duration::from_millis(200),
            Box::new(Reponse::ligne("250 2.0.0 Queued")),
        ),
        ..Script::default()
    }])
    .await;
    let m = mailer(
        serveur.port(),
        Echeances {
            envoi_complet: Duration::from_millis(1500),
            ..Echeances::default()
        },
    );
    let r = tokio::time::timeout(BORNE_EXTERIEURE, m.send_email(&courriel()))
        .await
        .expect("doit se terminer");
    assert!(r.is_ok(), "un serveur lent mais répondant passe : {r:?}");
}

#[test]
fn le_mailer_lit_le_budget_de_lot_de_ses_echeances() {
    let defaut = mailer(1, Echeances::default());
    assert_eq!(defaut.budget_de_lot(), ECHEANCE_LOT);
    let court = mailer(
        1,
        Echeances {
            lot: Duration::from_millis(250),
            ..Echeances::default()
        },
    );
    assert_eq!(court.budget_de_lot(), Duration::from_millis(250));
}

#[test]
fn les_echeances_de_production_sont_ordonnees() {
    // AC2 : l'envoi métier dépasse l'essai ; le budget de lot dépasse l'échéance d'un envoi.
    assert!(ECHEANCE_ENVOI_COMPLET > ECHEANCE_ENVOI);
    assert!(ECHEANCE_LOT > ECHEANCE_ENVOI_COMPLET);
    let d = Echeances::default();
    assert_eq!(d.envoi_complet, ECHEANCE_ENVOI_COMPLET);
    assert_eq!(d.lot, ECHEANCE_LOT);
}
