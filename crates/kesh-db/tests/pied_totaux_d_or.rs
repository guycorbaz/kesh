//! Story 85-3 (AC-14) — les **totaux d'or** des pièces `per_line`.
//!
//! Une fixture peuplée par les vrais chemins (factures `per_line` validées,
//! réglées en partie ou en entier, soldées, créditées ; arrondi à 5 centimes ;
//! deux taux ; une ligne à 0 % ; quantités fractionnaires, donc `line_total` à
//! quatre décimales) dont les totaux, restes dus, montant de la QR (le TTC
//! arrondi) et écritures ont été **relevés avant la livraison de 85-3** (étape T0,
//! sur le code de 85-2), puis rejoués après : aucun écart. Le relevé est la
//! constante [`RELEVE_D_OR`], écrite à la main d'après le premier run ; elle ne
//! se « met pas à jour » : un écart est une régression des pièces émises.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test).

#[path = "support/reglement_version.rs"]
mod reglement_version;

use chrono::NaiveDate;
use kesh_core::accounting::VatRounding;
use kesh_db::entities::{
    Acteur, NewCreditNote, NewInvoice, NewInvoiceLine, SettlementChoice, SettlementWriteOffNature,
};
use kesh_db::repositories::invoice_settlements::amount_due;
use kesh_db::repositories::invoices::INVOICE_TTC_SUBQUERY_SQL;
use kesh_db::repositories::{credit_notes, invoice_settlements_write, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;
use std::fmt::Write as _;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// Les lignes communes : (quantité, prix, taux). `1.5 × 3.33 = 4.995` et
/// `2.5 × 7.77 = 19.425` portent un demi-centime ; deux taux et une ligne à 0 %.
const LIGNES: &[(Decimal, Decimal, Decimal)] = &[
    (dec!(1.5), dec!(3.33), dec!(8.10)),
    (dec!(2.5), dec!(7.77), dec!(8.10)),
    (dec!(3), dec!(12.35), dec!(2.60)),
    (dec!(1), dec!(40.00), dec!(0.00)),
    (dec!(0.75), dec!(19.99), dec!(2.60)),
];

async fn societe(pool: &MySqlPool) -> SeededCompany {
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
    kesh_db::test_fixtures::designate_rounding_account(pool, seeded.company_id)
        .await
        .expect("compte d'arrondi");
    seeded
}

async fn contact(pool: &MySqlPool, seeded: &SeededCompany) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client or', TRUE) RETURNING id",
    )
    .bind(seeded.company_id)
    .fetch_one(pool)
    .await
    .expect("contact")
}

/// Une facture `per_line` (explicite : la règle des pièces d'avant 85-3)
/// validée par le vrai chemin.
async fn facture_validee(pool: &MySqlPool, seeded: &SeededCompany, contact_id: i64) -> i64 {
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: VatRounding::PerLine,
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id,
            date: d(2026, 6, 15),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: LIGNES
                .iter()
                .map(|(q, p, r)| NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    revenue_account_id: None,
                    line_type: kesh_db::entities::LineType::Priced,
                    description: "Ligne d'or".into(),
                    quantity: *q,
                    unit_price: *p,
                    vat_rate: *r,
                })
                .collect(),
        },
    )
    .await
    .expect("facture");
    invoices::validate_invoice(
        pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validation");
    inv.id
}

async fn regler(pool: &MySqlPool, seeded: &SeededCompany, inv: i64, montant: Decimal) {
    invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        montant,
        d(2026, 6, 20),
        reglement_version::version_de(pool, inv).await,
    )
    .await
    .expect("règlement");
}

/// Les lignes d'une écriture : `numéro débit crédit`, dans l'ordre d'écriture.
async fn ecriture(pool: &MySqlPool, entry_id: i64) -> String {
    let rows: Vec<(String, Decimal, Decimal)> = sqlx::query_as(
        "SELECT a.number, jel.debit, jel.credit FROM journal_entry_lines jel \
         JOIN accounts a ON a.id = jel.account_id WHERE jel.entry_id = ? ORDER BY jel.id",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .expect("lignes d'écriture");
    rows.iter()
        .map(|(n, dbt, cr)| format!("{n} {dbt} {cr}"))
        .collect::<Vec<_>>()
        .join(" | ")
}

async fn ttc_sql(pool: &MySqlPool, inv: i64) -> Decimal {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
    )))
    .bind(inv)
    .fetch_one(pool)
    .await
    .expect("ttc")
}

/// Le TTC arrondi calculé en Rust — le montant de la QR et du PDF. Relevé à T0 par
/// l'ancien helper (`invoice_total_ttc_rounded`) ; rejoué depuis 85-3 par le pied
/// de la facture (`invoices::pied_de_facture`), le chemin de la QR.
async fn ttc_rust(pool: &MySqlPool, inv: i64) -> Decimal {
    let company_id: i64 = sqlx::query_scalar("SELECT company_id FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .expect("société");
    let (facture, lignes) = invoices::find_by_id_with_lines(pool, company_id, inv)
        .await
        .expect("lecture")
        .expect("facture");
    invoices::pied_de_facture(&facture, &lignes)
        .expect("pied")
        .total
}

async fn entree_facture(pool: &MySqlPool, inv: i64) -> i64 {
    sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .expect("écriture de vente")
}

/// Le relevé fait à l'étape T0, sur le code de 85-2 (avant tout changement).
/// Relevé le 2026-12-11, journal `e853/t0-or.log`.
const RELEVE_D_OR: &str = "\
A ttc_sql=119.8000 ttc_rust=119.8000 arrondi=0.0175 du=69.8000 vente=[1100 119.8000 0.0000 | 3000 0.0000 116.4625 | 2000 0.0000 1.3500 | 2000 0.0000 1.9700 | 6940 0.0000 0.0175]
B ttc_sql=119.8000 ttc_rust=119.8000 arrondi=0.0175 du=0.0000 vente=[1100 119.8000 0.0000 | 3000 0.0000 116.4625 | 2000 0.0000 1.3500 | 2000 0.0000 1.9700 | 6940 0.0000 0.0175]
C ttc_sql=119.8000 ttc_rust=119.8000 arrondi=0.0175 du=0.0000 vente=[1100 119.8000 0.0000 | 3000 0.0000 116.4625 | 2000 0.0000 1.3500 | 2000 0.0000 1.9700 | 6940 0.0000 0.0175]
D ttc_sql=119.8000 ttc_rust=119.8000 arrondi=0.0175 du=0.0000 vente=[1100 119.8000 0.0000 | 3000 0.0000 116.4625 | 2000 0.0000 1.3500 | 2000 0.0000 1.9700 | 6940 0.0000 0.0175]
avoir ttc=119.8000 ecriture=[1100 0.0000 119.8000 | 3000 116.4625 0.0000 | 2000 1.3500 0.0000 | 2000 1.9700 0.0000 | 6940 0.0175 0.0000]
solde ecriture=[4000 97.0400 0.0000 | 2000 1.6400 0.0000 | 2000 1.1200 0.0000 | 1100 0.0000 99.8000]
";

#[sqlx::test(migrations = "./test-schema")]
async fn les_pieces_per_line_gardent_leurs_totaux_d_or(pool: MySqlPool) {
    let seeded = societe(&pool).await;
    let c = contact(&pool, &seeded).await;
    let mut releve = String::new();

    // A — validée, réglée en partie.
    let a = facture_validee(&pool, &seeded, c).await;
    regler(&pool, &seeded, a, dec!(50.00)).await;
    // B — validée, réglée en entier.
    let b = facture_validee(&pool, &seeded, c).await;
    let du_b = amount_due(&pool, b).await.unwrap();
    regler(&pool, &seeded, b, du_b).await;
    // C — validée, créditée en entier.
    let cc = facture_validee(&pool, &seeded, c).await;
    let avoir = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: cc,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("avoir");
    // D — validée, réglée en partie, puis soldée par un escompte.
    let dd = facture_validee(&pool, &seeded, c).await;
    regler(&pool, &seeded, dd, dec!(20.00)).await;
    let solde = invoice_settlements_write::write_off_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        dd,
        SettlementWriteOffNature::Discount,
        d(2026, 6, 25),
        reglement_version::version_de(&pool, dd).await,
    )
    .await
    .expect("solde");

    for (nom, inv) in [("A", a), ("B", b), ("C", cc), ("D", dd)] {
        let arrondi: Decimal =
            sqlx::query_scalar("SELECT rounding_amount FROM invoices WHERE id = ?")
                .bind(inv)
                .fetch_one(&pool)
                .await
                .unwrap();
        writeln!(
            releve,
            "{nom} ttc_sql={} ttc_rust={} arrondi={arrondi} du={} vente=[{}]",
            ttc_sql(&pool, inv).await,
            ttc_rust(&pool, inv).await,
            amount_due(&pool, inv).await.unwrap(),
            ecriture(&pool, entree_facture(&pool, inv).await).await,
        )
        .unwrap();
    }
    let (avoirs, _) = credit_notes::list(&pool, seeded.company_id, 10, 0)
        .await
        .expect("liste des avoirs");
    let ttc_avoir = avoirs
        .iter()
        .find(|x| x.credit_note.id == avoir.credit_note.id)
        .expect("avoir listé")
        .total_ttc;
    writeln!(
        releve,
        "avoir ttc={ttc_avoir} ecriture=[{}]",
        ecriture(&pool, avoir.credit_note.journal_entry_id.expect("écriture")).await
    )
    .unwrap();
    writeln!(
        releve,
        "solde ecriture=[{}]",
        ecriture(&pool, solde.journal_entry_id).await
    )
    .unwrap();

    println!("RELEVÉ D'OR :\n{releve}");
    assert_eq!(releve, RELEVE_D_OR, "totaux d'or des pièces per_line");
}

/// Story 85-3 (AC-11, M6) — une facture `per_rate` dont la TVA par taux (0.81)
/// diffère d'un centime de la somme par ligne (0.80) : son avoir et son solde
/// retrouvent la TVA de l'écriture de vente (projection du pied, règle de la
/// facture) et sont émis **sans** `SALE_VAT_NOT_FOUND` ; l'avoir contre-passe
/// 0.81, le solde total corrige 0.81.
#[sqlx::test(migrations = "./test-schema")]
async fn per_rate_avoir_et_solde_sans_refus(pool: MySqlPool) {
    let seeded = societe(&pool).await;
    let c = contact(&pool, &seeded).await;
    let piece = |pool: MySqlPool, seeded_company: i64, admin: i64| async move {
        let (inv, _) = invoices::create(
            &pool,
            Acteur::utilisateur(admin),
            NewInvoice {
                vat_rounding: VatRounding::PerRate,
                reverse_charge: None,
                company_id: seeded_company,
                contact_id: c,
                date: d(2026, 6, 15),
                due_date: None,
                payment_terms: None,
                project_id: None,
                lines: (0..2)
                    .map(|_| NewInvoiceLine {
                        vat_code_id: None,
                        price_type: Default::default(),
                        revenue_account_id: None,
                        line_type: kesh_db::entities::LineType::Priced,
                        description: "Demi-centime".into(),
                        quantity: dec!(1),
                        unit_price: dec!(4.995),
                        vat_rate: dec!(8.10),
                    })
                    .collect(),
            },
        )
        .await
        .expect("facture");
        let v =
            invoices::validate_invoice(&pool, seeded_company, inv.id, Acteur::utilisateur(admin))
                .await
                .expect("validation");
        (inv.id, v)
    };

    // L'avoir.
    let (a, va) = piece(pool.clone(), seeded.company_id, seeded.admin_user_id).await;
    let tva_vente: Decimal = va
        .journal_entry
        .lines
        .iter()
        .filter(|l| l.account_id == seeded.accounts["2000"])
        .map(|l| l.credit)
        .sum();
    assert_eq!(tva_vente, dec!(0.81), "la vente écrit la TVA du taux");
    let avoir = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: a,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("avoir d'une facture per_rate : aucun refus");
    let tva_avoir: Decimal = avoir
        .journal_entry
        .lines
        .iter()
        .filter(|l| l.account_id == seeded.accounts["2000"])
        .map(|l| l.debit)
        .sum();
    assert_eq!(tva_avoir, dec!(0.81));
    assert_eq!(amount_due(&pool, a).await.unwrap(), Decimal::ZERO);

    // Le solde (escompte du tout).
    let (b, _) = piece(pool.clone(), seeded.company_id, seeded.admin_user_id).await;
    let solde = invoice_settlements_write::write_off_invoice(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        b,
        SettlementWriteOffNature::Discount,
        d(2026, 6, 25),
        reglement_version::version_de(&pool, b).await,
    )
    .await
    .expect("solde d'une facture per_rate : aucun refus");
    let lignes = ecriture(&pool, solde.journal_entry_id).await;
    assert!(
        lignes.contains("2000 0.8100 0.0000"),
        "TVA corrigée : {lignes}"
    );
}
