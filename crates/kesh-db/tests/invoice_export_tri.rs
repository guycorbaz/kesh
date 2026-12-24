//! Story 108-7 (#1929) — l'export CSV de l'échéancier suit le tri affiché.
//!
//! `list_for_export` et `list_by_company_paginated` posent leur `ORDER BY` par le
//! **même** helper. Les suites attendues sont écrites **en littéral** (rang des
//! factures dans l'ordre de création, F1 = la première créée) : jamais calculées
//! par un second appel au code testé. Chaque test affirme d'abord que sa suite
//! diffère des ordres que produiraient les défauts visés (ordre par défaut de la
//! requête, identifiant croissant ou décroissant, ancien ordre de l'export).
//!
//! Jeu de données (cinq factures validées non payées, rang = ordre de création) :
//!
//! | rang | client  | date       | échéance   | HT  |
//! |------|---------|------------|------------|-----|
//! | F1   | Delta   | 2026-03-10 | 2026-05-10 | 100 |
//! | F2   | Alpha   | 2026-03-20 | (aucune)   | 300 |
//! | F3   | Charlie | 2026-03-05 | 2026-04-10 | 200 |
//! | F4   | Bravo   | 2026-03-25 | 2026-04-10 | 500 |
//! | F5   | Echo    | 2026-03-15 | 2026-06-10 | 400 |
//!
//! F3 et F4 sont à égalité d'échéance : la liste les départage par identifiant
//! **décroissant** (D-orch-1).
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test).

#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

use chrono::NaiveDate;
use kesh_core::listing::SortDirection;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::{LineType, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::invoices::{
    InvoiceListQuery, InvoiceSortBy, PaymentStatusFilter, list_by_company_paginated,
    list_for_export,
};
use kesh_db::repositories::{contacts, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

async fn contact(pool: &MySqlPool, seeded: &SeededCompany, name: &str) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: name.into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: Some("Rue 1\n1000 Lausanne".into()),
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: Some("30".into()),
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
            vat_number: None,
        },
    )
    .await
    .expect("contact")
    .id
}

/// Une facture validée par le vrai chemin, puis `date` et `due_date` posées.
async fn facture(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    client: &str,
    date: NaiveDate,
    due: Option<NaiveDate>,
    ht: Decimal,
) -> i64 {
    let contact_id = contact(pool, seeded, client).await;
    let new = NewInvoice {
        company_id: seeded.company_id,
        contact_id,
        date: d(2026, 6, 15),
        due_date: None,
        payment_terms: None,
        vat_rounding: Default::default(),
        reverse_charge: None,
        lines: vec![NewInvoiceLine {
            vat_code_id: None,
            price_type: Default::default(),
            revenue_account_id: None,
            line_type: LineType::Priced,
            description: "Ligne".into(),
            quantity: dec!(1),
            unit_price: ht,
            vat_rate: dec!(8.10),
        }],
        project_id: None,
    };
    let (inv, _) = invoices::create(pool, Acteur::utilisateur(seeded.admin_user_id), new)
        .await
        .expect("create");
    invoices::validate_invoice(
        pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate");
    sqlx::query("UPDATE invoices SET date = ?, due_date = ? WHERE id = ?")
        .bind(date)
        .bind(due)
        .bind(inv.id)
        .execute(pool)
        .await
        .expect("dates");
    inv.id
}

/// Les cinq factures F1..F5, dans l'ordre de création.
async fn jeu(pool: &MySqlPool) -> (SeededCompany, Vec<i64>) {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    kesh_db::test_fixtures::designate_rounding_account(pool, seeded.company_id)
        .await
        .expect("compte d'arrondi");
    let ids = vec![
        facture(
            pool,
            &seeded,
            "Delta",
            d(2026, 3, 10),
            Some(d(2026, 5, 10)),
            dec!(100),
        )
        .await,
        facture(pool, &seeded, "Alpha", d(2026, 3, 20), None, dec!(300)).await,
        facture(
            pool,
            &seeded,
            "Charlie",
            d(2026, 3, 5),
            Some(d(2026, 4, 10)),
            dec!(200),
        )
        .await,
        facture(
            pool,
            &seeded,
            "Bravo",
            d(2026, 3, 25),
            Some(d(2026, 4, 10)),
            dec!(500),
        )
        .await,
        facture(
            pool,
            &seeded,
            "Echo",
            d(2026, 3, 15),
            Some(d(2026, 6, 10)),
            dec!(400),
        )
        .await,
    ];
    (seeded, ids)
}

fn requete(sort_by: InvoiceSortBy, sort_direction: SortDirection) -> InvoiceListQuery {
    InvoiceListQuery {
        status: Some("validated".into()),
        payment_status: Some(PaymentStatusFilter::Unpaid),
        sort_by,
        sort_direction,
        limit: 100,
        ..Default::default()
    }
}

/// Identifiants du fichier d'export pour ce tri.
async fn export(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    sort_by: InvoiceSortBy,
    sort_direction: SortDirection,
) -> Vec<i64> {
    let (rows, _) = list_for_export(
        pool,
        seeded.company_id,
        &requete(sort_by, sort_direction),
        jour::aujourd_hui_test(),
        100,
    )
    .await
    .expect("export");
    rows.iter().map(|r| r.id).collect()
}

/// Rangs (1 = première créée) traduits en identifiants.
fn rangs(ids: &[i64], r: [usize; 5]) -> Vec<i64> {
    r.iter().map(|k| ids[k - 1]).collect()
}

/// Ce que produiraient les défauts visés : ordre par défaut de la requête
/// (`Date` décroissant), identifiant croissant et décroissant, ancien ordre de
/// l'export (échéance croissante, NULL en dernier, identifiant croissant).
fn ordres_fautifs(ids: &[i64]) -> Vec<Vec<i64>> {
    vec![
        rangs(ids, [4, 2, 5, 1, 3]),
        rangs(ids, [1, 2, 3, 4, 5]),
        rangs(ids, [5, 4, 3, 2, 1]),
        rangs(ids, [3, 4, 1, 5, 2]),
    ]
}

#[sqlx::test(migrations = "./test-schema")]
async fn export_suit_le_tri_contact_desc(pool: MySqlPool) {
    let (seeded, ids) = jeu(&pool).await;
    let attendu = rangs(&ids, [5, 1, 3, 4, 2]); // Echo, Delta, Charlie, Bravo, Alpha
    for fautif in ordres_fautifs(&ids) {
        assert_ne!(attendu, fautif);
    }
    let obtenu = export(
        &pool,
        &seeded,
        InvoiceSortBy::ContactName,
        SortDirection::Desc,
    )
    .await;
    assert_eq!(obtenu, attendu);
}

#[sqlx::test(migrations = "./test-schema")]
async fn export_suit_le_tri_total_ttc(pool: MySqlPool) {
    let (seeded, ids) = jeu(&pool).await;
    let attendu = rangs(&ids, [4, 5, 2, 3, 1]); // HT 500, 400, 300, 200, 100
    for fautif in ordres_fautifs(&ids) {
        assert_ne!(attendu, fautif);
    }
    let obtenu = export(&pool, &seeded, InvoiceSortBy::TotalTtc, SortDirection::Desc).await;
    assert_eq!(obtenu, attendu);
}

#[sqlx::test(migrations = "./test-schema")]
async fn export_suit_le_tri_date(pool: MySqlPool) {
    let (seeded, ids) = jeu(&pool).await;
    let attendu = rangs(&ids, [3, 1, 5, 2, 4]); // 03-05, 03-10, 03-15, 03-20, 03-25
    for fautif in ordres_fautifs(&ids) {
        assert_ne!(attendu, fautif);
    }
    let obtenu = export(&pool, &seeded, InvoiceSortBy::Date, SortDirection::Asc).await;
    assert_eq!(obtenu, attendu);
}

/// Échéance croissante : NULL en dernier (garde M3), égalité F3/F4 par
/// identifiant décroissant (garde M4). Ces deux gardes partagent les mêmes
/// données et la même suite attendue : un seul test les porte (fusion permise
/// par la fiche).
#[sqlx::test(migrations = "./test-schema")]
async fn export_echeance_asc_null_en_dernier_egalites_par_identifiant_decroissant(pool: MySqlPool) {
    let (seeded, ids) = jeu(&pool).await;
    let attendu = rangs(&ids, [4, 3, 1, 5, 2]);
    // Le tri est le défaut de l'export : on se garde de l'identifiant (les deux
    // sens), de « NULL en premier » (M3) et de « égalité par identifiant
    // croissant » (M4).
    for fautif in [
        rangs(&ids, [1, 2, 3, 4, 5]),
        rangs(&ids, [5, 4, 3, 2, 1]),
        rangs(&ids, [2, 4, 3, 1, 5]),
        rangs(&ids, [3, 4, 1, 5, 2]),
    ] {
        assert_ne!(attendu, fautif);
    }
    let obtenu = export(&pool, &seeded, InvoiceSortBy::DueDate, SortDirection::Asc).await;
    assert_eq!(obtenu, attendu);
}

#[sqlx::test(migrations = "./test-schema")]
async fn export_echeance_desc_null_en_dernier(pool: MySqlPool) {
    let (seeded, ids) = jeu(&pool).await;
    let attendu = rangs(&ids, [5, 1, 4, 3, 2]);
    for fautif in ordres_fautifs(&ids) {
        assert_ne!(attendu, fautif);
    }
    let obtenu = export(&pool, &seeded, InvoiceSortBy::DueDate, SortDirection::Desc).await;
    assert_eq!(obtenu, attendu);
}

/// Parité avec la liste, six tris, deux sens. ⚠️ Compare deux sorties du même
/// helper : ne prouve que l'appel du helper par l'export, jamais une propriété
/// de l'ordre (les tests à suite littérale s'en chargent).
#[sqlx::test(migrations = "./test-schema")]
async fn export_meme_ordre_que_la_liste(pool: MySqlPool) {
    let (seeded, ids) = jeu(&pool).await;
    let mut cas = 0;
    for sort_by in [
        InvoiceSortBy::Date,
        InvoiceSortBy::DueDate,
        InvoiceSortBy::TotalAmount,
        InvoiceSortBy::TotalTtc,
        InvoiceSortBy::ContactName,
        InvoiceSortBy::CreatedAt,
    ] {
        for sens in [SortDirection::Asc, SortDirection::Desc] {
            let page = list_by_company_paginated(
                &pool,
                seeded.company_id,
                requete(sort_by, sens),
                jour::aujourd_hui_test(),
            )
            .await
            .expect("liste");
            let liste: Vec<i64> = page.items.iter().map(|r| r.id).collect();
            assert_eq!(liste.len(), ids.len());
            assert_eq!(
                export(&pool, &seeded, sort_by, sens).await,
                liste,
                "{sort_by:?} {sens:?}"
            );
            cas += 1;
        }
    }
    assert_eq!(cas, 12);
}
