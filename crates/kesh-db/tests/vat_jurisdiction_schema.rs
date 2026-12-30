//! Story 81-1c (AC-1) — les contraintes de la migration
//! `20261205000002_vat_jurisdiction`, éprouvées en SQL direct sur le schéma de
//! test (le squash, tenu égal au schéma des migrations par
//! `test_schema_guard.rs`) :
//!
//! - `jurisdiction` sur les codes, les taux et les inscriptions : `CH` par
//!   défaut, deux lettres majuscules ASCII comparées à l'octet ;
//! - la clé unique des taux `(company_id, jurisdiction, rate, valid_from)` ;
//! - `scheme` des inscriptions : `domestic` par défaut, forme seule ;
//! - le numéro TVA : `CHE` + 9 chiffres pour `CH`, `[A-Z0-9]{2,20}` sinon ;
//! - quatorze rôles de compte, les deux rôles étrangers non singletons.
//!
//! Fixtures fictives.

use kesh_db::test_fixtures::seed_accounting_company;
use sqlx::MySqlPool;

fn refuse(r: Result<(), String>, attendu: &str, cas: &str) {
    match r {
        Err(e) => assert!(e.contains(attendu), "{cas} : attendu {attendu}, reçu : {e}"),
        Ok(()) => panic!("{cas} : attendu le refus ({attendu})"),
    }
}

async fn executer(
    pool: &MySqlPool,
    sql: &str,
    binds: &[&str],
    company_id: i64,
) -> Result<(), String> {
    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(company_id);
    for b in binds {
        q = q.bind(*b);
    }
    q.execute(pool).await.map(|_| ()).map_err(|e| e.to_string())
}

/// Code d'une juridiction donnée (`None` : colonne omise).
async fn code(pool: &MySqlPool, c: i64, nom: &str, jur: Option<&str>) -> Result<(), String> {
    match jur {
        None => {
            executer(
                pool,
                "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective) \
                 VALUES (?, ?, 'Libellé', 'sale', 220, TRUE)",
                &[nom],
                c,
            )
            .await
        }
        Some(j) => {
            executer(
                pool,
                "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
                 jurisdiction) VALUES (?, ?, 'Libellé', 'sale', 220, TRUE, ?)",
                &[nom, j],
                c,
            )
            .await
        }
    }
}

/// Taux `(rate, valid_from)` d'une juridiction donnée (`None` : colonne omise).
async fn taux(
    pool: &MySqlPool,
    c: i64,
    rate: &str,
    du: &str,
    jur: Option<&str>,
) -> Result<(), String> {
    match jur {
        None => {
            executer(
                pool,
                "INSERT INTO vat_rates (company_id, category, label, rate, valid_from) \
                 VALUES (?, 'normal', 'Taux', ?, ?)",
                &[rate, du],
                c,
            )
            .await
        }
        Some(j) => executer(
            pool,
            "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, jurisdiction) \
                 VALUES (?, 'normal', 'Taux', ?, ?, ?)",
            &[rate, du, j],
            c,
        )
        .await,
    }
}

/// Inscription `(jurisdiction, scheme, vat_number)`, colonnes omises si `None`.
async fn inscription(
    pool: &MySqlPool,
    c: i64,
    jur: Option<&str>,
    scheme: Option<&str>,
    numero: &str,
) -> Result<(), String> {
    let mut cols = String::from("company_id, registered_from, vat_number");
    let mut marques = String::from("?, '2025-01-01', ?");
    let mut binds = vec![numero];
    if let Some(j) = jur {
        cols.push_str(", jurisdiction");
        marques.push_str(", ?");
        binds.push(j);
    }
    if let Some(s) = scheme {
        cols.push_str(", scheme");
        marques.push_str(", ?");
        binds.push(s);
    }
    executer(
        pool,
        &format!("INSERT INTO vat_registrations ({cols}) VALUES ({marques})"),
        &binds,
        c,
    )
    .await
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_juridiction_vaut_ch_par_defaut_et_se_controle_a_l_octet(pool: MySqlPool) {
    let c = seed_accounting_company(&pool).await.unwrap().company_id;
    code(&pool, c, "SANSJUR", None).await.unwrap();
    taux(&pool, c, "9.90", "2019-01-01", None).await.unwrap();
    inscription(&pool, c, None, None, "CHE109322551")
        .await
        .unwrap();
    let j: String = sqlx::query_scalar("SELECT jurisdiction FROM vat_codes WHERE code = 'SANSJUR'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(j, "CH");
    // Le semis porte déjà les taux de 2024 : tous, et le taux posé sans colonne, sont `CH`.
    let j: Vec<String> =
        sqlx::query_scalar("SELECT DISTINCT jurisdiction FROM vat_rates WHERE company_id = ?")
            .bind(c)
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(j, ["CH"]);
    let (j, s): (String, String) =
        sqlx::query_as("SELECT jurisdiction, scheme FROM vat_registrations WHERE company_id = ?")
            .bind(c)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((j.as_str(), s.as_str()), ("CH", "domestic"));

    // Forme : minuscules, une lettre, un chiffre — refusés par la contrainte (4025).
    for (i, faux) in ["ch", "C", "C1"].into_iter().enumerate() {
        refuse(
            code(&pool, c, &format!("F{i}"), Some(faux)).await,
            "chk_vat_codes_jurisdiction",
            faux,
        );
        refuse(
            taux(&pool, c, &format!("1.{i}"), "2024-01-01", Some(faux)).await,
            "chk_vat_rates_jurisdiction",
            faux,
        );
        refuse(
            inscription(&pool, c, Some(faux), None, "DE123456789").await,
            "chk_vat_registrations_jurisdiction",
            faux,
        );
    }
    // `CHE` : trois caractères, refusés par la longueur de CHAR(2) (1406 en mode
    // strict), non par la contrainte.
    let r = code(&pool, c, "TROIS", Some("CHE")).await;
    assert!(
        r.as_ref()
            .is_err_and(|e| e.contains("1406") || e.contains("too long")),
        "CHE : attendu 1406, reçu {r:?}"
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn la_cle_des_taux_porte_la_juridiction(pool: MySqlPool) {
    let c = seed_accounting_company(&pool).await.unwrap().company_id;
    taux(&pool, c, "9.90", "2019-01-01", Some("CH"))
        .await
        .unwrap();
    // Même (société, taux, début), autre juridiction : admis.
    taux(&pool, c, "9.90", "2019-01-01", Some("DE"))
        .await
        .unwrap();
    // Même juridiction : refusé par la clé neuve (1062).
    refuse(
        taux(&pool, c, "9.90", "2019-01-01", Some("DE")).await,
        "uq_vat_rates_company_jurisdiction_rate_valid_from",
        "doublon DE",
    );
    refuse(
        taux(&pool, c, "9.90", "2019-01-01", None).await,
        "uq_vat_rates_company_jurisdiction_rate_valid_from",
        "doublon CH",
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn le_regime_et_le_numero_d_une_inscription(pool: MySqlPool) {
    let c = seed_accounting_company(&pool).await.unwrap().company_id;
    // Régime : forme seule, aucune liste fermée.
    refuse(
        inscription(&pool, c, Some("DE"), Some("Oss"), "DE123456789").await,
        "chk_vat_registrations_scheme",
        "Oss",
    );
    inscription(&pool, c, Some("DE"), Some("oss_union"), "DE123456789")
        .await
        .unwrap();
    inscription(&pool, c, Some("FR"), Some("futur_regime"), "FR12345678901")
        .await
        .unwrap();
    // Numéro : CHE + 9 chiffres pour CH, forme large sinon.
    refuse(
        inscription(&pool, c, Some("CH"), None, "DE123456789").await,
        "chk_vat_registrations_vat_number",
        "CH à numéro étranger",
    );
    inscription(&pool, c, Some("DE"), None, "DE123456789")
        .await
        .unwrap();
    inscription(&pool, c, Some("AT"), None, "ATU12345678901234567")
        .await
        .unwrap();
    refuse(
        inscription(&pool, c, Some("DE"), None, "de123456789").await,
        "chk_vat_registrations_vat_number",
        "minuscules",
    );
    inscription(&pool, c, Some("CH"), None, "CHE109322551")
        .await
        .unwrap();
}

#[sqlx::test(migrations = "./test-schema")]
async fn les_roles_de_tva_etrangere_ne_sont_pas_des_singletons(pool: MySqlPool) {
    let c = seed_accounting_company(&pool).await.unwrap().company_id;
    let compte = |numero: &'static str, type_: &'static str, role: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO accounts (company_id, number, name, account_type, role) \
                 VALUES (?, ?, 'Compte', ?, ?)",
            )
            .bind(c)
            .bind(numero)
            .bind(type_)
            .bind(role)
            .execute(&pool)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
        }
    };
    compte("2210", "Liability", "ForeignVatPayable")
        .await
        .unwrap();
    compte("1175", "Asset", "ForeignVatRecoverable")
        .await
        .unwrap();
    compte("1176", "Asset", "ForeignVatRecoverable")
        .await
        .unwrap();
    refuse(
        compte("2211", "Liability", "foreignVatPayable").await,
        "chk_accounts_role",
        "casse",
    );
}
