//! Story 88-2 — « le plus strict l'emporte » aux écrivains du journal, à la
//! réaffectation, au lettrage manuel et à l'écran (AC-2 à AC-4, AC-6, AC-9).
//!
//! La décision est celle de `kesh_core::accounting::freezes` (`verdict_of`,
//! `writer_refusal`, `edit_permission`) ; ces tests vérifient qu'elle est la
//! seule, aux rangs existants : deux gels à la fois rendent la cause du rang le
//! plus strict, un `PUT` d'attributs seuls est refusé sous exercice clos,
//! verrou de période et gel complet, et passe sous gel des montants (journal
//! compris), chaque état d'un `PUT` se juge à sa date et sur ses comptes.
//!
//! Les bornes et les statuts se posent en SQL direct, comme dans
//! `account_freezes_refusals.rs` (Story 88-1b).

use chrono::NaiveDate;
use kesh_core::accounting::freezes::{
    self, EtatEcriture, FiscalYearFact, FreezeLevel, Gel, GelFacts, Gesture, Verdict,
};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
use kesh_db::errors::{DbError, ModificationBlocker};
use kesh_db::repositories::letterings::{self, Mode, Origin};
use kesh_db::repositories::{journal_entries, project_reassignment};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// La borne de tous les gels de ce fichier.
fn borne() -> NaiveDate {
    d(2026, 3, 31)
}

fn lendemain() -> NaiveDate {
    d(2026, 4, 1)
}

fn admin(s: &SeededCompany) -> Acteur {
    Acteur::utilisateur(s.admin_user_id)
}

async fn geler(
    pool: &MySqlPool,
    account_id: i64,
    full: Option<NaiveDate>,
    amounts: Option<NaiveDate>,
) {
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? WHERE id = ?",
    )
    .bind(full)
    .bind(amounts)
    .bind(account_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn gel_complet(pool: &MySqlPool, account_id: i64) {
    geler(pool, account_id, Some(borne()), None).await;
}

async fn gel_des_montants(pool: &MySqlPool, account_id: i64) {
    geler(pool, account_id, None, Some(borne())).await;
}

async fn verrouiller_les_livres(pool: &MySqlPool, s: &SeededCompany, through: Option<NaiveDate>) {
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(through)
        .bind(s.company_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Clôt (ou rouvre) l'exercice seedé, en SQL direct.
async fn statut_exercice(pool: &MySqlPool, s: &SeededCompany, statut: &str) {
    sqlx::query("UPDATE fiscal_years SET status = ? WHERE id = ?")
        .bind(statut)
        .bind(s.fiscal_year_id)
        .execute(pool)
        .await
        .unwrap();
}

/// Un exercice postérieur clos (2031), qui reprend dans son bilan cumulatif
/// toute écriture de l'exercice seedé (2020-2030). Rend son identifiant.
async fn exercice_posterieur_clos(pool: &MySqlPool, s: &SeededCompany) -> i64 {
    sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice 2031', '2031-01-01', '2031-12-31', 'Closed')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

fn ligne(account_id: i64, debit: Decimal, credit: Decimal) -> NewJournalEntryLine {
    NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    }
}

fn ecriture(
    s: &SeededCompany,
    date: NaiveDate,
    debit: &str,
    credit: &str,
    montant: Decimal,
) -> NewJournalEntry {
    NewJournalEntry {
        company_id: s.company_id,
        entry_date: date,
        journal: Journal::OD,
        description: "Écriture du plus strict".into(),
        project_id: None,
        lines: vec![
            ligne(s.accounts[debit], montant, Decimal::ZERO),
            ligne(s.accounts[credit], Decimal::ZERO, montant),
        ],
    }
}

async fn creer(pool: &MySqlPool, s: &SeededCompany, new: NewJournalEntry) -> i64 {
    journal_entries::create(pool, s.fiscal_year_id, admin(s), new)
        .await
        .expect("écriture de montage")
        .entry
        .id
}

/// Le refus `ACCOUNT_FROZEN` attendu.
#[track_caller]
fn gele<T: std::fmt::Debug>(
    r: Result<T, DbError>,
    account_id: i64,
    level: FreezeLevel,
    attempted: NaiveDate,
) {
    match r {
        Err(DbError::AccountFrozen {
            account_id: a,
            level: l,
            frozen_through,
            attempted: t,
            ..
        }) => {
            assert_eq!(a, account_id, "compte");
            assert_eq!(l, level, "niveau");
            assert_eq!(frozen_through, borne(), "borne");
            assert_eq!(t, attempted, "date de l'état gelé");
        }
        other => panic!("ACCOUNT_FROZEN {level:?} attendu, reçu {other:?}"),
    }
}

/// Le même corps, attributs seuls changés (journal, libellé).
fn attributs(new: &NewJournalEntry, journal: Journal) -> NewJournalEntry {
    let mut a = new.clone();
    a.journal = journal;
    a.description = "Libellé corrigé".into();
    a
}

// ---------------------------------------------------------------------------
// AC-2, AC-9 — chaque état du `PUT` à sa date, sur ses comptes
// ---------------------------------------------------------------------------

/// L'exemple de l'AC-2 : un `PUT` qui déplace une écriture d'un compte non
/// gelé, daté avant la borne, vers un compte gelé jusqu'à cette borne, daté
/// après elle — aucun des deux états n'est gelé, le `PUT` passe.
#[sqlx::test(migrations = "./test-schema")]
async fn put_d_un_compte_libre_avant_la_borne_vers_un_compte_gele_apres_elle_passe(
    pool: MySqlPool,
) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 3, 10), "1000", "3000", dec!(50)),
    )
    .await;
    gel_complet(&pool, s.accounts["1100"]).await;
    journal_entries::update(
        &pool,
        s.company_id,
        id,
        1,
        admin(&s),
        ecriture(&s, lendemain(), "1100", "3000", dec!(50)),
    )
    .await
    .expect("aucun des deux états n'est gelé");
}

/// Seul l'état « avant » est gelé : `attempted` = l'ancienne date.
#[sqlx::test(migrations = "./test-schema")]
async fn put_dont_seul_l_etat_avant_est_gele_rend_l_ancienne_date(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(50)),
    )
    .await;
    gel_complet(&pool, s.accounts["1100"]).await;
    let r = journal_entries::update(
        &pool,
        s.company_id,
        id,
        1,
        admin(&s),
        ecriture(&s, lendemain(), "1000", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1100"], FreezeLevel::Full, d(2026, 3, 10));
}

/// AC-1 bis — l'ancienne date sous le verrou de période, l'état « après » sous
/// gel complet : `ACCOUNT_FROZEN` (`full`, `attempted` = nouvelle date), un
/// seul appel sur la tranche des deux états.
#[sqlx::test(migrations = "./test-schema")]
async fn put_verrou_avant_et_gel_complet_apres_rend_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 1, 10), "1000", "3000", dec!(50)),
    )
    .await;
    verrouiller_les_livres(&pool, &s, Some(d(2026, 1, 31))).await;
    gel_complet(&pool, s.accounts["1100"]).await;
    let r = journal_entries::update(
        &pool,
        s.company_id,
        id,
        1,
        admin(&s),
        ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1100"], FreezeLevel::Full, d(2026, 3, 10));
}

// ---------------------------------------------------------------------------
// AC-3, AC-9 — deux gels à la fois, pour chaque écrivain
// ---------------------------------------------------------------------------

/// Création : verrou de période et gel complet → le gel complet ; exercice
/// clos et gel des montants → l'exercice clos.
#[sqlx::test(migrations = "./test-schema")]
async fn creation_sous_deux_gels_rend_le_plus_strict(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    verrouiller_les_livres(&pool, &s, Some(borne())).await;
    gel_complet(&pool, s.accounts["1000"]).await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1000"], FreezeLevel::Full, borne());

    verrouiller_les_livres(&pool, &s, None).await;
    gel_des_montants(&pool, s.accounts["1000"]).await;
    statut_exercice(&pool, &s, "Closed").await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "reçu {r:?}");
}

/// Modification : mêmes deux combinaisons.
#[sqlx::test(migrations = "./test-schema")]
async fn modification_sous_deux_gels_rend_le_plus_strict(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let new = ecriture(&s, borne(), "1000", "3000", dec!(50));
    let id = creer(&pool, &s, new.clone()).await;
    let mut montant = new.clone();
    montant.lines[0].debit = dec!(60);
    montant.lines[1].credit = dec!(60);

    verrouiller_les_livres(&pool, &s, Some(borne())).await;
    gel_complet(&pool, s.accounts["1000"]).await;
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), montant.clone()).await;
    gele(r, s.accounts["1000"], FreezeLevel::Full, borne());

    verrouiller_les_livres(&pool, &s, None).await;
    gel_des_montants(&pool, s.accounts["1000"]).await;
    statut_exercice(&pool, &s, "Closed").await;
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), montant).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "reçu {r:?}");
}

/// Suppression : mêmes deux combinaisons.
#[sqlx::test(migrations = "./test-schema")]
async fn suppression_sous_deux_gels_rend_le_plus_strict(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, ecriture(&s, borne(), "1000", "3000", dec!(50))).await;

    verrouiller_les_livres(&pool, &s, Some(borne())).await;
    gel_complet(&pool, s.accounts["1000"]).await;
    let r = journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s)).await;
    gele(r, s.accounts["1000"], FreezeLevel::Full, borne());

    verrouiller_les_livres(&pool, &s, None).await;
    gel_des_montants(&pool, s.accounts["1000"]).await;
    statut_exercice(&pool, &s, "Closed").await;
    let r = journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s)).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "reçu {r:?}");
}

/// Exercice postérieur clos et gel complet : l'exercice postérieur (rang
/// précoce), qui garde son identifiant à la conversion (AC-1, AC-3).
#[sqlx::test(migrations = "./test-schema")]
async fn l_exercice_posterieur_clos_garde_son_identifiant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let new = ecriture(&s, borne(), "1000", "3000", dec!(50));
    let id = creer(&pool, &s, new.clone()).await;
    gel_complet(&pool, s.accounts["1000"]).await;
    let posterieur = exercice_posterieur_clos(&pool, &s).await;
    for r in [
        journal_entries::update(&pool, s.company_id, id, 1, admin(&s), new.clone())
            .await
            .map(|_| ()),
        journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s)).await,
    ] {
        match r {
            Err(DbError::LaterFiscalYearClosed {
                fiscal_year_id,
                fiscal_year_name,
            }) => {
                assert_eq!(fiscal_year_id, posterieur);
                assert_eq!(fiscal_year_name, "Exercice 2031");
            }
            other => panic!("LATER_FISCAL_YEAR_CLOSED attendu, reçu {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// AC-1 bis, AC-9 — le `PUT` d'attributs seuls
// ---------------------------------------------------------------------------

/// Refusé sous exercice clos, sous verrou de période et sous gel complet ;
/// permis sous gel des montants, qu'il change le libellé, le journal seul ou
/// les comptes analytiques (C-1b-8).
#[sqlx::test(migrations = "./test-schema")]
async fn put_d_attributs_seuls_selon_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let new = ecriture(&s, borne(), "1000", "3000", dec!(50));
    let id = creer(&pool, &s, new.clone()).await;
    let corps = attributs(&new, Journal::Caisse);

    statut_exercice(&pool, &s, "Closed").await;
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), corps.clone()).await;
    assert!(matches!(r, Err(DbError::FiscalYearClosed)), "reçu {r:?}");
    statut_exercice(&pool, &s, "Open").await;

    verrouiller_les_livres(&pool, &s, Some(borne())).await;
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), corps.clone()).await;
    assert!(matches!(r, Err(DbError::PeriodLocked { .. })), "reçu {r:?}");
    verrouiller_les_livres(&pool, &s, None).await;

    gel_complet(&pool, s.accounts["1000"]).await;
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), corps.clone()).await;
    gele(r, s.accounts["1000"], FreezeLevel::Full, borne());

    gel_des_montants(&pool, s.accounts["1000"]).await;
    let e = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), corps.clone())
        .await
        .expect("libellé et journal permis sous gel des montants");
    assert_eq!(e.entry.version, 2);

    // Le journal seul.
    let mut journal_seul = corps.clone();
    journal_seul.journal = Journal::Banque;
    let e = journal_entries::update(&pool, s.company_id, id, 2, admin(&s), journal_seul.clone())
        .await
        .expect("le journal seul, permis sous gel des montants");
    assert_eq!(e.entry.journal, Journal::Banque);

    // Un compte analytique.
    let projet = sqlx::query(
        "INSERT INTO projects (company_id, code, name) VALUES (?, 'P88', 'Compte analytique')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut projets = journal_seul;
    projets.lines[1].project_id = Some(projet);
    journal_entries::update(&pool, s.company_id, id, 3, admin(&s), projets)
        .await
        .expect("compte analytique permis sous gel des montants");
}

// ---------------------------------------------------------------------------
// AC-4 — réaffectation et lettrage
// ---------------------------------------------------------------------------

/// AC-4 — concordance des deux sources : pour une écriture sans gel de
/// compte, `edit_permission` (faits lus par le test) rend `OtherAttributes` =
/// `NeedsAcknowledgement` si et seulement si `period_exposure_in_tx` la compte.
#[sqlx::test(migrations = "./test-schema")]
async fn reaffectation_concordance_de_l_exposition_et_de_la_decision(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let date = d(2026, 3, 10);
    let id = creer(&pool, &s, ecriture(&s, date, "1000", "3000", dec!(50))).await;
    let entree = project_reassignment::LockedEntry {
        id,
        fiscal_year_id: s.fiscal_year_id,
        entry_date: date,
    };

    // Les quatre fixtures : libre, période verrouillée, exercice postérieur
    // clos, exercice clos.
    for cas in ["libre", "verrou", "posterieur", "clos"] {
        verrouiller_les_livres(&pool, &s, None).await;
        statut_exercice(&pool, &s, "Open").await;
        sqlx::query("DELETE FROM fiscal_years WHERE company_id = ? AND id <> ?")
            .bind(s.company_id)
            .bind(s.fiscal_year_id)
            .execute(&pool)
            .await
            .unwrap();
        match cas {
            "verrou" => verrouiller_les_livres(&pool, &s, Some(borne())).await,
            "posterieur" => {
                exercice_posterieur_clos(&pool, &s).await;
            }
            "clos" => statut_exercice(&pool, &s, "Closed").await,
            _ => {}
        }

        // Les faits, lus par le test.
        let (statut, books): (String, Option<NaiveDate>) = sqlx::query_as(
            "SELECT fy.status, c.books_locked_through FROM fiscal_years fy \
             JOIN companies c ON c.id = fy.company_id WHERE fy.id = ?",
        )
        .bind(s.fiscal_year_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        let later: Option<(i64, String)> = sqlx::query_as(
            "SELECT id, name FROM fiscal_years WHERE company_id = ? AND id <> ? \
             AND status = 'Closed' ORDER BY start_date LIMIT 1",
        )
        .bind(s.company_id)
        .bind(s.fiscal_year_id)
        .fetch_optional(&pool)
        .await
        .unwrap();
        let faits = GelFacts {
            fiscal_year: Some(FiscalYearFact {
                closed: statut == "Closed",
                name: None,
            }),
            later_closed: if statut == "Closed" { None } else { later },
            books_locked_through: books,
            ..GelFacts::default()
        };
        let gels = freezes::gels_from_facts(
            &faits,
            EtatEcriture {
                date,
                account_ids: &[s.accounts["1000"], s.accounts["3000"]],
                coded: false,
            },
        );
        let accuse = matches!(
            freezes::edit_permission(&gels).other_attributes,
            Verdict::NeedsAcknowledgement(_)
        );

        let mut tx = pool.begin().await.unwrap();
        let exposition = project_reassignment::period_exposure_in_tx(
            &mut tx,
            s.company_id,
            std::slice::from_ref(&entree),
            books,
        )
        .await
        .unwrap();
        tx.rollback().await.unwrap();
        assert_eq!(
            exposition.entry_count == 1,
            accuse,
            "{cas} : exposition {exposition:?}, gels {gels:?}"
        );
        assert_eq!(accuse, cas != "libre", "{cas}");
    }
}

/// AC-4 — un lettrage manuel sur une ligne dont l'écriture est en période
/// verrouillée, sans gel de compte, passe encore (sa règle de période : au
/// moins une ligne ouverte).
#[sqlx::test(migrations = "./test-schema")]
async fn le_lettrage_manuel_en_periode_verrouillee_sans_gel_passe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(70)),
    )
    .await;
    let b = creer(
        &pool,
        &s,
        ecriture(&s, lendemain(), "1000", "1100", dec!(70)),
    )
    .await;
    let lignes: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE entry_id IN (?, ?) AND account_id = ? \
         ORDER BY id",
    )
    .bind(a)
    .bind(b)
    .bind(s.accounts["1100"])
    .fetch_all(&pool)
    .await
    .unwrap();
    verrouiller_les_livres(&pool, &s, Some(borne())).await;
    // Le gel des montants du compte lettré ne l'empêche pas non plus.
    gel_des_montants(&pool, s.accounts["3000"]).await;
    let mut tx = pool.begin().await.unwrap();
    letterings::create_group_in_tx(
        &mut tx,
        s.company_id,
        &lignes,
        Origin::Manual,
        Mode::Manual,
        admin(&s),
    )
    .await
    .expect("lettrage manuel permis, une ligne en période ouverte");
    tx.commit().await.unwrap();
}

// ---------------------------------------------------------------------------
// AC-6 — l'écran : motif et `editPermission`, un seul calcul
// ---------------------------------------------------------------------------

async fn etat(pool: &MySqlPool, s: &SeededCompany, id: i64) -> journal_entries::ModificationState {
    let mut tx = pool.begin().await.unwrap();
    let e = journal_entries::modification_state(&mut tx, s.company_id, id)
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    e
}

/// Gel complet : motif `ACCOUNT_FROZEN_FULL` (étiquette : le numéro du
/// compte), juste avant le verrou de période ; tous les gestes refusés.
/// Gel des montants : aucun motif, montants refusés, attributs permis.
/// Deux gels : `freezes` les porte tous deux, du plus strict au moins strict.
#[sqlx::test(migrations = "./test-schema")]
async fn modification_state_dit_le_gel_et_ce_qui_reste_permis(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, ecriture(&s, borne(), "1000", "3000", dec!(50))).await;

    let e = etat(&pool, &s, id).await;
    assert_eq!(e.blocker, None);
    assert_eq!(e.permission.amounts, Verdict::Allowed);
    assert!(e.permission.freezes.is_empty());

    gel_complet(&pool, s.accounts["3000"]).await;
    verrouiller_les_livres(&pool, &s, Some(borne())).await;
    let e = etat(&pool, &s, id).await;
    let complet = Gel::AccountFrozenFull {
        account_id: s.accounts["3000"],
        account_number: "3000".into(),
        through: borne(),
    };
    assert_eq!(
        e.blocker.as_ref().map(ModificationBlocker::code),
        Some("ACCOUNT_FROZEN_FULL"),
        "le gel complet parle avant le verrou de période"
    );
    assert_eq!(
        e.blocker.as_ref().and_then(ModificationBlocker::label),
        Some("3000".to_string())
    );
    for geste in [
        Gesture::Amounts,
        Gesture::VatAttributes,
        Gesture::OtherAttributes,
    ] {
        assert_eq!(
            *e.permission.verdict(geste),
            Verdict::Refused(complet.clone())
        );
    }
    assert_eq!(
        e.permission.freezes,
        vec![complet, Gel::PeriodLocked { through: borne() }]
    );
    assert_eq!(
        journal_entries::modification_blocker(&mut pool.begin().await.unwrap(), s.company_id, id)
            .await
            .unwrap(),
        e.blocker,
        "l'enveloppe rend le même motif"
    );

    // Gel des montants seul : aucun motif.
    verrouiller_les_livres(&pool, &s, None).await;
    gel_des_montants(&pool, s.accounts["3000"]).await;
    gel_des_montants(&pool, s.accounts["1000"]).await;
    let e = etat(&pool, &s, id).await;
    assert_eq!(
        e.blocker, None,
        "modifiable reste vrai sous gel des montants"
    );
    let montants = Gel::AccountFrozenAmounts {
        account_id: s.accounts["1000"],
        account_number: "1000".into(),
        through: borne(),
    };
    assert_eq!(e.permission.amounts, Verdict::Refused(montants.clone()));
    assert_eq!(e.permission.other_attributes, Verdict::Allowed);
    assert_eq!(e.permission.vat_attributes, Verdict::Allowed);
    assert_eq!(e.permission.freezes, vec![montants]);

    // Exercice clos : le motif garde son code, `editPermission` nomme
    // l'exercice.
    statut_exercice(&pool, &s, "Closed").await;
    let e = etat(&pool, &s, id).await;
    assert_eq!(e.blocker, Some(ModificationBlocker::FiscalYearClosed));
    match &e.permission.amounts {
        Verdict::Refused(Gel::FiscalYearClosed { fiscal_year_name }) => {
            assert_eq!(fiscal_year_name.as_deref(), Some("Exercice CI 2020-2030"));
        }
        other => panic!("exercice clos attendu, reçu {other:?}"),
    }
}
