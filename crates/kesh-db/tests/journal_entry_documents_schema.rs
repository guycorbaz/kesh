//! Story 41-3 (AC1) — les contraintes de `journal_entry_documents`, en SQL
//! direct sur le squash : chaque ligne qui viole une contrainte est refusée par
//! la base, indépendamment du dépôt, et les doublons admis le sont.

use kesh_db::repositories::journal_entry_documents::list_all_by_company_on;
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use sqlx::MySqlPool;

/// Une ligne à insérer ; [`Piece::new`] donne une ligne valide, dont chaque test
/// change un champ.
#[derive(Clone)]
struct Piece {
    entry: Option<i64>,
    chemin: String,
    nom: String,
    taille: i64,
    sha: String,
}

impl Piece {
    fn new(entry: Option<i64>, sha: &str) -> Self {
        Piece {
            entry,
            chemin: "piece-fictive.pdf".into(),
            nom: "reçu.pdf".into(),
            taille: 10,
            sha: sha.into(),
        }
    }

    async fn inserer(&self, pool: &MySqlPool, s: &SeededCompany) -> Result<i64, sqlx::Error> {
        sqlx::query(
            "INSERT INTO journal_entry_documents (company_id, journal_entry_id, storage_path, \
             original_filename, size_bytes, sha256, uploaded_by) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(s.company_id)
        .bind(self.entry)
        .bind(&self.chemin)
        .bind(&self.nom)
        .bind(self.taille)
        .bind(&self.sha)
        .bind(s.admin_user_id)
        .execute(pool)
        .await
        .map(|r| r.last_insert_id() as i64)
    }
}

async fn ecriture(pool: &MySqlPool, s: &SeededCompany, numero: i64) -> i64 {
    sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, '2026-02-10', 'OD', 'Écriture fictive')",
    )
    .bind(s.company_id)
    .bind(s.fiscal_year_id)
    .bind(numero)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Le numéro d'erreur MariaDB d'un refus, et le nom de contrainte cherché dans
/// son message.
fn refus(r: Result<i64, sqlx::Error>, numeros: &[u16], contrainte: &str, quoi: &str) {
    let e = r.expect_err(quoi);
    let numero = e
        .as_database_error()
        .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .map(|m| m.number());
    assert!(
        numero.is_some_and(|n| numeros.contains(&n)) && e.to_string().contains(contrainte),
        "{quoi} : refus de `{contrainte}` attendu, reçu {e:?}"
    );
}

/// AC1 — tue M1 (`BINARY` retiré : l'empreinte en majuscules passerait) et M2
/// (`UNIQUE (company_id, sha256)` : le même fichier sur deux écritures serait
/// refusé).
#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_refuse_sa_ligne_et_les_doublons_admis_passent(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let e1 = ecriture(&pool, &s, 1).await;
    let e2 = ecriture(&pool, &s, 2).await;
    let h = "a".repeat(64);

    Piece::new(Some(e1), &h).inserer(&pool, &s).await.unwrap();
    refus(
        Piece::new(Some(e1), &h).inserer(&pool, &s).await,
        &[1062],
        "uq_journal_entry_documents_sha256",
        "le même fichier deux fois sur une écriture",
    );
    // Le même fichier sur une autre écriture, et deux fois parmi les pièces à
    // rattacher (`NULL` n'est pas unique) : admis.
    Piece::new(Some(e2), &h)
        .inserer(&pool, &s)
        .await
        .expect("le même fichier sur deux écritures");
    for _ in 0..2 {
        Piece::new(None, &h)
            .inserer(&pool, &s)
            .await
            .expect("deux pièces à rattacher de même contenu");
    }

    let b = "b".repeat(64);
    let valide = Piece::new(Some(e1), &b);
    let cas = |champ: fn(&mut Piece)| {
        let mut p = valide.clone();
        champ(&mut p);
        p
    };
    for (piece, contrainte, quoi) in [
        (
            cas(|p| p.sha = "B".repeat(64)),
            "chk_journal_entry_documents_sha256",
            "empreinte en majuscules",
        ),
        (
            cas(|p| p.sha = "b".repeat(63)),
            "chk_journal_entry_documents_sha256",
            "empreinte de 63 caractères",
        ),
        (
            cas(|p| p.taille = 0),
            "chk_journal_entry_documents_size",
            "taille nulle",
        ),
        (
            cas(|p| p.taille = -1),
            "chk_journal_entry_documents_size",
            "taille négative",
        ),
        (
            cas(|p| p.nom = "  ".into()),
            "chk_journal_entry_documents_filename",
            "nom blanc",
        ),
        (
            cas(|p| p.chemin = " ".into()),
            "chk_journal_entry_documents_storage_path",
            "chemin blanc",
        ),
    ] {
        refus(
            piece.inserer(&pool, &s).await,
            &[4025, 3819],
            contrainte,
            quoi,
        );
    }
    // Contrôle du montage : la ligne de départ, elle, passe.
    valide.inserer(&pool, &s).await.expect("ligne valide");
}

/// La clé étrangère seule garde la pièce : une écriture supprimée en SQL direct,
/// hors de `delete_in_tx` (qui détache avant elle), laisse sa pièce à rattacher,
/// sans contexte. Tue M4 (`ON DELETE CASCADE` : la pièce disparaîtrait).
#[sqlx::test(migrations = "./test-schema")]
async fn la_cle_etrangere_garde_la_piece_d_une_ecriture_supprimee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let entry = ecriture(&pool, &s, 1).await;
    let id = Piece::new(Some(entry), &"a".repeat(64))
        .inserer(&pool, &s)
        .await
        .unwrap();
    sqlx::query("DELETE FROM journal_entries WHERE id = ?")
        .bind(entry)
        .execute(&pool)
        .await
        .expect("suppression");
    let restantes: Vec<(i64, Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT id, journal_entry_id, former_entry_number FROM journal_entry_documents",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(restantes, vec![(id, None, None)]);
}

/// Le CSV trie les pièces par `id`. InnoDB rend déjà les lignes dans l'ordre de
/// la clé primaire : pour que le tri se voie, la base éphémère range ici la
/// table par empreinte, à l'inverse des `id`. Tue M10 (`ORDER BY id` retiré).
#[sqlx::test(migrations = "./test-schema")]
async fn la_liste_d_une_societe_est_triee_par_id(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.expect("seed");
    let mut attendus = Vec::new();
    for c in ["c", "b", "a"] {
        let piece = Piece::new(None, &c.repeat(64));
        attendus.push(piece.inserer(&pool, &s).await.unwrap());
    }
    sqlx::query(
        "ALTER TABLE journal_entry_documents ADD KEY (id), DROP PRIMARY KEY, \
         ADD PRIMARY KEY (sha256, id)",
    )
    .execute(&pool)
    .await
    .expect("table rangée par empreinte");
    let mut conn = pool.acquire().await.unwrap();
    let ids: Vec<i64> = list_all_by_company_on(&mut conn, s.company_id)
        .await
        .unwrap()
        .iter()
        .map(|d| d.id)
        .collect();
    assert_eq!(ids, attendus);
}
