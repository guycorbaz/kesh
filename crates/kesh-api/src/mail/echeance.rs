//! Story 66-1a (#1771, F7, H1) — l'échéance de Kesh autour d'une phase d'envoi SMTP.
//!
//! lettre ne borne que la connexion TCP (`DEFAULT_TIMEOUT`, 60 s) : un serveur qui accepte
//! la connexion puis se tait fait attendre la lecture **sans fin**. Chaque phase de l'essai
//! s'exécute donc sous une échéance propre à Kesh. Fonction partagée : #1784 l'enveloppera
//! autour de `send_email` et `send_password_reset`, avec sa propre durée.

use std::future::Future;
use std::time::Duration;

use crate::mail::echec::{SmtpFailure, SmtpPhase};

/// Échéance de la phase A de l'essai (connexion, TLS, authentification, `NOOP`).
pub const ECHEANCE_CONNEXION: Duration = Duration::from_secs(10);
/// Échéance de la phase B de l'essai (reconnexion, authentification, `MAIL`, `RCPT`,
/// `DATA` avec la pièce jointe).
///
/// **Compromis assumé (L2-P3)** : un serveur à antispam en ligne ou à *greylisting* qui
/// accepte `DATA` en 15 à 30 s rendrait ici un `timeout` qui n'est pas une panne ; la durée
/// d'un envoi unique se choisit à #1784.
pub const ECHEANCE_ENVOI: Duration = Duration::from_secs(15);
/// La fenêtre de cadence de l'essai : un essai par 30 secondes et par Administrateur (F4).
pub const FENETRE_ESSAI: Duration = Duration::from_secs(30);

/// Les deux échéances réunies restent sous la fenêtre de cadence : deux essais d'un même
/// Administrateur ne se chevauchent jamais.
const _: () = assert!(
    ECHEANCE_CONNEXION.as_secs() + ECHEANCE_ENVOI.as_secs() < FENETRE_ESSAI.as_secs(),
    "les échéances de l'essai doivent tenir sous la fenêtre de cadence"
);

/// Les échéances d'un essai, injectables par le constructeur de test (AC10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Echeances {
    pub connexion: Duration,
    pub envoi: Duration,
}

impl Default for Echeances {
    fn default() -> Self {
        Self {
            connexion: ECHEANCE_CONNEXION,
            envoi: ECHEANCE_ENVOI,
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
