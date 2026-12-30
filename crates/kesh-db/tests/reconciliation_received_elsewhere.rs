//! Story 110-4 (#1850) — `received_elsewhere_for_page` : pour une proposition de
//! prestataire qui débite une banque, la première réception de montant
//! identique déjà comptabilisée sur un autre compte bancaire du même compte du
//! plan, à cinq jours au plus (date comptable), rapprochée d'une écriture
//! vivante qui ne sert qu'à elle.
//!
//! Décor synthétique, posé par SQL (la lecture ne regarde que
//! `bank_transactions`, `bank_accounts` et `journal_entries`). Tous les tests
//! montent le squash (`test-schema`).

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_db::repositories::reconciliation_link::{
    DebitedProposal, ReceivedElsewhere, received_elsewhere_for_page,
};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn jour(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).expect("date valide")
}

struct Montage {
    pool: MySqlPool,
    s: SeededCompany,
    /// Le compte du plan que débite la proposition (la banque de versement).
    ledger_banque: i64,
    /// Le compte bancaire du prestataire (celui de la proposition).
    prestataire: i64,
    /// La banque de versement (celle de la réception).
    banque: i64,
    /// Un second compte du plan.
    ledger_autre: i64,
    imports: HashMap<i64, i64>,
    numero: i64,
}

async fn compte_du_plan(pool: &MySqlPool, company_id: i64, numero: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, active, postable) \
         VALUES (?, ?, ?, 'Asset', 1, 1) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(format!("Compte {numero}"))
    .fetch_one(pool)
    .await
    .expect("compte")
}

async fn compte_bancaire(
    pool: &MySqlPool,
    company_id: i64,
    nom: &str,
    iban: Option<&str>,
    ledger: i64,
    description: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, journal_account_id, \
         description) VALUES (?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .bind(iban)
    .bind(ledger)
    .bind(description)
    .fetch_one(pool)
    .await
    .expect("compte bancaire")
}

async fn monter(pool: &MySqlPool) -> Montage {
    let s = seed_accounting_company(pool).await.expect("seed");
    let ledger_banque = compte_du_plan(pool, s.company_id, "1020").await;
    let ledger_autre = compte_du_plan(pool, s.company_id, "1030").await;
    let ledger_prestataire = compte_du_plan(pool, s.company_id, "1026").await;
    let banque = compte_bancaire(
        pool,
        s.company_id,
        "UBS",
        Some("CH4431999123000889012"),
        ledger_banque,
        Some("Compte courant"),
    )
    .await;
    let prestataire = compte_bancaire(
        pool,
        s.company_id,
        "Stripe",
        Some("CH5604835012345678009"),
        ledger_prestataire,
        None,
    )
    .await;
    sqlx::query(
        "UPDATE bank_accounts SET provider = 'stripe', provider_account = 'Stripe boutique' \
         WHERE id = ?",
    )
    .bind(prestataire)
    .execute(pool)
    .await
    .expect("prestataire");
    Montage {
        pool: pool.clone(),
        s,
        ledger_banque,
        prestataire,
        banque,
        ledger_autre,
        imports: HashMap::new(),
        numero: 0,
    }
}

impl Montage {
    async fn import_de(&mut self, bank_account_id: i64) -> i64 {
        if let Some(i) = self.imports.get(&bank_account_id) {
            return *i;
        }
        let hash = format!("{:0>64}", bank_account_id);
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
             source_format, period_from, period_to, transaction_count, imported_by_user_id) \
             VALUES (?, ?, 'releve.xml', ?, 'camt053_v04', '2026-01-01', '2026-12-31', 0, ?) \
             RETURNING id",
        )
        .bind(self.s.company_id)
        .bind(bank_account_id)
        .bind(hash)
        .bind(self.s.admin_user_id)
        .fetch_one(&self.pool)
        .await
        .expect("import");
        self.imports.insert(bank_account_id, id);
        id
    }

    /// Une transaction `pending` sur `bank_account_id` : date comptable
    /// `booking`, date de valeur `valeur`.
    async fn transaction(
        &mut self,
        bank_account_id: i64,
        booking: NaiveDate,
        valeur: NaiveDate,
        montant: Decimal,
        devise: &str,
    ) -> i64 {
        let import = self.import_de(bank_account_id).await;
        sqlx::query_scalar(
            "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, \
             booking_date, value_date, amount, currency, details) \
             VALUES (?, ?, ?, ?, ?, ?, ?, 'Virement') RETURNING id",
        )
        .bind(self.s.company_id)
        .bind(import)
        .bind(bank_account_id)
        .bind(booking)
        .bind(valeur)
        .bind(montant)
        .bind(devise)
        .fetch_one(&self.pool)
        .await
        .expect("transaction")
    }

    async fn ecriture(&mut self, date: NaiveDate) -> (i64, i64) {
        self.numero += 1;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
             journal, description) VALUES (?, ?, ?, ?, 'Banque', 'Encaissement') RETURNING id",
        )
        .bind(self.s.company_id)
        .bind(self.s.fiscal_year_id)
        .bind(self.numero)
        .bind(date)
        .fetch_one(&self.pool)
        .await
        .expect("écriture");
        (id, self.numero)
    }

    async fn lier(&self, transaction: i64, ecriture: i64) {
        sqlx::query(
            "UPDATE bank_transactions SET matched_entry_id = ?, status = 'reconciled' \
             WHERE id = ?",
        )
        .bind(ecriture)
        .bind(transaction)
        .execute(&self.pool)
        .await
        .expect("lien");
    }

    /// Une réception `+montant` CHF sur la banque, datée `le`, rapprochée d'une
    /// écriture vivante qui ne sert qu'à elle : (transaction, écriture, numéro).
    async fn reception(&mut self, le: NaiveDate, montant: Decimal) -> (i64, i64, i64) {
        let t = self.transaction(self.banque, le, le, montant, "CHF").await;
        let (e, n) = self.ecriture(le).await;
        self.lier(t, e).await;
        (t, e, n)
    }

    /// La proposition : `-100.00` CHF au 18 juin, qui débite la banque.
    async fn proposition(&mut self) -> DebitedProposal {
        self.proposition_de(dec!(100.00)).await
    }

    /// La proposition de `-montant` CHF au 18 juin, qui débite la banque.
    async fn proposition_de(&mut self, montant: Decimal) -> DebitedProposal {
        let t = self
            .transaction(self.prestataire, jour(6, 18), jour(6, 18), -montant, "CHF")
            .await;
        DebitedProposal {
            bank_transaction_id: t,
            booking_date: jour(6, 18),
            amount: -montant,
            currency: "CHF".into(),
            ledger_account_id: self.ledger_banque,
        }
    }

    async fn lire(&self, p: &DebitedProposal) -> Option<ReceivedElsewhere> {
        self.lire_pour(self.s.company_id, std::slice::from_ref(p))
            .await
            .remove(&p.bank_transaction_id)
    }

    async fn lire_pour(
        &self,
        company_id: i64,
        ps: &[DebitedProposal],
    ) -> HashMap<i64, ReceivedElsewhere> {
        let mut conn = self.pool.acquire().await.expect("connexion");
        received_elsewhere_for_page(&mut conn, company_id, self.prestataire, ps)
            .await
            .expect("lecture")
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_reception_a_trois_jours_est_rendue_avec_ses_champs(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    let (t, e, n) = m.reception(jour(6, 21), dec!(100.00)).await;
    let r = m.lire(&p).await.expect("la réception est vue");
    assert_eq!(r.bank_transaction_id, t);
    assert_eq!(r.journal_entry_id, e);
    assert_eq!(r.entry_number, n);
    assert_eq!(r.booking_date, jour(6, 21));
    assert_eq!(r.bank_account_id, m.banque);
    assert_eq!(r.bank_account_label, "UBS · Compte courant");
    assert_eq!(r.amount, dec!(100.00));
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_fenetre_est_de_cinq_jours_inclus(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    for (jour_r, attendu, montant) in [
        (jour(6, 12), false, dec!(101.00)), // -6
        (jour(6, 13), true, dec!(102.00)),  // -5
        (jour(6, 23), true, dec!(103.00)),  // +5
        (jour(6, 24), false, dec!(104.00)), // +6
    ] {
        let p = m.proposition_de(montant).await;
        m.reception(jour_r, montant).await;
        assert_eq!(m.lire(&p).await.is_some(), attendu, "réception du {jour_r}");
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_date_comptable_juge_non_la_date_de_valeur(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    // Date comptable hors fenêtre, date de valeur dans la fenêtre : pas de bleu.
    let t = m
        .transaction(m.banque, jour(6, 30), jour(6, 18), dec!(100.00), "CHF")
        .await;
    let (e, _) = m.ecriture(jour(6, 30)).await;
    m.lier(t, e).await;
    assert!(m.lire(&p).await.is_none(), "la date de valeur ne juge pas");
    // L'inverse : date comptable dans la fenêtre, date de valeur lointaine.
    let t2 = m
        .transaction(m.banque, jour(6, 19), jour(9, 1), dec!(100.00), "CHF")
        .await;
    let (e2, _) = m.ecriture(jour(6, 19)).await;
    m.lier(t2, e2).await;
    assert_eq!(m.lire(&p).await.map(|r| r.bank_transaction_id), Some(t2));
}

#[sqlx::test(migrations = "./test-schema")]
async fn signe_devise_et_compte_du_plan_ecartent(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    // Même signe que la proposition (-100) : écarté.
    let t = m
        .transaction(m.banque, jour(6, 18), jour(6, 18), dec!(-100.00), "CHF")
        .await;
    let (e, _) = m.ecriture(jour(6, 18)).await;
    m.lier(t, e).await;
    // Autre montant.
    m.reception(jour(6, 18), dec!(100.01)).await;
    // Autre devise.
    let t = m
        .transaction(m.banque, jour(6, 18), jour(6, 18), dec!(100.00), "EUR")
        .await;
    let (e, _) = m.ecriture(jour(6, 18)).await;
    m.lier(t, e).await;
    // Autre compte du plan.
    let autre = compte_bancaire(
        &pool,
        m.s.company_id,
        "Poste",
        Some("CH9300762011623852957"),
        m.ledger_autre,
        None,
    )
    .await;
    sqlx::query("UPDATE bank_accounts SET iban = 'CH9300762011623852957' WHERE id = ?")
        .bind(autre)
        .execute(&pool)
        .await
        .unwrap();
    let t = m
        .transaction(autre, jour(6, 18), jour(6, 18), dec!(100.00), "CHF")
        .await;
    let (e, _) = m.ecriture(jour(6, 18)).await;
    m.lier(t, e).await;
    assert!(m.lire(&p).await.is_none());
    // Sonde positive : la même chose, bien formée, est vue.
    m.reception(jour(6, 18), dec!(100.00)).await;
    assert!(m.lire(&p).await.is_some());
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_compte_de_la_proposition_n_est_pas_une_reception(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    // Une transaction de +100 sur le compte du prestataire lui-même, dont le
    // compte du plan est le sien : ni « autre compte », ni le plan débité.
    let t = m
        .transaction(m.prestataire, jour(6, 18), jour(6, 18), dec!(100.00), "CHF")
        .await;
    let (e, _) = m.ecriture(jour(6, 18)).await;
    m.lier(t, e).await;
    assert!(m.lire(&p).await.is_none());
    // Même quand le compte du plan débité est celui du prestataire, la
    // transaction du compte de la proposition ne compte pas.
    let ledger_prestataire: i64 =
        sqlx::query_scalar("SELECT journal_account_id FROM bank_accounts WHERE id = ?")
            .bind(m.prestataire)
            .fetch_one(&pool)
            .await
            .unwrap();
    let q = DebitedProposal {
        ledger_account_id: ledger_prestataire,
        ..p
    };
    assert!(m.lire(&q).await.is_none());
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_ecriture_a_deux_liens_n_est_pas_une_reception(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    let (t, e, _) = m.reception(jour(6, 18), dec!(100.00)).await;
    assert!(m.lire(&p).await.is_some());
    // L'autre côté d'un virement : une seconde transaction liée à la même
    // écriture.
    let autre = m
        .transaction(
            m.prestataire,
            jour(6, 18),
            jour(6, 18),
            dec!(-100.00),
            "CHF",
        )
        .await;
    m.lier(autre, e).await;
    assert!(m.lire(&p).await.is_none(), "écriture liée deux fois ({t})");
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_ecriture_contre_passee_ou_une_contre_passation_ne_compte_pas(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    let (_, e, _) = m.reception(jour(6, 18), dec!(100.00)).await;
    assert!(m.lire(&p).await.is_some());
    // Contre-passée : une écriture dont `reverses_entry_id` est `e`.
    let (rev, _) = m.ecriture(jour(6, 19)).await;
    sqlx::query("UPDATE journal_entries SET reverses_entry_id = ? WHERE id = ?")
        .bind(e)
        .bind(rev)
        .execute(&pool)
        .await
        .unwrap();
    assert!(m.lire(&p).await.is_none(), "écriture contre-passée");
    // La contre-passation elle-même, rapprochée d'une réception : écartée.
    let t = m
        .transaction(m.banque, jour(6, 18), jour(6, 18), dec!(100.00), "CHF")
        .await;
    m.lier(t, rev).await;
    assert!(m.lire(&p).await.is_none(), "contre-passation");
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_reception_pending_ne_compte_pas(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    m.transaction(m.banque, jour(6, 18), jour(6, 18), dec!(100.00), "CHF")
        .await;
    assert!(m.lire(&p).await.is_none());
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_premiere_candidate_est_la_plus_proche_puis_la_plus_petite(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    let (loin, _, _) = m.reception(jour(6, 22), dec!(100.00)).await;
    let (proche_a, _, _) = m.reception(jour(6, 17), dec!(100.00)).await;
    let (proche_b, _, _) = m.reception(jour(6, 19), dec!(100.00)).await;
    assert!(loin != proche_a && proche_a < proche_b);
    // À égalité de jours d'écart (17 et 19), le plus petit identifiant.
    assert_eq!(
        m.lire(&p).await.map(|r| r.bank_transaction_id),
        Some(proche_a)
    );
    // Une plus proche encore passe devant.
    let (exacte, _, _) = m.reception(jour(6, 18), dec!(100.00)).await;
    assert_eq!(
        m.lire(&p).await.map(|r| r.bank_transaction_id),
        Some(exacte)
    );
}

/// La réception d'une **autre société** ne compte pas : un cas par table, dont
/// l'une des trois lignes change de société à la fois, puis revient.
#[sqlx::test(migrations = "./test-schema")]
async fn la_reception_d_une_autre_societe_ne_compte_pas(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) \
         VALUES ('Autre société', 'Rue 1, 1000 Lausanne', 'Independant', 'FR', 'FR') \
         RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .expect("autre société");
    for table in ["bank_transactions", "bank_accounts", "journal_entries"] {
        let montant = dec!(100.00) + Decimal::from(table.len() as i64);
        let p = m.proposition_de(montant).await;
        let (t, e, _) = m.reception(jour(6, 18), montant).await;
        assert!(m.lire(&p).await.is_some(), "sonde positive ({table})");
        let (sql, id, retour) = match table {
            "bank_transactions" => (
                "UPDATE bank_transactions SET company_id = ? WHERE id = ?",
                t,
                "UPDATE bank_transactions SET company_id = ? WHERE id = ?",
            ),
            "bank_accounts" => (
                "UPDATE bank_accounts SET company_id = ? WHERE id = ?",
                m.banque,
                "UPDATE bank_accounts SET company_id = ? WHERE id = ?",
            ),
            _ => (
                "UPDATE journal_entries SET company_id = ? WHERE id = ?",
                e,
                "UPDATE journal_entries SET company_id = ? WHERE id = ?",
            ),
        };
        // Une connexion, les clés étrangères suspendues le temps du geste.
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(autre)
            .bind(id)
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert!(
            m.lire(&p).await.is_none(),
            "la réception de l'autre société ({table}) ne doit pas compter"
        );
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(retour))
            .bind(m.s.company_id)
            .bind(id)
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert!(m.lire(&p).await.is_some(), "retour à la société ({table})");
    }
    // Deux jeux de lignes d'une autre société, déplacées **ensemble** :
    // - la transaction et son écriture, le compte restant à la société lue : seul
    //   le filtre `r.company_id = ?` les écarte (l'écriture suit la transaction,
    //   le compte a été filtré à part) ;
    // - les trois : seul le filtre de société des comptes les écarte.
    for (jeu, tables) in [
        (
            "transaction et écriture",
            vec!["bank_transactions", "journal_entries"],
        ),
        (
            "les trois",
            vec!["bank_transactions", "bank_accounts", "journal_entries"],
        ),
    ] {
        let montant = dec!(333.00) + Decimal::from(tables.len() as i64);
        let p = m.proposition_de(montant).await;
        let (t, e, _) = m.reception(jour(6, 18), montant).await;
        assert!(m.lire(&p).await.is_some(), "sonde positive ({jeu})");
        let ligne = |table: &str| match table {
            "bank_transactions" => t,
            "bank_accounts" => m.banque,
            _ => e,
        };
        for (societe, attendu) in [(autre, false), (m.s.company_id, true)] {
            let mut tx = pool.begin().await.unwrap();
            sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
                .execute(&mut *tx)
                .await
                .unwrap();
            for table in &tables {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "UPDATE {table} SET company_id = ? WHERE id = ?"
                )))
                .bind(societe)
                .bind(ligne(table))
                .execute(&mut *tx)
                .await
                .unwrap();
            }
            tx.commit().await.unwrap();
            assert_eq!(
                m.lire(&p).await.is_some(),
                attendu,
                "{jeu} dans la société {societe}"
            );
        }
    }
}

/// Une page à **deux comptes du plan** : chaque proposition ne voit que la
/// réception d'un compte bancaire lié à **son** compte du plan, jamais celle
/// d'un compte lié à l'autre (revue P2, L4 : le filtre Rust par compte du plan
/// ne se voit que sur une page qui les mêle).
#[sqlx::test(migrations = "./test-schema")]
async fn une_page_a_deux_comptes_du_plan_ne_les_melange_pas(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let poste = compte_bancaire(
        &pool,
        m.s.company_id,
        "Poste",
        Some("CH9300762011623852957"),
        m.ledger_autre,
        None,
    )
    .await;
    // P1 (100.00) débite la banque ; P2 (77.00) débite l'autre compte du plan.
    let p1 = m.proposition_de(dec!(100.00)).await;
    let t2 = m
        .transaction(m.prestataire, jour(6, 18), jour(6, 18), dec!(-77.00), "CHF")
        .await;
    let p2 = DebitedProposal {
        bank_transaction_id: t2,
        booking_date: jour(6, 18),
        amount: dec!(-77.00),
        currency: "CHF".into(),
        ledger_account_id: m.ledger_autre,
    };
    // La réception de 100.00 est sur la Poste (autre compte du plan), celle de
    // 77.00 sur la banque : croisées, aucune ne correspond.
    for (compte, montant) in [(poste, dec!(100.00)), (m.banque, dec!(77.00))] {
        let t = m
            .transaction(compte, jour(6, 19), jour(6, 19), montant, "CHF")
            .await;
        let (e, _) = m.ecriture(jour(6, 19)).await;
        m.lier(t, e).await;
    }
    let table = m.lire_pour(m.s.company_id, &[p1.clone(), p2.clone()]).await;
    assert!(table.is_empty(), "réceptions croisées : {table:?}");
    // Sonde positive : une réception de 77.00 sur la Poste est vue par P2.
    let t = m
        .transaction(poste, jour(6, 20), jour(6, 20), dec!(77.00), "CHF")
        .await;
    let (e, _) = m.ecriture(jour(6, 20)).await;
    m.lier(t, e).await;
    let table = m.lire_pour(m.s.company_id, &[p1, p2]).await;
    assert_eq!(table.len(), 1, "{table:?}");
    assert_eq!(table[&t2].bank_transaction_id, t);
    assert_eq!(table[&t2].bank_account_id, poste);
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_lecture_par_page_plusieurs_propositions(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p1 = m.proposition().await;
    let t2 = m
        .transaction(
            m.prestataire,
            jour(7, 10),
            jour(7, 10),
            dec!(-250.50),
            "CHF",
        )
        .await;
    let p2 = DebitedProposal {
        bank_transaction_id: t2,
        booking_date: jour(7, 10),
        amount: dec!(-250.50),
        currency: "CHF".into(),
        ledger_account_id: m.ledger_banque,
    };
    let t3 = m
        .transaction(m.prestataire, jour(8, 1), jour(8, 1), dec!(-10.00), "CHF")
        .await;
    let p3 = DebitedProposal {
        bank_transaction_id: t3,
        booking_date: jour(8, 1),
        amount: dec!(-10.00),
        currency: "CHF".into(),
        ledger_account_id: m.ledger_banque,
    };
    let (r1, _, _) = m.reception(jour(6, 19), dec!(100.00)).await;
    let (r2, _, _) = m.reception(jour(7, 8), dec!(250.50)).await;
    let table = m
        .lire_pour(m.s.company_id, &[p1.clone(), p2.clone(), p3.clone()])
        .await;
    assert_eq!(table.len(), 2);
    assert_eq!(table[&p1.bank_transaction_id].bank_transaction_id, r1);
    assert_eq!(table[&p2.bank_transaction_id].bank_transaction_id, r2);
    assert!(!table.contains_key(&p3.bank_transaction_id));
    // Une page vide : table vide, aucune lecture.
    assert!(m.lire_pour(m.s.company_id, &[]).await.is_empty());
}

/// AC3 — une réception qui a **réglé une facture client** (règlement par
/// virement sur la banque de la réception) compte aussi : aucune exclusion de
/// règlement (`ENTRY_NOT_REVERSED_NOR_SETTLEMENT` n'est pas réutilisé).
/// Fixture simplifiée : la facture porte l'écriture de la réception comme
/// écriture de vente, ce qui n'est pas réaliste mais sans effet, la lecture
/// ignorant les factures ; le règlement groupé (plusieurs factures, une
/// écriture) n'est pas joué à part.
#[sqlx::test(migrations = "./test-schema")]
async fn une_reception_qui_a_regle_une_facture_compte_aussi(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let p = m.proposition().await;
    let (_, e, _) = m.reception(jour(6, 19), dec!(100.00)).await;
    let contact: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Cliente', TRUE, FALSE) RETURNING id",
    )
    .bind(m.s.company_id)
    .fetch_one(&pool)
    .await
    .expect("contact");
    let facture: i64 = sqlx::query_scalar(
        "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, due_date, \
         total_amount, journal_entry_id) VALUES (?, ?, 'F-1', 'validated', ?, ?, 100.00, ?) \
         RETURNING id",
    )
    .bind(m.s.company_id)
    .bind(contact)
    .bind(jour(6, 1))
    .bind(jour(6, 30))
    .bind(e)
    .fetch_one(&pool)
    .await
    .expect("facture");
    sqlx::query(
        "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, amount, \
         settled_on, settlement_type, settlement_bank_account_id) \
         VALUES (?, ?, ?, 100.00, ?, 'bank_transfer', ?)",
    )
    .bind(m.s.company_id)
    .bind(facture)
    .bind(e)
    .bind(jour(6, 19))
    .bind(m.banque)
    .execute(&pool)
    .await
    .expect("règlement");
    assert!(
        m.lire(&p).await.is_some(),
        "la réception qui a réglé une facture est signalée"
    );
}

/// Le garde défensif de la lecture : une proposition qui **crédite** (montant
/// positif) n'a aucune réception à chercher, même si une réception du montant
/// opposé existe (revue P1, L5).
#[sqlx::test(migrations = "./test-schema")]
async fn une_proposition_qui_credite_ne_cherche_rien(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    // Une « réception » de −100.00 que chercherait un crédit de +100.00.
    let t = m
        .transaction(m.banque, jour(6, 18), jour(6, 18), dec!(-100.00), "CHF")
        .await;
    let (e, _) = m.ecriture(jour(6, 18)).await;
    m.lier(t, e).await;
    let credit = DebitedProposal {
        bank_transaction_id: m
            .transaction(m.prestataire, jour(6, 18), jour(6, 18), dec!(100.00), "CHF")
            .await,
        booking_date: jour(6, 18),
        amount: dec!(100.00),
        currency: "CHF".into(),
        ledger_account_id: m.ledger_banque,
    };
    assert!(m.lire(&credit).await.is_none(), "un crédit ne cherche rien");
}

/// AC12 — mesure (non exécutée par défaut) : 500 propositions contre 30 000
/// réceptions, la lecture du bleu et `posted_elsewhere_for_page`. Lancer avec
/// `--run-ignored only` ; les durées vont à la sortie d'erreur.
#[sqlx::test(migrations = "./test-schema")]
#[ignore = "mesure de l'AC12, à lancer à la main"]
async fn mesure_500_propositions_contre_posted_elsewhere(pool: MySqlPool) {
    use kesh_db::repositories::{
        bank_transactions, reconciliation_link::posted_elsewhere_for_page,
    };
    let mut m = monter(&pool).await;
    let n = 30_000_i64;
    // 30 000 réceptions rapprochées sur la banque, étalées sur 300 jours.
    let import = m.import_de(m.banque).await;
    sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) \
         SELECT ?, ?, 100000 + seq, DATE_ADD('2026-01-01', INTERVAL seq % 300 DAY), 'Banque', 'x' \
         FROM seq_1_to_30000",
    )
    .bind(m.s.company_id)
    .bind(m.s.fiscal_year_id)
    .execute(&pool)
    .await
    .expect("écritures");
    sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         value_date, amount, currency, details, status, matched_entry_id) \
         SELECT ?, ?, ?, DATE_ADD('2026-01-01', INTERVAL seq % 300 DAY), \
                DATE_ADD('2026-01-01', INTERVAL seq % 300 DAY), (seq % 2000) + 0.5, 'CHF', 'v', \
                'reconciled', \
                (SELECT id FROM journal_entries WHERE company_id = ? AND entry_number = 100000 + seq) \
         FROM seq_1_to_30000",
    )
    .bind(m.s.company_id)
    .bind(import)
    .bind(m.banque)
    .bind(m.s.company_id)
    .execute(&pool)
    .await
    .expect("réceptions");
    // 500 propositions pending sur le compte du prestataire, au 18 juin.
    let mut ps = Vec::new();
    for i in 0..500 {
        let montant = Decimal::from(i) + dec!(0.5);
        ps.push(m.proposition_de(montant).await);
    }
    let import_p = m.import_de(m.prestataire).await;
    let txs = bank_transactions::list_by_import(&pool, m.s.company_id, import_p)
        .await
        .expect("transactions");
    let t0 = std::time::Instant::now();
    let mut conn = pool.acquire().await.expect("connexion");
    let bleu = received_elsewhere_for_page(&mut conn, m.s.company_id, m.prestataire, &ps)
        .await
        .expect("bleu");
    let d_bleu = t0.elapsed();
    let t1 = std::time::Instant::now();
    let deja = posted_elsewhere_for_page(
        &pool,
        m.s.company_id,
        m.prestataire,
        m.ledger_banque,
        "CHF",
        &txs,
    )
    .await
    .expect("posted_elsewhere");
    let d_deja = t1.elapsed();
    eprintln!(
        "MESURE AC12 : {n} réceptions, 500 propositions : bleu {d_bleu:?} ({} trouvées), \
         posted_elsewhere_for_page {d_deja:?} ({} trouvées)",
        bleu.len(),
        deja.elsewhere.len()
    );
}
