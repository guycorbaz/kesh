//! Story tva1-2a (#395, AC-12) — inventaire des accès à `vat_rates`.
//!
//! Cinq assertions, sur les sources du dépôt (la quatrième ajoutée par la
//! Story 81-1c, AC-3 : **dans** le dépôt, toute requête `FROM vat_rates` hors de
//! `list_all_by_company` et `find_by_id_for_company` porte `jurisdiction = ?` —
//! l'accès aux taux se fait par juridiction, catégorie et date) :
//!
//! 1. **Aucun SQL écrit en littéral ne lit ni ne modifie `vat_rates` hors de
//!    `crates/kesh-db/src/repositories/vat_rates.rs`** (`FROM`, `JOIN`, `UPDATE`,
//!    `DELETE FROM` ; nom de table nu, entre apostrophes inverses ou qualifié),
//!    sauf une liste close justifiée — vide aujourd'hui. Le prédicat daté y est
//!    écrit une fois ; tout accès qui choisit ou contrôle un taux passe par lui.
//! 2. **Les accès non datés retirés ne reparaissent pas** (`find_active_by_rate`,
//!    `verify_vat_rates_against_db`, `validate_vat_rate`, `VAT_REJECTED_MSG`,
//!    `list_active_for_company`), en mots entiers, dans les `.rs` de
//!    `crates/*/src` et `crates/*/tests` — ce fichier excepté, qui les écrit. Les
//!    migrations ne sont pas lues : une migration appliquée ne se modifie pas
//!    (P8), et le commentaire de `20260613000001_vat_rates_crud.sql` qui cite
//!    `list_active_for_company` est un fait historique.
//! 3. **`vat_rates::list_all_by_company`** (lecture non datée de toute la table)
//!    n'a que les appelants de sa liste close : la vue historique et l'export
//!    global. Sans cela, une route pourrait relire toute la table et refiltrer en
//!    Rust, hors du prédicat unique.
//!
//! 5. **Les accès historiques de la Story 83-1b ne servent que le décompte**
//!    (revue de code P1, L-3 et L-4) : `PorteeTaux::Historique` — qui accepte un
//!    taux désactivé — n'est écrit que dans `vat_rates.rs`, et là seulement par
//!    `find_for_category_at_date_historique` et `taux_de_categorie` : la
//!    validation d'un document (`rates_not_valid`, `list_valid_for_company`) ne
//!    dérive pas vers l'historique ; `vat_rates::historique_du_decompte` (lecture
//!    non datée de toute la table par juridiction) n'a que les appelants de sa
//!    liste close.
//!
//! Les sources sont lues **hors du module de test de fin de fichier** (coupées au
//! premier `#[cfg(test)]\nmod x {` en ligne ; une déclaration `mod x;` ne coupe
//! pas) et **sans leurs commentaires** (`//`, `///`,
//! `//!`, `/* … */`), puis les continuations de chaîne (`\` en fin de ligne) et
//! les blancs sont repliés, si bien qu'une requête coupée sur plusieurs lignes est
//! vue.
//!
//! ⚠️ **Angle mort assumé** : un nom de table **composé à l'exécution**
//! (`format!("SELECT … FROM {table}")`) n'est pas vu. La sauvegarde, l'export
//! global, le seed et l'effacement d'une société parcourent ainsi des listes de
//! tables dont `vat_rates` ; aucun ne choisit ni ne contrôle un taux. Leur liste
//! est ouverte par nature et n'est pas inventoriée ; cette garde établit seulement
//! qu'aucun SQL écrit en littéral ne lit `vat_rates` hors du dépôt.
//!
//! ⚠️ **Autre angle mort assumé** : l'assertion 3 ne voit pas un appel de
//! `list_all_by_company` par alias de module (`use …::vat_rates as vr;`) ni par
//! chemin relatif (`super::list_all_by_company`) ; elle cherche le nom qualifié
//! `vat_rates::list_all_by_company`.
//!
//! Chaque assertion a ses sondes : sans elles, la garde pourrait passer à vide.

use std::path::{Path, PathBuf};

use regex::Regex;

/// Le seul fichier où `vat_rates` se lit en SQL.
const DEPOT: &str = "crates/kesh-db/src/repositories/vat_rates.rs";

/// Ce fichier : il écrit les noms retirés en toutes lettres.
const SOI: &str = "crates/kesh-api/tests/vat_rates_acces_garde.rs";

/// Liste close des lectures SQL de `vat_rates` hors du dépôt : `(fichier, motif)`.
/// Vide : les deux sites de tva1-1a (installation du jeu suisse, catégorie d'un
/// code) ont été déplacés dans le dépôt.
const SITES_ADMIS: &[(&str, &str)] = &[];

/// Liste close des appelants de `vat_rates::list_all_by_company` : `(fichier,
/// motif)`.
const APPELANTS_LIST_ALL: &[(&str, &str)] = &[
    (
        "crates/kesh-api/src/routes/vat.rs",
        "vue historique `?history=true` (administration)",
    ),
    (
        "crates/kesh-api/src/exports/global.rs",
        "export global : toute la table, par construction",
    ),
];

/// Liste close des appelants de `vat_rates::historique_du_decompte` : `(fichier,
/// motif)` (revue de code P1 de la Story 83-1b, L-4).
const APPELANTS_HISTORIQUE_DU_DECOMPTE: &[(&str, &str)] = &[(
    "crates/kesh-db/src/repositories/vat_form.rs",
    "l'historique des taux du formulaire de décompte (Q-1-8)",
)];

/// Les fonctions de [`DEPOT`] qui peuvent écrire `PorteeTaux::Historique` (L-3).
const FONCTIONS_HISTORIQUE: &[&str] =
    &["find_for_category_at_date_historique", "taux_de_categorie"];

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Les `.rs` de `crates/*/<sous>`, en chemins relatifs à la racine.
fn sources(sous: &str) -> Vec<(String, String)> {
    let mut sortie = Vec::new();
    let crates = racine().join("crates");
    let mut pile: Vec<PathBuf> = std::fs::read_dir(&crates)
        .unwrap()
        .map(|e| e.unwrap().path().join(sous))
        .filter(|p| p.is_dir())
        .collect();
    while let Some(dir) = pile.pop() {
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                pile.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let rel = p
                    .strip_prefix(racine())
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let rel = rel.trim_start_matches("./").to_string();
                sortie.push((rel, std::fs::read_to_string(&p).unwrap()));
            }
        }
    }
    sortie.sort();
    assert!(sortie.len() > 10, "lecture à vide de crates/*/{sous}");
    sortie
}

/// Le source sans ses commentaires, chaînes et caractères gardés tels quels.
fn sans_commentaires(source: &str) -> String {
    let c: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < c.len() {
        // Commentaire de ligne.
        if c[i] == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // Commentaire de bloc, imbriqué.
        if c[i] == '/' && c.get(i + 1) == Some(&'*') {
            let mut prof = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    prof += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    prof -= 1;
                    i += 2;
                    if prof == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            out.push(' ');
            continue;
        }
        // Chaîne brute r"…", r#"…"#.
        if c[i] == 'r'
            && (i == 0 || !(c[i - 1].is_alphanumeric() || c[i - 1] == '_'))
            && matches!(c.get(i + 1), Some('"') | Some('#'))
        {
            let mut j = i + 1;
            let mut dieses = 0;
            while c.get(j) == Some(&'#') {
                dieses += 1;
                j += 1;
            }
            if c.get(j) == Some(&'"') {
                let fin: String = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', dieses))
                    .collect();
                let reste: String = c[j + 1..].iter().collect();
                let n = reste.find(&fin).map_or(reste.len(), |k| k + fin.len());
                out.extend(c[i..j + 1].iter());
                out.push_str(&reste[..n]);
                i = j + 1 + reste[..n].chars().count();
                continue;
            }
        }
        // Chaîne ordinaire.
        if c[i] == '"' {
            out.push('"');
            i += 1;
            while i < c.len() {
                out.push(c[i]);
                if c[i] == '\\' && i + 1 < c.len() {
                    out.push(c[i + 1]);
                    i += 2;
                    continue;
                }
                i += 1;
                if c[i - 1] == '"' {
                    break;
                }
            }
            continue;
        }
        // Caractère littéral ('x', '\n', '"') — non une durée de vie.
        if c[i] == '\'' {
            if c.get(i + 1) == Some(&'\\') {
                let mut j = i + 2;
                while j < c.len() && c[j] != '\'' {
                    j += 1;
                }
                out.extend(c[i..=j.min(c.len() - 1)].iter());
                i = j + 1;
                continue;
            }
            if c.get(i + 2) == Some(&'\'') {
                out.extend(c[i..i + 3].iter());
                i += 3;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// Le source de production : coupé au module de test, sans commentaires,
/// continuations et blancs repliés.
fn normalise(source: &str) -> String {
    // Coupe au premier module de test EN LIGNE (`mod x {`) : une déclaration
    // `#[cfg(test)]\nmod x;` posée en tête de fichier ne masque pas le reste.
    let module_de_test = Regex::new(r"#\[cfg\(test\)\]\r?\nmod \w+ \{").unwrap();
    let source = match module_de_test.find(source) {
        Some(m) => &source[..m.start()],
        None => source,
    };
    let texte = sans_commentaires(source);
    let continuation = Regex::new(r"\\\r?\n\s*").unwrap();
    let texte = continuation.replace_all(&texte, " ");
    let blancs = Regex::new(r"\s+").unwrap();
    blancs.replace_all(&texte, " ").into_owned()
}

/// Les accès SQL à `vat_rates` d'un texte normalisé.
fn acces_sql(texte: &str) -> Vec<String> {
    let motif =
        Regex::new(r"(?i)\b(?:FROM|JOIN|UPDATE)\s+(?:`?\w+`?\.)?`?vat_rates`?(?:[^\w]|$)").unwrap();
    motif
        .find_iter(texte)
        .map(|m| m.as_str().to_string())
        .collect()
}

/// Les fautes de l'assertion 1, pour des fichiers et une liste close donnés.
fn fautes_sql(fichiers: &[(String, String)], admis: &[(&str, &str)]) -> Vec<String> {
    let mut f = Vec::new();
    let mut vus = Vec::new();
    for (nom, source) in fichiers {
        if nom == DEPOT {
            continue;
        }
        let sites = acces_sql(&normalise(source));
        if sites.is_empty() {
            continue;
        }
        if admis.iter().any(|(a, _)| a == nom) {
            vus.push(nom.clone());
        } else {
            f.push(format!(
                "{nom} : SQL sur vat_rates hors du dépôt : {sites:?}"
            ));
        }
    }
    for (a, motif) in admis {
        if !vus.iter().any(|v| v == a) {
            f.push(format!("{a} ({motif}) : entrée sans cible"));
        }
    }
    f
}

/// Les noms retirés, composés pour que ce fichier ne soit pas son propre site.
fn retires() -> Vec<String> {
    [
        ["find_active", "_by_rate"],
        ["verify_vat_rates", "_against_db"],
        ["validate_vat", "_rate"],
        ["VAT_REJECTED", "_MSG"],
        ["list_active", "_for_company"],
    ]
    .iter()
    .map(|p| p.concat())
    .collect()
}

fn fautes_retires(fichiers: &[(String, String)]) -> Vec<String> {
    let noms = retires();
    let motif = Regex::new(&format!(r"\b(?:{})\b", noms.join("|"))).unwrap();
    let mut f = Vec::new();
    for (nom, source) in fichiers {
        if nom == SOI {
            continue;
        }
        for m in motif.find_iter(source) {
            f.push(format!("{nom} : accès retiré « {} »", m.as_str()));
        }
    }
    f
}

fn fautes_list_all(fichiers: &[(String, String)], admis: &[(&str, &str)]) -> Vec<String> {
    let qualifie = Regex::new(r"\bvat_rates::list_all_by_company\b").unwrap();
    let importe = Regex::new(r"\buse [^;]*vat_rates::\{[^}]*\blist_all_by_company\b").unwrap();
    let mut f = Vec::new();
    let mut vus = Vec::new();
    for (nom, source) in fichiers {
        let texte = normalise(source);
        if !(qualifie.is_match(&texte) || importe.is_match(&texte)) {
            continue;
        }
        if admis.iter().any(|(a, _)| a == nom) {
            vus.push(nom.clone());
        } else {
            f.push(format!(
                "{nom} : appelle vat_rates::list_all_by_company hors de la liste close"
            ));
        }
    }
    for (a, motif) in admis {
        if !vus.iter().any(|v| v == a) {
            f.push(format!("{a} ({motif}) : entrée sans cible"));
        }
    }
    f
}

/// Les fautes de l'assertion 5 (L-4) : appelants de `historique_du_decompte`
/// hors de la liste close, qualifiés (`vat_rates::historique_du_decompte`) ou
/// importés dans une accolade.
fn fautes_historique_du_decompte(
    fichiers: &[(String, String)],
    admis: &[(&str, &str)],
) -> Vec<String> {
    let qualifie = Regex::new(r"\bvat_rates::historique_du_decompte\b").unwrap();
    let importe = Regex::new(r"\buse [^;]*vat_rates::\{[^}]*\bhistorique_du_decompte\b").unwrap();
    let mut f = Vec::new();
    let mut vus = Vec::new();
    for (nom, source) in fichiers {
        let texte = normalise(source);
        if !(qualifie.is_match(&texte) || importe.is_match(&texte)) {
            continue;
        }
        if admis.iter().any(|(a, _)| a == nom) {
            vus.push(nom.clone());
        } else {
            f.push(format!(
                "{nom} : appelle vat_rates::historique_du_decompte hors de la liste close"
            ));
        }
    }
    for (a, motif) in admis {
        if !vus.iter().any(|v| v == a) {
            f.push(format!("{a} ({motif}) : entrée sans cible"));
        }
    }
    f
}

/// Les fautes de l'assertion 5 (L-3) : `PorteeTaux::Historique` hors de
/// [`DEPOT`], ou dans une fonction du dépôt qui n'est pas de
/// [`FONCTIONS_HISTORIQUE`] (la fonction est la dernière `fn` qui précède).
fn fautes_portee_historique(fichiers: &[(String, String)]) -> Vec<String> {
    let motif =
        Regex::new(r"\bPorteeTaux::Historique\b|\bPorteeTaux::\{[^}]*\bHistorique\b").unwrap();
    let fonction = Regex::new(r"\bfn (\w+)").unwrap();
    let mut f = Vec::new();
    for (nom, source) in fichiers {
        // Ce fichier écrit le nom dans ses motifs et ses sondes.
        if nom == SOI {
            continue;
        }
        let texte = normalise(source);
        for m in motif.find_iter(&texte) {
            if nom != DEPOT {
                f.push(format!("{nom} : PorteeTaux::Historique hors du dépôt"));
                continue;
            }
            let dans = fonction
                .captures_iter(&texte[..m.start()])
                .last()
                .map(|c| c[1].to_string())
                .unwrap_or_default();
            if !FONCTIONS_HISTORIQUE.contains(&dans.as_str()) {
                f.push(format!(
                    "{nom} : PorteeTaux::Historique dans `{dans}`, hors de {FONCTIONS_HISTORIQUE:?}"
                ));
            }
        }
    }
    f
}

#[test]
fn historique_du_decompte_n_a_que_ses_appelants() {
    let f = fautes_historique_du_decompte(&sources("src"), APPELANTS_HISTORIQUE_DU_DECOMPTE);
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
fn la_portee_historique_ne_sert_pas_la_validation_d_un_document() {
    let mut fichiers = sources("src");
    fichiers.extend(sources("tests"));
    let f = fautes_portee_historique(&fichiers);
    assert!(f.is_empty(), "{f:#?}");
    // Sonde de lecture à vide : le dépôt l'écrit bien, dans ses deux fonctions.
    let depot = fichiers.iter().find(|(n, _)| n == DEPOT).expect("dépôt lu");
    let texte = normalise(&depot.1);
    assert!(
        texte.matches("PorteeTaux::Historique(").count() >= 2,
        "garde à vide : le dépôt n'écrit plus PorteeTaux::Historique"
    );
}

#[test]
fn aucun_sql_sur_vat_rates_hors_du_depot() {
    let f = fautes_sql(&sources("src"), SITES_ADMIS);
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
fn les_acces_non_dates_retires_ne_reparaissent_pas() {
    let mut fichiers = sources("src");
    fichiers.extend(sources("tests"));
    let f = fautes_retires(&fichiers);
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
fn list_all_by_company_n_a_que_ses_appelants() {
    let f = fautes_list_all(&sources("src"), APPELANTS_LIST_ALL);
    assert!(f.is_empty(), "{f:#?}");
}

// ---------------------------------------------------------------------------
// Sondes
// ---------------------------------------------------------------------------

fn un(nom: &str, source: &str) -> Vec<(String, String)> {
    vec![(nom.to_string(), source.to_string())]
}

#[test]
fn sonde_un_sql_sur_une_ligne_est_releve() {
    let f = fautes_sql(
        &un(
            "crates/x/src/a.rs",
            r#"let q = "SELECT rate FROM vat_rates WHERE id = ?";"#,
        ),
        &[],
    );
    assert_eq!(f.len(), 1, "{f:?}");
}

#[test]
fn sonde_un_sql_coupe_par_une_continuation_est_releve() {
    let f = fautes_sql(
        &un(
            "crates/x/src/a.rs",
            "let q = \"SELECT rate \\\n         FROM \\\n         vat_rates WHERE id = ?\";",
        ),
        &[],
    );
    assert_eq!(f.len(), 1, "{f:?}");
}

#[test]
fn sonde_apostrophes_inverses_et_nom_qualifie_sont_releves() {
    for q in [
        "let q = \"SELECT 1 FROM `vat_rates`\";",
        "let q = \"SELECT 1 FROM kesh.vat_rates\";",
        "let q = \"SELECT 1 FROM `kesh`.`vat_rates` v\";",
        "let q = \"SELECT 1 FROM t JOIN vat_rates v ON 1\";",
        "let q = \"UPDATE vat_rates SET active = 0\";",
    ] {
        assert_eq!(fautes_sql(&un("crates/x/src/a.rs", q), &[]).len(), 1, "{q}");
    }
    // Un autre nom de table qui commence pareil n'est pas un site.
    assert!(
        fautes_sql(
            &un(
                "crates/x/src/a.rs",
                "let q = \"SELECT 1 FROM vat_rates_x\";"
            ),
            &[]
        )
        .is_empty()
    );
}

#[test]
fn sonde_un_sql_en_commentaire_ou_en_test_n_est_pas_releve() {
    for s in [
        "// SELECT rate FROM vat_rates\nfn f() {}",
        "/// SELECT rate FROM vat_rates\nfn f() {}",
        "/* SELECT rate\n FROM vat_rates */ fn f() {}",
        "fn f() {}\n#[cfg(test)]\nmod tests { const Q: &str = \"SELECT 1 FROM vat_rates\"; }",
    ] {
        assert!(
            fautes_sql(&un("crates/x/src/a.rs", s), &[]).is_empty(),
            "{s}"
        );
    }
    // Un module de test DÉCLARÉ en tête (`mod x;`) ne masque pas la production
    // qui suit (L-5 de la revue P1).
    let s = "#[cfg(test)]\nmod essai;\nfn f() { let q = \"SELECT 1 FROM vat_rates\"; }";
    assert_eq!(fautes_sql(&un("crates/x/src/a.rs", s), &[]).len(), 1);
    // Une URL dans une chaîne ne coupe pas la ligne : le SQL qui la suit est vu.
    let s = "let u = \"https://x\"; let q = \"SELECT 1 FROM vat_rates\";";
    assert_eq!(fautes_sql(&un("crates/x/src/a.rs", s), &[]).len(), 1);
}

/// Story 81-1c (AC-3) — les fonctions du dépôt dont les lectures restent sans
/// filtre de juridiction : `(fonction, motif)`.
const SANS_JURIDICTION: &[(&str, &str)] = &[
    (
        "list_all_by_company",
        "historique et export : tous les taux, colonne rendue",
    ),
    (
        "find_by_id_for_company",
        "lecture par identifiant ; les routes suisses décident sur la colonne",
    ),
];

/// Les fautes de l'assertion 4 sur le source du dépôt : chaque requête qui
/// contient `FROM vat_rates` (la chaîne littérale qui la porte, jusqu'à son
/// guillemet fermant) doit porter `jurisdiction = ?`, sauf dans une fonction de
/// [`SANS_JURIDICTION`] (la fonction est la dernière `fn` qui précède la
/// requête).
fn fautes_juridiction(source_du_depot: &str) -> Vec<String> {
    let texte = normalise(source_du_depot);
    let fonction = Regex::new(r"\bfn (\w+)").unwrap();
    let requete = Regex::new(r#"FROM vat_rates[^"]*""#).unwrap();
    let mut fautes = Vec::new();
    let mut vues = 0;
    for m in requete.find_iter(&texte) {
        vues += 1;
        let nom = fonction
            .captures_iter(&texte[..m.start()])
            .last()
            .map(|c| c[1].to_string())
            .unwrap_or_default();
        if SANS_JURIDICTION.iter().any(|(f, _)| *f == nom) {
            continue;
        }
        // La requête entière : depuis le guillemet ouvrant de sa chaîne.
        let debut = texte[..m.start()].rfind('"').unwrap_or(0);
        let sql = &texte[debut..m.end()];
        if !sql.contains("jurisdiction = ?") {
            fautes.push(format!("{nom} : requête sans `jurisdiction = ?` : {sql}"));
        }
    }
    if vues == 0 {
        fautes.push("aucune requête `FROM vat_rates` lue : garde à vide".into());
    }
    fautes
}

#[test]
fn toute_lecture_du_depot_porte_la_juridiction() {
    let source = std::fs::read_to_string(racine().join(DEPOT)).unwrap();
    let f = fautes_juridiction(&source);
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
fn sonde_une_lecture_sans_juridiction_est_relevee() {
    let source = std::fs::read_to_string(racine().join(DEPOT)).unwrap();
    // Copie du dépôt dont la clause est retirée : la garde rougit.
    let copie = source.replace("jurisdiction = ? AND ", "");
    assert_ne!(copie, source, "sonde : clause introuvable dans le dépôt");
    assert!(!fautes_juridiction(&copie).is_empty());
    // Une fonction exemptée n'est pas relevée ; une autre l'est.
    let s = "fn list_all_by_company() { let q = \"SELECT 1 FROM vat_rates WHERE id = ?\"; }";
    assert!(fautes_juridiction(s).is_empty());
    let s = "fn autre() { let q = \"SELECT 1 FROM vat_rates WHERE id = ?\"; }";
    assert_eq!(fautes_juridiction(s).len(), 1);
    let s = "fn autre() { let q = \"SELECT 1 FROM vat_rates WHERE jurisdiction = ? AND id = ?\"; }";
    assert!(fautes_juridiction(s).is_empty());
    // Sans requête : la garde ne passe pas à vide.
    assert_eq!(fautes_juridiction("fn f() {}").len(), 1);
}

#[test]
fn sonde_le_depot_est_exempte() {
    assert!(fautes_sql(&un(DEPOT, "let q = \"SELECT 1 FROM vat_rates\";"), &[]).is_empty());
}

#[test]
fn sonde_une_entree_sans_cible_rougit() {
    let f = fautes_sql(
        &un("crates/x/src/a.rs", "fn f() {}"),
        &[("crates/x/src/a.rs", "disparu")],
    );
    assert!(f.iter().any(|x| x.contains("sans cible")), "{f:?}");
    let f = fautes_list_all(
        &un("crates/x/src/a.rs", "fn f() {}"),
        &[("crates/x/src/a.rs", "disparu")],
    );
    assert!(f.iter().any(|x| x.contains("sans cible")), "{f:?}");
}

#[test]
fn sonde_un_nom_retire_dans_un_autre_fichier_est_releve() {
    for nom in retires() {
        let f = fautes_retires(&un(
            "crates/x/tests/a.rs",
            &format!("fn g() {{ {nom}(); }}"),
        ));
        assert_eq!(f.len(), 1, "{nom} : {f:?}");
    }
    // Mot entier : un nom qui en a un pour préfixe n'est pas relevé.
    let prefixe = format!("{}s_at_date", ["validate_vat", "_rate"].concat());
    assert!(
        fautes_retires(&un(
            "crates/x/tests/a.rs",
            &format!("fn g() {{ {prefixe}(); }}")
        ))
        .is_empty()
    );
    // Ce fichier est exempté par son chemin.
    assert!(fautes_retires(&un(SOI, &retires().join(" "))).is_empty());
}

#[test]
fn sonde_un_appel_de_list_all_by_company_hors_liste_est_releve() {
    for s in [
        "fn f() { vat_rates::list_all_by_company(&p, 1); }",
        "use kesh_db::repositories::vat_rates::{self, list_all_by_company};\nfn f() {}",
    ] {
        let f = fautes_list_all(&un("crates/x/src/a.rs", s), &[]);
        assert_eq!(f.len(), 1, "{s} : {f:?}");
    }
    // Le nom nu d'un autre dépôt n'est pas visé.
    assert!(
        fautes_list_all(
            &un(
                "crates/x/src/a.rs",
                "fn f() { contacts::list_all_by_company(&p, 1); }"
            ),
            &[]
        )
        .is_empty()
    );
}

#[test]
fn sonde_un_appel_de_historique_du_decompte_hors_liste_est_releve() {
    for s in [
        "fn f() { vat_rates::historique_du_decompte(&p, 1, j); }",
        "use kesh_db::repositories::vat_rates::{self, historique_du_decompte};\nfn f() {}",
    ] {
        let f = fautes_historique_du_decompte(&un("crates/x/src/a.rs", s), &[]);
        assert_eq!(f.len(), 1, "{s} : {f:?}");
    }
    // Le dépôt lui-même (la définition) et un autre nom ne sont pas visés.
    assert!(
        fautes_historique_du_decompte(
            &un(
                "crates/x/src/a.rs",
                "fn f() { vat_form::historique_des_taux(&p, 1); }"
            ),
            &[]
        )
        .is_empty()
    );
    // Une entrée sans cible rougit.
    let f = fautes_historique_du_decompte(
        &un("crates/x/src/a.rs", "fn f() {}"),
        &[("crates/x/src/a.rs", "disparu")],
    );
    assert!(f.iter().any(|x| x.contains("sans cible")), "{f:?}");
}

#[test]
fn sonde_la_portee_historique_hors_de_ses_fonctions_est_relevee() {
    // Hors du dépôt : relevée.
    let f = fautes_portee_historique(&un(
        "crates/x/src/a.rs",
        "fn f() { vat_rates::rates_not_valid(&p, 1, j, PorteeTaux::Historique(d), &t); }",
    ));
    assert_eq!(f.len(), 1, "{f:?}");
    // Dans le dépôt : admise dans ses deux fonctions, relevée ailleurs.
    let admise = "fn find_for_category_at_date_historique() { PorteeTaux::Historique(d) }";
    assert!(fautes_portee_historique(&un(DEPOT, admise)).is_empty());
    let admise = "fn taux_de_categorie() { match p { PorteeTaux::Historique(_) => 1 } }";
    assert!(fautes_portee_historique(&un(DEPOT, admise)).is_empty());
    let autre = "fn rates_not_valid() { let (p, d) = PorteeTaux::Historique(j).predicat(); }";
    assert_eq!(fautes_portee_historique(&un(DEPOT, autre)).len(), 1);
    // Dans un module de test de fin de fichier : non lu (le dépôt teste son prédicat).
    let test = "fn f() {}\n#[cfg(test)]\nmod tests { fn t() { PorteeTaux::Historique(d); } }";
    assert!(fautes_portee_historique(&un(DEPOT, test)).is_empty());
}
