//! Story tva4b-4 — la cible générique d'un paiement de TVA, au dépôt `kesh-db`
//! (T-9, T-10, T-12, T-31, T-32, T-33, T-34 de la fiche) : `find_payable`,
//! `mark_paid_in_tx`, `clear_payment_in_tx`, `find_by_payment_entry`,
//! `lock_for_payment_in_tx`, l'ordre des verrous de l'annulation d'un
//! rapprochement de paiement (contre un geste de décompte et contre une
//! création d'écriture), le plan de la précision, et l'exhaustivité de
//! `VatLiabilityKind::ALL` par lecture des sources. Fixtures fictives.
//!
//! ⚠️ **Montage en partie forgé, et dit tel** : le rapprochement réel vit dans
//! `kesh-api` (`reconciliation_vat_liability_e2e.rs`) ; ici, on ne veut que
//! l'ÉTAT qu'il produit — une écriture propre, une transaction rapprochée qui
//! la pointe, et `payment_entry_id` posé en SQL.

#[path = "lexique/mod.rs"]
mod lexique;

use std::collections::{BTreeSet, HashMap};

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
use kesh_db::errors::DbError;
use kesh_db::repositories::journal_entries::{self, Lecture};
use kesh_db::repositories::vat_liabilities::{
    self as vl, PayableFacts, VAT_PAYABLE_LIMIT, VAT_RETURN_BY_PAYMENT_ENTRY_SQL,
    VatLiabilityRefusal, VatLiabilityTarget, VatReturnRefusal,
};
use kesh_db::repositories::{reconciliation_cancel, vat_returns as vr};
use kesh_db::test_fixtures::{
    SeededCompany, attendre_des_requetes_en_cours, attendre_une_requete_en_cours,
    seed_accounting_company,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

async fn monter(pool: &MySqlPool) -> SeededCompany {
    let s = seed_accounting_company(pool).await.unwrap();
    annee(pool, s.company_id).await;
    s
}

async fn annee(pool: &MySqlPool, company_id: i64) {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, 2026, 'effective', 'quarterly', 'agreed')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Le décompte initial du trimestre `period` de 2026, déposé si `deposer`.
async fn decompte(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    period: u32,
    deposer: bool,
) -> VatReturnRecord {
    let (du, au) = match period {
        1 => (d(2026, 1, 1), d(2026, 3, 31)),
        2 => (d(2026, 4, 1), d(2026, 6, 30)),
        3 => (d(2026, 7, 1), d(2026, 9, 30)),
        _ => (d(2026, 10, 1), d(2026, 12, 31)),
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
        aujourd_hui: d(2027, 6, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    let i = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0;
    let instant = d(2027, 1, 20).and_hms_opt(8, 0, 0).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let mut v = vr::create_draft_in_tx(
        &mut tx,
        company_id,
        user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &i,
        &[],
    )
    .await
    .unwrap();
    if deposer {
        vr::lock_for_filing_in_tx(&mut tx, company_id, v.id, v.version)
            .await
            .unwrap();
        v = vr::mark_filed_in_tx(&mut tx, company_id, v.id, user_id, instant, None)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    v
}

/// Pose en SQL (état forgé) la référence, le montant et le statut.
async fn forger(
    pool: &MySqlPool,
    id: i64,
    rf: Option<&str>,
    montant: Option<Decimal>,
    status: &str,
) {
    // Un statut `reopened` exige ses colonnes de réouverture
    // (`chk_vat_returns_reopened`).
    sqlx::query(
        "UPDATE vat_returns SET rf_reference = ?, amount_due = ?, status = ?, \
         reopened_at = IF(? = 'reopened', '2027-01-21 08:00:00', reopened_at), \
         reopened_by = IF(? = 'reopened', created_by, reopened_by), \
         reopen_reason = IF(? = 'reopened', 'Motif fictif', reopen_reason) WHERE id = ?",
    )
    .bind(rf)
    .bind(montant)
    .bind(status)
    .bind(status)
    .bind(status)
    .bind(status)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

/// Un montant distinct par écriture (la règle anti-doublon refuse deux
/// écritures identiques le même jour).
static ECRITURES: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// Une écriture propre de 81.00 (puis 82.00…) (`D 2000 / C 1000`) au
/// 20.01.2027 — le paiement, par le vrai chemin.
async fn ecriture(pool: &MySqlPool, s: &SeededCompany) -> i64 {
    let montant =
        dec!(81.00) + Decimal::from(ECRITURES.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    let ligne = |account_id: i64, debit: Decimal, credit: Decimal| NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    };
    journal_entries::create(
        pool,
        s.fiscal_year_id,
        Acteur::utilisateur(s.admin_user_id),
        NewJournalEntry {
            company_id: s.company_id,
            entry_date: d(2027, 1, 20),
            journal: Journal::Banque,
            description: "Paiement TVA fictif".into(),
            project_id: None,
            lines: vec![
                ligne(s.accounts["2000"], montant, dec!(0)),
                ligne(s.accounts["1000"], dec!(0), montant),
            ],
        },
    )
    .await
    .expect("écriture")
    .entry
    .id
}

/// Le paiement rapproché d'un décompte (état forgé) : écriture, transaction
/// rapprochée qui la pointe, `payment_entry_id` posé. Rend `(écriture,
/// transaction)`.
async fn paiement_rapproche(pool: &MySqlPool, s: &SeededCompany, vat_return_id: i64) -> (i64, i64) {
    let entry = ecriture(pool, s).await;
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
         VALUES (?, ?, 'test.xml', REPEAT('c', 64), 'camt053', '2027-01-20', '2027-01-20', ?)",
    )
    .bind(s.company_id)
    .bind(bank_account)
    .bind(s.admin_user_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let tx_id = sqlx::query(
        "INSERT INTO bank_transactions \
         (company_id, import_id, bank_account_id, booking_date, amount, currency, details, \
          status, matched_entry_id) \
         VALUES (?, ?, ?, '2027-01-20', -81.00, 'CHF', 'test', 'reconciled', ?)",
    )
    .bind(s.company_id)
    .bind(import_id)
    .bind(bank_account)
    .bind(entry)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE vat_returns SET amount_due = 81.00, payment_entry_id = ? WHERE id = ?")
        .bind(entry)
        .bind(vat_return_id)
        .execute(pool)
        .await
        .unwrap();
    (entry, tx_id)
}

async fn ligne(pool: &MySqlPool, id: i64) -> (Option<i64>, i32) {
    sqlx::query_as("SELECT payment_entry_id, version FROM vat_returns WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn retour(id: i64) -> VatLiabilityTarget {
    VatLiabilityTarget::Return { vat_return_id: id }
}

/// Une seconde société, avec son année de TVA.
async fn autre_societe(pool: &MySqlPool) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    annee(pool, id).await;
    id
}

// ---------------------------------------------------------------------------
// T-9 — find_payable
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t9_find_payable_rend_les_cibles_payables(pool: MySqlPool) {
    let s = monter(&pool).await;
    let c = s.company_id;
    let u = s.admin_user_id;
    // Payables : déposé (référence), rouvert, remplacé, remboursement sans RF.
    let depose = decompte(&pool, c, u, 1, true).await;
    forger(
        &pool,
        depose.id,
        Some("RF18539007547034"),
        Some(dec!(81.00)),
        "filed",
    )
    .await;
    let rouvert = decompte(&pool, c, u, 2, true).await;
    forger(
        &pool,
        rouvert.id,
        Some("RF741"),
        Some(dec!(10.00)),
        "reopened",
    )
    .await;
    let remplace = decompte(&pool, c, u, 3, true).await;
    forger(
        &pool,
        remplace.id,
        Some("RF741"),
        Some(dec!(20.00)),
        "superseded",
    )
    .await;
    let remboursement = decompte(&pool, c, u, 4, true).await;
    forger(&pool, remboursement.id, None, Some(dec!(-300.00)), "filed").await;
    // Jamais : brouillon (autre société pour garder la période libre), sans
    // montant, nul, payé, d'une autre société.
    let b = autre_societe(&pool).await;
    let brouillon = decompte(&pool, b, u, 1, false).await;
    forger(
        &pool,
        brouillon.id,
        Some("RF741"),
        Some(dec!(5.00)),
        "draft",
    )
    .await;
    let sans_montant = decompte(&pool, b, u, 2, true).await;
    forger(&pool, sans_montant.id, Some("RF741"), None, "filed").await;
    let nul = decompte(&pool, b, u, 3, true).await;
    forger(&pool, nul.id, Some("RF741"), Some(dec!(0.00)), "filed").await;
    let paye = decompte(&pool, b, u, 4, true).await;
    forger(&pool, paye.id, Some("RF741"), Some(dec!(9.00)), "filed").await;
    let e = ecriture(&pool, &s).await;
    sqlx::query("UPDATE vat_returns SET payment_entry_id = ? WHERE id = ?")
        .bind(e)
        .bind(paye.id)
        .execute(&pool)
        .await
        .unwrap();

    let mut conn = pool.acquire().await.unwrap();
    let p = vl::find_payable(&mut conn, c).await.unwrap();
    let ids: Vec<i64> = p.iter().map(|x| x.target.id()).collect();
    // Ordre : period_end décroissant, puis id décroissant.
    assert_eq!(
        ids,
        vec![remboursement.id, remplace.id, rouvert.id, depose.id]
    );
    let r = &p[0];
    assert_eq!(
        r.rf_reference, None,
        "un remboursement sans référence est payable"
    );
    assert_eq!(r.amount_due, dec!(-300.00));
    match &r.facts {
        PayableFacts::Return {
            periodicity,
            period,
            year,
            ..
        } => {
            assert_eq!(*periodicity, VatPeriodicity::Quarterly);
            assert_eq!((*year, *period), (2026, 4));
        }
        PayableFacts::Instalment { .. } => panic!("un décompte attendu"),
    }
    // La société B : aucun de ses décomptes n'est payable.
    assert!(vl::find_payable(&mut conn, b).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "./test-schema")]
async fn t9_find_payable_est_bornee(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    forger(&pool, v.id, None, Some(dec!(1.00)), "filed").await;
    // `VAT_PAYABLE_LIMIT` lignes de plus, forgées par copie de la ligne déposée,
    // en rectificatifs remplacés (la contrainte d'unicité ne vise que la version
    // courante ; un `initial` n'a que la révision 1).
    for k in 0..VAT_PAYABLE_LIMIT {
        sqlx::query(
            "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
             revision, status, method, periodicity, consideration, figures, rounding_5ct, \
             amount_due, filed_at, filed_by, version, created_at, created_by) \
             SELECT company_id, year, period, period_start, period_end, 'correction', \
             revision + ? + 1, 'superseded', method, periodicity, consideration, figures, \
             rounding_5ct, amount_due, filed_at, filed_by, 1, created_at, created_by \
             FROM vat_returns WHERE id = ?",
        )
        .bind(k)
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();
    }
    let mut conn = pool.acquire().await.unwrap();
    let p = vl::find_payable(&mut conn, s.company_id).await.unwrap();
    assert_eq!(p.len() as i64, VAT_PAYABLE_LIMIT);
    assert!(
        !p.iter().any(|x| x.target.id() == v.id),
        "à `period_end` égal, l'identifiant le plus petit sort de la borne"
    );
}

// ---------------------------------------------------------------------------
// T-10 — mark_paid_in_tx, clear_payment_in_tx, find_by_payment_entry
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t10_poser_retirer_et_lire_le_paiement(pool: MySqlPool) {
    let s = monter(&pool).await;
    let c = s.company_id;
    let v = decompte(&pool, c, s.admin_user_id, 1, true).await;
    forger(&pool, v.id, None, Some(dec!(81.00)), "filed").await;
    let (_, version0) = ligne(&pool, v.id).await;
    let e = ecriture(&pool, &s).await;
    let autre = ecriture(&pool, &s).await;

    // Poser.
    let mut tx = pool.begin().await.unwrap();
    vl::mark_paid_in_tx(&mut tx, c, retour(v.id), e)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(ligne(&pool, v.id).await, (Some(e), version0 + 1));
    // Un second appel : erreur, rien d'écrit.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vl::mark_paid_in_tx(&mut tx, c, retour(v.id), autre).await,
        Err(DbError::Invariant(_))
    ));
    drop(tx);
    assert_eq!(ligne(&pool, v.id).await, (Some(e), version0 + 1));
    // Une autre société : erreur, rien d'écrit.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vl::clear_payment_in_tx(&mut tx, c + 1000, retour(v.id), e).await,
        Err(DbError::Invariant(_))
    ));
    drop(tx);

    // Lire : les deux formes, scopées.
    let mut conn = pool.acquire().await.unwrap();
    for lecture in [Lecture::Conseil, Lecture::Verrouillante] {
        assert_eq!(
            vl::find_by_payment_entry(&mut conn, c, e, lecture)
                .await
                .unwrap(),
            Some(retour(v.id))
        );
        assert_eq!(
            vl::find_by_payment_entry(&mut conn, c + 1000, e, lecture)
                .await
                .unwrap(),
            None
        );
        assert_eq!(
            vl::find_by_payment_entry(&mut conn, c, autre, lecture)
                .await
                .unwrap(),
            None
        );
    }
    drop(conn);

    // Retirer avec une autre écriture : erreur, rien d'écrit.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vl::clear_payment_in_tx(&mut tx, c, retour(v.id), autre).await,
        Err(DbError::Invariant(_))
    ));
    drop(tx);
    assert_eq!(ligne(&pool, v.id).await, (Some(e), version0 + 1));
    // Retirer.
    let mut tx = pool.begin().await.unwrap();
    vl::clear_payment_in_tx(&mut tx, c, retour(v.id), e)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(ligne(&pool, v.id).await, (None, version0 + 2));

    // Un brouillon forgé : jamais payé.
    let b = autre_societe(&pool).await;
    let brouillon = decompte(&pool, b, s.admin_user_id, 1, false).await;
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vl::mark_paid_in_tx(&mut tx, b, retour(brouillon.id), e).await,
        Err(DbError::Invariant(_))
    ));
    drop(tx);
    assert_eq!(ligne(&pool, brouillon.id).await.0, None);
}

#[sqlx::test(migrations = "./test-schema")]
async fn t10_lock_payable_juge_l_eligibilite(pool: MySqlPool) {
    let s = monter(&pool).await;
    let c = s.company_id;
    let u = s.admin_user_id;
    let date = d(2027, 1, 20);
    let juger = |id: i64| {
        let pool = pool.clone();
        async move {
            let mut tx = pool.begin().await.unwrap();
            vl::lock_payable_in_tx(&mut tx, c, retour(id), date)
                .await
                .unwrap()
        }
    };
    // Story 87-5a (C-5a-22) : le refus porte sa sorte et sa cible.
    let refus = |vat_return_id: i64, refusal: VatReturnRefusal| VatLiabilityRefusal::Return {
        vat_return_id,
        refusal,
    };
    assert_eq!(
        juger(999_999).await.unwrap_err(),
        refus(999_999, VatReturnRefusal::NotFound)
    );
    let brouillon = decompte(&pool, c, u, 1, false).await;
    assert_eq!(
        juger(brouillon.id).await.unwrap_err(),
        refus(brouillon.id, VatReturnRefusal::NotFiled)
    );
    let sans = decompte(&pool, c, u, 2, true).await;
    assert_eq!(
        juger(sans.id).await.unwrap_err(),
        refus(sans.id, VatReturnRefusal::AmountNotConfirmed)
    );
    forger(&pool, sans.id, None, Some(dec!(0)), "filed").await;
    assert_eq!(
        juger(sans.id).await.unwrap_err(),
        refus(sans.id, VatReturnRefusal::NothingDue)
    );
    let paye = decompte(&pool, c, u, 3, true).await;
    let (e, _) = paiement_rapproche(&pool, &s, paye.id).await;
    assert_eq!(
        juger(paye.id).await.unwrap_err(),
        refus(
            paye.id,
            VatReturnRefusal::Paid {
                payment_entry_id: e
            }
        )
    );
    let ok = decompte(&pool, c, u, 4, true).await;
    forger(&pool, ok.id, None, Some(dec!(-5.00)), "filed").await;
    let p = juger(ok.id).await.unwrap();
    assert_eq!(p.target, retour(ok.id));
    assert_eq!(p.amount_due, dec!(-5.00));
}

// ---------------------------------------------------------------------------
// T-12 — lock_for_payment_in_tx prend l'exercice de la date
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t12_le_verrou_du_paiement_prend_l_exercice_de_la_date(pool: MySqlPool) {
    let s = monter(&pool).await;
    let c = s.company_id;
    let v = decompte(&pool, c, s.admin_user_id, 1, true).await;
    for seul_rang_3 in [false, true] {
        let mut tient = pool.begin().await.unwrap();
        sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
            .bind(s.fiscal_year_id)
            .fetch_all(&mut *tient)
            .await
            .unwrap();
        let p = pool.clone();
        let id = v.id;
        let geste = tokio::spawn(async move {
            let mut tx = p.begin().await.unwrap();
            if seul_rang_3 {
                vr::verrouiller_exercices_du_paiement(&mut tx, c, d(2027, 1, 20), d(2027, 1, 20))
                    .await
                    .unwrap();
            } else {
                vr::lock_for_payment_in_tx(&mut tx, c, id, d(2027, 1, 20))
                    .await
                    .unwrap();
            }
        });
        assert!(
            attendre_une_requete_en_cours(&pool, &["fiscal_years", "FOR UPDATE"], || geste
                .is_finished())
            .await,
            "le geste attend l'exercice de la date (seul rang 3 : {seul_rang_3})"
        );
        tient.commit().await.unwrap();
        geste.await.unwrap();
    }
    // Une autre société : `NotFound`.
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vr::lock_for_payment_in_tx(&mut tx, c + 1000, v.id, d(2027, 1, 20)).await,
        Err(DbError::NotFound)
    ));
}

// ---------------------------------------------------------------------------
// T-31 — l'ordre des verrous de l'annulation, contre un VRAI geste de décompte
// (revue de code P1, M1 ; mutation M7 et retrait de la sentinelle)
// ---------------------------------------------------------------------------

/// Le geste de décompte réel du paiement — `lock_for_payment_in_tx` à la date
/// de l'écriture (sentinelle, localisation `LOCK IN SHARE MODE` de la ligne,
/// `vat_years`, exercice de la date, versions de la période) —, dans sa propre
/// transaction, validée s'il aboutit. Rend son issue.
fn geste_de_decompte(
    pool: &MySqlPool,
    company_id: i64,
    vat_return_id: i64,
) -> tokio::task::JoinHandle<Result<(), DbError>> {
    let p = pool.clone();
    tokio::spawn(async move {
        let mut tx = p.begin().await.unwrap();
        vr::lock_for_payment_in_tx(&mut tx, company_id, vat_return_id, d(2027, 1, 20)).await?;
        tx.commit().await.unwrap();
        Ok(())
    })
}

/// Les deux issues, sans interblocage : l'annulation a précisé, contre-passé
/// et retiré le paiement ; le geste de décompte a abouti.
async fn sans_interblocage(
    pool: &MySqlPool,
    annulation: tokio::task::JoinHandle<
        Result<reconciliation_cancel::ReconciliationCancellation, DbError>,
    >,
    geste: tokio::task::JoinHandle<Result<(), DbError>>,
    vat_return_id: i64,
    entry: i64,
) {
    let fait = annulation.await.unwrap();
    let decompte = geste.await.unwrap();
    assert!(
        fait.is_ok() && decompte.is_ok(),
        "⛔ aucun 1213 attendu : annulation {:?}, geste de décompte {decompte:?}",
        fait.as_ref().map(|f| f.kind)
    );
    assert!(matches!(
        fait.unwrap().kind,
        reconciliation_cancel::ReconciliationKind::VatLiability { target }
            if target == retour(vat_return_id)
    ));
    assert_eq!(ligne(pool, vat_return_id).await.0, None, "paiement retiré");
    let liees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(entry)
            .fetch_one(pool)
            .await
            .unwrap();
    assert_eq!(liees, 1, "l'écriture de paiement est contre-passée");
}

/// (a) **La sentinelle avant l'exercice.** Un tiers tient l'exercice ;
/// l'annulation l'attend la première, puis le geste de décompte arrive. À la
/// libération, l'annulation prend l'exercice : sans la sentinelle (code
/// d'avant la revue P1), le geste tiendrait déjà la sentinelle et la ligne du
/// décompte en partagé (localisation) en attendant l'exercice, et l'annulation
/// demanderait cette ligne en exclusif — cycle, 1213. Avec elle, le geste
/// attend la sentinelle, les deux aboutissent l'un après l'autre.
#[sqlx::test(migrations = "./test-schema")]
async fn t31a_l_annulation_prend_la_sentinelle_avant_l_exercice(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;

    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(s.fiscal_year_id)
        .fetch_all(&mut *tiers)
        .await
        .unwrap();
    let p = pool.clone();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_une_requete_en_cours(&pool, &["JOIN fiscal_years", "FOR UPDATE"], || {
            annulation.is_finished()
        })
        .await,
        "l'annulation attend l'exercice"
    );
    let geste = geste_de_decompte(&pool, c, v.id);
    assert!(
        attendre_des_requetes_en_cours(&pool, &["FOR UPDATE"], 2, || {
            annulation.is_finished() || geste.is_finished()
        })
        .await,
        "le geste de décompte attend à son tour"
    );
    tiers.commit().await.unwrap();
    sans_interblocage(&pool, annulation, geste, v.id, entry).await;
}

/// (b) **La précision après la sentinelle** (mutation M7). Un tiers tient la
/// sentinelle ; le geste de décompte l'attend le premier, puis l'annulation
/// arrive. À la libération, le geste prend la sentinelle puis la ligne du
/// décompte : si l'annulation avait précisé (et verrouillé la ligne) avant la
/// sentinelle, elle tiendrait la ligne en attendant la sentinelle — cycle,
/// 1213. Avec l'ordre tenu, elle attend la sentinelle sans rien tenir du
/// décompte, les deux aboutissent l'un après l'autre.
#[sqlx::test(migrations = "./test-schema")]
async fn t31b_la_precision_suit_la_sentinelle(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    let c = s.company_id;

    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
        .bind(c)
        .fetch_all(&mut *tiers)
        .await
        .unwrap();
    let geste = geste_de_decompte(&pool, c, v.id);
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM companies", "FOR UPDATE"], || {
            geste.is_finished()
        })
        .await,
        "le geste de décompte attend la sentinelle"
    );
    let p = pool.clone();
    let u = s.admin_user_id;
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_des_requetes_en_cours(&pool, &["FROM companies", "FOR UPDATE"], 2, || {
            annulation.is_finished() || geste.is_finished()
        })
        .await,
        "l'annulation attend la sentinelle derrière le geste"
    );
    tiers.commit().await.unwrap();
    sans_interblocage(&pool, annulation, geste, v.id, entry).await;
}

// ---------------------------------------------------------------------------
// T-32 — le plan et le verrou de la précision (mutation M13)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t32a_la_precision_passe_par_l_index_du_paiement(pool: MySqlPool) {
    use sqlx::Row;
    let s = monter(&pool).await;
    for period in 1..=3 {
        let v = decompte(&pool, s.company_id, s.admin_user_id, period, true).await;
        forger(&pool, v.id, None, Some(dec!(1.00)), "filed").await;
    }
    let v = decompte(&pool, s.company_id, s.admin_user_id, 4, true).await;
    let (entry, _) = paiement_rapproche(&pool, &s, v.id).await;
    let lie = VAT_RETURN_BY_PAYMENT_ENTRY_SQL
        .replacen('?', &s.company_id.to_string(), 1)
        .replacen('?', &entry.to_string(), 1);
    assert!(!lie.contains('?'), "un `?` reste à lier : {lie}");
    // Revue de code P1 (L5) : la lecture est toujours ordinaire, le verrou
    // porte ensuite sur la seule ligne trouvée, par sa clé primaire.
    let lignes = sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN {lie}")))
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(lignes.len(), 1, "{lie}");
    let cle: Option<String> = lignes[0].try_get("key").unwrap();
    assert_eq!(
        cle.as_deref(),
        Some("idx_vat_returns_payment_entry"),
        "⛔ la précision lirait tous les décomptes de la société"
    );
}

/// T-32 (c) — revue de code P1 (L5) : l'annulation d'une écriture propre
/// ordinaire (qui ne paie rien) ne pose **aucun** verrou sur l'index de
/// `payment_entry_id`. Un tiers y insère, pendant l'annulation tenue ouverte,
/// le paiement d'une écriture plus récente (l'intervalle final, celui que la
/// lecture verrouillante d'avant tenait) : l'insertion n'attend pas.
#[sqlx::test(migrations = "./test-schema")]
async fn t32c_une_ecriture_propre_ordinaire_ne_verrouille_pas_l_index(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    // Une écriture propre rapprochée, qui ne paie rien.
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    sqlx::query("UPDATE vat_returns SET payment_entry_id = NULL WHERE id = ?")
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();
    // Le second décompte, d'une AUTRE société, préparé avant : l'annulation
    // tient ensuite les verrous de la sienne (exercice, et les lectures
    // partagées de ses décomptes par la contre-passation ; pas la sentinelle,
    // revue de code P2), qu'on ne mesure pas ici. Seul l'index de
    // `payment_entry_id` est commun.
    let autre = autre_societe(&pool).await;
    let v2 = decompte(&pool, autre, s.admin_user_id, 2, true).await;
    // Un identifiant d'écriture plus récent que tous, posé sans contrôle de clé
    // étrangère (session du tiers) : le contrôle verrouillerait une ligne
    // `journal_entries`, autre chose que l'index mesuré.
    let recente = entry + 1_000;
    let lu = reconciliation_cancel::read_payment_outside_tx(&pool, s.company_id, tx_id)
        .await
        .unwrap();
    assert_eq!(
        lu,
        reconciliation_cancel::PaymentReadOutsideTx::fabrique(Some(entry), false),
        "montage : une écriture ordinaire"
    );
    let mut annulation = pool.begin().await.unwrap();
    let fait = reconciliation_cancel::cancel_in_tx(
        &mut annulation,
        s.company_id,
        tx_id,
        Acteur::utilisateur(s.admin_user_id),
        None,
        lu,
    )
    .await
    .expect("annulation");
    assert_eq!(fait.kind, reconciliation_cancel::ReconciliationKind::Entry);
    // Un tiers pose le paiement de l'écriture plus récente sur l'autre
    // décompte, sans attendre l'annulation (délai de verrou court : une attente
    // rendrait 1205).
    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SET SESSION innodb_lock_wait_timeout = 2, foreign_key_checks = 0")
        .execute(&mut *tiers)
        .await
        .unwrap();
    let r =
        sqlx::query("UPDATE vat_returns SET amount_due = 81.00, payment_entry_id = ? WHERE id = ?")
            .bind(recente)
            .bind(v2.id)
            .execute(&mut *tiers)
            .await;
    sqlx::query("SET SESSION innodb_lock_wait_timeout = DEFAULT, foreign_key_checks = 1")
        .execute(&mut *tiers)
        .await
        .unwrap();
    assert!(
        r.is_ok(),
        "⛔ l'insertion dans l'index attend l'annulation : {r:?}"
    );
    tiers.rollback().await.unwrap();
    annulation.rollback().await.unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn t32b_la_precision_est_verrouillante(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (_, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    let mut tient = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM vat_returns WHERE id = ? FOR UPDATE")
        .bind(v.id)
        .fetch_all(&mut *tient)
        .await
        .unwrap();
    let p = pool.clone();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_une_requete_en_cours(&pool, &["payment_entry_id", "FOR UPDATE"], || {
            annulation.is_finished()
        })
        .await,
        "l'annulation attend sur la lecture verrouillante de la précision"
    );
    tient.commit().await.unwrap();
    annulation.await.unwrap().expect("annulation");
    assert_eq!(ligne(&pool, v.id).await.0, None);
}

// ---------------------------------------------------------------------------
// T-34 — l'annulation contre une VRAIE création d'écriture du même exercice
// (revue de code P2, M1 ; mutation M20)
// ---------------------------------------------------------------------------

/// Une création d'écriture réelle (`create_in_tx` : exercice `FOR UPDATE`,
/// puis insertions, dont le contrôle de la clé étrangère `company_id` pose un
/// verrou partagé sur la ligne `companies`), dans sa propre transaction,
/// validée si elle aboutit. Rend son issue.
fn creation_d_ecriture(
    pool: &MySqlPool,
    s: &SeededCompany,
) -> tokio::task::JoinHandle<Result<(), DbError>> {
    let p = pool.clone();
    let (fy, c, u) = (s.fiscal_year_id, s.company_id, s.admin_user_id);
    let (a2000, a1000) = (s.accounts["2000"], s.accounts["1000"]);
    let montant =
        dec!(181.00) + Decimal::from(ECRITURES.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    tokio::spawn(async move {
        let ligne = |account_id: i64, debit: Decimal, credit: Decimal| NewJournalEntryLine {
            account_id,
            debit,
            credit,
            project_id: None,
            foreign: None,
            vat: None,
        };
        let mut tx = p.begin().await.unwrap();
        journal_entries::create_in_tx(
            &mut tx,
            fy,
            Acteur::utilisateur(u),
            NewJournalEntry {
                company_id: c,
                entry_date: d(2027, 1, 20),
                journal: Journal::Banque,
                description: "Saisie concurrente fictive".into(),
                project_id: None,
                lines: vec![
                    ligne(a2000, montant, dec!(0)),
                    ligne(a1000, dec!(0), montant),
                ],
            },
            true,
        )
        .await?;
        tx.commit().await.unwrap();
        Ok(())
    })
}

/// Un tiers qui tient l'exercice (`FOR UPDATE` nu) : il ordonne les deux
/// gestes dans la file d'attente de l'exercice, puis les libère au commit.
async fn tiers_tient_l_exercice(
    pool: &MySqlPool,
    fiscal_year_id: i64,
) -> sqlx::Transaction<'static, sqlx::MySql> {
    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM fiscal_years WHERE id = ? FOR UPDATE")
        .bind(fiscal_year_id)
        .fetch_all(&mut *tiers)
        .await
        .unwrap();
    tiers
}

/// Une écriture plus récente que celle qu'on annule, dans le même exercice.
/// ⚠️ Sans elle, l'écriture annulée serait la dernière de l'exercice, et le
/// plancher de la numérotation de la création (`SELECT COALESCE(MAX
/// (entry_number), 0) + 1 … FOR UPDATE`, `next_number_for`) verrouillerait sa
/// ligne, que l'annulation tient (étape 3 : l'écriture avant l'exercice) — un
/// cycle **antérieur à la story**, sans rapport avec la sentinelle, observé à
/// la revue P2 (`SHOW ENGINE INNODB STATUS`). Le cas courant (une écriture qui
/// n'est pas la dernière de son exercice) est celui qu'on mesure.
async fn ecriture_plus_recente(pool: &MySqlPool, s: &SeededCompany) {
    ecriture(pool, s).await;
}

/// (a) **Annulation ordinaire, création arrivée avant elle** (mutation M20 :
/// la sentinelle prise pour toute écriture propre, code de la revue P1). La
/// création attend l'exercice la première, l'annulation ensuite. À la
/// libération, la création prend l'exercice et insère : sous M20,
/// l'annulation tiendrait la sentinelle (exclusive) en attendant l'exercice,
/// et l'insertion demanderait la ligne `companies` en partagé — cycle, 1213.
/// Sans sentinelle, l'annulation attend l'exercice sans rien tenir de la
/// société : les deux aboutissent l'une après l'autre.
#[sqlx::test(migrations = "./test-schema")]
async fn t34a_une_annulation_ordinaire_ne_bloque_pas_une_saisie(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    sqlx::query("UPDATE vat_returns SET payment_entry_id = NULL WHERE id = ?")
        .bind(v.id)
        .execute(&pool)
        .await
        .unwrap();
    ecriture_plus_recente(&pool, &s).await;

    let tiers = tiers_tient_l_exercice(&pool, s.fiscal_year_id).await;
    let creation = creation_d_ecriture(&pool, &s);
    assert!(
        attendre_une_requete_en_cours(
            &pool,
            &["multi_currency FROM fiscal_years", "FOR UPDATE"],
            || { creation.is_finished() }
        )
        .await,
        "la création attend l'exercice"
    );
    let p = pool.clone();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_des_requetes_en_cours(&pool, &["fiscal_years", "FOR UPDATE"], 2, || {
            annulation.is_finished() || creation.is_finished()
        })
        .await,
        "l'annulation attend l'exercice derrière la création"
    );
    tiers.commit().await.unwrap();
    let fait = annulation.await.unwrap();
    let cree = creation.await.unwrap();
    assert!(
        fait.is_ok() && cree.is_ok(),
        "⛔ aucun 1213 attendu : annulation {:?}, création {cree:?}",
        fait.as_ref().map(|f| f.kind)
    );
    assert_eq!(
        fait.unwrap().kind,
        reconciliation_cancel::ReconciliationKind::Entry
    );
    let liees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(liees, 1, "l'écriture est contre-passée");
}

/// (b) **Annulation d'un paiement de TVA, création arrivée après elle.**
/// L'annulation prend la sentinelle puis attend l'exercice ; la création
/// attend l'exercice derrière elle. À la libération, l'annulation prend
/// l'exercice, aboutit et libère la sentinelle ; la création insère ensuite.
/// L'ordre sentinelle → exercice fait aboutir les deux, sans rejeu.
#[sqlx::test(migrations = "./test-schema")]
async fn t34b_un_paiement_de_tva_passe_avant_une_saisie_arrivee_apres(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    ecriture_plus_recente(&pool, &s).await;

    let tiers = tiers_tient_l_exercice(&pool, s.fiscal_year_id).await;
    let p = pool.clone();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_une_requete_en_cours(&pool, &["JOIN fiscal_years", "FOR UPDATE"], || {
            annulation.is_finished()
        })
        .await,
        "l'annulation tient la sentinelle et attend l'exercice"
    );
    let creation = creation_d_ecriture(&pool, &s);
    assert!(
        attendre_des_requetes_en_cours(&pool, &["fiscal_years", "FOR UPDATE"], 2, || {
            annulation.is_finished() || creation.is_finished()
        })
        .await,
        "la création attend l'exercice derrière l'annulation"
    );
    tiers.commit().await.unwrap();
    let fait = annulation.await.unwrap();
    let cree = creation.await.unwrap();
    assert!(
        fait.is_ok() && cree.is_ok(),
        "⛔ aucun 1213 attendu : annulation {:?}, création {cree:?}",
        fait.as_ref().map(|f| f.kind)
    );
    assert!(matches!(
        fait.unwrap().kind,
        reconciliation_cancel::ReconciliationKind::VatLiability { target }
            if target == retour(v.id)
    ));
    assert_eq!(ligne(&pool, v.id).await.0, None, "paiement retiré");
    let liees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(liees, 1, "l'écriture de paiement est contre-passée");
}

/// (c) **Le cycle qui reste, et son rejeu.** Il vaut pour tout geste qui tient
/// la sentinelle puis demande l'exercice, contre tout créateur qui tient
/// l'exercice puis insère (l'annulation ordinaire en est un, sans test ici). La
/// création attend l'exercice la première ; l'annulation d'un paiement de TVA
/// prend la sentinelle puis attend l'exercice derrière elle. À la libération,
/// la création prend l'exercice et insère : son contrôle de clé étrangère
/// demande la ligne `companies` en partagé, que l'annulation tient en
/// exclusif en attendant l'exercice — cycle, InnoDB rompt (1213). Le test
/// exige ce 1213 (le cycle déclaré est réel, une seule victime), rejoue la
/// victime comme le font les routes, et exige alors les deux issues — une
/// seule contre-passation, la saisie présente.
#[sqlx::test(migrations = "./test-schema")]
async fn t34c_le_cycle_restant_du_paiement_de_tva_est_rejoue(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    ecriture_plus_recente(&pool, &s).await;
    let saisies_avant: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entries WHERE description = 'Saisie concurrente fictive'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let tiers = tiers_tient_l_exercice(&pool, s.fiscal_year_id).await;
    let creation = creation_d_ecriture(&pool, &s);
    assert!(
        attendre_une_requete_en_cours(
            &pool,
            &["multi_currency FROM fiscal_years", "FOR UPDATE"],
            || { creation.is_finished() }
        )
        .await,
        "la création attend l'exercice"
    );
    let p = pool.clone();
    let (c, u) = (s.company_id, s.admin_user_id);
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_des_requetes_en_cours(&pool, &["fiscal_years", "FOR UPDATE"], 2, || {
            annulation.is_finished() || creation.is_finished()
        })
        .await,
        "l'annulation attend l'exercice derrière la création, sentinelle tenue"
    );
    tiers.commit().await.unwrap();
    let fait = annulation.await.unwrap();
    let cree = creation.await.unwrap();
    let interbloque = |e: &DbError| kesh_db::retry::is_deadlock_error(e);
    let victimes = usize::from(fait.as_ref().is_err_and(interbloque))
        + usize::from(cree.as_ref().is_err_and(interbloque));
    assert_eq!(
        victimes,
        1,
        "le cycle déclaré : une victime 1213 — annulation {:?}, création {cree:?}",
        fait.as_ref().map(|f| f.kind)
    );
    // Le rejeu de la victime, comme les routes.
    let fait = match fait {
        Err(e) if interbloque(&e) => {
            reconciliation_cancel::cancel(&pool, c, tx_id, Acteur::utilisateur(u)).await
        }
        autre => autre,
    };
    let cree = match cree {
        Err(e) if interbloque(&e) => creation_d_ecriture(&pool, &s).await.unwrap(),
        autre => autre,
    };
    assert!(fait.is_ok() && cree.is_ok(), "rejouées : {cree:?}");
    assert!(matches!(
        fait.unwrap().kind,
        reconciliation_cancel::ReconciliationKind::VatLiability { .. }
    ));
    assert_eq!(ligne(&pool, v.id).await.0, None, "paiement retiré");
    let liees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(liees, 1, "une seule contre-passation");
    let saisies: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entries WHERE description = 'Saisie concurrente fictive'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(saisies, saisies_avant + 1, "une seule saisie");
}

/// (d) **La lecture hors transaction revue sous verrou.** Deux gardes, une
/// assertion chacune : (1) une cible trouvée sans sentinelle (lecture fausse
/// « ne paie rien » sur l'écriture tenue) arrête le geste (`Invariant`), rien
/// d'écrit ; (2) une lecture qui nomme une **autre** écriture que celle tenue
/// fait prendre la sentinelle, le geste aboutit. La lecture exacte d'une cible
/// (sentinelle prise) et celle d'une écriture ordinaire (sentinelle non prise)
/// sont prouvées par T-34 (a) et (b), non ici.
#[sqlx::test(migrations = "./test-schema")]
async fn t34d_la_lecture_hors_transaction_est_revue_sous_verrou(pool: MySqlPool) {
    let s = monter(&pool).await;
    let v = decompte(&pool, s.company_id, s.admin_user_id, 1, true).await;
    let (entry, tx_id) = paiement_rapproche(&pool, &s, v.id).await;
    let lu = reconciliation_cancel::read_payment_outside_tx(&pool, s.company_id, tx_id)
        .await
        .unwrap();
    assert_eq!(
        lu,
        reconciliation_cancel::PaymentReadOutsideTx::fabrique(Some(entry), true)
    );
    // Une lecture fausse (« ne paie rien ») sur l'écriture tenue : arrêt.
    let faux = reconciliation_cancel::PaymentReadOutsideTx::fabrique(Some(entry), false);
    let mut tx = pool.begin().await.unwrap();
    let r = reconciliation_cancel::cancel_in_tx(
        &mut tx,
        s.company_id,
        tx_id,
        Acteur::utilisateur(s.admin_user_id),
        None,
        faux,
    )
    .await;
    assert!(
        matches!(r, Err(DbError::Invariant(_))),
        "{:?}",
        r.map(|f| f.kind)
    );
    tx.rollback().await.unwrap();
    assert_eq!(ligne(&pool, v.id).await.0, Some(entry), "rien d'écrit");
    // Une lecture qui nomme une autre écriture : la sentinelle est prise, le
    // geste aboutit.
    let perime = reconciliation_cancel::PaymentReadOutsideTx::fabrique(Some(entry + 1_000), false);
    let mut tx = pool.begin().await.unwrap();
    let fait = reconciliation_cancel::cancel_in_tx(
        &mut tx,
        s.company_id,
        tx_id,
        Acteur::utilisateur(s.admin_user_id),
        None,
        perime,
    )
    .await
    .expect("lecture périmée : sentinelle prise, geste abouti");
    tx.commit().await.unwrap();
    assert!(matches!(
        fait.kind,
        reconciliation_cancel::ReconciliationKind::VatLiability { .. }
    ));
    assert_eq!(ligne(&pool, v.id).await.0, None);
}

// ---------------------------------------------------------------------------
// T-33 — `VatLiabilityKind::ALL` épuisée, par lecture des sources (M12)
// ---------------------------------------------------------------------------

/// Les identifiants de premier niveau d'un bloc d'énumération (le contenu entre
/// ses accolades) : le premier mot de chaque variante, attributs sautés.
fn variantes(bloc: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut profondeur = 0i32;
    let mut attend = true;
    let mut mot = String::new();
    let mut attribut = 0i32;
    for c in bloc.chars() {
        if attribut > 0 {
            match c {
                '[' => attribut += 1,
                ']' => attribut -= 1,
                _ => {}
            }
            continue;
        }
        match c {
            '#' if profondeur == 0 && attend => {}
            '[' if profondeur == 0 && attend => attribut = 1,
            '{' | '(' => {
                if !mot.is_empty() {
                    out.push(std::mem::take(&mut mot));
                }
                attend = false;
                profondeur += 1;
            }
            '}' | ')' => profondeur -= 1,
            ',' if profondeur == 0 => {
                if !mot.is_empty() {
                    out.push(std::mem::take(&mut mot));
                }
                attend = true;
            }
            c if profondeur == 0 && attend && (c.is_alphanumeric() || c == '_') => mot.push(c),
            c if profondeur == 0 && attend && c.is_whitespace() && !mot.is_empty() => {
                out.push(std::mem::take(&mut mot));
                attend = false;
            }
            _ => {}
        }
    }
    if !mot.is_empty() {
        out.push(mot);
    }
    out
}

/// Le contenu du bloc `{ … }` qui suit `entete` dans la source masquée.
fn bloc_de(masque: &str, entete: &str) -> Option<String> {
    let p = masque.find(entete)?;
    let (de, a) = lexique::bloc_apres(masque, p)?;
    Some(masque[de + 1..a].to_string())
}

/// Les fautes de la source `brut` de `vat_liabilities.rs` au regard de T-33 :
/// (a) variantes d'`enum VatLiabilityKind` ↔ éléments de `ALL`, sans doublon ;
/// (b) variantes de `VatLiabilityTarget` ↔ celles de `VatLiabilityKind` ;
/// (c) `find_payable` et `find_by_payment_entry` parcourent `ALL`.
fn fautes_t33(brut: &str) -> Vec<String> {
    let (_, masque) = lexique::decouper(brut);
    let mut fautes = Vec::new();
    let sortes: Vec<String> = bloc_de(&masque, "enum VatLiabilityKind")
        .map(|b| variantes(&b))
        .unwrap_or_default();
    let cibles: Vec<String> = bloc_de(&masque, "enum VatLiabilityTarget")
        .map(|b| variantes(&b))
        .unwrap_or_default();
    if sortes.is_empty() {
        fautes.push("(a) enum VatLiabilityKind introuvable ou vide".to_string());
    }
    let all: Vec<String> = masque
        .find("const ALL")
        .and_then(|p| {
            let eq = p + masque[p..].find('=')?;
            let de = eq + masque[eq..].find('[')?;
            let a = de + masque[de..].find(']')?;
            Some(
                masque[de + 1..a]
                    .split(',')
                    .map(|x| {
                        x.trim()
                            .trim_start_matches("VatLiabilityKind::")
                            .to_string()
                    })
                    .filter(|x| !x.is_empty())
                    .collect(),
            )
        })
        .unwrap_or_default();
    let ens_all: BTreeSet<&String> = all.iter().collect();
    if ens_all.len() != all.len() {
        fautes.push(format!("(a) doublon dans ALL : {all:?}"));
    }
    let ens_sortes: BTreeSet<&String> = sortes.iter().collect();
    for s in ens_sortes.difference(&ens_all) {
        fautes.push(format!("(a) sorte absente de ALL : {s}"));
    }
    for s in ens_all.difference(&ens_sortes) {
        fautes.push(format!("(a) élément de ALL qui n'est pas une sorte : {s}"));
    }
    let ens_cibles: BTreeSet<&String> = cibles.iter().collect();
    for s in ens_cibles.symmetric_difference(&ens_sortes) {
        fautes.push(format!("(b) cible et sorte ne se répondent pas : {s}"));
    }
    let fns = lexique::fonctions(&masque);
    for nom in ["find_payable", "find_by_payment_entry"] {
        match fns.iter().find(|(n, _, _)| n == nom) {
            Some((_, de, a)) if masque[*de..=*a].contains("VatLiabilityKind::ALL") => {}
            Some(_) => fautes.push(format!("(c) {nom} ne parcourt pas VatLiabilityKind::ALL")),
            None => fautes.push(format!("(c) {nom} introuvable")),
        }
    }
    fautes
}

fn source_vat_liabilities() -> String {
    std::fs::read_to_string(
        lexique::racine_crates().join("kesh-db/src/repositories/vat_liabilities.rs"),
    )
    .unwrap()
}

#[test]
fn t33_les_sortes_de_cible_sont_toutes_dans_all() {
    let src = source_vat_liabilities();
    assert_eq!(fautes_t33(&src), Vec::<String>::new());
}

#[test]
fn t33_chaque_volet_rougit_sur_son_cas_construit() {
    let src = source_vat_liabilities();
    // (a) une sorte retirée de ALL (Story 87-5a : l'acompte ; la déclaration de
    // `ALL` est remplacée entière, quelle que soit sa mise en forme).
    let debut = src.find("pub const ALL").expect("ALL");
    let fin = debut + src[debut..].find("];").expect("fin de ALL") + 2;
    let sans = format!(
        "{}pub const ALL: [VatLiabilityKind; 1] = [VatLiabilityKind::Return];{}",
        &src[..debut],
        &src[fin..]
    );
    assert_ne!(sans, src, "le cas (a) doit modifier la source");
    assert!(
        fautes_t33(&sans)
            .iter()
            .any(|f| f == "(a) sorte absente de ALL : Instalment"),
        "{:?}",
        fautes_t33(&sans)
    );
    // (a') une sorte ajoutée à l'énumération, oubliée dans ALL.
    let ajout = src.replace(
        "pub enum VatLiabilityKind {",
        "pub enum VatLiabilityKind {\n    Autre,",
    );
    assert!(
        fautes_t33(&ajout)
            .iter()
            .any(|f| f == "(a) sorte absente de ALL : Autre")
    );
    // (b) une cible sans sorte.
    let cible = src.replace(
        "pub enum VatLiabilityTarget {",
        "pub enum VatLiabilityTarget {\n    Autre { autre_id: i64 },",
    );
    assert!(
        fautes_t33(&cible)
            .iter()
            .any(|f| f == "(b) cible et sorte ne se répondent pas : Autre"),
        "{:?}",
        fautes_t33(&cible)
    );
    // (c) une fonction hors ALL.
    let hors = src.replacen(
        "for sorte in VatLiabilityKind::ALL {",
        "for sorte in [VatLiabilityKind::Return] {",
        1,
    );
    assert!(
        fautes_t33(&hors)
            .iter()
            .any(|f| f == "(c) find_payable ne parcourt pas VatLiabilityKind::ALL"),
        "{:?}",
        fautes_t33(&hors)
    );
}
