//! Story tva4b-3 — la référence RF et le montant à payer d'un décompte de TVA,
//! au dépôt `kesh-db` (T9 et T10 de la fiche) : `set_payment_in_tx` et
//! l'inventaire clos des écrivains de `rf_reference` et `amount_due`
//! (AC-8, AC-18). Fixtures fictives.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_returns::{EnteteFige, VatReturnKind, instantane_du_formulaire};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::DbError;
use kesh_db::repositories::vat_returns as vr;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

async fn monter(pool: &MySqlPool) -> SeededCompany {
    let s = seed_accounting_company(pool).await.unwrap();
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, 2026, 'effective', 'quarterly', 'agreed')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap();
    s
}

/// Le brouillon initial du premier trimestre 2026, sans ligne ; déposé si
/// `deposer`.
async fn decompte(pool: &MySqlPool, s: &SeededCompany, deposer: bool) -> VatReturnRecord {
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2026,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(2026, 1, 1),
            au: d(2026, 3, 31),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes: Vec::new(),
        codes: HashMap::new(),
        taux: HashMap::new(),
        historique_des_taux: Vec::new(),
        aujourd_hui: d(2027, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    let i = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0;
    let instant = d(2026, 7, 1).and_hms_opt(8, 0, 0).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let mut v = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &i,
        &[],
    )
    .await
    .unwrap();
    if deposer {
        vr::lock_for_filing_in_tx(&mut tx, s.company_id, v.id, v.version)
            .await
            .unwrap();
        v = vr::mark_filed_in_tx(&mut tx, s.company_id, v.id, s.admin_user_id, instant, None)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    v
}

async fn poser(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    rf: Option<&str>,
    montant: rust_decimal::Decimal,
) -> Result<VatReturnRecord, DbError> {
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_update_in_tx(&mut tx, company_id, id).await?;
    let r = vr::set_payment_in_tx(&mut tx, company_id, id, version, rf, montant).await?;
    tx.commit().await.unwrap();
    Ok(r)
}

// ---------------------------------------------------------------------------
// T9 — set_payment_in_tx
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t9_ecrit_incremente_et_relit(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, &s, true).await;
    let r = poser(
        &pool,
        s.company_id,
        v.id,
        v.version,
        Some("RF18539007547034"),
        dec!(1234.55),
    )
    .await
    .unwrap();
    assert_eq!(r.rf_reference.as_deref(), Some("RF18539007547034"));
    assert_eq!(r.amount_due, Some(dec!(1234.55)));
    assert_eq!(r.version, v.version + 1);
    // Rien d'autre ne bouge.
    assert_eq!(r.figures_json, v.figures_json);
    assert_eq!(r.status, v.status);
    assert_eq!(r.filed_at, v.filed_at);
    // `NULL` de la référence écrit `NULL`.
    let r2 = poser(&pool, s.company_id, v.id, r.version, None, dec!(-80))
        .await
        .unwrap();
    assert_eq!(r2.rf_reference, None);
    assert_eq!(r2.amount_due, Some(dec!(-80)));
    assert_eq!(r2.version, r.version + 1);
}

#[sqlx::test(migrations = "./test-schema")]
async fn t9_defense_brouillon_paye_version_societe(pool: MySqlPool) {
    let s = monter(&pool).await;
    // Brouillon.
    let b = decompte(&pool, &s, false).await;
    let e = poser(&pool, s.company_id, b.id, b.version, None, dec!(1)).await;
    assert!(matches!(e, Err(DbError::OptimisticLockConflict)), "{e:?}");
    sqlx::query("DELETE FROM vat_returns WHERE id = ?")
        .bind(b.id)
        .execute(&pool)
        .await
        .unwrap();
    let v = decompte(&pool, &s, true).await;
    // Version périmée.
    let e = poser(&pool, s.company_id, v.id, v.version - 1, None, dec!(1)).await;
    assert!(matches!(e, Err(DbError::OptimisticLockConflict)), "{e:?}");
    // Autre société : `NotFound` par le verrou.
    let e = poser(&pool, s.company_id + 9_999, v.id, v.version, None, dec!(1)).await;
    assert!(matches!(e, Err(DbError::NotFound)), "{e:?}");
    // Paiement rapproché (écriture de fixture posée en SQL direct).
    let entry: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9001, '2026-04-30', 'Banque', 'Paiement fictif') \
         RETURNING id",
    )
    .bind(s.company_id)
    .bind(s.fiscal_year_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE vat_returns SET payment_entry_id = ? WHERE id = ?")
        .bind(entry)
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();
    let e = poser(&pool, s.company_id, v.id, v.version, None, dec!(1)).await;
    assert!(matches!(e, Err(DbError::OptimisticLockConflict)), "{e:?}");
    let relu = vr::find_by_id(&pool, s.company_id, v.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relu.amount_due, None, "aucun refus n'écrit");
}

// ---------------------------------------------------------------------------
// T10 — l'inventaire clos des écrivains (AC-18)
// ---------------------------------------------------------------------------

/// Les fichiers `.rs` de production de `crates/*/src` : hors `*_tests.rs`,
/// `test_fixtures` et les modules `#[cfg(test)] mod …`, coupés à leur début.
fn sources_de_production() -> Vec<(PathBuf, String)> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut pile: Vec<PathBuf> = std::fs::read_dir(crates)
        .unwrap()
        .map(|e| e.unwrap().path().join("src"))
        .filter(|p| p.is_dir())
        .collect();
    let mut fichiers = Vec::new();
    while let Some(p) = pile.pop() {
        for e in std::fs::read_dir(&p).unwrap() {
            let chemin = e.unwrap().path();
            let nom = chemin.file_name().unwrap().to_string_lossy().to_string();
            if chemin.is_dir() {
                if nom != "test_fixtures" {
                    pile.push(chemin);
                }
            } else if nom.ends_with(".rs")
                && !nom.ends_with("_tests.rs")
                && !nom.contains("test_fixtures")
            {
                let texte = std::fs::read_to_string(&chemin).unwrap();
                fichiers.push((chemin, sans_module_de_test(&texte)));
            }
        }
    }
    fichiers
}

/// Le texte coupé au premier `#[cfg(test)]` suivi d'une ligne `mod …`.
fn sans_module_de_test(texte: &str) -> String {
    let lignes: Vec<&str> = texte.lines().collect();
    for (k, l) in lignes.iter().enumerate() {
        if l.trim() == "#[cfg(test)]"
            && lignes[k + 1..]
                .iter()
                .find(|x| !x.trim().starts_with("#["))
                .is_some_and(|x| x.trim_start().starts_with("mod "))
        {
            return lignes[..k].join("\n");
        }
    }
    texte.to_string()
}

/// Le texte en minuscules, accents graves retirés (`` `vat_returns` ``), et
/// chaque suite de blancs — continuation de chaîne Rust (`\` suivi d'un saut
/// de ligne) comprise — réduite à une espace : `UPDATE\n   vat_returns` ou
/// deux espaces ne passent pas sous le détecteur (revue de code P1, L6 :
/// « détecter, c'est chercher LARGE »).
fn normaliser(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    let mut car = texte.chars().filter(|c| *c != '`').peekable();
    let mut blanc = false;
    while let Some(c) = car.next() {
        let est_blanc = c.is_whitespace()
            || (c == '\\' && car.peek().is_some_and(|n| *n == '\n' || *n == '\r'));
        if est_blanc {
            if !blanc {
                sortie.push(' ');
            }
            blanc = true;
        } else {
            sortie.extend(c.to_lowercase());
            blanc = false;
        }
    }
    sortie
}

/// La position du mot `fn ` suivant dans `reste` (texte normalisé), sinon sa
/// longueur : la borne d'un statement, qui ne franchit pas la fonction suivante
/// (Story tva4b-7, solde, entrée 11 ; remplace une fenêtre fixe de 240 octets et
/// l'arrêt au premier guillemet).
fn fonction_suivante(reste: &str) -> usize {
    reste
        .match_indices("fn ")
        .map(|(i, _)| i)
        .find(|&i| {
            !reste[..i]
                .chars()
                .last()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
        })
        .unwrap_or(reste.len())
}

/// Les sites qui **affectent** `rf_reference` ou `amount_due` de la table
/// `vat_returns` : `(fichier relatif, fonction englobante)`.
fn ecrivains(fichiers: &[(PathBuf, String)]) -> Vec<(String, String)> {
    let mot = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    // Le mot `col` (ni précédé ni suivi d'un caractère de mot) figure dans `clause`.
    let nomme = |clause: &str, col: &str| {
        clause.match_indices(col).any(|(i, _)| {
            !mot(clause[..i].chars().last()) && !mot(clause[i + col.len()..].chars().next())
        })
    };
    let affecte = |clause: &str| nomme(clause, "rf_reference") || nomme(clause, "amount_due");
    let mut sites = Vec::new();
    for (chemin, texte) in fichiers {
        let bas = normaliser(texte);
        // `(position du statement, clause qui nomme les colonnes écrites)`.
        let mut trouves: Vec<(usize, String)> = Vec::new();
        // Revue de code P2, L8 : « chercher LARGE » — `INSERT` toutes formes
        // (`IGNORE`, `LOW_PRIORITY`, `HIGH_PRIORITY`), `REPLACE`, et la clause
        // `ON DUPLICATE KEY UPDATE` d'un `INSERT`.
        for amorce in [
            "insert into vat_returns",
            "insert ignore into vat_returns",
            "insert low_priority into vat_returns",
            "insert high_priority into vat_returns",
            "replace into vat_returns",
            "replace low_priority into vat_returns",
        ] {
            let mut depuis = 0;
            while let Some(k) = bas[depuis..].find(amorce) {
                let debut = depuis + k;
                depuis = debut + amorce.len();
                // La table exacte : `vat_returns` suivie d'un blanc ou de `(`.
                if !bas[depuis..].starts_with([' ', '(', '\n', '\\']) {
                    continue;
                }
                let reste = &bas[depuis..];
                let fin = ["where", "values", "select"]
                    .iter()
                    .filter_map(|m| reste.find(m))
                    .min()
                    .unwrap_or(reste.len());
                let mut clause = reste[..fin].to_string();
                // Story tva4b-7 (solde, entrée 11) : la clause `ON DUPLICATE KEY
                // UPDATE` peut s'écrire dans un littéral suivant (`qb.push(…)`) ;
                // elle se cherche donc jusqu'à la fonction suivante, non jusqu'au
                // premier guillemet.
                let statement = &reste[..fonction_suivante(reste)];
                if let Some(d) = statement.find("on duplicate key update") {
                    clause.push(' ');
                    clause.push_str(&statement[d..]);
                }
                trouves.push((debut, clause));
            }
        }
        // `UPDATE` toutes formes : `IGNORE`, `LOW_PRIORITY`, alias, `JOIN` — la
        // table peut figurer avant ou après le `JOIN` ; la clause est celle du
        // `SET`, jusqu'au `WHERE`.
        let mut depuis = 0;
        while let Some(k) = bas[depuis..].find("update ") {
            let debut = depuis + k;
            depuis = debut + "update ".len();
            if mot(bas[..debut].chars().last()) {
                continue;
            }
            let reste = &bas[depuis..];
            // Revue de code P3, M2 : ni la cible ni la clause ne s'arrêtent au
            // premier `"` — un `QueryBuilder` ou un `concat!` écrit le statement
            // sur plusieurs littéraux (`"UPDATE vat_returns "` puis `"SET …"`).
            // Les cibles se cherchent avant ` set `, jusqu'à la fonction
            // suivante (Story tva4b-7, solde, entrée 11 : une fenêtre fixe de
            // 240 octets laissait échapper un `UPDATE … JOIN` long) ; un faux
            // positif rougit l'inventaire, un faux négatif le laisserait muet.
            let borne = fonction_suivante(reste);
            // Le mot `set`, ni précédé ni suivi d'un caractère de mot (il peut
            // ouvrir un littéral : `"SET amount_due = ?"`).
            let Some(set) = reste[..borne]
                .match_indices("set")
                .map(|(i, _)| i)
                .find(|&i| !mot(reste[..i].chars().last()) && !mot(reste[i + 3..].chars().next()))
            else {
                continue;
            };
            // Les cibles s'arrêtent avant `borne`, donc avant la fonction
            // suivante : la garde `cibles.contains("fn ")` d'avant le solde n'y
            // pouvait plus rien, sauf écarter à tort un mot finissant en `fn`
            // (revue de code P1, L6) — retirée.
            let cibles = &reste[..set];
            if !cibles
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|m| m == "vat_returns")
            {
                continue;
            }
            let apres = &reste[set..];
            let fin = apres.find("where").unwrap_or(apres.len());
            trouves.push((debut, apres[..fin].to_string()));
        }
        for (debut, clause) in trouves {
            if affecte(&clause) {
                let fonction = bas[..debut]
                    .rfind("fn ")
                    .map(|f| {
                        bas[f + 3..]
                            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                            .next()
                            .unwrap()
                            .to_string()
                    })
                    .unwrap_or_default();
                let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
                let relatif = chemin
                    .strip_prefix(crates)
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                sites.push((relatif, fonction));
            }
        }
    }
    sites.sort();
    sites.dedup();
    sites
}

/// Angle mort assumé (conception § 11, risque 5) : la restauration
/// (`TABLES_TO_TRUNCATE`, import d'installation) réécrit toutes les colonnes
/// par un `INSERT` générique qui ne nomme aucune colonne : elle n'est pas
/// relevée ici.
#[test]
fn t10_inventaire_clos_des_ecrivains_du_paiement() {
    let sites = ecrivains(&sources_de_production());
    assert_eq!(
        sites,
        vec![(
            "kesh-db/src/repositories/vat_returns.rs".to_string(),
            "set_payment_in_tx".to_string()
        )],
        "seule set_payment_in_tx écrit rf_reference et amount_due (l'INSERT du brouillon ne les nomme pas)"
    );
}

#[test]
fn t10_sonde_negative() {
    let factice = (
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/factice.rs"),
        "fn ecrivain_pirate() { sqlx::query(\"UPDATE vat_returns SET amount_due = ? \\\n WHERE id = ?\") }\n\
         fn lecteur() { sqlx::query(\"SELECT amount_due FROM vat_returns\") }\n\
         fn autre_table() { sqlx::query(\"UPDATE invoices SET amount_due = ? WHERE id = ?\") }\n\
         fn alias() { sqlx::query(\"UPDATE vat_returns SET status = ? WHERE amount_due IS NULL\") }"
            .to_string(),
    );
    assert_eq!(
        ecrivains(&[factice]),
        vec![(
            "kesh-db/src/factice.rs".to_string(),
            "ecrivain_pirate".to_string()
        )]
    );
}

/// Revue de code P1, L6 : les blancs et les accents graves ne cachent pas un
/// écrivain (saut de ligne, deux espaces, tabulation, continuation de chaîne).
#[test]
fn t10_sonde_negative_blancs_et_accents_graves() {
    let factice = (
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/factice.rs"),
        "fn saut() { sqlx::query(\"UPDATE\n    vat_returns SET rf_reference = ? WHERE id = ?\") }\n\
         fn deux_espaces() { sqlx::query(\"UPDATE  vat_returns  SET  amount_due = ?\") }\n\
         fn accents() { sqlx::query(\"UPDATE `vat_returns` SET `amount_due` = ?\") }\n\
         fn tabulation() { sqlx::query(\"INSERT\tINTO vat_returns (rf_reference) VALUES (?)\") }\n\
         fn continuation() { sqlx::query(\"UPDATE \\\n vat_returns SET rf_reference = NULL\") }\n\
         fn autre_table() { sqlx::query(\"UPDATE\n  vat_returns_documents SET amount_due = ?\") }"
            .to_string(),
    );
    let fonctions: Vec<String> = ecrivains(&[factice]).into_iter().map(|(_, f)| f).collect();
    assert_eq!(
        fonctions,
        vec![
            "accents",
            "continuation",
            "deux_espaces",
            "saut",
            "tabulation"
        ]
    );
}

/// Revue de code P2, L8 : une sonde par forme — `INSERT IGNORE`, `REPLACE`,
/// `UPDATE IGNORE`, `UPDATE LOW_PRIORITY`, `UPDATE … JOIN` (la table avant ou
/// après le `JOIN`, colonne qualifiée par l'alias), `ON DUPLICATE KEY UPDATE`.
#[test]
fn t10_sonde_negative_formes_larges() {
    let factice = (
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/factice.rs"),
        "fn insert_ignore() { sqlx::query(\"INSERT IGNORE INTO vat_returns (id, rf_reference) VALUES (?, ?)\") }\n\
         fn replace() { sqlx::query(\"REPLACE INTO vat_returns (id, amount_due) VALUES (?, ?)\") }\n\
         fn update_ignore() { sqlx::query(\"UPDATE IGNORE vat_returns SET amount_due = ?\") }\n\
         fn update_basse_priorite() { sqlx::query(\"UPDATE LOW_PRIORITY vat_returns SET rf_reference = ?\") }\n\
         fn update_join_avant() { sqlx::query(\"UPDATE vat_returns r JOIN vat_return_documents d ON d.vat_return_id = r.id SET r.amount_due = ?\") }\n\
         fn update_join_apres() { sqlx::query(\"UPDATE vat_return_documents d JOIN vat_returns r ON d.vat_return_id = r.id SET r.rf_reference = ?\") }\n\
         fn doublon() { sqlx::query(\"INSERT INTO vat_returns (id) VALUES (?) ON DUPLICATE KEY UPDATE amount_due = VALUES(id)\") }\n\
         fn join_sans_colonne() { sqlx::query(\"UPDATE vat_returns r JOIN x ON x.id = r.id SET r.status = ? WHERE r.amount_due IS NULL\") }\n\
         fn autre_table() { sqlx::query(\"UPDATE IGNORE vat_returns_documents d JOIN y ON y.id = d.id SET d.amount_due = ?\") }\n\
         fn insert_sans_rien() { sqlx::query(\"INSERT IGNORE INTO vat_returns (id, status) VALUES (?, ?)\") }\n\
         fn constructeur() { let mut qb = QueryBuilder::new(\"UPDATE vat_returns SET \"); qb.push(\"amount_due = ?\"); qb.push(\" WHERE id = ?\"); }\n\
         fn deux_litteraux() { let mut qb = QueryBuilder::new(\"UPDATE vat_returns \"); qb.push(\"SET rf_reference = ?\"); }\n\
         fn litteraux_sans_colonne() { let mut qb = QueryBuilder::new(\"UPDATE vat_returns \"); qb.push(\"SET status = ?\"); qb.push(\" WHERE id = ?\"); }\n\
         fn litteraux_autre_table() { let mut qb = QueryBuilder::new(\"UPDATE invoices \"); qb.push(\"SET amount_due = ?\"); }"
            .to_string(),
    );
    let fonctions: Vec<String> = ecrivains(&[factice]).into_iter().map(|(_, f)| f).collect();
    assert_eq!(
        fonctions,
        vec![
            "constructeur",
            "deux_litteraux",
            "doublon",
            "insert_ignore",
            "replace",
            "update_basse_priorite",
            "update_ignore",
            "update_join_apres",
            "update_join_avant",
        ]
    );
}

/// Story tva4b-7 (solde, entrée 11 du relevé de la dette ; revue de code P4 de tva4b-3, L1 et
/// L3) — deux formes que le détecteur laissait passer : un `UPDATE … JOIN` dont le `SET` tombe
/// au-delà d'une fenêtre fixe (la cible se cherche jusqu'à la fonction suivante), et un
/// `INSERT` dont la clause `ON DUPLICATE KEY UPDATE` est écrite dans un littéral distinct (la
/// clause se suit au-delà du premier guillemet, sans franchir la fonction suivante).
#[test]
fn t10_sonde_negative_statements_longs_et_litteraux_suivants() {
    let jointure = (0..12)
        .map(|k| format!("AND d.colonne_de_jointure_{k} = r.colonne_de_jointure_{k} "))
        .collect::<String>();
    let factice = (
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/factice.rs"),
        format!(
            "fn jointure_longue() {{ sqlx::query(\"UPDATE vat_returns r JOIN vat_return_documents d ON d.vat_return_id = r.id {jointure}SET r.amount_due = ? WHERE r.id = ?\") }}\n\
             fn jointure_longue_sans_colonne() {{ sqlx::query(\"UPDATE vat_returns r JOIN vat_return_documents d ON d.vat_return_id = r.id {jointure}SET r.status = ? WHERE r.id = ?\") }}\n\
             fn doublon_litteral_suivant() {{ let mut qb = QueryBuilder::new(\"INSERT INTO vat_returns (id, status) VALUES (?, ?) \"); qb.push(\"ON DUPLICATE KEY UPDATE rf_reference = VALUES(rf_reference)\"); }}\n\
             fn doublon_litteral_sans_colonne() {{ let mut qb = QueryBuilder::new(\"INSERT INTO vat_returns (id, status) VALUES (?, ?) \"); qb.push(\"ON DUPLICATE KEY UPDATE status = VALUES(status)\"); }}\n\
             fn insert_seul() {{ sqlx::query(\"INSERT INTO vat_returns (id, status) VALUES (?, ?)\") }}\n\
             fn autre_insert() {{ sqlx::query(\"INSERT INTO invoices (id) VALUES (?) ON DUPLICATE KEY UPDATE amount_due = ?\") }}"
        ),
    );
    let fonctions: Vec<String> = ecrivains(&[factice]).into_iter().map(|(_, f)| f).collect();
    assert_eq!(
        fonctions,
        vec!["doublon_litteral_suivant", "jointure_longue"],
        "le SET lointain et la clause d'un littéral suivant sont relevés, sans franchir la fonction suivante"
    );
}

#[test]
fn t10_set_payment_ne_nomme_aucune_colonne_figee() {
    let texte = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/repositories/vat_returns.rs"),
    )
    .unwrap();
    let debut = texte
        .find("pub async fn set_payment_in_tx")
        .expect("set_payment_in_tx");
    let fin = texte[debut..].find("relire_pour_maj").unwrap() + debut;
    let corps = &texte[debut..fin];
    let set = &corps[corps.find("SET").unwrap()..corps.find("WHERE").unwrap()];
    for figee in [
        "figures",
        "status",
        "kind",
        "revision",
        "filed_",
        "xml_sha256",
        "supersedes_id",
        "reopen",
        "period",
        "settlement_entry_id",
        "payment_entry_id",
    ] {
        assert!(
            !set.contains(figee),
            "set_payment_in_tx écrit {figee} : {set}"
        );
    }
}
