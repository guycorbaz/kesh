//! Story 70-1a (#1832, AC-7, F1) — **la garde du miroir `products.unit_price`**.
//!
//! Le prix d'un article à une date se lit dans son historique daté
//! (`product_prices`) ; la colonne `products.unit_price` n'en est que le miroir,
//! et **aucun code ne la lit pour fixer un prix**. Côté Rust, la garde est
//! **structurelle** : le champ de l'entité s'appelle `unit_price_mirror`, et le
//! compilateur désigne chaque lecteur. Ce test garde le **SQL** : en dehors du
//! dépôt des produits, aucune requête de `crates/*/src` qui porte sur la table
//! `products` ne nomme `unit_price`, sauf les sites de la liste close
//! [`SITES_ADMIS`], chacun avec son motif.
//!
//! **Le détecteur part du symptôme** : toute occurrence de `FROM`, `JOIN`,
//! `UPDATE` ou `INTO` suivie de `products` (insensible à la casse) dans un
//! fichier `.rs` ou `.sql` de `crates/*/src` ; la requête est la fenêtre de
//! texte qui l'entoure, bornée par le `"` ou le `;` le plus proche de chaque
//! côté. Une **sonde positive** vérifie qu'il voit bien les lectures du dépôt
//! des produits.
//!
//! **Angles morts assumés** : un nom de table construit à l'exécution
//! (`format!("FROM {table}")`) ; une requête qui nomme `unit_price` à plus d'un
//! littéral de distance de son `FROM products` (une requête coupée en plusieurs
//! littéraux concaténés par `concat!` ou un `QueryBuilder`) — le dépôt des
//! produits, seul à bâtir ses requêtes ainsi, est hors du périmètre gardé.

use std::path::{Path, PathBuf};

use regex::Regex;

/// Le dépôt des produits : il tient le miroir, il le lit et l'écrit.
const PROPRIETAIRE: &str = "kesh-db/src/repositories/products.rs";

/// Les sites admis hors du dépôt, avec leur motif.
const SITES_ADMIS: &[(&str, &str)] = &[
    (
        "kesh-db/src/test_fixtures.rs",
        "ÉCRIT le prix d'un article semé (INSERT), avec sa première entrée d'historique ; \
         ne lit pas le miroir.",
    ),
    (
        "kesh-db/src/post_restore/20261202000001_product_prices.sql",
        "La reprise de l'historique : un article SANS entrée reçoit son prix courant, \
         lu dans la colonne — la seule source avant que l'historique n'existe (F3).",
    ),
];

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .to_path_buf()
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read_dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("rs") | Some("sql")
        ) {
            out.push(path);
        }
    }
}

/// Les fichiers de `crates/*/src` dont une requête sur `products` nomme
/// `unit_price`, chemin relatif à `crates/`.
fn sites_qui_lisent_le_prix() -> Vec<String> {
    let crates = crates_dir();
    let table = Regex::new(r"(?i)\b(FROM|JOIN|UPDATE|INTO)\s+products\b").unwrap();
    let mut fichiers = Vec::new();
    for krate in std::fs::read_dir(&crates).expect("crates/") {
        let src = krate.expect("crate").path().join("src");
        if src.is_dir() {
            sources(&src, &mut fichiers);
        }
    }
    let mut sites = Vec::new();
    for f in fichiers {
        let texte = std::fs::read_to_string(&f).expect("lecture");
        let lit_le_prix = table.find_iter(&texte).any(|m| {
            let avant = texte[..m.start()].rfind(['"', ';']).map_or(0, |i| i + 1);
            let apres = texte[m.end()..]
                .find(['"', ';'])
                .map_or(texte.len(), |i| m.end() + i);
            texte[avant..apres].contains("unit_price")
        });
        if lit_le_prix {
            sites.push(
                f.strip_prefix(&crates)
                    .expect("sous crates/")
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    sites.sort();
    sites
}

#[test]
fn aucune_requete_hors_du_depot_ne_lit_le_miroir() {
    let sites = sites_qui_lisent_le_prix();

    // Sonde positive : le détecteur voit les requêtes du dépôt des produits.
    assert!(
        sites.iter().any(|s| s == PROPRIETAIRE),
        "sonde positive : le détecteur doit voir {PROPRIETAIRE} — sinon il ne voit rien. \
         Relevé : {sites:?}"
    );

    let hors_liste: Vec<&String> = sites
        .iter()
        .filter(|s| *s != PROPRIETAIRE && !SITES_ADMIS.iter().any(|(f, _)| f == s))
        .collect();
    assert!(
        hors_liste.is_empty(),
        "requêtes sur `products` qui nomment `unit_price` hors du dépôt des produits : \
         {hors_liste:?}. Le prix d'un article se lit dans `product_prices` \
         (`kesh_core::products::price_at`), jamais dans le miroir (Story 70-1a, F1)."
    );

    // Aucune exemption périmée.
    for (f, motif) in SITES_ADMIS {
        assert!(!motif.trim().is_empty(), "{f} : motif vide");
        assert!(
            sites.iter().any(|s| s == f),
            "{f} : admis, mais le détecteur ne l'y voit plus — exemption périmée"
        );
    }
}
