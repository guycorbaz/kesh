//! Garde des verrous de compte des gestes de rapprochement — Epic 121 (#1851).
//!
//! `with_account_lock` rend le verrou du compte **avant** le commit de son
//! appelant : un geste qui attendait lit alors un état d'avant le commit, et la
//! même transaction bancaire peut recevoir deux écritures. Les gestes de
//! `routes/reconciliation.rs` prennent donc les variantes `…_past_commit`.
//!
//! La course ne se provoque pas à coup sûr dans un essai ; cette garde lit la
//! source. **Angle mort** : elle ne lit que ce fichier, et ne voit pas un appel
//! passé par une fonction d'un autre module.

use std::path::Path;

/// Les verrous rendus avant le commit, interdits aux gestes de rapprochement.
const RENDUS_AVANT_LE_COMMIT: [&str; 2] = ["with_account_lock", "with_account_locks"];

/// Les lignes de code (commentaires écartés) qui nomment un verrou interdit.
fn sites(source: &str) -> Vec<String> {
    source
        .lines()
        .enumerate()
        .filter(|(_, ligne)| {
            let code = ligne.split("//").next().unwrap_or_default();
            code.split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|mot| RENDUS_AVANT_LE_COMMIT.contains(&mot))
        })
        .map(|(i, ligne)| format!("{} : {}", i + 1, ligne.trim()))
        .collect()
}

#[test]
fn les_gestes_de_rapprochement_rendent_leur_verrou_apres_le_commit() {
    let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/routes/reconciliation.rs");
    let source = std::fs::read_to_string(&chemin).expect("lire reconciliation.rs");
    assert!(
        source.contains("with_account_lock_past_commit("),
        "la garde ne lit plus les gestes de rapprochement"
    );
    let trouves = sites(&source);
    assert!(
        trouves.is_empty(),
        "verrou rendu avant le commit (#1851) ; prendre la variante `_past_commit` :\n{}",
        trouves.join("\n")
    );
}

#[test]
fn la_garde_voit_un_verrou_interdit() {
    assert_eq!(sites("let r = with_account_lock(&mut tx, 1);").len(), 1);
    assert_eq!(
        sites("use kesh_reconciliation::{with_account_locks, X};").len(),
        1
    );
    assert!(sites("with_account_lock_past_commit(&mut tx, 1);").is_empty());
    assert!(sites("/// comme `with_account_lock`").is_empty());
}
