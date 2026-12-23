//! Tests d'intégration de la balance âgée débiteurs (Story 21-7).
//!
//! Vérifie : ventilation par bucket ET aux frontières (30/31, 60/61, 90/91),
//! réconciliation (Σ buckets = total ligne ; Σ lignes = total général),
//! parité TTC au centime avec le pied Rust (Story 85-3), scoping
//! multi-tenant, invariant D10 (facture suspendue INCLUSE), exclusion des
//! factures payées / brouillons, et `due_date NULL` → « Non échu ».
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test).

/// Story 35-5a0 — la date du jour de l'horloge de test.
#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

use chrono::{Duration, NaiveDate};
use kesh_db::entities::Acteur;
/// Le TTC Rust d'une pièce `per_line` (les montages de ce fichier) : le pied de
/// `kesh-core` (Story 85-3 ; avant elle, `vat::invoice_total_ttc`).
fn invoice_total_ttc(lines: impl IntoIterator<Item = (Decimal, Decimal)>) -> Decimal {
    use kesh_core::accounting::pied::{ArrondiPied, LignePied, pied};
    pied(
        &lines
            .into_iter()
            .map(|(m, t)| LignePied::net(m, t))
            .collect::<Vec<_>>(),
        kesh_core::accounting::VatRounding::PerLine,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .expect("pied")
    .total
}
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::{NewCreditNote, NewInvoice, NewInvoiceLine, SettlementChoice};
use kesh_db::repositories::invoices::ValidatedInvoice;
use kesh_db::repositories::{contacts, credit_notes, invoice_settlements_write, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use kesh_report::aged_receivables::{generate, generate_for_contact};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

/// Date d'arrêté fixe (indépendante de l'horloge) pour des buckets déterministes.
fn as_of() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 7, 20).unwrap()
}

fn days_before(n: i64) -> NaiveDate {
    as_of() - Duration::days(n)
}

async fn mk_contact(pool: &MySqlPool, seeded: &SeededCompany, name: &str) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: name.into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
        },
    )
    .await
    .expect("create contact")
    .id
}

/// Crée une facture 1 ligne (quantité 1) et la valide. Retourne la facture validée.
async fn mk_validated(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    contact_id: i64,
    due_date: Option<NaiveDate>,
    vat_rate: Decimal,
    amount: Decimal,
) -> ValidatedInvoice {
    // date facture = échéance (ou as_of si pas d'échéance) — toujours dans la FY 2020-2030.
    let date = due_date.unwrap_or_else(as_of);
    let (inv, _lines) = invoices::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id,
            date,
            due_date,
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: amount,
                vat_rate,
            }],
        },
    )
    .await
    .expect("create invoice");
    invoices::validate_invoice(
        pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate invoice")
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_buckets_reconciliation_and_parity(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let beta = mk_contact(&pool, &seeded, "Beta SA").await;

    // Alpha — postes ouverts couvrant chaque bucket ET chaque frontière.
    let z = Decimal::ZERO;
    // Non échu : échéance = as_of (days 0) + échéance NULL.
    mk_validated(&pool, &seeded, alpha, Some(as_of()), z, dec!(100)).await;
    mk_validated(&pool, &seeded, alpha, None, z, dec!(10)).await;
    // 1-30 : frontières days 1 et 30.
    mk_validated(&pool, &seeded, alpha, Some(days_before(1)), z, dec!(200)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(30)), z, dec!(5)).await;
    // 31-60 : frontières days 31 et 60.
    mk_validated(&pool, &seeded, alpha, Some(days_before(31)), z, dec!(300)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(60)), z, dec!(7)).await;
    // 61-90 : frontières days 61 et 90.
    mk_validated(&pool, &seeded, alpha, Some(days_before(61)), z, dec!(400)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(90)), z, dec!(9)).await;
    // 90+ : days 91 (frontière).
    mk_validated(&pool, &seeded, alpha, Some(days_before(91)), z, dec!(500)).await;
    // 90+ SUSPENDUE (D10 — DOIT rester dans la balance âgée). VAT 8.1 → TTC 1081
    // (prouve que le montant est le TTC, pas le HT).
    let paused = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(100)),
        dec!(8.10),
        dec!(1000),
    )
    .await;
    invoices::set_dunning_pause(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        paused.invoice.id,
        seeded.company_id,
        paused.invoice.version,
        true,
        Some("litige".into()),
    )
    .await
    .expect("pause");

    // Beta — uniquement une payée + un brouillon → Beta ne doit PAS apparaître.
    let paid = mk_validated(&pool, &seeded, beta, Some(days_before(50)), z, dec!(999)).await;
    // ⚠️ `UPDATE` brut, et non `settle_invoice` : ce test porte sur ce que la
    // BALANCE ÂGÉE exclut — il a besoin d'« une facture dont `paid_at` est
    // posé », pas d'un règlement comptable complet. Depuis la Story 24-3
    // (#372), `mark_as_paid` n'existe plus ; y substituer la machinerie de
    // règlement (plan comptable, écriture de vente, exercice ouvert) coupleraient
    // ce test à des changements sans rapport avec ce qu'il mesure.
    sqlx::query("UPDATE invoices SET paid_at = ? WHERE id = ?")
        .bind(as_of().and_hms_opt(12, 0, 0).unwrap())
        .bind(paid.invoice.id)
        .execute(&pool)
        .await
        .expect("montage : pose de paid_at");
    // Brouillon (créé, non validé) → exclu.
    invoices::create(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id: beta,
            date: as_of(),
            due_date: Some(days_before(40)),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Brouillon".into(),
                quantity: dec!(1),
                unit_price: dec!(888),
                vat_rate: z,
            }],
        },
    )
    .await
    .expect("create draft");

    let report = generate(&pool, seeded.company_id, as_of()).await.unwrap();

    // Beta exclue (payée + brouillon) → seule Alpha apparaît.
    assert_eq!(report.rows.len(), 1, "seule Alpha a des postes ouverts");
    let row = &report.rows[0];
    assert_eq!(row.contact_name, "Alpha SA");

    // Ventilation par bucket (frontières incluses).
    assert_eq!(
        row.buckets.not_due,
        dec!(110),
        "Non échu = 100 (as_of) + 10 (NULL)"
    );
    assert_eq!(
        row.buckets.days_1_to_30,
        dec!(205),
        "1-30 = 200 (j1) + 5 (j30)"
    );
    assert_eq!(
        row.buckets.days_31_to_60,
        dec!(307),
        "31-60 = 300 (j31) + 7 (j60)"
    );
    assert_eq!(
        row.buckets.days_61_to_90,
        dec!(409),
        "61-90 = 400 (j61) + 9 (j90)"
    );
    assert_eq!(
        row.buckets.days_over_90,
        dec!(1581),
        "90+ = 500 (j91) + 1081 (suspendue TTC, D10)"
    );

    // Réconciliation par ligne : Σ buckets = total.
    let sum = row.buckets.not_due
        + row.buckets.days_1_to_30
        + row.buckets.days_31_to_60
        + row.buckets.days_61_to_90
        + row.buckets.days_over_90;
    assert_eq!(sum, row.buckets.total, "réconciliation ligne");
    assert_eq!(row.buckets.total, dec!(2612));

    // Réconciliation générale : totals = Σ lignes (une seule ici).
    assert_eq!(report.totals.total, dec!(2612));
    assert_eq!(report.totals.not_due, dec!(110));
    assert_eq!(report.totals.days_over_90, dec!(1581));

    // Parité TTC : le total = Σ invoice_total_ttc des postes ouverts d'Alpha.
    // (La ligne suspendue TTC 1081 prouve que c'est le TTC, pas le HT 1000.)
    let expected_ttc: Decimal = [
        (dec!(100), z),
        (dec!(10), z),
        (dec!(200), z),
        (dec!(5), z),
        (dec!(300), z),
        (dec!(7), z),
        (dec!(400), z),
        (dec!(9), z),
        (dec!(500), z),
        (dec!(1000), dec!(8.10)),
    ]
    .into_iter()
    .map(|(amt, rate)| invoice_total_ttc(std::iter::once((amt, rate))))
    .sum();
    assert_eq!(report.totals.total, expected_ttc, "parité TTC helper Rust");
}

/// Scoping multi-tenant au niveau unitaire : `generate` filtre par `company_id`
/// (le poste ouvert d'une company n'apparaît que dans SON rapport). La vraie
/// isolation à deux companies réelles (via l'API + JWT) est couverte par le test
/// E2E backend `aged_receivables_e2e.rs` (AC19) — ici une facture validée exige
/// une écriture (`chk_invoices_validated_has_je`), on prouve donc le filtre
/// `WHERE company_id = ?` en interrogeant un autre `company_id`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_scoping_filters_by_company(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(10)),
        Decimal::ZERO,
        dec!(300),
    )
    .await;

    // Rapport de la company seedée : uniquement Alpha.
    let report_a = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert_eq!(report_a.rows.len(), 1);
    assert_eq!(report_a.rows[0].contact_name, "Alpha SA");
    assert_eq!(report_a.totals.total, dec!(300));

    // Un AUTRE company_id ne voit rien de la company seedée (WHERE company_id).
    let other = generate(&pool, seeded.company_id + 99_999, as_of())
        .await
        .unwrap();
    assert!(
        other.rows.is_empty(),
        "un autre company_id ne voit pas les postes de A"
    );
    assert_eq!(other.totals.total, Decimal::ZERO);
}

/// Une échéance dans le FUTUR (due_date > as_of, `DATEDIFF` négatif) tombe dans
/// « Non échu » — au même titre que `due_date = as_of` ou `due_date NULL`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_future_due_date_is_not_due(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let c = mk_contact(&pool, &seeded, "Futur SA").await;
    // Échéance 10 jours APRÈS la date d'arrêté.
    let future = as_of() + Duration::days(10);
    mk_validated(&pool, &seeded, c, Some(future), Decimal::ZERO, dec!(250)).await;

    let report = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert_eq!(report.rows.len(), 1);
    let row = &report.rows[0];
    assert_eq!(row.buckets.not_due, dec!(250), "échéance future = Non échu");
    assert_eq!(row.buckets.days_1_to_30, Decimal::ZERO);
    assert_eq!(row.buckets.days_over_90, Decimal::ZERO);
    assert_eq!(row.buckets.total, dec!(250));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_empty_when_no_open_items(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let report = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert!(report.rows.is_empty());
    assert_eq!(report.totals.total, Decimal::ZERO);
    assert_eq!(report.totals.not_due, Decimal::ZERO);
    assert_eq!(report.as_of, as_of());
}

// ─── Story 25-4-b1 (#416) — la balance âgée somme le RESTE DÛ ─────────────────

async fn settle(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    invoice_id: i64,
    amount: Decimal,
    on: NaiveDate,
) {
    // Story 34-5 (#951) : le règlement exige la version courante de la facture.
    let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(pool)
        .await
        .expect("version de la facture");
    invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        invoice_id,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        amount,
        on,
        version,
    )
    .await
    .expect("règlement");
}

/// Solde du compte débiteurs au grand livre, pour la société.
async fn receivable_balance(pool: &MySqlPool, seeded: &SeededCompany) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit) - SUM(l.credit), 0) FROM journal_entry_lines l \
         INNER JOIN journal_entries e ON e.id = l.entry_id \
         WHERE e.company_id = ? AND l.account_id = ?",
    )
    .bind(seeded.company_id)
    .bind(seeded.accounts["1100"])
    .fetch_one(pool)
    .await
    .expect("solde 1100")
}

/// AC 3 — une facture de 1 081.— (1 000.— à 8,1 %) réglée de 900.— pèse **181.—**
/// dans sa tranche, pas 1 081.—.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_uses_amount_due_not_ttc(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let v = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(45)),
        dec!(8.10),
        dec!(1000.00),
    )
    .await;
    settle(&pool, &seeded, v.invoice.id, dec!(900.00), days_before(40)).await;

    let r = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert_eq!(r.rows.len(), 1);
    assert_eq!(
        r.rows[0].buckets.days_31_to_60,
        dec!(181.00),
        "reste dû, pas le TTC"
    );
    assert_eq!(r.rows[0].buckets.total, dec!(181.00));
    assert_eq!(r.totals.total, dec!(181.00));
}

/// AC 3 — ⛔ un règlement partiel ne rajeunit pas la créance : la tranche suit
/// l'échéance de la facture, pas la date du règlement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_partial_payment_keeps_original_bucket(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let v = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(100)),
        dec!(8.10),
        dec!(100.00),
    )
    .await;
    // Réglé en partie HIER : la créance restante reste à plus de 90 jours.
    settle(&pool, &seeded, v.invoice.id, dec!(8.10), days_before(1)).await;

    let r = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    let b = &r.rows[0].buckets;
    assert_eq!(b.days_over_90, dec!(100.00));
    assert_eq!(
        b.not_due + b.days_1_to_30 + b.days_31_to_60 + b.days_61_to_90,
        Decimal::ZERO
    );
}

/// AC 5 — ⛔ le total de la balance âgée égale le solde du compte débiteurs au
/// grand livre, **dans la règle** : compte mû seulement par les ventes,
/// règlements clients et avoirs de factures validées, datés au plus tard à
/// `as_of`. Quatre états vivants : sans règlement, réglée en partie, soldée,
/// créditée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_total_matches_receivable_ledger(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let beta = mk_contact(&pool, &seeded, "Beta SA").await;

    let _open = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(20)),
        dec!(8.10),
        dec!(500.00),
    )
    .await;
    let partial = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(70)),
        dec!(2.60),
        dec!(333.33),
    )
    .await;
    settle(
        &pool,
        &seeded,
        partial.invoice.id,
        dec!(100.00),
        days_before(10),
    )
    .await;
    let paid = mk_validated(
        &pool,
        &seeded,
        beta,
        Some(days_before(30)),
        dec!(8.10),
        dec!(200.00),
    )
    .await;
    settle(
        &pool,
        &seeded,
        paid.invoice.id,
        dec!(216.20),
        days_before(5),
    )
    .await;
    let credited = mk_validated(
        &pool,
        &seeded,
        beta,
        Some(days_before(15)),
        dec!(8.10),
        dec!(50.00),
    )
    .await;
    credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: credited.invoice.id,
            date: days_before(2),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("avoir");

    let r = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    let ledger = receivable_balance(&pool, &seeded).await;
    // 540.50 + (341.996… arrondi par ligne : 333.33 + 8.67 = 342.00) − 100 = 782.50
    assert_eq!(
        ledger,
        dec!(782.50),
        "anti-vacuité : le grand livre porte les quatre états"
    );
    assert_eq!(r.totals.total, ledger, "balance âgée = compte débiteurs");
}

/// AC 4 — ⛔ un trop-perçu hérité qui COMPENSE une facture ouverte du même
/// contact ne fait pas disparaître le contact : la relance de la facture
/// ouverte reste visible, le négatif apparaît dans sa tranche.
///
/// L'état est inatteignable par l'application (le trop-perçu est refusé à
/// l'écriture) ; il est fabriqué comme le porteraient des données héritées :
/// un règlement réel, passé sur une facture « parking » d'un autre contact
/// qui peut l'absorber, puis rattaché en SQL à la facture cible.
///
/// Revue de code 25-4-b1, passe 1 : avec `HAVING total <> 0`, Alpha
/// (108.10 − 108.10 = 0) sortait du résultat.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_compensating_legacy_overpayment_keeps_the_contact(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let beta = mk_contact(&pool, &seeded, "Beta SA").await;

    // Alpha : 108.10 ouverte, en retard de 20 jours…
    let _open = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(20)),
        dec!(8.10),
        dec!(100.00),
    )
    .await;
    // … et 54.05 qui portera un règlement hérité de 162.15 → reste −108.10.
    let target = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(70)),
        dec!(8.10),
        dec!(50.00),
    )
    .await;
    // Parking : 216.20 chez Beta, réglée en partie (162.15) — paid_at reste NULL.
    let parking = mk_validated(
        &pool,
        &seeded,
        beta,
        Some(days_before(10)),
        dec!(8.10),
        dec!(200.00),
    )
    .await;
    settle(
        &pool,
        &seeded,
        parking.invoice.id,
        dec!(162.15),
        days_before(5),
    )
    .await;
    sqlx::query("UPDATE invoice_settlements SET invoice_id = ? WHERE invoice_id = ?")
        .bind(target.invoice.id)
        .bind(parking.invoice.id)
        .execute(&pool)
        .await
        .expect("rattacher le règlement hérité");

    let r = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    let a = r
        .rows
        .iter()
        .find(|row| row.contact_id == alpha)
        .expect("Alpha ne doit pas disparaître : sa facture ouverte est due");
    assert_eq!(a.buckets.days_1_to_30, dec!(108.10), "relance due visible");
    assert_eq!(a.buckets.days_61_to_90, dec!(-108.10), "négatif non écrêté");
    assert_eq!(a.buckets.total, Decimal::ZERO);
    let b = r
        .rows
        .iter()
        .find(|row| row.contact_id == beta)
        .expect("Beta");
    assert_eq!(b.buckets.total, dec!(216.20), "parking : tout redevient dû");
}

/// Revue de code 25-4-b1, passe 1 — un règlement ANNULÉ ne compte plus : la
/// facture repèse son TTC entier dans sa tranche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_cancelled_settlement_no_longer_counts(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let v = mk_validated(
        &pool,
        &seeded,
        alpha,
        Some(days_before(45)),
        dec!(8.10),
        dec!(1000.00),
    )
    .await;
    settle(&pool, &seeded, v.invoice.id, dec!(900.00), days_before(40)).await;
    // Témoin : avant l'annulation, la tranche porte le reste dû.
    let avant = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert_eq!(avant.rows[0].buckets.days_31_to_60, dec!(181.00));

    let settlement_id: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(v.invoice.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    invoice_settlements_write::cancel_settlement(
        &pool,
        kesh_db::entities::audit_log::Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        v.invoice.id,
        settlement_id,
    )
    .await
    .expect("annulation du règlement");

    let r = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert_eq!(r.rows[0].buckets.days_31_to_60, dec!(1081.00));
    assert_eq!(r.totals.total, dec!(1081.00));
}

// ─── Story 72-1 (#2083) — la balance âgée d'un seul contact (D1) ─────────────

/// AC 1 (72-1) — `generate_for_contact` rend, pour chaque contact, **exactement**
/// la ligne de `generate` (six montants, `==` sur `AgedBucket`) : dix factures
/// d'Alpha (non échue, frontières 30/31, 60/61, 90/91, payée en partie, sans
/// échéance, suspendue aux rappels), deux de Beta, et Gamma dont la seule facture
/// est payée — qui n'a pas de ligne dans la balance âgée et rend un `AgedBucket`
/// à zéro. *Mutation M2 (filtre `c.id = ?` retiré : Alpha recevrait la somme des
/// trois contacts).*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_generate_for_contact_is_the_contact_line(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let beta = mk_contact(&pool, &seeded, "Beta SA").await;
    let gamma = mk_contact(&pool, &seeded, "Gamma SA").await;
    let z = Decimal::ZERO;

    mk_validated(&pool, &seeded, alpha, Some(as_of()), z, dec!(100)).await;
    mk_validated(&pool, &seeded, alpha, None, z, dec!(10)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(30)), z, dec!(20)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(31)), z, dec!(30)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(60)), z, dec!(40)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(61)), z, dec!(50)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(90)), z, dec!(60)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(91)), z, dec!(70)).await;
    let partial = mk_validated(&pool, &seeded, alpha, Some(days_before(15)), z, dec!(80)).await;
    settle(&pool, &seeded, partial.invoice.id, dec!(30), days_before(5)).await;
    let paused = mk_validated(&pool, &seeded, alpha, Some(days_before(120)), z, dec!(90)).await;
    invoices::set_dunning_pause(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        paused.invoice.id,
        seeded.company_id,
        paused.invoice.version,
        true,
        Some("litige".into()),
    )
    .await
    .expect("pause");

    mk_validated(&pool, &seeded, beta, Some(days_before(45)), z, dec!(500)).await;
    mk_validated(&pool, &seeded, beta, Some(days_before(2)), z, dec!(5)).await;

    let paid = mk_validated(&pool, &seeded, gamma, Some(days_before(10)), z, dec!(25)).await;
    settle(&pool, &seeded, paid.invoice.id, dec!(25), days_before(3)).await;

    let report = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    assert_eq!(report.rows.len(), 2, "Alpha et Beta ; Gamma n'a rien dû");

    for contact in [alpha, beta] {
        let line = report
            .rows
            .iter()
            .find(|r| r.contact_id == contact)
            .expect("ligne du contact")
            .buckets
            .clone();
        let one = generate_for_contact(&pool, seeded.company_id, contact, as_of())
            .await
            .unwrap();
        assert_eq!(
            one, line,
            "contact {contact} : même ligne que la balance âgée"
        );
    }
    // Anti-vacuité : Alpha porte bien ses dix factures, ventilées.
    let a = generate_for_contact(&pool, seeded.company_id, alpha, as_of())
        .await
        .unwrap();
    assert_eq!(a.not_due, dec!(110));
    assert_eq!(a.days_1_to_30, dec!(70), "20 (j30) + 50 (reste de 80, j15)");
    assert_eq!(a.days_31_to_60, dec!(70));
    assert_eq!(a.days_61_to_90, dec!(110));
    assert_eq!(a.days_over_90, dec!(160));
    assert_eq!(a.total, dec!(520));

    let g = generate_for_contact(&pool, seeded.company_id, gamma, as_of())
        .await
        .unwrap();
    assert_eq!(g.total, Decimal::ZERO, "un client à jour montre zéro");
    assert_eq!(g.not_due, Decimal::ZERO);
    assert_eq!(g.days_over_90, Decimal::ZERO);
    // Un contact d'une autre société : zéro, jamais la ligne d'Alpha.
    let other = generate_for_contact(&pool, seeded.company_id + 99_999, alpha, as_of())
        .await
        .unwrap();
    assert_eq!(other.total, Decimal::ZERO);
}

/// AC 17 (72-1) — l'export CSV de la balance âgée reste identique **à l'octet**
/// sur un jeu figé. Littéral relevé sur le code d'avant la 72-1 (`5170161d5`) :
/// le refactor de `generate` (requête à filtre facultatif) ne doit rien y changer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aged_csv_is_byte_identical_on_a_frozen_set(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let alpha = mk_contact(&pool, &seeded, "Alpha SA").await;
    let beta = mk_contact(&pool, &seeded, "Beta SA").await;
    let z = Decimal::ZERO;
    mk_validated(&pool, &seeded, alpha, Some(as_of()), z, dec!(100)).await;
    mk_validated(&pool, &seeded, alpha, Some(days_before(45)), z, dec!(30.50)).await;
    mk_validated(
        &pool,
        &seeded,
        beta,
        Some(days_before(95)),
        dec!(8.10),
        dec!(200),
    )
    .await;
    mk_validated(&pool, &seeded, beta, None, z, dec!(12.25)).await;

    let report = generate(&pool, seeded.company_id, as_of()).await.unwrap();
    let mut buf = Vec::new();
    kesh_report::render_aged_receivables_csv(&report, &mut buf).unwrap();
    let csv = String::from_utf8(buf).unwrap();
    assert_eq!(csv, CSV_FIGE, "CSV de la balance âgée changé : {csv:?}");
}

const CSV_FIGE: &str = "\u{feff}Contact;Non échu;1-30;31-60;61-90;90+;Total\r\n\
Alpha SA;100.00;0.00;30.50;0.00;0.00;130.50\r\n\
Beta SA;12.25;0.00;0.00;0.00;216.20;228.45\r\n\
Total général;112.25;0.00;30.50;0.00;216.20;358.95\r\n";
