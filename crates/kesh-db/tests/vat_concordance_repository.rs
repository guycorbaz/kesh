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
use kesh_core::accounting::vat_concordance::{
    ComptesDesignes, EtatDEcritureDeDecompte, LigneDeConcordance, ReferenceDeDecompte,
};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::VatReturnKind;
use kesh_core::accounting::vat_settings::VatPeriodicity;
use kesh_core::chart_of_accounts::AccountRole;
use kesh_db::errors::DbError;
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

// ---------------------------------------------------------------------------
// Story tva4b-2 — `ecritures_de_decompte` (tests 9 à 12 de la fiche)
// ---------------------------------------------------------------------------

/// Une autre société, avec son exercice ; rend `(société, exercice)`.
async fn autre_societe(pool: &MySqlPool) -> (i64, i64) {
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, address_street, address_building, \
             address_postal_code, address_city, address_country, org_type, \
             accounting_language, instance_language) \
         VALUES ('Autre Société Fictive', 'Rue 1\n1000 Lausanne', 'Rue', '1', '1000', \
             'Lausanne', 'CH', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let fy: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice', '2020-01-01', '2030-12-31', 'Open') RETURNING id",
    )
    .bind(autre)
    .fetch_one(pool)
    .await
    .unwrap();
    (autre, fy)
}

/// Un décompte posé en SQL direct (les états de version qu'il faut monter sans
/// rejouer dépôt et rectificatif) ; rend son identifiant.
#[allow(clippy::too_many_arguments)]
async fn decompte(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    (period, debut, fin): (i16, NaiveDate, NaiveDate),
    (kind, revision, status): (&str, i32, &str),
    supersedes: Option<i64>,
    ecriture: Option<i64>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         filed_at, filed_by, supersedes_id, settlement_entry_id, created_by) \
         VALUES (?, 2025, ?, ?, ?, ?, ?, ?, 'effective', 'quarterly', 'agreed', '{}', FALSE, \
         '2025-07-10 10:00:00', ?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(period)
    .bind(debut)
    .bind(fin)
    .bind(kind)
    .bind(revision)
    .bind(status)
    .bind(user_id)
    .bind(supersedes)
    .bind(ecriture)
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne d'historique d'annulation posée en SQL direct.
async fn annulation(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    vat_return_id: i64,
    (annulee, inverse): (i64, i64),
) {
    sqlx::query(
        "INSERT INTO vat_return_settlement_cancellations (company_id, vat_return_id, \
         journal_entry_id, reversal_entry_id, cancelled_at, cancelled_by) \
         VALUES (?, ?, ?, ?, '2025-07-20 09:00:00', ?)",
    )
    .bind(company_id)
    .bind(vat_return_id)
    .bind(annulee)
    .bind(inverse)
    .bind(user_id)
    .execute(pool)
    .await
    .unwrap();
}

fn t2() -> (i16, NaiveDate, NaiveDate) {
    (2, d(2025, 4, 1), d(2025, 6, 30))
}

/// L'ensemble lu, trié par écriture : `(écriture, état, décompte)`.
async fn ensemble(
    pool: &MySqlPool,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Vec<(i64, EtatDEcritureDeDecompte, i64)> {
    let mut v: Vec<_> = vat_concordance::ecritures_de_decompte(pool, company_id, du, au)
        .await
        .unwrap()
        .into_iter()
        .map(|(e, d)| (e, d.state, d.vat_return.vat_return_id))
        .collect();
    v.sort();
    v
}

/// Test 9 (AC-1, M7) — toutes les versions et la concordance annuelle ; une
/// écriture ordinaire absente ; bornes incluses.
#[sqlx::test(migrations = "./test-schema")]
async fn ecritures_de_decompte_toutes_versions(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (cid, u, fy) = (s.company_id, s.admin_user_id, s.fiscal_year_id);
    let e_v1 = ecriture(&pool, cid, fy, 1, d(2025, 6, 30)).await;
    let e_v2 = ecriture(&pool, cid, fy, 2, d(2025, 4, 1)).await;
    let e_annuelle = ecriture(&pool, cid, fy, 3, d(2025, 5, 15)).await;
    let ordinaire = ecriture(&pool, cid, fy, 4, d(2025, 5, 16)).await;
    let hors_dates = ecriture(&pool, cid, fy, 5, d(2025, 7, 1)).await;
    let v1 = decompte(
        &pool,
        cid,
        u,
        t2(),
        ("initial", 1, "superseded"),
        None,
        Some(e_v1),
    )
    .await;
    let v2 = decompte(
        &pool,
        cid,
        u,
        t2(),
        ("correction", 2, "filed"),
        Some(v1),
        Some(e_v2),
    )
    .await;
    let annuelle = decompte(
        &pool,
        cid,
        u,
        (0, d(2025, 1, 1), d(2025, 12, 31)),
        ("annual", 1, "filed"),
        None,
        Some(e_annuelle),
    )
    .await;
    let t3 = decompte(
        &pool,
        cid,
        u,
        (3, d(2025, 7, 1), d(2025, 9, 30)),
        ("initial", 1, "filed"),
        None,
        Some(hors_dates),
    )
    .await;
    let (_, du, au) = t2();
    let lu = vat_concordance::ecritures_de_decompte(&pool, cid, du, au)
        .await
        .unwrap();
    assert_eq!(lu.len(), 3, "{lu:#?}");
    assert!(!lu.contains_key(&ordinaire) && !lu.contains_key(&hors_dates));
    let r1 = &lu[&e_v1];
    assert_eq!(r1.state, EtatDEcritureDeDecompte::Live);
    assert_eq!(
        r1.vat_return,
        ReferenceDeDecompte {
            vat_return_id: v1,
            year: 2025,
            period: 2,
            periodicity: VatPeriodicity::Quarterly,
            kind: VatReturnKind::Initial,
            revision: 1,
            period_start: d(2025, 4, 1),
            period_end: d(2025, 6, 30),
        }
    );
    let r2 = &lu[&e_v2].vat_return;
    assert_eq!(
        (r2.vat_return_id, r2.kind, r2.revision),
        (v2, VatReturnKind::Correction, 2)
    );
    let ra = &lu[&e_annuelle].vat_return;
    assert_eq!(
        (ra.vat_return_id, ra.period, ra.kind, ra.period_end),
        (annuelle, 0, VatReturnKind::Annual, d(2025, 12, 31))
    );
    // Hors des dates de la lecture : absente ; lue sur ses propres dates.
    assert_eq!(
        ensemble(&pool, cid, d(2025, 7, 1), d(2025, 7, 1)).await,
        [(hors_dates, EtatDEcritureDeDecompte::Live, t3)]
    );
}

/// Test 10 (AC-12, M6) — le filtre de société de chaque table jointe.
#[sqlx::test(migrations = "./test-schema")]
async fn ecritures_de_decompte_filtre_de_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (cid, u, fy) = (s.company_id, s.admin_user_id, s.fiscal_year_id);
    let (autre, fy_autre) = autre_societe(&pool).await;
    let (_, du, au) = t2();
    // Un décompte de l'autre société qui désigne une écriture de la société.
    let e1 = ecriture(&pool, cid, fy, 1, d(2025, 5, 1)).await;
    decompte(
        &pool,
        autre,
        u,
        t2(),
        ("initial", 1, "filed"),
        None,
        Some(e1),
    )
    .await;
    // Une ligne d'historique de l'autre société qui nomme deux écritures de la
    // société (son décompte est de l'autre société).
    let e2 = ecriture(&pool, cid, fy, 2, d(2025, 5, 2)).await;
    let e3 = ecriture(&pool, cid, fy, 3, d(2025, 5, 2)).await;
    let vr_autre = decompte(
        &pool,
        autre,
        u,
        (3, d(2025, 7, 1), d(2025, 9, 30)),
        ("initial", 1, "filed"),
        None,
        None,
    )
    .await;
    annulation(&pool, autre, u, vr_autre, (e2, e3)).await;
    // Une ligne d'historique de la société dont le décompte est de l'autre.
    let e4 = ecriture(&pool, cid, fy, 4, d(2025, 5, 3)).await;
    let e5 = ecriture(&pool, cid, fy, 5, d(2025, 5, 3)).await;
    annulation(&pool, cid, u, vr_autre, (e4, e5)).await;
    // Une ligne d'historique de l'autre société dont le décompte et les
    // écritures sont de la société : seul `c.company_id` l'écarte (M6).
    let e7 = ecriture(&pool, cid, fy, 7, d(2025, 5, 5)).await;
    let e8 = ecriture(&pool, cid, fy, 8, d(2025, 5, 5)).await;
    let vr_sien = decompte(
        &pool,
        cid,
        u,
        (4, d(2025, 10, 1), d(2025, 12, 31)),
        ("initial", 1, "filed"),
        None,
        None,
    )
    .await;
    annulation(&pool, autre, u, vr_sien, (e7, e8)).await;
    // L'écriture de décompte de l'autre société.
    let e6 = ecriture(&pool, autre, fy_autre, 1, d(2025, 5, 4)).await;
    decompte(
        &pool,
        autre,
        u,
        (1, d(2025, 1, 1), d(2025, 3, 31)),
        ("initial", 1, "filed"),
        None,
        Some(e6),
    )
    .await;
    assert_eq!(ensemble(&pool, cid, du, au).await, []);
    // Témoin : l'autre société lit les siennes.
    assert_eq!(
        ensemble(&pool, autre, du, au).await.len(),
        1,
        "e6 seule : e1 à e5 ne sont pas de l'autre société"
    );
}

/// Test 11 (AC-1) — une écriture rendue deux fois par l'historique.
#[sqlx::test(migrations = "./test-schema")]
async fn ecriture_rendue_deux_fois_est_un_invariant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (cid, u, fy) = (s.company_id, s.admin_user_id, s.fiscal_year_id);
    let (_, du, au) = t2();
    // Vivante et annulée.
    let e1 = ecriture(&pool, cid, fy, 1, d(2025, 6, 30)).await;
    let e2 = ecriture(&pool, cid, fy, 2, d(2025, 6, 30)).await;
    let vr = decompte(&pool, cid, u, t2(), ("initial", 1, "filed"), None, Some(e1)).await;
    annulation(&pool, cid, u, vr, (e1, e2)).await;
    let Err(DbError::Invariant(m)) =
        vat_concordance::ecritures_de_decompte(&pool, cid, du, au).await
    else {
        panic!("invariant attendu");
    };
    assert!(m.contains(&format!("journal_entries {e1}")), "{m}");
    // Annulée et inverse : une seconde ligne d'historique nomme e2 en annulée.
    sqlx::query("DELETE FROM vat_return_settlement_cancellations")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE vat_returns SET settlement_entry_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let e3 = ecriture(&pool, cid, fy, 3, d(2025, 6, 30)).await;
    annulation(&pool, cid, u, vr, (e1, e2)).await;
    annulation(&pool, cid, u, vr, (e2, e3)).await;
    let Err(DbError::Invariant(m)) =
        vat_concordance::ecritures_de_decompte(&pool, cid, du, au).await
    else {
        panic!("invariant attendu");
    };
    assert!(m.contains(&format!("journal_entries {e2}")), "{m}");
}

/// Test 12 (AC-1, M10) — l'annulée et son inverse, puis la neuve.
#[sqlx::test(migrations = "./test-schema")]
async fn ecriture_annulee_et_son_inverse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (cid, u, fy) = (s.company_id, s.admin_user_id, s.fiscal_year_id);
    let (_, du, au) = t2();
    let annulee = ecriture(&pool, cid, fy, 1, d(2025, 6, 30)).await;
    let inverse = ecriture(&pool, cid, fy, 2, d(2025, 6, 30)).await;
    let vr = decompte(&pool, cid, u, t2(), ("initial", 1, "filed"), None, None).await;
    annulation(&pool, cid, u, vr, (annulee, inverse)).await;
    let lu = vat_concordance::ecritures_de_decompte(&pool, cid, du, au)
        .await
        .unwrap();
    assert_eq!(lu[&annulee].vat_return, lu[&inverse].vat_return);
    assert_eq!(
        ensemble(&pool, cid, du, au).await,
        [
            (annulee, EtatDEcritureDeDecompte::Cancelled, vr),
            (inverse, EtatDEcritureDeDecompte::Reversal, vr),
        ]
    );
    // La comptabilisation refaite.
    let neuve = ecriture(&pool, cid, fy, 3, d(2025, 6, 30)).await;
    sqlx::query("UPDATE vat_returns SET settlement_entry_id = ? WHERE id = ?")
        .bind(neuve)
        .bind(vr)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        ensemble(&pool, cid, du, au).await,
        [
            (annulee, EtatDEcritureDeDecompte::Cancelled, vr),
            (inverse, EtatDEcritureDeDecompte::Reversal, vr),
            (neuve, EtatDEcritureDeDecompte::Live, vr),
        ]
    );
}
