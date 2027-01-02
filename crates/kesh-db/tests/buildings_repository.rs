//! Story 80-4a (#223) — le dépôt des immeubles et de leurs objets : unicité par
//! la contrainte, appartenance d'un objet par son immeuble, archivage,
//! effacement et sa course avec l'ajout d'un objet (AC-7 à AC-11).

use kesh_core::buildings::{BuildingFields, BuildingUnitFields};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::building::{BuildingUnitWithBuilding, BuildingWithCount};
use kesh_db::errors::{BuildingRefusal, DbError};
use kesh_db::repositories::buildings;
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

struct Monte {
    company_id: i64,
    acteur: Acteur,
}

async fn monter(pool: &MySqlPool) -> Monte {
    let s = seed_accounting_company(pool).await.unwrap();
    Monte {
        company_id: s.company_id,
        acteur: Acteur::utilisateur(s.admin_user_id),
    }
}

/// Une seconde société (l'acteur reste celui de la première : seul le filtre de
/// société est en jeu).
async fn autre_societe(pool: &MySqlPool) -> i64 {
    sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue Autre 1, 1000 Lausanne', 'Pme', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

fn immeuble(nom: &str) -> BuildingFields {
    BuildingFields::new(nom, None).unwrap()
}

fn objet(libelle: &str) -> BuildingUnitFields {
    BuildingUnitFields::new(libelle, None, None, None, None).unwrap()
}

async fn creer(pool: &MySqlPool, m: &Monte, nom: &str) -> Result<BuildingWithCount, DbError> {
    buildings::create(pool, m.acteur, m.company_id, &immeuble(nom)).await
}

async fn ajouter(
    pool: &MySqlPool,
    m: &Monte,
    immeuble: i64,
    libelle: &str,
) -> Result<BuildingUnitWithBuilding, DbError> {
    buildings::create_unit(pool, m.acteur, m.company_id, immeuble, &objet(libelle)).await
}

async fn audits(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE entity_type LIKE 'building%'")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[track_caller]
fn refuse<T: std::fmt::Debug>(r: Result<T, DbError>, attendu: BuildingRefusal) {
    match r {
        Err(DbError::Building(refus)) => assert_eq!(refus, attendu),
        autre => panic!("{attendu:?} attendu, reçu {autre:?}"),
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn creation_et_lecture(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lac = buildings::create(
        &pool,
        m.acteur,
        m.company_id,
        &BuildingFields::new("Lac 4", Some("Rue du Lac 4")).unwrap(),
    )
    .await
    .unwrap();
    assert_eq!((lac.unit_count, lac.building.version), (0, 1));
    let champs = BuildingUnitFields::new(
        "B 1er étage",
        Some("commercial"),
        Some("deux places de parc"),
        Some(dec!(85.500)),
        Some(dec!(213.75)),
    )
    .unwrap();
    let b = buildings::create_unit(&pool, m.acteur, m.company_id, lac.building.id, &champs)
        .await
        .unwrap();
    let a = ajouter(&pool, &m, lac.building.id, "A rez").await.unwrap();
    assert_eq!(a.unit.unit_usage, "dwelling");
    assert_eq!((a.unit.floor_area, a.unit.volume), (None, None));

    let (lu, objets) = buildings::find(&pool, m.company_id, lac.building.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(lu.unit_count, 2);
    assert_eq!(lu.building.address.as_deref(), Some("Rue du Lac 4"));
    assert_eq!(objets, [a.clone(), b.clone()], "triés par libellé");
    assert_eq!(b.unit.unit_usage, "commercial");
    assert_eq!(b.unit.floor_area.unwrap().to_string(), "85.50");
    assert_eq!(b.building_name, "Lac 4");

    // Listes : archivés cachés, disponibilité = objet et immeuble actifs.
    let gare = creer(&pool, &m, "Gare 1").await.unwrap();
    let g = ajouter(&pool, &m, gare.building.id, "Cave").await.unwrap();
    buildings::set_unit_active(&pool, m.acteur, m.company_id, a.unit.id, 1, false)
        .await
        .unwrap();
    let noms = |v: Vec<BuildingWithCount>| -> Vec<String> {
        v.into_iter().map(|b| b.building.name).collect()
    };
    let ids = |v: Vec<BuildingUnitWithBuilding>| -> Vec<i64> {
        v.into_iter().map(|u| u.unit.id).collect()
    };
    let tous = |dispo| buildings::list_units(&pool, m.company_id, dispo);
    assert_eq!(
        ids(tous(false).await.unwrap()),
        [g.unit.id, a.unit.id, b.unit.id]
    );
    assert_eq!(ids(tous(true).await.unwrap()), [g.unit.id, b.unit.id]);

    let archive = buildings::set_active(&pool, m.acteur, m.company_id, gare.building.id, 1, false)
        .await
        .unwrap();
    assert!(!archive.building.active);
    assert_eq!(
        ids(tous(true).await.unwrap()),
        [b.unit.id],
        "immeuble archivé"
    );
    let toujours = tous(false).await.unwrap();
    assert!(toujours[0].unit.active, "l'archivage ne touche pas l'objet");
    let liste = |tout| buildings::list(&pool, m.company_id, tout);
    assert_eq!(noms(liste(false).await.unwrap()), ["Lac 4"]);
    assert_eq!(noms(liste(true).await.unwrap()), ["Gare 1", "Lac 4"]);
}

/// AC-7 — la contrainte décide, sans distinguer ni casse ni accents, à la
/// création comme à la modification (mutation M1).
#[sqlx::test(migrations = "./test-schema")]
async fn deux_immeubles_de_meme_nom_refuses(pool: MySqlPool) {
    let m = monter(&pool).await;
    creer(&pool, &m, "Résidence du Lac").await.unwrap();
    for nom in ["Résidence du Lac", "residence DU lac"] {
        refuse(creer(&pool, &m, nom).await, BuildingRefusal::NameTaken);
    }
    let autre = creer(&pool, &m, "Gare").await.unwrap().building;
    refuse(
        buildings::update(
            &pool,
            m.acteur,
            m.company_id,
            autre.id,
            1,
            &immeuble("Résidence du lac"),
        )
        .await,
        BuildingRefusal::NameTaken,
    );
    // Changer la casse de son propre nom n'est pas un doublon.
    let renomme = buildings::update(
        &pool,
        m.acteur,
        m.company_id,
        autre.id,
        1,
        &immeuble("GARE"),
    )
    .await
    .unwrap();
    assert_eq!(renomme.building.name, "GARE");
}

#[sqlx::test(migrations = "./test-schema")]
async fn meme_nom_dans_deux_societes_accepte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let autre = autre_societe(&pool).await;
    creer(&pool, &m, "Lac 4").await.unwrap();
    buildings::create(&pool, m.acteur, autre, &immeuble("Lac 4"))
        .await
        .expect("un nom n'est pris que dans sa société");
}

#[sqlx::test(migrations = "./test-schema")]
async fn meme_libelle_dans_deux_immeubles_accepte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let b = creer(&pool, &m, "Gare 1").await.unwrap().building.id;
    ajouter(&pool, &m, a, "Rez").await.unwrap();
    ajouter(&pool, &m, b, "Rez").await.expect("autre immeuble");
    refuse(
        ajouter(&pool, &m, a, "REZ").await,
        BuildingRefusal::LabelTaken,
    );
    let etage = ajouter(&pool, &m, a, "Étage").await.unwrap().unit.id;
    refuse(
        buildings::update_unit(&pool, m.acteur, m.company_id, etage, 1, &objet("rez")).await,
        BuildingRefusal::LabelTaken,
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn nom_d_un_archive_reste_pris(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let rez = ajouter(&pool, &m, a, "Rez").await.unwrap().unit.id;
    buildings::set_unit_active(&pool, m.acteur, m.company_id, rez, 1, false)
        .await
        .unwrap();
    refuse(
        ajouter(&pool, &m, a, "Rez").await,
        BuildingRefusal::LabelTaken,
    );
    buildings::set_active(&pool, m.acteur, m.company_id, a, 1, false)
        .await
        .unwrap();
    refuse(creer(&pool, &m, "Lac 4").await, BuildingRefusal::NameTaken);
}

/// AC-11 — un immeuble qui a un objet, même archivé, ne s'efface pas (mutation
/// M3) ; sans objet, il s'efface, archivé ou non, avec son audit.
#[sqlx::test(migrations = "./test-schema")]
async fn immeuble_avec_objet_ne_s_efface_pas(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let rez = ajouter(&pool, &m, id, "Rez").await.unwrap().unit.id;
    buildings::set_unit_active(&pool, m.acteur, m.company_id, rez, 1, false)
        .await
        .unwrap();
    let effacer = |v| buildings::delete(&pool, m.acteur, m.company_id, id, v);
    refuse(effacer(1).await, BuildingRefusal::InUse { unit_count: 1 });

    let effacer_objet = |v| buildings::delete_unit(&pool, m.acteur, m.company_id, rez, v);
    assert!(matches!(
        effacer_objet(1).await,
        Err(DbError::OptimisticLockConflict)
    ));
    effacer_objet(2).await.unwrap();
    assert!(matches!(effacer_objet(2).await, Err(DbError::NotFound)));

    assert!(matches!(
        effacer(9).await,
        Err(DbError::OptimisticLockConflict)
    ));
    effacer(1).await.unwrap();
    assert!(
        buildings::find(&pool, m.company_id, id)
            .await
            .unwrap()
            .is_none()
    );
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE entity_type LIKE 'building%' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        actions,
        [
            "building.created",
            "building_unit.created",
            "building_unit.archived",
            "building_unit.deleted",
            "building.deleted"
        ]
    );
}

/// AC-8 — un objet est à la société de son immeuble : lu ou écrit depuis une
/// autre, il est introuvable (mutation M2).
#[sqlx::test(migrations = "./test-schema")]
async fn objet_d_une_autre_societe_introuvable(pool: MySqlPool) {
    let m = monter(&pool).await;
    let autre = autre_societe(&pool).await;
    let a = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let rez = ajouter(&pool, &m, a, "Rez").await.unwrap().unit.id;

    macro_rules! introuvable {
        ($e:expr) => {
            assert!(matches!($e.await, Err(DbError::NotFound)), stringify!($e));
        };
    }
    introuvable!(buildings::update_unit(
        &pool,
        m.acteur,
        autre,
        rez,
        1,
        &objet("X")
    ));
    introuvable!(buildings::set_unit_active(
        &pool, m.acteur, autre, rez, 1, false
    ));
    introuvable!(buildings::delete_unit(&pool, m.acteur, autre, rez, 1));
    introuvable!(buildings::create_unit(
        &pool,
        m.acteur,
        autre,
        a,
        &objet("X")
    ));
    introuvable!(buildings::update(
        &pool,
        m.acteur,
        autre,
        a,
        1,
        &immeuble("X")
    ));
    introuvable!(buildings::set_active(&pool, m.acteur, autre, a, 1, false));
    introuvable!(buildings::delete(&pool, m.acteur, autre, a, 1));
    assert!(buildings::find(&pool, autre, a).await.unwrap().is_none());
    assert!(
        buildings::list(&pool, autre, true)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        buildings::list_units(&pool, autre, false)
            .await
            .unwrap()
            .is_empty()
    );
    let (_, objets) = buildings::find(&pool, m.company_id, a)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (objets[0].unit.label.as_str(), objets[0].unit.version),
        ("Rez", 1)
    );
}

/// AC-10 — un immeuble archivé fige ses objets : ni ajout, ni modification, ni
/// réactivation (mutation M6, un geste après l'autre) ; l'archivage et
/// l'effacement d'un objet restent possibles.
#[sqlx::test(migrations = "./test-schema")]
async fn objet_dans_un_immeuble_archive_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let actif = ajouter(&pool, &m, a, "Actif").await.unwrap().unit.id;
    let archive = ajouter(&pool, &m, a, "Archivé").await.unwrap().unit.id;
    let activer =
        |id, v, etat| buildings::set_unit_active(&pool, m.acteur, m.company_id, id, v, etat);
    activer(archive, 1, false).await.unwrap();
    buildings::set_active(&pool, m.acteur, m.company_id, a, 1, false)
        .await
        .unwrap();

    refuse(
        ajouter(&pool, &m, a, "Neuf").await,
        BuildingRefusal::BuildingArchived,
    );
    refuse(
        buildings::update_unit(&pool, m.acteur, m.company_id, actif, 1, &objet("Neuf")).await,
        BuildingRefusal::BuildingArchived,
    );
    refuse(
        activer(archive, 2, true).await,
        BuildingRefusal::BuildingArchived,
    );
    refuse(
        buildings::update(&pool, m.acteur, m.company_id, a, 2, &immeuble("Neuf")).await,
        BuildingRefusal::BuildingArchived,
    );

    activer(actif, 1, false)
        .await
        .expect("archiver reste admis");
    buildings::delete_unit(&pool, m.acteur, m.company_id, actif, 2)
        .await
        .expect("effacer reste admis");
}

/// AC-9 — un corps identique n'écrit ni version ni audit ; une version périmée
/// est refusée même à corps identique.
#[sqlx::test(migrations = "./test-schema")]
async fn put_sans_changement_n_ecrit_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let mut champs = objet("Rez");
    champs.floor_area = Some(dec!(85.5));
    let rez = buildings::create_unit(&pool, m.acteur, m.company_id, a, &champs)
        .await
        .unwrap()
        .unit
        .id;
    let avant = audits(&pool).await;
    champs.floor_area = Some(dec!(85.500));
    let modifier = |v, f: BuildingFields| {
        let pool = &pool;
        async move { buildings::update(pool, m.acteur, m.company_id, a, v, &f).await }
    };
    let modifier_objet = |v, f: BuildingUnitFields| {
        let pool = &pool;
        async move { buildings::update_unit(pool, m.acteur, m.company_id, rez, v, &f).await }
    };
    assert_eq!(
        modifier(1, immeuble("Lac 4"))
            .await
            .unwrap()
            .building
            .version,
        1
    );
    assert_eq!(
        modifier_objet(1, champs.clone())
            .await
            .unwrap()
            .unit
            .version,
        1
    );
    assert_eq!(audits(&pool).await, avant);
    assert!(matches!(
        modifier(0, immeuble("Lac 4")).await,
        Err(DbError::OptimisticLockConflict)
    ));
    assert!(matches!(
        modifier_objet(0, champs.clone()).await,
        Err(DbError::OptimisticLockConflict)
    ));
    champs.floor_area = None;
    assert_eq!(modifier_objet(1, champs).await.unwrap().unit.version, 2);
    assert_eq!(audits(&pool).await, avant + 1);
}

/// AC-2 — les bornes tiennent aussi en base, usage comparé en binaire.
#[sqlx::test(migrations = "./test-schema")]
async fn check_de_la_base_refuse_une_surface_nulle(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    for (valeurs, contrainte) in [
        ("'A', 'dwelling', 0, NULL", "chk_building_units_floor_area"),
        ("'A', 'dwelling', NULL, 0", "chk_building_units_volume"),
        ("'A', 'Dwelling', NULL, NULL", "chk_building_units_usage"),
        (
            "'  ', 'dwelling', NULL, NULL",
            "chk_building_units_label_not_empty",
        ),
    ] {
        let e = sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO building_units (building_id, label, unit_usage, floor_area, volume) \
             VALUES ({a}, {valeurs})"
        )))
        .execute(&pool)
        .await
        .unwrap_err()
        .to_string();
        assert!(e.contains(contrainte), "{contrainte} attendue : {e}");
    }
    let e = sqlx::query("INSERT INTO buildings (company_id, name) VALUES (?, ' ')")
        .bind(m.company_id)
        .execute(&pool)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("chk_buildings_name_not_empty"), "{e}");
}

/// AC-11 — la création d'un objet attend l'effacement de l'immeuble qu'une autre
/// transaction n'a pas encore validé, puis rend `NotFound` (mutation M8 : une
/// lecture simple n'attend pas, et finit sur la clé étrangère).
#[sqlx::test(migrations = "./test-schema")]
async fn creer_un_objet_attend_l_effacement_de_l_immeuble(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = creer(&pool, &m, "Lac 4").await.unwrap().building.id;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM buildings WHERE id = ? FOR UPDATE")
        .bind(id)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    sqlx::query("DELETE FROM buildings WHERE id = ?")
        .bind(id)
        .execute(&mut *a)
        .await
        .unwrap();

    let (pool2, acteur, company_id) = (pool.clone(), m.acteur, m.company_id);
    let tache = tokio::spawn(async move {
        buildings::create_unit(&pool2, acteur, company_id, id, &objet("Rez")).await
    });
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert!(
        !tache.is_finished(),
        "l'ajout doit attendre le verrou de l'immeuble"
    );
    a.commit().await.unwrap();
    let e = tache.await.unwrap().unwrap_err();
    assert!(matches!(e, DbError::NotFound), "{e:?}");
}
