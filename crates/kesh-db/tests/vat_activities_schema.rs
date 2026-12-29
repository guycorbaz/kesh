//! Story 86-1a (AC-1 f, AC-2 à AC-4) — les contraintes de `vat_activities`,
//! `vat_net_rates` et `vat_codes.activity_id`, en SQL direct sur le squash :
//! chaque ligne qui viole une contrainte est refusée par la base,
//! indépendamment du dépôt ; ce qui doit passer passe (le T0 de la migration).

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

fn numero_erreur(r: &Result<i64, sqlx::Error>) -> Option<u16> {
    r.as_ref()
        .err()
        .and_then(|e| e.as_database_error())
        .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .map(|m| m.number())
}

fn refus_check(r: &Result<i64, sqlx::Error>, quoi: &str) {
    assert!(
        matches!(numero_erreur(r), Some(4025) | Some(3819)),
        "{quoi} : CHECK attendu, reçu {r:?}"
    );
}

fn refus(r: &Result<i64, sqlx::Error>, code: u16, quoi: &str) {
    assert_eq!(
        numero_erreur(r),
        Some(code),
        "{quoi} : {code} attendu, reçu {r:?}"
    );
}

async fn activite(
    pool: &MySqlPool,
    c: i64,
    numero: &str,
    libelle: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query("INSERT INTO vat_activities (company_id, activity_number, label) VALUES (?, ?, ?)")
        .bind(c)
        .bind(numero)
        .bind(libelle)
        .execute(pool)
        .await
        .map(|r| r.last_insert_id() as i64)
}

async fn taux(
    pool: &MySqlPool,
    c: i64,
    a: i64,
    annee: i32,
    methode: &str,
    rate: &str,
    reference: Option<&str>,
) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "INSERT INTO vat_net_rates (company_id, activity_id, year, method, rate, afc_reference) \
         VALUES (?, ?, ?, ?, CAST(? AS DECIMAL(10,4)), ?)",
    )
    .bind(c)
    .bind(a)
    .bind(annee)
    .bind(methode)
    .bind(rate)
    .bind(reference)
    .execute(pool)
    .await
    .map(|r| r.last_insert_id() as i64)
}

/// AC-2 — `vat_activities` : numéro à l'octet, unicité par société, libellé non
/// vide, clé vers la société.
#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_de_vat_activities_refuse_sa_ligne(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let d = societe(&pool, "B").await;
    // Admis : cinq chiffres, code technique.
    assert!(activite(&pool, c, "12345", "Conseil").await.is_ok());
    assert!(activite(&pool, c, "T0005", "Technique").await.is_ok());
    // Le même numéro dans une autre société.
    assert!(activite(&pool, d, "12345", "Conseil").await.is_ok());
    // Numéro mal formé, contrôlé à l'octet (`t0001` refusé).
    for n in ["t0001", "1234", "1234a", "T001", "X0001", "1234 "] {
        refus_check(&activite(&pool, c, n, "x").await, n);
    }
    // Libellé vide ou blanc.
    refus_check(&activite(&pool, c, "22222", "").await, "libellé vide");
    refus_check(&activite(&pool, c, "22223", "   ").await, "libellé blanc");
    // Doublon dans la société.
    refus(&activite(&pool, c, "12345", "Autre").await, 1062, "doublon");
    // Société inconnue.
    refus(
        &activite(&pool, 999_999, "33333", "x").await,
        1452,
        "société",
    );
}

/// AC-3 — `vat_net_rates` : méthode, bornes du taux, année, référence, unicité
/// `(activity_id, year)`, clés.
#[sqlx::test(migrations = "./test-schema")]
async fn chaque_contrainte_de_vat_net_rates_refuse_sa_ligne(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let a = activite(&pool, c, "12345", "Conseil").await.unwrap();
    assert!(
        taux(&pool, c, a, 2025, "net_tax_rate", "6.2", None)
            .await
            .is_ok()
    );
    assert!(
        taux(&pool, c, a, 2026, "flat_rate", "100", Some("AFC-1"))
            .await
            .is_ok()
    );
    refus(
        &taux(&pool, c, a, 2025, "flat_rate", "3", None).await,
        1062,
        "doublon (activité, année)",
    );
    for m in ["effective", "NET_TAX_RATE", ""] {
        refus_check(&taux(&pool, c, a, 2027, m, "3", None).await, m);
    }
    for r in ["0", "-1", "100.01"] {
        refus_check(&taux(&pool, c, a, 2027, "net_tax_rate", r, None).await, r);
    }
    refus_check(
        &taux(&pool, c, a, 999, "net_tax_rate", "3", None).await,
        "année 999",
    );
    refus_check(
        &taux(&pool, c, a, 2027, "net_tax_rate", "3", Some("  ")).await,
        "référence blanche",
    );
    refus(
        &taux(&pool, c, 999_999, 2027, "net_tax_rate", "3", None).await,
        1452,
        "activité inconnue",
    );
    // L'activité ne se supprime pas tant qu'elle a des taux (RESTRICT, jamais CASCADE).
    let r = sqlx::query("DELETE FROM vat_activities WHERE id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .map(|_| 0i64);
    refus(&r, 1451, "suppression d'une activité qui a des taux");
}

/// AC-4 — `vat_codes.activity_id` : `NULL` par défaut, clé `RESTRICT` vers
/// l'activité, aucun `CHECK` de règle.
#[sqlx::test(migrations = "./test-schema")]
async fn le_code_d_activite_d_un_code_tva(pool: MySqlPool) {
    let c = societe(&pool, "A").await;
    let a = activite(&pool, c, "12345", "Conseil").await.unwrap();
    let code = sqlx::query(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
            valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'V1', 'Vente', 'sale', 'normal', TRUE, FALSE, FALSE, 100)",
    )
    .bind(c)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let lu: Option<i64> = sqlx::query_scalar("SELECT activity_id FROM vat_codes WHERE id = ?")
        .bind(code)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(lu, None, "un code sans activité reçoit NULL");
    sqlx::query("UPDATE vat_codes SET activity_id = ? WHERE id = ?")
        .bind(a)
        .bind(code)
        .execute(&pool)
        .await
        .expect("aucun CHECK : la règle vit dans kesh-core");
    let r = sqlx::query("UPDATE vat_codes SET activity_id = 999999 WHERE id = ?")
        .bind(code)
        .execute(&pool)
        .await
        .map(|_| 0i64);
    refus(&r, 1452, "activité inconnue");
    let r = sqlx::query("DELETE FROM vat_activities WHERE id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .map(|_| 0i64);
    refus(&r, 1451, "suppression d'une activité employée");
}
