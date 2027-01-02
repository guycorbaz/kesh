//! Story 85-3 (AC-6) — les `EXPLAIN` du miroir SQL du pied, **avant/après** :
//! une liste de factures (forme jointe `lt`), la balance âgée (reste dû joint) et
//! le reste dû scalaire (`amount_due_scalar_sql`). Relevé, non assertion : le test
//! est `#[ignore]` et s'exécute à la main (`--run-ignored only --no-capture`) ; ses
//! sorties sont reportées au Dev Agent Record de la fiche.
//!
//! Les formes « avant » sont les constantes de la livraison de 85-2, recopiées ici
//! telles quelles (aucune n'est plus servie).
//!
//! Pré-requis : MariaDB démarré.

use chrono::NaiveDate;
use kesh_core::accounting::VatRounding;
use kesh_db::entities::{Acteur, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::invoice_settlements::{
    INVOICE_AMOUNT_DUE_DERIVED_SQL, amount_due_derived_joins, amount_due_scalar_sql,
};
use kesh_db::repositories::invoices::{
    self, INVOICE_TTC_DERIVED_JOIN_SQL, INVOICE_TTC_DERIVED_SQL,
};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal_macros::dec;
use sqlx::{MySqlPool, Row};

const AVANT_TTC_DERIVED_JOIN: &str = "LEFT JOIN (SELECT invoice_id, SUM(line_total + ROUND(line_total * vat_rate / 100, 2)) AS ttc FROM invoice_lines GROUP BY invoice_id) lt ON lt.invoice_id = i.id";
const AVANT_TTC_SUBQUERY: &str = "((SELECT COALESCE(SUM(l.line_total + ROUND(l.line_total * l.vat_rate / 100, 2)), 0) FROM invoice_lines l WHERE l.invoice_id = i.id) + i.rounding_amount)";

async fn explain(pool: &MySqlPool, titre: &str, sql: &str, company_id: i64) {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN {sql}")))
        .bind(company_id)
        .fetch_all(pool)
        .await
        .unwrap_or_else(|e| panic!("{titre} : {e}\n{sql}"));
    println!("=== {titre}");
    for r in rows {
        let mut cols = Vec::new();
        for i in 0..r.len() {
            let v = r
                .try_get::<Option<String>, _>(i)
                .map(|o| o.unwrap_or_else(|| "NULL".into()))
                .or_else(|_| r.try_get::<Option<i64>, _>(i).map(|o| format!("{o:?}")))
                .or_else(|_| r.try_get::<Option<u64>, _>(i).map(|o| format!("{o:?}")))
                .unwrap_or_else(|_| "?".into());
            cols.push(v);
        }
        println!("{}", cols.join(" | "));
    }
}

#[sqlx::test(migrations = "./test-schema")]
#[ignore = "relevé EXPLAIN de la Story 85-3, lancé à la main"]
async fn explain_du_miroir_sql(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact_id: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client Explain', TRUE)",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    for k in 0..120 {
        invoices::create(
            &pool,
            Acteur::utilisateur(seeded.admin_user_id),
            NewInvoice {
                vat_rounding: if k % 2 == 0 {
                    VatRounding::PerRate
                } else {
                    VatRounding::PerLine
                },
                reverse_charge: None,
                company_id: seeded.company_id,
                contact_id,
                date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
                due_date: None,
                payment_terms: None,
                project_id: None,
                lines: [dec!(8.10), dec!(2.60), dec!(8.10), dec!(0)]
                    .iter()
                    .map(|t| NewInvoiceLine {
                        vat_code_id: None,
                        price_type: Default::default(),
                        revenue_account_id: None,
                        line_type: kesh_db::entities::LineType::Priced,
                        description: "x".into(),
                        quantity: dec!(1),
                        unit_price: dec!(4.995),
                        vat_rate: *t,
                    })
                    .collect(),
            },
        )
        .await
        .unwrap();
    }
    for t in [
        "invoices",
        "invoice_lines",
        "credit_notes",
        "credit_note_lines",
        "invoice_settlements",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!("ANALYZE TABLE {t}")))
            .execute(&pool)
            .await
            .unwrap();
    }
    let liste = |join: &str, ttc: &str| {
        format!(
            "SELECT i.id, {ttc} AS total_ttc FROM invoices i {join} \
             WHERE i.company_id = ? ORDER BY i.id DESC LIMIT 25"
        )
    };
    explain(
        &pool,
        "liste de factures — avant",
        &liste(AVANT_TTC_DERIVED_JOIN, INVOICE_TTC_DERIVED_SQL),
        seeded.company_id,
    )
    .await;
    explain(
        &pool,
        "liste de factures — après",
        &liste(INVOICE_TTC_DERIVED_JOIN_SQL, INVOICE_TTC_DERIVED_SQL),
        seeded.company_id,
    )
    .await;
    let agee = format!(
        "SELECT i.id, {INVOICE_AMOUNT_DUE_DERIVED_SQL} FROM invoices i {} \
         WHERE i.company_id = ? AND i.status = 'validated'",
        amount_due_derived_joins()
    );
    explain(
        &pool,
        "balance âgée (reste dû joint) — après",
        &agee,
        seeded.company_id,
    )
    .await;
    explain(
        &pool,
        "balance âgée (reste dû joint) — avant",
        &agee.replace(INVOICE_TTC_DERIVED_JOIN_SQL, AVANT_TTC_DERIVED_JOIN),
        seeded.company_id,
    )
    .await;
    let scalaire = format!(
        "SELECT i.id, {} FROM invoices i WHERE i.company_id = ? ORDER BY i.id LIMIT 25",
        amount_due_scalar_sql()
    );
    explain(
        &pool,
        "reste dû scalaire — après",
        &scalaire,
        seeded.company_id,
    )
    .await;
    explain(
        &pool,
        "reste dû scalaire — avant",
        &scalaire.replace(
            kesh_db::repositories::invoices::INVOICE_TTC_SUBQUERY_SQL,
            AVANT_TTC_SUBQUERY,
        ),
        seeded.company_id,
    )
    .await;
}
