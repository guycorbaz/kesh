//! Fixtures de test partagées — Story 6.4.
//!
//! Ce module fournit `seed_accounting_company`, un helper unique qui crée
//! une company « comptablement complète » utilisable par :
//!
//! - les tests d'intégration Rust (`crates/kesh-api/tests/*.rs`) — remplace
//!   les bypass SQL `seed_validated_invoice_via_sql` historiques (cf. KF-001) ;
//! - l'endpoint runtime `POST /api/v1/_test/seed` de `kesh-api`, gated par
//!   l'env var `KESH_TEST_MODE` (cf. Story 6.4 ACs #6-#10).
//!
//! **Sécurité** : ce module est compilé en permanence (pas de `#[cfg(test)]`)
//! car l'endpoint `kesh-api` en a besoin. La protection contre l'exposition
//! prod est portée par le gate runtime `KESH_TEST_MODE` dans `build_router` —
//! voir `crates/kesh-api/src/lib.rs`. Le module en lui-même ne contient
//! aucune logique métier sensible : juste des INSERTs + TRUNCATEs.
//!
//! **Pas de dépendance argon2** : kesh-db ne hash pas les passwords (c'est
//! le rôle de kesh-api). Les hashes Argon2id pour `admin/admin123` et
//! `changeme/changeme` sont pré-calculés en consts ci-dessous (générés via
//! `Argon2::default()` qui matche `crate::auth::password::hash_password`
//! côté kesh-api). Le password vérifie via `verify_password` quel que soit
//! le salt — donc les consts restent valides indéfiniment tant que les
//! paramètres Argon2 par défaut ne changent pas.

use sqlx::MySqlPool;
use std::collections::HashMap;
use thiserror::Error;

/// Hash Argon2id pré-calculé du password `admin123` (paramètres par défaut
/// `Argon2::default()` = m=19456, t=2, p=1, variant Argon2id). Vérifiable
/// via `crate::auth::password::verify_password("admin123", ADMIN_PASSWORD_HASH)`
/// côté kesh-api.
pub const ADMIN_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$wDaFUbAJuozHKhQshibCHw$T/DeYTKABHDpW7JM5MoiQciUad5Eb81Cfvh0aUvi2Z4";

/// Hash Argon2id pré-calculé du password `changeme`.
pub const CHANGEME_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$81LfElCxe1hOPUgMpSeZgQ$PVGb49qpxsepIv9NC+1fms5ROMCD3jueZLVcrW5yud0";

/// Identifiants des rows seedées par `seed_accounting_company`. Les champs
/// pointent sur les `id` réels en base (auto-incrément MariaDB) pour que
/// les tests puissent immédiatement s'en servir comme FK.
///
/// **Note** : `company_invoice_settings` n'a pas de colonne `id` (PK =
/// `company_id`), donc cette table est accessible via `company_id` et
/// n'est pas exposée dans `SeededCompany`.
#[derive(Debug, Clone)]
pub struct SeededCompany {
    pub company_id: i64,
    pub fiscal_year_id: i64,
    pub admin_user_id: i64,
    pub changeme_user_id: i64,
    /// Map `code` → `id` pour les 5 comptes seedés (1000, 1100, 2000, 3000, 4000).
    pub accounts: HashMap<&'static str, i64>,
}

/// Erreurs spécifiques aux fixtures (`thiserror`-based, mappable vers
/// `AppError::Internal` côté kesh-api).
#[derive(Debug, Error)]
pub enum FixtureError {
    #[error("DB error during fixture seeding: {0}")]
    Db(#[from] sqlx::Error),
}

/// Seede une company comptablement complète dans la DB pointée par `pool`.
///
/// Idempotent : les call sites doivent truncate les tables AVANT d'appeler
/// ce helper s'ils veulent un état déterministe (utiliser `truncate_all`).
///
/// Crée :
/// - 1 `companies` : `'CI Test Company'`, org_type `Independant`, langues FR/FR
/// - 2 `users` Admin actifs : `admin/admin123` + `changeme/changeme`
/// - 1 `fiscal_years` 2020-2030 status `Open`
/// - 5 `accounts` : 1000 Caisse (Asset), 1100 Banque (Asset), 2000 Capital
///   (Liability), 3000 Ventes (Revenue), 4000 Charges (Expense)
/// - 1 `company_invoice_settings` : default_receivable_account_id = compte
///   1100, default_revenue_account_id = compte 3000, default_sales_journal
///   = `Ventes`
///
/// Retourne `SeededCompany` avec tous les IDs nécessaires pour les tests
/// downstream.
/// Constructeur **de test** d'une ligne d'écriture en CHF (Story 37-3a) :
/// sans projet, sans partie en devise, sans TVA. `NewJournalEntryLine` n'a pas de
/// `Default` (chaque site de production dit ce qu'il pose) ; les tests
/// passent par ici, et un projet se pose par
/// `NewJournalEntryLine { project_id, ..chf_line(…) }`.
///
/// ⛔ **Jamais en production** : la garde lexicale
/// `crates/kesh-db/tests/chf_line_lexical.rs` refuse tout appel depuis un
/// `src/` hors `mod tests` et hors ce module.
pub fn chf_line(
    account_id: i64,
    debit: rust_decimal::Decimal,
    credit: rust_decimal::Decimal,
) -> crate::entities::NewJournalEntryLine {
    crate::entities::NewJournalEntryLine {
        account_id,
        debit,
        credit,
        project_id: None,
        foreign: None,
        vat: None,
    }
}

pub async fn seed_accounting_company(pool: &MySqlPool) -> Result<SeededCompany, FixtureError> {
    // Company — adresse sur 2 lignes (line1 = rue, line2 = zip + ville) car
    // la génération QR Bill exige les deux lignes (cf. test `invoice_pdf_e2e`).
    // #213 — adresse structurée (type S) requise pour le créancier QR Bill.
    let company_result = sqlx::query(
        "INSERT INTO companies (name, address, address_street, address_building, \
             address_postal_code, address_city, address_country, org_type, \
             accounting_language, instance_language) \
         VALUES ('CI Test Company', 'Test Address 1\n1000 Lausanne', 'Test Address', '1', \
             '1000', 'Lausanne', 'CH', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await?;
    let company_id = company_result.last_insert_id() as i64;

    // Users (admin + changeme) — Story 6.2: include company_id
    let admin_result = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind("admin")
    .bind(ADMIN_PASSWORD_HASH)
    .bind(company_id)
    .execute(pool)
    .await?;
    let admin_user_id = admin_result.last_insert_id() as i64;

    let changeme_result = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind("changeme")
    .bind(CHANGEME_PASSWORD_HASH)
    .bind(company_id)
    .execute(pool)
    .await?;
    let changeme_user_id = changeme_result.last_insert_id() as i64;

    // Fiscal year (2020-2030, large pour tolérer dérive d'horloge CI)
    let fy_result = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice CI 2020-2030', '2020-01-01', '2030-12-31', 'Open')",
    )
    .bind(company_id)
    .execute(pool)
    .await?;
    let fiscal_year_id = fy_result.last_insert_id() as i64;

    // Accounts (5 minimum pour couvrir les types Asset/Liability/Revenue/Expense)
    let mut accounts = HashMap::new();
    for (code, name, account_type) in &[
        ("1000", "Caisse CI", "Asset"),
        ("1100", "Banque CI", "Asset"),
        ("2000", "Capital CI", "Liability"),
        ("3000", "Ventes CI", "Revenue"),
        ("4000", "Charges CI", "Expense"),
    ] {
        let result = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(pool)
        .await?;
        accounts.insert(*code, result.last_insert_id() as i64);
    }

    // Company invoice settings : default receivable = 1100 Banque, default
    // revenue = 3000 Ventes, default sales journal = Ventes (cf. AC #2 + #8).
    // Note : PK = company_id, pas d'AUTO_INCREMENT — on s'appuie sur la FK
    // pour retrouver la row.
    // Story 18-1b : `default_vat_payable_account_id` = compte TVA due, requis dès
    // qu'une facture porte de la TVA > 0 (sinon `validate_invoice` → CONFIGURATION_REQUIRED).
    // On RÉUTILISE le compte Liability existant `2000` (PAS de 6e compte) pour ne pas
    // casser les assertions de compteur absolu de comptes (`("accounts", 5)`, etc.).
    // `create_in_tx` ne valide que `active=TRUE` + `company_id` (pas le type) → OK.
    sqlx::query(
        "INSERT INTO company_invoice_settings \
         (company_id, default_receivable_account_id, default_revenue_account_id, \
          default_vat_payable_account_id, default_vat_recoverable_account_id, \
          default_sales_journal) \
         VALUES (?, ?, ?, ?, ?, 'Ventes')",
    )
    .bind(company_id)
    .bind(accounts["1100"])
    .bind(accounts["3000"])
    .bind(accounts["2000"])
    // Story 18-1c : compte d'impôt préalable = compte Asset existant `1000`
    // (réutilisé, pas de 6e compte → compteur inchangé). `create_in_tx` ne
    // valide que active + company_id, pas le type. Permet à l'E2E de l'assistant
    // TVA achat de poster sur un compte récupérable configuré.
    .bind(accounts["1000"])
    .execute(pool)
    .await?;

    // Story 7.2 (KF-003) : seed des 4 taux TVA suisses 2024+ pour cohérence
    // avec ce que `kesh_seed::seed_demo` et `routes/onboarding::finalize`
    // produisent en prod. Le state « post-onboarding » des fixtures doit
    // refléter exactement le state observable côté user — catégorie comprise
    // (revue P1 de la 81-1d, M-1).
    seed_taux_suisses_2024(pool, company_id).await?;

    Ok(SeededCompany {
        company_id,
        fiscal_year_id,
        admin_user_id,
        changeme_user_id,
        accounts,
    })
}

/// Désigne un compte de **différences d'arrondi** (6940, charge) dans les
/// réglages de facturation de `company_id` et rend son id — Story 25-4-c4-a.
///
/// `seed_accounting_company` n'en crée pas (ses comptes sont comptés par
/// d'autres tests). Or l'arrondi à 5 centimes est actif par défaut : un test
/// qui valide une facture au TTC non multiple de 0.05 doit soit appeler ceci —
/// l'arrondi fait alors partie de ce qu'il vérifie —, soit désactiver le
/// réglage (`round_to_5_centimes = FALSE`) s'il porte sur une facture émise
/// sans arrondi.
pub async fn designate_rounding_account(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<i64, FixtureError> {
    let id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '6940', 'Différences d''arrondi', 'Expense')",
    )
    .bind(company_id)
    .execute(pool)
    .await?
    .last_insert_id() as i64;
    sqlx::query(
        "UPDATE company_invoice_settings SET default_rounding_account_id = ? WHERE company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Crée un compte de produit « Frais de rappel » (3490, `Revenue`, imputable) et le
/// désigne comme compte de produit des frais de rappel de `company_id`
/// (`company_dunning_settings.fee_income_account_id`, Story 67-1a, D2). Pose la ligne
/// de réglages de rappel si elle manque. Rend l'identifiant du compte.
pub async fn designate_dunning_fee_account(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<i64, FixtureError> {
    let id = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '3490', 'Frais de rappel', 'Revenue')",
    )
    .bind(company_id)
    .execute(pool)
    .await?
    .last_insert_id() as i64;
    sqlx::query("INSERT IGNORE INTO company_dunning_settings (company_id) VALUES (?)")
        .bind(company_id)
        .execute(pool)
        .await?;
    sqlx::query(
        "UPDATE company_dunning_settings SET fee_income_account_id = ? WHERE company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .execute(pool)
    .await?;
    Ok(id)
}

/// Retire la désignation du compte de produit des frais de rappel, **sans passer par
/// l'API** : l'état « niveau avec frais, sans compte » que la Story 90-3 (#1876) refuse
/// désormais d'enregistrer, mais que des données d'avant la 90-3 peuvent encore porter.
/// Les tests de l'avertissement au règlement le forgent ici. Touche **toutes** les lignes
/// de réglages, donc toutes les sociétés de la base de test (pas de `WHERE company_id`) :
/// sûr seulement sous un appelant sériel (E2E à un worker) ; rend le nombre de lignes
/// modifiées. Appelée par la seule route `_test`, montée sous `KESH_TEST_MODE`.
pub async fn clear_dunning_fee_account(pool: &MySqlPool) -> Result<u64, FixtureError> {
    let res = sqlx::query(
        "UPDATE company_dunning_settings SET fee_income_account_id = NULL, version = version + 1",
    )
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

/// Désactive l'arrondi à 5 centimes pour `company_id` — pour les tests qui
/// portent sur une facture émise SANS arrondi (Story 25-4-c4-a).
pub async fn disable_rounding_to_5_centimes(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<(), FixtureError> {
    sqlx::query(
        "UPDATE company_invoice_settings SET round_to_5_centimes = FALSE WHERE company_id = ?",
    )
    .bind(company_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Story 85-7a (AC-4, #396 a) — [`declare_custom_vat_rate`] **idempotent** :
/// ne déclare le taux que s'il n'est pas déjà en vigueur au 1er janvier 2018 (la
/// borne de [`declare_custom_vat_rate`]) pour `company_id`. Pour les montages de
/// factures fournisseur datées d'avant 2024 (taux 0 compris), dont le taux se
/// contrôle à la date depuis la Story 85-7a.
pub async fn ensure_custom_vat_rate(
    pool: &MySqlPool,
    company_id: i64,
    rate: rust_decimal::Decimal,
) -> Result<(), FixtureError> {
    // Jugé par le dépôt des taux, par le contrôle même des documents (gardes
    // `vat_rates_acces_garde` : aucun SQL sur `vat_rates` hors du dépôt, et
    // `list_all_by_company` réservée à ses appelants).
    use crate::repositories::vat_rates::{PorteeTaux, ensure_rates_valid};
    let deja = ensure_rates_valid(
        pool,
        company_id,
        kesh_core::accounting::juridiction::Juridiction::CH,
        PorteeTaux::ALaDate(chrono::NaiveDate::from_ymd_opt(2018, 1, 1).expect("date")),
        crate::errors::VatRateBasis::DocumentDate,
        &[rate],
    )
    .await
    .is_ok();
    if !deja {
        declare_custom_vat_rate(pool, company_id, rate).await?;
    }
    Ok(())
}

/// Story tva1-2a (#395) — déclare pour `company_id` un taux de TVA de test,
/// catégorie `custom`, valide du 2018-01-01 **sans fin**, pour les tests dont le
/// taux n'est pas l'objet (calculs d'arrondi à un taux choisi, rendu figé d'une
/// version antérieure) : depuis la tva1-2a, une facture ne se crée, ne se valide
/// et ne se crédite qu'à un taux en vigueur à sa date. Jamais un affaiblissement
/// du contrôle : le taux est déclaré, comme le ferait l'administrateur.
pub async fn declare_custom_vat_rate(
    pool: &MySqlPool,
    company_id: i64,
    rate: rust_decimal::Decimal,
) -> Result<(), FixtureError> {
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'custom', 'test-custom', ?, '2018-01-01', NULL)",
    )
    .bind(company_id)
    .bind(rate)
    .execute(pool)
    .await?;
    Ok(())
}

/// Variante de [`seed_accounting_company`] qui **omet le `fiscal_year`**.
///
/// Cas d'usage : tester l'AC #34 de Story 9-1 (Issue #90) — page `/reports`
/// affiche bouton « Générer » disabled + message
/// `reports-error-no-fiscal-year-available` quand `fiscal_years` est vide
/// pour la company de l'utilisateur connecté. Représente le cas réaliste
/// « company complète, fiscal_year supprimé après onboarding ».
///
/// Crée :
/// - 1 `companies` : `'CI Test Company No FY'`
/// - 2 `users` Admin : `admin/admin123` + `changeme/changeme`
/// - **AUCUN `fiscal_years`** (différence clé vs. [`seed_accounting_company`])
/// - 5 `accounts` (1000-4000) + `company_invoice_settings` + 4 `vat_rates`
///
/// Les call sites doivent appeler [`mark_onboarding_complete`] après pour
/// que le user passe le gate onboarding du frontend (step ≥ 6 path B prod).
pub async fn seed_accounting_company_no_fy(pool: &MySqlPool) -> Result<(), FixtureError> {
    let company_result = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('CI Test Company No FY', 'Test Address 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await?;
    let company_id = company_result.last_insert_id() as i64;

    sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind("admin")
    .bind(ADMIN_PASSWORD_HASH)
    .bind(company_id)
    .execute(pool)
    .await?;

    sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind("changeme")
    .bind(CHANGEME_PASSWORD_HASH)
    .bind(company_id)
    .execute(pool)
    .await?;

    let mut accounts: HashMap<&'static str, i64> = HashMap::new();
    for (code, name, account_type) in &[
        ("1000", "Caisse CI", "Asset"),
        ("1100", "Banque CI", "Asset"),
        ("2000", "Capital CI", "Liability"),
        ("3000", "Ventes CI", "Revenue"),
        ("4000", "Charges CI", "Expense"),
    ] {
        let result = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(code)
        .bind(name)
        .bind(account_type)
        .execute(pool)
        .await?;
        accounts.insert(*code, result.last_insert_id() as i64);
    }

    // Story 18-1b : compte TVA due = compte Liability existant `2000` (réutilisé,
    // pas de 6e compte → compteur de comptes inchangé). Cf. note dans seed_accounting_company.
    sqlx::query(
        "INSERT INTO company_invoice_settings \
         (company_id, default_receivable_account_id, default_revenue_account_id, \
          default_vat_payable_account_id, default_vat_recoverable_account_id, \
          default_sales_journal) \
         VALUES (?, ?, ?, ?, ?, 'Ventes')",
    )
    .bind(company_id)
    .bind(accounts["1100"])
    .bind(accounts["3000"])
    .bind(accounts["2000"])
    // Story 18-1c : compte d'impôt préalable = compte Asset existant `1000`
    // (réutilisé, pas de 6e compte → compteur inchangé). `create_in_tx` ne
    // valide que active + company_id, pas le type. Permet à l'E2E de l'assistant
    // TVA achat de poster sur un compte récupérable configuré.
    .bind(accounts["1000"])
    .execute(pool)
    .await?;

    seed_taux_suisses_2024(pool, company_id).await?;

    Ok(())
}

/// Pose les quatre taux suisses 2024+ d'une société de fixture, **avec leur
/// catégorie** (`DEFAULT_SWISS_RATES`, la source unique que lit aussi
/// l'inscription en production). Sans `category`, le défaut `'custom'` rendait
/// ces taux invisibles à toute lecture par catégorie et à une date (`atDate.rate`
/// à `null` dans la base E2E ; revue P1 de la 81-1d, M-1).
///
/// **La juridiction n'est pas écrite** : son défaut est `'CH'`, et ce semis sert aussi
/// des tests montés sur un schéma antérieur à la colonne (chemin de montée, rejeu
/// des backfills) — une colonne nommée y casserait l'`INSERT`.
async fn seed_taux_suisses_2024(pool: &MySqlPool, company_id: i64) -> Result<(), FixtureError> {
    for (category, label, rate) in crate::repositories::vat_rates::DEFAULT_SWISS_RATES {
        sqlx::query(
            "INSERT IGNORE INTO vat_rates \
                (company_id, category, label, rate, valid_from, valid_to) \
             VALUES (?, ?, ?, ?, '2024-01-01', NULL)",
        )
        .bind(company_id)
        .bind(category)
        .bind(label)
        .bind(rust_decimal::Decimal::new(rate, 2))
        .execute(pool)
        .await?;
    }
    Ok(())
}

/// Liste des tables à truncate (code review P5).
///
/// Ordre : enfants (FK) → parents. `invoice_number_sequences` avant
/// `invoices` (FK), `invoice_lines` avant `invoices` (FK), etc.
///
/// **Inventaire validé** contre `crates/kesh-db/migrations/*.sql`. Une
/// future migration qui ajoute une table doit l'ajouter ici ; le test
/// `truncate_all_inventory_matches_schema` (code review P5) compare
/// cette liste vs `information_schema.TABLES` et échoue fort si un
/// delta apparaît → force la mise à jour.
///
/// **Exceptions système** (exclues du truncate) :
/// - `_sqlx_migrations` : tracking sqlx, ne doit jamais être vidé sinon
///   MIGRATOR.run() ré-applique tout au prochain test.
/// - `_kesh_version` : Story 10-2 — métadonnée singleton-row gérée par
///   la migration `20260522000001_kesh_version.sql` (qui INSERT la row
///   initiale `('0.1.0', '0.1.0')`). Truncer effacerait la row, ce qui
///   ferait warn `rows_affected != 1` sur le premier `record_boot_version`
///   suivant sans casser le boot. Cohérent traitement `_sqlx_migrations`.
/// - `_kesh_backup_schedule` : Story 31-1c — singleton du réglage et de l'état
///   de la sauvegarde automatique (table système, comme `_kesh_version`).
/// - `_kesh_installation_settings` : Story v0172-session (0.17.3) — singleton
///   des réglages de l'installation faits dans l'interface (durée
///   d'inactivité de la session) ; sans ligne, les défauts du code.
/// - `_kesh_fetched_exchange_rates` et `_kesh_exchange_rate_fetch` : Story 37-2
///   — valeurs publiées par la source des cours et état de la dernière
///   récupération. Hors de ce vidage ; `POST /_test/seed` et `/_test/reset` les
///   vident à part (`repositories::exchange_rates::clear_fetched_state`).
// Story 17-3a — la liste canonique des tables a été promue vers
// `crate::backup::TABLES_TO_TRUNCATE` (source de vérité unique, réutilisée par
// l'export d'installation). On la ré-exporte ici pour `truncate_all`.
pub(crate) use crate::backup::TABLES_TO_TRUNCATE;

/// Truncate toutes les tables (sauf `_sqlx_migrations`) dans l'ordre
/// FK enfants → parents, avec `FOREIGN_KEY_CHECKS = 0` pour bypasser
/// l'ordre strict. Réinitialise aussi les `AUTO_INCREMENT`.
///
/// **Important** : utilise une connection unique acquise depuis le pool
/// pour que `SET FOREIGN_KEY_CHECKS = 0` (session-scoped) reste actif
/// sur toutes les requêtes TRUNCATE. Sans ça, sqlx peut multiplexer sur
/// des connections distinctes et MariaDB refuse TRUNCATE sur une table
/// référencée (erreur 1701).
///
/// **Cleanup garanti** (code review P3) : si un TRUNCATE échoue au
/// milieu du flux, `SET FOREIGN_KEY_CHECKS = 1` est quand même exécuté
/// avant que l'erreur ne remonte. Sans ce cleanup, une connection avec
/// FK_CHECKS=0 serait rendue au pool et corromprait silencieusement la
/// prochaine requête réutilisant cette connection.
pub async fn truncate_all(pool: &MySqlPool) -> Result<(), FixtureError> {
    let mut conn = pool.acquire().await?;

    sqlx::query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(&mut *conn)
        .await?;

    // Pattern try/finally async : on capture le résultat du truncate
    // puis on restaure FK_CHECKS=1 AVANT de retourner l'erreur.
    let truncate_result: Result<(), sqlx::Error> = async {
        for table in TABLES_TO_TRUNCATE {
            sqlx::query(sqlx::AssertSqlSafe(format!("TRUNCATE TABLE {table}")))
                .execute(&mut *conn)
                .await?;
        }
        Ok(())
    }
    .await;

    // Restaurer FK_CHECKS=1 quoi qu'il arrive. On capture l'erreur de
    // reset séparément pour ne pas masquer l'erreur originale du truncate
    // (si les deux échouent, on remonte l'erreur du truncate qui est la
    // cause racine, l'erreur de reset sera visible via tracing côté
    // caller dans `map_err` de `kesh-api::routes::test_endpoints`).
    let reset_err = sqlx::query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(&mut *conn)
        .await
        .err();

    match (truncate_result, reset_err) {
        (Ok(()), None) => Ok(()),
        (Err(e), _) => Err(FixtureError::Db(e)),
        (Ok(()), Some(e)) => Err(FixtureError::Db(e)),
    }
}

/// Insère seulement le user `changeme/changeme` (preset `fresh` — cf. AC #7).
/// Post-T1 migration: creates a temporary placeholder company (required for users.company_id NOT NULL FK).
/// Aucun account, aucun fiscal_year, aucun onboarding_state.
///
/// Story v011-2 (Issue #120) : la company placeholder est marquée `is_stub=TRUE`,
/// pour que le preset `fresh` reflète fidèlement l'état post-bootstrap d'un
/// vrai fresh-install (DB vide → bootstrap crée une company stub + admin). C'est
/// ce qui déclenche la bannière de nudge non-bloquante dans le wizard E2E.
pub async fn seed_changeme_user_only(pool: &MySqlPool) -> Result<i64, FixtureError> {
    // T1bis: Create placeholder company (required post-migration for users.company_id FK)
    let company_result =
        sqlx::query("INSERT INTO companies (name, address, org_type, accounting_language, instance_language, is_stub) VALUES (?, ?, ?, ?, ?, TRUE)")
            .bind("_MIGRATION_PLACEHOLDER_DO_NOT_USE_")
            .bind("Placeholder Address")
            .bind("Independant")
            .bind("FR")
            .bind("FR")
            .execute(pool)
            .await?;
    let company_id = company_result.last_insert_id() as i64;

    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) VALUES (?, ?, 'Admin', TRUE, ?)",
    )
    .bind("changeme")
    .bind(CHANGEME_PASSWORD_HASH)
    .bind(company_id)
    .execute(pool)
    .await?;
    Ok(result.last_insert_id() as i64)
}

/// **Story v011-5 AC #24** : seede UNIQUEMENT 1 company stub (`is_stub=TRUE`),
/// PAS d'admin. Le test setup_admin_e2e + Playwright setup.spec.ts utilisent
/// ce fixture pour reproduire l'état post-bootstrap cas 1 (DB vide + no env).
/// Le frontend doit alors recevoir 423 sur `/me` → redirect `/setup`.
///
/// # Précondition (CR Pass 1 BH1-4)
///
/// **Le caller doit avoir invoqué `truncate_all(pool)` AVANT** (ou utiliser
/// un pool fresh via `#[sqlx::test]`). Cette fonction se contente d'un INSERT
/// brut — appelée sur un pool non-vide, elle empile une seconde company stub
/// et le bootstrap `SELECT id FROM companies ORDER BY id LIMIT 1` retourne
/// alors la mauvaise. Cohérent avec le pattern existant des autres helpers
/// `seed_*` (cf. doc-comment `seed_changeme_user_only` plus haut).
///
/// Le handler `/_test/seed` (`routes/test_endpoints.rs::seed_handler`) appelle
/// `truncate_all` puis dispatche au preset — pour ce path, la précondition est
/// satisfaite automatiquement.
pub async fn seed_stub_company_only(pool: &MySqlPool) -> Result<i64, FixtureError> {
    let result = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language, is_stub) \
         VALUES (?, ?, ?, ?, ?, TRUE)",
    )
    .bind(crate::repositories::companies::STUB_COMPANY_NAME)
    .bind(crate::repositories::companies::STUB_COMPANY_ADDRESS)
    .bind("Independant")
    .bind("FR")
    .bind("FR")
    .execute(pool)
    .await?;
    Ok(result.last_insert_id() as i64)
}

/// Marque l'`onboarding_state` singleton à `step_completed = 10` (preset
/// `post-onboarding` / `with-company` — cf. AC #8). À appeler APRÈS
/// `seed_accounting_company`.
///
/// **Atomique** (code review P8) : utilise `INSERT ... ON DUPLICATE KEY
/// UPDATE` en une seule requête MariaDB, au lieu du pattern
/// `INSERT IGNORE + UPDATE` précédent qui n'était pas atomique (race
/// théorique entre deux callers concurrents — bénigne car ils écrivent
/// la même valeur, mais autant éviter la fenêtre).
pub async fn mark_onboarding_complete(pool: &MySqlPool) -> Result<(), FixtureError> {
    sqlx::query(
        "INSERT INTO onboarding_state (singleton, step_completed, is_demo, ui_mode) \
         VALUES (TRUE, 10, FALSE, 'guided') \
         ON DUPLICATE KEY UPDATE step_completed = 10, is_demo = FALSE, ui_mode = 'guided'",
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Seede 1 contact + 1 product (preset `with-data` — cf. AC #10). À appeler
/// APRÈS `seed_accounting_company`. **Pas de facture pré-seedée** (cf.
/// décision H3 review pass 3 — `invoices_echeancier.spec.ts` crée ses
/// fixtures dynamiquement).
pub async fn seed_contact_and_product(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<(i64, i64), FixtureError> {
    let contact_result = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'CI Contact SA', TRUE, FALSE)",
    )
    .bind(company_id)
    .execute(pool)
    .await?;
    let contact_id = contact_result.last_insert_id() as i64;

    let product_result = sqlx::query(
        "INSERT INTO products (company_id, name, unit_price, vat_rate) \
         VALUES (?, 'CI Product', '100.00', '8.10')",
    )
    .bind(company_id)
    .execute(pool)
    .await?;
    let product_id = product_result.last_insert_id() as i64;
    // Story 70-1a (F2) : un article a toujours au moins une entrée d'historique.
    // Date LITTÉRALE (jamais la date du jour en SQL, garde `date_du_jour_garde.rs`) ;
    // sans effet sur le prix, le premier prix valant aussi avant sa date (DP4).
    sqlx::query(
        "INSERT INTO product_prices (product_id, valid_from, unit_price) \
         VALUES (?, '2024-01-01', '100.00')",
    )
    .bind(product_id)
    .execute(pool)
    .await?;

    Ok((contact_id, product_id))
}

/// Attend qu'une AUTRE connexion de la base courante soit en train d'exécuter
/// une requête qui contient **tous** les `motifs` — typiquement une requête
/// `… fiscal_years … FOR UPDATE` bloquée sur un verrou (Story 25-3-a-1).
///
/// Sert aux tests d'**entrelacement** : valider une transaction concurrente
/// seulement quand la transaction observée est vue en attente, plutôt qu'après
/// un délai — l'issue ne dépend plus du minutage.
///
/// ⚠️ Lit `information_schema.PROCESSLIST` **filtré sur la base courante**
/// (`DB = DATABASE()`) : les tests voisins tournent en parallèle sous le même
/// utilisateur, qui n'a pas le privilège `PROCESS` mais voit ses propres
/// connexions.
///
/// ⚠️ **Couplé à la forme textuelle de la requête** : les motifs doivent
/// figurer dans le texte de la requête (`INFO LIKE`) — un verrou d'une autre
/// forme (`FOR UPDATE`, `LOCK IN SHARE MODE`) n'est vu que si les motifs le
/// nomment. Changer la forme du verrou, c'est changer les motifs.
///
/// `interrompre` est consulté à chaque tour : s'il rend `true` (la tâche
/// observée a fini sans attendre), la fonction rend `false` aussitôt, pour que
/// l'appelant affiche la vraie issue au lieu d'attendre dix secondes. Rend
/// `true` quand l'attente est vue, et panique au bout de dix secondes.
pub async fn attendre_une_requete_en_cours(
    pool: &MySqlPool,
    motifs: &[&str],
    interrompre: impl FnMut() -> bool,
) -> bool {
    attendre_des_requetes_en_cours(pool, motifs, 1, interrompre).await
}

/// [`attendre_une_requete_en_cours`], qui attend **au moins `au_moins`**
/// requêtes en cours portant tous les `motifs` — Story 30-1a (#686, AC-a9).
///
/// ⚠️ **Pourquoi compter** : deux transactions qui attendent le **même**
/// verrou par le **même** texte préparé (deux `create_batch` sur une facture)
/// sont indiscernables par les motifs ; la forme à un seul témoin rend vrai dès
/// la première, avant que la seconde ait démarré, et le test mesurerait alors
/// un ordre qu'il n'a pas forcé.
pub async fn attendre_des_requetes_en_cours(
    pool: &MySqlPool,
    motifs: &[&str],
    au_moins: i64,
    interrompre: impl FnMut() -> bool,
) -> bool {
    attendre_des_requetes_en_cours_depuis(pool, motifs, au_moins, 0, interrompre).await
}

/// [`attendre_des_requetes_en_cours`], qui ne compte que les requêtes en cours
/// **depuis `depuis_ms` millisecondes au moins** (colonne `TIME_MS` de
/// `information_schema.PROCESSLIST`, propre à MariaDB) — Story 113-6a (#958).
///
/// ⚠️ **Pourquoi une durée** : un motif neutre voit toute requête en cours, y
/// compris une lecture brève qui finit d'elle-même. Avec une durée minimale,
/// seule compte une requête qui attend vraiment. `depuis_ms = 0` ne pose aucune
/// condition de durée : c'est la forme historique, inchangée.
pub async fn attendre_des_requetes_en_cours_depuis(
    pool: &MySqlPool,
    motifs: &[&str],
    au_moins: i64,
    depuis_ms: i64,
    mut interrompre: impl FnMut() -> bool,
) -> bool {
    let mut sql = String::from(
        "SELECT COUNT(*) FROM information_schema.PROCESSLIST \
         WHERE ID <> CONNECTION_ID() AND DB = DATABASE()",
    );
    for _ in motifs {
        sql.push_str(" AND INFO LIKE CONCAT('%', ?, '%')");
    }
    if depuis_ms > 0 {
        sql.push_str(" AND TIME_MS >= ?");
    }
    let debut = std::time::Instant::now();
    loop {
        if interrompre() {
            return false;
        }
        let mut q = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.as_str()));
        for m in motifs {
            q = q.bind(*m);
        }
        if depuis_ms > 0 {
            q = q.bind(depuis_ms);
        }
        let n = q.fetch_one(pool).await.expect("liste des processus");
        if n >= au_moins {
            return true;
        }
        assert!(
            debut.elapsed() < std::time::Duration::from_secs(10),
            "moins de {au_moins} requête(s) contenant {motifs:?} vue(s) en cours"
        );
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

/// **Sonde de verrou** (Story 15-5d) : exécute `sql` — une lecture verrouillante
/// `… WHERE id = ? FOR UPDATE NOWAIT` ou, depuis la Story 29-4a (#651),
/// `… WHERE id = ? LOCK IN SHARE MODE NOWAIT` —, en autocommit, sur une
/// connexion du pool, avec `id` lié.
///
/// Rend `true` si la sonde **réussit** (la ligne n'est tenue par personne dans
/// un mode incompatible avec celui de la sonde — pour la forme partagée, ni en
/// exclusif accordé, ni par une demande exclusive **en file** : c'est ce qui en
/// fait la sonde de file de T29a-6 et T29a-7), `false` si elle échoue
/// **aussitôt** sur un verrou —
/// sous MariaDB 10.11, `NOWAIT` contre une ligne tenue rend **`1205`** (*Lock
/// wait timeout exceeded*, mesuré en T0 de la Story 15-5d ; et non le `3572` de
/// MySQL). Toute autre erreur fait **paniquer** : une sonde qui échoue pour
/// une autre raison ne doit pas passer pour un verrou.
///
/// En autocommit, le verrou de la sonde est rendu à la fin de l'instruction :
/// elle ne retient rien après son retour.
pub async fn sonde_verrou_nowait(pool: &MySqlPool, sql: &str, id: i64) -> bool {
    match sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_all(pool)
        .await
    {
        Ok(_) => true,
        Err(e) => {
            let numero = e
                .as_database_error()
                .and_then(|d| d.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
                .map(|m| m.number());
            assert_eq!(
                numero,
                Some(1205),
                "la sonde « {sql} » a échoué pour une autre raison qu'un verrou : {e:?}"
            );
            false
        }
    }
}

/// L'instant `NOW(3) + secondes` **lu à l'horloge de MariaDB**, rendu en
/// `NaiveDateTime` (même fuseau que les colonnes `DATETIME`) — #1208.
///
/// Les dépôts jugent une échéance par `NOW(3)` (`refresh_tokens`,
/// `password_reset_tokens`, `mcp_keys`) : c'est la base qui juge, pour tous les
/// processus. Un test qui pose « il y a une heure » par l'horloge **de son
/// processus** (`Utc::now()`) se trompe dès que les deux horloges divergent
/// (recette `faketime`, `KESH_TEST_INSTANT` : le processus est en 2027, la base
/// en 2026) : l'échéance n'est plus échue pour la base. On la pose donc par la
/// base elle-même. `secondes` est négatif pour une échéance échue.
pub async fn echeance_par_la_base(
    pool: &MySqlPool,
    secondes: i64,
) -> Result<chrono::NaiveDateTime, sqlx::Error> {
    sqlx::query_scalar("SELECT NOW(3) + INTERVAL ? SECOND")
        .bind(secondes)
        .fetch_one(pool)
        .await
}

/// Une version de prompt telle que les tests la comparent : `(origin, state,
/// nature, body)`.
pub type VersionComparee = (String, String, String, Option<String>);

/// Les prompts d'une société, triés par nom : `(name, is_standard, versions par
/// numéro)` — Story 32-10a-i (AC-i11, AC-i12). Comparé par les tests à
/// [`prompts_standard_seuls`].
pub async fn prompts_de_societe(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<Vec<(String, bool, Vec<VersionComparee>)>, sqlx::Error> {
    let prompts: Vec<(i64, String, bool)> = sqlx::query_as(
        "SELECT id, name, is_standard FROM mcp_prompts WHERE company_id = ? ORDER BY name",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await?;
    let mut sortie = Vec::with_capacity(prompts.len());
    for (id, name, is_standard) in prompts {
        let versions: Vec<VersionComparee> = sqlx::query_as(
            "SELECT origin, state, nature, body FROM mcp_prompt_versions \
             WHERE prompt_id = ? ORDER BY number",
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        sortie.push((name, is_standard, versions));
    }
    Ok(sortie)
}

/// Ce que porte une société que **seul** l'amorçage a touchée : un prompt
/// standard par entrée de `STANDARDS`, une seule version, `standard`,
/// approuvée, au texte du code — et rien d'autre.
pub fn prompts_standard_seuls() -> Vec<(String, bool, Vec<VersionComparee>)> {
    let mut v: Vec<_> = crate::entities::mcp_prompt_standards::STANDARDS
        .iter()
        .map(|s| {
            (
                s.nom.to_string(),
                true,
                vec![(
                    "standard".to_string(),
                    "approved".to_string(),
                    "text".to_string(),
                    Some(s.texte.to_string()),
                )],
            )
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// Facture `validated`, impayée, avec ses rappels (fix-2071, #2071). Chaque couple
/// `(niveau, annulé)` de `reminders` devient une ligne `invoice_reminders` ; un rappel
/// annulé porte `cancelled_at`. Un contact, une écriture liée (exigée par
/// `chk_invoices_validated_has_je`) et, s'il manque, un exercice 2026 sont créés pour
/// la société. Rend l'identifiant de la facture ; le statut, `paid_at` et
/// `dunning_paused_at` se changent ensuite par `UPDATE`.
///
/// Les appelants donnent l'**historique complet** d'une facture réelle (à `c = 3`,
/// les rappels 1, 2 et 3) : l'envoi suit tous les niveaux dans l'ordre.
pub async fn seed_reminded_invoice(
    pool: &MySqlPool,
    company_id: i64,
    reminders: &[(i16, bool)],
) -> Result<i64, FixtureError> {
    let fy_id: Option<i64> =
        sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? ORDER BY id LIMIT 1")
            .bind(company_id)
            .fetch_optional(pool)
            .await?;
    let fy_id = match fy_id {
        Some(id) => id,
        None => sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date) \
             VALUES (?, '2026', '2026-01-01', '2026-12-31')",
        )
        .bind(company_id)
        .execute(pool)
        .await?
        .last_insert_id() as i64,
    };
    let contact_id = sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name) VALUES (?, 'Personne', 'Débiteur')",
    )
    .bind(company_id)
    .execute(pool)
    .await?
    .last_insert_id() as i64;
    let je_id = sqlx::query(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) \
         SELECT ?, ?, COALESCE(MAX(entry_number), 0) + 1, '2026-01-01', 'Ventes', 'fixture' \
         FROM journal_entries WHERE company_id = ? AND fiscal_year_id = ?",
    )
    .bind(company_id)
    .bind(fy_id)
    .bind(company_id)
    .bind(fy_id)
    .execute(pool)
    .await?
    .last_insert_id() as i64;
    let invoice_id = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, status, date, due_date, total_amount, \
         journal_entry_id) VALUES (?, ?, 'validated', '2026-01-01', '2026-01-31', 100.00, ?)",
    )
    .bind(company_id)
    .bind(contact_id)
    .bind(je_id)
    .execute(pool)
    .await?
    .last_insert_id() as i64;
    for (level, cancelled) in reminders {
        sqlx::query(
            "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, \
             sent_at, channel, subject, body, cancelled_at) \
             VALUES (?, ?, ?, 0.00, '2026-02-01 10:00:00', 'manual', 'Rappel', 'Corps', \
             IF(?, '2026-02-02 10:00:00', NULL))",
        )
        .bind(company_id)
        .bind(invoice_id)
        .bind(level)
        .bind(cancelled)
        .execute(pool)
        .await?;
    }
    Ok(invoice_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Premier instant que l'exercice du décor (`2020-01-01` à `2030-12-31`) ne tient plus
    /// sûrement : un montage suit le jour du test et pose ses pièces sur N-1 et N, donc il
    /// reste juste jusqu'au **2029-12-31** (`docs/testing.md`, § *Les tests dans une autre
    /// année*). On s'arrête un an avant l'échéance, pour ne pas la découvrir le jour même.
    const FIN_DE_LA_GARDE_DU_DECOR: (i32, u32, u32) = (2029, 1, 1);

    /// `Err(message)` si `instant` atteint [`FIN_DE_LA_GARDE_DU_DECOR`] — #1197.
    fn exercice_du_decor_tient_encore(
        instant: chrono::DateTime<chrono::Utc>,
    ) -> Result<(), String> {
        use chrono::TimeZone;
        let (y, m, d) = FIN_DE_LA_GARDE_DU_DECOR;
        let limite = chrono::Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap();
        if instant >= limite {
            return Err(format!(
                "#1197 : l'exercice du décor (2020-01-01 à 2030-12-31, `seed_accounting_company`) \
                 est à moins d'un an de sa fin ({instant}). Élargir l'exercice du décor \
                 (`test_fixtures.rs`, `scripts/seed-dev-db.sql`, les specs et tests qui citent \
                 2020/2030) et mettre à jour `docs/testing.md` (§ *Les tests dans une autre année*)."
            ));
        }
        Ok(())
    }

    /// #1197 — la garde : le jour **réel** (non `KESH_TEST_INSTANT`, que la recette de 2029 pose
    /// à dessein) est antérieur au 2029-01-01. Rouge un an avant l'échéance de l'exercice du
    /// décor, qui tombe sinon sans signe avant-coureur.
    #[test]
    fn l_exercice_du_decor_tient_encore_un_an() {
        exercice_du_decor_tient_encore(chrono::Utc::now()).unwrap_or_else(|m| panic!("{m}"));
    }

    /// #1197 — sonde positive de la garde : sous un jour réel simulé du 2029-01-01 elle rougit,
    /// la veille elle est verte ; sans cela, un « vert » ne prouverait rien.
    #[test]
    fn la_garde_du_decor_rougit_au_2029_01_01() {
        use chrono::TimeZone;
        let veille = chrono::Utc
            .with_ymd_and_hms(2028, 12, 31, 23, 59, 59)
            .unwrap();
        let jour_j = chrono::Utc.with_ymd_and_hms(2029, 1, 1, 0, 0, 0).unwrap();
        assert!(exercice_du_decor_tient_encore(veille).is_ok());
        let err = exercice_du_decor_tient_encore(jour_j).unwrap_err();
        assert!(err.contains("#1197"), "{err}");
    }

    /// Teste que `seed_accounting_company` produit un état complet et
    /// cohérent. Utilise `sqlx::test` pour DB éphémère.
    #[sqlx::test(migrations = "./test-schema")]
    async fn seed_accounting_company_creates_complete_state(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.expect("seed");

        // Company
        let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(company_count, 1, "1 company expected");

        // Users
        let user_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'Admin' AND active = TRUE")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(user_count, 2, "2 Admin users expected (admin + changeme)");

        // Fiscal year
        let fy_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM fiscal_years WHERE status = 'Open' AND start_date = '2020-01-01' AND end_date = '2030-12-31'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(fy_count, 1, "1 fiscal_year 2020-2030 Open expected");

        // Accounts
        let account_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(account_count, 5, "5 accounts expected");
        assert_eq!(seeded.accounts.len(), 5);
        assert!(seeded.accounts.contains_key("1100"));
        assert!(seeded.accounts.contains_key("3000"));

        // Company invoice settings : FK cohérence (PK = company_id).
        let cis_receivable: i64 = sqlx::query_scalar(
            "SELECT default_receivable_account_id FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(seeded.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            cis_receivable, seeded.accounts["1100"],
            "default_receivable_account_id must point to account 1100"
        );

        let cis_revenue: i64 = sqlx::query_scalar(
            "SELECT default_revenue_account_id FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(seeded.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            cis_revenue, seeded.accounts["3000"],
            "default_revenue_account_id must point to account 3000"
        );

        // Story 18-1b : compte TVA due = compte Liability `2000` réutilisé.
        let cis_vat: i64 = sqlx::query_scalar(
            "SELECT default_vat_payable_account_id FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(seeded.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            cis_vat, seeded.accounts["2000"],
            "default_vat_payable_account_id must point to account 2000 (réutilisé)"
        );

        // Story 18-1c : compte d'impôt préalable = compte Asset `1000` réutilisé.
        let cis_recoverable: i64 = sqlx::query_scalar(
            "SELECT default_vat_recoverable_account_id FROM company_invoice_settings WHERE company_id = ?",
        )
        .bind(seeded.company_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            cis_recoverable, seeded.accounts["1000"],
            "default_vat_recoverable_account_id must point to account 1000 (réutilisé)"
        );
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn truncate_all_clears_all_tables(pool: MySqlPool) {
        // Seed quelque chose, puis truncate, puis vérifie tout vide.
        seed_accounting_company(&pool).await.unwrap();

        truncate_all(&pool).await.unwrap();

        let counts: Vec<(&str, i64)> = vec![
            (
                "companies",
                sqlx::query_scalar("SELECT COUNT(*) FROM companies")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
            ),
            (
                "users",
                sqlx::query_scalar("SELECT COUNT(*) FROM users")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
            ),
            (
                "accounts",
                sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
            ),
            (
                "fiscal_years",
                sqlx::query_scalar("SELECT COUNT(*) FROM fiscal_years")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
            ),
            (
                "company_invoice_settings",
                sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
            ),
        ];
        for (table, count) in counts {
            assert_eq!(count, 0, "table {table} should be empty after truncate");
        }
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn seed_changeme_user_only_creates_single_user(pool: MySqlPool) {
        let user_id = seed_changeme_user_only(&pool).await.unwrap();
        assert!(user_id > 0);

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 1);

        let username: String = sqlx::query_scalar("SELECT username FROM users WHERE id = ?")
            .bind(user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(username, "changeme");
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn mark_onboarding_complete_sets_step_10(pool: MySqlPool) {
        seed_accounting_company(&pool).await.unwrap();
        mark_onboarding_complete(&pool).await.unwrap();

        let step: i32 = sqlx::query_scalar(
            "SELECT step_completed FROM onboarding_state WHERE singleton = TRUE",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(step, 10);
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn seed_contact_and_product_creates_both(pool: MySqlPool) {
        let seeded = seed_accounting_company(&pool).await.unwrap();
        let (contact_id, product_id) = seed_contact_and_product(&pool, seeded.company_id)
            .await
            .unwrap();
        assert!(contact_id > 0);
        assert!(product_id > 0);

        let contact_name: String = sqlx::query_scalar("SELECT name FROM contacts WHERE id = ?")
            .bind(contact_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(contact_name, "CI Contact SA");

        let product_name: String = sqlx::query_scalar("SELECT name FROM products WHERE id = ?")
            .bind(product_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(product_name, "CI Product");
    }

    /// Issue #90 — `seed_accounting_company_no_fy` doit produire company +
    /// users + accounts + invoice settings + vat_rates mais **0** fiscal_year.
    #[sqlx::test(migrations = "./test-schema")]
    async fn seed_accounting_company_no_fy_skips_fiscal_year(pool: MySqlPool) {
        seed_accounting_company_no_fy(&pool).await.expect("seed");

        let company_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM companies")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(company_count, 1, "1 company expected");

        let user_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'Admin' AND active = TRUE")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(user_count, 2, "2 Admin users expected (admin + changeme)");

        let fy_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM fiscal_years")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(fy_count, 0, "fiscal_years must be empty (AC #34 scenario)");

        let account_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(account_count, 5, "5 accounts expected");

        let cis_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM company_invoice_settings")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(cis_count, 1, "1 company_invoice_settings expected");

        let vat_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_rates")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(vat_count, 4, "4 vat_rates expected");
    }

    // Story 17-3a — le test de synchro `TABLES_TO_TRUNCATE` ↔ schéma a été
    // déplacé vers `crate::backup::tests::backup_inventory_matches_schema`
    // (la const vit désormais dans `backup.rs`).
}
