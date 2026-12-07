//! Story 94-5 (#1760, D9) — sondes de l'outil lexical partagé `lexique` : la forme des
//! items `#[cfg(test)]` et les chaînes brutes d'octets (`br"…"`).
//!
//! Elles vivent **dans ce seul binaire** : `lexique/mod.rs` est inclus par `#[path]` dans
//! six binaires de test, et des sondes écrites dedans tourneraient autant de fois.
//!
//! Chaque sonde part de texte construit (un cas qui rougit si l'outil retombe dans son
//! défaut : un `#[cfg(test)] mod x;` masquait tout jusqu'à la `{` suivante), puis le test
//! des **items réels** range chaque `#[cfg(test)]` de `crates/*/src` dans une forme
//! connue : aucun ne reste « autre ».

#[path = "lexique/mod.rs"]
mod lexique;

use lexique::{FormeItem, blocs_de_test, decouper, item_de_test, racine_crates, sources};

/// La source dont les items `#[cfg(test)]` sont remplacés par des espaces (masque, comme
/// pour les gardes lexicales).
fn sans_tests(source: &str) -> String {
    let (_, masque) = decouper(source);
    let blocs = blocs_de_test(&masque);
    let mut m = masque.into_bytes();
    for (de, a) in blocs {
        for x in m.iter_mut().take(a + 1).skip(de) {
            if *x != b'\n' {
                *x = b' ';
            }
        }
    }
    String::from_utf8(m).unwrap()
}

/// Le code de production reste lu, l'item de test disparaît.
fn controle(source: &str, retire: &str, reste: &str) {
    let lu = sans_tests(source);
    assert!(
        !lu.contains(retire),
        "« {retire} » devait être retiré : {lu}"
    );
    assert!(lu.contains(reste), "« {reste} » devait rester lu : {lu}");
}

#[test]
fn un_item_sans_accolades_ne_masque_rien() {
    // Le défaut de #1760 : `mod x;` masquait jusqu'à la `{` suivante.
    controle(
        "#[cfg(test)]\nmod essai;\npub mod prod;\nfn code() { PROD_A(1); }\n",
        "mod essai",
        "PROD_A(1)",
    );
    controle(
        "#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\nfn code() { PROD_B(1); }\n",
        "x_tests",
        "PROD_B(1)",
    );
    controle(
        "#[cfg(test)]\npub(crate) mod synthetique;\nfn code() { PROD_C(1); }\n",
        "synthetique",
        "PROD_C(1)",
    );
    controle(
        "#[cfg(test)]\nuse a::{b, c};\nfn code() { PROD_D(1); }\n",
        "use a",
        "PROD_D(1)",
    );
    controle(
        "#[cfg(test)]\nconst X: [u8; 2] = [1, 2];\nfn code() { PROD_E(1); }\n",
        "const X",
        "PROD_E(1)",
    );
    controle(
        "#[cfg(test)]\npub(crate) const P: &[(u32, u32)] = &[\n    (1, 2),\n];\nfn code() { PROD_F(1); }\n",
        "(1, 2)",
        "PROD_F(1)",
    );
}

#[test]
fn un_item_a_accolades_est_retire_entier_et_la_suite_reste_lue() {
    controle(
        "#[cfg(test)]\npub(crate) mod test_helpers {\n    fn t() { TEST_A(1); }\n}\nfn code() { PROD_G(1); }\n",
        "TEST_A(1)",
        "PROD_G(1)",
    );
    controle(
        "#[cfg(test)]\nmod x { fn t() { TEST_B(1); } }\nfn code() { PROD_H(1); }\n",
        "TEST_B(1)",
        "PROD_H(1)",
    );
    controle(
        "#[cfg(test)]\nfn f() -> [u8; 3] { TEST_C(1); [0; 3] }\nfn code() { PROD_I(1); }\n",
        "TEST_C(1)",
        "PROD_I(1)",
    );
    controle(
        "struct S {\n    #[cfg(test)]\n    fn d(&self) { TEST_D(1); }\n    fn p(&self) { PROD_J(1); }\n}\n",
        "TEST_D(1)",
        "PROD_J(1)",
    );
}

#[test]
fn une_chaine_brute_d_octets_est_lue_comme_brute() {
    // `br"\"` : l'antislash final n'échappe rien ; la `{` qui suit n'est pas dans la chaîne.
    let (litteraux, masque) =
        decouper("fn f() { let _ = br\"\\\"; X(1) }\nfn g() { let _ = br#\"}\"#; X(2) }\n");
    assert_eq!(litteraux.len(), 2, "deux littéraux bruts attendus");
    assert!(
        masque.contains("X(1)") && masque.contains("X(2)"),
        "{masque}"
    );
    assert_eq!(
        masque.matches('{').count(),
        masque.matches('}').count(),
        "{masque}"
    );
    // Un identifiant qui finit par `b` n'ouvre pas une chaîne brute.
    let (litteraux, _) = decouper("fn f() { let ab = 1; let _ = ab; let r = 2; }\n");
    assert!(litteraux.is_empty());
}

/// Les `#[cfg(test)]` de `crates/*/src` (hors commentaires et chaînes), avec leur forme.
fn items_reels() -> Vec<(String, usize, FormeItem)> {
    let mut chemins = Vec::new();
    for c in std::fs::read_dir(racine_crates()).unwrap() {
        let c = c.unwrap().path();
        if c.is_dir() && c.join("src").is_dir() {
            sources(&c.join("src"), &mut chemins);
        }
    }
    chemins.sort();
    let mut out = Vec::new();
    for p in chemins {
        let source = std::fs::read_to_string(&p).unwrap();
        let (_, masque) = decouper(&source);
        let rel = p
            .strip_prefix(racine_crates())
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let mut depuis = 0;
        while let Some(n) = masque[depuis..].find("#[cfg(test)]") {
            let pos = depuis + n;
            depuis = pos + "#[cfg(test)]".len();
            let (forme, _) = item_de_test(&masque, depuis)
                .unwrap_or_else(|| panic!("{rel} : item de test sans fin"));
            let ligne = source[..pos].matches('\n').count() + 1;
            out.push((rel.clone(), ligne, forme));
        }
    }
    out
}

/// Preuve sur les items réels : chaque `#[cfg(test)]` de `crates/*/src` se range dans une
/// forme connue (aucun ne reste « autre »), et les formes qui avaient posé #1760 sont celles
/// que l'on croit.
#[test]
fn chaque_item_de_test_des_sources_se_range_dans_une_forme_connue() {
    let items = items_reels();
    assert!(items.len() > 200, "anti-muet : {} items lus", items.len());
    let inconnus: Vec<String> = items
        .iter()
        .filter(|(_, _, f)| *f == FormeItem::Inconnue)
        .map(|(f, l, _)| format!("{f}:{l}"))
        .collect();
    assert!(
        inconnus.is_empty(),
        "items de test d'une forme inconnue : {inconnus:#?}"
    );
    let attendus: [(&str, usize, FormeItem); 15] = [
        ("kesh-report/src/lib.rs", 31, FormeItem::ModSansCorps),
        (
            "kesh-api/src/pre_upgrade_backup.rs",
            431,
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/exchange_rates/parse.rs",
            735,
            FormeItem::ModSansCorps,
        ),
        (
            "kesh-core/src/bank_imports/manual.rs",
            814,
            FormeItem::ModSansCorps,
        ),
        ("kesh-api/src/qr_decode.rs", 22, FormeItem::ModSansCorps),
        (
            "kesh-api/src/auth/bootstrap.rs",
            47,
            FormeItem::ModSansCorps,
        ),
        ("kesh-api/src/config.rs", 1660, FormeItem::ModAvecCorps),
        ("kesh-api/src/auth/jwt.rs", 83, FormeItem::Fonction),
        ("kesh-api/src/auth/jwt.rs", 171, FormeItem::Fonction),
        (
            "kesh-api/src/routes/invoice_email.rs",
            1074,
            FormeItem::Fonction,
        ),
        (
            "kesh-api/src/routes/invoice_email.rs",
            1080,
            FormeItem::Fonction,
        ),
        ("kesh-db/src/post_restore.rs", 823, FormeItem::Fonction),
        ("kesh-db/src/post_restore.rs", 874, FormeItem::Fonction),
        ("kesh-qrbill/src/texte.rs", 110, FormeItem::ConstOuStatic),
        ("kesh-qrbill/src/texte.rs", 120, FormeItem::Fonction),
    ];
    for (fichier, ligne, forme) in attendus {
        let vu = items
            .iter()
            .find(|(f, l, _)| f == fichier && *l == ligne)
            .unwrap_or_else(|| panic!("{fichier}:{ligne} : pas de #[cfg(test)] lu"));
        assert_eq!(vu.2, forme, "{fichier}:{ligne}");
    }
    assert!(
        items
            .iter()
            .any(|(f, _, forme)| f == "kesh-qrbill/src/pdf.rs" && *forme == FormeItem::Fonction),
        "kesh-qrbill/src/pdf.rs : `fn lignes_adresse` sous #[cfg(test)]"
    );
}
