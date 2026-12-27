//! Story tva1-1a (AC-18) — les libellés du jeu suisse et des taux 2018-2023
//! existent dans les quatre locales, et le texte de chaque clé de taux porte
//! **son** taux, dans la graphie de sa locale (virgule en `fr-CH` et `it-CH`,
//! point en `de-CH` et `en-CH`).
//!
//! Ce test refuse la réutilisation d'une clé des taux de 2024, dont le texte
//! porte 8.10, 3.80 ou 2.60 : un taux de 7.70 s'afficherait alors « 8,10 % ».
//! Depuis la Story 85-4b, ces clés sont des gabarits (`{ $rate }`) : le test
//! exige le gabarit de la locale et l'absence de tout taux écrit en dur.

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
    // Deux clés par code : 30 codes depuis la Story 85-7a (C-0-17), 31 depuis la
    // Story 85-6b1 (`PSETRUE`).
    assert_eq!(attendues.len(), 62);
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

/// Story 85-4b (AC-18, C-4b-29) — les clés `product-vat-*` sont devenues des
/// gabarits : le taux n'est plus écrit dans le texte, il est passé par
/// `{ $rate }` depuis la donnée (`formatSwissRate`, virgule en `fr-CH`
/// seulement). Le défaut que ce test gardait — un taux de 7.70 affiché
/// « 8,10 % » par une clé de 2024 réutilisée — ne peut plus venir du texte : on
/// exige donc que chaque clé de taux commence par le gabarit « % » de sa locale
/// (`{ $rate } %` dans les quatre langues, espace ordinaire : Story 85-9, #2053)
/// et ne porte **aucun** taux écrit en dur.
#[test]
fn chaque_cle_de_taux_porte_son_taux_dans_la_graphie_de_sa_locale() {
    for (locale, _) in LOCALES {
        let cat = catalogue(locale);
        let gabarit = "{ $rate } %";
        for t in TAUX_SUISSES_2018_2023 {
            let texte = &cat[t.label_key];
            assert!(
                texte.starts_with(gabarit),
                "{locale} : {} = « {texte} », attendu le gabarit « {gabarit} »",
                t.label_key
            );
            let taux_en_dur = texte.as_bytes().windows(3).any(|w| {
                w[0].is_ascii_digit() && (w[1] == b'.' || w[1] == b',') && w[2].is_ascii_digit()
            });
            assert!(
                !taux_en_dur,
                "{locale} : {} = « {texte} », un taux est écrit en dur",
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

/// Story 85-9 (revue P1, M1) — les trois refus `VAT_RATE_NOT_VALID_AT_DATE`,
/// rendus en entier par le serveur dans chacune des quatre langues : le serveur
/// n'écrit que le nombre (`taux_court`), le gabarit pose « % » après
/// `{ $rates }` (forme de l'Epic 104). Le message porte donc **un seul** « % »,
/// précédé d'une espace : rougit sur « % % » (le serveur et le gabarit le
/// posent tous deux) comme sur un taux sans « % » (ni l'un ni l'autre).
///
/// Seul test de ce binaire à poser le catalogue global des messages
/// d'erreur : les autres ne lisent que les fichiers.
#[tokio::test]
async fn les_refus_de_taux_hors_vigueur_portent_un_seul_pourcent() {
    use axum::response::IntoResponse;
    use http_body_util::BodyExt;
    use kesh_db::errors::{DbError, VatRateBasis};
    use kesh_i18n::Locale;

    let bundle = std::sync::Arc::new(
        kesh_i18n::I18nBundle::load(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales"),
        )
        .expect("catalogues"),
    );
    let deux: Vec<rust_decimal::Decimal> = vec!["7.70".parse().unwrap(), "3.70".parse().unwrap()];
    let un: Vec<rust_decimal::Decimal> = vec!["8.10".parse().unwrap()];
    let date = chrono::NaiveDate::from_ymd_opt(2023, 5, 10).unwrap();
    for (locale, attendu_deux, attendu_un) in [
        (Locale::FrCh, "7,7 ; 3,7 %", "8,1 %"),
        (Locale::DeCh, "7.7, 3.7 %", "8.1 %"),
        (Locale::ItCh, "7.7, 3.7 %", "8.1 %"),
        (Locale::EnCh, "7.7, 3.7 %", "8.1 %"),
    ] {
        kesh_api::errors::init_error_i18n(bundle.clone(), locale);
        for basis in [
            VatRateBasis::DocumentDate,
            VatRateBasis::InvoiceDate,
            VatRateBasis::Today,
        ] {
            for (rates, attendu) in [(&deux, attendu_deux), (&un, attendu_un)] {
                let resp = kesh_api::errors::AppError::Database(DbError::VatRatesNotValidAtDate {
                    date,
                    rates: rates.clone(),
                    basis,
                })
                .into_response();
                let corps = resp.into_body().collect().await.unwrap().to_bytes();
                let json: serde_json::Value = serde_json::from_slice(&corps).unwrap();
                let message = json["error"]["message"].as_str().unwrap();
                assert!(
                    message.contains(attendu),
                    "{locale:?} {basis:?} : « {attendu} » attendu dans « {message} »"
                );
                assert_eq!(
                    message.matches('%').count(),
                    1,
                    "{locale:?} {basis:?} : un seul « % » attendu dans « {message} »"
                );
            }
        }
    }
}
