//! Démarrage : réconciliation des numéros de client (Story 106-1, #2049, #2133).
//!
//! `main.rs` appelle [`remplir_numeros_client`] juste après les migrations.
//! Kesh **démarre** même quand des fiches de client ont des numéros en
//! collision ou trop longs : la fonction rend le rapport nominatif (`Ok`), que
//! `main.rs` journalise en avertissement ; elle ne rend `Err` que sur une panne
//! de base, où Kesh ne peut rien servir. La fonction vit dans la lib pour
//! qu'un `#[sqlx::test]` l'exerce (`main.rs` n'est pas appelable en test).
//!
//! Et refus d'un dossier d'import qui est aussi celui des documents archivés
//! ([`verifier_dossiers_distincts`], Story 120-7c).

use std::fmt;
use std::path::Path;

use kesh_db::backfill::{ToleranceOutcome, reconcile_client_numbers_tolerant};
use sqlx::MySqlPool;

/// Le dossier d'import et celui des documents archivés sont le même.
#[derive(Debug, PartialEq, Eq)]
pub struct DossiersConfondus {
    inbox: String,
    documents: String,
}

impl fmt::Display for DossiersConfondus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "KESH_INBOX_DIR ('{}') et KESH_DOCUMENTS_DIR ('{}') désignent le même dossier : \
             l'import effacerait les documents archivés. Gardez KESH_DOCUMENTS_DIR et donnez un \
             autre dossier à KESH_INBOX_DIR ; sous Docker, montez deux dossiers différents.",
            self.inbox, self.documents
        )
    }
}

impl std::error::Error for DossiersConfondus {}

/// Refuse un dossier d'import (`KESH_INBOX_DIR`) qui est aussi celui des
/// documents archivés (`KESH_DOCUMENTS_DIR`) — Story 120-7c : l'import y lirait
/// les documents archivés comme des dépôts, et effacerait leur seule copie.
///
/// Les dossiers sont créés s'ils manquent, puis comparés **résolus** (liens,
/// `/` final) et par leur identité, que partagent deux montages d'un même
/// dossier de l'hôte. L'un dans l'autre est admis : l'import ne lit que les
/// fichiers posés directement dans son dossier. Un dossier impossible à créer
/// est journalisé, sans arrêter le démarrage ; les chemins se comparent alors
/// tels qu'ils sont écrits.
pub fn verifier_dossiers_distincts(inbox: &str, documents: &str) -> Result<(), DossiersConfondus> {
    use crate::inbox_import::ensure_canonical_dir;
    // Premier essai sans contrôle : `inbox` peut être un lien vers `documents`,
    // pas encore créé. Le sens inverse se résout au second essai.
    let _ = ensure_canonical_dir(documents);
    let resolus = (ensure_canonical_dir(inbox), ensure_canonical_dir(documents));
    let confondus = match &resolus {
        (Ok(a), Ok(b)) => a == b || meme_identite(a, b),
        _ => Path::new(inbox) == Path::new(documents),
    };
    if confondus {
        return Err(DossiersConfondus {
            inbox: inbox.to_string(),
            documents: documents.to_string(),
        });
    }
    for (variable, resolu) in [
        ("KESH_INBOX_DIR", &resolus.0),
        ("KESH_DOCUMENTS_DIR", &resolus.1),
    ] {
        if let Err(e) = resolu {
            tracing::warn!("{variable} : dossier absent et impossible à créer : {e}");
        }
    }
    Ok(())
}

/// Même système de fichiers et même numéro : un seul dossier, sous deux chemins.
#[cfg(unix)]
fn meme_identite(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(a), Ok(b)) => (a.dev(), a.ino()) == (b.dev(), b.ino()),
        _ => false,
    }
}

#[cfg(not(unix))]
fn meme_identite(_: &Path, _: &Path) -> bool {
    false
}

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
