//! Story 85-2 (AC-1, AC-11) — les colonnes et les contraintes de la migration
//! `20261216000001_vat_documents`, éprouvées en SQL direct sur le schéma de test
//! (le squash, tenu égal au schéma des migrations par `test_schema_guard.rs`) :
//!
//! - les dix-sept colonnes : type, nullabilité, défaut ;
//! - les quatre clés étrangères vers `vat_codes` (`ON DELETE RESTRICT`) ;
//! - chaque `CHECK` neuf refuse sa valeur hors liste, à l'octet (`BINARY`) :
//!   `price_type`, `vat_rounding`, `supply_country` (`'ch'` refusé),
//!   `vat_amount`, `declared_base_amount`, `price_display`,
//!   `default_product_price_type` ;
//! - une ligne non chiffrée ne porte pas de code TVA
//!   (`chk_*_unpriced_no_vat_code`), une ligne chiffrée si.
//!
//! Fixtures fictives.

use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use sqlx::MySqlPool;

/// Les dix-sept colonnes : (table, colonne, type de colonne, nullable, défaut).
const COLONNES: &[(&str, &str, &str, bool, Option<&str>)] = &[
    ("products", "vat_code_id", "bigint(20)", true, None),
    ("products", "price_type", "varchar(8)", false, Some("'net'")),
    ("invoice_lines", "vat_code_id", "bigint(20)", true, None),
    (
        "invoice_lines",
        "price_type",
        "varchar(8)",
        false,
        Some("'net'"),
    ),
    ("credit_note_lines", "vat_code_id", "bigint(20)", true, None),
    (
        "credit_note_lines",
        "price_type",
        "varchar(8)",
        false,
        Some("'net'"),
    ),
    (
        "invoices",
        "vat_rounding",
        "varchar(10)",
        false,
        Some("'per_line'"),
    ),
    ("invoices", "supply_country", "char(2)", true, None),
    ("invoices", "customer_vat_number", "varchar(32)", true, None),
    (
        "credit_notes",
        "vat_rounding",
        "varchar(10)",
        false,
        Some("'per_line'"),
    ),
    (
        "supplier_invoices",
        "prices_include_vat",
        "tinyint(1)",
        false,
        Some("0"),
    ),
    (
        "supplier_invoice_lines",
        "vat_code_id",
        "bigint(20)",
        true,
        None,
    ),
    (
        "supplier_invoice_lines",
        "vat_amount",
        "decimal(19,4)",
        true,
        None,
    ),
    (
        "supplier_invoice_lines",
        "declared_base_amount",
        "decimal(19,4)",
        true,
        None,
    ),
    ("contacts", "vat_number", "varchar(32)", true, None),
    (
        "company_invoice_settings",
        "default_product_price_type",
        "varchar(8)",
        false,
        Some("'net'"),
    ),
    (
        "company_invoice_settings",
        "price_display",
        "varchar(8)",
        false,
        Some("'net'"),
    ),
];

/// Les quatre clés étrangères vers `vat_codes` : (table, nom de la contrainte).
const CLES: &[(&str, &str)] = &[
    ("products", "fk_products_vat_code"),
    ("invoice_lines", "fk_invoice_lines_vat_code"),
    ("credit_note_lines", "fk_credit_note_lines_vat_code"),
    (
        "supplier_invoice_lines",
        "fk_supplier_invoice_lines_vat_code",
    ),
];

/// Code TVA minimal de la société ; rend son identifiant.
async fn code_tva(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, ?, 'Libellé', 'sale', 'normal', TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne de chaque table touchée, posée en SQL brut (colonnes neuves à
/// leur défaut).
struct Pieces {
    product: i64,
    contact: i64,
    invoice: i64,
    invoice_line: i64,
    comment_line: i64,
    credit_note: i64,
    credit_note_line: i64,
    supplier_invoice: i64,
    supplier_line: i64,
}

async fn inserer(pool: &MySqlPool, sql: &str, binds: &[i64]) -> i64 {
    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql));
    for b in binds {
        q = q.bind(*b);
    }
    q.execute(pool).await.unwrap().last_insert_id() as i64
}

async fn pieces(pool: &MySqlPool, s: &SeededCompany) -> Pieces {
    let c = s.company_id;
    let product = inserer(
        pool,
        "INSERT INTO products (company_id, name, unit_price, vat_rate) \
         VALUES (?, 'Conseil', 150.00, 8.10)",
        &[c],
    )
    .await;
    let contact = inserer(
        pool,
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Client SA', TRUE, TRUE)",
        &[c],
    )
    .await;
    let invoice = inserer(
        pool,
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount) \
         VALUES (?, ?, 'draft', '2026-03-20', 150.00)",
        &[c, contact],
    )
    .await;
    let invoice_line = inserer(
        pool,
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
         vat_rate, line_total) VALUES (?, 0, 'Conseil', 1, 150.00, 8.10, 150.00)",
        &[invoice],
    )
    .await;
    let comment_line = inserer(
        pool,
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
         vat_rate, line_total, line_type) VALUES (?, 1, 'Merci', 0, 0, 0, 0, 'comment')",
        &[invoice],
    )
    .await;
    let entry = inserer(
        pool,
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, '2026-03-15', 'Ventes', 'Avoir')",
        &[c, s.fiscal_year_id],
    )
    .await;
    let annulee = inserer(
        pool,
        "INSERT INTO invoices (company_id, contact_id, status, date, total_amount) \
         VALUES (?, ?, 'cancelled', '2026-03-10', 100.00)",
        &[c, contact],
    )
    .await;
    let credit_note = inserer(
        pool,
        "INSERT INTO credit_notes (company_id, contact_id, invoice_id, credit_note_number, \
         status, date, total_amount, journal_entry_id) \
         VALUES (?, ?, ?, 'AV-2026-001', 'issued', '2026-03-15', 100.00, ?)",
        &[c, contact, annulee, entry],
    )
    .await;
    let credit_note_line = inserer(
        pool,
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
         unit_price, vat_rate, line_total) VALUES (?, 0, 'Conseil', 1, 100.00, 8.10, 100.00)",
        &[credit_note],
    )
    .await;
    let supplier_invoice = inserer(
        pool,
        "INSERT INTO supplier_invoices (company_id, contact_id, status, invoice_date, \
         total_amount) VALUES (?, ?, 'draft', '2026-03-05', 108.10)",
        &[c, contact],
    )
    .await;
    let supplier_line = inserer(
        pool,
        "INSERT INTO supplier_invoice_lines (supplier_invoice_id, position, description, \
         quantity, unit_price, vat_rate, line_total, expense_account_id) \
         VALUES (?, 0, 'Fournitures', 1, 100.00, 8.10, 100.00, ?)",
        &[supplier_invoice, s.accounts["4000"]],
    )
    .await;
    Pieces {
        product,
        contact,
        invoice,
        invoice_line,
        comment_line,
        credit_note,
        credit_note_line,
        supplier_invoice,
        supplier_line,
    }
}

/// Une mise à jour d'une seule colonne ; rend le message d'erreur s'il y en a.
async fn poser(
    pool: &MySqlPool,
    table: &str,
    colonne: &str,
    valeur: &str,
    cle: &str,
    id: i64,
) -> Result<(), String> {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET {colonne} = {valeur} WHERE {cle} = ?"
    )))
    .bind(id)
    .execute(pool)
    .await
    .map(|_| ())
    .map_err(|e| e.to_string())
}

fn refuse(r: Result<(), String>, contrainte: &str, cas: &str) {
    match r {
        Err(e) => assert!(
            e.contains(contrainte),
            "{cas} : attendu {contrainte}, reçu : {e}"
        ),
        Ok(()) => panic!("{cas} : attendu le refus de {contrainte}"),
    }
}

fn admet(r: Result<(), String>, cas: &str) {
    if let Err(e) = r {
        panic!("{cas} : attendu admis, reçu : {e}");
    }
}

/// AC-11 `migration_vat_documents_colonnes_et_contraintes` — colonnes, types,
/// défauts, clés étrangères et `CHECK` (valeurs hors liste refusées, M1 et M4).
#[sqlx::test(migrations = "./test-schema")]
async fn migration_vat_documents_colonnes_et_contraintes(pool: MySqlPool) {
    // Colonnes : type, nullabilité, défaut.
    for (table, colonne, type_attendu, nullable, defaut) in COLONNES {
        let ligne: Option<(String, String, Option<String>)> = sqlx::query_as(
            "SELECT CAST(COLUMN_TYPE AS CHAR), CAST(IS_NULLABLE AS CHAR), \
             CAST(COLUMN_DEFAULT AS CHAR) FROM information_schema.COLUMNS \
             WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND COLUMN_NAME = ?",
        )
        .bind(table)
        .bind(colonne)
        .fetch_optional(&pool)
        .await
        .unwrap();
        let (type_colonne, is_nullable, defaut_lu) =
            ligne.unwrap_or_else(|| panic!("{table}.{colonne} absente du schéma"));
        assert_eq!(type_colonne, *type_attendu, "{table}.{colonne} : type");
        assert_eq!(
            is_nullable == "YES",
            *nullable,
            "{table}.{colonne} : nullabilité"
        );
        // MariaDB rend `NULL` (texte) pour le défaut d'une colonne nullable
        // sans défaut explicite.
        let defaut_lu = defaut_lu.filter(|d| d != "NULL");
        assert_eq!(defaut_lu.as_deref(), *defaut, "{table}.{colonne} : défaut");
    }
    assert_eq!(COLONNES.len(), 17, "les dix-sept colonnes de l'AC-1");

    // Clés étrangères vers vat_codes, ON DELETE RESTRICT.
    for (table, nom) in CLES {
        let regle: Option<(String, String)> = sqlx::query_as(
            "SELECT CAST(REFERENCED_TABLE_NAME AS CHAR), CAST(DELETE_RULE AS CHAR) \
             FROM information_schema.REFERENTIAL_CONSTRAINTS \
             WHERE CONSTRAINT_SCHEMA = DATABASE() AND TABLE_NAME = ? AND CONSTRAINT_NAME = ?",
        )
        .bind(table)
        .bind(nom)
        .fetch_optional(&pool)
        .await
        .unwrap();
        assert_eq!(
            regle,
            Some(("vat_codes".to_string(), "RESTRICT".to_string())),
            "{table} : {nom}"
        );
    }

    let s = seed_accounting_company(&pool).await.unwrap();
    let p = pieces(&pool, &s).await;
    let c = s.company_id;

    // CHECK : valeurs hors liste refusées (M1), casse comprise (BINARY).
    let refus: &[(&str, &str, &str, &str, i64, &str)] = &[
        (
            "products",
            "price_type",
            "'brut'",
            "id",
            p.product,
            "chk_products_price_type",
        ),
        (
            "products",
            "price_type",
            "'NET'",
            "id",
            p.product,
            "chk_products_price_type",
        ),
        (
            "invoice_lines",
            "price_type",
            "'brut'",
            "id",
            p.invoice_line,
            "chk_invoice_lines_price_type",
        ),
        (
            "credit_note_lines",
            "price_type",
            "'Gross'",
            "id",
            p.credit_note_line,
            "chk_credit_note_lines_price_type",
        ),
        (
            "invoices",
            "vat_rounding",
            "'x'",
            "id",
            p.invoice,
            "chk_invoices_vat_rounding",
        ),
        (
            "invoices",
            "vat_rounding",
            "'PER_LINE'",
            "id",
            p.invoice,
            "chk_invoices_vat_rounding",
        ),
        (
            "credit_notes",
            "vat_rounding",
            "'x'",
            "id",
            p.credit_note,
            "chk_credit_notes_vat_rounding",
        ),
        // M4 : sans BINARY, 'ch' passerait sous utf8mb4_unicode_ci.
        (
            "invoices",
            "supply_country",
            "'ch'",
            "id",
            p.invoice,
            "chk_invoices_supply_country",
        ),
        (
            "invoices",
            "supply_country",
            "'C1'",
            "id",
            p.invoice,
            "chk_invoices_supply_country",
        ),
        (
            "supplier_invoice_lines",
            "vat_amount",
            "-1",
            "id",
            p.supplier_line,
            "chk_supplier_invoice_lines_vat_amount",
        ),
        (
            "supplier_invoice_lines",
            "declared_base_amount",
            "0",
            "id",
            p.supplier_line,
            "chk_supplier_invoice_lines_declared_base",
        ),
        (
            "company_invoice_settings",
            "price_display",
            "'brut'",
            "company_id",
            c,
            "chk_cis_price_display",
        ),
        (
            "company_invoice_settings",
            "default_product_price_type",
            "'x'",
            "company_id",
            c,
            "chk_cis_default_product_price_type",
        ),
    ];
    for (table, colonne, valeur, cle, id, contrainte) in refus {
        refuse(
            poser(&pool, table, colonne, valeur, cle, *id).await,
            contrainte,
            &format!("{table}.{colonne} = {valeur}"),
        );
    }

    // Les valeurs déclarées passent toutes (principe 7 : `gross` et
    // `per_rate` admis dès la migration).
    let admis: &[(&str, &str, &str, &str, i64)] = &[
        ("products", "price_type", "'gross'", "id", p.product),
        (
            "invoice_lines",
            "price_type",
            "'gross'",
            "id",
            p.invoice_line,
        ),
        (
            "credit_note_lines",
            "price_type",
            "'gross'",
            "id",
            p.credit_note_line,
        ),
        ("invoices", "vat_rounding", "'per_rate'", "id", p.invoice),
        (
            "credit_notes",
            "vat_rounding",
            "'per_rate'",
            "id",
            p.credit_note,
        ),
        ("invoices", "supply_country", "'DE'", "id", p.invoice),
        (
            "invoices",
            "customer_vat_number",
            "'DE123456789'",
            "id",
            p.invoice,
        ),
        (
            "supplier_invoices",
            "prices_include_vat",
            "1",
            "id",
            p.supplier_invoice,
        ),
        (
            "supplier_invoice_lines",
            "vat_amount",
            "0",
            "id",
            p.supplier_line,
        ),
        (
            "supplier_invoice_lines",
            "declared_base_amount",
            "500.00",
            "id",
            p.supplier_line,
        ),
        (
            "contacts",
            "vat_number",
            "'CHE-109.322.551 MWST'",
            "id",
            p.contact,
        ),
        (
            "company_invoice_settings",
            "price_display",
            "'gross'",
            "company_id",
            c,
        ),
        (
            "company_invoice_settings",
            "default_product_price_type",
            "'gross'",
            "company_id",
            c,
        ),
    ];
    for (table, colonne, valeur, cle, id) in admis {
        admet(
            poser(&pool, table, colonne, valeur, cle, *id).await,
            &format!("{table}.{colonne} = {valeur}"),
        );
    }

    // Clé étrangère : un code inexistant est refusé sur chacune des quatre
    // tables ; un code existant passe.
    let code = code_tva(&pool, c, "V81").await;
    for (table, nom, id) in [
        ("products", "fk_products_vat_code", p.product),
        ("invoice_lines", "fk_invoice_lines_vat_code", p.invoice_line),
        (
            "credit_note_lines",
            "fk_credit_note_lines_vat_code",
            p.credit_note_line,
        ),
        (
            "supplier_invoice_lines",
            "fk_supplier_invoice_lines_vat_code",
            p.supplier_line,
        ),
    ] {
        refuse(
            poser(&pool, table, "vat_code_id", "999999", "id", id).await,
            nom,
            &format!("{table}.vat_code_id inexistant"),
        );
        admet(
            poser(&pool, table, "vat_code_id", &code.to_string(), "id", id).await,
            &format!("{table}.vat_code_id existant"),
        );
    }
    // ON DELETE RESTRICT : le code porté ne se supprime pas.
    let suppression = sqlx::query("DELETE FROM vat_codes WHERE id = ?")
        .bind(code)
        .execute(&pool)
        .await;
    assert!(suppression.is_err(), "un code porté ne se supprime pas");
}

/// AC-11 `ligne_non_chiffree_sans_code` — une ligne de commentaire (facture
/// ou avoir) qui porterait un code TVA est refusée par la contrainte neuve ;
/// `chk_*_unpriced_neutral`, inchangée, ne s'y oppose pas seule.
#[sqlx::test(migrations = "./test-schema")]
async fn ligne_non_chiffree_sans_code(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let p = pieces(&pool, &s).await;
    let code = code_tva(&pool, s.company_id, "V81").await;

    refuse(
        poser(
            &pool,
            "invoice_lines",
            "vat_code_id",
            &code.to_string(),
            "id",
            p.comment_line,
        )
        .await,
        "chk_invoice_lines_unpriced_no_vat_code",
        "commentaire de facture avec un code",
    );
    // L'insertion directe d'un commentaire codé est refusée de même.
    let r = sqlx::query(
        "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
         vat_rate, line_total, line_type, vat_code_id) \
         VALUES (?, 2, 'Titre', 0, 0, 0, 0, 'heading', ?)",
    )
    .bind(p.invoice)
    .bind(code)
    .execute(&pool)
    .await
    .map(|_| ())
    .map_err(|e| e.to_string());
    refuse(
        r,
        "chk_invoice_lines_unpriced_no_vat_code",
        "titre de facture inséré avec un code",
    );

    let r = sqlx::query(
        "INSERT INTO credit_note_lines (credit_note_id, position, description, quantity, \
         unit_price, vat_rate, line_total, line_type, vat_code_id) \
         VALUES (?, 1, 'Merci', 0, 0, 0, 0, 'comment', ?)",
    )
    .bind(p.credit_note)
    .bind(code)
    .execute(&pool)
    .await
    .map(|_| ())
    .map_err(|e| e.to_string());
    refuse(
        r,
        "chk_credit_note_lines_unpriced_no_vat_code",
        "commentaire d'avoir avec un code",
    );

    // Sans code, le commentaire passe ; la ligne chiffrée porte le code.
    admet(
        poser(
            &pool,
            "invoice_lines",
            "vat_code_id",
            "NULL",
            "id",
            p.comment_line,
        )
        .await,
        "commentaire sans code",
    );
    admet(
        poser(
            &pool,
            "invoice_lines",
            "vat_code_id",
            &code.to_string(),
            "id",
            p.invoice_line,
        )
        .await,
        "ligne chiffrée avec un code",
    );
}
