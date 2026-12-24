//! Story 83-1b (AC-4, AC-5, AC-6, AC-9) — la lecture du formulaire de décompte
//! de la TVA, côté dépôt, sur le squash :
//!
//! - `vat_form::lignes_codees_suisses` : bornes `BETWEEN` incluses, rôles
//!   différés non lus, ligne `DE` non lue (écriture mixte comprise), code
//!   désactivé lu, autre société non lue, ordre de lecture (deux exercices),
//!   montant CHF d'une ligne en devise ;
//! - `vat_form::codes_des_lignes`, `vat_lines::code_du_formulaire` (chiffre fixe
//!   inconvertible → invariant) ;
//! - `vat_form::taux_des_lignes` (deux catégories, deux dates, code d'achat),
//!   `vat_form::historique_des_taux` ;
//! - `vat_rates::find_for_category_at_date_historique` (taux désactivé relu,
//!   chevauchement : l'actif) et `rates_not_valid`, qui refuse toujours un taux
//!   désactivé (la validation d'un document ne dérive pas vers l'historique).
//!
//! Les lignes sont posées **par SQL direct** : les rôles différés sont refusés
//! par l'API, et les contrôles de fond d'une écriture (assujettissement, comptes
//! de TVA) ne sont pas l'objet de ce fichier. Fixtures fictives.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::VatCodeKind;
use kesh_core::accounting::vat_form::LigneCodeeLue;
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_db::entities::VatCode;
use kesh_db::errors::DbError;
use kesh_db::repositories::vat_rates::PorteeTaux;
use kesh_db::repositories::{vat_form, vat_lines, vat_rates};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un code TVA ; rend son identifiant.
async fn code(
    pool: &MySqlPool,
    company_id: i64,
    (code, juridiction): (&str, &str),
    kind: &str,
    form_box: Option<i16>,
    categorie: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, ?, 'Libellé', ?, ?, ?, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(juridiction)
    .bind(code)
    .bind(kind)
    .bind(form_box)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une écriture (sans ligne) ; rend son identifiant.
async fn ecriture(
    pool: &MySqlPool,
    company_id: i64,
    fiscal_year_id: i64,
    numero: i64,
    date: NaiveDate,
    journal: &str,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, ?, 'Écriture fictive') RETURNING id",
    )
    .bind(company_id)
    .bind(fiscal_year_id)
    .bind(numero)
    .bind(date)
    .bind(journal)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// La TVA d'une ligne : (code, rôle, groupe, base déclarée).
type Tva<'a> = Option<(i64, &'a str, i16, Option<Decimal>)>;

/// Une ligne d'écriture ; rend son identifiant.
async fn ligne(
    pool: &MySqlPool,
    entry_id: i64,
    rang: i32,
    account_id: i64,
    (debit, credit): (Decimal, Decimal),
    tva: Tva<'_>,
) -> i64 {
    let (code, role, groupe, base) = match tva {
        Some((c, r, g, b)) => (Some(c), Some(r), Some(g), b),
        None => (None, None, None, None),
    };
    sqlx::query_scalar(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group, vat_base_amount) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(entry_id)
    .bind(account_id)
    .bind(rang)
    .bind(debit)
    .bind(credit)
    .bind(code)
    .bind(role)
    .bind(groupe)
    .bind(base)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une vente codée de 100 + 8.10 au jour `date`, numéro `numero` : rend (écriture,
/// ligne de base, ligne de TVA).
async fn vente(
    pool: &MySqlPool,
    s: &SeededCompany,
    x: i64,
    numero: i64,
    date: NaiveDate,
) -> (i64, i64, i64) {
    let e = ecriture(pool, s.company_id, s.fiscal_year_id, numero, date, "OD").await;
    ligne(
        pool,
        e,
        1,
        s.accounts["1100"],
        (dec!(108.10), dec!(0)),
        None,
    )
    .await;
    let b = ligne(
        pool,
        e,
        2,
        s.accounts["3000"],
        (dec!(0), dec!(100)),
        Some((x, "base", 1, None)),
    )
    .await;
    let t = ligne(
        pool,
        e,
        3,
        s.accounts["2000"],
        (dec!(0), dec!(8.10)),
        Some((x, "tax", 1, None)),
    )
    .await;
    (e, b, t)
}

async fn lire(
    pool: &MySqlPool,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Vec<LigneCodeeLue> {
    vat_form::lignes_codees_suisses(pool, company_id, du, au)
        .await
        .unwrap()
}

fn ids(lignes: &[LigneCodeeLue]) -> Vec<i64> {
    lignes.iter().map(|l| l.line_id).collect()
}

/// Bornes `BETWEEN` incluses : la veille et le lendemain ne sont pas lus.
#[sqlx::test(migrations = "./test-schema")]
async fn les_bornes_de_la_periode_sont_incluses(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    vente(&pool, &s, x, 1, d(2025, 3, 31)).await;
    let (_, b1, t1) = vente(&pool, &s, x, 2, d(2025, 4, 1)).await;
    let (_, b2, t2) = vente(&pool, &s, x, 3, d(2025, 6, 30)).await;
    vente(&pool, &s, x, 4, d(2025, 7, 1)).await;
    let lues = lire(&pool, s.company_id, d(2025, 4, 1), d(2025, 6, 30)).await;
    assert_eq!(ids(&lues), vec![b1, t1, b2, t2]);
    // La lecture rend les colonnes telles quelles, en types de kesh-core.
    let l = &lues[1];
    assert_eq!(l.vat_role, VatLineRole::Tax);
    assert_eq!((l.debit, l.credit), (dec!(0), dec!(8.10)));
    assert_eq!(l.vat_code_id, x);
    assert_eq!(l.vat_group, 1);
    assert_eq!(l.entry_number, 2);
    assert_eq!(l.account_number, "2000");
    assert_eq!(l.journal.as_str(), "OD");
    assert_eq!(l.line_order, 3);
    assert_eq!(l.vat_base_amount, None);
}

/// Les rôles différés ne sont pas lus ; une ligne sans code non plus.
#[sqlx::test(migrations = "./test-schema")]
async fn les_roles_differes_ne_sont_pas_lus(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let e = ecriture(
        &pool,
        s.company_id,
        s.fiscal_year_id,
        1,
        d(2025, 5, 2),
        "OD",
    )
    .await;
    ligne(
        &pool,
        e,
        1,
        s.accounts["1100"],
        (dec!(108.10), dec!(0)),
        None,
    )
    .await;
    ligne(
        &pool,
        e,
        2,
        s.accounts["3000"],
        (dec!(0), dec!(100)),
        Some((x, "base_deferred", 1, None)),
    )
    .await;
    ligne(
        &pool,
        e,
        3,
        s.accounts["2000"],
        (dec!(0), dec!(8.10)),
        Some((x, "tax_deferred", 1, None)),
    )
    .await;
    assert!(
        lire(&pool, s.company_id, d(2025, 1, 1), d(2025, 12, 31))
            .await
            .is_empty()
    );
    // Contrôle : la même écriture en rôles ordinaires est lue.
    let (_, b, t) = vente(&pool, &s, x, 2, d(2025, 5, 3)).await;
    assert_eq!(
        ids(&lire(&pool, s.company_id, d(2025, 1, 1), d(2025, 12, 31)).await),
        vec![b, t]
    );
}

/// Une ligne d'un code `DE` n'est pas lue, même dans une écriture mixte (base
/// `CH` d'exportation, TVA `DE` seule de son groupe avec sa base déclarée) : la
/// lecture rend la seule ligne `CH`.
#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_de_juridiction_etrangere_n_est_pas_lue(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let ch = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let export = code(&pool, s.company_id, ("EXP", "CH"), "sale", Some(220), None).await;
    let de = code(
        &pool,
        s.company_id,
        ("VDE", "DE"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let (_, b, t) = vente(&pool, &s, ch, 1, d(2025, 5, 2)).await;
    vente(&pool, &s, de, 2, d(2025, 5, 3)).await;
    // Écriture mixte.
    let e = ecriture(
        &pool,
        s.company_id,
        s.fiscal_year_id,
        3,
        d(2025, 5, 4),
        "OD",
    )
    .await;
    ligne(&pool, e, 1, s.accounts["1100"], (dec!(119), dec!(0)), None).await;
    let base_export = ligne(
        &pool,
        e,
        2,
        s.accounts["3000"],
        (dec!(0), dec!(100)),
        Some((export, "base", 1, None)),
    )
    .await;
    ligne(
        &pool,
        e,
        3,
        s.accounts["2000"],
        (dec!(0), dec!(19)),
        Some((de, "tax", 2, Some(dec!(100)))),
    )
    .await;
    assert_eq!(
        ids(&lire(&pool, s.company_id, d(2025, 5, 1), d(2025, 5, 31)).await),
        vec![b, t, base_export]
    );
}

/// Un code désactivé après passation garde ses lignes ; ses codes sont rendus
/// par `codes_des_lignes`, désactivés compris.
#[sqlx::test(migrations = "./test-schema")]
async fn un_code_desactive_est_lu(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let (_, b, t) = vente(&pool, &s, x, 1, d(2025, 5, 2)).await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(x)
        .execute(&pool)
        .await
        .unwrap();
    let lues = lire(&pool, s.company_id, d(2025, 5, 1), d(2025, 5, 31)).await;
    assert_eq!(ids(&lues), vec![b, t]);
    let codes = vat_form::codes_des_lignes(&pool, s.company_id, &lues)
        .await
        .unwrap();
    assert_eq!(codes.len(), 1);
    let c = &codes[&x];
    assert_eq!(
        (c.id, c.code.as_str(), c.label.as_str()),
        (x, "V", "Libellé")
    );
    assert_eq!(c.lu.form_box, None);
    assert!(!c.lu.active);
    assert_eq!(c.lu.kind, VatCodeKind::Sale);
    assert_eq!(c.lu.jurisdiction, Juridiction::CH);
    assert_eq!(c.lu.rate_category.as_deref(), Some("normal"));
}

/// Les lignes d'une autre société ne sont pas lues.
#[sqlx::test(migrations = "./test-schema")]
async fn une_autre_societe_n_est_pas_lue(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let (_, b, t) = vente(&pool, &s, x, 1, d(2025, 5, 2)).await;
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
    let compte: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3000', 'Ventes', 'Revenue') RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    let y = code(&pool, autre, ("V", "CH"), "sale", None, Some("normal")).await;
    let e = ecriture(&pool, autre, fy, 1, d(2025, 5, 2), "OD").await;
    ligne(
        &pool,
        e,
        1,
        compte,
        (dec!(0), dec!(100)),
        Some((y, "base", 1, None)),
    )
    .await;
    assert_eq!(
        ids(&lire(&pool, s.company_id, d(2025, 5, 1), d(2025, 5, 31)).await),
        vec![b, t]
    );
    assert_eq!(
        lire(&pool, autre, d(2025, 5, 1), d(2025, 5, 31))
            .await
            .len(),
        1
    );
}

/// Ordre : date, numéro d'écriture, écriture, rang — deux exercices partagent
/// la période, leurs numéros se recoupent.
#[sqlx::test(migrations = "./test-schema")]
async fn l_ordre_de_lecture(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let fy2: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice B', '2031-01-01', '2031-12-31', 'Open') RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Exercice B, n° 1, au 2025-06-02 ; exercice seedé, n° 7 puis n° 3 au 2025-06-01.
    let e_b = ecriture(&pool, s.company_id, fy2, 1, d(2025, 6, 2), "OD").await;
    let l_b = ligne(
        &pool,
        e_b,
        1,
        s.accounts["3000"],
        (dec!(0), dec!(5)),
        Some((x, "base", 1, None)),
    )
    .await;
    let e7 = ecriture(
        &pool,
        s.company_id,
        s.fiscal_year_id,
        7,
        d(2025, 6, 1),
        "OD",
    )
    .await;
    let l7b = ligne(
        &pool,
        e7,
        2,
        s.accounts["3000"],
        (dec!(0), dec!(5)),
        Some((x, "base", 1, None)),
    )
    .await;
    let l7a = ligne(
        &pool,
        e7,
        1,
        s.accounts["3000"],
        (dec!(0), dec!(5)),
        Some((x, "base", 2, None)),
    )
    .await;
    let e3 = ecriture(
        &pool,
        s.company_id,
        s.fiscal_year_id,
        3,
        d(2025, 6, 1),
        "OD",
    )
    .await;
    let l3 = ligne(
        &pool,
        e3,
        1,
        s.accounts["3000"],
        (dec!(0), dec!(5)),
        Some((x, "base", 1, None)),
    )
    .await;
    // Même numéro dans les deux exercices, même jour : l'écriture départage.
    let e_b2 = ecriture(&pool, s.company_id, fy2, 3, d(2025, 6, 1), "OD").await;
    let l_b2 = ligne(
        &pool,
        e_b2,
        1,
        s.accounts["3000"],
        (dec!(0), dec!(5)),
        Some((x, "base", 1, None)),
    )
    .await;
    assert_eq!(
        ids(&lire(&pool, s.company_id, d(2025, 6, 1), d(2025, 6, 30)).await),
        vec![l3, l_b2, l7a, l7b, l_b]
    );
}

/// AC-9 (#mère AC-12) — une ligne en devise est lue pour son montant CHF.
#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_en_devise_est_lue_en_chf(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let e = ecriture(
        &pool,
        s.company_id,
        s.fiscal_year_id,
        1,
        d(2025, 5, 2),
        "OD",
    )
    .await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         amount_currency, exchange_rate, rate_source, vat_code_id, vat_role, vat_group) \
         VALUES (?, ?, 1, 0, 91.20, 100, 0.912, 'manual', ?, 'base', 1) RETURNING id",
    )
    .bind(e)
    .bind(s.accounts["3000"])
    .bind(x)
    .fetch_one(&pool)
    .await
    .unwrap();
    let lues = lire(&pool, s.company_id, d(2025, 5, 1), d(2025, 5, 31)).await;
    assert_eq!(ids(&lues), vec![id]);
    assert_eq!((lues[0].debit, lues[0].credit), (dec!(0), dec!(91.20)));
}

/// Les taux des lignes : un par (catégorie, date), deux catégories et deux
/// dates, codes d'achat compris ; un code sans catégorie n'en demande pas.
#[sqlx::test(migrations = "./test-schema")]
async fn les_taux_des_lignes_par_categorie_et_date(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let normal = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let reduit = code(
        &pool,
        s.company_id,
        ("R", "CH"),
        "sale",
        None,
        Some("reduced"),
    )
    .await;
    let achat = code(
        &pool,
        s.company_id,
        ("IP", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let export = code(&pool, s.company_id, ("EXP", "CH"), "sale", Some(220), None).await;
    for (n, (c, j)) in [
        (normal, 2),
        (normal, 3),
        (reduit, 2),
        (reduit, 3),
        (normal, 2),
        (export, 2),
    ]
    .into_iter()
    .enumerate()
    {
        vente(&pool, &s, c, n as i64 + 1, d(2025, 5, j)).await;
    }
    let e = ecriture(
        &pool,
        s.company_id,
        s.fiscal_year_id,
        9,
        d(2025, 5, 9),
        "Achats",
    )
    .await;
    ligne(
        &pool,
        e,
        1,
        s.accounts["4000"],
        (dec!(100), dec!(0)),
        Some((achat, "base", 1, None)),
    )
    .await;
    let lues = lire(&pool, s.company_id, d(2025, 5, 1), d(2025, 5, 31)).await;
    let codes = vat_form::codes_des_lignes(&pool, s.company_id, &lues)
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let taux = vat_form::taux_des_lignes(&mut conn, s.company_id, &lues, &codes)
        .await
        .unwrap();
    let attendu = std::collections::HashMap::from([
        (("normal".to_string(), d(2025, 5, 2)), Some(dec!(8.10))),
        (("normal".to_string(), d(2025, 5, 3)), Some(dec!(8.10))),
        (("reduced".to_string(), d(2025, 5, 2)), Some(dec!(2.60))),
        (("reduced".to_string(), d(2025, 5, 3)), Some(dec!(2.60))),
        (("normal".to_string(), d(2025, 5, 9)), Some(dec!(8.10))),
    ]);
    assert_eq!(taux, attendu);
}

/// Un taux désactivé est relu par la lecture historique ; un taux sans
/// équivalent à la date rend `None` dans la table.
#[sqlx::test(migrations = "./test-schema")]
async fn un_taux_desactive_est_relu_par_le_decompte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query("UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND category = 'normal'")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let document = vat_rates::find_for_category_at_date(
        &pool,
        s.company_id,
        Juridiction::CH,
        "normal",
        d(2025, 5, 2),
    )
    .await
    .unwrap();
    assert!(
        document.is_none(),
        "le document ne voit pas un taux désactivé"
    );
    let decompte = vat_rates::find_for_category_at_date_historique(
        &pool,
        s.company_id,
        Juridiction::CH,
        "normal",
        d(2025, 5, 2),
    )
    .await
    .unwrap()
    .expect("le décompte relit le taux désactivé");
    assert_eq!(decompte.rate, dec!(8.10));
    assert!(!decompte.active);
    // Avant tout taux : rien.
    let avant = vat_rates::find_for_category_at_date_historique(
        &pool,
        s.company_id,
        Juridiction::CH,
        "normal",
        d(2023, 5, 2),
    )
    .await
    .unwrap();
    assert!(avant.is_none());
    // Et dans la table d'une période : le taux désactivé.
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    vente(&pool, &s, x, 1, d(2025, 5, 2)).await;
    vente(&pool, &s, x, 2, d(2023, 5, 2)).await;
    let lues = lire(&pool, s.company_id, d(2023, 1, 1), d(2025, 12, 31)).await;
    let codes = vat_form::codes_des_lignes(&pool, s.company_id, &lues)
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let taux = vat_form::taux_des_lignes(&mut conn, s.company_id, &lues, &codes)
        .await
        .unwrap();
    assert_eq!(
        taux[&("normal".to_string(), d(2025, 5, 2))],
        Some(dec!(8.10))
    );
    assert_eq!(taux[&("normal".to_string(), d(2023, 5, 2))], None);
}

/// Deux taux chevauchants, l'un désactivé : l'actif l'emporte, quel que soit
/// l'ordre d'insertion.
#[sqlx::test(migrations = "./test-schema")]
async fn un_taux_actif_l_emporte_sur_un_desactive_chevauchant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Désactivé, inséré après le taux actif du semis (id plus grand).
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, active) \
         VALUES (?, 'normal', 'Ancien normal', 9.90, '2024-06-01', FALSE)",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let t = vat_rates::find_for_category_at_date_historique(
        &pool,
        s.company_id,
        Juridiction::CH,
        "normal",
        d(2025, 5, 2),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!((t.rate, t.active), (dec!(8.10), true));
}

/// La validation d'un document ne dérive pas vers l'historique : un taux
/// désactivé, jugé à une date, est toujours refusé.
#[sqlx::test(migrations = "./test-schema")]
async fn rates_not_valid_refuse_toujours_un_taux_desactive(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query("UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND category = 'normal'")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let refuses = vat_rates::rates_not_valid(
        &pool,
        s.company_id,
        Juridiction::CH,
        PorteeTaux::ALaDate(d(2025, 5, 2)),
        &[dec!(8.10)],
    )
    .await
    .unwrap();
    assert_eq!(refuses, vec![dec!(8.10)]);
}

/// L'historique des taux suisses : actifs et désactivés, `au` inclus (veille
/// de `valid_to`), sans les taux d'une autre juridiction.
#[sqlx::test(migrations = "./test-schema")]
async fn l_historique_des_taux_suisses(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to, active) \
         VALUES (?, 'normal', 'Normal 2018', 7.70, '2018-01-01', '2024-01-01', FALSE)",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let h = vat_form::historique_des_taux(&pool, s.company_id)
        .await
        .unwrap();
    let normal: Vec<_> = h.iter().filter(|t| t.categorie == "normal").collect();
    assert_eq!(normal.len(), 2, "{h:?}");
    assert_eq!(
        (normal[0].du, normal[0].au, normal[0].taux),
        (d(2018, 1, 1), Some(d(2023, 12, 31)), dec!(7.70))
    );
    assert_eq!(
        (normal[1].du, normal[1].au, normal[1].taux),
        (d(2024, 1, 1), None, dec!(8.10))
    );
    assert!(h.iter().all(|t| t.taux != dec!(19.00)));
}

/// `code_du_formulaire` : chiffre fixe converti par `form_box_u16` ; une valeur
/// que la conversion ne rend pas (la base l'interdit : code construit en
/// mémoire) est un invariant, jamais un code sans chiffre fixe. Story 83-4a
/// (C-4a-5) : la conversion vit dans `code_lu`, le chiffre se lit de `lu`.
#[test]
fn un_chiffre_fixe_inconvertible_est_un_invariant() {
    let t = NaiveDateTime::default();
    let mut c = VatCode {
        id: 7,
        company_id: 1,
        code: "EXP".into(),
        label: "Exportation".into(),
        kind: "sale".into(),
        form_box: Some(220),
        rate_category: None,
        valid_effective: true,
        valid_net_tax_rate: true,
        valid_flat_rate: true,
        deductible_pct: dec!(100),
        active: true,
        version: 0,
        created_at: t,
        updated_at: t,
        jurisdiction: "CH".into(),
        reverse_charge: false,
    };
    let lu = vat_lines::code_du_formulaire(&c).unwrap();
    assert_eq!((lu.id, lu.lu.form_box), (7, Some(220)));
    assert_eq!(lu.lu, vat_lines::code_lu(&c).unwrap());
    c.form_box = None;
    assert_eq!(vat_lines::code_du_formulaire(&c).unwrap().lu.form_box, None);
    c.form_box = Some(-1);
    assert!(matches!(
        vat_lines::code_du_formulaire(&c),
        Err(DbError::Invariant(_))
    ));
    assert!(matches!(vat_lines::code_lu(&c), Err(DbError::Invariant(_))));
}

/// Story 83-4a (Q-4a-1, C-4a-14) — la lecture marque les lignes d'une
/// contre-passation (`reverses_entry_id` de l'écriture renseigné), et elles
/// seules.
#[sqlx::test(migrations = "./test-schema")]
async fn la_lecture_marque_les_lignes_d_une_contre_passation(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code(
        &pool,
        s.company_id,
        ("V", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    let (annulee, b1, t1) = vente(&pool, &s, x, 1, d(2025, 5, 2)).await;
    let (contre, b2, t2) = vente(&pool, &s, x, 2, d(2025, 5, 3)).await;
    sqlx::query("UPDATE journal_entries SET reverses_entry_id = ? WHERE id = ?")
        .bind(annulee)
        .bind(contre)
        .execute(&pool)
        .await
        .unwrap();
    let lues = lire(&pool, s.company_id, d(2025, 5, 1), d(2025, 5, 31)).await;
    assert_eq!(ids(&lues), vec![b1, t1, b2, t2]);
    let marquees: Vec<bool> = lues.iter().map(|l| l.est_contre_passation).collect();
    assert_eq!(marquees, vec![false, false, true, true]);
}
