//! Story tva1-1a (AC-18) — les libellés du jeu suisse et des taux 2018-2023
//! existent dans les quatre locales, et le texte de chaque clé de taux porte
//! **son** taux, dans la graphie de sa locale (virgule en `fr-CH` et `it-CH`,
//! point en `de-CH` et `en-CH`).
//!
//! Ce test refuse la réutilisation d'une clé des taux de 2024, dont le texte
//! porte 8.10, 3.80 ou 2.60 : un taux de 7.70 s'afficherait alors « 8,10 % ».

use std::collections::HashMap;
use std::path::PathBuf;

use kesh_core::accounting::vat_codes::{JEU_SUISSE, TAUX_SUISSES_2018_2023};

/// `(locale, séparateur décimal)`.
const LOCALES: [(&str, char); 4] = [
    ("fr-CH", ','),
    ("de-CH", '.'),
    ("it-CH", ','),
    ("en-CH", '.'),
];

/// Les messages simples d'un catalogue : `clé = valeur` sur une ligne.
fn catalogue(locale: &str) -> HashMap<String, String> {
    let chemin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("kesh-i18n/locales")
        .join(locale)
        .join("messages.ftl");
    let texte = std::fs::read_to_string(&chemin).unwrap();
    texte
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with(' '))
        .filter_map(|l| l.split_once(" = "))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

#[test]
fn chaque_cle_du_jeu_existe_dans_les_quatre_locales() {
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        for c in JEU_SUISSE {
            // Story 81-1c (AC-14, C-1c-19) : le nom clair ET la description.
            for cle in [c.label_key, c.description_key] {
                let v = cat
                    .get(cle)
                    .unwrap_or_else(|| panic!("{locale} : clé {cle} absente"));
                assert!(!v.is_empty(), "{locale} : {cle} vide");
            }
            let v = &cat[c.label_key];
            assert!(!v.is_empty(), "{locale} : {} vide", c.label_key);
        }
        for t in TAUX_SUISSES_2018_2023 {
            assert!(
                cat.contains_key(t.label_key),
                "{locale} : clé {} absente",
                t.label_key
            );
        }
    }
}

/// Story 81-1c (AC-11, C-1c-5) — les clés `vat-code-std-…` des catalogues sont
/// exactement celles du jeu définitif : les anciennes (`vat-code-std-vn` …
/// `vat-code-std-420`) sont retirées.
#[test]
fn les_cles_du_jeu_sont_celles_du_jeu_definitif() {
    let attendues: std::collections::BTreeSet<&str> = JEU_SUISSE
        .iter()
        .flat_map(|c| [c.label_key, c.description_key])
        .collect();
    // Deux clés par code : 29 codes depuis la Story 83-4a.
    assert_eq!(attendues.len(), 58);
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        let lues: std::collections::BTreeSet<&str> = cat
            .keys()
            .map(String::as_str)
            .filter(|k| k.starts_with("vat-code-std-"))
            .collect();
        assert_eq!(lues, attendues, "{locale}");
    }
}

#[test]
fn chaque_cle_de_taux_porte_son_taux_dans_la_graphie_de_sa_locale() {
    for (locale, sep) in LOCALES {
        let cat = catalogue(locale);
        for t in TAUX_SUISSES_2018_2023 {
            let attendu = t.rate().to_string().replace('.', &sep.to_string());
            let texte = &cat[t.label_key];
            assert!(
                texte.starts_with(&attendu),
                "{locale} : {} = « {texte} », attendu le taux {attendu}",
                t.label_key
            );
        }
    }
}

#[test]
fn les_cles_de_taux_2018_ne_sont_pas_celles_de_2024() {
    for t in TAUX_SUISSES_2018_2023
        .iter()
        .filter(|t| t.rate_centiemes > 0)
    {
        assert!(
            t.label_key.ends_with("-2018"),
            "{} : clé propre aux taux 2018-2023 attendue",
            t.label_key
        );
    }
}
