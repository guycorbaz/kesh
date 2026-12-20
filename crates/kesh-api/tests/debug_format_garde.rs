//! Story 110-4 (#2175, D4 et D5) — garde de source : les refus de conversion de
//! l'acceptation d'un prestataire (`FX_RATE_INVALID`, `VALIDATION_ERROR` /
//! `conversion_refused`) rendent un `details.message` **constant**, et le code
//! de production des cinq fichiers de l'inventaire clos n'a **aucun** formatage
//! `Debug` (`{x:?}`, `{:?}`, `{x:#?}`) : un type interne ne se recopie pas dans
//! un texte rendu. Le détail va au journal, en forme champ
//! (`tracing::warn!(error = ?e, …)`), que cette garde ne voit pas.
//!
//! **Deux verrous** :
//!
//! 1. aucun formatage `Debug` dans la source assainie de `provider_accept.rs`,
//!    `stripe.rs`, `wise.rs`, `paypal.rs` (`crates/kesh-api/src/routes/`) et de
//!    `crates/kesh-reconciliation/src/conversion.rs` ;
//! 2. dans `provider_accept.rs` et `wise.rs`, la valeur de `"message"` de
//!    chaque site qui porte `"FX_RATE_INVALID"` ou `"conversion_refused"` est
//!    l'une des deux constantes nommées (jamais un `format!`, jamais une
//!    variable d'erreur) : cinq sites, comptés.
//!
//! La source passe par `common/source_assainie.rs` (« pas de parseur neuf »).
//!
//! ⚠️ **Ce que la garde ne prouve pas** : que le `Debug` est bien écrit au
//! journal (relu en revue de code : le cas est inatteignable par l'API, cours ou
//! montant hors bornes que les imports refusent en amont) ; un `Debug` produit
//! par `{:?}` **construit** à l'exécution ; un fichier hors de l'inventaire
//! (`auth.rs:407`, `:1113` servent le nom d'une variante comme rôle : hors du
//! genre de #2175).

#[path = "common/source_assainie.rs"]
mod assainissement;

use assainissement::{racine_crates, source_assainie};
use kesh_api::routes::provider_accept::{CONVERSION_REFUSED_MESSAGE, FX_RATE_INVALID_MESSAGE};

/// Les cinq fichiers de l'inventaire clos, relatifs à `crates/`.
const FICHIERS: [&str; 5] = [
    "kesh-api/src/routes/provider_accept.rs",
    "kesh-api/src/routes/stripe.rs",
    "kesh-api/src/routes/wise.rs",
    "kesh-api/src/routes/paypal.rs",
    "kesh-reconciliation/src/conversion.rs",
];

/// Les formes d'un formatage `Debug` dans une chaîne de format : `{x:?}`,
/// `{:?}`, `{x:#?}`, `{:#?}`.
const FORMES_DEBUG: [&str; 2] = [":?}", ":#?}"];

/// Les lignes de la source assainie qui portent un formatage `Debug`.
fn lignes_debug(brut: &str) -> Vec<String> {
    source_assainie(brut)
        .lines()
        .filter(|l| FORMES_DEBUG.iter().any(|f| l.contains(f)))
        .map(|l| l.trim().to_string())
        .collect()
}

fn lire(relatif: &str) -> String {
    let chemin = racine_crates().join(relatif);
    std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("lire {} : {e}", chemin.display()))
}

#[test]
fn aucun_formatage_debug_dans_la_production_des_cinq_fichiers() {
    let mut fautes = Vec::new();
    for relatif in FICHIERS {
        for ligne in lignes_debug(&lire(relatif)) {
            fautes.push(format!("{relatif} : {ligne}"));
        }
    }
    assert!(
        fautes.is_empty(),
        "formatage `Debug` en production (#2175, D5) — le détail va au journal en forme champ \
         (`tracing::warn!(error = ?e, …)`), jamais dans un texte rendu : {fautes:#?}"
    );
}

#[test]
fn sonde_positive_un_debug_injecte_rougit() {
    for relatif in FICHIERS {
        let source = format!(
            "{}\nfn injecte(e: u8) -> String {{\n    format!(\"{{e:?}}\")\n}}\n",
            lire(relatif)
        );
        assert!(
            !lignes_debug(&source).is_empty(),
            "la sonde doit rougir sur {relatif}"
        );
    }
    // Les trois formes.
    for forme in ["{e:?}", "{:?}", "{e:#?}"] {
        let source = format!("fn f() -> String {{\n    format!(\"{forme}\", 1)\n}}\n");
        assert_eq!(lignes_debug(&source).len(), 1, "forme {forme}");
    }
}

/// Les lignes **telles qu'elles étaient sur `main`** avant la correction
/// (`conversion.rs`, `provider_accept.rs`, `wise.rs`) : la garde doit toutes
/// les voir (revue P1, L13) : les six sites d'origine, copiés littéralement
/// (`conversion.rs` en compte deux, à 12 et à 8 espaces).
#[test]
fn sonde_positive_les_sites_d_origine_de_main_rougissent() {
    let sites_d_origine = [
        "            message: format!(\"{e:?}\"),",
        "        message: format!(\"{e:?}\"),",
        "        .map_err(|e| EchecCours::Invalide(format!(\"{e:?}\")))?;",
        "                serde_json::json!({ \"currency\": entry.ledger_currency, \"message\": format!(\"{e:?}\") }),",
        "            serde_json::json!({ \"reason\": \"conversion_refused\", \"message\": format!(\"{other:?}\") }),",
        "                    serde_json::json!({ \"currency\": currency, \"message\": format!(\"{e:?}\") }),",
    ];
    for site in sites_d_origine {
        let source = format!("fn f() {{\n{site}\n}}\n");
        assert_eq!(lignes_debug(&source).len(), 1, "site d'origine : {site}");
    }
}

#[test]
fn sonde_negative_un_debug_en_test_ne_compte_pas() {
    let source = "fn prod() {}\n\
         #[cfg(test)]\n\
         mod tests {\n    \
             #[test]\n    \
             fn t() {\n        \
                 assert!(true, \"obtenu {e:?}\");\n    \
             }\n\
         }\n\
         fn apres() {}\n";
    assert!(lignes_debug(source).is_empty());
    // La forme champ du journal n'est pas un formatage `Debug` de chaîne.
    assert!(lignes_debug("fn f() { tracing::warn!(error = ?e, \"x\"); }").is_empty());
}

// ---------------------------------------------------------------------------
// Le `message` constant (D4)
// ---------------------------------------------------------------------------

#[test]
fn les_deux_constantes_ont_le_texte_de_la_fiche() {
    assert_eq!(
        FX_RATE_INVALID_MESSAGE,
        "le cours de change ne peut pas se calculer, détail au journal du serveur"
    );
    assert_eq!(
        CONVERSION_REFUSED_MESSAGE,
        "conversion refusée, détail au journal du serveur"
    );
}

/// Les sites d'une source assainie qui portent l'un des deux codes : le code,
/// puis la valeur de `"message"` qui le suit (jusqu'au `}` ou à la `,` de même
/// niveau), `None` quand aucun `"message"` n'apparaît avant la fin de
/// l'instruction.
fn sites(brut: &str) -> Vec<(&'static str, Option<String>)> {
    let source = source_assainie(brut);
    let mut out = Vec::new();
    for code in ["\"FX_RATE_INVALID\"", "\"conversion_refused\""] {
        for (debut, _) in source.match_indices(code) {
            let suite = &source[debut + code.len()..];
            let fin = suite.find(';').unwrap_or(suite.len());
            let fenetre = &suite[..fin];
            let valeur = fenetre.find("\"message\":").map(|p| {
                let apres = &fenetre[p + "\"message\":".len()..];
                let mut profondeur = 0i32;
                let mut fin_valeur = apres.len();
                for (i, c) in apres.char_indices() {
                    match c {
                        '(' | '[' | '{' => profondeur += 1,
                        ')' | ']' => profondeur -= 1,
                        '}' if profondeur == 0 => {
                            fin_valeur = i;
                            break;
                        }
                        '}' => profondeur -= 1,
                        ',' if profondeur == 0 => {
                            fin_valeur = i;
                            break;
                        }
                        _ => {}
                    }
                }
                apres[..fin_valeur].trim().to_string()
            });
            out.push((
                if code.contains("FX_RATE") {
                    "FX_RATE_INVALID"
                } else {
                    "conversion_refused"
                },
                valeur,
            ));
        }
    }
    out
}

/// Les fautes d'une source : un site dont le `message` n'est pas la constante
/// de son code.
fn fautes_de_message(brut: &str) -> Vec<String> {
    sites(brut)
        .into_iter()
        .filter_map(|(code, valeur)| {
            let attendu = match code {
                "FX_RATE_INVALID" => "FX_RATE_INVALID_MESSAGE",
                _ => "CONVERSION_REFUSED_MESSAGE",
            };
            match valeur {
                Some(v) if v == attendu || v.ends_with(&format!("::{attendu}")) => None,
                Some(v) => Some(format!("{code} : message = `{v}` au lieu de `{attendu}`")),
                None => None,
            }
        })
        .collect()
}

#[test]
fn chaque_site_de_refus_de_conversion_porte_la_constante() {
    let mut fautes = Vec::new();
    let mut avec_message = 0usize;
    for (relatif, attendus) in [
        ("kesh-api/src/routes/provider_accept.rs", 4usize),
        ("kesh-api/src/routes/wise.rs", 1usize),
    ] {
        let brut = lire(relatif);
        let n = sites(&brut).iter().filter(|(_, v)| v.is_some()).count();
        assert_eq!(
            n,
            attendus,
            "{relatif} : l'inventaire clos de #2175 compte {attendus} sites de refus de conversion \
             portant un `message` (relevé : {:?})",
            sites(&brut)
        );
        avec_message += n;
        fautes.extend(
            fautes_de_message(&brut)
                .into_iter()
                .map(|f| format!("{relatif} : {f}")),
        );
    }
    assert_eq!(avec_message, 5);
    assert!(fautes.is_empty(), "{fautes:#?}");
}

#[test]
fn sonde_positive_un_format_a_la_place_de_la_constante_rougit() {
    let source = "fn f() {\n    failed(id, \"FX_RATE_INVALID\", \
        serde_json::json!({ \"currency\": c, \"message\": format!(\"{}\", e) }));\n}\n";
    assert_eq!(fautes_de_message(source).len(), 1);
    let source = "fn f() {\n    failed(id, \"VALIDATION_ERROR\", \
        serde_json::json!({ \"reason\": \"conversion_refused\", \"message\": message }));\n}\n";
    assert_eq!(fautes_de_message(source).len(), 1);
    // Une constante de l'autre code est aussi une faute.
    let source = "fn f() {\n    failed(id, \"FX_RATE_INVALID\", \
        serde_json::json!({ \"message\": CONVERSION_REFUSED_MESSAGE }));\n}\n";
    assert_eq!(fautes_de_message(source).len(), 1);
}

#[test]
fn sonde_negative_la_constante_passe() {
    let source = "fn f() {\n    failed(id, \"FX_RATE_INVALID\", \
        serde_json::json!({ \"currency\": c, \"message\": FX_RATE_INVALID_MESSAGE }));\n    \
        failed(id, \"VALIDATION_ERROR\", serde_json::json!({ \"reason\": \"conversion_refused\", \
        \"message\": super::provider_accept::CONVERSION_REFUSED_MESSAGE }));\n}\n";
    assert!(fautes_de_message(source).is_empty());
    assert_eq!(sites(source).len(), 2);
}
