//! Inventaire clos des écrivains du journal — Story 88-1b (AC-10).
//!
//! Depuis la Story 84-2 (AC-11), il couvre **les deux familles de gels** : le
//! gel de compte et le gel d'un décompte de TVA déposé (`VAT_RETURN_FROZEN`,
//! `VAT_PERIOD_FILED`) — chaque entrée du [`REGISTRE`] porte un statut pour
//! chacune, avec sa raison. Ses angles morts restent ceux de la 88-1b,
//! ci-dessous.
//!
//! Un compte gelé (Story 88-1a) refuse, jusqu'à sa borne, toute écriture qui
//! créerait, modifierait ou supprimerait une ligne de l'écriture qui le touche
//! (`ACCOUNT_FROZEN`). La garde est posée aux points d'étranglement du dépôt ;
//! ce test tient l'**inventaire clos** de ces points (risque 5 de la conception :
//! un geste qui contournerait la garde contournerait le gel). Il lit les sources
//! de production de `crates/kesh-db/src/` et `crates/kesh-api/src/` — **hors**
//! blocs `#[cfg(test)]`, hors modules de test déclarés `#[cfg(test)] mod x;` et
//! hors commentaires —, extrait tout littéral qui porte une instruction `INSERT
//! [IGNORE] INTO`, `REPLACE INTO`, `UPDATE` ou `DELETE FROM` visant
//! `journal_entries` ou `journal_entry_lines` (au **mot entier** :
//! `journal_entry_number_sequences` n'est pas visé), la rattache à sa fonction
//! englobante, et exige que chaque couple `(fichier, fonction)` figure au
//! [`REGISTRE`] avec un statut **et une raison non vide**. Diff dans les deux
//! sens : un site neuf non classé rougit en le nommant, une entrée sans site
//! rougit.
//!
//! Quatre inventaires **par appelant** s'y ajoutent, diff dans les deux sens :
//!
//! - (a) les appelants de `insert_lines` **de `journal_entries.rs`** (les
//!   homonymes de `invoices.rs` et `supplier_invoices.rs` écrivent d'autres
//!   tables) ;
//! - (b) les sites qui **construisent** `letterings::Mode::System { … }` — le
//!   lettrage système n'est pas jugé par le gel (C-1b-1) : c'est un drapeau de
//!   contournement, et un futur appelant l'obtiendrait sans que rien ne rougisse.
//!   Les bras de `match` qui **consomment** le mode (`Mode::System { … } =>`) ne
//!   sont pas des sites ;
//! - (c) les appelants de `project_reassignment::reassign_lines_in_tx`, fonction
//!   publique sans garde propre : chacun doit appeler la garde générique
//!   `refuse_if_frozen(` **avant** elle (AC-8) ;
//! - (d) (Story 82-2a, AC-10) les appelants de
//!   `line_attributes::write_attributes_in_tx`, fonction privée sans garde
//!   propre du geste « attributs de ligne » : chacun doit appeler
//!   `edit_permission(` **avant** elle, dans son propre corps (non par une
//!   fonction d'aide que le test ne verrait pas).
//!
//! ⛔ **Ce que le test n'établit pas** : que la garde **s'exécute** — c'est
//! l'affaire des tests de dépôt (`kesh-db/tests/account_freezes_refusals.rs`)
//! et de l'API (`account_frozen_refusals_e2e.rs`). Il ferme le mode d'échec
//! « un écrivain ajouté demain contourne le gel sans que rien ne le signale ».
//!
//! ⚠️ **Angles morts assumés** :
//!
//! - le **nom de table non littéral** : la restauration d'installation
//!   (`kesh-db/src/backup.rs`, `format!("DELETE FROM `{table}`")` et
//!   `format!("INSERT INTO `{table}` …")`), qui remplace toute la base par
//!   l'état d'une sauvegarde ; la remise à zéro de la démo (`kesh-seed`), de
//!   plus hors des deux crates lues ;
//! - le SQL **hors des deux crates lues**, dont le **rejeu post-restauration**
//!   (fichiers SQL chargés par `include_str!` dans `post_restore.rs`) : aucun
//!   rejeu de production n'écrit aujourd'hui `journal_entries` ni
//!   `journal_entry_lines` — le registre `POST_RESTORE_BACKFILLS` ne porte que
//!   `20261106000001`, qui lit `journal_entries` sans l'écrire ; le backfill du
//!   lettrage `20261010000001` (qui écrit `journal_entry_lines.lettering_key`)
//!   n'est plus qu'au registre `RETIRED_BACKFILLS`, réservé aux tests, et
//!   `20261010000002` est exemptée (`EXEMPT_MIGRATIONS`), jamais rejouée. Un
//!   backfill futur qui écrirait ces tables échapperait au test ;
//! - une requête **assemblée de plusieurs littéraux** dont aucun, seul, ne
//!   porte à la fois le verbe et la table ;
//! - un appel **par chemin importé** ou par alias (`use … as`) ;
//! - `delete_all_by_company` (`journal_entries.rs`), fonction **publique** sans
//!   appelant de production : classée en exception (démontage des tests) ; un
//!   appelant de production futur serait un contournement du gel que seule la
//!   revue verrait.
//!
//! **Écritures par clé étrangère** — pourquoi elles n'y sont pas : la seule
//! action référentielle qui écrit `journal_entry_lines` est `fk_jel_entry … ON
//! DELETE CASCADE`, déclenchée par une suppression de `journal_entries` que
//! l'inventaire tient déjà (`delete_in_tx`, `delete_all_by_company`) ;
//! `fk_jel_account` et `fk_jel_project` n'ont ni `ON DELETE SET NULL` ni `ON
//! UPDATE CASCADE`, et aucune clé étrangère vers `journal_entries` n'est en
//! cascade depuis `companies` ou `fiscal_years` (schéma de test,
//! `crates/kesh-db/test-schema/0001_schema_squash.sql`). Une action
//! référentielle neuve sur ces tables échapperait au test.

#[path = "../../kesh-db/tests/lexique/mod.rs"]
mod lexique;

use lexique::{
    bloc_apres, blocs_de_test, decouper, fonction_englobante, fonctions, neutraliser_echappements,
    racine_crates, sources,
};
use std::collections::BTreeSet;

/// Les deux tables du journal.
const TABLES: [&str; 2] = ["journal_entries", "journal_entry_lines"];

/// Le statut d'un écrivain du journal au regard du gel de compte.
#[derive(Debug)]
enum Statut {
    /// La fonction juge le gel elle-même : la fonction de garde et l'AC.
    Gardee(&'static str),
    /// La fonction n'a pas de garde propre ; ses appelants (tenus par un
    /// inventaire par appelant) la portent.
    GardeeParAppelants(&'static str),
    /// Hors du gel, avec sa raison.
    Exception(&'static str),
}

impl Statut {
    fn raison(&self) -> &'static str {
        match self {
            Statut::Gardee(r) | Statut::GardeeParAppelants(r) | Statut::Exception(r) => r,
        }
    }
}

/// Le registre des écrivains : `(fichier relatif à crates/, fonction, statut
/// au regard du gel de compte, statut au regard du gel de TVA)`. Story 84-2
/// (AC-11, C-2-16) : le second statut juge chaque écrivain pour le décompte de
/// TVA déposé (`VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED`) ; une entrée sans lui
/// ne compile pas.
const REGISTRE: &[(&str, &str, Statut, Statut)] = &[
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "insert_lines",
        Statut::GardeeParAppelants(
            "create_in_tx_inner et update_in_tx, ses deux seuls appelants (inventaire (a))",
        ),
        Statut::GardeeParAppelants(
            "create_in_tx_inner (position du verrou) et update_in_tx (étape 6-bis-tva), ses deux seuls appelants (84-2 AC-6)",
        ),
    ),
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "create_in_tx_inner",
        Statut::Gardee(
            "accounts::freeze_bounds_in_tx après le verrou de l'exercice ; refuse_frozen (writer_refusal sur la table d'edit_permission, conversion refusal_of) au rang précoce des exercices et à la position du verrou de période (88-1b AC-4, 88-2 AC-3)",
        ),
        Statut::Gardee(
            "vat_returns::filed_freeze_facts_in_tx (verrouillante) pour la date, jugée par refuse_frozen à la position du verrou de période ; état coded = une ligne du corps porte vat (84-2 AC-5, AC-6)",
        ),
    ),
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "update_in_tx",
        Statut::Gardee(
            "accounts::freeze_bounds_in_tx sur les comptes anciens et nouveaux après 6-bis ; classify_update ; refuse_frozen (writer_refusal, conversion refusal_of) sur la tranche des états avant puis après, à la position du verrou de période (88-1b AC-5, 88-2 AC-3)",
        ),
        Statut::Gardee(
            "étape 6-bis-tva : vat_returns::filed_freeze_facts_in_tx (verrouillante) pour l'écriture et ses deux dates, refuse_frozen sur les états avant puis après, geste update_gesture (VatAttributes), avant les contrôles de TVA (84-2 AC-4, AC-6)",
        ),
    ),
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "delete_in_tx",
        Statut::Gardee(
            "accounts::freeze_bounds_in_tx sur les comptes de l'écriture ; refuse_frozen (writer_refusal, conversion refusal_of) à la position du verrou de période, quel que soit enforce_ownership (88-1b AC-6, 88-2 AC-3)",
        ),
        Statut::Gardee(
            "étape 3-ter-tva : vat_returns::filed_freeze_facts_in_tx (verrouillante) pour l'écriture et sa date, jugée à la position du verrou de période, quel que soit enforce_ownership (84-2 AC-6)",
        ),
    ),
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "delete_all_by_company",
        Statut::Exception(
            "démontage des tests : fonction publique sans appelant de production ; vide toutes les écritures d'une société",
        ),
        Statut::Exception("démontage des tests (inchangé, 84-2 AC-11)"),
    ),
    (
        "kesh-db/src/test_fixtures.rs",
        "seed_reminded_invoice",
        Statut::Exception(
            "fixture de test : insère l'écriture liée d'une facture validée (chk_invoices_validated_has_je) ; les seuls appelants sont des tests d'intégration (dunning_config_e2e, dunning_levels_repository), aucun appelant de production ni de route (fix-2071)",
        ),
        Statut::Exception("fixture de test (même raison que ci-dessus, fix-2071)"),
    ),
    (
        "kesh-db/src/repositories/letterings.rs",
        "create_group_inner",
        Statut::Gardee(
            "mode manuel : accounts::first_full_freeze_in_tx (edit_permission, OtherAttributes, Refused seul) au rang 4 ter ; mode système exempté (C-1b-1, inventaire (b)) (88-1b AC-7, 88-2 AC-4)",
        ),
        Statut::Exception(
            "hors du gel : le lettrage est un « autre attribut », permis par la table (conception § 6.1, 84-2 AC-11)",
        ),
    ),
    (
        "kesh-db/src/repositories/letterings.rs",
        "dissolve_group_inner",
        Statut::Gardee(
            "mode manuel : étape NeedFreeze de manual_dissolution_step (accounts::first_full_freeze_in_tx, edit_permission), dernier refus ; mode système exempté (C-1b-1, inventaire (b)) (88-1b AC-7, 88-2 AC-4)",
        ),
        Statut::Exception(
            "hors du gel : le lettrage est un « autre attribut », permis par la table (conception § 6.1, 84-2 AC-11)",
        ),
    ),
    (
        "kesh-db/src/repositories/project_reassignment.rs",
        "reassign_lines_in_tx",
        Statut::GardeeParAppelants(
            "reassign_invoice, qui appelle refuse_if_frozen avant elle (inventaire (c), AC-8, C-1b-7)",
        ),
        Statut::Exception(
            "hors du gel : le compte analytique est un « autre attribut », permis par la table (84-2 AC-11)",
        ),
    ),
    (
        "kesh-db/src/repositories/line_attributes.rs",
        "write_attributes_in_tx",
        Statut::GardeeParAppelants(
            "apply_in_tx, qui appelle edit_permission sur VatAttributes / OtherAttributes, faits par entry_gel_facts_in_tx, avant elle (inventaire (d), 82-2a AC-4)",
        ),
        Statut::GardeeParAppelants(
            "apply_in_tx (VatAttributes, faits de TVA d'entry_gel_facts_in_tx, état coded avant ou après le geste), inventaire (d) (84-2 AC-8)",
        ),
    ),
];

/// (a) Les appelants de `insert_lines` de `journal_entries.rs`.
const APPELANTS_INSERT_LINES: &[(&str, &str, &str)] = &[
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "create_in_tx_inner",
        "étape 5, après la garde du gel (AC-4)",
    ),
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "update_in_tx",
        "étape 9, après la garde du gel (AC-5)",
    ),
];

/// (b) Les constructions de `Mode::System`, chacune avec le geste déjà jugé
/// qu'elle accompagne.
const CONSTRUCTIONS_MODE_SYSTEME: &[(&str, &str, &str)] = &[
    (
        "kesh-db/src/repositories/letterings.rs",
        "sync_document_in_tx",
        "lettrage d'une pièce soldée : accompagne un règlement, un solde, un avoir ou un rapprochement, dont l'écriture est passée par create_in_tx_inner",
    ),
    (
        "kesh-db/src/repositories/letterings.rs",
        "dissolve_document_in_tx",
        "délettrage d'une pièce avant l'annulation de son règlement, dont la contre-passation passe par create_in_tx_inner",
    ),
    (
        "kesh-db/src/repositories/supplier_invoices.rs",
        "unvalidate_in_tx_with_policy",
        "repassage en brouillon d'une facture fournisseur annulée : délettre la paire reversal avant delete_in_tx, qui juge le gel",
    ),
    (
        "kesh-db/src/repositories/journal_entries.rs",
        "reverse_in_tx_inner",
        "lettrage reversal d'une contre-passation, créée par create_in_tx_inner à sa propre date",
    ),
];

/// (c) Les appelants de `reassign_lines_in_tx`.
const APPELANTS_REAFFECTATION: &[(&str, &str, &str)] = &[(
    "kesh-db/src/repositories/project_reassignment.rs",
    "reassign_invoice",
    "refuse_if_frozen à l'étape 6 bis, avant refuse_if_exposed et toute écriture",
)];

/// (d) Les appelants de `write_attributes_in_tx` (Story 82-2a, AC-10).
const APPELANTS_ATTRIBUTS: &[(&str, &str, &str)] = &[(
    "kesh-db/src/repositories/line_attributes.rs",
    "apply_in_tx",
    "edit_permission au pas 8, sur les gestes en jeu, avant les contrôles de TVA et toute écriture",
)];

/// Les verbes d'écriture cherchés, **où qu'ils soient** dans le littéral (un
/// littéral peut porter son verbe après un fragment).
const VERBES: [&str; 5] = ["INSERT", "REPLACE", "UPDATE", "DELETE", "TRUNCATE"];

/// Les `(verbe, table)` d'écriture qu'un texte porte sur l'une des [`TABLES`] —
/// insensible à la casse, blancs et échappements compris.
///
/// Revue de code P1 (M2) : la reconnaissance de la forme est celle du dépôt,
/// `kesh_db::sql_lexical` (`est_ecriture`, `tables_nommees`), et non une copie
/// plus étroite : pour chaque verbe d'écriture du texte, au mot entier, la
/// suite du texte depuis ce verbe est jugée comme un statement. Ainsi `INSERT`
/// sans `INTO`, `DELETE alias FROM`, `UPDATE … JOIN journal_entries`, les
/// modificateurs (`IGNORE`, `LOW_PRIORITY`, …) et `TRUNCATE` sont vus.
fn ecritures_du_texte(texte: &str) -> Vec<(&'static str, &'static str)> {
    use kesh_db::sql_lexical::{est_ecriture, tables_nommees};
    let octets = texte.as_bytes();
    let est_mot = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < octets.len() {
        if !est_mot(octets[i]) || (i > 0 && est_mot(octets[i - 1])) {
            i += 1;
            continue;
        }
        let mut fin = i;
        while fin < octets.len() && est_mot(octets[fin]) {
            fin += 1;
        }
        let mot = &texte[i..fin];
        if let Some(verbe) = VERBES.iter().find(|v| mot.eq_ignore_ascii_case(v)) {
            let suite = &texte[i..];
            if est_ecriture(suite) {
                for nom in tables_nommees(suite) {
                    if let Some(table) = TABLES.iter().find(|t| nom.eq_ignore_ascii_case(t)) {
                        out.push((*verbe, *table));
                    }
                }
            }
        }
        i = fin;
    }
    out
}

/// Un site d'écriture : `(fichier, fonction, extrait)`.
type Site = (String, String, String);

fn sites_d_ecriture(fichier: &str, source: &str) -> Vec<Site> {
    let (litteraux, masque) = decouper(source);
    let tests = blocs_de_test(&masque);
    let fns = fonctions(&masque);
    let mut out = Vec::new();
    for l in litteraux {
        if tests.iter().any(|(de, a)| l.debut >= *de && l.debut <= *a) {
            continue;
        }
        let mut vus: BTreeSet<(&str, &str)> = BTreeSet::new();
        vus.extend(ecritures_du_texte(&neutraliser_echappements(&l.texte)));
        vus.extend(ecritures_du_texte(&l.texte));
        let fonction = fonction_englobante(&fns, l.debut)
            .map_or("<hors fonction>".to_string(), |(nom, _, _)| nom.clone());
        for (verbe, table) in vus {
            out.push((
                fichier.to_string(),
                fonction.clone(),
                format!("{verbe} {table}"),
            ));
        }
    }
    out
}

/// Les appels `appel` (jeton terminé par `(`) d'une source, hors tests et
/// commentaires, hors définition (`fn appel(`) : `(fichier, fonction, position
/// dans la source masquée)`.
fn appels(fichier: &str, source: &str, appel: &str) -> Vec<(String, String, usize)> {
    let (_, masque) = decouper(source);
    let tests = blocs_de_test(&masque);
    let fns = fonctions(&masque);
    let mut out = Vec::new();
    let mut depuis = 0;
    while let Some(n) = masque[depuis..].find(appel) {
        let p = depuis + n;
        depuis = p + appel.len();
        if tests.iter().any(|(de, a)| p >= *de && p <= *a) {
            continue;
        }
        let avant = masque[..p].trim_end();
        if avant.ends_with("fn") {
            continue;
        }
        // Un identifiant plus long qui finit par le jeton (`xinsert_lines(`).
        if p > 0 {
            let c = masque.as_bytes()[p - 1];
            if c.is_ascii_alphanumeric() || c == b'_' {
                continue;
            }
        }
        let fonction = fonction_englobante(&fns, p)
            .map_or("<hors fonction>".to_string(), |(nom, _, _)| nom.clone());
        out.push((fichier.to_string(), fonction, p));
    }
    out
}

/// Les constructions de `Mode::System { … }` d'une source : les occurrences dont
/// le bloc n'est pas suivi de `=>`, de `|` ni d'un `=` simple (motifs de
/// filtrage). Rend `(fichier, fonction)`.
fn constructions_mode_systeme(fichier: &str, source: &str) -> Vec<(String, String)> {
    let (_, masque) = decouper(source);
    let tests = blocs_de_test(&masque);
    let fns = fonctions(&masque);
    let mut out = Vec::new();
    let mut depuis = 0;
    const JETON: &str = "Mode::System";
    while let Some(n) = masque[depuis..].find(JETON) {
        let p = depuis + n;
        depuis = p + JETON.len();
        if tests.iter().any(|(de, a)| p >= *de && p <= *a) {
            continue;
        }
        let reste = masque[depuis..].trim_start();
        if !reste.starts_with('{') {
            continue;
        }
        let Some((_, fin)) = bloc_apres(&masque, depuis) else {
            continue;
        };
        let suite = masque[fin + 1..].trim_start();
        let motif = suite.starts_with("=>")
            || suite.starts_with('|')
            || (suite.starts_with('=') && !suite.starts_with("=="));
        if motif {
            continue;
        }
        let fonction = fonction_englobante(&fns, p)
            .map_or("<hors fonction>".to_string(), |(nom, _, _)| nom.clone());
        out.push((fichier.to_string(), fonction));
    }
    out
}

/// Un fichier qui est un module de test (`#[cfg(test)] mod <stem>;` dans le
/// fichier parent, `<dir>.rs` ou `<dir>/mod.rs`) est hors production.
fn module_de_test(chemin: &std::path::Path) -> bool {
    let Some(stem) = chemin.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let Some(dir) = chemin.parent() else {
        return false;
    };
    let parents = [dir.with_extension("rs"), dir.join("mod.rs")];
    parents.iter().any(|parent| {
        std::fs::read_to_string(parent).is_ok_and(|texte| {
            let lignes: Vec<&str> = texte.lines().map(str::trim).collect();
            lignes.windows(2).any(|w| {
                w[0] == "#[cfg(test)]"
                    && (w[1] == format!("mod {stem};") || w[1] == format!("pub mod {stem};"))
            })
        })
    })
}

fn sources_lues() -> Vec<(String, String)> {
    let racine = racine_crates();
    let mut fichiers = Vec::new();
    for krate in ["kesh-db", "kesh-api"] {
        sources(&racine.join(krate).join("src"), &mut fichiers);
    }
    assert!(
        fichiers.len() > 50,
        "balayage trop court ({})",
        fichiers.len()
    );
    fichiers.sort();
    fichiers
        .into_iter()
        .filter(|f| !module_de_test(f))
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

/// Le diff ensembliste dans les deux sens : `(non classés, entrées sans site)`.
fn ecarts(
    couples: &BTreeSet<(String, String)>,
    classes: &BTreeSet<(String, String)>,
) -> (Vec<String>, Vec<String>) {
    let non_classes = couples
        .difference(classes)
        .map(|(f, n)| format!("{f}::{n}"))
        .collect();
    let sans_site = classes
        .difference(couples)
        .map(|(f, n)| format!("{f}::{n}"))
        .collect();
    (non_classes, sans_site)
}

fn classes_de(registre: &[(&str, &str, &str)]) -> BTreeSet<(String, String)> {
    registre
        .iter()
        .map(|(f, n, r)| {
            assert!(!r.trim().is_empty(), "{f}::{n} : raison vide");
            (f.to_string(), n.to_string())
        })
        .collect()
}

#[test]
fn every_journal_writer_is_classified() {
    let mut sites = Vec::new();
    for (fichier, source) in sources_lues() {
        sites.extend(sites_d_ecriture(&fichier, &source));
    }
    let couples: BTreeSet<(String, String)> = sites
        .iter()
        .map(|(f, n, _)| (f.clone(), n.clone()))
        .collect();
    let classes: BTreeSet<(String, String)> = REGISTRE
        .iter()
        .map(|(f, n, _, _)| (f.to_string(), n.to_string()))
        .collect();
    let (non_classes, sans_site) = ecarts(&couples, &classes);
    let detail: Vec<String> = sites
        .iter()
        .map(|(f, n, e)| format!("  {f}::{n} — {e}"))
        .collect();
    assert!(
        non_classes.is_empty(),
        "⛔ écrivain(s) du journal NON CLASSÉ(S) (Story 88-1b, AC-10) — un compte \
         gelé doit être refusé sur ce chemin, ou l'écrivain se classer avec sa \
         raison au REGISTRE :\n{}\n\nSites vus :\n{}",
        non_classes.join("\n"),
        detail.join("\n")
    );
    assert!(
        sans_site.is_empty(),
        "entrée(s) du REGISTRE sans site d'écriture :\n{}",
        sans_site.join("\n")
    );
    for (f, n, statut, tva) in REGISTRE {
        assert!(!statut.raison().trim().is_empty(), "{f}::{n} : raison vide");
        assert!(
            !tva.raison().trim().is_empty(),
            "{f}::{n} : raison vide pour le gel de TVA (84-2 AC-11)"
        );
    }
    // Anti-muet : un détecteur qui cesserait de voir rendrait un registre
    // « vert » vide. Treize sites à la rédaction (quatorze depuis la revue P1, voir
    // l'assertion) : deux `INSERT` de lignes
    // (`insert_lines`), deux `INSERT` d'en-tête (création), `DELETE` + `UPDATE`
    // du `PUT`, `DELETE` de la suppression, `UPDATE` + `DELETE` du démontage,
    // les deux `UPDATE` du lettrage, les deux `UPDATE` de la réaffectation.
    let extraits: BTreeSet<&str> = sites.iter().map(|(_, _, e)| e.as_str()).collect();
    assert_eq!(
        extraits,
        BTreeSet::from([
            "DELETE journal_entries",
            "DELETE journal_entry_lines",
            "INSERT journal_entries",
            "INSERT journal_entry_lines",
            "UPDATE journal_entries",
            "UPDATE journal_entry_lines",
        ]),
        "{}",
        detail.join("\n")
    );
    // 14 depuis la revue de code P1 (M2) : l'analyseur commun voit aussi le message
    // d'invariant « last_insert_id == 0 après INSERT journal_entries » de
    // `create_in_tx_inner` — faux positif sans effet (même fonction, déjà gardée), le
    // prix d'une reconnaissance large plutôt qu'étroite.
    // 16 depuis la Story 82-2a : les deux `UPDATE` (lignes, en-tête) de
    // `line_attributes::write_attributes_in_tx` ; ses messages d'invariant ne
    // citent ni verbe ni table.
    // 17 depuis fix-2071 : l'`INSERT journal_entries` de la fixture de test
    // `test_fixtures::seed_reminded_invoice` (classée exception au REGISTRE).
    assert_eq!(sites.len(), 17, "sites vus :\n{}", detail.join("\n"));
}

#[test]
fn insert_lines_callers_are_classified() {
    let mut couples = BTreeSet::new();
    for (fichier, source) in sources_lues() {
        if fichier != "kesh-db/src/repositories/journal_entries.rs" {
            continue;
        }
        couples.extend(
            appels(&fichier, &source, "insert_lines(")
                .into_iter()
                .map(|(f, n, _)| (f, n)),
        );
    }
    let (non_classes, sans_site) = ecarts(&couples, &classes_de(APPELANTS_INSERT_LINES));
    assert!(
        non_classes.is_empty() && sans_site.is_empty(),
        "appelants de insert_lines — non classés : {non_classes:?} ; sans appel : {sans_site:?}"
    );
}

#[test]
fn system_lettering_constructions_are_classified() {
    let mut couples = BTreeSet::new();
    for (fichier, source) in sources_lues() {
        couples.extend(constructions_mode_systeme(&fichier, &source));
    }
    let (non_classes, sans_site) = ecarts(&couples, &classes_de(CONSTRUCTIONS_MODE_SYSTEME));
    assert!(
        non_classes.is_empty(),
        "⛔ construction(s) de `Mode::System` non classée(s) (Story 88-1b, AC-10 b) — \
         le lettrage système échappe au gel : nommez le geste déjà jugé qu'elle \
         accompagne :\n{}",
        non_classes.join("\n")
    );
    assert!(
        sans_site.is_empty(),
        "construction(s) du registre introuvable(s) :\n{}",
        sans_site.join("\n")
    );
}

/// Les appelants de `appel` dans `sources`, et ceux dont le corps n'appelle pas
/// `garde` **avant** l'appel (texte masqué : commentaires et chaînes exclus).
fn appelants_et_fautes(
    sources: &[(String, String)],
    appel: &str,
    garde: &str,
) -> (BTreeSet<(String, String)>, Vec<String>) {
    let mut couples = BTreeSet::new();
    let mut fautes = Vec::new();
    for (fichier, source) in sources {
        let (_, masque) = decouper(source);
        let fns = fonctions(&masque);
        for (f, n, p) in appels(fichier, source, appel) {
            let debut = fonction_englobante(&fns, p).map_or(0, |(_, de, _)| *de);
            if !masque[debut..p].contains(garde) {
                fautes.push(format!("{f}::{n}"));
            }
            couples.insert((f, n));
        }
    }
    (couples, fautes)
}

/// (d) Story 82-2a (AC-10) — les appelants de `write_attributes_in_tx` appellent
/// `edit_permission(` avant elle, dans leur propre corps.
#[test]
fn line_attributes_callers_call_edit_permission_first() {
    let (couples, fautes) = appelants_et_fautes(
        &sources_lues(),
        "write_attributes_in_tx(",
        "edit_permission(",
    );
    let (non_classes, sans_site) = ecarts(&couples, &classes_de(APPELANTS_ATTRIBUTS));
    assert!(
        non_classes.is_empty() && sans_site.is_empty(),
        "appelants de write_attributes_in_tx — non classés : {non_classes:?} ; sans appel : \
         {sans_site:?}"
    );
    assert!(
        fautes.is_empty(),
        "⛔ appel de write_attributes_in_tx sans edit_permission avant lui (82-2a AC-10) : \
         {fautes:?}"
    );
}

#[test]
fn reassignment_callers_call_the_freeze_guard_first() {
    let (couples, fautes) = appelants_et_fautes(
        &sources_lues(),
        "reassign_lines_in_tx(",
        "refuse_if_frozen(",
    );
    let (non_classes, sans_site) = ecarts(&couples, &classes_de(APPELANTS_REAFFECTATION));
    assert!(
        non_classes.is_empty() && sans_site.is_empty(),
        "appelants de reassign_lines_in_tx — non classés : {non_classes:?} ; sans appel : \
         {sans_site:?}"
    );
    assert!(
        fautes.is_empty(),
        "⛔ appel de reassign_lines_in_tx sans refuse_if_frozen avant lui (AC-8) : {fautes:?}"
    );
}

/// Le détecteur sur un cas construit : formes larges vues, mot entier, `FOR
/// UPDATE` et les tests ignorés, motifs de `match` écartés des constructions.
#[test]
fn the_detectors_on_built_cases() {
    let source = r#"
        fn ecrit() {
            let _ = "INSERT IGNORE INTO journal_entry_lines (a) VALUES (?)";
            let _ = "UPDATE\n journal_entries SET x = 1";
            let _ = "UPDATE journal_entry_number_sequences SET n = n + 1";
            let _ = "SELECT id FROM journal_entries WHERE id = ? FOR UPDATE";
            // "DELETE FROM journal_entries" — commentaire : ignoré
        }
        fn lettre(mode: Mode) {
            match mode {
                Mode::System { held_open_fiscal_year_id } => {}
                Mode::Manual => {}
            }
            let m = Mode::System { held_open_fiscal_year_id: 1 };
            if let Mode::System { held_open_fiscal_year_id } = m {}
        }
        fn insert_lines() {}
        fn appelle() { insert_lines(); xinsert_lines(); }
        #[cfg(test)]
        mod tests { fn t() { let _ = "DELETE FROM journal_entries"; insert_lines(); } }
    "#;
    let extraits: Vec<String> = sites_d_ecriture("x.rs", source)
        .into_iter()
        .map(|(_, n, e)| format!("{n}:{e}"))
        .collect();
    assert_eq!(
        extraits,
        [
            "ecrit:INSERT journal_entry_lines",
            "ecrit:UPDATE journal_entries"
        ]
    );
    assert_eq!(
        constructions_mode_systeme("x.rs", source),
        [("x.rs".to_string(), "lettre".to_string())]
    );
    let appelants: Vec<String> = appels("x.rs", source, "insert_lines(")
        .into_iter()
        .map(|(_, n, _)| n)
        .collect();
    assert_eq!(appelants, ["appelle"]);

    // (d) Story 82-2a : un appelant de la fonction d'écriture sans
    // `edit_permission(` avant elle (ou seulement dans un commentaire, ou après
    // l'appel) est une faute ; un appelant qui l'appelle avant ne l'est pas.
    let attributs = r#"
        fn gardee() { let p = freezes::edit_permission(&g); write_attributes_in_tx(tx); }
        fn sans_garde() { write_attributes_in_tx(tx); }
        fn en_commentaire() { // edit_permission(&g)
            write_attributes_in_tx(tx); }
        fn apres() { write_attributes_in_tx(tx); edit_permission(&g); }
    "#;
    let (couples, mut fautes) = appelants_et_fautes(
        &[("x.rs".to_string(), attributs.to_string())],
        "write_attributes_in_tx(",
        "edit_permission(",
    );
    fautes.sort();
    assert_eq!(couples.len(), 4);
    assert_eq!(
        fautes,
        ["x.rs::apres", "x.rs::en_commentaire", "x.rs::sans_garde"]
    );
}

/// Revue de code P1 (M2) : les formes que l'ancienne copie ne voyait pas.
#[test]
fn the_detector_sees_the_wider_forms() {
    let cas = [
        (
            "INSERT journal_entry_lines (a) VALUES (?)",
            "INSERT journal_entry_lines",
        ),
        (
            "DELETE jel FROM journal_entry_lines jel WHERE jel.entry_id = ?",
            "DELETE journal_entry_lines",
        ),
        (
            "UPDATE accounts a JOIN journal_entries je ON je.id = a.id SET a.x = 1",
            "UPDATE journal_entries",
        ),
        ("TRUNCATE TABLE journal_entries", "TRUNCATE journal_entries"),
        (
            "UPDATE LOW_PRIORITY journal_entries SET x = 1",
            "UPDATE journal_entries",
        ),
    ];
    for (texte, attendu) in cas {
        let vus: Vec<String> = ecritures_du_texte(texte)
            .into_iter()
            .map(|(v, t)| format!("{v} {t}"))
            .collect();
        assert!(vus.contains(&attendu.to_string()), "{texte} : {vus:?}");
    }
    // Ni une lecture verrouillante, ni un `ON DUPLICATE KEY UPDATE` de colonne.
    assert!(
        ecritures_du_texte("SELECT id FROM journal_entries WHERE id = ? FOR UPDATE").is_empty()
    );
    assert!(
        ecritures_du_texte("INSERT INTO accounts (a) VALUES (?) ON DUPLICATE KEY UPDATE a = 1")
            .is_empty()
    );
}
