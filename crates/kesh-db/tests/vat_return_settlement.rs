//! Story tva4b-1 — l'écriture de décompte, au dépôt `kesh-db` (tests 11, 12,
//! 14 et 15 de la fiche) : la propriété (`DocumentKind::VatReturn`, ses motifs,
//! l'autorité étroite de l'annulation), les écritures de `vat_returns` et de
//! l'historique, l'unicité, le « déjà passé » et l'ordre des verrous.
//! Fixtures fictives.

use std::collections::{BTreeMap, HashMap};

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_returns::{EnteteFige, VatReturnKind, instantane_du_formulaire};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
use kesh_db::errors::{DbError, ModificationGuard, ReversalBlocker};
use kesh_db::repositories::journal_entries::{
    self, CancellationDating, DocumentKind, ReversalAuthority,
};
use kesh_db::repositories::vat_returns as vr;
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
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

async fn annee_tva(pool: &MySqlPool, c: i64, year: i32) {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, ?, 'effective', 'quarterly', 'agreed')",
    )
    .bind(c)
    .bind(year)
    .execute(pool)
    .await
    .unwrap();
}

/// Un décompte initial du premier trimestre 2026, déposé, sans ligne.
async fn decompte_depose(pool: &MySqlPool, s: &SeededCompany, period: u32) -> VatReturnRecord {
    let (du, au) = match period {
        1 => (d(2026, 1, 1), d(2026, 3, 31)),
        _ => (d(2026, 4, 1), d(2026, 6, 30)),
    };
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2026,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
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
    let i = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete())
        .unwrap()
        .0;
    let instant = d(2026, 7, 1).and_hms_opt(8, 0, 0).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let v = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &i,
        &[],
    )
    .await
    .unwrap();
    vr::lock_for_filing_in_tx(&mut tx, s.company_id, v.id, v.version)
        .await
        .unwrap();
    let v = vr::mark_filed_in_tx(&mut tx, s.company_id, v.id, s.admin_user_id, instant, None)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    v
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

/// Une écriture `D 2000 / C 1000` de `montant`, datée du 31.03.2026 — par
/// `create_in_tx`, comme les flux automatiques (sans la règle anti-doublon de
/// la saisie : deux écritures identiques sont voulues ici).
async fn ecriture(pool: &MySqlPool, s: &SeededCompany, montant: Decimal) -> i64 {
    let mut tx = pool.begin().await.unwrap();
    let e = journal_entries::create_in_tx(
        &mut tx,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: d(2026, 3, 31),
            journal: Journal::OD,
            description: "Décompte fictif".into(),
            project_id: None,
            lines: vec![
                ligne(s.accounts["2000"], montant, Decimal::ZERO),
                ligne(s.accounts["1000"], Decimal::ZERO, montant),
            ],
        },
        false,
    )
    .await
    .unwrap()
    .entry
    .id;
    tx.commit().await.unwrap();
    e
}

async fn monter(pool: &MySqlPool) -> SeededCompany {
    let s = seed_accounting_company(pool).await.unwrap();
    annee_tva(pool, s.company_id, 2026).await;
    s
}

async fn comptabiliser(
    pool: &MySqlPool,
    s: &SeededCompany,
    v: &VatReturnRecord,
    e: i64,
) -> VatReturnRecord {
    let mut tx = pool.begin().await.unwrap();
    let r = vr::mark_settled_in_tx(&mut tx, s.company_id, v.id, e)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    r
}

// ---------------------------------------------------------------------------
// Test 11 — la propriété
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn document_owners_rend_le_decompte(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    let e = ecriture(&pool, &s, dec!(100)).await;
    comptabiliser(&pool, &s, &v, e).await;
    let mut conn = pool.acquire().await.unwrap();
    let owners = journal_entries::document_owners(&mut conn, s.company_id, &[e])
        .await
        .unwrap();
    let o = &owners[&e];
    assert_eq!(
        (o[0].kind, o[0].id, o[0].number.clone()),
        (DocumentKind::VatReturn, v.id, None)
    );
    // Une autre société ne la voit pas.
    let autres = journal_entries::document_owners(&mut conn, s.company_id + 1000, &[e])
        .await
        .unwrap();
    assert!(autres.is_empty());
    // Précédence : une transaction bancaire forgée sur la même écriture passe
    // avant le décompte.
    let compte_banque: i64 = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban) \
         VALUES (?, 'Banque test', 'CH9300762011623852957')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let import: i64 = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'test.xml', REPEAT('c', 64), 'camt053', '2026-03-31', '2026-03-31', ?)",
    )
    .bind(s.company_id)
    .bind(compte_banque)
    .bind(s.admin_user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let transaction: i64 = sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         amount, currency, details, status, matched_entry_id) \
         VALUES (?, ?, ?, '2026-03-31', 100.00, 'CHF', 'test', 'reconciled', ?)",
    )
    .bind(s.company_id)
    .bind(import)
    .bind(compte_banque)
    .bind(e)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let owners = journal_entries::document_owners(&mut conn, s.company_id, &[e])
        .await
        .unwrap();
    let genres: Vec<(DocumentKind, i64)> = owners[&e].iter().map(|o| (o.kind, o.id)).collect();
    assert_eq!(
        genres,
        vec![
            (DocumentKind::BankTransaction, transaction),
            (DocumentKind::VatReturn, v.id)
        ]
    );
    // Les quatre méthodes du type.
    assert_eq!(DocumentKind::VatReturn.as_str(), "vatReturn");
    assert_eq!(
        DocumentKind::VatReturn.reversal_blocker(),
        ReversalBlocker::OwnedByVatReturn
    );
    assert!(!DocumentKind::VatReturn.blocks_manual_lettering());
    assert_eq!(
        ReversalBlocker::OwnedByVatReturn.code(),
        "OWNED_BY_VAT_RETURN"
    );
}

// ---------------------------------------------------------------------------
// Test 12 — les motifs et l'autorité étroite
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn reversal_blockers_et_garde_de_modification(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    let e = ecriture(&pool, &s, dec!(100)).await;
    comptabiliser(&pool, &s, &v, e).await;
    let mut conn = pool.acquire().await.unwrap();
    let motifs = journal_entries::reversal_blockers(&mut conn, s.company_id, e)
        .await
        .unwrap();
    assert_eq!(
        motifs,
        vec![(ReversalBlocker::OwnedByVatReturn, Some(v.id), None)]
    );
    let garde = journal_entries::modification_guard(&mut conn, s.company_id, e)
        .await
        .unwrap();
    assert_eq!(
        garde,
        Some(ModificationGuard::Owned {
            blocker: ReversalBlocker::OwnedByVatReturn,
            document_id: Some(v.id),
            document_label: None,
        })
    );
    drop(conn);
    // La contre-passation directe : refusée.
    let r = journal_entries::reverse(
        &pool,
        s.company_id,
        e,
        Acteur::utilisateur(s.admin_user_id),
        d(2026, 7, 1),
    )
    .await;
    assert!(
        matches!(
            r,
            Err(DbError::EntryNotReversable {
                blocker: ReversalBlocker::OwnedByVatReturn,
                ..
            })
        ),
        "{r:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn reverse_owned_avec_autorite_du_decompte(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    let autre = decompte_depose(&pool, &s, 2).await;
    let e = ecriture(&pool, &s, dec!(100)).await;
    comptabiliser(&pool, &s, &v, e).await;
    // L'autorité d'un autre décompte ne lève rien.
    let mut tx = pool.begin().await.unwrap();
    let r = journal_entries::reverse_owned_in_tx(
        &mut tx,
        s.company_id,
        e,
        Acteur::utilisateur(s.admin_user_id),
        ReversalAuthority::VatReturn {
            vat_return_id: autre.id,
        },
        CancellationDating::OriginDate,
    )
    .await;
    assert!(
        matches!(
            r,
            Err(DbError::EntryNotReversable {
                blocker: ReversalBlocker::OwnedByVatReturn,
                ..
            })
        ),
        "{r:?}"
    );
    drop(tx);
    // Celle du décompte nommé, si : datée de l'origine.
    let mut tx = pool.begin().await.unwrap();
    let inverse = journal_entries::reverse_owned_in_tx(
        &mut tx,
        s.company_id,
        e,
        Acteur::utilisateur(s.admin_user_id),
        ReversalAuthority::VatReturn {
            vat_return_id: v.id,
        },
        CancellationDating::OriginDate,
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(inverse.entry.entry_date, d(2026, 3, 31));
    assert_eq!(inverse.entry.reverses_entry_id, Some(e));
}

// ---------------------------------------------------------------------------
// Test 14 — les écritures de `vat_returns` et de l'historique
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn mark_settled_une_fois_et_version_incrementee(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    let e = ecriture(&pool, &s, dec!(100)).await;
    let r = comptabiliser(&pool, &s, &v, e).await;
    assert_eq!(r.settlement_entry_id, Some(e));
    assert_eq!(r.version, v.version + 1);
    let e2 = ecriture(&pool, &s, dec!(50)).await;
    let mut tx = pool.begin().await.unwrap();
    let second = vr::mark_settled_in_tx(&mut tx, s.company_id, v.id, e2).await;
    assert!(
        matches!(second, Err(DbError::OptimisticLockConflict)),
        "{second:?}"
    );
    drop(tx);
    // Un décompte qui n'est plus déposé ne se comptabilise pas.
    let autre = decompte_depose(&pool, &s, 2).await;
    sqlx::query(
        "UPDATE vat_returns SET status = 'reopened', reopened_at = '2026-07-02 08:00:00', \
         reopened_by = ?, reopen_reason = 'Erreur' WHERE id = ?",
    )
    .bind(s.admin_user_id)
    .bind(autre.id)
    .execute(&pool)
    .await
    .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let r = vr::mark_settled_in_tx(&mut tx, s.company_id, autre.id, e2).await;
    assert!(matches!(r, Err(DbError::OptimisticLockConflict)), "{r:?}");
}

#[sqlx::test(migrations = "./test-schema")]
async fn clear_settlement_refuse_si_paye(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    let e = ecriture(&pool, &s, dec!(100)).await;
    let r = comptabiliser(&pool, &s, &v, e).await;
    let paiement = ecriture(&pool, &s, dec!(100)).await;
    sqlx::query("UPDATE vat_returns SET payment_entry_id = ? WHERE id = ?")
        .bind(paiement)
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let refus = vr::clear_settlement_in_tx(&mut tx, s.company_id, v.id, e).await;
    assert!(
        matches!(refus, Err(DbError::OptimisticLockConflict)),
        "{refus:?}"
    );
    drop(tx);
    sqlx::query("UPDATE vat_returns SET payment_entry_id = NULL WHERE id = ?")
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let ok = vr::clear_settlement_in_tx(&mut tx, s.company_id, v.id, e)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(ok.settlement_entry_id, None);
    assert_eq!(ok.version, r.version + 1);
}

#[sqlx::test(migrations = "./test-schema")]
async fn settlement_entry_unique(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v1 = decompte_depose(&pool, &s, 1).await;
    let v2 = decompte_depose(&pool, &s, 2).await;
    let e = ecriture(&pool, &s, dec!(100)).await;
    comptabiliser(&pool, &s, &v1, e).await;
    let r = sqlx::query("UPDATE vat_returns SET settlement_entry_id = ? WHERE id = ?")
        .bind(e)
        .bind(v2.id)
        .execute(&pool)
        .await
        .map_err(kesh_db::errors::map_db_error);
    // Revue de code P1 (L2) : l'erreur d'unicité de CETTE contrainte (1062),
    // non n'importe quel refus — une clé étrangère ou un `CHECK` la
    // rendraient verte à tort.
    match r {
        Err(DbError::UniqueConstraintViolation(m)) => assert!(
            m.contains("uq_vat_returns_settlement_entry"),
            "une écriture, un seul décompte : {m}"
        ),
        autre => panic!("une écriture, un seul décompte : attendu 1062, reçu {autre:?}"),
    }
    // Plusieurs NULL : admis (v2 n'en porte pas, comme tout brouillon).
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vat_returns WHERE settlement_entry_id IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(n >= 1);
}

#[sqlx::test(migrations = "./test-schema")]
async fn historique_des_annulations(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    let instant = d(2026, 8, 1).and_hms_milli_opt(9, 0, 0, 123).unwrap();
    let mut lignes = Vec::new();
    for _ in 0..2 {
        let e = ecriture(&pool, &s, dec!(100)).await;
        let inverse = ecriture(&pool, &s, dec!(100)).await;
        let mut tx = pool.begin().await.unwrap();
        let id = vr::insert_settlement_cancellation_in_tx(
            &mut tx,
            &vr::NewSettlementCancellation {
                company_id: s.company_id,
                vat_return_id: v.id,
                journal_entry_id: e,
                reversal_entry_id: inverse,
                cancelled_at: instant,
                cancelled_by: s.admin_user_id,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        lignes.push((id, e, inverse));
    }
    let lues = vr::list_all_settlement_cancellations_by_company(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(lues.len(), 2);
    assert_eq!(lues[0].cancelled_at, instant);
    // Une écriture ne s'inscrit qu'une fois.
    let (_, e, inverse) = lignes[0];
    let mut tx = pool.begin().await.unwrap();
    let doublon = vr::insert_settlement_cancellation_in_tx(
        &mut tx,
        &vr::NewSettlementCancellation {
            company_id: s.company_id,
            vat_return_id: v.id,
            journal_entry_id: e,
            reversal_entry_id: inverse + 999_999,
            cancelled_at: instant,
            cancelled_by: s.admin_user_id,
        },
    )
    .await;
    assert!(doublon.is_err());
    drop(tx);
    // Une écriture désignée ne se supprime pas.
    let r = sqlx::query("DELETE FROM journal_entries WHERE id = ?")
        .bind(e)
        .execute(&pool)
        .await;
    assert!(r.is_err(), "clé étrangère RESTRICT");
    // Une autre société ne la voit pas.
    assert!(
        vr::list_all_settlement_cancellations_by_company(&pool, s.company_id + 1000)
            .await
            .unwrap()
            .is_empty()
    );
}

// ---------------------------------------------------------------------------
// Test 15 — le « déjà passé » et l'ordre des verrous
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn settled_postings_somme_les_autres_versions(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v1 = decompte_depose(&pool, &s, 1).await;
    let v2 = decompte_depose(&pool, &s, 2).await;
    let e1 = ecriture(&pool, &s, dec!(100)).await;
    let v1 = comptabiliser(&pool, &s, &v1, e1).await;
    let mut conn = pool.acquire().await.unwrap();
    let (sommes, passees) =
        vr::settled_postings_on(&mut conn, s.company_id, &[v1.clone(), v2.clone()])
            .await
            .unwrap();
    assert_eq!(
        sommes,
        BTreeMap::from([
            (s.accounts["2000"], dec!(100)),
            (s.accounts["1000"], dec!(-100))
        ])
    );
    assert_eq!(passees.len(), 1);
    assert_eq!((passees[0].entry_id, passees[0].return_id), (e1, v1.id));
    // Une version annulée (`settlement_entry_id` remis à NULL) n'est pas déduite.
    let mut tx = pool.begin().await.unwrap();
    let v1 = vr::clear_settlement_in_tx(&mut tx, s.company_id, v1.id, e1)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let (sommes, passees) = vr::settled_postings_on(&mut conn, s.company_id, &[v1])
        .await
        .unwrap();
    assert!(sommes.is_empty() && passees.is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn lock_for_settlement_ordre_des_verrous(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte_depose(&pool, &s, 1).await;
    // Le geste tient les verrous (rang 3 : l'exercice de la date).
    let mut tx = pool.begin().await.unwrap();
    let (lu, versions) =
        vr::lock_for_settlement_in_tx(&mut tx, s.company_id, v.id, Some(d(2026, 3, 31)))
            .await
            .unwrap();
    assert_eq!(lu.id, v.id);
    assert!(versions.iter().any(|x| x.id == v.id));
    // Un dépôt concurrent de la même période attend la sentinelle.
    let pool2 = pool.clone();
    let cid = s.company_id;
    let id = v.id;
    let attente = tokio::spawn(async move {
        let mut tx2 = pool2.begin().await.unwrap();
        vr::lock_for_update_in_tx(&mut tx2, cid, id).await.unwrap();
    });
    assert!(
        attendre_une_requete_en_cours(&pool, &["FOR UPDATE"], || attente.is_finished()).await,
        "le second geste attend"
    );
    assert!(!attente.is_finished());
    tx.commit().await.unwrap();
    attente.await.unwrap();
    // Sans date : rang 3 sauté, aucun exercice verrouillé.
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_settlement_in_tx(&mut tx, s.company_id, v.id, None)
        .await
        .unwrap();
    let mut tx2 = pool.begin().await.unwrap();
    let exercice: Vec<(i64,)> =
        sqlx::query_as("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE NOWAIT")
            .bind(s.fiscal_year_id)
            .fetch_all(&mut *tx2)
            .await
            .unwrap();
    assert_eq!(exercice.len(), 1, "l'exercice reste libre sans date");
    // Absent ou d'une autre société.
    drop(tx2);
    drop(tx);
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vr::lock_for_settlement_in_tx(&mut tx, s.company_id + 1000, v.id, None).await,
        Err(DbError::NotFound)
    ));
}
