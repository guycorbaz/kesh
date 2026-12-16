//! Démarrage : réconciliation des numéros de client (Story 106-1, #2049, #2133).
//!
//! `main.rs` appelle [`remplir_numeros_client`] juste après les migrations.
//! Kesh **démarre** même quand des fiches de client ont des numéros en
//! collision ou trop longs : la fonction rend le rapport nominatif (`Ok`), que
//! `main.rs` journalise en avertissement ; elle ne rend `Err` que sur une panne
//! de base, où Kesh ne peut rien servir. La fonction vit dans la lib pour
//! qu'un `#[sqlx::test]` l'exerce (`main.rs` n'est pas appelable en test).

use std::fmt;

use kesh_db::backfill::{ToleranceOutcome, reconcile_client_numbers_tolerant};
use sqlx::MySqlPool;

/// Rapport du démarrage : lignes écrites et fiches fautives (laissées telles
/// quelles).
#[derive(Debug)]
pub struct RapportDemarrage(pub ToleranceOutcome);

impl RapportDemarrage {
    /// Lignes de fiches saines écrites.
    pub fn written(&self) -> u64 {
        self.0.written
    }

    /// Aucune fiche fautive.
    pub fn est_vide(&self) -> bool {
        self.0.faulty.is_empty()
    }

    /// Rapport nominatif des fiches fautives (`Display` du rapport).
    pub fn rapport(&self) -> String {
        self.0.faulty.to_string()
    }
}

/// Panne de base pendant la réconciliation : seule cause d'arrêt du démarrage.
#[derive(Debug)]
pub enum ErreurDemarrage {
    /// L'acquisition d'une connexion échoue.
    Connexion(sqlx::Error),
    /// Une lecture ou une écriture échoue en cours de traitement.
    Traitement(sqlx::Error),
}

impl fmt::Display for ErreurDemarrage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErreurDemarrage::Connexion(e) => {
                write!(
                    f,
                    "Backfill client_number_canonical : connexion impossible : {e}"
                )
            }
            ErreurDemarrage::Traitement(e) => write!(
                f,
                "Backfill client_number_canonical : erreur de base de données pendant le traitement : {e}"
            ),
        }
    }
}

impl std::error::Error for ErreurDemarrage {}

/// Réconcilie les canoniques des numéros de client (variante tolérante) et
/// rend le rapport. `Err` seulement sur panne de base.
pub async fn remplir_numeros_client(pool: &MySqlPool) -> Result<RapportDemarrage, ErreurDemarrage> {
    let mut conn = pool.acquire().await.map_err(ErreurDemarrage::Connexion)?;
    reconcile_client_numbers_tolerant(&mut conn)
        .await
        .map(RapportDemarrage)
        .map_err(ErreurDemarrage::Traitement)
}
