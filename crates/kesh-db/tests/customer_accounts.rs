//! Story 72-1 (#2083) — les lectures SQL du dépôt `customer_accounts` : les
//! pièces de la chronologie (natures, signes, dates), les frais non encaissés
//! d'une facture ouverte et l'ordre d'imputation de la liste.
//!
//! Ce que le dépôt ne sait pas dire (les statuts, `totalToClaim`, l'isolement par
//! jeton) se teste au service et à la route (`kesh-api/tests/customer_account_e2e.rs`).
//! Montants et noms inventés.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

use chrono::{NaiveDate, NaiveDateTime};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::{
    NewCreditNote, NewInvoice, NewInvoiceLine, SettlementChoice, SettlementWriteOffNature,
};
use kesh_db::repositories::customer_accounts::{self, ChronologyKind, ChronologyRow};
use kesh_db::repositories::{contacts, credit_notes, invoice_settlements_write, invoices};
use kesh_db::test_fixtures::{SeededCompany, designate_rounding_account, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn jour(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

fn instant(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
}

/// La société du seed, ses trois natures de solde sur la charge `4000` et un
/// compte d'arrondi (l'arrondi à 5 centimes est actif par défaut).
async fn societe(pool: &MySqlPool) -> SeededCompany {
    let s = seed_accounting_company(pool).await.expect("seed");
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ?, \
         default_bank_fees_account_id = ?, default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(s.accounts["4000"])
    .bind(s.accounts["4000"])
    .bind(s.accounts["4000"])
    .bind(s.company_id)
    .execute(pool)
    .await
    .expect("comptes de nature");
    designate_rounding_account(pool, s.company_id)
        .await
        .expect("compte d'arrondi");
    s
}

async fn client(pool: &MySqlPool, s: &SeededCompany, nom: &str) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewContact {
            company_id: s.company_id,
            contact_type: ContactType::Entreprise,
            name: nom.into(),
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
            vat_number: None,
        },
    )
    .await
    .expect("contact")
    .id
}

/// Une facture d'une ligne au taux zéro, **brouillon**.
async fn brouillon(
    pool: &MySqlPool,
    s: &SeededCompany,
    contact: i64,
    date: NaiveDate,
    due: Option<NaiveDate>,
    montant: Decimal,
) -> i64 {
    invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            company_id: s.company_id,
            contact_id: contact,
            date,
            due_date: due,
            payment_terms: None,
            project_id: None,
            vat_rounding: Default::default(),
            reverse_charge: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: montant,
                vat_rate: Decimal::ZERO,
            }],
        },
    )
    .await
    .expect("facture")
    .0
    .id
}

/// Une facture validée ; rend son identifiant.
async fn facture(
    pool: &MySqlPool,
    s: &SeededCompany,
    contact: i64,
    date: NaiveDate,
    due: Option<NaiveDate>,
    montant: Decimal,
) -> i64 {
    let id = brouillon(pool, s, contact, date, due, montant).await;
    invoices::validate_invoice(pool, s.company_id, id, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("validation");
    id
}

async fn version(pool: &MySqlPool, inv: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn regler(pool: &MySqlPool, s: &SeededCompany, inv: i64, montant: Decimal, le: NaiveDate) {
    let v = version(pool, inv).await;
    invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        s.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: s.accounts["1000"],
        },
        montant,
        le,
        v,
    )
    .await
    .expect("règlement");
}

async fn solder(
    pool: &MySqlPool,
    s: &SeededCompany,
    inv: i64,
    nature: SettlementWriteOffNature,
    le: NaiveDate,
) {
    let v = version(pool, inv).await;
    invoice_settlements_write::write_off_invoice(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        s.company_id,
        inv,
        nature,
        le,
        v,
    )
    .await
    .expect("solde d'un reste");
}

/// Un rappel posé en SQL (le dépôt lit la table, il ne l'écrit pas).
async fn rappel(
    pool: &MySqlPool,
    s: &SeededCompany,
    inv: i64,
    niveau: i16,
    frais: Decimal,
    envoye: &str,
) -> i64 {
    sqlx::query(
        "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, \
         sent_at, channel, subject, body) VALUES (?, ?, ?, ?, ?, 'manual', 'Rappel', 'Corps')",
    )
    .bind(s.company_id)
    .bind(inv)
    .bind(niveau)
    .bind(frais)
    .bind(instant(envoye))
    .execute(pool)
    .await
    .expect("rappel")
    .last_insert_id() as i64
}

async fn annuler_rappel(pool: &MySqlPool, id: i64) {
    sqlx::query("UPDATE invoice_reminders SET cancelled_at = '2026-06-01 10:00:00' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

async fn numero(pool: &MySqlPool, inv: i64) -> String {
    sqlx::query_scalar("SELECT invoice_number FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn de_nature(rows: &[ChronologyRow], kind: ChronologyKind) -> Vec<&ChronologyRow> {
    rows.iter().filter(|r| r.kind == kind).collect()
}

/// AC 5 (part du dépôt) — les pièces lues, par nature et par signe : facture
/// `+TTC`, règlement et solde d'un reste `−amount` (nature servie en snake_case,
/// `bank_fees`), avoir `−TTC` sous son propre numéro, rappel sans montant avec
/// ses frais et son niveau, daté de son **jour suisse** (23 h 30 UTC → le
/// lendemain) ; le rappel annulé et le brouillon absents ; rien d'un autre contact.
/// *Mutations M7, M17b.*
#[sqlx::test(migrations = "./test-schema")]
async fn ac5_les_pieces_lues_par_nature_et_par_signe(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = client(&pool, &s, "Dupont SA").await;
    let autre = client(&pool, &s, "Autre SA").await;

    let f1 = facture(&pool, &s, c, jour(3, 1), Some(jour(3, 31)), dec!(300)).await;
    regler(&pool, &s, f1, dec!(100), jour(3, 5)).await;
    regler(&pool, &s, f1, dec!(200), jour(3, 10)).await;
    let f2 = facture(&pool, &s, c, jour(3, 2), Some(jour(4, 1)), dec!(200)).await;
    regler(&pool, &s, f2, dec!(150), jour(3, 6)).await;
    solder(
        &pool,
        &s,
        f2,
        SettlementWriteOffNature::Discount,
        jour(3, 7),
    )
    .await;
    let f3 = facture(&pool, &s, c, jour(3, 3), Some(jour(4, 2)), dec!(100)).await;
    regler(&pool, &s, f3, dec!(90), jour(3, 8)).await;
    solder(
        &pool,
        &s,
        f3,
        SettlementWriteOffNature::BankFees,
        jour(3, 9),
    )
    .await;
    let f4 = facture(&pool, &s, c, jour(3, 4), Some(jour(4, 3)), dec!(80)).await;
    let avoir = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: f4,
            date: jour(3, 12),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir");
    let f5 = facture(&pool, &s, c, jour(3, 5), Some(jour(4, 4)), dec!(120)).await;
    // 2026-11-20 23:30 UTC = 2026-11-21 00:30 à Zurich (heure d'hiver).
    let r1 = rappel(&pool, &s, f5, 1, dec!(10), "2026-11-20 23:30:00").await;
    let r2 = rappel(&pool, &s, f5, 2, dec!(20), "2026-11-25 10:00:00").await;
    annuler_rappel(&pool, r2).await;
    brouillon(&pool, &s, c, jour(3, 6), None, dec!(777)).await;
    let fx = facture(&pool, &s, autre, jour(3, 1), None, dec!(999)).await;
    rappel(&pool, &s, fx, 1, dec!(10), "2026-04-01 10:00:00").await;

    let rows = customer_accounts::chronology_rows(&pool, s.company_id, c)
        .await
        .expect("lecture");

    let inv = de_nature(&rows, ChronologyKind::Invoice);
    assert_eq!(
        inv.len(),
        5,
        "cinq factures (l'annulée par avoir comprise), sans le brouillon"
    );
    let montants: Vec<(i64, Decimal)> = inv
        .iter()
        .map(|r| (r.document_id, r.amount.unwrap()))
        .collect();
    for (id, m) in [
        (f1, dec!(300)),
        (f2, dec!(200)),
        (f3, dec!(100)),
        (f4, dec!(80)),
        (f5, dec!(120)),
    ] {
        assert!(
            montants.contains(&(id, m)),
            "facture {id} à +{m} : {montants:?}"
        );
    }
    assert!(inv.iter().all(|r| r.invoice_id == r.document_id));
    assert!(
        inv.iter()
            .all(|r| r.number == r.invoice_number && r.number.is_some())
    );

    let reg = de_nature(&rows, ChronologyKind::Settlement);
    let mut reg_m: Vec<Decimal> = reg.iter().map(|r| r.amount.unwrap()).collect();
    reg_m.sort();
    assert_eq!(reg_m, vec![dec!(-200), dec!(-150), dec!(-100), dec!(-90)]);
    assert!(reg.iter().all(|r| r.write_off_nature.is_none()));
    assert!(
        reg.iter().all(|r| r.fee_amount.is_none()),
        "aucune part de frais encaissée"
    );

    let wo = de_nature(&rows, ChronologyKind::WriteOff);
    assert_eq!(wo.len(), 2);
    let d = wo.iter().find(|r| r.invoice_id == f2).unwrap();
    assert_eq!(d.amount, Some(dec!(-50)));
    assert_eq!(d.write_off_nature.as_deref(), Some("discount"));
    let b = wo.iter().find(|r| r.invoice_id == f3).unwrap();
    assert_eq!(b.amount, Some(dec!(-10)));
    assert_eq!(
        b.write_off_nature.as_deref(),
        Some("bank_fees"),
        "snake_case stocké"
    );
    assert_eq!(b.date, jour(3, 9));

    let cn = de_nature(&rows, ChronologyKind::CreditNote);
    assert_eq!(cn.len(), 1);
    assert_eq!(cn[0].document_id, avoir.credit_note.id);
    assert_eq!(cn[0].invoice_id, f4);
    assert_eq!(cn[0].amount, Some(dec!(-80)));
    assert_eq!(
        cn[0].number, avoir.credit_note.credit_note_number,
        "numéro de l'avoir"
    );
    assert_eq!(
        cn[0].invoice_number.as_deref(),
        Some(numero(&pool, f4).await.as_str())
    );
    assert_eq!(cn[0].date, jour(3, 12));

    let rap = de_nature(&rows, ChronologyKind::Reminder);
    assert_eq!(
        rap.len(),
        1,
        "le rappel annulé est absent, celui de l'autre contact aussi"
    );
    assert_eq!(rap[0].document_id, r1);
    assert_eq!(rap[0].amount, None);
    assert_eq!(rap[0].fee_amount, Some(dec!(10.00)));
    assert_eq!(rap[0].level_number, Some(1));
    assert_eq!(rap[0].date, jour(11, 21), "jour suisse de 23 h 30 UTC");

    assert!(
        rows.iter().all(|r| r.invoice_id != fx),
        "rien de l'autre contact"
    );
}

/// AC 8 (part du dépôt) — les frais non encaissés d'une facture ouverte : niveau
/// 1 à 10.00, niveau 2 à 20.00 puis ré-émis à 15.00 (le dernier du niveau fait
/// foi), un rappel annulé à 30.00, une part encaissée de 5.00 : **`20.00`**,
/// écrit à la main. *Mutations M9 (40.00), M10 (25.00).*
#[sqlx::test(migrations = "./test-schema")]
async fn ac8_les_frais_non_encaisses_d_une_facture(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = client(&pool, &s, "Dupont SA").await;
    let f = facture(&pool, &s, c, jour(3, 1), Some(jour(3, 31)), dec!(500)).await;
    rappel(&pool, &s, f, 1, dec!(10.00), "2026-04-10 09:00:00").await;
    rappel(&pool, &s, f, 2, dec!(20.00), "2026-04-20 09:00:00").await;
    rappel(&pool, &s, f, 2, dec!(15.00), "2026-04-21 09:00:00").await;
    let r3 = rappel(&pool, &s, f, 3, dec!(30.00), "2026-04-30 09:00:00").await;
    annuler_rappel(&pool, r3).await;
    regler(&pool, &s, f, dec!(100), jour(5, 2)).await;
    sqlx::query("UPDATE invoice_settlements SET fee_amount = 5.00 WHERE invoice_id = ?")
        .bind(f)
        .execute(&pool)
        .await
        .unwrap();

    let liste = customer_accounts::open_invoices(&pool, s.company_id, c)
        .await
        .expect("lecture");
    assert_eq!(liste.len(), 1);
    let l = &liste[0];
    assert_eq!(l.invoice_id, f);
    assert_eq!(
        l.unpaid_fees.to_string(),
        "20.00",
        "10.00 + 15.00 − 5.00, au centime"
    );
    assert_eq!(l.amount_due, dec!(400));
    assert_eq!(l.settled, dec!(100));
    assert_eq!(l.total_ttc, dec!(500));

    // La part de frais du règlement est servie à sa ligne de chronologie.
    let rows = customer_accounts::chronology_rows(&pool, s.company_id, c)
        .await
        .unwrap();
    let reg = de_nature(&rows, ChronologyKind::Settlement);
    assert_eq!(reg.len(), 1);
    assert_eq!(
        reg[0].fee_amount.map(|f| f.to_string()),
        Some("5.00".to_string())
    );
}

/// AC 20 (part du dépôt) — l'ordre d'imputation de la liste, contre un ordre
/// écrit à la main : insérées F1, F2, F3, F5, F4 ; attendues **F2, F3, F1, F5,
/// F4** (exigibilité `max(date, échéance)`, puis date, puis identifiant).
/// *Mutation M15.*
#[sqlx::test(migrations = "./test-schema")]
async fn ac20_l_ordre_d_imputation_de_la_liste(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = client(&pool, &s, "Dupont SA").await;
    let f1 = facture(&pool, &s, c, jour(3, 10), Some(jour(3, 10)), dec!(10)).await;
    // Échéance antérieure à la date : donnée d'avant #245, posée en SQL.
    sqlx::query("UPDATE invoices SET due_date = '2026-03-01' WHERE id = ?")
        .bind(f1)
        .execute(&pool)
        .await
        .unwrap();
    let f2 = facture(&pool, &s, c, jour(3, 5), None, dec!(20)).await;
    let f3 = facture(&pool, &s, c, jour(2, 20), Some(jour(3, 10)), dec!(30)).await;
    let f5 = facture(&pool, &s, c, jour(2, 1), Some(jour(3, 20)), dec!(50)).await;
    let f4 = facture(&pool, &s, c, jour(2, 1), Some(jour(3, 20)), dec!(40)).await;
    assert!(
        f1 < f2 && f2 < f3 && f3 < f5 && f5 < f4,
        "ordre d'insertion"
    );

    let ordre: Vec<i64> = customer_accounts::open_invoices(&pool, s.company_id, c)
        .await
        .unwrap()
        .iter()
        .map(|l| l.invoice_id)
        .collect();
    assert_eq!(ordre, vec![f2, f3, f1, f5, f4]);
}
