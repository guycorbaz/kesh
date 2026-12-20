//! Solder le reste d'une facture — Story 25-4-d2a (#384, #490).
//!
//! ⚠️ **Ce que ces tests protègent.** Le solde éteint le reste dû d'une facture
//! validée en l'imputant au compte de sa NATURE ; l'escompte et la perte
//! corrigent la TVA au prorata des taux. Et un invariant tient dans le temps :
//! **tant qu'un solde existe, la facture est payée** — aucun autre règlement ne
//! s'annule avant lui.
//!
//! Pré-requis : MariaDB démarré.

/// Story 35-5a0 — la date du jour de l'horloge de test.
#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    NewCreditNote, NewInvoice, NewInvoiceLine, NewJournalEntry, NewJournalEntryLine,
    SettlementChoice, SettlementWriteOffNature as Nature,
};
use kesh_db::errors::{ClaimSide, DbError, SettlementAccountRole, SettlementCancelBlocker};
use kesh_db::repositories::{
    credit_notes, invoice_settlements, invoice_settlements_write, invoices, reconciliation,
    reconciliation_cancel,
};
use kesh_db::test_fixtures::{SeededCompany, designate_rounding_account, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

#[path = "support/document_group.rs"]
mod document_group;
use document_group::{lignes_du_groupe, poser_groupe_document};

#[path = "support/reglement_version.rs"]
mod reglement_version;

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("date valide")
}

const D: fn() -> NaiveDate = || ymd(2026, 3, 10);

/// Une société de test dont les trois natures pointent la charge `4000`, et le
/// reste d'arrondi un compte `6940`. La TVA due est le `2000` du montage.
async fn company(pool: &MySqlPool) -> SeededCompany {
    let seeded = seed_accounting_company(pool).await.expect("société");
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ?, \
         default_bank_fees_account_id = ?, default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(seeded.accounts["4000"])
    .bind(seeded.accounts["4000"])
    .bind(seeded.accounts["4000"])
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .expect("comptes de nature");
    designate_rounding_account(pool, seeded.company_id)
        .await
        .expect("compte d'arrondi");
    seeded
}

/// Une facture validée portant `lines` (HT, taux), avec son écriture de vente
/// `D créance TTC / C produit HT / C TVA due par taux` — posée à la main : ce
/// fichier teste le SOLDE, pas la validation.
async fn validated_invoice(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    lines: &[(Decimal, Decimal)],
) -> i64 {
    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client solde', TRUE) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(pool)
    .await
    .expect("contact");
    let inv = invoices::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            company_id: seeded.company_id,
            contact_id,
            date: D(),
            due_date: Some(D()),
            payment_terms: None,
            project_id: None,
            lines: lines
                .iter()
                .map(|(ht, rate)| NewInvoiceLine {
                    description: "Prestation".into(),
                    quantity: dec!(1),
                    unit_price: *ht,
                    vat_rate: *rate,
                    revenue_account_id: Some(seeded.accounts["3000"]),
                    line_type: kesh_db::entities::LineType::Priced,
                })
                .collect(),
        },
    )
    .await
    .expect("facture")
    .0;

    let ttc = kesh_core::accounting::vat::invoice_total_ttc(lines.iter().copied());
    let total_ht: Decimal = lines.iter().map(|(ht, _)| *ht).sum();
    let mut entry_lines = vec![
        NewJournalEntryLine {
            account_id: seeded.accounts["1100"],
            debit: ttc,
            credit: Decimal::ZERO,
            project_id: None,
            foreign: None,
            vat: None,
        },
        NewJournalEntryLine {
            account_id: seeded.accounts["3000"],
            debit: Decimal::ZERO,
            credit: total_ht,
            project_id: None,
            foreign: None,
            vat: None,
        },
    ];
    for rate in kesh_core::accounting::vat::vat_breakdown_by_rate(lines.iter().copied()) {
        entry_lines.push(NewJournalEntryLine {
            account_id: seeded.accounts["2000"],
            debit: Decimal::ZERO,
            credit: rate.vat_amount,
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
    let je = kesh_db::repositories::journal_entries::create_with_policy(
        pool,
        seeded.fiscal_year_id,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: D(),
            journal: Journal::Ventes,
            description: "Vente".into(),
            project_id: None,
            lines: entry_lines,
        },
        // Story 94-6 (#1652) : relevé par exécution, la politique par défaut (`Refuse`) fait
        // rougir 6 test(s) de ce binaire : `write_off_refusals`,
        // `rounding_nature_is_refused_from_five_centimes`,
        // `tva_due_type::what_does_not_correct_vat_passes_with_a_retyped_vat_payable`,
        // `a_sub_half_centime_remainder_under_another_nature_goes_to_the_rounding_account`,
        // `a_four_decimal_remainder_sends_its_sub_centime_to_the_rounding_account`,
        // `tva_due_type::a_vat_payable_retyped_as_an_asset_keeping_its_role_is_refused`.
        // Écritures identiques à dessein (décor, ce que ces tests jugent n'est pas le doublon)
        // : tous les appels de cette fonction, collision ou non, restent `Confirmed`.
        kesh_db::repositories::duplicate_policy::DuplicatePolicy::Confirmed,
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

async fn version(pool: &MySqlPool, inv: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .expect("version")
}

async fn write_off(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    inv: i64,
    nature: Nature,
) -> Result<invoice_settlements_write::WriteOffOutcome, DbError> {
    let v = version(pool, inv).await;
    invoice_settlements_write::write_off_invoice(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        nature,
        D(),
        v,
    )
    .await
}

async fn settle_cash(pool: &MySqlPool, seeded: &SeededCompany, inv: i64, amount: Decimal) -> i64 {
    let out = invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        amount,
        D(),
        reglement_version::version_de(pool, inv).await,
    )
    .await
    .expect("règlement");
    sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
        .bind(out.journal_entry_id)
        .fetch_one(pool)
        .await
        .expect("ligne de règlement")
}

/// Les lignes d'une écriture : `(compte, débit, crédit)`, dans l'ordre.
async fn entry_lines(pool: &MySqlPool, entry_id: i64) -> Vec<(i64, Decimal, Decimal)> {
    sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines WHERE entry_id = ? ORDER BY id",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .expect("lignes")
}

async fn balance(pool: &MySqlPool, account_id: i64) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit) - SUM(credit), 0) FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("solde")
}

/// ⛔ **L'escompte d'une facture non réglée, à deux taux** : l'écriture débite la
/// nature `A − Σ TVA` et la TVA due par taux, crédite la créance `A` ; la facture
/// est payée, sa version a bougé, la ligne porte nature et ventilation, l'audit
/// est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn discount_on_an_unpaid_invoice_corrects_vat_per_rate(pool: MySqlPool) {
    let seeded = company(&pool).await;
    // 100 × 1.081 + 100 × 1.026 = 210.70.
    let inv = validated_invoice(
        &pool,
        &seeded,
        &[(dec!(100.00), dec!(8.10)), (dec!(100.00), dec!(2.60))],
    )
    .await;
    let v_before = version(&pool, inv).await;

    let out = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .expect("solde");
    assert_eq!(out.amount, dec!(210.70));

    let lines = entry_lines(&pool, out.journal_entry_id).await;
    assert_eq!(
        lines,
        vec![
            (seeded.accounts["4000"], dec!(200.00), dec!(0)),
            (seeded.accounts["2000"], dec!(8.10), dec!(0)),
            (seeded.accounts["2000"], dec!(2.60), dec!(0)),
            (seeded.accounts["1100"], dec!(0), dec!(210.70)),
        ]
    );
    let (journal, description): (String, String) =
        sqlx::query_as("SELECT journal, description FROM journal_entries WHERE id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(journal, "OD");
    assert!(description.contains("escompte accordé"), "{description}");

    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(0)
    );
    let (paid_at, v_after): (Option<chrono::NaiveDateTime>, i32) =
        sqlx::query_as("SELECT paid_at, version FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_some(), "un solde rend la facture payée");
    assert_eq!(v_after, v_before + 1);

    let (kind, nature, account, vat): (
        String,
        Option<String>,
        Option<i64>,
        Option<serde_json::Value>,
    ) = sqlx::query_as(
        "SELECT settlement_type, write_off_nature, settlement_account_id, write_off_vat \
             FROM invoice_settlements WHERE invoice_id = ?",
    )
    .bind(inv)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(kind, "write_off");
    assert_eq!(nature.as_deref(), Some("discount"));
    assert_eq!(account, Some(seeded.accounts["4000"]));
    let vat = vat.expect("ventilation figée");
    assert_eq!(vat.as_array().unwrap().len(), 2);
    assert_eq!(vat[0]["vatAmount"], "8.10");

    let audited: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'invoice.written_off' AND entity_id = ?",
    )
    .bind(inv)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(audited, 1);
}

/// La perte sur débiteur d'une facture **réglée en partie** : le prorata porte
/// sur le reste.
#[sqlx::test(migrations = "./test-schema")]
async fn bad_debt_on_a_partly_paid_invoice_prorates_the_remainder(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(1000.00), dec!(8.10))]).await; // 1081.00
    settle_cash(&pool, &seeded, inv, dec!(864.80)).await; // reste 216.20 = 20 %
    let out = write_off(&pool, &seeded, inv, Nature::BadDebt)
        .await
        .expect("solde");
    assert_eq!(out.amount, dec!(216.20));
    assert_eq!(
        entry_lines(&pool, out.journal_entry_id).await,
        vec![
            (seeded.accounts["4000"], dec!(200.00), dec!(0)),
            (seeded.accounts["2000"], dec!(16.20), dec!(0)),
            (seeded.accounts["1100"], dec!(0), dec!(216.20)),
        ]
    );
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(0)
    );
}

/// Frais bancaires et reste d'arrondi ne corrigent pas la TVA : une seule ligne
/// au débit, la ventilation est `[]`.
#[sqlx::test(migrations = "./test-schema")]
async fn bank_fees_carry_no_vat(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(1000.00), dec!(8.10))]).await;
    settle_cash(&pool, &seeded, inv, dec!(1066.00)).await; // reste 15.00 de frais
    let out = write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .expect("solde");
    assert_eq!(
        entry_lines(&pool, out.journal_entry_id).await,
        vec![
            (seeded.accounts["4000"], dec!(15.00), dec!(0)),
            (seeded.accounts["1100"], dec!(0), dec!(15.00)),
        ]
    );
    let vat: Option<serde_json::Value> = sqlx::query_scalar(
        "SELECT write_off_vat FROM invoice_settlements WHERE journal_entry_id = ?",
    )
    .bind(out.journal_entry_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(vat, Some(serde_json::json!([])));
}

/// ⛔ **#490** : un reste brut inférieur au demi-centime, insoldable par un
/// paiement, se solde en nature `rounding` sur le compte de différences
/// d'arrondi — la créance tombe à zéro.
#[sqlx::test(migrations = "./test-schema")]
async fn issue_490_a_sub_half_centime_remainder_is_written_off_as_rounding(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(10.00), dec!(0))]).await;
    // Un règlement de 9.9960 — montage en SQL, l'écriture par le vrai chemin :
    // il laisse 0.0040, que le règlement manuel refuse en trop-perçu.
    let je = kesh_db::repositories::journal_entries::create(
        &pool,
        seeded.fiscal_year_id,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: D(),
            journal: Journal::OD,
            description: "Règlement de montage".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: seeded.accounts["1000"],
                    debit: dec!(9.9960),
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: seeded.accounts["1100"],
                    debit: Decimal::ZERO,
                    credit: dec!(9.9960),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .expect("écriture de montage");
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_account_id) \
         VALUES (?, ?, ?, 9.9960, ?, 'internal_account', ?)",
    )
    .bind(seeded.company_id)
    .bind(inv)
    .bind(je.entry.id)
    .bind(D())
    .bind(seeded.accounts["1000"])
    .execute(&pool)
    .await
    .expect("règlement de montage");
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(0.0040)
    );

    let out = write_off(&pool, &seeded, inv, Nature::Rounding)
        .await
        .expect("solde #490");
    assert_eq!(out.amount, dec!(0.0040));
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(0)
    );
    assert_eq!(
        balance(&pool, seeded.accounts["1100"]).await,
        dec!(0),
        "créance à zéro"
    );
}

/// Un reste d'arrondi ne dépasse pas 5 centimes.
#[sqlx::test(migrations = "./test-schema")]
async fn rounding_nature_is_refused_from_five_centimes(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(10.00), dec!(0))]).await;
    settle_cash(&pool, &seeded, inv, dec!(9.95)).await; // reste 0.05
    let err = write_off(&pool, &seeded, inv, Nature::Rounding)
        .await
        .unwrap_err();
    assert!(
        matches!(err, DbError::InvalidInput(ref c) if c == "writeOffRoundingTooLarge"),
        "{err:?}"
    );
    // 0.04 passe.
    let inv = validated_invoice(&pool, &seeded, &[(dec!(10.00), dec!(0))]).await;
    settle_cash(&pool, &seeded, inv, dec!(9.96)).await;
    write_off(&pool, &seeded, inv, Nature::Rounding)
        .await
        .expect("0.04 est un reste d'arrondi");
}

/// Les refus : brouillon, facture annulée par avoir, facture payée sans ligne de
/// règlement, version périmée, compte non configuré ou archivé, date avant la
/// facture, date hors exercice, période verrouillée, compte TVA absent.
#[sqlx::test(migrations = "./test-schema")]
async fn write_off_refusals(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let lines = [(dec!(100.00), dec!(8.10))];

    // Brouillon.
    let inv = validated_invoice(&pool, &seeded, &lines).await;
    sqlx::query("UPDATE invoices SET status = 'draft', journal_entry_id = NULL WHERE id = ?")
        .bind(inv)
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(
        write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .unwrap_err(),
        DbError::IllegalStateTransition(_)
    ));

    // Facture annulée par avoir.
    let inv = validated_invoice(&pool, &seeded, &lines).await;
    credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: inv,
            date: D(),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("avoir");
    assert!(matches!(
        write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .unwrap_err(),
        DbError::IllegalStateTransition(_)
    ));

    // ⛔ Facture payée par l'ancien chemin : `paid_at` posé, aucune ligne.
    let inv = validated_invoice(&pool, &seeded, &lines).await;
    sqlx::query("UPDATE invoices SET paid_at = NOW() WHERE id = ?")
        .bind(inv)
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::BadDebt)
        .await
        .unwrap_err();
    assert!(
        matches!(err, DbError::InvalidInput(ref c) if c == "invoiceAlreadyPaid"),
        "{err:?}"
    );

    // Version périmée.
    let inv = validated_invoice(&pool, &seeded, &lines).await;
    let v = version(&pool, inv).await;
    let err = invoice_settlements_write::write_off_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        Nature::Discount,
        D(),
        v - 1,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::OptimisticLockConflict), "{err:?}");

    // Date avant la facture.
    let err = invoice_settlements_write::write_off_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        Nature::Discount,
        ymd(2026, 3, 1),
        v,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(err, DbError::InvalidInput(ref c) if c == "settledOnBeforeInvoiceDate"),
        "{err:?}"
    );

    // Date hors de tout exercice ouvert.
    let err = invoice_settlements_write::write_off_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        Nature::Discount,
        ymd(2031, 6, 1),
        v,
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::FiscalYearInvalid), "{err:?}");

    // Période verrouillée.
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(D())
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(matches!(err, DbError::PeriodLocked { .. }), "{err:?}");
    sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();

    // Compte TVA absent (la nature corrige la TVA).
    sqlx::query("UPDATE company_invoice_settings SET default_vat_payable_account_id = NULL WHERE company_id = ?")
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(matches!(err, DbError::ConfigurationRequired(_)), "{err:?}");
    // … mais les frais bancaires, sans TVA, passent.
    write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .expect("frais sans compte TVA");

    // Compte de nature non configuré, puis archivé.
    let inv = validated_invoice(&pool, &seeded, &lines).await;
    sqlx::query("UPDATE company_invoice_settings SET default_bad_debt_account_id = NULL WHERE company_id = ?")
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::BadDebt)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::WriteOffAccountNotConfigured { nature: "bad_debt" }
        ),
        "{err:?}"
    );
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(seeded.accounts["4000"])
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::WriteOffAccountNotConfigured {
                nature: "bank_fees"
            }
        ),
        "{err:?}"
    );

    // Aucun refus n'a rien écrit.
    let write_offs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM invoice_settlements WHERE settlement_type = 'write_off'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(write_offs, 1, "seul le solde de frais bancaires est passé");
}

/// ⛔ **L'invariant dans le temps** : tant qu'un solde existe, le règlement
/// antérieur ne s'annule pas (rang 1 bis). Une fois le solde annulé — TVA
/// contre-passée, facture rouverte —, il s'annule.
#[sqlx::test(migrations = "./test-schema")]
async fn a_settlement_cannot_be_cancelled_while_a_write_off_exists(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(1000.00), dec!(8.10))]).await;
    let settlement = settle_cash(&pool, &seeded, inv, dec!(864.80)).await;
    write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .expect("solde");
    let write_off_id: i64 = sqlx::query_scalar(
        "SELECT id FROM invoice_settlements WHERE invoice_id = ? AND settlement_type = 'write_off'",
    )
    .bind(inv)
    .fetch_one(&pool)
    .await
    .unwrap();

    // Lecture : le règlement est bloqué, le solde non.
    let mut conn = pool.acquire().await.unwrap();
    let hit = invoice_settlements_write::settlement_cancel_blocker(
        &mut conn,
        seeded.company_id,
        settlement,
        kesh_db::repositories::journal_entries::CancellationDating::Today(
            crate::jour::aujourd_hui_test(),
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        hit.map(|h| h.0),
        Some(SettlementCancelBlocker::WriteOffExists)
    );
    assert!(
        invoice_settlements_write::settlement_cancel_blocker(
            &mut conn,
            seeded.company_id,
            write_off_id,
            kesh_db::repositories::journal_entries::CancellationDating::Today(
                crate::jour::aujourd_hui_test()
            )
        )
        .await
        .unwrap()
        .is_none()
    );
    drop(conn);

    // Écriture : refusée, sans rien écrire.
    let err = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        settlement,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::WriteOffExists
            }
        ),
        "{err:?}"
    );

    // L'avoir et la dévalidation restent refusés tant que le solde existe.
    assert!(
        credit_notes::create_credit_note(
            &pool,
            NewCreditNote {
                company_id: seeded.company_id,
                invoice_id: inv,
                date: D()
            },
            Acteur::utilisateur(seeded.admin_user_id),
        )
        .await
        .is_err()
    );
    let v = version(&pool, inv).await;
    assert!(
        invoices::unvalidate(
            &pool,
            seeded.company_id,
            inv,
            Acteur::utilisateur(seeded.admin_user_id),
            v
        )
        .await
        .is_err()
    );

    // Le solde s'annule : TVA contre-passée, reste rétabli, facture rouverte.
    invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        write_off_id,
    )
    .await
    .expect("annulation du solde");
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(216.20)
    );
    let paid_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_none());
    // La TVA due revient à celle de la vente (−81.00 au crédit), la correction est
    // contre-passée.
    assert_eq!(balance(&pool, seeded.accounts["2000"]).await, dec!(-81.00));

    // Puis le règlement s'annule.
    invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        settlement,
    )
    .await
    .expect("annulation du règlement");
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(1081.00)
    );
}

/// Le rang : le motif « un solde existe » précède un exercice clos — sinon on
/// ferait rouvrir un exercice pour rien.
#[sqlx::test(migrations = "./test-schema")]
async fn the_write_off_motive_comes_before_a_closed_fiscal_year(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(0))]).await;
    let settlement = settle_cash(&pool, &seeded, inv, dec!(60.00)).await;
    write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .expect("solde");
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let hit = invoice_settlements_write::settlement_cancel_blocker(
        &mut conn,
        seeded.company_id,
        settlement,
        kesh_db::repositories::journal_entries::CancellationDating::Today(
            crate::jour::aujourd_hui_test(),
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        hit.map(|h| h.0),
        Some(SettlementCancelBlocker::WriteOffExists)
    );
}

/// Le sens inverse : une facture soldée sort des candidats du rapprochement.
#[sqlx::test(migrations = "./test-schema")]
async fn a_written_off_invoice_is_no_reconciliation_candidate(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(0))]).await;
    settle_cash(&pool, &seeded, inv, dec!(98.00)).await;
    let before = reconciliation::find_unpaid_invoices_for_window(
        &pool,
        seeded.company_id,
        reconciliation::InvoiceDateWindow::for_payment_date(D()),
        dec!(2.00),
        dec!(0),
    )
    .await
    .unwrap();
    assert!(
        before.iter().any(|c| c.invoice.id == inv),
        "candidate avant le solde"
    );
    write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .expect("solde");
    let after = reconciliation::find_unpaid_invoices_for_window(
        &pool,
        seeded.company_id,
        reconciliation::InvoiceDateWindow::for_payment_date(D()),
        dec!(2.00),
        dec!(0),
    )
    .await
    .unwrap();
    assert!(
        after.iter().all(|c| c.invoice.id != inv),
        "plus candidate après le solde"
    );
}

/// La garde `Σ TVA < A` de la fonction pure — inatteignable par le prorata,
/// donc exercée avec des parts injectées.
#[test]
fn write_off_lines_refuse_vat_reaching_the_amount() {
    use kesh_core::accounting::vat::VatRateShare;
    let share = |vat| VatRateShare {
        rate_percent: dec!(8.10),
        base_ht: dec!(0),
        vat_amount: vat,
    };
    let err = invoice_settlements::write_off_journal_lines(
        1,
        2,
        Some(3),
        None,
        dec!(1.00),
        &[share(dec!(1.00))],
    )
    .unwrap_err();
    assert!(matches!(err, DbError::Invariant(_)), "{err:?}");
    // Juste sous le montant : l'écriture se construit, équilibrée.
    let lines = invoice_settlements::write_off_journal_lines(
        1,
        2,
        Some(3),
        None,
        dec!(1.00),
        &[share(dec!(0.99))],
    )
    .unwrap();
    let debit: Decimal = lines.iter().map(|l| l.debit).sum();
    let credit: Decimal = lines.iter().map(|l| l.credit).sum();
    assert_eq!(debit, credit);
    assert_eq!(lines[0].debit, dec!(0.01));
    // Des parts sans compte de TVA : erreur de l'appelant.
    assert!(
        invoice_settlements::write_off_journal_lines(1, 2, None, None, dec!(10), &[share(dec!(1))])
            .is_err()
    );
}

/// Revue P1 (B1) — la **fraction de centime** d'un reste exact à quatre décimales
/// va au compte de différences d'arrondi, pas au compte de la nature ; la nature
/// `rounding`, elle, la garde tout entière sur son compte.
#[test]
fn write_off_lines_route_the_sub_centime_to_the_rounding_account() {
    // 10.0050 → 10.01 au centime, écart −0.0050 au crédit du compte d'arrondi 9.
    let lines =
        invoice_settlements::write_off_journal_lines(1, 2, None, Some(9), dec!(10.0050), &[])
            .unwrap();
    let got: Vec<_> = lines
        .iter()
        .map(|l| (l.account_id, l.debit, l.credit))
        .collect();
    assert_eq!(
        got,
        vec![
            (1, dec!(10.01), dec!(0)),
            (9, dec!(0), dec!(0.0050)),
            (2, dec!(0), dec!(10.0050))
        ]
    );
    // Sans compte d'arrondi : erreur de l'appelant, rien n'est écrit en charge.
    assert!(
        invoice_settlements::write_off_journal_lines(1, 2, None, None, dec!(10.0050), &[]).is_err()
    );
    // Nature `rounding` : le compte de la nature EST le compte d'arrondi.
    let lines =
        invoice_settlements::write_off_journal_lines(9, 2, None, Some(9), dec!(0.0040), &[])
            .unwrap();
    let got: Vec<_> = lines
        .iter()
        .map(|l| (l.account_id, l.debit, l.credit))
        .collect();
    assert_eq!(
        got,
        vec![(9, dec!(0.0040), dec!(0)), (2, dec!(0), dec!(0.0040))]
    );
}

/// Revue P1 (B1), par la base : une facture à prix fractionnaire (3.3350) soldée
/// en frais bancaires — le compte de frais reçoit 3.34, l'écart va au compte
/// d'arrondi, la créance tombe à zéro ; sans compte d'arrondi, refus.
#[sqlx::test(migrations = "./test-schema")]
async fn a_four_decimal_remainder_sends_its_sub_centime_to_the_rounding_account(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let rounding: i64 = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let inv = validated_invoice(&pool, &seeded, &[(dec!(3.3350), dec!(0))]).await;
    let out = write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .expect("solde");
    assert_eq!(out.amount, dec!(3.3350));
    assert_eq!(
        entry_lines(&pool, out.journal_entry_id).await,
        vec![
            (seeded.accounts["4000"], dec!(3.34), dec!(0)),
            (rounding, dec!(0), dec!(0.0050)),
            (seeded.accounts["1100"], dec!(0), dec!(3.3350)),
        ]
    );
    assert_eq!(balance(&pool, seeded.accounts["1100"]).await, dec!(0));

    let inv = validated_invoice(&pool, &seeded, &[(dec!(3.3350), dec!(0))]).await;
    sqlx::query("UPDATE company_invoice_settings SET default_rounding_account_id = NULL WHERE company_id = ?")
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::WriteOffAccountNotConfigured { nature: "rounding" }
        ),
        "{err:?}"
    );
}

/// Revue P1 (B4) — par la base, la combinaison que les tests purs ne composaient
/// pas : plusieurs taux, une ligne à 0 %, un arrondi figé négatif, et un reste
/// après règlement partiel.
#[sqlx::test(migrations = "./test-schema")]
async fn discount_with_several_rates_a_zero_rate_line_and_frozen_rounding(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let rounding: i64 = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // 100 × 1.081 + 50 × 1.026 + 30.02 = 189.42 brut, arrondi figé −0.02 → 189.40.
    let inv = validated_invoice(
        &pool,
        &seeded,
        &[
            (dec!(100.00), dec!(8.10)),
            (dec!(50.00), dec!(2.60)),
            (dec!(30.02), dec!(0)),
        ],
    )
    .await;
    // L'arrondi figé : sur la facture et dans l'écriture de vente (créance −0.02,
    // compte d'arrondi au débit), comme le pose la validation.
    let sale: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE invoices SET rounding_amount = -0.02 WHERE id = ?")
        .bind(inv)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE journal_entry_lines SET debit = debit - 0.02 WHERE entry_id = ? AND account_id = ?",
    )
    .bind(sale)
    .bind(seeded.accounts["1100"])
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, debit, credit, line_order) \
         SELECT ?, ?, 0.02, 0, COALESCE(MAX(line_order), 0) + 1 FROM journal_entry_lines WHERE entry_id = ?",
    )
    .bind(sale)
    .bind(rounding)
    .bind(sale)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(189.40)
    );

    settle_cash(&pool, &seeded, inv, dec!(94.70)).await; // la moitié
    let out = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .expect("solde");
    assert_eq!(out.amount, dec!(94.70));
    // TVA corrigée : la moitié de 8.10 et de 1.30 ; la ligne à 0 % ne porte rien.
    assert_eq!(
        entry_lines(&pool, out.journal_entry_id).await,
        vec![
            (seeded.accounts["4000"], dec!(90.00), dec!(0)),
            (seeded.accounts["2000"], dec!(4.05), dec!(0)),
            (seeded.accounts["2000"], dec!(0.65), dec!(0)),
            (seeded.accounts["1100"], dec!(0), dec!(94.70)),
        ]
    );
    assert_eq!(
        invoice_settlements::amount_due(&pool, inv).await.unwrap(),
        dec!(0)
    );
}

/// Revue P1 (B2) — un compte de TVA due archivé est refusé à la relecture, avec
/// le refus de configuration, avant toute écriture.
#[sqlx::test(migrations = "./test-schema")]
async fn an_archived_vat_payable_account_is_refused(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.10))]).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(seeded.accounts["2000"])
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(matches!(err, DbError::ConfigurationRequired(_)), "{err:?}");
    // Revue P2 (L3) : actif mais NON imputable — refusé de même.
    sqlx::query("UPDATE accounts SET active = TRUE, postable = FALSE WHERE id = ?")
        .bind(seeded.accounts["2000"])
        .execute(&pool)
        .await
        .unwrap();
    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(matches!(err, DbError::ConfigurationRequired(_)), "{err:?}");
}

/// Revue P1 (B3) — le **dé-rapprochement** rencontre le motif : la transaction
/// bancaire rapprochée du règlement ne se dé-rapproche pas tant que le solde
/// existe — à la lecture comme au geste.
#[sqlx::test(migrations = "./test-schema")]
async fn unlinking_a_reconciled_settlement_is_refused_while_a_write_off_exists(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(1000.00), dec!(8.10))]).await;
    let settlement = settle_cash(&pool, &seeded, inv, dec!(1000.00)).await;
    let entry: i64 =
        sqlx::query_scalar("SELECT journal_entry_id FROM invoice_settlements WHERE id = ?")
            .bind(settlement)
            .fetch_one(&pool)
            .await
            .unwrap();
    // Montage en SQL de l'état d'un rapprochement accepté (le chemin réel vit dans
    // `kesh-api`) : une transaction `reconciled` qui pointe l'écriture du règlement.
    let bank_account = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban) VALUES (?, 'Banque', 'CH9300762011623852957')",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let import = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, source_format, \
         period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 't.xml', REPEAT('b', 64), 'camt053', ?, ?, ?)",
    )
    .bind(seeded.company_id)
    .bind(bank_account)
    .bind(D())
    .bind(D())
    .bind(seeded.admin_user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let bt = sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, amount, \
         currency, details, matched_entry_id, status) \
         VALUES (?, ?, ?, ?, 1000.00, 'CHF', 'virement', ?, 'reconciled')",
    )
    .bind(seeded.company_id)
    .bind(import)
    .bind(bank_account)
    .bind(D())
    .bind(entry)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    write_off(&pool, &seeded, inv, Nature::BankFees)
        .await
        .expect("solde des 81.00");

    let view = reconciliation_cancel::get_view(&pool, seeded.company_id, bt)
        .await
        .unwrap()
        .expect("vue");
    assert_eq!(
        view.cancel_blocker.map(|h| h.0),
        Some(SettlementCancelBlocker::WriteOffExists)
    );
    let err = reconciliation_cancel::cancel(
        &pool,
        seeded.company_id,
        bt,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        matches!(
            err,
            // Le dé-rapprochement laisse le rang 1 (et 1 bis) au geste du
            // règlement (`reconciliation_cancel.rs`, étape 4).
            DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::WriteOffExists
            }
        ),
        "{err:?}"
    );
    let still: Option<i64> =
        sqlx::query_scalar("SELECT matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(bt)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        still,
        Some(entry),
        "le lien bancaire est rétabli par le rollback"
    );
}

/// Revue P2 (M1) — un reste **inférieur au demi-centime** soldé en frais (ou
/// escompte, ou perte) : l'arrondi au centime vaut zéro, rien n'est imputé à la
/// nature, tout le reste va au compte d'arrondi. Avant ce correctif, une erreur
/// interne (500) — le cas même de #490.
#[sqlx::test(migrations = "./test-schema")]
async fn a_sub_half_centime_remainder_under_another_nature_goes_to_the_rounding_account(
    pool: MySqlPool,
) {
    let seeded = company(&pool).await;
    let rounding: i64 = sqlx::query_scalar(
        "SELECT default_rounding_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    for nature in [Nature::BankFees, Nature::Discount, Nature::BadDebt] {
        let inv = validated_invoice(&pool, &seeded, &[(dec!(0.0040), dec!(0))]).await;
        let out = write_off(&pool, &seeded, inv, nature).await.expect("solde");
        assert_eq!(
            entry_lines(&pool, out.journal_entry_id).await,
            vec![
                (rounding, dec!(0.0040), dec!(0)),
                (seeded.accounts["1100"], dec!(0), dec!(0.0040))
            ],
            "{nature:?}"
        );
        assert_eq!(
            invoice_settlements::amount_due(&pool, inv).await.unwrap(),
            dec!(0)
        );
    }
}

/// La même règle, sur la fonction pure : nature et compte d'arrondi distincts,
/// reste nul au centime.
#[test]
fn write_off_lines_put_a_sub_half_centime_remainder_on_the_rounding_account() {
    let lines =
        invoice_settlements::write_off_journal_lines(1, 2, None, Some(9), dec!(0.0040), &[])
            .unwrap();
    let got: Vec<_> = lines
        .iter()
        .map(|l| (l.account_id, l.debit, l.credit))
        .collect();
    assert_eq!(
        got,
        vec![(9, dec!(0.0040), dec!(0)), (2, dec!(0), dec!(0.0040))]
    );
}

// ---------------------------------------------------------------------------
// Story 15-6b (#474, AC3 bis) — un compte d'écart désigné n'est pas la créance
// ---------------------------------------------------------------------------

/// Le chemin `confirm_retype` sans la route : la créance 1100 devient un compte
/// de `account_type` (rôle retiré), et porte toujours la créance des ventes
/// déjà validées. C'est ce qui rend le contrôle de TYPE d'un compte désigné
/// insuffisant.
async fn retype_receivable(pool: &MySqlPool, seeded: &SeededCompany, account_type: &str) {
    sqlx::query("UPDATE accounts SET account_type = ?, role = NULL WHERE id = ?")
        .bind(account_type)
        .bind(seeded.accounts["1100"])
        .execute(pool)
        .await
        .expect("changement de type");
}

/// Désigne `account_id` dans la colonne `column` des réglages de facturation.
async fn designate(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    column: &str,
    account_id: Option<i64>,
) {
    sqlx::query(&format!(
        "UPDATE company_invoice_settings SET {column} = ? WHERE company_id = ?"
    ))
    .bind(account_id)
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .expect("désignation");
}

/// Rien n'a été écrit : facture non payée, version inchangée, aucune ligne de
/// règlement, aucune écriture neuve, aucun audit de solde.
async fn assert_nothing_written(
    pool: &MySqlPool,
    inv: i64,
    version_before: i32,
    entries_before: i64,
) {
    let (paid_at, version): (Option<chrono::NaiveDateTime>, i32) =
        sqlx::query_as("SELECT paid_at, version FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(pool)
            .await
            .unwrap();
    assert!(paid_at.is_none(), "la facture ne doit pas être payée");
    assert_eq!(version, version_before, "version inchangée");
    let settlements: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(settlements, 0, "aucune ligne de règlement");
    let entries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(entries, entries_before, "aucune écriture neuve");
    let audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE action = 'invoice.written_off' AND entity_id = ?",
    )
    .bind(inv)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(audits, 0, "aucun audit");
}

async fn entry_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Story 15-6b, test 10 — **nature = créance** : la créance 1100 retypée en
/// charge et désignée compte d'escompte ; solder en escompte écrirait
/// `D 1100 / C 1100`. Refus `role: WriteOffNature`, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn a_write_off_nature_account_that_is_the_receivable_is_refused(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(0))]).await;
    retype_receivable(&pool, &seeded, "Expense").await;
    designate(
        &pool,
        &seeded,
        "default_discount_account_id",
        Some(seeded.accounts["1100"]),
    )
    .await;
    let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    match err {
        DbError::SettlementCounterpartyIsClaimAccount {
            account_id,
            ref account_number,
            claim: ClaimSide::Receivable,
            role: SettlementAccountRole::WriteOffNature,
            batch: None,
        } => {
            assert_eq!(account_id, seeded.accounts["1100"]);
            assert_eq!(account_number.as_deref(), Some("1100"));
        }
        other => panic!("refus attendu, obtenu {other:?}"),
    }
    assert_nothing_written(&pool, inv, v, n).await;
}

/// Story 15-6b, test 10 bis — **reste d'arrondi = créance** : la nature est un
/// compte de charge distinct, mais le reste à quatre décimales envoie sa
/// fraction de centime au compte d'arrondi, qui est la créance retypée. Le rôle
/// suit la COLONNE lue (`rounding`), pas la nature du geste.
#[sqlx::test(migrations = "./test-schema")]
async fn a_rounding_remainder_account_that_is_the_receivable_is_refused_as_rounding(
    pool: MySqlPool,
) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(3.3350), dec!(0))]).await;
    retype_receivable(&pool, &seeded, "Expense").await;
    designate(
        &pool,
        &seeded,
        "default_rounding_account_id",
        Some(seeded.accounts["1100"]),
    )
    .await;
    let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::SettlementCounterpartyIsClaimAccount {
                claim: ClaimSide::Receivable,
                role: SettlementAccountRole::Rounding,
                ..
            }
        ),
        "{err:?}"
    );
    assert_nothing_written(&pool, inv, v, n).await;
}

/// Story 15-6b — la nature `rounding` EST le compte d'arrondi : une seule
/// comparaison, sous `role: Rounding`.
#[sqlx::test(migrations = "./test-schema")]
async fn the_rounding_nature_on_the_receivable_is_refused_as_rounding(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(0.0300), dec!(0))]).await;
    retype_receivable(&pool, &seeded, "Expense").await;
    designate(
        &pool,
        &seeded,
        "default_rounding_account_id",
        Some(seeded.accounts["1100"]),
    )
    .await;
    let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

    let err = write_off(&pool, &seeded, inv, Nature::Rounding)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::SettlementCounterpartyIsClaimAccount {
                role: SettlementAccountRole::Rounding,
                ..
            }
        ),
        "{err:?}"
    );
    assert_nothing_written(&pool, inv, v, n).await;
}

/// Story 15-6b, test 10 ter — **ordre des refus du solde** : la nature égale à
/// la créance est refusée aussitôt la créance lue, AVANT la lecture de la TVA
/// due — donc avant son `CONFIGURATION_REQUIRED`.
#[sqlx::test(migrations = "./test-schema")]
async fn a_nature_on_the_receivable_is_refused_before_a_missing_vat_payable(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
    retype_receivable(&pool, &seeded, "Expense").await;
    designate(
        &pool,
        &seeded,
        "default_discount_account_id",
        Some(seeded.accounts["1100"]),
    )
    .await;
    designate(&pool, &seeded, "default_vat_payable_account_id", None).await;
    let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::SettlementCounterpartyIsClaimAccount {
                role: SettlementAccountRole::WriteOffNature,
                ..
            }
        ),
        "la nature précède la TVA due : {err:?}"
    );
    assert_nothing_written(&pool, inv, v, n).await;
}

/// Story 15-6b — **TVA due = créance** : la créance retypée en passif passe le
/// contrôle de type de la TVA due (Story 36-9) ; la comparaison est alors sa
/// seule garde.
#[sqlx::test(migrations = "./test-schema")]
async fn a_vat_payable_account_that_is_the_receivable_is_refused(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
    retype_receivable(&pool, &seeded, "Liability").await;
    designate(
        &pool,
        &seeded,
        "default_vat_payable_account_id",
        Some(seeded.accounts["1100"]),
    )
    .await;
    let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

    let err = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::SettlementCounterpartyIsClaimAccount {
                claim: ClaimSide::Receivable,
                role: SettlementAccountRole::VatPayable,
                ..
            }
        ),
        "{err:?}"
    );
    assert_nothing_written(&pool, inv, v, n).await;
}

// ---------------------------------------------------------------------------
// Story 36-9 (#1044) — le compte de TVA due du solde contrôle son type
// ---------------------------------------------------------------------------

/// Story 36-9 (#1044) — le solde du reste en escompte ou en perte écrit la
/// correction de TVA sur le compte de TVA due **des réglages** : s'il n'est plus
/// un passif (retypé depuis sa désignation), le solde est refusé
/// `DesignatedAccountsWrongType`, comme la validation d'une facture (Story 35-3),
/// et rien n'est écrit. Retypage par `accounts::update`, le chemin réel, sauf
/// l'AC5 (exception écrite).
mod tva_due_type {
    use super::*;
    use kesh_db::entities::{AccountRole, AccountType, AccountUpdate};
    use kesh_db::errors::DesignatedSetting;
    use kesh_db::repositories::accounts;
    use kesh_db::test_fixtures::attendre_une_requete_en_cours;

    /// Motifs de la requête verrouillante de `vat_payable_account_for_write`
    /// (Story 36-9, D1) : la liste de colonnes la distingue du verrou partagé de
    /// la validation (`… active, postable, account_type FROM accounts FORCE
    /// INDEX`) et de celui des comptes de nature (`SELECT id FROM accounts`).
    const ACCESSEUR_TVA: &[&str] = &[
        "SELECT id, number, postable, account_type FROM accounts WHERE id",
        "FOR UPDATE",
    ];

    /// Modifie un compte par `accounts::update` (celui de `PUT
    /// /api/v1/accounts/{id}`), confirmation du retypage donnée : type et rôle
    /// donnés, nom et imputabilité inchangés.
    async fn update_account(
        pool: &MySqlPool,
        seeded: &SeededCompany,
        account_id: i64,
        account_type: AccountType,
        role: Option<AccountRole>,
    ) {
        let a = accounts::find_by_id(pool, account_id)
            .await
            .unwrap()
            .expect("compte");
        accounts::update(
            pool,
            account_id,
            a.version,
            Acteur::utilisateur(seeded.admin_user_id),
            AccountUpdate {
                name: a.name,
                account_type,
                role,
                postable: a.postable,
                // Story 37-1 : devise et comptes de différence propres inchangés
                // (intégration de la v0.18.0).
                currency: Default::default(),
                own_fx_accounts: Default::default(),
                mirror: kesh_db::entities::MirrorChange::Unchanged,
                default_vat_code: Default::default(),
                parent: Default::default(),
            },
            true,
        )
        .await
        .expect("accounts::update : le retypage d'un compte désigné passe");
    }

    /// `(id, numéro, réglage, attendu, réel)` d'un `DesignatedAccountsWrongType`.
    fn wrong_type(err: DbError) -> Vec<(i64, String, DesignatedSetting, AccountType, AccountType)> {
        match err {
            DbError::DesignatedAccountsWrongType(list) => list
                .iter()
                .map(|a| {
                    (
                        a.account_id,
                        a.account_number.clone(),
                        a.setting,
                        a.expected_type,
                        a.actual_type,
                    )
                })
                .collect(),
            other => panic!("attendu DesignatedAccountsWrongType, obtenu {other:?}"),
        }
    }

    /// Le refus attendu pour la TVA due `2000` de type `actual`.
    fn vat_refusal(
        seeded: &SeededCompany,
        actual: AccountType,
    ) -> Vec<(i64, String, DesignatedSetting, AccountType, AccountType)> {
        vec![(
            seeded.accounts["2000"],
            "2000".to_string(),
            DesignatedSetting::VatPayable,
            AccountType::Liability,
            actual,
        )]
    }

    /// AC1 — la TVA due `2000`, de rôle `VatPayable`, retypée en actif **en
    /// gardant son rôle** (un rôle de bilan admet l'actif) : l'escompte et la
    /// perte sont refusés, rien n'est écrit.
    #[sqlx::test(migrations = "./test-schema")]
    async fn a_vat_payable_retyped_as_an_asset_keeping_its_role_is_refused(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let vat = seeded.accounts["2000"];
        update_account(
            &pool,
            &seeded,
            vat,
            AccountType::Liability,
            Some(AccountRole::VatPayable),
        )
        .await;
        assert_eq!(
            accounts::find_by_id(&pool, vat)
                .await
                .unwrap()
                .unwrap()
                .role,
            Some(AccountRole::VatPayable),
            "montage : le rôle est posé"
        );
        let discount = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        let bad_debt = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        update_account(
            &pool,
            &seeded,
            vat,
            AccountType::Asset,
            Some(AccountRole::VatPayable),
        )
        .await;
        assert_eq!(
            accounts::find_by_id(&pool, vat)
                .await
                .unwrap()
                .unwrap()
                .role,
            Some(AccountRole::VatPayable),
            "montage : le rôle est gardé au retypage"
        );

        for (inv, nature) in [(discount, Nature::Discount), (bad_debt, Nature::BadDebt)] {
            let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);
            let err = write_off(&pool, &seeded, inv, nature)
                .await
                .expect_err("le solde est refusé");
            assert_eq!(
                wrong_type(err),
                vat_refusal(&seeded, AccountType::Asset),
                "{nature:?}"
            );
            assert_nothing_written(&pool, inv, v, n).await;
        }
    }

    /// AC2 — la TVA due sans rôle, retypée seule en charge : même refus.
    #[sqlx::test(migrations = "./test-schema")]
    async fn a_vat_payable_retyped_as_an_expense_is_refused(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        update_account(
            &pool,
            &seeded,
            seeded.accounts["2000"],
            AccountType::Expense,
            None,
        )
        .await;
        let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

        let err = write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .expect_err("le solde est refusé");
        assert_eq!(wrong_type(err), vat_refusal(&seeded, AccountType::Expense));
        assert_nothing_written(&pool, inv, v, n).await;
    }

    /// Revue P1 (B3, E2) — la TVA due retypée en **produit** : même refus. Le
    /// contrôle est « n'est plus un passif », non une liste de types.
    #[sqlx::test(migrations = "./test-schema")]
    async fn a_vat_payable_retyped_as_a_revenue_is_refused(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        update_account(
            &pool,
            &seeded,
            seeded.accounts["2000"],
            AccountType::Revenue,
            None,
        )
        .await;
        let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

        let err = write_off(&pool, &seeded, inv, Nature::BadDebt)
            .await
            .expect_err("le solde est refusé");
        assert_eq!(wrong_type(err), vat_refusal(&seeded, AccountType::Revenue));
        assert_nothing_written(&pool, inv, v, n).await;
    }

    /// AC3 — garde de non-régression (vert au départ) : ce qui ne corrige pas la
    /// TVA ne lit pas le compte de TVA due, même retypé — frais bancaires et
    /// reste d'arrondi d'une facture à TVA, escompte d'une facture sans TVA, et
    /// (revue P1, E1) escompte d'un reste si petit d'une facture à TVA que sa
    /// part de TVA s'arrondit à zéro (`write_off_vat_shares` l'omet).
    #[sqlx::test(migrations = "./test-schema")]
    async fn what_does_not_correct_vat_passes_with_a_retyped_vat_payable(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let vat = seeded.accounts["2000"];
        let fees = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        let rounding = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        let no_vat = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(0))]).await;
        let tiny = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        // 108.10 − 108.06 : un reste de 4 centimes, soldable en reste d'arrondi.
        settle_cash(&pool, &seeded, rounding, dec!(108.06)).await;
        // 108.10 − 108.04 : un reste de 6 centimes ; sa TVA, 0.06 × 8.10 / 108.10
        // = 0.0045, s'arrondit à 0.00 : aucune part, la TVA due n'est pas lue.
        settle_cash(&pool, &seeded, tiny, dec!(108.04)).await;
        update_account(&pool, &seeded, vat, AccountType::Asset, None).await;

        for (inv, nature) in [
            (fees, Nature::BankFees),
            (rounding, Nature::Rounding),
            (no_vat, Nature::Discount),
            (tiny, Nature::Discount),
        ] {
            let out = write_off(&pool, &seeded, inv, nature)
                .await
                .unwrap_or_else(|e| panic!("{nature:?} : le solde passe : {e:?}"));
            let lines = entry_lines(&pool, out.journal_entry_id).await;
            // Revue P1 (B1) : l'écriture existe et crédite la créance — sans quoi
            // le `all` ci-dessous passerait à vide.
            assert!(
                lines
                    .iter()
                    .any(|(account, _, credit)| *account == seeded.accounts["1100"]
                        && *credit > Decimal::ZERO),
                "{nature:?} : la créance est créditée : {lines:?}"
            );
            assert!(
                lines.iter().all(|(account, _, _)| *account != vat),
                "{nature:?} : aucune ligne sur la TVA due : {lines:?}"
            );
        }
    }

    /// AC4 — **ordre des refus** du compte de TVA due (D2, D3) : retypé et
    /// archivé → `ConfigurationRequired` ; retypé et non imputable → le refus de
    /// type ; désigné sur la créance non retypée (un actif) → le refus de type,
    /// avant la comparaison à la créance.
    #[sqlx::test(migrations = "./test-schema")]
    async fn the_type_comes_after_archived_and_before_non_postable_and_claim(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let vat = seeded.accounts["2000"];
        let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        update_account(&pool, &seeded, vat, AccountType::Asset, None).await;
        let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

        // Retypé ET archivé : l'archivage prime.
        sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
            .bind(vat)
            .execute(&pool)
            .await
            .unwrap();
        let err = write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .unwrap_err();
        assert!(
            matches!(err, DbError::ConfigurationRequired(ref s) if s == "default_vat_payable_account_id"),
            "{err:?}"
        );
        assert_nothing_written(&pool, inv, v, n).await;

        // Retypé ET non imputable : le type prime.
        sqlx::query("UPDATE accounts SET active = TRUE, postable = FALSE WHERE id = ?")
            .bind(vat)
            .execute(&pool)
            .await
            .unwrap();
        let err = write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .unwrap_err();
        assert_eq!(wrong_type(err), vat_refusal(&seeded, AccountType::Asset));
        assert_nothing_written(&pool, inv, v, n).await;

        // Désigné sur la créance `1100`, non retypée (un actif) : le type d'abord.
        designate(
            &pool,
            &seeded,
            "default_vat_payable_account_id",
            Some(seeded.accounts["1100"]),
        )
        .await;
        let err = write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .unwrap_err();
        assert_eq!(
            wrong_type(err),
            vec![(
                seeded.accounts["1100"],
                "1100".to_string(),
                DesignatedSetting::VatPayable,
                AccountType::Liability,
                AccountType::Asset,
            )]
        );
        assert_nothing_written(&pool, inv, v, n).await;
    }

    /// AC4 — une nature égale à la créance précède le refus de type de la TVA
    /// due : la nature est lue et comparée avant.
    #[sqlx::test(migrations = "./test-schema")]
    async fn a_nature_on_the_receivable_precedes_a_retyped_vat_payable(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        update_account(
            &pool,
            &seeded,
            seeded.accounts["2000"],
            AccountType::Asset,
            None,
        )
        .await;
        retype_receivable(&pool, &seeded, "Expense").await;
        designate(
            &pool,
            &seeded,
            "default_discount_account_id",
            Some(seeded.accounts["1100"]),
        )
        .await;
        let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

        let err = write_off(&pool, &seeded, inv, Nature::Discount)
            .await
            .unwrap_err();
        assert!(
            matches!(
                err,
                DbError::SettlementCounterpartyIsClaimAccount {
                    role: SettlementAccountRole::WriteOffNature,
                    ..
                }
            ),
            "la nature précède le type de la TVA due : {err:?}"
        );
        assert_nothing_written(&pool, inv, v, n).await;
    }

    /// AC5 — **le type se lit frais, sous le verrou** (patron
    /// `the_type_is_read_fresh_under_the_lock` de la 35-3) : une transaction tient
    /// `2000` `FOR UPDATE` et le retype en actif sans conclure ; le solde est vu
    /// en attente sur l'accesseur de la TVA due ; la transaction valide ; le
    /// solde lit le type validé et refuse.
    ///
    /// Exception à la règle « retypage par `accounts::update` » : celui-ci
    /// commite lui-même et ne se tient pas ouvert. Sous une lecture du type
    /// séparée et non verrouillante (mutation M3), l'instantané REPEATABLE READ
    /// du solde, ouvert avant le retypage, y verrait encore un passif.
    #[sqlx::test(migrations = "./test-schema")]
    async fn the_vat_payable_type_is_read_fresh_under_the_lock(pool: MySqlPool) {
        let seeded = company(&pool).await;
        let vat = seeded.accounts["2000"];
        let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(8.1))]).await;
        let (v, n) = (version(&pool, inv).await, entry_count(&pool).await);

        let mut bloqueuse = pool.begin().await.unwrap();
        sqlx::query("SELECT id, name FROM accounts WHERE id = ? FOR UPDATE")
            .bind(vat)
            .fetch_all(&mut *bloqueuse)
            .await
            .unwrap();
        sqlx::query("UPDATE accounts SET account_type = 'Asset' WHERE id = ?")
            .bind(vat)
            .execute(&mut *bloqueuse)
            .await
            .unwrap();
        let (p, c, u) = (pool.clone(), seeded.company_id, seeded.admin_user_id);
        let tache = tokio::spawn(async move {
            invoice_settlements_write::write_off_invoice(
                &p,
                Acteur::utilisateur(u),
                c,
                inv,
                Nature::Discount,
                D(),
                v,
            )
            .await
        });
        let vue = attendre_une_requete_en_cours(&pool, ACCESSEUR_TVA, || tache.is_finished()).await;
        assert!(
            vue,
            "le solde n'a pas été vu en attente sur l'accesseur de la TVA due : {:?}",
            tache.await.map(|r| r.map(|o| o.journal_entry_id))
        );
        bloqueuse.commit().await.unwrap();

        let err = tache.await.expect("tâche").expect_err("refusé");
        assert_eq!(wrong_type(err), vat_refusal(&seeded, AccountType::Asset));
        assert_nothing_written(&pool, inv, v, n).await;
    }
}

// ---------------------------------------------------------------------------
// Story 15-1a2-0 (#518) — le lettrage figé par la période (rang 2 bis)
// ---------------------------------------------------------------------------

/// L'écriture d'une ligne `invoice_settlements` (règlement ou solde).
async fn settlement_entry(pool: &MySqlPool, settlement_id: i64) -> i64 {
    sqlx::query_scalar("SELECT journal_entry_id FROM invoice_settlements WHERE id = ?")
        .bind(settlement_id)
        .fetch_one(pool)
        .await
        .expect("écriture du règlement")
}

/// L'écriture de vente d'une facture.
async fn sale_entry(pool: &MySqlPool, inv: i64) -> i64 {
    sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .expect("écriture de vente")
}

/// Le motif lu par la vue pour une ligne `invoice_settlements`.
async fn read_blocker(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    settlement_id: i64,
) -> Option<SettlementCancelBlocker> {
    let mut conn = pool.acquire().await.unwrap();
    invoice_settlements_write::settlement_cancel_blocker(
        &mut conn,
        seeded.company_id,
        settlement_id,
        kesh_db::repositories::journal_entries::CancellationDating::Today(
            crate::jour::aujourd_hui_test(),
        ),
    )
    .await
    .expect("lecture")
    .map(|h| h.0)
}

/// Écritures, lignes `invoice_settlements` et audit — ce qu'un refus ne touche pas.
async fn traces(pool: &MySqlPool) -> [i64; 3] {
    let mut out = [0; 3];
    for (i, table) in ["journal_entries", "invoice_settlements", "audit_log"]
        .iter()
        .enumerate()
    {
        out[i] = sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {table}"))
            .fetch_one(pool)
            .await
            .unwrap();
    }
    out
}

/// AC3 (b) — facture B soldée par un **solde seul**, lettrage figé : l'annulation
/// du solde est refusée (rang 2 bis), rien n'est écrit. AC2 (c), **1 bis × 2
/// bis** — facture A soldée par un règlement ET un solde, lettrage figé :
/// l'annulation du règlement rend `WriteOffExists` (lecture et écriture), celle
/// du solde le rang 2 bis. Deux factures DISTINCTES (D4 point 4).
#[sqlx::test(migrations = "./test-schema")]
async fn write_off_cancel_and_rank_1_bis_under_a_frozen_lettering(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let creance = seeded.accounts["1100"];

    // Facture A : règlement de 60, puis solde du reste.
    let a = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(0))]).await;
    let reglement_a = settle_cash(&pool, &seeded, a, dec!(60.00)).await;
    write_off(&pool, &seeded, a, Nature::BankFees)
        .await
        .expect("solde A");
    let solde_a: i64 = sqlx::query_scalar(
        "SELECT id FROM invoice_settlements WHERE invoice_id = ? AND settlement_type = 'write_off'",
    )
    .bind(a)
    .fetch_one(&pool)
    .await
    .unwrap();
    let cle_a = poser_groupe_document(
        &pool,
        creance,
        &[
            sale_entry(&pool, a).await,
            settlement_entry(&pool, reglement_a).await,
            settlement_entry(&pool, solde_a).await,
        ],
    )
    .await;

    // Facture B : un solde seul.
    let b = validated_invoice(&pool, &seeded, &[(dec!(50.00), dec!(0))]).await;
    write_off(&pool, &seeded, b, Nature::BankFees)
        .await
        .expect("solde B");
    let solde_b: i64 = sqlx::query_scalar(
        "SELECT id FROM invoice_settlements WHERE invoice_id = ? AND settlement_type = 'write_off'",
    )
    .bind(b)
    .fetch_one(&pool)
    .await
    .unwrap();
    let cle_b = poser_groupe_document(
        &pool,
        creance,
        &[
            sale_entry(&pool, b).await,
            settlement_entry(&pool, solde_b).await,
        ],
    )
    .await;

    // Le verrou ENSUITE, à la date de toutes les lignes (`D`).
    kesh_db::repositories::companies::lock_books(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        D(),
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou");

    let cancel = |inv: i64, sid: i64| {
        let pool = pool.clone();
        let (user, company_id) = (seeded.admin_user_id, seeded.company_id);
        async move {
            invoice_settlements_write::cancel_settlement(
                &pool,
                Acteur::utilisateur(user),
                company_id,
                inv,
                sid,
            )
            .await
            .expect_err("refusée")
        }
    };
    let refus = |err: &DbError, motif: SettlementCancelBlocker| matches!(err, DbError::SettlementNotCancellable { blocker } if *blocker == motif);
    let avant = traces(&pool).await;

    // AC3 (b) — le solde seul de B.
    assert_eq!(
        read_blocker(&pool, &seeded, solde_b).await,
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods)
    );
    let err = cancel(b, solde_b).await;
    assert!(
        refus(
            &err,
            SettlementCancelBlocker::DocumentLetteringInClosedPeriods
        ),
        "{err:?}"
    );

    // 1 bis × 2 bis — le règlement de A : le solde d'abord (rang 1 bis).
    assert_eq!(
        read_blocker(&pool, &seeded, reglement_a).await,
        Some(SettlementCancelBlocker::WriteOffExists)
    );
    let err = cancel(a, reglement_a).await;
    assert!(
        refus(&err, SettlementCancelBlocker::WriteOffExists),
        "{err:?}"
    );
    // … et le solde de A : figé (rang 2 bis).
    assert_eq!(
        read_blocker(&pool, &seeded, solde_a).await,
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods)
    );
    let err = cancel(a, solde_a).await;
    assert!(
        refus(
            &err,
            SettlementCancelBlocker::DocumentLetteringInClosedPeriods
        ),
        "{err:?}"
    );

    assert_eq!(traces(&pool).await, avant, "rien d'écrit");
    assert_eq!(
        lignes_du_groupe(&pool, cle_a).await,
        3,
        "marques de A intactes"
    );
    assert_eq!(
        lignes_du_groupe(&pool, cle_b).await,
        2,
        "marques de B intactes"
    );
}

/// Story 33-6 (#450, AC-1) — la sortie du solde porte la facture, ses lignes, le
/// réglé et le reste d'après le solde, lus dans sa transaction.
#[sqlx::test(migrations = "./test-schema")]
async fn la_sortie_du_solde_porte_la_facture_relue(pool: MySqlPool) {
    let seeded = company(&pool).await;
    let inv = validated_invoice(&pool, &seeded, &[(dec!(100.00), dec!(0))]).await;
    settle_cash(&pool, &seeded, inv, dec!(90.00)).await;

    let out = write_off(&pool, &seeded, inv, Nature::Discount)
        .await
        .expect("solde");

    let (read_version, paid_at): (i32, Option<chrono::NaiveDateTime>) =
        sqlx::query_as("SELECT version, paid_at FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(out.invoice.version, read_version);
    assert_eq!(out.invoice.paid_at, paid_at);
    assert!(out.invoice.paid_at.is_some());
    assert_eq!(out.lines.len(), 1);
    assert_eq!(out.amount, dec!(10.00));
    assert_eq!(out.amount_settled, dec!(100.00));
    assert_eq!(out.amount_due, Decimal::ZERO);
}
