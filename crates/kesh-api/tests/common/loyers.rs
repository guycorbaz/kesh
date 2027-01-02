//! Le montage commun des tests des loyers (Epic 80) : une société, son serveur au
//! 24 décembre 2026, un immeuble, des baux, leurs factures préparées puis validées.
//!
//! Extrait de `lease_invoices_e2e.rs` (Stories 80-5a et 80-5a-bis) par la Story 80-5b, pour
//! `lease_invoices_pdf_e2e.rs`. Données inventées.

use super::tva::{Ctx, d, envoyer, forge_jwt, instant, setup_a, setup_avec_documents};
use std::path::Path;

use chrono::NaiveDate;
use kesh_core::leases::ChargesRegime;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::lease::{LeaseFields, LeaseWithAmounts, NewLease, NewLeaseAmount};
use kesh_db::repositories::{bank_accounts, leases};
use reqwest::Method;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

pub const PREPARER: &str = "/api/v1/leases/invoices/prepare";

/// L'instant où l'horloge du serveur est arrêtée : janvier 2027 est le dernier mois admis.
const MAINTENANT: &str = "2026-12-24T10:00:00Z";

/// Le montage : une société, son serveur au 24 décembre 2026, un immeuble, le compte
/// des loyers et un locataire à l'adresse complète.
pub struct M {
    pub c: Ctx,
    pub contact: i64,
    pub loyers: i64,
    pub immeuble: i64,
}

pub async fn inserer(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("{sql} : {e}"))
        .last_insert_id() as i64
}

pub async fn sql(pool: &MySqlPool, sql: &str) {
    inserer(pool, sql).await;
}

pub async fn locataire(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    inserer(
        pool,
        &format!(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, address_street, \
             address_building, address_postal_code, address_city, address_country) \
             VALUES ({company_id}, 'Personne', '{nom}', TRUE, 'Marktgasse', '28', '9400', \
             'Rorschach', 'CH')"
        ),
    )
    .await
}

pub async fn monter(pool: &MySqlPool) -> M {
    monter_sur(pool, setup_a(pool, Some(instant(MAINTENANT))).await).await
}

/// [`monter`], les documents émis dans le dossier `documents`, propre au test.
pub async fn monter_avec_documents(pool: &MySqlPool, documents: &Path) -> M {
    monter_sur(
        pool,
        setup_avec_documents(pool, instant(MAINTENANT), documents).await,
    )
    .await
}

/// Le montage des loyers sur le contexte `c`, et donc à **son** horloge : pour un test qui a
/// déjà monté sa société, comme ceux de la TVA.
pub async fn monter_sur(pool: &MySqlPool, c: Ctx) -> M {
    let id = c.seeded.company_id;
    let contact = locataire(pool, id, "Jean Exemple").await;
    let loyers = inserer(
        pool,
        &format!(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES ({id}, '3400', 'Loyers', 'Revenue')"
        ),
    )
    .await;
    let immeuble = inserer(
        pool,
        &format!("INSERT INTO buildings (company_id, name) VALUES ({id}, 'Lac 4')"),
    )
    .await;
    M {
        c,
        contact,
        loyers,
        immeuble,
    }
}

/// Un bail mensuel aux charges comprises, 1500 francs, dès le `debut`.
pub fn champs(m: &M, debut: NaiveDate) -> LeaseFields {
    LeaseFields {
        start_date: debut,
        fixed_term: false,
        end_date: None,
        due_terms: None,
        notice_months: None,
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
        amounts: vec![NewLeaseAmount {
            valid_from: debut,
            rent_amount: dec!(1500.00),
            charges_regime: ChargesRegime::Included,
            charges_amount: None,
        }],
        parties: Vec::new(),
    }
}

/// Crée un bail au locataire `contact`, sur un objet neuf au nom `objet`.
pub async fn bail_de(m: &M, contact: i64, objet: &str, fields: LeaseFields) -> LeaseWithAmounts {
    let unit_id = inserer(
        &m.c.pool,
        &format!(
            "INSERT INTO building_units (building_id, label) VALUES ({}, '{objet}')",
            m.immeuble
        ),
    )
    .await;
    let new = NewLease {
        company_id: m.c.seeded.company_id,
        contact_id: contact,
        unit_id,
        fields,
    };
    leases::create(
        &m.c.pool,
        Acteur::utilisateur(m.c.seeded.admin_user_id),
        new,
    )
    .await
    .unwrap()
}

pub async fn bail(m: &M, objet: &str, fields: LeaseFields) -> i64 {
    bail_de(m, m.contact, objet, fields).await.lease.id
}

/// Le bail ordinaire des tests : mensuel, dès le 1er janvier 2026.
pub async fn bail_mensuel(m: &M) -> i64 {
    bail(m, "Appartement 1", champs(m, d(2026, 1, 1))).await
}

pub async fn preparer(m: &M, mois: &str) -> Value {
    let (st, b) = envoyer(&m.c, Method::POST, PREPARER, json!({ "month": mois })).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// Le seul brouillon créé, sans refus.
pub fn accepte(b: &Value) -> &Value {
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    &b["accepted"][0]
}

/// Le brouillon du bail `id` dans un compte rendu qui peut porter d'autres refus.
pub fn accepte_de(b: &Value, id: i64) -> &Value {
    b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["leaseId"] == json!(id))
        .unwrap_or_else(|| panic!("bail {id} : {b}"))
}

/// Prépare le mois et rend la facture créée pour le bail `id`.
pub async fn facture_preparee(m: &M, mois: &str, id: i64) -> i64 {
    accepte_de(&preparer(m, mois).await, id)["invoiceId"]
        .as_i64()
        .unwrap()
}

/// Un trimestre civil, au loyer changé au deuxième mois de celui d'octobre.
pub fn trimestre(m: &M) -> LeaseFields {
    let mut f = champs(m, d(2026, 1, 1));
    f.billing_months = 3;
    f.amounts.push(NewLeaseAmount {
        valid_from: d(2026, 11, 1),
        rent_amount: dec!(1600.00),
        charges_regime: ChargesRegime::Included,
        charges_amount: None,
    });
    f
}

pub async fn valider_seule(m: &M, facture: i64) -> Value {
    let chemin = format!("/api/v1/invoices/{facture}/validate");
    let (st, b) = envoyer(&m.c, Method::POST, &chemin, json!({})).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// Annule par un avoir une facture validée.
pub async fn annuler_par_avoir(m: &M, facture: i64, date: &str) {
    let corps = json!({ "invoiceId": facture, "date": date });
    let (st, b) = envoyer(&m.c, Method::POST, "/api/v1/credit-notes", corps).await;
    assert_eq!(st, 201, "{b}");
}

pub async fn ville(m: &M, ville: &str) {
    sql(
        &m.c.pool,
        &format!(
            "UPDATE contacts SET address_city = '{ville}' WHERE id = {}",
            m.contact
        ),
    )
    .await;
}

/// `(nom, jeton, écrit)` : deux rôles et deux clés d'API de la société.
pub async fn jetons(m: &M) -> Vec<(&'static str, String, bool)> {
    let mut jetons = Vec::new();
    for (role, ecrit) in [("Consultation", false), ("Comptable", true)] {
        let id = inserer(
            &m.c.pool,
            &format!(
                "INSERT INTO users (username, password_hash, role, active, company_id) \
                 VALUES ('{role}', '{}', '{role}', TRUE, {})",
                kesh_db::test_fixtures::ADMIN_PASSWORD_HASH,
                m.c.seeded.company_id
            ),
        )
        .await;
        let jeton = forge_jwt(id, role, m.c.seeded.company_id);
        jetons.push((role, jeton, ecrit));
    }
    for (nom, droit, ecrit) in [("lecture", "read", false), ("ecriture", "read-write", true)] {
        let (_, cle) = super::audit_traces::create_key_via_http(
            &m.c.client,
            &m.c.base_url,
            &m.c.admin,
            nom,
            droit,
        )
        .await;
        jetons.push((nom, cle, ecrit));
    }
    jetons
}

/// Le jeton d'un comptable d'une autre société.
pub async fn autre_societe(pool: &MySqlPool) -> String {
    let autre = inserer(
        pool,
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR')",
    )
    .await;
    let comptable = inserer(
        pool,
        &format!(
            "INSERT INTO users (username, password_hash, role, active, company_id) \
             VALUES ('autre', '{}', 'Comptable', TRUE, {autre})",
            kesh_db::test_fixtures::ADMIN_PASSWORD_HASH
        ),
    )
    .await;
    forge_jwt(comptable, "Comptable", autre)
}

pub async fn archiver(m: &M, bail: i64) {
    sql(
        &m.c.pool,
        &format!("UPDATE leases SET active = FALSE WHERE id = {bail}"),
    )
    .await;
}

/// Une facture faite à la main, à une ligne : `(date, échéance, contact, compte)`.
pub async fn facture_a_la_main(
    m: &M,
    (date, echeance): (&str, Option<&str>),
    contact: i64,
    compte: Option<i64>,
) -> i64 {
    let c = m.c.seeded.company_id;
    let echeance = echeance.map_or("NULL".into(), |e| format!("'{e}'"));
    let id = inserer(
        &m.c.pool,
        &format!(
            "INSERT INTO invoices (company_id, contact_id, date, due_date) \
             VALUES ({c}, {contact}, '{date}', {echeance})"
        ),
    )
    .await;
    ligne_a_la_main(m, id, 0, "priced", compte).await;
    id
}

pub async fn ligne_a_la_main(m: &M, facture: i64, position: i32, genre: &str, compte: Option<i64>) {
    let compte = compte.map_or("NULL".into(), |c| c.to_string());
    let quantite = i32::from(genre == "priced");
    sql(
        &m.c.pool,
        &format!(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
             vat_rate, line_total, revenue_account_id, line_type) \
             VALUES ({facture}, {position}, 'x', {quantite}, 0, 0, 0, {compte}, '{genre}')"
        ),
    )
    .await;
}

/// Le compte bancaire de la société, sans lequel aucun PDF ne se rend.
pub async fn compte_bancaire(m: &M, qr_iban: Option<&str>) {
    let banque = NewBankAccount {
        company_id: m.c.seeded.company_id,
        bank_name: "Banque Exemple".into(),
        iban: "CH9300762011623852957".into(),
        qr_iban: qr_iban.map(Into::into),
        is_primary: true,
    };
    bank_accounts::upsert_primary(&m.c.pool, banque)
        .await
        .unwrap();
}

/// Le corps d'un `PUT` qui reprend la facture telle qu'elle est.
pub fn corps_put(f: &Value) -> Value {
    let lignes: Vec<Value> = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            json!({
                "description": l["description"], "quantity": l["quantity"],
                "unitPrice": l["unitPrice"], "vatRate": l["vatRate"],
                "revenueAccountId": l["revenueAccountId"], "lineType": l["lineType"],
                "vatCodeId": l["vatCodeId"], "priceType": l["priceType"],
            })
        })
        .collect();
    json!({
        "contactId": f["contactId"], "date": f["date"], "dueDate": f["dueDate"],
        "paymentTerms": f["paymentTerms"], "projectId": f["projectId"],
        "version": f["version"], "lines": lignes,
    })
}
