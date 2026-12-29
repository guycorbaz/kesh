//! Story 116-1 (#223) — faire d'une facture ordinaire une facture de bail.
//!
//! Écrit en SQL direct, chacune avec son bail et son objet : ces tests jugent le
//! **règlement** d'un loyer, non sa création (`invoices::create_for_lease`,
//! éprouvée par `lease_invoices_repository.rs`).
//!
//! Inclus par `#[path = "support/loyer.rs"]` : chaque binaire de test compile sa
//! propre copie, d'où l'`allow(dead_code)`.
#![allow(dead_code)]

use sqlx::MySqlPool;

/// Lie la facture `invoice_id` à un bail neuf ; `genre` : `rent` ou `statement`.
pub async fn lier_a_un_bail(pool: &MySqlPool, invoice_id: i64, genre: &str) {
    let (company_id, contact_id): (i64, i64) =
        sqlx::query_as("SELECT company_id, contact_id FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(pool)
            .await
            .expect("facture");
    let produit: Option<i64> = sqlx::query_scalar(
        "SELECT MIN(id) FROM accounts WHERE company_id = ? AND account_type = 'Revenue'",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .expect("compte de produit");
    let produit = match produit {
        Some(id) => id,
        None => sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES (?, '3600', 'Loyers', 'Revenue')",
        )
        .bind(company_id)
        .execute(pool)
        .await
        .expect("compte de loyers")
        .last_insert_id() as i64,
    };
    let immeuble = sqlx::query("INSERT INTO buildings (company_id, name) VALUES (?, ?)")
        .bind(company_id)
        .bind(format!("Immeuble {invoice_id}"))
        .execute(pool)
        .await
        .expect("immeuble")
        .last_insert_id();
    let objet =
        sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, 'Appartement')")
            .bind(immeuble)
            .execute(pool)
            .await
            .expect("objet")
            .last_insert_id();
    let bail = sqlx::query(
        "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
         VALUES (?, ?, ?, '2020-01-01', ?)",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(objet)
    .bind(produit)
    .execute(pool)
    .await
    .expect("bail")
    .last_insert_id();
    sqlx::query(
        "UPDATE invoices SET lease_id = ?, lease_kind = ?, \
         lease_period_start = date, lease_period_end = LAST_DAY(date) WHERE id = ?",
    )
    .bind(bail)
    .bind(genre)
    .bind(invoice_id)
    .execute(pool)
    .await
    .expect("lien au bail");
}

/// La facture devient un loyer sans TVA.
pub async fn en_loyer(pool: &MySqlPool, invoice_id: i64) {
    lier_a_un_bail(pool, invoice_id, "rent").await;
}

/// La facture devient un loyer **soumis** à la TVA, jugé sur le code de sa ligne :
/// ses lignes portent un code de vente imposable. Leur taux, lui, reste celui du
/// montage : le montant dû ne bouge pas, seul le code distingue ce loyer.
pub async fn en_loyer_imposable(pool: &MySqlPool, invoice_id: i64) {
    en_loyer(pool, invoice_id).await;
    coder_les_lignes(pool, invoice_id, "TLOYI", None, Some("normal")).await;
}

/// La facture devient un loyer **exonéré**, codé hors de l'impôt : un code sans
/// catégorie de taux.
pub async fn en_loyer_exonere_code(pool: &MySqlPool, invoice_id: i64) {
    en_loyer(pool, invoice_id).await;
    coder_les_lignes(pool, invoice_id, "TLOYE", Some(230), None).await;
}

async fn coder_les_lignes(
    pool: &MySqlPool,
    invoice_id: i64,
    code: &str,
    chiffre: Option<i16>,
    categorie: Option<&str>,
) {
    sqlx::query(
        "INSERT IGNORE INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective) SELECT company_id, ?, 'Code fictif', 'sale', ?, ?, TRUE \
         FROM invoices WHERE id = ?",
    )
    .bind(code)
    .bind(chiffre)
    .bind(categorie)
    .bind(invoice_id)
    .execute(pool)
    .await
    .expect("code TVA");
    sqlx::query(
        "UPDATE invoice_lines l JOIN invoices i ON i.id = l.invoice_id \
         JOIN vat_codes v ON v.company_id = i.company_id AND v.code = ? \
         SET l.vat_code_id = v.id WHERE i.id = ?",
    )
    .bind(code)
    .bind(invoice_id)
    .execute(pool)
    .await
    .expect("lignes codées");
}
