//! Test de parité 4-voies du TTC canonique (#246, Story 21-2a).
//!
//! Le TTC d'une facture a QUATRE définitions qui DOIVENT coïncider au centime :
//!   1. le pied Rust (`kesh_core::accounting::pied`, Story 85-3 ; avant elle,
//!      `invoice_total_ttc`), selon la règle de la pièce ;
//!   2. la forme SQL **scalaire** (`INVOICE_TTC_SUBQUERY_SQL`, sous-requête
//!      corrélée — 1er usage de `ROUND` SQL du projet) ;
//!   3. la forme SQL **agrégat** (`INVOICE_TTC_DERIVED_JOIN_SQL`, via
//!      `due_dates_summary`) ;
//!   4. le débit créance de l'écriture comptable (`generate_invoice_journal_lines`).
//!
//! Chaque forme SQL porte son propre `ROUND` — tester l'une ne couvre PAS
//! l'autre (validate V3-3). Les lignes seedées incluent les cas d'arrondi
//! limites : half-away (123.455 → 123.46), sous-centime (0.05 @ 8.1 → TVA
//! 0.00 par ligne), taux 0.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une DB éphémère par test).

#[path = "support/jour.rs"]
mod jour;

use chrono::NaiveDate;
use jour::aujourd_hui_test;
use kesh_core::accounting::VatRounding;
use kesh_core::accounting::pied::ArrondiPied;
use kesh_db::entities::{Acteur, InvoiceLine};

/// Voie 1 — le pied Rust (Story 85-3), règle `per_line` des fixtures d'avant
/// 85-3, arrondi figé `arrondi` (ex-`invoice_total_ttc` / `_rounded`).
fn ttc_per_line(lines: &[InvoiceLine], arrondi: Decimal) -> Decimal {
    invoices::pied_des_lignes(
        &lines
            .iter()
            .map(invoices::ligne_pied_de_facture)
            .collect::<Vec<_>>(),
        VatRounding::PerLine,
        ArrondiPied::Fige(arrondi),
    )
    .expect("pied")
    .total
}
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{NewInvoice, NewInvoiceLine};
use kesh_db::repositories::invoices::{
    INVOICE_TTC_SUBQUERY_SQL, InvoiceListQuery, due_dates_summary,
};
use kesh_db::repositories::{contacts, invoices};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

#[sqlx::test(migrations = "./test-schema")]
async fn ttc_four_way_parity_mixed_rates_and_rounding_edges(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    // Story tva1-2a (#395) : le taux 1 % de l'arrondi limite n'est pas un taux
    // suisse ; le test le déclare (la validation contrôle les taux à la date).
    kesh_db::test_fixtures::declare_custom_vat_rate(&pool, seeded.company_id, dec!(1.00))
        .await
        .unwrap();
    let contact_id = contacts::create(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Client Parité TTC".into(),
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
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("create contact")
    .id;

    // Lignes à quantité 1 (line_total = unit_price), taux mixtes + arrondis limites.
    let line_specs: &[(Decimal, Decimal)] = &[
        (dec!(8.10), dec!(100.00)),   // TVA 8.10
        (dec!(1.00), dec!(12345.50)), // 123.455 → 123.46 (half-away)
        (dec!(2.60), dec!(50.00)),    // 1.30
        (dec!(0.00), dec!(10.00)),    // taux 0 → 0.00
        (dec!(8.10), dec!(0.05)),     // 0.004050 → 0.00 (sous-centime, ×2 :
        (dec!(8.10), dec!(0.05)),     //  les arrondis PAR LIGNE s'additionnent)
    ];
    let new = NewInvoice {
        vat_rounding: Default::default(),
        reverse_charge: None,
        company_id: seeded.company_id,
        contact_id,
        date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
        due_date: None,
        payment_terms: None,
        project_id: None,
        lines: line_specs
            .iter()
            .map(|(rate, price)| NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Ligne parité".into(),
                quantity: dec!(1),
                unit_price: *price,
                vat_rate: *rate,
            })
            .collect(),
    };
    let (inv, lines) = invoices::create(&pool, Acteur::utilisateur(seeded.admin_user_id), new)
        .await
        .expect("create invoice");

    // Voie 1 — helper Rust canonique.
    let rust_ttc = ttc_per_line(&lines, Decimal::ZERO);

    // Voie 2 — forme SQL scalaire (sous-requête corrélée, alias `i` requis).
    let sql_scalar_ttc: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
    )))
    .bind(inv.id)
    .fetch_one(&pool)
    .await
    .expect("scalar ttc query");
    assert_eq!(
        sql_scalar_ttc, rust_ttc,
        "forme SQL scalaire ≠ helper Rust (ROUND vs MidpointAwayFromZero ?)"
    );

    // Story 25-4-c4-a : un compte d'arrondi désigné — l'arrondi à 5 centimes,
    // actif par défaut, fait partie de ce que les quatre voies doivent tenir
    // d'accord une fois la pièce validée (12638.46 → 12638.45, arrondi NÉGATIF).
    kesh_db::test_fixtures::designate_rounding_account(&pool, seeded.company_id)
        .await
        .expect("compte d'arrondi");

    // Voie 4 — débit créance de l'écriture (validation de la facture).
    let validated = invoices::validate_invoice(
        &pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate invoice");
    let receivable = seeded.accounts["1100"];
    let creance = validated
        .journal_entry
        .lines
        .iter()
        .find(|l| l.account_id == receivable)
        .expect("ligne créance");
    let rounding = validated.invoice.rounding_amount;
    assert_eq!(rounding, dec!(-0.01), "arrondi figé à la validation");
    let rust_ttc_rounded = ttc_per_line(&lines, rounding);
    assert_eq!(
        creance.debit, rust_ttc_rounded,
        "débit créance ≠ helper Rust arrondi (équivalence par associativité violée ?)"
    );
    // Voie 2 rejouée sur la pièce validée : la forme scalaire porte l'arrondi figé.
    let sql_scalar_ttc_validated: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
    )))
    .bind(inv.id)
    .fetch_one(&pool)
    .await
    .expect("scalar ttc query");
    assert_eq!(
        sql_scalar_ttc_validated, rust_ttc_rounded,
        "forme scalaire, arrondi compris"
    );

    // Voie 3 — forme SQL agrégat (table dérivée) via due_dates_summary.
    // La facture validée impayée est la seule de la company → unpaid_total = son TTC.
    let summary = due_dates_summary(
        &pool,
        seeded.company_id,
        &InvoiceListQuery::default(),
        aujourd_hui_test(),
    )
    .await
    .expect("summary");
    assert_eq!(summary.unpaid_count, 1);
    assert_eq!(
        summary.unpaid_total, rust_ttc_rounded,
        "forme SQL agrégat (table dérivée) ≠ helper Rust arrondi"
    );

    // Valeur absolue attendue (fige le comportement, indépendamment des 4 voies) :
    // HT = 12505.60 ; TVA = 8.10 + 123.46 + 1.30 + 0 + 0.00 + 0.00 = 132.86 ;
    // TTC brut 12638.46, arrondi à 5 centimes 12638.45.
    assert_eq!(rust_ttc, dec!(12638.46));
    assert_eq!(rust_ttc_rounded, dec!(12638.45));
}

/// La colonne calculée `total_ttc` des items de liste (forme scalaire dans le
/// SELECT) coïncide avec le helper — et une facture à taux 0 a TTC = HT.
#[sqlx::test(migrations = "./test-schema")]
async fn list_items_total_ttc_matches_helper(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let contact_id = contacts::create(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Client Liste TTC".into(),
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
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("create contact")
    .id;

    for (rate, price, expected_ttc) in [
        (dec!(8.10), dec!(100.00), dec!(108.10)),
        (dec!(0.00), dec!(1234.56), dec!(1234.56)), // taux 0 → TTC = HT
    ] {
        let new = NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id,
            date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Ligne".into(),
                quantity: dec!(1),
                unit_price: price,
                vat_rate: rate,
            }],
        };
        let (inv, lines) = invoices::create(&pool, Acteur::utilisateur(seeded.admin_user_id), new)
            .await
            .expect("create invoice");
        assert_eq!(ttc_per_line(&lines, Decimal::ZERO), expected_ttc);

        // NB : `InvoiceListQuery::default()` (derive) a `limit: 0` → LIMIT 0.
        let result = invoices::list_by_company_paginated(
            &pool,
            seeded.company_id,
            InvoiceListQuery {
                limit: 50,
                ..Default::default()
            },
            aujourd_hui_test(),
        )
        .await
        .expect("list");
        let item = result
            .items
            .iter()
            .find(|it| it.id == inv.id)
            .expect("item présent");
        assert_eq!(item.total_ttc, expected_ttc, "colonne SQL total_ttc");
        assert_eq!(item.total_amount, price, "total_amount reste HT");
    }
}

/// Story 49-1a (#1242) — T8 (AC10 b) : les quatre voies du TTC restent
/// d'accord, au centime, sur une facture qui porte un titre et un commentaire
/// (lignes neutres, créées **par le dépôt**), et donnent le TTC de la même
/// facture sans eux.
#[sqlx::test(migrations = "./test-schema")]
async fn ttc_four_way_parity_with_unpriced_lines(pool: MySqlPool) {
    use kesh_db::entities::LineType;

    let seeded = seed_accounting_company(&pool).await.unwrap();
    // Story tva1-2a (#395) : le taux 1 % déclaré, comme au test précédent.
    kesh_db::test_fixtures::declare_custom_vat_rate(&pool, seeded.company_id, dec!(1.00))
        .await
        .unwrap();
    let contact_id: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client Parité TTC 49-1a', TRUE)",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let ligne = |lt: LineType, rate: Decimal, price: Decimal| NewInvoiceLine {
        vat_code_id: None,
        price_type: Default::default(),
        description: "Ligne".into(),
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
    let lines = vec![
        ligne(LineType::Heading, Decimal::ZERO, Decimal::ZERO),
        ligne(LineType::Priced, dec!(8.10), dec!(100.00)),
        ligne(LineType::Comment, Decimal::ZERO, Decimal::ZERO),
        ligne(LineType::Priced, dec!(1.00), dec!(12345.50)),
        ligne(LineType::Priced, dec!(2.60), dec!(50.00)),
    ];
    let (inv, lignes) = invoices::create(
        &pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: seeded.company_id,
            contact_id,
            date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
            due_date: None,
            payment_terms: None,
            project_id: None,
            lines,
        },
    )
    .await
    .expect("create invoice");

    // Voie 1 — Rust, toutes lignes, et sur les seules lignes chiffrées.
    let rust_ttc = ttc_per_line(&lignes, Decimal::ZERO);
    let chiffrees = ttc_per_line(
        &lignes
            .iter()
            .filter(|l| l.line_type == LineType::Priced)
            .cloned()
            .collect::<Vec<_>>(),
        Decimal::ZERO,
    );
    assert_eq!(rust_ttc, chiffrees);
    // 100 + 8.10 ; 12345.50 + 123.46 ; 50 + 1.30.
    assert_eq!(rust_ttc, dec!(12628.36));

    // Voie 2 — SQL scalaire.
    let scalaire: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
    )))
    .bind(inv.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(scalaire, rust_ttc);

    // Voie 4 — débit créance de l'écriture ; voie 3 — agrégat.
    kesh_db::test_fixtures::designate_rounding_account(&pool, seeded.company_id)
        .await
        .expect("compte d'arrondi");
    let validated = invoices::validate_invoice(
        &pool,
        seeded.company_id,
        inv.id,
        Acteur::utilisateur(seeded.admin_user_id),
    )
    .await
    .expect("validate invoice");
    let rounded = ttc_per_line(&lignes, validated.invoice.rounding_amount);
    let creance = validated
        .journal_entry
        .lines
        .iter()
        .find(|l| l.account_id == seeded.accounts["1100"])
        .expect("ligne créance");
    assert_eq!(creance.debit, rounded);
    let summary = due_dates_summary(
        &pool,
        seeded.company_id,
        &InvoiceListQuery::default(),
        aujourd_hui_test(),
    )
    .await
    .expect("summary");
    assert_eq!(summary.unpaid_total, rounded);
    assert_eq!(rounded, dec!(12628.35));
}

/// Story 85-3 (AC-6, AC-11, AC-13) — la parité des **deux règles**, factures
/// **et avoirs**, sur des pièces du générateur d'AC-2 (`pied_generateur`, graine
/// fixe) : pour chaque pièce, `per_line` et `per_rate` en alternance, le pied Rust
/// égale la forme scalaire et la forme jointe du TTC ; validée, il égale encore
/// le débit créance de l'écriture (quatrième voie) ; créditée, le TTC de l'avoir
/// (formes scalaire et jointe, liste) égale le pied de l'avoir et le reste dû
/// tombe à zéro ; le reste dû scalaire égale le reste dû joint.
#[sqlx::test(migrations = "./test-schema")]
async fn parite_des_deux_regles_sur_le_generateur(pool: MySqlPool) {
    use kesh_core::accounting::pied_generateur::{GRAINE, Lcg, piece_aux_taux};
    use kesh_db::entities::NewCreditNote;
    use kesh_db::repositories::credit_notes;
    use kesh_db::repositories::invoice_settlements::{
        INVOICE_AMOUNT_DUE_DERIVED_SQL, INVOICE_CREDITED_DERIVED_JOIN_SQL,
        INVOICE_CREDITED_SUBQUERY_SQL, amount_due, amount_due_derived_joins,
    };
    use kesh_db::repositories::invoices::{INVOICE_TTC_DERIVED_JOIN_SQL, INVOICE_TTC_DERIVED_SQL};

    let seeded = seed_accounting_company(&pool).await.unwrap();
    kesh_db::test_fixtures::designate_rounding_account(&pool, seeded.company_id)
        .await
        .expect("compte d'arrondi");
    let contact_id: i64 = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client Parité 85-3', TRUE)",
    )
    .bind(seeded.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;

    // Les taux en vigueur à la date des pièces (la validation les contrôle).
    let taux = [dec!(8.10), dec!(2.60), dec!(3.80), dec!(0)];
    let mut g = Lcg(GRAINE);
    let mut pieces: Vec<(i64, VatRounding)> = Vec::new();
    let mut regles_differentes = 0;
    for i in 0..48 {
        let regle = if i % 2 == 0 {
            VatRounding::PerRate
        } else {
            VatRounding::PerLine
        };
        let lignes = piece_aux_taux(&mut g, &taux);
        let (inv, lines) = invoices::create(
            &pool,
            Acteur::utilisateur(seeded.admin_user_id),
            NewInvoice {
                vat_rounding: regle,
                reverse_charge: None,
                company_id: seeded.company_id,
                contact_id,
                date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
                due_date: None,
                payment_terms: None,
                project_id: None,
                lines: lignes
                    .iter()
                    .map(|l| NewInvoiceLine {
                        vat_code_id: None,
                        price_type: Default::default(),
                        revenue_account_id: None,
                        line_type: kesh_db::entities::LineType::Priced,
                        description: "Ligne générée".into(),
                        quantity: dec!(1),
                        unit_price: l.montant,
                        vat_rate: l.taux,
                    })
                    .collect(),
            },
        )
        .await
        .unwrap_or_else(|e| panic!("graine {GRAINE:#x}, pièce {i} : {e:?}"));
        assert_eq!(inv.vat_rounding, regle, "la règle est écrite à la création");
        let pied_de = |r: VatRounding| {
            invoices::pied_des_lignes(
                &lines
                    .iter()
                    .map(invoices::ligne_pied_de_facture)
                    .collect::<Vec<_>>(),
                r,
                ArrondiPied::Fige(Decimal::ZERO),
            )
            .unwrap()
            .total
        };
        if pied_de(VatRounding::PerRate) != pied_de(VatRounding::PerLine) {
            regles_differentes += 1;
        }
        pieces.push((inv.id, regle));
    }
    assert!(
        regles_differentes >= 3,
        "le générateur doit produire des pièces où les deux règles diffèrent ({regles_differentes})"
    );

    // Les trois voies SQL et Rust, brouillons puis pièces validées.
    async fn verifier(pool: &MySqlPool, company_id: i64, id: i64, quoi: &str) -> Decimal {
        let (facture, lignes) = invoices::find_by_id_with_lines(pool, company_id, id)
            .await
            .unwrap()
            .unwrap();
        let rust = invoices::pied_de_facture(&facture, &lignes).unwrap().total;
        let scalaire: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
        )))
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
        let jointe: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {INVOICE_TTC_DERIVED_SQL} FROM invoices i {INVOICE_TTC_DERIVED_JOIN_SQL} \
             WHERE i.id = ?"
        )))
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap();
        assert_eq!(
            scalaire, rust,
            "{quoi} {id} ({}) : scalaire",
            facture.vat_rounding
        );
        assert_eq!(
            jointe, rust,
            "{quoi} {id} ({}) : jointe",
            facture.vat_rounding
        );
        rust
    }
    for (id, _) in &pieces {
        verifier(&pool, seeded.company_id, *id, "brouillon").await;
    }

    let mut validees = Vec::new();
    for (k, (id, regle)) in pieces.iter().enumerate() {
        let Ok(v) = invoices::validate_invoice(
            &pool,
            seeded.company_id,
            *id,
            Acteur::utilisateur(seeded.admin_user_id),
        )
        .await
        else {
            continue; // pièce à zéro : refusée, hors parité
        };
        let total = verifier(&pool, seeded.company_id, *id, "validée").await;
        let creance = v
            .journal_entry
            .lines
            .iter()
            .find(|l| l.account_id == seeded.accounts["1100"])
            .expect("créance");
        assert_eq!(
            creance.debit, total,
            "pièce {id} ({regle}) : débit créance = total du pied"
        );
        validees.push((k, *id, *regle));
    }
    assert!(validees.len() >= 40, "pièces validées : {}", validees.len());

    // Un avoir total sur une pièce validée sur deux.
    let mut creditees = 0;
    for (k, id, regle) in &validees {
        if k % 2 != 0 {
            continue;
        }
        let avoir = credit_notes::create_credit_note(
            &pool,
            NewCreditNote {
                company_id: seeded.company_id,
                invoice_id: *id,
                date: NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
            },
            Acteur::utilisateur(seeded.admin_user_id),
        )
        .await
        .unwrap_or_else(|e| panic!("avoir de la pièce {id} ({regle}) : {e:?}"));
        creditees += 1;
        assert_eq!(
            avoir.credit_note.vat_rounding, *regle,
            "l'avoir prend la règle de la facture"
        );
        let pied_avoir = invoices::pied_d_avoir(&avoir.credit_note, &avoir.lines)
            .unwrap()
            .total;
        let scalaire: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT {INVOICE_CREDITED_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
        )))
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        let jointe: Decimal = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COALESCE(cnt.credited, 0) FROM invoices i {INVOICE_CREDITED_DERIVED_JOIN_SQL} \
             WHERE i.id = ?"
        )))
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(scalaire, pied_avoir, "avoir de {id} ({regle}) : scalaire");
        assert_eq!(jointe, pied_avoir, "avoir de {id} ({regle}) : jointe");
        // L'avoir éteint exactement le total de sa facture (AC-13).
        assert_eq!(
            amount_due(&pool, *id).await.unwrap(),
            Decimal::ZERO,
            "reste dû de {id}"
        );
        // Le crédit de créance de la contre-passation égale le pied de l'avoir.
        let credit_creance: Decimal = avoir
            .journal_entry
            .lines
            .iter()
            .filter(|l| l.account_id == seeded.accounts["1100"])
            .map(|l| l.credit)
            .sum();
        assert_eq!(
            credit_creance, pied_avoir,
            "avoir de {id} : crédit de créance"
        );
    }
    assert!(creditees >= 20);
    let (liste, _) = credit_notes::list(&pool, seeded.company_id, 500, 0)
        .await
        .unwrap();
    for item in &liste {
        let (cn, lignes) = credit_notes::get(&pool, seeded.company_id, item.credit_note.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            item.total_ttc,
            invoices::pied_d_avoir(&cn, &lignes).unwrap().total,
            "liste des avoirs"
        );
    }

    // Reste dû : scalaire = joint, pour toutes les pièces.
    let joints: Vec<(i64, Decimal)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT i.id, {INVOICE_AMOUNT_DUE_DERIVED_SQL} FROM invoices i {} WHERE i.company_id = ?",
        amount_due_derived_joins()
    )))
    .bind(seeded.company_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(joints.len(), pieces.len());
    for (id, joint) in joints {
        assert_eq!(
            amount_due(&pool, id).await.unwrap(),
            joint,
            "reste dû de {id}"
        );
    }
}
