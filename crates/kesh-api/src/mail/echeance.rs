//! Story 66-1a (#1771, F7, H1) — l'échéance de Kesh autour d'une phase d'envoi SMTP.
//!
//! lettre ne borne que la connexion TCP (`DEFAULT_TIMEOUT`, 60 s) : un serveur qui accepte
//! la connexion puis se tait fait attendre la lecture **sans fin**. Chaque phase de l'essai
//! (Story 66-1a) et chaque envoi métier (Story 71-1a, #1784 : `send_email`,
//! `send_password_reset`) s'exécutent donc sous une échéance propre à Kesh. Fonction
//! partagée, avec sa durée propre à chaque appel.

use std::future::Future;
use std::time::Duration;

use crate::mail::echec::{SmtpFailure, SmtpPhase};

/// Échéance de la phase A de l'essai (connexion, TLS, authentification, `NOOP`).
pub const ECHEANCE_CONNEXION: Duration = Duration::from_secs(10);
/// Échéance de la phase B de l'essai (reconnexion, authentification, `MAIL`, `RCPT`,
/// `DATA` avec la pièce jointe).
///
/// **Compromis assumé (L2-P3)** : un serveur à antispam en ligne ou à *greylisting* qui
/// accepte `DATA` en 15 à 30 s rendrait ici un `timeout` qui n'est pas une panne ; c'est
/// pourquoi l'envoi métier a sa propre durée, plus longue ([`ECHEANCE_ENVOI_COMPLET`]).
pub const ECHEANCE_ENVOI: Duration = Duration::from_secs(15);
/// Échéance d'un envoi métier complet (facture, rappel, mot de passe oublié) : connexion,
/// authentification, `DATA` avec la pièce jointe et réponse finale. Plus longue que celle
/// de l'essai pour laisser passer un serveur à *greylisting* (Story 71-1a, #1784). Le client
/// attend au-delà (`EMAIL_SEND_TIMEOUT_MS`, `api-client.ts`).
pub const ECHEANCE_ENVOI_COMPLET: Duration = Duration::from_secs(45);
/// Budget d'un lot de rappels, mesuré depuis le début de la boucle : au-delà, plus aucune
/// facture n'est tentée (Story 71-1a, D3). Le client du lot attend
/// `EMAIL_SEND_BATCH_TIMEOUT_MS` (budget + échéance d'envoi + 15 s de marge).
pub const ECHEANCE_LOT: Duration = Duration::from_secs(60);
/// La fenêtre de cadence de l'essai : un essai par 30 secondes et par Administrateur (F4).
pub const FENETRE_ESSAI: Duration = Duration::from_secs(30);

/// Les deux échéances réunies restent sous la fenêtre de cadence : deux essais d'un même
/// Administrateur ne se chevauchent jamais.
const _: () = assert!(
    ECHEANCE_CONNEXION.as_secs() + ECHEANCE_ENVOI.as_secs() < FENETRE_ESSAI.as_secs(),
    "les échéances de l'essai doivent tenir sous la fenêtre de cadence"
);

/// L'envoi métier a une échéance strictement plus longue que celle de l'essai.
const _: () = assert!(
    ECHEANCE_ENVOI_COMPLET.as_secs() > ECHEANCE_ENVOI.as_secs(),
    "l'échéance d'un envoi métier dépasse celle de l'essai"
);

/// Les échéances de l'essai et des envois métier, injectables par le constructeur de test
/// (AC10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Echeances {
    pub connexion: Duration,
    pub envoi: Duration,
    /// Échéance d'un envoi métier ([`ECHEANCE_ENVOI_COMPLET`]).
    pub envoi_complet: Duration,
    /// Budget d'un lot de rappels ([`ECHEANCE_LOT`]).
    pub lot: Duration,
}

impl Default for Echeances {
    fn default() -> Self {
        Self {
            connexion: ECHEANCE_CONNEXION,
            envoi: ECHEANCE_ENVOI,
            envoi_complet: ECHEANCE_ENVOI_COMPLET,
            lot: ECHEANCE_LOT,
        }
    }
}

/// Exécute `future` sous l'échéance `duree`. À l'échéance, la future est **abandonnée**
/// (sa connexion se ferme avec elle) et l'échec est un `timeout` de Kesh, sans code ni
/// réponse de serveur, portant `phase` — sans passer par lettre ni par
/// [`crate::mail::classify`].
pub async fn avec_echeance<T, F>(
    phase: Option<SmtpPhase>,
    duree: Duration,
    future: F,
) -> Result<T, SmtpFailure>
where
    F: Future<Output = T>,
{
    tokio::time::timeout(duree, future)
        .await
        .map_err(|_| SmtpFailure::echeance_de_kesh(phase))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::echec::SmtpFailureKind;

    #[tokio::test]
    async fn une_future_qui_tarde_rend_un_timeout_de_kesh_avec_sa_phase() {
        let r = avec_echeance(
            Some(SmtpPhase::Envoi),
            Duration::from_millis(20),
            std::future::pending::<()>(),
        )
        .await;
        let echec = r.expect_err("échéance atteinte");
        assert_eq!(echec.kind, SmtpFailureKind::Timeout);
        assert_eq!(echec.phase, Some(SmtpPhase::Envoi));
        assert_eq!(echec.server_reply, None, "aucune réponse de serveur");
        assert_eq!(echec.smtp_code, None);
    }

    #[tokio::test]
    async fn une_future_a_temps_rend_sa_valeur() {
        let r = avec_echeance(None, Duration::from_secs(1), async { 42 }).await;
        assert_eq!(r.ok(), Some(42));
    }
}
