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

/// Story 87-6a1 (AC-2) — **mesure**, non un contrôle : la durée des deux
/// requêtes à `EXISTS` corrélé ligne par ligne (`vat_form::lignes_codees_des_roles`,
/// `vat_concordance::lignes_de_concordance`) sur une année synthétique de
/// 10 000 lignes codées (5 000 ventes de deux lignes codées, plus la créance),
/// écrite sur la sortie et relevée au Change Log de la fiche. Lancée à la main
/// (`--run-ignored only`) ; elle n'échoue que si une requête dépasse 30 s.
#[sqlx::test(migrations = "./test-schema")]
#[ignore = "mesure (Story 87-6a1, AC-2) : --run-ignored only"]
async fn mesure_des_exists_correles_sur_10000_lignes(pool: MySqlPool) {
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
    let chiffres = "(SELECT 0 n UNION ALL SELECT 1 UNION ALL SELECT 2 UNION ALL SELECT 3 \
         UNION ALL SELECT 4 UNION ALL SELECT 5 UNION ALL SELECT 6 UNION ALL SELECT 7 \
         UNION ALL SELECT 8 UNION ALL SELECT 9)";
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) \
         SELECT ?, ?, 100000 + k, DATE_ADD('2027-01-01', INTERVAL (k MOD 365) DAY), 'OD', \
                'Mesure fictive' \
         FROM (SELECT a.n + 10 * b.n + 100 * c.n + 1000 * d.n AS k \
               FROM {chiffres} a, {chiffres} b, {chiffres} c, {chiffres} d) s \
         WHERE k < 5000"
    )))
    .bind(s.company_id)
    .bind(s.fiscal_year_id)
    .execute(&pool)
    .await
    .unwrap();
    for (rang, compte, debit, credit, tva) in [
        (1, s.accounts["1100"], "108.10", "0", None),
        (2, s.accounts["3000"], "0", "100", Some("base")),
        (3, s.accounts["2000"], "0", "8.10", Some("tax")),
    ] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             vat_code_id, vat_role, vat_group, vat_base_amount) \
             SELECT id, ?, ?, ?, ?, ?, ?, ?, NULL FROM journal_entries \
             WHERE company_id = ? AND description = 'Mesure fictive'",
        )
        .bind(compte)
        .bind(rang)
        .bind(debit)
        .bind(credit)
        .bind(tva.map(|_| x))
        .bind(tva)
        .bind(tva.map(|_| 1_i16))
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    }
    let (du, au) = (d(2027, 1, 1), d(2027, 12, 31));
    let t = std::time::Instant::now();
    let f = vat_form::lignes_codees_des_roles(
        &pool,
        s.company_id,
        du,
        au,
        [VatLineRole::Base, VatLineRole::Tax],
    )
    .await
    .unwrap();
    let formulaire = t.elapsed();
    let t = std::time::Instant::now();
    let c =
        kesh_db::repositories::vat_concordance::lignes_de_concordance(&pool, s.company_id, du, au)
            .await
            .unwrap();
    let concordance = t.elapsed();
    // Le gain **maximal** d'une réécriture : la requête du formulaire telle
    // quelle, puis sans son `EXISTS` (aucune jointure ni agrégat ne coûterait
    // moins que rien), lignes brutes, trois passages, le meilleur de chacune.
    let sql = |transfert: &str| {
        format!(
            "SELECT l.id, l.entry_id, e.entry_number, e.entry_date, e.journal, e.description, \
                    l.line_order, l.account_id, a.number, a.name, a.role, a.account_type, \
                    l.vat_code_id, l.vat_role, l.vat_group, l.debit, l.credit, \
                    l.vat_base_amount, e.reverses_entry_id, \
                    CAST({transfert} AS SIGNED) AS groupe_de_transfert \
             FROM journal_entry_lines l \
             JOIN journal_entries e ON e.id = l.entry_id \
             JOIN vat_codes c ON c.id = l.vat_code_id AND c.company_id = e.company_id \
             JOIN accounts a ON a.id = l.account_id \
             WHERE e.company_id = ? AND e.entry_date BETWEEN ? AND ? \
               AND c.jurisdiction = 'CH' AND l.vat_role IN ('base', 'tax') \
             ORDER BY e.entry_date, e.entry_number, l.entry_id, l.line_order"
        )
    };
    let avec = sql("EXISTS (SELECT 1 FROM journal_entry_lines d \
         WHERE d.entry_id = l.entry_id AND d.vat_group = l.vat_group \
           AND d.vat_role = 'tax_deferred' AND d.vat_base_amount IS NOT NULL)");
    let sans = sql("0");
    let mut meilleurs = [u128::MAX; 2];
    for _ in 0..3 {
        for (requete, meilleur) in [&avec, &sans].into_iter().zip(meilleurs.iter_mut()) {
            let t = std::time::Instant::now();
            let lignes = sqlx::query(sqlx::AssertSqlSafe(requete.as_str()))
                .bind(s.company_id)
                .bind(du)
                .bind(au)
                .fetch_all(&pool)
                .await
                .unwrap();
            assert_eq!(lignes.len(), 10_000);
            *meilleur = (*meilleur).min(t.elapsed().as_millis());
        }
    }
    println!(
        "AC-2 mesure : SQL brut avec EXISTS {} ms, sans {} ms",
        meilleurs[0], meilleurs[1]
    );
    // Revue P1 (L-2) — la même comparaison pour la requête de la concordance.
    let sql = |transfert: &str| {
        format!(
            "SELECT l.id, l.entry_id, e.entry_number, e.entry_date, e.journal, e.description, \
                    l.line_order, l.account_id, a.number, a.name, a.account_type, a.role, \
                    l.debit, l.credit, l.vat_code_id, c.code, c.jurisdiction, l.vat_role, \
                    l.vat_group, l.vat_base_amount, \
                    CAST({transfert} AS SIGNED) AS groupe_de_transfert \
             FROM journal_entry_lines l \
             JOIN journal_entries e ON e.id = l.entry_id \
             JOIN accounts a ON a.id = l.account_id AND a.company_id = e.company_id \
             LEFT JOIN vat_codes c ON c.id = l.vat_code_id AND c.company_id = e.company_id \
             WHERE e.company_id = ? AND e.entry_date BETWEEN ? AND ? \
               AND (a.role IN ('VatPayable', 'VatRecoverable') \
                    OR (l.vat_code_id IS NOT NULL AND c.jurisdiction = 'CH' \
                        AND l.vat_role IN ('base', 'tax'))) \
             ORDER BY e.entry_date, e.entry_number, l.entry_id, l.line_order"
        )
    };
    let avec = sql(
        "l.vat_group IS NOT NULL AND EXISTS (SELECT 1 FROM journal_entry_lines d \
         WHERE d.entry_id = l.entry_id AND d.vat_group = l.vat_group \
           AND d.vat_role = 'tax_deferred' AND d.vat_base_amount IS NOT NULL)",
    );
    let sans = sql("0");
    let mut meilleurs = [u128::MAX; 2];
    for _ in 0..3 {
        for (requete, meilleur) in [&avec, &sans].into_iter().zip(meilleurs.iter_mut()) {
            let t = std::time::Instant::now();
            let lignes = sqlx::query(sqlx::AssertSqlSafe(requete.as_str()))
                .bind(s.company_id)
                .bind(du)
                .bind(au)
                .fetch_all(&pool)
                .await
                .unwrap();
            assert_eq!(lignes.len(), c.len());
            *meilleur = (*meilleur).min(t.elapsed().as_millis());
        }
    }
    println!(
        "AC-2 mesure : concordance, SQL brut avec EXISTS {} ms, sans {} ms",
        meilleurs[0], meilleurs[1]
    );
    assert_eq!(f.len(), 10_000);
    assert!(c.len() >= 10_000, "{}", c.len());
    println!(
        "AC-2 mesure : formulaire {} ms ({} lignes), concordance {} ms ({} lignes)",
        formulaire.as_millis(),
        f.len(),
        concordance.as_millis(),
        c.len()
    );
    assert!(formulaire.as_secs() < 30 && concordance.as_secs() < 30);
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
        activity_id: None,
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

/// Story 87-4 (AC-6, T-20b) — `lignes_codees_des_roles` rend les rôles
/// demandés ; `lignes_codees_suisses` rend exactement ce qu'elle rendait
/// (`base` et `tax`, aucun rôle différé) ; une autre société et un code d'une
/// autre juridiction n'y sont pas.
#[sqlx::test(migrations = "./test-schema")]
async fn t20b_lignes_codees_des_roles(pool: MySqlPool) {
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
    let de = code(
        &pool,
        s.company_id,
        ("VDE", "DE"),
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
        d(2027, 5, 2),
        "OD",
    )
    .await;
    let mut ids_par_role = std::collections::BTreeMap::new();
    for (rang, role, compte) in [
        (1, "base", "3000"),
        (2, "tax", "2000"),
        (3, "base_deferred", "3000"),
        (4, "tax_deferred", "2000"),
    ] {
        let id = ligne(
            &pool,
            e,
            rang,
            s.accounts[compte],
            (dec!(0), dec!(10)),
            Some((x, role, 1, None)),
        )
        .await;
        ids_par_role.insert(role, id);
    }
    // Une base différée d'un code étranger : jamais lue.
    ligne(
        &pool,
        e,
        5,
        s.accounts["3000"],
        (dec!(0), dec!(10)),
        Some((de, "base_deferred", 2, None)),
    )
    .await;
    ligne(&pool, e, 6, s.accounts["1100"], (dec!(50), dec!(0)), None).await;
    let bases = vat_form::lignes_codees_des_roles(
        &pool,
        s.company_id,
        d(2027, 1, 1),
        d(2027, 12, 31),
        [VatLineRole::Base, VatLineRole::BaseDeferred],
    )
    .await
    .unwrap();
    assert_eq!(
        ids(&bases),
        vec![ids_par_role["base"], ids_par_role["base_deferred"]]
    );
    assert_eq!(bases[1].vat_role, VatLineRole::BaseDeferred);
    assert_eq!(
        bases[0].account_type,
        kesh_core::chart_of_accounts::AccountType::Revenue
    );
    // Le formulaire : `base` et `tax` seulement (M-10).
    assert_eq!(
        ids(&lire(&pool, s.company_id, d(2027, 1, 1), d(2027, 12, 31)).await),
        vec![ids_par_role["base"], ids_par_role["tax"]]
    );
    // Revue de code P1 (L14) : une seconde société réelle, avec sa propre base
    // différée ; chacune ne lit que la sienne.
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
    let e2 = ecriture(&pool, autre, fy, 1, d(2027, 5, 2), "OD").await;
    let sienne = ligne(
        &pool,
        e2,
        1,
        compte,
        (dec!(0), dec!(10)),
        Some((y, "base_deferred", 1, None)),
    )
    .await;
    let lire_roles = |societe: i64| {
        vat_form::lignes_codees_des_roles(
            &pool,
            societe,
            d(2027, 1, 1),
            d(2027, 12, 31),
            [VatLineRole::Base, VatLineRole::BaseDeferred],
        )
    };
    assert_eq!(ids(&lire_roles(autre).await.unwrap()), vec![sienne]);
    assert_eq!(
        ids(&lire_roles(s.company_id).await.unwrap()),
        vec![ids_par_role["base"], ids_par_role["base_deferred"]]
    );
}

// ---------------------------------------------------------------------------
// Story 86-5a1 (AC-25) — activités et taux nets ; l'activité d'un code
// ---------------------------------------------------------------------------

/// Une activité ; rend son identifiant.
async fn activite(pool: &MySqlPool, company_id: i64, numero: &str, active: bool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label, active, version) \
         VALUES (?, ?, CONCAT('Activité ', ?), ?, 0) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(numero)
    .bind(active)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn taux_net(pool: &MySqlPool, company_id: i64, activity_id: i64, year: i16, rate: Decimal) {
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, own_rate, \
         version) VALUES (?, ?, ?, 'net_tax_rate', ?, TRUE, 0)",
    )
    .bind(company_id)
    .bind(activity_id)
    .bind(year)
    .bind(rate)
    .execute(pool)
    .await
    .unwrap();
}

/// AC-25 — les activités (actives ou non) et les taux nets de l'année de la
/// société, jamais ceux d'une autre société ; `code_du_formulaire` recopie
/// l'activité du code.
#[sqlx::test(migrations = "./test-schema")]
async fn activites_et_taux_nets_de_la_societe(pool: MySqlPool) {
    use kesh_core::accounting::vat_codes::VatMethod;
    let s = seed_accounting_company(&pool).await.unwrap();
    let a1 = activite(&pool, s.company_id, "10001", true).await;
    let a2 = activite(&pool, s.company_id, "10002", false).await;
    taux_net(&pool, s.company_id, a1, 2026, dec!(6.2)).await;
    taux_net(&pool, s.company_id, a2, 2025, dec!(0.6)).await;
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
    let b1 = activite(&pool, autre, "10001", true).await;
    taux_net(&pool, autre, b1, 2026, dec!(4.3)).await;

    let mut conn = pool.acquire().await.unwrap();
    let (activites, taux) = vat_form::activites_et_taux_nets(&mut conn, s.company_id, 2026..=2026)
        .await
        .unwrap();
    let mut ids: Vec<i64> = activites.keys().copied().collect();
    ids.sort_unstable();
    assert_eq!(ids, vec![a1, a2], "actives ou non, de la société seule");
    assert_eq!(activites[&a2].activity_number, "10002");
    assert_eq!(activites[&a1].label, "Activité 10001");
    assert_eq!(taux.len(), 1, "{taux:?}");
    let t = taux[&(a1, 2026)];
    assert_eq!(
        (t.method, t.rate, t.own_rate),
        (VatMethod::NetTaxRate, dec!(6.2), true)
    );
    // Revue P1, LOW T2-L1 (et passe ciblée P2, L2 a) : une période à cheval sur
    // deux années lit les taux des deux années, une même activité sous deux clés
    // `(activité, année)` (activités lues une fois).
    taux_net(&pool, s.company_id, a1, 2025, dec!(5.9)).await;
    let (activites, taux) = vat_form::activites_et_taux_nets(&mut conn, s.company_id, 2025..=2026)
        .await
        .unwrap();
    assert_eq!(activites.len(), 2);
    assert_eq!(taux.len(), 3, "{taux:?}");
    assert_eq!(taux[&(a2, 2025)].rate, dec!(0.6));
    assert_eq!(taux[&(a1, 2025)].rate, dec!(5.9));
    assert_eq!(taux[&(a1, 2026)].rate, dec!(6.2));

    // L'activité d'un code se recopie au code du formulaire.
    let c: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, activity_id, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'CH', 'ACT1', 'Activité', 'sale', NULL, 'normal', ?, FALSE, TRUE, FALSE) \
         RETURNING id",
    )
    .bind(s.company_id)
    .bind(a1)
    .fetch_one(&pool)
    .await
    .unwrap();
    let lu = kesh_db::repositories::vat_codes::find_by_ids_for_company(&pool, s.company_id, &[c])
        .await
        .unwrap();
    assert_eq!(
        vat_lines::code_du_formulaire(&lu[0]).unwrap().activity_id,
        Some(a1)
    );
}
