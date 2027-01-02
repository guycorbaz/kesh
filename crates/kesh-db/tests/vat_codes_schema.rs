//! Story tva1-1a (AC-2, AC-3) — les contraintes de `vat_codes` et de
//! `vat_code_equivalences`, en SQL direct sur le squash : chaque ligne qui viole
//! une contrainte est refusée par la base, indépendamment de l'API.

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

/// Insère un code ; `colonnes` et `valeurs` complètent la ligne minimale.
async fn inserer(
    pool: &MySqlPool,
    company_id: i64,
    code: &str,
    extra: &str,
) -> Result<i64, sqlx::Error> {
    let sql = format!(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective{}) \
         VALUES (?, ?, 'Libellé', 'sale', 'normal', TRUE{}) RETURNING id",
        extra.split('|').next().unwrap_or(""),
        extra.split('|').nth(1).unwrap_or("")
    );
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(code)
        .fetch_one(pool)
        .await
}

fn est_refus_de_contrainte(e: &sqlx::Error) -> bool {
    let msg = e.to_string();
    msg.contains("CONSTRAINT") || msg.contains("Duplicate") || msg.contains("foreign key")
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_ligne_valide_est_admise(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let id = inserer(&pool, c, "TVA", "").await.unwrap();
    let (pct, version, actif): (rust_decimal::Decimal, i32, bool) =
        sqlx::query_as("SELECT deductible_pct, version, active FROM vat_codes WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(pct, rust_decimal_macros::dec!(100.00));
    assert_eq!(version, 0);
    assert!(actif);
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_de_vat_codes_refuse(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    // Genre inconnu, et la casse compte (BINARY).
    for genre in ["vente", "Sale", "SALE"] {
        let r = sqlx::query(
            "INSERT INTO vat_codes (company_id, code, label, kind, valid_effective) \
             VALUES (?, 'X1', 'L', ?, TRUE)",
        )
        .bind(c)
        .bind(genre)
        .execute(&pool)
        .await;
        assert!(r.is_err(), "genre {genre} admis");
    }
    // Aucune méthode.
    let r = sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind) VALUES (?, 'X2', 'L', 'sale')",
    )
    .bind(c)
    .execute(&pool)
    .await;
    assert!(r.is_err(), "aucune méthode admise");
    // Part déductible hors bornes.
    for pct in ["100.01", "-0.01"] {
        let e = inserer(&pool, c, "X3", &format!(", deductible_pct|, {pct}"))
            .await
            .unwrap_err();
        assert!(est_refus_de_contrainte(&e), "{pct} : {e}");
    }
    // Code et libellé vides, chiffre hors plage, catégorie vide.
    for (code, extra) in [
        ("   ", ""),
        ("X4", ", form_box|, 99"),
        ("X5", ", form_box|, 1000"),
    ] {
        assert!(
            inserer(&pool, c, code, extra).await.is_err(),
            "{code} {extra}"
        );
    }
    let r = sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, valid_effective) \
         VALUES (?, 'X6', '  ', 'sale', TRUE)",
    )
    .bind(c)
    .execute(&pool)
    .await;
    assert!(r.is_err(), "libellé vide admis");
    let r = sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'X7', 'L', 'sale', ' ', TRUE)",
    )
    .bind(c)
    .execute(&pool)
    .await;
    assert!(r.is_err(), "catégorie vide admise");
}

#[sqlx::test(migrations = "./test-schema")]
async fn code_unique_par_societe_a_la_casse_et_au_remplissage_pres(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    inserer(&pool, a, "TVA", "").await.unwrap();
    for doublon in ["TVA", "tva", "TVA "] {
        let e = inserer(&pool, a, doublon, "").await.unwrap_err();
        assert!(e.to_string().contains("Duplicate"), "{doublon:?} : {e}");
    }
    // Admis dans une autre société.
    inserer(&pool, b, "TVA", "").await.unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_des_equivalences_refuse(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let x = inserer(&pool, c, "X", "").await.unwrap();
    let y = inserer(&pool, c, "Y", "").await.unwrap();
    let eq = |code_id: i64, method: &'static str, cible: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
                 VALUES (?, ?, ?)",
            )
            .bind(code_id)
            .bind(method)
            .bind(cible)
            .execute(&pool)
            .await
        }
    };
    eq(x, "net_tax_rate", y).await.unwrap();
    // Méthode inconnue (et casse).
    assert!(eq(x, "tdfn", y).await.is_err());
    assert!(eq(x, "Flat_rate", y).await.is_err());
    // Vers soi-même.
    assert!(
        eq(x, "flat_rate", x).await.is_err(),
        "équivalence vers soi admise"
    );
    // Doublon (code_id, method).
    assert!(eq(x, "net_tax_rate", y).await.is_err());
    // Cible inexistante.
    assert!(eq(x, "flat_rate", y + 1000).await.is_err());
    // La cible ne se supprime pas (RESTRICT) ; la source emporte ses équivalences.
    assert!(
        sqlx::query("DELETE FROM vat_codes WHERE id = ?")
            .bind(y)
            .execute(&pool)
            .await
            .is_err()
    );
    sqlx::query("DELETE FROM vat_codes WHERE id = ?")
        .bind(x)
        .execute(&pool)
        .await
        .unwrap();
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_code_equivalences")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}
