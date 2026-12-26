//! Le lecteur de la TVA d'une écriture de vente — Story 85-1 (#525, #1198).
//!
//! `invoice_settlements::sale_vat_lines` rend les lignes de TVA de l'écriture de
//! vente d'une facture, pour que l'avoir et le solde les contre-passent sur le
//! compte que la vente a crédité (et non sur celui des réglages du moment).
//! Forme codée (lignes de rôle lu dont la somme égale la TVA attendue) ou forme
//! positionnelle recoupée ; sinon `SALE_VAT_NOT_FOUND`.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{Acteur, NewInvoice, NewInvoiceLine};
use kesh_db::errors::DbError;
use kesh_db::repositories::invoice_settlements::{
    SALE_VAT_LINE_ROLES, SaleVatLine, sale_vat_lines, sale_vat_lines_with_roles,
};
use kesh_db::repositories::{contacts, invoices};
use kesh_db::test_fixtures::{SeededCompany, designate_rounding_account, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

async fn make_contact(pool: &MySqlPool, seeded: &SeededCompany) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(seeded.admin_user_id),
        NewContact {
            company_id: seeded.company_id,
            contact_type: ContactType::Entreprise,
            name: "Client lecteur".into(),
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
            vat_number: None,
            client_number: None,
            default_payment_terms: Some("30".into()),
            default_payment_terms_days: None,
            language: None,
            salutation: kesh_db::entities::contact::Salutation::Neutre,
        },
    )
    .await
    .expect("contact")
    .id
}

/// Une facture validée (écriture de vente réelle) : `(taux, HT)` par ligne.
/// Rend `(facture, écriture de vente, arrondi figé, lignes (HT, taux))`.
async fn validated(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    lines: &[(Decimal, Decimal)],
) -> (i64, i64, Decimal, Vec<(Decimal, Decimal)>) {
    let contact = make_contact(pool, seeded).await;
    let new = NewInvoice {
        company_id: seeded.company_id,
        contact_id: contact,
        date: NaiveDate::from_ymd_opt(2026, 6, 15).unwrap(),
        due_date: None,
        payment_terms: None,
        lines: lines
            .iter()
            .map(|(rate, price)| NewInvoiceLine {
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Ligne".into(),
                quantity: dec!(1),
                unit_price: *price,
                vat_rate: *rate,
                vat_code_id: None,
                price_type: Default::default(),
            })
            .collect(),
        project_id: None,
        vat_rounding: Default::default(),
        reverse_charge: None,
    };
    let (inv, _) = invoices::create(pool, Acteur::utilisateur(seeded.admin_user_id), new)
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
    let (entry, rounding): (i64, Decimal) =
        sqlx::query_as("SELECT journal_entry_id, rounding_amount FROM invoices WHERE id = ?")
            .bind(inv.id)
            .fetch_one(pool)
            .await
            .unwrap();
    // (HT, taux), comme `invoice_lines`.
    let ht_rate = lines.iter().map(|(rate, price)| (*price, *rate)).collect();
    (inv.id, entry, rounding, ht_rate)
}

/// La TVA attendue d'une facture `per_line` du montage : la projection de son
/// pied (Story 85-3 ; avant elle, `expected_vat_by_rate`).
fn expected(lines: &[(Decimal, Decimal)]) -> BTreeMap<Decimal, Decimal> {
    use kesh_core::accounting::pied::{ArrondiPied, LignePied, pied};
    pied(
        &lines
            .iter()
            .map(|(ht, rate)| LignePied::net(*ht, *rate))
            .collect::<Vec<_>>(),
        kesh_core::accounting::VatRounding::PerLine,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .expect("pied")
    .tva_attendue_par_taux()
}

async fn read(
    pool: &MySqlPool,
    seeded: &SeededCompany,
    entry: i64,
    expected: &BTreeMap<Decimal, Decimal>,
    rounding: Decimal,
) -> Result<Vec<SaleVatLine>, DbError> {
    let mut conn = pool.acquire().await.unwrap();
    sale_vat_lines(&mut conn, seeded.company_id, entry, expected, rounding).await
}

async fn vat_line_ids(pool: &MySqlPool, seeded: &SeededCompany, entry: i64) -> Vec<i64> {
    sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE entry_id = ? AND account_id = ? \
         AND credit > 0 ORDER BY id",
    )
    .bind(entry)
    .bind(seeded.accounts["2000"])
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn tag(pool: &MySqlPool, seeded: &SeededCompany, ids: &[i64], role: &str) {
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, active) \
         VALUES (?, ?, 'Libellé', 'outside', 900, TRUE, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(seeded.company_id)
    .bind(format!("T85-{}", ids[0]))
    .fetch_one(pool)
    .await
    .unwrap();
    for id in ids {
        sqlx::query(
            "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = ?, vat_group = 1 \
             WHERE id = ?",
        )
        .bind(code)
        .bind(role)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    }
}

/// AC-1 — forme positionnelle : une ligne par taux, par taux croissant, taux
/// rendu, aucun rôle ; les montants sont ceux de l'écriture.
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_positionnel_rend_taux_compte_et_montant(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let (_, entry, rounding, lines) = validated(
        &pool,
        &seeded,
        &[(dec!(8.10), dec!(1000.00)), (dec!(2.60), dec!(500.00))],
    )
    .await;
    let got = read(&pool, &seeded, entry, &expected(&lines), rounding)
        .await
        .expect("lecture");
    let compact: Vec<_> = got
        .iter()
        .map(|l| (l.account_id, l.amount, l.rate_percent, l.vat_role))
        .collect();
    assert_eq!(
        compact,
        vec![
            (seeded.accounts["2000"], dec!(13.00), Some(dec!(2.60)), None),
            (seeded.accounts["2000"], dec!(81.00), Some(dec!(8.10)), None),
        ]
    );
}

/// AC-1 — facture sans TVA (`expected` vide) : liste vide, **aucune lecture** (une
/// écriture inexistante ne refuse pas).
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_sans_tva_ne_lit_rien(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let got = read(&pool, &seeded, 999_999, &BTreeMap::new(), dec!(0))
        .await
        .expect("aucune lecture");
    assert!(got.is_empty());
}

/// AC-1 — l'arrondi est la dernière ligne, il n'est pas lu comme une ligne de TVA ;
/// sans `rounding_amount` (M4), la fenêtre positionnelle se décale et la lecture
/// est refusée.
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_arrondi_n_est_pas_une_ligne_de_tva(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    designate_rounding_account(&pool, seeded.company_id)
        .await
        .unwrap();
    // TTC brut 123.23 → arrondi +0.02 (dernière ligne au crédit).
    let (_, entry, rounding, lines) =
        validated(&pool, &seeded, &[(dec!(8.10), dec!(114.00))]).await;
    assert!(!rounding.is_zero(), "montage : un arrondi est posé");
    let got = read(&pool, &seeded, entry, &expected(&lines), rounding)
        .await
        .expect("lecture avec l'arrondi");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].amount, dec!(9.23));
    // Sans l'arrondi, la dernière ligne (l'arrondi) serait prise pour la TVA.
    let err = read(&pool, &seeded, entry, &expected(&lines), dec!(0))
        .await
        .expect_err("l'arrondi lu comme TVA ne recoupe pas");
    assert_eq!(err.error_code(), "SALE_VAT_NOT_FOUND");
}

/// AC-2 — une ligne de TVA retouchée (montant), ou une ligne de moins : refus
/// typé `SaleVatNotFound`, qui porte l'écriture et la TVA attendue.
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_refuse_une_ecriture_retouchee(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let (_, entry, rounding, lines) =
        validated(&pool, &seeded, &[(dec!(8.10), dec!(1000.00))]).await;
    let ids = vat_line_ids(&pool, &seeded, entry).await;
    sqlx::query("UPDATE journal_entry_lines SET credit = 80.00 WHERE id = ?")
        .bind(ids[0])
        .execute(&pool)
        .await
        .unwrap();
    let err = read(&pool, &seeded, entry, &expected(&lines), rounding)
        .await
        .unwrap_err();
    match err {
        DbError::SaleVatNotFound {
            sale_entry_id,
            expected,
        } => {
            assert_eq!(sale_entry_id, entry);
            assert_eq!(expected, vec![(dec!(8.10), dec!(81.00))]);
        }
        other => panic!("attendu SaleVatNotFound, obtenu {other:?}"),
    }
}

/// AC-1 — le lecteur est porté par la société : l'écriture d'une autre société ne
/// se lit pas (refus), comme `sale_receivable_account` rend `None`.
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_est_porte_par_la_societe(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let (_, entry, rounding, lines) =
        validated(&pool, &seeded, &[(dec!(8.10), dec!(1000.00))]).await;
    let other: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre', 'Rue 1', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut conn = pool.acquire().await.unwrap();
    let err = sale_vat_lines(&mut conn, other, entry, &expected(&lines), rounding)
        .await
        .unwrap_err();
    assert_eq!(err.error_code(), "SALE_VAT_NOT_FOUND");
}

/// C-1-10 — le rôle se lit **sur la ligne** en forme codée (`Some(Tax)`), et reste
/// `None` en forme positionnelle, recodage partiel compris (une ligne y porte
/// `tax` sans que la lecture s'en serve : la somme des lignes `tax` ne recoupe
/// pas l'attendu).
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_rend_le_role_de_chaque_ligne(pool: MySqlPool) {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let rates = [(dec!(8.10), dec!(1000.00)), (dec!(2.60), dec!(500.00))];

    // Forme codée : les deux lignes portent `tax`.
    let (_, entry, rounding, lines) = validated(&pool, &seeded, &rates).await;
    let ids = vat_line_ids(&pool, &seeded, entry).await;
    tag(&pool, &seeded, &ids, "tax").await;
    let got = read(&pool, &seeded, entry, &expected(&lines), rounding)
        .await
        .unwrap();
    assert_eq!(got.len(), 2);
    assert!(got.iter().all(|l| l.vat_role == Some(VatLineRole::Tax)));
    assert!(got.iter().all(|l| l.rate_percent.is_none()));
    assert!(
        got.iter()
            .all(|l| l.vat_code_id.is_some() && l.vat_group == Some(1))
    );

    // Recodage partiel : une seule ligne porte `tax` → positionnel, rôle `None`.
    let (_, entry, rounding, lines) = validated(&pool, &seeded, &rates).await;
    let ids = vat_line_ids(&pool, &seeded, entry).await;
    tag(&pool, &seeded, &ids[..1], "tax").await;
    let got = read(&pool, &seeded, entry, &expected(&lines), rounding)
        .await
        .unwrap();
    assert_eq!(got.len(), 2);
    assert!(got.iter().all(|l| l.vat_role.is_none()));
    assert!(got.iter().all(|l| l.rate_percent.is_some()));
}

/// C-1-10, M6 — les rôles lus tiennent en **une seule constante** : le littéral du
/// rôle n'est écrit ni dans la requête du lecteur ni dans une comparaison de
/// `invoice_settlements.rs` ; la constante en est l'unique source. Appelé avec
/// `[Tax, TaxDeferred]`, une vente à ligne `tax_deferred` construite à la main se
/// lit en forme codée, `vat_role = Some(TaxDeferred)`.
#[sqlx::test(migrations = "./test-schema")]
async fn lecteur_roles_lus_par_une_seule_constante(pool: MySqlPool) {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/repositories/invoice_settlements.rs"
    ));
    for literal in ["'tax'", "\"tax\"", "'tax_deferred'", "\"tax_deferred\""] {
        assert!(
            !source.contains(literal),
            "le rôle {literal} est écrit en dur dans invoice_settlements.rs : passer par SALE_VAT_LINE_ROLES"
        );
    }
    // Story 87-1a (AC-7 (a)) : la TVA différée y est ajoutée.
    assert_eq!(
        SALE_VAT_LINE_ROLES,
        [VatLineRole::Tax, VatLineRole::TaxDeferred]
    );
    // La variante à rôles libres n'a, en production, qu'un appelant :
    // `sale_vat_lines` (sa définition et cet appel, deux occurrences, et nulle
    // part ailleurs dans les sources des crates).
    assert_eq!(
        source.matches("sale_vat_lines_with_roles(").count(),
        2,
        "sale_vat_lines_with_roles : définition et appel de sale_vat_lines seulement"
    );
    fn walk(dir: &std::path::Path, hits: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, hits);
            } else if p.extension().is_some_and(|x| x == "rs")
                && !p.ends_with("repositories/invoice_settlements.rs")
                && std::fs::read_to_string(&p)
                    .unwrap()
                    .contains("sale_vat_lines_with_roles")
            {
                hits.push(p.display().to_string());
            }
        }
    }
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut hits = Vec::new();
    for c in std::fs::read_dir(&crates).unwrap() {
        let src = c.unwrap().path().join("src");
        if src.is_dir() {
            walk(&src, &mut hits);
        }
    }
    assert!(
        hits.is_empty(),
        "sale_vat_lines_with_roles appelée hors de invoice_settlements.rs : {hits:?}"
    );

    let seeded = seed_accounting_company(&pool).await.unwrap();
    let (_, entry, rounding, lines) =
        validated(&pool, &seeded, &[(dec!(8.10), dec!(1000.00))]).await;
    let ids = vat_line_ids(&pool, &seeded, entry).await;
    tag(&pool, &seeded, &ids, "tax_deferred").await;
    let exp = expected(&lines);

    // Avec la constante (Story 87-1a : `[Tax, TaxDeferred]`) : la ligne
    // `tax_deferred` est lue en forme codée, rôle lu sur la ligne.
    let got = read(&pool, &seeded, entry, &exp, rounding).await.unwrap();
    assert_eq!(got[0].vat_role, Some(VatLineRole::TaxDeferred));
    assert_eq!(got[0].rate_percent, None);
    // Avec le seul rôle `tax` : la forme positionnelle recoupe quand même.
    let mut conn = pool.acquire().await.unwrap();
    let got = sale_vat_lines_with_roles(
        &mut conn,
        seeded.company_id,
        entry,
        &exp,
        rounding,
        &[VatLineRole::Tax],
    )
    .await
    .unwrap();
    assert_eq!(got[0].vat_role, None);
    assert_eq!(got[0].rate_percent, Some(dec!(8.10)));
    drop(conn);

    // Avec `[Tax, TaxDeferred]` : forme codée, rôle lu sur la ligne.
    let mut conn = pool.acquire().await.unwrap();
    let got = sale_vat_lines_with_roles(
        &mut conn,
        seeded.company_id,
        entry,
        &exp,
        rounding,
        &[VatLineRole::Tax, VatLineRole::TaxDeferred],
    )
    .await
    .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].vat_role, Some(VatLineRole::TaxDeferred));
    assert_eq!(got[0].rate_percent, None);
    assert_eq!(got[0].amount, dec!(81.00));
}
