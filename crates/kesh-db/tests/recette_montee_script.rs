//! Enveloppe le test shell de `scripts/recette-montee.sh`, pour qu'il tourne au gate
//! (`cargo test` / nextest) et en CI ; un test shell que rien ne lance serait muet.
//!
//! Le test vit dans `scripts/tests/recette-montee.test.sh` : un mini-dépôt jetable,
//! `docker`, `curl`, `mutool` et un binaire factices. Il ne lance ni conteneur ni serveur.
//! *(Story 33-10, #925 ; `mutool`, Story 49-1d, #1242.)*
//!
//! Le test shell se joue en **trois parties** (#2152), une par test Rust : chacune a sa propre
//! enveloppe de 600 s. Elles peuvent tourner ensemble (dossiers et ports propres à chaque copie).

use std::path::Path;
use std::process::Command;

#[test]
fn recette_montee_refuse_ce_qui_sort_de_son_perimetre_et_enchaine_ses_phases() {
    jouer_la_partie("1");
}

#[test]
fn recette_montee_compare_les_donnees_avant_et_apres() {
    jouer_la_partie("2");
}

#[test]
fn recette_montee_compare_les_rendus_et_joue_import_et_crochet() {
    jouer_la_partie("3");
}

/// Joue la partie `partie` du test shell (`1`, `2` ou `3`) et exige son résumé sans échec.
fn jouer_la_partie(partie: &str) {
    let test_script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/tests/recette-montee.test.sh");
    assert!(
        test_script.is_file(),
        "test shell introuvable : {}",
        test_script.display()
    );

    // Borné en mémoire et en durée, comme celui de `gate-ci.sh` (C-e334-54) : un processus de
    // fond resté vivant ou une relecture sans fin ne fige ni n'épuise la station.
    let output = Command::new("bash")
        .arg("-c")
        .arg(r#"ulimit -v 4000000 && exec timeout -k 10 600 bash "$0" "$1""#)
        .arg(&test_script)
        .arg(partie)
        .env_remove("KESH_DOCKER")
        .env_remove("KESH_CURL")
        // Story 49-1d (D9) : le test pose son `mutool` factice à chaque lancement.
        .env_remove("KESH_MUTOOL")
        .env_remove("RECETTE_RACINE_JETABLE")
        // Story 101-8 : le dossier des verrous de ports ne se réglait que pour le TP-1 du test ;
        // une valeur héritée fragmenterait l'espace des verrous sans bruit.
        .env_remove("KESH_RECETTE_TEST_VERROUS")
        .output()
        .expect("impossible de lancer bash");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "le test de recette-montee.sh (partie {partie}) a échoué ({}):\n{stdout}\n{stderr}",
        output.status
    );
    // La liste des contrôles, lisible avec `--nocapture` ou `--success-output`.
    println!("{stdout}");
    // Garde contre un test muet : le résumé final doit avoir été atteint.
    assert!(
        stdout.contains("aucune assertion en échec"),
        "le test shell n'a pas rendu son résumé :\n{stdout}\n{stderr}"
    );
}
