//! Lecture des sources LaTeX des manuels — Story 15-14b (factorisé pour les
//! gardes de `configuration_transmise.rs` et de `textes_coherents.rs`).
//!
//! Inclus par `#[path = "common/manuel.rs"] mod manuel;` — **pas** par
//! `mod common;`, qui tirerait l'amorce de base de `common/mod.rs` dans des
//! binaires de test qui ne l'emploient pas.
//!
//! Deux outils, sans aucune assertion de garde (chaque appelant pose la
//! sienne) :
//!
//! - [`normaliser`] — la normalisation `N` de la fiche 15-14b (AC 3), celle
//!   de la commande d'inventaire `perl` : une phrase coupée sur deux lignes,
//!   mise en gras en son milieu ou accentuée par une macro se lit d'un tenant ;
//! - [`sections_synology`] — les bornes, sur le source **brut**, des deux
//!   sections du manuel d'administration qui décrivent Synology ;
//! - [`texte_manuel_assemble`] — le texte d'un manuel coupé en chapitres (story 77-0,
//!   #1507) : le fichier maître dont chaque ligne `\input{chapitres/…}` est remplacée par
//!   le contenu du fichier, octet pour octet. **Tout lecteur d'un manuel passe par lui** :
//!   le maître seul ne porte plus de texte, et une garde qui ne lirait que lui passerait
//!   à vide ;
//! - [`liste_chapitres`] — la liste fermée des chapitres, `docs/manual/chapitres.txt`,
//!   source unique (lue aussi par `scripts/manuel-decoupe.py`).

#![allow(dead_code)] // chaque binaire de test n'emploie qu'une partie du module

use std::path::{Path, PathBuf};

use regex::Regex;

/// Racine du dépôt (ce module est compilé dans les tests de `kesh-api`).
fn racine_depot() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Les deux manuels coupés en chapitres : nom de manuel dans la liste, et fichier maître
/// relatif à la racine du dépôt. La brochure n'est pas coupée.
pub const MANUELS_COUPES: [(&str, &str); 2] = [
    ("utilisateur", "docs/manual/fr/user-manual.tex"),
    ("administration", "docs/manual/fr/admin-manual.tex"),
];

/// La liste fermée des chapitres, relative à la racine du dépôt.
pub const LISTE_CHAPITRES: &str = "docs/manual/chapitres.txt";

/// Dossier des chapitres d'un manuel, relatif à la racine du dépôt.
pub fn dossier_chapitres(manuel: &str) -> String {
    format!("docs/manual/fr/chapitres/{manuel}")
}

/// Le chemin d'une ligne `\input{chapitres/…}` (regex ancrée sur la ligne entière, saut
/// de ligne exclu) : un `%\input` en commentaire ou un `\input` indenté n'en est pas un.
pub fn ligne_input(ligne: &str) -> Option<&str> {
    static RE: std::sync::LazyLock<Regex> =
        std::sync::LazyLock::new(|| Regex::new(r"^\\input\{(chapitres/[^}]*)\}$").unwrap());
    let ligne = ligne.strip_suffix('\n').unwrap_or(ligne);
    RE.captures(ligne).map(|c| c.get(1).unwrap().as_str())
}

/// Assemble `texte` (un maître) : chaque ligne `\input{chapitres/…}` — saut de ligne
/// compris — est remplacée par le contenu du fichier, résolu depuis `dossier` (`.tex`
/// ajouté si le nom n'a pas d'extension). Aucun octet n'est ajouté ni retiré ; un texte
/// sans `\input` se rend tel quel. **Panique** si un fichier manque : un chapitre absent
/// ne doit jamais se lire comme un texte vide. Même règle que
/// `scripts/manuel-decoupe.py assembler`. Angle mort assumé : un `\input` imbriqué dans
/// un chapitre n'est pas suivi (les chapitres n'en portent pas).
pub fn assembler(texte: &str, dossier: &Path) -> String {
    let mut out = String::with_capacity(texte.len());
    for ligne in texte.split_inclusive('\n') {
        match ligne_input(ligne) {
            Some(rel) => {
                let mut chemin = dossier.join(rel);
                if chemin.extension().is_none() {
                    chemin.set_extension("tex");
                }
                let contenu = std::fs::read_to_string(&chemin).unwrap_or_else(|e| {
                    panic!("chapitre absent ou illisible : {} ({e})", chemin.display())
                });
                out.push_str(&contenu);
            }
            None => out.push_str(ligne),
        }
    }
    out
}

/// Le texte assemblé du manuel dont `maitre` est le fichier maître ; panique si le
/// maître ou un chapitre manque.
pub fn texte_manuel_assemble(maitre: &Path) -> String {
    let texte = std::fs::read_to_string(maitre)
        .unwrap_or_else(|e| panic!("lecture de {}: {e}", maitre.display()));
    assembler(&texte, maitre.parent().expect("le maître a un dossier"))
}

/// Analyse la liste fermée : les couples `(manuel, nom)` dans l'ordre, et les erreurs
/// (retour chariot, ligne qui n'est pas `utilisateur/<nom>` ni `administration/<nom>`,
/// ligne en double). Lignes vides et lignes `#` ignorées.
pub fn analyser_liste(texte: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut entrees: Vec<(String, String)> = Vec::new();
    let mut erreurs = Vec::new();
    if texte.contains('\r') {
        erreurs.push(format!(
            "{LISTE_CHAPITRES} : retour chariot (\\r) — la liste s'écrit en fins de ligne Unix"
        ));
    }
    let forme = Regex::new(r"^(utilisateur|administration)/([a-z0-9]+(?:-[a-z0-9]+)*)$").unwrap();
    for (n, brute) in texte.lines().enumerate() {
        let ligne = brute.trim_end_matches('\r');
        if ligne.trim().is_empty() || ligne.starts_with('#') {
            continue;
        }
        match forme.captures(ligne) {
            Some(c) => {
                let e = (c[1].to_string(), c[2].to_string());
                if entrees.contains(&e) {
                    erreurs.push(format!(
                        "{LISTE_CHAPITRES}:{} — ligne en double « {ligne} » : la retirer",
                        n + 1
                    ));
                } else {
                    entrees.push(e);
                }
            }
            None => erreurs.push(format!(
                "{LISTE_CHAPITRES}:{} — « {ligne} » n'est pas de la forme `utilisateur/<nom>` ou `administration/<nom>`",
                n + 1
            )),
        }
    }
    (entrees, erreurs)
}

/// La liste fermée du dépôt ; panique sur une erreur d'analyse ou une liste vide.
pub fn liste_chapitres() -> Vec<(String, String)> {
    let chemin = racine_depot().join(LISTE_CHAPITRES);
    let texte = std::fs::read_to_string(&chemin)
        .unwrap_or_else(|e| panic!("lecture de {}: {e}", chemin.display()));
    let (entrees, erreurs) = analyser_liste(&texte);
    assert!(erreurs.is_empty(), "{erreurs:#?}");
    assert!(
        !entrees.is_empty(),
        "{LISTE_CHAPITRES} : liste vide — test muet"
    );
    entrees
}

/// Les noms de chapitre d'un manuel, dans l'ordre de la liste.
pub fn chapitres_de(manuel: &str) -> Vec<String> {
    liste_chapitres()
        .into_iter()
        .filter(|(m, _)| m == manuel)
        .map(|(_, n)| n)
        .collect()
}

/// Nombre de lignes `\section{` d'un texte (motif ancré en début de ligne, espaces de
/// tête admis : `^\s*\\section\{`) ; une ligne de commentaire ne compte pas.
pub fn compter_sections(texte: &str) -> usize {
    static RE: std::sync::LazyLock<Regex> =
        std::sync::LazyLock::new(|| Regex::new(r"^\s*\\section\{").unwrap());
    texte.lines().filter(|l| RE.is_match(l)).count()
}

/// Normalisation `N` (fiche 15-14b, AC 3 — même ordre que la commande `perl`
/// d'inventaire, pour que le test et l'inventaire comptent la même chose) :
///
/// 0. `-{}-` → `--` ;
/// 1. `\textbf`, `\emph`, `\texttt`, `\textit`, `\keshcommand`, `\keshpath`
///    dépliés **jusqu'à stabilité** (imbrications comprises) ;
/// 2. accents écrits en macros : `\'e` → `é`, `` \`e `` → `è`, `\^e` → `ê`,
///    `\^a` → `â`, `` \`a `` → `à` (accolades admises : `\'{e}`) ;
/// 3. `\_` → `_` (les noms du compose s'écrivent échappés en LaTeX) ;
/// 4. `~` et tout blanc (sauts de ligne compris) → une espace.
///
/// ⚠️ Les sauts de ligne disparaissent : les **bornes** d'une section se
/// prennent sur le source brut ([`sections_synology`]), avant normalisation.
pub fn normaliser(texte: &str) -> String {
    let commande =
        Regex::new(r"\\(?:textbf|emph|texttt|textit|keshcommand|keshpath)\{([^{}]*)\}").unwrap();
    // `-{}-` (deux tirets que LaTeX ne lie pas en tiret moyen) se lit `--` :
    // sans cela, `\keshcommand{-{}-single-transaction}` ne se déplie pas
    // (revue de code P3, B-5).
    let mut courant = texte.replace("-{}-", "--");
    loop {
        let suivant = commande.replace_all(&courant, "$1").into_owned();
        if suivant == courant {
            break;
        }
        courant = suivant;
    }
    for (motif, accent) in [
        (r"\\'\{?e\}?", "é"),
        (r"\\`\{?e\}?", "è"),
        (r"\\\^\{?e\}?", "ê"),
        (r"\\\^\{?a\}?", "â"),
        (r"\\`\{?a\}?", "à"),
    ] {
        courant = Regex::new(motif)
            .unwrap()
            .replace_all(&courant, accent)
            .into_owned();
    }
    let courant = desechapper(&courant).replace('~', " ");
    Regex::new(r"\s+")
        .unwrap()
        .replace_all(&courant, " ")
        .into_owned()
}

/// `\_` → `_` seul : pour comparer un nom cité par le manuel à un nom du
/// compose sans perdre les sauts de ligne du source.
pub fn desechapper(texte: &str) -> String {
    texte.replace("\\_", "_")
}

/// Labels des deux sections Synology du manuel d'administration.
pub const LABELS_SYNOLOGY: [&str; 2] = ["sec:synology", "sec:backup-dsm"];

/// Bornes `[début, fin)` (octets du source **brut**) de la section qui porte
/// `\label{<label>}` : du `\subsection{` qui porte le label — **titre compris**,
/// le titre de `sec:backup-dsm` nommant Hyper Backup avant son `\label` — au
/// premier `\subsection` ou `\section` qui suit (après `sec:synology` vient une
/// `\section`, d'un niveau supérieur : « même niveau » seul ne bornerait pas).
/// `\subsubsection` ne borne pas. Panique si le label manque, s'il n'est pas
/// sur la ligne d'un `\subsection{`, ou si rien ne suit : une borne non
/// trouvée ferait passer une garde à vide.
pub fn section(source: &str, label: &str) -> (usize, usize) {
    let marque = format!("\\label{{{label}}}");
    let pos = source
        .find(&marque)
        .unwrap_or_else(|| panic!("{marque} absent du manuel"));
    let debut_ligne = source[..pos].rfind('\n').map_or(0, |i| i + 1);
    let debut = source[debut_ligne..pos]
        .find("\\subsection{")
        .map(|i| debut_ligne + i)
        .unwrap_or_else(|| panic!("{marque} n'est pas sur la ligne d'un \\subsection{{"));
    let suite = Regex::new(r"\\(?:sub)?section\*?\{").unwrap();
    let apres = pos + marque.len();
    let fin = suite
        .find(&source[apres..])
        .map(|m| apres + m.start())
        .unwrap_or_else(|| panic!("aucune \\subsection ni \\section après {marque}"));
    (debut, fin)
}

/// Les deux sections Synology (`sec:synology`, `sec:backup-dsm`), dans l'ordre.
pub fn sections_synology(source: &str) -> Vec<(usize, usize)> {
    LABELS_SYNOLOGY.iter().map(|l| section(source, l)).collect()
}

/// Le source privé des sections données (remplacées par un saut de ligne, pour
/// ne pas souder deux phrases).
pub fn hors_sections(source: &str, sections: &[(usize, usize)]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut curseur = 0;
    let mut triees = sections.to_vec();
    triees.sort();
    for (d, f) in triees {
        out.push_str(&source[curseur..d]);
        out.push('\n');
        curseur = f;
    }
    out.push_str(&source[curseur..]);
    out
}

/// Contenus des `lstlisting` d'un extrait de source (options `[…]` exclues).
pub fn listings(extrait: &str) -> Vec<String> {
    Regex::new(r"(?s)\\begin\{lstlisting\}(?:\[[^\]]*\])?(.*?)\\end\{lstlisting\}")
        .unwrap()
        .captures_iter(extrait)
        .map(|c| c[1].to_string())
        .collect()
}

/// Le source privé de ses **commentaires LaTeX** : de tout `%` non échappé
/// (`\%` reste) jusqu'à la fin de la ligne, **hors** des `lstlisting`, où `%`
/// est littéral (`date +%Y%m%d`). Sans cela, une phrase exigée par une garde
/// pourrait n'exister qu'en commentaire, absente du PDF, et la garde passerait
/// (revue de code P1 de la 15-14b, B10). La commande `perl` d'inventaire de
/// l'AC 3 ne retire pas les commentaires : les deux ne diffèrent que sur une
/// ligne commentée qui porterait le motif (aucune au 2026-10-09).
///
/// **Angles morts écrits** (revue de code P2, E2-10) : `\\%` (saut de ligne LaTeX
/// suivi d'un commentaire) est pris pour un `\%` échappé, et le commentaire reste
/// lu ; un `% \begin{lstlisting}` commenté fait passer en mode listing jusqu'au
/// `\end{lstlisting}` suivant. Aucun des deux dans les manuels au 2026-10-09.
pub fn sans_commentaires(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut dans_listing = false;
    for ligne in source.split_inclusive('\n') {
        if dans_listing {
            out.push_str(ligne);
            if ligne.contains("\\end{lstlisting}") {
                dans_listing = false;
            }
            continue;
        }
        let mut coupe = None;
        let octets = ligne.as_bytes();
        for (i, b) in octets.iter().enumerate() {
            if *b == b'%' && (i == 0 || octets[i - 1] != b'\\') {
                coupe = Some(i);
                break;
            }
        }
        match coupe {
            Some(i) => {
                out.push_str(&ligne[..i]);
                if ligne.ends_with('\n') {
                    out.push('\n');
                }
            }
            None => out.push_str(ligne),
        }
        if ligne.contains("\\begin{lstlisting}") && !ligne.contains("\\end{lstlisting}") {
            dans_listing = true;
        }
    }
    out
}
