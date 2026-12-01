//! Tests d'intégration du repo `invoice_reminders` (Story 21-5a, #231).
//!
//! Couvre : insert append-only, `current_level` = MAX(level_number) des non-annulés,
//! `cancel_in_tx` soft (exclut du MAX), `list_for_invoice` (annulés inclus),
//! scoping company (cross-tenant → vide / not-found).

use chrono::NaiveDateTime;
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewCompany, NewInvoiceReminder, OrgType, ReminderChannel};
use kesh_db::repositories::{companies, invoice_reminders};
use rust_decimal::Decimal;
use sqlx::MySqlPool;

async fn create_test_company(pool: &MySqlPool, name: &str) -> i64 {
    companies::create(
        pool,
        NewCompany {
            name: name.to_string(),
            first_name: None,
            last_name: None,
            address_structured: StructuredAddress {
                street: "Rue Test".into(),
                building: "1".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: OrgType::Pme,
            accounting_language: Language::Fr,
            instance_language: Language::Fr,
        },
    )
    .await
    .expect("create test company")
    .id
}

/// Seed un contact + une facture validée, retourne l'`invoice_id`.
async fn create_test_invoice(pool: &MySqlPool, company_id: i64) -> i64 {
    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', 'Débiteur Test') RETURNING id",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .expect("insert contact");

    // `draft` : le repo `invoice_reminders` ne dépend pas du statut de la facture,
    // et `validated` imposerait un `journal_entry_id` (CHECK chk_invoices_validated_has_je).
    sqlx::query_scalar(
        "INSERT INTO invoices (company_id, contact_id, status, date, due_date, total_amount) \
         VALUES (?, ?, 'draft', '2026-06-01', '2026-06-30', 1000.00) RETURNING id",
    )
    .bind(company_id)
    .bind(contact_id)
    .fetch_one(pool)
    .await
    .expect("insert invoice")
}

fn ts(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").expect("ts")
}

fn manual_reminder(
    company_id: i64,
    invoice_id: i64,
    level: i16,
    fee: &str,
    sent: &str,
) -> NewInvoiceReminder {
    NewInvoiceReminder {
        company_id,
        invoice_id,
        level_number: level,
        fee_amount: fee.parse::<Decimal>().unwrap(),
        sent_at: ts(sent),
        channel: ReminderChannel::Manual,
        sent_to: None,
        subject: format!("Rappel manuel — niveau {level}"),
        body: "corps".into(),
        note: Some("note".into()),
        actor_user_id: None,
    }
}

/// Story 21-5b (code review Pass 4) — verrouille le mapping d'erreur d'un INSERT sur
/// une facture disparue.
///
/// `insert_in_tx` fait un INSERT nu : c'est la **FK** `invoice_reminders.invoice_id`
/// qui saute (MySQL 1452 → [`DbError::ForeignKeyViolation`]), **pas** un `NotFound`.
/// La distinction n'est pas cosmétique : `send_reminder` s'en sert pour choisir entre
/// « rappel envoyé mais facture disparue » (#219) et « envoyé mais non enregistré ».
/// Tester `NotFound` seul rendait le premier inatteignable et annonçait un simple
/// hoquet DB sur une vraie suppression.
#[sqlx::test(migrations = "./test-schema")]
async fn insert_on_deleted_invoice_is_foreign_key_violation(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "FK Test SA").await;
    let invoice_id = create_test_invoice(&pool, company_id).await;

    // La facture disparaît (course #219 : entre le verrou pré-SMTP et l'enregistrement).
    sqlx::query("DELETE FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .execute(&pool)
        .await
        .expect("delete invoice");

    let mut tx = pool.begin().await.unwrap();
    let err = invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 1, "20.00", "2026-07-16 10:00:00"),
    )
    .await
    .expect_err("INSERT sur facture supprimée doit échouer");

    assert!(
        matches!(err, kesh_db::errors::DbError::ForeignKeyViolation(_)),
        "facture disparue → ForeignKeyViolation (MySQL 1452), et NON NotFound — \
         obtenu {err:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn insert_and_current_level_uses_max_non_cancelled(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Reminder Co").await;
    let invoice_id = create_test_invoice(&pool, company_id).await;

    // Aucun rappel → niveau courant 0.
    assert_eq!(
        invoice_reminders::current_level(&pool, company_id, invoice_id)
            .await
            .unwrap(),
        0
    );

    // Insère niveau 1 puis 2.
    let mut tx = pool.begin().await.unwrap();
    let r1 = invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 1, "0.00", "2026-07-10 09:00:00"),
    )
    .await
    .unwrap();
    invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 2, "20.00", "2026-07-20 09:00:00"),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(
        invoice_reminders::current_level(&pool, company_id, invoice_id)
            .await
            .unwrap(),
        2
    );
    assert_eq!(r1.channel, "manual");
    assert_eq!(r1.fee_amount, Decimal::new(0, 2));
    assert!(r1.cancelled_at.is_none());
}

#[sqlx::test(migrations = "./test-schema")]
async fn cancel_soft_excludes_from_max_level(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Cancel Co").await;
    let invoice_id = create_test_invoice(&pool, company_id).await;

    let mut tx = pool.begin().await.unwrap();
    invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 1, "0.00", "2026-07-10 09:00:00"),
    )
    .await
    .unwrap();
    let r2 = invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 2, "20.00", "2026-07-20 09:00:00"),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        invoice_reminders::current_level(&pool, company_id, invoice_id)
            .await
            .unwrap(),
        2
    );

    // Annule le niveau 2 → le niveau courant retombe à 1.
    let mut tx = pool.begin().await.unwrap();
    let cancelled = invoice_reminders::cancel_in_tx(&mut tx, company_id, r2.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(cancelled);
    assert_eq!(
        invoice_reminders::current_level(&pool, company_id, invoice_id)
            .await
            .unwrap(),
        1
    );

    // Ré-annulation idempotente → false (déjà annulé).
    let mut tx = pool.begin().await.unwrap();
    let again = invoice_reminders::cancel_in_tx(&mut tx, company_id, r2.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(!again);

    // La ligne annulée reste dans l'historique (append-only).
    let history = invoice_reminders::list_for_invoice(&pool, company_id, invoice_id)
        .await
        .unwrap();
    assert_eq!(history.len(), 2);
    assert!(
        history
            .iter()
            .any(|r| r.id == r2.id && r.cancelled_at.is_some())
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn sum_fees_deduped_excludes_level_and_cancelled(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Fees Co").await;
    let invoice_id = create_test_invoice(&pool, company_id).await;

    let mut tx = pool.begin().await.unwrap();
    // Niveau 1 (0), niveau 2 (20), niveau 2 ré-émis (25 — D18), niveau 3 (40 puis annulé).
    invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 1, "0.00", "2026-07-01 09:00:00"),
    )
    .await
    .unwrap();
    invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 2, "20.00", "2026-07-10 09:00:00"),
    )
    .await
    .unwrap();
    invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 2, "25.00", "2026-07-12 09:00:00"),
    )
    .await
    .unwrap();
    let r3 = invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_id, 3, "40.00", "2026-07-20 09:00:00"),
    )
    .await
    .unwrap();
    invoice_reminders::cancel_in_tx(&mut tx, company_id, r3.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // En excluant le niveau 3 (celui en cours d'envoi) : dédup par niveau → niv1(0) + niv2(MAX(20,25)=25) = 25.
    // Le niveau 3 est annulé donc absent de toute façon.
    let sum = invoice_reminders::sum_fees_deduped_excluding(&pool, company_id, invoice_id, 3)
        .await
        .unwrap();
    assert_eq!(
        sum,
        Decimal::new(2500, 2),
        "dédup par niveau (MAX) + exclut annulés"
    );

    // En excluant le niveau 2 : seul niv1(0) reste = 0.
    let sum2 = invoice_reminders::sum_fees_deduped_excluding(&pool, company_id, invoice_id, 2)
        .await
        .unwrap();
    assert_eq!(sum2, Decimal::new(0, 2), "niveau 2 exclu");
}

/// Story 67-1a (M-P5-2, AC 1 et 9) — `sum_fees_deduped` (tous niveaux) : un niveau
/// ré-émis compte **une fois**, un rappel annulé est écarté. Mutations déclarées :
/// (m1) `SUM(fee_amount)` sans `GROUP BY level_number` → le premier cas rougit ;
/// (m2) retrait de `cancelled_at IS NULL` → le second cas rougit.
#[sqlx::test(migrations = "./test-schema")]
async fn sum_fees_deduped_counts_a_reissued_level_once_and_skips_cancelled(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Fees all Co").await;

    // Cas 1 — niveau 1 émis deux fois (20 puis 20) : F = 20, non 40.
    let invoice_a = create_test_invoice(&pool, company_id).await;
    let mut tx = pool.begin().await.unwrap();
    for sent in ["2026-07-01 09:00:00", "2026-07-02 09:00:00"] {
        invoice_reminders::insert_in_tx(
            &mut tx,
            &manual_reminder(company_id, invoice_a, 1, "20.00", sent),
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
    assert_eq!(
        invoice_reminders::sum_fees_deduped(&pool, company_id, invoice_a)
            .await
            .unwrap(),
        Decimal::new(2000, 2),
        "un niveau ré-émis compte une fois"
    );

    // Cas 2 — niveaux 1 (20) et 2 (40), le 2 annulé avant le règlement : F = F1.
    let invoice_b = create_test_invoice(&pool, company_id).await;
    let mut tx = pool.begin().await.unwrap();
    invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_b, 1, "20.00", "2026-07-01 09:00:00"),
    )
    .await
    .unwrap();
    let r2 = invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_id, invoice_b, 2, "40.00", "2026-07-10 09:00:00"),
    )
    .await
    .unwrap();
    invoice_reminders::cancel_in_tx(&mut tx, company_id, r2.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        invoice_reminders::sum_fees_deduped(&pool, company_id, invoice_b)
            .await
            .unwrap(),
        Decimal::new(2000, 2),
        "un rappel annulé est écarté"
    );

    // Sans rappel : zéro. Une autre société ne voit rien (scopé).
    let invoice_c = create_test_invoice(&pool, company_id).await;
    assert_eq!(
        invoice_reminders::sum_fees_deduped(&pool, company_id, invoice_c)
            .await
            .unwrap(),
        Decimal::ZERO
    );
    assert_eq!(
        invoice_reminders::sum_fees_deduped(&pool, company_id + 999, invoice_a)
            .await
            .unwrap(),
        Decimal::ZERO
    );
}

/// Pose les rappels `(niveau, frais, envoi)` sur une facture neuve, annule ceux
/// dont l'indice figure dans `cancel`, et rend la facture.
async fn invoice_with_reminders(
    pool: &MySqlPool,
    company_id: i64,
    reminders: &[(i16, &str, &str)],
    cancel: &[usize],
) -> i64 {
    let invoice_id = create_test_invoice(pool, company_id).await;
    let mut tx = pool.begin().await.unwrap();
    let mut ids = Vec::new();
    for (level, fee, sent) in reminders {
        let r = invoice_reminders::insert_in_tx(
            &mut tx,
            &manual_reminder(company_id, invoice_id, *level, fee, sent),
        )
        .await
        .unwrap();
        ids.push(r.id);
    }
    for k in cancel {
        invoice_reminders::cancel_in_tx(&mut tx, company_id, ids[*k])
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    invoice_id
}

/// Un cas : nom, rappels `(niveau, frais, envoi)`, indices annulés, `F` attendu.
type CasF<'a> = (&'a str, Vec<(i16, &'a str, &'a str)>, Vec<usize>, &'a str);

/// Story 67-1a (AC 3, D28) — `F` = somme, par niveau, des frais du **dernier rappel
/// non annulé** (plus grand `id`) du niveau ; trois sites, une définition (la forme
/// scalaire, la forme qui exclut un niveau, la jointure des propositions).
///
/// Mutations : (m1) retrait du `GROUP BY level_number` → « 20, 20, 30 » rouge ;
/// (m1b) somme de tous les rappels non annulés → « 20, 20 » rouge ; (m2) retrait de
/// `cancelled_at IS NULL` → « 20, 10, le dernier annulé » rouge ; (m12) `MAX(fee_amount)`
/// à un seul site → « trois sites, une définition » rouge, à tous → « 20 puis 10 » rouge.
#[sqlx::test(migrations = "./test-schema")]
async fn f_is_the_last_active_reminder_of_each_level(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "D28 Co").await;
    let d = |s: &str| s.parse::<Decimal>().unwrap();
    let cases: Vec<CasF> = vec![
        (
            "niveau 1 émis deux fois",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (1, "20.00", "2026-01-06 09:00:00"),
            ],
            vec![],
            "20.00",
        ),
        (
            "20, 20 au niveau 1 et 30 au niveau 2",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (1, "20.00", "2026-01-06 09:00:00"),
                (2, "30.00", "2026-01-20 09:00:00"),
            ],
            vec![],
            "50.00",
        ),
        (
            "20 puis 10",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (1, "10.00", "2026-01-06 09:00:00"),
            ],
            vec![],
            "10.00",
        ),
        (
            "10 puis 20",
            vec![
                (1, "10.00", "2026-01-05 09:00:00"),
                (1, "20.00", "2026-01-06 09:00:00"),
            ],
            vec![],
            "20.00",
        ),
        (
            "20, 10, le dernier annulé",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (1, "10.00", "2026-01-06 09:00:00"),
            ],
            vec![1],
            "20.00",
        ),
        (
            "20, 10, le premier annulé",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (1, "10.00", "2026-01-06 09:00:00"),
            ],
            vec![0],
            "10.00",
        ),
        (
            "20, 10 au niveau 1 et 30 au niveau 2",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (1, "10.00", "2026-01-06 09:00:00"),
                (2, "30.00", "2026-01-20 09:00:00"),
            ],
            vec![],
            "40.00",
        ),
        (
            // Le dernier `id` fait foi même daté d'avant le précédent (construit au
            // dépôt : la route le refuse depuis la D29, sauf le même jour).
            "dernier id antidaté",
            vec![
                (1, "20.00", "2026-01-06 09:00:00"),
                (1, "10.00", "2026-01-05 09:00:00"),
            ],
            vec![],
            "10.00",
        ),
        (
            "niveau 2 annulé",
            vec![
                (1, "20.00", "2026-01-05 09:00:00"),
                (2, "30.00", "2026-01-20 09:00:00"),
            ],
            vec![1],
            "20.00",
        ),
    ];
    for (name, reminders, cancel, expected) in cases {
        let inv = invoice_with_reminders(&pool, company_id, &reminders, &cancel).await;
        let f = invoice_reminders::sum_fees_deduped(&pool, company_id, inv)
            .await
            .unwrap();
        assert_eq!(f, d(expected), "{name} : F");
        // Sans règlement, les frais non encaissés valent F, aux deux formes.
        assert_eq!(
            invoice_reminders::unpaid_fees(&pool, company_id, inv)
                .await
                .unwrap(),
            d(expected),
            "{name} : unpaid_fees"
        );
        assert_eq!(
            invoice_reminders::unpaid_fees_joined(&pool, company_id, inv)
                .await
                .unwrap(),
            d(expected),
            "{name} : forme jointe"
        );
    }

    // Trois sites, une définition, sur « 20 puis 10 » avec un niveau 2 à 30 :
    // exclure le niveau 2 rend les frais du dernier rappel du niveau 1.
    let inv = invoice_with_reminders(
        &pool,
        company_id,
        &[
            (1, "20.00", "2026-01-05 09:00:00"),
            (1, "10.00", "2026-01-06 09:00:00"),
            (2, "30.00", "2026-01-20 09:00:00"),
        ],
        &[],
    )
    .await;
    assert_eq!(
        invoice_reminders::sum_fees_deduped_excluding(&pool, company_id, inv, 2)
            .await
            .unwrap(),
        d("10.00"),
        "forme qui exclut un niveau"
    );
    // Simulation d'un envoi au niveau 1 à 5 : F des autres niveaux + 5.
    assert_eq!(
        invoice_reminders::unpaid_fees_if_sent(&pool, company_id, inv, 1, d("5.00"))
            .await
            .unwrap(),
        d("35.00"),
        "frais simulés d'un envoi"
    );
}

/// Story 67-1a (D28, D29) — le dernier rappel non annulé d'un niveau (plus grand
/// `id`), lu sous verrou : `id`, frais et date d'envoi. Mutation (m14c) : filtre
/// `cancelled_at IS NULL` retiré → le cas « dernier annulé » rouge.
#[sqlx::test(migrations = "./test-schema")]
async fn last_active_of_level_is_the_largest_non_cancelled_id(pool: MySqlPool) {
    let company_id = create_test_company(&pool, "Last Co").await;
    let inv = invoice_with_reminders(
        &pool,
        company_id,
        &[
            (1, "20.00", "2026-01-06 09:00:00"),
            (1, "10.00", "2026-01-05 09:00:00"),
            (1, "5.00", "2026-01-07 09:00:00"),
            (2, "30.00", "2026-01-20 09:00:00"),
        ],
        &[2],
    )
    .await;
    let mut tx = pool.begin().await.unwrap();
    let last = invoice_reminders::last_active_of_level_in_tx(&mut tx, company_id, inv, 1)
        .await
        .unwrap()
        .expect("un rappel non annulé");
    assert_eq!(last.fee_amount, "10.00".parse::<Decimal>().unwrap());
    assert_eq!(last.sent_at, ts("2026-01-05 09:00:00"));
    assert!(
        invoice_reminders::last_active_of_level_in_tx(&mut tx, company_id, inv, 3)
            .await
            .unwrap()
            .is_none()
    );
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn scoping_is_company_isolated(pool: MySqlPool) {
    let company_a = create_test_company(&pool, "Tenant A").await;
    let company_b = create_test_company(&pool, "Tenant B").await;
    let invoice_a = create_test_invoice(&pool, company_a).await;

    let mut tx = pool.begin().await.unwrap();
    let r = invoice_reminders::insert_in_tx(
        &mut tx,
        &manual_reminder(company_a, invoice_a, 1, "0.00", "2026-07-10 09:00:00"),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    // Company B ne voit rien de l'invoice de A.
    assert_eq!(
        invoice_reminders::current_level(&pool, company_b, invoice_a)
            .await
            .unwrap(),
        0
    );
    assert!(
        invoice_reminders::list_for_invoice(&pool, company_b, invoice_a)
            .await
            .unwrap()
            .is_empty()
    );

    // Annulation cross-tenant refusée (find scoped → pas d'update).
    let mut tx = pool.begin().await.unwrap();
    let cancelled = invoice_reminders::cancel_in_tx(&mut tx, company_b, r.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert!(!cancelled);
    // Toujours actif côté A.
    assert_eq!(
        invoice_reminders::current_level(&pool, company_a, invoice_a)
            .await
            .unwrap(),
        1
    );
}
