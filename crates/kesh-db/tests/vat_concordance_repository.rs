//! Story 83-3a (AC-8, AC-7) — la lecture du membre « grand livre » de la
//! concordance de la TVA, côté dépôt, sur le squash :
//!
//! - `vat_concordance::lignes_de_concordance` : clause (i), toutes les lignes des
//!   comptes de rôle `VatPayable` et `VatRecoverable` (sans code, codées d'une
//!   autre juridiction, archivés compris) ; clause (ii), les lignes de code
//!   suisse de rôle `base` ou `tax` sur tout autre compte (compte différé
//!   compris, écriture qui ne touche aucun compte de TVA comprise) ; jamais une
//!   ligne sans code d'un compte différé, étranger ou de décompte, ni une ligne
//!   `DE` ou différée hors des deux rôles ; autre société non lue ; bornes
//!   incluses ; ordre (deux exercices, même période) ;
//! - `vat_concordance::comptes_designes_et_roles` : comptes désignés et compte
//!   **actif** de chaque rôle (actif, archivé, aucun).
//!
//! Aucun test de taux : la lecture des taux de tout genre est celle de 83-1b.
//! Lignes posées par SQL direct (les états que l'API refuse sont les chemins
//! réels d'un changement de rôle ou d'une restauration, C-3a-3). Fixtures
//! fictives.

use chrono::NaiveDate;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_concordance::{ComptesDesignes, LigneDeConcordance};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::chart_of_accounts::AccountRole;
use kesh_db::repositories::vat_concordance;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

async fn code(pool: &MySqlPool, company_id: i64, code: &str, juridiction: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, ?, 'Libellé', 'sale', NULL, 'normal', TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(juridiction)
    .bind(code)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn compte(
    pool: &MySqlPool,
    company_id: i64,
    numero: &str,
    role: Option<&str>,
    actif: bool,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role, active) \
         VALUES (?, ?, 'Compte fictif', 'Liability', ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(role)
    .bind(actif)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn ecriture(
    pool: &MySqlPool,
    company_id: i64,
    fiscal_year_id: i64,
    numero: i64,
    date: NaiveDate,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, 'OD', 'Écriture fictive') RETURNING id",
    )
    .bind(company_id)
    .bind(fiscal_year_id)
    .bind(numero)
    .bind(date)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne ; `tva` = (code, rôle, groupe). Rend son identifiant.
async fn ligne(
    pool: &MySqlPool,
    entry_id: i64,
    rang: i32,
    account_id: i64,
    montant: Decimal,
    tva: Option<(i64, &str, i16)>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) VALUES (?, ?, ?, ?, 0, ?, ?, ?) RETURNING id",
    )
    .bind(entry_id)
    .bind(account_id)
    .bind(rang)
    .bind(montant)
    .bind(tva.map(|t| t.0))
    .bind(tva.map(|t| t.1))
    .bind(tva.map(|t| t.2))
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn lire(pool: &MySqlPool, s: &SeededCompany, du: NaiveDate, au: NaiveDate) -> Vec<i64> {
    vat_concordance::lignes_de_concordance(pool, s.company_id, du, au)
        .await
        .unwrap()
        .iter()
        .map(|l| l.line_id)
        .collect()
}

/// Le mois de mai 2025.
fn mai() -> (NaiveDate, NaiveDate) {
    (d(2025, 5, 1), d(2025, 5, 31))
}

/// Les deux clauses, ligne par ligne : ce qui est lu, et ce qui ne l'est pas.
#[sqlx::test(migrations = "./test-schema")]
async fn les_deux_clauses_de_la_lecture(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    let due = compte(&pool, cid, "2200", Some("VatPayable"), true).await;
    let prealable = compte(&pool, cid, "1170", Some("VatRecoverable"), true).await;
    let differe = compte(&pool, cid, "2201", Some("VatPayableDeferred"), true).await;
    let etranger = compte(&pool, cid, "2210", Some("ForeignVatPayable"), true).await;
    let decompte = compte(&pool, cid, "2209", Some("VatSettlement"), true).await;
    let produit = s.accounts["3000"];
    let ch = code(&pool, cid, "V", "CH").await;
    let de = code(&pool, cid, "VDE", "DE").await;

    let e = ecriture(&pool, cid, s.fiscal_year_id, 1, d(2025, 5, 10)).await;
    let mut lues = Vec::new();
    let mut non_lues = Vec::new();
    // Clause (i) : sans code sur les deux rôles ; `DE` sur la TVA due.
    lues.push(ligne(&pool, e, 1, due, dec!(1), None).await);
    lues.push(ligne(&pool, e, 2, prealable, dec!(2), None).await);
    lues.push(ligne(&pool, e, 3, due, dec!(3), Some((de, "tax", 1))).await);
    // Sans code sur un compte différé, étranger, de décompte : non lues.
    non_lues.push(ligne(&pool, e, 4, differe, dec!(4), None).await);
    non_lues.push(ligne(&pool, e, 5, etranger, dec!(5), None).await);
    non_lues.push(ligne(&pool, e, 6, decompte, dec!(6), None).await);
    // Clause (ii) : `CH` `tax` sur un compte différé ; `CH` `base` sur un produit.
    lues.push(ligne(&pool, e, 7, differe, dec!(7), Some((ch, "tax", 2))).await);
    lues.push(ligne(&pool, e, 8, produit, dec!(8), Some((ch, "base", 2))).await);
    // `DE` sur un produit, `CH` `tax_deferred` sur un produit : non lues.
    non_lues.push(ligne(&pool, e, 9, produit, dec!(9), Some((de, "base", 3))).await);
    non_lues.push(
        ligne(
            &pool,
            e,
            10,
            produit,
            dec!(10),
            Some((ch, "tax_deferred", 4)),
        )
        .await,
    );
    // Une écriture qui ne touche aucun compte de TVA : sa ligne `CH` `base` est lue.
    let e2 = ecriture(&pool, cid, s.fiscal_year_id, 2, d(2025, 5, 11)).await;
    lues.push(ligne(&pool, e2, 1, produit, dec!(11), Some((ch, "base", 1))).await);
    non_lues.push(ligne(&pool, e2, 2, s.accounts["1100"], dec!(11), None).await);

    let (du, au) = mai();
    let lu = lire(&pool, &s, du, au).await;
    assert_eq!(
        lu, lues,
        "lues dans l'ordre de la lecture ; non lues : {non_lues:?}"
    );

    // Les champs d'une ligne lue.
    let lignes = vat_concordance::lignes_de_concordance(&pool, cid, du, au)
        .await
        .unwrap();
    let l: &LigneDeConcordance = &lignes[2];
    assert_eq!(l.account_role, Some(AccountRole::VatPayable));
    assert_eq!(l.account_number, "2200");
    assert_eq!(l.debit, dec!(3));
    let tva = l.vat.as_ref().unwrap();
    assert_eq!(tva.code_id, de);
    assert_eq!(tva.code.as_deref(), Some("VDE"));
    assert_eq!(tva.jurisdiction, Some("DE".parse::<Juridiction>().unwrap()));
    assert_eq!(tva.role, VatLineRole::Tax);
    assert!(lignes[0].vat.is_none());
}

/// Un compte de rôle archivé est lu ; une autre société ne l'est pas ; bornes
/// incluses.
#[sqlx::test(migrations = "./test-schema")]
async fn archive_lu_autre_societe_non_lue_bornes_incluses(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    let archive = compte(&pool, cid, "2200", Some("VatPayable"), false).await;
    let actif = compte(&pool, cid, "2202", Some("VatPayable"), true).await;
    let e1 = ecriture(&pool, cid, s.fiscal_year_id, 1, d(2025, 5, 1)).await;
    let a = ligne(&pool, e1, 1, archive, dec!(1), None).await;
    let e2 = ecriture(&pool, cid, s.fiscal_year_id, 2, d(2025, 5, 31)).await;
    let b = ligne(&pool, e2, 1, actif, dec!(1), None).await;
    let e3 = ecriture(&pool, cid, s.fiscal_year_id, 3, d(2025, 6, 1)).await;
    ligne(&pool, e3, 1, actif, dec!(1), None).await;
    let e4 = ecriture(&pool, cid, s.fiscal_year_id, 4, d(2025, 4, 30)).await;
    ligne(&pool, e4, 1, actif, dec!(1), None).await;

    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, address_street, address_building, \
             address_postal_code, address_city, address_country, org_type, \
             accounting_language, instance_language) \
         VALUES ('Autre Société Fictive', 'Rue 1\n1000 Lausanne', 'Rue', '1', '1000', \
             'Lausanne', 'CH', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let fy: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice', '2020-01-01', '2030-12-31', 'Open') RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let sien = compte(&pool, autre, "2200", Some("VatPayable"), true).await;
    let e5 = ecriture(&pool, autre, fy, 1, d(2025, 5, 15)).await;
    ligne(&pool, e5, 1, sien, dec!(1), None).await;

    let (du, au) = mai();
    assert_eq!(lire(&pool, &s, du, au).await, [a, b]);
}

/// Ordre : date, numéro d'écriture, écriture, rang — deux exercices partagent
/// la période.
#[sqlx::test(migrations = "./test-schema")]
async fn l_ordre_de_la_lecture(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    let due = compte(&pool, cid, "2200", Some("VatPayable"), true).await;
    let fy2: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice B', '2031-01-01', '2031-12-31', 'Open') RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let e_b = ecriture(&pool, cid, fy2, 1, d(2025, 5, 2)).await;
    let l_b = ligne(&pool, e_b, 1, due, dec!(1), None).await;
    let e7 = ecriture(&pool, cid, s.fiscal_year_id, 7, d(2025, 5, 1)).await;
    let l7b = ligne(&pool, e7, 2, due, dec!(1), None).await;
    let l7a = ligne(&pool, e7, 1, due, dec!(1), None).await;
    let e3 = ecriture(&pool, cid, s.fiscal_year_id, 3, d(2025, 5, 1)).await;
    let l3 = ligne(&pool, e3, 1, due, dec!(1), None).await;
    // Même numéro dans les deux exercices, même jour : l'écriture départage.
    let e_b3 = ecriture(&pool, cid, fy2, 3, d(2025, 5, 1)).await;
    let l_b3 = ligne(&pool, e_b3, 1, due, dec!(1), None).await;

    let (du, au) = mai();
    assert_eq!(lire(&pool, &s, du, au).await, [l3, l_b3, l7a, l7b, l_b]);
}

/// Les comptes désignés et le compte actif de chaque rôle.
#[sqlx::test(migrations = "./test-schema")]
async fn comptes_designes_et_roles(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let cid = s.company_id;
    let lu = vat_concordance::comptes_designes_et_roles(&pool, cid)
        .await
        .unwrap();
    // La fixture désigne 2000 (sans rôle) pour la TVA due, aucun compte de rôle.
    assert_eq!(lu.designe_tva_due, Some(s.accounts["2000"]));
    assert_eq!(lu.role_tva_due, None);
    assert_eq!(lu.role_impot_prealable, None);

    let archive = compte(&pool, cid, "2199", Some("VatPayable"), false).await;
    let due = compte(&pool, cid, "2200", Some("VatPayable"), true).await;
    let prealable = compte(&pool, cid, "1170", Some("VatRecoverable"), true).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ? WHERE company_id = ?",
    )
    .bind(due)
    .bind(prealable)
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let lu = vat_concordance::comptes_designes_et_roles(&pool, cid)
        .await
        .unwrap();
    assert_eq!(
        lu,
        ComptesDesignes {
            designe_tva_due: Some(due),
            designe_impot_prealable: Some(prealable),
            role_tva_due: Some(due),
            role_impot_prealable: Some(prealable),
        },
        "l'archivé {archive} n'est pas le compte du rôle"
    );
}
