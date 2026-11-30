//! Arrêt propre du serveur — Story 71-5 (#1807).
//!
//! `kesh-api` est le PID 1 du conteneur : sans gestionnaire, le noyau ignore
//! SIGTERM et Docker attend son délai avant d'envoyer SIGKILL. [`attendre_signal`]
//! rend la main à la réception de SIGTERM ou de SIGINT (Ctrl-C) ; `main.rs`
//! déclenche alors un [`CancellationToken`](tokio_util::sync::CancellationToken)
//! que le serveur et les tâches de fond observent.
//!
//! L'écoute s'installe au lancement du serveur : le démarrage (vérification de
//! version, sauvegarde avant mise à jour, migrations) n'est pas interruptible.

use std::time::Duration;

/// Délai total accordé à l'arrêt : requêtes en cours, puis fin des tâches de
/// fond. Inférieur aux 10 s que Docker laisse avant SIGKILL. Passé ce délai,
/// `main` sort quand même (code 0) : un `.partial` de sauvegarde abandonné est
/// nettoyé au tour suivant, jamais pris pour une sauvegarde.
pub const DELAI_ARRET: Duration = Duration::from_secs(8);

/// Attend SIGTERM ou SIGINT (Unix), ou Ctrl-C ailleurs, puis rend la main.
///
/// Si un gestionnaire ne peut s'installer, l'erreur est journalisée et la
/// fonction **ne rend jamais** la main pour ce signal (le serveur continue de
/// tourner plutôt que de s'arrêter sans qu'on l'ait demandé).
pub async fn attendre_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terme = match signal(SignalKind::terminate()) {
            Ok(s) => s,
            Err(e) => {
                tracing::error!("gestionnaire SIGTERM non installé : {e}");
                return attendre_ctrl_c().await;
            }
        };
        tokio::select! {
            _ = terme.recv() => tracing::info!("SIGTERM reçu : arrêt demandé"),
            () = attendre_ctrl_c() => {}
        }
    }
    #[cfg(not(unix))]
    attendre_ctrl_c().await;
}

/// Attend Ctrl-C (SIGINT) ; ne rend jamais la main si l'écoute échoue.
async fn attendre_ctrl_c() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => tracing::info!("Ctrl-C reçu : arrêt demandé"),
        Err(e) => {
            tracing::error!("gestionnaire Ctrl-C non installé : {e}");
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le délai doit rester sous les 10 s de Docker, sans quoi SIGKILL arrive
    /// avant la sortie propre.
    #[test]
    fn delai_inferieur_au_delai_de_docker() {
        assert!(DELAI_ARRET < Duration::from_secs(10));
        assert!(DELAI_ARRET >= Duration::from_secs(1));
    }
}
