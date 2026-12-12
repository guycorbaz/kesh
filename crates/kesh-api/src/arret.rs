//! Arrêt propre du serveur — Story 71-5 (#1807).
//!
//! Sous `init: true` (compose livrés), `kesh-api` n'est pas le PID 1 : sans
//! gestionnaire posé, SIGTERM garde son action par défaut, la **fin immédiate**
//! du processus, au milieu d'une migration si elle tombe là. [`ecouter`] pose
//! donc les flux de signal **en tête de `main`**, avant la sauvegarde d'avant
//! mise à jour et les migrations (sans init, c'est le noyau qui ignorerait le
//! signal). Un signal reçu pendant le démarrage est **mémorisé** dans le
//! [`CancellationToken`] et jamais traité au milieu : la sauvegarde et les
//! migrations vont à leur terme, puis `main` sort avec le code 0 sans servir.
//! Passé le démarrage, le serveur et les tâches de fond observent le même jeton.

use std::future::Future;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// Délai total accordé à l'arrêt : requêtes en cours, puis fin des tâches de
/// fond. Inférieur aux 10 s que Docker laisse avant SIGKILL. Passé ce délai,
/// `main` sort quand même, avec le code 0 : l'arrêt demandé a été obéi, et la
/// coupure se lit au journal (`warn!`) ; Docker n'affiche « Exited (0) » que
/// pour un arrêt voulu, un SIGKILL se lisant 137. Un `.partial` de sauvegarde
/// abandonné est supprimé au démarrage suivant, jamais pris pour une sauvegarde.
pub const DELAI_ARRET: Duration = Duration::from_secs(8);

/// Pose l'écoute de SIGTERM et de SIGINT (Ctrl-C) **tout de suite** et rend la
/// main : à la réception d'un signal, `arret` est déclenché. Les flux étant
/// créés avant le retour, un signal qui arrive ensuite — même avant que la
/// tâche d'écoute ait tourné — est conservé et déclenche le jeton.
///
/// Si une écoute ne peut s'installer, l'erreur est journalisée et le signal
/// concerné reste sans effet (le serveur tourne plutôt que de s'arrêter sans
/// qu'on l'ait demandé).
pub fn ecouter(arret: CancellationToken) {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terme = signal(SignalKind::terminate())
            .map_err(|e| tracing::error!("gestionnaire SIGTERM non installé : {e}"))
            .ok();
        let mut interruption = signal(SignalKind::interrupt())
            .map_err(|e| tracing::error!("gestionnaire SIGINT non installé : {e}"))
            .ok();
        tokio::spawn(async move {
            tokio::select! {
                () = recevoir(&mut terme) => tracing::info!("SIGTERM reçu : arrêt demandé"),
                () = recevoir(&mut interruption) => tracing::info!("Ctrl-C reçu : arrêt demandé"),
            }
            arret.cancel();
        });
    }
    #[cfg(not(unix))]
    tokio::spawn(async move {
        match tokio::signal::ctrl_c().await {
            Ok(()) => {
                tracing::info!("Ctrl-C reçu : arrêt demandé");
                arret.cancel();
            }
            Err(e) => tracing::error!("gestionnaire Ctrl-C non installé : {e}"),
        }
    });
    tracing::info!("Écoute des signaux d'arrêt installée");
}

/// Attend un signal du flux ; ne rend jamais la main si le flux manque.
#[cfg(unix)]
async fn recevoir(flux: &mut Option<tokio::signal::unix::Signal>) {
    match flux {
        Some(f) => {
            f.recv().await;
        }
        None => std::future::pending::<()>().await,
    }
}

/// Attend `attente` sauf si `arret` est déclenché : rend `None` dans ce cas,
/// `Some(valeur)` sinon. **`biased`**, jeton d'abord : si l'arrêt et l'attente
/// sont prêts ensemble, l'arrêt l'emporte et aucun tour neuf ne démarre pendant
/// l'arrêt. Un tour déjà commencé n'est jamais interrompu par cette fonction.
pub async fn attendre_ou_arret<T>(
    arret: &CancellationToken,
    attente: impl Future<Output = T>,
) -> Option<T> {
    tokio::select! {
        biased;
        () = arret.cancelled() => None,
        v = attente => Some(v),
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

    /// AC 3 : un tour commencé va à son terme quand l'arrêt tombe en plein
    /// tour, et aucun tour neuf ne démarre ensuite, même si l'attente du tour
    /// suivant est déjà prête (`biased`).
    #[tokio::test]
    async fn un_tour_commence_finit_et_aucun_neuf_ne_demarre() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let arret = CancellationToken::new();
        let debuts = Arc::new(AtomicUsize::new(0));
        let fins = Arc::new(AtomicUsize::new(0));
        let tache = {
            let (arret, debuts, fins) = (arret.clone(), debuts.clone(), fins.clone());
            tokio::spawn(async move {
                // Attente toujours prête : sans `biased`, un tour neuf pourrait
                // démarrer après le jeton.
                while attendre_ou_arret(&arret, std::future::ready(()))
                    .await
                    .is_some()
                {
                    debuts.fetch_add(1, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    fins.fetch_add(1, Ordering::SeqCst);
                }
            })
        };
        tokio::time::sleep(Duration::from_millis(100)).await;
        arret.cancel(); // en plein premier tour
        tokio::time::timeout(Duration::from_secs(5), tache)
            .await
            .expect("la tâche rend la main")
            .expect("sans panique");
        assert_eq!(debuts.load(Ordering::SeqCst), 1, "un seul tour commencé");
        assert_eq!(fins.load(Ordering::SeqCst), 1, "le tour commencé a fini");
    }

    #[tokio::test]
    async fn attente_interrompue_par_le_jeton() {
        let arret = CancellationToken::new();
        arret.cancel();
        let r = attendre_ou_arret(&arret, std::future::ready(1)).await;
        assert_eq!(r, None, "jeton déclenché : l'arrêt l'emporte (biased)");
        let libre = CancellationToken::new();
        assert_eq!(attendre_ou_arret(&libre, async { 7 }).await, Some(7));
    }
}
