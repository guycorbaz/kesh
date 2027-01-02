//! Story 84-1 (AC-2 à AC-4) — les contraintes de `vat_returns`,
//! `vat_return_lines` et `vat_return_documents`, en SQL direct sur le squash :
//! chaque ligne qui viole une contrainte est refusée par la base,
//! indépendamment du dépôt ; l'unicité partielle (`current_slot`) admet ce
//! qu'elle doit admettre.

use sqlx::MySqlPool;

async fn societe(pool: &MySqlPool, nom: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES (?, 'Rue 1, 1000 Lausanne', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .bind(nom)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn utilisateur(pool: &MySqlPool, c: i64) -> i64 {
    sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES (?, '$argon2id$v=19$m=19456,t=2,p=1$QUJDRA$YWJjZGVmZ2hpams', 'Admin', TRUE, ?)",
    )
    .bind(format!("u{c}"))
    .bind(c)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Une ligne de `vat_returns` ; `champs` remplace des valeurs de la ligne
/// minimale valide (un brouillon `initial` de la période 1 de 2026), par nom de
/// colonne → expression SQL littérale.
#[derive(Clone)]
struct Decompte {
    c: i64,
    u: i64,
    champs: Vec<(&'static str, String)>,
}

impl Decompte {
    fn new(c: i64, u: i64) -> Self {
        Decompte {
            c,
            u,
            champs: Vec::new(),
        }
    }

    fn avec(mut self, colonne: &'static str, valeur: &str) -> Self {
        self.champs.retain(|(k, _)| *k != colonne);
        self.champs.push((colonne, valeur.to_string()));
        self
    }

    fn depose(self) -> Self {
        let u = self.u.to_string();
        self.avec("status", "'filed'")
            .avec("filed_at", "'2026-04-10 10:00:00'")
            .avec("filed_by", &u)
    }

    fn rouvert(self) -> Self {
        let u = self.u.to_string();
        self.depose()
            .avec("status", "'reopened'")
            .avec("reopened_at", "'2026-05-01 09:00:00'")
            .avec("reopened_by", &u)
            .avec("reopen_reason", "'Erreur de saisie'")
    }

    async fn inserer(&self, pool: &MySqlPool) -> Result<i64, sqlx::Error> {
        let mut cols: Vec<(&str, String)> = vec![
            ("company_id", self.c.to_string()),
            ("year", "2026".into()),
            ("period", "1".into()),
            ("period_start", "'2026-01-01'".into()),
            ("period_end", "'2026-03-31'".into()),
            ("kind", "'initial'".into()),
            ("revision", "1".into()),
            ("status", "'draft'".into()),
            ("method", "'effective'".into()),
            ("periodicity", "'quarterly'".into()),
            ("consideration", "'agreed'".into()),
            ("figures", "'{}'".into()),
            ("rounding_5ct", "FALSE".into()),
            ("created_by", self.u.to_string()),
        ];
        for (k, v) in &self.champs {
            match cols.iter_mut().find(|(c, _)| c == k) {
                Some(e) => e.1 = v.clone(),
                None => cols.push((k, v.clone())),
            }
        }
        let noms: Vec<&str> = cols.iter().map(|(k, _)| *k).collect();
        let valeurs: Vec<&str> = cols.iter().map(|(_, v)| v.as_str()).collect();
        let sql = format!(
            "INSERT INTO vat_returns ({}) VALUES ({})",
            noms.join(", "),
            valeurs.join(", ")
        );
        sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
            .execute(pool)
            .await
            .map(|r| r.last_insert_id() as i64)
    }
}

fn refus_check(r: &Result<i64, sqlx::Error>, quoi: &str) {
    let numero = r
        .as_ref()
        .err()
        .and_then(|e| e.as_database_error())
        .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .map(|m| m.number());
    assert!(
        matches!(numero, Some(4025) | Some(3819)),
        "{quoi} : CHECK attendu, reçu {r:?}"
    );
}

fn refus_unique(r: &Result<i64, sqlx::Error>, quoi: &str) {
    let numero = r
        .as_ref()
        .err()
        .and_then(|e| e.as_database_error())
        .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .map(|m| m.number());
    assert_eq!(numero, Some(1062), "{quoi} : doublon attendu, reçu {r:?}");
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_de_vat_returns_refuse_sa_ligne(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let u = utilisateur(&pool, c).await;
    let d = || Decompte::new(c, u);
    // La ligne minimale passe (puis on la retire pour ne pas gêner l'unicité).
    let id = d().inserer(&pool).await.unwrap();
    sqlx::query("DELETE FROM vat_returns WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    let cas: Vec<(&str, Decompte)> = vec![
        ("kind inconnu", d().avec("kind", "'autre'")),
        ("kind en casse", d().avec("kind", "'Initial'")),
        ("status inconnu", d().avec("status", "'autre'")),
        ("status en casse", d().depose().avec("status", "'Filed'")),
        ("method inconnue", d().avec("method", "'Effective'")),
        ("periodicity inconnue", d().avec("periodicity", "'weekly'")),
        (
            "consideration inconnue",
            d().avec("consideration", "'Agreed'"),
        ),
        ("année 999", d().avec("year", "999")),
        ("année 10000", d().avec("year", "10000")),
        ("période 13", d().avec("period", "13")),
        ("période −1", d().avec("period", "-1")),
        ("fin avant début", d().avec("period_end", "'2025-12-31'")),
        (
            "annual en période 3",
            d().avec("kind", "'annual'").avec("period", "3"),
        ),
        ("initial en période 0", d().avec("period", "0")),
        ("initial révision 2", d().avec("revision", "2")),
        (
            "révision 0",
            d().avec("kind", "'correction'").avec("revision", "0"),
        ),
        ("filed sans filed_at", d().depose().avec("filed_at", "NULL")),
        ("filed sans filed_by", d().depose().avec("filed_by", "NULL")),
        (
            "draft avec filed_at",
            d().avec("filed_at", "'2026-04-10 10:00:00'"),
        ),
        (
            "reopened sans motif",
            d().rouvert().avec("reopen_reason", "NULL"),
        ),
        (
            "reopened sans instant",
            d().rouvert().avec("reopened_at", "NULL"),
        ),
        ("motif blanc", d().depose().avec("reopen_reason", "'   '")),
        (
            "xml_sha256 en majuscules",
            d().depose()
                .avec("xml_sha256", &format!("'{}'", "A".repeat(64))),
        ),
        (
            "xml_sha256 de 63 caractères",
            d().depose()
                .avec("xml_sha256", &format!("'{}'", "a".repeat(63))),
        ),
        (
            "rf avec un blanc",
            d().avec("rf_reference", "'RF18 539007547034'"),
        ),
        (
            "rf en minuscules",
            d().avec("rf_reference", "'rf18539007547034'"),
        ),
    ];
    for (quoi, decompte) in &cas {
        refus_check(&decompte.inserer(&pool).await, quoi);
    }
    // JSON invalide : refusé par `json_valid`.
    assert!(
        d().avec("figures", "'pas du json'")
            .inserer(&pool)
            .await
            .is_err(),
        "JSON invalide admis"
    );
    // `initial` avec une version remplacée.
    let ancienne = d().rouvert().inserer(&pool).await.unwrap();
    refus_check(
        &d().avec("period", "2")
            .avec("supersedes_id", &ancienne.to_string())
            .inserer(&pool)
            .await,
        "initial avec supersedes_id",
    );
    // Valeurs admises : rf normalisée, xml en minuscules, montant négatif.
    d().depose()
        .avec("period", "4")
        .avec("rf_reference", "'RF18539007547034'")
        .avec("xml_sha256", &format!("'{}'", "0f".repeat(32)))
        .avec("amount_due", "-12.3456")
        .inserer(&pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn l_unicite_partielle_admet_et_refuse_ce_qu_elle_doit(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    let u = utilisateur(&pool, c).await;
    let ub = utilisateur(&pool, b).await;
    let d = || Decompte::new(c, u);
    let effacer = || async {
        sqlx::query("UPDATE vat_returns SET supersedes_id = NULL")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM vat_returns")
            .execute(&pool)
            .await
            .unwrap();
    };

    // Deux `filed` de la même période : refusés.
    d().depose().inserer(&pool).await.unwrap();
    refus_unique(
        &d().depose()
            .avec("kind", "'correction'")
            .avec("revision", "2")
            .inserer(&pool)
            .await,
        "deux filed",
    );
    // `filed` + `reopened` : refusés.
    refus_unique(
        &d().rouvert()
            .avec("kind", "'correction'")
            .avec("revision", "2")
            .inserer(&pool)
            .await,
        "filed + reopened",
    );
    effacer().await;

    // `reopened` + `draft` : admis ; deux `draft` : refusés.
    let r = d().rouvert().inserer(&pool).await.unwrap();
    d().avec("kind", "'correction'")
        .avec("revision", "2")
        .avec("supersedes_id", &r.to_string())
        .inserer(&pool)
        .await
        .unwrap();
    refus_unique(
        &d().avec("kind", "'correction'")
            .avec("revision", "3")
            .inserer(&pool)
            .await,
        "deux draft",
    );
    effacer().await;

    // `filed` + `superseded` × 2 : admis.
    let s1 = d()
        .depose()
        .avec("status", "'superseded'")
        .inserer(&pool)
        .await
        .unwrap();
    let s2 = d()
        .depose()
        .avec("status", "'superseded'")
        .avec("kind", "'correction'")
        .avec("revision", "2")
        .avec("supersedes_id", &s1.to_string())
        .inserer(&pool)
        .await
        .unwrap();
    d().depose()
        .avec("kind", "'correction'")
        .avec("revision", "3")
        .avec("supersedes_id", &s2.to_string())
        .inserer(&pool)
        .await
        .unwrap();
    // Deux pointeurs vers la même version : refusés.
    refus_unique(
        &d().avec("kind", "'correction'")
            .avec("revision", "4")
            .avec("supersedes_id", &s2.to_string())
            .inserer(&pool)
            .await,
        "deux supersedes_id vers la même version",
    );
    // Même période, autre société ou autre année : admis.
    Decompte::new(b, ub).depose().inserer(&pool).await.unwrap();
    d().depose()
        .avec("year", "2027")
        .avec("period_start", "'2027-01-01'")
        .avec("period_end", "'2027-03-31'")
        .inserer(&pool)
        .await
        .unwrap();
    // `annual` (période 0) et `initial` période 1 de la même année : admis.
    d().depose()
        .avec("kind", "'annual'")
        .avec("period", "0")
        .avec("period_end", "'2026-12-31'")
        .inserer(&pool)
        .await
        .unwrap();
}

#[allow(clippy::too_many_arguments)]
async fn ligne(
    pool: &MySqlPool,
    vr: i64,
    c: i64,
    vat_role: &str,
    form_box: &str,
    rate: &str,
    amount: &str,
    base: &str,
) -> Result<i64, sqlx::Error> {
    let sql = format!(
        "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
         journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
         vat_code_id, vat_code, rate_category, vat_role, line_amount, form_box, rate, amount, \
         base_amount) VALUES (?, ?, 1, 1, 1, '2026-02-01', 1, '3200', 1, 'V81', 'normal', {vat_role}, \
         -100, {form_box}, {rate}, {amount}, {base})"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(vr)
        .bind(c)
        .execute(pool)
        .await
        .map(|r| r.last_insert_id() as i64)
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_des_lignes_refuse_sa_ligne(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let u = utilisateur(&pool, c).await;
    let vr = Decompte::new(c, u).inserer(&pool).await.unwrap();
    ligne(&pool, vr, c, "'base'", "302", "8.1", "0", "100")
        .await
        .unwrap();
    ligne(&pool, vr, c, "'base'", "NULL", "NULL", "0", "0")
        .await
        .unwrap();
    ligne(&pool, vr, c, "'tax'", "302", "8.1", "-8.1", "0")
        .await
        .unwrap();
    refus_check(
        &ligne(&pool, vr, c, "'Base'", "302", "8.1", "0", "100").await,
        "vat_role en casse",
    );
    refus_check(
        &ligne(&pool, vr, c, "'autre'", "302", "8.1", "0", "100").await,
        "vat_role inconnu",
    );
    refus_check(
        &ligne(&pool, vr, c, "'base'", "99", "NULL", "0", "1").await,
        "form_box 99",
    );
    refus_check(
        &ligne(&pool, vr, c, "'base'", "1000", "NULL", "0", "1").await,
        "form_box 1000",
    );
    refus_check(
        &ligne(&pool, vr, c, "'base'", "NULL", "NULL", "0", "5").await,
        "sans chiffre avec une base",
    );
    refus_check(
        &ligne(&pool, vr, c, "'tax'", "NULL", "NULL", "1", "0").await,
        "sans chiffre avec un impôt",
    );
    refus_check(
        &ligne(&pool, vr, c, "'base'", "NULL", "8.1", "0", "0").await,
        "sans chiffre avec un taux",
    );
    // Clé étrangère RESTRICT : un décompte qui porte des lignes ne se supprime
    // pas.
    assert!(
        sqlx::query("DELETE FROM vat_returns WHERE id = ?")
            .bind(vr)
            .execute(&pool)
            .await
            .is_err()
    );
}

async fn piece(
    pool: &MySqlPool,
    vr: i64,
    c: i64,
    u: i64,
    kind: &str,
    sha: &str,
    taille: i64,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_by) \
         VALUES (?, ?, ?, CONCAT(?, '.pdf'), 'confirmation.pdf', 'application/pdf', ?, ?, ?)",
    )
    .bind(vr)
    .bind(c)
    .bind(kind)
    .bind(sha)
    .bind(taille)
    .bind(sha)
    .bind(u)
    .execute(pool)
    .await
    .map(|r| r.last_insert_id() as i64)
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_des_pieces_refuse_sa_ligne(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let u = utilisateur(&pool, c).await;
    let vr = Decompte::new(c, u).depose().inserer(&pool).await.unwrap();
    let autre = Decompte::new(c, u)
        .depose()
        .avec("period", "2")
        .inserer(&pool)
        .await
        .unwrap();
    let h = "a".repeat(64);
    piece(&pool, vr, c, u, "portal_pdf", &h, 10).await.unwrap();
    // La même pièce à un autre décompte : admise.
    piece(&pool, autre, c, u, "xml_sent", &h, 10).await.unwrap();
    refus_unique(
        &piece(&pool, vr, c, u, "other", &h, 10).await,
        "doublon (vat_return_id, sha256)",
    );
    refus_check(
        &piece(&pool, vr, c, u, "Portal_pdf", &"b".repeat(64), 1).await,
        "genre en casse",
    );
    refus_check(
        &piece(&pool, vr, c, u, "inconnu", &"b".repeat(64), 1).await,
        "genre inconnu",
    );
    refus_check(
        &piece(&pool, vr, c, u, "other", &"B".repeat(64), 1).await,
        "sha256 en majuscules",
    );
    refus_check(
        &piece(&pool, vr, c, u, "other", &"b".repeat(63), 1).await,
        "sha256 de 63 caractères",
    );
    refus_check(
        &piece(&pool, vr, c, u, "other", &"c".repeat(64), -1).await,
        "taille négative",
    );
    // Nom de fichier et chemin blancs.
    let r = sqlx::query(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_by) \
         VALUES (?, ?, 'other', ' ', 'x.pdf', 'application/pdf', 1, ?, ?)",
    )
    .bind(vr)
    .bind(c)
    .bind("d".repeat(64))
    .bind(u)
    .execute(&pool)
    .await
    .map(|r| r.last_insert_id() as i64);
    refus_check(&r, "chemin blanc");
    let r = sqlx::query(
        "INSERT INTO vat_return_documents (vat_return_id, company_id, kind, storage_path, \
         original_filename, mime_type, size_bytes, sha256, uploaded_by) \
         VALUES (?, ?, 'other', 'e.pdf', '  ', 'application/pdf', 1, ?, ?)",
    )
    .bind(vr)
    .bind(c)
    .bind("e".repeat(64))
    .bind(u)
    .execute(&pool)
    .await
    .map(|r| r.last_insert_id() as i64);
    refus_check(&r, "nom de fichier blanc");
    // Aucune suppression d'un décompte qui porte une pièce (RESTRICT).
    assert!(
        sqlx::query("DELETE FROM vat_returns WHERE id = ?")
            .bind(vr)
            .execute(&pool)
            .await
            .is_err()
    );
}
