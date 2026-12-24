//! Story 35-5a (#1022, #907, #929) — fixer l'horloge d'un état de test.
//!
//! Un test qui asserte une date du jour arrête l'horloge de son `AppState` sur
//! un instant choisi, sans lire `KESH_TEST_INSTANT` ni l'heure réelle. Son
//! montage date alors ses pièces sur cet instant (ou en dates fixes), non sur
//! `common::jour::aujourd_hui_test()`, qui ignore cette horloge.
//!
//! Story 84-7 (AC-14, C-7-6) — [`HorlogeReglable`] : une horloge que le test
//! **déplace** pendant qu'une requête attend un verrou, pour discriminer un
//! instant lu avant les verrous d'un instant lu après. Elle vit ici, jamais
//! dans `kesh-core` : aucun code de production ne peut la construire.

use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use kesh_api::AppState;
use kesh_core::horloge::{Horloge, HorlogeFixe};

/// `state`, son horloge arrêtée sur `instant`.
pub fn avec_horloge(state: AppState, instant: DateTime<Utc>) -> AppState {
    avec_horloge_donnee(state, Arc::new(HorlogeFixe(instant)))
}

/// `state`, avec l'horloge donnée (Story 84-7 : [`HorlogeReglable`]).
pub fn avec_horloge_donnee(mut state: AppState, horloge: Arc<dyn Horloge>) -> AppState {
    state.horloge = horloge;
    state
}

/// Une horloge arrêtée que le test **règle** ([`HorlogeReglable::regler`]) :
/// l'instant est partagé entre les clones (le serveur en tient un, le test un
/// autre).
#[derive(Debug, Clone)]
pub struct HorlogeReglable {
    instant: Arc<Mutex<DateTime<Utc>>>,
}

impl HorlogeReglable {
    /// Une horloge arrêtée sur `instant`.
    pub fn arretee_sur(instant: DateTime<Utc>) -> Self {
        Self {
            instant: Arc::new(Mutex::new(instant)),
        }
    }

    /// Déplace l'instant de toutes les copies de cette horloge.
    pub fn regler(&self, instant: DateTime<Utc>) {
        *self.instant.lock().unwrap() = instant;
    }
}

impl Horloge for HorlogeReglable {
    fn maintenant(&self) -> DateTime<Utc> {
        *self.instant.lock().unwrap()
    }
}
