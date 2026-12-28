//! Story 120-7a (#2284) — garde de source : tout nom de fichier **reçu** passe
//! par `document_storage::nettoyer_le_nom` (ou `nom_de_la_piece`, qui l'emploie),
//! pour qu'il se lise dans l'ordre de ses caractères et ne cache pas sa vraie
//! extension.
//!
//! **Deux inventaires clos**, lus sur la source assainie
//! (`common/source_assainie.rs`) :
//!
//! 1. chaque `.file_name()` de la production de `kesh-api`, par fichier et par
//!    nombre. Un site neuf ou disparu fait rougir ; chaque fichier non exempté
//!    emploie l'une des deux fonctions, hors de ses `use` ;
//! 2. les noms d'entrées de zip : leurs deux lectures, `.name()` (`zip_read.rs`,
//!    relevés de Wise) et `.file_names()` (`admin_backup/import.rs`, sauvegarde),
//!    et `zip_read::entry_name`, par où passe tout ce qui s'en montre ou s'en
//!    enregistre ; dans `import.rs`, les variables que capture une chaîne.
//!
//! **Hors relevé, les tests** : les modules `#[cfg(test)]`, masqués, et
//! `pre_upgrade_backup/tests.rs`, fichier de tests entier.
//!
//! ⚠️ **Angles morts** : un nom recopié dans une variable d'un autre nom ;
//! `field.file_name` passé comme fonction (`.and_then(Field::file_name)`) ;
//! `{}` suivi d'une valeur brute dans un message d'`import.rs` ; et,
//! dans un fichier à plusieurs sites, lequel est nettoyé (aucun n'en a deux
//! aujourd'hui). La valeur enregistrée est prouvée par les tests d'import.

#[path = "common/source_assainie.rs"]
mod assainissement;

use std::collections::BTreeMap;

use assainissement::{collecter, racine_crates, source_assainie};

/// Fichier entier de tests, sans `#[cfg(test)]` qui le masque.
const FICHIER_DE_TESTS: &str = "pre_upgrade_backup/tests.rs";

/// Les fichiers qui lisent un nom de fichier reçu : (chemin sous
/// `kesh-api/src`, nombre de `.file_name()`, motif d'exemption).
const LECTURES: [(&str, usize, Option<&str>); 7] = [
    (
        "auto_backup.rs",
        1,
        Some("le nom d'une sauvegarde que Kesh a écrite"),
    ),
    ("inbox_import.rs", 1, None),
    ("routes/bank_imports.rs", 1, None),
    ("routes/journal_entry_documents.rs", 1, None),
    ("routes/provider_imports.rs", 1, None),
    (
        "routes/vat_return_documents.rs",
        1,
        Some("dépôt de TVA, laissé au contributeur (#2284, #2287)"),
    ),
    ("routes/wise_imports.rs", 1, None),
];

/// Les variables qu'une chaîne d'`admin_backup/import.rs` capture : (capture,
/// nombre, pourquoi elle ne cite rien d'inconnu).
const CAPTURES_DE_L_IMPORT: [(&str, usize, &str); 5] = [
    (
        "e",
        12,
        "une erreur ; `errors.rs` journalise le détail en `{:?}`",
    ),
    (
        "nom",
        10,
        "construit d'une table de l'inventaire ou d'une pièce au nom validé",
    ),
    (
        "t",
        2,
        "une clé de comparaison, puis une table de l'inventaire",
    ),
    ("table", 6, "déjà comparée à l'inventaire"),
    ("total", 1, "un nombre d'octets"),
];

fn lire(relatif: &str) -> String {
    let chemin = racine_crates().join("kesh-api/src").join(relatif);
    std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("lire {} : {e}", chemin.display()))
}

/// Les lectures d'un nom de fichier dans une source.
fn lectures(brut: &str) -> usize {
    source_assainie(brut).matches(".file_name()").count()
}

/// Vrai si la source emploie l'une des deux fonctions **hors de ses `use`**.
fn nettoie(brut: &str) -> bool {
    let source = source_assainie(brut);
    let mut dans_un_use = false;
    source.lines().any(|ligne| {
        let l = ligne.trim();
        if l.starts_with("use ") || l.starts_with("pub use ") {
            dans_un_use = true;
        }
        let compte =
            !dans_un_use && (l.contains("nettoyer_le_nom") || l.contains("nom_de_la_piece"));
        if dans_un_use && l.ends_with(';') {
            dans_un_use = false;
        }
        compte
    })
}

#[test]
fn les_lectures_d_un_nom_de_fichier_sont_un_ensemble_clos() {
    let src = racine_crates().join("kesh-api/src");
    let mut fichiers = Vec::new();
    collecter(&src, &mut fichiers);
    assert!(fichiers.len() > 100, "le balayage lit la production");
    let mut releve = BTreeMap::new();
    for f in fichiers {
        let relatif = f
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let n = lectures(&std::fs::read_to_string(&f).unwrap());
        if n > 0 && relatif != FICHIER_DE_TESTS {
            releve.insert(relatif, n);
        }
    }
    let attendu: BTreeMap<String, usize> = LECTURES
        .iter()
        .map(|(f, n, _)| (f.to_string(), *n))
        .collect();
    assert_eq!(
        releve, attendu,
        "un `.file_name()` neuf passe par `document_storage::nettoyer_le_nom`, puis s'inscrit ici \
         (#2284) ; un site disparu s'en retire"
    );
}

#[test]
fn chaque_fichier_non_exempte_nettoie_le_nom() {
    for (fichier, _, exemption) in LECTURES {
        match exemption {
            None => assert!(
                nettoie(&lire(fichier)),
                "{fichier} lit un nom de fichier sans `nettoyer_le_nom` ni `nom_de_la_piece`"
            ),
            // Une exemption devenue inutile se retire.
            Some(motif) => assert!(!nettoie(&lire(fichier)), "{fichier} : {motif}"),
        }
    }
}

#[test]
fn les_noms_d_entrees_de_zip_passent_par_entry_name() {
    let zip = source_assainie(&lire("zip_read.rs"));
    assert_eq!(
        zip.matches(".name()").count(),
        1,
        "une seule lecture du nom d'une entrée de zip"
    );
    let wise = source_assainie(&lire("routes/wise_imports.rs"));
    // Tout ce qui sort de `zip_read` : l'entrée refusée, l'ignorée, la lue.
    for site in [
        "refusal.entry.as_deref().map(entry_name)",
        "entry_name(entry)",
        "entry_name(&csv.name)",
    ] {
        assert_eq!(wise.matches(site).count(), 1, "{site}");
    }
    assert_eq!(wise.matches("refusal.entry").count(), 1);
    assert_eq!(wise.matches("csv.name").count(), 1);
    assert_eq!(wise.matches("entry_name").count(), 4, "import et sites");
    let corps = zip
        .split("fn entry_name(")
        .nth(1)
        .and_then(|s| s.split("\n}").next())
        .expect("entry_name");
    assert!(corps.contains("is_hidden_in_line"), "{corps}");
}

/// Une sauvegarde importée : l'inventaire de ses entrées se lit en un seul
/// endroit, et ses trois refus citent le nom par `entry_name`. Le nom brut sert
/// aux seules comparaisons.
#[test]
fn les_noms_d_entrees_d_une_sauvegarde_passent_par_entry_name() {
    let src = racine_crates().join("kesh-api/src");
    let mut fichiers = Vec::new();
    collecter(&src, &mut fichiers);
    let lecteurs: Vec<String> = fichiers
        .iter()
        .filter(|f| source_assainie(&std::fs::read_to_string(f).unwrap()).contains(".file_names()"))
        .map(|f| {
            f.strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .filter(|f| f != FICHIER_DE_TESTS)
        .collect();
    assert_eq!(lecteurs, ["admin_backup/import.rs"]);
    let import = source_assainie(&lire("admin_backup/import.rs"));
    assert_eq!(import.matches(".file_names()").count(), 1);
    assert_eq!(import.matches("entry_name(nom)").count(), 3, "les refus");
    assert_eq!(import.matches("entry_name(table)").count(), 1);
    assert_eq!(import.matches("entry_name(bad)").count(), 1);
}

/// Les variables capturées dans une chaîne (`{nom}`, `{nom:?}`).
fn captures(source: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for morceau in source.split('{').skip(1) {
        let Some((dedans, _)) = morceau.split_once('}') else {
            continue;
        };
        let (nom, forme) = dedans.split_once(':').unwrap_or((dedans, ""));
        let identifiant = nom.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
            && nom.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !forme.contains(char::is_whitespace);
        if identifiant {
            *out.entry(dedans.to_string()).or_default() += 1;
        }
    }
    out
}

/// Une valeur du manifeste citée brute (`'{table}'`, `{bad}`) échappait au
/// compte d'`entry_name` : les captures d'`import.rs` sont un ensemble clos.
#[test]
fn les_valeurs_citees_par_l_import_d_une_sauvegarde_sont_un_ensemble_clos() {
    let releve = captures(&source_assainie(&lire("admin_backup/import.rs")));
    let attendu: BTreeMap<String, usize> = CAPTURES_DE_L_IMPORT
        .iter()
        .map(|(c, n, _)| (c.to_string(), *n))
        .collect();
    assert_eq!(
        releve, attendu,
        "une valeur venue de l'archive se cite par `entry_name`, ou en `{{:?}}` (#2284)"
    );
}

#[test]
fn sondes_de_l_extracteur() {
    assert_eq!(lectures("fn f() { let n = field\n    .file_name()\n; }"), 1);
    assert_eq!(lectures("// field.file_name()\nfn f() {}"), 0);
    assert_eq!(
        lectures("#[cfg(test)]\nmod tests {\n    fn t() { e.file_name(); }\n}\nfn f() {}"),
        0
    );
    assert!(nettoie("fn f() {\n    x.and_then(nettoyer_le_nom)\n}"));
    assert!(!nettoie(
        "use crate::document_storage::{\n    nettoyer_le_nom,\n};\nfn f() {}"
    ));
    assert!(!nettoie("use a::nom_de_la_piece;\nfn f() {}"));
    assert_eq!(
        captures("fn f() { g(\"a {bad} {x:?} {} {:?}\"); if y {z} }"),
        BTreeMap::from([("bad".into(), 1), ("x:?".into(), 1), ("z".into(), 1)])
    );
}
