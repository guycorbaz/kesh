//! Story 2067a (T-26, C9, AC 14, M17) — le bouton de l'avertissement d'inactivité
//! (#895) se nomme « Continuer ma session » dans les **quatre** catalogues.
//!
//! Un test de cohérence des catalogues ne voit pas une valeur restée ancienne : la
//! clé existe toujours. Ce test lit donc les quatre `.ftl` et refuse les anciennes
//! valeurs de `session-idle-warning-stay` **et** de `session-idle-warning-announce`
//! (qui cite le libellé du bouton).

use std::path::PathBuf;

fn catalogue(locale: &str) -> String {
    let chemin = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("locales")
        .join(locale)
        .join("messages.ftl");
    std::fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{} : {e}", chemin.display()))
}

/// La valeur d'une clé (`cle = valeur`, sur une ligne).
fn valeur(source: &str, cle: &str) -> String {
    let prefixe = format!("{cle} = ");
    source
        .lines()
        .find_map(|l| l.strip_prefix(&prefixe))
        .unwrap_or_else(|| panic!("clé absente : {cle}"))
        .trim()
        .to_string()
}

/// (locale, nouveau libellé, ancien libellé du bouton).
const LIBELLES: [(&str, &str, &str); 4] = [
    ("fr-CH", "Continuer ma session", "Rester connecté"),
    ("de-CH", "Sitzung fortsetzen", "Angemeldet bleiben"),
    ("en-CH", "Continue my session", "Stay signed in"),
    ("it-CH", "Continua la sessione", "Resta connesso"),
];

#[test]
fn le_bouton_est_renomme_dans_les_quatre_catalogues() {
    for (locale, nouveau, ancien) in LIBELLES {
        let source = catalogue(locale);
        let bouton = valeur(&source, "session-idle-warning-stay");
        assert_eq!(bouton, nouveau, "{locale} : libellé du bouton");
        assert_ne!(bouton, ancien, "{locale} : ancienne valeur du bouton");
        let annonce = valeur(&source, "session-idle-warning-announce");
        assert!(
            annonce.contains(nouveau),
            "{locale} : l'annonce doit citer le libellé neuf « {nouveau} » : {annonce}"
        );
        assert!(
            !annonce.contains(ancien),
            "{locale} : l'annonce cite encore l'ancien libellé « {ancien} » : {annonce}"
        );
    }
}
