//! Story 86-4a (AC-19, mutation 11) — **l'inventaire clos des chemins qui
//! écrivent une écriture**, par lecture des sources (aucune base).
//!
//! Le test parcourt tous les fichiers de `crates/*/src/` (modules
//! `#[cfg(test)]` exclus, ainsi que les fichiers de test rattachés par
//! `#[cfg(test)] #[path = "…"] mod …;` ; `journal_entries.rs`, qui définit les
//! fonctions, exclu nommément) et relève tout appel d'une fonction qui **écrit**
//! une écriture — liste close [`ECRIVAINS`], préfixée (`journal_entries::`) ou
//! importée. Chaque fichier, son **nombre** d'appels et sa **classe** figurent
//! dans [`INVENTAIRE`] ; un appel neuf, un fichier neuf, un nombre qui change
//! font rougir. Une fonction publique ou `pub(crate)` neuve de
//! `journal_entries.rs` dont le nom commence par `create` ou `reverse`, hors de
//! la liste et hors des lectures nommées ([`LECTURES`]), fait rougir aussi.
//!
//! Hors liste, **par écrit** : `update` et `delete_*` modifient ou suppriment
//! une écriture existante sous le gel de l'écriture ; `reversed_by` lit une
//! contre-passation et n'écrit rien.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use regex::Regex;

/// Les fonctions qui écrivent une écriture (relues au code de
/// `journal_entries.rs`, étape 0 de 86-4a).
const ECRIVAINS: [&str; 14] = [
    "create",
    "create_with_policy",
    "create_in_tx",
    "create_in_tx_with_policy",
    "create_opening_in_tx",
    "create_opening_entry",
    "create_copying_projects_in_tx",
    "reverse",
    "reverse_confirmed",
    "reverse_at_next_fiscal_year_start",
    "reverse_in_tx",
    "reverse_owned_in_tx",
    "reverse_regularisation_in_tx",
    "reverse_at_next_fiscal_year_start_in_tx",
];

/// Les fonctions de `journal_entries.rs` dont le nom commence par `create` ou
/// `reverse` et qui **n'écrivent pas** (exclusion écrite).
const LECTURES: [&str; 1] = ["reversed_by"];

/// La classe d'un site d'écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Classe {
    /// Respecte la méthode à la date (facture, avoir, solde, facture
    /// fournisseur) : branché par 86-4a.
    Branche,
    /// Règlement, paiement : ni code ni ligne de TVA.
    SansTva,
    /// Contre-passation ou annulation qui recopie les attributs (C-4-10 de
    /// l'Epic 81).
    Copie,
    /// Écriture hors document (saisie, assistant, rapprochement, prestataires,
    /// réévaluation, recodage, ouverture, démonstration) : Epics 81 à 83, 86-3.
    HorsDocument,
}

/// Un site de l'inventaire : fichier relatif à `crates/`, fonction d'écriture
/// appelée, nombre d'appels, classe, motif.
type Site = (&'static str, &'static str, usize, Classe, &'static str);

const FACTURES: &str = "kesh-db/src/repositories/invoices.rs";
const AVOIRS: &str = "kesh-db/src/repositories/credit_notes.rs";
const SOLDES: &str = "kesh-db/src/repositories/invoice_settlements_write.rs";
const FOURNISSEUR: &str = "kesh-db/src/repositories/supplier_invoices.rs";
const GROUPES: &str = "kesh-db/src/repositories/grouped_settlements.rs";
const SAISIE: &str = "kesh-api/src/routes/journal_entries.rs";

/// L'inventaire clos **par site** (fichier × fonction, revue de code P1,
/// LOW-3) : remplacer un appel par un autre dans un même fichier fait rougir.
const INVENTAIRE: &[Site] = &[
    (
        FACTURES,
        "create_in_tx",
        1,
        Classe::Branche,
        "validation de facture",
    ),
    (AVOIRS, "create_in_tx", 1, Classe::Branche, "avoir"),
    (
        SOLDES,
        "create_in_tx",
        2,
        Classe::Branche,
        "solde (branché) ; règlement (sans TVA)",
    ),
    (
        SOLDES,
        "reverse_owned_in_tx",
        1,
        Classe::Copie,
        "annulation d'un règlement",
    ),
    (
        FOURNISSEUR,
        "create_in_tx",
        2,
        Classe::Branche,
        "validation (branché) ; paiement (sans TVA)",
    ),
    (
        FOURNISSEUR,
        "reverse_owned_in_tx",
        2,
        Classe::Copie,
        "annulation de la facture, du paiement",
    ),
    (
        GROUPES,
        "create_copying_projects_in_tx",
        1,
        Classe::SansTva,
        "règlement groupé",
    ),
    (GROUPES, "reverse_in_tx", 2, Classe::Copie, "annulations"),
    (
        "kesh-db/src/repositories/reconciliation_cancel.rs",
        "reverse_in_tx",
        1,
        Classe::Copie,
        "annulation d'un rapprochement",
    ),
    (
        "kesh-db/src/repositories/journal_entry_conversions.rs",
        "create_in_tx",
        2,
        Classe::HorsDocument,
        "conversions d'écritures",
    ),
    (
        "kesh-db/src/repositories/journal_entry_conversions.rs",
        "create_in_tx_with_policy",
        1,
        Classe::HorsDocument,
        "conversions d'écritures",
    ),
    (
        "kesh-db/src/repositories/opening_complement.rs",
        "create_opening_in_tx",
        1,
        Classe::HorsDocument,
        "soldes d'ouverture",
    ),
    (
        "kesh-db/src/repositories/fx_revaluation.rs",
        "create_in_tx",
        1,
        Classe::HorsDocument,
        "réévaluation de fin d'exercice",
    ),
    (
        SAISIE,
        "create_with_policy",
        1,
        Classe::HorsDocument,
        "saisie manuelle",
    ),
    (
        SAISIE,
        "reverse_confirmed",
        1,
        Classe::Copie,
        "contre-passation",
    ),
    (
        SAISIE,
        "reverse_at_next_fiscal_year_start",
        1,
        Classe::Copie,
        "contre-passation au début de l'exercice suivant",
    ),
    (
        "kesh-api/src/routes/reconciliation.rs",
        "create_in_tx",
        5,
        Classe::HorsDocument,
        "règlements (sans TVA) et écritures de rapprochement",
    ),
    (
        "kesh-api/src/routes/opening_balances.rs",
        "create_opening_entry",
        1,
        Classe::HorsDocument,
        "soldes d'ouverture",
    ),
    (
        "kesh-api/src/routes/provider_accept.rs",
        "create_in_tx",
        1,
        Classe::HorsDocument,
        "écritures de prestataires (déjà en TDFN : codées, sans ligne de TVA)",
    ),
    (
        "kesh-api/src/routes/wise.rs",
        "create_in_tx",
        1,
        Classe::HorsDocument,
        "écritures de prestataires",
    ),
    (
        "kesh-api/src/routes/reconciliation_vat.rs",
        "create_in_tx",
        1,
        Classe::SansTva,
        "paiement ou remboursement d'un décompte TVA au rapprochement (banque ↔ \
         compte de décompte, lignes sans code)",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "create_in_tx",
        1,
        Classe::HorsDocument,
        "écriture du décompte TVA (journal OD, lignes sans code ; méthode effective \
         seule, `controler_methode` refuse TDFN et taux forfaitaire)",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "reverse_owned_in_tx",
        1,
        Classe::Copie,
        "annulation de l'écriture du décompte TVA",
    ),
    (
        "kesh-db/src/repositories/vat_mode_transitions.rs",
        "create_in_tx",
        1,
        Classe::HorsDocument,
        "transition entre convenu et reçu (87-3a), datée du 1er janvier d'une année \
         en méthode effective : TDFN et taux forfaitaire rendent `method_not_served`",
    ),
    (
        "kesh-db/src/repositories/vat_mode_transitions.rs",
        "reverse_regularisation_in_tx",
        1,
        Classe::Copie,
        "annulation d'un règlement : la régularisation d'une transition confirmée en \
         retard part avec lui",
    ),
    (
        "kesh-seed/src/pieges.rs",
        "create",
        1,
        Classe::HorsDocument,
        "données de démonstration",
    ),
];

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .to_path_buf()
}

/// Retire les commentaires de ligne (`//`, `///`, `//!`) hors chaînes
/// littérales simples : suffisant pour des appels de fonction.
fn sans_commentaires(source: &str) -> String {
    source
        .lines()
        .map(|l| {
            let mut dans_chaine = false;
            let octets = l.as_bytes();
            let mut fin = l.len();
            let mut i = 0;
            while i < octets.len() {
                match octets[i] {
                    b'"' if i == 0 || octets[i - 1] != b'\\' => dans_chaine = !dans_chaine,
                    b'/' if !dans_chaine && octets.get(i + 1) == Some(&b'/') => {
                        fin = i;
                        break;
                    }
                    _ => {}
                }
                i += 1;
            }
            &l[..fin]
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Retire les modules `#[cfg(test)] mod x { … }` par appariement des accolades
/// du `mod` qui suit l'attribut (non « jusqu'à la fin du fichier »).
fn sans_modules_de_test(source: &str) -> String {
    let attribut = Regex::new(r"#\[cfg\(test\)\]").unwrap();
    let mut sortie = String::new();
    let mut reste = source;
    while let Some(m) = attribut.find(reste) {
        sortie.push_str(&reste[..m.start()]);
        let apres = &reste[m.end()..];
        // L'élément qui suit : on saute jusqu'à `;` (déclaration) ou jusqu'à
        // l'accolade fermante appariée.
        let mut profondeur = 0usize;
        let mut fin = apres.len();
        for (i, c) in apres.char_indices() {
            match c {
                '{' => profondeur += 1,
                '}' => {
                    profondeur = profondeur.saturating_sub(1);
                    if profondeur == 0 {
                        fin = i + 1;
                        break;
                    }
                }
                ';' if profondeur == 0 => {
                    fin = i + 1;
                    break;
                }
                _ => {}
            }
        }
        reste = &apres[fin..];
    }
    sortie.push_str(reste);
    sortie
}

/// Les fichiers rattachés comme tests : `#[cfg(test)]` puis `#[path = "x"]`.
fn fichiers_de_test(chemin: &Path, source: &str) -> Vec<PathBuf> {
    let re = Regex::new(r#"#\[cfg\(test\)\]\s*#\[path\s*=\s*"([^"]+)"\]"#).unwrap();
    re.captures_iter(source)
        .map(|c| chemin.parent().unwrap().join(&c[1]))
        .collect()
}

fn fichiers_rs(dir: &Path, sortie: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            fichiers_rs(&p, sortie);
        } else if p.extension().is_some_and(|x| x == "rs") {
            sortie.push(p);
        }
    }
}

/// Les appels des fonctions d'écriture dans une source nettoyée, par fonction.
/// Un alias du module (`journal_entries as …`) ne se lirait pas : il fait
/// rougir le relevé (revue de code P1, LOW-3).
fn appels(source: &str) -> BTreeMap<&'static str, usize> {
    let mut r: BTreeMap<&'static str, usize> = BTreeMap::new();
    let alias = Regex::new(r"journal_entries\s+as\s+\w+").unwrap();
    assert!(
        !alias.is_match(source),
        "alias de `journal_entries` : appeler les fonctions d'écriture par leur chemin"
    );
    for nom in ECRIVAINS {
        let prefixe = Regex::new(&format!(r"journal_entries::{nom}\s*\(")).unwrap();
        let n = prefixe.find_iter(source).count();
        if n > 0 {
            *r.entry(nom).or_default() += n;
        }
    }
    // Les noms importés de `journal_entries` (`use …journal_entries::{…}`).
    let import = Regex::new(r"journal_entries::\{([^}]*)\}").unwrap();
    let mut importes: Vec<&'static str> = Vec::new();
    for c in import.captures_iter(source) {
        for nom in c.get(1).unwrap().as_str().split(',') {
            let nom = nom.trim();
            if let Some(e) = ECRIVAINS.iter().find(|e| **e == nom) {
                importes.push(*e);
            }
        }
    }
    let noms = ECRIVAINS.join("|");
    let simple = Regex::new(&format!(r"use [\w:]*journal_entries::({noms});")).unwrap();
    for c in simple.captures_iter(source) {
        let nom = c.get(1).unwrap().as_str();
        if let Some(e) = ECRIVAINS.iter().find(|e| **e == nom) {
            importes.push(*e);
        }
    }
    for nom in importes {
        let nu = Regex::new(&format!(r"(^|[^\w:.])({nom})\s*\(")).unwrap();
        let n = nu
            .captures_iter(source)
            .filter(|c| {
                let debut = c.get(2).unwrap().start();
                !source[..debut].trim_end().ends_with("fn")
            })
            .count();
        if n > 0 {
            *r.entry(nom).or_default() += n;
        }
    }
    r
}

/// Le relevé : (fichier relatif à `crates/`, fonction) → nombre d'appels.
fn releve() -> BTreeMap<(String, String), usize> {
    let racine = racine();
    let mut fichiers = Vec::new();
    for e in std::fs::read_dir(&racine).unwrap() {
        let src = e.unwrap().path().join("src");
        if src.is_dir() {
            fichiers_rs(&src, &mut fichiers);
        }
    }
    let mut de_test = Vec::new();
    for f in &fichiers {
        let s = std::fs::read_to_string(f).unwrap();
        de_test.extend(fichiers_de_test(f, &s));
    }
    let mut r = BTreeMap::new();
    for f in fichiers {
        if de_test.contains(&f) {
            continue;
        }
        let rel = f
            .strip_prefix(&racine)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "kesh-db/src/repositories/journal_entries.rs" {
            continue;
        }
        let s = sans_modules_de_test(&sans_commentaires(&std::fs::read_to_string(&f).unwrap()));
        for (nom, n) in appels(&s) {
            r.insert((rel.clone(), nom.to_string()), n);
        }
    }
    r
}

#[test]
fn l_inventaire_des_ecritures_de_documents_est_clos() {
    let trouve = releve();
    let attendu: BTreeMap<(String, String), usize> = INVENTAIRE
        .iter()
        .map(|(f, nom, n, _, _)| ((f.to_string(), nom.to_string()), *n))
        .collect();
    assert_eq!(
        trouve, attendu,
        "un appel d'une fonction d'écriture a changé : classer le site dans INVENTAIRE \
         (branché, sans TVA, copie, hors document) et vérifier qu'il respecte la méthode \
         de la date"
    );
    // Les quatre écritures de document sont branchées (AC-19).
    let mut branches: Vec<&str> = INVENTAIRE
        .iter()
        .filter(|(_, _, _, c, _)| *c == Classe::Branche)
        .map(|(f, ..)| *f)
        .collect();
    branches.dedup();
    assert_eq!(branches, vec![FACTURES, AVOIRS, SOLDES, FOURNISSEUR]);
    let total: usize = INVENTAIRE.iter().map(|(_, _, n, _, _)| *n).sum();
    // Trente appels à 86-4a (C-4a-17), trente-trois après la reprise de
    // l'Epic 85 (v0.27.0 : décompte TVA et son paiement au rapprochement),
    // trente-quatre avec l'écriture de transition de l'Epic 87, trente-cinq avec
    // la contre-passation de ses régularisations.
    assert_eq!(total, 35, "trente-cinq appels de production");
}

#[test]
fn la_liste_des_ecrivains_est_celle_de_journal_entries() {
    let chemin = racine().join("kesh-db/src/repositories/journal_entries.rs");
    let s = sans_modules_de_test(&sans_commentaires(
        &std::fs::read_to_string(chemin).unwrap(),
    ));
    let re = Regex::new(r"pub(?:\(crate\))?\s+(?:async\s+)?fn\s+((?:create|reverse)\w*)").unwrap();
    let mut trouves: Vec<String> = re
        .captures_iter(&s)
        .map(|c| c[1].to_string())
        .filter(|n| !LECTURES.contains(&n.as_str()))
        .collect();
    trouves.sort();
    trouves.dedup();
    let mut attendus: Vec<String> = ECRIVAINS.iter().map(|s| s.to_string()).collect();
    attendus.sort();
    assert_eq!(
        trouves, attendus,
        "une fonction d'écriture neuve dans journal_entries.rs : l'ajouter à ECRIVAINS \
         (ou, si elle n'écrit rien, à LECTURES avec son motif)"
    );
}

/// Le lecteur sur une source synthétique : un module `#[cfg(test)]` suivi de
/// code de production (l'appariement des accolades ne mange pas la suite), une
/// déclaration `#[cfg(test)] mod x;`, un commentaire, une lecture `reversed_by`
/// et un import.
#[test]
fn le_lecteur_sur_une_source_synthetique() {
    let source = r#"
use super::journal_entries::{self, create_in_tx};
// journal_entries::create(  ← commentaire
fn f() {
    journal_entries::create_in_tx(a, b);
    journal_entries::reversed_by(x);
    create_in_tx(c);
    journal_entries::create_in_tx_with_policy(d);
}
#[cfg(test)]
mod tests {
    fn g() { journal_entries::create(x); { create_in_tx(y); } }
}
#[cfg(test)]
mod autres;
fn h() { journal_entries::reverse_in_tx(z); }
"#;
    let s = sans_modules_de_test(&sans_commentaires(source));
    assert!(!s.contains("fn g"), "{s}");
    assert!(s.contains("fn h"), "{s}");
    let a = appels(&s);
    assert_eq!(
        a,
        BTreeMap::from([
            ("create_in_tx", 2),
            ("create_in_tx_with_policy", 1),
            ("reverse_in_tx", 1)
        ]),
        "{s}"
    );
}

/// Un alias du module des écritures fait rougir le lecteur (il ne le lirait pas).
#[test]
#[should_panic(expected = "alias de `journal_entries`")]
fn un_alias_du_module_rougit() {
    appels("use super::journal_entries as je;\nfn f() { je::create_in_tx(a); }");
}
