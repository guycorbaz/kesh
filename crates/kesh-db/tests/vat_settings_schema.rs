//! Story tva1-3 (AC-2, AC-3) — les contraintes de `vat_registrations` et de
//! `vat_years`, en SQL direct sur le squash : chaque ligne qui viole une
//! contrainte est refusée par la base, indépendamment de l'API.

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

async fn inscription(
    pool: &MySqlPool,
    c: i64,
    du: &str,
    au: Option<&str>,
    numero: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO vat_registrations (company_id, registered_from, registered_to, vat_number) \
         VALUES (?, ?, ?, ?)",
    )
    .bind(c)
    .bind(du)
    .bind(au)
    .bind(numero)
    .execute(pool)
    .await
    .map(|_| ())
}

/// Insère une année ; `extra` = `colonnes|valeurs` en plus de la ligne minimale.
async fn annee(
    pool: &MySqlPool,
    c: i64,
    year: i64,
    method: &str,
    periodicity: &str,
    consideration: &str,
    extra: &str,
) -> Result<(), sqlx::Error> {
    let sql = format!(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration{}) \
         VALUES (?, ?, ?, ?, ?{})",
        extra.split('|').next().unwrap_or(""),
        extra.split('|').nth(1).unwrap_or("")
    );
    sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(c)
        .bind(year)
        .bind(method)
        .bind(periodicity)
        .bind(consideration)
        .execute(pool)
        .await
        .map(|_| ())
}

#[sqlx::test(migrations = "./test-schema")]
async fn des_lignes_valides_sont_admises_avec_leurs_defauts(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    inscription(&pool, c, "2026-01-01", None, "CHE109322551")
        .await
        .unwrap();
    inscription(&pool, c, "2020-01-01", Some("2020-01-01"), "CHE109322551")
        .await
        .unwrap();
    annee(&pool, c, 2026, "effective", "quarterly", "agreed", "")
        .await
        .unwrap();
    let (prix, arrondi, version): (bool, bool, i32) = sqlx::query_as(
        "SELECT prices_include_vat, round_payable_to_5ct, version FROM vat_years WHERE year = 2026",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!prix && !arrondi);
    assert_eq!(version, 0);
    for (m, p, k) in [
        ("net_tax_rate", "half_yearly", "received"),
        ("flat_rate", "monthly", "agreed"),
        ("effective", "yearly", "agreed"),
    ] {
        let y = 2000 + i64::from(p.len() as u8) + i64::from(m.len() as u8);
        annee(&pool, c, y, m, p, k, "").await.unwrap();
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_de_vat_registrations_refuse(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    // Témoin : une ligne valide passe (sans lui, une table absente ferait passer
    // à vide chaque refus ci-dessous — constaté au premier passage rouge).
    inscription(&pool, c, "2026-01-01", Some("2026-01-01"), "CHE109322551")
        .await
        .unwrap();
    // Fin avant le début.
    assert!(
        inscription(&pool, c, "2026-02-01", Some("2026-01-31"), "CHE109322551")
            .await
            .is_err()
    );
    // Numéros non normalisés, ou en minuscules (BINARY).
    for n in [
        "CHE12345678",
        "CHE-123.456.789",
        "che109322551",
        "CHE1093225510",
        "CHE109322551 TVA",
    ] {
        assert!(
            inscription(&pool, c, "2026-01-01", None, n).await.is_err(),
            "numéro {n} admis"
        );
    }
    // Société inexistante.
    assert!(
        inscription(&pool, c + 1000, "2026-01-01", None, "CHE109322551")
            .await
            .is_err()
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_de_vat_years_refuse(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    for y in [999, 10000] {
        assert!(
            annee(&pool, c, y, "effective", "quarterly", "agreed", "")
                .await
                .is_err(),
            "année {y} admise"
        );
    }
    for m in ["tdfn", "Effective", "EFFECTIVE", ""] {
        assert!(
            annee(&pool, c, 2026, m, "quarterly", "agreed", "")
                .await
                .is_err(),
            "méthode {m} admise"
        );
    }
    for p in ["weekly", "Quarterly", "semestrial"] {
        assert!(
            annee(&pool, c, 2026, "effective", p, "agreed", "")
                .await
                .is_err(),
            "périodicité {p} admise"
        );
    }
    for k in ["convenu", "Agreed"] {
        assert!(
            annee(&pool, c, 2026, "effective", "quarterly", k, "")
                .await
                .is_err(),
            "mode {k} admis"
        );
    }
    for r in ["''", "'   '"] {
        assert!(
            annee(
                &pool,
                c,
                2026,
                "effective",
                "quarterly",
                "received",
                &format!(", afc_reference|, {r}")
            )
            .await
            .is_err(),
            "référence {r} admise"
        );
    }
    annee(
        &pool,
        c,
        2026,
        "effective",
        "quarterly",
        "received",
        ", afc_reference, received_authorized_on|, 'AFC-1', '2025-11-01'",
    )
    .await
    .unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn une_annee_par_societe(pool: MySqlPool) {
    let a = societe(&pool, "A").await;
    let b = societe(&pool, "B").await;
    annee(&pool, a, 2026, "effective", "quarterly", "agreed", "")
        .await
        .unwrap();
    assert!(
        annee(&pool, a, 2026, "net_tax_rate", "half_yearly", "agreed", "")
            .await
            .is_err(),
        "doublon (company_id, year) admis"
    );
    annee(&pool, b, 2026, "effective", "quarterly", "agreed", "")
        .await
        .unwrap();
}
