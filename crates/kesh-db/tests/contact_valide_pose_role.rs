//! Story 72-6b (#2083) — valider une facture pose le rôle « client » du contact
//! (`contacts::ensure_client_in_tx`, appelée par `invoices::validate_invoice`) :
//! AC 1 (pose, audit, ordre, lecture courante), AC 2 (rien à poser, autre société,
//! archivé), AC 3 (atomicité), AC 5 (jamais retiré).
//!
//! Noms et montants inventés. Pré-requis : MariaDB démarré (`sqlx::test`).

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{Contact, ContactType, ContactUpdate, NewContact, Salutation};
use kesh_db::entities::{NewCreditNote, NewInvoice, NewInvoiceLine};
use kesh_db::errors::DbError;
use kesh_db::repositories::{contacts, credit_notes, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn jour(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

async fn contact(pool: &MySqlPool, s: &SeededCompany, nom: &str, is_client: bool) -> Contact {
    contacts::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewContact {
            company_id: s.company_id,
            contact_type: ContactType::Entreprise,
            name: nom.into(),
            first_name: None,
            last_name: None,
            is_client,
            is_supplier: !is_client,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
            vat_number: None,
        },
    )
    .await
    .expect("contact")
}

fn changes(c: &Contact, phone: Option<&str>) -> ContactUpdate {
    ContactUpdate {
        contact_type: c.contact_type,
        name: c.name.clone(),
        first_name: c.first_name.clone(),
        last_name: c.last_name.clone(),
        is_client: c.is_client,
        is_supplier: c.is_supplier,
        address: None,
        address_street: c.address_street.clone(),
        address_building: c.address_building.clone(),
        address_postal_code: c.address_postal_code.clone(),
        address_city: c.address_city.clone(),
        address_country: c.address_country.clone(),
        email: c.email.clone(),
        phone: phone.map(str::to_string),
        ide_number: c.ide_number.clone(),
        client_number: c.client_number.clone(),
        default_payment_terms: c.default_payment_terms.clone(),
        default_payment_terms_days: c.default_payment_terms_days,
        language: c.language,
        salutation: c.salutation,
        vat_number: c.vat_number.clone(),
    }
}

async fn brouillon_prix(
    pool: &MySqlPool,
    s: &SeededCompany,
    contact_id: i64,
    prix: Decimal,
) -> i64 {
    invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            company_id: s.company_id,
            contact_id,
            date: jour(3, 1),
            due_date: None,
            payment_terms: None,
            project_id: None,
            vat_rounding: Default::default(),
            reverse_charge: None,
            lines: vec![NewInvoiceLine {
                price_type: Default::default(),
                vat_code_id: None,
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: prix,
                vat_rate: Decimal::ZERO,
            }],
        },
    )
    .await
    .expect("facture")
    .0
    .id
}

async fn brouillon(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
    brouillon_prix(pool, s, contact_id, dec!(100)).await
}

async fn lire(pool: &MySqlPool, id: i64) -> Contact {
    contacts::find_by_id(pool, id)
        .await
        .expect("lecture")
        .expect("présent")
}

async fn audits_maj(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'contact.updated' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

// AC 1
#[sqlx::test(migrations = "./test-schema")]
async fn valider_pose_le_role_avec_audit_et_ordre(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    assert!(!c.is_client);
    let f = brouillon(&pool, &s, c.id).await;
    let avant = audits_maj(&pool, c.id).await;

    let v =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await
            .expect("validation");
    assert!(v.client_role_added);

    let apres = lire(&pool, c.id).await;
    assert!(apres.is_client);
    assert_eq!(apres.version, c.version + 1);
    assert_eq!(audits_maj(&pool, c.id).await, avant + 1);

    let (id_contact, user, details): (i64, Option<i64>, serde_json::Value) = sqlx::query_as(
        "SELECT id, user_id, details_json FROM audit_log \
         WHERE action = 'contact.updated' AND entity_type = 'contact' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(c.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(user, Some(s.admin_user_id));
    assert_eq!(details["before"]["isClient"], false);
    assert_eq!(details["after"]["isClient"], true);
    assert_eq!(details["cause"], "invoice.validated");
    assert_eq!(details["invoiceId"], f);

    let id_facture: i64 = sqlx::query_scalar(
        "SELECT id FROM audit_log WHERE action = 'invoice.validated' AND entity_id = ?",
    )
    .bind(f)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        id_contact < id_facture,
        "contact.updated avant invoice.validated (M3)"
    );
}

// AC 1 : lecture courante (M12, E5)
#[sqlx::test(migrations = "./test-schema")]
async fn la_pose_juge_sur_la_ligne_courante_pas_sur_l_instantane(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f = brouillon(&pool, &s, c.id).await;

    let mut tx = pool.begin().await.unwrap();
    // Instantané ouvert par une lecture ordinaire du contact.
    let _: i64 = sqlx::query_scalar("SELECT version FROM contacts WHERE id = ?")
        .bind(c.id)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    // Une autre connexion modifie le téléphone et commite.
    let modifie = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, Some("+41 21 555 00 00")),
    )
    .await
    .expect("modification concurrente");

    let pose = contacts::ensure_client_in_tx(
        &mut tx,
        s.company_id,
        c.id,
        f,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("pose");
    tx.commit().await.unwrap();
    assert!(pose);

    let details: serde_json::Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'contact.updated' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(c.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["before"]["phone"], "+41 21 555 00 00");
    assert_eq!(details["before"]["version"], modifie.version);
    assert_eq!(lire(&pool, c.id).await.version, modifie.version + 1);
}

// AC 1 : décoche concurrente (E2)
#[sqlx::test(migrations = "./test-schema")]
async fn une_decoche_concurrente_n_empeche_pas_la_pose(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Client SA", true).await;
    let f = brouillon(&pool, &s, c.id).await;

    let mut tx = pool.begin().await.unwrap();
    let _: i64 = sqlx::query_scalar("SELECT version FROM contacts WHERE id = ?")
        .bind(c.id)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    let mut decoche = changes(&c, None);
    decoche.is_client = false;
    decoche.is_supplier = true;
    contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        decoche,
    )
    .await
    .expect("décoche concurrente (aucune facture émise)");

    let pose = contacts::ensure_client_in_tx(
        &mut tx,
        s.company_id,
        c.id,
        f,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert!(pose);
    assert!(lire(&pool, c.id).await.is_client);
}

// AC 2 : déjà client, rien à poser (M5, M11)
#[sqlx::test(migrations = "./test-schema")]
async fn un_contact_deja_client_n_est_pas_touche(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Client SA", true).await;
    let f = brouillon(&pool, &s, c.id).await;
    let avant = audits_maj(&pool, c.id).await;
    let v =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await
            .unwrap();
    assert!(!v.client_role_added);
    assert_eq!(lire(&pool, c.id).await.version, c.version);
    assert_eq!(audits_maj(&pool, c.id).await, avant);
}

// AC 2 : contact d'une autre société (M7)
#[sqlx::test(migrations = "./test-schema")]
async fn le_contact_d_une_autre_societe_n_est_pas_touche(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let autre: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre Société SA', 'Rue 2\n1200 Genève', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let b: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, active, version, salutation) \
         VALUES (?, 'Entreprise', 'Contact B SA', FALSE, TRUE, TRUE, 1, 'Neutre')",
    )
    .bind(autre)
    .execute(&pool)
    .await
    .expect("contact B")
    .last_insert_id() as i64;
    let f = brouillon(&pool, &s, contact(&pool, &s, "Contact A SA", true).await.id).await;
    // La facture de A vise le contact de B (SQL brut : le schéma n'a pas de FK composite).
    sqlx::query("UPDATE invoices SET contact_id = ? WHERE id = ?")
        .bind(b)
        .bind(f)
        .execute(&pool)
        .await
        .unwrap();

    let r =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await;
    assert!(matches!(r, Err(DbError::NotFound)), "{:?}", r.map(|_| ()));

    // Branche défensive, directement.
    let mut tx = pool.begin().await.unwrap();
    let pose = contacts::ensure_client_in_tx(
        &mut tx,
        s.company_id,
        b,
        f,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert!(!pose);
    let intact = lire(&pool, b).await;
    assert!(!intact.is_client);
    assert_eq!(intact.version, 1);
    assert_eq!(audits_maj(&pool, b).await, 0);
}

// AC 2 : archivé après la création du brouillon (M13)
#[sqlx::test(migrations = "./test-schema")]
async fn un_contact_archive_recoit_quand_meme_le_role(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Archivé SA", false).await;
    let f = brouillon(&pool, &s, c.id).await;
    contacts::archive(&pool, c.id, c.version, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("archivage");
    let v =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await
            .expect("validation");
    assert!(v.client_role_added);
    assert!(lire(&pool, c.id).await.is_client);
}

// AC 3 : une validation refusée ne pose rien
#[sqlx::test(migrations = "./test-schema")]
async fn une_validation_refusee_ne_pose_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f = brouillon_prix(&pool, &s, c.id, Decimal::ZERO).await;
    let r =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await;
    assert!(
        matches!(r, Err(DbError::InvalidInput(_))),
        "{:?}",
        r.map(|_| ())
    );
    let apres = lire(&pool, c.id).await;
    assert!(!apres.is_client);
    assert_eq!(apres.version, c.version);
    assert_eq!(audits_maj(&pool, c.id).await, 0);
}

// AC 3 : un refus `ConfigurationRequired` (compte de créance non désigné) ne pose rien non plus
#[sqlx::test(migrations = "./test-schema")]
async fn une_configuration_manquante_ne_pose_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f = brouillon(&pool, &s, c.id).await;
    sqlx::query("UPDATE company_invoice_settings SET default_receivable_account_id = NULL WHERE company_id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let r =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await;
    assert!(
        matches!(r, Err(DbError::ConfigurationRequired(_))),
        "{:?}",
        r.map(|_| ())
    );
    let apres = lire(&pool, c.id).await;
    assert!(!apres.is_client);
    assert_eq!(apres.version, c.version);
    assert_eq!(audits_maj(&pool, c.id).await, 0);
}

// AC 3 : la seconde validation ne pose plus rien
#[sqlx::test(migrations = "./test-schema")]
async fn la_seconde_validation_ne_repose_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f1 = brouillon(&pool, &s, c.id).await;
    let f2 = brouillon(&pool, &s, c.id).await;
    assert!(
        invoices::validate_invoice(
            &pool,
            s.company_id,
            f1,
            Acteur::utilisateur(s.admin_user_id)
        )
        .await
        .unwrap()
        .client_role_added
    );
    let v = lire(&pool, c.id).await.version;
    assert!(
        !invoices::validate_invoice(
            &pool,
            s.company_id,
            f2,
            Acteur::utilisateur(s.admin_user_id)
        )
        .await
        .unwrap()
        .client_role_added
    );
    assert_eq!(lire(&pool, c.id).await.version, v);
}

// AC 5 : jamais retiré (M6)
#[sqlx::test(migrations = "./test-schema")]
async fn le_role_n_est_jamais_retire(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Fournisseur SA", false).await;
    let f = brouillon(&pool, &s, c.id).await;
    let v =
        invoices::validate_invoice(&pool, s.company_id, f, Acteur::utilisateur(s.admin_user_id))
            .await
            .unwrap();
    let pose = lire(&pool, c.id).await;
    let audits = audits_maj(&pool, c.id).await;

    // Dévalidation.
    invoices::unvalidate(
        &pool,
        s.company_id,
        f,
        Acteur::utilisateur(s.admin_user_id),
        v.invoice.version,
    )
    .await
    .expect("dévalidation");
    let u = lire(&pool, c.id).await;
    assert!(u.is_client);
    assert_eq!(u.version, pose.version);
    assert_eq!(audits_maj(&pool, c.id).await, audits);

    // Suppression du brouillon.
    invoices::delete(&pool, s.company_id, f, s.admin_user_id)
        .await
        .expect("suppression");
    let d = lire(&pool, c.id).await;
    assert!(d.is_client);
    assert_eq!(d.version, pose.version);

    // Avoir sur une autre facture du contact.
    let g = brouillon(&pool, &s, c.id).await;
    invoices::validate_invoice(&pool, s.company_id, g, Acteur::utilisateur(s.admin_user_id))
        .await
        .unwrap();
    credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: g,
            date: jour(3, 12),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir");
    let a = lire(&pool, c.id).await;
    assert!(a.is_client);
    assert_eq!(a.version, pose.version);
    assert_eq!(audits_maj(&pool, c.id).await, audits);
}
