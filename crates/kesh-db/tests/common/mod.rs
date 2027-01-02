//! Helpers partagés par les tests d'intégration qui doivent observer une
//! migration **en train de s'appliquer** sur une base déjà peuplée.
//!
//! # Pourquoi ce module existe
//!
//! Une migration de **backfill** ne peut pas être testée sous `#[sqlx::test]`
//! ordinaire : ce mode crée la base éphémère vide, applique **toutes** les
//! migrations, **puis** laisse le test insérer ses données. Le backfill
//! tournerait donc systématiquement sur des tables vides et le test ne
//! prouverait rien.
//!
//! Le montage correct est en trois temps :
//!
//! 1. `#[sqlx::test(migrations = false)]` — base vide, aucune migration ;
//! 2. [`apply_migrations_up_to`] avec l'index rendu par [`migrations_before`],
//!    puis insertion des données de test **en SQL brut** ;
//! 3. `kesh_db::MIGRATOR.run()` — la migration sous test s'exécute alors sur
//!    des données réelles.
//!
//! # Le piège que [`migrations_before`] existe pour fermer (garde-fou P6)
//!
//! L'index de la fenêtre doit être résolu **par version**, jamais par position
//! (`total - 1`, `&all[..n]` calculé à la main). Un index positionnel suppose
//! une frontière qui se **décale d'un cran à chaque migration ajoutée** par une
//! story ultérieure — et le symptôme est silencieux.
//!
//! Précédent vécu, Story 16-1a : le `total - 1` de `accounts_role_backfill.rs`
//! supposait que la migration 14-3a était la dernière du dépôt. L'ajout de
//! `20260727000001_invoice_lines_revenue_account` a fait appliquer le backfill
//! **avant** l'insertion des comptes de test. Deux tests sont tombés
//! bruyamment grâce à leur assertion de montage — mais
//! `backfill_skips_archived_accounts`, qui n'en avait pas, s'est mis à
//! **passer à vide** : ses rôles ressortaient `NULL` non pas parce que le
//! backfill écartait correctement un compte archivé, mais parce qu'il ne
//! tournait plus du tout sur ces lignes. Un test muet ne détecte plus aucune
//! régression, et rien ne le signale.
//!
//! Cf. § « Migration breaking policy », garde-fou **P6** de `CLAUDE.md`.

use std::borrow::Cow;

use sqlx::MySqlPool;
use sqlx::migrate::Migrator;

/// Applique les `n` premières migrations du `MIGRATOR` (checksums réels
/// préservés — c'est bien le SQL du dépôt qui s'exécute, pas une copie).
///
/// `n` provient de [`migrations_before`] : ne jamais le calculer
/// positionnellement au call site.
pub async fn apply_migrations_up_to(
    pool: &MySqlPool,
    n: usize,
) -> Result<(), sqlx::migrate::MigrateError> {
    let all = &kesh_db::MIGRATOR.migrations;
    assert!(
        n <= all.len(),
        "fenêtre de migrations hors bornes : {n} > {} — index positionnel ?",
        all.len()
    );
    let sub = Migrator {
        migrations: Cow::Borrowed(&all[..n]),
        ignore_missing: kesh_db::MIGRATOR.ignore_missing,
        locking: kesh_db::MIGRATOR.locking,
        no_tx: kesh_db::MIGRATOR.no_tx,
        ..Migrator::DEFAULT
    };
    sub.run(pool).await
}

/// Nombre de migrations à appliquer pour se placer **juste avant** celle de
/// version `version`, résolu **par version** dans le `MIGRATOR`.
///
/// `label` n'est utilisé que pour rendre le panic lisible si la migration a été
/// renommée ou supprimée — auquel cas le test doit échouer bruyamment plutôt
/// que de retomber sur un index plausible.
pub fn migrations_before(version: i64, label: &str) -> usize {
    kesh_db::MIGRATOR
        .migrations
        .iter()
        .position(|m| m.version == version)
        .unwrap_or_else(|| {
            panic!("migration {label} ({version}) introuvable dans le MIGRATOR — renommée ?")
        })
}

/// Les colonnes de `20261114000003_journal_lines_foreign_currency` (Story 37-3a)
/// que le dépôt courant **lit** (`LINE_COLUMNS` des lignes d'écriture) — posées
/// et retirées avec celles de la 37-1 par [`colonnes_multi_devises`], sur une
/// base d'avant les deux migrations. Sans les contraintes : le semis n'écrit
/// que des lignes CHF.
const COLONNES_LIGNES_EN_DEVISE: &[(&str, &str, &str)] = &[
    (
        "journal_entry_lines",
        "amount_currency",
        "DECIMAL(19,4) NULL",
    ),
    (
        "journal_entry_lines",
        "exchange_rate",
        "DECIMAL(20,10) NULL",
    ),
    ("journal_entry_lines", "rate_source", "VARCHAR(12) NULL"),
];

/// Les colonnes de `20261114000001_multi_currency_settings` (Story 37-1) que le
/// dépôt courant **lit** (listes de colonnes de `Company`, `FiscalYear`,
/// `Account`) : `(table, colonne, définition)`, types et défauts de la migration.
const COLONNES_MULTI_DEVISES: &[(&str, &str, &str)] = &[
    (
        "companies",
        "multi_currency_enabled",
        "BOOLEAN NOT NULL DEFAULT FALSE",
    ),
    ("companies", "fx_gain_account_id", "BIGINT NULL"),
    ("companies", "fx_loss_account_id", "BIGINT NULL"),
    ("companies", "fx_transit_account_id", "BIGINT NULL"),
    (
        "fiscal_years",
        "multi_currency",
        "BOOLEAN NOT NULL DEFAULT FALSE",
    ),
    (
        "fiscal_years",
        "opening_rate_kind",
        "ENUM('day', 'month') NOT NULL DEFAULT 'day'",
    ),
    (
        "fiscal_years",
        "closing_rate_kind",
        "ENUM('day', 'month') NOT NULL DEFAULT 'day'",
    ),
    (
        "accounts",
        "currency",
        "CHAR(3) CHARACTER SET ascii COLLATE ascii_general_ci NULL",
    ),
    ("accounts", "fx_gain_account_id", "BIGINT NULL"),
    ("accounts", "fx_loss_account_id", "BIGINT NULL"),
];

/// La colonne de `20261119000001_account_mirror` (Story 47-1) que le dépôt
/// courant **lit** : `columns!()` d'`Account`, et la garde des lignes
/// d'écriture (`validate_lines_accounts_in_tx`, AC-6). Posée et retirée avec
/// les colonnes multi-devises par [`colonnes_multi_devises`] (toute base
/// d'avant la 37-1 est aussi d'avant la 47-1), ou seule par [`colonne_miroir`].
const COLONNES_MIROIR: &[(&str, &str, &str)] = &[("accounts", "mirror_account_id", "BIGINT NULL")];

/// Les colonnes de `20261204000001_journal_lines_vat` (Story tva1-4a, AC-7 P6)
/// que le dépôt courant **lit et écrit** : `LINE_COLUMNS` et les deux `INSERT`
/// des lignes d'écriture (`insert_lines`, qui lie toujours les quatre colonnes
/// de TVA), `columns!()` et les `INSERT` d'`Account`. Sans clé étrangère ni
/// contrainte : le semis n'écrit que des lignes sans TVA. Posées et retirées
/// avec les colonnes multi-devises et avec celle du miroir (toute base d'avant
/// ces migrations est aussi d'avant la tva1-4a).
///
/// Story 81-1c (AC-1.7, P6) : `vat_rates.jurisdiction` de
/// `20261205000002_vat_jurisdiction` s'y ajoute — le dépôt courant la lit
/// (`VAT_RATE_COLS`) et filtre les taux par juridiction (`ensure_rates_valid`
/// d'une facture validée par le semis). Les colonnes de juridiction de
/// `vat_codes` et `vat_registrations` n'y sont pas : ces deux tables naissent
/// des migrations `20261203…` (81-1a, 81-3), après toute base montée par ces
/// helpers, et n'y existent donc pas.
const COLONNES_TVA: &[(&str, &str, &str)] = &[
    ("vat_rates", "jurisdiction", "CHAR(2) NOT NULL DEFAULT 'CH'"),
    ("journal_entry_lines", "vat_code_id", "BIGINT NULL"),
    ("journal_entry_lines", "vat_role", "VARCHAR(16) NULL"),
    ("journal_entry_lines", "vat_group", "SMALLINT NULL"),
    (
        "journal_entry_lines",
        "vat_base_amount",
        "DECIMAL(19,4) NULL",
    ),
    ("accounts", "default_vat_code_id", "BIGINT NULL"),
    // Story 86-3b (`20261218000002_journal_line_vat_activity`, P6) : l'activité
    // d'une ligne d'exportation, que `insert_lines` écrit et `LINE_COLUMNS` lit
    // toujours ; sans clé étrangère (la table des activités n'existe pas dans ces
    // bases) ni contrainte : le semis n'écrit que des lignes sans activité.
    ("journal_entry_lines", "vat_activity_id", "BIGINT NULL"),
];

/// Les deux colonnes de `20261210000001_account_freezes` (Story 88-1a) que le
/// dépôt courant **lit** : `columns!()` d'`Account`, et, depuis la Story
/// 88-1b, la lecture des bornes de gel de **toute** écriture
/// (`accounts::freeze_bounds_in_tx`). Posées et retirées avec la colonne miroir
/// (toute base d'avant la 47-1 est aussi d'avant la 88-1a).
const COLONNES_GEL: &[(&str, &str, &str)] = &[
    ("accounts", "frozen_full_through", "DATE NULL"),
    ("accounts", "frozen_amounts_through", "DATE NULL"),
];

/// Les colonnes de `20261205000001_payment_batch_pain001_download` (Story 89-1)
/// que le dépôt courant **lit** : `BATCH_COLS`, `ITEM_COLS` et les prédicats
/// `OPEN_BATCH_LINE_SQL` / `HOLDING_BATCH_LINE_SQL`. Toute base d'avant la 47-1
/// (ou la 37-1) est aussi d'avant la 89-1 : posées et retirées avec elles par
/// [`colonnes_multi_devises`] et [`colonne_miroir`]. Sans contrainte : seules
/// les colonnes sont lues.
const COLONNES_LOTS_TELECHARGES: &[(&str, &str, &str)] = &[
    (
        "payment_batches",
        "pain001_first_downloaded_at",
        "DATETIME(3) NULL",
    ),
    (
        "payment_batches",
        "pain001_download_tracked",
        "BOOLEAN NOT NULL DEFAULT FALSE",
    ),
    ("payment_batches", "pain001_xml", "MEDIUMTEXT NULL"),
    ("payment_batches", "cancel_declaration", "VARCHAR(32) NULL"),
    ("payment_batch_items", "released_at", "DATETIME(3) NULL"),
];

/// La colonne de `20261227000001_company_manages_leases` (Story 80-6) que le dépôt
/// courant **lit** (listes de colonnes de `Company`). Toute base d'avant la 37-1 ou
/// la 47-1 est aussi d'avant la 80-6 : posée et retirée avec elles.
const COLONNES_LOYERS: &[(&str, &str, &str)] = &[(
    "companies",
    "manages_leases",
    "BOOLEAN NOT NULL DEFAULT FALSE",
)];

/// Les colonnes de `20261216000001_vat_documents` (Story 85-2) que le dépôt
/// courant **lit et écrit** (listes de colonnes et `INSERT` des articles,
/// contacts, factures et lignes, avoirs et lignes, factures fournisseur et
/// lignes, réglages de facturation). Sans clé étrangère ni contrainte : le
/// semis n'écrit que les défauts. Toute base d'avant la 37-1 ou la 47-1 est
/// aussi d'avant la 85-2 : posées et retirées avec elles.
const COLONNES_DOCUMENTS_CODES: &[(&str, &str, &str)] = &[
    ("products", "vat_code_id", "BIGINT NULL"),
    (
        "products",
        "price_type",
        "VARCHAR(8) NOT NULL DEFAULT 'net'",
    ),
    ("invoice_lines", "vat_code_id", "BIGINT NULL"),
    (
        "invoice_lines",
        "price_type",
        "VARCHAR(8) NOT NULL DEFAULT 'net'",
    ),
    ("credit_note_lines", "vat_code_id", "BIGINT NULL"),
    (
        "credit_note_lines",
        "price_type",
        "VARCHAR(8) NOT NULL DEFAULT 'net'",
    ),
    (
        "invoices",
        "vat_rounding",
        "VARCHAR(10) NOT NULL DEFAULT 'per_line'",
    ),
    ("invoices", "supply_country", "CHAR(2) NULL"),
    ("invoices", "customer_vat_number", "VARCHAR(32) NULL"),
    // Story 85-6b1 (`20261217000001_invoice_reverse_charge`) : la case de la facture,
    // que le dépôt lit et écrit ; `vat_codes.reverse_charge` n'y est pas (la table
    // n'existe pas dans ces bases, comme pour `COLONNES_TVA`).
    ("invoices", "reverse_charge", "BOOLEAN NULL"),
    // Story 115-1 (`20270110000001_invoice_external`) : l'origine du PDF, que le
    // dépôt lit.
    (
        "invoices",
        "pdf_origin",
        "VARCHAR(8) NOT NULL DEFAULT 'kesh'",
    ),
    // Story 115-3b (`20270111000001_invoice_external_fields`) : la facture émise
    // ailleurs, que le dépôt lit et écrit.
    ("invoices", "external_request_sha256", "CHAR(64) NULL"),
    ("invoices", "external_total", "DECIMAL(19,4) NULL"),
    ("invoices", "external_vat_total", "DECIMAL(19,4) NULL"),
    (
        "invoices",
        "external_payment_reference",
        "VARCHAR(140) NULL",
    ),
    (
        "credit_notes",
        "vat_rounding",
        "VARCHAR(10) NOT NULL DEFAULT 'per_line'",
    ),
    (
        "supplier_invoices",
        "prices_include_vat",
        "TINYINT(1) NOT NULL DEFAULT 0",
    ),
    ("supplier_invoice_lines", "vat_code_id", "BIGINT NULL"),
    ("supplier_invoice_lines", "vat_amount", "DECIMAL(19,4) NULL"),
    (
        "supplier_invoice_lines",
        "declared_base_amount",
        "DECIMAL(19,4) NULL",
    ),
    ("contacts", "vat_number", "VARCHAR(32) NULL"),
    (
        "company_invoice_settings",
        "default_product_price_type",
        "VARCHAR(8) NOT NULL DEFAULT 'net'",
    ),
    (
        "company_invoice_settings",
        "price_display",
        "VARCHAR(8) NOT NULL DEFAULT 'net'",
    ),
];

/// Story 47-1 — pose (`true`) ou retire (`false`) la colonne du compte miroir
/// sur une base d'**avant** la migration 47-1 mais d'après la 37-1 : un semis
/// qui passe par le dépôt courant (écritures, comptes) la lit. ⚠️ Le retrait est
/// **obligatoire** avant `MIGRATOR.run()`, qui l'ajoute lui-même. Story
/// tva1-4a : les colonnes de TVA ([`COLONNES_TVA`]) vont avec elle ; depuis la
/// Story 88-1b, les deux colonnes du gel de compte (88-1a) suivent aussi ;
/// Story 89-1 : les colonnes des lots téléchargés de même.
#[allow(dead_code)]
pub async fn colonne_miroir(pool: &MySqlPool, poser: bool) {
    poser_ou_retirer(
        pool,
        COLONNES_MIROIR
            .iter()
            .chain(COLONNES_TVA.iter())
            .chain(COLONNES_GEL.iter())
            .chain(COLONNES_LOTS_TELECHARGES.iter())
            .chain(COLONNES_DOCUMENTS_CODES.iter())
            .chain(COLONNES_LOYERS.iter()),
        poser,
    )
    .await;
    tables_decomptes_tva(pool, poser).await;
}

/// Story 84-2 — les deux tables de `20261211000001_vat_returns` (Story 84-1)
/// que **tout** écrivain du journal lit depuis la 84-2
/// (`vat_returns::filed_freeze_facts_in_tx`), réduites aux colonnes lues :
/// posées vides le temps d'un semis par le dépôt courant, puis retirées avant
/// `MIGRATOR.run()`, qui les crée lui-même (toute base d'avant la 47-1 ou la
/// 37-1 est aussi d'avant la 84-1). Sans clé étrangère ni contrainte ; avec
/// les trois index que la lecture force (`FORCE INDEX`). Story tva4b-1 : avec
/// `settlement_entry_id`, que la propriété d'une écriture lit
/// (`journal_entries::document_owners`, bloc du décompte de TVA).
async fn tables_decomptes_tva(pool: &MySqlPool, poser: bool) {
    let requetes: &[&str] = if poser {
        &[
            "CREATE TABLE vat_returns (id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY, \
             company_id BIGINT NOT NULL, period_start DATE NOT NULL, period_end DATE NOT NULL, \
             kind VARCHAR(16) NOT NULL, status VARCHAR(16) NOT NULL, filed_at DATETIME(3) NULL, \
             reopened_at DATETIME(3) NULL, settlement_entry_id BIGINT NULL, \
             INDEX idx_vat_returns_company_status_period \
             (company_id, status, period_start, period_end))",
            "CREATE TABLE vat_return_lines (id BIGINT NOT NULL AUTO_INCREMENT PRIMARY KEY, \
             vat_return_id BIGINT NOT NULL, company_id BIGINT NOT NULL, \
             journal_entry_id BIGINT NOT NULL, entry_date DATE NOT NULL, \
             rate_category VARCHAR(32) NULL, \
             INDEX idx_vat_return_lines_company_entry (company_id, journal_entry_id), \
             INDEX idx_vat_return_lines_company_category_date \
             (company_id, rate_category, entry_date))",
        ]
    } else {
        &["DROP TABLE vat_return_lines", "DROP TABLE vat_returns"]
    };
    for sql in requetes {
        sqlx::query(sqlx::AssertSqlSafe(*sql))
            .execute(pool)
            .await
            .unwrap_or_else(|e| panic!("tables des décomptes de TVA ({sql}) : {e}"));
    }
}

async fn poser_ou_retirer<'a>(
    pool: &MySqlPool,
    colonnes: impl Iterator<Item = &'a (&'a str, &'a str, &'a str)>,
    poser: bool,
) {
    for (table, colonne, definition) in colonnes {
        let sql = if poser {
            format!("ALTER TABLE {table} ADD COLUMN {colonne} {definition}")
        } else {
            format!("ALTER TABLE {table} DROP COLUMN {colonne}")
        };
        sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
            .execute(pool)
            .await
            .unwrap_or_else(|e| panic!("colonne {table}.{colonne} : {e}"));
    }
}

/// Story 49-1a — pose (`true`) ou retire (`false`) `line_type` sur
/// `invoice_lines` et `credit_note_lines`, sur une base d'**avant** la
/// migration `20261118000002` : un semis qui passe par le dépôt courant
/// (`invoices::create`, `validate_invoice`, `create_credit_note`) l'écrit et le
/// lit. Sans contrainte : seule la colonne est lue. ⚠️ Le retrait est
/// **obligatoire** avant `MIGRATOR.run()` : la migration la pose par
/// `ADD COLUMN IF NOT EXISTS`, qui sauterait en silence — et le test passerait
/// sur une montée qui n'a pas créé la colonne.
#[allow(dead_code)]
pub async fn colonnes_types_de_ligne(pool: &MySqlPool, poser: bool) {
    for table in ["invoice_lines", "credit_note_lines"] {
        let sql = if poser {
            format!(
                "ALTER TABLE {table} ADD COLUMN line_type VARCHAR(16) NOT NULL DEFAULT 'priced'"
            )
        } else {
            format!("ALTER TABLE {table} DROP COLUMN line_type")
        };
        sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
            .execute(pool)
            .await
            .unwrap_or_else(|e| panic!("colonne {table}.line_type : {e}"));
    }
}

/// Story 80-5a — pose (`true`) ou retire (`false`) le lien d'une facture à son bail
/// (`20261226000001_invoice_lease_link`), sur une base d'**avant** cette migration : un
/// semis qui passe par le dépôt courant l'écrit et le lit. Sans contrainte ni la colonne
/// engendrée, que le dépôt ne lit pas. ⚠️ Le retrait est **obligatoire** avant
/// `MIGRATOR.run()`, qui les ajoute lui-même et échouerait sinon.
#[allow(dead_code)]
pub async fn colonnes_du_lien_au_bail(pool: &MySqlPool, poser: bool) {
    const COLONNES: &[(&str, &str, &str)] = &[
        ("invoices", "lease_id", "BIGINT NULL"),
        ("invoices", "lease_kind", "VARCHAR(16) NULL"),
        ("invoices", "lease_period_start", "DATE NULL"),
        ("invoices", "lease_period_end", "DATE NULL"),
        ("invoice_lines", "lease_nature", "VARCHAR(24) NULL"),
    ];
    poser_ou_retirer(pool, COLONNES.iter(), poser).await;
}

/// Story 37-1 — pose (`true`) ou retire (`false`) les colonnes multi-devises
/// sur une base d'**avant** la migration 37-1 : un semis qui passe par le dépôt
/// courant (`companies::create`, `journal_entries::create_in_tx`…) les lit.
/// ⚠️ Le retrait est **obligatoire** avant `MIGRATOR.run()`, qui les ajoute
/// lui-même (sans `IF NOT EXISTS`). Même geste que les colonnes de la 33-1a
/// posées le temps d'un semis (`migrations_upgrade_path.rs`,
/// `lettering_documents_backfill.rs`).
#[allow(dead_code)]
pub async fn colonnes_multi_devises(pool: &MySqlPool, poser: bool) {
    poser_ou_retirer(
        pool,
        COLONNES_MULTI_DEVISES
            .iter()
            .chain(COLONNES_LIGNES_EN_DEVISE.iter())
            .chain(COLONNES_MIROIR.iter())
            .chain(COLONNES_TVA.iter())
            .chain(COLONNES_GEL.iter())
            .chain(COLONNES_LOTS_TELECHARGES.iter())
            .chain(COLONNES_DOCUMENTS_CODES.iter())
            .chain(COLONNES_LOYERS.iter()),
        poser,
    )
    .await;
    tables_decomptes_tva(pool, poser).await;
}
