//! Story tva1-2a (#395) — le taux de TVA contrôlé à la date, côté dépôt.
//!
//! Couvre l'AC-1 (fonction de contrôle et liste datée, deux portées), l'AC-5
//! (validation d'une facture : refus dans la transaction, rien d'écrit) et
//! l'AC-7 (avoir jugé à la date de la facture créditée, refus d'un taux hors
//! date ou désactivé depuis, acceptation après la réactivation).
//!
//! Montage `seed_accounting_company` : les quatre taux 2024 (8,10, 3,80, 2,60,
//! 0,00, catégories `normal`, `special`, `reduced`, `exempt`), un exercice
//! 2020-2030 ouvert. Les taux d'avant 2024 sont posés par le test (`INSERT`
//! direct) : la fixture ne les porte pas (choix C-1-18).

use chrono::NaiveDate;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_db::entities::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact};
use kesh_db::entities::{NewCreditNote, NewInvoice, NewInvoiceLine, UpdateVatRate};
use kesh_db::errors::{DbError, VatRateBasis};
use kesh_db::repositories::vat_rates::{self, PorteeTaux};
use kesh_db::repositories::{contacts, credit_notes, invoices};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

/// Story 81-1c — la juridiction suisse de tous les appels du dépôt.
const CH: Juridiction = Juridiction::CH;

fn d(a: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, j).unwrap()
}

/// Story 81-1c (AC-3) — pose un taux d'une autre juridiction (fixture : aucun
/// taux étranger ne se crée par l'API) ; rend son id.
async fn poser_taux_de(
    pool: &MySqlPool,
    company_id: i64,
    category: &str,
    rate: Decimal,
    valid_from: NaiveDate,
) -> i64 {
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', ?, 'Taux DE', ?, ?)",
    )
    .bind(company_id)
    .bind(category)
    .bind(rate)
    .bind(valid_from)
    .execute(pool)
    .await
    .expect("insert vat_rate DE")
    .last_insert_id() as i64
}

/// Story 81-1c (AC-3) — un taux `DE` `normal` à 19 % ne sort ni de la lecture
/// suisse par catégorie ni de la liste datée, n'est pas admis par le contrôle
/// des documents et ne chevauche pas le `normal` suisse ; il se lit dans sa
/// juridiction. Un taux `DE` à 8,10 % du 2024-01-01 coexiste avec le suisse.
#[sqlx::test(migrations = "./test-schema")]
async fn un_taux_etranger_reste_dans_sa_juridiction(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    let de: Juridiction = "DE".parse().unwrap();
    // Le semis pose déjà ses taux avec leur catégorie (81-1d) ; mise à jour sans effet, gardée.
    sqlx::query("UPDATE vat_rates SET category = 'normal' WHERE company_id = ? AND rate = 8.10")
        .bind(c)
        .execute(&pool)
        .await
        .unwrap();
    poser_taux_de(&pool, c, "normal", dec!(19.00), d(2020, 1, 1)).await;
    // Clé (société, juridiction, taux, début) : le 8,10 DE coexiste avec le suisse.
    poser_taux_de(&pool, c, "standard", dec!(8.10), d(2024, 1, 1)).await;

    let suisse = vat_rates::find_for_category_at_date(&pool, c, CH, "normal", d(2025, 1, 1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (suisse.rate, suisse.jurisdiction.as_str()),
        (dec!(8.10), "CH")
    );
    let etranger = vat_rates::find_for_category_at_date(&pool, c, de, "normal", d(2025, 1, 1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (etranger.rate, etranger.jurisdiction.as_str()),
        (dec!(19.00), "DE")
    );

    let liste = vat_rates::list_valid_for_company(&pool, c, CH, PorteeTaux::ALaDate(d(2025, 1, 1)))
        .await
        .unwrap();
    assert!(liste.iter().all(|r| r.jurisdiction == "CH"), "{liste:?}");
    assert!(liste.iter().all(|r| r.rate != dec!(19.00)));

    assert_eq!(
        vat_rates::rates_not_valid(
            &pool,
            c,
            CH,
            PorteeTaux::ALaDate(d(2025, 1, 1)),
            &[dec!(19.00)]
        )
        .await
        .unwrap(),
        vec![dec!(19.00)],
        "une facture à 19 % est refusée"
    );

    let mut tx = pool.begin().await.unwrap();
    // Le 19 % DE ne chevauche pas le `normal` suisse ; il chevauche un `normal` DE.
    assert!(
        vat_rates::has_overlap_in_category(&mut tx, c, CH, "normal", d(2025, 1, 1), None, 0)
            .await
            .unwrap()
    );
    assert!(
        vat_rates::has_overlap_in_category(&mut tx, c, de, "normal", d(2025, 1, 1), None, 0)
            .await
            .unwrap()
    );
    assert!(
        !vat_rates::has_overlap_in_category(&mut tx, c, de, "reduced", d(2025, 1, 1), None, 0)
            .await
            .unwrap()
    );
    // Catégorie canonique : `standard` n'existe qu'en DE.
    assert_eq!(
        vat_rates::canonical_category_in_tx(&mut tx, c, CH, "standard")
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        vat_rates::canonical_category_in_tx(&mut tx, c, de, "STANDARD")
            .await
            .unwrap()
            .as_deref(),
        Some("standard")
    );
    // Clé prise par juridiction.
    assert!(
        vat_rates::key_exists_in_tx(&mut tx, c, de, dec!(8.10), d(2024, 1, 1))
            .await
            .unwrap()
    );
    assert!(
        !vat_rates::key_exists_in_tx(&mut tx, c, de, dec!(3.80), d(2024, 1, 1))
            .await
            .unwrap()
    );
}

/// Story 81-1c (AC-3, C-1c-23) — les modifications du dépôt ne touchent qu'un
/// taux suisse : un taux d'une autre juridiction rend `NotFound`.
#[sqlx::test(migrations = "./test-schema")]
async fn un_taux_etranger_ne_se_modifie_pas_par_le_depot_suisse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    let id = poser_taux_de(&pool, c, "normal", dec!(19.00), d(2020, 1, 1)).await;
    let mut tx = pool.begin().await.unwrap();
    let r = vat_rates::update_for_company(
        &mut tx,
        c,
        id,
        &UpdateVatRate {
            label: "x".into(),
            valid_to: None,
            active: true,
        },
        0,
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
    let r = vat_rates::deactivate_for_company(&mut tx, c, id, 0).await;
    assert!(matches!(r, Err(DbError::NotFound)), "{r:?}");
    // La lecture par identifiant le rend, avec sa juridiction.
    let lu = vat_rates::find_by_id_for_company(&mut tx, c, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(lu.jurisdiction, "DE");
}

/// Pose un taux daté pour la société, par `INSERT` direct ; rend son id.
async fn poser_taux(
    pool: &MySqlPool,
    company_id: i64,
    category: &str,
    rate: Decimal,
    valid_from: NaiveDate,
    valid_to: Option<NaiveDate>,
    active: bool,
) -> i64 {
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to, active) \
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(category)
    .bind(format!("test-{category}-{rate}"))
    .bind(rate)
    .bind(valid_from)
    .bind(valid_to)
    .bind(active)
    .execute(pool)
    .await
    .expect("insert vat_rate")
    .last_insert_id() as i64
}

/// Le 7,70 normal de 2018-2023 (`valid_to` exclusive au 2024-01-01).
async fn poser_770_historique(pool: &MySqlPool, company_id: i64) -> i64 {
    poser_taux(
        pool,
        company_id,
        "normal",
        dec!(7.70),
        d(2018, 1, 1),
        Some(d(2024, 1, 1)),
        true,
    )
    .await
}

async fn contact(pool: &MySqlPool, s: &SeededCompany) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: s.company_id,
            contact_type: ContactType::Entreprise,
            name: "Client daté".into(),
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
    .expect("contact")
    .id
}

/// Un brouillon d'une ligne chiffrée de 100.– au taux donné, daté de `date`.
async fn brouillon(pool: &MySqlPool, s: &SeededCompany, date: NaiveDate, taux: Decimal) -> i64 {
    let contact_id = contact(pool, s).await;
    let (inv, _) = invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: s.company_id,
            contact_id,
            date,
            due_date: None,
            payment_terms: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: dec!(100.00),
                vat_rate: taux,
            }],
            project_id: None,
        },
    )
    .await
    .expect("brouillon");
    inv.id
}

/// Ce qu'une validation ou un avoir refusés ne doivent pas avoir écrit.
#[derive(Debug, PartialEq, Eq)]
struct Etat {
    ecritures: i64,
    avoirs: i64,
    seq_factures: i64,
    seq_avoirs: i64,
    statut: String,
    version: i32,
    numero: Option<String>,
}

async fn etat(pool: &MySqlPool, company_id: i64, invoice_id: i64) -> Etat {
    let compte = |sql: &'static str| async move {
        sqlx::query_scalar::<_, i64>(sql)
            .bind(company_id)
            .fetch_one(pool)
            .await
            .unwrap()
    };
    let ecritures = compte("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?").await;
    let avoirs = compte("SELECT COUNT(*) FROM credit_notes WHERE company_id = ?").await;
    let seq_factures = compte(
        "SELECT CAST(COALESCE(SUM(next_number), 0) AS SIGNED) FROM invoice_number_sequences WHERE company_id = ?",
    )
    .await;
    let seq_avoirs = compte(
        "SELECT CAST(COALESCE(SUM(next_number), 0) AS SIGNED) FROM credit_note_number_sequences WHERE company_id = ?",
    )
    .await;
    let (statut, version, numero): (String, i32, Option<String>) =
        sqlx::query_as("SELECT status, version, invoice_number FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(pool)
            .await
            .unwrap();
    Etat {
        ecritures,
        avoirs,
        seq_factures,
        seq_avoirs,
        statut,
        version,
        numero,
    }
}

fn attendu_refus(err: DbError, date: NaiveDate, taux: &[&str], basis: VatRateBasis) {
    match err {
        DbError::VatRatesNotValidAtDate {
            date: d,
            rates,
            basis: b,
        } => {
            assert_eq!(d, date, "date du jugement");
            assert_eq!(b, basis, "base du jugement");
            let ecrits: Vec<String> = rates.iter().map(kesh_db::errors::taux_affiche).collect();
            assert_eq!(ecrits, taux, "taux refusés");
        }
        other => panic!("attendu VatRatesNotValidAtDate, obtenu {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// AC-1 — fonction de contrôle et liste datée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn controle_a_la_date_bornes_et_cas(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    poser_770_historique(&pool, c).await;
    // Un taux désactivé, valide à toute date sinon.
    poser_taux(&pool, c, "custom", dec!(5.00), d(2000, 1, 1), None, false).await;

    let refuses = |date: NaiveDate, taux: Vec<Decimal>| {
        let pool = pool.clone();
        async move {
            vat_rates::rates_not_valid(&pool, c, CH, PorteeTaux::ALaDate(date), &taux)
                .await
                .unwrap()
        }
    };

    // Connu à la date.
    assert!(refuses(d(2023, 6, 30), vec![dec!(7.70)]).await.is_empty());
    assert!(refuses(d(2026, 6, 30), vec![dec!(8.10)]).await.is_empty());
    // Veille du valid_from refusée, jour du valid_from admis.
    assert_eq!(
        refuses(d(2017, 12, 31), vec![dec!(7.70)]).await,
        vec![dec!(7.70)]
    );
    assert!(refuses(d(2018, 1, 1), vec![dec!(7.70)]).await.is_empty());
    assert_eq!(
        refuses(d(2023, 12, 31), vec![dec!(8.10)]).await,
        vec![dec!(8.10)]
    );
    assert!(refuses(d(2024, 1, 1), vec![dec!(8.10)]).await.is_empty());
    // Jour du valid_to refusé (borne exclusive), veille admise.
    assert_eq!(
        refuses(d(2024, 1, 1), vec![dec!(7.70)]).await,
        vec![dec!(7.70)]
    );
    assert!(refuses(d(2023, 12, 31), vec![dec!(7.70)]).await.is_empty());
    // Désactivé : refusé à toute date.
    assert_eq!(
        refuses(d(2010, 1, 1), vec![dec!(5.00)]).await,
        vec![dec!(5.00)]
    );
    assert_eq!(
        refuses(d(2026, 1, 1), vec![dec!(5.00)]).await,
        vec![dec!(5.00)]
    );
    // Scale-invariant, dédupliqué ; refusés en ordre croissant.
    assert!(
        refuses(d(2026, 1, 1), vec![dec!(8.1), dec!(8.10), dec!(8.100)])
            .await
            .is_empty()
    );
    assert_eq!(
        refuses(
            d(2026, 1, 1),
            vec![dec!(7.70), dec!(8.10), dec!(2.50), dec!(7.7)]
        )
        .await,
        vec![dec!(2.50), dec!(7.70)]
    );
    // Liste vide : acceptée.
    assert!(refuses(d(2026, 1, 1), vec![]).await.is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn controle_non_echu_au_jour(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    poser_770_historique(&pool, c).await;
    // Un taux futur (entrée en vigueur annoncée).
    poser_taux(&pool, c, "custom", dec!(9.00), d(2030, 1, 1), None, true).await;

    let jour = d(2026, 6, 15);
    let r = vat_rates::rates_not_valid(
        &pool,
        c,
        CH,
        PorteeTaux::NonEchuAu(jour),
        &[dec!(8.10), dec!(9.00), dec!(7.70)],
    )
    .await
    .unwrap();
    assert_eq!(r, vec![dec!(7.70)], "échu refusé, futur admis");

    // Le jour du valid_to est échu.
    let r = vat_rates::rates_not_valid(
        &pool,
        c,
        CH,
        PorteeTaux::NonEchuAu(d(2024, 1, 1)),
        &[dec!(7.70)],
    )
    .await
    .unwrap();
    assert_eq!(r, vec![dec!(7.70)]);
    let r = vat_rates::rates_not_valid(
        &pool,
        c,
        CH,
        PorteeTaux::NonEchuAu(d(2023, 12, 31)),
        &[dec!(7.70)],
    )
    .await
    .unwrap();
    assert!(r.is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn controle_cloisonne_par_societe(pool: MySqlPool) {
    let a = seed_accounting_company(&pool).await.unwrap();
    // Une seconde société, sans aucun taux.
    let b = kesh_db::repositories::companies::create(
        &pool,
        kesh_db::entities::NewCompany {
            name: "Autre".into(),
            first_name: None,
            last_name: None,
            address_structured: kesh_db::entities::address::StructuredAddress {
                street: "Rue".into(),
                building: "2".into(),
                postal_code: "1000".into(),
                city: "Lausanne".into(),
                country: "CH".into(),
            },
            ide_number: None,
            org_type: kesh_db::entities::OrgType::Pme,
            accounting_language: kesh_db::entities::Language::Fr,
            instance_language: kesh_db::entities::Language::Fr,
        },
    )
    .await
    .unwrap();
    let r = vat_rates::rates_not_valid(
        &pool,
        b.id,
        CH,
        PorteeTaux::ALaDate(d(2026, 1, 1)),
        &[dec!(8.10)],
    )
    .await
    .unwrap();
    assert_eq!(r, vec![dec!(8.10)], "le taux de A n'est pas valide pour B");
    let r = vat_rates::rates_not_valid(
        &pool,
        a.company_id,
        CH,
        PorteeTaux::ALaDate(d(2026, 1, 1)),
        &[dec!(8.10)],
    )
    .await
    .unwrap();
    assert!(r.is_empty());
    assert!(
        vat_rates::list_valid_for_company(&pool, b.id, CH, PorteeTaux::ALaDate(d(2026, 1, 1)))
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn liste_datee_deux_portees(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    poser_770_historique(&pool, c).await;
    poser_taux(&pool, c, "custom", dec!(5.00), d(2000, 1, 1), None, false).await;
    poser_taux(&pool, c, "custom", dec!(9.00), d(2030, 1, 1), None, true).await;

    let taux = |p: PorteeTaux| {
        let pool = pool.clone();
        async move {
            vat_rates::list_valid_for_company(&pool, c, CH, p)
                .await
                .unwrap()
                .into_iter()
                .map(|r| r.rate)
                .collect::<Vec<_>>()
        }
    };
    // À la date : tri `rate DESC`, sans le désactivé, sans le futur.
    assert_eq!(
        taux(PorteeTaux::ALaDate(d(2023, 6, 30))).await,
        vec![dec!(7.70)]
    );
    assert_eq!(
        taux(PorteeTaux::ALaDate(d(2023, 12, 31))).await,
        vec![dec!(7.70)],
        "veille du valid_to"
    );
    assert_eq!(
        taux(PorteeTaux::ALaDate(d(2024, 1, 1))).await,
        vec![dec!(8.10), dec!(3.80), dec!(2.60), dec!(0.00)],
        "jour du valid_from des taux 2024, jour du valid_to du 7,70"
    );
    assert!(taux(PorteeTaux::ALaDate(d(2017, 12, 31))).await.is_empty());
    // Non échu au jour : le futur compris, l'échu et le désactivé exclus.
    assert_eq!(
        taux(PorteeTaux::NonEchuAu(d(2026, 6, 15))).await,
        vec![dec!(9.00), dec!(8.10), dec!(3.80), dec!(2.60), dec!(0.00)]
    );
    assert_eq!(
        taux(PorteeTaux::NonEchuAu(d(2023, 12, 31))).await,
        vec![
            dec!(9.00),
            dec!(8.10),
            dec!(7.70),
            dec!(3.80),
            dec!(2.60),
            dec!(0.00)
        ]
    );
    // Toutes les lignes rendues appartiennent à la société.
    for r in vat_rates::list_valid_for_company(&pool, c, CH, PorteeTaux::NonEchuAu(d(2026, 6, 15)))
        .await
        .unwrap()
    {
        assert_eq!(r.company_id, c);
        assert!(r.active);
    }
}

/// Story 82-3b (revue de code P1, M-1) — les périodes d'un intervalle, lues en
/// une requête, puis résolues date par date en mémoire, rendent **exactement**
/// ce que rend la lecture datée `find_for_category_at_date`, à chaque borne
/// (veille et jour d'un `valid_from`, d'un `valid_to` exclusif), pour un taux
/// désactivé, un taux futur, une catégorie sans taux et une catégorie écrite
/// dans une autre casse ; l'intervalle borne les périodes rendues, et un taux
/// d'une autre juridiction n'en sort pas.
#[sqlx::test(migrations = "./test-schema")]
async fn periodes_et_taux_resolu_egalent_la_lecture_datee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    poser_770_historique(&pool, c).await;
    poser_taux(&pool, c, "custom", dec!(5.00), d(2000, 1, 1), None, false).await;
    poser_taux(&pool, c, "custom", dec!(9.00), d(2030, 1, 1), None, true).await;
    poser_taux_de(&pool, c, "normal", dec!(19.00), d(2010, 1, 1)).await;
    let categories: Vec<String> = ["normal", "custom", "special", "absente"]
        .iter()
        .map(|c| c.to_string())
        .collect();
    let periodes =
        vat_rates::periodes_des_categories(&pool, c, CH, &categories, d(2017, 6, 1), d(2031, 1, 1))
            .await
            .unwrap();
    assert!(
        periodes
            .iter()
            .all(|p| p.jurisdiction == "CH" && p.company_id == c),
        "{periodes:?}"
    );
    let dates = [
        d(2017, 12, 31),
        d(2018, 1, 1),
        d(2023, 12, 31),
        d(2024, 1, 1),
        d(2026, 6, 15),
        d(2029, 12, 31),
        d(2030, 1, 1),
        d(2031, 1, 1),
    ];
    let mut comparaisons = 0;
    for cat in &categories {
        for date in dates {
            let lu = vat_rates::find_for_category_at_date(&pool, c, CH, cat, date)
                .await
                .unwrap()
                .map(|r| r.rate);
            assert_eq!(
                vat_rates::taux_resolu(&periodes, cat, date),
                lu,
                "{cat} au {date}"
            );
            comparaisons += 1;
        }
    }
    assert_eq!(comparaisons, 32, "sonde : toutes les comparaisons faites");
    // Les cas qui rendent un taux sont bien exercés (le test ne passe pas à vide).
    assert_eq!(
        vat_rates::taux_resolu(&periodes, "normal", d(2023, 12, 31)),
        Some(dec!(7.70))
    );
    assert_eq!(
        vat_rates::taux_resolu(&periodes, "NORMAL", d(2024, 1, 1)),
        Some(dec!(8.10)),
        "casse ignorée, comme la collation"
    );
    assert_eq!(
        vat_rates::taux_resolu(&periodes, "custom", d(2030, 1, 1)),
        Some(dec!(9.00))
    );
    // L'intervalle borne les périodes : 2019 ne voit que le 7,70.
    let n2019 = vat_rates::periodes_des_categories(
        &pool,
        c,
        CH,
        &categories,
        d(2019, 1, 1),
        d(2019, 12, 31),
    )
    .await
    .unwrap();
    assert_eq!(
        n2019.iter().map(|p| p.rate).collect::<Vec<_>>(),
        vec![dec!(7.70)]
    );
    // Rien à lire : liste vide.
    assert!(
        vat_rates::periodes_des_categories(&pool, c, CH, &[], d(2019, 1, 1), d(2019, 12, 31))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        vat_rates::periodes_des_categories(
            &pool,
            c,
            CH,
            &categories,
            d(2020, 1, 1),
            d(2019, 12, 31)
        )
        .await
        .unwrap()
        .is_empty()
    );
}

/// Les bornes de l'intervalle lui-même : début inclusif, fin exclusive du taux.
#[sqlx::test(migrations = "./test-schema")]
async fn periodes_aux_bornes_de_l_intervalle(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    poser_770_historique(&pool, c).await;
    let categories = vec!["normal".to_string()];
    for (jour, attendu) in [(d(2024, 1, 1), dec!(8.10)), (d(2023, 12, 31), dec!(7.70))] {
        let periodes = vat_rates::periodes_des_categories(&pool, c, CH, &categories, jour, jour)
            .await
            .unwrap();
        assert_eq!(
            periodes.iter().map(|p| p.rate).collect::<Vec<_>>(),
            vec![attendu],
            "intervalle [{jour}, {jour}]"
        );
        let lu = vat_rates::find_for_category_at_date(&pool, c, CH, "normal", jour)
            .await
            .unwrap()
            .map(|r| r.rate);
        assert_eq!(vat_rates::taux_resolu(&periodes, "normal", jour), lu);
        assert_eq!(lu, Some(attendu));
    }
}

/// Limite figée : `taux_resolu` ignore la casse, non les accents que la
/// collation de la colonne ignore (cf. son doc-comment).
#[sqlx::test(migrations = "./test-schema")]
async fn taux_resolu_ne_compare_la_categorie_qu_a_la_casse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    poser_taux(&pool, c, "été", dec!(6.30), d(2024, 1, 1), None, true).await;
    let jour = d(2025, 1, 1);
    let accentuee = vec!["ete".to_string()];
    let periodes = vat_rates::periodes_des_categories(&pool, c, CH, &accentuee, jour, jour)
        .await
        .unwrap();
    assert_eq!(
        periodes.len(),
        1,
        "la collation rapproche « ete » de « été »"
    );
    assert_eq!(
        vat_rates::find_for_category_at_date(&pool, c, CH, "ete", jour)
            .await
            .unwrap()
            .map(|r| r.rate),
        Some(dec!(6.30)),
        "la lecture datée suit la collation"
    );
    assert_eq!(vat_rates::taux_resolu(&periodes, "ete", jour), None);
    assert_eq!(
        vat_rates::taux_resolu(&periodes, "ÉTÉ", jour),
        Some(dec!(6.30)),
        "la casse seule est ignorée"
    );
}

#[test]
fn taux_affiche_normalise_sans_arrondir() {
    use kesh_db::errors::taux_affiche;
    assert_eq!(taux_affiche(&dec!(8.1)), "8.10");
    assert_eq!(taux_affiche(&dec!(8.10)), "8.10");
    assert_eq!(taux_affiche(&dec!(8.100)), "8.10");
    assert_eq!(taux_affiche(&dec!(8.101)), "8.101");
    assert_eq!(taux_affiche(&dec!(8.1010)), "8.101");
    assert_eq!(taux_affiche(&dec!(0)), "0.00");
    assert_eq!(taux_affiche(&dec!(7.7)), "7.70");
}

// ---------------------------------------------------------------------------
// AC-5 — validation d'une facture
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn validation_d_un_brouillon_hors_date_refusee_sans_rien_ecrire(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Un brouillon à 7,70 daté de 2026, comme saisi avant la mise à jour.
    let id = brouillon(&pool, &s, d(2026, 4, 14), dec!(7.70)).await;
    let avant = etat(&pool, s.company_id, id).await;
    let err = invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect_err("7,70 en 2026 refusé");
    attendu_refus(err, d(2026, 4, 14), &["7.70"], VatRateBasis::DocumentDate);
    assert_eq!(etat(&pool, s.company_id, id).await, avant, "rien d'écrit");
}

#[sqlx::test(migrations = "./test-schema")]
async fn validation_a_la_date_du_document(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    poser_770_historique(&pool, s.company_id).await;
    // 7,70 en 2023 : accepté.
    let id = brouillon(&pool, &s, d(2023, 6, 30), dec!(7.70)).await;
    invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("7,70 au 2023-06-30");
    // 8,10 en 2023 : refusé.
    let id = brouillon(&pool, &s, d(2023, 6, 30), dec!(8.10)).await;
    let err = invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect_err("8,10 en 2023");
    attendu_refus(err, d(2023, 6, 30), &["8.10"], VatRateBasis::DocumentDate);
}

#[sqlx::test(migrations = "./test-schema")]
async fn validation_d_un_taux_desactive_depuis_le_brouillon(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = brouillon(&pool, &s, d(2026, 4, 14), dec!(2.60)).await;
    sqlx::query("UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND rate = 2.60")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let avant = etat(&pool, s.company_id, id).await;
    let err = invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect_err("taux désactivé");
    attendu_refus(err, d(2026, 4, 14), &["2.60"], VatRateBasis::DocumentDate);
    assert_eq!(etat(&pool, s.company_id, id).await, avant, "rien d'écrit");
}

// ---------------------------------------------------------------------------
// AC-7 — avoirs, jugés à la date de la facture créditée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn avoir_de_2024_sur_facture_de_2023_a_770_accepte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    poser_770_historique(&pool, s.company_id).await;
    let id = brouillon(&pool, &s, d(2023, 6, 30), dec!(7.70)).await;
    invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: id,
            date: d(2024, 3, 1),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir de 2024 au taux de la facture de 2023");
}

#[sqlx::test(migrations = "./test-schema")]
async fn avoir_d_une_facture_dont_le_taux_n_est_pas_valide_a_sa_date(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let rate_id = poser_770_historique(&pool, s.company_id).await;
    let id = brouillon(&pool, &s, d(2023, 6, 30), dec!(7.70)).await;
    invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    // La société perd le taux daté (cas d'une facture validée avant cette story,
    // dans une société sans les taux 2018-2023).
    sqlx::query("DELETE FROM vat_rates WHERE id = ?")
        .bind(rate_id)
        .execute(&pool)
        .await
        .unwrap();
    let avant = etat(&pool, s.company_id, id).await;
    let err = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: id,
            date: d(2026, 4, 14),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect_err("taux hors date de la facture");
    attendu_refus(err, d(2023, 6, 30), &["7.70"], VatRateBasis::InvoiceDate);
    assert_eq!(etat(&pool, s.company_id, id).await, avant, "rien d'écrit");
}

#[sqlx::test(migrations = "./test-schema")]
async fn avoir_d_une_facture_dont_le_taux_a_ete_desactive_puis_reactive(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Un taux custom borné, valide à la date de la facture.
    let rate_id = poser_taux(
        &pool,
        s.company_id,
        "custom",
        dec!(4.20),
        d(2025, 1, 1),
        Some(d(2027, 1, 1)),
        true,
    )
    .await;
    let id = brouillon(&pool, &s, d(2026, 4, 14), dec!(4.20)).await;
    invoices::validate_invoice(
        &pool,
        s.company_id,
        id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("validée au taux valide");

    // Désactivé après la validation.
    let mut tx = pool.begin().await.unwrap();
    let r = vat_rates::find_by_id_for_company(&mut tx, s.company_id, rate_id)
        .await
        .unwrap()
        .unwrap();
    vat_rates::deactivate_for_company(&mut tx, s.company_id, rate_id, r.version)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let nouveau = || NewCreditNote {
        company_id: s.company_id,
        invoice_id: id,
        date: d(2026, 5, 1),
    };
    let avant = etat(&pool, s.company_id, id).await;
    let err =
        credit_notes::create_credit_note(&pool, nouveau(), Acteur::utilisateur(s.admin_user_id))
            .await
            .expect_err("taux désactivé depuis la validation");
    attendu_refus(err, d(2026, 4, 14), &["4.20"], VatRateBasis::InvoiceDate);
    assert_eq!(etat(&pool, s.company_id, id).await, avant, "rien d'écrit");

    // Réactivé en renvoyant le libellé et la fin de validité relus.
    let mut tx = pool.begin().await.unwrap();
    let r = vat_rates::find_by_id_for_company(&mut tx, s.company_id, rate_id)
        .await
        .unwrap()
        .unwrap();
    vat_rates::update_for_company(
        &mut tx,
        s.company_id,
        rate_id,
        &UpdateVatRate {
            label: r.label.clone(),
            valid_to: r.valid_to,
            active: true,
        },
        r.version,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    let apres = vat_rates::find_by_id_for_company(&mut tx, s.company_id, rate_id)
        .await
        .unwrap()
        .unwrap();
    tx.rollback().await.unwrap();
    assert_eq!(apres.valid_to, Some(d(2027, 1, 1)), "valid_to inchangée");
    assert!(apres.active);

    credit_notes::create_credit_note(&pool, nouveau(), Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("accepté après la réactivation");
}
