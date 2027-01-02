//! Story 87-5a — le dépôt des acomptes et la cible `Instalment` de
//! `vat_liabilities` (T-9 à T-12b, T-32 de la fiche) : création et doublon,
//! modification gardée par la version, totaux, cible payable fusionnée aux
//! décomptes, verrous dans l'ordre (rang 4 bis), plan de la précision.
//! Fixtures fictives.
//!
//! ⚠️ **Montage en partie forgé, et dit tel** : le rapprochement réel vit dans
//! `kesh-api` (`vat_instalments_e2e.rs`) ; ici, l'état qu'il produit — une
//! écriture propre, une transaction rapprochée qui la pointe, et
//! `payment_entry_id` posé en SQL.

use chrono::NaiveDate;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::journal_entry::Journal;
use kesh_db::entities::vat_instalment::{NewVatInstalment, VatInstalmentChanges};
use kesh_db::entities::{NewJournalEntry, NewJournalEntryLine};
use kesh_db::errors::DbError;
use kesh_db::repositories::journal_entries::{self, Lecture};
use kesh_db::repositories::reconciliation_cancel;
use kesh_db::repositories::vat_instalments as vi;
use kesh_db::repositories::vat_liabilities::{
    self as vl, PayableFacts, VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL, VatInstalmentRefusal,
    VatLiabilityRefusal, VatLiabilityTarget,
};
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

fn acompte(sequence: i8, due_date: NaiveDate, amount: Decimal) -> NewVatInstalment {
    NewVatInstalment {
        year: 2027,
        sequence,
        due_date,
        amount,
        rf_reference: Some("RF18539007547034".into()),
        note: None,
    }
}

async fn creer(
    pool: &MySqlPool,
    company_id: i64,
    user_id: i64,
    new: NewVatInstalment,
) -> Result<kesh_db::entities::vat_instalment::VatInstalmentRecord, DbError> {
    let mut tx = pool.begin().await.unwrap();
    let a = vi::create_in_tx(&mut tx, company_id, new, user_id).await?;
    tx.commit().await.unwrap();
    Ok(a)
}

/// Une seconde société.
async fn autre_societe(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

static ECRITURES: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// Une écriture propre au 20.01.2027, montant distinct à chaque appel.
async fn ecriture(pool: &MySqlPool, s: &SeededCompany) -> i64 {
    let montant =
        dec!(1500.00) + Decimal::from(ECRITURES.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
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
            description: "Acompte TVA fictif".into(),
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

/// Le débit total d'une écriture (le montant payé d'un acompte, C-0-26).
async fn debit_de(pool: &MySqlPool, entry: i64) -> Decimal {
    sqlx::query_scalar("SELECT SUM(debit) FROM journal_entry_lines WHERE entry_id = ?")
        .bind(entry)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Le paiement rapproché d'un acompte (état forgé) : écriture, transaction
/// rapprochée qui la pointe, `payment_entry_id` posé. Rend `(écriture,
/// transaction)`.
async fn paiement_rapproche(pool: &MySqlPool, s: &SeededCompany, id: i64) -> (i64, i64) {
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
         VALUES (?, ?, 'test.xml', REPEAT('d', 64), 'camt053', '2027-01-20', '2027-01-20', ?)",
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
         VALUES (?, ?, ?, '2027-01-20', -1500.00, 'CHF', 'test', 'reconciled', ?)",
    )
    .bind(s.company_id)
    .bind(import_id)
    .bind(bank_account)
    .bind(entry)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    sqlx::query("UPDATE vat_instalments SET payment_entry_id = ? WHERE id = ?")
        .bind(entry)
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
    (entry, tx_id)
}

fn cible(id: i64) -> VatLiabilityTarget {
    VatLiabilityTarget::Instalment {
        vat_instalment_id: id,
    }
}

// ---------------------------------------------------------------------------
// T-9 — création, doublon, liste, société
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t9_creation_doublon_liste_et_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let deux = creer(&pool, c, u, acompte(2, d(2027, 8, 30), dec!(1500)))
        .await
        .unwrap();
    let un = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    assert_eq!(un.version, 0);
    assert_eq!(un.payment_entry_id, None);
    assert!(matches!(
        creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1))).await,
        Err(DbError::UniqueConstraintViolation(_))
    ));
    let autre = autre_societe(&pool).await;
    creer(&pool, autre, u, acompte(1, d(2027, 5, 30), dec!(1)))
        .await
        .expect("une autre société a son acompte n° 1");
    let liste = vi::list_by_year(&pool, c, 2027).await.unwrap();
    assert_eq!(
        liste.iter().map(|a| a.id).collect::<Vec<_>>(),
        vec![un.id, deux.id],
        "par séquence"
    );
    assert!(vi::find_by_id(&pool, autre, un.id).await.unwrap().is_none());
    assert_eq!(
        vi::find_by_id(&pool, c, un.id).await.unwrap().unwrap().id,
        un.id
    );
    assert_eq!(
        vi::find_by_slot(&pool, c, 2027, 1)
            .await
            .unwrap()
            .unwrap()
            .id,
        un.id
    );
}

// ---------------------------------------------------------------------------
// T-10 — modification et suppression gardées
// ---------------------------------------------------------------------------

fn changements(amount: Decimal) -> VatInstalmentChanges {
    VatInstalmentChanges {
        due_date: d(2027, 5, 31),
        amount,
        rf_reference: None,
        note: Some("corrigé".into()),
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn t10_modification_gardee_par_la_version(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let a = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    let (e, _) = paiement_rapproche(&pool, &s, a.id).await;
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vi::update_in_tx(&mut tx, c, a.id, a.version + 7, changements(dec!(1))).await,
        Err(DbError::OptimisticLockConflict)
    ));
    let autre = autre_societe(&pool).await;
    assert!(matches!(
        vi::update_in_tx(&mut tx, autre, a.id, a.version, changements(dec!(1))).await,
        Err(DbError::NotFound)
    ));
    let m = vi::update_in_tx(&mut tx, c, a.id, a.version, changements(dec!(1600)))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(m.version, a.version + 1);
    assert_eq!(m.amount, dec!(1600));
    assert_eq!(m.note.as_deref(), Some("corrigé"));
    assert_eq!(m.payment_entry_id, Some(e), "payment_entry_id intact");
    // Suppression : un acompte payé ne se supprime pas (garde du `WHERE`). Le
    // second acompte est créé avant la transaction (sa suppression tenterait
    // sinon d'insérer dans l'intervalle que la première tient).
    let b = creer(&pool, c, u, acompte(2, d(2027, 8, 30), dec!(1500)))
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    assert!(matches!(
        vi::delete_in_tx(&mut tx, c, a.id, m.version).await,
        Err(DbError::OptimisticLockConflict)
    ));
    vi::delete_in_tx(&mut tx, c, b.id, b.version).await.unwrap();
    assert!(matches!(
        vi::delete_in_tx(&mut tx, c, b.id, b.version).await,
        Err(DbError::NotFound)
    ));
    tx.commit().await.unwrap();
}

// ---------------------------------------------------------------------------
// T-11 — totaux
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t11_totaux_de_l_annee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let vide = vi::totals_by_year(&pool, c, 2027).await.unwrap();
    assert_eq!(
        (vide.invoiced, vide.paid, vide.count),
        (Decimal::ZERO, Decimal::ZERO, 0)
    );
    let a = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(3000)))
        .await
        .unwrap();
    creer(&pool, c, u, acompte(2, d(2027, 8, 30), dec!(2500)))
        .await
        .unwrap();
    let (entry, _) = paiement_rapproche(&pool, &s, a.id).await;
    // C-0-26 : le total payé est le montant de l'écriture de paiement (le
    // débit du compte de décompte), non le montant saisi (3 000).
    let paye = debit_de(&pool, entry).await;
    assert_ne!(
        paye,
        dec!(3000),
        "l'écriture fictive porte un autre montant"
    );
    let t = vi::totals_by_year(&pool, c, 2027).await.unwrap();
    assert_eq!((t.invoiced, t.paid, t.count), (dec!(5500), paye, 2));
    assert_eq!(vi::paid_total_by_year(&pool, c, 2027).await.unwrap(), paye);
    // Les totaux dérivés des lignes lues donnent le même total (L-8).
    let mut conn = pool.acquire().await.unwrap();
    let (lignes, payes) = vi::list_by_year_with_paid_on(&mut conn, c, 2027)
        .await
        .unwrap();
    assert_eq!(payes, vec![(a.id, paye)]);
    assert_eq!(vi::TotauxDesAcomptes::des_acomptes(&lignes, &payes), t);
    drop(conn);
    assert_eq!(
        vi::invoiced_total_by_year(&pool, c, 2027).await.unwrap(),
        dec!(5500)
    );
    assert_eq!(
        vi::paid_total_by_year(&pool, c, 2028).await.unwrap(),
        Decimal::ZERO
    );
}

// ---------------------------------------------------------------------------
// T-12 — la cible `Instalment`
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t12_la_cible_acompte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let ouvert = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    let paye = creer(&pool, c, u, acompte(2, d(2027, 8, 30), dec!(1500)))
        .await
        .unwrap();
    let (e_paye, _) = paiement_rapproche(&pool, &s, paye.id).await;

    // find_payable : l'ouvert, pas le payé (M-8).
    let mut conn = pool.acquire().await.unwrap();
    let p = vl::find_payable(&mut conn, c).await.unwrap();
    assert_eq!(
        p.iter().map(|x| x.target).collect::<Vec<_>>(),
        vec![cible(ouvert.id)]
    );
    assert_eq!(p[0].amount_due, dec!(1500));
    assert_eq!(p[0].rf_reference.as_deref(), Some("RF18539007547034"));
    assert_eq!(p[0].cle_de_tri(), (d(2027, 5, 30), 0, ouvert.id));
    assert_eq!(
        p[0].facts,
        PayableFacts::Instalment {
            year: 2027,
            sequence: 1,
            due_date: d(2027, 5, 30),
        }
    );
    // facts_of.
    assert_eq!(
        vl::facts_of(&mut conn, c, cible(paye.id)).await.unwrap(),
        Some(PayableFacts::Instalment {
            year: 2027,
            sequence: 2,
            due_date: d(2027, 8, 30),
        })
    );
    drop(conn);

    // lock_payable_in_tx : refus par sorte.
    let mut tx = pool.begin().await.unwrap();
    assert_eq!(
        vl::lock_payable_in_tx(&mut tx, c, cible(999_999), d(2027, 1, 20))
            .await
            .unwrap()
            .unwrap_err(),
        VatLiabilityRefusal::Instalment {
            vat_instalment_id: 999_999,
            refusal: VatInstalmentRefusal::NotFound
        }
    );
    assert_eq!(
        vl::lock_payable_in_tx(&mut tx, c, cible(paye.id), d(2027, 1, 20))
            .await
            .unwrap()
            .unwrap_err(),
        VatLiabilityRefusal::Instalment {
            vat_instalment_id: paye.id,
            refusal: VatInstalmentRefusal::Paid {
                payment_entry_id: e_paye
            }
        }
    );
    let autre = autre_societe(&pool).await;
    assert!(matches!(
        vl::lock_payable_in_tx(&mut tx, autre, cible(ouvert.id), d(2027, 1, 20))
            .await
            .unwrap(),
        Err(VatLiabilityRefusal::Instalment {
            refusal: VatInstalmentRefusal::NotFound,
            ..
        })
    ));
    let ok = vl::lock_payable_in_tx(&mut tx, c, cible(ouvert.id), d(2027, 1, 20))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ok.target, cible(ouvert.id));
    tx.rollback().await.unwrap();

    // mark_paid_in_tx, deux fois → Invariant ; find_by_payment_entry ; clear.
    let e = ecriture(&pool, &s).await;
    let mut tx = pool.begin().await.unwrap();
    vl::mark_paid_in_tx(&mut tx, c, cible(ouvert.id), e)
        .await
        .unwrap();
    assert!(matches!(
        vl::mark_paid_in_tx(&mut tx, c, cible(ouvert.id), e).await,
        Err(DbError::Invariant(_))
    ));
    assert_eq!(
        vl::find_by_payment_entry(&mut tx, c, e, Lecture::Verrouillante)
            .await
            .unwrap(),
        Some(cible(ouvert.id))
    );
    assert_eq!(
        vl::find_by_payment_entry(&mut tx, autre, e, Lecture::Conseil)
            .await
            .unwrap(),
        None
    );
    vl::clear_payment_in_tx(&mut tx, c, cible(ouvert.id), e)
        .await
        .unwrap();
    assert!(matches!(
        vl::clear_payment_in_tx(&mut tx, c, cible(ouvert.id), e).await,
        Err(DbError::Invariant(_))
    ));
    tx.commit().await.unwrap();
    let relu = vi::find_by_id(&pool, c, ouvert.id).await.unwrap().unwrap();
    assert_eq!(relu.payment_entry_id, None);
    assert_eq!(relu.version, ouvert.version + 2);
}

/// T-12 (fusion) — décomptes et acomptes se fusionnent par date décroissante.
#[sqlx::test(migrations = "./test-schema")]
async fn t12_fusion_par_date_decroissante(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let mai = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    let nov = creer(&pool, c, u, acompte(3, d(2027, 11, 30), dec!(1500)))
        .await
        .unwrap();
    let aout = creer(&pool, c, u, acompte(2, d(2027, 8, 30), dec!(1500)))
        .await
        .unwrap();
    let mut conn = pool.acquire().await.unwrap();
    let ids: Vec<VatLiabilityTarget> = vl::find_payable(&mut conn, c)
        .await
        .unwrap()
        .into_iter()
        .map(|p| p.target)
        .collect();
    assert_eq!(ids, vec![cible(nov.id), cible(aout.id), cible(mai.id)]);
}

// ---------------------------------------------------------------------------
// T-12b — l'ordre des verrous (rang 4 bis), sans interblocage
// ---------------------------------------------------------------------------

/// Une acceptation d'acompte (sentinelle, exercice, ligne) ∥ un geste qui
/// tient des versions `vat_returns` de la même année et lit le total des
/// acomptes **sans verrou** (règle (i)) — sérialisés, sans 1213.
///
/// ⚠️ **Ce test ne détecte pas la mutation M-11** (lecture du total
/// `FOR UPDATE`) — jouée, elle le laisse vert (revue de code P1, L-2) : les
/// deux gestes prennent la sentinelle de société **en premier**, comme tous les
/// chemins de production, si bien que l'ordre des verrous pris sous elle n'est
/// pas observable et qu'aucun cycle ne peut se former. M-11 est déclarée sans
/// détecteur ; la règle (i) reste une défense pour un geste futur sans
/// sentinelle.
#[sqlx::test(migrations = "./test-schema")]
async fn t12b_acceptation_et_geste_de_decompte_se_serialisent(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let a = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    // L'écriture de paiement, passée avant : sa création prend l'exercice, que
    // l'acceptation tient ensuite.
    let e = ecriture(&pool, &s).await;
    // L'acceptation tient ses verrous.
    let mut accept = pool.begin().await.unwrap();
    vl::lock_payable_in_tx(&mut accept, c, cible(a.id), d(2027, 1, 20))
        .await
        .unwrap()
        .unwrap();
    // Le geste de décompte : sentinelle (attend), puis lecture des totaux.
    let p = pool.clone();
    let geste = tokio::spawn(async move {
        let mut tx = p.begin().await.unwrap();
        kesh_db::repositories::bank_accounts::acquire_company_sentinel_lock(&mut tx, c).await?;
        let total = vi::paid_total_by_year_on(&mut tx, c, 2027).await?;
        tx.commit().await.unwrap();
        Ok::<Decimal, DbError>(total)
    });
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM companies", "FOR UPDATE"], || {
            geste.is_finished()
        })
        .await,
        "le geste attend la sentinelle"
    );
    vl::mark_paid_in_tx(&mut accept, c, cible(a.id), e)
        .await
        .unwrap();
    accept.commit().await.unwrap();
    let total = geste.await.unwrap().expect("⛔ aucun 1213 attendu");
    assert_eq!(
        total,
        debit_de(&pool, e).await,
        "la lecture voit le paiement validé, au montant de l'écriture (C-0-26)"
    );
}

/// Une annulation d'acompte ∥ un `PUT` de la note du même acompte : tous deux
/// prennent la sentinelle d'abord ; un tiers la tient, le `PUT` attend, puis
/// l'annulation — les deux aboutissent l'un après l'autre.
///
/// ⚠️ **Ce test ne détecte pas la mutation M-9** (ligne d'acompte prise avant
/// l'exercice) — jouée, elle le laisse vert (revue de code P1, L-2) : sous la
/// sentinelle prise en premier, l'ordre des rangs 3 et 4 bis n'est pas
/// observable. M-9 est déclarée sans détecteur, pour le même motif que M-11.
#[sqlx::test(migrations = "./test-schema")]
async fn t12b_annulation_et_modification_se_serialisent(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let a = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    let (entry, tx_id) = paiement_rapproche(&pool, &s, a.id).await;
    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM companies WHERE id = ? FOR UPDATE")
        .bind(c)
        .fetch_all(&mut *tiers)
        .await
        .unwrap();
    let p = pool.clone();
    let modif = tokio::spawn(async move {
        let mut tx = p.begin().await.unwrap();
        let l = vi::lock_for_update_in_tx(&mut tx, c, a.id)
            .await?
            .ok_or(DbError::NotFound)?;
        let m = vi::update_in_tx(
            &mut tx,
            c,
            a.id,
            l.version,
            VatInstalmentChanges {
                due_date: l.due_date,
                amount: l.amount,
                rf_reference: l.rf_reference.clone(),
                note: Some("note".into()),
            },
        )
        .await?;
        tx.commit().await.unwrap();
        Ok::<_, DbError>(m)
    });
    assert!(
        attendre_une_requete_en_cours(&pool, &["FROM companies", "FOR UPDATE"], || {
            modif.is_finished()
        })
        .await,
        "la modification attend la sentinelle"
    );
    let p = pool.clone();
    let annulation = tokio::spawn(async move {
        reconciliation_cancel::cancel(&p, c, tx_id, Acteur::utilisateur(u)).await
    });
    assert!(
        attendre_des_requetes_en_cours(&pool, &["FOR UPDATE"], 2, || {
            annulation.is_finished() || modif.is_finished()
        })
        .await,
        "l'annulation attend à son tour"
    );
    tiers.commit().await.unwrap();
    let m = modif.await.unwrap();
    let fait = annulation.await.unwrap();
    assert!(
        m.is_ok() && fait.is_ok(),
        "⛔ aucun 1213 attendu : modification {:?}, annulation {:?}",
        m.as_ref().err(),
        fait.as_ref().err()
    );
    assert!(matches!(
        fait.unwrap().kind,
        reconciliation_cancel::ReconciliationKind::VatLiability { target } if target == cible(a.id)
    ));
    let relu = vi::find_by_id(&pool, c, a.id).await.unwrap().unwrap();
    assert_eq!(relu.payment_entry_id, None, "paiement retiré");
    assert_eq!(relu.note.as_deref(), Some("note"));
    let contre: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(entry)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(contre, 1, "l'écriture de paiement est contre-passée");
}

// ---------------------------------------------------------------------------
// T-32 — le plan et l'absence de verrou d'intervalle (M-10)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn t32_la_precision_passe_par_l_index_unique(pool: MySqlPool) {
    use sqlx::Row;
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    for (n, m) in [(2, 8), (3, 11)] {
        creer(&pool, c, u, acompte(n, d(2027, m, 30), dec!(1500)))
            .await
            .unwrap();
    }
    let a = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    let (entry, _) = paiement_rapproche(&pool, &s, a.id).await;
    assert!(
        !VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL.contains("FOR UPDATE"),
        "⛔ la lecture par l'index est ordinaire"
    );
    let lie = VAT_INSTALMENT_BY_PAYMENT_ENTRY_SQL
        .replacen('?', &c.to_string(), 1)
        .replacen('?', &entry.to_string(), 1);
    let lignes = sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN {lie}")))
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(lignes.len(), 1, "{lie}");
    let cle: Option<String> = lignes[0].try_get("key").unwrap();
    assert_eq!(
        cle.as_deref(),
        Some("uq_vat_instalments_payment_entry"),
        "⛔ la précision lirait tous les acomptes de la société"
    );
}

/// La forme verrouillante, sur une écriture qui ne paie rien, ne pose aucun
/// verrou d'intervalle sur l'index unique : un tiers pose un paiement voisin
/// sans attendre (délai court, aucun 1205).
#[sqlx::test(migrations = "./test-schema")]
async fn t32_aucun_verrou_d_intervalle(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (c, u) = (s.company_id, s.admin_user_id);
    let a = creer(&pool, c, u, acompte(1, d(2027, 5, 30), dec!(1500)))
        .await
        .unwrap();
    let e = ecriture(&pool, &s).await;
    let mut tient = pool.begin().await.unwrap();
    assert_eq!(
        vl::find_by_payment_entry(&mut tient, c, e, Lecture::Verrouillante)
            .await
            .unwrap(),
        None,
        "montage : l'écriture ne paie rien"
    );
    let mut tiers = pool.begin().await.unwrap();
    sqlx::query("SET SESSION innodb_lock_wait_timeout = 2, foreign_key_checks = 0")
        .execute(&mut *tiers)
        .await
        .unwrap();
    let r = sqlx::query("UPDATE vat_instalments SET payment_entry_id = ? WHERE id = ?")
        .bind(e + 1)
        .bind(a.id)
        .execute(&mut *tiers)
        .await;
    sqlx::query("SET SESSION innodb_lock_wait_timeout = DEFAULT, foreign_key_checks = 1")
        .execute(&mut *tiers)
        .await
        .unwrap();
    assert!(
        r.is_ok(),
        "⛔ l'écriture dans l'index attend la précision : {r:?}"
    );
    tiers.rollback().await.unwrap();
    tient.rollback().await.unwrap();
}
