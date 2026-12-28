//! Story 84-1 (AC-12) — le dépôt `vat_returns`, sur le squash : instantané
//! fidèle de bout en bout, transitions refusées par leur refus typé, chaîne
//! complète d'un rectificatif, multi-société, regel au dépôt d'une concordance
//! (C-0-16), index du gel, et l'ordre des verrous (C-0-8, C-0-13) à deux
//! connexions. Fixtures fictives ; codes construits par genre, chiffre,
//! catégorie et juridiction.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, RefusDecompte, VatReturnKind,
    VatReturnStatus, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::DbError;
use kesh_db::repositories::{vat_form, vat_returns as vr};
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company, sonde_verrou_nowait,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un instant UTC naïf, à la milliseconde.
fn t(jour: u32, h: u32, ms: u32) -> NaiveDateTime {
    d(2026, 4, jour).and_hms_milli_opt(h, 0, 0, ms).unwrap()
}

fn entete() -> EnteteFige {
    EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    }
}

fn reglage(year: i32) -> ReglageAnnee {
    ReglageAnnee {
        year,
        method: VatMethod::Effective,
        periodicity: VatPeriodicity::Quarterly,
        consideration: VatConsideration::Agreed,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

/// Les bornes calendaires d'une période trimestrielle (0 = l'année entière).
fn bornes(year: i32, period: u32) -> (NaiveDate, NaiveDate) {
    match period {
        0 => (d(year, 1, 1), d(year, 12, 31)),
        1 => (d(year, 1, 1), d(year, 3, 31)),
        2 => (d(year, 4, 1), d(year, 6, 30)),
        3 => (d(year, 7, 1), d(year, 9, 30)),
        _ => (d(year, 10, 1), d(year, 12, 31)),
    }
}

/// L'instantané d'une période sans ligne.
fn instantane(year: i32, period: u32) -> InstantaneDecompte {
    let (du, au) = bornes(year, period);
    let e = EntreeFormulaire {
        reglage: reglage(year),
        periode: PeriodeCalendaire {
            numero: period,
            du,
            au,
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes: Vec::new(),
        codes: HashMap::new(),
        taux: HashMap::new(),
        historique_des_taux: Vec::new(),
        aujourd_hui: d(2027, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete())
        .unwrap()
        .0
}

/// Une ligne d'instantané qui compte l'écriture `entry_id`.
fn ligne_comptee(entry_id: i64, date: NaiveDate) -> LigneInstantanee {
    LigneInstantanee {
        journal_entry_id: entry_id,
        journal_entry_line_id: entry_id * 10,
        entry_number: entry_id,
        entry_date: date,
        account_id: 1,
        account_number: "3000".into(),
        vat_code_id: 1,
        vat_code: "V".into(),
        rate_category: Some("normal".into()),
        vat_role: VatLineRole::Base,
        line_amount: dec!(-100),
        form_box: Some(302),
        rate: Some(dec!(8.1)),
        amount: dec!(0),
        base_amount: dec!(-100),
    }
}

fn refus(r: Result<impl std::fmt::Debug, DbError>) -> RefusDecompte {
    match r {
        Err(DbError::VatReturnRefused(r)) => r,
        autre => panic!("refus typé attendu, reçu {autre:?}"),
    }
}

/// Une seconde société et son utilisateur.
async fn societe_b(pool: &MySqlPool) -> (i64, i64) {
    let c: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société B', 'Rue 2, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let u = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin_b', '$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams', 'Admin', \
         TRUE, ?)",
    )
    .bind(c)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (c, u)
}

/// Une année de TVA (ligne `vat_years`) ; rend son identifiant.
async fn annee_tva(pool: &MySqlPool, c: i64, year: i32) -> i64 {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, ?, 'effective', 'quarterly', 'agreed')",
    )
    .bind(c)
    .bind(year)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Une écriture (sans ligne) ; rend son identifiant.
async fn ecriture(pool: &MySqlPool, s: &SeededCompany, numero: i64, date: NaiveDate) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, 'OD', 'Écriture fictive') RETURNING id",
    )
    .bind(s.company_id)
    .bind(s.fiscal_year_id)
    .bind(numero)
    .bind(date)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Crée un brouillon dans sa propre transaction.
#[allow(clippy::too_many_arguments)]
async fn brouillon(
    pool: &MySqlPool,
    c: i64,
    u: i64,
    kind: VatReturnKind,
    supersedes: Option<i64>,
    year: i32,
    period: u32,
    lignes: &[LigneInstantanee],
) -> Result<VatReturnRecord, DbError> {
    let mut tx = pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        c,
        u,
        t(1, 8, 0),
        kind,
        supersedes,
        &instantane(year, period),
        lignes,
    )
    .await?;
    tx.commit().await.unwrap();
    Ok(r)
}

/// Dépose un brouillon dans sa propre transaction.
async fn deposer(pool: &MySqlPool, c: i64, u: i64, v: &VatReturnRecord) -> VatReturnRecord {
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut tx, c, v.id, v.version)
        .await
        .unwrap();
    let r = vr::mark_filed_in_tx(&mut tx, c, v.id, u, t(10, 10, 123), Some(&"ab".repeat(32)))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    r
}

/// Rouvre une version déposée dans sa propre transaction.
async fn rouvrir(
    pool: &MySqlPool,
    c: i64,
    u: i64,
    v: &VatReturnRecord,
    quand: NaiveDateTime,
) -> VatReturnRecord {
    let mut tx = pool.begin().await.unwrap();
    let r = vr::mark_reopened_in_tx(&mut tx, c, v.id, v.version, u, quand, "Erreur de saisie")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    r
}

async fn relire(pool: &MySqlPool, c: i64, id: i64) -> VatReturnRecord {
    vr::find_by_id(pool, c, id).await.unwrap().unwrap()
}

// ---------------------------------------------------------------------------
// AC-12.1 — instantané fidèle, de bout en bout
// ---------------------------------------------------------------------------

async fn code(
    pool: &MySqlPool,
    c: i64,
    (code, juridiction): (&str, &str),
    kind: &str,
    form_box: Option<i16>,
    categorie: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, ?, 'Libellé', ?, ?, ?, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(c)
    .bind(juridiction)
    .bind(code)
    .bind(kind)
    .bind(form_box)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[allow(clippy::too_many_arguments)]
async fn ligne_ecriture(
    pool: &MySqlPool,
    entry: i64,
    rang: i32,
    account: i64,
    debit: Decimal,
    credit: Decimal,
    tva: Option<(i64, &str, i16)>,
) -> i64 {
    let (code, role, groupe) = match tva {
        Some((c, r, g)) => (Some(c), Some(r), Some(g)),
        None => (None, None, None),
    };
    sqlx::query_scalar(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group) VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(entry)
    .bind(account)
    .bind(rang)
    .bind(debit)
    .bind(credit)
    .bind(code)
    .bind(role)
    .bind(groupe)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "./test-schema")]
async fn instantane_fidele_de_bout_en_bout(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    let (b, _) = societe_b(&pool).await;
    let normal = code(&pool, c, ("VN", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(&pool, c, ("VR", "CH"), "sale", None, Some("reduced")).await;
    let achat = code(
        &pool,
        c,
        ("A4", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let etranger = code(&pool, c, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let code_b = code(&pool, b, ("VN", "CH"), "sale", None, Some("normal")).await;
    let jour = d(2026, 2, 10);
    // Vente : une base, deux lignes de TVA de taux différents, même groupe.
    let e1 = ecriture(&pool, &s, 1, jour).await;
    ligne_ecriture(
        &pool,
        e1,
        1,
        s.accounts["1100"],
        dec!(1107.00),
        dec!(0),
        None,
    )
    .await;
    let l_base = ligne_ecriture(
        &pool,
        e1,
        2,
        s.accounts["3000"],
        dec!(0),
        dec!(1000),
        Some((normal, "base", 1)),
    )
    .await;
    let l_tn = ligne_ecriture(
        &pool,
        e1,
        3,
        s.accounts["2000"],
        dec!(0),
        dec!(81),
        Some((normal, "tax", 1)),
    )
    .await;
    let l_tr = ligne_ecriture(
        &pool,
        e1,
        4,
        s.accounts["2000"],
        dec!(0),
        dec!(26),
        Some((reduit, "tax", 1)),
    )
    .await;
    // Achat : base (sans contribution admise) et TVA.
    let e2 = ecriture(&pool, &s, 2, jour).await;
    let l_achat_base = ligne_ecriture(
        &pool,
        e2,
        1,
        s.accounts["4000"],
        dec!(500),
        dec!(0),
        Some((achat, "base", 1)),
    )
    .await;
    let l_achat_tva = ligne_ecriture(
        &pool,
        e2,
        2,
        s.accounts["1000"],
        dec!(40.5),
        dec!(0),
        Some((achat, "tax", 1)),
    )
    .await;
    ligne_ecriture(&pool, e2, 3, s.accounts["1100"], dec!(0), dec!(540.5), None).await;
    // Ligne d'un code étranger : écartée par la lecture.
    let e3 = ecriture(&pool, &s, 3, jour).await;
    ligne_ecriture(
        &pool,
        e3,
        1,
        s.accounts["3000"],
        dec!(0),
        dec!(300),
        Some((etranger, "base", 1)),
    )
    .await;
    ligne_ecriture(&pool, e3, 2, s.accounts["1100"], dec!(300), dec!(0), None).await;
    // Ligne d'une autre société (posée sur l'écriture de B, sans exercice).
    let fy_b: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'B', '2026-01-01', '2026-12-31', 'Open') RETURNING id",
    )
    .bind(b)
    .fetch_one(&pool)
    .await
    .unwrap();
    let acc_b: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3000', 'Ventes B', 'Revenue') RETURNING id",
    )
    .bind(b)
    .fetch_one(&pool)
    .await
    .unwrap();
    let eb: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 1, ?, 'OD', 'B') RETURNING id",
    )
    .bind(b)
    .bind(fy_b)
    .bind(jour)
    .fetch_one(&pool)
    .await
    .unwrap();
    ligne_ecriture(
        &pool,
        eb,
        1,
        acc_b,
        dec!(0),
        dec!(50),
        Some((code_b, "base", 1)),
    )
    .await;

    // Lecture du formulaire (patron `formulaire_tva.rs`).
    let (du, au) = bornes(2026, 1);
    let mut conn = pool.acquire().await.unwrap();
    let lignes = vat_form::lignes_codees_suisses(&mut *conn, c, du, au)
        .await
        .unwrap();
    let codes = vat_form::codes_des_lignes(&mut *conn, c, &lignes)
        .await
        .unwrap();
    let taux = vat_form::taux_des_lignes(&mut conn, c, &lignes, &codes)
        .await
        .unwrap();
    let historique = vat_form::historique_des_taux(&mut *conn, c).await.unwrap();
    drop(conn);
    let e = EntreeFormulaire {
        reglage: reglage(2026),
        periode: PeriodeCalendaire { numero: 1, du, au },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes,
        codes: codes.clone(),
        taux,
        historique_des_taux: historique,
        aujourd_hui: d(2027, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let f = calculer_formulaire(&e);
    let (i, attendues) = instantane_du_formulaire(&f, &codes, entete()).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let v = vr::create_draft_in_tx(
        &mut tx,
        c,
        s.admin_user_id,
        t(1, 8, 0),
        VatReturnKind::Initial,
        None,
        &i,
        &attendues,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();

    let lues = vr::list_lines(&pool, c, v.id).await.unwrap();
    let lues: Vec<LigneInstantanee> = lues.iter().map(|l| l.ligne().unwrap()).collect();
    let mut triees = attendues.clone();
    triees.sort_by(|a, b| {
        (
            a.entry_date,
            a.entry_number,
            a.journal_entry_line_id,
            a.form_box.is_none(),
            a.form_box,
        )
            .cmp(&(
                b.entry_date,
                b.entry_number,
                b.journal_entry_line_id,
                b.form_box.is_none(),
                b.form_box,
            ))
            .then(b.rate.cmp(&a.rate))
    });
    assert_eq!(lues, triees);
    // Aucune ligne du code étranger ni de l'autre société.
    assert!(
        lues.iter()
            .all(|l| l.journal_entry_id != e3 && l.journal_entry_id != eb)
    );
    // Les lignes attendues sont là : les deux TVA de taux différents, et la
    // base d'achat sans chiffre.
    let ids: Vec<i64> = lues.iter().map(|l| l.journal_entry_line_id).collect();
    for id in [l_base, l_tn, l_tr, l_achat_base, l_achat_tva] {
        assert!(ids.contains(&id), "ligne {id} absente : {ids:?}");
    }
    let sans_chiffre = lues
        .iter()
        .find(|l| l.journal_entry_line_id == l_achat_base)
        .unwrap();
    assert_eq!(sans_chiffre.form_box, None);
    assert_eq!(sans_chiffre.line_amount, dec!(500));
    let tn = lues
        .iter()
        .find(|l| l.journal_entry_line_id == l_tn)
        .unwrap();
    let tr = lues
        .iter()
        .find(|l| l.journal_entry_line_id == l_tr)
        .unwrap();
    assert_ne!(tn.rate, tr.rate);
    // L'instantané relu égale l'instantané écrit, au centime de centime.
    let relu = relire(&pool, c, v.id).await;
    assert_eq!(relu.instantane().unwrap(), i);
    assert_eq!(relu.status().unwrap(), VatReturnStatus::Draft);
    assert_eq!(relu.revision, 1);
    assert_eq!((relu.period_start, relu.period_end), (du, au));
    assert_eq!(relu.method, "effective");
    assert!(relu.amount_due.is_none() && relu.rf_reference.is_none());
}

// ---------------------------------------------------------------------------
// AC-12.2 — transitions refusées
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_transition_interdite_rend_son_refus_type(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let (b, ub) = societe_b(&pool).await;
    use VatReturnKind::*;

    // Instants : aucun horodatage du serveur.
    let p1 = brouillon(&pool, c, u, Initial, None, 2026, 1, &[])
        .await
        .unwrap();
    assert_eq!(p1.created_at, t(1, 8, 0));
    // Version périmée sur le dépôt et la suppression.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vr::lock_for_filing_in_tx(&mut tx, c, p1.id, p1.version + 1).await,
        Err(DbError::OptimisticLockConflict)
    ));
    tx.rollback().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vr::delete_draft_in_tx(&mut tx, c, p1.id, p1.version + 1).await,
        Err(DbError::OptimisticLockConflict)
    ));
    tx.rollback().await.unwrap();
    // Rouvrir un brouillon.
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::mark_reopened_in_tx(&mut tx, c, p1.id, p1.version, u, t(2, 9, 0), "x").await),
        RefusDecompte::NonRouvrable {
            status: VatReturnStatus::Draft,
            kind: Initial
        }
    );
    tx.rollback().await.unwrap();
    // Un second brouillon de la période.
    let r = brouillon(&pool, c, u, Initial, None, 2026, 1, &[]).await;
    assert_eq!(
        refus(r),
        RefusDecompte::BrouillonExistant { existing_id: p1.id }
    );

    let p1 = deposer(&pool, c, u, &p1).await;
    assert_eq!(p1.filed_at, Some(t(10, 10, 123)));
    assert_eq!(p1.filed_by, Some(u));
    assert_eq!(p1.xml_sha256.as_deref(), Some("ab".repeat(32).as_str()));
    // Déposer un `filed`.
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::lock_for_filing_in_tx(&mut tx, c, p1.id, p1.version).await),
        RefusDecompte::DejaDepose {
            existing_id: p1.id,
            status: VatReturnStatus::Filed,
            revision: 1
        }
    );
    tx.rollback().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        refus(vr::mark_filed_in_tx(&mut tx, c, p1.id, u, t(11, 9, 0), None).await),
        RefusDecompte::DejaDepose { .. }
    ));
    tx.rollback().await.unwrap();
    // Supprimer un `filed`.
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::delete_draft_in_tx(&mut tx, c, p1.id, p1.version).await),
        RefusDecompte::Immuable {
            status: VatReturnStatus::Filed
        }
    );
    tx.rollback().await.unwrap();
    // Créer un `initial` sur une période déposée.
    assert_eq!(
        refus(brouillon(&pool, c, u, Initial, None, 2026, 1, &[]).await),
        RefusDecompte::DejaDepose {
            existing_id: p1.id,
            status: VatReturnStatus::Filed,
            revision: 1
        }
    );
    // Une correction d'une version non rouverte.
    assert_eq!(
        refus(brouillon(&pool, c, u, Correction, Some(p1.id), 2026, 1, &[]).await),
        RefusDecompte::NonCorrigeable {
            status: Some(VatReturnStatus::Filed),
            kind: Some(Initial),
            revision: Some(1)
        }
    );
    // Une correction d'une autre période : introuvable.
    assert!(matches!(
        brouillon(&pool, c, u, Correction, Some(p1.id), 2026, 2, &[]).await,
        Err(DbError::NotFound)
    ));
    // Une correction d'une autre société : introuvable.
    assert!(matches!(
        brouillon(&pool, b, ub, Correction, Some(p1.id), 2026, 1, &[]).await,
        Err(DbError::NotFound)
    ));
    // Version périmée sur la réouverture.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vr::mark_reopened_in_tx(&mut tx, c, p1.id, p1.version - 1, u, t(12, 9, 0), "x").await,
        Err(DbError::OptimisticLockConflict)
    ));
    tx.rollback().await.unwrap();
    // Motif blanc.
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::mark_reopened_in_tx(&mut tx, c, p1.id, p1.version, u, t(12, 9, 0), "  ").await),
        RefusDecompte::MotifRequis
    );
    tx.rollback().await.unwrap();

    let p1 = rouvrir(&pool, c, u, &p1, t(12, 9, 5)).await;
    assert_eq!(p1.reopened_at, Some(t(12, 9, 5)));
    assert_eq!(p1.reopened_by, Some(u));
    // Déposer et rouvrir un `reopened`.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        refus(vr::lock_for_filing_in_tx(&mut tx, c, p1.id, p1.version).await),
        RefusDecompte::DejaDepose {
            status: VatReturnStatus::Reopened,
            ..
        }
    ));
    tx.rollback().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::mark_reopened_in_tx(&mut tx, c, p1.id, p1.version, u, t(13, 9, 0), "x").await),
        RefusDecompte::NonRouvrable {
            status: VatReturnStatus::Reopened,
            kind: Initial
        }
    );
    tx.rollback().await.unwrap();
    // Rectificatif, déposé : l'ancienne passe `superseded`.
    let c2 = brouillon(&pool, c, u, Correction, Some(p1.id), 2026, 1, &[])
        .await
        .unwrap();
    deposer(&pool, c, u, &c2).await;
    let p1 = relire(&pool, c, p1.id).await;
    assert_eq!(p1.status().unwrap(), VatReturnStatus::Superseded);
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        refus(vr::lock_for_filing_in_tx(&mut tx, c, p1.id, p1.version).await),
        RefusDecompte::DejaDepose {
            status: VatReturnStatus::Superseded,
            ..
        }
    ));
    tx.rollback().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        refus(vr::mark_reopened_in_tx(&mut tx, c, p1.id, p1.version, u, t(14, 9, 0), "x").await),
        RefusDecompte::NonRouvrable {
            status: VatReturnStatus::Superseded,
            ..
        }
    ));
    tx.rollback().await.unwrap();
    // Rouvrir une concordance déposée.
    let a = brouillon(&pool, c, u, Annual, None, 2026, 0, &[])
        .await
        .unwrap();
    let a = deposer(&pool, c, u, &a).await;
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::mark_reopened_in_tx(&mut tx, c, a.id, a.version, u, t(15, 9, 0), "x").await),
        RefusDecompte::NonRouvrable {
            status: VatReturnStatus::Filed,
            kind: Annual
        }
    );
    tx.rollback().await.unwrap();
}

// ---------------------------------------------------------------------------
// AC-12.3 — chaîne complète ; AC-12.4 — multi-société
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn chaine_complete_d_un_rectificatif(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let e = ecriture(&pool, &s, 1, d(2026, 2, 1)).await;
    let lignes = vec![ligne_comptee(e, d(2026, 2, 1))];
    let v1 = brouillon(&pool, c, u, VatReturnKind::Initial, None, 2026, 1, &lignes)
        .await
        .unwrap();
    let v1 = deposer(&pool, c, u, &v1).await;
    let v1 = rouvrir(&pool, c, u, &v1, t(12, 9, 0)).await;
    let v2 = brouillon(
        &pool,
        c,
        u,
        VatReturnKind::Correction,
        Some(v1.id),
        2026,
        1,
        &[],
    )
    .await
    .unwrap();
    assert_eq!(v2.revision, 2);
    assert_eq!(v2.supersedes_id, Some(v1.id));
    let v2 = deposer(&pool, c, u, &v2).await;
    assert_eq!(v2.status().unwrap(), VatReturnStatus::Filed);
    let v1 = relire(&pool, c, v1.id).await;
    assert_eq!(v1.status().unwrap(), VatReturnStatus::Superseded);
    assert_eq!(
        vr::find_current_for_period(&pool, c, 2026, 1)
            .await
            .unwrap()
            .map(|v| v.id),
        Some(v2.id)
    );
    let lues: Vec<_> = vr::list_lines(&pool, c, v1.id)
        .await
        .unwrap()
        .iter()
        .map(|l| l.ligne().unwrap())
        .collect();
    assert_eq!(
        lues, lignes,
        "les lignes de l'ancienne version restent intactes"
    );
    let annee = vr::list_by_year(&pool, c, 2026).await.unwrap();
    assert_eq!(
        annee.iter().map(|v| v.id).collect::<Vec<_>>(),
        vec![v1.id, v2.id]
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_autre_societe_ne_voit_ni_ne_change_rien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let (b, ub) = societe_b(&pool).await;
    let e = ecriture(&pool, &s, 1, d(2026, 2, 1)).await;
    let brouillon_a = brouillon(
        &pool,
        c,
        u,
        VatReturnKind::Initial,
        None,
        2026,
        2,
        &[ligne_comptee(e, d(2026, 4, 2))],
    )
    .await
    .unwrap();
    let depose = brouillon(&pool, c, u, VatReturnKind::Initial, None, 2026, 1, &[])
        .await
        .unwrap();
    let depose = deposer(&pool, c, u, &depose).await;
    let avant = vr::list_by_year(&pool, c, 2026).await.unwrap();

    assert!(vr::find_by_id(&pool, b, depose.id).await.unwrap().is_none());
    assert!(vr::list_by_year(&pool, b, 2026).await.unwrap().is_empty());
    assert!(
        vr::find_current_for_period(&pool, b, 2026, 1)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        vr::list_lines(&pool, b, brouillon_a.id)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(vr::list_all_by_company(&pool, b).await.unwrap().is_empty());
    assert!(
        vr::list_all_lines_by_company(&pool, b)
            .await
            .unwrap()
            .is_empty()
    );
    let nf = |r: Result<_, DbError>| matches!(r, Err(DbError::NotFound));
    let mut tx = pool.begin().await.unwrap();
    assert!(nf(vr::lock_for_update_in_tx(&mut tx, b, depose.id)
        .await
        .map(|_| ())));
    assert!(nf(vr::lock_for_filing_in_tx(
        &mut tx,
        b,
        brouillon_a.id,
        brouillon_a.version
    )
    .await
    .map(|_| ())));
    assert!(nf(vr::delete_draft_in_tx(
        &mut tx,
        b,
        brouillon_a.id,
        brouillon_a.version
    )
    .await
    .map(|_| ())));
    assert!(nf(vr::mark_filed_in_tx(
        &mut tx,
        b,
        brouillon_a.id,
        ub,
        t(20, 9, 0),
        None
    )
    .await
    .map(|_| ())));
    assert!(nf(vr::mark_reopened_in_tx(
        &mut tx,
        b,
        depose.id,
        depose.version,
        ub,
        t(20, 9, 0),
        "x"
    )
    .await
    .map(|_| ())));
    assert!(nf(vr::mark_reopened_refiled_in_tx(
        &mut tx, b, 2026, depose.id
    )
    .await
    .map(|_| ())));
    tx.commit().await.unwrap();
    assert_eq!(vr::list_by_year(&pool, c, 2026).await.unwrap(), avant);
}

// ---------------------------------------------------------------------------
// AC-12.4 bis — regel au dépôt d'une concordance (C-0-16)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn la_concordance_regele_les_seules_versions_rouvertes_de_l_annee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let (b, ub) = societe_b(&pool).await;
    use VatReturnKind::*;
    // Période 1 rouverte.
    let p1 = brouillon(&pool, c, u, Initial, None, 2026, 1, &[])
        .await
        .unwrap();
    let p1 = deposer(&pool, c, u, &p1).await;
    let p1 = rouvrir(&pool, c, u, &p1, t(12, 9, 0)).await;
    // Période 2 déposée.
    let p2 = brouillon(&pool, c, u, Initial, None, 2026, 2, &[])
        .await
        .unwrap();
    let p2 = deposer(&pool, c, u, &p2).await;
    // Période 3 : une version remplacée et sa correction déposée.
    let p3 = brouillon(&pool, c, u, Initial, None, 2026, 3, &[])
        .await
        .unwrap();
    let p3 = deposer(&pool, c, u, &p3).await;
    let p3 = rouvrir(&pool, c, u, &p3, t(12, 10, 0)).await;
    let p3c = brouillon(&pool, c, u, Correction, Some(p3.id), 2026, 3, &[])
        .await
        .unwrap();
    deposer(&pool, c, u, &p3c).await;
    // Période 4 : un brouillon.
    brouillon(&pool, c, u, Initial, None, 2026, 4, &[])
        .await
        .unwrap();
    // Même période d'une autre année, et d'une autre société, rouvertes.
    let x = brouillon(&pool, c, u, Initial, None, 2025, 1, &[])
        .await
        .unwrap();
    let x = deposer(&pool, c, u, &x).await;
    rouvrir(&pool, c, u, &x, t(12, 11, 0)).await;
    let y = brouillon(&pool, b, ub, Initial, None, 2026, 1, &[])
        .await
        .unwrap();
    let y = deposer(&pool, b, ub, &y).await;
    rouvrir(&pool, b, ub, &y, t(12, 12, 0)).await;

    let annuel = brouillon(&pool, c, u, Annual, None, 2026, 0, &[])
        .await
        .unwrap();
    // Refus sans rien changer : concordance encore brouillon, `initial` déposé,
    // autre année, autre société.
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        refus(vr::mark_reopened_refiled_in_tx(&mut tx, c, 2026, annuel.id).await),
        RefusDecompte::Immuable {
            status: VatReturnStatus::Draft
        }
    );
    assert_eq!(
        refus(vr::mark_reopened_refiled_in_tx(&mut tx, c, 2026, p2.id).await),
        RefusDecompte::GenreIncompatible
    );
    assert_eq!(
        refus(vr::mark_reopened_refiled_in_tx(&mut tx, c, 2025, annuel.id).await),
        RefusDecompte::GenreIncompatible
    );
    assert!(matches!(
        vr::mark_reopened_refiled_in_tx(&mut tx, b, 2026, annuel.id).await,
        Err(DbError::NotFound)
    ));
    tx.rollback().await.unwrap();

    let mut avant: Vec<VatReturnRecord> = Vec::new();
    for (soc, id) in
        sqlx::query_as::<_, (i64, i64)>("SELECT company_id, id FROM vat_returns ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap()
    {
        avant.push(relire(&pool, soc, id).await);
    }

    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut tx, c, annuel.id, annuel.version)
        .await
        .unwrap();
    // Le rang 4 d'une concordance tient toutes les versions de l'année.
    assert!(
        !sonde_verrou_nowait(
            &pool,
            "SELECT id FROM vat_returns WHERE id = ? FOR UPDATE NOWAIT",
            p2.id
        )
        .await,
        "la version de la période 2 doit être tenue"
    );
    vr::mark_filed_in_tx(&mut tx, c, annuel.id, u, t(20, 9, 0), None)
        .await
        .unwrap();
    let regelees = vr::mark_reopened_refiled_in_tx(&mut tx, c, 2026, annuel.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(
        regelees.iter().map(|v| v.id).collect::<Vec<_>>(),
        vec![p1.id]
    );
    let r = &regelees[0];
    assert_eq!(r.status().unwrap(), VatReturnStatus::Filed);
    assert_eq!(r.version, p1.version + 1);
    assert_eq!(
        (
            r.reopened_at,
            r.reopened_by,
            &r.reopen_reason,
            r.filed_at,
            r.filed_by
        ),
        (
            p1.reopened_at,
            p1.reopened_by,
            &p1.reopen_reason,
            p1.filed_at,
            p1.filed_by
        )
    );
    for a in &avant {
        if a.id == p1.id || a.id == annuel.id {
            continue;
        }
        assert_eq!(
            &relire(&pool, a.company_id, a.id).await,
            a,
            "version {} touchée",
            a.id
        );
    }

    // Réouverture d'une version regelée : instant et motif neufs.
    let mut tx = pool.begin().await.unwrap();
    let rr = vr::mark_reopened_in_tx(
        &mut tx,
        c,
        p1.id,
        r.version,
        u,
        t(25, 9, 0),
        "Seconde erreur",
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(rr.status().unwrap(), VatReturnStatus::Reopened);
    assert_eq!(rr.reopened_at, Some(t(25, 9, 0)));
    assert_eq!(rr.reopen_reason.as_deref(), Some("Seconde erreur"));
    assert_eq!(rr.reopened_by, Some(u));
    assert_eq!((rr.filed_at, rr.filed_by), (p1.filed_at, p1.filed_by));
    assert_eq!(rr.version, r.version + 1);
}

// ---------------------------------------------------------------------------
// AC-12.5 — index du gel
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn les_index_du_gel_existent(pool: MySqlPool) {
    let colonnes = |table: &'static str, index: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, String>(
                "SELECT COLUMN_NAME FROM information_schema.STATISTICS \
                 WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND INDEX_NAME = ? \
                 ORDER BY SEQ_IN_INDEX",
            )
            .bind(table)
            .bind(index)
            .fetch_all(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(
        colonnes("vat_returns", "idx_vat_returns_company_status_period").await,
        vec!["company_id", "status", "period_start", "period_end"]
    );
    assert_eq!(
        colonnes("vat_return_lines", "idx_vat_return_lines_company_entry").await,
        vec!["company_id", "journal_entry_id"]
    );
    assert_eq!(
        colonnes(
            "vat_return_lines",
            "idx_vat_return_lines_company_category_date"
        )
        .await,
        vec!["company_id", "rate_category", "entry_date"]
    );
    assert_eq!(
        colonnes("vat_returns", "uq_vat_returns_slot").await,
        vec!["company_id", "year", "period", "current_slot"]
    );
}

// ---------------------------------------------------------------------------
// AC-12.6 — verrous (C-0-8, C-0-13)
// ---------------------------------------------------------------------------

const SONDE_SOCIETE: &str = "SELECT id FROM companies WHERE id = ? FOR UPDATE NOWAIT";
const SONDE_ANNEE: &str = "SELECT id FROM vat_years WHERE id = ? FOR UPDATE NOWAIT";
const SONDE_DECOMPTE: &str = "SELECT id FROM vat_returns WHERE id = ? FOR UPDATE NOWAIT";
const SONDE_EXERCICE: &str = "SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE NOWAIT";
const SONDE_ECRITURE: &str = "SELECT id FROM journal_entries WHERE id = ? FOR UPDATE NOWAIT";

#[sqlx::test(migrations = "./test-schema")]
async fn le_depot_tient_ses_cinq_rangs(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annee = annee_tva(&pool, c, 2026).await;
    let e = ecriture(&pool, &s, 1, d(2026, 2, 1)).await;
    let v = brouillon(
        &pool,
        c,
        u,
        VatReturnKind::Initial,
        None,
        2026,
        1,
        &[ligne_comptee(e, d(2026, 2, 1))],
    )
    .await
    .unwrap();
    // Témoin : rien n'est tenu avant.
    assert!(sonde_verrou_nowait(&pool, SONDE_ECRITURE, e).await);
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut tx, c, v.id, v.version)
        .await
        .unwrap();
    assert!(
        !sonde_verrou_nowait(&pool, SONDE_SOCIETE, c).await,
        "société"
    );
    assert!(
        !sonde_verrou_nowait(&pool, SONDE_ANNEE, annee).await,
        "vat_years"
    );
    assert!(
        !sonde_verrou_nowait(&pool, SONDE_DECOMPTE, v.id).await,
        "brouillon"
    );
    assert!(
        !sonde_verrou_nowait(&pool, SONDE_EXERCICE, s.fiscal_year_id).await,
        "exercice"
    );
    assert!(
        !sonde_verrou_nowait(&pool, SONDE_ECRITURE, e).await,
        "écriture comptée"
    );
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn les_gestes_de_statut_tiennent_la_sentinelle_et_l_annee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annee = annee_tva(&pool, c, 2026).await;
    // Création.
    let mut tx = pool.begin().await.unwrap();
    let v = vr::create_draft_in_tx(
        &mut tx,
        c,
        u,
        t(1, 8, 0),
        VatReturnKind::Initial,
        None,
        &instantane(2026, 1),
        &[],
    )
    .await
    .unwrap();
    assert!(!sonde_verrou_nowait(&pool, SONDE_SOCIETE, c).await);
    assert!(!sonde_verrou_nowait(&pool, SONDE_ANNEE, annee).await);
    tx.commit().await.unwrap();
    // Suppression.
    let mut tx = pool.begin().await.unwrap();
    vr::delete_draft_in_tx(&mut tx, c, v.id, v.version)
        .await
        .unwrap();
    assert!(!sonde_verrou_nowait(&pool, SONDE_SOCIETE, c).await);
    assert!(!sonde_verrou_nowait(&pool, SONDE_ANNEE, annee).await);
    tx.rollback().await.unwrap();
    // Réouverture.
    let v = deposer(&pool, c, u, &v).await;
    let mut tx = pool.begin().await.unwrap();
    vr::mark_reopened_in_tx(&mut tx, c, v.id, v.version, u, t(12, 9, 0), "x")
        .await
        .unwrap();
    assert!(!sonde_verrou_nowait(&pool, SONDE_SOCIETE, c).await);
    assert!(!sonde_verrou_nowait(&pool, SONDE_ANNEE, annee).await);
    tx.rollback().await.unwrap();
}

/// La vue de la transaction du dépôt naît APRÈS ses verrous : une écriture
/// commitée pendant l'attente est vue par une lecture ordinaire qui suit.
#[sqlx::test(migrations = "./test-schema")]
async fn la_vue_du_depot_nait_apres_ses_verrous(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    annee_tva(&pool, c, 2026).await;
    let e = ecriture(&pool, &s, 1, d(2026, 2, 1)).await;
    let v = brouillon(
        &pool,
        c,
        u,
        VatReturnKind::Initial,
        None,
        2026,
        1,
        &[ligne_comptee(e, d(2026, 2, 1))],
    )
    .await
    .unwrap();
    // A tient la sentinelle.
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
        .bind(c)
        .execute(&mut *a)
        .await
        .unwrap();
    // B dépose, puis compte les lignes par une lecture ordinaire.
    let b = {
        let pool = pool.clone();
        let id = v.id;
        let version = v.version;
        tokio::spawn(async move {
            let mut tx = pool.begin().await.unwrap();
            vr::lock_for_filing_in_tx(&mut tx, c, id, version)
                .await
                .unwrap();
            let n: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM journal_entry_lines l \
                 JOIN journal_entries e ON e.id = l.entry_id WHERE e.company_id = ?",
            )
            .bind(c)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
            tx.rollback().await.unwrap();
            n
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM companies", "FOR UPDATE"], || b.is_finished())
            .await,
        "le dépôt n'a pas attendu la sentinelle"
    );
    // A insère une ligne codée datée de la période, puis commite.
    let e2: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 2, '2026-02-02', 'OD', 'A') RETURNING id",
    )
    .bind(c)
    .bind(s.fiscal_year_id)
    .fetch_one(&mut *a)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
         VALUES (?, ?, 1, 10, 0)",
    )
    .bind(e2)
    .bind(s.accounts["1100"])
    .execute(&mut *a)
    .await
    .unwrap();
    a.commit().await.unwrap();
    let n = b.await.unwrap();
    assert_eq!(n, 1, "la ligne commitée pendant l'attente doit être vue");
}

/// Les exercices avant `vat_returns` (C-0-13) : un écrivain qui tient
/// l'exercice lit le brouillon en partagé sans attendre le dépôt bloqué sur
/// l'exercice ; le dépôt aboutit ensuite sans interblocage.
#[sqlx::test(migrations = "./test-schema")]
async fn les_exercices_sont_pris_avant_les_versions(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    annee_tva(&pool, c, 2026).await;
    let v = brouillon(&pool, c, u, VatReturnKind::Initial, None, 2026, 1, &[])
        .await
        .unwrap();
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(s.fiscal_year_id)
        .execute(&mut *a)
        .await
        .unwrap();
    let b = {
        let pool = pool.clone();
        let (id, version) = (v.id, v.version);
        tokio::spawn(async move {
            let mut tx = pool.begin().await.unwrap();
            let r = vr::lock_for_filing_in_tx(&mut tx, c, id, version)
                .await
                .map(|_| ());
            tx.rollback().await.unwrap();
            r
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM fiscal_years", "FOR UPDATE"], || b
            .is_finished())
        .await,
        "le dépôt n'a pas attendu l'exercice"
    );
    let lu: Vec<(i64,)> =
        sqlx::query_as("SELECT id FROM vat_returns WHERE id = ? LOCK IN SHARE MODE")
            .bind(v.id)
            .fetch_all(&mut *a)
            .await
            .expect("la lecture partagée du brouillon aboutit aussitôt");
    assert_eq!(lu.len(), 1);
    a.commit().await.unwrap();
    b.await.unwrap().expect("le dépôt aboutit sans erreur 1213");
}

/// AC-12.6 (c) : la sentinelle et `vat_years` se prennent AVANT la ligne du
/// décompte. Pendant que B attend la sentinelle (tenue par A), ni la ligne du
/// brouillon ni l'année de TVA ne sont encore tenues par B : un code qui
/// prendrait la ligne d'abord les tiendrait déjà.
#[sqlx::test(migrations = "./test-schema")]
async fn la_sentinelle_et_l_annee_precedent_la_ligne_du_decompte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annee = annee_tva(&pool, c, 2026).await;
    let v = brouillon(&pool, c, u, VatReturnKind::Initial, None, 2026, 1, &[])
        .await
        .unwrap();
    let mut a = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
        .bind(c)
        .execute(&mut *a)
        .await
        .unwrap();
    let b = {
        let pool = pool.clone();
        let (id, version) = (v.id, v.version);
        tokio::spawn(async move {
            let mut tx = pool.begin().await.unwrap();
            let r = vr::delete_draft_in_tx(&mut tx, c, id, version).await;
            tx.rollback().await.unwrap();
            r
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM companies", "FOR UPDATE"], || b.is_finished())
            .await,
        "le geste n'a pas attendu la sentinelle"
    );
    assert!(
        sonde_verrou_nowait(&pool, SONDE_DECOMPTE, v.id).await,
        "la ligne du décompte ne doit pas être tenue avant la sentinelle"
    );
    assert!(
        sonde_verrou_nowait(&pool, SONDE_ANNEE, annee).await,
        "l'année de TVA ne doit pas être tenue avant la sentinelle"
    );
    a.commit().await.unwrap();
    b.await.unwrap().expect("le geste aboutit ensuite");
}

/// Un instantané dont la période se contredit est refusé avant toute écriture.
#[sqlx::test(migrations = "./test-schema")]
async fn un_instantane_incoherent_est_refuse_sans_ecriture(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    annee_tva(&pool, c, 2026).await;
    let mut i = instantane(2026, 1);
    // Bornes inversées.
    std::mem::swap(&mut i.period.calendar_from, &mut i.period.calendar_till);
    let mut tx = pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        c,
        u,
        t(1, 8, 0),
        VatReturnKind::Initial,
        None,
        &i,
        &[],
    )
    .await;
    assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
    tx.rollback().await.unwrap();
    // Numéro hors de la périodicité.
    let mut i = instantane(2026, 1);
    i.period.number = 13;
    let mut tx = pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        c,
        u,
        t(1, 8, 0),
        VatReturnKind::Initial,
        None,
        &i,
        &[],
    )
    .await;
    assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
    tx.rollback().await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_returns WHERE company_id = ?")
        .bind(c)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "aucune ligne écrite");
}

// ---------------------------------------------------------------------------
// Story 86-5a2 (AC-11) — les décomptes déposés de l'année, pour l'avertissement
// du taux net changé après un dépôt
// ---------------------------------------------------------------------------

mod decomptes_deposes_de_l_annee {
    use super::*;

    #[sqlx::test(migrations = "./test-schema")]
    async fn seuls_les_deposes_de_l_annee_et_de_la_societe(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        let (c, u) = (s.company_id, s.admin_user_id);
        let initial =
            |year, period| brouillon(&pool, c, u, VatReturnKind::Initial, None, year, period, &[]);
        // T1 déposé : compté.
        let t1 = deposer(&pool, c, u, &initial(2026, 1).await.unwrap()).await;
        // T2 déposé puis rouvert : non compté.
        let t2 = deposer(&pool, c, u, &initial(2026, 2).await.unwrap()).await;
        rouvrir(&pool, c, u, &t2, t(12, 9, 0)).await;
        // T3 : la version 1 remplacée (non comptée), la version 2 déposée (comptée).
        let t3 = deposer(&pool, c, u, &initial(2026, 3).await.unwrap()).await;
        let t3 = rouvrir(&pool, c, u, &t3, t(12, 9, 0)).await;
        let t3b = brouillon(
            &pool,
            c,
            u,
            VatReturnKind::Correction,
            Some(t3.id),
            2026,
            3,
            &[],
        )
        .await
        .unwrap();
        let t3b = deposer(&pool, c, u, &t3b).await;
        assert_eq!(
            relire(&pool, c, t3.id).await.status().unwrap(),
            VatReturnStatus::Superseded
        );
        // T4 en brouillon : non compté.
        initial(2026, 4).await.unwrap();
        // Une autre année : non comptée.
        deposer(&pool, c, u, &initial(2025, 1).await.unwrap()).await;
        // Une autre société : non comptée.
        let (cb, ub) = societe_b(&pool).await;
        let b = brouillon(&pool, cb, ub, VatReturnKind::Initial, None, 2026, 1, &[])
            .await
            .unwrap();
        deposer(&pool, cb, ub, &b).await;

        let mut tx = pool.begin().await.unwrap();
        let lus = vr::filed_snapshots_of_year_in_tx(&mut tx, c, 2026)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(
            lus.iter().map(|v| v.id).collect::<Vec<_>>(),
            vec![t1.id, t3b.id]
        );
        for v in &lus {
            assert_eq!(v.status().unwrap(), VatReturnStatus::Filed);
            assert_eq!(v.company_id, c);
            // L'instantané se relit par `instantane()`.
            assert_eq!(v.instantane().unwrap().period.year, 2026);
        }
        let mut tx = pool.begin().await.unwrap();
        let de_b = vr::filed_snapshots_of_year_in_tx(&mut tx, cb, 2026)
            .await
            .unwrap();
        assert_eq!(de_b.len(), 1);
        assert!(
            vr::filed_snapshots_of_year_in_tx(&mut tx, c, 2024)
                .await
                .unwrap()
                .is_empty()
        );
        tx.commit().await.unwrap();
    }
}
