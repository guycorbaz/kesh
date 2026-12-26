//! Story 84-6a (AC-16) — l'inventaire **clos** des sites du code de production
//! qui écrivent un décompte de TVA ou ses pièces : **toute** écriture SQL qui
//! nomme `vat_returns` ou `vat_return_documents` — insertion comprise — dans
//! les sources `crates/*/src` est dans la liste écrite ci-dessous, nommée par
//! son fichier, sa fonction, son verbe et sa table ; un site neuf fait rougir la
//! garde.
//!
//! **Le classeur est celui du dépôt, réemployé** (revue de code P1, M1) :
//! `kesh_db::sql_lexical` (`split_statements`, `est_ecriture` — premier
//! mot-clé `INSERT`, `REPLACE`, `UPDATE`, `DELETE`, `TRUNCATE`, `LOAD`, CTE
//! comprises — et `tables_nommees` — accents graves, qualificatifs et alias
//! retirés, tables d'une jointure et d'une liste multi-tables comprises), sur
//! les littéraux de chaîne extraits par l'analyse lexicale partagée des tests
//! (`crates/kesh-db/tests/lexique`), hors blocs `#[cfg(test)]`. On ne liste
//! pas des formes : on classe toute écriture qui nomme la table (P7 :
//! « détecter, c'est chercher large »). Une insertion portant `ON DUPLICATE
//! KEY UPDATE` réécrit une ligne existante : elle est classée à part
//! (`INSERT … ON DUPLICATE KEY UPDATE`), et aucune n'est admise.
//!
//! « Un décompte déposé ne se réécrit jamais » (conception § 0) : les seules
//! écritures d'un non-brouillon sont les trois transitions `filed → reopened`
//! ([`mark_reopened_in_tx`]), `reopened → superseded` ([`mark_filed_in_tx`]
//! d'un rectificatif) et `reopened → filed` ([`mark_reopened_refiled_in_tx`], au
//! dépôt d'une concordance annuelle, C-0-16) ; le dépôt lui-même passe un
//! brouillon à `filed` ([`mark_filed_in_tx`]) ; seul un brouillon se supprime
//! ([`delete_draft_in_tx`]) ; les insertions créent un brouillon
//! ([`create_draft_in_tx`]) ou une pièce ([`insert_in_tx`]). Aucune pièce ne se
//! modifie ni ne se supprime (art. 70 LTVA). Story tva4b-1 : `settlement_entry_id`
//! s'écrit par [`mark_settled_in_tx`] (la comptabilisation) et
//! [`clear_settlement_in_tx`] (son annulation) seulement ; l'historique
//! `vat_return_settlement_cancellations` par insertion seule
//! ([`insert_settlement_cancellation_in_tx`]). Story tva4b-3 : `rf_reference` et
//! `amount_due` s'écrivent par [`set_payment_in_tx`] seule (sur un non-brouillon
//! non payé ; inventaire propre : `kesh-db/tests/vat_returns_payment.rs`). Story
//! tva4b-4 : `payment_entry_id` s'écrit par `vat_liabilities::mark_paid_in_tx`
//! et `vat_liabilities::clear_payment_in_tx` seulement (inventaire propre :
//! `kesh-api/tests/vat_payment_inventory.rs`).
//!
//! **Angles morts assumés** : (1) la restauration d'une sauvegarde complète
//! vide et remplit les tables par un nom de table **composé** (`format!`,
//! `TABLES_TO_TRUNCATE`, `kesh-db/src/backup.rs`) — geste d'installation, hors
//! du gel (conception § 11, risque 5) ; `tables_nommees` rend `{table}`, qui ne
//! nomme pas les tables gardées ; (2) une requête assemblée de plusieurs
//! littéraux dont aucun, seul, ne porte le verbe et la table ; (3) une écriture
//! par procédure stockée (`CALL`) ; (4) les fichiers de test séparés d'un module
//! de `src/` (`*_tests.rs`, `tests.rs`), écartés comme le code de test.
//!
//! [`mark_reopened_in_tx`]: kesh_db::repositories::vat_returns::mark_reopened_in_tx
//! [`mark_filed_in_tx`]: kesh_db::repositories::vat_returns::mark_filed_in_tx
//! [`mark_reopened_refiled_in_tx`]: kesh_db::repositories::vat_returns::mark_reopened_refiled_in_tx
//! [`delete_draft_in_tx`]: kesh_db::repositories::vat_returns::delete_draft_in_tx
//! [`create_draft_in_tx`]: kesh_db::repositories::vat_returns::create_draft_in_tx
//! [`insert_in_tx`]: kesh_db::repositories::vat_return_documents::insert_in_tx
//! [`mark_settled_in_tx`]: kesh_db::repositories::vat_returns::mark_settled_in_tx
//! [`clear_settlement_in_tx`]: kesh_db::repositories::vat_returns::clear_settlement_in_tx
//! [`insert_settlement_cancellation_in_tx`]: kesh_db::repositories::vat_returns::insert_settlement_cancellation_in_tx
//! [`set_payment_in_tx`]: kesh_db::repositories::vat_returns::set_payment_in_tx

use std::collections::BTreeMap;

use kesh_db::sql_lexical::{
    est_ecriture, premier_mot_cle, retirer_commentaires_de_bloc, split_statements, tables_nommees,
};

#[path = "../../kesh-db/tests/lexique/mod.rs"]
mod lexique;

use lexique::{
    blocs_de_test, decouper, fonction_englobante, fonctions, neutraliser_echappements,
    racine_crates, sources,
};

/// Les tables gardées. Story 87-5a (AC-14, T-31) : `vat_instalments`, dont
/// l'inventaire clos des écrivains est tenu ici (même classeur, même diff dans
/// les deux sens) plutôt que dans un fichier neuf qui en recopierait le
/// détecteur.
const TABLES: [&str; 4] = [
    "vat_returns",
    "vat_return_documents",
    "vat_return_settlement_cancellations",
    "vat_instalments",
];

/// Verbe d'une insertion qui réécrit une ligne existante.
const UPSERT: &str = "INSERT … ON DUPLICATE KEY UPDATE";

/// Un site : `(fichier relatif à crates/, fonction, verbe, table)`.
type Site = (String, String, String, String);

/// La liste close : `(fichier, fonction, verbe, table, nombre d'instructions)`.
const SITES_ATTENDUS: &[(&str, &str, &str, &str, usize)] = &[
    // Le brouillon (84-1, appelé par 84-3a, 84-4a, 84-5) : insertion seule.
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "create_draft_in_tx",
        "INSERT",
        "vat_returns",
        1,
    ),
    // Suppression d'un brouillon (84-3a), gardée par `status = 'draft'`.
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "delete_draft_in_tx",
        "DELETE",
        "vat_returns",
        1,
    ),
    // Le dépôt (`draft → filed`) et, pour un rectificatif, la version remplacée
    // (`reopened → superseded`).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_filed_in_tx",
        "UPDATE",
        "vat_returns",
        2,
    ),
    // La réouverture (`filed → reopened`, 84-4a).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_reopened_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    // Le regel au dépôt d'une concordance (`reopened → filed`, C-0-16, 84-5).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_reopened_refiled_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    // Une pièce (84-6a) : insertion seule, jamais d'upsert.
    (
        "kesh-db/src/repositories/vat_return_documents.rs",
        "insert_in_tx",
        "INSERT",
        "vat_return_documents",
        1,
    ),
    // Story tva4b-1 — la comptabilisation (`settlement_entry_id` posé sur un
    // `filed` qui n'en porte pas) et son annulation (retiré, non payé).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "mark_settled_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "clear_settlement_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    // L'historique des annulations : insertion seule.
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "insert_settlement_cancellation_in_tx",
        "INSERT",
        "vat_return_settlement_cancellations",
        1,
    ),
    // Story tva4b-3 — la référence RF et le montant à payer, sur un décompte
    // non brouillon dont le paiement n'est pas rapproché (`status <> 'draft'`,
    // `payment_entry_id IS NULL`, version).
    (
        "kesh-db/src/repositories/vat_returns.rs",
        "set_payment_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    // Story tva4b-4 — `payment_entry_id` (et `version`) seulement : posée à
    // l'acceptation d'une proposition `vat_liability` (`payment_entry_id IS
    // NULL`, `status <> 'draft'`), retirée à l'annulation de son rapprochement
    // (gardée par l'écriture retirée). Inventaire de l'AC-16 :
    // `vat_payment_inventory.rs`.
    (
        "kesh-db/src/repositories/vat_liabilities.rs",
        "mark_paid_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    (
        "kesh-db/src/repositories/vat_liabilities.rs",
        "clear_payment_in_tx",
        "UPDATE",
        "vat_returns",
        1,
    ),
    // Story 87-5a (AC-14) — les acomptes : la saisie, la modification (jamais
    // `payment_entry_id`), la suppression d'un acompte non payé
    // (`payment_entry_id IS NULL`) ; le paiement posé et retiré par la cible
    // `Instalment` du rapprochement (gardés par `payment_entry_id`).
    (
        "kesh-db/src/repositories/vat_instalments.rs",
        "create_in_tx",
        "INSERT",
        "vat_instalments",
        1,
    ),
    (
        "kesh-db/src/repositories/vat_instalments.rs",
        "update_in_tx",
        "UPDATE",
        "vat_instalments",
        1,
    ),
    (
        "kesh-db/src/repositories/vat_instalments.rs",
        "delete_in_tx",
        "DELETE",
        "vat_instalments",
        1,
    ),
    (
        "kesh-db/src/repositories/vat_liabilities.rs",
        "mark_paid_in_tx",
        "UPDATE",
        "vat_instalments",
        1,
    ),
    (
        "kesh-db/src/repositories/vat_liabilities.rs",
        "clear_payment_in_tx",
        "UPDATE",
        "vat_instalments",
        1,
    ),
];

/// Les écritures d'un texte SQL qui nomment une table gardée : `(verbe, table)`.
fn ecritures_du_texte(sql: &str) -> Vec<(String, String)> {
    let mut sortie = Vec::new();
    for s in split_statements(&retirer_commentaires_de_bloc(sql)) {
        if !est_ecriture(&s) {
            continue;
        }
        let aplati = s.split_whitespace().collect::<Vec<_>>().join(" ");
        let verbe = if aplati
            .to_ascii_uppercase()
            .contains("ON DUPLICATE KEY UPDATE")
        {
            UPSERT.to_string()
        } else {
            premier_mot_cle(&s)
        };
        for t in tables_nommees(&s) {
            if TABLES.contains(&t.as_str()) {
                sortie.push((verbe.clone(), t));
            }
        }
    }
    sortie
}

/// Les sites d'une source : `site → nombre d'instructions`, hors blocs
/// `#[cfg(test)]`. Chaque littéral est lu deux fois — échappements neutralisés
/// et texte brut — et la lecture la plus riche (celle qui trouve le plus
/// d'écritures) est retenue, non leur union : la lecture neutralisée voit le
/// verbe qui suit un `\n` d'un littéral ordinaire, la lecture brute le texte
/// d'une chaîne brute. Un `\` collé devant un verbe (`\UPDATE`), qu'aucun SQL
/// valide ne porte, n'est vu par aucune des deux (revue P2, L4).
fn sites_de_la_source(rel: &str, source: &str) -> BTreeMap<Site, usize> {
    let (litteraux, masque) = decouper(source);
    let tests = blocs_de_test(&masque);
    let fns = fonctions(&masque);
    let mut sites = BTreeMap::new();
    for l in litteraux {
        if tests.iter().any(|(de, a)| *de <= l.debut && l.debut <= *a) {
            continue;
        }
        let neutre = ecritures_du_texte(&neutraliser_echappements(&l.texte));
        let brut = ecritures_du_texte(&l.texte);
        let trouvees = if brut.len() > neutre.len() {
            brut
        } else {
            neutre
        };
        let fonction = fonction_englobante(&fns, l.debut)
            .map(|(n, _, _)| n.clone())
            .unwrap_or_else(|| "<hors fonction>".to_string());
        for (verbe, table) in trouvees {
            *sites
                .entry((rel.to_string(), fonction.clone(), verbe, table))
                .or_insert(0) += 1;
        }
    }
    sites
}

#[test]
fn les_ecritures_d_un_decompte_et_de_ses_pieces_sont_closes() {
    let crates = racine_crates();
    let mut fichiers = Vec::new();
    for c in std::fs::read_dir(&crates).unwrap() {
        let src = c.unwrap().path().join("src");
        if src.is_dir() {
            sources(&src, &mut fichiers);
        }
    }
    fichiers.retain(|p| {
        !p.file_name().is_some_and(|n| {
            let n = n.to_string_lossy();
            n == "tests.rs" || n.ends_with("_tests.rs")
        })
    });
    assert!(
        fichiers.len() > 100,
        "assertion de montage : les sources des crates doivent être trouvées"
    );
    let mut trouves: BTreeMap<Site, usize> = BTreeMap::new();
    for f in &fichiers {
        let rel = f
            .strip_prefix(&crates)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        trouves.extend(sites_de_la_source(
            &rel,
            &std::fs::read_to_string(f).unwrap(),
        ));
    }
    let attendus: BTreeMap<Site, usize> = SITES_ATTENDUS
        .iter()
        .map(|(f, n, v, t, c)| {
            (
                (f.to_string(), n.to_string(), v.to_string(), t.to_string()),
                *c,
            )
        })
        .collect();
    assert_eq!(
        trouves, attendus,
        "site neuf (ou disparu) qui écrit un décompte de TVA ou ses pièces : un décompte \
         déposé ne se réécrit jamais et une pièce ne se modifie ni ne se supprime (AC-16 de \
         la Story 84-6a) ; inscrire le site ici avec sa garde, ou le retirer"
    );
}

/// Un site attendu du test synthétique, dans le fichier `x.rs`.
fn site(fonction: &str, verbe: &str, table: &str, n: usize) -> (Site, usize) {
    (
        (
            "x.rs".to_string(),
            fonction.to_string(),
            verbe.to_string(),
            table.to_string(),
        ),
        n,
    )
}

/// Anti-test-muet (revue de code P1, M1) : le détecteur voit les formes
/// multi-lignes et la casse indifférente, l'upsert, `TRUNCATE`, la suppression
/// multi-tables, la jointure d'un `UPDATE`, les accents graves, `REPLACE`, le
/// `\n` d'un littéral ordinaire et la chaîne brute ; il ignore les
/// commentaires, le code de test, les lectures et les tables voisines.
#[test]
fn le_detecteur_voit_les_formes_et_ignore_le_reste() {
    let source = r####"
fn une() {
    sqlx::query("update vat_returns
        SET status = ?");
}
fn deux() {
    q("DELETE   FROM vat_return_documents WHERE id = ?");
    q("Update vat_return_documents SET kind = ?");
}
fn upsert() {
    q("INSERT INTO vat_return_documents (id, kind) VALUES (?, ?) \
       ON DUPLICATE KEY UPDATE kind = VALUES(kind)");
}
fn formes() {
    q("TRUNCATE vat_return_documents");
    q("DELETE d FROM vat_return_documents d JOIN vat_returns v ON v.id = d.vat_return_id");
    q("UPDATE companies c JOIN vat_returns v ON v.company_id = c.id SET v.status = ?");
    q("UPDATE `vat_returns` SET status = ?");
    q("REPLACE INTO vat_return_documents (id) VALUES (1)");
    q("SELECT 1;\nUPDATE vat_returns SET version = 1");
    q(r#"DELETE FROM vat_returns WHERE id = 1"#);
}
fn trois() {
    // UPDATE vat_returns SET status = 'x'
    q("UPDATE vat_return_lines SET amount = 0");
    q("SELECT * FROM vat_returns FOR UPDATE");
    q("INSERT INTO vat_return_lines (id) SELECT id FROM vat_returns");
}
#[cfg(test)]
mod tests {
    fn quatre() { q("DELETE FROM vat_returns"); }
}
"####;
    let attendu: BTreeMap<Site, usize> = [
        site("une", "UPDATE", "vat_returns", 1),
        site("deux", "DELETE", "vat_return_documents", 1),
        site("deux", "UPDATE", "vat_return_documents", 1),
        site("upsert", UPSERT, "vat_return_documents", 1),
        site("formes", "TRUNCATE", "vat_return_documents", 1),
        site("formes", "REPLACE", "vat_return_documents", 1),
        // `DELETE d FROM … JOIN vat_returns` : les deux tables ; la chaîne
        // brute : `vat_returns` une seconde fois.
        site("formes", "DELETE", "vat_return_documents", 1),
        site("formes", "DELETE", "vat_returns", 2),
        // La jointure de l'`UPDATE`, l'accent grave et le `\n`.
        site("formes", "UPDATE", "vat_returns", 3),
    ]
    .into_iter()
    .collect();
    assert_eq!(sites_de_la_source("x.rs", source), attendu);
}
