//! Story 80-1a (#223) — le dépôt de la fiche de bail : création, lecture,
//! remplacement de l'historique, no-op, archivage et réactivation, verrou
//! optimiste, scoping société, contrainte d'unicité des lignes, et le verrou
//! partagé des critères du compte du loyer (AC-8 ; mutations M9, M11, M21).
//!
//! Story 116-3 — les personnes du bail et les deux aide-mémoire.
//!
//! Story 80-4b — l'objet du bail : refus de chevauchement (création,
//! modification, réactivation), objet introuvable ou archivé, concurrence.

use chrono::NaiveDate;
use kesh_core::leases::ChargesRegime;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::lease::{
    LeaseFields, LeasePartyRole, LeaseWithAmounts, NewLease, NewLeaseAmount, NewLeaseParty,
};
use kesh_db::errors::{DbError, LeaseAccountReason, LeaseRefusal, RevenueAccountRejection};
use kesh_db::repositories::leases::{self, LeaseListQuery};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Une ligne au régime « charges comprises ».
fn ligne(valid_from: NaiveDate, rent_amount: rust_decimal::Decimal) -> NewLeaseAmount {
    NewLeaseAmount {
        valid_from,
        rent_amount,
        charges_regime: ChargesRegime::Included,
        charges_amount: None,
    }
}

struct Monte {
    company_id: i64,
    acteur: Acteur,
    contact: i64,
    loyers: i64,
    immeuble: i64,
    /// « Appartement 3 pièces » de l'immeuble « Lac 4 ».
    objet: i64,
}

/// Un objet de l'immeuble `immeuble`.
async fn objet(pool: &MySqlPool, immeuble: i64, libelle: &str) -> i64 {
    sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, ?)")
        .bind(immeuble)
        .bind(libelle)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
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
    let immeuble = sqlx::query(
        "INSERT INTO buildings (company_id, name, address) VALUES (?, 'Lac 4', 'Rue du Lac 4')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let objet = objet(pool, immeuble, "Appartement 3 pièces").await;
    Monte {
        company_id: s.company_id,
        acteur: Acteur::utilisateur(s.admin_user_id),
        contact,
        loyers,
        immeuble,
        objet,
    }
}

fn champs(m: &Monte) -> LeaseFields {
    LeaseFields {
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
        billing_months: 1,
        billing_anchor_month: 1,
        standing_order: false,
        rent_account_id: m.loyers,
        vat_code_id: None,
        family_home: false,
        joint_liability: None,
        amounts: vec![
            ligne(d(2025, 4, 1), dec!(1550.00)),
            ligne(d(2024, 4, 1), dec!(1500.00)),
        ],
        parties: Vec::new(),
    }
}

async fn creer_sur(
    pool: &MySqlPool,
    m: &Monte,
    unit_id: i64,
    fields: LeaseFields,
) -> Result<LeaseWithAmounts, DbError> {
    leases::create(
        pool,
        m.acteur,
        NewLease {
            company_id: m.company_id,
            contact_id: m.contact,
            unit_id,
            fields,
        },
    )
    .await
}

async fn creer(pool: &MySqlPool, m: &Monte) -> LeaseWithAmounts {
    creer_sur(pool, m, m.objet, champs(m))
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
    let dates: Vec<_> = l.amounts.iter().map(|r| r.valid_from).collect();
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
    f.amounts = vec![ligne(d(2024, 4, 1), dec!(1490.00))];
    let apres = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, f)
        .await
        .unwrap();
    assert_eq!(apres.lease.version, 2);
    assert_eq!(apres.amounts.len(), 1, "l'ancienne ligne de 2025 a disparu");
    assert_eq!(apres.amounts[0].rent_amount, dec!(1490.00));
    let en_base: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lease_amounts WHERE lease_id = ?")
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
    f.amounts.reverse();
    let apres = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, f)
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
    let e = leases::update(&pool, m.company_id, id, 2, m.acteur, champs(&m))
        .await
        .unwrap_err();
    assert!(matches!(e, DbError::Lease(LeaseRefusal::Archived)), "{e:?}");
    let r = leases::reactivate(&pool, m.company_id, id, 2, m.acteur)
        .await
        .unwrap();
    assert!(r.lease.active);
    let e = leases::update(&pool, m.company_id, id, 1, m.acteur, champs(&m))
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
    let e = leases::update(&pool, autre, l.lease.id, 1, m.acteur, champs(&m))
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
/// refusées par la contrainte `uq_lease_amounts_lease_date`, rien n'est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn ligne_en_double_vue_par_la_contrainte(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut f = champs(&m);
    f.amounts[0].valid_from = d(2024, 4, 1);
    let e = creer_sur(&pool, &m, m.objet, f).await.unwrap_err();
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
    let (company_id, contact, unit_id) = (m.company_id, m.contact, m.objet);
    let (acteur, f) = (m.acteur, champs(&m));
    let tache = tokio::spawn(async move {
        leases::create(
            &pool2,
            acteur,
            NewLease {
                company_id,
                contact_id: contact,
                unit_id,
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

/// AC-8 — liste : recherche sur le nom du locataire, l'immeuble et l'objet, archivées
/// cachées par défaut, lignes chargées.
#[sqlx::test(migrations = "./test-schema")]
async fn liste_recherche_et_archivees(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    let f = champs(&m);
    let parc = objet(&pool, m.immeuble, "Place de parc").await;
    let p = creer_sur(&pool, &m, parc, f).await.unwrap();
    leases::archive(&pool, m.company_id, p.lease.id, 1, m.acteur)
        .await
        .unwrap();
    let q = |search: Option<&str>, include_archived: bool| LeaseListQuery {
        search: search.map(str::to_string),
        include_archived,
        limit: 100,
        ..Default::default()
    };
    let r = leases::list_by_company(&pool, m.company_id, q(None, false))
        .await
        .unwrap();
    assert_eq!(r.total, 1);
    assert_eq!(r.items[0].lease.id, l.lease.id);
    assert_eq!(r.items[0].amounts.len(), 2, "lignes chargées");
    let r = leases::list_by_company(&pool, m.company_id, q(Some("parc"), true))
        .await
        .unwrap();
    assert_eq!(r.total, 1);
    for (mot, n) in [("Exemple", 2), ("Lac 4", 2)] {
        let r = leases::list_by_company(&pool, m.company_id, q(Some(mot), true))
            .await
            .unwrap();
        assert_eq!((r.total, r.items.len()), (n, n as usize), "{mot}");
    }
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
            activity_id: None,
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
    f.vat_code_id = Some(code);
    let local = objet(&pool, m.immeuble, "Local commercial").await;
    let avec = creer_sur(&pool, &m, local, f).await.unwrap();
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
    let pose = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, f)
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

    let efface = leases::update(&pool, m.company_id, l.lease.id, 2, m.acteur, champs(&m))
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
    let l = creer_sur(&pool, &m, m.objet, f).await.unwrap();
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

// ---------------------------------------------------------------------------
// Story 80-4b — l'objet du bail
// ---------------------------------------------------------------------------

/// Des champs du `debut` à la `fin`, une seule ligne de montants.
fn du_au(m: &Monte, debut: NaiveDate, fin: Option<NaiveDate>) -> LeaseFields {
    LeaseFields {
        start_date: debut,
        end_date: fin,
        amounts: vec![ligne(debut, dec!(1500.00))],
        ..champs(m)
    }
}

/// Exige le refus de chevauchement, et qu'il nomme `bail`.
fn exiger_le_chevauchement<T: std::fmt::Debug>(r: Result<T, DbError>, bail: &LeaseWithAmounts) {
    match r {
        Err(DbError::Lease(LeaseRefusal::UnitOverlap(o))) => assert_eq!(
            (o.lease_id, o.tenant_name.as_str(), o.start_date, o.end_date),
            (
                bail.lease.id,
                bail.contact_name.as_str(),
                bail.lease.start_date,
                bail.lease.end_date
            )
        ),
        autre => panic!("chevauchement attendu : {autre:?}"),
    }
}

/// AC-1, AC-2, AC-13 — les champs neufs s'écrivent et se relisent, l'audit les
/// porte ; un `PUT` identique n'écrit rien, chacun d'eux changé écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn champs_neufs_ecrits_relus_et_audites(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut f = champs(&m);
    f.billing_months = 3;
    f.billing_anchor_month = 2;
    f.standing_order = true;
    f.amounts[0].charges_regime = ChargesRegime::Statement;
    let l = creer_sur(&pool, &m, m.objet, f.clone()).await.unwrap();
    assert_eq!(
        (
            l.unit_label.as_str(),
            l.building_id,
            l.building_name.as_str()
        ),
        ("Appartement 3 pièces", m.immeuble, "Lac 4")
    );
    assert_eq!(l.building_address.as_deref(), Some("Rue du Lac 4"));
    assert_eq!(
        (
            l.lease.unit_id,
            l.lease.billing_months,
            l.lease.billing_anchor_month,
            l.lease.standing_order
        ),
        (m.objet, 3, 2, true)
    );
    let regimes: Vec<_> = l
        .amounts
        .iter()
        .map(|a| a.charges_regime.as_str())
        .collect();
    assert_eq!(regimes, ["included", "statement"], "par date");
    let (_, details) = dernier_audit(&pool, l.lease.id).await;
    for (cle, valeur) in [
        ("unitId", serde_json::json!(m.objet)),
        ("unitLabel", serde_json::json!("Appartement 3 pièces")),
        ("buildingId", serde_json::json!(m.immeuble)),
        ("buildingName", serde_json::json!("Lac 4")),
        ("billingMonths", serde_json::json!(3)),
        ("billingAnchorMonth", serde_json::json!(2)),
        ("standingOrder", serde_json::json!(true)),
    ] {
        assert_eq!(details[cle], valeur, "{cle} : {details}");
    }
    assert_eq!(details["amounts"][1]["chargesRegime"], "statement");

    let id = l.lease.id;
    let meme = leases::update(&pool, m.company_id, id, 1, m.acteur, f.clone())
        .await
        .unwrap();
    assert_eq!(meme.lease.version, 1, "aucun changement");
    let mut version = 1;
    let changements: [fn(&mut LeaseFields); 4] = [
        |f| f.billing_months = 6,
        |f| f.billing_anchor_month = 5,
        |f| f.standing_order = false,
        |f| f.amounts[1].charges_regime = ChargesRegime::Statement,
    ];
    for changer in changements {
        changer(&mut f);
        let apres = leases::update(&pool, m.company_id, id, version, m.acteur, f.clone())
            .await
            .unwrap();
        version += 1;
        assert_eq!(apres.lease.version, version, "un changement s'écrit");
    }
}

/// AC-8, M1 — bornes comprises, le bail en conflit nommé ; rien n'est écrit. Le
/// premier par date d'entrée l'emporte quand il y en a deux.
#[sqlx::test(migrations = "./test-schema")]
async fn chevauchement_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let second = creer_sur(
        &pool,
        &m,
        m.objet,
        du_au(&m, d(2026, 1, 1), Some(d(2026, 12, 31))),
    )
    .await
    .unwrap();
    let premier = creer_sur(
        &pool,
        &m,
        m.objet,
        du_au(&m, d(2025, 1, 1), Some(d(2025, 12, 31))),
    )
    .await
    .unwrap();
    // À cheval, au-dedans, tout autour, et sur les deux baux.
    for (debut, fin, en_conflit) in [
        (d(2026, 6, 1), Some(d(2027, 6, 30)), &second),
        (d(2026, 3, 1), Some(d(2026, 4, 30)), &second),
        (d(2024, 1, 1), Some(d(2025, 1, 31)), &premier),
        (d(2024, 1, 1), None, &premier),
    ] {
        let r = creer_sur(&pool, &m, m.objet, du_au(&m, debut, fin)).await;
        exiger_le_chevauchement(r, en_conflit);
    }
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leases")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
    // Un autre objet du même immeuble est libre.
    let autre = objet(&pool, m.immeuble, "Appartement 4 pièces").await;
    creer_sur(&pool, &m, autre, du_au(&m, d(2024, 1, 1), None))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn baux_qui_se_suivent_acceptes(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (debut, fin) in [
        (d(2026, 4, 1), Some(d(2026, 12, 31))),
        (d(2027, 1, 1), None),
        (d(2025, 1, 1), Some(d(2026, 3, 31))),
    ] {
        creer_sur(&pool, &m, m.objet, du_au(&m, debut, fin))
            .await
            .unwrap();
    }
}

/// M3 — les bornes comptent : un seul jour commun, d'un côté ou de l'autre.
#[sqlx::test(migrations = "./test-schema")]
async fn chevauchement_d_un_seul_jour_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer_sur(
        &pool,
        &m,
        m.objet,
        du_au(&m, d(2026, 4, 1), Some(d(2026, 12, 31))),
    )
    .await
    .unwrap();
    for (debut, fin) in [
        (d(2026, 12, 31), None),
        (d(2026, 1, 1), Some(d(2026, 4, 1))),
    ] {
        let r = creer_sur(&pool, &m, m.objet, du_au(&m, debut, fin)).await;
        exiger_le_chevauchement(r, &l);
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn bail_sans_fin_bloque_tout_bail_posterieur(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer_sur(&pool, &m, m.objet, du_au(&m, d(2024, 4, 1), None))
        .await
        .unwrap();
    let r = creer_sur(&pool, &m, m.objet, du_au(&m, d(2090, 1, 1), None)).await;
    exiger_le_chevauchement(r, &l);
    // La fin posée, le bail neuf passe.
    let fin = du_au(&m, d(2024, 4, 1), Some(d(2026, 12, 31)));
    leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, fin)
        .await
        .unwrap();
    creer_sur(&pool, &m, m.objet, du_au(&m, d(2027, 1, 1), None))
        .await
        .unwrap();
}

/// M5 — une fiche archivée ne compte pas.
#[sqlx::test(migrations = "./test-schema")]
async fn bail_archive_ne_bloque_pas(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    leases::archive(&pool, m.company_id, l.lease.id, 1, m.acteur)
        .await
        .unwrap();
    creer(&pool, &m).await;
}

/// M4 — réactiver une fiche dont l'objet a été reloué est refusé.
#[sqlx::test(migrations = "./test-schema")]
async fn reactivation_en_chevauchement_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let l = creer(&pool, &m).await;
    leases::archive(&pool, m.company_id, l.lease.id, 1, m.acteur)
        .await
        .unwrap();
    let neuf = creer(&pool, &m).await;
    let r = leases::reactivate(&pool, m.company_id, l.lease.id, 2, m.acteur).await;
    exiger_le_chevauchement(r, &neuf);
    let relue = leases::find_by_id(&pool, m.company_id, l.lease.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!((relue.lease.active, relue.lease.version), (false, 2));
}

#[sqlx::test(migrations = "./test-schema")]
async fn allonger_la_fin_en_chevauchement_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let court = du_au(&m, d(2026, 1, 1), Some(d(2026, 6, 30)));
    let l = creer_sur(&pool, &m, m.objet, court).await.unwrap();
    let suivant = creer_sur(&pool, &m, m.objet, du_au(&m, d(2026, 10, 1), None))
        .await
        .unwrap();
    let id = l.lease.id;
    for fin in [Some(d(2026, 10, 1)), None] {
        let long = du_au(&m, d(2026, 1, 1), fin);
        let r = leases::update(&pool, m.company_id, id, 1, m.acteur, long).await;
        exiger_le_chevauchement(r, &suivant);
    }
    let jusque_la = du_au(&m, d(2026, 1, 1), Some(d(2026, 9, 30)));
    leases::update(&pool, m.company_id, id, 1, m.acteur, jusque_la)
        .await
        .unwrap();
}

/// AC-1, AC-2 — la base refuse, par SQL direct, ce que le serveur ne laisse pas
/// passer ; un forfait avec son montant y est recevable (Epic 117).
#[sqlx::test(migrations = "./test-schema")]
async fn check_de_la_base_forfait_sans_montant_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = creer(&pool, &m).await.lease.id;
    for (jour, regime, montant, admis) in [
        (1, "flat", None, false),
        (1, "advance", Some(dec!(0)), false),
        (1, "included", Some(dec!(10)), false),
        (1, "statement", Some(dec!(10)), false),
        (1, "Included", None, false),
        (1, "forfait", None, false),
        (1, "flat", Some(dec!(10)), true),
        (2, "advance", Some(dec!(10)), true),
        (3, "statement", None, true),
    ] {
        let r = sqlx::query(
            "INSERT INTO lease_amounts (lease_id, valid_from, rent_amount, charges_regime, \
             charges_amount) VALUES (?, ?, 100, ?, ?)",
        )
        .bind(id)
        .bind(d(2030, 1, jour))
        .bind(regime)
        .bind(montant)
        .execute(&pool)
        .await;
        assert_eq!(r.is_ok(), admis, "{regime}, {montant:?} : {r:?}");
    }
    for faux in [
        "billing_months = 2",
        "billing_anchor_month = 0",
        "billing_anchor_month = 13",
    ] {
        let r = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE leases SET {faux} WHERE id = ?"
        )))
        .bind(id)
        .execute(&pool)
        .await;
        assert!(r.is_err(), "{faux}");
    }
}

/// Attend qu'une autre connexion de la base exécute une requête qui commence par
/// `debut` et finit par `fin` : elle attend un verrou.
async fn attendre_la_requete(pool: &MySqlPool, debut: &str, fin: &str) {
    for _ in 0..200 {
        let n: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM information_schema.PROCESSLIST \
             WHERE DB = DATABASE() AND ID <> CONNECTION_ID() AND INFO LIKE ? AND INFO LIKE ?",
        )
        .bind(format!("{debut}%"))
        .bind(format!("%{fin}"))
        .fetch_one(pool)
        .await
        .unwrap();
        if n > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("aucune requête « {debut} … {fin} » en attente");
}

/// Lance une création sur `m.objet` et rend la main quand elle attend le verrou
/// de l'objet : sa lecture préalable est donc faite, son instantané ouvert.
async fn creation_en_attente(
    pool: &MySqlPool,
    m: &Monte,
) -> tokio::task::JoinHandle<Result<LeaseWithAmounts, DbError>> {
    let (pool2, acteur) = (pool.clone(), m.acteur);
    let neuf = NewLease {
        company_id: m.company_id,
        contact_id: m.contact,
        unit_id: m.objet,
        fields: champs(m),
    };
    let tache = tokio::spawn(async move { leases::create(&pool2, acteur, neuf).await });
    attendre_la_requete(pool, "SELECT u.active FROM building_units", "FOR UPDATE").await;
    assert!(!tache.is_finished(), "la création attend l'objet");
    tache
}

/// AC-9, M2 — deux créations simultanées du même objet : la seconde attend la
/// première, puis lit son bail **sous verrou** et rend le refus. Une lecture
/// simple, dans l'instantané ouvert avant l'attente, ne le verrait pas.
#[sqlx::test(migrations = "./test-schema")]
async fn deux_baux_simultanes_du_meme_objet(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM building_units WHERE id = ? FOR UPDATE")
        .bind(m.objet)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
         VALUES (?, ?, ?, '2025-01-01', ?)",
    )
    .bind(m.company_id)
    .bind(m.contact)
    .bind(m.objet)
    .bind(m.loyers)
    .execute(&mut *a)
    .await
    .unwrap();
    let tache = creation_en_attente(&pool, &m).await;
    a.commit().await.unwrap();
    let r = tache.await.unwrap();
    let baux = leases::list_by_company(
        &pool,
        m.company_id,
        LeaseListQuery {
            limit: 100,
            ..Default::default()
        },
    )
    .await
    .unwrap()
    .items;
    assert_eq!(baux.len(), 1, "un seul des deux baux : {r:?}");
    exiger_le_chevauchement(r, &baux[0]);
}

/// AC-10 — l'objet effacé pendant l'attente de son verrou : `UnitInvalid`.
#[sqlx::test(migrations = "./test-schema")]
async fn creer_un_bail_attend_l_effacement_de_l_objet(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("DELETE FROM building_units WHERE id = ?")
        .bind(m.objet)
        .execute(&mut *a)
        .await
        .unwrap();
    let tache = creation_en_attente(&pool, &m).await;
    a.commit().await.unwrap();
    let e = tache.await.unwrap().unwrap_err();
    assert!(
        matches!(e, DbError::Lease(LeaseRefusal::UnitInvalid)),
        "{e:?}"
    );
}

/// AC-12 — l'effacement d'un objet attend la création d'un bail en cours, puis
/// voit ce bail par une lecture verrouillante : `UnitInUse`, non une erreur de
/// clé étrangère.
#[sqlx::test(migrations = "./test-schema")]
async fn effacer_un_objet_attend_la_creation_de_son_bail(pool: MySqlPool) {
    use kesh_db::errors::BuildingRefusal;
    use kesh_db::repositories::buildings;
    let m = monter(&pool).await;
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM building_units WHERE id = ? FOR UPDATE")
        .bind(m.objet)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    let bail = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id, active) \
         VALUES (?, ?, ?, '2025-01-01', ?, FALSE)",
    )
    .bind(m.company_id)
    .bind(m.contact)
    .bind(m.objet)
    .bind(m.loyers)
    .execute(&mut *a)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let (pool2, company_id, unit, acteur) = (pool.clone(), m.company_id, m.objet, m.acteur);
    let tache =
        tokio::spawn(
            async move { buildings::delete_unit(&pool2, acteur, company_id, unit, 1).await },
        );
    attendre_la_requete(&pool, "SELECT u.id, u.building_id", "FOR UPDATE").await;
    a.commit().await.unwrap();
    let e = tache.await.unwrap().unwrap_err();
    assert!(
        matches!(e, DbError::Building(BuildingRefusal::UnitInUse { lease_id }) if lease_id == bail),
        "{e:?}"
    );
}

/// Un autre bail de `m.objet`, dès le 1er octobre 2026 et sans fin, inséré et non
/// validé, l'objet tenu `FOR UPDATE` : la transaction d'une création concurrente.
async fn bail_concurrent_non_valide(
    pool: &MySqlPool,
    m: &Monte,
) -> (sqlx::Transaction<'static, sqlx::MySql>, i64) {
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM building_units WHERE id = ? FOR UPDATE")
        .bind(m.objet)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    let id = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
         VALUES (?, ?, ?, '2026-10-01', ?)",
    )
    .bind(m.company_id)
    .bind(m.contact)
    .bind(m.objet)
    .bind(m.loyers)
    .execute(&mut *a)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (a, id)
}

/// AC-9 — un `PUT` et une réactivation attendent **l'objet**, puis voient le bail
/// que tenait l'autre transaction : refus de chevauchement, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn put_et_reactivation_attendent_l_objet(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (company_id, acteur) = (m.company_id, m.acteur);

    // Le `PUT` retire la fin d'un bail qui finissait avant l'autre.
    let court = du_au(&m, d(2026, 1, 1), Some(d(2026, 6, 30)));
    let id = creer_sur(&pool, &m, m.objet, court).await.unwrap().lease.id;
    let (a, autre) = bail_concurrent_non_valide(&pool, &m).await;
    let (pool2, long) = (pool.clone(), du_au(&m, d(2026, 1, 1), None));
    let tache =
        tokio::spawn(async move { leases::update(&pool2, company_id, id, 1, acteur, long).await });
    attendre_la_requete(&pool, "SELECT u.active FROM building_units", "FOR UPDATE").await;
    a.commit().await.unwrap();
    let r = tache.await.unwrap();
    let autre = leases::find_by_id(&pool, company_id, autre)
        .await
        .unwrap()
        .unwrap();
    exiger_le_chevauchement(r, &autre);

    // La réactivation d'un bail sans fin, l'autre archivé puis recréé.
    leases::archive(&pool, company_id, autre.lease.id, 1, acteur)
        .await
        .unwrap();
    let long = du_au(&m, d(2026, 1, 1), None);
    leases::update(&pool, company_id, id, 1, acteur, long)
        .await
        .unwrap();
    leases::archive(&pool, company_id, id, 2, acteur)
        .await
        .unwrap();
    let (a, autre) = bail_concurrent_non_valide(&pool, &m).await;
    let pool2 = pool.clone();
    let tache =
        tokio::spawn(async move { leases::reactivate(&pool2, company_id, id, 3, acteur).await });
    attendre_la_requete(&pool, "SELECT u.active FROM building_units", "FOR UPDATE").await;
    a.commit().await.unwrap();
    let r = tache.await.unwrap();
    let autre = leases::find_by_id(&pool, company_id, autre)
        .await
        .unwrap()
        .unwrap();
    exiger_le_chevauchement(r, &autre);
}

// ============================================================
// Story 116-3 — les personnes du bail
// ============================================================

async fn personne(pool: &MySqlPool, m: &Monte, nom: &str) -> i64 {
    sqlx::query("INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', ?)")
        .bind(m.company_id)
        .bind(nom)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
}

fn role(contact_id: i64, role: LeasePartyRole) -> NewLeaseParty {
    NewLeaseParty { contact_id, role }
}

/// Les personnes d'une fiche lue : contact, rôle, nom.
fn personnes(l: &LeaseWithAmounts) -> Vec<(i64, LeasePartyRole, String)> {
    l.parties
        .as_ref()
        .expect("une fiche lue seule porte ses personnes")
        .iter()
        .map(|p| (p.contact_id, p.role, p.contact_name.clone()))
        .collect()
}

/// AC-1, AC-2, AC-8 — trois personnes et les deux aide-mémoire, relus et audités ; la
/// liste ne lit pas les personnes.
#[sqlx::test(migrations = "./test-schema")]
async fn personnes_creees_et_relues(pool: MySqlPool) {
    let m = monter(&pool).await;
    let anne = personne(&pool, &m, "Anne Exemple").await;
    let garant = personne(&pool, &m, "Garant SA").await;
    let occupant = personne(&pool, &m, "Luc Exemple").await;
    let mut f = champs(&m);
    f.family_home = true;
    f.joint_liability = Some(false);
    f.parties = vec![
        role(garant, LeasePartyRole::Guarantor),
        role(anne, LeasePartyRole::Spouse),
        role(occupant, LeasePartyRole::Occupant),
    ];
    let l = creer_sur(&pool, &m, m.objet, f).await.unwrap();
    assert_eq!(
        personnes(&l),
        [
            (garant, LeasePartyRole::Guarantor, "Garant SA".to_string()),
            (anne, LeasePartyRole::Spouse, "Anne Exemple".to_string()),
            (
                occupant,
                LeasePartyRole::Occupant,
                "Luc Exemple".to_string()
            ),
        ],
        "dans l'ordre de la saisie"
    );
    assert_eq!(
        (l.lease.family_home, l.lease.joint_liability),
        (true, Some(false))
    );
    let relue = leases::find_by_id(&pool, m.company_id, l.lease.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relue, l);
    let (action, details) = dernier_audit(&pool, l.lease.id).await;
    assert_eq!(action, "lease.created");
    assert_eq!(
        details["parties"][1],
        serde_json::json!({ "contactId": anne, "contactName": "Anne Exemple", "role": "spouse" })
    );
    assert_eq!(details["familyHome"], true);
    assert_eq!(details["jointLiability"], false);
    let liste = leases::list_by_company(
        &pool,
        m.company_id,
        LeaseListQuery {
            limit: 10,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(liste.items[0].parties, None, "la liste ne les lit pas");
}

/// AC-4, M2 — un ajout **seul** s'écrit ; la liste reçue remplace l'ancienne, un rôle
/// se change, et la liste vide retire tout. De même pour chaque aide-mémoire seul.
#[sqlx::test(migrations = "./test-schema")]
async fn remplacement_en_bloc(pool: MySqlPool) {
    let m = monter(&pool).await;
    let anne = personne(&pool, &m, "Anne Exemple").await;
    let luc = personne(&pool, &m, "Luc Exemple").await;
    let id = creer(&pool, &m).await.lease.id;
    let etapes: [Vec<NewLeaseParty>; 5] = [
        vec![role(anne, LeasePartyRole::Tenant)],
        vec![
            role(luc, LeasePartyRole::Guarantor),
            role(anne, LeasePartyRole::Tenant),
        ],
        vec![role(luc, LeasePartyRole::Guarantor)],
        // Le rôle seul change : la comparaison porte sur le couple, non sur le contact.
        vec![role(luc, LeasePartyRole::Occupant)],
        vec![],
    ];
    let mut version = 1;
    for parties in etapes {
        let mut f = champs(&m);
        f.parties = parties.clone();
        let l = leases::update(&pool, m.company_id, id, version, m.acteur, f)
            .await
            .unwrap();
        version += 1;
        assert_eq!(l.lease.version, version, "{parties:?} s'écrit");
        let lues: Vec<_> = personnes(&l).iter().map(|p| role(p.0, p.1)).collect();
        assert_eq!(lues, parties);
    }
    for (family_home, joint_liability) in [(true, None), (true, Some(false)), (true, Some(true))] {
        let mut f = champs(&m);
        f.family_home = family_home;
        f.joint_liability = joint_liability;
        let l = leases::update(&pool, m.company_id, id, version, m.acteur, f)
            .await
            .unwrap();
        version += 1;
        assert_eq!(l.lease.version, version);
        assert_eq!(
            (l.lease.family_home, l.lease.joint_liability),
            (family_home, joint_liability)
        );
    }
    let en_base: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lease_parties")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_base, 0);
}

/// AC-4 — les mêmes personnes, dans un autre ordre : ni `version`, ni audit, ni ligne
/// récrite.
#[sqlx::test(migrations = "./test-schema")]
async fn put_identique_n_ecrit_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let anne = personne(&pool, &m, "Anne Exemple").await;
    let luc = personne(&pool, &m, "Luc Exemple").await;
    let mut f = champs(&m);
    f.joint_liability = Some(true);
    f.parties = vec![
        role(luc, LeasePartyRole::Guarantor),
        role(anne, LeasePartyRole::Tenant),
    ];
    let l = creer_sur(&pool, &m, m.objet, f.clone()).await.unwrap();
    let ids = || async {
        sqlx::query_scalar::<_, i64>("SELECT id FROM lease_parties ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap()
    };
    let avant = ids().await;
    f.parties.reverse();
    let apres = leases::update(&pool, m.company_id, l.lease.id, 1, m.acteur, f)
        .await
        .unwrap();
    assert_eq!(apres, l);
    assert_eq!(ids().await, avant);
    assert_eq!(nombre_d_audits(&pool, l.lease.id).await, 1);
}

/// AC-1 — la base refuse un rôle hors de la liste, casse comprise.
#[sqlx::test(migrations = "./test-schema")]
async fn role_inconnu_refuse_par_la_base(pool: MySqlPool) {
    let m = monter(&pool).await;
    let anne = personne(&pool, &m, "Anne Exemple").await;
    let id = creer(&pool, &m).await.lease.id;
    let inserer = |role: &'static str| {
        sqlx::query("INSERT INTO lease_parties (lease_id, contact_id, role) VALUES (?, ?, ?)")
            .bind(id)
            .bind(anne)
            .bind(role)
            .execute(&pool)
    };
    for inconnu in ["Tenant", "SPOUSE", "locataire", ""] {
        let e = inserer(inconnu).await.unwrap_err().to_string();
        assert!(e.contains("chk_lease_parties_role"), "« {inconnu} » : {e}");
    }
    for admis in ["tenant", "spouse", "guarantor", "occupant"] {
        inserer(admis).await.expect(admis);
        sqlx::query("DELETE FROM lease_parties")
            .execute(&pool)
            .await
            .unwrap();
    }
}

/// AC-1, AC-5 — un doublon et un contact disparu, passés au dépôt sans la route : les
/// contraintes les refusent, le dépôt en rend le rang, rien n'est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn doublon_refuse_par_la_base(pool: MySqlPool) {
    let m = monter(&pool).await;
    let anne = personne(&pool, &m, "Anne Exemple").await;
    let id = creer(&pool, &m).await.lease.id;
    for (second, attendu) in [
        (anne, LeaseRefusal::PartyDuplicate { index: 1 }),
        (999_999, LeaseRefusal::PartyInvalid { index: 1 }),
    ] {
        let mut f = champs(&m);
        f.parties = vec![
            role(anne, LeasePartyRole::Tenant),
            role(second, LeasePartyRole::Spouse),
        ];
        let e = leases::update(&pool, m.company_id, id, 1, m.acteur, f)
            .await
            .unwrap_err();
        assert!(matches!(&e, DbError::Lease(r) if *r == attendu), "{e:?}");
        let relue = leases::find_by_id(&pool, m.company_id, id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!((relue.lease.version, personnes(&relue).len()), (1, 0));
    }
}

/// AC-9, M4 — les tables du bail se vident dans l'ordre de `TABLES_TO_TRUNCATE`, clés
/// étrangères **actives** : les personnes avant la fiche et avant les contacts.
#[sqlx::test(migrations = "./test-schema")]
async fn ordre_de_vidage(pool: MySqlPool) {
    let m = monter(&pool).await;
    let anne = personne(&pool, &m, "Anne Exemple").await;
    let mut f = champs(&m);
    f.parties = vec![role(anne, LeasePartyRole::Tenant)];
    creer_sur(&pool, &m, m.objet, f).await.unwrap();
    let tables = ["lease_parties", "lease_amounts", "leases", "contacts"];
    let ordre: Vec<&str> = kesh_db::backup::TABLES_TO_TRUNCATE
        .iter()
        .copied()
        .filter(|t| tables.contains(t))
        .collect();
    assert_eq!(ordre.len(), tables.len(), "{ordre:?}");
    for t in ordre {
        sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {t}")))
            .execute(&pool)
            .await
            .unwrap_or_else(|e| panic!("vidage de {t} : {e}"));
    }
}

/// AC-4 — deux modifications simultanées à la même version : une seule aboutit, et la
/// liste est la sienne, jamais un mélange.
#[sqlx::test(migrations = "./test-schema")]
async fn deux_modifications_des_personnes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut contacts = Vec::new();
    for nom in ["A", "B", "C", "D"] {
        contacts.push(personne(&pool, &m, nom).await);
    }
    let id = creer(&pool, &m).await.lease.id;
    let (company_id, acteur) = (m.company_id, m.acteur);
    let modifier = |deux: &[i64]| {
        let mut f = champs(&m);
        f.parties = deux
            .iter()
            .map(|c| role(*c, LeasePartyRole::Tenant))
            .collect();
        let pool = pool.clone();
        tokio::spawn(async move {
            kesh_db::retry::retry_on_deadlock("test", || {
                leases::update(&pool, company_id, id, 1, acteur, f.clone())
            })
            .await
        })
    };
    let (a, b) = (modifier(&contacts[..2]), modifier(&contacts[2..]));
    let (a, b) = (a.await.unwrap(), b.await.unwrap());
    let (gagnant, perdant) = match (a, b) {
        (Ok(l), Err(e)) | (Err(e), Ok(l)) => (l, e),
        autre => panic!("une seule des deux doit aboutir : {autre:?}"),
    };
    assert!(
        matches!(perdant, DbError::OptimisticLockConflict),
        "{perdant:?}"
    );
    let relue = leases::find_by_id(&pool, company_id, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relue, gagnant);
    let lus: Vec<i64> = personnes(&relue).iter().map(|p| p.0).collect();
    assert!(
        lus == contacts[..2] || lus == contacts[2..],
        "liste mêlée : {lus:?}"
    );
}
