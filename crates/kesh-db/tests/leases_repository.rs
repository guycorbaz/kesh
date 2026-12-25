//! Story 80-1a (#223) — le dépôt de la fiche de bail : création, lecture,
//! remplacement de l'historique, no-op, archivage et réactivation, verrou
//! optimiste, scoping société, contrainte d'unicité des lignes, et le verrou
//! partagé des critères du compte du loyer (AC-8 ; mutations M9, M11, M21).

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::lease::{LeaseFields, NewLease, NewLeaseRent};
use kesh_db::errors::{DbError, LeaseAccountReason, LeaseRefusal, RevenueAccountRejection};
use kesh_db::repositories::leases::{self, LeaseListQuery};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

struct Monte {
    company_id: i64,
    acteur: Acteur,
    contact: i64,
    loyers: i64,
}

async fn compte(pool: &MySqlPool, company_id: i64, numero: &str) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, 'Revenue')",
    )
    .bind(company_id)
    .bind(numero)
    .bind(format!("Compte {numero}"))
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn monter(pool: &MySqlPool) -> Monte {
    let s = seed_accounting_company(pool).await.unwrap();
    let contact = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', 'Jean Exemple')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let loyers = compte(pool, s.company_id, "3400").await;
    Monte {
        company_id: s.company_id,
        acteur: Acteur::utilisateur(s.admin_user_id),
        contact,
        loyers,
    }
}

fn champs(m: &Monte) -> LeaseFields {
    LeaseFields {
        object_label: "Appartement 3 pièces".into(),
        object_address: None,
        start_date: d(2024, 4, 1),
        fixed_term: false,
        end_date: None,
        due_terms: None,
        notice_months: Some(3),
        termination_terms: None,
        reference_rate: None,
        cpi_at_signature: None,
        last_adjustment_date: None,
        deposit_held: false,
        deposit_amount: None,
        deposit_bank: None,
        deposit_date: None,
        remark: None,
        rent_account_id: m.loyers,
        vat_code_id: None,
        rents: vec![
            NewLeaseRent {
                valid_from: d(2025, 4, 1),
                rent_amount: dec!(1550.00),
            },
            NewLeaseRent {
                valid_from: d(2024, 4, 1),
                rent_amount: dec!(1500.00),
            },
        ],
    }
}

async fn creer(pool: &MySqlPool, m: &Monte) -> kesh_db::entities::lease::LeaseWithRents {
    leases::create(
        pool,
        m.acteur,
        NewLease {
            company_id: m.company_id,
            contact_id: m.contact,
            fields: champs(m),
        },
    )
    .await
    .expect("création")
}

async fn nombre_d_audits(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'lease' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "./test-schema")]
async fn creation_lecture_et_lignes_triees(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    assert_eq!(l.contact_name, "Jean Exemple");
    assert_eq!(l.lease.version, 1);
    let dates: Vec<_> = l.rents.iter().map(|r| r.valid_from).collect();
    assert_eq!(dates, [d(2024, 4, 1), d(2025, 4, 1)], "triées par date");
    let relue = leases::find_by_id(&pool, m.company_id, l.lease.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relue, l);
    assert_eq!(nombre_d_audits(&pool, l.lease.id).await, 1);
}

/// F4, M9 — le `PUT` remplace l'historique entier (une ligne retirée disparaît).
#[sqlx::test(migrations = "./test-schema")]
async fn update_remplace_l_historique(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let mut f = champs(&m);
    f.rents = vec![NewLeaseRent {
        valid_from: d(2024, 4, 1),
        rent_amount: dec!(1490.00),
    }];
    let apres = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, m.contact, f)
        .await
        .unwrap();
    assert_eq!(apres.lease.version, 2);
    assert_eq!(apres.rents.len(), 1, "l'ancienne ligne de 2025 a disparu");
    assert_eq!(apres.rents[0].rent_amount, dec!(1490.00));
    let en_base: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lease_rents WHERE lease_id = ?")
        .bind(l.lease.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_base, 1);
    assert_eq!(nombre_d_audits(&pool, l.lease.id).await, 2);
}

/// AC-8 — lignes permutées, rien d'autre : ni `version`, ni audit.
#[sqlx::test(migrations = "./test-schema")]
async fn update_sans_changement_est_un_no_op(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let mut f = champs(&m);
    f.rents.reverse();
    let apres = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, m.contact, f)
        .await
        .unwrap();
    assert_eq!(apres.lease.version, 1);
    assert_eq!(nombre_d_audits(&pool, l.lease.id).await, 1);
}

#[sqlx::test(migrations = "./test-schema")]
async fn archivage_reactivation_et_leurs_refus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let id = l.lease.id;
    let e = leases::reactivate(&pool, m.company_id, id, 1, m.acteur)
        .await
        .unwrap_err();
    assert!(
        matches!(e, DbError::Lease(LeaseRefusal::NotArchived)),
        "{e:?}"
    );
    let e = leases::archive(&pool, m.company_id, id, 9, m.acteur)
        .await
        .unwrap_err();
    assert!(matches!(e, DbError::OptimisticLockConflict), "{e:?}");
    let a = leases::archive(&pool, m.company_id, id, 1, m.acteur)
        .await
        .unwrap();
    assert!(!a.lease.active);
    assert_eq!(a.lease.version, 2);
    let e = leases::archive(&pool, m.company_id, id, 2, m.acteur)
        .await
        .unwrap_err();
    assert!(matches!(e, DbError::Lease(LeaseRefusal::Archived)), "{e:?}");
    let e = leases::update(&pool, m.company_id, id, 2, m.acteur, m.contact, champs(&m))
        .await
        .unwrap_err();
    assert!(matches!(e, DbError::Lease(LeaseRefusal::Archived)), "{e:?}");
    let r = leases::reactivate(&pool, m.company_id, id, 2, m.acteur)
        .await
        .unwrap();
    assert!(r.lease.active);
    let e = leases::update(&pool, m.company_id, id, 1, m.acteur, m.contact, champs(&m))
        .await
        .unwrap_err();
    assert!(matches!(e, DbError::OptimisticLockConflict), "{e:?}");
}

/// M11 — scoping : la fiche d'une autre société est introuvable.
#[sqlx::test(migrations = "./test-schema")]
async fn fiche_scopee_par_societe(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let autre: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    assert!(
        leases::find_by_id(&pool, autre, l.lease.id)
            .await
            .unwrap()
            .is_none()
    );
    let e = leases::update(&pool, autre, l.lease.id, 1, m.acteur, m.contact, champs(&m))
        .await
        .unwrap_err();
    assert!(matches!(e, DbError::NotFound), "{e:?}");
    let r = leases::list_by_company(
        &pool,
        autre,
        LeaseListQuery {
            limit: 100,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(r.total, 0);
}

/// AC-8 — deux lignes à la même date, passées au dépôt sans `kesh-core`, sont
/// refusées par la contrainte `uq_lease_rents_lease_date`, rien n'est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn ligne_en_double_vue_par_la_contrainte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut f = champs(&m);
    f.rents[0].valid_from = d(2024, 4, 1);
    let e = leases::create(
        &pool,
        m.acteur,
        NewLease {
            company_id: m.company_id,
            contact_id: m.contact,
            fields: f,
        },
    )
    .await
    .unwrap_err();
    assert!(
        matches!(e, DbError::Lease(LeaseRefusal::RentDateDuplicate)),
        "{e:?}"
    );
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leases")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "transaction annulée");
}

/// AC-8, M21 — le bail attend le verrou exclusif qu'une transaction A tient
/// sur son compte (archivage), puis est refusé après le commit de A : les
/// critères du compte se relisent `LOCK IN SHARE MODE`. Preuve d'attente : la
/// tâche du bail n'est pas finie avant le commit de A.
#[sqlx::test(migrations = "./test-schema")]
async fn criteres_du_compte_lus_sous_verrou(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE")
        .bind(m.loyers)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(m.loyers)
        .execute(&mut *a)
        .await
        .unwrap();

    let pool2 = pool.clone();
    let (company_id, contact, acteur, f) = (m.company_id, m.contact, m.acteur, champs(&m));
    let tache = tokio::spawn(async move {
        leases::create(
            &pool2,
            acteur,
            NewLease {
                company_id,
                contact_id: contact,
                fields: f,
            },
        )
        .await
    });
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    assert!(
        !tache.is_finished(),
        "le bail doit attendre le verrou du compte avant le commit de A"
    );
    a.commit().await.unwrap();
    let e = tache.await.unwrap().unwrap_err();
    assert!(
        matches!(
            e,
            DbError::Lease(LeaseRefusal::AccountInvalid(LeaseAccountReason::Rejection(
                RevenueAccountRejection::Inactive
            )))
        ),
        "{e:?}"
    );
}

/// AC-8 — liste : recherche sur le nom du locataire et l'objet, archivées
/// cachées par défaut, lignes chargées.
#[sqlx::test(migrations = "./test-schema")]
async fn liste_recherche_et_archivees(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let mut f = champs(&m);
    f.object_label = "Place de parc".into();
    let p = leases::create(
        &pool,
        m.acteur,
        NewLease {
            company_id: m.company_id,
            contact_id: m.contact,
            fields: f,
        },
    )
    .await
    .unwrap();
    leases::archive(&pool, m.company_id, p.lease.id, 1, m.acteur)
        .await
        .unwrap();
    let q = |search: Option<&str>, include_archived: bool| LeaseListQuery {
        search: search.map(str::to_string),
        include_archived,
        limit: 100,
        offset: 0,
    };
    let r = leases::list_by_company(&pool, m.company_id, q(None, false))
        .await
        .unwrap();
    assert_eq!(r.total, 1);
    assert_eq!(r.items[0].lease.id, l.lease.id);
    assert_eq!(r.items[0].rents.len(), 2, "lignes chargées");
    let r = leases::list_by_company(&pool, m.company_id, q(Some("parc"), true))
        .await
        .unwrap();
    assert_eq!(r.total, 1);
    let r = leases::list_by_company(&pool, m.company_id, q(Some("Exemple"), true))
        .await
        .unwrap();
    assert_eq!(r.total, 2);
    let r = leases::list_by_company(&pool, m.company_id, q(Some("%"), true))
        .await
        .unwrap();
    assert_eq!(r.total, 0, "le joker est échappé");
}

// ---------------------------------------------------------------------------
// Story 80-1c — le code TVA du bail
// ---------------------------------------------------------------------------

/// Un code de vente de la société, posé par le dépôt des codes.
async fn code_de_vente(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    use kesh_core::accounting::vat_codes::{MethodSet, VatCodeKind};
    let mut tx = pool.begin().await.unwrap();
    let c = kesh_db::repositories::vat_codes::create_in_tx(
        &mut tx,
        company_id,
        &kesh_db::entities::VatCodeFields {
            code: code.into(),
            label: "Loyers".into(),
            kind: VatCodeKind::Sale,
            form_box: Some(230),
            rate_category: None,
            methods: MethodSet::EFFECTIVE,
            deductible_pct: dec!(100),
            active: true,
            reverse_charge: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    c.id
}

async fn dernier_audit(pool: &MySqlPool, id: i64) -> (String, serde_json::Value) {
    sqlx::query_as(
        "SELECT action, details_json FROM audit_log \
         WHERE entity_type = 'lease' AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// AC-2 — la fiche se crée avec ou sans code ; l'instantané d'audit porte
/// `vatCodeId` et le code court `vatCode`.
#[sqlx::test(migrations = "./test-schema")]
async fn creation_avec_et_sans_code(pool: MySqlPool) {
    let m = monter(&pool).await;
    let sans = creer(&pool, &m).await;
    assert_eq!(
        (sans.lease.vat_code_id, sans.vat_code.clone()),
        (None, None)
    );
    let (action, details) = dernier_audit(&pool, sans.lease.id).await;
    assert_eq!(action, "lease.created");
    assert_eq!(details["vatCodeId"], serde_json::Value::Null);
    assert_eq!(details["vatCode"], serde_json::Value::Null);
    assert!(details.get("vatRate").is_none(), "{details}");

    let code = code_de_vente(&pool, m.company_id, "EXCLU").await;
    let mut f = champs(&m);
    f.object_label = "Local commercial".into();
    f.vat_code_id = Some(code);
    let avec = leases::create(
        &pool,
        m.acteur,
        NewLease {
            company_id: m.company_id,
            contact_id: m.contact,
            fields: f,
        },
    )
    .await
    .unwrap();
    assert_eq!(avec.lease.vat_code_id, Some(code));
    assert_eq!(avec.vat_code.as_deref(), Some("EXCLU"));
    let (_, details) = dernier_audit(&pool, avec.lease.id).await;
    assert_eq!(details["vatCodeId"], serde_json::json!(code));
    assert_eq!(details["vatCode"], "EXCLU");
    let relue = leases::find_by_id(&pool, m.company_id, avec.lease.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relue, avec);
}

/// AC-2 — un `PUT` qui ne change que le code n'est pas un no-op : `version`
/// + 1 et audit `before`/`after` ; le code posé, puis effacé.
#[sqlx::test(migrations = "./test-schema")]
async fn update_du_seul_code_n_est_pas_un_no_op(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let code = code_de_vente(&pool, m.company_id, "EXCLU").await;
    let mut f = champs(&m);
    f.vat_code_id = Some(code);
    let pose = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, m.contact, f)
        .await
        .unwrap();
    assert_eq!(
        (pose.lease.version, pose.lease.vat_code_id),
        (2, Some(code))
    );
    assert_eq!(nombre_d_audits(&pool, l.lease.id).await, 2);
    let (action, details) = dernier_audit(&pool, l.lease.id).await;
    assert_eq!(action, "lease.updated");
    assert_eq!(details["before"]["vatCodeId"], serde_json::Value::Null);
    assert_eq!(details["after"]["vatCodeId"], serde_json::json!(code));
    assert_eq!(details["after"]["vatCode"], "EXCLU");

    let efface = leases::update(
        &pool,
        m.company_id,
        l.lease.id,
        2,
        m.acteur,
        m.contact,
        champs(&m),
    )
    .await
    .unwrap();
    assert_eq!((efface.lease.version, efface.lease.vat_code_id), (3, None));
    let (_, details) = dernier_audit(&pool, l.lease.id).await;
    assert_eq!(details["before"]["vatCode"], "EXCLU");
    assert_eq!(details["after"]["vatCodeId"], serde_json::Value::Null);
}

/// AC-3 — le bail est un emploi du code, archivé compris : `in_use_ids` le
/// rend, et la clé étrangère refuse sa suppression.
#[sqlx::test(migrations = "./test-schema")]
async fn le_code_d_un_bail_archive_est_employe(pool: MySqlPool) {
    use kesh_db::repositories::vat_codes;
    let m = monter(&pool).await;
    let code = code_de_vente(&pool, m.company_id, "EXCLU").await;
    assert!(
        !vat_codes::in_use_ids(&pool, m.company_id)
            .await
            .unwrap()
            .contains(&code),
        "aucun emploi avant le bail"
    );
    let mut f = champs(&m);
    f.vat_code_id = Some(code);
    let l = leases::create(
        &pool,
        m.acteur,
        NewLease {
            company_id: m.company_id,
            contact_id: m.contact,
            fields: f,
        },
    )
    .await
    .unwrap();
    leases::archive(&pool, m.company_id, l.lease.id, 1, m.acteur)
        .await
        .unwrap();
    assert!(
        vat_codes::in_use_ids(&pool, m.company_id)
            .await
            .unwrap()
            .contains(&code),
        "le code d'un bail archivé reste employé"
    );
    let refus = sqlx::query("DELETE FROM vat_codes WHERE id = ?")
        .bind(code)
        .execute(&pool)
        .await;
    assert!(refus.is_err(), "la clé RESTRICT refuse la suppression");
}
