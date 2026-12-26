//! Tests d'intégration du repository `refresh_tokens`.
//!
//! Chaque test utilise `#[sqlx::test(migrations = "./test-schema")]`
//! qui crée/détruit une DB temporaire par test — nécessite les droits sur
//! `\_sqlx\_test%`.* que pose `scripts/mariadb-init/01-dev-grants.sql`, aucun
//! droit global (voir le README du crate, § Prérequis).

use chrono::{Duration as ChronoDuration, Utc};
use kesh_db::entities::{NewRefreshToken, NewUser, Role};
use kesh_db::errors::DbError;
use kesh_db::repositories::{refresh_tokens, users};
use sqlx::MySqlPool;

/// Crée une company factice et retourne son id.
async fn create_test_company(pool: &MySqlPool) -> i64 {
    let result = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind("Test Company")
    .bind("Test Address")
    .bind("Independant")
    .bind("FR")
    .bind("FR")
    .execute(pool)
    .await
    .expect("company insert should succeed");
    result.last_insert_id() as i64
}

/// Crée un utilisateur factice et retourne son id.
async fn create_test_user(pool: &MySqlPool, username: &str, company_id: i64) -> i64 {
    let user = users::create(
        pool,
        NewUser {
            username: username.to_string(),
            password_hash:
                "$argon2id$v=19$m=19456,t=2,p=1$dGVzdHNhbHQ$dGVzdGhhc2h0ZXN0aGFzaHRlc3RoYXNo"
                    .to_string(),
            role: Role::Comptable,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("user create should succeed");
    user.id
}

fn make_token_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_and_find_active_by_token(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "alice", company_id).await;
    let token_value = make_token_uuid();
    let expires_at = (Utc::now() + ChronoDuration::days(30)).naive_utc();

    let created = refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: token_value.clone(),
            expires_at,
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed");

    assert_eq!(created.user_id, user_id);
    // #890 : seule l'empreinte est stockée.
    assert_eq!(
        created.token_digest,
        refresh_tokens::token_digest(&token_value)
    );
    assert_ne!(created.token_digest, token_value);
    assert!(created.revoked_at.is_none());

    let found = refresh_tokens::find_active_by_token(&pool, &token_value)
        .await
        .expect("find should succeed");
    assert!(found.is_some());
    assert_eq!(found.unwrap().id, created.id);
}

#[sqlx::test(migrations = "./test-schema")]
async fn find_active_by_token_returns_none_for_unknown_token(pool: MySqlPool) {
    let unknown = make_token_uuid();
    let result = refresh_tokens::find_active_by_token(&pool, &unknown)
        .await
        .expect("find should not error");
    assert!(result.is_none());
}

#[sqlx::test(migrations = "./test-schema")]
async fn find_active_by_token_returns_none_for_expired_token(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "bob", company_id).await;
    let token_value = make_token_uuid();
    // Expiration dans le passé, posée par l'horloge de la base qui la juge (#1208).
    let expired_at = kesh_db::test_fixtures::echeance_par_la_base(&pool, -3600)
        .await
        .unwrap();

    refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: token_value.clone(),
            expires_at: expired_at,
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed");

    let result = refresh_tokens::find_active_by_token(&pool, &token_value)
        .await
        .expect("find should not error");
    assert!(result.is_none(), "expired token should not be active");
}

#[sqlx::test(migrations = "./test-schema")]
async fn find_active_by_token_returns_none_for_revoked_token(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "carol", company_id).await;
    let token_value = make_token_uuid();
    let expires_at = (Utc::now() + ChronoDuration::days(30)).naive_utc();

    refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: token_value.clone(),
            expires_at,
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed");

    let revoked = refresh_tokens::revoke_by_token(&pool, &token_value, "logout")
        .await
        .expect("revoke should succeed");
    assert!(revoked, "first revoke should return true");

    let result = refresh_tokens::find_active_by_token(&pool, &token_value)
        .await
        .expect("find should not error");
    assert!(result.is_none(), "revoked token should not be active");
}

#[sqlx::test(migrations = "./test-schema")]
async fn revoke_by_token_is_idempotent(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "dave", company_id).await;
    let token_value = make_token_uuid();
    let expires_at = (Utc::now() + ChronoDuration::days(30)).naive_utc();

    refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: token_value.clone(),
            expires_at,
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed");

    let first = refresh_tokens::revoke_by_token(&pool, &token_value, "logout")
        .await
        .expect("first revoke should succeed");
    assert!(first);

    let second = refresh_tokens::revoke_by_token(&pool, &token_value, "logout")
        .await
        .expect("second revoke should not error");
    assert!(!second, "second revoke should return false (idempotent)");
}

#[sqlx::test(migrations = "./test-schema")]
async fn revoke_by_token_unknown_returns_false(pool: MySqlPool) {
    let unknown = make_token_uuid();
    let result = refresh_tokens::revoke_by_token(&pool, &unknown, "logout")
        .await
        .expect("revoke should not error on unknown token");
    assert!(!result);
}

#[sqlx::test(migrations = "./test-schema")]
async fn revoke_all_for_user_revokes_all_active_tokens(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "eve", company_id).await;
    let expires_at = (Utc::now() + ChronoDuration::days(30)).naive_utc();

    // 3 tokens actifs pour ce user
    for _ in 0..3 {
        refresh_tokens::create(
            &pool,
            NewRefreshToken {
                user_id,
                token: make_token_uuid(),
                expires_at,
                remember_device: false,
            },
        )
        .await
        .expect("create should succeed");
    }

    let revoked_count = refresh_tokens::revoke_all_for_user(&pool, user_id, "password_change")
        .await
        .expect("revoke_all should succeed");
    assert_eq!(revoked_count, 3);

    // Un second appel ne doit rien révoquer
    let second_call = refresh_tokens::revoke_all_for_user(&pool, user_id, "password_change")
        .await
        .expect("second revoke_all should succeed");
    assert_eq!(second_call, 0);
}

/// Crée une session de `user_id` échéant à `expires_at` ; rend son numéro de ligne.
async fn session(pool: &MySqlPool, user_id: i64, expires_at: chrono::NaiveDateTime) -> i64 {
    refresh_tokens::create(
        pool,
        NewRefreshToken {
            user_id,
            token: make_token_uuid(),
            expires_at,
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed")
    .id
}

/// Story 33-7 (#435), revue P2, L3 — le contrat de la fonction elle-même : deux
/// sessions vivantes comptées, l'échue révoquée sans être comptée, la révoquée
/// laissée à son motif, et un autre utilisateur intact.
#[sqlx::test(migrations = "./test-schema")]
async fn revoke_all_for_user_counting_live_counts_only_live_sessions(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "victor", company_id).await;
    let autre = create_test_user(&pool, "wanda", company_id).await;
    let futur = (Utc::now() + ChronoDuration::days(30)).naive_utc();
    // Échue **pour la base** (#1208) : c'est `NOW(3)` qui juge, non l'horloge du test.
    let passe = kesh_db::test_fixtures::echeance_par_la_base(&pool, -3600)
        .await
        .unwrap();

    session(&pool, user_id, futur).await;
    session(&pool, user_id, futur).await;
    session(&pool, user_id, passe).await;
    let deja = session(&pool, user_id, futur).await;
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3), revoked_reason = 'logout' WHERE id = ?",
    )
    .bind(deja)
    .execute(&pool)
    .await
    .unwrap();
    let voisine = session(&pool, autre, futur).await;

    let vivantes =
        refresh_tokens::revoke_all_for_user_counting_live(&pool, user_id, "theft_detected")
            .await
            .expect("la révocation doit réussir");
    assert_eq!(vivantes, 2, "seules les deux sessions vivantes se comptent");

    let restantes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(restantes, 0, "l'échue est révoquée aussi");

    let motifs: Vec<String> = sqlx::query_scalar(
        "SELECT revoked_reason FROM refresh_tokens WHERE user_id = ? ORDER BY id",
    )
    .bind(user_id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        motifs,
        vec![
            "theft_detected",
            "theft_detected",
            "theft_detected",
            "logout"
        ],
        "aucun motif écrasé"
    );

    let voisine_revoquee: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE id = ?")
            .bind(voisine)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        voisine_revoquee.is_none(),
        "un autre utilisateur n'est pas touché"
    );
}

/// Story 33-7 (#435), revue P2, L5 — les deux instructions passent par
/// `idx_refresh_tokens_user_id`. Sur `idx_refresh_tokens_expires_at`, que l'optimiseur
/// choisit sur une table vide ou presque (relevé à l'`EXPLAIN`), la transaction
/// verrouillerait les sessions vivantes de **tous** les utilisateurs jusqu'au commit.
/// La seconde est aussi celle de `revoke_all_for_user` (revue P3, L2).
///
/// Ce test établit que l'indice est posé et honoré, rien de plus : sur une table
/// peuplée, l'optimiseur retient déjà l'index de l'utilisateur sans indice (revue P3,
/// L1, 5000 lignes synthétiques), et le test serait vert sur toute table.
#[sqlx::test(migrations = "./test-schema")]
async fn revoke_live_statements_go_through_the_user_id_index(pool: MySqlPool) {
    for sql in [
        refresh_tokens::REVOKE_LIVE_FOR_USER_SQL,
        refresh_tokens::REVOKE_REST_FOR_USER_SQL,
    ] {
        let lignes = sqlx::query(&format!("EXPLAIN {sql}"))
            .bind("theft_detected")
            .bind(1_i64)
            .fetch_all(&pool)
            .await
            .expect("EXPLAIN doit réussir");
        assert_eq!(lignes.len(), 1, "une seule table au plan : {sql}");
        let cle: Option<String> = sqlx::Row::try_get(&lignes[0], "key").expect("colonne key");
        assert_eq!(
            cle.as_deref(),
            Some("idx_refresh_tokens_user_id"),
            "index retenu pour : {sql}"
        );
    }
}

/// Story 113-3 (#958), AC4 — la révocation de masse en transaction ne valide rien
/// d'elle-même : la transaction annulée, aucune session n'est révoquée.
/// Mutation tuée : M4 (un `COMMIT` exécuté dans la fonction).
#[sqlx::test(migrations = "./test-schema")]
async fn revocation_en_transaction_annulee_ne_revoque_rien(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "xavier", company_id).await;
    let futur = (Utc::now() + ChronoDuration::days(30)).naive_utc();
    session(&pool, user_id, futur).await;
    session(&pool, user_id, futur).await;

    let mut tx = pool.begin().await.unwrap();
    let vivantes =
        refresh_tokens::revoke_all_for_user_counting_live_in_tx(&mut tx, user_id, "theft_detected")
            .await
            .expect("la révocation doit réussir");
    assert_eq!(vivantes, 2, "montage : deux sessions vivantes");
    tx.rollback().await.unwrap();

    let ouvertes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM refresh_tokens WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(user_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ouvertes, 2, "transaction annulée : aucune session révoquée");
}

/// Story 113-3 (#958), AC4 — la même révocation, transaction validée : le compte
/// absolu des sessions vivantes, et l'état de chacune des quatre lignes.
#[sqlx::test(migrations = "./test-schema")]
async fn revocation_en_transaction_validee_compte_les_vivantes(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "yann", company_id).await;
    let autre = create_test_user(&pool, "zoe", company_id).await;
    let futur = (Utc::now() + ChronoDuration::days(30)).naive_utc();
    let passe = (Utc::now() - ChronoDuration::hours(1)).naive_utc();
    let a = session(&pool, user_id, futur).await;
    let b = session(&pool, user_id, futur).await;
    let echue = session(&pool, user_id, passe).await;
    let voisine = session(&pool, autre, futur).await;

    let mut tx = pool.begin().await.unwrap();
    let vivantes =
        refresh_tokens::revoke_all_for_user_counting_live_in_tx(&mut tx, user_id, "theft_detected")
            .await
            .expect("la révocation doit réussir");
    tx.commit().await.unwrap();
    assert_eq!(vivantes, 2, "deux sessions vivantes, l'échue non comptée");

    for (id, motif_attendu) in [
        (a, Some("theft_detected")),
        (b, Some("theft_detected")),
        (echue, Some("theft_detected")),
        (voisine, None),
    ] {
        let (revoquee, motif): (Option<chrono::NaiveDateTime>, Option<String>) =
            sqlx::query_as("SELECT revoked_at, revoked_reason FROM refresh_tokens WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(motif.as_deref(), motif_attendu, "motif de la ligne {id}");
        assert_eq!(
            revoquee.is_some(),
            motif_attendu.is_some(),
            "état de la ligne {id}"
        );
    }
}

/// La valeur d'un littéral de chaîne Rust tel qu'écrit : `\` en fin de ligne
/// avale la fin de ligne et les blancs qui suivent, comme le compilateur.
fn valeur_litterale(brut: &str) -> String {
    let re = regex::Regex::new(r"\\\n\s*").unwrap();
    re.replace_all(brut, "").into_owned()
}

/// Les chaînes SQL d'un source qui posent `revoked_at` et dont le `WHERE` filtre
/// par `user_id = ?` sans filtrer par `token = ?` — hors des deux constantes
/// `REVOKE_LIVE_FOR_USER_SQL` et `REVOKE_REST_FOR_USER_SQL`. Les lignes de
/// commentaire sont ignorées.
///
/// Angle mort assumé de cette garde lexicale : seuls les littéraux `"…"` sont
/// lus ; une requête bâtie par `format!`, `concat!` ou une chaîne brute `r#"…"#`
/// lui échappe, et un littéral de caractère `'"'` décalerait l'appariement.
fn revocations_par_utilisateur_hors_constantes(source: &str) -> Vec<String> {
    let code: String = source
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let litteral = regex::Regex::new(r#""((?:[^"\\]|\\.|\\\n)*)""#).unwrap();
    let pose = regex::Regex::new(r"(?i)\bSET\b[^;]*\brevoked_at\s*=").unwrap();
    let par_utilisateur = regex::Regex::new(r"\buser_id\s*=\s*\?").unwrap();
    let par_jeton = regex::Regex::new(r"\btoken\s*=\s*\?").unwrap();
    let ou = regex::Regex::new(r"(?i)\bWHERE\b").unwrap();
    let constantes = [
        refresh_tokens::REVOKE_LIVE_FOR_USER_SQL,
        refresh_tokens::REVOKE_REST_FOR_USER_SQL,
    ];
    litteral
        .captures_iter(&code)
        .map(|c| valeur_litterale(&c[1]))
        .filter(|sql| pose.is_match(sql))
        .filter(|sql| {
            let Some(m) = ou.find(sql) else { return false };
            let clause = &sql[m.end()..];
            par_utilisateur.is_match(clause) && !par_jeton.is_match(clause)
        })
        .filter(|sql| !constantes.contains(&sql.as_str()))
        .collect()
}

/// Story 113-3 (#958), AC11 — toute révocation par utilisateur passe par les deux
/// constantes, dont l'`EXPLAIN` ci-dessus prouve l'index : aucune autre chaîne SQL
/// de `refresh_tokens.rs` ne pose `revoked_at` en filtrant par `user_id = ?` sans
/// `token = ?`. Trois sondes : deux positives, une négative.
/// Mutation tuée : M6 (une variante en transaction écrite en ligne).
#[test]
fn revocations_par_utilisateur_passent_par_les_constantes() {
    for (sonde, attendu) in [
        (
            "let s = \"UPDATE refresh_tokens SET revoked_at = NOW(3), revoked_reason = ? \\\n             WHERE user_id = ? AND revoked_at IS NULL\";",
            1,
        ),
        (
            "let s = \"UPDATE refresh_tokens SET revoked_at = NOW(3), revoked_reason = ? \
             WHERE revoked_at IS NULL AND user_id = ?\";",
            1,
        ),
        (
            "let s = \"UPDATE refresh_tokens SET revoked_at = NOW(3) WHERE token = ? AND user_id = ?\";",
            0,
        ),
    ] {
        assert_eq!(
            revocations_par_utilisateur_hors_constantes(sonde).len(),
            attendu,
            "sonde : {sonde}"
        );
    }

    let chemin =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/repositories/refresh_tokens.rs");
    let source = std::fs::read_to_string(&chemin).expect("lecture de refresh_tokens.rs");
    // Sonde positive sur le vrai fichier : les deux constantes y sont bien lues
    // comme des révocations par utilisateur (sans quoi le vide ne prouverait rien).
    let constantes_lues = regex::Regex::new(r#""((?:[^"\\]|\\.|\\\n)*)""#)
        .unwrap()
        .captures_iter(&source)
        .map(|c| valeur_litterale(&c[1]))
        .filter(|s| {
            s == refresh_tokens::REVOKE_LIVE_FOR_USER_SQL
                || s == refresh_tokens::REVOKE_REST_FOR_USER_SQL
        })
        .count();
    assert_eq!(
        constantes_lues, 2,
        "les deux constantes sont lues au source"
    );
    assert_eq!(
        revocations_par_utilisateur_hors_constantes(&source),
        Vec::<String>::new(),
        "révocation par utilisateur écrite hors des constantes"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_with_unknown_user_id_fails_with_fk_violation(pool: MySqlPool) {
    let result = refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id: 99999,
            token: make_token_uuid(),
            expires_at: (Utc::now() + ChronoDuration::days(30)).naive_utc(),
            remember_device: false,
        },
    )
    .await;

    assert!(matches!(result, Err(DbError::ForeignKeyViolation(_))));
}

#[sqlx::test(migrations = "./test-schema")]
async fn create_with_invalid_token_format_fails_check_constraint(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "frank", company_id).await;

    // #890 : `create` hache toute entrée, si bien que la contrainte de la
    // colonne ne se voit plus par lui ; elle reste la garde de la colonne, et
    // se constate par un INSERT brut.
    let result =
        sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?)")
            .bind(user_id)
            .bind("not-a-uuid")
            .bind((Utc::now() + ChronoDuration::days(30)).naive_utc())
            .execute(&pool)
            .await
            .map_err(kesh_db::errors::map_db_error);

    assert!(matches!(result, Err(DbError::CheckConstraintViolation(_))));
}

/// #890 — `create` d'une valeur qui n'est pas un UUID réussit : seule son
/// empreinte, toujours conforme à la contrainte, est stockée.
#[sqlx::test(migrations = "./test-schema")]
async fn create_hashes_any_value_into_a_valid_digest(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "frida", company_id).await;

    let created = refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: "not-a-uuid".to_string(),
            expires_at: (Utc::now() + ChronoDuration::days(30)).naive_utc(),
            remember_device: false,
        },
    )
    .await
    .expect("create hache la valeur");
    assert_eq!(
        created.token_digest,
        refresh_tokens::token_digest("not-a-uuid")
    );
    assert_eq!(&created.token_digest[14..15], "0");
}

#[sqlx::test(migrations = "./test-schema")]
async fn deleting_user_cascades_to_refresh_tokens(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "grace", company_id).await;
    let token_value = make_token_uuid();

    refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: token_value.clone(),
            expires_at: (Utc::now() + ChronoDuration::days(30)).naive_utc(),
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed");

    // DELETE direct du user via SQL (le repo users n'expose pas de delete)
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(user_id)
        .execute(&pool)
        .await
        .expect("delete user should succeed");

    // Le refresh_token doit avoir été cascaded
    let found = refresh_tokens::find_active_by_token(&pool, &token_value)
        .await
        .expect("find should not error");
    assert!(
        found.is_none(),
        "refresh_token should be cascaded when user is deleted"
    );
}

/// Story v0174-session-1 (#890, AC-4) — le nettoyage du démarrage efface une
/// ligne forme 0.17.3 (UUID v4 clair, active, échéance future) et garde une
/// ligne créée par `create` (empreinte, active, échéance future).
#[sqlx::test(migrations = "./test-schema")]
async fn cleanup_deletes_legacy_clear_rows_and_keeps_digests(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "henri", company_id).await;
    let future = (Utc::now() + ChronoDuration::minutes(30)).naive_utc();

    let legacy = make_token_uuid();
    let inserted =
        sqlx::query("INSERT INTO refresh_tokens (user_id, token, expires_at) VALUES (?, ?, ?)")
            .bind(user_id)
            .bind(&legacy)
            .bind(future)
            .execute(&pool)
            .await
            .expect("ligne forme 0.17.3");
    assert_eq!(inserted.rows_affected(), 1);
    let kept = refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: make_token_uuid(),
            expires_at: future,
            remember_device: false,
        },
    )
    .await
    .expect("create should succeed");

    let cutoff = (Utc::now() - ChronoDuration::days(7)).naive_utc();
    let removed = refresh_tokens::delete_expired_and_revoked(&pool, cutoff)
        .await
        .expect("cleanup");
    assert_eq!(removed, 1, "seule la ligne forme 0.17.3 est effacée");

    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM refresh_tokens WHERE user_id = ?")
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, vec![kept.id], "la ligne à empreinte reste");
}

/// Story 2067a — crée une session marquée « rester connecté » ; rend la ligne.
async fn remembered_session(
    pool: &MySqlPool,
    user_id: i64,
    token: &str,
    expires_at: chrono::NaiveDateTime,
) -> kesh_db::entities::RefreshToken {
    refresh_tokens::create(
        pool,
        NewRefreshToken {
            user_id,
            token: token.to_string(),
            expires_at,
            remember_device: true,
        },
    )
    .await
    .expect("create should succeed")
}

/// Story 2067a (T-5, AC 3c, M1) — `set_idle_deadline` n'écrit jamais une ligne
/// marquée : il rend `false`, l'échéance absolue reste à la milliseconde, et une
/// ligne ordinaire du même utilisateur est toujours déplaçable.
#[sqlx::test(migrations = "./test-schema")]
async fn set_idle_deadline_refuse_ligne_marquee(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let user_id = create_test_user(&pool, "marc", company_id).await;
    let now = Utc::now().naive_utc();
    let absolue = chrono::DateTime::from_timestamp_millis(
        (Utc::now() + ChronoDuration::days(30)).timestamp_millis(),
    )
    .unwrap()
    .naive_utc();
    let tok = make_token_uuid();
    let marquee = remembered_session(&pool, user_id, &tok, absolue).await;
    assert!(marquee.remember_device, "la marque est relue");

    let nouvelle = (Utc::now() + ChronoDuration::minutes(60)).naive_utc();
    let ecrit = refresh_tokens::set_idle_deadline(&pool, &tok, user_id, nouvelle, now)
        .await
        .expect("set_idle_deadline");
    assert!(!ecrit, "une ligne marquée n'est pas écrite");
    let apres = refresh_tokens::find_by_token_include_revoked(&pool, &tok)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        apres.expires_at, absolue,
        "échéance inchangée à la milliseconde"
    );

    // Une ligne ordinaire reste déplaçable (la garde ne vise que la marque).
    let tok2 = make_token_uuid();
    refresh_tokens::create(
        &pool,
        NewRefreshToken {
            user_id,
            token: tok2.clone(),
            expires_at: (Utc::now() + ChronoDuration::minutes(5)).naive_utc(),
            remember_device: false,
        },
    )
    .await
    .unwrap();
    assert!(
        refresh_tokens::set_idle_deadline(&pool, &tok2, user_id, nouvelle, now)
            .await
            .unwrap()
    );
}

/// Story 2067a (S7, T-3b, M18) — la lecture du battement : par jeton **et** par
/// `user_id`, échéance jugée à l'horloge du serveur. Ligne vivante ⇒ rendue ;
/// révoquée, échue (à `now`) ou d'un autre utilisateur ⇒ `None`.
#[sqlx::test(migrations = "./test-schema")]
async fn find_active_for_user_juge_a_l_horloge_de_l_application(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let u1 = create_test_user(&pool, "nora", company_id).await;
    let u2 = create_test_user(&pool, "otto", company_id).await;
    let now = Utc::now().naive_utc();
    let futur = (Utc::now() + ChronoDuration::days(3)).naive_utc();

    let tok = make_token_uuid();
    remembered_session(&pool, u1, &tok, futur).await;
    let vivante = refresh_tokens::find_active_for_user_by_token(&pool, &tok, u1, now)
        .await
        .unwrap();
    assert!(vivante.is_some_and(|r| r.remember_device));

    // Autre utilisateur : traité comme absent.
    assert!(
        refresh_tokens::find_active_for_user_by_token(&pool, &tok, u2, now)
            .await
            .unwrap()
            .is_none()
    );
    // Échue à l'horloge du serveur (la base, elle, la croit encore vivante).
    let apres = futur + ChronoDuration::seconds(1);
    assert!(
        refresh_tokens::find_active_for_user_by_token(&pool, &tok, u1, apres)
            .await
            .unwrap()
            .is_none()
    );
    // Révoquée.
    refresh_tokens::revoke_by_token(&pool, &tok, "logout")
        .await
        .unwrap();
    assert!(
        refresh_tokens::find_active_for_user_by_token(&pool, &tok, u1, now)
            .await
            .unwrap()
            .is_none()
    );
}

/// Story 2067a (C8) — `revoke_remembered_in_tx` ferme les seules lignes marquées
/// (motif `admin_disable`, admis par la contrainte), compte les **vivantes**, révoque
/// aussi l'échue sans la compter, et laisse intactes les sessions ordinaires.
#[sqlx::test(migrations = "./test-schema")]
async fn revoke_remembered_in_tx_ferme_les_marquees_et_compte_les_vivantes(pool: MySqlPool) {
    let company_id = create_test_company(&pool).await;
    let u1 = create_test_user(&pool, "paul", company_id).await;
    let u2 = create_test_user(&pool, "quentin", company_id).await;
    let now = Utc::now().naive_utc();
    let futur = (Utc::now() + ChronoDuration::days(10)).naive_utc();
    let passe = (Utc::now() - ChronoDuration::days(1)).naive_utc();

    let a = make_token_uuid();
    let b = make_token_uuid();
    let echue = make_token_uuid();
    remembered_session(&pool, u1, &a, futur).await;
    remembered_session(&pool, u2, &b, futur).await;
    remembered_session(&pool, u1, &echue, passe).await;
    let ordinaire = session(&pool, u1, futur).await;

    let mut tx = pool.begin().await.unwrap();
    let n = refresh_tokens::revoke_remembered_in_tx(&mut tx, "admin_disable", now)
        .await
        .expect("revoke_remembered_in_tx");
    tx.commit().await.unwrap();
    assert_eq!(
        n, 2,
        "deux sessions marquées vivantes ; l'échue n'est pas comptée"
    );

    for tok in [&a, &b, &echue] {
        let r = refresh_tokens::find_by_token_include_revoked(&pool, tok)
            .await
            .unwrap()
            .unwrap();
        assert!(r.revoked_at.is_some(), "révoquée");
        assert_eq!(r.revoked_reason.as_deref(), Some("admin_disable"));
    }
    let revoque: Option<chrono::NaiveDateTime> =
        sqlx::query_scalar("SELECT revoked_at FROM refresh_tokens WHERE id = ?")
            .bind(ordinaire)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(revoque.is_none(), "la session ordinaire est intacte");
}
