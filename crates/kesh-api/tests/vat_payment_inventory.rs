//! Story tva4b-4 (AC-16, AC-1, T-29, T-30) — fermer la classe « un paiement
//! orphelin » : **`payment_entry_id` posé ⇒ écriture rapprochée d'une
//! transaction bancaire**, par deux inventaires clos des sources de production
//! (`crates/*/src`, items `#[cfg(test)]` masqués), diff dans les deux sens :
//!
//! - (a) les **écrivains** de `payment_entry_id` : tout littéral SQL `UPDATE
//!   vat_returns` dont la clause `SET` nomme la colonne — exactement
//!   `vat_liabilities::mark_paid_in_tx` et `vat_liabilities::clear_payment_in_tx` ;
//!   les littéraux qui ne la nomment qu'en garde (`WHERE … payment_entry_id IS
//!   NULL` de `set_payment_in_tx` et `clear_settlement_in_tx`) ne l'écrivent
//!   pas ; et (revue de code P1, L6) tout littéral `INSERT` ou `REPLACE` (avec
//!   ou sans `INTO`, `IGNORE`, `LOW_PRIORITY`, `HIGH_PRIORITY`, `DELAYED`) dans
//!   `vat_returns` dont la liste de colonnes (jusqu'au `SELECT` d'un `INSERT …
//!   SELECT`), la clause `SET` ou la clause `ON DUPLICATE KEY UPDATE` nomme la
//!   colonne, ou (revue de code P2, L3) qui est **positionnelle** (`VALUES`,
//!   `SELECT` sans liste de colonnes) ; le nom de la table peut être qualifié
//!   par la base ou entre guillemets obliques, pour l'`UPDATE` comme pour
//!   l'insertion — aucun aujourd'hui ; un littéral dont les colonnes viennent d'une constante
//!   interpolée est signalé quand elle n'est ni collée à une parenthèse ni
//!   précédée de `SET` (`INSERT INTO vat_returns {COLONNES} …`, lu comme
//!   positionnel : échec fermé, aucun site), et **n'est pas vu** quand la
//!   constante est écrite entre parenthèses (`({COLONNES})`) : la
//!   restauration d'installation, angle mort assumé ci-dessous ;
//! - (b) les sites qui **défont** un lien de transaction rapprochée (littéraux
//!   `UPDATE bank_transactions` qui portent `matched_entry_id = NULL`), chacun
//!   avec son statut ;
//!
//! et le **seul site** des deux codes d'audit du paiement (T-30) : les
//! littéraux `"vat_return.paid"` et `"vat_return.payment_cancelled"`
//! n'apparaissent, parmi les sources Rust de production (commentaires et
//! `mod tests` masqués), que dans `vat_liabilities.rs` (les constructeurs de la
//! cible) et dans le tableau `ACTIONS` d'`audit_labels.rs` — catalogues `.ftl`,
//! frontend et documentation hors périmètre.
//!
//! **Sites non résolus, assumés** (fiche, AC-16) : la suppression d'une écriture
//! rapprochée et sa contre-passation directe (refusées par
//! `MatchedBankTransaction`, puis par la clé `RESTRICT` de `payment_entry_id`),
//! la suppression d'un import (refusée s'il porte une transaction rapprochée) —
//! résolues par garde existante ; la restauration d'installation (noms de
//! tables non littéraux) et la remise à zéro de la démo (`kesh-seed`) — angles
//! morts assumés : elles remplacent tout l'état par un état cohérent.

#[path = "../../kesh-db/tests/lexique/mod.rs"]
mod lexique;

#[path = "common/source_assainie.rs"]
mod assainissement;

use std::collections::{BTreeMap, BTreeSet};

use lexique::{
    blocs_de_test, decouper, fonction_englobante, fonctions, neutraliser_echappements,
    racine_crates, sources,
};

/// Les sources de production : `(chemin relatif à crates/, texte)`.
fn sources_lues() -> Vec<(String, String)> {
    let racine = racine_crates();
    let mut fichiers = Vec::new();
    for e in std::fs::read_dir(&racine).expect("crates/") {
        let src = e.expect("entrée").path().join("src");
        if src.is_dir() {
            sources(&src, &mut fichiers);
        }
    }
    assert!(
        fichiers.len() > 100,
        "balayage trop court ({})",
        fichiers.len()
    );
    fichiers.sort();
    fichiers
        .into_iter()
        .map(|f| {
            let rel = f
                .strip_prefix(&racine)
                .expect("sous crates/")
                .display()
                .to_string();
            (rel, std::fs::read_to_string(&f).expect("source"))
        })
        .collect()
}

/// Le texte d'un littéral, échappements neutralisés, blancs réduits,
/// majuscules.
fn aplati(texte: &str) -> String {
    neutraliser_echappements(texte)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase()
}

/// Les fonctions de production qui portent un littéral répondant à `critere`,
/// avec le nombre de ces littéraux : `(fichier, fonction) → nombre`.
fn sites(
    sources: &[(String, String)],
    critere: impl Fn(&str) -> bool,
) -> BTreeMap<(String, String), usize> {
    let mut out = BTreeMap::new();
    for (fichier, brut) in sources {
        let (litteraux, masque) = decouper(brut);
        let tests = blocs_de_test(&masque);
        let fns = fonctions(&masque);
        for l in &litteraux {
            if tests.iter().any(|(de, a)| *de <= l.debut && l.debut <= *a) {
                continue;
            }
            if !critere(&aplati(&l.texte)) {
                continue;
            }
            let fonction = fonction_englobante(&fns, l.debut)
                .map(|(n, _, _)| n.clone())
                .unwrap_or_else(|| "<hors fonction>".to_string());
            *out.entry((fichier.clone(), fonction)).or_insert(0) += 1;
        }
    }
    out
}

/// (a) Un littéral qui écrit `payment_entry_id` : un `UPDATE vat_returns` dont
/// la clause `SET` (jusqu'au `WHERE`) nomme la colonne, ou une insertion dans
/// `vat_returns` qui la nomme ([`insere_payment_entry_id`]).
fn ecrit_payment_entry_id(t: &str) -> bool {
    met_a_jour_payment_entry_id(t) || insere_payment_entry_id(t)
}

/// Les tables qui portent `payment_entry_id` d'une cible `vat_liability` (en
/// capitales, le texte étant aplati) : les décomptes (104-1) et les acomptes
/// (Story 87-5a, AC-14 — l'inventaire (a) s'étend à `vat_instalments`).
const TABLES_PAYEES: [&str; 2] = ["VAT_RETURNS", "VAT_INSTALMENTS"];

/// Les mots qui peuvent séparer `INSERT` / `REPLACE` du nom de la table.
const MODIFICATEURS_D_INSERTION: [&str; 5] =
    ["INTO", "IGNORE", "LOW_PRIORITY", "HIGH_PRIORITY", "DELAYED"];

/// Le nom nu d'une table telle qu'écrite après `INSERT`, `REPLACE` ou
/// `UPDATE` : liste de colonnes collée coupée (`vat_returns(…`),
/// qualification par la base retirée (`base.vat_returns`,
/// `` `base`.`vat_returns` ``), guillemets obliques retirés (revue de code
/// P2, L3).
fn table_nue(mot: &str) -> String {
    let avant_parenthese = mot.split('(').next().unwrap_or("");
    let sans_base = avant_parenthese
        .rsplit('.')
        .next()
        .unwrap_or(avant_parenthese);
    sans_base.replace('`', "")
}

/// (a, revue de code P1, L6 ; revue de code P2, L3) Une insertion (`INSERT`
/// ou `REPLACE`, toutes formes, nom de table qualifié ou non) dans
/// `vat_returns` qui écrit `payment_entry_id` : sa liste de colonnes — jusqu'au
/// `SELECT` d'un `INSERT … SELECT`, dont le `WHERE` peut nommer la colonne en
/// garde —, sa clause `SET` ou sa clause `ON DUPLICATE KEY UPDATE` la nomme ;
/// ou elle est **positionnelle** (ni liste de colonnes ni `SET` : `VALUES`,
/// `SELECT`… écrivent toutes les colonnes, celle-ci comprise, sans la nommer).
fn insere_payment_entry_id(t: &str) -> bool {
    let mots: Vec<&str> = t.split(' ').collect();
    for (i, mot) in mots.iter().enumerate() {
        if *mot != "INSERT" && *mot != "REPLACE" {
            continue;
        }
        let mut j = i + 1;
        while j < mots.len() && MODIFICATEURS_D_INSERTION.contains(&mots[j]) {
            j += 1;
        }
        let Some(table) = mots.get(j) else {
            continue;
        };
        if !TABLES_PAYEES.contains(&table_nue(table).as_str()) {
            continue;
        }
        let liste_collee = table.contains('(');
        let suivant = mots.get(j + 1).copied().unwrap_or("");
        if !liste_collee && !suivant.starts_with('(') && suivant != "SET" {
            return true;
        }
        let reste = mots[j..].join(" ");
        let colonnes = reste.split(" SELECT ").next().unwrap_or("");
        let doublon = reste
            .split_once("ON DUPLICATE KEY UPDATE")
            .map_or("", |(_, apres)| apres);
        if colonnes.contains("PAYMENT_ENTRY_ID") || doublon.contains("PAYMENT_ENTRY_ID") {
            return true;
        }
    }
    false
}

/// Les mots qui peuvent séparer `UPDATE` du nom de la table.
const MODIFICATEURS_DE_MISE_A_JOUR: [&str; 2] = ["LOW_PRIORITY", "IGNORE"];

/// (a) L'`UPDATE vat_returns` (nom qualifié ou entre guillemets obliques
/// compris — revue de code P2, L3) dont la clause `SET` nomme la colonne.
fn met_a_jour_payment_entry_id(t: &str) -> bool {
    let mots: Vec<&str> = t.split(' ').collect();
    for (i, mot) in mots.iter().enumerate() {
        if *mot != "UPDATE" {
            continue;
        }
        let mut j = i + 1;
        while j < mots.len() && MODIFICATEURS_DE_MISE_A_JOUR.contains(&mots[j]) {
            j += 1;
        }
        if !mots
            .get(j)
            .is_some_and(|m| TABLES_PAYEES.contains(&table_nue(m).as_str()))
        {
            continue;
        }
        let reste = mots[j..].join(" ");
        let Some(s) = reste.find(" SET ") else {
            continue;
        };
        let fin = reste[s..].find(" WHERE ").map_or(reste.len(), |w| s + w);
        if reste[s..fin].contains("PAYMENT_ENTRY_ID") {
            return true;
        }
    }
    false
}

/// (b) Un littéral qui défait un lien de transaction rapprochée.
fn defait_un_lien(t: &str) -> bool {
    t.contains("UPDATE BANK_TRANSACTIONS") && t.contains("MATCHED_ENTRY_ID = NULL")
}

/// Le registre (a) : `(fichier, fonction, nombre de littéraux, raison)`.
const ECRIVAINS: &[(&str, &str, usize, &str)] = &[
    (
        "kesh-db/src/repositories/vat_liabilities.rs",
        "mark_paid_in_tx",
        2,
        "l'acceptation d'une proposition vat_liability, sous les verrous de la cible, \
         gardée par payment_entry_id IS NULL et un statut non brouillon (AC-8.10) ; \
         le bras de l'acompte, gardé par payment_entry_id IS NULL (Story 87-5a)",
    ),
    (
        "kesh-db/src/repositories/vat_liabilities.rs",
        "clear_payment_in_tx",
        2,
        "l'annulation du rapprochement du paiement (cancel_in_tx, étape 6 ter), gardée \
         par l'écriture retirée (AC-14) ; décompte et acompte (Story 87-5a)",
    ),
];

/// Le registre (b) : `(fichier, fonction, nombre de littéraux, statut)`.
const DELIENS: &[(&str, &str, usize, &str)] = &[
    (
        "kesh-db/src/repositories/reconciliation_cancel.rs",
        "cancel_in_tx",
        2,
        "le lien (étape 5) : défait le paiement de TVA (AC-14 — refine_vat_liability puis \
         clear_payment_in_tx) ; les lignes sœurs d'un paiement de prestataire (étape 5 bis) : \
         inatteignable — compte de prestataire, aucune proposition vat_liability (AC-5)",
    ),
    (
        "kesh-db/src/repositories/grouped_settlements.rs",
        "unlink_group_transaction_in_tx",
        1,
        "inatteignable : l'écriture d'un groupe porte des règlements, jamais un paiement de \
         TVA (classify la classe GroupedSettlement avant toute précision)",
    ),
];

/// Le diff d'un relevé contre un registre, dans les deux sens : rend les
/// fautes, chacune nommant son site.
fn fautes(
    releve: &BTreeMap<(String, String), usize>,
    registre: &[(&str, &str, usize, &str)],
) -> Vec<String> {
    let mut f = Vec::new();
    let declares: BTreeMap<(String, String), usize> = registre
        .iter()
        .map(|(fi, fo, n, raison)| {
            assert!(!raison.is_empty(), "une entrée sans raison : {fi}::{fo}");
            ((fi.to_string(), fo.to_string()), *n)
        })
        .collect();
    for ((fi, fo), n) in releve {
        match declares.get(&(fi.clone(), fo.clone())) {
            None => f.push(format!("site neuf : {fi}::{fo}")),
            Some(m) if m != n => f.push(format!("{fi}::{fo} : {n} littéraux, {m} déclarés")),
            Some(_) => {}
        }
    }
    for (fi, fo) in declares.keys() {
        if !releve.contains_key(&(fi.clone(), fo.clone())) {
            f.push(format!("entrée sans site : {fi}::{fo}"));
        }
    }
    f
}

/// T-29 (a) — les écrivains de `payment_entry_id`.
#[test]
fn t29a_les_ecrivains_de_payment_entry_id_sont_inventories() {
    let releve = sites(&sources_lues(), ecrit_payment_entry_id);
    assert_eq!(fautes(&releve, ECRIVAINS), Vec::<String>::new());
}

/// T-29 (b) — les sites qui défont un lien de transaction rapprochée.
#[test]
fn t29b_les_sites_qui_defont_un_lien_sont_inventories() {
    let releve = sites(&sources_lues(), defait_un_lien);
    assert_eq!(fautes(&releve, DELIENS), Vec::<String>::new());
}

/// T-29 — un site neuf rougit en se nommant ; une entrée sans site rougit.
#[test]
fn t29_les_cas_construits_rougissent() {
    let neuf = vec![(
        "kesh-db/src/repositories/vat_returns.rs".to_string(),
        "pub async fn effacer() { let _ = \"UPDATE vat_returns SET payment_entry_id = NULL \
         WHERE id = ?\"; }"
            .to_string(),
    )];
    let releve = sites(&neuf, ecrit_payment_entry_id);
    let f = fautes(&releve, ECRIVAINS);
    assert!(
        f.contains(&"site neuf : kesh-db/src/repositories/vat_returns.rs::effacer".to_string()),
        "{f:?}"
    );
    assert!(
        f.contains(
            &"entrée sans site : kesh-db/src/repositories/vat_liabilities.rs::mark_paid_in_tx"
                .to_string()
        )
    );
    // Une garde n'est pas une écriture.
    let garde = vec![(
        "x.rs".to_string(),
        "fn g() { let _ = \"UPDATE vat_returns SET amount_due = ? WHERE payment_entry_id IS NULL\"; }"
            .to_string(),
    )];
    assert!(sites(&garde, ecrit_payment_entry_id).is_empty());
    // (a, revue de code P1, L6) : les insertions qui nomment la colonne sont des
    // écritures, toutes formes ; celles qui ne la nomment qu'en garde, non.
    for ecriture in [
        "INSERT INTO vat_returns (company_id, payment_entry_id) VALUES (?, ?)",
        "insert ignore into `vat_returns` (company_id,\n payment_entry_id) values (?, ?)",
        "INSERT LOW_PRIORITY vat_returns(company_id, payment_entry_id) VALUES (?, ?)",
        "REPLACE INTO vat_returns (id, payment_entry_id) VALUES (?, ?)",
        "INSERT INTO vat_returns (id, payment_entry_id) SELECT id, payment_entry_id FROM vat_returns",
        "INSERT INTO vat_returns (id) VALUES (?) ON DUPLICATE KEY UPDATE payment_entry_id = NULL",
        // Revue de code P2 (L3) : positionnelles, nom qualifié, `SET`.
        "INSERT INTO vat_returns VALUES (?, ?, ?)",
        "REPLACE vat_returns SELECT * FROM vat_returns_copie",
        "INSERT INTO kesh.vat_returns (id, payment_entry_id) VALUES (?, ?)",
        "INSERT INTO `kesh`.`vat_returns` VALUES (?, ?)",
        "INSERT INTO vat_returns SET payment_entry_id = ?",
        "UPDATE kesh.vat_returns SET payment_entry_id = NULL WHERE id = ?",
        "UPDATE `vat_returns` SET payment_entry_id = ? WHERE id = ?",
        "UPDATE LOW_PRIORITY `kesh`.`vat_returns` SET payment_entry_id = ?",
        // Story 87-5a (AC-14, M-7) : les acomptes, mêmes formes.
        "UPDATE vat_instalments SET due_date = ?, payment_entry_id = ? WHERE id = ?",
        "INSERT INTO vat_instalments (company_id, payment_entry_id) VALUES (?, ?)",
        "INSERT INTO vat_instalments VALUES (?, ?, ?)",
    ] {
        let insere = vec![(
            "kesh-db/src/repositories/vat_returns.rs".to_string(),
            format!("pub async fn recopier() {{ let _ = {ecriture:?}; }}"),
        )];
        let f = fautes(&sites(&insere, ecrit_payment_entry_id), ECRIVAINS);
        assert!(
            f.contains(
                &"site neuf : kesh-db/src/repositories/vat_returns.rs::recopier".to_string()
            ),
            "{ecriture} : {f:?}"
        );
    }
    for neutre in [
        "INSERT INTO vat_returns (company_id, kind) VALUES (?, ?)",
        "INSERT INTO vat_returns (id, kind) SELECT id, kind FROM vat_returns \
         WHERE payment_entry_id IS NULL",
        "INSERT INTO vat_return_lines (vat_return_id, payment_entry_id) VALUES (?, ?)",
        // Revue de code P2 (L3) : une autre table, positionnelle ou qualifiée ;
        // un `SET` ou une mise à jour qui ne la nomment pas.
        "INSERT INTO kesh.vat_return_lines VALUES (?, ?)",
        "INSERT INTO vat_returns SET kind = ?",
        "UPDATE kesh.vat_returns SET amount_due = ? WHERE payment_entry_id IS NULL",
        "UPDATE kesh.vat_return_lines SET payment_entry_id = ?",
        // Story 87-5a : une garde d'acompte n'est pas une écriture.
        "UPDATE vat_instalments SET note = ? WHERE id = ? AND payment_entry_id IS NULL",
        "DELETE FROM vat_instalments WHERE id = ? AND payment_entry_id IS NULL",
    ] {
        let insere = vec![(
            "x.rs".to_string(),
            format!("fn n() {{ let _ = {neutre:?}; }}"),
        )];
        assert!(
            sites(&insere, ecrit_payment_entry_id).is_empty(),
            "{neutre}"
        );
    }
    // (b) : un lien défait ailleurs.
    let delie = vec![(
        "kesh-api/src/routes/x.rs".to_string(),
        "fn d() { let _ = \"UPDATE bank_transactions SET matched_entry_id = NULL WHERE id = ?\"; }"
            .to_string(),
    )];
    let f = fautes(&sites(&delie, defait_un_lien), DELIENS);
    assert!(
        f.contains(&"site neuf : kesh-api/src/routes/x.rs::d".to_string()),
        "{f:?}"
    );
}

// ---------------------------------------------------------------------------
// T-30 — le seul site des deux codes d'audit du paiement
// ---------------------------------------------------------------------------

const CODES_DU_PAIEMENT: [&str; 4] = [
    "vat_return.paid",
    "vat_return.payment_cancelled",
    // Story 87-5a : les codes du paiement d'un acompte, mêmes constructeurs.
    "vat_instalment.paid",
    "vat_instalment.payment_cancelled",
];

/// Les fichiers autorisés à écrire ces codes en littéraux.
const SITES_AUTORISES: [&str; 2] = [
    "kesh-db/src/repositories/vat_liabilities.rs",
    "kesh-api/src/audit_labels.rs",
];

/// Les fichiers (relatifs à `crates/`) dont la source assainie porte l'un des
/// codes en littéral.
fn fichiers_portant(sources: &[(String, String)]) -> BTreeSet<String> {
    sources
        .iter()
        .filter(|(_, brut)| {
            let s = assainissement::source_assainie(brut);
            CODES_DU_PAIEMENT
                .iter()
                .any(|c| s.contains(&format!("\"{c}\"")))
        })
        .map(|(f, _)| f.clone())
        .collect()
}

fn hors_sites(portants: &BTreeSet<String>) -> Vec<String> {
    portants
        .iter()
        .filter(|f| !SITES_AUTORISES.contains(&f.as_str()))
        .cloned()
        .collect()
}

#[test]
fn t30_les_codes_du_paiement_n_ont_qu_un_site() {
    let portants = fichiers_portant(&sources_lues());
    assert_eq!(hors_sites(&portants), Vec::<String>::new());
    assert!(
        portants.contains("kesh-db/src/repositories/vat_liabilities.rs"),
        "anti-muet : le site des constructeurs est vu ({portants:?})"
    );
}

#[test]
fn t30_un_litteral_hors_des_constructeurs_rougit_en_nommant_le_fichier() {
    let construit = vec![(
        "kesh-api/src/routes/reconciliation_vat.rs".to_string(),
        "fn f() { NewAuditLogEntry::for_actor(u, k, \"vat_return.paid\", \"vat_return\", 1, None); }"
            .to_string(),
    )];
    assert_eq!(
        hors_sites(&fichiers_portant(&construit)),
        vec!["kesh-api/src/routes/reconciliation_vat.rs".to_string()]
    );
    // Dans un commentaire ou un `mod tests`, il ne compte pas.
    let commente = vec![(
        "kesh-api/src/routes/reconciliation_vat.rs".to_string(),
        "// \"vat_return.paid\"\n#[cfg(test)]\nmod tests { fn t() { let _ = \"vat_return.paid\"; } }\n"
            .to_string(),
    )];
    assert!(fichiers_portant(&commente).is_empty());
}

// ---------------------------------------------------------------------------
// T-8b (Story 87-5a, AC-10) — l'inventaire clos des sites du montant calculé
// et du montant de comparaison
// ---------------------------------------------------------------------------

/// Un site : `(fichier, fonction, motif)` ; le motif est `comparaison_de(`,
/// `montant_calcule(`, `computed_amount_due:` (un champ de struct posé) ou
/// `["computed_amount_due"]` (la clé des `details` d'une trace).
type SiteDuMontant = (String, String, &'static str);

/// Le registre : `(fichier, fonction, motif, nombre, statut)` — chaque site
/// **résolu** (le reste à payer de la version initiale retenue) ou **laissé à
/// l'impôt entier**, motif écrit.
const SITES_DU_MONTANT: &[(&str, &str, &str, usize, &str)] = &[
    (
        "kesh-api/src/services/paiement_tva.rs",
        "montant_calcule_servi",
        "comparaison_de(",
        1,
        "résolu : le reste pour la version retenue",
    ),
    (
        "kesh-api/src/services/paiement_tva.rs",
        "montant_calcule_servi",
        "montant_calcule(",
        1,
        "laissé : toute autre version garde le total de sa période (C-5a-21)",
    ),
    (
        "kesh-api/src/services/paiement_tva.rs",
        "paiement_de_la_version",
        "comparaison_de(",
        1,
        "résolu : détail et échéancier, total payé passé",
    ),
    (
        "kesh-api/src/services/paiement_tva.rs",
        "comparaison_lue",
        "comparaison_de(",
        1,
        "résolu : la proposition lue du PDF, total payé lu",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "poser_paiement",
        "comparaison_de(",
        1,
        "résolu : PUT …/payment, total payé lu sans verrou",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "poser_paiement",
        "[\"computed_amount_due\"]",
        1,
        "résolu : la trace vat_return.payment_set porte la comparaison",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "details_de_creation",
        "montant_calcule(",
        1,
        "laissé : trace vat_return.created, un brouillon n'a pas d'acompte imputé",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "details_de_creation",
        "[\"computed_amount_due\"]",
        1,
        "laissé : trace vat_return.created",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "deposer",
        "montant_calcule(",
        1,
        "laissé : trace vat_return.filed, ce que Kesh calculait au dépôt",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "deposer",
        "[\"computed_amount_due\"]",
        1,
        "laissé : trace vat_return.filed",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "delete_vat_return",
        "montant_calcule(",
        1,
        "laissé : trace vat_return.draft_deleted, un brouillon",
    ),
    (
        "kesh-api/src/routes/vat_returns.rs",
        "delete_vat_return",
        "[\"computed_amount_due\"]",
        1,
        "laissé : trace vat_return.draft_deleted",
    ),
    (
        "kesh-api/src/services/depots_tva.rs",
        "resume",
        "computed_amount_due:",
        1,
        "résolu : liste, par montant_calcule_servi",
    ),
    (
        "kesh-api/src/services/depots_tva.rs",
        "detail_de",
        "computed_amount_due:",
        1,
        "résolu : détail, par montant_calcule_servi",
    ),
    (
        "kesh-api/src/services/acomptes_tva.rs",
        "acomptes_du_decompte",
        "montant_calcule(",
        1,
        "laissé : annualTax, l'impôt avant imputation, voulu",
    ),
    (
        "kesh-api/src/services/acomptes_tva.rs",
        "acomptes_du_decompte",
        "comparaison_de(",
        1,
        "résolu : remainingToPay de la version retenue",
    ),
];

/// Les exceptions du motif `computed_amount_due:` : elles **convertissent**
/// une `Comparaison` déjà calculée, sans rien calculer ; le champ doit y lire
/// `c.computed_amount_due` (sinon la garde rougit).
const CONVERSIONS: &[(&str, &str, &str)] = &[(
    "kesh-api/src/services/paiement_tva.rs",
    "comparaison_rendue",
    "c.computed_amount_due",
)];

/// Les sites des motifs dans une source de `kesh-api/src`, hors blocs de test,
/// hors définitions (`fn comparaison_de(`, `fn montant_calcule(`) et hors
/// déclarations de champ (`pub computed_amount_due:`).
fn sites_du_montant_de(fichier: &str, brut: &str) -> BTreeMap<SiteDuMontant, usize> {
    let mut out = BTreeMap::new();
    let (litteraux, masque) = decouper(brut);
    let tests = blocs_de_test(&masque);
    let fns = fonctions(&masque);
    let hors_test = |p: usize| !tests.iter().any(|(de, a)| *de <= p && p <= *a);
    let fonction_de = |p: usize| {
        fonction_englobante(&fns, p)
            .map(|(n, _, _)| n.clone())
            .unwrap_or_else(|| "<hors fonction>".to_string())
    };
    for motif in [
        "comparaison_de(",
        "montant_calcule(",
        "computed_amount_due:",
    ] {
        for (p, _) in masque.match_indices(motif) {
            let avant = masque[..p].trim_end();
            let colle = masque[..p]
                .chars()
                .last()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
            if colle || avant.ends_with("fn") || avant.ends_with("pub") || !hors_test(p) {
                continue;
            }
            *out.entry((fichier.to_string(), fonction_de(p), motif))
                .or_insert(0) += 1;
        }
    }
    for l in &litteraux {
        if l.texte != "computed_amount_due" || !hors_test(l.debut) {
            continue;
        }
        let avant = brut[..l.debut].trim_end_matches('"').trim_end();
        if avant.ends_with('[') {
            *out.entry((
                fichier.to_string(),
                fonction_de(l.debut),
                "[\"computed_amount_due\"]",
            ))
            .or_insert(0) += 1;
        }
    }
    out
}

/// Les sites de `kesh-api/src`, fichiers de test séparés écartés.
fn sites_du_montant(sources: &[(String, String)]) -> BTreeMap<SiteDuMontant, usize> {
    let mut out = BTreeMap::new();
    for (f, brut) in sources {
        if !f.starts_with("kesh-api/src/") || f.ends_with("_tests.rs") || f.ends_with("/tests.rs") {
            continue;
        }
        out.extend(sites_du_montant_de(f, brut));
    }
    out
}

/// Le diff d'un relevé contre le registre, dans les deux sens, conversions
/// retirées (et contrôlées).
fn fautes_du_montant(
    sources: &[(String, String)],
    releve: &BTreeMap<SiteDuMontant, usize>,
) -> Vec<String> {
    let mut f = Vec::new();
    let mut releve = releve.clone();
    for (fichier, fonction, lecture) in CONVERSIONS {
        let cle = (
            fichier.to_string(),
            fonction.to_string(),
            "computed_amount_due:",
        );
        if releve.remove(&cle).is_none() {
            f.push(format!("conversion sans site : {fichier}::{fonction}"));
        }
        let lit = sources.iter().any(|(fi, brut)| {
            fi == fichier
                && brut.contains(&format!("computed_amount_due: montant_en_texte({lecture})"))
        });
        if !lit {
            f.push(format!(
                "{fichier}::{fonction} : la conversion ne lit plus {lecture}"
            ));
        }
    }
    let declares: BTreeMap<SiteDuMontant, usize> = SITES_DU_MONTANT
        .iter()
        .map(|(fi, fo, m, n, statut)| {
            assert!(!statut.is_empty(), "site sans statut : {fi}::{fo}");
            ((fi.to_string(), fo.to_string(), *m), *n)
        })
        .collect();
    for (k, n) in &releve {
        match declares.get(k) {
            None => f.push(format!("site neuf : {}::{} ({})", k.0, k.1, k.2)),
            Some(m) if m != n => f.push(format!(
                "{}::{} ({}) : {n} relevés, {m} déclarés",
                k.0, k.1, k.2
            )),
            Some(_) => {}
        }
    }
    for k in declares.keys() {
        if !releve.contains_key(k) {
            f.push(format!("entrée sans site : {}::{} ({})", k.0, k.1, k.2));
        }
    }
    f
}

#[test]
fn t8b_les_sites_du_montant_calcule_sont_inventories() {
    let sources = sources_lues();
    let releve = sites_du_montant(&sources);
    assert_eq!(fautes_du_montant(&sources, &releve), Vec::<String>::new());
}

/// T-8b — un site neuf rougit en se nommant, dans les quatre formes ; une
/// définition, une déclaration de champ et le code de test ne comptent pas.
#[test]
fn t8b_les_cas_construits_rougissent() {
    let source = r#"
pub fn comparaison_de(v: &V) -> C { todo!() }
pub struct S { pub computed_amount_due: Decimal }
fn neuf() {
    let a = paiement_tva::comparaison_de(&v, None, total);
    let b = depots_tva::montant_calcule(&i);
    let s = S { computed_amount_due: b };
    details["computed_amount_due"] = json!(b);
}
#[cfg(test)]
mod tests { fn t() { let _ = montant_calcule(&i); } }
"#;
    let releve = sites_du_montant_de("kesh-api/src/x.rs", source);
    let neuf = |m: &'static str| ("kesh-api/src/x.rs".to_string(), "neuf".to_string(), m);
    let attendu: BTreeMap<SiteDuMontant, usize> = [
        (neuf("comparaison_de("), 1),
        (neuf("montant_calcule("), 1),
        (neuf("computed_amount_due:"), 1),
        (neuf("[\"computed_amount_due\"]"), 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(releve, attendu);
    let f = fautes_du_montant(&[], &releve);
    assert!(
        f.iter()
            .any(|x| x == "site neuf : kesh-api/src/x.rs::neuf (montant_calcule()"),
        "{f:?}"
    );
}
