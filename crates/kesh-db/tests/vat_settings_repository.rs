//! Story tva1-3 (AC-8, AC-9) — dépôt des réglages TVA : CRUD scopé par société,
//! verrou optimiste, chargeur, statut à une date, et garde du point d'accroche
//! des dépôts (`ACCROCHE-TVA-4`).

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{
    MotifNonAssujetti, ReglageAnnee, StatutTva, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::VatRegistrationFields;
use kesh_db::errors::DbError;
use kesh_db::repositories::vat_settings as vs;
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

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn champs(du: NaiveDate, au: Option<NaiveDate>) -> VatRegistrationFields {
    VatRegistrationFields {
        registered_from: du,
        registered_to: au,
        vat_number: "CHE109322551".into(),
    }
}

fn reglage(year: i32) -> ReglageAnnee {
    ReglageAnnee {
        year,
        method: VatMethod::Effective,
        periodicity: VatPeriodicity::Quarterly,
        consideration: VatConsideration::Agreed,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn crud_des_inscriptions_scope_et_verrou_optimiste(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    let r = vs::create_registration_in_tx(&mut tx, a, &champs(d(2026, 1, 1), None))
        .await
        .unwrap();
    assert_eq!(r.version, 0);
    assert_eq!(r.vat_number, "CHE109322551");
    // Une autre société ne la voit pas.
    assert!(
        vs::find_registration_for_company(&mut tx, b, r.id)
            .await
            .unwrap()
            .is_none()
    );
    let maj = vs::update_registration_in_tx(
        &mut tx,
        a,
        r.id,
        &champs(d(2026, 1, 1), Some(d(2026, 12, 31))),
        0,
    )
    .await
    .unwrap();
    assert_eq!(maj.version, 1);
    assert_eq!(maj.registered_to, Some(d(2026, 12, 31)));
    assert!(matches!(
        vs::update_registration_in_tx(&mut tx, a, r.id, &champs(d(2026, 1, 1), None), 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        vs::update_registration_in_tx(&mut tx, b, r.id, &champs(d(2026, 1, 1), None), 1).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vs::delete_registration_in_tx(&mut tx, a, r.id, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        vs::delete_registration_in_tx(&mut tx, b, r.id, 1).await,
        Err(DbError::NotFound)
    ));
    vs::delete_registration_in_tx(&mut tx, a, r.id, 1)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (regs, _) = vs::load_for_company(&pool, a).await.unwrap();
    assert!(regs.is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn crud_des_annees_scope_et_verrou_optimiste(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    let y = vs::create_year_in_tx(&mut tx, a, &reglage(2026))
        .await
        .unwrap();
    assert_eq!(y.reglage().unwrap(), reglage(2026));
    let autre = ReglageAnnee {
        method: VatMethod::NetTaxRate,
        periodicity: VatPeriodicity::HalfYearly,
        consideration: VatConsideration::Received,
        received_authorized_on: Some(d(2025, 11, 1)),
        afc_reference: Some("AFC-1".into()),
        prices_include_vat: true,
        round_payable_to_5ct: true,
        ..reglage(2026)
    };
    let maj = vs::update_year_in_tx(&mut tx, a, &autre, 0).await.unwrap();
    assert_eq!(maj.version, 1);
    assert_eq!(maj.reglage().unwrap(), autre);
    assert!(matches!(
        vs::update_year_in_tx(&mut tx, a, &autre, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        vs::update_year_in_tx(&mut tx, b, &autre, 1).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vs::delete_year_in_tx(&mut tx, b, 2026, 1).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vs::delete_year_in_tx(&mut tx, a, 2026, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    vs::delete_year_in_tx(&mut tx, a, 2026, 1).await.unwrap();
    tx.commit().await.unwrap();
    let (_, years) = vs::load_for_company(&pool, a).await.unwrap();
    assert!(years.is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn chargeur_trie_et_statut_a_la_date(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    vs::create_registration_in_tx(&mut tx, a, &champs(d(2027, 1, 1), None))
        .await
        .unwrap();
    vs::create_registration_in_tx(&mut tx, a, &champs(d(2025, 3, 1), Some(d(2026, 6, 30))))
        .await
        .unwrap();
    vs::create_year_in_tx(&mut tx, a, &reglage(2026))
        .await
        .unwrap();
    vs::create_year_in_tx(&mut tx, a, &reglage(2025))
        .await
        .unwrap();
    // L'autre société a tout, sans effet sur la première.
    vs::create_registration_in_tx(&mut tx, b, &champs(d(2000, 1, 1), None))
        .await
        .unwrap();
    vs::create_year_in_tx(&mut tx, b, &reglage(2026))
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let (regs, years) = vs::load_for_company(&pool, a).await.unwrap();
    assert_eq!(regs.len(), 2);
    assert_eq!(regs[0].registered_from, d(2025, 3, 1));
    assert_eq!(
        years.iter().map(|y| y.year).collect::<Vec<_>>(),
        [2025, 2026]
    );

    let hors = StatutTva::NonAssujetti {
        motif: MotifNonAssujetti::HorsInscription,
    };
    assert_eq!(vs::status_at(&pool, a, d(2025, 2, 28)).await.unwrap(), hors);
    assert!(matches!(
        vs::status_at(&pool, a, d(2025, 3, 1)).await.unwrap(),
        StatutTva::Assujetti { .. }
    ));
    assert!(matches!(
        vs::status_at(&pool, a, d(2026, 6, 30)).await.unwrap(),
        StatutTva::Assujetti { .. }
    ));
    assert_eq!(vs::status_at(&pool, a, d(2026, 7, 1)).await.unwrap(), hors);
    assert_eq!(
        vs::status_at(&pool, a, d(2027, 5, 1)).await.unwrap(),
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::AnneeNonReglee
        }
    );
    // Dans une transaction aussi (tva1-4).
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vs::status_at(&mut *tx, a, d(2026, 1, 1)).await.unwrap(),
        StatutTva::Assujetti { .. }
    ));
    assert!(!vs::year_has_filed_period(&mut *tx, a, 2026).await.unwrap());
    // Générique en exécuteur comme `status_at` (revue de code P1, L8) : un pool
    // aussi.
    assert!(!vs::year_has_filed_period(&pool, a, 2026).await.unwrap());
    drop(tx);

    // Story 85-6 (AC-11) — le numéro de l'inscription qui couvre la date, rendu
    // avec le statut par la même lecture, et seulement à une date assujettie.
    let (statut, numero) = vs::status_and_number_at(&pool, a, d(2025, 3, 1))
        .await
        .unwrap();
    assert!(matches!(statut, StatutTva::Assujetti { .. }));
    assert_eq!(numero.as_deref(), Some("CHE109322551"));
    for jour in [d(2025, 2, 28), d(2026, 7, 1), d(2027, 5, 1)] {
        let (statut, numero) = vs::status_and_number_at(&pool, a, jour).await.unwrap();
        assert_eq!(statut, vs::status_at(&pool, a, jour).await.unwrap());
        assert_eq!(numero, None, "{jour} : non assujetti, aucun numéro");
    }
}

/// Inscription d'une autre juridiction (fixture : aucune inscription étrangère ne
/// se crée par l'API) ; rend son id.
async fn inscription_etrangere(pool: &MySqlPool, c: i64, du: NaiveDate) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_registrations (company_id, jurisdiction, scheme, registered_from, \
         vat_number) VALUES (?, 'DE', 'oss_union', ?, 'DE123456789') RETURNING id",
    )
    .bind(c)
    .bind(du)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 81-1c (AC-5) — les lectures du réglage suisse ne voient que les
/// inscriptions `CH` / `domestic` : une inscription `DE` au guichet unique ne
/// rend pas la société assujettie en Suisse, ne se lit, ne se modifie ni ne se
/// supprime par le dépôt suisse ; l'export la lit (lecture non filtrée).
#[sqlx::test(migrations = "./test-schema")]
async fn une_inscription_etrangere_ne_touche_pas_le_reglage_suisse(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let de = inscription_etrangere(&pool, a, d(2026, 1, 1)).await;
    let mut tx = pool.begin().await.unwrap();
    vs::create_year_in_tx(&mut tx, a, &reglage(2026))
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // Seule inscription : étrangère → non assujettie en Suisse.
    assert!(matches!(
        vs::status_at(&pool, a, d(2026, 6, 1)).await.unwrap(),
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::HorsInscription
        }
    ));
    let (inscriptions, _) = vs::load_for_company(&pool, a).await.unwrap();
    assert!(inscriptions.is_empty());

    let mut tx = pool.begin().await.unwrap();
    assert!(
        vs::find_registration_for_company(&mut tx, a, de)
            .await
            .unwrap()
            .is_none()
    );
    assert!(matches!(
        vs::update_registration_in_tx(&mut tx, a, de, &champs(d(2026, 1, 1), None), 0).await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vs::delete_registration_in_tx(&mut tx, a, de, 0).await,
        Err(DbError::NotFound)
    ));
    // Une inscription CH chevauchante se crée : aucun refus de chevauchement en
    // base (la route n'en juge que les inscriptions suisses), écrite CH/domestic.
    let ch = vs::create_registration_in_tx(&mut tx, a, &champs(d(2026, 1, 1), None))
        .await
        .unwrap();
    assert_eq!(
        (ch.jurisdiction.as_str(), ch.scheme.as_str()),
        ("CH", "domestic")
    );
    tx.commit().await.unwrap();

    assert!(matches!(
        vs::status_at(&pool, a, d(2026, 6, 1)).await.unwrap(),
        StatutTva::Assujetti { .. }
    ));
    let (inscriptions, _) = vs::load_for_company(&pool, a).await.unwrap();
    assert_eq!(
        inscriptions.iter().map(|r| r.id).collect::<Vec<_>>(),
        [ch.id]
    );
    // L'inscription étrangère reste intacte, et l'export les lit toutes.
    let toutes = vs::list_all_registrations_by_company(&pool, a)
        .await
        .unwrap();
    assert_eq!(toutes.len(), 2);
    let e = toutes.iter().find(|r| r.id == de).unwrap();
    assert_eq!(
        (e.jurisdiction.as_str(), e.scheme.as_str(), e.version),
        ("DE", "oss_union", 0)
    );
}

/// AC-8 — garde du point d'accroche : tant que le marqueur `ACCROCHE-TVA-4` est
/// dans la source de `year_has_filed_period`, aucune table `vat_returns` ne doit
/// exister au schéma. La story qui la crée doit brancher la requête et retirer
/// le marqueur, sans quoi ce test rougit.
#[sqlx::test(migrations = "./test-schema")]
async fn l_accroche_des_depots_est_branchee_quand_vat_returns_existe(pool: MySqlPool) {
    const SOURCE: &str = include_str!("../src/repositories/vat_settings.rs");
    let marque = SOURCE.contains("ACCROCHE-TVA-4");
    let tables: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.TABLES \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'vat_returns'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        !(marque && tables > 0),
        "la table vat_returns existe : brancher year_has_filed_period sur les périodes \
         déposées et retirer le marqueur ACCROCHE-TVA-4"
    );
    // Témoin : la garde lit bien le schéma (une table connue y est).
    let temoin: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.TABLES \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'vat_years'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(temoin, 1);
}

/// Un utilisateur de la société ; rend son id.
async fn utilisateur(pool: &MySqlPool, c: i64) -> i64 {
    sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES (?, '$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams', 'Admin', TRUE, ?)",
    )
    .bind(format!("u{c}"))
    .bind(c)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Un décompte (SQL direct) de l'année `year`, période 1, au statut donné ;
/// `exec` : pool ou transaction.
async fn decompte<'e, E: sqlx::Executor<'e, Database = sqlx::MySql>>(
    exec: E,
    c: i64,
    u: i64,
    year: i32,
    status: &str,
) {
    let (filed_at, reopened) = match status {
        "draft" => ("NULL", "NULL, NULL, NULL"),
        "reopened" => (
            "'2026-04-10 10:00:00'",
            "'2026-05-01 10:00:00', ?, 'Erreur'",
        ),
        _ => ("'2026-04-10 10:00:00'", "NULL, NULL, NULL"),
    };
    let filed_by = if status == "draft" { "NULL" } else { "?" };
    let sql = format!(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, filed_at, \
         filed_by, reopened_at, reopened_by, reopen_reason, created_by) \
         VALUES (?, ?, 1, CONCAT(?, '-01-01'), CONCAT(?, '-03-31'), 'initial', 1, ?, 'effective', \
         'quarterly', 'agreed', '{{}}', FALSE, {filed_at}, {filed_by}, {reopened}, ?)"
    );
    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(c)
        .bind(year)
        .bind(year)
        .bind(year)
        .bind(status);
    if status != "draft" {
        q = q.bind(u);
    }
    if status == "reopened" {
        q = q.bind(u);
    }
    q.bind(u).execute(exec).await.unwrap();
}

/// Story 84-1 (AC-11) — le point d'accroche branché : une année est déposée dès
/// qu'une version y porte `filed_at` (déposée, rouverte ou remplacée) ; un
/// brouillon seul ne compte pas ; ni une autre année, ni une autre société.
#[sqlx::test(migrations = "./test-schema")]
async fn une_annee_est_deposee_des_qu_un_decompte_a_ete_depose(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let ua = utilisateur(&pool, a).await;
    let ub = utilisateur(&pool, b).await;
    decompte(&pool, a, ua, 2026, "draft").await;
    assert!(!vs::year_has_filed_period(&pool, a, 2026).await.unwrap());
    sqlx::query("DELETE FROM vat_returns")
        .execute(&pool)
        .await
        .unwrap();
    decompte(&pool, a, ua, 2026, "filed").await;
    assert!(vs::year_has_filed_period(&pool, a, 2026).await.unwrap());
    sqlx::query("DELETE FROM vat_returns")
        .execute(&pool)
        .await
        .unwrap();
    decompte(&pool, a, ua, 2026, "reopened").await;
    assert!(vs::year_has_filed_period(&pool, a, 2026).await.unwrap());
    let mut tx = pool.begin().await.unwrap();
    assert!(
        vs::year_has_filed_period_on(&mut tx, a, 2026)
            .await
            .unwrap()
    );
    tx.rollback().await.unwrap();
    // Autre année, autre société.
    assert!(!vs::year_has_filed_period(&pool, a, 2025).await.unwrap());
    decompte(&pool, b, ub, 2027, "filed").await;
    assert!(!vs::year_has_filed_period(&pool, b, 2026).await.unwrap());
    assert!(!vs::year_has_filed_period(&pool, a, 2027).await.unwrap());
}

/// Story 84-1 (AC-11) — la lecture est verrouillante : en transaction, elle
/// attend un dépôt concurrent non commité, puis rend `true`.
#[sqlx::test(migrations = "./test-schema")]
async fn la_lecture_attend_un_depot_concurrent(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let ua = utilisateur(&pool, a).await;
    decompte(&pool, a, ua, 2026, "draft").await;
    // A dépose le brouillon sans commiter.
    let mut depot = pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE vat_returns SET status = 'filed', filed_at = '2026-04-10 10:00:00', \
         filed_by = ? WHERE company_id = ?",
    )
    .bind(ua)
    .bind(a)
    .execute(&mut *depot)
    .await
    .unwrap();
    let lecteur = {
        let pool = pool.clone();
        tokio::spawn(async move {
            let mut tx = pool.begin().await.unwrap();
            let r = vs::year_has_filed_period_on(&mut tx, a, 2026)
                .await
                .unwrap();
            tx.rollback().await.unwrap();
            r
        })
    };
    assert!(
        kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["FROM vat_returns", "LOCK IN SHARE MODE"],
            || lecteur.is_finished()
        )
        .await,
        "la lecture n'a pas attendu le dépôt"
    );
    depot.commit().await.unwrap();
    assert!(lecteur.await.unwrap());
}
