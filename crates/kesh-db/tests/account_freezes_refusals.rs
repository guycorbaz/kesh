//! Story 88-1b — le refus `ACCOUNT_FROZEN` aux écrivains du journal (AC-4 à
//! AC-8, AC-11).
//!
//! Pour chaque geste, un test **refusé** (gel complet et gel des montants, selon
//! la table de l'AC-1) qui vérifie que **rien n'est écrit** (en-têtes, lignes,
//! `version`, audit), et un test **permis** à la même borne (date du lendemain,
//! autre compte, gel des montants pour un attribut). S'y ajoutent la
//! contre-passation datée après la borne et son lettrage système, les
//! annulations datées de l'origine (refusées), le règlement d'une facture dont
//! la créance est gelée, et la sérialisation d'une pose de gel concurrente.
//!
//! Les bornes se posent en SQL direct : la pose réelle (`accounts::freeze`,
//! Story 88-1a) exige une borne strictement passée, et ces tests datent leurs
//! écritures en 2026 sans dépendre du jour.

#[path = "support/reglement_version.rs"]
mod reglement_version;

use chrono::NaiveDate;
use kesh_core::accounting::freezes::FreezeLevel;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::{
    NewInvoice, NewInvoiceLine, NewJournalEntry, NewJournalEntryLine, SettlementChoice,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::letterings::{self, ManualDissolutionBlocker, Mode, Origin};
use kesh_db::repositories::{
    invoice_settlements_write, invoices, journal_entries, project_reassignment,
    reconciliation_cancel,
};
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company,
};
use reglement_version::settle_at_current_version;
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

/// Pose les deux bornes d'un compte en SQL direct.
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

/// `D debit / C credit` de `montant`, datée `date`.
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
        description: "Écriture du gel".into(),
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

/// L'empreinte de ce qu'un refus ne doit pas écrire : en-têtes, lignes, somme
/// des versions, audit, marques de lettrage, comptes analytiques.
async fn empreinte(pool: &MySqlPool) -> (i64, i64, i64, i64, i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM journal_entries), \
                (SELECT COUNT(*) FROM journal_entry_lines), \
                (SELECT CAST(COALESCE(SUM(version), 0) AS SIGNED) FROM journal_entries), \
                (SELECT COUNT(*) FROM audit_log), \
                (SELECT COUNT(*) FROM journal_entry_lines WHERE lettering_key IS NOT NULL), \
                (SELECT COUNT(*) FROM journal_entry_lines WHERE project_id IS NOT NULL)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Le refus attendu, champ à champ.
#[track_caller]
fn gele<T: std::fmt::Debug>(
    r: Result<T, DbError>,
    account_id: i64,
    number: &str,
    level: FreezeLevel,
    attempted: NaiveDate,
) {
    match r {
        Err(DbError::AccountFrozen {
            account_id: a,
            account_number: n,
            level: l,
            frozen_through,
            attempted: t,
        }) => {
            assert_eq!(a, account_id, "compte");
            assert_eq!(n, number, "numéro");
            assert_eq!(l, level, "niveau");
            assert_eq!(frozen_through, borne(), "borne");
            assert_eq!(t, attempted, "date de l'état gelé");
        }
        other => panic!("ACCOUNT_FROZEN {number} {level:?} attendu, reçu {other:?}"),
    }
}

async fn verrouiller_les_livres(pool: &MySqlPool, s: &SeededCompany, through: NaiveDate) {
    sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
        .bind(through)
        .bind(s.company_id)
        .execute(pool)
        .await
        .unwrap();
}

// ---------------------------------------------------------------------------
// AC-4 — création
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn la_creation_sous_un_gel_complet_est_refusee_sans_rien_ecrire(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    gel_complet(&pool, s.accounts["1000"]).await;
    let avant = empreinte(&pool).await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1000"], "1000", FreezeLevel::Full, borne());
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_creation_sous_un_gel_des_montants_est_refusee_sans_rien_ecrire(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    gel_des_montants(&pool, s.accounts["3000"]).await;
    let avant = empreinte(&pool).await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, d(2026, 2, 1), "1000", "3000", dec!(50)),
    )
    .await;
    gele(
        r,
        s.accounts["3000"],
        "3000",
        FreezeLevel::Amounts,
        d(2026, 2, 1),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
}

/// Permis à la même borne : le lendemain, ou un autre compte.
#[sqlx::test(migrations = "./test-schema")]
async fn la_creation_le_lendemain_ou_sur_un_autre_compte_passe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    gel_complet(&pool, s.accounts["1000"]).await;
    creer(
        &pool,
        &s,
        ecriture(&s, lendemain(), "1000", "3000", dec!(50)),
    )
    .await;
    creer(&pool, &s, ecriture(&s, borne(), "1100", "3000", dec!(50))).await;
}

/// AC-4 — un compte archivé de la société, gelé, rend `ACCOUNT_FROZEN` avant
/// `INACTIVE_OR_INVALID_ACCOUNTS` : conséquence assumée du rang.
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_archive_gele_rend_le_gel_avant_l_archivage(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    gel_complet(&pool, s.accounts["1000"]).await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(s.accounts["1000"])
        .execute(&pool)
        .await
        .unwrap();
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1000"], "1000", FreezeLevel::Full, borne());
}

/// AC-3 — un compte d'une autre société n'a pas de borne : son refus reste
/// celui de l'étape 2, sans livrer son numéro (KF-002).
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_d_une_autre_societe_ne_livre_pas_son_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let autre = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let compte = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable, \
         frozen_full_through) VALUES (?, '9999', 'Étranger', 'Asset', TRUE, ?)",
    )
    .bind(autre)
    .bind(borne())
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut new = ecriture(&s, borne(), "1000", "3000", dec!(50));
    new.lines[0].account_id = compte;
    let r = journal_entries::create(&pool, s.fiscal_year_id, admin(&s), new).await;
    assert!(
        matches!(r, Err(DbError::InactiveOrInvalidAccounts)),
        "reçu {r:?}"
    );
}

/// AC-5 bis — l'ordre complet à la création : gel complet, puis verrou de
/// période, puis gel des montants.
#[sqlx::test(migrations = "./test-schema")]
async fn creation_rang_gel_complet_verrou_gel_des_montants(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    verrouiller_les_livres(&pool, &s, borne()).await;
    gel_des_montants(&pool, s.accounts["3000"]).await;
    // Verrou et gel des montants : le verrou parle.
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    assert!(matches!(r, Err(DbError::PeriodLocked { .. })), "reçu {r:?}");
    // Les trois : le gel complet parle.
    gel_complet(&pool, s.accounts["1000"]).await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1000"], "1000", FreezeLevel::Full, borne());
    // Le gel des montants seul, sans verrou, parle après lui.
    verrouiller_les_livres(&pool, &s, d(2026, 1, 31)).await;
    geler(&pool, s.accounts["1000"], None, None).await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["3000"], "3000", FreezeLevel::Amounts, borne());
}

/// AC-5 bis — à la création, le gel complet parle après la date hors de
/// l'exercice (dernier refus de date de l'étape 1-a).
#[sqlx::test(migrations = "./test-schema")]
async fn creation_la_date_hors_exercice_parle_avant_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    geler(&pool, s.accounts["1000"], Some(d(2035, 1, 1)), None).await;
    let r = journal_entries::create(
        &pool,
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, d(2031, 1, 1), "1000", "3000", dec!(50)),
    )
    .await;
    assert!(
        matches!(r, Err(DbError::DateOutsideFiscalYear)),
        "reçu {r:?}"
    );
}

// ---------------------------------------------------------------------------
// AC-5 — modification
// ---------------------------------------------------------------------------

/// Gel complet : tout `PUT` est refusé, l'identique compris (C-1b-2).
#[sqlx::test(migrations = "./test-schema")]
async fn sous_gel_complet_tout_put_est_refuse_l_identique_compris(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let new = ecriture(&s, borne(), "1000", "3000", dec!(50));
    let id = creer(&pool, &s, new.clone()).await;
    gel_complet(&pool, s.accounts["1000"]).await;
    let avant = empreinte(&pool).await;
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), new.clone()).await;
    gele(r, s.accounts["1000"], "1000", FreezeLevel::Full, borne());
    let mut libelle = new;
    libelle.description = "Autre libellé".into();
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), libelle).await;
    gele(r, s.accounts["1000"], "1000", FreezeLevel::Full, borne());
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
}

/// Gel des montants : un `PUT` qui ne change que le journal, le libellé ou les
/// projets passe ; l'identique reste un no-op.
#[sqlx::test(migrations = "./test-schema")]
async fn sous_gel_des_montants_les_attributs_restent_modifiables(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let new = ecriture(&s, borne(), "1000", "3000", dec!(50));
    let id = creer(&pool, &s, new.clone()).await;
    gel_des_montants(&pool, s.accounts["1000"]).await;

    // L'identique : no-op, rien n'est écrit.
    let avant = empreinte(&pool).await;
    journal_entries::update(&pool, s.company_id, id, 1, admin(&s), new.clone())
        .await
        .expect("no-op");
    assert_eq!(empreinte(&pool).await, avant);

    // Le journal et le libellé.
    let mut attributs = new.clone();
    attributs.journal = Journal::Caisse;
    attributs.description = "Libellé corrigé".into();
    let apres = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), attributs)
        .await
        .expect("attributs permis sous gel des montants");
    assert_eq!(apres.entry.version, 2);

    // Un compte analytique.
    let projet = sqlx::query(
        "INSERT INTO projects (company_id, code, name) VALUES (?, 'P1', 'Compte analytique')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut projets = new.clone();
    projets.journal = Journal::Caisse;
    projets.description = "Libellé corrigé".into();
    projets.lines[1].project_id = Some(projet);
    journal_entries::update(&pool, s.company_id, id, 2, admin(&s), projets)
        .await
        .expect("compte analytique permis sous gel des montants");
}

/// Gel des montants : changer un montant, un compte ou la date est refusé.
#[sqlx::test(migrations = "./test-schema")]
async fn sous_gel_des_montants_montant_compte_et_date_sont_refuses(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let new = ecriture(&s, d(2026, 3, 15), "1000", "3000", dec!(50));
    let id = creer(&pool, &s, new.clone()).await;
    gel_des_montants(&pool, s.accounts["1000"]).await;
    let avant = empreinte(&pool).await;

    let montant = ecriture(&s, d(2026, 3, 15), "1000", "3000", dec!(60));
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), montant).await;
    gele(
        r,
        s.accounts["1000"],
        "1000",
        FreezeLevel::Amounts,
        d(2026, 3, 15),
    );

    let compte = ecriture(&s, d(2026, 3, 15), "1000", "4000", dec!(50));
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), compte).await;
    gele(
        r,
        s.accounts["1000"],
        "1000",
        FreezeLevel::Amounts,
        d(2026, 3, 15),
    );

    // Déplacer l'écriture APRÈS la borne : l'état « avant » refuse encore.
    let date = ecriture(&s, lendemain(), "1000", "3000", dec!(50));
    let r = journal_entries::update(&pool, s.company_id, id, 1, admin(&s), date).await;
    gele(
        r,
        s.accounts["1000"],
        "1000",
        FreezeLevel::Amounts,
        d(2026, 3, 15),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
}

/// Déplacer une écriture DANS la période gelée, ou y ajouter une ligne sur un
/// compte gelé : refusé, `attempted` = la nouvelle date.
#[sqlx::test(migrations = "./test-schema")]
async fn deplacer_dans_la_periode_gelee_ou_ajouter_un_compte_gele_est_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(
        &pool,
        &s,
        ecriture(&s, lendemain(), "1100", "3000", dec!(50)),
    )
    .await;
    gel_complet(&pool, s.accounts["1100"]).await;
    let r = journal_entries::update(
        &pool,
        s.company_id,
        id,
        1,
        admin(&s),
        ecriture(&s, d(2026, 3, 20), "1100", "3000", dec!(50)),
    )
    .await;
    gele(
        r,
        s.accounts["1100"],
        "1100",
        FreezeLevel::Full,
        d(2026, 3, 20),
    );

    let id2 = creer(&pool, &s, ecriture(&s, borne(), "1000", "3000", dec!(50))).await;
    let r = journal_entries::update(
        &pool,
        s.company_id,
        id2,
        1,
        admin(&s),
        ecriture(&s, borne(), "1100", "3000", dec!(50)),
    )
    .await;
    gele(r, s.accounts["1100"], "1100", FreezeLevel::Full, borne());

    // Permis : la même modification hors de la période gelée.
    journal_entries::update(
        &pool,
        s.company_id,
        id,
        1,
        admin(&s),
        ecriture(&s, d(2026, 4, 20), "1100", "3000", dec!(50)),
    )
    .await
    .expect("hors de la période gelée");
}

/// AC-5 bis — au `PUT`, chaque niveau se juge sur l'état « avant » puis
/// « après » : une ancienne date sous le verrou de période et un état « après »
/// sous gel complet rendent `ACCOUNT_FROZEN` niveau `full`, `attempted` = la
/// nouvelle date.
#[sqlx::test(migrations = "./test-schema")]
async fn put_rang_le_gel_complet_de_l_apres_parle_avant_le_verrou_de_l_avant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 1, 10), "1000", "3000", dec!(50)),
    )
    .await;
    verrouiller_les_livres(&pool, &s, d(2026, 1, 31)).await;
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
    gele(
        r,
        s.accounts["1100"],
        "1100",
        FreezeLevel::Full,
        d(2026, 3, 10),
    );

    // Verrou et gel des montants seulement : le verrou parle.
    geler(&pool, s.accounts["1100"], None, Some(borne())).await;
    let r = journal_entries::update(
        &pool,
        s.company_id,
        id,
        1,
        admin(&s),
        ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(50)),
    )
    .await;
    assert!(matches!(r, Err(DbError::PeriodLocked { .. })), "reçu {r:?}");
}

/// AC-5 — la marque de lettrage reste le dernier refus : sous gel des montants,
/// un `PUT` de montant sur une écriture lettrée rend le gel.
#[sqlx::test(migrations = "./test-schema")]
async fn put_le_gel_parle_avant_la_marque_de_lettrage(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (a, _b, lignes) = deux_ecritures_lettrables(&pool, &s).await;
    letterings_manuel(&pool, &s, &lignes)
        .await
        .expect("lettrage");
    gel_des_montants(&pool, s.accounts["3000"]).await;
    let r = journal_entries::update(
        &pool,
        s.company_id,
        a,
        1,
        admin(&s),
        ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(75)),
    )
    .await;
    gele(
        r,
        s.accounts["3000"],
        "3000",
        FreezeLevel::Amounts,
        d(2026, 3, 10),
    );
    // Un `PUT` d'attribut seul passe le gel des montants et tombe sur la marque.
    let mut libelle = ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(70));
    libelle.description = "Autre libellé".into();
    let r = journal_entries::update(&pool, s.company_id, a, 1, admin(&s), libelle).await;
    assert!(
        matches!(r, Err(DbError::EntryNotModifiable(_))),
        "la marque de lettrage reste le dernier refus, reçu {r:?}"
    );
}

// ---------------------------------------------------------------------------
// AC-6 — suppression
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn la_suppression_d_une_ecriture_gelee_est_refusee_aux_deux_niveaux(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, ecriture(&s, borne(), "1000", "3000", dec!(50))).await;
    for (full, amounts, niveau) in [
        (Some(borne()), None, FreezeLevel::Full),
        (None, Some(borne()), FreezeLevel::Amounts),
    ] {
        geler(&pool, s.accounts["3000"], full, amounts).await;
        let avant = empreinte(&pool).await;
        let r = journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s)).await;
        gele(r, s.accounts["3000"], "3000", niveau, borne());
        assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
    }
    // Permis : le gel levé (ou une date du lendemain).
    geler(&pool, s.accounts["3000"], None, None).await;
    journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s))
        .await
        .expect("suppression permise sans gel");
    let id = creer(
        &pool,
        &s,
        ecriture(&s, lendemain(), "1000", "3000", dec!(50)),
    )
    .await;
    gel_complet(&pool, s.accounts["3000"]).await;
    journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s))
        .await
        .expect("suppression permise le lendemain de la borne");
}

/// AC-5 bis — à la suppression : gel complet, puis verrou de période, puis gel
/// des montants.
#[sqlx::test(migrations = "./test-schema")]
async fn suppression_rang_gel_complet_verrou_gel_des_montants(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(&pool, &s, ecriture(&s, borne(), "1000", "3000", dec!(50))).await;
    verrouiller_les_livres(&pool, &s, borne()).await;
    gel_des_montants(&pool, s.accounts["3000"]).await;
    let r = journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s)).await;
    assert!(matches!(r, Err(DbError::PeriodLocked { .. })), "reçu {r:?}");
    gel_complet(&pool, s.accounts["1000"]).await;
    let r = journal_entries::delete_by_id(&pool, s.company_id, id, admin(&s)).await;
    gele(r, s.accounts["1000"], "1000", FreezeLevel::Full, borne());
}

/// AC-6 — la dévalidation d'une facture (`enforce_ownership = false`) hérite
/// de la garde : son écriture de vente gelée ne se supprime pas.
#[sqlx::test(migrations = "./test-schema")]
async fn la_devalidation_d_une_facture_gelee_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let inv = facture_validee(&pool, &s, dec!(100), d(2026, 3, 1)).await;
    gel_complet(&pool, s.accounts["3000"]).await;
    let avant = empreinte(&pool).await;
    let version: i32 = sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(&pool)
        .await
        .unwrap();
    let r = invoices::unvalidate(
        &pool,
        s.company_id,
        inv,
        Acteur::utilisateur(s.admin_user_id),
        version,
    )
    .await;
    gele(
        r,
        s.accounts["3000"],
        "3000",
        FreezeLevel::Full,
        d(2026, 3, 1),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
}

// ---------------------------------------------------------------------------
// AC-4, AC-7 — contre-passation, annulations datées de l'origine, règlement
// ---------------------------------------------------------------------------

/// La contre-passation datée du jour (`/reverse`), après la borne, d'une
/// écriture gelée complètement : permise, **et son lettrage système** aussi.
#[sqlx::test(migrations = "./test-schema")]
async fn la_contre_passation_datee_apres_la_borne_passe_avec_son_lettrage(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 3, 10), "1100", "3000", dec!(50)),
    )
    .await;
    gel_complet(&pool, s.accounts["1100"]).await;
    let cp = journal_entries::reverse(&pool, s.company_id, id, admin(&s), d(2026, 4, 10))
        .await
        .expect("contre-passation après la borne");
    let lettrees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id IN (?, ?) \
         AND lettering_origin = 'reversal'",
    )
    .bind(id)
    .bind(cp.entry.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(lettrees >= 2, "le lettrage système de la paire est posé");

    // Datée au plus la borne, elle est refusée comme toute création.
    let id2 = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 3, 10), "1000", "4000", dec!(5)),
    )
    .await;
    gel_complet(&pool, s.accounts["4000"]).await;
    let r = journal_entries::reverse(&pool, s.company_id, id2, admin(&s), d(2026, 3, 20)).await;
    gele(
        r,
        s.accounts["4000"],
        "4000",
        FreezeLevel::Full,
        d(2026, 3, 20),
    );
}

/// Par contraste : l'annulation d'un règlement client, datée de l'écriture
/// d'origine, est refusée quand l'origine est gelée — rien n'est écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn l_annulation_d_un_reglement_gele_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let inv = facture_validee(&pool, &s, dec!(100), d(2026, 3, 1)).await;
    let out = settle_at_current_version(
        &pool,
        s.admin_user_id,
        s.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: s.accounts["1000"],
        },
        dec!(100),
        d(2026, 3, 5),
    )
    .await
    .expect("règlement");
    let sid: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE journal_entry_id = ?")
            .bind(out.journal_entry_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    gel_complet(&pool, s.accounts["1000"]).await;
    let avant = empreinte(&pool).await;
    let r = invoice_settlements_write::cancel_settlement(&pool, admin(&s), s.company_id, inv, sid)
        .await;
    gele(
        r,
        s.accounts["1000"],
        "1000",
        FreezeLevel::Full,
        d(2026, 3, 5),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
}

/// Le règlement, daté après la borne, d'une facture dont la ligne de créance
/// est gelée complètement : permis, son lettrage système compris.
#[sqlx::test(migrations = "./test-schema")]
async fn le_reglement_d_une_facture_a_creance_gelee_passe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let inv = facture_validee(&pool, &s, dec!(100), d(2026, 3, 1)).await;
    geler(&pool, s.accounts["1100"], Some(d(2026, 3, 2)), None).await;
    let out = settle_at_current_version(
        &pool,
        s.admin_user_id,
        s.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: s.accounts["1000"],
        },
        dec!(100),
        d(2026, 3, 5),
    )
    .await
    .expect("règlement permis");
    let lettrees: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE lettering_origin = 'document' \
         AND entry_id = ?",
    )
    .bind(out.journal_entry_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(lettrees >= 1, "le lettrage de la pièce est posé");
}

/// Par contraste : le dé-rapprochement d'une écriture propre, daté de l'origine
/// gelée, est refusé — le lien reste, rien n'est contre-passé.
#[sqlx::test(migrations = "./test-schema")]
async fn le_de_rapprochement_d_une_ecriture_gelee_est_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let entry = creer(
        &pool,
        &s,
        ecriture(&s, d(2026, 3, 10), "1000", "3000", dec!(80)),
    )
    .await;
    let tx_id = rapprocher(&pool, &s, entry, d(2026, 3, 10)).await;
    gel_complet(&pool, s.accounts["1000"]).await;
    let avant = empreinte(&pool).await;
    let r = reconciliation_cancel::cancel(&pool, s.company_id, tx_id, admin(&s)).await;
    gele(
        r,
        s.accounts["1000"],
        "1000",
        FreezeLevel::Full,
        d(2026, 3, 10),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");
    let lien: Option<i64> =
        sqlx::query_scalar("SELECT matched_entry_id FROM bank_transactions WHERE id = ?")
            .bind(tx_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lien, Some(entry));
}

// ---------------------------------------------------------------------------
// AC-7 — lettrage manuel
// ---------------------------------------------------------------------------

/// Deux écritures dont les lignes 1100 se soldent : `A = D 1100 / C 3000` et
/// `B = D 1000 / C 1100`, de 70. Rend `(A, B, [ligne 1100 de A, ligne 1100 de B])`.
async fn deux_ecritures_lettrables(pool: &MySqlPool, s: &SeededCompany) -> (i64, i64, Vec<i64>) {
    let a = creer(
        pool,
        s,
        ecriture(s, d(2026, 3, 10), "1100", "3000", dec!(70)),
    )
    .await;
    let b = creer(
        pool,
        s,
        ecriture(s, d(2026, 3, 12), "1000", "1100", dec!(70)),
    )
    .await;
    let lignes: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM journal_entry_lines WHERE entry_id IN (?, ?) AND account_id = ? \
         ORDER BY id",
    )
    .bind(a)
    .bind(b)
    .bind(s.accounts["1100"])
    .fetch_all(pool)
    .await
    .unwrap();
    (a, b, lignes)
}

async fn letterings_manuel(
    pool: &MySqlPool,
    s: &SeededCompany,
    lignes: &[i64],
) -> Result<letterings::LetteringGroup, DbError> {
    let mut tx = pool.begin().await.unwrap();
    let r = letterings::create_group_in_tx(
        &mut tx,
        s.company_id,
        lignes,
        Origin::Manual,
        Mode::Manual,
        admin(s),
    )
    .await;
    if r.is_ok() {
        tx.commit().await.unwrap();
    }
    r
}

async fn delettrer_manuel(
    pool: &MySqlPool,
    s: &SeededCompany,
    key: i64,
) -> Result<letterings::LetteringGroup, DbError> {
    let mut tx = pool.begin().await.unwrap();
    let r =
        letterings::dissolve_group_in_tx(&mut tx, s.company_id, key, Mode::Manual, admin(s)).await;
    if r.is_ok() {
        tx.commit().await.unwrap();
    }
    r
}

/// Le gel complet d'un AUTRE compte d'une écriture du groupe (3000, sur `A`)
/// refuse le lettrage manuel ; le gel des montants ne l'empêche pas.
#[sqlx::test(migrations = "./test-schema")]
async fn le_lettrage_manuel_d_une_ecriture_gelee_completement_est_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (_a, _b, lignes) = deux_ecritures_lettrables(&pool, &s).await;
    gel_complet(&pool, s.accounts["3000"]).await;
    let avant = empreinte(&pool).await;
    let r = letterings_manuel(&pool, &s, &lignes).await;
    gele(
        r,
        s.accounts["3000"],
        "3000",
        FreezeLevel::Full,
        d(2026, 3, 10),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");

    gel_des_montants(&pool, s.accounts["3000"]).await;
    letterings_manuel(&pool, &s, &lignes)
        .await
        .expect("le gel des montants n'empêche pas le lettrage");
}

/// Rang 4 ter : la règle des périodes (4 bis) parle avant le gel.
#[sqlx::test(migrations = "./test-schema")]
async fn lettrage_rang_les_periodes_closes_parlent_avant_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (_a, _b, lignes) = deux_ecritures_lettrables(&pool, &s).await;
    gel_complet(&pool, s.accounts["3000"]).await;
    verrouiller_les_livres(&pool, &s, borne()).await;
    let r = letterings_manuel(&pool, &s, &lignes).await;
    assert!(
        matches!(r, Err(DbError::LetteringAllLinesInClosedPeriods)),
        "reçu {r:?}"
    );
}

/// La dissolution manuelle d'un groupe dont une écriture est gelée complètement
/// est refusée, et la lecture détaillée l'annonce (`manualDissolutionBlockedBy`).
#[sqlx::test(migrations = "./test-schema")]
async fn la_dissolution_manuelle_d_un_groupe_gele_est_refusee_et_annoncee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (_a, _b, lignes) = deux_ecritures_lettrables(&pool, &s).await;
    let groupe = letterings_manuel(&pool, &s, &lignes)
        .await
        .expect("lettrage");
    gel_complet(&pool, s.accounts["1000"]).await;

    let mut conn = pool.acquire().await.unwrap();
    let detail = letterings::find_group_detail(&mut conn, s.company_id, groupe.key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        detail.manual_dissolution_blocked_by,
        Some(ManualDissolutionBlocker::AccountFrozen)
    );
    assert_eq!(
        ManualDissolutionBlocker::AccountFrozen.code(),
        "ACCOUNT_FROZEN"
    );
    drop(conn);

    let avant = empreinte(&pool).await;
    let r = delettrer_manuel(&pool, &s, groupe.key).await;
    gele(
        r,
        s.accounts["1000"],
        "1000",
        FreezeLevel::Full,
        d(2026, 3, 12),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");

    // Sous gel des montants : la dissolution passe, et la lecture ne l'annonce pas.
    gel_des_montants(&pool, s.accounts["1000"]).await;
    let mut conn = pool.acquire().await.unwrap();
    let detail = letterings::find_group_detail(&mut conn, s.company_id, groupe.key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(detail.manual_dissolution_blocked_by, None);
    drop(conn);
    delettrer_manuel(&pool, &s, groupe.key)
        .await
        .expect("dissolution permise sous gel des montants");
}

/// Dissolution : la règle des périodes (refus 3) parle avant le gel.
#[sqlx::test(migrations = "./test-schema")]
async fn dissolution_rang_les_periodes_closes_parlent_avant_le_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (_a, _b, lignes) = deux_ecritures_lettrables(&pool, &s).await;
    let groupe = letterings_manuel(&pool, &s, &lignes)
        .await
        .expect("lettrage");
    gel_complet(&pool, s.accounts["1000"]).await;
    verrouiller_les_livres(&pool, &s, borne()).await;
    let r = delettrer_manuel(&pool, &s, groupe.key).await;
    assert!(
        matches!(r, Err(DbError::LetteringAllLinesInClosedPeriods)),
        "reçu {r:?}"
    );
}

// ---------------------------------------------------------------------------
// AC-8 — réaffectation analytique
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn la_reaffectation_d_une_facture_gelee_completement_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let inv = facture_validee(&pool, &s, dec!(100), d(2026, 3, 1)).await;
    let projet = sqlx::query(
        "INSERT INTO projects (company_id, code, name) VALUES (?, 'P2', 'Compte analytique')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let version = |pool: MySqlPool| async move {
        sqlx::query_scalar::<_, i32>("SELECT version FROM invoices WHERE id = ?")
            .bind(inv)
            .fetch_one(&pool)
            .await
            .unwrap()
    };
    gel_complet(&pool, s.accounts["3000"]).await;
    let avant = empreinte(&pool).await;
    let r = project_reassignment::reassign_invoice(
        &pool,
        admin(&s),
        true,
        s.company_id,
        inv,
        Some(projet),
        version(pool.clone()).await,
        true,
    )
    .await;
    gele(
        r,
        s.accounts["3000"],
        "3000",
        FreezeLevel::Full,
        d(2026, 3, 1),
    );
    assert_eq!(empreinte(&pool).await, avant, "rien n'est écrit");

    // Rang : le gel complet parle avant l'exposition à une période close.
    verrouiller_les_livres(&pool, &s, borne()).await;
    let r = project_reassignment::reassign_invoice(
        &pool,
        admin(&s),
        true,
        s.company_id,
        inv,
        Some(projet),
        version(pool.clone()).await,
        false,
    )
    .await;
    gele(
        r,
        s.accounts["3000"],
        "3000",
        FreezeLevel::Full,
        d(2026, 3, 1),
    );
    verrouiller_les_livres(&pool, &s, d(2026, 1, 1)).await;

    // Le gel des montants ne l'empêche pas.
    gel_des_montants(&pool, s.accounts["3000"]).await;
    project_reassignment::reassign_invoice(
        &pool,
        admin(&s),
        true,
        s.company_id,
        inv,
        Some(projet),
        version(pool.clone()).await,
        false,
    )
    .await
    .expect("réaffectation permise sous gel des montants");
}

// ---------------------------------------------------------------------------
// AC-3, AC-11 — sérialisation
// ---------------------------------------------------------------------------

/// Une pose de gel concurrente d'une création sur le même compte : la création
/// attend le verrou exclusif de la pose (lecture des bornes `LOCK IN SHARE
/// MODE`), puis lit la borne commitée et refuse.
#[sqlx::test(migrations = "./test-schema")]
async fn une_creation_attend_une_pose_concurrente_puis_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let caisse = s.accounts["1000"];
    let mut pose = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM accounts WHERE id = ? FOR UPDATE")
        .bind(caisse)
        .execute(&mut *pose)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET frozen_full_through = ?, version = version + 1 WHERE id = ?")
        .bind(borne())
        .bind(caisse)
        .execute(&mut *pose)
        .await
        .unwrap();

    let p = pool.clone();
    let (fy, acteur, new) = (
        s.fiscal_year_id,
        admin(&s),
        ecriture(&s, borne(), "1000", "3000", dec!(50)),
    );
    let creation = tokio::spawn(async move { journal_entries::create(&p, fy, acteur, new).await });
    let vue = attendre_une_requete_en_cours(
        &pool,
        &["frozen_full_through", "LOCK IN SHARE MODE"],
        || creation.is_finished(),
    )
    .await;
    if !vue {
        panic!(
            "la création a fini sans attendre la pose : {:?}",
            creation.await
        );
    }
    pose.commit().await.unwrap();
    let r = creation.await.expect("tâche");
    gele(r, caisse, "1000", FreezeLevel::Full, borne());
}

/// L'autre sens (revue de code P1, L3) : une écriture en vol tient le compte en
/// partagé (lecture des bornes `LOCK IN SHARE MODE`) ; la pose d'un gel attend
/// son `COMMIT`, puis passe — l'écriture, datée sous la borne, a été acceptée
/// avant le gel, ce qui est l'ordre des engagements.
#[sqlx::test(migrations = "./test-schema")]
async fn une_pose_attend_une_ecriture_en_vol_puis_passe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let caisse = s.accounts["1000"];
    let mut ecriture_en_vol = pool.begin().await.unwrap();
    sqlx::query("SELECT frozen_full_through FROM accounts WHERE id = ? LOCK IN SHARE MODE")
        .bind(caisse)
        .execute(&mut *ecriture_en_vol)
        .await
        .unwrap();

    let p = pool.clone();
    let (company, acteur) = (s.company_id, admin(&s));
    let pose = tokio::spawn(async move {
        kesh_db::repositories::accounts::freeze(
            &p,
            acteur,
            company,
            caisse,
            Some(borne()),
            None,
            lendemain(),
        )
        .await
    });
    let vue =
        attendre_une_requete_en_cours(&pool, &["FROM accounts WHERE id", "FOR UPDATE"], || {
            pose.is_finished()
        })
        .await;
    if !vue {
        panic!(
            "la pose a fini sans attendre l'écriture en vol : {:?}",
            pose.await
        );
    }
    ecriture_en_vol.commit().await.unwrap();
    let compte = pose.await.expect("tâche").expect("pose après l'écriture");
    assert_eq!(compte.frozen_full_through, Some(borne()));
}

// ---------------------------------------------------------------------------
// Montages partagés
// ---------------------------------------------------------------------------

/// Une facture validée de `amount`, avec son écriture de vente `D 1100 / C
/// 3000` posée par le vrai chemin de création (patron de
/// `invoice_settlement.rs`).
async fn facture_validee(
    pool: &MySqlPool,
    s: &SeededCompany,
    amount: Decimal,
    date: NaiveDate,
) -> i64 {
    let contact_id: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client) \
         VALUES (?, 'Entreprise', 'Client du gel', TRUE) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let inv = invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: s.company_id,
            contact_id,
            date,
            due_date: Some(date),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: amount,
                vat_rate: dec!(0),
                revenue_account_id: Some(s.accounts["3000"]),
                line_type: kesh_db::entities::LineType::Priced,
            }],
        },
    )
    .await
    .unwrap()
    .0;
    let mut vente = ecriture(s, date, "1100", "3000", amount);
    vente.journal = Journal::Ventes;
    let je = creer(pool, s, vente).await;
    sqlx::query("UPDATE invoices SET status = 'validated', journal_entry_id = ? WHERE id = ?")
        .bind(je)
        .bind(inv.id)
        .execute(pool)
        .await
        .unwrap();
    inv.id
}

/// Rapproche `entry` d'une transaction bancaire (état produit par le
/// rapprochement réel, posé en SQL ; patron de `reconciliation_cancel.rs`).
async fn rapprocher(pool: &MySqlPool, s: &SeededCompany, entry: i64, on: NaiveDate) -> i64 {
    let bank_account = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban) \
         VALUES (?, 'Banque test', 'CH9300762011623852957')",
    )
    .bind(s.company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let import_id = sqlx::query(
        "INSERT INTO bank_imports \
         (company_id, bank_account_id, filename, file_hash, source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'test.xml', REPEAT('c', 64), 'camt053', ?, ?, ?)",
    )
    .bind(s.company_id)
    .bind(bank_account)
    .bind(on)
    .bind(on)
    .bind(s.admin_user_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query(
        "INSERT INTO bank_transactions \
         (company_id, import_id, bank_account_id, booking_date, amount, currency, details, \
          status, matched_entry_id) \
         VALUES (?, ?, ?, ?, 80.00, 'CHF', 'test', 'reconciled', ?)",
    )
    .bind(s.company_id)
    .bind(import_id)
    .bind(bank_account)
    .bind(on)
    .bind(entry)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}
