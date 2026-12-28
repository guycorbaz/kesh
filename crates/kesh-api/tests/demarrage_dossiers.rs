//! Story 120-7c (revue P1, L5) — Kesh refuse de démarrer quand le dossier
//! d'import et celui des documents archivés sont **le même** : l'import y
//! lirait les documents archivés comme des dépôts, et effacerait leur seule
//! copie. Les dossiers se comparent résolus, non par leur texte.
//!
//! Le cas de deux montages Docker d'un même dossier de l'hôte (même dossier sous
//! deux chemins résolus différents) ne se monte pas sans privilèges : le contrôle
//! par le numéro de fichier n'est pas couvert ici.

#[path = "common/binaire.rs"]
mod binaire;

use std::path::Path;

use kesh_api::demarrage::verifier_dossiers_distincts;

/// Secret JWT valide : sans lui, la configuration serait refusée avant.
const SECRET: &str = "0123456789abcdef0123456789abcdef-120-7c";

fn verifier(inbox: &Path, documents: &str) -> Result<(), String> {
    verifier_dossiers_distincts(inbox.to_str().unwrap(), documents).map_err(|e| e.to_string())
}

/// Même dossier écrit autrement : `/` final, `..`, lien symbolique dans un sens
/// puis dans l'autre, avant même que le dossier existe. Le message nomme les
/// deux variables.
#[test]
fn le_meme_dossier_est_refuse_sous_toutes_ses_ecritures() {
    let racine = tempfile::tempdir().unwrap();
    let r = racine.path();
    let dossier = r.join("commun");
    let vers = r.join("lien");
    // Lien pendant : `commun` n'existe pas encore, le contrôle le crée.
    std::os::unix::fs::symlink(&dossier, &vers).unwrap();

    for (inbox, documents) in [
        (vers.clone(), dossier.display().to_string()),
        (dossier.clone(), vers.display().to_string()),
        (dossier.clone(), dossier.display().to_string()),
        (dossier.clone(), format!("{}/", dossier.display())),
        (dossier.clone(), format!("{}/../commun", dossier.display())),
    ] {
        let Err(message) = verifier(&inbox, &documents) else {
            panic!("{} et {documents} : refus attendu", inbox.display());
        };
        for nom in ["KESH_INBOX_DIR", "KESH_DOCUMENTS_DIR"] {
            assert!(message.contains(nom), "{nom} attendu : {message}");
        }
    }
}

/// Lien pendant dans l'autre sens : le dossier des documents est un lien vers
/// un dossier d'import qui n'existe pas encore.
#[test]
fn un_lien_vers_un_dossier_d_import_absent_est_refuse() {
    let racine = tempfile::tempdir().unwrap();
    let inbox = racine.path().join("inbox");
    let documents = racine.path().join("documents");
    std::os::unix::fs::symlink(&inbox, &documents).unwrap();
    assert!(verifier(&inbox, documents.to_str().unwrap()).is_err());
}

/// Le sous-dossier `failed/` du dossier d'import, que l'utilisateur vide à la
/// main, n'est pas non plus un dossier de documents (revue P2, L2).
#[test]
fn le_sous_dossier_failed_est_refuse() {
    let racine = tempfile::tempdir().unwrap();
    let inbox = racine.path().join("inbox");
    let failed = inbox.join("failed");
    assert!(verifier(&inbox, failed.to_str().unwrap()).is_err());
    let lien = racine.path().join("documents");
    std::os::unix::fs::symlink(&failed, &lien).unwrap();
    assert!(verifier(&inbox, lien.to_str().unwrap()).is_err());
}

/// Deux dossiers distincts passent, et sont créés. L'un dans l'autre aussi :
/// l'import ne lit que les fichiers posés directement dans son dossier.
#[test]
fn deux_dossiers_distincts_passent_meme_imbriques() {
    let racine = tempfile::tempdir().unwrap();
    let r = racine.path();
    for (inbox, documents) in [
        (r.join("inbox"), r.join("documents")),
        (r.join("a"), r.join("a/documents")),
        (r.join("b/inbox"), r.join("b")),
    ] {
        assert_eq!(verifier(&inbox, documents.to_str().unwrap()), Ok(()));
        assert!(inbox.is_dir() && documents.is_dir(), "créés");
    }
}

/// Dossiers impossibles à créer (leur parent est un fichier) : distincts, ils
/// n'arrêtent pas le démarrage ; identiques, si.
#[test]
fn des_dossiers_impossibles_a_creer_se_comparent_par_leur_chemin() {
    let racine = tempfile::tempdir().unwrap();
    let fichier = racine.path().join("fichier");
    std::fs::write(&fichier, b"x").unwrap();
    let (a, b) = (fichier.join("a"), fichier.join("b"));
    assert_eq!(verifier(&a, b.to_str().unwrap()), Ok(()));
    assert!(verifier(&a, &format!("{}/", a.display())).is_err());
}

/// Câblage : le **binaire** s'arrête sur ce refus, avant de toucher à la base.
#[test]
fn le_binaire_refuse_de_demarrer_sur_un_dossier_commun() {
    let racine = tempfile::tempdir().unwrap();
    let commun = racine.path().join("commun");
    let sortie = binaire::lancer_binaire(&[
        (
            "DATABASE_URL",
            "mysql://kesh:factice@kesh-120-7c.invalid/kesh",
        ),
        ("KESH_JWT_SECRET", SECRET),
        ("KESH_HOST", "127.0.0.1"),
        ("KESH_INBOX_DIR", commun.to_str().unwrap()),
        ("KESH_DOCUMENTS_DIR", commun.to_str().unwrap()),
    ]);
    let texte = binaire::texte(&sortie);
    assert_eq!(sortie.status.code(), Some(1), "{texte}");
    for attendu in [
        "Erreur de configuration",
        "KESH_INBOX_DIR",
        "KESH_DOCUMENTS_DIR",
    ] {
        assert!(texte.contains(attendu), "« {attendu} » attendu : {texte}");
    }
    assert!(
        !texte.contains("Base de données"),
        "le refus précède la connexion : {texte}"
    );
}
