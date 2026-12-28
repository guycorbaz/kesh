//! Story 120-2 (#2273) — mener un geste à son terme même si le client est parti.
//!
//! Quand un client coupe sa connexion, le serveur abandonne le gestionnaire au point
//! d'attente où il se trouve. Un e-mail remis au serveur SMTP juste avant restait alors sans
//! date d'envoi, sans rappel et sans audit ; l'utilisateur, ne voyant rien, le renvoyait.
//!
//! Ce n'est pas une file d'envoi : rien n'est repris après un arrêt du serveur, et l'arrêt
//! n'attend pas un geste dont l'appelant est parti.

use std::fmt::Display;
use std::future::Future;

use tokio::sync::oneshot;

/// Mène `geste` à son terme même si l'appelant est abandonné, et rend son issue à
/// l'appelant s'il est encore là.
///
/// Le geste est lancé au premier appel de `poll`, sans point d'attente avant : ce que
/// l'appelant a fait juste avant (un jeton de quota pris) est toujours suivi du geste.
///
/// Ce que plus personne ne recevrait se journalise ici, sous le nom du geste :
/// - une **erreur** dont l'appelant est parti ;
/// - une **panique**, dans tous les cas. Elle est relancée chez l'appelant présent, dont la
///   connexion se ferme alors sans réponse, comme si le geste n'était pas détaché. La rendre
///   en `500` la ferait passer pour un refus certain, alors que l'e-mail a pu partir.
pub async fn mener_a_terme<T, E, F>(nom: &'static str, geste: F) -> Result<T, E>
where
    T: Send + 'static,
    E: Display + Send + 'static,
    F: Future<Output = Result<T, E>> + Send + 'static,
{
    let (rendre, attendre) = oneshot::channel();
    tokio::spawn(async move {
        let issue = tokio::spawn(geste).await;
        if let Err(e) = &issue {
            tracing::error!(geste = nom, error = %e, "la tâche du geste a paniqué");
        }
        // `send` rend l'issue quand l'appelant est parti.
        if let Err(Ok(Err(e))) = rendre.send(issue) {
            tracing::error!(
                geste = nom,
                error = %e,
                "échec d'un geste dont le client est parti"
            );
        }
    });
    match attendre.await {
        Ok(Ok(issue)) => issue,
        Ok(Err(e)) => match e.try_into_panic() {
            Ok(panique) => std::panic::resume_unwind(panique),
            Err(e) => panic!("{nom} : tâche annulée ({e})"),
        },
        // Les tâches ne sont annulées qu'à l'arrêt du runtime, qui emporte aussi l'appelant.
        Err(_) => panic!("{nom} : surveillance annulée"),
    }
}
