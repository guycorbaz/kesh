//! Tests d'intégration — rapport « Rendement par projet » (Story 19-6b).
//!
//! Vérifie coût investi (Expense + Asset d'immobilisation, numéros 14 à 18, #1981), revenus,
//! résultat net, rendement %, rollup, mode cumulé, scope vide.

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_report::period::ReportPeriod;
use kesh_report::project_report::{ProjectPeriodMode, generate_project_return, resolve_scope};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn fy_mode(fiscal_year_id: i64) -> ProjectPeriodMode {
    ProjectPeriodMode::FiscalYear {
        period: ReportPeriod {
            fiscal_year_id,
            start_date: ymd(2026, 1, 1),
            end_date: ymd(2026, 12, 31),
        },
    }
}

async fn mk_project(pool: &MySqlPool, company_id: i64, code: &str, parent: Option<i64>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO projects (company_id, parent_id, code, name, archived) \
         VALUES (?, ?, ?, ?, FALSE) RETURNING id",
    )
    .bind(company_id)
    .bind(parent)
    .bind(code)
    .bind(format!("Projet {code}"))
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn mk_account(pool: &MySqlPool, company_id: i64, number: &str, ty: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active) \
         VALUES (?, ?, ?, ?, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(number)
    .bind(format!("Compte {number}"))
    .bind(ty)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Poste une écriture équilibrée 2 lignes, chaque ligne taguée `project`.
#[allow(clippy::too_many_arguments)]
async fn post(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    fy: i64,
    date: NaiveDate,
    debit_acc: i64,
    credit_acc: i64,
    amount: Decimal,
    project: i64,
) {
    post_tagged(
        pool,
        seeded,
        fy,
        date,
        debit_acc,
        credit_acc,
        amount,
        Some(project),
        Some(project),
    )
    .await;
}

/// Poste une écriture équilibrée 2 lignes ; le tag de chaque ligne se choisit.
#[allow(clippy::too_many_arguments)]
async fn post_tagged(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    fy: i64,
    date: NaiveDate,
    debit_acc: i64,
    credit_acc: i64,
    amount: Decimal,
    debit_project: Option<i64>,
    credit_project: Option<i64>,
) {
    journal_entries::create(
        pool,
        fy,
        Acteur::utilisateur(seeded.admin_user_id),
        NewJournalEntry {
            company_id: seeded.company_id,
            entry_date: date,
            journal: Journal::OD,
            description: "mvt".into(),
            project_id: None,
            lines: vec![
                NewJournalEntryLine {
                    account_id: debit_acc,
                    debit: amount,
                    credit: Decimal::ZERO,
                    project_id: debit_project,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: credit_acc,
                    debit: Decimal::ZERO,
                    credit: amount,
                    project_id: credit_project,
                    foreign: None,
                    vat: None,
                },
            ],
        },
    )
    .await
    .unwrap();
}

/// (a) — coût investi = Expense + Asset immobilisé (1500), EXCLUT la trésorerie
/// 1020 et la créance 1100 (#1981) ; résultat net = revenus − charges ; rendement % correct.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_excludes_treasury_and_computes_rendement(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "INVEST", None).await;
    let charge = seeded.accounts["4000"]; // Expense
    let immo = mk_account(&pool, seeded.company_id, "1500", "Asset").await; // actif immobilisé
    let creance = seeded.accounts["1100"]; // Asset 11xx — actif circulant, exclu (#1981)
    let tresorerie = mk_account(&pool, seeded.company_id, "1020", "Asset").await; // 10xx exclu
    let revenue = seeded.accounts["3000"]; // Revenue
    let capital = seeded.accounts["2000"]; // Liability (contrepartie neutre)

    // Charge 100 (D 4000 / C 2000).
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 3, 1),
        charge,
        capital,
        dec!(100.00),
        proj,
    )
    .await;
    // Immobilisation 300 (D 1500 / C 2000) → compte dans coût investi.
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 3, 2),
        immo,
        capital,
        dec!(300.00),
        proj,
    )
    .await;
    // Créance 1100 : 50 (D 1100 / C 2000) → actif circulant, hors de 14 à 18 → EXCLUE du coût.
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 3, 3),
        creance,
        capital,
        dec!(50.00),
        proj,
    )
    .await;
    // Trésorerie 1020 999 (D 1020 / C 2000) → 10xx → EXCLU du coût.
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 3, 4),
        tresorerie,
        capital,
        dec!(999.00),
        proj,
    )
    .await;
    // Revenu 200 (D 2000 / C 3000).
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 4, 1),
        capital,
        revenue,
        dec!(200.00),
        proj,
    )
    .await;

    let scope = resolve_scope(&pool, seeded.company_id, proj).await.unwrap();
    let report = generate_project_return(
        &pool,
        seeded.company_id,
        &scope,
        &fy_mode(seeded.fiscal_year_id),
    )
    .await
    .unwrap();

    // Coût investi = charges 100 + immo 300 = 400 (1100 et 1020 exclus).
    assert_eq!(
        report.totals.cout_investi,
        dec!(400.00),
        "1100 (créance) et 1020 (trésorerie) doivent être exclus du coût investi"
    );
    assert_eq!(report.totals.revenus, dec!(200.00));
    // Résultat net = revenus 200 − charges 100 = 100.
    assert_eq!(report.totals.resultat_net, dec!(100.00));
    // Rendement % = 200 / 400 * 100 = 50.00.
    assert_eq!(report.totals.rendement_pct, Some(dec!(50.00)));
}

/// (b) — rendement null si coût investi = 0 (que des revenus).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_rendement_null_when_no_cost(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "REVONLY", None).await;
    let revenue = seeded.accounts["3000"];
    let capital = seeded.accounts["2000"];
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 4, 1),
        capital,
        revenue,
        dec!(500.00),
        proj,
    )
    .await;

    let scope = resolve_scope(&pool, seeded.company_id, proj).await.unwrap();
    let report = generate_project_return(
        &pool,
        seeded.company_id,
        &scope,
        &fy_mode(seeded.fiscal_year_id),
    )
    .await
    .unwrap();
    assert_eq!(report.totals.cout_investi, Decimal::ZERO);
    assert_eq!(report.totals.revenus, dec!(500.00));
    assert_eq!(
        report.totals.rendement_pct, None,
        "coût investi 0 → rendement null"
    );
}

/// (c) — rollup racine + sous-projet.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_rollup_root_and_child(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let root = mk_project(&pool, seeded.company_id, "ROOT", None).await;
    let child = mk_project(&pool, seeded.company_id, "ROOT-A", Some(root)).await;
    let charge = seeded.accounts["4000"];
    let capital = seeded.accounts["2000"];
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 3, 1),
        charge,
        capital,
        dec!(100.00),
        root,
    )
    .await;
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 3, 2),
        charge,
        capital,
        dec!(60.00),
        child,
    )
    .await;

    let scope = resolve_scope(&pool, seeded.company_id, root).await.unwrap();
    let report = generate_project_return(
        &pool,
        seeded.company_id,
        &scope,
        &fy_mode(seeded.fiscal_year_id),
    )
    .await
    .unwrap();
    assert_eq!(report.sections.len(), 2);
    assert_eq!(report.totals.cout_investi, dec!(160.00), "rollup 100 + 60");
}

/// (d) — mode cumulé traverse 2 exercices.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_cumulative_crosses_fy(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "CUM", None).await;
    let charge = seeded.accounts["4000"];
    let capital = seeded.accounts["2000"];
    let fy2027: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, created_at, updated_at) \
         VALUES (?, 'FY 2027', '2027-01-01', '2027-12-31', 'Open', NOW(3), NOW(3)) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    post(
        &pool,
        &seeded,
        seeded.fiscal_year_id,
        ymd(2026, 6, 1),
        charge,
        capital,
        dec!(100.00),
        proj,
    )
    .await;
    post(
        &pool,
        &seeded,
        fy2027,
        ymd(2027, 6, 1),
        charge,
        capital,
        dec!(40.00),
        proj,
    )
    .await;

    let scope = resolve_scope(&pool, seeded.company_id, proj).await.unwrap();
    let cum = ProjectPeriodMode::Cumulative {
        start: None,
        end: ymd(2027, 12, 31),
    };
    let report = generate_project_return(&pool, seeded.company_id, &scope, &cum)
        .await
        .unwrap();
    assert_eq!(report.totals.cout_investi, dec!(140.00), "cumulé 100 + 40");
}

/// (e) — scope vide → totaux 0, rendement null, pas d'erreur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_empty_scope(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "VIDE", None).await;
    let scope = resolve_scope(&pool, seeded.company_id, proj).await.unwrap();
    let report = generate_project_return(
        &pool,
        seeded.company_id,
        &scope,
        &fy_mode(seeded.fiscal_year_id),
    )
    .await
    .unwrap();
    assert!(report.sections.is_empty());
    assert_eq!(report.totals.cout_investi, Decimal::ZERO);
    assert_eq!(report.totals.rendement_pct, None);
}

/// Coût investi du total d'un rapport « rendement » sur l'exercice 2026 du seed.
async fn cout_total(pool: &MySqlPool, seeded: &SeededCompany, proj: i64) -> Decimal {
    let scope = resolve_scope(pool, seeded.company_id, proj).await.unwrap();
    generate_project_return(
        pool,
        seeded.company_id,
        &scope,
        &fy_mode(seeded.fiscal_year_id),
    )
    .await
    .unwrap()
    .totals
    .cout_investi
}

/// Poste, le 2026-05-01, un débit `debit_acc` / crédit `credit_acc` taguant les deux lignes.
async fn poster(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    proj: i64,
    debit_acc: i64,
    credit_acc: i64,
    amount: Decimal,
) {
    post(
        pool,
        seeded,
        seeded.fiscal_year_id,
        ymd(2026, 5, 1),
        debit_acc,
        credit_acc,
        amount,
        proj,
    )
    .await;
}

/// AC1 — une créance (facture client non payée) n'entre pas dans le coût investi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_excludes_receivable(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "CREANCE", None).await;
    poster(
        &pool,
        &seeded,
        proj,
        seeded.accounts["4000"],
        seeded.accounts["2000"],
        dec!(100.00),
    )
    .await;
    poster(
        &pool,
        &seeded,
        proj,
        seeded.accounts["1100"],
        seeded.accounts["3000"],
        dec!(1080.00),
    )
    .await;
    assert_eq!(cout_total(&pool, &seeded, proj).await, dec!(100.00));
}

/// AC1 bis — le règlement d'une facture d'un exercice antérieur (D 1020 / C 1100, deux
/// lignes taguées) ne réduit pas le coût investi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_settlement_does_not_reduce_cost(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "REGLEMENT", None).await;
    let tresorerie = mk_account(&pool, seeded.company_id, "1020", "Asset").await;
    poster(
        &pool,
        &seeded,
        proj,
        seeded.accounts["4000"],
        seeded.accounts["2000"],
        dec!(5000.00),
    )
    .await;
    poster(
        &pool,
        &seeded,
        proj,
        tresorerie,
        seeded.accounts["1100"],
        dec!(1080.00),
    )
    .await;
    assert_eq!(cout_total(&pool, &seeded, proj).await, dec!(5000.00));
}

/// AC2 — la TVA récupérable (1171) n'entre pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_excludes_recoverable_vat(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "TVA", None).await;
    let tva = mk_account(&pool, seeded.company_id, "1171", "Asset").await;
    poster(
        &pool,
        &seeded,
        proj,
        seeded.accounts["4000"],
        seeded.accounts["2000"],
        dec!(5000.00),
    )
    .await;
    poster(
        &pool,
        &seeded,
        proj,
        tva,
        seeded.accounts["2000"],
        dec!(385.00),
    )
    .await;
    assert_eq!(cout_total(&pool, &seeded, proj).await, dec!(5000.00));
}

/// AC3 — les autres actifs circulants (1109, 1170, 1200, 1300) n'entrent pas ; montants distincts.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_excludes_other_current_assets(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "CIRCULANT", None).await;
    poster(
        &pool,
        &seeded,
        proj,
        seeded.accounts["4000"],
        seeded.accounts["2000"],
        dec!(7.00),
    )
    .await;
    for (number, amount) in [
        ("1109", dec!(11.00)),
        ("1170", dec!(23.00)),
        ("1200", dec!(47.00)),
        ("1300", dec!(95.00)),
    ] {
        let acc = mk_account(&pool, seeded.company_id, number, "Asset").await;
        poster(&pool, &seeded, proj, acc, seeded.accounts["2000"], amount).await;
    }
    assert_eq!(cout_total(&pool, &seeded, proj).await, dec!(7.00));
}

/// AC4 — les immobilisations (numéros 14 à 18) entrent, aux bornes ; le reste n'entre pas.
/// Un montant distinct par compte, pour qu'aucun ne masque un autre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_counts_fixed_assets_at_boundaries(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let proj = mk_project(&pool, seeded.company_id, "IMMO", None).await;
    let counted = [
        ("1400", dec!(1.00)),
        ("1500", dec!(2.00)),
        ("1600", dec!(4.00)),
        ("1450", dec!(8.00)),
        ("1850", dec!(16.00)),
        ("1800.1", dec!(32.00)),
    ];
    let not_counted = [
        ("1399", "Asset", dec!(64.00)),
        ("1300", "Asset", dec!(128.00)),
        ("1900", "Asset", dec!(256.00)),
        ("1999", "Asset", dec!(512.00)),
        ("1", "Asset", dec!(1024.00)),
        ("10", "Asset", dec!(2048.00)),
        ("A1", "Asset", dec!(4096.00)),
        ("1460", "Liability", dec!(8192.00)), // dette numérotée 14 à 18 : jamais comptée
    ];
    let mut expected = Decimal::ZERO;
    for (number, amount) in counted {
        let acc = mk_account(&pool, seeded.company_id, number, "Asset").await;
        poster(&pool, &seeded, proj, acc, seeded.accounts["2000"], amount).await;
        expected += amount;
    }
    for (number, ty, amount) in not_counted {
        let acc = mk_account(&pool, seeded.company_id, number, ty).await;
        poster(&pool, &seeded, proj, acc, seeded.accounts["2000"], amount).await;
    }
    assert_eq!(cout_total(&pool, &seeded, proj).await, expected);
}

/// AC6 — amortissement (D 6800 / C 1509) : neutre si les deux lignes sont taguées,
/// +800 si seule la charge l'est, −800 si seul l'amortissement cumulé l'est.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_depreciation_tag_combinations(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let machine = mk_account(&pool, seeded.company_id, "1500", "Asset").await;
    let dotation = mk_account(&pool, seeded.company_id, "6800", "Expense").await;
    let amort = mk_account(&pool, seeded.company_id, "1509", "Asset").await;
    let fy = seeded.fiscal_year_id;

    let deux = mk_project(&pool, seeded.company_id, "AMORT-2", None).await;
    let charge = mk_project(&pool, seeded.company_id, "AMORT-C", None).await;
    let cumule = mk_project(&pool, seeded.company_id, "AMORT-A", None).await;
    for p in [deux, charge, cumule] {
        poster(
            &pool,
            &seeded,
            p,
            machine,
            seeded.accounts["2000"],
            dec!(20000.00),
        )
        .await;
    }
    post_tagged(
        &pool,
        &seeded,
        fy,
        ymd(2026, 12, 31),
        dotation,
        amort,
        dec!(800.00),
        Some(deux),
        Some(deux),
    )
    .await;
    post_tagged(
        &pool,
        &seeded,
        fy,
        ymd(2026, 12, 31),
        dotation,
        amort,
        dec!(800.00),
        Some(charge),
        None,
    )
    .await;
    post_tagged(
        &pool,
        &seeded,
        fy,
        ymd(2026, 12, 31),
        dotation,
        amort,
        dec!(800.00),
        None,
        Some(cumule),
    )
    .await;

    assert_eq!(cout_total(&pool, &seeded, deux).await, dec!(20000.00));
    assert_eq!(cout_total(&pool, &seeded, charge).await, dec!(20800.00));
    assert_eq!(cout_total(&pool, &seeded, cumule).await, dec!(19200.00));
}

/// AC9 — une section dont le seul mouvement est une créance est omise ; le total est
/// la somme des sections ; le rendement du total se calcule sur les totaux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn return_omits_section_with_only_receivable(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let root = mk_project(&pool, seeded.company_id, "RACINE", None).await;
    let seule_creance = mk_project(&pool, seeded.company_id, "RACINE-C", Some(root)).await;
    let avec_charge = mk_project(&pool, seeded.company_id, "RACINE-D", Some(root)).await;
    poster(
        &pool,
        &seeded,
        seule_creance,
        seeded.accounts["1100"],
        seeded.accounts["2000"],
        dec!(900.00),
    )
    .await;
    poster(
        &pool,
        &seeded,
        avec_charge,
        seeded.accounts["4000"],
        seeded.accounts["2000"],
        dec!(100.00),
    )
    .await;
    poster(
        &pool,
        &seeded,
        avec_charge,
        seeded.accounts["2000"],
        seeded.accounts["3000"],
        dec!(50.00),
    )
    .await;

    let scope = resolve_scope(&pool, seeded.company_id, root).await.unwrap();
    let report = generate_project_return(
        &pool,
        seeded.company_id,
        &scope,
        &fy_mode(seeded.fiscal_year_id),
    )
    .await
    .unwrap();
    assert_eq!(
        report.sections.len(),
        1,
        "la section à la seule créance est omise"
    );
    assert_eq!(report.sections[0].project.id, avec_charge);
    let somme: Decimal = report.sections.iter().map(|s| s.cout_investi).sum();
    assert_eq!(report.totals.cout_investi, somme);
    assert_eq!(report.totals.cout_investi, dec!(100.00));
    assert_eq!(report.totals.rendement_pct, Some(dec!(50.00)));
}
