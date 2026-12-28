//! Story 41-3 (AC2, AC3) — une pièce survit à l'écriture qu'elle justifiait :
//! par les trois appelants de `journal_entries::delete_in_tx`, elle reste, sans
//! écriture, avec le numéro, la date et le libellé que l'écriture portait à sa
//! suppression.

#[path = "support/fournisseur_rapproche.rs"]
mod fournisseur_rapproche;

use chrono::NaiveDate;
use fournisseur_rapproche::IBAN_CREANCIER;
use kesh_db::entities::invoice::{NewInvoice, NewInvoiceLine};
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::journal_entry_document::JournalEntryDocument;
use kesh_db::entities::{
    Acteur, NewJournalEntry, NewJournalEntryLine, NewSupplierInvoice, NewSupplierInvoiceLine,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::journal_entry_documents::{self, NewJournalEntryDocument};
use kesh_db::repositories::{invoices, journal_entries, supplier_invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn jour(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}

fn acteur(s: &SeededCompany) -> Acteur {
    Acteur::utilisateur(s.admin_user_id)
}

fn corps(s: &SeededCompany, date: NaiveDate, description: &str) -> NewJournalEntry {
    let ligne = |compte: &str, debit, credit| NewJournalEntryLine {
        account_id: s.accounts[compte],
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    };
    NewJournalEntry {
        company_id: s.company_id,
        entry_date: date,
        journal: Journal::OD,
        description: description.into(),
        project_id: None,
        lines: vec![
            ligne("1000", dec!(100.00), dec!(0)),
            ligne("1100", dec!(0), dec!(100.00)),
        ],
    }
}

async fn ecriture(pool: &MySqlPool, s: &SeededCompany, description: &str) -> (i64, i32) {
    let e = journal_entries::create(
        pool,
        s.fiscal_year_id,
        acteur(s),
        corps(s, jour(3, 10), description),
    )
    .await
    .expect("écriture");
    (e.entry.id, e.entry.version)
}

/// Joint une pièce fictive par le dépôt ; `tag` fait l'empreinte.
async fn joindre(
    pool: &MySqlPool,
    s: &SeededCompany,
    entry: i64,
    tag: char,
) -> JournalEntryDocument {
    let sha: String = std::iter::repeat_n(tag, 64).collect();
    let mut tx = pool.begin().await.unwrap();
    let piece = journal_entry_documents::insert_in_tx(
        &mut tx,
        &NewJournalEntryDocument {
            company_id: s.company_id,
            journal_entry_id: entry,
            storage_path: &format!("{sha}.pdf"),
            original_filename: "reçu fictif.pdf",
            size_bytes: 42,
            sha256: &sha,
            uploaded_at: jour(3, 11).and_hms_milli_opt(8, 0, 0, 123).unwrap(),
            uploaded_by: s.admin_user_id,
        },
    )
    .await
    .expect("pièce");
    tx.commit().await.unwrap();
    assert_eq!(piece.journal_entry_id, Some(entry));
    assert_eq!(
        (
            piece.former_entry_number,
            piece.former_entry_date,
            piece.former_entry_description.as_deref()
        ),
        (None, None, None),
        "une pièce jointe n'a pas de contexte"
    );
    piece
}

/// La pièce telle que la rend la liste de la société.
async fn relire(pool: &MySqlPool, s: &SeededCompany, id: i64) -> JournalEntryDocument {
    let mut conn = pool.acquire().await.unwrap();
    journal_entry_documents::list_all_by_company_on(&mut conn, s.company_id)
        .await
        .unwrap()
        .into_iter()
        .find(|p| p.id == id)
        .expect("la pièce reste")
}

/// Le numéro, la date et le libellé actuels d'une écriture.
async fn contexte(pool: &MySqlPool, entry: i64) -> (i64, NaiveDate, String) {
    sqlx::query_as("SELECT entry_number, entry_date, description FROM journal_entries WHERE id = ?")
        .bind(entry)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// `piece`, détachée d'une écriture qui portait `contexte`.
fn detachee(
    piece: &JournalEntryDocument,
    (numero, date, libelle): (i64, NaiveDate, String),
) -> JournalEntryDocument {
    JournalEntryDocument {
        journal_entry_id: None,
        former_entry_number: Some(numero),
        former_entry_date: Some(date),
        former_entry_description: Some(libelle),
        ..piece.clone()
    }
}

async fn existe(pool: &MySqlPool, entry: i64) -> bool {
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE id = ?")
        .bind(entry)
        .fetch_one(pool)
        .await
        .unwrap();
    n == 1
}

/// La suppression d'une écriture, dont la date et le libellé ont changé depuis
/// que la pièce est jointe : la pièce garde les valeurs d'**alors**, celles de la
/// suppression. Tue M3 (contexte vide).
#[sqlx::test(migrations = "./test-schema")]
async fn la_suppression_d_une_ecriture_detache_avec_le_contexte_du_moment(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let (id, version) = ecriture(&pool, &s, "Libellé d'origine").await;
    let piece = joindre(&pool, &s, id, 'a').await;
    journal_entries::update(
        &pool,
        s.company_id,
        id,
        version,
        acteur(&s),
        corps(&s, jour(4, 2), "Libellé corrigé"),
    )
    .await
    .expect("modification");
    assert_eq!(
        relire(&pool, &s, piece.id).await,
        piece,
        "modifier l'écriture ne touche pas la pièce"
    );
    let attendu = contexte(&pool, id).await;
    assert_eq!(
        (attendu.1, attendu.2.as_str()),
        (jour(4, 2), "Libellé corrigé")
    );

    journal_entries::delete_by_id(&pool, s.company_id, id, acteur(&s))
        .await
        .expect("suppression");
    assert!(!existe(&pool, id).await);
    assert_eq!(relire(&pool, &s, piece.id).await, detachee(&piece, attendu));
}

/// La dévalidation d'une facture client, et celle d'une facture fournisseur
/// **annulée**, qui supprime l'achat et sa contre-passation : chaque pièce garde
/// le contexte de la sienne. Tue M5 (détacher dans `delete_by_id` seulement).
#[sqlx::test(migrations = "./test-schema")]
async fn la_devalidation_d_une_facture_detache_avec_le_contexte_de_chaque_ecriture(
    pool: MySqlPool,
) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let f = fournisseur_rapproche::preparer(&pool, &s).await;

    // La facture client (le tiers sert de client : sa fiche n'est pas l'objet).
    sqlx::query("UPDATE contacts SET is_client = TRUE WHERE id = ?")
        .bind(f.supplier_id)
        .execute(&pool)
        .await
        .unwrap();
    let (brouillon, _) = invoices::create(
        &pool,
        acteur(&s),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: s.company_id,
            contact_id: f.supplier_id,
            date: jour(4, 14),
            due_date: None,
            payment_terms: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Conseil fictif".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(0),
            }],
            project_id: None,
        },
    )
    .await
    .expect("facture");
    invoices::validate_invoice(&pool, s.company_id, brouillon.id, acteur(&s))
        .await
        .expect("validation");
    let facture = invoices::find_by_id(&pool, s.company_id, brouillon.id)
        .await
        .unwrap()
        .unwrap();
    let vente = facture.journal_entry_id.expect("écriture de vente");
    let piece = joindre(&pool, &s, vente, 'a').await;
    let attendu = contexte(&pool, vente).await;
    invoices::unvalidate(&pool, s.company_id, facture.id, acteur(&s), facture.version)
        .await
        .expect("dévalidation");
    assert!(!existe(&pool, vente).await);
    assert_eq!(relire(&pool, &s, piece.id).await, detachee(&piece, attendu));

    // La facture fournisseur annulée.
    let v = supplier_invoices::create_validated(
        &pool,
        NewSupplierInvoice {
            prices_include_vat: false,
            company_id: s.company_id,
            contact_id: f.supplier_id,
            supplier_invoice_number: Some("PJ-1".into()),
            invoice_date: jour(6, 15),
            due_date: None,
            creditor_iban: Some(IBAN_CREANCIER.into()),
            creditor_qr_iban: None,
            payment_reference: None,
            expected_payment_amount: None,
            project_id: None,
            lines: vec![NewSupplierInvoiceLine {
                vat_code_id: None,
                vat_amount: None,
                declared_base_amount: None,
                description: "Fourniture fictive".into(),
                quantity: dec!(1),
                unit_price: dec!(50.00),
                vat_rate: dec!(0),
                expense_account_id: s.accounts["4000"],
            }],
        },
        acteur(&s),
    )
    .await
    .expect("facture fournisseur");
    let x = supplier_invoices::cancel(&pool, s.company_id, v.invoice.id, acteur(&s))
        .await
        .expect("annulation");
    let achat = x.invoice.purchase_journal_entry_id.expect("achat conservé");
    let inverse: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(achat)
            .fetch_one(&pool)
            .await
            .expect("contre-passation");
    let pieces = [
        joindre(&pool, &s, achat, 'b').await,
        joindre(&pool, &s, inverse, 'c').await,
    ];
    let contextes = [contexte(&pool, achat).await, contexte(&pool, inverse).await];
    assert_ne!(contextes[0], contextes[1], "montage : deux contextes");
    supplier_invoices::unvalidate(
        &pool,
        s.company_id,
        x.invoice.id,
        x.invoice.version,
        acteur(&s),
    )
    .await
    .expect("retour en brouillon");
    for entry in [achat, inverse] {
        assert!(!existe(&pool, entry).await);
    }
    for (piece, attendu) in pieces.iter().zip(contextes) {
        assert_eq!(relire(&pool, &s, piece.id).await, detachee(piece, attendu));
    }
}

/// Supprimer une écriture ne touche pas la pièce d'une autre (tue M6), et une
/// suppression **refusée** (exercice clos) ne change aucune pièce.
#[sqlx::test(migrations = "./test-schema")]
async fn une_autre_ecriture_et_une_suppression_refusee_gardent_leur_piece(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let (supprimee, _) = ecriture(&pool, &s, "À supprimer").await;
    let (gardee, _) = ecriture(&pool, &s, "À garder").await;
    joindre(&pool, &s, supprimee, 'a').await;
    let piece = joindre(&pool, &s, gardee, 'a').await;

    journal_entries::delete_by_id(&pool, s.company_id, supprimee, acteur(&s))
        .await
        .expect("suppression");
    assert_eq!(relire(&pool, &s, piece.id).await, piece, "autre écriture");

    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let err = journal_entries::delete_by_id(&pool, s.company_id, gardee, acteur(&s))
        .await
        .expect_err("exercice clos");
    assert!(matches!(err, DbError::FiscalYearClosed), "{err:?}");
    assert!(existe(&pool, gardee).await);
    assert_eq!(relire(&pool, &s, piece.id).await, piece, "refus");
}

/// Story 41-4a (T2) — une pièce ne se joint ni ne se rattache à l'écriture d'une
/// **autre** société : `NotFound`, aucune ligne, même si l'appelant a oublié de
/// le contrôler. Une telle ligne échapperait à `detach_in_tx`, qui filtre sur la
/// société, et sortirait dans l'export de l'autre.
#[sqlx::test(migrations = "./test-schema")]
async fn une_piece_et_son_ecriture_sont_de_la_meme_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let (e, _) = ecriture(&pool, &s, "Écriture fictive").await;
    let (a_supprimer, _) = ecriture(&pool, &s, "Autre écriture fictive").await;
    let orpheline = joindre(&pool, &s, a_supprimer, 'a').await;
    journal_entries::delete_by_id(&pool, s.company_id, a_supprimer, acteur(&s))
        .await
        .expect("suppression");
    let autre = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société fictive', 'Rue fictive 2', 'Pme', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    // La pièce à rattacher passe à l'autre société, l'écriture reste.
    sqlx::query("UPDATE journal_entry_documents SET company_id = ? WHERE id = ?")
        .bind(autre)
        .bind(orpheline.id)
        .execute(&pool)
        .await
        .unwrap();

    let sha = "b".repeat(64);
    let mut tx = pool.begin().await.unwrap();
    let r = journal_entry_documents::insert_in_tx(
        &mut tx,
        &NewJournalEntryDocument {
            company_id: autre,
            journal_entry_id: e,
            storage_path: &format!("{sha}.pdf"),
            original_filename: "reçu fictif.pdf",
            size_bytes: 42,
            sha256: &sha,
            uploaded_at: jour(3, 11).and_hms_opt(8, 0, 0).unwrap(),
            uploaded_by: s.admin_user_id,
        },
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
    let r = journal_entry_documents::attach_in_tx(&mut tx, autre, orpheline.id, e).await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
    tx.commit().await.unwrap();

    let attachees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_documents WHERE journal_entry_id IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(attachees, 0);
}
