//! Story 85-3 (AC-9) — garde de source : toute facture **créée** par du code de
//! production prend la règle des pièces neuves, `VatRounding::POUR_UNE_PIECE_NEUVE`.
//!
//! Lit chaque fichier `crates/*/src/**/*.rs` **jusqu'au premier `#[cfg(test)]` en
//! colonne 0** (sans `trim()` : un `#[cfg(test)]` indenté, méthode d'aide d'un
//! `impl`, couperait la lecture avant du code de production) ; ignore `tests/`.
//! Chaque construction `NewInvoice {` (motif `NewInvoice\s*\{`, saut de ligne et
//! absence d'espace compris) y doit porter, **dans son propre bloc** (accolades
//! comptées jusqu'à la fermante), un champ `vat_rounding:` égal à la constante — un
//! `Default::default()` (`per_line`), un `PerLine` explicite ou un champ absent
//! (`..` compris) rougit. **Sonde positive** : les deux appelants nommés par la
//! fiche (la route de création et les données de démonstration) sont retrouvés,
//! sans quoi le garde échoue — un garde qui ne lit rien ne rougit jamais. Le
//! balayeur lui-même est éprouvé sur des formes écrites à la main.
//!
//! Sans base de données.

use std::path::{Path, PathBuf};

use regex::Regex;

fn fichiers_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("répertoire lisible") {
        let p = e.expect("entrée").path();
        if p.is_dir() {
            fichiers_rs(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Le code de production d'un fichier : jusqu'au premier `#[cfg(test)]` en
/// colonne 0.
fn production(source: &str) -> String {
    source
        .lines()
        .take_while(|l| !l.starts_with("#[cfg(test)]"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Le verdict d'une construction `NewInvoice { … }`.
#[derive(Debug, PartialEq)]
enum Verdict {
    /// `vat_rounding: VatRounding::POUR_UNE_PIECE_NEUVE`.
    PieceNeuve,
    /// Une autre valeur (texte du champ).
    Autre(String),
    /// Aucun champ `vat_rounding` dans le bloc.
    Absent,
}

/// Les constructions `NewInvoice { … }` d'un texte : (numéro de ligne, verdict).
/// Le bloc va de l'accolade ouvrante à sa fermante (accolades comptées) ; seul un
/// champ `vat_rounding:` **de ce bloc** (profondeur 1) compte.
fn constructions(texte: &str) -> Vec<(usize, Verdict)> {
    let motif = Regex::new(r"\bNewInvoice\s*\{").unwrap();
    let mut rendu = Vec::new();
    for m in motif.find_iter(texte) {
        let avant = &texte[..m.start()];
        // Une définition ou un `impl`, non une construction.
        let mot = avant
            .trim_end()
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or("");
        if matches!(mot, "struct" | "impl" | "for") {
            continue;
        }
        let ligne = avant.matches('\n').count() + 1;
        let corps = &texte[m.end()..];
        let mut profondeur = 1usize;
        let mut champ = None;
        let octets = corps.as_bytes();
        let mut i = 0;
        while i < octets.len() {
            match octets[i] {
                b'{' => profondeur += 1,
                b'}' => {
                    profondeur -= 1;
                    if profondeur == 0 {
                        break;
                    }
                }
                b'v' if profondeur == 1 && corps[i..].starts_with("vat_rounding") => {
                    let reste = corps[i + "vat_rounding".len()..].trim_start();
                    if let Some(valeur) = reste.strip_prefix(':') {
                        let valeur = valeur.trim_start();
                        let bout = valeur.find([',', '\n', '}']).unwrap_or(valeur.len());
                        champ = Some(valeur[..bout].trim().to_string());
                    }
                }
                _ => {}
            }
            i += 1;
        }
        let verdict = match champ {
            Some(v)
                if v == "VatRounding::POUR_UNE_PIECE_NEUVE"
                    || v.ends_with("::VatRounding::POUR_UNE_PIECE_NEUVE") =>
            {
                Verdict::PieceNeuve
            }
            Some(v) => Verdict::Autre(v),
            None => Verdict::Absent,
        };
        rendu.push((ligne, verdict));
    }
    rendu
}

#[test]
fn le_balayeur_reconnait_les_formes() {
    let texte = "pub struct NewInvoice {\n    pub vat_rounding: VatRounding,\n}\n\
        impl Default for NewInvoice {\n    fn default() -> Self { todo!() }\n}\n\
        let a = NewInvoice{ vat_rounding: Default::default(), lines: vec![] };\n\
        let b = NewInvoice\n{\n    lines: vec![NewInvoiceLine { x: 1 }],\n    ..base\n};\n\
        let c = NewInvoice {\n    vat_rounding: VatRounding::POUR_UNE_PIECE_NEUVE,\n};\n\
        let d = NewInvoice { inner: X { vat_rounding: VatRounding::POUR_UNE_PIECE_NEUVE }, };\n\
        let e = NewInvoice {\n    vat_rounding: kesh_core::accounting::VatRounding::POUR_UNE_PIECE_NEUVE,\n};";
    let vu: Vec<Verdict> = constructions(texte).into_iter().map(|(_, v)| v).collect();
    assert_eq!(
        vu,
        vec![
            Verdict::Autre("Default::default()".into()),
            Verdict::Absent,
            Verdict::PieceNeuve,
            Verdict::Absent,
            Verdict::PieceNeuve,
        ]
    );
}

#[test]
fn toute_facture_creee_en_production_arrondit_par_taux() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut fichiers = Vec::new();
    for c in std::fs::read_dir(&crates).expect("crates") {
        let src = c.expect("crate").path().join("src");
        if src.is_dir() {
            fichiers_rs(&src, &mut fichiers);
        }
    }
    assert!(fichiers.len() > 50, "lecture des sources à vide");

    let mut fautes = Vec::new();
    let mut appelants: Vec<String> = Vec::new();
    for f in &fichiers {
        let source = std::fs::read_to_string(f).expect("source lisible");
        for (ligne, verdict) in constructions(&production(&source)) {
            let lieu = format!("{}:{ligne}", f.display());
            match verdict {
                Verdict::PieceNeuve => appelants.push(lieu),
                Verdict::Autre(v) => fautes.push(format!("{lieu} : vat_rounding: {v}")),
                Verdict::Absent => fautes.push(format!("{lieu} : champ vat_rounding absent")),
            }
        }
    }
    assert!(
        fautes.is_empty(),
        "constructions de NewInvoice de production hors de la règle des pièces neuves :\n{}",
        fautes.join("\n")
    );
    // Sonde positive : la route de création et les données de démonstration.
    for attendu in ["kesh-api/src/routes/invoices.rs", "kesh-seed/src/pieges.rs"] {
        assert!(
            appelants.iter().any(|a| a.contains(attendu)),
            "sonde positive : {attendu} introuvable parmi {appelants:?}"
        );
    }
}
