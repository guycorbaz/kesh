//! Story 84-6a — le dépôt `vat_return_documents`, sur le squash : l'insertion
//! d'une pièce ne touche pas la ligne du décompte (AC-16), les lectures
//! filtrent la société et le décompte (AC-9, AC-10), la pièce identique se
//! retrouve quel que soit son genre (AC-6), et la transaction d'une pièce tient
//! la sentinelle de société (AC-4, mutation 8). Fixtures fictives ; décomptes
//! posés par SQL direct.

use chrono::{NaiveDate, NaiveDateTime};
use kesh_db::repositories::vat_return_documents::{self as vrd, NewVatReturnDocument};
use kesh_db::repositories::vat_returns as vr;
use kesh_db::test_fixtures::{seed_accounting_company, sonde_verrou_nowait};
use sqlx::MySqlPool;

/// Un instant UTC naïf, à la milliseconde.
fn t(jour: u32, ms: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 5, jour)
        .unwrap()
        .and_hms_milli_opt(10, 0, 0, ms)
        .unwrap()
}

/// Une seconde société et son utilisateur.
async fn societe_b(pool: &MySqlPool) -> (i64, i64) {
    let c: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Société B', 'Rue 2, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let u = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin_b', '$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams', 'Admin', \
         TRUE, ?)",
    )
    .bind(c)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    (c, u)
}

/// Un décompte initial déposé de la période `period` de 2026 ; rend son id.
async fn depose(pool: &MySqlPool, c: i64, u: i64, period: i32) -> i64 {
    let (du, au) = match period {
        1 => ("2026-01-01", "2026-03-31"),
        _ => ("2026-04-01", "2026-06-30"),
    };
    sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         xml_sha256, filed_at, filed_by, created_by) VALUES (?, 2026, ?, ?, ?, 'initial', 1, \
         'filed', 'effective', 'quarterly', 'agreed', '{}', FALSE, ?, \
         '2026-04-10 10:00:00.123', ?, ?)",
    )
    .bind(c)
    .bind(period)
    .bind(du)
    .bind(au)
    .bind("ab".repeat(32))
    .bind(u)
    .bind(u)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

fn piece<'a>(
    vat_return_id: i64,
    company_id: i64,
    user: i64,
    sha: &'a str,
    chemin: &'a str,
    kind: &'a str,
    quand: NaiveDateTime,
) -> NewVatReturnDocument<'a> {
    NewVatReturnDocument {
        vat_return_id,
        company_id,
        kind,
        storage_path: chemin,
        original_filename: "confirmation.pdf",
        mime_type: "application/pdf",
        size_bytes: 42,
        sha256: sha,
        uploaded_at: quand,
        uploaded_by: user,
    }
}

/// Insère une pièce dans sa propre transaction (verrous de 84-1 pris d'abord).
async fn inserer(pool: &MySqlPool, p: &NewVatReturnDocument<'_>) -> i64 {
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_update_in_tx(&mut tx, p.company_id, p.vat_return_id)
        .await
        .unwrap();
    let r = vrd::insert_in_tx(&mut tx, p).await.unwrap();
    tx.commit().await.unwrap();
    r.id
}

/// La ligne entière d'un décompte, toutes colonnes en texte.
async fn ligne_entiere(pool: &MySqlPool, id: i64) -> Vec<Option<String>> {
    let colonnes: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(COLUMN_NAME AS CHAR) FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'vat_returns' ORDER BY ORDINAL_POSITION",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    assert!(colonnes.len() > 20, "montage : colonnes de vat_returns");
    let liste = colonnes
        .iter()
        .map(|c| format!("CAST(`{c}` AS CHAR)"))
        .collect::<Vec<_>>()
        .join(", ");
    let ligne = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {liste} FROM vat_returns WHERE id = ?"
    )))
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    use sqlx::Row;
    (0..colonnes.len())
        .map(|i| ligne.get::<Option<String>, _>(i))
        .collect()
}

/// AC-16 — l'insertion d'une pièce ne change aucune colonne du décompte ;
/// `rf_reference` et `amount_due` restent `NULL` (C-0-11).
#[sqlx::test(migrations = "./test-schema")]
async fn piece_ne_modifie_pas_le_decompte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = depose(&pool, s.company_id, s.admin_user_id, 1).await;
    let avant = ligne_entiere(&pool, id).await;
    let sha = "cd".repeat(32);
    let chemin = format!("{sha}.pdf");
    inserer(
        &pool,
        &piece(
            id,
            s.company_id,
            s.admin_user_id,
            &sha,
            &chemin,
            "portal_pdf",
            t(10, 5),
        ),
    )
    .await;
    assert_eq!(ligne_entiere(&pool, id).await, avant);
    let (rf, montant): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT rf_reference, CAST(amount_due AS CHAR) FROM vat_returns WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((rf, montant), (None, None));
}

/// AC-9, AC-10, AC-6 — les lectures filtrent la société et le décompte ; la
/// liste est triée par `uploaded_at` puis `id` ; `uploaded_at` est celui passé
/// par l'appelant ; la pièce identique se retrouve quel que soit son genre.
#[sqlx::test(migrations = "./test-schema")]
async fn pieces_listees_par_societe_et_decompte(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let (cb, ub) = societe_b(&pool).await;
    let a1 = depose(&pool, s.company_id, s.admin_user_id, 1).await;
    let a2 = depose(&pool, s.company_id, s.admin_user_id, 2).await;
    let b1 = depose(&pool, cb, ub, 1).await;
    let (sha1, sha2, sha3) = ("11".repeat(32), "22".repeat(32), "33".repeat(32));
    let (p1, p2, p3) = (
        format!("{sha1}.pdf"),
        format!("{sha2}.xml"),
        format!("{sha3}.pdf"),
    );
    let u = s.admin_user_id;
    // Insérée en premier, mais datée plus tard : le tri suit `uploaded_at`.
    let tard = inserer(
        &pool,
        &piece(a1, s.company_id, u, &sha1, &p1, "other", t(12, 0)),
    )
    .await;
    let tot = inserer(
        &pool,
        &piece(a1, s.company_id, u, &sha2, &p2, "xml_sent", t(11, 0)),
    )
    .await;
    inserer(
        &pool,
        &piece(a2, s.company_id, u, &sha3, &p3, "portal_pdf", t(11, 0)),
    )
    .await;
    inserer(
        &pool,
        &piece(b1, cb, ub, &sha1, &p1, "portal_pdf", t(11, 0)),
    )
    .await;

    let liste = vrd::list_by_return(&pool, s.company_id, a1).await.unwrap();
    assert_eq!(
        liste.iter().map(|p| p.id).collect::<Vec<_>>(),
        vec![tot, tard]
    );
    assert_eq!(liste[0].uploaded_at, t(11, 0));
    assert!(
        liste
            .iter()
            .all(|p| p.company_id == s.company_id && p.vat_return_id == a1)
    );
    // Le décompte d'une autre société : rien, même par son identifiant.
    assert!(
        vrd::list_by_return(&pool, s.company_id, b1)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(vrd::list_by_return(&pool, cb, b1).await.unwrap().len(), 1);
    // `find_scoped` : société, décompte et identifiant.
    assert!(
        vrd::find_scoped(&pool, s.company_id, a1, tard)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        vrd::find_scoped(&pool, s.company_id, a2, tard)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        vrd::find_scoped(&pool, cb, a1, tard)
            .await
            .unwrap()
            .is_none()
    );
    // La pièce identique, quel que soit son genre (clé `(vat_return_id, sha256)`).
    let mut tx = pool.begin().await.unwrap();
    let meme = vrd::find_same_in_tx(&mut tx, s.company_id, a1, &sha2)
        .await
        .unwrap()
        .expect("pièce identique");
    assert_eq!((meme.id, meme.kind.as_str()), (tot, "xml_sent"));
    assert!(
        vrd::find_same_in_tx(&mut tx, cb, a1, &sha2)
            .await
            .unwrap()
            .is_none()
    );
    tx.rollback().await.unwrap();
}

/// AC-4, mutation 8 — la transaction d'une pièce tient la sentinelle de société
/// (`FOR UPDATE`) **avant** l'insertion : une sonde partagée sur la ligne
/// `companies` échoue jusqu'au commit. Le verrou de clé étrangère de l'`INSERT`
/// seul (partagé) laisserait passer la sonde partagée.
#[sqlx::test(migrations = "./test-schema")]
async fn la_sentinelle_est_tenue_pendant_l_insertion(pool: MySqlPool) {
    const SONDE: &str = "SELECT id FROM companies WHERE id = ? LOCK IN SHARE MODE NOWAIT";
    let s = seed_accounting_company(&pool).await.unwrap();
    let id = depose(&pool, s.company_id, s.admin_user_id, 1).await;
    assert!(
        sonde_verrou_nowait(&pool, SONDE, s.company_id).await,
        "témoin"
    );
    let sha = "ef".repeat(32);
    let chemin = format!("{sha}.pdf");
    let p = piece(
        id,
        s.company_id,
        s.admin_user_id,
        &sha,
        &chemin,
        "other",
        t(10, 0),
    );
    // Témoin négatif : l'insertion seule (sans la sentinelle) laisse passer la
    // sonde partagée — c'est ce qui rend la sonde probante.
    let mut sans = pool.begin().await.unwrap();
    vrd::insert_in_tx(&mut sans, &p).await.unwrap();
    assert!(
        sonde_verrou_nowait(&pool, SONDE, s.company_id).await,
        "le verrou de clé étrangère seul est partagé"
    );
    sans.rollback().await.unwrap();
    // La transaction de la story : `lock_for_update_in_tx` puis l'insertion.
    let mut tx = pool.begin().await.unwrap();
    vr::lock_for_update_in_tx(&mut tx, s.company_id, id)
        .await
        .unwrap();
    vrd::insert_in_tx(&mut tx, &p).await.unwrap();
    assert!(
        !sonde_verrou_nowait(&pool, SONDE, s.company_id).await,
        "la sentinelle de société doit être tenue jusqu'au commit"
    );
    tx.commit().await.unwrap();
    assert!(sonde_verrou_nowait(&pool, SONDE, s.company_id).await);
}
