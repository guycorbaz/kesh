//! #1294 — le dépôt juge lui-même la partie en devise d'une ligne : une écriture
//! passée sans la route ni `accounting::validate` est refusée sous le code de la
//! ligne, et non par une contrainte `CHECK`.

use chrono::NaiveDate;
use kesh_db::entities::{
    Acteur, ForeignAmount, Journal, NewJournalEntry, NewJournalEntryLine, RateProvenance,
};
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{SeededCompany, chf_line, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

async fn monter(pool: &MySqlPool) -> (SeededCompany, i64) {
    let s = seed_accounting_company(pool).await.unwrap();
    for sql in [
        "UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?",
        "UPDATE fiscal_years SET multi_currency = TRUE WHERE company_id = ?",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(s.company_id)
            .execute(pool)
            .await
            .unwrap();
    }
    let usd = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, currency) \
         VALUES (?, '1020', 'USD', 'Asset', 'USD')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (s, usd)
}

/// La contrepartie CHF en ligne 1, la ligne en devise en ligne 2.
fn ecriture(
    s: &SeededCompany,
    usd: i64,
    chf: Decimal,
    amount: Decimal,
    rate: Decimal,
) -> NewJournalEntry {
    NewJournalEntry {
        company_id: s.company_id,
        entry_date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
        journal: Journal::OD,
        description: "Ligne en devise".into(),
        project_id: None,
        lines: vec![
            chf_line(s.accounts["3000"], Decimal::ZERO, chf),
            NewJournalEntryLine {
                foreign: Some(ForeignAmount {
                    declared_currency: None,
                    amount,
                    rate,
                    source: Some(RateProvenance::Manual),
                    rate_derived: false,
                }),
                ..chf_line(usd, chf, Decimal::ZERO)
            },
        ],
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_depot_refuse_une_ligne_en_devise_fausse(pool: MySqlPool) {
    let (s, usd) = monter(&pool).await;
    let acteur = || Acteur::utilisateur(s.admin_user_id);
    let cas = [
        // CHF ≠ montant × cours.
        (dec!(91.00), dec!(100), dec!(0.90), "FX_AMOUNT_MISMATCH"),
        // CHF calculé arrondi à zéro.
        (dec!(1), dec!(0.0001), dec!(0.01), "FX_LINE_ROUNDS_TO_ZERO"),
        // Montant nul hors réévaluation, puis cours nul.
        (dec!(1), dec!(0), dec!(1), "FX_VALUE_OUT_OF_RANGE"),
        (dec!(1), dec!(1), dec!(0), "FX_VALUE_OUT_OF_RANGE"),
    ];
    for (chf, montant, cours, attendu) in cas {
        let e = journal_entries::create(
            &pool,
            s.fiscal_year_id,
            acteur(),
            ecriture(&s, usd, chf, montant, cours),
        )
        .await
        .unwrap_err();
        assert_eq!(e.error_code(), attendu, "création : {e:?}");
        if attendu == "FX_AMOUNT_MISMATCH" {
            assert!(e.to_string().contains("Ligne 2"), "rang de la ligne : {e}");
        }
    }

    // Une ligne juste passe ; sa modification en ligne fausse est refusée.
    let juste = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        acteur(),
        ecriture(&s, usd, dec!(90.00), dec!(100), dec!(0.90)),
    )
    .await
    .unwrap();
    let e = journal_entries::update(
        &pool,
        s.company_id,
        juste.entry.id,
        juste.entry.version,
        acteur(),
        ecriture(&s, usd, dec!(91.00), dec!(100), dec!(0.90)),
    )
    .await
    .unwrap_err();
    assert_eq!(e.error_code(), "FX_AMOUNT_MISMATCH", "modification : {e:?}");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
        .bind(s.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}
