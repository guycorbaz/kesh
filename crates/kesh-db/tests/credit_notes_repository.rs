//! Tests d'intégration des avoirs (Story 12.1) — contre-passation TVA-aware.
//!
//! Vérifie bout-en-bout (DB éphémère) que `create_credit_note` :
//! - génère l'écriture de contre-passation inversant la facture (solde 1100 → 0),
//! - bascule la facture d'origine en `cancelled` (DC6),
//! - refuse les cas interdits (facture draft / payée / déjà créditée).
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test).
//! Fixture `seed_accounting_company` : compte 2000 réutilisé en TVA due.

/// Story 35-5a0 — la date du jour de l'horloge de test.
#[allow(dead_code)]
#[path = "support/jour.rs"]
mod jour;

use chrono::NaiveDate;
use kesh_db::entities::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{NewCreditNote, NewInvoice, NewInvoiceLine, SettlementChoice};
use kesh_db::errors::DbError;
use kesh_db::repositories::{
    company_invoice_settings, contacts, credit_notes, invoice_settlements,
    invoice_settlements_write, invoices,
};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

#[path = "support/reglement_version.rs"]
mod reglement_version;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

async fn make_contact(pool: &MySqlPool, company_id: i64, admin_id: i64) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(admin_id),
        NewContact {
            vat_number: None,
            company_id,
            contact_type: ContactType::Entreprise,
            name: "Client Avoir".into(),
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
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("create contact")
    .id
}

/// Crée une facture brouillon `(vat_rate, unit_price)` à quantité 1 et la valide.
async fn create_and_validate(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    contact_id: i64,
    lines: &[(Decimal, Decimal)],
) -> i64 {
    let new = NewInvoice {
        vat_rounding: Default::default(),
        reverse_charge: None,
        company_id: seeded.company_id,
        contact_id,
        date: d(2026, 6, 15),
        due_date: None,
        payment_terms: None,
        lines: lines
            .iter()
            .map(|(rate, price)| NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Ligne".into(),
                quantity: dec!(1),
                unit_price: *price,
                vat_rate: *rate,
            })
            .collect(),
        project_id: None,
    };
    let (inv, _) = invoices::create(pool, Acteur::utilisateur(seeded.admin_user_id), new)
        .await
        .expect("create invoice");
    invoices::validate_invoice(
        pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate invoice");
    inv.id
}

fn sum_debit(je: &kesh_db::entities::JournalEntryWithLines) -> Decimal {
    je.lines.iter().map(|l| l.debit).sum()
}
fn sum_credit(je: &kesh_db::entities::JournalEntryWithLines) -> Decimal {
    je.lines.iter().map(|l| l.credit).sum()
}

/// (a) Avoir mono-taux 8.1 % → contre-passation 3 lignes (crédit 1100 TTC,
/// débit 3000 HT, débit 2000 TVA), équilibrée, facture → cancelled, solde 1100 → 0.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_single_rate_reverses_invoice(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;

    let issued = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("create credit note");

    let je = &issued.journal_entry;
    assert_eq!(je.lines.len(), 3, "crédit 1100 + débit 3000 + 1 débit TVA");

    let receivable = seeded.accounts["1100"];
    let revenue = seeded.accounts["3000"];
    let vat = seeded.accounts["2000"];

    let creance = je
        .lines
        .iter()
        .find(|l| l.account_id == receivable)
        .unwrap();
    assert_eq!(
        creance.credit,
        dec!(1081.00),
        "créance TTC contre-passée au crédit"
    );
    assert_eq!(creance.debit, dec!(0));
    let produit = je.lines.iter().find(|l| l.account_id == revenue).unwrap();
    assert_eq!(
        produit.debit,
        dec!(1000.00),
        "produit HT contre-passé au débit"
    );
    let tva = je.lines.iter().find(|l| l.account_id == vat).unwrap();
    assert_eq!(tva.debit, dec!(81.00), "TVA due contre-passée au débit");

    assert_eq!(sum_debit(je), sum_credit(je), "écriture équilibrée");

    // Statut avoir + numéro.
    assert_eq!(issued.credit_note.status, "issued");
    assert!(
        issued
            .credit_note
            .credit_note_number
            .unwrap()
            .starts_with("AV-")
    );
    assert_eq!(issued.credit_note.total_amount, dec!(1000.0000), "total HT");

    // Facture d'origine → cancelled.
    let inv_status: String = sqlx::query_scalar("SELECT status FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(inv_status, "cancelled");

    // Solde du compte 1100 (créance) sur toutes les écritures de la company → 0.
    let balance_1100: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(jel.debit) - SUM(jel.credit), 0) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.company_id = ? AND jel.account_id = ?",
    )
    .bind(seeded.company_id)
    .bind(receivable)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(balance_1100, dec!(0), "facture + avoir = solde 1100 à zéro");
}

/// (b) Avoir multi-taux → une ligne TVA contre-passée par taux (ASC).
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_multi_rate(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id = create_and_validate(
        &pool,
        &seeded,
        contact,
        &[(dec!(8.10), dec!(1000.00)), (dec!(2.60), dec!(500.00))],
    )
    .await;

    let issued = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("create credit note");

    let vat = seeded.accounts["2000"];
    let vat_lines: Vec<Decimal> = issued
        .journal_entry
        .lines
        .iter()
        .filter(|l| l.account_id == vat)
        .map(|l| l.debit)
        .collect();
    assert_eq!(
        vat_lines,
        vec![dec!(13.00), dec!(81.00)],
        "TVA par taux ASC (2.6% puis 8.1%)"
    );
    assert_eq!(
        sum_debit(&issued.journal_entry),
        sum_credit(&issued.journal_entry)
    );
}

/// (c) Refus : facture brouillon (non validée).
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_on_draft_invoice(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let (inv, _) = invoices::create(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id: contact,
            date: d(2026, 6, 15),
            due_date: None,
            payment_terms: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "L".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: dec!(8.10),
            }],
            project_id: None,
        },
    )
    .await
    .unwrap();

    let err = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: inv.id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));
}

/// (d) Refus : facture déjà payée (AC2bis).
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_on_paid_invoice(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;

    // Marque la facture payée (directement en SQL pour le test).
    sqlx::query("UPDATE invoices SET paid_at = CURRENT_TIMESTAMP(3) WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();

    let err = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    // Story 25-4-a (#456) : la garde AC2bis rend sa variante dédiée, plus le
    // générique — le motif « payée » et le motif « réglée en partie » sont un
    // seul et même refus. `settlement_id` est `None` : seul `paid_at` est posé.
    assert!(
        matches!(
            err,
            DbError::CreditNoteBlockedBySettlement {
                settlement_id: None,
                ..
            }
        ),
        "refus facture payée — reçu {err:?}"
    );
}

/// (e) Refus : un seul avoir par facture (AC3 / DC7).
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_when_already_credited(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;

    let first = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await;
    assert!(first.is_ok());

    // 2e tentative : la facture est désormais cancelled ET déjà créditée → refus.
    let err = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date: d(2026, 7, 2),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(matches!(err, DbError::IllegalStateTransition(_)));
}

// ---------------------------------------------------------------------------
// Story 19-4 — l'avoir hérite le projet de la facture (net par projet = 0)
// ---------------------------------------------------------------------------

/// L'avoir reprend le tag analytique de la facture d'origine : après la
/// contre-passation, la somme (débit − crédit) des lignes taguées sur le
/// projet vaut 0. Fonctionne aussi si le projet a été ARCHIVÉ entre la
/// validation et l'avoir (DC3 : pas de re-check archivé sur l'annulation,
/// miroir pay/cancel-after-archive 19-3).
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_inherits_project_and_nets_to_zero(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;

    // Projet actif + facture taguée validée.
    let project: i64 = sqlx::query(
        "INSERT INTO projects (company_id, code, name, archived, version) VALUES (?, 'AVOIR-P', 'AVOIR-P', FALSE, 0)",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    let new = NewInvoice {
        vat_rounding: Default::default(),
        reverse_charge: None,
        company_id: seeded.company_id,
        contact_id: contact,
        date: d(2026, 6, 15),
        due_date: None,
        payment_terms: None,
        project_id: Some(project),
        lines: vec![NewInvoiceLine {
            vat_code_id: None,
            price_type: Default::default(),
            revenue_account_id: None,
            line_type: kesh_db::entities::LineType::Priced,
            description: "Ligne".into(),
            quantity: dec!(1),
            unit_price: dec!(1000.00),
            vat_rate: dec!(8.10),
        }],
    };
    let (inv, _) = invoices::create(&pool, Acteur::utilisateur(seeded.admin_user_id), new)
        .await
        .expect("create");
    invoices::validate_invoice(
        &pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate");

    // Archiver le projet APRÈS la validation : l'avoir doit rester possible.
    sqlx::query("UPDATE projects SET archived = TRUE WHERE id = ?")
        .bind(project)
        .execute(&pool)
        .await
        .unwrap();

    let issued = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: inv.id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("l'avoir doit passer même si le projet est archivé (DC3)");

    // Toutes les lignes de la contre-passation portent le projet hérité.
    assert!(
        issued
            .journal_entry
            .lines
            .iter()
            .all(|l| l.project_id == Some(project)),
        "lignes avoir: {:?}",
        issued
            .journal_entry
            .lines
            .iter()
            .map(|l| l.project_id)
            .collect::<Vec<_>>()
    );

    // Net par projet = 0 sur l'ensemble du grand livre.
    let (debit, credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(debit), 0), COALESCE(SUM(credit), 0) \
         FROM journal_entry_lines WHERE project_id = ?",
    )
    .bind(project)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(debit, credit, "net par projet doit être 0 après l'avoir");
}

// ─── Story 25-4-a (#456) — pas d'avoir sur une facture réglée, même en partie ───

async fn settle(pool: &MySqlPool, seeded: &SeededCompany, invoice_id: i64, amount: Decimal) -> i64 {
    let out = invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        invoice_id,
        SettlementChoice::InternalAccount {
            account_id: seeded.accounts["1000"],
        },
        amount,
        d(2026, 6, 20),
        reglement_version::version_de(pool, invoice_id).await,
    )
    .await
    .expect("règlement");
    sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
        .bind(out.journal_entry_id)
        .fetch_one(pool)
        .await
        .expect("ligne de règlement")
}

async fn try_credit(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    invoice_id: i64,
) -> Result<credit_notes::IssuedCreditNote, DbError> {
    credit_notes::create_credit_note(
        pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
}

/// Ce qu'un refus ne doit pas avoir touché : avoirs, statut et version de la
/// facture, solde de la créance, séquence de numéros d'avoir.
async fn empreinte(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    invoice_id: i64,
) -> (i64, String, i32, Decimal, i64) {
    let avoirs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM credit_notes WHERE company_id = ?")
        .bind(seeded.company_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let (status, version): (String, i32) =
        sqlx::query_as("SELECT status, version FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let creance: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit) - SUM(credit), 0) FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(seeded.accounts["1100"])
    .fetch_one(pool)
    .await
    .unwrap();
    let sequence: i64 = sqlx::query_scalar(
        "SELECT CAST(COALESCE(SUM(next_number), 0) AS SIGNED) FROM credit_note_number_sequences WHERE company_id = ?",
    )
    .bind(seeded.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    (avoirs, status, version, creance, sequence)
}

/// AC 9, AC 10 — une facture réglée en partie (`paid_at` NULL) est refusée, et
/// **rien n'est écrit**. C'est le chemin que l'ancienne garde laissait passer.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_on_partially_settled_invoice(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(100.00))]).await;
    let sid = settle(&pool, &seeded, invoice_id, dec!(40.00)).await;

    let paid_at: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        paid_at.is_none(),
        "anti-vacuité : la facture n'est PAS soldée"
    );

    let avant = empreinte(&pool, &seeded, invoice_id).await;
    let err = try_credit(&pool, &seeded, invoice_id).await.unwrap_err();
    match &err {
        DbError::CreditNoteBlockedBySettlement {
            invoice_id: iid,
            settlement_id,
            invoice_number,
        } => {
            assert_eq!(*iid, invoice_id);
            assert_eq!(*settlement_id, Some(sid));
            assert!(invoice_number.is_some(), "le numéro est rendu");
        }
        other => panic!("attendu CreditNoteBlockedBySettlement, reçu {other:?}"),
    }
    assert_eq!(err.error_code(), "CREDIT_NOTE_INVOICE_SETTLED");
    assert_eq!(
        empreinte(&pool, &seeded, invoice_id).await,
        avant,
        "rien n'est écrit"
    );
}

/// La promesse du message : annuler le règlement rouvre l'avoir.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_accepted_after_the_settlement_is_cancelled(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(100.00))]).await;
    let sid = settle(&pool, &seeded, invoice_id, dec!(40.00)).await;
    assert!(try_credit(&pool, &seeded, invoice_id).await.is_err());

    invoice_settlements_write::cancel_settlement(
        &pool,
        kesh_db::entities::audit_log::Acteur::utilisateur(seeded.admin_user_id),
        seeded.company_id,
        invoice_id,
        sid,
    )
    .await
    .expect("annulation du règlement");

    try_credit(&pool, &seeded, invoice_id)
        .await
        .expect("l'avoir passe une fois le règlement annulé");
}

/// AC 9 — ⛔ **entrelacement** : un règlement commité PENDANT que l'avoir
/// attend le verrou de la facture doit être vu.
///
/// 1. une transaction verrouille la facture et y rattache un règlement, sans
///    valider ;
/// 2. l'avoir démarre et attend au `FOR UPDATE` de la facture ;
/// 3. la transaction est validée.
///
/// La garde lit les règlements **après** le verrou, par une lecture
/// verrouillante : elle voit la ligne et refuse. Lue **avant** le verrou, en
/// lecture simple, elle aurait vu « aucun règlement » et laissé passer.
///
/// Le règlement vient du vrai chemin, sur une facture auxiliaire : seul son
/// rattachement se fait dans la transaction concurrente.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_waits_for_a_concurrent_settlement(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(100.00))]).await;
    let parking = create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(100.00))]).await;
    let sid = settle(&pool, &seeded, parking, dec!(40.00)).await;

    // (1) Le règlement concurrent, non validé, qui tient la facture.
    let mut concurrent = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM invoices WHERE id = ? FOR UPDATE")
        .bind(invoice_id)
        .execute(&mut *concurrent)
        .await
        .unwrap();
    sqlx::query("UPDATE invoice_settlements SET invoice_id = ? WHERE id = ?")
        .bind(invoice_id)
        .bind(sid)
        .execute(&mut *concurrent)
        .await
        .unwrap();

    // (2) L'avoir démarre et attend.
    let p = pool.clone();
    let (company_id, user_id) = (seeded.company_id, seeded.admin_user_id);
    let avoir = tokio::spawn(async move {
        credit_notes::create_credit_note(
            &p,
            NewCreditNote {
                company_id,
                invoice_id,
                date: d(2026, 7, 1),
            },
            Acteur::utilisateur(user_id),
        )
        .await
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["FROM invoices", "FOR UPDATE"],
        || avoir.is_finished(),
    )
    .await;
    if !vue {
        panic!("l'avoir a fini sans attendre le verrou : {:?}", avoir.await);
    }

    // (3) Le règlement concurrent est validé.
    concurrent.commit().await.unwrap();

    let result = avoir.await.expect("tâche d'avoir");
    assert!(
        matches!(
            result,
            Err(DbError::CreditNoteBlockedBySettlement {
                settlement_id: Some(s),
                ..
            }) if s == sid
        ),
        "l'avoir devait attendre le règlement puis refuser — reçu {:?}",
        result.map(|c| c.credit_note.id)
    );
}

// ---------------------------------------------------------------------------
// Story 15-6a (#473, #523) — l'avoir crédite la créance de la vente ; ses
// comptes sont verrouillés en partage avant l'exercice.
// ---------------------------------------------------------------------------

/// Émet l'avoir d'une facture à `date`.
async fn emit(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    invoice_id: i64,
    date: NaiveDate,
) -> Result<credit_notes::IssuedCreditNote, DbError> {
    credit_notes::create_credit_note(
        pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id,
            date,
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
}

/// Solde (débit − crédit) d'un compte sur les écritures de la société.
async fn balance(pool: &MySqlPool, company_id: i64, account_id: i64) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(jel.debit) - SUM(jel.credit), 0) FROM journal_entry_lines jel \
         JOIN journal_entries je ON je.id = jel.entry_id \
         WHERE je.company_id = ? AND jel.account_id = ?",
    )
    .bind(company_id)
    .bind(account_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn archive(pool: &MySqlPool, account_id: i64) {
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(account_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Rien d'écrit par un avoir refusé : ni avoir, ni écriture de plus, ni numéro
/// d'avoir tiré, facture toujours `validated`.
async fn assert_nothing_written(pool: &MySqlPool, invoice_id: i64, entries_before: i64) {
    let notes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM credit_notes")
        .fetch_one(pool)
        .await
        .unwrap();
    let entries: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap();
    let drawn: i64 = sqlx::query_scalar(
        "SELECT CAST(COALESCE(SUM(next_number - 1), 0) AS SIGNED) FROM credit_note_number_sequences",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let status: String = sqlx::query_scalar("SELECT status FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(
        (notes, entries, drawn, status.as_str()),
        (0, entries_before, 0, "validated"),
        "rien d'écrit"
    );
}

async fn count_entries(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Le refus nommé de l'avoir, réduit à `(id, numéro)` par compte.
fn archived_of(err: &DbError) -> Vec<(i64, Option<String>)> {
    match err {
        DbError::CreditNoteAccountsArchived(a) => a
            .iter()
            .map(|x| (x.account_id, x.account_number.clone()))
            .collect(),
        other => panic!("attendu CreditNoteAccountsArchived, obtenu {other:?}"),
    }
}

/// Test 1 (#473) — l'avoir crédite la créance que la VENTE a débitée (1100),
/// même après que les réglages désignent un autre compte débiteurs (1101) :
/// solde de 1100 à zéro, aucune ligne sur 1101.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_credits_the_sale_receivable_after_settings_change(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let new_receivable: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1101', 'Débiteurs (nouveau)', 'Asset')",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_receivable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(new_receivable)
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir");
    let receivable = seeded.accounts["1100"];
    let creance = issued
        .journal_entry
        .lines
        .iter()
        .find(|l| l.credit > Decimal::ZERO)
        .unwrap();
    assert_eq!(
        (creance.account_id, creance.credit),
        (receivable, dec!(1081.00))
    );
    assert_eq!(balance(&pool, seeded.company_id, receivable).await, dec!(0));
    assert!(
        issued
            .journal_entry
            .lines
            .iter()
            .all(|l| l.account_id != new_receivable),
        "aucune ligne sur le compte désigné depuis"
    );
}

/// Test 2 (#473) — le réglage débiteurs VIDÉ après la validation (SQL direct)
/// n'empêche plus l'avoir. Borné à la créance : le produit par défaut reste posé.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_needs_no_receivable_setting(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_receivable_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();

    emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir sans réglage débiteurs");
    assert_eq!(
        balance(&pool, seeded.company_id, seeded.accounts["1100"]).await,
        dec!(0)
    );
}

/// Test 3 — la créance de la vente archivée après la validation : refus qui
/// NOMME 1100 (`ACCOUNT_ARCHIVED`), rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_when_sale_receivable_archived(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    archive(&pool, seeded.accounts["1100"]).await;
    let entries_before = count_entries(&pool).await;

    let err = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect_err("créance archivée");
    assert_eq!(
        archived_of(&err),
        vec![(seeded.accounts["1100"], Some("1100".to_string()))]
    );
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// Test 4 — le lecteur de créance est porté par la société : l'écriture de vente
/// d'une société, lue avec l'identifiant d'une autre, rend `None`.
#[sqlx::test(migrations = "./test-schema")]
async fn sale_receivable_account_is_scoped_to_the_company(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let sale_entry: i64 = sqlx::query_scalar("SELECT journal_entry_id FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let other_company = other_company(&pool).await;

    let mut conn = pool.acquire().await.unwrap();
    let own =
        invoice_settlements::sale_receivable_account(&mut conn, seeded.company_id, sale_entry)
            .await
            .unwrap();
    assert_eq!(own, Some(seeded.accounts["1100"]), "témoin : sa société");
    let foreign =
        invoice_settlements::sale_receivable_account(&mut conn, other_company, sale_entry)
            .await
            .unwrap();
    assert_eq!(foreign, None);
}

/// Une seconde société, minimale.
async fn other_company(pool: &MySqlPool) -> i64 {
    sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre SA', 'Rue 3\n1000 Lausanne', 'Independant', \
         'FR', 'FR')",
    )
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Test 11 — la course de l'AC6 : un archivage de la créance, tenu non validé,
/// fait ATTENDRE l'avoir sur le verrou de ses comptes ; validé, l'avoir voit le
/// compte archivé et le nomme, rien d'écrit.
///
/// ⚠️ Motifs couplés à la forme du verrou (`FROM accounts`, `LOCK IN SHARE
/// MODE`) : changer la requête du helper impose de les revoir. La facture est
/// **sans arrondi** pour que seul ce verrou lise `accounts` sous verrou. Sur le
/// code d'avant la Story 15-6a, l'avoir n'y attend jamais (il bute plus tard sur
/// la clé étrangère de l'insertion des lignes) : c'est le délai de
/// `attendre_une_requete_en_cours` qui rougit.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_waits_for_a_concurrent_archive_of_the_sale_receivable(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let receivable = seeded.accounts["1100"];
    let entries_before = count_entries(&pool).await;

    let mut concurrent = pool.begin().await.unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(receivable)
        .execute(&mut *concurrent)
        .await
        .unwrap();

    let p = pool.clone();
    let (company_id, user_id) = (seeded.company_id, seeded.admin_user_id);
    let avoir = tokio::spawn(async move {
        credit_notes::create_credit_note(
            &p,
            NewCreditNote {
                company_id,
                invoice_id,
                date: d(2026, 7, 1),
            },
            Acteur::utilisateur(user_id),
        )
        .await
    });
    let vue = kesh_db::test_fixtures::attendre_une_requete_en_cours(
        &pool,
        &["FROM accounts", "LOCK IN SHARE MODE"],
        || avoir.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "l'avoir a fini sans attendre le verrou des comptes : {:?}",
            avoir.await.map(|r| r.map(|c| c.credit_note.id))
        );
    }
    concurrent.commit().await.unwrap();

    let err = avoir.await.expect("tâche").expect_err("créance archivée");
    assert_eq!(
        archived_of(&err),
        vec![(receivable, Some("1100".to_string()))]
    );
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// Test 14 — ordre des refus : la créance archivée l'emporte sur l'absence
/// d'exercice ouvert — le verrou des comptes de l'avoir précède l'exercice.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_archived_sale_receivable_is_refused_before_the_fiscal_year(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    archive(&pool, seeded.accounts["1100"]).await;

    let err = emit(&pool, &seeded, invoice_id, d(2031, 1, 15))
        .await
        .expect_err("refusé");
    assert_eq!(
        archived_of(&err),
        vec![(seeded.accounts["1100"], Some("1100".to_string()))],
        "et non FiscalYearInvalid"
    );
}

/// Test 16 (C-15-6-29) — le compte de TVA de la vente (celui de son écriture,
/// Story 85-1) archivé après la validation d'une facture avec TVA : refus qui le NOMME, rien d'écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_when_vat_payable_archived(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let vat = seeded.accounts["2000"];
    archive(&pool, vat).await;
    let entries_before = count_entries(&pool).await;

    let err = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect_err("TVA due archivée");
    assert_eq!(archived_of(&err), vec![(vat, Some("2000".to_string()))]);
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// Test 17 (C51, C88) — le helper de verrou de liste, appelé en direct avec la
/// créance et l'identifiant d'un compte d'une AUTRE société, ne verrouille pas
/// la ligne étrangère (patron `owned_account_ids`) : une sonde `FOR UPDATE
/// NOWAIT` y réussit, alors qu'elle échoue sur la créance (témoin). La ligne
/// étrangère est absente de l'instantané.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_lock_leaves_a_foreign_account_unlocked(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let other = other_company(&pool).await;
    let foreign: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1100', 'Débiteurs étrangers', 'Asset')",
    )
    .bind(other)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let receivable = seeded.accounts["1100"];

    let mut holder = pool.begin().await.unwrap();
    let snapshot = company_invoice_settings::lock_designated_accounts_in_tx(
        &mut holder,
        seeded.company_id,
        &[foreign, receivable],
    )
    .await
    .unwrap();
    let ids: Vec<i64> = snapshot.accounts().iter().map(|a| a.id).collect();
    assert_eq!(ids, vec![receivable], "la ligne étrangère est absente");

    async fn nowait(pool: &MySqlPool, id: i64) -> bool {
        let mut probe = pool.begin().await.unwrap();
        let r = sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT")
            .bind(id)
            .fetch_all(&mut *probe)
            .await;
        probe.rollback().await.unwrap();
        r.is_ok()
    }
    assert!(
        nowait(&pool, foreign).await,
        "le compte d'une autre société ne doit pas être verrouillé"
    );
    assert!(
        !nowait(&pool, receivable).await,
        "témoin : la créance de la société est tenue en partagé"
    );
    holder.rollback().await.unwrap();
}

/// Test 19 (revue de code P1, finding A-3 ; AC3) — l'écriture de vente SANS
/// ligne de débit : la facture, repointée en SQL sur un en-tête d'écriture vide
/// de la même société, n'a plus de créance lisible. L'avoir est refusé
/// `DbError::Invariant` (500), rien d'écrit — il ne retombe pas sur le réglage
/// débiteurs.
///
/// ⚠️ Le second `Invariant` de l'AC3 (« facture validée sans écriture de
/// vente ») n'a pas de test : `chk_invoices_validated_has_je` interdit de monter
/// une facture `validated` dont `journal_entry_id` est `NULL`, même en SQL
/// direct. Angle mort assumé, gardé par la contrainte elle-même.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_when_the_sale_entry_has_no_debit_line(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let (fy_id, entry_date): (i64, NaiveDate) = sqlx::query_as(
        "SELECT je.fiscal_year_id, je.entry_date FROM journal_entries je \
         JOIN invoices i ON i.journal_entry_id = je.id WHERE i.id = ?",
    )
    .bind(invoice_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let empty_entry: i64 = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description, version, created_at, updated_at) \
         SELECT ?, ?, COALESCE(MAX(entry_number), 0) + 1, ?, 'Ventes', 'en-tête vide', 1, \
         NOW(3), NOW(3) FROM journal_entries WHERE company_id = ? AND fiscal_year_id = ?",
    )
    .bind(seeded.company_id)
    .bind(fy_id)
    .bind(entry_date)
    .bind(seeded.company_id)
    .bind(fy_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE invoices SET journal_entry_id = ? WHERE id = ?")
        .bind(empty_entry)
        .bind(invoice_id)
        .execute(&pool)
        .await
        .unwrap();
    let entries_before = count_entries(&pool).await;

    let err = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect_err("écriture de vente sans ligne de débit");
    match &err {
        DbError::Invariant(msg) => assert!(
            msg.contains("sans ligne de débit"),
            "message inattendu : {msg}"
        ),
        other => panic!("attendu Invariant, obtenu {other:?}"),
    }
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// Story 37-3a (AC-5) — le compte de produit d'une facture validée, **passé en
/// devise** depuis (SQL : société multi-devises, compte en `USD`), est refusé à
/// l'émission de l'avoir sous son nom (`AccountInForeignCurrency`, compte et
/// devise) — l'avoir s'écrit en CHF. Rien n'est écrit : ni avoir, ni écriture,
/// ni numéro tiré, facture toujours validée. Sans l'appel de
/// `refuse_foreign_currency_accounts_in_tx` dans `create_credit_note`, le refus
/// viendrait du contrôle central de l'écriture (`AccountRequiresCurrency`) ;
/// revue de code P1.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_refused_when_revenue_account_in_foreign_currency(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id = create_and_validate(&pool, &seeded, contact, &[(dec!(0), dec!(100.00))]).await;
    let revenue = seeded.accounts["3000"];
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET currency = 'USD' WHERE id = ?")
        .bind(revenue)
        .execute(&pool)
        .await
        .unwrap();
    let entries_before = count_entries(&pool).await;

    let err = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect_err("doit être refusé");
    match err {
        DbError::AccountInForeignCurrency {
            account_id: Some(id),
            ref currency,
        } => {
            assert_eq!(id, revenue);
            assert_eq!(currency, "USD");
        }
        other => panic!("attendu AccountInForeignCurrency, reçu {other:?}"),
    }
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// Story 49-1a (#1242) — T6 (AC9, D7) : l'avoir d'une facture portant un
/// commentaire et un titre recopie **toutes** les lignes, à leur position, avec
/// leur type ; son écriture est identique à celle de la même facture sans eux ;
/// `get` et l'export rendent le type.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_copies_unpriced_lines(pool: MySqlPool) {
    use kesh_db::entities::LineType;

    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;

    let ligne = |lt: LineType, desc: &str, price: Decimal, rate: Decimal| NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        description: desc.into(),
        quantity: if lt == LineType::Priced {
            dec!(1)
        } else {
            Decimal::ZERO
        },
        unit_price: price,
        vat_rate: rate,
        revenue_account_id: None,
        line_type: lt,
    };
    let a = ligne(LineType::Priced, "A", dec!(1000.00), dec!(8.10));
    let b = ligne(LineType::Priced, "B", dec!(500.00), dec!(2.60));
    let titre = ligne(LineType::Heading, "Travaux", Decimal::ZERO, Decimal::ZERO);
    let note = ligne(
        LineType::Comment,
        "Selon devis",
        Decimal::ZERO,
        Decimal::ZERO,
    );

    let avoir_de = |lines: Vec<NewInvoiceLine>| {
        let pool = pool.clone();
        let seeded_company = seeded.company_id;
        let admin = seeded.admin_user_id;
        async move {
            let (inv, _) = invoices::create(
                &pool,
                Acteur::utilisateur(admin),
                NewInvoice {
                    vat_rounding: Default::default(),
                    reverse_charge: None,
                    company_id: seeded_company,
                    contact_id: contact,
                    date: d(2026, 6, 15),
                    due_date: None,
                    payment_terms: None,
                    lines,
                    project_id: None,
                },
            )
            .await
            .expect("create invoice");
            invoices::validate_invoice(&pool, seeded_company, inv.id, Acteur::utilisateur(admin))
                .await
                .expect("validate invoice");
            credit_notes::create_credit_note(
                &pool,
                NewCreditNote {
                    company_id: seeded_company,
                    invoice_id: inv.id,
                    date: d(2026, 7, 1),
                },
                Acteur::utilisateur(admin),
            )
            .await
            .expect("create credit note")
        }
    };

    let sans = avoir_de(vec![a.clone(), b.clone()]).await;
    let avec = avoir_de(vec![titre.clone(), a, note.clone(), b]).await;

    // (a) Toutes les lignes, à leur position, avec leur type ; les non chiffrées
    // restent neutres et sans compte.
    let copiees: Vec<_> = avec
        .lines
        .iter()
        .map(|l| {
            (
                l.position,
                l.line_type,
                l.description.as_str(),
                l.line_total,
                l.revenue_account_id.is_some(),
            )
        })
        .collect();
    assert_eq!(
        copiees,
        vec![
            (0, LineType::Heading, "Travaux", Decimal::ZERO, false),
            (1, LineType::Priced, "A", dec!(1000.0000), true),
            (2, LineType::Comment, "Selon devis", Decimal::ZERO, false),
            (3, LineType::Priced, "B", dec!(500.0000), true),
        ]
    );

    // (c) Écriture de contre-passation identique ; (d) même total.
    let ecriture = |c: &credit_notes::IssuedCreditNote| -> Vec<(i64, Decimal, Decimal)> {
        c.journal_entry
            .lines
            .iter()
            .map(|l| (l.account_id, l.debit, l.credit))
            .collect()
    };
    assert_eq!(ecriture(&avec), ecriture(&sans));
    assert_eq!(avec.credit_note.total_amount, sans.credit_note.total_amount);

    // (e) `get` et l'export rendent le type.
    let (_, lues) = credit_notes::get(&pool, seeded.company_id, avec.credit_note.id)
        .await
        .unwrap()
        .expect("avoir relu");
    assert_eq!(
        lues.iter().map(|l| l.line_type).collect::<Vec<_>>(),
        vec![
            LineType::Heading,
            LineType::Priced,
            LineType::Comment,
            LineType::Priced
        ]
    );
    let toutes = credit_notes::list_all_lines_by_company(&pool, seeded.company_id)
        .await
        .unwrap();
    assert_eq!(
        toutes
            .iter()
            .filter(|l| l.line_type != LineType::Priced)
            .count(),
        2
    );
    let lignes_facture = invoices::list_all_lines_by_company(&pool, seeded.company_id)
        .await
        .unwrap();
    assert_eq!(
        lignes_facture
            .iter()
            .filter(|l| l.line_type == LineType::Comment)
            .count(),
        1
    );
}

/// Story 49-1a (#1242) — AC9 (b) : l'avoir d'une facture dont les lignes
/// chiffrées portent un compte explicite et qui porte un commentaire (compte
/// `NULL` par contrainte) **n'exige pas** le compte de produit par défaut :
/// archivé, il ne bloque pas l'avoir, et il n'est ni verrouillé ni posté.
#[sqlx::test(migrations = "./test-schema")]
async fn credit_note_unpriced_line_does_not_require_default_account(pool: MySqlPool) {
    use kesh_db::entities::LineType;

    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let explicite = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3200', 'Prestations', 'Revenue')",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let (inv, _) = invoices::create(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id: contact,
            date: d(2026, 6, 15),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![
                NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    description: "Prestation".into(),
                    quantity: dec!(1),
                    unit_price: dec!(1000.00),
                    vat_rate: dec!(8.10),
                    revenue_account_id: Some(explicite),
                    line_type: LineType::Priced,
                },
                NewInvoiceLine {
                    vat_code_id: None,
                    price_type: Default::default(),
                    description: "Selon devis".into(),
                    quantity: Decimal::ZERO,
                    unit_price: Decimal::ZERO,
                    vat_rate: Decimal::ZERO,
                    revenue_account_id: None,
                    line_type: LineType::Comment,
                },
            ],
        },
    )
    .await
    .expect("create invoice");
    invoices::validate_invoice(
        &pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate invoice");
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(seeded.accounts["3000"])
        .execute(&pool)
        .await
        .unwrap();

    let issued = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: seeded.company_id,
            invoice_id: inv.id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("le compte par défaut, archivé et non posté, ne bloque pas l'avoir");
    assert!(
        issued
            .journal_entry
            .lines
            .iter()
            .all(|l| l.account_id != seeded.accounts["3000"])
    );
    assert_eq!(issued.lines[1].line_type, LineType::Comment);
    assert_eq!(issued.lines[1].revenue_account_id, None);
}

// ---------------------------------------------------------------------------
// Story 85-1 (#525) — l'avoir contre-passe la TVA sur le compte de la VENTE
// ---------------------------------------------------------------------------

/// Un compte de passif de plus, que les réglages désignent « depuis » la vente.
async fn new_vat_account(pool: &MySqlPool, seeded: &SeededCompany, number: &str) -> i64 {
    sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, ?, 'TVA due (nouvelle)', 'Liability')",
    )
    .bind(seeded.company_id)
    .bind(number)
    .execute(pool)
    .await
    .expect("compte de TVA")
    .last_insert_id() as i64
}

/// Désigne `account_id` comme TVA due des réglages.
async fn designate_vat(pool: &MySqlPool, seeded: &SeededCompany, account_id: Option<i64>) {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(account_id)
    .bind(seeded.company_id)
    .execute(pool)
    .await
    .expect("réglage de TVA due");
}

/// Les lignes d'une écriture : `(compte, débit, crédit)`, dans l'ordre de `id`.
async fn lines_of(pool: &MySqlPool, entry_id: i64) -> Vec<(i64, Decimal, Decimal)> {
    sqlx::query_as(
        "SELECT account_id, debit, credit FROM journal_entry_lines WHERE entry_id = ? ORDER BY id",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .expect("lignes")
}

/// Les lignes de TVA de la vente (crédit sur le compte `account`) : `(id, crédit)`.
async fn sale_vat_lines_on(pool: &MySqlPool, invoice_id: i64, account: i64) -> Vec<(i64, Decimal)> {
    sqlx::query_as(
        "SELECT jel.id, jel.credit FROM journal_entry_lines jel \
         JOIN invoices i ON i.journal_entry_id = jel.entry_id \
         WHERE i.id = ? AND jel.account_id = ? AND jel.credit > 0 ORDER BY jel.id",
    )
    .bind(invoice_id)
    .bind(account)
    .fetch_all(pool)
    .await
    .expect("lignes de TVA de la vente")
}

/// Pose les attributs `tax` (code, groupe 1) sur les lignes `ids` — vente
/// « codée » construite à la main, jusqu'à la 85-4a.
async fn code_lines(pool: &MySqlPool, seeded: &SeededCompany, ids: &[i64]) {
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, active) \
         VALUES (?, ?, 'Libellé', 'outside', 900, TRUE, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(seeded.company_id)
    .bind(format!("T85-{}", ids[0]))
    .fetch_one(pool)
    .await
    .expect("code TVA");
    for id in ids {
        sqlx::query(
            "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = 'tax', vat_group = 1 \
             WHERE id = ?",
        )
        .bind(code)
        .bind(id)
        .execute(pool)
        .await
        .expect("attributs de TVA");
    }
}

/// AC-3 — le réglage *TVA due* passe de A (2000, celle de la vente) à B après la
/// facture : la ligne de TVA de l'avoir est au débit de A ; B n'est pas
/// mouvementé ; le solde de A est nul.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_tva_sur_le_compte_de_la_vente_apres_changement_de_reglage(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir");
    let lines = lines_of(&pool, issued.journal_entry.entry.id).await;
    assert!(
        lines.contains(&(a, dec!(81.00), dec!(0))),
        "la TVA est au débit de A : {lines:?}"
    );
    assert!(lines.iter().all(|l| l.0 != b), "B n'est pas mouvementé");
    assert_eq!(balance(&pool, seeded.company_id, a).await, dec!(0));
    assert_eq!(balance(&pool, seeded.company_id, b).await, dec!(0));
}

/// AC-4 — le réglage *TVA due* vidé après la facture n'empêche plus l'avoir.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_sans_reglage_tva_due(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    designate_vat(&pool, &seeded, None).await;

    emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir sans réglage de TVA due");
    assert_eq!(
        balance(&pool, seeded.company_id, seeded.accounts["2000"]).await,
        dec!(0)
    );
}

/// AC-3 — deux taux : deux lignes contre-passées, montants exacts, par taux
/// croissant, sur le compte de la vente (le réglage a changé).
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_facture_deux_taux(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id = create_and_validate(
        &pool,
        &seeded,
        contact,
        &[(dec!(8.10), dec!(1000.00)), (dec!(2.60), dec!(500.00))],
    )
    .await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir");
    let on_a: Vec<Decimal> = lines_of(&pool, issued.journal_entry.entry.id)
        .await
        .iter()
        .filter(|l| l.0 == a)
        .map(|l| l.1)
        .collect();
    assert_eq!(on_a, vec![dec!(13.00), dec!(81.00)]);
    assert_eq!(balance(&pool, seeded.company_id, a).await, dec!(0));
    assert_eq!(balance(&pool, seeded.company_id, b).await, dec!(0));
}

/// AC-1, M4 — arrondi à 5 centimes positif (dernière ligne au crédit) puis
/// négatif (au débit) : la TVA se lit sur les bonnes lignes — l'arrondi n'est pas
/// lu comme une ligne de TVA —, l'arrondi reste contre-passé sur son compte.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_facture_arrondie_positive_et_negative(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let rounding_account =
        kesh_db::test_fixtures::designate_rounding_account(&pool, seeded.company_id)
            .await
            .expect("compte d'arrondi");
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;

    // 114.00 × 1.081 = 123.234 → TVA 9.23, TTC brut 123.23 → 123.25 (+0.02) ;
    // 113.99 × 1.081 → TVA 9.23, TTC brut 123.22 → 123.20 (−0.02).
    let mut signs = Vec::new();
    for price in [dec!(114.00), dec!(113.99)] {
        let invoice_id = create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), price)]).await;
        let rounding: Decimal =
            sqlx::query_scalar("SELECT rounding_amount FROM invoices WHERE id = ?")
                .bind(invoice_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        signs.push(rounding.is_sign_positive() && !rounding.is_zero());
        assert!(!rounding.is_zero(), "montage : un arrondi est posé");
        designate_vat(&pool, &seeded, Some(b)).await;
        let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
            .await
            .expect("avoir d'une facture arrondie");
        let lines = lines_of(&pool, issued.journal_entry.entry.id).await;
        assert!(
            lines.contains(&(a, dec!(9.23), dec!(0))),
            "TVA sur A : {lines:?}"
        );
        assert_eq!(lines.last().unwrap().0, rounding_account);
        designate_vat(&pool, &seeded, Some(a)).await;
    }
    assert_eq!(signs, vec![true, false], "un arrondi positif, puis négatif");
    assert_eq!(balance(&pool, seeded.company_id, a).await, dec!(0));
    assert_eq!(balance(&pool, seeded.company_id, b).await, dec!(0));
    assert_eq!(
        balance(&pool, seeded.company_id, rounding_account).await,
        dec!(0)
    );
}

/// AC-1 — deux taux dont l'un a une TVA agrégée nulle (aucune ligne écrite) :
/// `expected` ne porte que l'autre, la lecture passe.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_un_taux_dont_la_tva_arrondit_a_zero(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    // 0.10 × 2.6 % = 0.0026 → 0.00 : la ligne à 2.60 % n'écrit aucune TVA.
    let invoice_id = create_and_validate(
        &pool,
        &seeded,
        contact,
        &[(dec!(8.10), dec!(100.00)), (dec!(2.60), dec!(0.10))],
    )
    .await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;
    assert_eq!(sale_vat_lines_on(&pool, invoice_id, a).await.len(), 1);

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir");
    let on_a: Vec<Decimal> = lines_of(&pool, issued.journal_entry.entry.id)
        .await
        .iter()
        .filter(|l| l.0 == a)
        .map(|l| l.1)
        .collect();
    assert_eq!(on_a, vec![dec!(8.10)]);
}

/// AC-1 — facture sans TVA : aucune ligne de TVA lue ni écrite, aucun refus ; le
/// réglage de TVA due peut être vide.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_facture_sans_tva(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id = create_and_validate(&pool, &seeded, contact, &[(dec!(0), dec!(500.00))]).await;
    designate_vat(&pool, &seeded, None).await;

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir sans TVA");
    assert_eq!(issued.journal_entry.lines.len(), 2, "créance et produit");
}

/// AC-2, M2 — une ligne de TVA de l'écriture de vente retouchée en base : `409
/// SALE_VAT_NOT_FOUND`, rien n'est écrit (ni avoir, ni numéro, ni écriture).
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_ecriture_de_vente_retouchee_refuse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let lines = sale_vat_lines_on(&pool, invoice_id, seeded.accounts["2000"]).await;
    sqlx::query("UPDATE journal_entry_lines SET credit = 80.00 WHERE id = ?")
        .bind(lines[0].0)
        .execute(&pool)
        .await
        .unwrap();
    let entries_before = count_entries(&pool).await;

    let err = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect_err("TVA de la vente introuvable");
    assert_eq!(err.error_code(), "SALE_VAT_NOT_FOUND", "{err:?}");
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// AC-4 — le compte de TVA de la vente (A) archivé, le réglage pointant un
/// compte actif B : le refus nommé `ACCOUNT_ARCHIVED` nomme **A**, rien n'est
/// écrit. (Le refus existant, quand le réglage n'a pas changé, reste couvert par
/// `credit_note_refused_when_vat_payable_archived`.)
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_compte_tva_archive_refuse(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;
    archive(&pool, a).await;
    let entries_before = count_entries(&pool).await;

    let err = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect_err("TVA de la vente archivée");
    assert_eq!(archived_of(&err), vec![(a, Some("2000".to_string()))]);
    assert_nothing_written(&pool, invoice_id, entries_before).await;
}

/// AC-4 (i, iv), M7 — le verrou et la liste des comptes archivés se tirent des
/// lignes lues : le réglage pointe un compte B **archivé**, la vente est sur A
/// actif → l'avoir passe.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_verrou_et_archives_tires_des_lignes_lues(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id =
        create_and_validate(&pool, &seeded, contact, &[(dec!(8.10), dec!(1000.00))]).await;
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;
    archive(&pool, b).await;

    emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("le compte des réglages, archivé, n'est pas celui de la vente");
    assert_eq!(
        balance(&pool, seeded.company_id, seeded.accounts["2000"]).await,
        dec!(0)
    );
}

/// AC-1 — des attributs `tax` posés par recodage sur **une seule** des deux
/// lignes de TVA (somme ≠ attendu) : lecture positionnelle, l'avoir passe sur le
/// compte de la vente.
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_vente_recodee_en_partie(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id = create_and_validate(
        &pool,
        &seeded,
        contact,
        &[(dec!(8.10), dec!(1000.00)), (dec!(2.60), dec!(500.00))],
    )
    .await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;
    let lines = sale_vat_lines_on(&pool, invoice_id, a).await;
    code_lines(&pool, &seeded, &[lines[0].0]).await;

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir d'une vente recodée en partie");
    let on_a: Vec<Decimal> = lines_of(&pool, issued.journal_entry.entry.id)
        .await
        .iter()
        .filter(|l| l.0 == a)
        .map(|l| l.1)
        .collect();
    assert_eq!(on_a, vec![dec!(13.00), dec!(81.00)]);
}

/// AC-3, C-1-7 — une vente codée (lignes `tax` dont la somme égale l'attendu,
/// construite à la main) : l'avoir contre-passe chaque ligne `tax` sur son compte,
/// **sans attribut `vat`** (aucun `TAX_LINE_WITHOUT_BASE`).
#[sqlx::test(migrations = "./test-schema")]
async fn avoir_vente_codee_sans_attribut(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact = make_contact(&pool, seeded.company_id, seeded.admin_user_id).await;
    let invoice_id = create_and_validate(
        &pool,
        &seeded,
        contact,
        &[(dec!(8.10), dec!(1000.00)), (dec!(2.60), dec!(500.00))],
    )
    .await;
    let a = seeded.accounts["2000"];
    let b = new_vat_account(&pool, &seeded, "2001").await;
    designate_vat(&pool, &seeded, Some(b)).await;
    let lines = sale_vat_lines_on(&pool, invoice_id, a).await;
    let ids: Vec<i64> = lines.iter().map(|l| l.0).collect();
    code_lines(&pool, &seeded, &ids).await;

    let issued = emit(&pool, &seeded, invoice_id, d(2026, 7, 1))
        .await
        .expect("avoir d'une vente codée");
    let entry_id = issued.journal_entry.entry.id;
    let on_a: Vec<Decimal> = lines_of(&pool, entry_id)
        .await
        .iter()
        .filter(|l| l.0 == a)
        .map(|l| l.1)
        .collect();
    assert_eq!(on_a, vec![dec!(13.00), dec!(81.00)]);
    let attributed: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ? AND \
         (vat_code_id IS NOT NULL OR vat_role IS NOT NULL OR vat_group IS NOT NULL)",
    )
    .bind(entry_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(attributed, 0, "aucun attribut de TVA sur l'avoir");
}
