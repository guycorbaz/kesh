//! Frais de rappel encaissés — Story 67-1a (#401, P1), couche `kesh-db`.
//!
//! Un paiement qui dépasse le reste dû, borné par les frais non annulés, solde la
//! facture et passe l'excédent en produit (D3, D4). Ces tests fixent l'écriture
//! (banque au payé, créance au réglé, produit à l'excédent), la trace
//! `invoice_settlements.fee_amount` (M5), le refus sans compte désigné (M4) et le
//! retour en arrière par l'annulation du règlement.
//!
//! Pré-requis : MariaDB démarré.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    CompanyDunningSettingsUpdate, NewInvoice, NewInvoiceLine, NewInvoiceReminder, NewJournalEntry,
    NewJournalEntryLine, ReminderChannel, SettlementChoice,
};
use kesh_db::errors::{DbError, SettlementAccountRole};
use kesh_db::repositories::{
    company_dunning_settings, invoice_reminders, invoice_settlements, invoice_settlements_write,
    invoices, journal_entries,
};
use kesh_db::test_fixtures::{
    SeededCompany, designate_dunning_fee_account, designate_rounding_account,
    seed_accounting_company,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

#[path = "support/reglement_version.rs"]
mod reglement_version;
use reglement_version::settle_at_current_version;

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("date valide")
}

/// Une facture validée de `amount` (prix unitaire au dix-millième admis), avec son
/// écriture de vente `D créance (1100) / C produit (3000)`.
async fn validated_invoice(pool: &MySqlPool, seeded: &SeededCompany, amount: Decimal) -> i64 {
    let receivable = seeded.accounts["1100"];
    let revenue = seeded.accounts["3000"];
    let date = ymd(2026, 3, 1);
    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client frais', TRUE) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(pool)
    .await
    .expect("contact");
    let inv = invoices::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id,
            date,
            due_date: Some(date),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: amount,
                vat_rate: dec!(0),
                revenue_account_id: Some(revenue),
                line_type: kesh_db::entities::LineType::Priced,
            }],
        },
    )
    .await
    .expect("facture créée")
    .0;
    let je = journal_entries::create(
        pool,
        seeded.fiscal_year_id,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: date,
            journal: Journal::Ventes,
            description: "Vente".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: receivable,
                    debit: amount,
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: revenue,
                    debit: Decimal::ZERO,
                    credit: amount,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .expect("écriture de vente");
    sqlx::query("UPDATE invoices SET status = 'validated', journal_entry_id = ? WHERE id = ?")
        .bind(je.entry.id)
        .bind(inv.id)
        .execute(pool)
        .await
        .expect("validation de montage");
    inv.id
}

fn ts(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").expect("ts")
}

/// Pose un rappel (niveau, frais) sur la facture.
async fn reminder(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    invoice_id: i64,
    level: i16,
    fee: Decimal,
) {
    let mut tx = pool.begin().await.unwrap();
    invoice_reminders::insert_in_tx(
        &mut tx,
        &NewInvoiceReminder {
            company_id: seeded.company_id,
            invoice_id,
            level_number: level,
            fee_amount: fee,
            sent_at: ts("2026-04-10 09:00:00"),
            channel: ReminderChannel::Manual,
            sent_to: None,
            subject: "Rappel".into(),
            body: "Rappel".into(),
            note: None,
            actor_user_id: Some(seeded.admin_user_id),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

async fn pay(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    invoice_id: i64,
    amount: Decimal,
) -> Result<invoice_settlements_write::SettlementOutcome, DbError> {
    settle_at_current_version(
        pool,
        seeded.admin_user_id,
        seeded.company_id,
        invoice_id,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        amount,
        ymd(2026, 4, 15),
    )
    .await
}

async fn solde(pool: &MySqlPool, account_id: i64) -> Decimal {
    sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(debit) - SUM(credit), 0) FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("solde")
}

async fn fee_collected(pool: &MySqlPool, seeded: &SeededCompany, invoice_id: i64) -> Decimal {
    invoice_settlements::collected_fees(pool, seeded.company_id, invoice_id)
        .await
        .unwrap()
}

/// AC 1 — `R + F` règle la facture en une écriture : caisse au payé, créance au
/// réglé, produit à l'excédent ; la trace `fee_amount` est posée.
#[sqlx::test(migrations = "./test-schema")]
async fn payer_le_reste_et_les_frais_solde_la_facture(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;

    let out = pay(&pool, &seeded, inv, dec!(120.00))
        .await
        .expect("règlement");
    assert!(out.fully_settled);
    assert_eq!(out.amount_due_after, Decimal::ZERO);
    assert_eq!(solde(&pool, seeded.accounts["1000"]).await, dec!(120.00));
    assert_eq!(solde(&pool, seeded.accounts["1100"]).await, Decimal::ZERO);
    assert_eq!(solde(&pool, fee_account).await, dec!(-20.00));
    assert_eq!(fee_collected(&pool, &seeded, inv).await, dec!(20.00));
    let lines: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lines, 3, "banque, créance, produit : sans ligne à zéro");
}

/// D4 — frais partiels acceptés ; le solde des frais n'est ni une créance ni une écriture.
#[sqlx::test(migrations = "./test-schema")]
async fn des_frais_partiels_sont_acceptes(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;

    let out = pay(&pool, &seeded, inv, dec!(110.00))
        .await
        .expect("règlement");
    assert!(out.fully_settled);
    assert_eq!(solde(&pool, fee_account).await, dec!(-10.00));
    assert_eq!(solde(&pool, seeded.accounts["1100"]).await, Decimal::ZERO);
    assert_eq!(fee_collected(&pool, &seeded, inv).await, dec!(10.00));
}

/// Au-delà de `R + F` : trop-perçu, refus, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn au_dela_du_reste_et_des_frais_est_un_trop_percu(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;
    let err = pay(&pool, &seeded, inv, dec!(120.01)).await.unwrap_err();
    assert!(matches!(err, DbError::InvalidInput(m) if m.starts_with("overpayment")));
    assert_eq!(fee_collected(&pool, &seeded, inv).await, Decimal::ZERO);
}

/// AC 10 (i) et (ii) — `P < R` et `P = F < R` : paiements partiels ordinaires (D9),
/// aucune part de frais ; la facture reste partiellement payée.
#[sqlx::test(migrations = "./test-schema")]
async fn un_paiement_inferieur_au_reste_s_impute_sur_la_facture(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;

    let out = pay(&pool, &seeded, inv, dec!(20.00))
        .await
        .expect("partiel = F");
    assert!(!out.fully_settled);
    assert_eq!(out.amount_due_after, dec!(80.00));
    let out = pay(&pool, &seeded, inv, dec!(30.00))
        .await
        .expect("partiel");
    assert_eq!(out.amount_due_after, dec!(50.00));
    assert_eq!(solde(&pool, fee_account).await, Decimal::ZERO);
    assert_eq!(fee_collected(&pool, &seeded, inv).await, Decimal::ZERO);
    let paid_at: Option<NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_none());
}

/// AC 10 (iii) — `R = 5` (après un partiel), `F = 20`, `P = 20` : 5 à la créance,
/// 15 au produit.
#[sqlx::test(migrations = "./test-schema")]
async fn les_frais_plus_grands_que_le_reste(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;
    pay(&pool, &seeded, inv, dec!(95.00))
        .await
        .expect("partiel");
    let out = pay(&pool, &seeded, inv, dec!(20.00))
        .await
        .expect("règle R + frais");
    assert!(out.fully_settled);
    assert_eq!(solde(&pool, seeded.accounts["1100"]).await, Decimal::ZERO);
    assert_eq!(solde(&pool, fee_account).await, dec!(-15.00));
    assert_eq!(fee_collected(&pool, &seeded, inv).await, dec!(15.00));
}

/// AC 2 / règle 4 — arrondi et frais ensemble : `R = 10.0050`, `F = 20`, `P = 30.01`.
#[sqlx::test(migrations = "./test-schema")]
async fn arrondi_et_frais_donnent_quatre_lignes(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let rounding = designate_rounding_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(10.0050)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;
    let out = pay(&pool, &seeded, inv, dec!(30.01))
        .await
        .expect("règlement");
    assert!(out.fully_settled);
    assert_eq!(solde(&pool, seeded.accounts["1100"]).await, Decimal::ZERO);
    assert_eq!(solde(&pool, fee_account).await, dec!(-20.00));
    assert_eq!(solde(&pool, rounding).await, dec!(-0.0050));
    let lines: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lines, 4);
}

/// M4 — compte non désigné, retypé, archivé ou égal à la créance : refus sans écriture.
#[sqlx::test(migrations = "./test-schema")]
async fn le_compte_de_produit_est_controle_a_l_ecriture(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;

    // Non désigné (aucune ligne de réglages).
    let err = pay(&pool, &seeded, inv, dec!(120.00)).await.unwrap_err();
    assert!(
        matches!(err, DbError::DunningFeeAccountNotConfigured),
        "{err:?}"
    );

    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    // Archivé.
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(fee_account)
        .execute(&pool)
        .await
        .unwrap();
    let err = pay(&pool, &seeded, inv, dec!(120.00)).await.unwrap_err();
    assert!(
        matches!(err, DbError::DunningFeeAccountNotConfigured),
        "{err:?}"
    );
    // Retypé (plus un produit).
    sqlx::query("UPDATE accounts SET active = TRUE, account_type = 'Expense' WHERE id = ?")
        .bind(fee_account)
        .execute(&pool)
        .await
        .unwrap();
    let err = pay(&pool, &seeded, inv, dec!(120.00)).await.unwrap_err();
    assert!(
        matches!(err, DbError::DunningFeeAccountNotConfigured),
        "{err:?}"
    );
    // Égal à la créance : refus nommé, rôle dunning_fee_income.
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(fee_account)
        .execute(&pool)
        .await
        .unwrap();
    let receivable = seeded.accounts["1100"];
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(receivable)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_dunning_settings SET fee_income_account_id = ? WHERE company_id = ?",
    )
    .bind(receivable)
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let err = pay(&pool, &seeded, inv, dec!(120.00)).await.unwrap_err();
    match err {
        DbError::SettlementCounterpartyIsClaimAccount { role, .. } => {
            assert_eq!(role, SettlementAccountRole::DunningFeeIncome)
        }
        other => panic!("attendu un refus de créance, reçu {other:?}"),
    }
    // Rien n'a été écrit.
    assert_eq!(fee_collected(&pool, &seeded, inv).await, Decimal::ZERO);
    // Un paiement ordinaire n'exige pas le compte.
    pay(&pool, &seeded, inv, dec!(50.00))
        .await
        .expect("ordinaire");
}

/// AC 6 — annuler le règlement contre-passe l'écriture entière et retire la part de frais.
#[sqlx::test(migrations = "./test-schema")]
async fn annuler_le_reglement_retire_la_part_de_frais(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;
    pay(&pool, &seeded, inv, dec!(120.00))
        .await
        .expect("règlement");
    let settlement_id: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    let mut tx = pool.begin().await.unwrap();
    invoice_settlements_write::cancel_settlement_in_tx(
        &mut tx,
        seeded.company_id,
        inv,
        settlement_id,
        Acteur::utilisateur(seeded.admin_user_id),
        kesh_db::repositories::journal_entries::CancellationDating::OriginDate,
    )
    .await
    .expect("annulation");
    tx.commit().await.unwrap();
    assert_eq!(fee_collected(&pool, &seeded, inv).await, Decimal::ZERO);
    assert_eq!(
        solde(&pool, fee_account).await,
        Decimal::ZERO,
        "produit contre-passé"
    );
    assert_eq!(solde(&pool, seeded.accounts["1100"]).await, dec!(100.00));
    assert_eq!(solde(&pool, seeded.accounts["1000"]).await, Decimal::ZERO);
}

/// D2 — l'écriture des réglages contrôle le compte (actif, imputable, produit, CHF, non créance).
#[sqlx::test(migrations = "./test-schema")]
async fn les_reglages_refusent_un_compte_inutilisable(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let settings = company_dunning_settings::get_or_create_default(&pool, seeded.company_id)
        .await
        .unwrap();
    let update = |account: Option<Option<i64>>| CompanyDunningSettingsUpdate {
        grace_period_days: settings.grace_period_days,
        fee_income_account_id: account,
    };
    // Une charge n'est pas un produit.
    let err = company_dunning_settings::update(
        &pool,
        seeded.company_id,
        settings.version,
        seeded.admin_user_id,
        update(Some(Some(seeded.accounts["4000"]))),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::DunningFeeAccountInvalid { .. }),
        "{err:?}"
    );
    // Un produit imputable passe, `None` laisse inchangé, `Some(None)` efface.
    let ok = company_dunning_settings::update(
        &pool,
        seeded.company_id,
        settings.version,
        seeded.admin_user_id,
        update(Some(Some(seeded.accounts["3000"]))),
    )
    .await
    .unwrap();
    assert_eq!(ok.fee_income_account_id, Some(seeded.accounts["3000"]));
    let same = company_dunning_settings::update(
        &pool,
        seeded.company_id,
        ok.version,
        seeded.admin_user_id,
        update(None),
    )
    .await
    .unwrap();
    assert_eq!(same.fee_income_account_id, Some(seeded.accounts["3000"]));
    let cleared = company_dunning_settings::update(
        &pool,
        seeded.company_id,
        same.version,
        seeded.admin_user_id,
        update(Some(None)),
    )
    .await
    .unwrap();
    assert_eq!(cleared.fee_income_account_id, None);
}

/// Story 67-1a (inventaire des colonnes de compte, Story 37-3a) — un compte de
/// produit des frais **en devise** ne se désigne pas (`DUNNING_FEE_ACCOUNT_INVALID`),
/// et un compte désigné passé en devise hors de l'API n'est plus utilisable à
/// l'écriture d'un règlement avec frais (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`) :
/// aucune ligne CHF n'atteint un compte en devise.
#[sqlx::test(migrations = "./test-schema")]
async fn le_compte_des_frais_en_devise_est_refuse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let settings = company_dunning_settings::get_or_create_default(&pool, seeded.company_id)
        .await
        .unwrap();
    let eur: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, currency) \
         VALUES (?, '3495', 'Frais en euros', 'Revenue', 'EUR')",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .expect("compte en devise")
    .last_insert_id() as i64;
    let err = company_dunning_settings::update(
        &pool,
        seeded.company_id,
        settings.version,
        seeded.admin_user_id,
        CompanyDunningSettingsUpdate {
            grace_period_days: settings.grace_period_days,
            fee_income_account_id: Some(Some(eur)),
        },
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::DunningFeeAccountInvalid { .. }),
        "{err:?}"
    );

    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET currency = 'EUR' WHERE id = ?")
        .bind(fee_account)
        .execute(&pool)
        .await
        .expect("passage en devise hors de l'API");
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 1, dec!(20.00)).await;
    let err = pay(&pool, &seeded, inv, dec!(120.00)).await.unwrap_err();
    assert!(
        matches!(err, DbError::DunningFeeAccountNotConfigured),
        "{err:?}"
    );
    assert_eq!(fee_collected(&pool, &seeded, inv).await, Decimal::ZERO);
}

/// Annule un règlement (contre-passation datée de l'origine).
async fn cancel_settlement(pool: &MySqlPool, seeded: &SeededCompany, inv: i64, settlement_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    invoice_settlements_write::cancel_settlement_in_tx(
        &mut tx,
        seeded.company_id,
        inv,
        settlement_id,
        Acteur::utilisateur(seeded.admin_user_id),
        kesh_db::repositories::journal_entries::CancellationDating::OriginDate,
    )
    .await
    .expect("annulation du règlement");
    tx.commit().await.unwrap();
}

async fn unpaid(pool: &MySqlPool, seeded: &SeededCompany, inv: i64) -> Decimal {
    invoice_reminders::unpaid_fees(pool, seeded.company_id, inv)
        .await
        .unwrap()
}

/// AC 3 — `unpaid_fees = F − Σ fee_amount`, lu sur la fonction : un règlement
/// `R + 10` avec `F = 20` laisse 10 de frais non encaissés (jamais écrits).
/// Mutation (m4) : `Σ fee_amount` non retranché → 20, rouge.
#[sqlx::test(migrations = "./test-schema")]
async fn unpaid_fees_subtracts_the_collected_part(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 1, dec!(20.00)).await;
    assert_eq!(unpaid(&pool, &seeded, inv).await, dec!(20.00));
    pay(&pool, &seeded, inv, dec!(110.00))
        .await
        .expect("R + 10");
    assert_eq!(unpaid(&pool, &seeded, inv).await, dec!(10.00));
    assert_eq!(
        invoice_reminders::unpaid_fees_joined(&pool, seeded.company_id, inv)
            .await
            .unwrap(),
        dec!(10.00),
        "la forme jointe retranche aussi"
    );
}

/// AC 4 (ix, ix bis) et m8 — facture soldée avec ses frais (`R = 0`) : un second
/// paiement est refusé proprement (jamais l'erreur 500 de la contrainte
/// `amount > 0`), `Σ fee_amount` reste `F`.
#[sqlx::test(migrations = "./test-schema")]
async fn un_paiement_apres_le_solde_est_refuse_sans_500(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 1, dec!(20.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(30.00)).await;
    pay(&pool, &seeded, inv, dec!(120.00))
        .await
        .expect("R + 20");
    // Il reste 30 de frais non encaissés, mais la facture est soldée.
    for p in [dec!(5.00), dec!(30.00)] {
        let err = pay(&pool, &seeded, inv, p).await.unwrap_err();
        assert!(
            matches!(&err, DbError::InvalidInput(m) if m.starts_with("overpayment")),
            "P = {p} : {err:?}"
        );
    }
    assert_eq!(fee_collected(&pool, &seeded, inv).await, dec!(20.00));
}

/// AC 8 — annulation d'un règlement antérieur sans frais : `S1` partiel, `S2` =
/// reste + frais, puis annulation de `S1` : `Σ fee_amount` reste `F`, les frais non
/// encaissés tombent à 0, et le reste rouvert se solde sans frais ; un excédent est
/// refusé. Seule la soustraction couvre ce cas (m4).
#[sqlx::test(migrations = "./test-schema")]
async fn annuler_un_reglement_anterieur_laisse_les_frais_encaisses(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let fee_account = designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    let inv = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, inv, 1, dec!(20.00)).await;
    pay(&pool, &seeded, inv, dec!(30.00)).await.expect("S1");
    let s1: i64 = sqlx::query_scalar(
        "SELECT id FROM invoice_settlements WHERE invoice_id = ? ORDER BY id LIMIT 1",
    )
    .bind(inv)
    .fetch_one(&pool)
    .await
    .unwrap();
    pay(&pool, &seeded, inv, dec!(90.00))
        .await
        .expect("S2 = 70 + 20");
    cancel_settlement(&pool, &seeded, inv, s1).await;
    assert_eq!(fee_collected(&pool, &seeded, inv).await, dec!(20.00));
    assert_eq!(unpaid(&pool, &seeded, inv).await, Decimal::ZERO);
    let err = pay(&pool, &seeded, inv, dec!(40.00)).await.unwrap_err();
    assert!(
        matches!(&err, DbError::InvalidInput(m) if m.starts_with("overpayment")),
        "{err:?}"
    );
    let out = pay(&pool, &seeded, inv, dec!(30.00)).await.expect("reste");
    assert!(out.fully_settled);
    assert_eq!(solde(&pool, fee_account).await, dec!(-20.00));
}

async fn reminder_ids(pool: &MySqlPool, inv: i64) -> Vec<i64> {
    sqlx::query_scalar("SELECT id FROM invoice_reminders WHERE invoice_id = ? ORDER BY id")
        .bind(inv)
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn cancel_reminder(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    inv: i64,
    reminder_id: i64,
) -> Result<bool, DbError> {
    let mut tx = pool.begin().await.unwrap();
    let out =
        invoice_reminders::cancel_guarded_in_tx(&mut tx, seeded.company_id, inv, reminder_id).await;
    if out.is_ok() {
        tx.commit().await.unwrap();
    }
    out
}

async fn entries(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC 9 et m7 — annuler un rappel à frais non encaissés : aucune écriture, la
/// version monte, les frais sortent de `F` ; D12 : dès que des frais sont
/// encaissés, **tout** rappel non annulé de la facture est refusé
/// (`REMINDER_FEE_COLLECTED`), un cas par niveau ; après l'annulation du
/// règlement, l'annulation passe. Mutation (m7) : garde D12 retirée → rouge.
#[sqlx::test(migrations = "./test-schema")]
async fn cancelling_a_reminder_writes_nothing_and_is_refused_once_fees_are_collected(
    pool: MySqlPool,
) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    designate_dunning_fee_account(&pool, seeded.company_id)
        .await
        .unwrap();
    // Frais non encaissés : l'annulation n'écrit rien et monte la version.
    let libre = validated_invoice(&pool, &seeded, dec!(100.00)).await;
    reminder(&pool, &seeded, libre, 1, dec!(20.00)).await;
    let id = reminder_ids(&pool, libre).await[0];
    let (avant, v0) = (entries(&pool).await, version(&pool, libre).await);
    assert!(cancel_reminder(&pool, &seeded, libre, id).await.unwrap());
    assert_eq!(entries(&pool).await, avant, "aucune écriture");
    assert_eq!(version(&pool, libre).await, v0 + 1);
    assert_eq!(unpaid(&pool, &seeded, libre).await, Decimal::ZERO);

    // Frais encaissés : chaque niveau refusé.
    // Un autre montant que la première : deux écritures de vente identiques seraient
    // un doublon probable.
    let inv = validated_invoice(&pool, &seeded, dec!(200.00)).await;
    reminder(&pool, &seeded, inv, 1, dec!(10.00)).await;
    reminder(&pool, &seeded, inv, 2, dec!(20.00)).await;
    reminder(&pool, &seeded, inv, 3, dec!(0.00)).await;
    pay(&pool, &seeded, inv, dec!(230.00)).await.expect("R + F");
    for id in reminder_ids(&pool, inv).await {
        let err = cancel_reminder(&pool, &seeded, inv, id).await.unwrap_err();
        assert!(
            matches!(err, DbError::ReminderFeeCollected { .. }),
            "{id} : {err:?}"
        );
    }
    // Le règlement annulé, le rappel s'annule.
    let settlement: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    cancel_settlement(&pool, &seeded, inv, settlement).await;
    let ids = reminder_ids(&pool, inv).await;
    assert!(cancel_reminder(&pool, &seeded, inv, ids[1]).await.unwrap());
    assert_eq!(
        unpaid(&pool, &seeded, inv).await,
        dec!(10.00),
        "les frais du niveau 2 sortent de F"
    );
}

async fn version(pool: &MySqlPool, inv: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .unwrap()
}
