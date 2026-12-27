//! Story 108-1 (#936, AC5, D4) — garde d'architecture : toute panne de base
//! d'une proposition de rapprochement passe par **un seul** constructeur,
//! `database_error_de_lot` (`routes/reconciliation.rs`), qui écrit le
//! détail au journal et rend un `details.message` **fixe**.
//!
//! **Un seul verrou** : la chaîne `"DATABASE_ERROR"` (guillemets compris)
//! apparaît **exactement une fois** dans le code de production des sept
//! fichiers qui construisent un `failed[]` de rapprochement ou du lot des
//! factures de loyer (Story 80-5a), et cette
//! occurrence est dans `reconciliation.rs` (le constructeur). Zéro est aussi
//! un échec : un constructeur qui rendrait un code interpolé ne compterait
//! plus. Un fichier absent fait échouer la garde (`expect` à la lecture).
//!
//! La source passe par `common/source_assainie.rs` (« pas de parseur neuf ») :
//! commentaires de ligne et doc-comments retirés, blocs `#[cfg(test)]`
//! masqués par appariement d'accolades — les assertions des tests unitaires
//! (`assert_eq!(f.error_code, "DATABASE_ERROR")`) ne comptent donc pas.
//!
//! ⚠️ **Ce que la garde ne prouve pas** (fiche 108-1, § *Cas rares*) :
//!
//! - la **non-fuite** elle-même : elle se prouve par le comportement (tests
//!   unitaires de chaque classement, e2e de `POST /reconciliation/accept` avec
//!   une panne provoquée par un déclencheur) ;
//! - un site qui obtiendrait le code sans le littéral (`DbError::error_code()`
//!   rend `"DATABASE_ERROR"` pour `DbError::Sqlx`, ou une constante d'alias) ;
//! - un fichier hors des sept (`invoice_email.rs`, autre lot, porte son propre
//!   `"DATABASE_ERROR"` sans texte) ;
//! - un `//` **dans une chaîne** placée avant le littéral sur la même ligne
//!   (limite de `strip_line_comments`) ;
//! - un `#[cfg(test)]` qui ne serait pas seul sur sa ligne (`source_assainie`
//!   ne masque que l'attribut exact) ;
//! - la recopie d'une erreur sous un **autre** code : les refus de conversion
//!   des prestataires (`FX_RATE_INVALID`, `conversion_refused`) rendent un
//!   `message` constant, et le code de production de cinq fichiers n'a aucun
//!   formatage `Debug`, gardé par `debug_format_garde.rs` (#2175, Story 110-4).
//!   Les autres sites ne sont pas couverts.

#[path = "common/source_assainie.rs"]
mod assainissement;

use assainissement::{racine_crates, source_assainie};

/// Les sept fichiers qui construisent un `failed[]` : les six du rapprochement et le
/// lot des factures de loyer (Story 80-5a), relatifs
/// à `crates/kesh-api/src/routes/`.
const FICHIERS: [&str; 7] = [
    "reconciliation.rs",
    "lease_invoices.rs",
    "reconciliation_vat.rs",
    "reconciliation_group.rs",
    "provider_accept.rs",
    "wise.rs",
    "stripe.rs",
];

/// Le fichier qui doit porter l'unique occurrence (le constructeur).
const FICHIER_DU_CONSTRUCTEUR: &str = "reconciliation.rs";

/// Le littéral compté, guillemets compris.
const LITTERAL: &str = "\"DATABASE_ERROR\"";

/// Le nombre d'occurrences du littéral dans la **production** d'une source.
fn compte(brut: &str) -> usize {
    source_assainie(brut).matches(LITTERAL).count()
}

#[test]
fn database_error_n_est_construit_que_par_le_constructeur() {
    let routes = racine_crates().join("kesh-api/src/routes");
    let mut par_fichier = Vec::new();
    for nom in FICHIERS {
        let chemin = routes.join(nom);
        let brut = std::fs::read_to_string(&chemin)
            .unwrap_or_else(|e| panic!("lire {} : {e}", chemin.display()));
        par_fichier.push((nom, compte(&brut)));
    }
    let total: usize = par_fichier.iter().map(|(_, n)| n).sum();
    assert_eq!(
        total, 1,
        "`\"DATABASE_ERROR\"` doit apparaître exactement une fois en production \
         (dans `reconciliation.rs`, le fichier du constructeur `database_error_de_lot` ; la garde compte par fichier, non par fonction) ; décompte par fichier : \
         {par_fichier:?}. Un site de panne de base passe par le constructeur."
    );
    let (fichier, _) = par_fichier
        .iter()
        .find(|(_, n)| *n == 1)
        .expect("une occurrence");
    assert_eq!(
        *fichier, FICHIER_DU_CONSTRUCTEUR,
        "l'unique occurrence doit être dans `reconciliation.rs`, le fichier du \
         constructeur (la garde vérifie le fichier, non la fonction)"
    );
}

/// Le texte du constructeur prescrit (fiche, § *Conception* 1).
const CONSTRUCTEUR: &str = r#"
pub(super) fn database_error_failed_proposal(
    bank_transaction_id: i64,
    context: &str,
    err: &dyn std::fmt::Display,
) -> FailedProposal {
    tracing::error!(bank_transaction_id, context, error = %err, "erreur de base");
    FailedProposal {
        bank_transaction_id,
        error_code: "DATABASE_ERROR".to_string(),
        details: Some(serde_json::json!({ "message": DATABASE_ERROR_MESSAGE })),
    }
}
"#;

#[test]
fn sonde_constructeur_prescrit_compte_un() {
    assert_eq!(compte(CONSTRUCTEUR), 1);
}

#[test]
fn sonde_second_litteral_compte_deux() {
    let source = format!(
        "{CONSTRUCTEUR}\nfn site() -> FailedProposal {{\n    FailedProposal {{\n        \
         bank_transaction_id: 1,\n        error_code: \"DATABASE_ERROR\".to_string(),\n        \
         details: None,\n    }}\n}}\n"
    );
    assert_eq!(compte(&source), 2);
}

#[test]
fn sonde_tests_et_commentaires_ne_comptent_pas() {
    let source = format!(
        "{CONSTRUCTEUR}\n\
         /// Rend `\"DATABASE_ERROR\"` pour une panne.\n\
         fn autre() {{}} // \"DATABASE_ERROR\" en fin de ligne\n\
         #[cfg(test)]\n\
         mod x {{\n    \
             #[test]\n    \
             fn t() {{\n        \
                 assert_eq!(f.error_code, \"DATABASE_ERROR\");\n    \
             }}\n\
         }}\n\
         fn apres_les_tests() {{}}\n"
    );
    assert_eq!(compte(&source), 1);
    // Le code qui suit le bloc de test reste lu.
    assert!(source_assainie(&source).contains("fn apres_les_tests"));
}
