//! Story tva1-1a (AC-5, AC-7, AC-8) — dépôt des codes TVA : garde de
//! l'inventaire des emplois, CRUD et verrou optimiste, installation idempotente
//! du jeu suisse et des taux 2018-2023.

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::{JEU_SUISSE, MethodSet, VatCodeKind, VatMethod};
use kesh_db::entities::VatCodeFields;
use kesh_db::errors::DbError;
use kesh_db::repositories::vat_codes::{
    self as vc, CLES_QUI_NE_SONT_PAS_DES_EMPLOIS, EMPLOIS, RateSkipReason,
};
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

async fn societe(pool: &MySqlPool, nom: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES (?, 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .bind(nom)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Les quatre taux de 2024 du seed, comme `seed_default_swiss_rates_in_tx`.
async fn taux_2024(pool: &MySqlPool, company_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_rates::seed_default_swiss_rates_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

fn champs(code: &str) -> VatCodeFields {
    VatCodeFields {
        code: code.into(),
        label: "Libellé".into(),
        kind: VatCodeKind::Sale,
        form_box: None,
        rate_category: Some("normal".into()),
        methods: MethodSet::EFFECTIVE,
        deductible_pct: dec!(100),
        active: true,
        reverse_charge: false,
        activity_id: None,
    }
}

async fn compter(pool: &MySqlPool, table: &str, company_id: i64) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM {table} WHERE company_id = ?"
    )))
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// AC-5 — toute clé étrangère vers `vat_codes` est triée : emploi, ou clé qui
/// n'en est pas un. Une colonne codée neuve (tva1-4, TVA-5) fait rougir ce test
/// tant qu'elle n'est pas inscrite.
#[sqlx::test(migrations = "./test-schema")]
async fn toute_cle_vers_vat_codes_est_triee(pool: MySqlPool) {
    let cles: Vec<(String, String)> = sqlx::query_as(
        "SELECT TABLE_NAME, COLUMN_NAME FROM information_schema.KEY_COLUMN_USAGE \
         WHERE TABLE_SCHEMA = DATABASE() AND REFERENCED_TABLE_NAME = 'vat_codes' \
         ORDER BY TABLE_NAME, COLUMN_NAME",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(
        !cles.is_empty(),
        "aucune clé lue : la requête ne mesure rien"
    );
    for (t, c) in &cles {
        let trie = EMPLOIS
            .iter()
            .chain(CLES_QUI_NE_SONT_PAS_DES_EMPLOIS)
            .any(|(tt, cc)| tt == t && cc == c);
        assert!(
            trie,
            "{t}.{c} référence vat_codes sans figurer à EMPLOIS ni à \
             CLES_QUI_NE_SONT_PAS_DES_EMPLOIS (repositories/vat_codes.rs)"
        );
    }
    // Et chaque entrée des deux listes existe au schéma.
    for (t, c) in EMPLOIS.iter().chain(CLES_QUI_NE_SONT_PAS_DES_EMPLOIS) {
        assert!(
            cles.iter().any(|(tt, cc)| tt == t && cc == c),
            "{t}.{c} inscrit mais absent du schéma"
        );
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn crud_verrou_optimiste_et_societe(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    let x = vc::create_in_tx(&mut tx, a, &champs("X")).await.unwrap();
    assert_eq!((x.version, x.kind.as_str()), (0, "sale"));
    assert!(vc::code_exists_in_tx(&mut tx, a, "x ", None).await.unwrap());
    assert!(
        !vc::code_exists_in_tx(&mut tx, a, "x", Some(x.id))
            .await
            .unwrap()
    );
    assert!(!vc::code_exists_in_tx(&mut tx, b, "X", None).await.unwrap());

    let mut f = champs("X2");
    f.label = "Autre".into();
    let x2 = vc::update_in_tx(&mut tx, a, x.id, &f, 0).await.unwrap();
    assert_eq!(
        (x2.code.as_str(), x2.label.as_str(), x2.version),
        ("X2", "Autre", 1)
    );
    assert!(matches!(
        vc::update_in_tx(&mut tx, a, x.id, &f, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    // Autre société : introuvable.
    assert!(matches!(
        vc::update_in_tx(&mut tx, b, x.id, &f, 1).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vc::delete_in_tx(&mut tx, b, x.id, 1).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vc::delete_in_tx(&mut tx, a, x.id, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    vc::delete_in_tx(&mut tx, a, x.id, 1).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(compter(&pool, "vat_codes", a).await, 0);
}

#[sqlx::test(migrations = "./test-schema")]
async fn equivalences_et_emplois(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let mut tx = pool.begin().await.unwrap();
    let src = vc::create_in_tx(&mut tx, a, &champs("SRC")).await.unwrap();
    let mut fc = champs("CIBLE");
    fc.methods = MethodSet::ALL;
    let cible = vc::create_in_tx(&mut tx, a, &fc).await.unwrap();
    assert!(
        vc::references_of_in_tx(&mut tx, cible.id)
            .await
            .unwrap()
            .is_empty()
    );

    vc::replace_equivalences_in_tx(
        &mut tx,
        src.id,
        &[
            (VatMethod::NetTaxRate, cible.id),
            (VatMethod::FlatRate, cible.id),
        ],
    )
    .await
    .unwrap();
    let eqs = vc::equivalences_of_in_tx(&mut tx, src.id).await.unwrap();
    assert_eq!(eqs.len(), 2);
    assert_eq!(eqs[0].method(), Some(VatMethod::NetTaxRate));
    assert_eq!(
        vc::references_of_in_tx(&mut tx, cible.id).await.unwrap(),
        vec![("vat_code_equivalences.equivalent_code_id".to_string(), 2)]
    );
    // La source n'est pas employée.
    assert!(
        vc::references_of_in_tx(&mut tx, src.id)
            .await
            .unwrap()
            .is_empty()
    );
    // Remplacement : une seule.
    vc::replace_equivalences_in_tx(&mut tx, src.id, &[(VatMethod::FlatRate, cible.id)])
        .await
        .unwrap();
    assert_eq!(
        vc::equivalences_of_in_tx(&mut tx, src.id)
            .await
            .unwrap()
            .len(),
        1
    );
    tx.commit().await.unwrap();

    let emplois = vc::in_use_ids(&pool, a).await.unwrap();
    assert_eq!(emplois.into_iter().collect::<Vec<_>>(), vec![cible.id]);
    assert_eq!(
        vc::list_equivalences_by_company(&pool, a)
            .await
            .unwrap()
            .len(),
        1
    );
    // Une société sans codes ne voit rien.
    let b = societe(&pool, "B").await;
    assert!(
        vc::list_equivalences_by_company(&pool, b)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(vc::in_use_ids(&pool, b).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn liste_actifs_ou_tous(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let mut tx = pool.begin().await.unwrap();
    vc::create_in_tx(&mut tx, a, &champs("A1")).await.unwrap();
    let mut f = champs("A2");
    f.active = false;
    vc::create_in_tx(&mut tx, a, &f).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(vc::list_by_company(&pool, a, false).await.unwrap().len(), 1);
    assert_eq!(vc::list_by_company(&pool, a, true).await.unwrap().len(), 2);
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// AC-8 — base vide, puis second appel.
#[sqlx::test(migrations = "./test-schema")]
async fn installation_puis_second_appel(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    taux_2024(&pool, a).await;
    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    // Story 81-1c (AC-11) : société neuve → toutes installées, aucune ignorée
    // (trente depuis la Story 85-7a, C-0-17 ; trente et un depuis la Story 85-6b1)
    // ; aucun code retiré (AC-14).
    assert_eq!(r.codes_installed.len(), 31);
    assert!(r.codes_skipped.is_empty());
    assert!(r.codes_retired.is_empty());
    assert_eq!(r.to_json(true)["codesRetired"], serde_json::json!([]));
    let cats: Vec<_> = r
        .rates_installed
        .iter()
        .map(|t| t.category.as_str())
        .collect();
    assert_eq!(cats, ["normal", "special", "reduced", "exempt"]);
    assert!(
        r.rates_installed
            .iter()
            .all(|t| t.valid_from == d(2018, 1, 1))
    );
    assert!(r.rates_skipped.is_empty());
    assert!(r.installed_anything());
    assert_eq!(compter(&pool, "vat_codes", a).await, 31);
    assert_eq!(compter(&pool, "vat_rates", a).await, 8);
    let rows: Vec<(
        String,
        rust_decimal::Decimal,
        NaiveDate,
        Option<NaiveDate>,
        String,
    )> = sqlx::query_as(
        "SELECT category, rate, valid_from, valid_to, label FROM vat_rates \
             WHERE company_id = ? AND valid_from = '2018-01-01' ORDER BY id",
    )
    .bind(a)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        rows.iter().map(|r| (r.0.as_str(), r.1)).collect::<Vec<_>>(),
        [
            ("normal", dec!(7.70)),
            ("special", dec!(3.70)),
            ("reduced", dec!(2.50)),
            ("exempt", dec!(0.00))
        ]
    );
    assert!(rows.iter().all(|r| r.3 == Some(d(2024, 1, 1))));
    assert_eq!(rows[0].4, "product-vat-normal-2018");
    assert_eq!(rows[3].4, "product-vat-exempt");
    // Les codes portent leur clé de libellé et leurs méthodes.
    let codes = vc::list_by_company(&pool, a, true).await.unwrap();
    for c in JEU_SUISSE {
        let l = codes.iter().find(|x| x.code == c.code).unwrap();
        assert_eq!(l.label, c.label_key);
        assert_eq!(l.methods(), c.methods);
        assert_eq!(l.kind(), Some(c.kind));
        assert_eq!(l.form_box_u16(), c.form_box);
        // Story 81-1c : codes et taux installés en `CH`.
        assert_eq!(l.jurisdiction, "CH");
    }
    let juridictions: Vec<String> =
        sqlx::query_scalar("SELECT DISTINCT jurisdiction FROM vat_rates WHERE company_id = ?")
            .bind(a)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(juridictions, ["CH"]);

    // Second appel : rien d'installé, tout ignoré, taux en `exists`.
    let mut tx = pool.begin().await.unwrap();
    let r2 = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert!(r2.codes_installed.is_empty() && r2.rates_installed.is_empty());
    assert_eq!(r2.codes_skipped.len(), 31);
    assert!(r2.codes_retired.is_empty());
    assert_eq!(r2.rates_skipped.len(), 4);
    assert!(
        r2.rates_skipped
            .iter()
            .all(|(_, why)| *why == RateSkipReason::Exists)
    );
    assert!(!r2.installed_anything());
    assert_eq!(compter(&pool, "vat_codes", a).await, 31);
    assert_eq!(compter(&pool, "vat_rates", a).await, 8);
    // Compte rendu en JSON, sans identifiant.
    let j = r2.to_json(true);
    assert_eq!(j["ratesSkipped"][0]["reason"], "exists");
    assert_eq!(j["ratesSkipped"][0]["validFrom"], "2018-01-01");
    assert!(j.get("companyId").is_none());
    assert!(r2.to_json(false).get("codes_skipped").is_some());
}

/// AC-8 — un `TVA` modifié par l'utilisateur reste tel quel (`id`, `version`,
/// libellé) ; un `tva` écrit en minuscules compte comme `TVA` présent, sans
/// erreur (Story 81-1c, AC-11 : les autres s'installent, vingt-huit depuis la
/// Story 83-4a).
#[sqlx::test(migrations = "./test-schema")]
async fn codes_preexistants_ne_sont_pas_touches(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    let mut f = champs("TVA");
    f.label = "Mon TVA".into();
    f.rate_category = Some("reduced".into());
    let present = vc::create_in_tx(&mut tx, a, &f).await.unwrap();
    tx.commit().await.unwrap();
    // `tva` en minuscules, posé par SQL.
    sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'tva', 'Libellé', 'sale', 'normal', TRUE)",
    )
    .bind(b)
    .execute(&pool)
    .await
    .unwrap();

    for (societe_id, attendu_code) in [(a, "TVA"), (b, "tva")] {
        let mut tx = pool.begin().await.unwrap();
        let r = vc::install_swiss_set_in_tx(&mut tx, societe_id)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(r.codes_skipped, vec!["TVA".to_string()]);
        assert_eq!(r.codes_installed.len(), 30);
        let codes = vc::list_by_company(&pool, societe_id, true).await.unwrap();
        assert_eq!(codes.len(), 31);
        let tva: Vec<_> = codes
            .iter()
            .filter(|c| c.code.eq_ignore_ascii_case("tva"))
            .collect();
        assert_eq!(tva.len(), 1);
        assert_eq!(tva[0].code, attendu_code);
    }
    let codes = vc::list_by_company(&pool, a, true).await.unwrap();
    let tva = codes.iter().find(|c| c.code == "TVA").unwrap();
    assert_eq!(
        (
            tva.id,
            tva.version,
            tva.label.as_str(),
            tva.rate_category.as_deref()
        ),
        (present.id, present.version, "Mon TVA", Some("reduced"))
    );
}

/// Story 81-1c (AC-11) — une base qui porte l'ancien jeu de 81-1a (posé par SQL)
/// reçoit les codes du jeu (trente et un depuis la Story 85-6b1) **à côté** des
/// anciens, intacts : rien n'est
/// renommé, fusionné ni supprimé (C-0-11).
#[sqlx::test(migrations = "./test-schema")]
async fn l_ancien_jeu_reste_intact_a_cote_du_jeu_definitif(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    taux_2024(&pool, a).await;
    for (code, kind, form_box, cat) in [
        ("VN", "sale", None, Some("normal")),
        ("220", "sale", Some(220), None),
        ("400N", "purchase", Some(400), Some("normal")),
        ("383", "acquisition", Some(383), Some("normal")),
    ] {
        sqlx::query(
            "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
             valid_effective) VALUES (?, ?, 'Ancien', ?, ?, ?, TRUE)",
        )
        .bind(a)
        .bind(code)
        .bind(kind)
        .bind(form_box)
        .bind(cat)
        .execute(&pool)
        .await
        .unwrap();
    }
    let avant = vc::list_by_company(&pool, a, true).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(r.codes_installed.len(), 31);
    assert!(r.codes_skipped.is_empty());
    // Les anciens codes de 81-1a ne sont pas ceux de `CODES_RETIRES_DU_JEU`.
    assert!(r.codes_retired.is_empty());
    let apres = vc::list_by_company(&pool, a, true).await.unwrap();
    // Quatre anciens et les trente et un du jeu (Story 85-6b1).
    assert_eq!(apres.len(), 35);
    for ancien in &avant {
        let l = apres.iter().find(|c| c.id == ancien.id).unwrap();
        assert_eq!(
            (&l.code, &l.label, l.version, l.form_box),
            (&ancien.code, &ancien.label, ancien.version, ancien.form_box)
        );
    }
}

/// AC-7, AC-8 — un taux `normal` personnalisé actif qui chevauche 2020 : le taux
/// 2018 n'est pas inséré, signalé `overlap`, aucun chevauchement créé.
#[sqlx::test(migrations = "./test-schema")]
async fn taux_qui_chevauche_est_signale(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'normal', 'Normal maison', 7.60, '2020-01-01', '2021-01-01')",
    )
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        r.rates_skipped
            .iter()
            .map(|(t, why)| (t.category.as_str(), *why))
            .collect::<Vec<_>>(),
        [("normal", RateSkipReason::Overlap)]
    );
    assert_eq!(r.rates_installed.len(), 3);
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vat_rates WHERE company_id = ? AND category = 'normal'",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
}

/// Story 83-4a — pose un code par SQL (la règle de l'API n'admet plus une
/// acquisition sans chiffre) ; rend son identifiant.
async fn code_sql(
    pool: &MySqlPool,
    company_id: i64,
    code: &str,
    kind: &str,
    form_box: Option<i16>,
    categorie: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, 'Libellé', ?, ?, ?, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .bind(kind)
    .bind(form_box)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// (actif, chiffre, version) d'un code.
async fn etat(pool: &MySqlPool, id: i64) -> (bool, Option<i16>, i32) {
    sqlx::query_as("SELECT active, form_box, version FROM vat_codes WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 83-4a (AC-14) — une société qui porte `APSETR` dans la forme de 81-1c
/// (acquisition sans chiffre), employé par une ligne : l'installation pose
/// `APSETRM`, pose sur `APSETR` le chiffre de déduction de son remplaçant (400),
/// le désactive et incrémente sa version ; la ligne reste intacte. Une seconde
/// installation n'installe ni ne retire rien.
#[sqlx::test(migrations = "./test-schema")]
async fn l_installation_retire_les_anciens_codes_d_acquisition(pool: MySqlPool) {
    let s = kesh_db::test_fixtures::seed_accounting_company(&pool)
        .await
        .unwrap();
    let a = s.company_id;
    let ancien = code_sql(&pool, a, "APSETR", "acquisition", None, Some("normal")).await;
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2024-05-02', 'OD', 'Licence') RETURNING id",
    )
    .bind(a)
    .bind(s.fiscal_year_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let ligne: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) VALUES (?, ?, 1, 100, 0, ?, 'base', 1) RETURNING id",
    )
    .bind(e)
    .bind(s.accounts["4000"])
    .bind(ancien)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (_, _, version_avant) = etat(&pool, ancien).await;

    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(r.codes_retired, vec!["APSETR".to_string()]);
    assert!(r.codes_installed.contains(&"APSETRM".to_string()));
    assert!(r.installed_anything());
    assert_eq!(
        r.to_json(false)["codes_retired"],
        serde_json::json!(["APSETR"])
    );
    assert_eq!(
        r.to_json(true)["codesRetired"],
        serde_json::json!(["APSETR"])
    );
    assert_eq!(
        etat(&pool, ancien).await,
        (false, Some(400), version_avant + 1)
    );
    let porte: Option<i64> =
        sqlx::query_scalar("SELECT vat_code_id FROM journal_entry_lines WHERE id = ?")
            .bind(ligne)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(porte, Some(ancien));

    let mut tx = pool.begin().await.unwrap();
    let r2 = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert!(r2.codes_installed.is_empty() && r2.codes_retired.is_empty());
    assert!(!r2.installed_anything());
    assert_eq!(
        etat(&pool, ancien).await,
        (false, Some(400), version_avant + 1)
    );
}

/// Story 83-4a (AC-14) — un code de même nom d'une autre forme (créé par
/// l'utilisateur : acquisition à chiffre posé, ou autre genre) n'est pas touché.
#[sqlx::test(migrations = "./test-schema")]
async fn un_ancien_nom_d_une_autre_forme_reste_intact(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    taux_2024(&pool, a).await;
    let avec_chiffre = code_sql(&pool, a, "APSETR", "acquisition", Some(383), Some("normal")).await;
    let autre_genre = code_sql(&pool, a, "APSETRRED", "sale", None, Some("reduced")).await;
    let avant = (
        etat(&pool, avec_chiffre).await,
        etat(&pool, autre_genre).await,
    );
    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert!(r.codes_retired.is_empty());
    assert_eq!(r.codes_installed.len(), 31);
    assert_eq!(
        (
            etat(&pool, avec_chiffre).await,
            etat(&pool, autre_genre).await
        ),
        avant
    );
    assert!(avant.0.0 && avant.1.0, "les deux restent actifs");
}

/// Story 83-4a (AC-14, revue de code P1, L2) — le retrait est borné à la
/// société qui s'installe : le même ancien code d'une autre société reste actif,
/// chiffre et version intacts.
#[sqlx::test(migrations = "./test-schema")]
async fn le_retrait_ne_touche_pas_une_autre_societe(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    taux_2024(&pool, a).await;
    taux_2024(&pool, b).await;
    let chez_a = code_sql(&pool, a, "APSETR", "acquisition", None, Some("normal")).await;
    let chez_b = code_sql(&pool, b, "APSETR", "acquisition", None, Some("normal")).await;
    let avant_b = etat(&pool, chez_b).await;
    let (_, _, version_a) = etat(&pool, chez_a).await;

    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, a).await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(r.codes_retired, vec!["APSETR".to_string()]);
    assert_eq!(etat(&pool, chez_a).await, (false, Some(400), version_a + 1));
    assert_eq!(etat(&pool, chez_b).await, avant_b);
    assert!(
        avant_b.0 && avant_b.1.is_none(),
        "l'autre société : actif, sans chiffre"
    );
}

/// Story 86-1b (AC-7) — `add_equivalences_in_tx` ajoute des équivalences **sans**
/// réécrire le code ni effacer ses équivalences existantes, incrémente la
/// version **une fois par appel**, et ne touche pas un code d'une autre société.
#[sqlx::test(migrations = "./test-schema")]
async fn ajout_d_equivalences_sans_reecriture(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    let vente = vc::create_in_tx(&mut tx, a, &champs("VENTE"))
        .await
        .unwrap();
    let mut fc = champs("CIBLE");
    fc.methods = MethodSet::ALL;
    let cible = vc::create_in_tx(&mut tx, a, &fc).await.unwrap();
    let mut fx = champs("AUTRE");
    fx.methods = MethodSet::ALL;
    let autre = vc::create_in_tx(&mut tx, a, &fx).await.unwrap();
    vc::replace_equivalences_in_tx(&mut tx, vente.id, &[(VatMethod::FlatRate, autre.id)])
        .await
        .unwrap();

    let apres =
        vc::add_equivalences_in_tx(&mut tx, a, vente.id, &[(VatMethod::NetTaxRate, cible.id)])
            .await
            .unwrap();
    assert_eq!(apres.version, vente.version + 1, "une fois par appel");
    assert_eq!(apres.code, vente.code);
    assert_eq!(apres.label, vente.label);
    assert_eq!(apres.methods(), vente.methods());
    let eqs = vc::equivalences_of_in_tx(&mut tx, vente.id).await.unwrap();
    let couples: Vec<(Option<VatMethod>, i64)> = eqs
        .iter()
        .map(|e| (e.method(), e.equivalent_code_id))
        .collect();
    assert_eq!(couples.len(), 2, "{couples:?}");
    assert!(couples.contains(&(Some(VatMethod::FlatRate), autre.id)));
    assert!(couples.contains(&(Some(VatMethod::NetTaxRate), cible.id)));

    // Deux équivalences d'un coup : version + 1 seulement.
    let vente2 = vc::create_in_tx(&mut tx, a, &champs("VENTE2"))
        .await
        .unwrap();
    let apres2 = vc::add_equivalences_in_tx(
        &mut tx,
        a,
        vente2.id,
        &[
            (VatMethod::NetTaxRate, cible.id),
            (VatMethod::FlatRate, cible.id),
        ],
    )
    .await
    .unwrap();
    assert_eq!(apres2.version, vente2.version + 1);

    // Un code d'une autre société : `NotFound`, rien d'écrit.
    let r = vc::add_equivalences_in_tx(&mut tx, b, vente.id, &[(VatMethod::NetTaxRate, cible.id)])
        .await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
    assert_eq!(
        vc::equivalences_of_in_tx(&mut tx, vente.id)
            .await
            .unwrap()
            .len(),
        2
    );
    tx.commit().await.unwrap();
}

/// Story 86-1b (C-1b-2) — `vat_rates::categories_in_tx` : les catégories
/// distinctes des taux de la société pour une juridiction, taux échus et inactifs
/// compris ; une autre juridiction et une autre société sont exclues.
#[sqlx::test(migrations = "./test-schema")]
async fn categories_d_une_juridiction(pool: MySqlPool) {
    use kesh_core::accounting::juridiction::Juridiction;
    use kesh_db::repositories::vat_rates;
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    taux_2024(&pool, a).await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from, \
         valid_to, active) VALUES \
         (?, 'CH', 'ancienne', 'Échue', 3.00, '2010-01-01', '2011-01-01', FALSE), \
         (?, 'DE', 'standard', 'DE', 19.00, '2020-01-01', NULL, TRUE), \
         (?, 'CH', 'propre_b', 'B', 5.00, '2020-01-01', NULL, TRUE)",
    )
    .bind(a)
    .bind(a)
    .bind(b)
    .execute(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let mut ch = vat_rates::categories_in_tx(&mut tx, a, Juridiction::CH)
        .await
        .unwrap();
    ch.sort();
    let mut attendu: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT category FROM vat_rates WHERE company_id = ? AND jurisdiction = 'CH'",
    )
    .bind(a)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    attendu.sort();
    assert_eq!(ch, attendu);
    assert!(ch.contains(&"normal".to_string()));
    assert!(
        ch.contains(&"ancienne".to_string()),
        "échue et inactive comprise"
    );
    assert!(
        !ch.contains(&"standard".to_string()),
        "autre juridiction exclue"
    );
    assert!(
        !ch.contains(&"propre_b".to_string()),
        "autre société exclue"
    );
    let de = vat_rates::categories_in_tx(&mut tx, a, "DE".parse().unwrap())
        .await
        .unwrap();
    assert_eq!(de, ["standard"]);
    tx.commit().await.unwrap();
}

// ---------------------------------------------------------------------------
// Story 86-4c (AC-17, AC-18) — le code à option du jeu suisse
// ---------------------------------------------------------------------------

/// `(valid_effective, valid_net_tax_rate, valid_flat_rate, active, version)` du
/// code `OPTION` de la société.
async fn etat_option(pool: &MySqlPool, company_id: i64) -> (bool, bool, bool, bool, i32) {
    sqlx::query_as(
        "SELECT valid_effective, valid_net_tax_rate, valid_flat_rate, active, version \
         FROM vat_codes WHERE company_id = ? AND code = 'OPTION'",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn installer(pool: &MySqlPool, company_id: i64) -> vc::SwissSetReport {
    let mut tx = pool.begin().await.unwrap();
    let r = vc::install_swiss_set_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    r
}

/// Story 86-4c (test 10 (i), (iii), (iv) ; mutations M13, M15) — une
/// installation neuve pose `OPTION` en méthode effective seule ; un `OPTION`
/// remis dans la forme d'avant (trois méthodes) perd la TDFN et le taux
/// forfaitaire à la réinstallation, `version` + 1, `active` inchangé, et le
/// compte rendu le nomme ; une seconde réinstallation ne fait rien.
#[sqlx::test(migrations = "./test-schema")]
async fn la_reinstallation_restreint_le_code_a_option(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    // (iv) Installation neuve.
    let r = installer(&pool, a).await;
    assert!(r.codes_restricted.is_empty(), "{r:?}");
    let (eff, tdfn, forfait, active, _) = etat_option(&pool, a).await;
    assert_eq!((eff, tdfn, forfait, active), (true, false, false, true));

    // (i) La forme d'avant : les trois méthodes ; le code désactivé reste
    // désactivé (`active` n'est pas touché).
    sqlx::query(
        "UPDATE vat_codes SET valid_net_tax_rate = TRUE, valid_flat_rate = TRUE, \
         active = FALSE WHERE company_id = ? AND code = 'OPTION'",
    )
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    let (_, _, _, _, version_avant) = etat_option(&pool, a).await;
    let r = installer(&pool, a).await;
    assert_eq!(r.codes_restricted, vec!["OPTION".to_string()]);
    assert!(r.codes_installed.is_empty() && r.codes_retired.is_empty());
    assert!(
        r.installed_anything(),
        "M15 : la correction seule s'inscrit"
    );
    assert_eq!(
        r.to_json(false)["codes_restricted"],
        serde_json::json!(["OPTION"])
    );
    assert_eq!(
        r.to_json(true)["codesRestricted"],
        serde_json::json!(["OPTION"])
    );
    assert_eq!(
        etat_option(&pool, a).await,
        (true, false, false, false, version_avant + 1)
    );

    // (iii) Seconde réinstallation : rien.
    let r = installer(&pool, a).await;
    assert!(r.codes_restricted.is_empty(), "{r:?}");
    assert!(!r.installed_anything());
    assert_eq!(
        etat_option(&pool, a).await,
        (true, false, false, false, version_avant + 1)
    );
}

/// Story 86-4c (test 10 (ii), mutation M14) — un `OPTION` modifié par
/// l'utilisateur (catégorie changée, ou taux forfaitaire déjà retiré) n'est pas
/// touché.
#[sqlx::test(migrations = "./test-schema")]
async fn la_reinstallation_ne_touche_pas_un_code_a_option_modifie(pool: MySqlPool) {
    for (i, modification) in [
        "rate_category = 'reduced', valid_net_tax_rate = TRUE, valid_flat_rate = TRUE",
        "valid_net_tax_rate = TRUE, valid_flat_rate = FALSE",
        // Revue de code P2 (L-3) : méthode effective retirée par l'administrateur
        // (TDFN et forfait seuls) — la restreindre violerait la contrainte « au
        // moins une méthode » ; et TDFN retirée, forfait coché.
        "valid_effective = FALSE, valid_net_tax_rate = TRUE, valid_flat_rate = TRUE",
        "valid_net_tax_rate = FALSE, valid_flat_rate = TRUE",
    ]
    .iter()
    .enumerate()
    {
        let a = societe(&pool, &format!("Société {i}")).await;
        installer(&pool, a).await;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE vat_codes SET {modification} WHERE company_id = ? AND code = 'OPTION'"
        )))
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
        let avant = etat_option(&pool, a).await;
        let r = installer(&pool, a).await;
        assert!(r.codes_restricted.is_empty(), "{modification} : {r:?}");
        assert_eq!(etat_option(&pool, a).await, avant, "{modification}");
    }
}
