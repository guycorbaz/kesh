//! Story 88-1a — le gel de compte au dépôt : les deux bornes
//! (`frozen_full_through`, `frozen_amounts_through`), leur pose
//! (`accounts::freeze`) et leur levée (`accounts::unfreeze`).
//!
//! Chaque garde des AC-4 et AC-5 a son test, qui vérifie aussi que **rien n'est
//! écrit** sur un refus (bornes et `version` relues, aucune ligne d'audit).
//! `aujourd_hui` est une date **fixe** passée en argument (garde
//! `date_du_jour_garde.rs`).

use chrono::NaiveDate;
use kesh_db::entities::Acteur;
use kesh_db::entities::account::{
    Account, AccountUpdate, CurrencyChange, FreezeTarget, MirrorChange, OwnFxAccountsChange,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::accounts;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// « Aujourd'hui » des tests : une date fixe.
fn aujourd_hui() -> NaiveDate {
    d(2026, 6, 15)
}

fn admin(s: &SeededCompany) -> Acteur {
    Acteur::utilisateur(s.admin_user_id)
}

/// Le compte 1000 (Caisse) du jeu de démonstration.
fn caisse(s: &SeededCompany) -> i64 {
    s.accounts["1000"]
}

async fn lire(pool: &MySqlPool, id: i64) -> Account {
    accounts::find_by_id(pool, id).await.unwrap().unwrap()
}

/// Nombre d'entrées d'audit de gel (pose, levée, restauration) d'un compte.
async fn audits_de_gel(pool: &MySqlPool, id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'account' AND entity_id = ? \
         AND action IN ('account.frozen', 'account.unfrozen', 'account.freeze_restored')",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// La dernière entrée d'audit d'un compte pour `action` : `details`,
/// `actor_type`, `actor_api_key_id`, `user_id`.
async fn dernier_audit(
    pool: &MySqlPool,
    id: i64,
    action: &str,
) -> (Value, String, Option<i64>, i64) {
    let (details, actor_type, cle, user): (Vec<u8>, String, Option<i64>, i64) = sqlx::query_as(
        "SELECT details_json, actor_type, actor_api_key_id, user_id FROM audit_log \
         WHERE entity_type = 'account' AND entity_id = ? AND action = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .bind(action)
    .fetch_one(pool)
    .await
    .unwrap();
    (
        serde_json::from_slice(&details).unwrap(),
        actor_type,
        cle,
        user,
    )
}

/// Pose les bornes en SQL direct (montage des tests de levée).
async fn bornes_sql(
    pool: &MySqlPool,
    id: i64,
    full: Option<NaiveDate>,
    amounts: Option<NaiveDate>,
) {
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? WHERE id = ?",
    )
    .bind(full)
    .bind(amounts)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

/// Un refus n'écrit rien : bornes, `version` et audit inchangés.
async fn rien_ecrit(pool: &MySqlPool, avant: &Account, audits_avant: i64) {
    let apres = lire(pool, avant.id).await;
    assert_eq!(apres.frozen_full_through, avant.frozen_full_through);
    assert_eq!(apres.frozen_amounts_through, avant.frozen_amounts_through);
    assert_eq!(
        apres.version, avant.version,
        "un refus ne consomme pas la version"
    );
    assert_eq!(audits_de_gel(pool, avant.id).await, audits_avant);
}

fn code_invalide(r: Result<Account, DbError>, code: &str) {
    match r {
        Err(DbError::InvalidInput(c)) => assert_eq!(c, code),
        other => panic!("InvalidInput({code}) attendu, reçu {other:?}"),
    }
}

fn transition_interdite(r: Result<Account, DbError>) {
    assert!(
        matches!(r, Err(DbError::IllegalStateTransition(_))),
        "IllegalStateTransition attendu, reçu {r:?}"
    );
}

async fn autre_societe(pool: &MySqlPool) -> (i64, i64) {
    let societe = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let compte = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable) \
         VALUES (?, '1000', 'Caisse', 'Asset', TRUE)",
    )
    .bind(societe)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (societe, compte)
}

// ---------------------------------------------------------------------------
// AC-1, AC-3 — un compte naît sans gel ; les écritures du compte ne touchent pas
// aux bornes
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn un_compte_nait_sans_gel(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let a = lire(&pool, caisse(&s)).await;
    assert_eq!(a.frozen_full_through, None);
    assert_eq!(a.frozen_amounts_through, None);
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_modification_d_un_compte_gele_conserve_ses_bornes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), Some(d(2026, 3, 31))).await;
    let a = lire(&pool, id).await;
    let changes = AccountUpdate {
        name: "Caisse renommée".into(),
        account_type: a.account_type,
        role: a.role,
        postable: a.postable,
        currency: CurrencyChange::Unchanged,
        own_fx_accounts: OwnFxAccountsChange::Unchanged,
        mirror: MirrorChange::Unchanged,
        parent: Default::default(),
        default_vat_code: Default::default(),
    };
    let apres = accounts::update(
        &pool,
        id,
        a.version,
        Acteur::utilisateur(s.admin_user_id),
        changes,
        true,
    )
    .await
    .expect("modification");
    assert_eq!(apres.name, "Caisse renommée");
    assert_eq!(apres.frozen_full_through, Some(d(2025, 12, 31)));
    assert_eq!(apres.frozen_amounts_through, Some(d(2026, 3, 31)));

    // L'archivage et la réactivation ne les touchent pas non plus.
    let archive = accounts::archive(
        &pool,
        id,
        apres.version,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("archivage");
    assert_eq!(archive.frozen_full_through, Some(d(2025, 12, 31)));
    assert_eq!(archive.frozen_amounts_through, Some(d(2026, 3, 31)));
}

// ---------------------------------------------------------------------------
// AC-4 — pose
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "./test-schema")]
async fn poser_le_gel_complet_seul(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    let avant = lire(&pool, id).await;
    let a = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        Some(d(2025, 12, 31)),
        None,
        aujourd_hui(),
    )
    .await
    .expect("pose");
    assert_eq!(a.frozen_full_through, Some(d(2025, 12, 31)));
    assert_eq!(a.frozen_amounts_through, None);
    assert_eq!(
        a.version,
        avant.version + 1,
        "la pose fait avancer la version"
    );

    let (details, actor_type, cle, user) = dernier_audit(&pool, id, "account.frozen").await;
    assert_eq!(
        details,
        json!({
            "before": { "fullThrough": null, "amountsThrough": null },
            "after": { "fullThrough": "2025-12-31", "amountsThrough": null },
        })
    );
    assert_eq!(actor_type, "user");
    assert_eq!(cle, None);
    assert_eq!(user, s.admin_user_id);
    assert_eq!(audits_de_gel(&pool, id).await, 1);
}

#[sqlx::test(migrations = "./test-schema")]
async fn poser_le_gel_des_montants_seul(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    let a = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        None,
        Some(d(2026, 5, 31)),
        aujourd_hui(),
    )
    .await
    .expect("pose");
    assert_eq!(a.frozen_full_through, None);
    assert_eq!(a.frozen_amounts_through, Some(d(2026, 5, 31)));
    let (details, ..) = dernier_audit(&pool, id, "account.frozen").await;
    assert_eq!(details["after"]["amountsThrough"], json!("2026-05-31"));
    assert_eq!(details["after"]["fullThrough"], Value::Null);
}

#[sqlx::test(migrations = "./test-schema")]
async fn poser_les_deux_bornes_ensemble_independantes(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    // Gel complet postérieur au gel des montants : accepté (bornes indépendantes).
    let a = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        Some(d(2026, 5, 31)),
        Some(d(2026, 3, 31)),
        aujourd_hui(),
    )
    .await
    .expect("pose des deux bornes");
    assert_eq!(a.frozen_full_through, Some(d(2026, 5, 31)));
    assert_eq!(a.frozen_amounts_through, Some(d(2026, 3, 31)));
    assert_eq!(
        audits_de_gel(&pool, id).await,
        1,
        "une seule entrée par pose"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn avancer_une_borne(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), Some(d(2026, 1, 31))).await;
    let avant = lire(&pool, id).await;
    let a = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        None,
        Some(d(2026, 4, 30)),
        aujourd_hui(),
    )
    .await
    .expect("avance");
    assert_eq!(
        a.frozen_full_through,
        Some(d(2025, 12, 31)),
        "borne non fournie intacte"
    );
    assert_eq!(a.frozen_amounts_through, Some(d(2026, 4, 30)));
    assert_eq!(a.version, avant.version + 1);
    let (details, ..) = dernier_audit(&pool, id, "account.frozen").await;
    assert_eq!(
        details,
        json!({
            "before": { "fullThrough": "2025-12-31", "amountsThrough": "2026-01-31" },
            "after": { "fullThrough": "2025-12-31", "amountsThrough": "2026-04-30" },
        })
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_pose_sans_borne_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    let avant = lire(&pool, id).await;
    let r = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        None,
        None,
        aujourd_hui(),
    )
    .await;
    code_invalide(r, accounts::ACCOUNT_FREEZE_NOTHING_TO_DO);
    rien_ecrit(&pool, &avant, 0).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_pose_au_jour_meme_ou_apres_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    let avant = lire(&pool, id).await;
    for (full, amounts) in [
        (Some(aujourd_hui()), None),
        (None, Some(aujourd_hui())),
        (Some(d(2025, 1, 1)), Some(d(2026, 6, 16))),
        (Some(d(2027, 1, 1)), None),
    ] {
        let r = accounts::freeze(
            &pool,
            admin(&s),
            s.company_id,
            id,
            full,
            amounts,
            aujourd_hui(),
        )
        .await;
        code_invalide(r, accounts::ACCOUNT_FREEZE_BOUND_NOT_PAST);
    }
    rien_ecrit(&pool, &avant, 0).await;
    // La veille est acceptée.
    accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        Some(d(2026, 6, 14)),
        None,
        aujourd_hui(),
    )
    .await
    .expect("la veille est passée");
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_pose_sur_un_compte_absent_ou_d_une_autre_societe_rend_not_found(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (_autre, compte_autre) = autre_societe(&pool).await;
    let avant = lire(&pool, compte_autre).await;
    let r = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        compte_autre,
        Some(d(2025, 12, 31)),
        None,
        aujourd_hui(),
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "reçu {r:?}");
    rien_ecrit(&pool, &avant, 0).await;

    let r = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        i64::MAX,
        Some(d(2025, 12, 31)),
        None,
        aujourd_hui(),
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "reçu {r:?}");
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_pose_ne_recule_ni_ne_repose_une_borne(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), Some(d(2026, 3, 31))).await;
    let avant = lire(&pool, id).await;
    for (full, amounts) in [
        (Some(d(2025, 12, 31)), None),
        (Some(d(2025, 6, 30)), None),
        (None, Some(d(2026, 3, 31))),
        (None, Some(d(2026, 1, 31))),
        // Une borne qui avance ne couvre pas l'autre qui recule.
        (Some(d(2026, 1, 31)), Some(d(2026, 2, 28))),
    ] {
        let r = accounts::freeze(
            &pool,
            admin(&s),
            s.company_id,
            id,
            full,
            amounts,
            aujourd_hui(),
        )
        .await;
        transition_interdite(r);
    }
    rien_ecrit(&pool, &avant, 0).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_pose_par_une_cle_s_ecrit_au_nom_de_la_cle(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    let cle = sqlx::query(
        "INSERT INTO api_keys (company_id, created_by_user_id, name, key_hash, scope) \
         VALUES (?, ?, 'cle', SHA2('cle', 256), 'read-write')",
    )
    .bind(s.company_id)
    .bind(s.admin_user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let acteur = Acteur {
        user_id: s.admin_user_id,
        api_key_id: Some(cle),
    };
    accounts::freeze(
        &pool,
        acteur,
        s.company_id,
        id,
        Some(d(2025, 12, 31)),
        None,
        aujourd_hui(),
    )
    .await
    .expect("pose par une clé");
    let (_, actor_type, cle_lue, user) = dernier_audit(&pool, id, "account.frozen").await;
    assert_eq!(actor_type, "api_key");
    assert_eq!(cle_lue, Some(cle));
    assert_eq!(user, s.admin_user_id);
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_gel_se_pose_sur_un_compte_archive(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    let a = lire(&pool, id).await;
    accounts::archive(&pool, id, a.version, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("archivage");
    let gele = accounts::freeze(
        &pool,
        admin(&s),
        s.company_id,
        id,
        Some(d(2025, 12, 31)),
        None,
        aujourd_hui(),
    )
    .await
    .expect("pose sur un compte archivé");
    assert!(!gele.active);
    assert_eq!(gele.frozen_full_through, Some(d(2025, 12, 31)));
}

// ---------------------------------------------------------------------------
// AC-5 — levée
// ---------------------------------------------------------------------------

async fn lever(
    pool: &MySqlPool,
    s: &SeededCompany,
    id: i64,
    full: FreezeTarget,
    amounts: FreezeTarget,
    motif: &str,
) -> Result<Account, DbError> {
    accounts::unfreeze(
        pool,
        admin(s),
        s.company_id,
        id,
        full,
        amounts,
        motif.to_string(),
        aujourd_hui(),
    )
    .await
}

#[sqlx::test(migrations = "./test-schema")]
async fn lever_en_retirant_et_en_reculant(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), Some(d(2026, 3, 31))).await;
    let avant = lire(&pool, id).await;

    let a = lever(
        &pool,
        &s,
        id,
        FreezeTarget::Remove,
        FreezeTarget::MoveBack(d(2026, 1, 31)),
        "erreur de relevé",
    )
    .await
    .expect("levée");
    assert_eq!(a.frozen_full_through, None);
    assert_eq!(a.frozen_amounts_through, Some(d(2026, 1, 31)));
    assert_eq!(
        a.version,
        avant.version + 1,
        "la levée fait avancer la version"
    );

    let (details, actor_type, _, user) = dernier_audit(&pool, id, "account.unfrozen").await;
    assert_eq!(
        details,
        json!({
            "before": { "fullThrough": "2025-12-31", "amountsThrough": "2026-03-31" },
            "after": { "fullThrough": null, "amountsThrough": "2026-01-31" },
            "motif": "erreur de relevé",
        })
    );
    assert_eq!(actor_type, "user");
    assert_eq!(user, s.admin_user_id);
}

#[sqlx::test(migrations = "./test-schema")]
async fn lever_une_seule_borne_garde_l_autre(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), Some(d(2026, 3, 31))).await;
    let a = lever(
        &pool,
        &s,
        id,
        FreezeTarget::Keep,
        FreezeTarget::Remove,
        "motif",
    )
    .await
    .expect("levée");
    assert_eq!(a.frozen_full_through, Some(d(2025, 12, 31)));
    assert_eq!(a.frozen_amounts_through, None);
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_levee_sans_motif_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), None).await;
    let avant = lire(&pool, id).await;
    for motif in ["", "   \t"] {
        let r = lever(
            &pool,
            &s,
            id,
            FreezeTarget::Remove,
            FreezeTarget::Keep,
            motif,
        )
        .await;
        code_invalide(r, accounts::ACCOUNT_UNFREEZE_MOTIF_REQUIRED);
    }
    rien_ecrit(&pool, &avant, 0).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_levee_sans_cible_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), None).await;
    let avant = lire(&pool, id).await;
    let r = lever(
        &pool,
        &s,
        id,
        FreezeTarget::Keep,
        FreezeTarget::Keep,
        "motif",
    )
    .await;
    code_invalide(r, accounts::ACCOUNT_FREEZE_NOTHING_TO_DO);
    rien_ecrit(&pool, &avant, 0).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_recul_au_jour_meme_est_refuse(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), None).await;
    let avant = lire(&pool, id).await;
    let r = lever(
        &pool,
        &s,
        id,
        FreezeTarget::MoveBack(aujourd_hui()),
        FreezeTarget::Keep,
        "motif",
    )
    .await;
    code_invalide(r, accounts::ACCOUNT_FREEZE_BOUND_NOT_PAST);
    rien_ecrit(&pool, &avant, 0).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_levee_d_une_borne_absente_ou_qui_avance_est_refusee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = caisse(&s);
    bornes_sql(&pool, id, Some(d(2025, 12, 31)), None).await;
    let avant = lire(&pool, id).await;
    for (full, amounts) in [
        // Rien à lever sur la borne des montants.
        (FreezeTarget::Keep, FreezeTarget::Remove),
        (FreezeTarget::Keep, FreezeTarget::MoveBack(d(2025, 1, 31))),
        // Lever n'avance pas, ni ne laisse égal.
        (FreezeTarget::MoveBack(d(2025, 12, 31)), FreezeTarget::Keep),
        (FreezeTarget::MoveBack(d(2026, 2, 28)), FreezeTarget::Keep),
        // Une cible valide ne couvre pas l'autre, invalide.
        (FreezeTarget::Remove, FreezeTarget::Remove),
    ] {
        let r = lever(&pool, &s, id, full, amounts, "motif").await;
        transition_interdite(r);
    }
    rien_ecrit(&pool, &avant, 0).await;
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_levee_sur_le_compte_d_une_autre_societe_rend_not_found(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (_autre, compte_autre) = autre_societe(&pool).await;
    bornes_sql(&pool, compte_autre, Some(d(2025, 12, 31)), None).await;
    let avant = lire(&pool, compte_autre).await;
    let r = lever(
        &pool,
        &s,
        compte_autre,
        FreezeTarget::Remove,
        FreezeTarget::Keep,
        "motif",
    )
    .await;
    assert!(matches!(r, Err(DbError::NotFound)), "reçu {r:?}");
    rien_ecrit(&pool, &avant, 0).await;
}
