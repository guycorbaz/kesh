//! Garde de source — Story 89-1 (#1873, #1913, M-3, AC 22, B3-P1 MEDIUM-5) : les deux
//! prédicats des lots de paiement sont **écrits une seule fois**.
//!
//! - `pb.status = 'generated'` n'apparaît qu'une fois dans `crates/*/src` hors tests :
//!   dans `OPEN_BATCH_LINE_SQL` (« une ligne non libérée d'un lot `generated` ») ;
//! - `pb.status IN (` n'apparaît qu'une fois : dans `HOLDING_BATCH_LINE_SQL` (« une ligne
//!   qui retient sa facture ») ;
//! - `status = 'generated'` sans `pb.` n'apparaît qu'aux sites **de niveau lot**, nommés
//!   par fonction : la clôture d'un compte bancaire (`close_in_tx`), l'écriture de statut
//!   de `confirm_batch` et la seule annulation d'un lot (`cancel_generated_in_tx`). La
//!   règle de restauration (`mark_restored_generated_or_confirmed_batches_unknown`, D4)
//!   n'y figure plus depuis la revue de code P3 (MEDIUM-1) : elle porte sur les lots
//!   `generated` **et** `confirmed` (`status IN ('generated', 'confirmed')`, niveau lot,
//!   sans `pb.`), littéral que cette garde ne vise pas. **Angle mort assumé** (revue de code P4, LOW-2) : un futur
//!   `status IN ('generated', …)` écrit ailleurs échappe à cette garde ; seul le test d'import réel
//!   (mutation M28) protège la restauration.
//!
//! Toute autre occurrence fait rougir la garde, qui nomme le fichier et la ligne. Les
//! espaces autour du `=` sont normalisés (`status='generated'` est vu). Sonde positive :
//! chaque constante doit être trouvée (un comptage nul échoue). Mutation M20 : réécrire à
//! un des sept sites le littéral au lieu de `OPEN_BATCH_LINE_SQL`.

use std::path::{Path, PathBuf};

/// Les sites de niveau lot admis pour `status = 'generated'` sans `pb.` :
/// `(fichier relatif à crates/, fonction englobante)`.
const SITES_DE_NIVEAU_LOT: &[(&str, &str)] = &[
    ("kesh-db/src/repositories/bank_accounts.rs", "close_in_tx"),
    (
        "kesh-db/src/repositories/payment_batches.rs",
        "confirm_batch",
    ),
    (
        "kesh-db/src/repositories/payment_batches.rs",
        "cancel_generated_in_tx",
    ),
];

fn racine_crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .to_path_buf()
}

/// Les `.rs` de production sous `dir` (récursif), hors `tests.rs` et dossiers `tests`.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entree in std::fs::read_dir(dir).expect("lecture du dossier") {
        let chemin = entree.expect("entrée").path();
        if chemin.is_dir() {
            if chemin.file_name().is_some_and(|n| n == "tests") {
                continue;
            }
            sources(&chemin, out);
        } else if chemin.extension().is_some_and(|e| e == "rs")
            && chemin.file_name().is_some_and(|n| n != "tests.rs")
        {
            out.push(chemin);
        }
    }
}

/// Le texte de production d'une source : coupé au premier module de test.
fn production(texte: &str) -> &str {
    match texte.find("#[cfg(test)]") {
        Some(p) => &texte[..p],
        None => texte,
    }
}

/// Les espaces autour de `=` dans `status = '…'` ramenés à un seul.
fn normaliser(ligne: &str) -> String {
    let mut s = ligne.to_string();
    for (de, a) in [
        ("status='", "status = '"),
        ("status ='", "status = '"),
        ("status= '", "status = '"),
    ] {
        s = s.replace(de, a);
    }
    s
}

/// La fonction (ou la constante) déclarée le plus près au-dessus de la ligne `n`.
fn declaration_englobante(lignes: &[&str], n: usize) -> String {
    for l in lignes[..=n].iter().rev() {
        let t = l.trim_start();
        for prefixe in [
            "pub async fn ",
            "async fn ",
            "pub fn ",
            "fn ",
            "pub const ",
            "const ",
        ] {
            if let Some(reste) = t.strip_prefix(prefixe) {
                let nom: String = reste
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                return nom;
            }
        }
    }
    "<hors fonction>".to_string()
}

/// `(fichier, ligne, déclaration englobante, motif)` pour chaque occurrence.
fn occurrences() -> Vec<(String, usize, String, &'static str)> {
    let racine = racine_crates();
    let mut fichiers = Vec::new();
    for krate in std::fs::read_dir(&racine).expect("crates/") {
        let src = krate.expect("crate").path().join("src");
        if src.is_dir() {
            sources(&src, &mut fichiers);
        }
    }
    assert!(
        fichiers.len() > 100,
        "balayage trop court ({})",
        fichiers.len()
    );
    fichiers.sort();
    let mut out = Vec::new();
    for f in fichiers {
        let texte = std::fs::read_to_string(&f).expect("source");
        let rel = f
            .strip_prefix(&racine)
            .expect("sous crates/")
            .display()
            .to_string();
        let lignes: Vec<&str> = production(&texte).lines().collect();
        for (n, ligne) in lignes.iter().enumerate() {
            if ligne.trim_start().starts_with("//") {
                continue;
            }
            let norm = normaliser(ligne);
            let decl = || declaration_englobante(&lignes, n);
            if norm.contains("pb.status = 'generated'") {
                out.push((rel.clone(), n + 1, decl(), "pb.status = 'generated'"));
            } else if norm.contains("status = 'generated'") {
                out.push((rel.clone(), n + 1, decl(), "status = 'generated'"));
            }
            if norm.contains("pb.status IN (") {
                out.push((rel.clone(), n + 1, decl(), "pb.status IN ("));
            }
        }
    }
    out
}

/// ⛔ AC 22 — les deux prédicats sont écrits une fois, les sites de niveau lot sont nommés.
#[test]
fn the_batch_line_predicates_are_written_once() {
    let occ = occurrences();
    let batches = "kesh-db/src/repositories/payment_batches.rs";

    let ouverts: Vec<_> = occ
        .iter()
        .filter(|o| o.3 == "pb.status = 'generated'")
        .collect();
    assert_eq!(
        ouverts.len(),
        1,
        "`pb.status = 'generated'` doit n'apparaître que dans OPEN_BATCH_LINE_SQL : {ouverts:#?}"
    );
    assert_eq!(
        (ouverts[0].0.as_str(), ouverts[0].2.as_str()),
        (batches, "OPEN_BATCH_LINE_SQL"),
        "sonde positive : la constante porte le littéral"
    );

    let retenus: Vec<_> = occ.iter().filter(|o| o.3 == "pb.status IN (").collect();
    assert_eq!(
        retenus.len(),
        1,
        "`pb.status IN (` doit n'apparaître que dans HOLDING_BATCH_LINE_SQL : {retenus:#?}"
    );
    assert_eq!(
        (retenus[0].0.as_str(), retenus[0].2.as_str()),
        (batches, "HOLDING_BATCH_LINE_SQL"),
        "sonde positive : la constante porte le littéral"
    );

    let hors_liste: Vec<_> = occ
        .iter()
        .filter(|o| o.3 == "status = 'generated'")
        .filter(|o| {
            !SITES_DE_NIVEAU_LOT
                .iter()
                .any(|(f, fonction)| o.0 == *f && o.2 == *fonction)
        })
        .collect();
    assert!(
        hors_liste.is_empty(),
        "`status = 'generated'` hors des sites de niveau lot nommés — employer \
         OPEN_BATCH_LINE_SQL ou HOLDING_BATCH_LINE_SQL : {hors_liste:#?}"
    );
    for (f, fonction) in SITES_DE_NIVEAU_LOT {
        assert!(
            occ.iter()
                .any(|o| o.3 == "status = 'generated'" && o.0 == *f && o.2 == *fonction),
            "site de niveau lot sans littéral (liste périmée) : {f} {fonction}"
        );
    }
}

/// La garde voit un littéral réécrit, espaces compris (sonde sur un texte construit).
#[test]
fn the_normalisation_sees_a_rewritten_literal() {
    assert!(normaliser("WHERE pb.status='generated'").contains("pb.status = 'generated'"));
    assert!(normaliser("WHERE status ='generated'").contains("status = 'generated'"));
    let lignes = ["pub const X: &str = \"\";", "fn ecrit() {", "  let q = 1;"];
    assert_eq!(declaration_englobante(&lignes, 2), "ecrit");
}
