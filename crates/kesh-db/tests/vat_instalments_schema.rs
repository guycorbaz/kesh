//! Story 87-5a (AC-1, AC-1 bis ; T-1 à T-3 de la fiche) — les contraintes de
//! `vat_instalments`, jouées sur une base éphémère : chaque refus est nommé par
//! sa contrainte, la référence RF a l'expression de celle des décomptes, et une
//! écriture de paiement ne se supprime pas ni ne paie deux acomptes. Fixtures
//! fictives.

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Insère un acompte en SQL brut ; rend l'erreur de la base, s'il y en a une.
#[allow(clippy::too_many_arguments)]
async fn inserer(
    pool: &MySqlPool,
    s: &SeededCompany,
    year: i32,
    sequence: i32,
    amount: Decimal,
    rf: Option<&str>,
    note: Option<&str>,
    payment_entry_id: Option<i64>,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO vat_instalments (company_id, year, sequence, due_date, amount, \
         rf_reference, note, payment_entry_id, created_by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(s.company_id)
    .bind(year)
    .bind(sequence)
    .bind(d(2027, 5, 30))
    .bind(amount)
    .bind(rf)
    .bind(note)
    .bind(payment_entry_id)
    .bind(s.admin_user_id)
    .execute(pool)
    .await
    .map(|r| r.last_insert_id() as i64)
}

/// Le nom de la contrainte doit figurer dans le message de la base.
fn refuse_par(r: Result<i64, sqlx::Error>, contrainte: &str) {
    let e = r.expect_err(contrainte).to_string();
    assert!(e.contains(contrainte), "attendu {contrainte} : {e}");
}

/// Une écriture propre au 20.01.2027.
async fn ecriture(pool: &MySqlPool, s: &SeededCompany, montant: Decimal) -> i64 {
    let ligne = |account_id: i64, debit: Decimal, credit: Decimal| NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    };
    journal_entries::create(
        pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: d(2027, 1, 20),
            journal: Journal::Banque,
            description: "Acompte TVA fictif".into(),
            project_id: None,
            lines: vec![
                ligne(s.accounts["2000"], montant, dec!(0)),
                ligne(s.accounts["1000"], dec!(0), montant),
            ],
        },
    )
    .await
    .expect("écriture")
    .entry
    .id
}

/// T-1 — chaque contrainte refuse sa violation (AC-1 bis).
#[sqlx::test(migrations = "./test-schema")]
async fn t1_chaque_contrainte_refuse_sa_violation(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Insertion valide (référence, note).
    inserer(
        &pool,
        &s,
        2027,
        1,
        dec!(1500),
        Some("RF18539007547034"),
        Some("Facture AFC"),
        None,
    )
    .await
    .expect("insertion valide");
    refuse_par(
        inserer(&pool, &s, 2027, 2, dec!(0), None, None, None).await,
        "chk_vat_instalments_amount",
    );
    refuse_par(
        inserer(&pool, &s, 2027, 2, dec!(-1), None, None, None).await,
        "chk_vat_instalments_amount",
    );
    refuse_par(
        inserer(&pool, &s, 2027, 4, dec!(1), None, None, None).await,
        "chk_vat_instalments_sequence",
    );
    refuse_par(
        inserer(&pool, &s, 2027, 0, dec!(1), None, None, None).await,
        "chk_vat_instalments_sequence",
    );
    refuse_par(
        inserer(&pool, &s, 999, 2, dec!(1), None, None, None).await,
        "chk_vat_instalments_year",
    );
    refuse_par(
        inserer(
            &pool,
            &s,
            2027,
            2,
            dec!(1),
            Some("rf18539007547034"),
            None,
            None,
        )
        .await,
        "chk_vat_instalments_rf_reference",
    );
    refuse_par(
        inserer(&pool, &s, 2027, 2, dec!(1), None, Some("   "), None).await,
        "chk_vat_instalments_note",
    );
    // Doublon de (company_id, year, sequence).
    refuse_par(
        inserer(&pool, &s, 2027, 1, dec!(1), None, None, None).await,
        "uq_vat_instalments_slot",
    );
    // Une autre année, même séquence : admis.
    inserer(&pool, &s, 2028, 1, dec!(1), None, None, None)
        .await
        .expect("autre année");
}

/// T-2 — l'expression de la référence RF est celle des décomptes, à l'octet.
#[sqlx::test(migrations = "./test-schema")]
async fn t2_la_reference_rf_a_l_expression_des_decomptes(pool: MySqlPool) {
    let lire = |nom: &'static str| {
        let pool = pool.clone();
        async move {
            let c: String = sqlx::query_scalar(
                "SELECT CHECK_CLAUSE FROM information_schema.CHECK_CONSTRAINTS \
                 WHERE CONSTRAINT_SCHEMA = DATABASE() AND CONSTRAINT_NAME = ?",
            )
            .bind(nom)
            .fetch_one(&pool)
            .await
            .unwrap_or_else(|e| panic!("{nom} : {e}"));
            c
        }
    };
    assert_eq!(
        lire("chk_vat_instalments_rf_reference").await,
        lire("chk_vat_returns_rf_reference").await
    );
}

/// T-3 — une écriture qui paie un acompte ne se supprime pas (`RESTRICT`) et
/// ne paie pas deux acomptes (`uq_vat_instalments_payment_entry`).
#[sqlx::test(migrations = "./test-schema")]
async fn t3_l_ecriture_de_paiement_est_tenue(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let e = ecriture(&pool, &s, dec!(1500)).await;
    inserer(&pool, &s, 2027, 1, dec!(1500), None, None, Some(e))
        .await
        .expect("acompte payé");
    refuse_par(
        inserer(&pool, &s, 2027, 2, dec!(1500), None, None, Some(e)).await,
        "uq_vat_instalments_payment_entry",
    );
    // Les lignes suivraient l'écriture (`ON DELETE CASCADE`) ; l'écriture,
    // elle, est tenue par l'acompte.
    let r = sqlx::query("DELETE FROM journal_entries WHERE id = ?")
        .bind(e)
        .execute(&pool)
        .await;
    let msg = r.expect_err("RESTRICT").to_string();
    assert!(
        msg.contains("fk_vat_instalments_payment_entry"),
        "attendu fk_vat_instalments_payment_entry : {msg}"
    );
}
