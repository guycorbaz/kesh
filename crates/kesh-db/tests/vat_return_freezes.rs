//! Story 84-2 (AC-5 à AC-9) — le gel des décomptes de TVA déposés, côté dépôt,
//! sur le squash. Les décomptes sont posés par le dépôt de 84-1
//! (`create_draft_in_tx`, `lock_for_filing_in_tx`, `mark_filed_in_tx`, …), sans
//! route. Les codes TVA sont créés **hors champ** (genre `outside`, admis sans
//! assujettissement) : aucun code du jeu suisse n'est nommé. Fixtures fictives.
//!
//! - portée b (période déposée) : création, modification, suppression,
//!   recodage, aux bornes, avec et sans ligne codée ;
//! - portée a (écriture comptée) : tout geste sur les montants ou la TVA,
//!   quelle que soit la date ; les autres attributs restent permis ;
//! - statuts (`draft`, `reopened`, `superseded` ne gèlent pas), autre société ;
//! - contre-passation, précédences, taux figés (AC-9), concordance (Q-2-5) ;
//! - concurrence : la lecture verrouillante attend un dépôt, un brouillon
//!   verrouillé et une réouverture en cours.

use std::collections::HashMap;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_lines::VatLineRole as RoleInstantane;
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, LigneInstantanee, VatReturnKind, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::entities::{
    LineVat, NewJournalEntry, NewJournalEntryLine, NewVatRate, UpdateVatRate, VatLineRole,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::journal_entries::{self, CancellationDating};
use kesh_db::repositories::line_attributes::{
    self, Change, EntryAttributesChange, LineAttributesChange,
};
use kesh_db::repositories::{vat_rates, vat_returns as vr};
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un instant de 2027, à la milliseconde.
fn t(mois: u32, jour: u32, h: u32, ms: u32) -> NaiveDateTime {
    d(2027, mois, jour).and_hms_milli_opt(h, 0, 0, ms).unwrap()
}

fn admin(s: &SeededCompany) -> Acteur {
    Acteur::utilisateur(s.admin_user_id)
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

/// L'instantané d'une période sans ligne (les lignes comptées sont passées à
/// part, par valeur).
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

/// Une ligne d'instantané qui compte l'écriture `entry_id`, catégorie
/// `normal`.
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
        vat_role: RoleInstantane::Base,
        line_amount: dec!(-100),
        form_box: Some(302),
        rate: Some(dec!(8.1)),
        amount: dec!(0),
        base_amount: dec!(-100),
    }
}

/// Un brouillon de la société, dans sa propre transaction.
async fn brouillon(
    pool: &MySqlPool,
    s: &SeededCompany,
    kind: VatReturnKind,
    supersedes: Option<i64>,
    (year, period): (i32, u32),
    lignes: &[LigneInstantanee],
) -> VatReturnRecord {
    let mut tx = pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        t(1, 1, 8, 0),
        kind,
        supersedes,
        &instantane(year, period),
        lignes,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    r
}

/// Dépose un brouillon, dans sa propre transaction, à l'instant `quand`.
async fn deposer_le(
    pool: &MySqlPool,
    s: &SeededCompany,
    v: &VatReturnRecord,
    quand: NaiveDateTime,
) -> VatReturnRecord {
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut tx, s.company_id, v.id, v.version)
        .await
        .unwrap();
    let r = vr::mark_filed_in_tx(&mut tx, s.company_id, v.id, s.admin_user_id, quand, None)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    r
}

/// Un décompte initial du trimestre `period` de 2026, déposé, qui compte les
/// écritures reçues.
async fn depose(
    pool: &MySqlPool,
    s: &SeededCompany,
    period: u32,
    comptees: &[(i64, NaiveDate)],
) -> VatReturnRecord {
    let lignes: Vec<LigneInstantanee> = comptees
        .iter()
        .map(|(e, date)| ligne_comptee(*e, *date))
        .collect();
    let v = brouillon(
        pool,
        s,
        VatReturnKind::Initial,
        None,
        (2026, period),
        &lignes,
    )
    .await;
    deposer_le(pool, s, &v, t(1, 10, 10, 0)).await
}

/// Rouvre une version déposée, dans sa propre transaction.
async fn rouvrir(
    pool: &MySqlPool,
    s: &SeededCompany,
    v: &VatReturnRecord,
    quand: NaiveDateTime,
) -> VatReturnRecord {
    let mut tx = pool.begin().await.unwrap();
    let r = vr::mark_reopened_in_tx(
        &mut tx,
        s.company_id,
        v.id,
        v.version,
        s.admin_user_id,
        quand,
        "Erreur de saisie",
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    r
}

/// Un code TVA hors champ de la société.
async fn code_hors_champ(pool: &MySqlPool, s: &SeededCompany, nom: &str, actif: bool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, active) \
         VALUES (?, ?, 'Libellé', 'outside', 900, TRUE, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(s.company_id)
    .bind(nom)
    .bind(actif)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn tva(code_id: i64) -> Option<LineVat> {
    Some(LineVat {
        code_id,
        role: VatLineRole::Base,
        group: 1,
        base_amount: None,
        activity_id: None,
    })
}

fn ligne(
    account_id: i64,
    debit: Decimal,
    credit: Decimal,
    vat: Option<LineVat>,
) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat,
    }
}

/// Le corps d'une écriture 4000 / 1000 de `montant`, datée `le`, la ligne de
/// charge codée si `code` est donné.
fn corps(s: &SeededCompany, le: NaiveDate, montant: Decimal, code: Option<i64>) -> NewJournalEntry {
    NewJournalEntry {
        company_id: s.company_id,
        entry_date: le,
        journal: Journal::OD,
        description: "Écriture de fixture".into(),
        project_id: None,
        lines: vec![
            ligne(
                s.accounts["4000"],
                montant,
                Decimal::ZERO,
                code.and_then(tva),
            ),
            ligne(s.accounts["1000"], Decimal::ZERO, montant, None),
        ],
    }
}

async fn creer(pool: &MySqlPool, s: &SeededCompany, c: NewJournalEntry) -> Result<i64, DbError> {
    journal_entries::create(pool, s.fiscal_year_id, admin(s), c)
        .await
        .map(|e| e.entry.id)
}

async fn version(pool: &MySqlPool, s: &SeededCompany, id: i64) -> i32 {
    journal_entries::find_by_id(pool, s.company_id, id)
        .await
        .unwrap()
        .unwrap()
        .entry
        .version
}

async fn modifier(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
    c: NewJournalEntry,
) -> Result<i32, DbError> {
    let v = version(pool, s, id).await;
    journal_entries::update(pool, s.company_id, id, v, admin(s), c)
        .await
        .map(|e| e.entry.version)
}

fn attendu_comptee(r: Result<impl std::fmt::Debug, DbError>, v: &VatReturnRecord, quoi: &str) {
    match r {
        Err(DbError::VatReturnFrozen {
            vat_return_id,
            period_start,
            period_end,
        }) => {
            assert_eq!(vat_return_id, v.id, "{quoi}");
            assert_eq!(
                (period_start, period_end),
                (v.period_start, v.period_end),
                "{quoi}"
            );
        }
        autre => panic!("{quoi} : VAT_RETURN_FROZEN attendu, reçu {autre:?}"),
    }
}

fn attendu_periode(
    r: Result<impl std::fmt::Debug, DbError>,
    v: &VatReturnRecord,
    tentee: NaiveDate,
    quoi: &str,
) {
    match r {
        Err(DbError::VatPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            attempted,
        }) => {
            assert_eq!(vat_return_id, v.id, "{quoi}");
            assert_eq!(
                (period_start, period_end),
                (v.period_start, v.period_end),
                "{quoi}"
            );
            assert_eq!(attempted, tentee, "{quoi}");
        }
        autre => panic!("{quoi} : VAT_PERIOD_FILED attendu, reçu {autre:?}"),
    }
}

// ---------------------------------------------------------------------------
// Portée b — la création, aux bornes
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn la_creation_codee_est_refusee_dans_la_periode_deposee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let t1 = depose(&pool, &s, 1, &[]).await;
    for date in [d(2026, 1, 1), d(2026, 2, 15), d(2026, 3, 31)] {
        attendu_periode(
            creer(&pool, &s, corps(&s, date, dec!(100), Some(x))).await,
            &t1,
            date,
            &format!("création codée du {date}"),
        );
    }
    for date in [d(2025, 12, 31), d(2026, 4, 1)] {
        creer(&pool, &s, corps(&s, date, dec!(100), Some(x)))
            .await
            .unwrap_or_else(|e| panic!("création codée hors période du {date} : {e:?}"));
    }
    creer(&pool, &s, corps(&s, d(2026, 2, 15), dec!(100), None))
        .await
        .expect("une écriture sans code de la période se crée");
}

/// Seul `filed` gèle : brouillon, rouvert, remplacé ne gèlent pas ; le
/// décompte d'une autre société non plus.
#[sqlx::test(migrations = "./test-schema")]
async fn seul_le_statut_depose_gele(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    // Brouillon de T2.
    brouillon(&pool, &s, VatReturnKind::Initial, None, (2026, 2), &[]).await;
    creer(&pool, &s, corps(&s, d(2026, 5, 1), dec!(1), Some(x)))
        .await
        .expect("brouillon : aucun gel");
    // T1 déposé puis rouvert.
    let t1 = depose(&pool, &s, 1, &[]).await;
    let t1 = rouvrir(&pool, &s, &t1, t(2, 1, 9, 0)).await;
    creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(1), Some(x)))
        .await
        .expect("rouvert : aucun gel");
    // Rectificatif déposé : T1 v1 remplacé, v2 déposé — v2 gèle.
    let v2 = brouillon(
        &pool,
        &s,
        VatReturnKind::Correction,
        Some(t1.id),
        (2026, 1),
        &[],
    )
    .await;
    let v2 = deposer_le(&pool, &s, &v2, t(2, 2, 9, 0)).await;
    attendu_periode(
        creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(1), Some(x))).await,
        &v2,
        d(2026, 2, 1),
        "rectificatif déposé",
    );
    // v2 rouvert à son tour : v1 `superseded` seul reste, il ne gèle pas.
    rouvrir(&pool, &s, &v2, t(2, 3, 9, 0)).await;
    // Un autre montant : la règle anti-doublon refuserait l'écriture identique
    // créée plus haut, après tout refus de gel.
    creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(2), Some(x)))
        .await
        .expect("remplacé : aucun gel");
    // T3 déposé par une AUTRE société.
    let (b, ub) = societe_b(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    let vb = vr::create_draft_in_tx(
        &mut tx,
        b,
        ub,
        t(1, 1, 8, 0),
        VatReturnKind::Initial,
        None,
        &instantane(2026, 3),
        &[],
    )
    .await
    .unwrap();
    vr::lock_for_filing_in_tx(&mut tx, b, vb.id, vb.version)
        .await
        .unwrap();
    vr::mark_filed_in_tx(&mut tx, b, vb.id, ub, t(1, 10, 10, 0), None)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    creer(&pool, &s, corps(&s, d(2026, 8, 1), dec!(1), Some(x)))
        .await
        .expect("le décompte d'une autre société ne gèle rien");
}

/// Une seconde société et son utilisateur.
async fn societe_b(pool: &MySqlPool) -> (i64, i64) {
    let b: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société B', 'Rue 2, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let ub = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin_b', '$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams', 'Admin', \
         TRUE, ?)",
    )
    .bind(b)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (b, ub)
}

/// Revue de code P1 (M1) — l'empreinte de la lecture verrouillante : les
/// décomptes d'une AUTRE société, tenus `FOR UPDATE` (un dépôt, une réouverture
/// de cette société), ne font attendre ni la création codée, ni le `PUT`, ni la
/// suppression d'une écriture de la société A. Sous un parcours de la clé
/// primaire, l'écrivain les attendrait.
#[sqlx::test(migrations = "./test-schema")]
async fn la_lecture_ne_tient_pas_les_decomptes_d_une_autre_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    // Une écriture de A, comptée par un décompte de A déposé (T1) : la lecture
    // par écriture et par dates a quelque chose à parcourir.
    let e = creer(&pool, &s, corps(&s, d(2026, 2, 10), dec!(100), Some(x)))
        .await
        .unwrap();
    depose(&pool, &s, 1, &[(e, d(2026, 2, 10))]).await;
    let (b, ub) = societe_b(&pool).await;
    // B : un brouillon et un décompte déposé de T2.
    let mut tx = pool.begin().await.unwrap();
    let vb1 = vr::create_draft_in_tx(
        &mut tx,
        b,
        ub,
        t(1, 1, 8, 0),
        VatReturnKind::Initial,
        None,
        &instantane(2026, 2),
        &[],
    )
    .await
    .unwrap();
    vr::lock_for_filing_in_tx(&mut tx, b, vb1.id, vb1.version)
        .await
        .unwrap();
    vr::mark_filed_in_tx(&mut tx, b, vb1.id, ub, t(1, 10, 10, 0), None)
        .await
        .unwrap();
    let vb2 = vr::create_draft_in_tx(
        &mut tx,
        b,
        ub,
        t(1, 1, 8, 0),
        VatReturnKind::Initial,
        None,
        &instantane(2026, 3),
        &[],
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    // B tient ses deux décomptes `FOR UPDATE`.
    let mut verrou = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM vat_returns WHERE id IN (?, ?) FOR UPDATE")
        .bind(vb1.id)
        .bind(vb2.id)
        .execute(&mut *verrou)
        .await
        .unwrap();
    let delai = std::time::Duration::from_secs(10);
    let cree = tokio::time::timeout(
        delai,
        creer(&pool, &s, corps(&s, d(2026, 5, 3), dec!(7), Some(x))),
    )
    .await
    .expect("la création codée de A n'attend pas les décomptes de B")
    .unwrap();
    tokio::time::timeout(
        delai,
        modifier(&pool, &s, cree, corps(&s, d(2026, 8, 3), dec!(8), Some(x))),
    )
    .await
    .expect("le PUT de A n'attend pas les décomptes de B")
    .unwrap();
    tokio::time::timeout(
        delai,
        journal_entries::delete_by_id(&pool, s.company_id, cree, admin(&s)),
    )
    .await
    .expect("la suppression de A n'attend pas les décomptes de B")
    .unwrap();
    verrou.rollback().await.unwrap();
}

/// Revue de code P1 (L4) — un dépôt et une création codée de la même période,
/// lancés **ensemble**, se terminent, chacun sous le rejeu de sa route
/// (`retry_on_deadlock`) : le dépôt réussit, la création passe avant lui ou est
/// refusée `VAT_PERIOD_FILED` après lui.
///
/// ⚠️ La fiche attendait « sans interblocage, aucun rejeu » ; le premier passage
/// de ce test a rendu un 1213 au dépôt. Le cycle ne passe pas par `vat_returns` :
/// le dépôt tient la sentinelle `companies` (rang 1) et attend l'exercice ; la
/// création tient l'exercice et l'insertion de l'écriture prend le verrou partagé
/// de clé étrangère sur la même ligne `companies`. Cycle de l'ordre de 84-1
/// (`vat_returns.rs`, « Les cycles restants … toute route qui appelle une
/// fonction de statut s'enveloppe de `retry_on_deadlock` ») : le rejeu le rompt.
#[sqlx::test(migrations = "./test-schema")]
async fn un_depot_et_une_creation_codee_ensemble_se_terminent_sous_le_rejeu(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let v = brouillon(&pool, &s, VatReturnKind::Initial, None, (2026, 1), &[]).await;
    let depot = {
        let pool = pool.clone();
        let (c, u, id, version) = (s.company_id, s.admin_user_id, v.id, v.version);
        tokio::spawn(async move {
            kesh_db::retry::retry_on_deadlock("test::depot", || {
                let pool = pool.clone();
                async move {
                    let mut tx = pool.begin().await.unwrap();
                    vr::lock_for_filing_in_tx(&mut tx, c, id, version).await?;
                    vr::mark_filed_in_tx(&mut tx, c, id, u, t(1, 10, 10, 0), None).await?;
                    tx.commit().await.unwrap();
                    Ok::<(), DbError>(())
                }
            })
            .await
        })
    };
    let creation = {
        let pool = pool.clone();
        let c = corps(&s, d(2026, 2, 1), dec!(1), Some(x));
        let (fy, acteur) = (s.fiscal_year_id, admin(&s));
        tokio::spawn(async move {
            kesh_db::retry::retry_on_deadlock("test::creation", || {
                journal_entries::create(&pool, fy, acteur, c.clone())
            })
            .await
        })
    };
    depot
        .await
        .unwrap()
        .expect("le dépôt aboutit (rejoué au besoin)");
    match creation.await.unwrap() {
        Ok(_) | Err(DbError::VatPeriodFiled { .. }) => {}
        autre => panic!("création : passée avant le dépôt ou refusée après lui, reçu {autre:?}"),
    }
}

// ---------------------------------------------------------------------------
// Portée a — le `PUT` d'une écriture comptée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn le_put_d_une_ecriture_comptee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let y = code_hors_champ(&pool, &s, "Y", true).await;
    let le = d(2026, 2, 10);
    let e = creer(&pool, &s, corps(&s, le, dec!(100), Some(x)))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[(e, le)]).await;

    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, le, dec!(101), Some(x))).await,
        &t1,
        "montant",
    );
    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, d(2026, 5, 1), dec!(100), Some(x))).await,
        &t1,
        "date hors de la période (état « avant »)",
    );
    let mut autre_compte = corps(&s, le, dec!(100), Some(x));
    autre_compte.lines[1].account_id = s.accounts["1100"];
    attendu_comptee(modifier(&pool, &s, e, autre_compte).await, &t1, "compte");
    let mut ligne_ajoutee = corps(&s, le, dec!(100), Some(x));
    ligne_ajoutee.lines[1].credit = dec!(60);
    ligne_ajoutee
        .lines
        .push(ligne(s.accounts["1100"], Decimal::ZERO, dec!(40), None));
    attendu_comptee(
        modifier(&pool, &s, e, ligne_ajoutee).await,
        &t1,
        "ligne ajoutée",
    );
    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, le, dec!(100), Some(y))).await,
        &t1,
        "code seul (VatAttributes)",
    );
    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, le, dec!(100), None)).await,
        &t1,
        "code retiré",
    );

    // Identique : no-op (version inchangée).
    let v0 = version(&pool, &s, e).await;
    assert_eq!(
        modifier(&pool, &s, e, corps(&s, le, dec!(100), Some(x)))
            .await
            .unwrap(),
        v0,
        "un PUT identique est un no-op"
    );
    // Libellé et journal : permis, et l'écriture reste comptée (gel par
    // `journal_entry_id`, lignes remplacées).
    let mut libelle = corps(&s, le, dec!(100), Some(x));
    libelle.description = "Libellé corrigé".into();
    libelle.journal = Journal::Achats;
    assert_eq!(modifier(&pool, &s, e, libelle).await.unwrap(), v0 + 1);
    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, le, dec!(102), Some(x))).await,
        &t1,
        "montant après un PUT d'attributs",
    );
}

/// Une écriture **non comptée** de la période déposée : sans code, ses
/// montants se modifient ; un code ajouté est refusé ; une écriture codée
/// déplacée dans la période est refusée à la nouvelle date.
#[sqlx::test(migrations = "./test-schema")]
async fn le_put_dans_une_periode_deposee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let sans = creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(100), None))
        .await
        .unwrap();
    let codee_dehors = creer(&pool, &s, corps(&s, d(2026, 5, 1), dec!(100), Some(x)))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[]).await;
    modifier(&pool, &s, sans, corps(&s, d(2026, 2, 1), dec!(150), None))
        .await
        .expect("montants d'une écriture sans code de la période");
    attendu_periode(
        modifier(
            &pool,
            &s,
            sans,
            corps(&s, d(2026, 2, 1), dec!(150), Some(x)),
        )
        .await,
        &t1,
        d(2026, 2, 1),
        "code ajouté",
    );
    attendu_periode(
        modifier(
            &pool,
            &s,
            codee_dehors,
            corps(&s, d(2026, 3, 5), dec!(100), Some(x)),
        )
        .await,
        &t1,
        d(2026, 3, 5),
        "écriture codée déplacée dans la période",
    );
}

// ---------------------------------------------------------------------------
// Suppression, recodage, contre-passation
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn la_suppression(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let comptee = creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(100), Some(x)))
        .await
        .unwrap();
    let codee = creer(&pool, &s, corps(&s, d(2026, 2, 2), dec!(100), Some(x)))
        .await
        .unwrap();
    let sans = creer(&pool, &s, corps(&s, d(2026, 2, 3), dec!(100), None))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[(comptee, d(2026, 2, 1))]).await;
    attendu_comptee(
        journal_entries::delete_by_id(&pool, s.company_id, comptee, admin(&s)).await,
        &t1,
        "suppression comptée",
    );
    attendu_periode(
        journal_entries::delete_by_id(&pool, s.company_id, codee, admin(&s)).await,
        &t1,
        d(2026, 2, 2),
        "suppression codée de la période",
    );
    journal_entries::delete_by_id(&pool, s.company_id, sans, admin(&s))
        .await
        .expect("suppression sans code de la période");
}

async fn demande(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
    description: Option<&str>,
    vat: Option<i64>,
) -> EntryAttributesChange {
    let e = journal_entries::find_by_id(pool, s.company_id, id)
        .await
        .unwrap()
        .unwrap();
    EntryAttributesChange {
        entry_id: id,
        version: e.entry.version,
        description: description.map(str::to_string),
        lines: vat
            .map(|c| {
                vec![LineAttributesChange {
                    line_id: e.lines[0].id,
                    vat: Change::Set(tva(c).unwrap()),
                    project_id: Change::Unchanged,
                }]
            })
            .unwrap_or_default(),
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_geste_attributs_de_ligne(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let y = code_hors_champ(&pool, &s, "Y", true).await;
    let comptee = creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(100), Some(x)))
        .await
        .unwrap();
    let sans = creer(&pool, &s, corps(&s, d(2026, 2, 2), dec!(100), None))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[(comptee, d(2026, 2, 1))]).await;
    let appliquer = |c: EntryAttributesChange| {
        let pool = pool.clone();
        let acteur = admin(&s);
        let company_id = s.company_id;
        async move {
            line_attributes::apply_one(&pool, acteur, true, company_id, c, false)
                .await
                .map(|a| a.changed)
        }
    };
    attendu_comptee(
        appliquer(demande(&pool, &s, comptee, None, Some(y)).await).await,
        &t1,
        "recodage d'une ligne comptée",
    );
    attendu_periode(
        appliquer(demande(&pool, &s, sans, None, Some(x)).await).await,
        &t1,
        d(2026, 2, 2),
        "code posé sur une écriture sans code de la période",
    );
    assert!(
        appliquer(demande(&pool, &s, comptee, Some("Nouveau libellé"), None).await)
            .await
            .unwrap(),
        "le libellé d'une écriture comptée se modifie"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_contre_passation(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let a = creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(100), Some(x)))
        .await
        .unwrap();
    let b = creer(&pool, &s, corps(&s, d(2026, 2, 2), dec!(100), Some(x)))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[(a, d(2026, 2, 1))]).await;
    // Datée du jour, dans une période ouverte : permise (l'écriture comptée
    // n'est pas touchée).
    let mut tx = pool.begin().await.unwrap();
    journal_entries::reverse_in_tx(
        &mut tx,
        s.company_id,
        a,
        admin(&s),
        CancellationDating::Today(d(2026, 7, 15)),
    )
    .await
    .expect("contre-passation datée d'une période ouverte");
    tx.rollback().await.unwrap();
    // Datée de l'origine (annulations `OriginDate`), dans la période déposée :
    // refusée, elle recopie les codes.
    let mut tx = pool.begin().await.unwrap();
    attendu_periode(
        journal_entries::reverse_in_tx(
            &mut tx,
            s.company_id,
            b,
            admin(&s),
            CancellationDating::OriginDate,
        )
        .await,
        &t1,
        d(2026, 2, 2),
        "contre-passation datée de l'origine",
    );
}

// ---------------------------------------------------------------------------
// Précédences
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn les_precedences(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let inactif = code_hors_champ(&pool, &s, "Z", false).await;
    let le = d(2026, 2, 10);
    let e = creer(&pool, &s, corps(&s, le, dec!(100), Some(x)))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[(e, le)]).await;

    // Au `PUT`, l'écriture comptée parle avant les contrôles de TVA (code
    // inactif dans le corps).
    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, le, dec!(100), Some(inactif))).await,
        &t1,
        "décompte avant le code inactif",
    );
    // Le décompte avant le gel complet et le verrou de période.
    sqlx::query("UPDATE accounts SET frozen_full_through = '2026-03-31' WHERE id = ?")
        .bind(s.accounts["4000"])
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE companies SET books_locked_through = '2026-03-31' WHERE id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    attendu_periode(
        creer(&pool, &s, corps(&s, le, dec!(100), Some(x))).await,
        &t1,
        le,
        "période avant gel complet et verrou",
    );
    attendu_comptee(
        journal_entries::delete_by_id(&pool, s.company_id, e, admin(&s)).await,
        &t1,
        "décompte avant gel complet et verrou (suppression)",
    );
    // Sans code, la période laisse passer : le gel complet parle.
    match creer(&pool, &s, corps(&s, le, dec!(100), None)).await {
        Err(DbError::AccountFrozen { .. }) => {}
        autre => panic!("gel complet attendu, reçu {autre:?}"),
    }
    // L'exercice clos avant le décompte.
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(s.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    match creer(&pool, &s, corps(&s, le, dec!(100), Some(x))).await {
        Err(DbError::FiscalYearClosed) => {}
        autre => panic!("exercice clos attendu, reçu {autre:?}"),
    }
}

// ---------------------------------------------------------------------------
// AC-9 — les taux figés
// ---------------------------------------------------------------------------

async fn taux(pool: &MySqlPool, s: &SeededCompany, categorie: &str) -> kesh_db::entities::VatRate {
    let id: i64 = sqlx::query_scalar(
        "SELECT id FROM vat_rates WHERE company_id = ? AND category = ? AND jurisdiction = 'CH'",
    )
    .bind(s.company_id)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let r = vat_rates::find_by_id_for_company(&mut tx, s.company_id, id)
        .await
        .unwrap()
        .unwrap();
    tx.rollback().await.unwrap();
    r
}

async fn changer_taux(
    pool: &MySqlPool,
    s: &SeededCompany,
    r: &kesh_db::entities::VatRate,
    label: &str,
    valid_to: Option<NaiveDate>,
    active: bool,
) -> Result<(), DbError> {
    let mut tx = pool.begin().await.unwrap();
    vat_rates::update_for_company(
        &mut tx,
        s.company_id,
        r.id,
        &UpdateVatRate {
            label: label.into(),
            valid_to,
            active,
        },
        r.version,
    )
    .await?;
    tx.rollback().await.unwrap();
    Ok(())
}

fn attendu_taux(r: Result<impl std::fmt::Debug, DbError>, v: &VatReturnRecord, quoi: &str) {
    match r {
        Err(DbError::VatRateFrozen {
            vat_return_id,
            entry_date,
            ..
        }) => {
            assert_eq!(vat_return_id, v.id, "{quoi}");
            assert_eq!(entry_date, d(2026, 2, 10), "{quoi}");
        }
        autre => panic!("{quoi} : VAT_RATE_FROZEN attendu, reçu {autre:?}"),
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn les_taux_figes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Une ligne comptée de catégorie `normal`, datée du 2026-02-10.
    let t1 = depose(&pool, &s, 1, &[(999, d(2026, 2, 10))]).await;
    let normal = taux(&pool, &s, "normal").await;
    assert_eq!(normal.valid_to, None);

    // Fin posée au jour de la ligne (exclusive : le taux ne la couvre plus) →
    // refusée ; au lendemain → permise (la ligne garde son taux).
    attendu_taux(
        changer_taux(
            &pool,
            &s,
            &normal,
            &normal.label,
            Some(d(2026, 2, 10)),
            true,
        )
        .await,
        &t1,
        "fin raccourcie avant la ligne",
    );
    // La ligne tombe ENTRE l'ancienne fin (+∞) et la nouvelle (M8 : l'intervalle,
    // non la seule nouvelle fin).
    attendu_taux(
        changer_taux(&pool, &s, &normal, &normal.label, Some(d(2026, 2, 1)), true).await,
        &t1,
        "fin raccourcie bien avant la ligne",
    );
    changer_taux(
        &pool,
        &s,
        &normal,
        &normal.label,
        Some(d(2026, 2, 11)),
        true,
    )
    .await
    .expect("fin raccourcie après la dernière ligne comptée");
    changer_taux(&pool, &s, &normal, "Libellé seul", None, true)
        .await
        .expect("le libellé seul");
    attendu_taux(
        changer_taux(&pool, &s, &normal, &normal.label, None, false).await,
        &t1,
        "activité changée",
    );
    // Désactivation.
    let mut tx = pool.begin().await.unwrap();
    attendu_taux(
        vat_rates::deactivate_for_company(&mut tx, s.company_id, normal.id, normal.version).await,
        &t1,
        "désactivation",
    );
    tx.rollback().await.unwrap();
    // Création couvrant la ligne.
    let nouveau = |categorie: &str, juridiction: Juridiction| NewVatRate {
        company_id: s.company_id,
        jurisdiction: juridiction,
        category: categorie.into(),
        label: "Taux".into(),
        rate: dec!(9.0),
        valid_from: d(2026, 1, 1),
        valid_to: Some(d(2026, 3, 1)),
    };
    let mut tx = pool.begin().await.unwrap();
    attendu_taux(
        vat_rates::create_for_company(&mut tx, &nouveau("normal", Juridiction::CH)).await,
        &t1,
        "création",
    );
    tx.rollback().await.unwrap();
    // Autre catégorie, autre juridiction : permis.
    let mut tx = pool.begin().await.unwrap();
    vat_rates::create_for_company(&mut tx, &nouveau("reduced", Juridiction::CH))
        .await
        .expect("autre catégorie");
    let de: Juridiction = "DE".parse().unwrap();
    vat_rates::create_for_company(&mut tx, &nouveau("normal", de))
        .await
        .expect("autre juridiction");
    tx.rollback().await.unwrap();
    // Décompte rouvert : permis.
    rouvrir(&pool, &s, &t1, t(2, 1, 9, 0)).await;
    changer_taux(
        &pool,
        &s,
        &normal,
        &normal.label,
        Some(d(2026, 2, 10)),
        true,
    )
    .await
    .expect("décompte rouvert");
}

// ---------------------------------------------------------------------------
// Q-2-5 — la concordance annuelle
// ---------------------------------------------------------------------------

/// La séquence de 84-5 : dépôt de la concordance, puis regel des périodes
/// rouvertes (C-0-16), dans la même transaction.
async fn deposer_concordance(
    pool: &MySqlPool,
    s: &SeededCompany,
    v: &VatReturnRecord,
    quand: NaiveDateTime,
) {
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut tx, s.company_id, v.id, v.version)
        .await
        .unwrap();
    vr::mark_filed_in_tx(&mut tx, s.company_id, v.id, s.admin_user_id, quand, None)
        .await
        .unwrap();
    vr::mark_reopened_refiled_in_tx(&mut tx, s.company_id, 2026, v.id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_concordance_et_les_periodes_rouvertes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    // Une écriture comptée par la seule concordance, datée de T1.
    let e = creer(&pool, &s, corps(&s, d(2026, 2, 5), dec!(100), Some(x)))
        .await
        .unwrap();
    // T1 déposé puis rouvert AVANT la concordance.
    let t1 = depose(&pool, &s, 1, &[]).await;
    let t1 = rouvrir(&pool, &s, &t1, t(1, 20, 9, 0)).await;
    let annuel = brouillon(
        &pool,
        &s,
        VatReturnKind::Annual,
        None,
        (2026, 0),
        &[ligne_comptee(e, d(2026, 2, 5))],
    )
    .await;
    deposer_concordance(&pool, &s, &annuel, t(2, 15, 10, 0)).await;
    let t1 = vr::find_by_id(&pool, s.company_id, t1.id)
        .await
        .unwrap()
        .unwrap();
    // Regelée : la ligne codée de T1 est refusée par sa propre version.
    attendu_periode(
        creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(1), Some(x))).await,
        &t1,
        d(2026, 2, 1),
        "période regelée par la concordance",
    );
    let annuel = vr::find_by_id(&pool, s.company_id, annuel.id)
        .await
        .unwrap()
        .unwrap();
    attendu_comptee(
        modifier(&pool, &s, e, corps(&s, d(2026, 2, 5), dec!(2), Some(x))).await,
        &annuel,
        "comptée par la seule concordance",
    );
    // T1 rouvert de nouveau, APRÈS la concordance (1 ms après son dépôt) :
    // permis.
    rouvrir(&pool, &s, &t1, t(2, 15, 10, 1)).await;
    creer(&pool, &s, corps(&s, d(2026, 2, 1), dec!(1), Some(x)))
        .await
        .expect("période rouverte après la concordance");
    modifier(&pool, &s, e, corps(&s, d(2026, 2, 5), dec!(2), Some(x)))
        .await
        .expect("comptée par la seule concordance, période rouverte après elle");
    // Hors de toute période rouverte : la concordance gèle.
    attendu_periode(
        creer(&pool, &s, corps(&s, d(2026, 5, 1), dec!(1), Some(x))).await,
        &annuel,
        d(2026, 5, 1),
        "hors des périodes rouvertes",
    );
}

// ---------------------------------------------------------------------------
// Concurrence (AC-5, C-0-13)
// ---------------------------------------------------------------------------

/// Un dépôt non commité (exercices puis brouillon) fait attendre la création
/// d'une ligne codée de sa période, qui rend `VAT_PERIOD_FILED` après son
/// `COMMIT`.
#[sqlx::test(migrations = "./test-schema")]
async fn un_depot_en_cours_fait_attendre_la_creation_codee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let v = brouillon(&pool, &s, VatReturnKind::Initial, None, (2026, 1), &[]).await;
    let mut depot = pool.begin().await.unwrap();
    vr::lock_for_filing_in_tx(&mut depot, s.company_id, v.id, v.version)
        .await
        .unwrap();
    let ecrivain = {
        let pool = pool.clone();
        let c = corps(&s, d(2026, 2, 1), dec!(1), Some(x));
        let (fy, acteur) = (s.fiscal_year_id, admin(&s));
        tokio::spawn(async move {
            journal_entries::create(&pool, fy, acteur, c)
                .await
                .map(|_| ())
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM fiscal_years", "FOR UPDATE"], || ecrivain
            .is_finished())
        .await,
        "la création n'a pas attendu le dépôt"
    );
    let filed = vr::mark_filed_in_tx(
        &mut depot,
        s.company_id,
        v.id,
        s.admin_user_id,
        t(1, 10, 10, 0),
        None,
    )
    .await
    .unwrap();
    depot.commit().await.unwrap();
    attendu_periode(
        ecrivain.await.unwrap(),
        &filed,
        d(2026, 2, 1),
        "après le dépôt",
    );
}

/// Une création codée qui tient l'exercice fait attendre le dépôt ; tous deux
/// aboutissent, sans interblocage (l'ordre C-0-13 est tenu).
#[sqlx::test(migrations = "./test-schema")]
async fn une_creation_codee_fait_attendre_le_depot(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let v = brouillon(&pool, &s, VatReturnKind::Initial, None, (2026, 1), &[]).await;
    let mut tx = pool.begin().await.unwrap();
    let cree = journal_entries::create_in_tx(
        &mut tx,
        s.fiscal_year_id,
        admin(&s),
        corps(&s, d(2026, 2, 1), dec!(1), Some(x)),
        true,
    )
    .await
    .expect("la création précède le dépôt");
    let depot = {
        let pool = pool.clone();
        let (c, id, version) = (s.company_id, v.id, v.version);
        tokio::spawn(async move {
            let mut tx = pool.begin().await.unwrap();
            let r = vr::lock_for_filing_in_tx(&mut tx, c, id, version).await;
            tx.rollback().await.unwrap();
            r.map(|_| ())
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["FOR UPDATE"], || depot.is_finished()).await,
        "le dépôt n'a pas attendu la création"
    );
    tx.commit().await.unwrap();
    depot
        .await
        .unwrap()
        .expect("le dépôt aboutit sans interblocage");
    assert!(cree.entry.id > 0);
}

/// Un brouillon verrouillé par `lock_for_update_in_tx`, **sans** les exercices
/// (rectificatif, suppression d'un brouillon), fait attendre la création d'une
/// ligne codée de sa période : la lecture verrouillante porte sur les statuts
/// susceptibles de changer (M10).
#[sqlx::test(migrations = "./test-schema")]
async fn un_brouillon_verrouille_fait_attendre_la_creation_codee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let v = brouillon(&pool, &s, VatReturnKind::Initial, None, (2026, 1), &[]).await;
    let mut verrou = pool.begin().await.unwrap();
    vr::lock_for_update_in_tx(&mut verrou, s.company_id, v.id)
        .await
        .unwrap();
    let ecrivain = {
        let pool = pool.clone();
        let c = corps(&s, d(2026, 2, 1), dec!(1), Some(x));
        let (fy, acteur) = (s.fiscal_year_id, admin(&s));
        tokio::spawn(async move {
            journal_entries::create(&pool, fy, acteur, c)
                .await
                .map(|_| ())
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM vat_returns", "LOCK IN SHARE MODE"], || {
            ecrivain.is_finished()
        })
        .await,
        "la création n'a pas attendu le brouillon verrouillé"
    );
    // Toujours en attente un instant plus tard : une requête vue en passant ne
    // suffit pas (M10, filtre `filed` dans le SQL : la création n'attendrait pas).
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    assert!(
        !ecrivain.is_finished(),
        "la création doit attendre le brouillon verrouillé jusqu'à son ROLLBACK"
    );
    verrou.rollback().await.unwrap();
    ecrivain
        .await
        .unwrap()
        .expect("brouillon : aucun gel, la création passe");
}

/// Une réouverture non commitée (aucun exercice) fait attendre le `PUT` d'une
/// écriture comptée, qui passe après son `COMMIT`.
#[sqlx::test(migrations = "./test-schema")]
async fn une_reouverture_en_cours_fait_attendre_le_put(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let x = code_hors_champ(&pool, &s, "X", true).await;
    let le = d(2026, 2, 10);
    let e = creer(&pool, &s, corps(&s, le, dec!(100), Some(x)))
        .await
        .unwrap();
    let t1 = depose(&pool, &s, 1, &[(e, le)]).await;
    let mut reouverture = pool.begin().await.unwrap();
    vr::mark_reopened_in_tx(
        &mut reouverture,
        s.company_id,
        t1.id,
        t1.version,
        s.admin_user_id,
        t(2, 1, 9, 0),
        "Erreur",
    )
    .await
    .unwrap();
    let v = version(&pool, &s, e).await;
    let ecrivain = {
        let pool = pool.clone();
        let c = corps(&s, le, dec!(120), Some(x));
        let (company_id, acteur) = (s.company_id, admin(&s));
        tokio::spawn(async move {
            journal_entries::update(&pool, company_id, e, v, acteur, c)
                .await
                .map(|_| ())
        })
    };
    assert!(
        attendre_une_requete_en_cours(&pool, &["vat_return", "LOCK IN SHARE MODE"], || ecrivain
            .is_finished())
        .await,
        "le PUT n'a pas attendu la réouverture"
    );
    reouverture.commit().await.unwrap();
    ecrivain
        .await
        .unwrap()
        .expect("après la réouverture, le PUT passe");
}
