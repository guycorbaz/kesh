//! Story 86-1a (AC-11 à AC-13) — dépôts des activités TVA et des taux nets :
//! garde des clés vers `vat_activities`, CRUD et verrou optimiste, société
//! étrangère, lecture des taux d'une année, écriture et suppression qui rendent
//! le taux, suppression d'une activité qui emporte ses taux ; code d'activité
//! d'un code TVA écrit et relu par le dépôt des codes.

use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use kesh_db::entities::{VatActivityFields, VatCodeFields, VatNetRateFields};
use kesh_db::errors::DbError;
use kesh_db::repositories::vat_activities::{
    self as va, CLES_QUI_NE_SONT_PAS_DES_EMPLOIS, EMPLOIS,
};
use kesh_db::repositories::{bank_accounts, vat_codes, vat_net_rates as vn};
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

fn activite(numero: &str) -> VatActivityFields {
    VatActivityFields {
        activity_number: numero.into(),
        label: format!("Activité {numero}"),
        active: true,
    }
}

fn taux(method: VatMethod, rate: rust_decimal::Decimal) -> VatNetRateFields {
    VatNetRateFields {
        method,
        rate,
        own_rate: true,
        granted_on: None,
        afc_reference: None,
    }
}

/// AC-12 — toute clé étrangère vers `vat_activities` est triée : emploi, ou clé
/// qui n'en est pas un ; et chaque entrée des deux listes existe au schéma.
#[sqlx::test(migrations = "./test-schema")]
async fn toute_cle_vers_vat_activities_est_triee(pool: MySqlPool) {
    let cles: Vec<(String, String)> = sqlx::query_as(
        "SELECT TABLE_NAME, COLUMN_NAME FROM information_schema.KEY_COLUMN_USAGE \
         WHERE TABLE_SCHEMA = DATABASE() AND REFERENCED_TABLE_NAME = 'vat_activities' \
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
            "{t}.{c} référence vat_activities sans figurer à EMPLOIS ni à \
             CLES_QUI_NE_SONT_PAS_DES_EMPLOIS (repositories/vat_activities.rs)"
        );
    }
    for (t, c) in EMPLOIS.iter().chain(CLES_QUI_NE_SONT_PAS_DES_EMPLOIS) {
        assert!(
            cles.iter().any(|(tt, cc)| tt == t && cc == c),
            "{t}.{c} inscrit mais absent du schéma"
        );
    }
}

/// AC-12 — création, lecture, unicité à l'octet, modification avec verrou
/// optimiste, société étrangère, liste actives / toutes triée à l'octet.
#[sqlx::test(migrations = "./test-schema")]
async fn activites_crud_verrou_et_societe(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut tx, a)
        .await
        .unwrap();
    let x = va::create_in_tx(&mut tx, a, &activite("T0005"))
        .await
        .unwrap();
    let y = va::create_in_tx(&mut tx, a, &activite("12345"))
        .await
        .unwrap();
    assert_eq!((x.version, x.active, x.company_id), (0, true, a));
    assert!(
        va::number_exists_in_tx(&mut tx, a, "12345", None)
            .await
            .unwrap()
    );
    assert!(
        !va::number_exists_in_tx(&mut tx, a, "12345", Some(y.id))
            .await
            .unwrap()
    );
    assert!(
        !va::number_exists_in_tx(&mut tx, b, "12345", None)
            .await
            .unwrap()
    );
    assert!(
        !va::number_exists_in_tx(&mut tx, a, "t0005", None)
            .await
            .unwrap()
    );
    assert!(matches!(
        va::create_in_tx(&mut tx, a, &activite("12345")).await,
        Err(DbError::UniqueConstraintViolation(_))
    ));

    let mut f = activite("12345");
    f.label = "Conseil".into();
    f.active = false;
    let y2 = va::update_in_tx(&mut tx, a, y.id, &f, 0).await.unwrap();
    assert_eq!(
        (y2.version, y2.label.as_str(), y2.active),
        (1, "Conseil", false)
    );
    assert!(matches!(
        va::update_in_tx(&mut tx, a, y.id, &f, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        va::update_in_tx(&mut tx, b, y.id, &f, 1).await,
        Err(DbError::NotFound)
    ));
    assert!(
        va::find_by_id_for_company(&mut *tx, b, y.id)
            .await
            .unwrap()
            .is_none()
    );
    tx.commit().await.unwrap();

    let actives = va::list_by_company(&pool, a, false).await.unwrap();
    assert_eq!(
        actives
            .iter()
            .map(|x| x.activity_number.as_str())
            .collect::<Vec<_>>(),
        ["T0005"]
    );
    let toutes = va::list_by_company(&pool, a, true).await.unwrap();
    assert_eq!(
        toutes
            .iter()
            .map(|x| x.activity_number.as_str())
            .collect::<Vec<_>>(),
        ["12345", "T0005"],
        "tri à l'octet : les chiffres avant T"
    );
    assert!(
        va::list_by_company(&pool, b, true)
            .await
            .unwrap()
            .is_empty()
    );
}

/// AC-13 — taux : création sans version, remplacement avec version égale,
/// conflit sinon ; lecture d'une année et de toutes les activités d'une année ;
/// suppression qui rend le taux, `NotFound` sans taux ; société étrangère.
#[sqlx::test(migrations = "./test-schema")]
async fn taux_nets_ecriture_lecture_et_suppression(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut tx, a)
        .await
        .unwrap();
    let x = va::create_in_tx(&mut tx, a, &activite("11111"))
        .await
        .unwrap();
    let y = va::create_in_tx(&mut tx, a, &activite("22222"))
        .await
        .unwrap();

    let t1 = vn::upsert_in_tx(
        &mut tx,
        a,
        x.id,
        2025,
        &taux(VatMethod::NetTaxRate, dec!(6.2)),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        (t1.year, t1.rate, t1.method(), t1.version, t1.company_id),
        (2025, dec!(6.20), Some(VatMethod::NetTaxRate), 0, a)
    );
    // Création sur une année déjà posée, ou avec une version sans taux : conflit.
    assert!(matches!(
        vn::upsert_in_tx(
            &mut tx,
            a,
            x.id,
            2025,
            &taux(VatMethod::NetTaxRate, dec!(5)),
            None
        )
        .await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        vn::upsert_in_tx(
            &mut tx,
            a,
            x.id,
            2026,
            &taux(VatMethod::NetTaxRate, dec!(5)),
            Some(0)
        )
        .await,
        Err(DbError::OptimisticLockConflict)
    ));
    // Remplacement avec la version égale ; périmée ensuite.
    let mut f = taux(VatMethod::FlatRate, dec!(2.1));
    f.own_rate = false;
    f.afc_reference = Some("AFC-7".into());
    f.granted_on = chrono::NaiveDate::from_ymd_opt(2025, 2, 1);
    let t2 = vn::upsert_in_tx(&mut tx, a, x.id, 2025, &f, Some(0))
        .await
        .unwrap();
    assert_eq!(
        (
            t2.version,
            t2.rate,
            t2.method.as_str(),
            t2.own_rate,
            t2.afc_reference.as_deref()
        ),
        (1, dec!(2.10), "flat_rate", false, Some("AFC-7"))
    );
    assert!(matches!(
        vn::upsert_in_tx(&mut tx, a, x.id, 2025, &f, Some(0)).await,
        Err(DbError::OptimisticLockConflict)
    ));
    vn::upsert_in_tx(
        &mut tx,
        a,
        x.id,
        2024,
        &taux(VatMethod::NetTaxRate, dec!(6.1)),
        None,
    )
    .await
    .unwrap();
    vn::upsert_in_tx(
        &mut tx,
        a,
        y.id,
        2025,
        &taux(VatMethod::NetTaxRate, dec!(0.1)),
        None,
    )
    .await
    .unwrap();
    // Société étrangère : l'activité n'est pas la sienne.
    assert!(matches!(
        vn::upsert_in_tx(
            &mut tx,
            b,
            x.id,
            2027,
            &taux(VatMethod::NetTaxRate, dec!(1)),
            None
        )
        .await,
        Err(DbError::NotFound)
    ));
    assert!(matches!(
        vn::delete_in_tx(&mut tx, b, x.id, 2025, 1).await,
        Err(DbError::NotFound)
    ));
    tx.commit().await.unwrap();

    // Lectures.
    let liste = vn::list_for_activity(&pool, a, x.id).await.unwrap();
    assert_eq!(
        liste.iter().map(|t| t.year).collect::<Vec<_>>(),
        [2025, 2024]
    );
    assert!(
        vn::list_for_activity(&pool, b, x.id)
            .await
            .unwrap()
            .is_empty()
    );
    let annee = vn::list_for_company_year(&pool, a, 2025).await.unwrap();
    assert_eq!(
        annee
            .iter()
            .map(|t| (t.activity_id, t.rate))
            .collect::<Vec<_>>(),
        [(x.id, dec!(2.10)), (y.id, dec!(0.10))]
    );
    assert!(
        vn::list_for_company_year(&pool, b, 2025)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        vn::list_for_company_year(&pool, a, 2030)
            .await
            .unwrap()
            .is_empty()
    );
    // Revue P2 (L5) : tous les taux de la société en une requête, par activité puis
    // par année décroissante ; rien pour une autre société.
    let tous = vn::list_by_company(&pool, a).await.unwrap();
    assert_eq!(
        tous.iter()
            .map(|t| (t.activity_id, t.year))
            .collect::<Vec<_>>(),
        [(x.id, 2025), (x.id, 2024), (y.id, 2025)]
    );
    assert!(vn::list_by_company(&pool, b).await.unwrap().is_empty());
    // Story 86-4c (T5b, consigne de l'export global lu dans un instantané) : les
    // deux lectures de l'export se lisent aussi sur une connexion et dans une
    // transaction (exécuteur générique), avec le même résultat que sur le pool.
    let cles = |v: &[kesh_db::entities::VatNetRate]| {
        v.iter()
            .map(|t| (t.activity_id, t.year))
            .collect::<Vec<_>>()
    };
    let activites =
        |v: &[kesh_db::entities::VatActivity]| v.iter().map(|x| x.id).collect::<Vec<_>>();
    let sur_le_pool = activites(&va::list_by_company(&pool, a, true).await.unwrap());
    let mut conn = pool.acquire().await.unwrap();
    assert_eq!(
        cles(&vn::list_by_company(&mut *conn, a).await.unwrap()),
        cles(&tous)
    );
    assert_eq!(
        activites(&va::list_by_company(&mut *conn, a, true).await.unwrap()),
        sur_le_pool
    );
    drop(conn);
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        cles(&vn::list_by_company(&mut *tx, a).await.unwrap()),
        cles(&tous)
    );
    assert_eq!(
        activites(&va::list_by_company(&mut *tx, a, true).await.unwrap()),
        sur_le_pool
    );
    tx.rollback().await.unwrap();
    let un = vn::find_for_activity_year(&pool, a, x.id, 2024)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(un.rate, dec!(6.10));
    assert!(
        vn::find_for_activity_year(&pool, a, x.id, 2030)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        vn::find_for_activity_year(&pool, b, x.id, 2024)
            .await
            .unwrap()
            .is_none(),
        "le filtre de société"
    );

    // Suppression : version périmée, puis rend le taux, puis NotFound.
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut tx, a)
        .await
        .unwrap();
    assert!(matches!(
        vn::delete_in_tx(&mut tx, a, x.id, 2025, 0).await,
        Err(DbError::OptimisticLockConflict)
    ));
    let sup = vn::delete_in_tx(&mut tx, a, x.id, 2025, 1).await.unwrap();
    assert_eq!((sup.year, sup.rate), (2025, dec!(2.10)));
    assert!(matches!(
        vn::delete_in_tx(&mut tx, a, x.id, 2025, 1).await,
        Err(DbError::NotFound)
    ));
    tx.commit().await.unwrap();
}

/// AC-12 — la suppression d'une activité emporte ses taux et les rend ; une
/// activité employée par un code TVA ne se supprime pas (clé `RESTRICT`), et ses
/// emplois se comptent.
#[sqlx::test(migrations = "./test-schema")]
async fn suppression_d_une_activite_et_emplois(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut tx, a)
        .await
        .unwrap();
    let x = va::create_in_tx(&mut tx, a, &activite("11111"))
        .await
        .unwrap();
    for (an, r) in [(2024, dec!(6.1)), (2025, dec!(6.2))] {
        vn::upsert_in_tx(&mut tx, a, x.id, an, &taux(VatMethod::NetTaxRate, r), None)
            .await
            .unwrap();
    }
    assert!(matches!(
        va::delete_in_tx(&mut tx, a, x.id, 7).await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        va::delete_in_tx(&mut tx, b, x.id, 0).await,
        Err(DbError::NotFound)
    ));
    assert!(
        va::references_of_in_tx(&mut tx, a, x.id)
            .await
            .unwrap()
            .is_empty()
    );
    let (sup, taux_sup) = va::delete_in_tx(&mut tx, a, x.id, 0).await.unwrap();
    assert_eq!(sup.id, x.id);
    assert_eq!(
        taux_sup.iter().map(|t| t.year).collect::<Vec<_>>(),
        [2025, 2024]
    );
    assert!(
        vn::list_for_activity(&mut *tx, a, x.id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        va::find_by_id_for_company(&mut *tx, a, x.id)
            .await
            .unwrap()
            .is_none()
    );

    // Activité employée par un code TVA (code d'activité écrit par le dépôt des codes).
    let z = va::create_in_tx(&mut tx, a, &activite("33333"))
        .await
        .unwrap();
    let code = vat_codes::create_in_tx(
        &mut tx,
        a,
        &VatCodeFields {
            code: "TD1".into(),
            label: "Vente TDFN".into(),
            kind: VatCodeKind::Sale,
            form_box: None,
            rate_category: Some("normal".into()),
            methods: MethodSet {
                effective: false,
                net_tax_rate: true,
                flat_rate: false,
            },
            deductible_pct: dec!(100),
            active: true,
            reverse_charge: false,
            activity_id: Some(z.id),
        },
    )
    .await
    .unwrap();
    assert_eq!(
        code.activity_id,
        Some(z.id),
        "create_in_tx écrit l'activité"
    );
    assert_eq!(
        va::references_of_in_tx(&mut tx, a, z.id).await.unwrap(),
        vec![("vat_codes.activity_id".to_string(), 1)]
    );
    // Revue P2 (L3) : le compte se limite à la société. Un code d'une autre société
    // qui désignerait l'activité (la clé étrangère ne porte pas la société) n'est
    // compté que pour sa société.
    sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
            activity_id) VALUES (?, 'TDB', 'Vente B', 'sale', 'normal', TRUE, ?)",
    )
    .bind(b)
    .bind(z.id)
    .execute(&mut *tx)
    .await
    .unwrap();
    assert_eq!(
        va::references_of_in_tx(&mut tx, a, z.id).await.unwrap(),
        vec![("vat_codes.activity_id".to_string(), 1)],
        "le code de la société B n'est pas compté pour A"
    );
    assert_eq!(
        va::references_of_in_tx(&mut tx, b, z.id).await.unwrap(),
        vec![("vat_codes.activity_id".to_string(), 1)]
    );
    assert!(matches!(
        va::delete_in_tx(&mut tx, a, z.id, 0).await,
        Err(DbError::ForeignKeyViolation(_))
    ));
    tx.rollback().await.unwrap();
}

/// AC-11 — `update_in_tx` des codes écrit et efface le code d'activité.
#[sqlx::test(migrations = "./test-schema")]
async fn le_depot_des_codes_ecrit_l_activite(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let mut tx = pool.begin().await.unwrap();
    bank_accounts::acquire_company_sentinel_lock(&mut tx, a)
        .await
        .unwrap();
    let z = va::create_in_tx(&mut tx, a, &activite("44444"))
        .await
        .unwrap();
    let mut f = VatCodeFields {
        code: "TD2".into(),
        label: "Vente".into(),
        kind: VatCodeKind::Sale,
        form_box: None,
        rate_category: Some("normal".into()),
        methods: MethodSet::EFFECTIVE,
        deductible_pct: dec!(100),
        active: true,
        reverse_charge: false,
        activity_id: None,
    };
    let c = vat_codes::create_in_tx(&mut tx, a, &f).await.unwrap();
    assert_eq!(c.activity_id, None);
    f.activity_id = Some(z.id);
    let c1 = vat_codes::update_in_tx(&mut tx, a, c.id, &f, 0)
        .await
        .unwrap();
    assert_eq!(c1.activity_id, Some(z.id));
    let relu = vat_codes::find_by_ids_for_company(&mut *tx, a, &[c.id])
        .await
        .unwrap();
    assert_eq!(
        relu[0].activity_id,
        Some(z.id),
        "VAT_CODE_COLS lit la colonne"
    );
    f.activity_id = None;
    let c2 = vat_codes::update_in_tx(&mut tx, a, c.id, &f, 1)
        .await
        .unwrap();
    assert_eq!(c2.activity_id, None);
    tx.commit().await.unwrap();
}
