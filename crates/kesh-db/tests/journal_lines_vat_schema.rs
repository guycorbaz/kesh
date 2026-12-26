//! Story tva1-4a (AC-1) — les contraintes de la migration
//! `20261204000001_journal_lines_vat`, éprouvées en SQL direct sur le schéma de
//! test (le squash, tenu égal au schéma des migrations par
//! `test_schema_guard.rs`) :
//!
//! - `journal_entry_lines` : rôle TVA fermé à l'octet (`chk_jel_vat_role`),
//!   quatre colonnes ensemble ou aucune (`chk_jel_vat_all_or_none`), groupe
//!   1-999 (`chk_jel_vat_group`), base déclarée positive et réservée aux lignes
//!   de TVA (`chk_jel_vat_base_amount`), code existant (`fk_jel_vat_code`) ;
//! - `accounts` : quatorze rôles depuis la Story 81-1c (`chk_accounts_role`,
//!   douze à la tva1-4a — la couverture des deux rôles étrangers est dans
//!   `vat_jurisdiction_schema.rs`), les deux rôles différés
//!   admis et non singletons, un rôle inconnu refusé ; défaut d'un compte vers
//!   un code existant (`fk_accounts_default_vat_code`).
//!
//! Une ligne sans attribut de TVA passe chaque contrainte. Fixtures fictives.

use kesh_db::test_fixtures::seed_accounting_company;
use sqlx::MySqlPool;

/// Code TVA minimal de la société ; rend son identifiant.
async fn code(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, ?, 'Libellé', 'sale', 'normal', TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// En-tête d'écriture ; rend son identifiant.
async fn ecriture(pool: &MySqlPool, company_id: i64, fy: i64, numero: i64) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, '2025-03-01', 'OD', 'Test') RETURNING id",
    )
    .bind(company_id)
    .bind(fy)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Insère une ligne au débit de 100 ; `vat` = (code, rôle, groupe, base).
async fn ligne(
    pool: &MySqlPool,
    entry: i64,
    account: i64,
    ordre: i32,
    vat: (Option<i64>, Option<&str>, Option<i64>, Option<&str>),
) -> Result<(), String> {
    sqlx::query(
        "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
         vat_code_id, vat_role, vat_group, vat_base_amount) VALUES (?, ?, ?, 100, 0, ?, ?, ?, ?)",
    )
    .bind(entry)
    .bind(account)
    .bind(ordre)
    .bind(vat.0)
    .bind(vat.1)
    .bind(vat.2)
    .bind(vat.3)
    .execute(pool)
    .await
    .map(|_| ())
    .map_err(|e| e.to_string())
}

fn refuse(r: Result<(), String>, contrainte: &str, cas: &str) {
    match r {
        Err(e) => assert!(
            e.contains(contrainte),
            "{cas} : attendu {contrainte}, reçu : {e}"
        ),
        Ok(()) => panic!("{cas} : attendu le refus de {contrainte}"),
    }
}

#[sqlx::test(migrations = "./test-schema")]
async fn les_contraintes_de_la_ligne_codee(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    let compte = s.accounts["4000"];
    let x = code(&pool, c, "X").await;
    let e = ecriture(&pool, c, s.fiscal_year_id, 1).await;
    let mut n = 0;
    let mut essai = |v| {
        n += 1;
        ligne(&pool, e, compte, n, v)
    };

    // Ligne sans attribut : passe.
    essai((None, None, None, None)).await.unwrap();
    // Lignes codées valides : base, TVA avec base déclarée, rôles différés.
    essai((Some(x), Some("base"), Some(1), None)).await.unwrap();
    essai((Some(x), Some("tax"), Some(1), Some("12.5000")))
        .await
        .unwrap();
    essai((Some(x), Some("base_deferred"), Some(999), None))
        .await
        .unwrap();
    essai((Some(x), Some("tax_deferred"), Some(2), Some("1")))
        .await
        .unwrap();

    // Rôle : la casse compte (BINARY), et un rôle inconnu est refusé.
    for role in ["Tax", "BASE", "vat"] {
        refuse(
            essai((Some(x), Some(role), Some(1), None)).await,
            "chk_jel_vat_role",
            role,
        );
    }
    // Tout ou rien : code sans rôle, rôle sans groupe, base seule.
    refuse(
        essai((Some(x), None, None, None)).await,
        "chk_jel_vat_all_or_none",
        "code sans rôle",
    );
    refuse(
        essai((Some(x), Some("base"), None, None)).await,
        "chk_jel_vat_all_or_none",
        "rôle sans groupe",
    );
    refuse(
        essai((None, None, None, Some("5"))).await,
        "chk_jel_vat_all_or_none",
        "base seule",
    );
    // Groupe hors 1-999.
    for g in [0, 1000, -1] {
        refuse(
            essai((Some(x), Some("base"), Some(g), None)).await,
            "chk_jel_vat_group",
            &format!("groupe {g}"),
        );
    }
    // Base déclarée : sur une ligne de base, à zéro, négative.
    refuse(
        essai((Some(x), Some("base"), Some(1), Some("10"))).await,
        "chk_jel_vat_base_amount",
        "base sur une ligne base",
    );
    refuse(
        essai((Some(x), Some("tax"), Some(1), Some("0"))).await,
        "chk_jel_vat_base_amount",
        "base nulle",
    );
    refuse(
        essai((Some(x), Some("tax"), Some(1), Some("-3"))).await,
        "chk_jel_vat_base_amount",
        "base négative",
    );
    // Code inexistant : clé étrangère.
    refuse(
        essai((Some(x + 1000), Some("base"), Some(1), None)).await,
        "fk_jel_vat_code",
        "code inexistant",
    );
}

#[sqlx::test(migrations = "./test-schema")]
async fn les_roles_de_compte_differes_et_le_defaut(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    let inserer = |numero: &'static str, type_: &'static str, role: &'static str| {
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
    // Les deux rôles différés s'insèrent, et ne sont pas des singletons : un
    // second compte du même rôle passe.
    inserer("2201", "Liability", "VatPayableDeferred")
        .await
        .unwrap();
    inserer("2202", "Liability", "VatPayableDeferred")
        .await
        .unwrap();
    inserer("1171", "Asset", "VatRecoverableDeferred")
        .await
        .unwrap();
    inserer("1172", "Asset", "VatRecoverableDeferred")
        .await
        .unwrap();
    // Un rôle inconnu, ou à la mauvaise casse, est refusé.
    refuse(
        inserer("2203", "Liability", "VatSomething").await,
        "chk_accounts_role",
        "VatSomething",
    );
    refuse(
        inserer("2204", "Liability", "vatPayableDeferred").await,
        "chk_accounts_role",
        "casse",
    );

    // Défaut d'un compte : un code existant passe, un code inexistant est
    // refusé par la clé étrangère.
    let x = code(&pool, c, "X").await;
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(x)
        .bind(s.accounts["3000"])
        .execute(&pool)
        .await
        .unwrap();
    let r = sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(x + 1000)
        .bind(s.accounts["4000"])
        .execute(&pool)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string());
    refuse(r, "fk_accounts_default_vat_code", "défaut inexistant");
}

/// Story 86-3b (AC-1) — `journal_entry_lines.vat_activity_id` : une activité
/// sur une ligne `base` codée passe ; sur une ligne de TVA ou sans code, le
/// `CHECK` `chk_jel_vat_activity_on_base` refuse ; une activité inexistante est
/// refusée par `fk_jel_vat_activity` ; une activité employée par une ligne ne se
/// supprime pas (`ON DELETE RESTRICT`, erreur 1451).
#[sqlx::test(migrations = "./test-schema")]
async fn l_activite_d_une_ligne_d_exportation(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = s.company_id;
    let compte = s.accounts["3000"];
    let x = code(&pool, c, "X").await;
    let activite: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Activité') RETURNING id",
    )
    .bind(c)
    .fetch_one(&pool)
    .await
    .unwrap();
    let e = ecriture(&pool, c, s.fiscal_year_id, 1).await;
    let inserer = |ordre: i32,
                   vat: (
        Option<i64>,
        Option<&'static str>,
        Option<i64>,
        Option<&'static str>,
    ),
                   act: Option<i64>| {
        let pool = pool.clone();
        async move {
            sqlx::query(
                "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, \
                 credit, vat_code_id, vat_role, vat_group, vat_base_amount, vat_activity_id) \
                 VALUES (?, ?, ?, 100, 0, ?, ?, ?, ?, ?)",
            )
            .bind(e)
            .bind(compte)
            .bind(ordre)
            .bind(vat.0)
            .bind(vat.1)
            .bind(vat.2)
            .bind(vat.3)
            .bind(act)
            .execute(&pool)
            .await
            .map(|_| ())
            .map_err(|err| err.to_string())
        }
    };

    // Sonde positive : ligne `base` codée avec son activité ; et sans activité.
    inserer(1, (Some(x), Some("base"), Some(1), None), Some(activite))
        .await
        .unwrap();
    inserer(2, (Some(x), Some("base"), Some(2), None), None)
        .await
        .unwrap();
    // Ligne de TVA, rôle différé, ligne sans code : refusées par le CHECK.
    refuse(
        inserer(
            3,
            (Some(x), Some("tax"), Some(1), Some("1")),
            Some(activite),
        )
        .await,
        "chk_jel_vat_activity_on_base",
        "ligne tax",
    );
    refuse(
        inserer(
            4,
            (Some(x), Some("base_deferred"), Some(3), None),
            Some(activite),
        )
        .await,
        "chk_jel_vat_activity_on_base",
        "ligne base_deferred",
    );
    refuse(
        inserer(5, (None, None, None, None), Some(activite)).await,
        "chk_jel_vat_activity_on_base",
        "ligne sans code",
    );
    // Activité inexistante : clé étrangère.
    refuse(
        inserer(
            6,
            (Some(x), Some("base"), Some(4), None),
            Some(activite + 1000),
        )
        .await,
        "fk_jel_vat_activity",
        "activité inexistante",
    );
    // Une activité employée par une ligne ne se supprime pas (1451).
    let r = sqlx::query("DELETE FROM vat_activities WHERE id = ?")
        .bind(activite)
        .execute(&pool)
        .await
        .map(|_| ())
        .map_err(|err| err.to_string());
    refuse(r, "1451", "suppression d'une activité employée");
}
