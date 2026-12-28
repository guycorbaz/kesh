//! Story 86-3 (AC-10) — la lecture des parts des activités
//! (`vat_activities::lire_parts`), côté dépôt, sur le squash : lignes de deux
//! sociétés (l'autre n'entre pas), code hors base (n'entre pas), exportation au
//! chiffre 220 (au total, non ventilée), transfert au chiffre 225 (au total),
//! prestation exclue au chiffre 230 (n'entre pas), ligne d'avant la fenêtre
//! (n'entre pas), contre-passation (s'annule), `close` posé d'après
//! `derniere_annee_close`, activités listées par numéro. Lignes posées par SQL
//! direct. Fixtures fictives.

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_db::repositories::vat_activities;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

async fn activite(pool: &MySqlPool, company_id: i64, numero: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) VALUES (?, ?, 'Libellé') \
         RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Un code de vente (`kind`) : d'activité, ou au chiffre donné.
async fn code(
    pool: &MySqlPool,
    company_id: i64,
    nom: &str,
    kind: &str,
    chiffre: Option<i16>,
    activite: Option<i64>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, ?, 'Libellé', ?, ?, ?, TRUE, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .bind(kind)
    .bind(chiffre)
    .bind(activite.map(|_| "normal"))
    .bind(activite)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne `base` codée `x` de `(débit, crédit)` au jour `date`, pour la société
/// `company_id` (écriture neuve).
async fn base(
    pool: &MySqlPool,
    s: &SeededCompany,
    company_id: i64,
    x: i64,
    date: NaiveDate,
    (debit, credit): (Decimal, Decimal),
) {
    let numero: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(entry_number), 0) + 1 FROM journal_entries WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, 'OD', 'Écriture fictive') RETURNING id",
    )
    .bind(company_id)
    .bind(s.fiscal_year_id)
    .bind(numero)
    .bind(date)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) VALUES (?, ?, 1, ?, ?, ?, 'base', 1)",
    )
    .bind(e)
    .bind(s.accounts["3000"])
    .bind(debit)
    .bind(credit)
    .bind(x)
    .execute(pool)
    .await
    .unwrap();
}

async fn annee(pool: &MySqlPool, company_id: i64, year: i32, method: &str) {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, ?, ?, 'half_yearly', 'agreed')",
    )
    .bind(company_id)
    .bind(year)
    .bind(method)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn lire_parts_lit_la_base_de_la_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    for y in 2023..=2025 {
        annee(&pool, cid, y, "net_tax_rate").await;
    }
    // Deux activités, la seconde inactive (listée : elle porte une ligne).
    let b = activite(&pool, cid, "22222").await;
    let a = activite(&pool, cid, "11111").await;
    sqlx::query("UPDATE vat_activities SET active = FALSE WHERE id = ?")
        .bind(b)
        .execute(&pool)
        .await
        .unwrap();
    let xa = code(&pool, cid, "ACTA", "sale", None, Some(a)).await;
    let xb = code(&pool, cid, "ACTB", "sale", None, Some(b)).await;
    let hors = code(&pool, cid, "HC", "outside", None, None).await;
    let exo = code(&pool, cid, "EXO", "sale", Some(220), None).await;
    let proc = code(&pool, cid, "PROC", "sale", Some(225), None).await;
    let excl = code(&pool, cid, "EXCL", "sale", Some(230), None).await;
    let y = |m| d(2025, m, 1);
    base(&pool, &s, cid, xa, y(1), (dec!(0), dec!(80))).await;
    base(&pool, &s, cid, xb, y(2), (dec!(0), dec!(20))).await;
    base(&pool, &s, cid, hors, y(3), (dec!(0), dec!(500))).await;
    base(&pool, &s, cid, exo, y(4), (dec!(0), dec!(10))).await;
    base(&pool, &s, cid, proc, y(5), (dec!(0), dec!(5))).await;
    base(&pool, &s, cid, excl, y(6), (dec!(0), dec!(999))).await;
    // Contre-passation : une vente et son annulation.
    base(&pool, &s, cid, xa, y(7), (dec!(0), dec!(40))).await;
    base(&pool, &s, cid, xa, y(8), (dec!(40), dec!(0))).await;
    // Avant la fenêtre (Y − N − 1 = 2021) : n'entre pas.
    base(&pool, &s, cid, xa, d(2021, 6, 1), (dec!(0), dec!(1000))).await;
    // Une autre société : n'entre pas.
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let aa = activite(&pool, autre, "11111").await;
    let xaa = code(&pool, autre, "ACTA", "sale", None, Some(aa)).await;
    base(&pool, &s, autre, xaa, y(9), (dec!(0), dec!(777))).await;
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate) \
         VALUES (?, ?, 2025, 'net_tax_rate', 6.20, TRUE)",
    )
    .bind(cid)
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();

    let mut conn = pool.acquire().await.unwrap();
    let lues = vat_activities::lire_parts(&mut conn, cid, 2025, 2025)
        .await
        .unwrap();
    assert_eq!(lues.methode, Some(VatMethod::NetTaxRate));
    let p = &lues.parts;
    assert_eq!(
        p.annees_du_tableau
            .iter()
            .map(|t| (t.annee, t.close))
            .collect::<Vec<_>>(),
        vec![(2023, true), (2024, true), (2025, true)]
    );
    let t = &p.annees_du_tableau[2];
    assert_eq!(
        (
            t.chiffre_activites,
            t.chiffre_exonere,
            t.chiffre_exonere_non_ventile,
            t.chiffre_procedure_declaration,
            t.total
        ),
        (dec!(100), dec!(10), dec!(10), dec!(5), dec!(115))
    );
    // Par numéro : 11111 (a), puis 22222 (b, inactive).
    assert_eq!(
        p.parts.iter().map(|x| x.activity_id).collect::<Vec<_>>(),
        vec![a, b]
    );
    assert_eq!(p.parts[0].par_annee[2].chiffre, dec!(80));
    assert_eq!(p.parts[0].taux.map(|t| t.own_rate), Some(true));
    assert_eq!(p.parts[1].taux, None);

    // L'année en cours (derniere_annee_close = 2024) : non close, tableau de quatre ans.
    let lues = vat_activities::lire_parts(&mut conn, cid, 2025, 2024)
        .await
        .unwrap();
    assert_eq!(
        lues.parts
            .annees_du_tableau
            .iter()
            .map(|t| (t.annee, t.close))
            .collect::<Vec<_>>(),
        vec![(2022, true), (2023, true), (2024, true), (2025, false)]
    );
}

/// Story 86-3b (AC-7) — une exportation (chiffre 220) **rattachée** à son activité
/// (`journal_entry_lines.vat_activity_id`) est lue avec elle et entre au chiffre de
/// l'activité ; la même non rattachée est lue sans activité (non ventilée). Sonde :
/// l'exportation non rattachée reste à « non ventilées ».
#[sqlx::test(migrations = "./test-schema")]
async fn lire_parts_lit_l_activite_d_une_exportation(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    annee(&pool, cid, 2025, "net_tax_rate").await;
    let a = activite(&pool, cid, "11111").await;
    let xa = code(&pool, cid, "ACTA", "sale", None, Some(a)).await;
    let exo = code(&pool, cid, "EXO", "sale", Some(220), None).await;
    base(&pool, &s, cid, xa, d(2025, 1, 1), (dec!(0), dec!(80))).await;
    base(&pool, &s, cid, exo, d(2025, 2, 1), (dec!(0), dec!(10))).await;
    base(&pool, &s, cid, exo, d(2025, 3, 1), (dec!(0), dec!(30))).await;
    // La seconde exportation (30) est rattachée à `a`.
    sqlx::query(
        "UPDATE journal_entry_lines l JOIN journal_entries e ON e.id = l.entry_id \
         SET l.vat_activity_id = ? WHERE e.company_id = ? AND e.entry_date = '2025-03-01'",
    )
    .bind(a)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();

    let mut conn = pool.acquire().await.unwrap();
    let lues = vat_activities::lire_parts(&mut conn, cid, 2025, 2025)
        .await
        .unwrap();
    let t = lues.parts.annees_du_tableau.last().unwrap();
    assert_eq!(
        (
            t.chiffre_activites,
            t.chiffre_exonere,
            t.chiffre_exonere_non_ventile,
            t.total
        ),
        (dec!(80), dec!(40), dec!(10), dec!(120))
    );
    let pa = lues
        .parts
        .parts
        .iter()
        .find(|p| p.activity_id == a)
        .unwrap();
    assert_eq!(
        pa.par_annee.last().unwrap().chiffre,
        dec!(110),
        "l'exportation rattachée compte au chiffre de l'activité"
    );

    // Sonde : la même exportation détachée redevient non ventilée.
    sqlx::query("UPDATE journal_entry_lines SET vat_activity_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let lues = vat_activities::lire_parts(&mut conn, cid, 2025, 2025)
        .await
        .unwrap();
    let t = lues.parts.annees_du_tableau.last().unwrap();
    assert_eq!(t.chiffre_exonere_non_ventile, dec!(40));
    let pa = lues
        .parts
        .parts
        .iter()
        .find(|p| p.activity_id == a)
        .unwrap();
    assert_eq!(pa.par_annee.last().unwrap().chiffre, dec!(80));
}
