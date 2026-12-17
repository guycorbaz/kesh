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
