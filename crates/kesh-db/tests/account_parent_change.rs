//! Correctif `fix-api-parent-compte` — le parent d'un compte se change par
//! `accounts::update` (`AccountUpdate::parent`, trois états) : les contrôles
//! de la création, le refus d'un cycle, la postabilité du nouveau parent,
//! l'audit, et la course qui fermerait un cycle par un ancêtre.

use kesh_db::entities::Acteur;
use std::time::Duration;

use kesh_db::entities::account::{
    Account, AccountType, AccountUpdate, CurrencyChange, NewAccount, OwnFxAccounts,
    OwnFxAccountsChange, ParentChange,
};
use kesh_db::errors::{DbError, FxAccountField, FxAccountReason};
use kesh_db::repositories::accounts;
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company,
};
use sqlx::MySqlPool;

#[path = "support/installations_atteintes.rs"]
mod installations_atteintes;

const ATTENTE: Duration = Duration::from_secs(20);

/// Un compte créé par le dépôt, racine ou sous `parent`.
async fn compte(pool: &MySqlPool, s: &SeededCompany, numero: &str, parent: Option<i64>) -> i64 {
    accounts::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewAccount::new(
            s.company_id,
            numero,
            format!("Compte {numero}"),
            AccountType::Asset,
            parent,
        ),
    )
    .await
    .unwrap()
    .id
}

async fn lire(pool: &MySqlPool, id: i64) -> Account {
    accounts::find_by_id(pool, id).await.unwrap().unwrap()
}

/// Le `PUT` qui renvoie le compte tel quel, avec le changement de parent donné.
async fn ranger(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
    parent: ParentChange,
) -> Result<Account, DbError> {
    let a = lire(pool, id).await;
    accounts::update(
        pool,
        id,
        a.version,
        Acteur::utilisateur(s.admin_user_id),
        AccountUpdate {
            name: a.name.clone(),
            account_type: a.account_type,
            role: a.role,
            postable: a.postable,
            currency: CurrencyChange::Unchanged,
            own_fx_accounts: OwnFxAccountsChange::Unchanged,
            parent,
            mirror: kesh_db::entities::MirrorChange::Unchanged,
            default_vat_code: Default::default(),
        },
        false,
    )
    .await
}

/// Une écriture CHF sur `compte` contre la caisse, en SQL direct.
async fn ligne(pool: &MySqlPool, s: &SeededCompany, compte: i64) {
    let numero: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(entry_number), 0) + 1 FROM journal_entries WHERE company_id = ?",
    )
    .bind(s.company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let je: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
         VALUES (?, ?, ?, '2026-06-01', 'Banque', 'test') RETURNING id",
    )
    .bind(s.company_id)
    .bind(s.fiscal_year_id)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap();
    for (ordre, (id, debit, credit)) in [(compte, 10, 0), (s.accounts["1000"], 0, 10)]
        .into_iter()
        .enumerate()
    {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(je)
        .bind(id)
        .bind(ordre as i32 + 1)
        .bind(debit)
        .bind(credit)
        .execute(pool)
        .await
        .unwrap();
    }
}

/// Le nominal : un compte mouvementé se range sous un groupe (qui devient non
/// imputable), le `PUT` est audité avec le parent avant et après, puis le
/// compte redevient racine ; l'ancien parent garde son état ; renvoyer le
/// parent en place est un no-op.
#[sqlx::test(migrations = "./test-schema")]
async fn ranger_puis_detacher_un_compte_mouvemente(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let banque = s.accounts["1100"];
    ligne(&pool, &s, banque).await;
    let groupe = compte(&pool, &s, "10", None).await;
    assert!(lire(&pool, groupe).await.postable);
    let avant = lire(&pool, banque).await;

    let apres = ranger(&pool, &s, banque, ParentChange::Under(groupe))
        .await
        .unwrap();
    assert_eq!(apres.parent_id, Some(groupe));
    assert_eq!(apres.version, avant.version + 1);
    assert_eq!(
        apres.postable, avant.postable,
        "le compte déplacé garde sa postabilité"
    );
    let g = lire(&pool, groupe).await;
    assert!(
        !g.postable,
        "le nouveau parent devient un compte de regroupement"
    );
    assert_eq!(g.version, 1, "sans bump de version, comme à la création");

    let details: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log \
         WHERE action = 'account.updated' AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(banque)
    .fetch_one(&pool)
    .await
    .unwrap();
    let details: serde_json::Value = serde_json::from_str(&details).unwrap();
    assert_eq!(details["before"]["parentId"], serde_json::Value::Null);
    assert_eq!(details["after"]["parentId"], groupe);

    // Le parent en place : no-op, pas de version, pas d'audit.
    let meme = ranger(&pool, &s, banque, ParentChange::Under(groupe))
        .await
        .unwrap();
    assert_eq!(meme.version, apres.version);
    let inchange = ranger(&pool, &s, banque, ParentChange::Unchanged)
        .await
        .unwrap();
    assert_eq!(inchange.parent_id, Some(groupe));
    assert_eq!(inchange.version, apres.version);

    // Racine ; l'ancien parent reste non imputable (comme après l'archivage
    // de son dernier sous-compte).
    let racine = ranger(&pool, &s, banque, ParentChange::Root).await.unwrap();
    assert_eq!(racine.parent_id, None);
    assert!(!lire(&pool, groupe).await.postable);

    // Les écritures du compte n'ont pas bougé.
    let lignes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_lines WHERE account_id = ?")
            .bind(banque)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(lignes, 1);
}

/// Le cycle : le compte lui-même, son enfant, son petit-enfant ; rien n'est
/// écrit.
#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_ne_se_range_pas_sous_lui_meme(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = compte(&pool, &s, "10", None).await;
    let b = compte(&pool, &s, "100", Some(a)).await;
    let c = compte(&pool, &s, "1001", Some(b)).await;
    for (cible, numero) in [(a, "10"), (b, "100"), (c, "1001")] {
        match ranger(&pool, &s, a, ParentChange::Under(cible)).await {
            Err(DbError::AccountParentCycle { parent_number }) => {
                assert_eq!(parent_number, numero)
            }
            autre => panic!("cycle attendu sous {numero}, obtenu {autre:?}"),
        }
    }
    assert_eq!(lire(&pool, a).await.parent_id, None);
    assert_eq!(lire(&pool, a).await.version, 1);
    // Un déplacement voisin, sans cycle, passe : le petit-enfant remonte sous
    // la racine.
    let c2 = ranger(&pool, &s, c, ParentChange::Under(a)).await.unwrap();
    assert_eq!(c2.parent_id, Some(a));
}

/// Les contrôles de la création : parent d'une autre société, archivé.
#[sqlx::test(migrations = "./test-schema")]
async fn parent_etranger_ou_archive_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = compte(&pool, &s, "10", None).await;
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger: i64 = sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '20', 'Étranger', 'Asset') RETURNING id",
    )
    .bind(autre)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(matches!(
        ranger(&pool, &s, a, ParentChange::Under(etranger)).await,
        Err(DbError::AccountParentNotFound)
    ));

    let archive = compte(&pool, &s, "19", None).await;
    accounts::archive(&pool, archive, 1, Acteur::utilisateur(s.admin_user_id))
        .await
        .unwrap();
    match ranger(&pool, &s, a, ParentChange::Under(archive)).await {
        Err(DbError::AccountParentArchived { parent_number }) => assert_eq!(parent_number, "19"),
        autre => panic!("parent archivé attendu, obtenu {autre:?}"),
    }
    assert_eq!(lire(&pool, a).await.parent_id, None);
}

/// Les contrôles de devise de la création : un compte de différence de change
/// de la société ne reçoit pas de sous-compte ; un compte en devise mouvementé
/// non plus ; et un compte ne se range pas sous l'un de ses comptes propres.
#[sqlx::test(migrations = "./test-schema")]
async fn parent_de_change_ou_en_devise_mouvemente_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let gain = compte(&pool, &s, "6950", None).await;
    let perte = compte(&pool, &s, "6960", None).await;
    let transit = compte(&pool, &s, "1090", None).await;
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(gain)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET account_type = 'Expense' WHERE id = ?")
        .bind(perte)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(gain)
    .bind(perte)
    .bind(transit)
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let a = compte(&pool, &s, "1050", None).await;

    for designe in [gain, perte, transit] {
        assert!(
            matches!(
                ranger(&pool, &s, a, ParentChange::Under(designe)).await,
                Err(DbError::AccountIsFxDifferenceAccount { .. })
            ),
            "compte de différence {designe}"
        );
    }

    // Un compte d'actif en devise qui porte une ligne.
    let usd = compte(&pool, &s, "1021", None).await;
    ligne(&pool, &s, usd).await;
    sqlx::query("UPDATE accounts SET currency = 'USD' WHERE id = ?")
        .bind(usd)
        .execute(&pool)
        .await
        .unwrap();
    assert!(matches!(
        ranger(&pool, &s, a, ParentChange::Under(usd)).await,
        Err(DbError::AccountForeignParentHasEntries { .. })
    ));

    // Un compte en devise dont les comptes propres sont `g` et `p` ne se range
    // pas sous `g` : `g` deviendrait non imputable.
    let g = compte(&pool, &s, "6951", None).await;
    let p = compte(&pool, &s, "6961", None).await;
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(g)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET account_type = 'Expense' WHERE id = ?")
        .bind(p)
        .execute(&pool)
        .await
        .unwrap();
    let eur = lire(&pool, compte(&pool, &s, "1022", None).await).await;
    let eur = accounts::update(
        &pool,
        eur.id,
        eur.version,
        Acteur::utilisateur(s.admin_user_id),
        AccountUpdate {
            name: eur.name.clone(),
            account_type: eur.account_type,
            role: None,
            postable: true,
            currency: CurrencyChange::Foreign("EUR".into()),
            own_fx_accounts: OwnFxAccountsChange::Own(OwnFxAccounts { gain: g, loss: p }),
            parent: ParentChange::Unchanged,
            mirror: kesh_db::entities::MirrorChange::Unchanged,
            default_vat_code: Default::default(),
        },
        false,
    )
    .await
    .unwrap();
    // Sous l'un de ses comptes propres qu'il garde : `g` deviendrait non
    // imputable — jugé sur l'état après le `PUT` (revue P1-4).
    match ranger(&pool, &s, eur.id, ParentChange::Under(g)).await {
        Err(DbError::FxAccountInvalid {
            field: FxAccountField::Gain,
            reason: FxAccountReason::NotPostable,
            holder_account_id,
        }) => assert_eq!(holder_account_id, Some(eur.id)),
        autre => panic!("FX_ACCOUNT_INVALID notPostable attendu, obtenu {autre:?}"),
    }
    // Sous l'un des comptes propres que le même `PUT` lui donne : `g2`, encore
    // désigné par personne, deviendrait non imputable.
    let g2 = compte(&pool, &s, "6952", None).await;
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(g2)
        .execute(&pool)
        .await
        .unwrap();
    let res = accounts::update(
        &pool,
        eur.id,
        eur.version,
        Acteur::utilisateur(s.admin_user_id),
        AccountUpdate {
            name: eur.name.clone(),
            account_type: eur.account_type,
            role: None,
            postable: true,
            currency: CurrencyChange::Unchanged,
            own_fx_accounts: OwnFxAccountsChange::Own(OwnFxAccounts { gain: g2, loss: p }),
            parent: ParentChange::Under(g2),
            mirror: kesh_db::entities::MirrorChange::Unchanged,
            default_vat_code: Default::default(),
        },
        false,
    )
    .await;
    match res {
        Err(DbError::FxAccountInvalid {
            field: FxAccountField::Gain,
            reason: FxAccountReason::NotPostable,
            holder_account_id,
        }) => assert_eq!(holder_account_id, Some(eur.id)),
        autre => panic!("FX_ACCOUNT_INVALID notPostable attendu, obtenu {autre:?}"),
    }
    assert_eq!(lire(&pool, a).await.parent_id, None);
    assert_eq!(lire(&pool, eur.id).await.parent_id, None);
}

/// Revue P1-4 : le même `PUT` qui retire à `eur` son compte propre `g` peut le
/// ranger sous `g` — après le geste, `g` n'est plus désigné par personne. Mais
/// un compte que d'**autres** comptes désignent reste refusé.
#[sqlx::test(migrations = "./test-schema")]
async fn sous_son_ancien_compte_propre_retire_dans_le_meme_put(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let mut ids = Vec::new();
    for (numero, type_) in [
        ("6951", "Revenue"),
        ("6961", "Expense"),
        ("6952", "Revenue"),
    ] {
        let id = compte(&pool, &s, numero, None).await;
        sqlx::query("UPDATE accounts SET account_type = ? WHERE id = ?")
            .bind(type_)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        ids.push(id);
    }
    let (g, p, g2) = (ids[0], ids[1], ids[2]);

    // Le `PUT` d'un compte : devise, comptes propres `(gain, p)`, parent.
    async fn poser(
        pool: &MySqlPool,
        s: &SeededCompany,
        id: i64,
        currency: CurrencyChange,
        gain: i64,
        loss: i64,
        parent: ParentChange,
    ) -> Result<Account, DbError> {
        let a = lire(pool, id).await;
        accounts::update(
            pool,
            id,
            a.version,
            Acteur::utilisateur(s.admin_user_id),
            AccountUpdate {
                name: a.name.clone(),
                account_type: a.account_type,
                role: None,
                postable: true,
                currency,
                own_fx_accounts: OwnFxAccountsChange::Own(OwnFxAccounts { gain, loss }),
                parent,
                mirror: kesh_db::entities::MirrorChange::Unchanged,
                default_vat_code: Default::default(),
            },
            false,
        )
        .await
    }
    let eur_ = CurrencyChange::Foreign("EUR".into());
    let mut en_devise = Vec::new();
    for (numero, gain) in [("1022", g), ("1023", g2), ("1024", g2)] {
        let id = compte(&pool, &s, numero, None).await;
        poser(
            &pool,
            &s,
            id,
            eur_.clone(),
            gain,
            p,
            ParentChange::Unchanged,
        )
        .await
        .unwrap();
        en_devise.push(id);
    }
    // `en_devise[1]` (compte 1023, en EUR) n'est pas nommé : il ne sert qu'à
    // désigner `g2`, comme `eur` après le `PUT` ci-dessous.
    let (eur, eur2) = (en_devise[0], en_devise[2]);

    // Seul `eur` désigne `g`, et ce `PUT` le lui retire : accepté.
    let apres = poser(
        &pool,
        &s,
        eur,
        CurrencyChange::Unchanged,
        g2,
        p,
        ParentChange::Under(g),
    )
    .await
    .unwrap();
    assert_eq!(apres.parent_id, Some(g));
    assert_eq!(apres.fx_gain_account_id, Some(g2));
    assert!(!lire(&pool, g).await.postable);

    // `g2` est désigné par le compte 1023, par `eur` (après le `PUT` ci-dessus) et
    // par `eur2` lui-même : `eur2` ne se range pas dessous.
    match poser(
        &pool,
        &s,
        eur2,
        CurrencyChange::Unchanged,
        g2,
        p,
        ParentChange::Under(g2),
    )
    .await
    {
        Err(DbError::AccountIsFxDifferenceAccount { .. }) => {}
        autre => panic!("ACCOUNT_IS_FX_DIFFERENCE_ACCOUNT attendu, obtenu {autre:?}"),
    }
    assert_eq!(lire(&pool, eur2).await.parent_id, None);
}

/// Revue P1-2 (décision du responsable de l'epic) : un parent qui porte des écritures, même en
/// CHF, est refusé ; le même compte, sans écriture, est accepté.
#[sqlx::test(migrations = "./test-schema")]
async fn parent_mouvemente_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = compte(&pool, &s, "1050", None).await;
    let vierge = compte(&pool, &s, "10", None).await;
    let mouvemente = compte(&pool, &s, "11", None).await;
    ligne(&pool, &s, mouvemente).await;
    match ranger(&pool, &s, a, ParentChange::Under(mouvemente)).await {
        Err(DbError::AccountParentHasEntries {
            parent_account_id,
            parent_number,
            reactivated_number: None,
        }) => {
            assert_eq!(parent_account_id, mouvemente);
            assert_eq!(parent_number, "11");
        }
        autre => panic!("ACCOUNT_PARENT_HAS_ENTRIES attendu, obtenu {autre:?}"),
    }
    let m = lire(&pool, mouvemente).await;
    assert!(m.postable, "le parent refusé reste imputable");
    assert_eq!(lire(&pool, a).await.parent_id, None);
    // La sonde : le parent sans écriture passe.
    let ok = ranger(&pool, &s, a, ParentChange::Under(vierge))
        .await
        .unwrap();
    assert_eq!(ok.parent_id, Some(vierge));
}

/// La course : `D` est sous `B`, `A` sous `C`. Une transaction non commitée
/// range `C` sous `D` ; pendant ce temps, on range `B` sous `A`. Le cycle
/// `B → A → C → D → B` ne se voit qu'en relisant l'ancêtre `C` **sous
/// verrou** : le `PUT` attend la transaction, puis voit sa modification et
/// refuse. Une lecture simple de l'ancêtre (instantané pris avant le commit)
/// laisserait passer le cycle.
#[sqlx::test(migrations = "./test-schema")]
async fn course_un_cycle_ferme_par_un_ancetre_concurrent_est_vu(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let b = compte(&pool, &s, "10", None).await;
    let d = compte(&pool, &s, "100", Some(b)).await;
    let c = compte(&pool, &s, "20", None).await;
    let a = compte(&pool, &s, "200", Some(c)).await;

    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE accounts SET parent_id = ? WHERE id = ?")
        .bind(d)
        .bind(c)
        .execute(&mut *tx)
        .await
        .unwrap();

    let (pool_b, s_b) = (pool.clone(), s.clone());
    let deplacement =
        tokio::spawn(async move { ranger(&pool_b, &s_b, b, ParentChange::Under(a)).await });
    assert!(
        attendre_une_requete_en_cours(
            &pool,
            &["SELECT parent_id FROM accounts", "LOCK IN SHARE MODE"],
            || { deplacement.is_finished() }
        )
        .await,
        "le déplacement doit attendre la relecture verrouillée de l'ancêtre"
    );
    tx.commit().await.unwrap();

    match tokio::time::timeout(ATTENTE, deplacement)
        .await
        .unwrap()
        .unwrap()
    {
        Err(DbError::AccountParentCycle { parent_number }) => assert_eq!(parent_number, "200"),
        autre => panic!("cycle attendu, obtenu {autre:?}"),
    }
    assert_eq!(lire(&pool, b).await.parent_id, None);
}

/// Revue ciblée des correctifs de la revue d'intégration de la PR de l'Epic 46
/// (M-A) : la réactivation passe le parent non imputable ; un parent de bilan en
/// devise qui porte des écritures est refusé, comme à la création —
/// `AccountForeignParentHasEntries` —, le sous-compte reste archivé et le parent
/// imputable. Un parent en CHF mouvementé est refusé aussi depuis #1431 —
/// `AccountParentHasEntries`, qui nomme le sous-compte réactivé.
#[sqlx::test(migrations = "./test-schema")]
async fn reactivation_sous_un_parent_en_devise_mouvemente_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    // L'état atteignable (enfant archivé, parent repassé imputable puis
    // mouvementé), posé en SQL direct.
    let usd = compte(&pool, &s, "1021", None).await;
    let enfant = compte(&pool, &s, "10211", None).await;
    sqlx::query("UPDATE accounts SET parent_id = ?, active = FALSE WHERE id = ?")
        .bind(usd)
        .bind(enfant)
        .execute(&pool)
        .await
        .unwrap();
    ligne(&pool, &s, usd).await;
    sqlx::query("UPDATE accounts SET currency = 'USD' WHERE id = ?")
        .bind(usd)
        .execute(&pool)
        .await
        .unwrap();
    let v = lire(&pool, enfant).await.version;
    let err = accounts::reactivate(
        &pool,
        enfant,
        v,
        Acteur::utilisateur(s.admin_user_id),
        false,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(
            err,
            DbError::AccountForeignParentHasEntries { parent_account_id, .. } if parent_account_id == usd
        ),
        "{err:?}"
    );
    assert!(
        !lire(&pool, enfant).await.active,
        "le sous-compte reste archivé"
    );
    assert!(lire(&pool, usd).await.postable, "rien n'est écrit");

    // En CHF, mouvementé : refusé aussi depuis #1431, le parent reste imputable.
    sqlx::query("UPDATE accounts SET currency = NULL WHERE id = ?")
        .bind(usd)
        .execute(&pool)
        .await
        .unwrap();
    let err = accounts::reactivate(
        &pool,
        enfant,
        v,
        Acteur::utilisateur(s.admin_user_id),
        false,
    )
    .await
    .unwrap_err();
    assert!(
        matches!(
            &err,
            DbError::AccountParentHasEntries { parent_account_id, reactivated_number: Some(n), .. }
                if *parent_account_id == usd && n == "10211"
        ),
        "{err:?}"
    );
    assert!(
        !lire(&pool, enfant).await.active,
        "le sous-compte reste archivé"
    );
    assert!(lire(&pool, usd).await.postable, "rien n'est écrit");
}

// --- Story 94-6 (#1708, D6) — l'ordre des refus de la réactivation quand le parent réunit
// DEUX conditions. Aucun test n'en réunissait deux à la réactivation. Chaque test pose les
// deux conditions et les relit par une requête AVANT `reactivate` (sans quoi il passerait
// avec n'importe quel ordre), puis affirme le code rendu, le sous-compte toujours archivé
// et le parent inchangé. Les paires « change + devise mouvementée » et « désignation de
// facturation + devise mouvementée » sont des états que l'application interdit : angle mort
// assumé (Dev Agent Record de la 94-6).

/// Un compte bancaire lié au compte du plan `compte`, en SQL direct.
async fn banque_liee(pool: &MySqlPool, s: &SeededCompany, compte: i64) {
    sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, journal_account_id) \
         VALUES (?, 'Banque Test', 'CH9300762011623852957', ?)",
    )
    .bind(s.company_id)
    .bind(compte)
    .execute(pool)
    .await
    .unwrap();
}

/// Le compte `parent`, désigné par un compte bancaire : vrai au sens de la requête de montage.
async fn est_lie_a_une_banque(pool: &MySqlPool, parent: i64) -> bool {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM bank_accounts WHERE journal_account_id = ? OR fee_account_id = ?",
    )
    .bind(parent)
    .bind(parent)
    .fetch_one(pool)
    .await
    .unwrap()
        > 0
}

/// Un sous-compte archivé de `parent`, posé en SQL direct (l'état atteignable : le parent
/// est repassé imputable). Rend le sous-compte.
async fn sous_compte_archive(
    pool: &MySqlPool,
    s: &SeededCompany,
    numero: &str,
    parent: i64,
) -> i64 {
    let enfant = compte(pool, s, numero, None).await;
    sqlx::query("UPDATE accounts SET parent_id = ?, active = FALSE WHERE id = ?")
        .bind(parent)
        .bind(enfant)
        .execute(pool)
        .await
        .unwrap();
    enfant
}

/// Réactive `enfant` et rend l'erreur ; le sous-compte reste archivé et le parent inchangé
/// (version, imputabilité) ; si la variante porte `reactivated_number`, c'est le sien.
async fn reactivation_refusee(
    pool: &MySqlPool,
    s: &SeededCompany,
    enfant: i64,
    parent: i64,
) -> DbError {
    let avant = lire(pool, parent).await;
    let v = lire(pool, enfant).await.version;
    let numero = lire(pool, enfant).await.number;
    let err = accounts::reactivate(pool, enfant, v, Acteur::utilisateur(s.admin_user_id), false)
        .await
        .unwrap_err();
    assert!(
        !lire(pool, enfant).await.active,
        "le sous-compte reste archivé"
    );
    let apres = lire(pool, parent).await;
    assert_eq!(
        (apres.postable, apres.version),
        (avant.postable, avant.version),
        "le parent est inchangé"
    );
    match &err {
        DbError::AccountParentBankLinked {
            reactivated_number, ..
        }
        | DbError::AccountParentDesignated {
            reactivated_number, ..
        } => assert_eq!(reactivated_number.as_deref(), Some(numero.as_str())),
        _ => {}
    }
    err
}

/// Paire 1 — change + lien bancaire : le compte de gains de la société est aussi le compte du
/// plan d'un compte bancaire ; la réactivation rend `AccountIsFxDifferenceAccount` (les
/// désignations de change sont jugées avant `refuse_unfit_parent_in_tx`). Mutation M12
/// (`fx_designations_of_in_tx` après `refuse_unfit_parent_in_tx`) : rouge propre à la
/// réactivation, le refus devient `AccountParentBankLinked`.
#[sqlx::test(migrations = "./test-schema")]
async fn reactivation_sous_un_compte_de_change_et_lie_refusee_par_le_change(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let gain = compte(&pool, &s, "6950", None).await;
    sqlx::query("UPDATE accounts SET account_type = 'Revenue' WHERE id = ?")
        .bind(gain)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ? WHERE id = ?",
    )
    .bind(gain)
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    banque_liee(&pool, &s, gain).await;
    let enfant = sous_compte_archive(&pool, &s, "69501", gain).await;
    // Montage : les deux conditions sont posées.
    let designe: Option<i64> =
        sqlx::query_scalar("SELECT fx_gain_account_id FROM companies WHERE id = ?")
            .bind(s.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(designe, Some(gain), "compte de gains désigné");
    assert!(est_lie_a_une_banque(&pool, gain).await, "lié à une banque");

    let err = reactivation_refusee(&pool, &s, enfant, gain).await;
    assert!(
        matches!(&err, DbError::AccountIsFxDifferenceAccount { designation, .. }
            if *designation == kesh_db::errors::FxDesignation::Gain),
        "{err:?}"
    );
}

/// Paire 3 — lien bancaire + désignation de facturation : `AccountParentBankLinked` (le lien
/// est jugé avant la désignation). Test de bout en bout **sans mutation propre** : rouge
/// partagé avec `accounts_parent_guard_e2e.rs` (`ordre_des_refus_lien_bancaire_puis_…`) sous
/// M13 (échange des deux gardes de `refuse_unfit_parent_in_tx`), fonction commune aux trois
/// chemins ; le seul fait propre à la réactivation, qu'elle l'appelle, est prouvé par
/// `account_groups.rs` (`reactivation_sous_un_compte_lie_refusee`).
#[sqlx::test(migrations = "./test-schema")]
async fn reactivation_sous_un_compte_lie_et_designe_refusee_par_le_lien(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // 1100 est le compte de créances du décor (`seed_accounting_company`).
    let parent = s.accounts["1100"];
    banque_liee(&pool, &s, parent).await;
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, default_receivable_account_id) \
         VALUES (?, ?) ON DUPLICATE KEY UPDATE default_receivable_account_id = VALUES(default_receivable_account_id)",
    )
    .bind(s.company_id)
    .bind(parent)
    .execute(&pool)
    .await
    .unwrap();
    let enfant = sous_compte_archive(&pool, &s, "11001", parent).await;
    // Montage : les deux conditions sont posées.
    assert!(
        est_lie_a_une_banque(&pool, parent).await,
        "lié à une banque"
    );
    let creance: Option<i64> = sqlx::query_scalar(
        "SELECT default_receivable_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(creance, Some(parent), "désigné par la facturation");

    let err = reactivation_refusee(&pool, &s, enfant, parent).await;
    assert!(
        matches!(&err, DbError::AccountParentBankLinked { parent_account_id, .. } if *parent_account_id == parent),
        "{err:?}"
    );
}

/// Paire 5 — lien bancaire + devise mouvementée : `AccountParentBankLinked` (le lien est jugé
/// avant le parent en devise qui porte des écritures). Rouge partagé sous M14 (le lien déplacé
/// après `refuse_foreign_parent_with_entries_in_tx`) avec `accounts_parent_guard_e2e.rs`.
#[sqlx::test(migrations = "./test-schema")]
async fn reactivation_sous_un_compte_lie_et_en_devise_mouvemente_refusee_par_le_lien(
    pool: MySqlPool,
) {
    let s = seed_accounting_company(&pool).await.unwrap();
    sqlx::query("UPDATE companies SET multi_currency_enabled = TRUE WHERE id = ?")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let usd = compte(&pool, &s, "1021", None).await;
    let enfant = sous_compte_archive(&pool, &s, "10211", usd).await;
    ligne(&pool, &s, usd).await;
    sqlx::query("UPDATE accounts SET currency = 'USD' WHERE id = ?")
        .bind(usd)
        .execute(&pool)
        .await
        .unwrap();
    banque_liee(&pool, &s, usd).await;
    // Montage : les deux conditions sont posées.
    assert!(est_lie_a_une_banque(&pool, usd).await, "lié à une banque");
    let (devise, lignes): (Option<String>, i64) = (
        sqlx::query_scalar("SELECT currency FROM accounts WHERE id = ?")
            .bind(usd)
            .fetch_one(&pool)
            .await
            .unwrap(),
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_lines WHERE account_id = ?")
            .bind(usd)
            .fetch_one(&pool)
            .await
            .unwrap(),
    );
    assert_eq!(devise.as_deref(), Some("USD"));
    assert_eq!(lignes, 1, "mouvementé");

    let err = reactivation_refusee(&pool, &s, enfant, usd).await;
    assert!(
        matches!(&err, DbError::AccountParentBankLinked { parent_account_id, .. } if *parent_account_id == usd),
        "{err:?}"
    );
}

// ---------------------------------------------------------------------------
// Story 111-2 (#1432) — le parent qui devient non imputable est tracé
// ---------------------------------------------------------------------------

/// Les entrées `account.updated` au nom du compte `parent`, dans l'ordre :
/// leurs `details` décodés.
async fn traces_du_parent(pool: &MySqlPool, parent: i64) -> Vec<serde_json::Value> {
    let lignes: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log \
         WHERE action = 'account.updated' AND entity_type = 'account' AND entity_id = ? \
         ORDER BY id",
    )
    .bind(parent)
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .iter()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// La trace du parent : `postable` de vrai à faux, `version` inchangée aux deux
/// côtés, la cause nommant le sous-compte et le geste.
fn assert_trace_du_parent(t: &serde_json::Value, parent: &Account, enfant: i64, via: &str) {
    assert_eq!(t["before"]["id"], parent.id);
    assert_eq!(t["before"]["postable"], true, "{t}");
    assert_eq!(t["after"]["postable"], false, "{t}");
    assert_eq!(t["before"]["version"], parent.version, "{t}");
    assert_eq!(t["after"]["version"], parent.version, "{t}");
    assert_eq!(t["cause"]["kind"], "child_added", "{t}");
    assert_eq!(t["cause"]["childAccountId"], enfant, "{t}");
    assert_eq!(t["cause"]["via"], via, "{t}");
}

/// AC1 et AC3 — créer un sous-compte sous un parent imputable trace le parent
/// (`via = "created"`), sans hausse de sa `version` ; le second sous-compte,
/// sous un parent déjà non imputable, n'écrit rien du parent.
#[sqlx::test(migrations = "./test-schema")]
async fn creer_un_sous_compte_trace_le_parent(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let groupe = compte(&pool, &s, "10", None).await;
    let avant = lire(&pool, groupe).await;
    assert!(avant.postable);

    let enfant = compte(&pool, &s, "100", Some(groupe)).await;
    let apres = lire(&pool, groupe).await;
    assert!(!apres.postable);
    assert_eq!(apres.version, avant.version, "pas de hausse de version");
    let traces = traces_du_parent(&pool, groupe).await;
    assert_eq!(traces.len(), 1, "{traces:?}");
    assert_trace_du_parent(&traces[0], &avant, enfant, "created");

    compte(&pool, &s, "101", Some(groupe)).await;
    assert_eq!(
        traces_du_parent(&pool, groupe).await.len(),
        1,
        "un parent déjà non imputable n'écrit rien de plus"
    );
}

/// AC2 — ranger un compte sous un parent imputable trace le parent
/// (`via = "moved"`) ; le ranger ailleurs sous un parent déjà non imputable
/// n'écrit rien du nouveau parent.
#[sqlx::test(migrations = "./test-schema")]
async fn ranger_un_compte_trace_le_nouveau_parent(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let groupe = compte(&pool, &s, "10", None).await;
    let autre = compte(&pool, &s, "11", None).await;
    let _deja = compte(&pool, &s, "110", Some(autre)).await;
    let banque = s.accounts["1100"];
    let avant = lire(&pool, groupe).await;

    ranger(&pool, &s, banque, ParentChange::Under(groupe))
        .await
        .unwrap();
    let traces = traces_du_parent(&pool, groupe).await;
    assert_eq!(traces.len(), 1, "{traces:?}");
    assert_trace_du_parent(&traces[0], &avant, banque, "moved");
    assert_eq!(lire(&pool, groupe).await.version, avant.version);

    let n_autre = traces_du_parent(&pool, autre).await.len();
    ranger(&pool, &s, banque, ParentChange::Under(autre))
        .await
        .unwrap();
    assert_eq!(traces_du_parent(&pool, autre).await.len(), n_autre);
}

/// AC2 — réactiver un sous-compte dont le parent est repassé imputable trace
/// le parent (`via = "reactivated"`).
#[sqlx::test(migrations = "./test-schema")]
async fn reactiver_un_sous_compte_trace_le_parent(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let acteur = Acteur::utilisateur(s.admin_user_id);
    let groupe = compte(&pool, &s, "10", None).await;
    let enfant = compte(&pool, &s, "100", Some(groupe)).await;
    let e = lire(&pool, enfant).await;
    let archive = accounts::archive(&pool, enfant, e.version, acteur)
        .await
        .unwrap();
    // Le groupe sans sous-compte actif repasse imputable par un `PUT`.
    let g = lire(&pool, groupe).await;
    accounts::update(
        &pool,
        groupe,
        g.version,
        acteur,
        AccountUpdate {
            name: g.name.clone(),
            account_type: g.account_type,
            role: g.role,
            postable: true,
            currency: CurrencyChange::Unchanged,
            own_fx_accounts: OwnFxAccountsChange::Unchanged,
            parent: ParentChange::Unchanged,
            mirror: kesh_db::entities::MirrorChange::Unchanged,
            default_vat_code: Default::default(),
        },
        false,
    )
    .await
    .unwrap();
    let avant = lire(&pool, groupe).await;
    assert!(avant.postable);
    let n = traces_du_parent(&pool, groupe).await.len();

    accounts::reactivate(&pool, enfant, archive.version, acteur, false)
        .await
        .unwrap();
    let traces = traces_du_parent(&pool, groupe).await;
    assert_eq!(traces.len(), n + 1, "{traces:?}");
    assert_trace_du_parent(&traces[n], &avant, enfant, "reactivated");
    let apres = lire(&pool, groupe).await;
    assert!(!apres.postable);
    assert_eq!(apres.version, avant.version);
}

/// AC5 — l'insertion de la trace du parent échoue : le sous-compte n'est pas
/// créé et le parent reste imputable (même transaction).
#[sqlx::test(migrations = "./test-schema")]
async fn la_trace_du_parent_est_dans_la_transaction(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let groupe = compte(&pool, &s, "10", None).await;
    installations_atteintes::poser_declencheur_en_echec(
        &pool,
        "trace_parent_en_echec",
        "BEFORE INSERT ON audit_log",
        Some(&format!(
            "NEW.action = 'account.updated' AND NEW.entity_id = {groupe}"
        )),
    )
    .await;

    let r = accounts::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        NewAccount::new(
            s.company_id,
            "100",
            "Compte 100".to_string(),
            AccountType::Asset,
            Some(groupe),
        ),
    )
    .await;
    assert!(r.is_err(), "la création doit échouer : {r:?}");
    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE number = '100' AND company_id = ?")
            .bind(s.company_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(n, 0, "le sous-compte n'est pas créé");
    assert!(
        lire(&pool, groupe).await.postable,
        "le parent reste imputable"
    );
}
