//! Règlement manuel d'une facture client — Story 24-3 (#372).
//!
//! ⚠️ **Ce que ces tests protègent, et pourquoi ils sont ici.** Le mode de
//! règlement est **indifférent au traitement comptable** : espèces, poste,
//! compensation ou virement, seule change la contrepartie. C'est cette
//! indifférence qui doit tenir dans le temps — la tentation de traiter le cash
//! « plus simplement » est exactement ce qui a produit le défaut de #372.
//!
//! ⛔ **Et s'il fallait plus de rigueur d'un côté, ce serait le cash** : les
//! espèces n'ont aucune trace externe, ce qui en fait la zone la plus scrutée
//! par l'AFC. Une caisse ne peut jamais être créditrice.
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
    NewInvoice, NewInvoiceLine, NewJournalEntry, NewJournalEntryLine, SettlementChoice,
};
use kesh_db::repositories::{invoice_settlements, invoice_settlements_write, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

#[path = "support/document_group.rs"]
mod document_group;
use document_group::{lignes_du_groupe, poser_groupe_document};

#[path = "support/reglement_version.rs"]
mod reglement_version;
use reglement_version::{settle_at_current_version, version_de};

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("date valide")
}

/// Une facture validée de `amount`, avec son écriture de vente
/// `D créance / C produit` — sans quoi il n'y aurait rien à solder.
async fn validated_invoice(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    amount: Decimal,
    date: NaiveDate,
) -> i64 {
    let receivable = seeded.accounts["1100"];
    let revenue = seeded.accounts["3000"];

    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client règlement', TRUE) RETURNING id",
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

    // Écriture de vente posée à la main : ce fichier teste le RÈGLEMENT, pas la
    // validation. Une ligne de débit unique sur la créance — l'invariante que
    // `settle_invoice` exploite.
    let je = kesh_db::repositories::journal_entries::create(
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

/// Solde d'un compte — `débit − crédit` sur toutes ses lignes.
async fn solde(pool: &MySqlPool, account_id: i64) -> Decimal {
    sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(debit) - SUM(credit), 0) FROM journal_entry_lines \
         WHERE account_id = ?",
    )
    .bind(account_id)
    .fetch_one(pool)
    .await
    .expect("solde")
}

/// ⛔ **Un règlement en ESPÈCES produit son écriture, exactement comme un
/// virement.** C'est le défaut de #372 : jusqu'ici, seul le chemin bancaire
/// comptabilisait.
#[sqlx::test(migrations = "./test-schema")]
async fn un_reglement_en_especes_meut_la_caisse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let creance = seeded.accounts["1100"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;

    let out = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect("règlement espèces");

    assert!(out.fully_settled);
    assert_eq!(out.amount_due_after, Decimal::ZERO);
    assert_eq!(
        solde(&pool, caisse).await,
        dec!(100.00),
        "la caisse est DÉBITÉE — c'est ce que « payé en espèces » veut dire"
    );
    assert_eq!(
        solde(&pool, creance).await,
        Decimal::ZERO,
        "⛔ L'INVARIANTE : la créance se solde exactement"
    );

    let paid_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_some(), "solde nul ⇒ la facture est payée");
}

/// ⛔ **Deux MODES sur une même facture.** C'est ce qu'aucune colonne unique sur
/// `invoices` ne pourrait dire, et la raison pour laquelle le mode vit sur le
/// règlement.
#[sqlx::test(migrations = "./test-schema")]
async fn une_facture_se_regle_en_especes_puis_en_banque(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let creance = seeded.accounts["1100"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;

    // Un compte bancaire câblé sur un compte du grand livre.
    let bank_ledger: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .expect("compte banque");
    let bank_account_id: i64 = sqlx::query_scalar(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'UBS', 'CH4431999123000889012', TRUE, ?) RETURNING id",
    )
    .bind(seeded.company_id)
    .bind(bank_ledger)
    .fetch_one(&pool)
    .await
    .expect("compte bancaire");

    let out1 = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(60.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect("acompte espèces");
    assert!(
        !out1.fully_settled,
        "⛔ 60 sur 100 ne SOLDE pas — sinon la facture sortirait des relances"
    );
    assert_eq!(out1.amount_due_after, dec!(40.00));

    // Story 34-5 : la version du second vient de la sortie du premier.
    let out2 = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        SettlementChoice::BankTransfer { bank_account_id },
        dec!(40.00),
        ymd(2026, 3, 10),
        out1.invoice.version,
    )
    .await
    .expect("solde par virement");
    assert!(out2.fully_settled);

    assert_eq!(solde(&pool, caisse).await, dec!(60.00));
    assert_eq!(solde(&pool, bank_ledger).await, dec!(40.00));
    assert_eq!(
        solde(&pool, creance).await,
        Decimal::ZERO,
        "la créance se solde, quels que soient les modes employés"
    );

    let modes: Vec<String> = sqlx::query_scalar(
        "SELECT settlement_type FROM invoice_settlements WHERE invoice_id = ? ORDER BY id",
    )
    .bind(inv_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(modes, vec!["internal_account", "bank_transfer"]);
}

/// ⛔ **Le trop-perçu est refusé, et RIEN n'est écrit.** Sinon la créance
/// passerait créditrice.
#[sqlx::test(migrations = "./test-schema")]
async fn le_trop_percu_est_refuse_sans_rien_ecrire(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let creance = seeded.accounts["1100"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;

    let err = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(150.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect_err("un trop-perçu doit être refusé");
    assert!(format!("{err:?}").contains("overpayment"), "got {err:?}");

    assert_eq!(solde(&pool, caisse).await, Decimal::ZERO, "caisse intacte");
    assert_eq!(
        solde(&pool, creance).await,
        dec!(100.00),
        "la créance est intacte"
    );
    assert_eq!(
        invoice_settlements::list_for_invoice(&pool, seeded.company_id, inv_id)
            .await
            .unwrap()
            .len(),
        0
    );
}

/// Ce qu'un refus laisse en base : règlements de la facture, écritures au
/// journal, entrées d'audit sur la facture, et sa version.
async fn empreinte_reglement(pool: &MySqlPool, inv_id: i64) -> (i64, i64, i64, i32) {
    let reglements: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?")
            .bind(inv_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let ecritures: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    let audits: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'invoice' AND entity_id = ?",
    )
    .bind(inv_id)
    .fetch_one(pool)
    .await
    .unwrap();
    (
        reglements,
        ecritures,
        audits,
        version_de(pool, inv_id).await,
    )
}

/// ⛔ Story 34-5 (#951), AC-4 : **une version périmée est refusée en
/// `OptimisticLockConflict`, et rien n'est écrit** — ni règlement, ni écriture,
/// ni audit ; la version reste celle d'avant. C'est ce qui refuse le second envoi
/// d'un même règlement, dont le premier a incrémenté la version.
#[sqlx::test(migrations = "./test-schema")]
async fn une_version_perimee_est_refusee_sans_rien_ecrire(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(300.00), ymd(2026, 3, 1)).await;
    let ouverte = version_de(&pool, inv_id).await;
    let premier = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 5),
        ouverte,
    )
    .await
    .expect("premier envoi");
    assert_eq!(
        premier.invoice.version,
        ouverte + 1,
        "le règlement incrémente"
    );
    let avant = empreinte_reglement(&pool, inv_id).await;

    let err = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 5),
        ouverte,
    )
    .await
    .expect_err("le même règlement, à la même version, est refusé");

    assert!(
        matches!(err, DbError::OptimisticLockConflict),
        "got {err:?}"
    );
    assert_eq!(
        empreinte_reglement(&pool, inv_id).await,
        avant,
        "rien n'est écrit"
    );
    assert_eq!(avant.0, 1, "un seul règlement");
}

/// Story 34-5, AC-4 : **l'ordre des refus sous le verrou**. Le statut précède la
/// version : une facture annulée ou en brouillon rend `IllegalStateTransition`,
/// même avec une version périmée. La version précède la date, la contrepartie et
/// le trop-perçu : une version périmée rend `OptimisticLockConflict` même quand
/// le règlement serait refusé pour l'une de ces raisons.
#[sqlx::test(migrations = "./test-schema")]
async fn la_version_se_controle_apres_le_statut_et_avant_le_reste(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let perimee = version_de(&pool, inv_id).await - 1;
    let regler = |choice: SettlementChoice, amount: Decimal, le: NaiveDate| {
        let pool = pool.clone();
        let (user, company) = (seeded.admin_user_id, seeded.company_id);
        async move {
            invoice_settlements_write::settle_invoice(
                &pool,
                Acteur::utilisateur(user),
                company,
                inv_id,
                choice,
                amount,
                le,
                perimee,
            )
            .await
            .expect_err("refusé")
        }
    };
    let par_caisse = SettlementChoice::InternalAccount { account_id: caisse };
    let avant = empreinte_reglement(&pool, inv_id).await;

    // La version avant la date (règlement antérieur à la facture).
    let err = regler(par_caisse, dec!(10.00), ymd(2026, 1, 1)).await;
    assert!(
        matches!(err, DbError::OptimisticLockConflict),
        "date : {err:?}"
    );
    // La version avant la contrepartie (compte inconnu).
    let err = regler(
        SettlementChoice::InternalAccount { account_id: -1 },
        dec!(10.00),
        ymd(2026, 3, 5),
    )
    .await;
    assert!(
        matches!(err, DbError::OptimisticLockConflict),
        "contrepartie : {err:?}"
    );
    // La version avant le trop-perçu.
    let err = regler(par_caisse, dec!(150.00), ymd(2026, 3, 5)).await;
    assert!(
        matches!(err, DbError::OptimisticLockConflict),
        "trop-perçu : {err:?}"
    );
    assert_eq!(
        empreinte_reglement(&pool, inv_id).await,
        avant,
        "rien n'est écrit"
    );

    // Le statut avant la version : annulée, puis brouillon.
    for statut in ["cancelled", "draft"] {
        sqlx::query("UPDATE invoices SET status = ? WHERE id = ?")
            .bind(statut)
            .bind(inv_id)
            .execute(&pool)
            .await
            .unwrap();
        let err = regler(par_caisse, dec!(10.00), ymd(2026, 3, 5)).await;
        assert!(
            matches!(err, DbError::IllegalStateTransition(_)),
            "{statut} : {err:?}"
        );
    }
}

/// Story 34-5, revue P1 (E1-2, E1-3, A1-3) : les bornes de la comparaison et les
/// refus qui l'entourent.
/// - Une version **supérieure** à celle de la base est refusée comme une version
///   périmée : la comparaison est une égalité, non un ordre.
/// - Le montant non positif est refusé **avant** la transaction, même à une version
///   périmée.
/// - L'écart d'arrondi sans compte d'arrondi vient **après** la version.
/// - Une facture inconnue, ou d'une autre société, rend `NotFound` et non un
///   conflit, quelle que soit la version : un 409 dirait qu'elle existe.
#[sqlx::test(migrations = "./test-schema")]
async fn la_version_est_une_egalite_et_ses_voisins_gardent_leur_ordre(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let par_caisse = SettlementChoice::InternalAccount {
        account_id: seeded.accounts["1000"],
    };
    let le = ymd(2026, 3, 5);
    let regler = |inv: i64, company: i64, amount: Decimal, version: i32| {
        let pool = pool.clone();
        let user = seeded.admin_user_id;
        async move {
            invoice_settlements_write::settle_invoice(
                &pool,
                Acteur::utilisateur(user),
                company,
                inv,
                par_caisse,
                amount,
                le,
                version,
            )
            .await
            .expect_err("refusé")
        }
    };
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let courante = version_de(&pool, inv_id).await;
    let avant = empreinte_reglement(&pool, inv_id).await;

    // E1-2 : une version future.
    let err = regler(inv_id, seeded.company_id, dec!(10.00), courante + 1).await;
    assert!(
        matches!(err, DbError::OptimisticLockConflict),
        "future : {err:?}"
    );

    // A1-3 : le montant nul, avant la transaction, à une version périmée.
    let err = regler(inv_id, seeded.company_id, Decimal::ZERO, courante - 1).await;
    assert!(
        matches!(&err, DbError::InvalidInput(m) if m == "amountMustBePositive"),
        "montant nul : {err:?}"
    );

    // E1-3 : facture inconnue, puis facture d'une autre société.
    for (inv, company, cas) in [
        (inv_id + 9999, seeded.company_id, "inconnue"),
        (inv_id, seeded.company_id + 9999, "autre société"),
    ] {
        let err = regler(inv, company, dec!(10.00), 1).await;
        assert!(matches!(err, DbError::NotFound), "{cas} : {err:?}");
    }
    assert_eq!(
        empreinte_reglement(&pool, inv_id).await,
        avant,
        "rien n'est écrit"
    );

    // A1-3 : l'écart d'arrondi sans compte d'arrondi, refusé après la version.
    // Témoin d'abord : à la bonne version, c'est bien ce refus-là.
    let brut = validated_invoice(&pool, &seeded, dec!(10.0050), ymd(2026, 3, 1)).await;
    let v = version_de(&pool, brut).await;
    let err = regler(brut, seeded.company_id, dec!(10.01), v).await;
    assert!(
        matches!(err, DbError::RoundingAccountNotConfigured { .. }),
        "témoin d'arrondi : {err:?}"
    );
    let err = regler(brut, seeded.company_id, dec!(10.01), v - 1).await;
    assert!(
        matches!(err, DbError::OptimisticLockConflict),
        "arrondi à une version périmée : {err:?}"
    );
}

/// ⛔ **Un compte ARCHIVÉ est refusé.** Régler sur un compte qu'aucun écran ne
/// montre plus produirait une écriture invisible.
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_archive_est_refuse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;

    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(caisse)
        .execute(&pool)
        .await
        .unwrap();

    let err = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect_err("un compte archivé doit être refusé");
    // Story 15-5a — `matches!` sur la variante (un `contains` passerait pour
    // une variante voisine) ; un compte archivé reste `InactiveOrInvalidAccounts`.
    assert!(
        matches!(err, DbError::InactiveOrInvalidAccounts),
        "got {err:?}"
    );
}

/// ⛔ **Un compte NON IMPUTABLE est refusé** — et c'est ce test qui manquait.
///
/// Ce flux écrit avec `enforce_postable = false` : la garde de la Story 14-3b ne
/// s'applique donc PAS, et seul le `SELECT active, postable` de
/// `settle_invoice` tient la promesse. Sans lui, « Enregistrer un règlement » →
/// « Compte interne » → 9000 rouvrait, **d'un geste ordinaire**, le défaut que
/// la Story 24-5 ferme : le menu de l'écran ne filtrait que `active`, et le
/// compte de clôture y figurait.
///
/// ⛔ Relevé en passe 3 de revue de code de la Story 24-5 (#375), finding P3-1 —
/// CRITICAL. Le test d'à côté n'éprouvait que l'archivage : *un flux qui n'a
/// qu'une garde testée sur deux est un flux dont la seconde peut disparaître
/// sans que rien ne rougisse.*
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_non_imputable_est_refuse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;

    // Le compte reste ACTIF — c'est bien `postable` seul qui doit refuser.
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(caisse)
        .execute(&pool)
        .await
        .unwrap();

    let err = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect_err("un compte non imputable doit être refusé");
    // Story 15-5a (#429) — réécrit à dessein : le refus porte son vrai nom et
    // nomme le compte (auparavant `InactiveOrInvalidAccounts`).
    match &err {
        DbError::AccountsNotPostable(list) => {
            let named: Vec<(i64, &str)> = list
                .iter()
                .map(|a| (a.account_id, a.account_number.as_str()))
                .collect();
            assert_eq!(named, vec![(caisse, "1000")]);
        }
        other => panic!("attendu AccountsNotPostable, obtenu {other:?}"),
    }

    // Et rien n'a été écrit : ni règlement, ni écriture.
    assert_eq!(
        invoice_settlements::list_for_invoice(&pool, seeded.company_id, inv_id)
            .await
            .unwrap()
            .len(),
        0,
        "aucun règlement ne doit subsister"
    );
    assert_eq!(
        solde(&pool, caisse).await,
        Decimal::ZERO,
        "le compte refusé reste intact"
    );
}

/// ⛔ **Un règlement ne PRÉCÈDE pas sa facture** — la seule garde de
/// `mark_as_paid` qui reste vraie, et qui a été portée plutôt que perdue.
#[sqlx::test(migrations = "./test-schema")]
async fn un_reglement_ne_precede_pas_sa_facture(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let caisse = seeded.accounts["1000"];
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 10)).await;

    let err = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 1),
    )
    .await
    .expect_err("un règlement antérieur à sa facture doit être refusé");
    assert!(
        format!("{err:?}").contains("settledOnBeforeInvoiceDate"),
        "got {err:?}"
    );

    // ⚠️ La veille reste ACCEPTÉE : `settled_on` est une date de valeur bancaire
    // et `invoice.date` une date métier locale — l'écart de fuseau suffit à
    // faire apparaître un règlement « la veille » d'une facture du même jour.
    settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: caisse },
        dec!(100.00),
        ymd(2026, 3, 9),
    )
    .await
    .expect("la tolérance d'un jour doit passer");
}

// ===========================================================================
// Story 25-3-a-1 (#414) — annuler un règlement client
// ===========================================================================

use kesh_db::errors::{DbError, ReversalBlocker, SettlementCancelBlocker};
use kesh_db::repositories::journal_entries::{self, CancellationDating, ReversalAuthority};
use kesh_db::repositories::settlement_cancellation::settlement_entry_cancel_blocker;
use kesh_db::repositories::{accounts, companies, credit_notes, fiscal_years};

/// Règle `amount` en espèces et rend `(settlement_id, journal_entry_id)`.
async fn settle_cash(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    inv_id: i64,
    amount: Decimal,
    on: NaiveDate,
) -> (i64, i64) {
    let out = settle_at_current_version(
        pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        amount,
        on,
    )
    .await
    .expect("règlement");
    let sid: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(pool)
            .await
            .expect("ligne de règlement");
    (sid, out.journal_entry_id)
}

/// Rapproche l'écriture `entry_id` d'une transaction bancaire et rend l'id de
/// la transaction.
///
/// ⚠️ **Montage en SQL, et dit tel** : le rapprochement réel
/// (`accept_one_invoice`) vit dans `kesh-api`. Le chemin réel est exercé par
/// `reconciliation_e2e.rs::cancelling_a_reconciled_settlement_is_refused` ;
/// ici, on n'a besoin que de l'ÉTAT qu'il produit — `matched_entry_id`.
async fn match_to_bank(pool: &MySqlPool, company_id: i64, entry_id: i64, on: NaiveDate) -> i64 {
    let bank_account = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban) \
         VALUES (?, 'Banque test', 'CH9300762011623852957')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .expect("compte bancaire")
    .last_insert_id() as i64;
    let user_id: i64 = sqlx::query_scalar("SELECT id FROM users ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("utilisateur");
    let import_id = sqlx::query(
        "INSERT INTO bank_imports \
         (company_id, bank_account_id, filename, file_hash, source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'test.xml', REPEAT('a', 64), 'camt053', ?, ?, ?)",
    )
    .bind(company_id)
    .bind(bank_account)
    .bind(on)
    .bind(on)
    .bind(user_id)
    .execute(pool)
    .await
    .expect("import")
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO bank_transactions \
         (company_id, import_id, bank_account_id, booking_date, amount, currency, details, matched_entry_id) \
         VALUES (?, ?, ?, ?, 40.00, 'CHF', 'test', ?)",
    )
    .bind(company_id)
    .bind(import_id)
    .bind(bank_account)
    .bind(on)
    .bind(entry_id)
    .execute(pool)
    .await
    .expect("transaction rapprochée")
    .last_insert_id() as i64
}

async fn count(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .expect(sql)
}

/// ⛔ **Le geste nominal** : contre-passation datée du règlement (Story 63-1 ;
/// datée du jour avant la v0.21.0), ligne retirée,
/// facture remise « à régler », deux lignes d'audit — et l'écriture d'origine
/// comme sa contre-passation deviennent définitivement intouchables.
#[sqlx::test(migrations = "./test-schema")]
async fn annuler_l_unique_reglement_remet_la_facture_a_regler(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let (caisse, creance) = (seeded.accounts["1000"], seeded.accounts["1100"]);
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (sid, entry_id) = settle_cash(&pool, &seeded, inv_id, dec!(100.00), ymd(2026, 3, 5)).await;
    let version_avant: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let done = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        sid,
    )
    .await
    .expect("annulation");

    assert_eq!(done.amount_due_after, dec!(100.00), "tout redevient dû");
    let (paid_at, version): (Option<chrono::NaiveDateTime>, i32) =
        sqlx::query_as("SELECT paid_at, version FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_none(), "résiduel positif ⇒ paid_at retombe");
    assert_eq!(version, version_avant + 1, "une annulation change l'état");
    assert_eq!(
        count(
            &pool,
            &format!("SELECT COUNT(*) FROM invoice_settlements WHERE id = {sid}")
        )
        .await,
        0,
        "la ligne est RETIRÉE, non marquée"
    );
    let reverses: Option<i64> =
        sqlx::query_scalar("SELECT reverses_entry_id FROM journal_entries WHERE id = ?")
            .bind(done.reversal_journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(reverses, Some(entry_id), "une vraie contre-passation, liée");
    assert_eq!(
        solde(&pool, caisse).await,
        Decimal::ZERO,
        "la caisse est rendue"
    );
    assert_eq!(
        solde(&pool, creance).await,
        dec!(100.00),
        "la créance renaît"
    );

    let origine = journal_entries::reversal_blocker(
        &mut pool.acquire().await.unwrap(),
        seeded.company_id,
        entry_id,
    )
    .await
    .unwrap();
    assert_eq!(origine.map(|h| h.0), Some(ReversalBlocker::AlreadyReversed));
    let inverse = journal_entries::reversal_blocker(
        &mut pool.acquire().await.unwrap(),
        seeded.company_id,
        done.reversal_journal_entry_id,
    )
    .await
    .unwrap();
    assert_eq!(inverse.map(|h| h.0), Some(ReversalBlocker::IsAReversal));

    assert_eq!(
        count(
            &pool,
            &format!(
                "SELECT COUNT(*) FROM audit_log WHERE action = 'invoice.settlement_cancelled' \
                 AND entity_id = {inv_id}"
            )
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            &format!(
                "SELECT COUNT(*) FROM audit_log WHERE action = 'journal_entry.reversed' \
                 AND entity_id = {entry_id}"
            )
        )
        .await,
        1,
        "le socle écrit AUSSI sa ligne : deux lignes, c'est voulu"
    );
}

/// ⛔ **Un règlement parmi deux** : la facture reste partiellement réglée.
/// `paid_at` ne retombe que si le résiduel redevient positif — ici il l'est,
/// mais l'autre règlement, lui, reste.
#[sqlx::test(migrations = "./test-schema")]
async fn annuler_un_reglement_parmi_deux(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (s1, _) = settle_cash(&pool, &seeded, inv_id, dec!(60.00), ymd(2026, 3, 5)).await;
    let (s2, _) = settle_cash(&pool, &seeded, inv_id, dec!(40.00), ymd(2026, 3, 6)).await;

    let done = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        s2,
    )
    .await
    .expect("annulation");

    assert_eq!(done.amount_due_after, dec!(40.00));
    let paid_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_none());
    let restants = invoice_settlements::list_for_invoice(&pool, seeded.company_id, inv_id)
        .await
        .unwrap();
    assert_eq!(restants.len(), 1);
    assert_eq!(restants[0].id, s1, "l'AUTRE règlement reste");
}

/// Branche **défensive** : un résiduel resté ≤ 0 laisse `paid_at` intact.
///
/// ⚠️ **État FORGÉ, et dit tel** : l'application ne le produit pas — le
/// trop-perçu est refusé par l'encaissement et par le rapprochement. On insère
/// en SQL un second règlement qui couvre à lui seul la facture, pour que
/// l'annulation du premier laisse un résiduel nul.
#[sqlx::test(migrations = "./test-schema")]
async fn residuel_reste_nul_laisse_paid_at(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (s1, _) = settle_cash(&pool, &seeded, inv_id, dec!(100.00), ymd(2026, 3, 5)).await;
    let forged_entry = journal_entries::create(
        &pool,
        seeded.fiscal_year_id,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: ymd(2026, 3, 6),
            journal: Journal::OD,
            description: "forgé".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: seeded.accounts["1000"],
                    debit: dec!(100.00),
                    credit: Decimal::ZERO,
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: seeded.accounts["1100"],
                    debit: Decimal::ZERO,
                    credit: dec!(100.00),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_account_id) \
         VALUES (?, ?, ?, 100.00, ?, 'internal_account', ?)",
    )
    .bind(seeded.company_id)
    .bind(inv_id)
    .bind(forged_entry.entry.id)
    .bind(ymd(2026, 3, 6))
    .bind(seeded.accounts["1000"])
    .execute(&pool)
    .await
    .unwrap();

    let done = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        s1,
    )
    .await
    .expect("annulation");
    assert_eq!(done.amount_due_after, Decimal::ZERO);
    let paid_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(paid_at.is_some(), "résiduel nul ⇒ paid_at intact");
}

/// La seconde annulation du même règlement ne trouve plus rien.
#[sqlx::test(migrations = "./test-schema")]
async fn double_annulation_rend_not_found(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (sid, _) = settle_cash(&pool, &seeded, inv_id, dec!(100.00), ymd(2026, 3, 5)).await;
    let args = (
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        sid,
    );
    invoice_settlements_write::cancel_settlement(&pool, args.0, args.1, args.2, args.3)
        .await
        .expect("première");
    let err = invoice_settlements_write::cancel_settlement(&pool, args.0, args.1, args.2, args.3)
        .await
        .expect_err("seconde");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
}

/// ⛔ **Le socle — exemption ÉTROITE.** L'autorité d'un règlement ne lève pas
/// le motif d'un AUTRE règlement.
#[sqlx::test(migrations = "./test-schema")]
async fn socle_l_autorite_ne_leve_que_son_reglement(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (s1, e1) = settle_cash(&pool, &seeded, inv_id, dec!(60.00), ymd(2026, 3, 5)).await;
    let (s2, _) = settle_cash(&pool, &seeded, inv_id, dec!(40.00), ymd(2026, 3, 6)).await;
    assert_ne!(s1, s2);

    let mut tx = pool.begin().await.unwrap();
    let err = journal_entries::reverse_owned_in_tx(
        &mut tx,
        seeded.company_id,
        e1,
        Acteur::utilisateur(seeded.admin_user_id),
        ReversalAuthority::ClientSettlement { settlement_id: s2 },
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("l'autorité de s2 ne couvre pas l'écriture de s1");
    assert!(
        matches!(
            err,
            DbError::EntryNotReversable {
                blocker: ReversalBlocker::OwnedBySettlement,
                ..
            }
        ),
        "got {err:?}"
    );
}

/// ⛔ **Le socle — la précédence se POURSUIT après le motif levé.** Appel
/// DIRECT de la variante sur une écriture de règlement rapprochée : le motif du
/// règlement est levé, celui du rapprochement reste. *Sans cela, un paiement
/// que la banque dit rapproché serait contre-passé en silence.*
#[sqlx::test(migrations = "./test-schema")]
async fn socle_la_precedence_se_poursuit_apres_le_motif_leve(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (sid, entry_id) = settle_cash(&pool, &seeded, inv_id, dec!(40.00), ymd(2026, 3, 5)).await;
    let bt = match_to_bank(&pool, seeded.company_id, entry_id, ymd(2026, 3, 5)).await;

    let mut tx = pool.begin().await.unwrap();
    let err = journal_entries::reverse_owned_in_tx(
        &mut tx,
        seeded.company_id,
        entry_id,
        Acteur::utilisateur(seeded.admin_user_id),
        ReversalAuthority::ClientSettlement { settlement_id: sid },
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("un règlement rapproché ne se contre-passe pas");
    match err {
        DbError::EntryNotReversable {
            blocker: ReversalBlocker::MatchedBankTransaction,
            document_id,
            ..
        } => assert_eq!(document_id, Some(bt)),
        other => panic!("attendu MATCHED_BANK_TRANSACTION, reçu {other:?}"),
    }
}

/// ⛔ **Composition et rollback** — le cas réel de la 25-3-b, qui appelle
/// `cancel_settlement_in_tx` dans sa propre transaction
/// (`reconciliation_cancel::cancel_in_tx`).
///
/// La lecture **positive** dans la transaction prouve que le geste a bien
/// écrit ; l'abandon prouve qu'il n'a rien commité. *Un test de rollback aux
/// assertions toutes négatives serait satisfait par « jamais écrit ».*
#[sqlx::test(migrations = "./test-schema")]
async fn le_geste_se_compose_et_s_annule_avec_sa_transaction(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (sid, entry_id) = settle_cash(&pool, &seeded, inv_id, dec!(100.00), ymd(2026, 3, 5)).await;
    let entries_avant = count(&pool, "SELECT COUNT(*) FROM journal_entries").await;

    {
        let mut tx = pool.begin().await.unwrap();
        invoice_settlements_write::cancel_settlement_in_tx(
            &mut tx,
            seeded.company_id,
            inv_id,
            sid,
            Acteur::utilisateur(seeded.admin_user_id),
            CancellationDating::Today(crate::jour::aujourd_hui_test()),
        )
        .await
        .expect("annulation dans la transaction");
        let inside: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
                .bind(entry_id)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(inside, 1, "DANS la transaction, la contre-passation existe");
        let row: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM invoice_settlements WHERE id = ?")
            .bind(sid)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(row, 0, "DANS la transaction, la ligne a disparu");
        // Drop sans commit : l'étape suivante de l'appelant a échoué.
    }

    assert_eq!(
        count(&pool, "SELECT COUNT(*) FROM journal_entries").await,
        entries_avant,
        "aucune écriture inverse n'a survécu"
    );
    assert_eq!(
        count(
            &pool,
            &format!("SELECT COUNT(*) FROM invoice_settlements WHERE id = {sid}")
        )
        .await,
        1,
        "la ligne est revenue"
    );
}

/// ⛔ **Étanchéité multi-tenant** : une autre société ne peut ni voir ni
/// annuler le règlement — et rien n'est écrit, table par table.
#[sqlx::test(migrations = "./test-schema")]
async fn une_autre_societe_ne_peut_pas_annuler(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (sid, _) = settle_cash(&pool, &seeded, inv_id, dec!(100.00), ymd(2026, 3, 5)).await;
    let other = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let tables = [
        "journal_entries",
        "journal_entry_lines",
        "invoice_settlements",
        "invoices",
        "audit_log",
    ];
    let mut avant = Vec::new();
    for t in tables {
        avant.push(count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await);
    }
    let invoices_version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    let err = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        other,
        inv_id,
        sid,
    )
    .await
    .expect_err("autre société");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
    let mut conn = pool.acquire().await.unwrap();
    let err = invoice_settlements_write::settlement_cancel_blocker(
        &mut conn,
        other,
        sid,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("autre société — lecture");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");

    for (t, n) in tables.iter().zip(avant) {
        assert_eq!(
            count(&pool, &format!("SELECT COUNT(*) FROM {t}")).await,
            n,
            "rien d'écrit dans {t}"
        );
    }
    let v: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(v, invoices_version, "la facture n'a pas bougé");
}

// ---------------------------------------------------------------------------
// La précédence : chaque rang seul, et chaque paire — lecture ET écriture.
// ---------------------------------------------------------------------------

/// Les six rangs de [`SettlementCancelBlocker`], dans l'ordre — dont le 2 bis,
/// le lettrage de pièce figé par la période (Story 15-1a2-0, AC2 c).
const RANGS: [SettlementCancelBlocker; 6] = [
    SettlementCancelBlocker::InvoiceCredited,
    SettlementCancelBlocker::FiscalYearClosed,
    SettlementCancelBlocker::DocumentLetteringInClosedPeriods,
    SettlementCancelBlocker::MatchedBankTransaction,
    SettlementCancelBlocker::AccountArchived,
    SettlementCancelBlocker::NoOpenFiscalYearToday,
];

/// Story 53-6a (#1674, AC-13) — les six rangs **sous la datation
/// `OriginDate`** (le dé-rapprochement) : `PeriodLocked` prend la place du
/// rang 5, qui y est inatteignable (l'exercice de l'écriture, ouvert, couvre sa
/// date) et sort des cas.
const RANGS_ORIGINE: [SettlementCancelBlocker; 6] = [
    SettlementCancelBlocker::InvoiceCredited,
    SettlementCancelBlocker::FiscalYearClosed,
    SettlementCancelBlocker::DocumentLetteringInClosedPeriods,
    SettlementCancelBlocker::MatchedBankTransaction,
    SettlementCancelBlocker::AccountArchived,
    SettlementCancelBlocker::PeriodLocked,
];

/// Monte un règlement qui porte exactement les motifs de `motifs`, par les
/// chemins réels (sauf le rapprochement, cf. [`match_to_bank`]).
///
/// Calendrier : l'exercice seedé est **raccourci** à `D = aujourd'hui − 60 j`
/// (montage SQL : la fixture le fait courir jusqu'en 2030). Le règlement est
/// daté `D − 10`. Un second exercice `[D + 1, 2030-12-31]` est créé par le vrai
/// chemin, **sauf** pour le rang 5 — c'est ce qui laisse le jour sans exercice
/// ouvert (le cas de janvier). ⚠️ Le montage « régler aujourd'hui puis clore »
/// produirait le rang **2**, pas le 5.
///
/// Ordre des gestes : régler, (2 bis) solder et figer, créditer, rapprocher,
/// archiver, clore — la clôture en dernier, pour que les gestes précédents
/// trouvent leur exercice ouvert.
///
/// **Rang 2 bis** (Story 15-1a2-0 ; choix écrit au Dev Agent Record) : la
/// facture est **soldée** par un second règlement du reste (60.00, même date
/// `D − 10`) — le groupe doit être à somme nulle ; le règlement examiné reste
/// le premier. Le groupe `document` est posé en SQL brut sur les trois lignes
/// de créance (vente, deux règlements), puis le verrou par `lock_books` à
/// `D − 10`, la date la plus récente du groupe (D4).
async fn monter(pool: &MySqlPool, motifs: &[SettlementCancelBlocker]) -> (SeededCompany, i64, i64) {
    kesh_db::test_fixtures::truncate_all(pool)
        .await
        .expect("truncate");
    let seeded = seed_accounting_company(pool).await.expect("seed");
    // Story 35-5a0 (D4) — le jour du montage, celui de l'horloge de test, que
    // reçoit aussi le verrou ci-dessous.
    let today = crate::jour::aujourd_hui_test();
    let d = today - chrono::Duration::days(60);
    sqlx::query("UPDATE fiscal_years SET end_date = ? WHERE id = ?")
        .bind(d)
        .bind(seeded.fiscal_year_id)
        .execute(pool)
        .await
        .expect("raccourcir l'exercice");
    if !motifs.contains(&SettlementCancelBlocker::NoOpenFiscalYearToday) {
        fiscal_years::create(
            pool,
            Acteur::utilisateur(seeded.admin_user_id),
            kesh_db::entities::NewFiscalYear {
                company_id: seeded.company_id,
                name: "Courant".into(),
                start_date: d + chrono::Duration::days(1),
                end_date: ymd(2030, 12, 31),
            },
        )
        .await
        .expect("exercice courant");
    }

    let inv_id =
        validated_invoice(pool, &seeded, dec!(100.00), d - chrono::Duration::days(20)).await;
    let (sid, entry_id) = settle_cash(
        pool,
        &seeded,
        inv_id,
        dec!(40.00),
        d - chrono::Duration::days(10),
    )
    .await;

    if motifs.contains(&SettlementCancelBlocker::DocumentLetteringInClosedPeriods) {
        let (_, reste) = settle_cash(
            pool,
            &seeded,
            inv_id,
            dec!(60.00),
            d - chrono::Duration::days(10),
        )
        .await;
        let vente: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(pool)
            .await
            .unwrap();
        poser_groupe_document(pool, seeded.accounts["1100"], &[vente, entry_id, reste]).await;
        companies::lock_books(
            pool,
            Acteur::utilisateur(seeded.admin_user_id),
            seeded.company_id,
            d - chrono::Duration::days(10),
            today,
        )
        .await
        .expect("verrou de période");
    }

    if motifs.contains(&SettlementCancelBlocker::InvoiceCredited) {
        // ⚠️ **État HÉRITÉ, plus atteignable par l'application** depuis la
        // Story 25-4-a (#456) : un avoir est désormais refusé sur une facture
        // réglée, même en partie. Des **données antérieures à la 0.12.1** peuvent
        // encore le porter — la 0.12.0 publiée acceptait cet avoir —, restaurées
        // ou mises à jour sur place : c'est ce qui justifie de garder le motif
        // `InvoiceCredited` et ce montage.
        //
        // Gabarit « détacher, créditer, rattacher » : les deux écritures
        // (règlement, avoir) viennent des VRAIS chemins ; seul le rattachement
        // de la ligne de règlement passe en SQL, le temps de l'avoir. La
        // facture auxiliaire est datée dans l'exercice seedé, que le cas
        // « aucun exercice ouvert » garde valide.
        let parking =
            validated_invoice(pool, &seeded, dec!(10.00), d - chrono::Duration::days(20)).await;
        sqlx::query("UPDATE invoice_settlements SET invoice_id = ? WHERE id = ?")
            .bind(parking)
            .bind(sid)
            .execute(pool)
            .await
            .expect("détacher le règlement");
        credit_notes::create_credit_note(
            pool,
            kesh_db::entities::NewCreditNote {
                company_id: seeded.company_id,
                invoice_id: inv_id,
                date: d - chrono::Duration::days(5),
            },
            Acteur::utilisateur(seeded.admin_user_id),
        )
        .await
        .expect("avoir sur la facture détachée de son règlement");
        sqlx::query("UPDATE invoice_settlements SET invoice_id = ? WHERE id = ?")
            .bind(inv_id)
            .bind(sid)
            .execute(pool)
            .await
            .expect("rattacher le règlement");
    }
    if motifs.contains(&SettlementCancelBlocker::PeriodLocked)
        && !motifs.contains(&SettlementCancelBlocker::DocumentLetteringInClosedPeriods)
    {
        // Story 53-6a (AC-13) — le rang seul : le règlement PARTIEL de base
        // (aucun groupe `document`), la borne posée sur sa date (`D − 10`),
        // APRÈS l'avoir (la facture auxiliaire est datée `D − 20`). La paire
        // 2 bis × `PeriodLocked` est l'état que le montage du 2 bis produit déjà
        // (même borne), ci-dessus.
        companies::lock_books(
            pool,
            Acteur::utilisateur(seeded.admin_user_id),
            seeded.company_id,
            d - chrono::Duration::days(10),
            today,
        )
        .await
        .expect("verrou de période");
    }
    if motifs.contains(&SettlementCancelBlocker::MatchedBankTransaction) {
        match_to_bank(
            pool,
            seeded.company_id,
            entry_id,
            d - chrono::Duration::days(10),
        )
        .await;
    }
    if motifs.contains(&SettlementCancelBlocker::AccountArchived) {
        let caisse = seeded.accounts["1000"];
        let version: i32 = sqlx::query_scalar("SELECT version FROM accounts WHERE id = ?")
            .bind(caisse)
            .fetch_one(pool)
            .await
            .unwrap();
        accounts::archive(
            pool,
            caisse,
            version,
            Acteur::utilisateur(seeded.admin_user_id),
        )
        .await
        .expect("archivage de la caisse");
    }
    if motifs.contains(&SettlementCancelBlocker::FiscalYearClosed) {
        fiscal_years::close(
            pool,
            Acteur::utilisateur(seeded.admin_user_id),
            seeded.company_id,
            seeded.fiscal_year_id,
        )
        .await
        .expect("clôture");
    }
    (seeded, inv_id, sid)
}

/// L'erreur que l'ÉCRITURE doit rendre pour un motif donné, sous la datation
/// `Today` (`origine = false`) ou `OriginDate` (`origine = true`, Story 53-6a).
fn ecriture_attendue(motif: SettlementCancelBlocker, err: &DbError, origine: bool) -> bool {
    match motif {
        // Story 53-6a — sous `OriginDate`, le socle refuse l'écriture datée de
        // l'origine sous la borne ; sous `Today`, jamais produit (la queue ne
        // l'évalue pas) — comme les motifs d'autres gestes.
        SettlementCancelBlocker::PeriodLocked => {
            origine && matches!(err, DbError::PeriodLocked { .. })
        }
        // Story 85-5 (revue de code P3, M1) — le socle refuse la contre-passation
        // codée datée d'une période de TVA déposée (étape 1-tva).
        SettlementCancelBlocker::VatPeriodFiled => {
            matches!(err, DbError::VatPeriodFiled { .. })
        }
        SettlementCancelBlocker::NoOpenFiscalYearToday if origine => false,
        SettlementCancelBlocker::InvoiceCredited
        | SettlementCancelBlocker::WriteOffExists
        | SettlementCancelBlocker::SupplierInvoiceNotPaid
        | SettlementCancelBlocker::FiscalYearClosed
        | SettlementCancelBlocker::DocumentLetteringInClosedPeriods => {
            matches!(err, DbError::SettlementNotCancellable { blocker } if *blocker == motif)
        }
        SettlementCancelBlocker::MatchedBankTransaction => matches!(
            err,
            DbError::EntryNotReversable {
                blocker: ReversalBlocker::MatchedBankTransaction,
                ..
            }
        ),
        SettlementCancelBlocker::AccountArchived => {
            matches!(err, DbError::ReversalAccountsArchived(_))
        }
        SettlementCancelBlocker::NoOpenFiscalYearToday => {
            matches!(err, DbError::FiscalYearInvalid)
        }
        // Tête du dé-rapprochement (25-3-b) et motifs de l'annulation d'une
        // facture fournisseur (25-3-c) : jamais produits par l'annulation
        // d'un règlement.
        SettlementCancelBlocker::BankTransactionNotReconciled
        | SettlementCancelBlocker::SupplierInvoiceDraft
        | SettlementCancelBlocker::SupplierInvoiceCancelled
        | SettlementCancelBlocker::SupplierInvoiceInPaymentBatch
        // Story 87-2b (AC-9) — motif de l'annulation d'une facture fournisseur.
        | SettlementCancelBlocker::SupplierInvoicePaidWithVatTransfer
        // Story 87-3a (AC-11) — motif de l'annulation d'une facture fournisseur.
        | SettlementCancelBlocker::VatTransitionPostedForPiece => false,
    }
}

/// ⛔ **Chaque rang seul, puis chaque paire : la lecture annonce le rang le
/// plus fort, et l'écriture refuse pour CE MÊME motif.** C'est ce qui prouve
/// que la lecture suit l'écriture — en particulier la paire 4-5, où le socle
/// contrôle les comptes archivés avant l'exercice du jour.
///
/// Story 63-1 (AC-11) : la queue sous `Today` reste testée (D7, #1759), mais le
/// geste de la fiche ne la reçoit plus — la branche `Today` clique par la forme
/// `_in_tx` sous `Today`, comme la branche `OriginDate` ; le geste public est
/// joué par [`s631_la_precedence_du_geste_de_la_fiche`].
#[sqlx::test(migrations = "./test-schema")]
async fn la_precedence_de_l_annulation_lecture_et_ecriture(pool: MySqlPool) {
    precedence(&pool, &RANGS, false, false).await;
}

/// Story 63-1 (#1752, AC-11, D2) — **le geste de la fiche**
/// (`invoice_settlements_write::cancel_settlement`, sans date) refuse comme la
/// lecture sous `OriginDate` annonce : une seule fonction pour lire et pour
/// écrire, à la datation du geste. `PeriodLocked` est refusé par le socle
/// (`DbError::PeriodLocked`). Tue M1 et M4 au niveau du dépôt.
#[sqlx::test(migrations = "./test-schema")]
async fn s631_la_precedence_du_geste_de_la_fiche(pool: MySqlPool) {
    precedence(&pool, &RANGS_ORIGINE, true, true).await;
}

/// Story 53-6a (#1674, AC-13) — **la même précédence sous `OriginDate`** : la
/// lecture (`settlement_cancel_blocker`) et l'écriture
/// (`cancel_settlement_in_tx`) reçoivent la datation du dé-rapprochement ;
/// `PeriodLocked` est placé après `AccountArchived` (ordre réel du socle : les
/// comptes archivés, étape 3, avant la création datée, étape 4). Tue M6 et M11
/// au niveau de la queue.
#[sqlx::test(migrations = "./test-schema")]
async fn s536a_la_precedence_sous_la_date_de_l_origine(pool: MySqlPool) {
    precedence(&pool, &RANGS_ORIGINE, true, false).await;
}

/// Chaque rang de `rangs` seul, puis chaque paire, lus et écrits sous la
/// datation `Today` ou `OriginDate` (`origine`) ; le clic par la forme `_in_tx`
/// sous cette datation, ou — `public`, sous `OriginDate` seulement — par le geste
/// de la fiche (Story 63-1).
async fn precedence(
    pool: &MySqlPool,
    rangs: &[SettlementCancelBlocker; 6],
    origine: bool,
    public: bool,
) {
    assert!(
        origine || !public,
        "le geste de la fiche est daté de l'origine"
    );
    let pool = pool.clone();
    let mut cas: Vec<Vec<SettlementCancelBlocker>> = rangs.iter().map(|r| vec![*r]).collect();
    for (i, fort) in rangs.iter().enumerate() {
        for faible in &rangs[i + 1..] {
            // ⛔ Paire EXCLUE, et nommée : `InvoiceCredited` × 2 bis n'existe
            // dans aucune donnée. Une facture créditée ET réglée a `Σ ≠ 0` sur
            // sa créance : aucun chemin n'y pose de groupe `document`
            // (C-15-1a2-7). La monter forcerait un groupe déséquilibré.
            if *fort == SettlementCancelBlocker::InvoiceCredited
                && *faible == SettlementCancelBlocker::DocumentLetteringInClosedPeriods
            {
                continue;
            }
            cas.push(vec![*fort, *faible]);
        }
    }
    assert_eq!(
        cas.len(),
        20,
        "six seuls, quatorze paires (la quinzième exclue)"
    );

    for motifs in cas {
        let (seeded, inv_id, sid) = monter(&pool, &motifs).await;
        let attendu = motifs[0]; // ⚠️ `RANGS` est ordonné : le premier est le plus fort.
        let dating = if origine {
            CancellationDating::OriginDate
        } else {
            CancellationDating::Today(crate::jour::aujourd_hui_test())
        };

        let mut conn = pool.acquire().await.unwrap();
        let lu = invoice_settlements_write::settlement_cancel_blocker(
            &mut conn,
            seeded.company_id,
            sid,
            dating,
        )
        .await
        .expect("lecture");
        drop(conn);
        assert_eq!(
            lu.as_ref().map(|h| h.0),
            Some(attendu),
            "lecture, motifs {motifs:?}"
        );
        if attendu == SettlementCancelBlocker::AccountArchived {
            assert_eq!(
                lu.as_ref().and_then(|h| h.2.as_deref()),
                Some("1000"),
                "le NUMÉRO du compte accompagne le motif"
            );
        }

        if attendu == SettlementCancelBlocker::PeriodLocked {
            assert_eq!(
                lu.as_ref().and_then(|h| h.2.clone()),
                Some((crate::jour::aujourd_hui_test() - chrono::Duration::days(70)).to_string()),
                "la BORNE accompagne le motif"
            );
        }

        // La forme `_in_tx` sous la datation reçue, transaction annulée ; ou le
        // geste de la fiche (R7), daté de l'origine depuis la Story 63-1.
        let err = if !public {
            let mut tx = pool.begin().await.unwrap();
            let err = invoice_settlements_write::cancel_settlement_in_tx(
                &mut tx,
                seeded.company_id,
                inv_id,
                sid,
                Acteur::utilisateur(seeded.admin_user_id),
                dating,
            )
            .await
            .expect_err("l'annulation doit être refusée");
            tx.rollback().await.unwrap();
            err
        } else {
            invoice_settlements_write::cancel_settlement(
                &pool,
                Acteur::utilisateur(seeded.admin_user_id),
                seeded.company_id,
                inv_id,
                sid,
            )
            .await
            .expect_err("l'annulation doit être refusée")
        };
        assert!(
            ecriture_attendue(attendu, &err, origine),
            "écriture, motifs {motifs:?} : attendu {attendu:?}, reçu {err:?}"
        );
        assert_eq!(
            count(
                &pool,
                &format!("SELECT COUNT(*) FROM invoice_settlements WHERE id = {sid}")
            )
            .await,
            1,
            "refusée ⇒ rien de retiré, motifs {motifs:?}"
        );
    }
}

/// La queue commune, **à son propre niveau** — sur un `entry_id`, sans rien
/// savoir de la pièce : c'est ce que la 25-3-a-2 réutilisera telle quelle.
#[sqlx::test(migrations = "./test-schema")]
async fn la_queue_commune_se_lit_sur_l_ecriture(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let (_, entry_id) = settle_cash(&pool, &seeded, inv_id, dec!(40.00), ymd(2026, 3, 5)).await;
    let mut conn = pool.acquire().await.unwrap();

    assert_eq!(
        settlement_entry_cancel_blocker(
            &mut conn,
            seeded.company_id,
            entry_id,
            None,
            CancellationDating::Today(crate::jour::aujourd_hui_test())
        )
        .await
        .unwrap(),
        None,
        "rien n'empêche : la queue ne voit PAS le motif de propriété"
    );
    let bt = match_to_bank(&pool, seeded.company_id, entry_id, ymd(2026, 3, 5)).await;
    assert_eq!(
        settlement_entry_cancel_blocker(
            &mut conn,
            seeded.company_id,
            entry_id,
            None,
            CancellationDating::Today(crate::jour::aujourd_hui_test())
        )
        .await
        .unwrap(),
        Some((
            SettlementCancelBlocker::MatchedBankTransaction,
            Some(bt),
            None
        )),
        "l'identifiant de la transaction accompagne le motif"
    );
    let err = settlement_entry_cancel_blocker(
        &mut conn,
        seeded.company_id + 999,
        entry_id,
        None,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect_err("autre société");
    assert!(matches!(err, DbError::NotFound), "got {err:?}");
}

/// ⛔ **Une clôture concurrente ne passe pas entre la lecture du rang 2 et la
/// contre-passation** (passe 1 de revue de code ; synchronisation rendue
/// déterministe en passe 2).
///
/// ⚠️ **Pourquoi un ENTRELACEMENT, et non un état final.** Le socle verrouille
/// lui aussi l'exercice de l'écriture d'origine — mais à l'étape 4, APRÈS la
/// lecture du rang 2. Un test qui ne regarde que la fin verrait donc un verrou
/// dans les deux cas et ne prouverait rien (vérifié : une première rédaction
/// passait sous la mutation qui retire le verrou). Ici :
/// 1. une clôture est EN COURS, non validée — elle tient la ligne d'exercice ;
/// 2. l'annulation démarre pendant ce temps ;
/// 3. la clôture est validée.
///
/// **Avec** le verrou de l'étape 2-bis, l'annulation attend la clôture, puis lit
/// l'exercice CLOS et refuse. **Sans** lui, elle lit l'exercice encore ouvert
/// (la clôture n'est pas validée), passe le rang 2, attend au verrou du socle…
/// puis contre-passe un règlement d'exercice désormais clos.
///
/// Le règlement est dans un exercice **autre** que celui du jour. ⚠️ Story 63-1 :
/// la contre-passation est datée du règlement — le socle verrouille alors
/// l'exercice **du règlement** (non plus celui du jour), et, sans l'étape 2-bis,
/// refuserait l'exercice clos par sa propre erreur (`DbError::FiscalYearClosed`,
/// hors de la famille du geste). Le test attend le refus du **geste**
/// (`SettlementNotCancellable`), que seul le verrou de l'étape 2-bis produit :
/// sa preuve tient.
#[sqlx::test(migrations = "./test-schema")]
async fn une_cloture_concurrente_attend_l_annulation(pool: MySqlPool) {
    let (seeded, inv_id, sid) = monter(&pool, &[]).await;

    // (1) La clôture en cours, non validée.
    let mut closing = pool.begin().await.unwrap();
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(seeded.fiscal_year_id)
        .execute(&mut *closing)
        .await
        .unwrap();

    // (2) L'annulation démarre pendant ce temps.
    let p = pool.clone();
    let (company_id, user_id) = (seeded.company_id, seeded.admin_user_id);
    let annulation = tokio::spawn(async move {
        invoice_settlements_write::cancel_settlement(
            &p,
            Acteur::utilisateur(user_id),
            company_id,
            inv_id,
            sid,
        )
        .await
    });
    // ⛔ **Synchronisation déterministe, pas un délai** (passe 2 de revue de
    // code) : on ne valide la clôture qu'une fois l'annulation VUE en attente
    // d'un verrou `FOR UPDATE` sur `fiscal_years` — dans la liste des processus,
    // filtrée sur la base éphémère de CE test (les tests voisins tournent en
    // parallèle sous le même utilisateur). Avec le verrou de l'étape 2-bis,
    // l'annulation y attend AVANT de juger ; sans lui, elle juge d'abord, puis
    // attend au verrou du socle — dans les deux cas elle attend, et c'est ce qui
    // rend l'issue indépendante du minutage.
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["fiscal_years", "FOR UPDATE"],
        || annulation.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "l'annulation a fini sans attendre de verrou : {:?}",
            annulation.await
        );
    }

    // (3) La clôture est validée.
    closing.commit().await.unwrap();

    let result = annulation.await.expect("tâche d'annulation");
    assert!(
        matches!(
            result,
            Err(DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::FiscalYearClosed
            })
        ),
        "l'annulation devait attendre la clôture puis refuser l'exercice clos — reçu {result:?}"
    );
    assert_eq!(
        count(
            &pool,
            &format!("SELECT COUNT(*) FROM invoice_settlements WHERE id = {sid}")
        )
        .await,
        1,
        "rien n'a été annulé"
    );
}

// ---------------------------------------------------------------------------
// Story 15-6b (#474) — un règlement ne vise pas le compte qu'il solde
// ---------------------------------------------------------------------------
mod contrepartie_distincte_de_la_creance {
    use super::*;
    use kesh_db::errors::{ClaimSide, SettlementAccountRole};

    /// Un compte bancaire lié au compte du grand livre `ledger_id`.
    async fn bank_account_linked_to(
        pool: &MySqlPool,
        seeded: &SeededCompany,
        ledger_id: i64,
    ) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
             VALUES (?, 'UBS', 'CH4431999123000889012', TRUE, ?) RETURNING id",
        )
        .bind(seeded.company_id)
        .bind(ledger_id)
        .fetch_one(pool)
        .await
        .expect("compte bancaire")
    }

    /// Le compte de banque 1020, absent du seed (`test_fixtures.rs`).
    async fn bank_ledger_1020(pool: &MySqlPool, seeded: &SeededCompany) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
        )
        .bind(seeded.company_id)
        .fetch_one(pool)
        .await
        .expect("compte banque")
    }

    async fn settle(
        pool: &MySqlPool,
        seeded: &SeededCompany,
        inv_id: i64,
        choice: SettlementChoice,
        amount: Decimal,
    ) -> Result<invoice_settlements_write::SettlementOutcome, DbError> {
        settle_at_current_version(
            pool,
            seeded.admin_user_id,
            seeded.company_id,
            inv_id,
            choice,
            amount,
            ymd(2026, 3, 5),
        )
        .await
    }

    async fn scalar(pool: &MySqlPool, sql: &str, id: i64) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(pool)
            .await
            .expect("lecture")
    }

    /// Rien n'est écrit : ni écriture, ni ligne de règlement, ni `paid_at`, ni
    /// `version`, ni audit.
    async fn assert_nothing_written(
        pool: &MySqlPool,
        inv_id: i64,
        (entries_before, version_before): (i64, i32),
    ) {
        let (paid_at, version): (Option<chrono::NaiveDateTime>, i32) =
            sqlx::query_as("SELECT paid_at, version FROM invoices WHERE id = ?")
                .bind(inv_id)
                .fetch_one(pool)
                .await
                .unwrap();
        assert!(paid_at.is_none(), "paid_at inchangé");
        assert_eq!(version, version_before, "version inchangée");
        assert_eq!(
            scalar(
                pool,
                "SELECT COUNT(*) FROM invoice_settlements WHERE invoice_id = ?",
                inv_id
            )
            .await,
            0,
            "aucune ligne de règlement"
        );
        let entries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(entries, entries_before, "aucune écriture neuve");
        assert_eq!(
            scalar(
                pool,
                "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'invoice' \
                 AND action IN ('invoice.paid', 'invoice.partially_settled') AND entity_id = ?",
                inv_id
            )
            .await,
            0,
            "aucun audit"
        );
    }

    /// L'état avant le geste : nombre d'écritures, `version` de la facture.
    async fn before(pool: &MySqlPool, inv_id: i64) -> (i64, i32) {
        let entries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(pool)
            .await
            .unwrap();
        let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
            .bind(inv_id)
            .fetch_one(pool)
            .await
            .unwrap();
        (entries, version)
    }

    fn assert_counterparty_refusal(err: &DbError, receivable: i64) {
        match err {
            DbError::SettlementCounterpartyIsClaimAccount {
                account_id,
                account_number,
                claim: ClaimSide::Receivable,
                role: SettlementAccountRole::Counterparty,
                batch: None,
            } => {
                assert_eq!(*account_id, receivable);
                assert_eq!(account_number.as_deref(), Some("1100"));
            }
            other => panic!("refus de contrepartie attendu, obtenu {other:?}"),
        }
    }

    /// Test 1 — **compte interne = créance** : `D 1100 / C 1100` refusé.
    #[sqlx::test(migrations = "./test-schema")]
    async fn an_internal_account_that_is_the_receivable_is_refused(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let creance = seeded.accounts["1100"];
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        let n = before(&pool, inv_id).await;

        let err = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::InternalAccount {
                account_id: creance,
            },
            dec!(100.00),
        )
        .await
        .expect_err("la créance comme contrepartie doit être refusée");
        assert_counterparty_refusal(&err, creance);
        assert_nothing_written(&pool, inv_id, n).await;
    }

    /// Test 2 — **virement sur un compte bancaire lié au 1100** : même refus.
    #[sqlx::test(migrations = "./test-schema")]
    async fn a_bank_account_linked_to_the_receivable_is_refused(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let creance = seeded.accounts["1100"];
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        let bank_account_id = bank_account_linked_to(&pool, &seeded, creance).await;
        let n = before(&pool, inv_id).await;

        let err = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::BankTransfer { bank_account_id },
            dec!(100.00),
        )
        .await
        .expect_err("un compte bancaire lié à la créance doit être refusé");
        assert_counterparty_refusal(&err, creance);
        assert_nothing_written(&pool, inv_id, n).await;
    }

    /// Test 3 — non-régression : un règlement ordinaire, par banque 1020 puis
    /// par la caisse, reste accepté.
    #[sqlx::test(migrations = "./test-schema")]
    async fn an_ordinary_settlement_is_still_accepted(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        let ledger = bank_ledger_1020(&pool, &seeded).await;
        let bank_account_id = bank_account_linked_to(&pool, &seeded, ledger).await;

        let out = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::BankTransfer { bank_account_id },
            dec!(30.00),
        )
        .await
        .expect("virement");
        assert_eq!(out.amount_due_after, dec!(70.00));
        let out = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::InternalAccount {
                account_id: seeded.accounts["1000"],
            },
            dec!(70.00),
        )
        .await
        .expect("espèces");
        assert!(out.fully_settled);
        assert_eq!(solde(&pool, seeded.accounts["1100"]).await, Decimal::ZERO);
    }

    /// Test 4 — **montant excessif sur 1100** : le refus est celui de la
    /// contrepartie, pas le trop-perçu (la contrepartie précède).
    #[sqlx::test(migrations = "./test-schema")]
    async fn the_counterparty_refusal_comes_before_the_overpayment(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let creance = seeded.accounts["1100"];
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        let n = before(&pool, inv_id).await;

        let err = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::InternalAccount {
                account_id: creance,
            },
            dec!(500.00),
        )
        .await
        .expect_err("refus attendu");
        assert_counterparty_refusal(&err, creance);
        assert_nothing_written(&pool, inv_id, n).await;
    }

    /// Test 9 — **ordre** : la créance archivée comme compte interne rend
    /// l'ancien refus (`INACTIVE_OR_INVALID_ACCOUNTS`), qui prime.
    #[sqlx::test(migrations = "./test-schema")]
    async fn an_archived_receivable_as_internal_account_keeps_the_older_refusal(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let creance = seeded.accounts["1100"];
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
            .bind(creance)
            .execute(&pool)
            .await
            .unwrap();

        let err = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::InternalAccount {
                account_id: creance,
            },
            dec!(100.00),
        )
        .await
        .expect_err("refus attendu");
        assert!(
            matches!(err, DbError::InactiveOrInvalidAccounts),
            "l'ancien refus prime : {err:?}"
        );
    }

    /// Test 11 — **arrondi du règlement = créance** (AC3 bis) : la créance
    /// retypée en charge et désignée compte d'arrondi ; un paiement au centime
    /// d'un reste brut hors centime, par la caisse, écrirait l'écart sur 1100.
    /// Refus `role: Rounding` — le compte interne, valide, a été contrôlé avant.
    #[sqlx::test(migrations = "./test-schema")]
    async fn a_payment_rounding_account_that_is_the_receivable_is_refused(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let creance = seeded.accounts["1100"];
        kesh_db::test_fixtures::designate_rounding_account(&pool, seeded.company_id)
            .await
            .expect("compte d'arrondi");
        let inv_id = validated_invoice(&pool, &seeded, dec!(10.0050), ymd(2026, 3, 1)).await;
        sqlx::query("UPDATE accounts SET account_type = 'Expense', role = NULL WHERE id = ?")
            .bind(creance)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "UPDATE company_invoice_settings SET default_rounding_account_id = ? WHERE company_id = ?",
        )
        .bind(creance)
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
        let n = before(&pool, inv_id).await;

        let err = settle(
            &pool,
            &seeded,
            inv_id,
            SettlementChoice::InternalAccount {
                account_id: seeded.accounts["1000"],
            },
            dec!(10.01),
        )
        .await
        .expect_err("refus attendu");
        assert!(
            matches!(
                err,
                DbError::SettlementCounterpartyIsClaimAccount {
                    claim: ClaimSide::Receivable,
                    role: SettlementAccountRole::Rounding,
                    batch: None,
                    ..
                }
            ),
            "{err:?}"
        );
        assert_nothing_written(&pool, inv_id, n).await;
    }
}

// ===========================================================================
// Story 15-1a2-0 (#518) — le lettrage se fige avec la période (rang 2 bis)
// ===========================================================================

use kesh_db::repositories::reconciliation_cancel;

/// Une facture de 100.00 datée `D − 20`, soldée par un règlement en espèces
/// daté `D − 10` (`D = aujourd'hui − 60 j` : toutes les lignes STRICTEMENT avant
/// aujourd'hui, sans quoi `lock_books` et `unlock_books` refuseraient la
/// borne), et le groupe `document` posé à la main sur ses deux lignes de
/// créance (D4). **Aucun verrou** : chaque test pose le sien, ensuite.
///
/// Rend `(seeded, facture, règlement, écriture de règlement, clé, D − 10)`.
async fn facture_lettree(pool: &MySqlPool) -> (SeededCompany, i64, i64, i64, i64, NaiveDate) {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    // Story 35-5a0 (D4, revue P2) : le jour de l'horloge de test.
    let d = crate::jour::aujourd_hui_test() - chrono::Duration::days(60);
    let inv_id =
        validated_invoice(pool, &seeded, dec!(100.00), d - chrono::Duration::days(20)).await;
    let le_plus_recent = d - chrono::Duration::days(10);
    let (sid, entry_id) = settle_cash(pool, &seeded, inv_id, dec!(100.00), le_plus_recent).await;
    let vente: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(inv_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let cle = poser_groupe_document(pool, seeded.accounts["1100"], &[vente, entry_id]).await;
    (seeded, inv_id, sid, entry_id, cle, le_plus_recent)
}

/// AC2 (a, b) — le rang 2 bis dans la file commune, lu sur l'écriture.
#[sqlx::test(migrations = "./test-schema")]
async fn rank_2_bis_sees_a_frozen_document_group(pool: MySqlPool) {
    let (seeded, _, _, entry_id, _, le_plus_recent) = facture_lettree(&pool).await;
    let company_id = seeded.company_id;
    let lire = |entry_id: i64| {
        let pool = pool.clone();
        async move {
            let mut conn = pool.acquire().await.unwrap();
            settlement_entry_cancel_blocker(
                &mut conn,
                company_id,
                entry_id,
                None,
                CancellationDating::Today(crate::jour::aujourd_hui_test()),
            )
            .await
            .expect("lecture")
            .map(|h| h.0)
        }
    };

    // (b) Une ligne APRÈS la borne (le règlement, `D − 10`) : le groupe n'est
    // pas figé — la borne `D − 11` laisse le règlement ouvert.
    companies::lock_books(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        le_plus_recent - chrono::Duration::days(1),
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou partiel");
    assert_eq!(
        lire(entry_id).await,
        None,
        "une ligne ouverte : pas ce rang"
    );

    // (a) Verrou posé ENSUITE, à la date du règlement : tout le groupe est clos.
    companies::lock_books(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        le_plus_recent,
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou");
    assert_eq!(
        lire(entry_id).await,
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods)
    );

    // L'écriture de VENTE porte aussi une ligne du groupe : même rang.
    let vente: i64 = sqlx::query_scalar(
        "SELECT entry_id FROM journal_entry_lines WHERE lettering_origin = 'document' \
         AND entry_id <> ? LIMIT 1",
    )
    .bind(entry_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        lire(vente).await,
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods)
    );

    // (b) Même montage SANS groupe (marques retirées) : pas ce rang.
    sqlx::query(
        "UPDATE journal_entry_lines SET lettering_key = NULL, lettering_origin = NULL \
         WHERE entry_id IN (SELECT id FROM journal_entries WHERE company_id = ?)",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(lire(entry_id).await, None, "sans groupe : pas ce rang");
}

/// Ce qu'une annulation refusée ne doit pas avoir écrit : écritures, lignes de
/// règlement, audit — comptés avant, recomptés après.
async fn traces(pool: &MySqlPool) -> [i64; 3] {
    [
        count(pool, "SELECT COUNT(*) FROM journal_entries").await,
        count(pool, "SELECT COUNT(*) FROM invoice_settlements").await,
        count(pool, "SELECT COUNT(*) FROM audit_log").await,
    ]
}

/// AC3 (a) — l'annulation d'un règlement dont le lettrage est figé est refusée,
/// sans rien écrire ; la lecture de la vue le dit ; un déverrouillage qui
/// laisse la borne à la date la plus récente ne lève rien, un recul AVANT elle
/// lève le rang.
#[sqlx::test(migrations = "./test-schema")]
async fn settlement_cancel_is_refused_under_a_frozen_lettering(pool: MySqlPool) {
    let (seeded, inv_id, sid, _, cle, le_plus_recent) = facture_lettree(&pool).await;
    companies::lock_books(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        le_plus_recent,
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou");
    let lire = || {
        let pool = pool.clone();
        let company_id = seeded.company_id;
        async move {
            let mut conn = pool.acquire().await.unwrap();
            invoice_settlements_write::settlement_cancel_blocker(
                &mut conn,
                company_id,
                sid,
                CancellationDating::Today(crate::jour::aujourd_hui_test()),
            )
            .await
            .expect("lecture")
            .map(|h| h.0)
        }
    };
    assert_eq!(
        lire().await,
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods),
        "la vue l'annonce"
    );

    let avant = traces(&pool).await;
    let err = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        sid,
    )
    .await
    .expect_err("refusée");
    assert!(
        matches!(
            err,
            DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::DocumentLetteringInClosedPeriods
            }
        ),
        "{err:?}"
    );
    assert_eq!(
        traces(&pool).await,
        avant,
        "rien d'écrit (écriture, ligne, audit)"
    );
    assert_eq!(
        lignes_du_groupe(&pool, cle).await,
        2,
        "les marques sont intactes"
    );

    // Déverrouillage INSUFFISANT : la borne reste à la date la plus récente.
    companies::unlock_books(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        Some(le_plus_recent),
        "recul insuffisant".into(),
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("déverrouillage à la date la plus récente");
    assert_eq!(
        lire().await,
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods),
        "la borne n'est pas AVANT la date la plus récente : le motif demeure"
    );

    // Recul AVANT elle : le rang est levé.
    companies::unlock_books(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        Some(le_plus_recent - chrono::Duration::days(1)),
        "recul suffisant".into(),
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("déverrouillage avant la date la plus récente");
    assert_eq!(lire().await, None, "une ligne repasse en période ouverte");
}

/// AC4 (dépôt) — le dé-rapprochement d'un règlement dont le lettrage est figé
/// est refusé dans SA famille (`ReconciliationNotCancellable`), AVANT que le
/// lien soit défait : `matched_entry_id` est intact.
#[sqlx::test(migrations = "./test-schema")]
async fn unreconcile_refuses_in_its_family_before_unlinking(pool: MySqlPool) {
    let (seeded, _, _, entry_id, cle, le_plus_recent) = facture_lettree(&pool).await;
    let bt = match_to_bank(&pool, seeded.company_id, entry_id, le_plus_recent).await;
    sqlx::query("UPDATE bank_transactions SET status = 'reconciled' WHERE id = ?")
        .bind(bt)
        .execute(&pool)
        .await
        .expect("transaction rapprochée (montage)");
    companies::lock_books(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        le_plus_recent,
        crate::jour::aujourd_hui_test(),
    )
    .await
    .expect("verrou");

    let avant = traces(&pool).await;
    let err = reconciliation_cancel::cancel(
        &pool,
        seeded.company_id,
        bt,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect_err("refusé");
    assert!(
        matches!(
            err,
            DbError::ReconciliationNotCancellable {
                blocker: SettlementCancelBlocker::DocumentLetteringInClosedPeriods
            }
        ),
        "{err:?}"
    );
    let (lien, statut): (Option<i64>, String) =
        sqlx::query_as("SELECT matched_entry_id, status FROM bank_transactions WHERE id = ?")
            .bind(bt)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lien, Some(entry_id), "le lien est intact");
    assert_eq!(statut, "reconciled");
    assert_eq!(traces(&pool).await, avant, "rien d'écrit");
    assert_eq!(
        lignes_du_groupe(&pool, cle).await,
        2,
        "les marques sont intactes"
    );
}

/// AC6 — état hérité « exercice du groupe ouvert, suivi d'un exercice clos »
/// (fabriqué en SQL brut, comme les tests de la 15-12b), SANS verrou de
/// période : la seconde cause seule fige le lettrage.
#[sqlx::test(migrations = "./test-schema")]
async fn later_closed_year_group_is_refused(pool: MySqlPool) {
    let (seeded, inv_id, sid, _, cle, _) = facture_lettree(&pool).await;
    // L'exercice seedé est raccourci à `D`, suivi d'un exercice CLOS — l'état
    // hérité que la clôture dans l'ordre (15-12a) ne produit plus.
    // Story 35-5a0 (D4, revue P2) : le jour de l'horloge de test.
    let d = crate::jour::aujourd_hui_test() - chrono::Duration::days(60);
    sqlx::query("UPDATE fiscal_years SET end_date = ? WHERE id = ?")
        .bind(d)
        .bind(seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .expect("raccourcir l'exercice");
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Postérieur clos', ?, '2030-12-31', 'Closed')",
    )
    .bind(seeded.company_id)
    .bind(d + chrono::Duration::days(1))
    .execute(&pool)
    .await
    .expect("exercice postérieur clos (état hérité)");
    let borne: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(seeded.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(borne, None, "montage : aucun verrou de période");

    let mut conn = pool.acquire().await.unwrap();
    let lu = invoice_settlements_write::settlement_cancel_blocker(
        &mut conn,
        seeded.company_id,
        sid,
        CancellationDating::Today(crate::jour::aujourd_hui_test()),
    )
    .await
    .expect("lecture");
    drop(conn);
    assert_eq!(
        lu.map(|h| h.0),
        Some(SettlementCancelBlocker::DocumentLetteringInClosedPeriods)
    );
    let avant = traces(&pool).await;
    let err = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv_id,
        sid,
    )
    .await
    .expect_err("refusée");
    assert!(
        matches!(
            err,
            DbError::SettlementNotCancellable {
                blocker: SettlementCancelBlocker::DocumentLetteringInClosedPeriods
            }
        ),
        "{err:?}"
    );
    assert_eq!(traces(&pool).await, avant, "rien d'écrit");
    assert_eq!(lignes_du_groupe(&pool, cle).await, 2);
}

// ---------------------------------------------------------------------------
// Story 28-4a (#642) — le compte bancaire clos
// ---------------------------------------------------------------------------
mod compte_bancaire_clos {
    use super::*;

    /// Un compte bancaire **non principal**, lié au compte 1020 (créé ici : le
    /// 1100 du seed est la créance, qu'un règlement ne peut pas viser).
    async fn compte_bancaire(pool: &MySqlPool, seeded: &SeededCompany) -> i64 {
        let ledger: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
             VALUES (?, '1020', 'Banque', 'Asset', 1, 1) RETURNING id",
        )
        .bind(seeded.company_id)
        .fetch_one(pool)
        .await
        .expect("compte 1020");
        sqlx::query_scalar(
            "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
             VALUES (?, 'UBS', 'CH4431999123000889012', FALSE, ?) RETURNING id",
        )
        .bind(seeded.company_id)
        .bind(ledger)
        .fetch_one(pool)
        .await
        .expect("compte bancaire")
    }

    /// T-a30 (AC6, W8) — `settle_invoice` par virement vers un compte **clos**
    /// rend `BankAccountClosed` et n'écrit rien : ni règlement, ni écriture, la
    /// facture inchangée. Tue M8.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_reglement_vers_un_compte_clos_est_refuse(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let bank = compte_bancaire(&pool, &seeded).await;
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        sqlx::query("UPDATE bank_accounts SET closed_on = '2026-03-02' WHERE id = ?")
            .bind(bank)
            .execute(&pool)
            .await
            .unwrap();
        let ecritures = count(&pool, "SELECT COUNT(*) FROM journal_entries").await;

        let err = settle_at_current_version(
            &pool,
            seeded.admin_user_id,
            seeded.company_id,
            inv_id,
            SettlementChoice::BankTransfer {
                bank_account_id: bank,
            },
            dec!(100.00),
            ymd(2026, 3, 5),
        )
        .await
        .expect_err("compte clos");
        assert!(
            matches!(err, DbError::BankAccountClosed { bank_account_id } if bank_account_id == bank),
            "{err:?}"
        );
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM invoice_settlements").await,
            0
        );
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM journal_entries").await,
            ecritures
        );
        let paid: Option<NaiveDate> =
            sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
                .bind(inv_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(paid, None);
    }

    /// Revue P1 (E-2) — l'« Interdit » des annulations : un règlement par virement
    /// vers un compte bancaire **archivé** s'annule (un archivé ne se rouvre pas ;
    /// le refuser rendrait l'annulation définitivement impossible). Tue la
    /// mutation « `ensure_open_unarchived_in_tx` à la place de `ensure_open_in_tx` »
    /// au site W25.
    #[sqlx::test(migrations = "./test-schema")]
    async fn l_annulation_d_un_virement_vers_un_compte_archive_passe(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        let bank = compte_bancaire(&pool, &seeded).await;
        let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
        let out = settle_at_current_version(
            &pool,
            seeded.admin_user_id,
            seeded.company_id,
            inv_id,
            SettlementChoice::BankTransfer {
                bank_account_id: bank,
            },
            dec!(40.00),
            ymd(2026, 3, 5),
        )
        .await
        .expect("règlement par virement");
        let sid: i64 =
            sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
                .bind(out.journal_entry_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        sqlx::query("UPDATE bank_accounts SET archived = TRUE WHERE id = ?")
            .bind(bank)
            .execute(&pool)
            .await
            .unwrap();
        invoice_settlements_write::cancel_settlement(
            &pool,
            Acteur::utilisateur(seeded.admin_user_id),
            seeded.company_id,
            inv_id,
            sid,
        )
        .await
        .expect("l'annulation d'un règlement vers un compte archivé doit passer");
        assert_eq!(
            count(&pool, "SELECT COUNT(*) FROM invoice_settlements").await,
            0
        );
    }

    /// T-a48 (a) (AC7, second volet, W25) — **entrelacement par virement** :
    /// une clôture d'exercice concurrente contre l'annulation d'un règlement par
    /// virement vers un compte bancaire **ouvert** (sans quoi la garde ne passe
    /// pas — le défaut des tests existants, montés en espèces). La garde,
    /// lecture non verrouillante, est posée APRÈS le verrou d'exercice (2-bis) :
    /// la vue naît après l'attente, les motifs voient l'exercice clos et
    /// refusent. Avancée avant (2-bis), elle ferait naître la vue avant
    /// l'attente : les motifs liraient l'exercice ouvert et l'annulation
    /// passerait (tue M37). Règlement dans un exercice autre que celui du jour.
    #[sqlx::test(migrations = "./test-schema")]
    async fn une_cloture_d_exercice_attend_l_annulation_d_un_virement(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");
        // Story 35-5a0 (D4) — le jour du montage, celui de l'horloge de test,
        // que reçoit aussi l'annulation ci-dessous.
        let today = crate::jour::aujourd_hui_test();
        let d = today - chrono::Duration::days(60);
        sqlx::query("UPDATE fiscal_years SET end_date = ? WHERE id = ?")
            .bind(d)
            .bind(seeded.fiscal_year_id)
            .execute(&pool)
            .await
            .expect("raccourcir l'exercice");
        fiscal_years::create(
            &pool,
            Acteur::utilisateur(seeded.admin_user_id),
            kesh_db::entities::NewFiscalYear {
                company_id: seeded.company_id,
                name: "Courant".into(),
                start_date: d + chrono::Duration::days(1),
                end_date: ymd(2030, 12, 31),
            },
        )
        .await
        .expect("exercice courant");
        let bank = compte_bancaire(&pool, &seeded).await;
        let inv_id =
            validated_invoice(&pool, &seeded, dec!(100.00), d - chrono::Duration::days(20)).await;
        let out = settle_at_current_version(
            &pool,
            seeded.admin_user_id,
            seeded.company_id,
            inv_id,
            SettlementChoice::BankTransfer {
                bank_account_id: bank,
            },
            dec!(40.00),
            d - chrono::Duration::days(10),
        )
        .await
        .expect("règlement par virement");
        let sid: i64 =
            sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
                .bind(out.journal_entry_id)
                .fetch_one(&pool)
                .await
                .unwrap();

        let mut closing = pool.begin().await.unwrap();
        sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
            .bind(seeded.fiscal_year_id)
            .execute(&mut *closing)
            .await
            .unwrap();
        let p = pool.clone();
        let (company_id, user_id) = (seeded.company_id, seeded.admin_user_id);
        let annulation = tokio::spawn(async move {
            invoice_settlements_write::cancel_settlement(
                &p,
                Acteur::utilisateur(user_id),
                company_id,
                inv_id,
                sid,
            )
            .await
        });
        let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
            &pool,
            &["fiscal_years", "FOR UPDATE"],
            || annulation.is_finished(),
        )
        .await;
        if !vue {
            panic!(
                "l'annulation a fini sans attendre de verrou : {:?}",
                annulation.await
            );
        }
        closing.commit().await.unwrap();
        let result = annulation.await.expect("tâche d'annulation");
        assert!(
            matches!(
                result,
                Err(DbError::SettlementNotCancellable {
                    blocker: SettlementCancelBlocker::FiscalYearClosed
                })
            ),
            "l'annulation devait attendre la clôture puis refuser l'exercice clos — reçu {result:?}"
        );
        assert_eq!(
            count(
                &pool,
                &format!("SELECT COUNT(*) FROM invoice_settlements WHERE id = {sid}")
            )
            .await,
            1,
            "rien n'a été annulé"
        );
    }
}

// ===========================================================================
// Story 33-6 (#450) — ce que rend le règlement est lu dans sa transaction
// ===========================================================================

/// La ligne relue après le commit : `(version, paid_at)`, et le `SUM` du réglé.
async fn relu(pool: &MySqlPool, inv: i64) -> (i32, Option<chrono::NaiveDateTime>, Decimal) {
    let (version, paid_at): (i32, Option<chrono::NaiveDateTime>) =
        sqlx::query_as("SELECT version, paid_at FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(pool)
            .await
            .unwrap();
    let settled: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) FROM invoice_settlements WHERE invoice_id = ?",
    )
    .bind(inv)
    .fetch_one(pool)
    .await
    .unwrap();
    (version, paid_at, settled)
}

/// AC-1 : la sortie porte la facture d'APRÈS l'incrément de `version`, ses lignes
/// et le réglé d'APRÈS l'insertion, ce que relirait une lecture hors transaction.
#[sqlx::test(migrations = "./test-schema")]
async fn la_sortie_du_reglement_porte_la_facture_relue(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let choice = SettlementChoice::InternalAccount {
        account_id: seeded.accounts["1000"],
    };

    let partiel = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv,
        choice,
        dec!(30.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect("règlement partiel");
    let (version, paid_at, settled) = relu(&pool, inv).await;
    assert_eq!(partiel.invoice.version, version);
    assert_eq!(partiel.invoice.paid_at, paid_at);
    assert_eq!(partiel.amount_settled, settled);
    assert_eq!(partiel.amount_settled, dec!(30.00));
    assert_eq!(partiel.lines.len(), 1);

    // Story 34-5 : la version du second vient de la sortie du premier.
    let total = invoice_settlements_write::settle_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        choice,
        dec!(70.00),
        ymd(2026, 3, 6),
        partiel.invoice.version,
    )
    .await
    .expect("règlement du reste");
    let (version, paid_at, settled) = relu(&pool, inv).await;
    assert_eq!(total.invoice.version, version);
    assert!(total.invoice.paid_at.is_some());
    assert_eq!(total.invoice.paid_at, paid_at);
    assert_eq!(total.amount_settled, settled);
}

/// AC-1 : `cancel_settlement` rend l'état d'après la contre-passation.
#[sqlx::test(migrations = "./test-schema")]
async fn la_sortie_de_l_annulation_porte_la_facture_relue(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let out = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        dec!(100.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect("règlement");
    let settlement_id: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    let done = invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        settlement_id,
    )
    .await
    .expect("annulation");

    let (version, paid_at, settled) = relu(&pool, inv).await;
    assert_eq!(done.invoice.version, version);
    assert_eq!(done.invoice.paid_at, paid_at);
    assert!(done.invoice.paid_at.is_none(), "la facture est rouverte");
    assert_eq!(done.amount_settled, settled);
    assert_eq!(done.amount_settled, Decimal::ZERO);
    assert_eq!(done.amount_due_after, dec!(100.00));
    assert_eq!(done.lines.len(), 1);
}

/// Story 37-3a (AC-5) — un compte de règlement **interne en devise** (par
/// ailleurs actif, imputable, distinct de la créance ; société multi-devises,
/// compte passé en `USD` par SQL) est refusé au règlement d'une facture client,
/// sous son nom (`AccountInForeignCurrency`, compte et devise) : le règlement
/// s'écrit en CHF. Rien n'est écrit — ni règlement, ni écriture, ni audit, et
/// la version de la facture ne bouge pas. Sans l'appel de
/// `refuse_foreign_currency_accounts_in_tx` dans `settle_invoice`, le refus
/// viendrait du contrôle central de l'écriture (`AccountRequiresCurrency`) ;
/// revue de code P1.
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_interne_en_devise_est_refuse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.expect("seed");
    let inv_id = validated_invoice(&pool, &seeded, dec!(100.00), ymd(2026, 3, 1)).await;
    let usd = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1090', 'Compte courant USD', 'Asset')",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET currency = 'USD' WHERE id = ?")
        .bind(usd)
        .execute(&pool)
        .await
        .unwrap();
    let avant = empreinte_reglement(&pool, inv_id).await;

    let err = settle_at_current_version(
        &pool,
        seeded.admin_user_id,
        seeded.company_id,
        inv_id,
        SettlementChoice::InternalAccount { account_id: usd },
        dec!(100.00),
        ymd(2026, 3, 5),
    )
    .await
    .expect_err("un compte en devise doit être refusé");
    match err {
        DbError::AccountInForeignCurrency {
            account_id: Some(id),
            ref currency,
        } => {
            assert_eq!(id, usd);
            assert_eq!(currency, "USD");
        }
        other => panic!("attendu AccountInForeignCurrency, obtenu {other:?}"),
    }
    assert_eq!(
        empreinte_reglement(&pool, inv_id).await,
        avant,
        "rien d'écrit"
    );
}

// ---------------------------------------------------------------------------
// Story 116-1 (#223) — un loyer se règle jusqu'à un mois avant la date de sa facture
// ---------------------------------------------------------------------------

#[path = "support/loyer.rs"]
mod loyer;
use loyer::{en_loyer, en_loyer_exonere_code, en_loyer_imposable, lier_a_un_bail};

/// Pose `paid_at` en SQL direct : seule la contrainte de la base juge.
async fn poser_paid_at(pool: &MySqlPool, inv: i64, le: NaiveDate) -> Result<(), String> {
    sqlx::query("UPDATE invoices SET paid_at = ? WHERE id = ?")
        .bind(le)
        .bind(inv)
        .execute(pool)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn refus_de_la_contrainte(rendu: Result<(), String>) {
    let err = rendu.expect_err("la contrainte devait refuser");
    assert!(err.contains("chk_invoices_paid_at_after_date"), "{err}");
}

/// Règle par la caisse, à la version courante.
async fn regler_le(
    pool: &MySqlPool,
    s: &SeededCompany,
    inv: i64,
    montant: Decimal,
    le: NaiveDate,
) -> Result<invoice_settlements_write::SettlementOutcome, DbError> {
    settle_at_current_version(
        pool,
        s.admin_user_id,
        s.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: s.accounts["1000"],
        },
        montant,
        le,
    )
    .await
}

/// Le refus « daté trop tôt », sans aucun règlement écrit.
async fn exiger_trop_tot(pool: &MySqlPool, s: &SeededCompany, inv: i64, le: NaiveDate) {
    let avant = empreinte_reglement(pool, inv).await;
    let err = regler_le(pool, s, inv, dec!(100.00), le)
        .await
        .expect_err("règlement trop tôt");
    assert!(
        matches!(&err, DbError::InvalidInput(m) if m == "settledOnBeforeInvoiceDate"),
        "le {le} : {err:?}"
    );
    assert_eq!(empreinte_reglement(pool, inv).await, avant);
}

/// AC-1 — la base admet un loyer payé un mois avant sa date, et pas un jour de plus.
#[sqlx::test(migrations = "./test-schema")]
async fn check_admet_un_loyer_un_mois_avant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(&pool, inv).await;
    poser_paid_at(&pool, inv, ymd(2026, 12, 1)).await.unwrap();
    refus_de_la_contrainte(poser_paid_at(&pool, inv, ymd(2026, 11, 30)).await);
}

/// AC-1, M1 — `lease_kind` vide : la contrainte protège toujours la facture
/// ordinaire. Écrite avec `=`, elle vaudrait NULL et laisserait tout passer.
#[sqlx::test(migrations = "./test-schema")]
async fn check_refuse_une_facture_ordinaire_deux_jours_avant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    poser_paid_at(&pool, inv, ymd(2026, 12, 31)).await.unwrap();
    refus_de_la_contrainte(poser_paid_at(&pool, inv, ymd(2026, 12, 30)).await);
}

/// AC-1, D2 — un décompte de charges garde le jour de tolérance.
#[sqlx::test(migrations = "./test-schema")]
async fn check_refuse_un_decompte_deux_jours_avant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    lier_a_un_bail(&pool, inv, "statement").await;
    refus_de_la_contrainte(poser_paid_at(&pool, inv, ymd(2026, 12, 30)).await);
    exiger_trop_tot(&pool, &s, inv, ymd(2026, 12, 30)).await;
}

/// AC-7 — depuis la fiche : un mois passe, un jour de plus non.
#[sqlx::test(migrations = "./test-schema")]
async fn settle_loyer_un_mois_avant_puis_un_jour_de_trop(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 3, 31)).await;
    en_loyer(&pool, inv).await;
    // Le mois est calendaire, ramené au dernier jour du mois court.
    exiger_trop_tot(&pool, &s, inv, ymd(2027, 2, 27)).await;
    regler_le(&pool, &s, inv, dec!(100.00), ymd(2027, 2, 28))
        .await
        .expect("un mois avant");
}

/// D4 — un loyer soumis à la TVA garde un jour, jugé sur le **code** de la ligne
/// (son taux est nul ici) comme sur le taux seul.
#[sqlx::test(migrations = "./test-schema")]
async fn settle_loyer_imposable_garde_un_jour(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let par_code = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer_imposable(&pool, par_code).await;
    exiger_trop_tot(&pool, &s, par_code, ymd(2026, 12, 30)).await;
    regler_le(&pool, &s, par_code, dec!(100.00), ymd(2026, 12, 31))
        .await
        .expect("la veille passe");

    // Une ligne sans code, au taux non nul.
    let par_taux = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 2, 1)).await;
    en_loyer(&pool, par_taux).await;
    sqlx::query("UPDATE invoice_lines SET vat_rate = 8.10 WHERE invoice_id = ?")
        .bind(par_taux)
        .execute(&pool)
        .await
        .unwrap();
    exiger_trop_tot(&pool, &s, par_taux, ymd(2027, 1, 30)).await;

    // Le témoin : un code sans catégorie de taux ne soumet pas le loyer.
    let exonere = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 3, 1)).await;
    en_loyer_exonere_code(&pool, exonere).await;
    regler_le(&pool, &s, exonere, dec!(100.00), ymd(2027, 2, 1))
        .await
        .expect("un loyer exonéré codé s'anticipe");
}

/// AC-7, M6 — une perte ne s'anticipe pas, loyer compris.
#[sqlx::test(migrations = "./test-schema")]
async fn perte_sur_loyer_garde_un_jour(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(&pool, inv).await;
    let version = version_de(&pool, inv).await;
    let err = invoice_settlements_write::write_off_invoice(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        s.company_id,
        inv,
        kesh_db::entities::SettlementWriteOffNature::Discount,
        ymd(2026, 12, 30),
        version,
    )
    .await
    .expect_err("une perte deux jours avant");
    assert!(
        matches!(&err, DbError::InvalidInput(m) if m == "settledOnBeforeInvoiceDate"),
        "{err:?}"
    );
}

/// Coupe l'exercice du montage au 31 décembre 2026 et ouvre 2027 ; rend son id.
async fn deux_exercices(pool: &MySqlPool, s: &SeededCompany) -> i64 {
    sqlx::query("UPDATE fiscal_years SET end_date = '2026-12-31' WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, '2027', '2027-01-01', '2027-12-31', 'Open')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Un loyer du 1er janvier 2027, sa vente dans l'exercice 2027 ; rend la facture et
/// l'exercice.
async fn loyer_de_janvier(pool: &MySqlPool, s: &SeededCompany) -> (i64, i64) {
    let inv = validated_invoice(pool, s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(pool, inv).await;
    let ex_2027 = deux_exercices(pool, s).await;
    sqlx::query(
        "UPDATE journal_entries SET fiscal_year_id = ? \
         WHERE id = (SELECT journal_entry_id FROM invoices WHERE id = ?)",
    )
    .bind(ex_2027)
    .bind(inv)
    .execute(pool)
    .await
    .unwrap();
    (inv, ex_2027)
}

/// D3, M7 — payé le 27 décembre pour janvier : l'écriture porte la date du paiement,
/// dans l'ancien exercice ; la vente reste dans le nouveau. Au 31 décembre le compte
/// débiteurs est créditeur du loyer, et ce poste est ouvert ; au 1er janvier il est
/// soldé.
#[sqlx::test(migrations = "./test-schema")]
async fn loyer_anticipe_a_cheval_sur_deux_exercices(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let (inv, ex_2027) = loyer_de_janvier(&pool, &s).await;
    regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 27))
        .await
        .expect("loyer de janvier payé en décembre");
    let ecritures: Vec<(NaiveDate, i64)> = sqlx::query_as(
        "SELECT entry_date, fiscal_year_id FROM journal_entries ORDER BY entry_date",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        ecritures,
        vec![
            (ymd(2026, 12, 27), s.fiscal_year_id),
            (ymd(2027, 1, 1), ex_2027),
        ],
        "ni date déplacée, ni écriture transitoire"
    );
    assert!(relu(&pool, inv).await.1.is_some(), "la facture est soldée");
    // Règlement et vente sont lettrés ensemble, par-dessus la clôture.
    let cles: Vec<Option<i64>> = sqlx::query_scalar(
        "SELECT lettering_key FROM journal_entry_lines WHERE account_id = ? ORDER BY id",
    )
    .bind(s.accounts["1100"])
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(cles.len(), 2);
    assert!(cles[0].is_some() && cles[0] == cles[1], "{cles:?}");

    let mut conn = pool.acquire().await.unwrap();
    for (au, solde, ouverts) in [
        (ymd(2026, 12, 31), dec!(-100.00), 1),
        (ymd(2027, 1, 1), Decimal::ZERO, 0),
    ] {
        let vue = kesh_db::repositories::letterings::open_items(
            &mut conn,
            s.company_id,
            s.accounts["1100"],
            au,
            50,
            0,
        )
        .await
        .unwrap();
        assert_eq!(
            (vue.balance, vue.open_total, vue.total),
            (solde, solde, ouverts),
            "au {au}"
        );
    }
    // Le produit n'est que dans le nouvel exercice : le résultat des deux est juste.
    let produits: Vec<(i64, Decimal)> = sqlx::query_as(
        "SELECT e.fiscal_year_id, SUM(l.credit - l.debit) FROM journal_entry_lines l \
         JOIN journal_entries e ON e.id = l.entry_id \
         WHERE l.account_id = ? GROUP BY e.fiscal_year_id",
    )
    .bind(s.accounts["3000"])
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(produits, vec![(ex_2027, dec!(100.0000))]);
}

/// L'exercice du **paiement** doit être ouvert.
#[sqlx::test(migrations = "./test-schema")]
async fn loyer_anticipe_exercice_clos_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let (inv, _) = loyer_de_janvier(&pool, &s).await;
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let avant = empreinte_reglement(&pool, inv).await;
    let err = regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 27))
        .await
        .expect_err("exercice clos");
    assert!(matches!(err, DbError::FiscalYearInvalid), "{err:?}");
    assert_eq!(empreinte_reglement(&pool, inv).await, avant);
}

/// Le verrou de période se juge à la date du paiement.
#[sqlx::test(migrations = "./test-schema")]
async fn loyer_anticipe_periode_verrouillee_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(&pool, inv).await;
    sqlx::query("UPDATE companies SET books_locked_through = '2026-12-27' WHERE id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 27))
        .await
        .expect_err("période verrouillée");
    assert!(matches!(err, DbError::PeriodLocked { .. }), "{err:?}");
    regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 28))
        .await
        .expect("le lendemain du verrou");
}

/// Un compte gelé se juge à la date du paiement.
#[sqlx::test(migrations = "./test-schema")]
async fn loyer_anticipe_compte_gele_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(&pool, inv).await;
    sqlx::query("UPDATE accounts SET frozen_full_through = '2026-12-27' WHERE id = ?")
        .bind(s.accounts["1000"])
        .execute(&pool)
        .await
        .unwrap();
    let err = regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 27))
        .await
        .expect_err("compte gelé");
    assert!(matches!(err, DbError::AccountFrozen { .. }), "{err:?}");
}

/// Un règlement partiel anticipé laisse la facture ouverte ; le solde la ferme.
#[sqlx::test(migrations = "./test-schema")]
async fn partiel_anticipe_puis_solde_pose_paid_at(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(&pool, inv).await;
    regler_le(&pool, &s, inv, dec!(40.00), ymd(2026, 12, 5))
        .await
        .expect("partiel");
    assert!(relu(&pool, inv).await.1.is_none());
    regler_le(&pool, &s, inv, dec!(60.00), ymd(2026, 12, 27))
        .await
        .expect("solde");
    assert_eq!(
        relu(&pool, inv).await.1.map(|t| t.date()),
        Some(ymd(2026, 12, 27))
    );
}

/// L'annulation rend la facture à régler et contre-passe l'écriture ; le loyer se
/// règle de nouveau d'avance.
#[sqlx::test(migrations = "./test-schema")]
async fn annuler_un_reglement_anticipe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let inv = validated_invoice(&pool, &s, dec!(100.00), ymd(2027, 1, 1)).await;
    en_loyer(&pool, inv).await;
    regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 27))
        .await
        .expect("règlement");
    let sid = invoice_settlements::list_for_invoice(&pool, s.company_id, inv)
        .await
        .unwrap()[0]
        .id;
    invoice_settlements_write::cancel_settlement(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        s.company_id,
        inv,
        sid,
    )
    .await
    .expect("annulation");
    assert!(relu(&pool, inv).await.1.is_none());
    assert_eq!(solde(&pool, s.accounts["1000"]).await, Decimal::ZERO);
    assert_eq!(solde(&pool, s.accounts["1100"]).await, dec!(100.00));
    regler_le(&pool, &s, inv, dec!(100.00), ymd(2026, 12, 28))
        .await
        .expect("de nouveau d'avance");
}
