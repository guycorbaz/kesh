//! Story 72-6a (#2083) — un contact client qui a des factures émises le reste :
//! la garde de `contacts::update` (AC 1 à 5, 16) et les décomptes de
//! `invoices::count_issued_by_contact(s)` (AC 2, 8).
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
            is_supplier: false,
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

/// Le payload d'une modification qui ne change que `is_client` et le téléphone.
fn changes(c: &Contact, is_client: bool, phone: Option<&str>) -> ContactUpdate {
    ContactUpdate {
        contact_type: c.contact_type,
        name: c.name.clone(),
        first_name: c.first_name.clone(),
        last_name: c.last_name.clone(),
        is_client,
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

async fn brouillon(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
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
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100),
                vat_rate: Decimal::ZERO,
            }],
        },
    )
    .await
    .expect("facture")
    .0
    .id
}

async fn facture(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
    let id = brouillon(pool, s, contact_id).await;
    invoices::validate_invoice(pool, s.company_id, id, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("validation");
    id
}

/// Une facture validée, puis annulée par l'émission d'un avoir.
async fn facture_avoir(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
    let id = facture(pool, s, contact_id).await;
    credit_notes::create_credit_note(
        pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: id,
            date: jour(3, 12),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir");
    id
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

/// Une seconde société, vide, pour les lignes « d'une autre société ».
async fn autre_societe(pool: &MySqlPool) -> i64 {
    sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre Société SA', 'Rue 2\n1200 Genève', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .expect("société")
    .last_insert_id() as i64
}

// AC 1
#[sqlx::test(migrations = "./test-schema")]
async fn decocher_un_client_a_facture_validee_est_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    facture(&pool, &s, c.id).await;
    let audits = audits_maj(&pool, c.id).await;

    let r = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await;
    assert!(
        matches!(r, Err(DbError::ContactClientHasInvoices { count: 1 })),
        "{r:?}"
    );
    let apres = lire(&pool, c.id).await;
    assert!(apres.is_client);
    assert_eq!(apres.version, c.version);
    assert_eq!(audits_maj(&pool, c.id).await, audits, "aucun audit écrit");
}

// AC 2
#[sqlx::test(migrations = "./test-schema")]
async fn ce_qui_compte_comme_facture_emise(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let autre = contact(&pool, &s, "Martin Sàrl", true).await;
    let f1 = facture(&pool, &s, c.id).await;
    let f2 = facture(&pool, &s, c.id).await;
    sqlx::query("UPDATE invoices SET paid_at = '2026-03-20 10:00:00' WHERE id = ?")
        .bind(f2)
        .execute(&pool)
        .await
        .unwrap();
    facture_avoir(&pool, &s, c.id).await;
    // Ne comptent pas : un brouillon, la facture d'un autre contact, la facture
    // d'une autre société portant le même `contact_id` (SQL brut : le schéma le
    // permet), une annulée sans avoir émis.
    brouillon(&pool, &s, c.id).await;
    facture(&pool, &s, autre.id).await;
    let b = company_b_invoice(&pool, &s, c.id).await;
    let sans_avoir = facture(&pool, &s, c.id).await;
    sqlx::query("UPDATE invoices SET status = 'cancelled' WHERE id = ?")
        .bind(sans_avoir)
        .execute(&pool)
        .await
        .unwrap();
    let _ = (f1, b);

    let r = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await;
    assert!(
        matches!(r, Err(DbError::ContactClientHasInvoices { count: 3 })),
        "{r:?}"
    );
    assert_eq!(
        invoices::count_issued_by_contact(&pool, s.company_id, c.id)
            .await
            .unwrap(),
        3
    );
}

/// La facture, validée, d'une autre société qui vise le contact `contact_id`.
async fn company_b_invoice(pool: &MySqlPool, s: &SeededCompany, contact_id: i64) -> i64 {
    let id = facture(pool, s, contact_id).await;
    let b = autre_societe(pool).await;
    sqlx::query("UPDATE invoices SET company_id = ? WHERE id = ?")
        .bind(b)
        .bind(id)
        .execute(pool)
        .await
        .expect("facture de l'autre société");
    id
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_seule_facture_annulee_par_avoir_garde_le_client(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    facture_avoir(&pool, &s, c.id).await;
    let r = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await;
    assert!(
        matches!(r, Err(DbError::ContactClientHasInvoices { count: 1 })),
        "{r:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn brouillons_et_autres_societes_ne_gardent_pas_le_client(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    brouillon(&pool, &s, c.id).await;
    company_b_invoice(&pool, &s, c.id).await;
    let r = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await
    .expect("décoche permise");
    assert!(!r.is_client);
    assert_eq!(r.version, c.version + 1);
}

// AC 3
#[sqlx::test(migrations = "./test-schema")]
async fn apres_devalidation_le_contact_se_decoche(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let f = facture(&pool, &s, c.id).await;
    let v: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(f)
        .fetch_one(&pool)
        .await
        .unwrap();
    invoices::unvalidate(
        &pool,
        s.company_id,
        f,
        Acteur::utilisateur(s.admin_user_id),
        v,
    )
    .await
    .expect("dévalidation");
    let r = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await
    .expect("décoche permise");
    assert!(!r.is_client);
}

// AC 4, 16
#[sqlx::test(migrations = "./test-schema")]
async fn la_garde_ne_porte_que_sur_la_decoche(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Un contact décoché avant la 72-6, qui a des factures.
    // Story 72-6b : valider pose le rôle ; on le défait en SQL brut pour fabriquer
    // l'état d'avant la 72-6 (et on relit la `version`).
    let non_client = contact(&pool, &s, "Ancien SA", false).await;
    facture(&pool, &s, non_client.id).await;
    sqlx::query("UPDATE contacts SET is_client = FALSE WHERE id = ?")
        .bind(non_client.id)
        .execute(&pool)
        .await
        .unwrap();
    let non_client = lire(&pool, non_client.id).await;
    let n = contacts::update(
        &pool,
        non_client.id,
        non_client.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&non_client, false, Some("+41 21 555 00 00")),
    )
    .await
    .expect("modifier le téléphone d'un non-client à factures");
    assert!(!n.is_client);
    let n2 = contacts::update(
        &pool,
        n.id,
        n.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&n, true, Some("+41 21 555 00 00")),
    )
    .await
    .expect("recocher");
    assert!(n2.is_client);

    // Un client à factures dont on change le téléphone en gardant le rôle.
    let r = contacts::update(
        &pool,
        n2.id,
        n2.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(&n2, true, Some("+41 21 555 11 11")),
    )
    .await
    .expect("téléphone changé, rôle gardé");
    assert!(r.is_client);
    assert_eq!(r.phone.as_deref(), Some("+41 21 555 11 11"));
}

// AC 5
#[sqlx::test(migrations = "./test-schema")]
async fn ordre_des_refus(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contact(&pool, &s, "Dupont SA", true).await;
    facture(&pool, &s, c.id).await;
    let r = contacts::update(
        &pool,
        c.id,
        c.version + 1,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await;
    assert!(matches!(r, Err(DbError::OptimisticLockConflict)), "{r:?}");

    contacts::archive(&pool, c.id, c.version, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("archivage");
    let r = contacts::update(
        &pool,
        c.id,
        c.version + 1,
        Acteur::utilisateur(s.admin_user_id),
        changes(&c, false, None),
    )
    .await;
    assert!(
        matches!(r, Err(DbError::IllegalStateTransition(_))),
        "{r:?}"
    );
}

// AC 8 (dépôt)
#[sqlx::test(migrations = "./test-schema")]
async fn decompte_groupe_une_requete_une_table(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = contact(&pool, &s, "A SA", true).await;
    let b = contact(&pool, &s, "B SA", true).await;
    let sans = contact(&pool, &s, "C SA", true).await;
    facture(&pool, &s, a.id).await;
    facture_avoir(&pool, &s, a.id).await;
    brouillon(&pool, &s, b.id).await;
    // L'autre société vise le contact `a` : ne compte pas (M7).
    company_b_invoice(&pool, &s, a.id).await;

    let m = invoices::count_issued_by_contacts(&pool, s.company_id, &[a.id, b.id, sans.id])
        .await
        .unwrap();
    assert_eq!(m[&a.id], 2);
    assert_eq!(m[&b.id], 0);
    assert_eq!(m[&sans.id], 0);
    assert!(
        invoices::count_issued_by_contacts(&pool, s.company_id, &[])
            .await
            .unwrap()
            .is_empty()
    );
}
