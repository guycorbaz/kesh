//! Story 9-2b — les fonctions `serialize_<table>_csv` (Decision §scope-tables).
//!
//! ⚠️ **Ce nombre était écrit ici, et il mentait** : l'en-tête annonçait « 16
//! fonctions » alors qu'il y en avait **19**, puis **30** avec la 25-5-a. Il a
//! été retiré plutôt que corrigé — *un décompte qu'aucun calcul ne tient se
//! périme en silence, et celui-ci l'avait fait deux fois.* Le seul nombre qui
//! compte est désormais **dérivé** : cf. `TABLES_EXPORTEES` (`exports/global.rs`).
//!
//! Format CSV identique Story 9-2a §csv-format :
//! - UTF-8 BOM en tête (`\xEF\xBB\xBF`)
//! - Délimiteur `;`
//! - Terminator CRLF (`\r\n`)
//! - Escaping RFC 4180 automatique (chaînes contenant `;`/`"`/`\n` entourées
//!   de `"…"`, `"` interne doublé en `""`)
//! - Dates au format ISO 8601 (`YYYY-MM-DD` pour `NaiveDate`,
//!   `YYYY-MM-DDTHH:MM:SSZ` pour `NaiveDateTime` UTC)
//! - Chaque `Decimal` s'écrit à l'échelle de sa colonne dans le schéma, sans
//!   arrondi (constantes `DEC_*`) ; les rapports (`kesh-report::csv`)
//!   arrondissent au centime, l'export global non (Story 48-11, #1245)
//!
//! Pattern privé `write_csv_bom` + `make_csv_writer` factorisés en haut du
//! fichier (Decision §csv-helper-reuse — duplication intentionnelle vs
//! `kesh-report::csv` pour respecter DD-12).
//!
//! Chaque serializer accepte n'importe quel `W: Write` (typiquement `Vec<u8>`
//! côté handler), retourne `Result<(), AppError>`. Une erreur csv interne est
//! mappée vers `AppError::GlobalExportFailed(format!("csv {table}: {e}"))`.

use std::io::Write;

use chrono::{NaiveDate, NaiveDateTime, SecondsFormat, TimeZone, Utc};
use rust_decimal::Decimal;

use crate::errors::AppError;
use kesh_db::entities::audit_log::AuditLogEntry;
use kesh_db::entities::contact_person::ContactPerson;
use kesh_db::entities::imported_supplier_invoice::ImportedSupplierInvoice;
use kesh_db::entities::product_price::ProductPrice;
use kesh_db::entities::{
    Account, BankAccount, BankImport, BankProfile, BankTransaction, Company,
    CompanyDunningSettings, CompanyInvoiceSettings, Contact, CreditNote, CreditNoteLine,
    DunningLevel, FiscalYear, Invoice, InvoiceLine, InvoiceReminder, InvoiceSettlement,
    JournalEntry, JournalEntryLine, PaymentBatch, PaymentBatchItem, Product, Project,
    ReconciliationRule, SupplierInvoice, SupplierInvoiceLine, VatRate,
};

// ===========================================================================
// Helpers privés
// ===========================================================================

/// Écrit le BOM UTF-8 (`\xEF\xBB\xBF`) en tête du writer.
///
/// Indispensable pour qu'Excel CH/DE et LibreOffice détectent l'encoding
/// UTF-8 (sans BOM, Excel interprète le fichier en ISO-8859-1 → caractères
/// accentués cassés). Cohérent Story 9-2a `kesh-report::csv::*` qui injecte
/// le BOM avant chaque rapport.
fn write_csv_bom<W: Write>(writer: &mut W) -> Result<(), AppError> {
    writer
        .write_all(&[0xEF, 0xBB, 0xBF])
        .map_err(|e| AppError::GlobalExportFailed(format!("csv bom write: {e}")))
}

/// Crée un `csv::Writer` configuré pour le format Story 9-2a (`;` + CRLF +
/// RFC 4180 escaping automatique).
fn make_csv_writer<W: Write>(writer: W) -> csv::Writer<W> {
    csv::WriterBuilder::new()
        .delimiter(b';')
        .terminator(csv::Terminator::CRLF)
        .from_writer(writer)
}

/// Map une `csv::Error` vers `AppError::GlobalExportFailed`.
///
/// Le `table` permet de tracer rapidement quelle table a échoué dans les
/// logs serveur — utile pour diagnostiquer un cas avec une colonne corrompue
/// en DB.
fn map_csv_err(table: &str, e: csv::Error) -> AppError {
    AppError::GlobalExportFailed(format!("csv {table}: {e}"))
}

/// Map une erreur d'I/O générique (flush) vers `AppError::GlobalExportFailed`.
fn map_flush_err(table: &str, e: std::io::Error) -> AppError {
    AppError::GlobalExportFailed(format!("csv {table} flush: {e}"))
}

/// Format `NaiveDate` → `YYYY-MM-DD`.
fn fmt_date(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Format `Option<NaiveDate>` → `YYYY-MM-DD` ou chaîne vide si `None`.
fn fmt_opt_date(d: Option<NaiveDate>) -> String {
    d.map(fmt_date).unwrap_or_default()
}

/// Format `NaiveDateTime` → `YYYY-MM-DDTHH:MM:SSZ` (UTC strict).
///
/// On suppose que la DB stocke les timestamps en UTC naïf (convention Kesh
/// — pas de timezone côté DB, l'API insère via `chrono::Utc::now()`).
fn fmt_dt(dt: NaiveDateTime) -> String {
    Utc.from_utc_datetime(&dt)
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Format `Option<NaiveDateTime>` → ISO 8601 UTC ou chaîne vide.
fn fmt_opt_dt(dt: Option<NaiveDateTime>) -> String {
    dt.map(fmt_dt).unwrap_or_default()
}

/// Échelle (nombre de décimales) des colonnes `DECIMAL(19,4)` du schéma.
const DEC_19_4: usize = 4;
/// Échelle des colonnes `DECIMAL(19,2)` du schéma.
const DEC_19_2: usize = 2;
/// Échelle des colonnes `DECIMAL(18,2)` du schéma.
const DEC_18_2: usize = 2;
/// Échelle des colonnes `DECIMAL(7,2)` du schéma.
const DEC_7_2: usize = 2;
/// Échelle des colonnes `DECIMAL(5,2)` du schéma.
const DEC_5_2: usize = 2;
/// Échelle des colonnes `DECIMAL(4,2)` du schéma (taux de référence d'un bail,
/// Story 80-1a).
const DEC_4_2: usize = 2;
/// Échelle de la surface (`DECIMAL(9,2)`) et du volume (`DECIMAL(10,2)`) d'un
/// objet (Story 80-4a).
const DEC_MESURE: usize = 2;
/// Échelle des colonnes `DECIMAL(20,10)` du schéma.
const DEC_20_10: usize = 10;

/// Format `Decimal` à l'échelle **de sa colonne** dans le schéma (constantes
/// `DEC_*`), **sans arrondi** : une valeur lue en base a au plus l'échelle de
/// sa colonne, la précision égale à cette échelle complète par des zéros et ne
/// coupe jamais (Story 48-11, D5 : `10.0050` → `10.0050`, `150.25` →
/// `150.2500`). Ne pas passer une échelle inférieure à celle de la colonne : la
/// précision de `format!` **coupe** les chiffres en trop au lieu de les arrondir
/// (`debug_assert!` ci-dessous). Borne : le tampon de `rust_decimal` fait 32
/// caractères ; les colonnes `DECIMAL(19,4)` (20 caractères) et
/// `DECIMAL(20,10)` (21) y tiennent, une échelle ou un entier plus grands non.
fn fmt_decimal_scale(d: Decimal, scale: usize) -> String {
    debug_assert!(
        d.scale() as usize <= scale,
        "échelle {} de {d} supérieure à celle de sa colonne ({scale}) : la précision couperait",
        d.scale()
    );
    format!("{d:.scale$}")
}

/// Format `Option<Decimal>` à l'échelle **de sa colonne** (Story 37-3a :
/// `amount_currency` à 4, `exchange_rate` à 10 décimales) ou chaîne vide.
fn fmt_opt_decimal_scale(d: Option<Decimal>, scale: usize) -> String {
    d.map(|d| fmt_decimal_scale(d, scale)).unwrap_or_default()
}

/// Format `Option<i64>` → `i64.to_string()` ou chaîne vide.
fn fmt_opt_i64(v: Option<i64>) -> String {
    v.map(|i| i.to_string()).unwrap_or_default()
}

/// Format `Option<String>` → string ou chaîne vide.
fn fmt_opt_str(s: &Option<String>) -> String {
    txt(s.clone().unwrap_or_default())
}

/// Toute cellule de **texte libre** passe par ici (Story 25-5-a, #386).
///
/// ⛔ **`csv_sanitize` existait et cet export ne l'employait NULLE PART.** Elle
/// avait été extraite de `routes::invoices` par la 25-1c-a précisément pour
/// être réutilisée ; l'export de souveraineté, qui produit le fichier qu'un
/// utilisateur ouvrira dans un tableur pour migrer, était passé à côté.
///
/// Une cellule commençant par `=`, `+`, `-` ou `@` est interprétée comme une
/// **formule** par Excel et LibreOffice. Un nom de contact, une description de
/// ligne ou un `details_json` d'audit sont du texte que l'utilisateur contrôle.
///
/// ⚠️ La 25-5-a ajoute onze tables **pleines de texte libre** — libellés
/// d'avoirs, descriptions de lignes fournisseurs, noms de projets, personnes de
/// contact, instantanés d'audit —, donc elle élargissait la surface sans
/// fermer le trou. *L'omission est antérieure ; c'est cette story qui la rendait
/// coûteuse.*
fn txt(s: String) -> String {
    crate::util::csv_sanitize(s)
}

/// Format `bool` → `"true"` / `"false"` (interopérable Excel / Sheets).
fn fmt_bool(b: bool) -> String {
    if b { "true".into() } else { "false".into() }
}

/// Format `Option<bool>` → `"true"` / `"false"` ou chaîne vide si `None`
/// (Story 30-2a : `is_qr_iban` d'un document sans QR).
fn fmt_opt_bool(b: Option<bool>) -> String {
    b.map(fmt_bool).unwrap_or_default()
}

// ===========================================================================
// 16 serializers (ordre §scope-tables)
// ===========================================================================

/// Sérialise une `Company` en CSV 1-row (referential principal du tenant).
pub fn serialize_company_csv<W: Write>(rows: &[Company], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "name",
        "first_name",
        "last_name",
        "address",
        "address_street",
        "address_building",
        "address_postal_code",
        "address_city",
        "address_country",
        "email",
        "phone",
        "website",
        "ide_number",
        "org_type",
        "accounting_language",
        "instance_language",
        // Story 24-4c (#380) : sans cette colonne, l'export de souverainete ne
        // dirait pas jusqu'ou les livres sont arretes -- une information que le
        // reviseur cherche en premier. Elle est ici parce qu'un export complet
        // doit l'etre, PAS parce qu'elle protegerait d'une restauration : ce
        // CSV n'a aucun importeur (cf. l'audit `books.restored`).
        "books_locked_through",
        "is_stub",
        // Story 37-1 (AC-6) : le réglage multi-devises et ses trois comptes.
        "multi_currency_enabled",
        "fx_gain_account_id",
        "fx_loss_account_id",
        "fx_transit_account_id",
        "version",
        "created_at",
        "updated_at",
        // Story 80-6 (AC-11) : en DERNIÈRE position — un lecteur par rang garde
        // toutes les colonnes d'avant à leur place.
        "manages_leases",
    ])
    .map_err(|e| map_csv_err("company", e))?;
    for c in rows {
        csv.write_record([
            c.id.to_string(),
            txt(c.name.clone()),
            fmt_opt_str(&c.first_name),
            fmt_opt_str(&c.last_name),
            txt(c.address.clone()),
            txt(c.address_street.clone()),
            txt(c.address_building.clone()),
            txt(c.address_postal_code.clone()),
            txt(c.address_city.clone()),
            txt(c.address_country.clone()),
            fmt_opt_str(&c.email),
            fmt_opt_str(&c.phone),
            fmt_opt_str(&c.website),
            fmt_opt_str(&c.ide_number),
            c.org_type.as_str().to_string(),
            c.accounting_language.as_str().to_string(),
            c.instance_language.as_str().to_string(),
            c.books_locked_through
                .map(|d| d.to_string())
                .unwrap_or_default(),
            fmt_bool(c.is_stub),
            fmt_bool(c.multi_currency_enabled),
            fmt_opt_i64(c.fx_gain_account_id),
            fmt_opt_i64(c.fx_loss_account_id),
            fmt_opt_i64(c.fx_transit_account_id),
            c.version.to_string(),
            fmt_dt(c.created_at),
            fmt_dt(c.updated_at),
            fmt_bool(c.manages_leases),
        ])
        .map_err(|e| map_csv_err("company", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("company", e))
}

/// Sérialise les `FiscalYear` en CSV.
pub fn serialize_fiscal_years_csv<W: Write>(
    rows: &[FiscalYear],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "name",
        "start_date",
        "end_date",
        "status",
        // Story 37-1 (AC-6) : le mode et les genres de cours de l'exercice.
        "multi_currency",
        "opening_rate_kind",
        "closing_rate_kind",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("fiscal_years", e))?;
    for fy in rows {
        csv.write_record([
            fy.id.to_string(),
            fy.company_id.to_string(),
            txt(fy.name.clone()),
            fmt_date(fy.start_date),
            fmt_date(fy.end_date),
            fy.status.as_str().to_string(),
            fmt_bool(fy.multi_currency),
            fy.opening_rate_kind.as_str().to_string(),
            fy.closing_rate_kind.as_str().to_string(),
            fmt_dt(fy.created_at),
            fmt_dt(fy.updated_at),
        ])
        .map_err(|e| map_csv_err("fiscal_years", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("fiscal_years", e))
}

/// Sérialise les `Account` en CSV (plan comptable, archives incluses).
pub fn serialize_accounts_csv<W: Write>(rows: &[Account], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "number",
        "name",
        "account_type",
        "parent_id",
        "active",
        // Story 14-3a — l'en-tête est écrit à la main : tout champ ajouté à
        // `Account` doit être répercuté ici ET dans le write_record ci-dessous.
        "role",
        "postable",
        // Story 37-1 (AC-6) : la devise (vide = CHF) et les comptes de
        // différence propres (vides = réglage de la société).
        "currency",
        "fx_gain_account_id",
        "fx_loss_account_id",
        "version",
        "created_at",
        "updated_at",
        // Story 47-1 (AC-13) : le compte miroir, à la fin de la ligne (vide =
        // aucun) — l'ordre des colonnes d'avant ne bouge pas.
        "mirror_account_id",
        // Story tva1-4a (AC-7) : le code TVA par défaut, en fin de ligne (vide
        // = aucun).
        "default_vat_code_id",
        // Story 88-1a (AC-2) : les deux bornes de gel, en fin de ligne après
        // le miroir (`AAAA-MM-JJ`, vide = aucun gel) — et, depuis la fusion
        // des Epics 81 et 88, après le code TVA par défaut.
        "frozen_full_through",
        "frozen_amounts_through",
    ])
    .map_err(|e| map_csv_err("accounts", e))?;
    for a in rows {
        csv.write_record([
            a.id.to_string(),
            a.company_id.to_string(),
            txt(a.number.clone()),
            txt(a.name.clone()),
            a.account_type.as_str().to_string(),
            fmt_opt_i64(a.parent_id),
            fmt_bool(a.active),
            a.role.map(|r| r.as_str().to_string()).unwrap_or_default(),
            fmt_bool(a.postable),
            fmt_opt_str(&a.currency),
            fmt_opt_i64(a.fx_gain_account_id),
            fmt_opt_i64(a.fx_loss_account_id),
            a.version.to_string(),
            fmt_dt(a.created_at),
            fmt_dt(a.updated_at),
            fmt_opt_i64(a.mirror_account_id),
            fmt_opt_i64(a.default_vat_code_id),
            fmt_opt_date(a.frozen_full_through),
            fmt_opt_date(a.frozen_amounts_through),
        ])
        .map_err(|e| map_csv_err("accounts", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("accounts", e))
}

/// Sérialise les en-têtes `JournalEntry` en CSV (cœur comptable).
pub fn serialize_journal_entries_csv<W: Write>(
    rows: &[JournalEntry],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "fiscal_year_id",
        "entry_number",
        "entry_date",
        "journal",
        "description",
        "version",
        // ⛔ snake_case : cet en-tête est un export TABLE, pas une réponse JSON.
        // ⚠️ Sans cette colonne, l'export comptable complet — celui que le
        // réviseur consulte — ne montrerait AUCUNE trace d'une contre-passation,
        // en contradiction avec l'exigence (art. 958f CO) que la Story 24-4a sert.
        // Et rien ne rougirait : `backup_inventory_matches_schema` ne compare que
        // la liste des TABLES, jamais les colonnes d'un CSV.
        "reverses_entry_id",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("journal_entries", e))?;
    for je in rows {
        csv.write_record([
            je.id.to_string(),
            je.company_id.to_string(),
            je.fiscal_year_id.to_string(),
            je.entry_number.to_string(),
            fmt_date(je.entry_date),
            je.journal.as_str().to_string(),
            txt(je.description.clone()),
            je.version.to_string(),
            je.reverses_entry_id
                .map(|v| v.to_string())
                .unwrap_or_default(),
            fmt_dt(je.created_at),
            fmt_dt(je.updated_at),
        ])
        .map_err(|e| map_csv_err("journal_entries", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("journal_entries", e))
}

/// Sérialise les lignes `JournalEntryLine` en CSV.
pub fn serialize_journal_entry_lines_csv<W: Write>(
    rows: &[JournalEntryLine],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "entry_id",
        "account_id",
        "line_order",
        "debit",
        "credit",
        "project_id",
        // Story 15-1a-i (#518) — la marque du lettrage : l'export existe pour
        // que l'utilisateur vérifie ce que Kesh affirme, ce qui est soldé compris.
        "lettering_key",
        "lettering_origin",
        // Story 37-3a (AC-8) — la partie en devise, aux échelles de ses
        // colonnes (4 et 10 décimales) ; aucune colonne de devise : la devise
        // d'une ligne se lit dans le CSV des comptes.
        "amount_currency",
        "exchange_rate",
        "rate_source",
        // Story tva1-4a (AC-7) — les attributs TVA, en fin de ligne (vides pour
        // une ligne sans TVA) ; la base déclarée à l'échelle de sa colonne.
        "vat_code_id",
        "vat_role",
        "vat_group",
        "vat_base_amount",
        // Story 86-3b (AC-9) — l'activité d'une ligne d'exportation, en fin de
        // ligne (vide = non ventilée).
        "vat_activity_id",
    ])
    .map_err(|e| map_csv_err("journal_entry_lines", e))?;
    for jl in rows {
        csv.write_record([
            jl.id.to_string(),
            jl.entry_id.to_string(),
            jl.account_id.to_string(),
            jl.line_order.to_string(),
            fmt_decimal_scale(jl.debit, DEC_19_4),
            fmt_decimal_scale(jl.credit, DEC_19_4),
            // Tag analytique (Epic 19) — vide si ligne non taguée.
            jl.project_id.map(|p| p.to_string()).unwrap_or_default(),
            // Lettrage (15-1a-i) — vide si la ligne est ouverte. L'origine est
            // un code fermé (`document`, `reversal`, `manual`, contrainte
            // `chk_jel_lettering_origin`) : elle passe tout de même par `txt`,
            // comme toute cellule texte lue en base.
            jl.lettering_key.map(|k| k.to_string()).unwrap_or_default(),
            txt(jl.lettering_origin.clone().unwrap_or_default()),
            // Montant en devise à 4 décimales, cours à 10 : l'échelle du schéma.
            fmt_opt_decimal_scale(jl.amount_currency, DEC_19_4),
            fmt_opt_decimal_scale(jl.exchange_rate, DEC_20_10),
            fmt_opt_str(&jl.rate_source),
            fmt_opt_i64(jl.vat_code_id),
            fmt_opt_str(&jl.vat_role),
            jl.vat_group.map(|g| g.to_string()).unwrap_or_default(),
            fmt_opt_decimal_scale(jl.vat_base_amount, DEC_19_4),
            fmt_opt_i64(jl.vat_activity_id),
        ])
        .map_err(|e| map_csv_err("journal_entry_lines", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("journal_entry_lines", e))
}

/// Sérialise les `Contact` en CSV (carnet d'adresses, archives incluses).
pub fn serialize_contacts_csv<W: Write>(rows: &[Contact], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "contact_type",
        "name",
        "first_name",
        "last_name",
        "salutation",
        "language",
        "client_number",
        "is_client",
        "is_supplier",
        "address",
        "address_street",
        "address_building",
        "address_postal_code",
        "address_city",
        "address_country",
        "email",
        "phone",
        "ide_number",
        "default_payment_terms",
        "default_payment_terms_days",
        "active",
        "version",
        "created_at",
        "updated_at",
        // Story 85-2 : en fin de ligne, aucune colonne d'avant ne bouge.
        "vat_number",
    ])
    .map_err(|e| map_csv_err("contacts", e))?;
    for c in rows {
        csv.write_record([
            c.id.to_string(),
            c.company_id.to_string(),
            c.contact_type.as_str().to_string(),
            txt(c.name.clone()),
            fmt_opt_str(&c.first_name),
            fmt_opt_str(&c.last_name),
            c.salutation.as_str().to_string(),
            c.language
                .map(|l| l.as_str().to_string())
                .unwrap_or_default(),
            fmt_opt_str(&c.client_number),
            fmt_bool(c.is_client),
            fmt_bool(c.is_supplier),
            fmt_opt_str(&c.address),
            fmt_opt_str(&c.address_street),
            fmt_opt_str(&c.address_building),
            fmt_opt_str(&c.address_postal_code),
            fmt_opt_str(&c.address_city),
            fmt_opt_str(&c.address_country),
            fmt_opt_str(&c.email),
            fmt_opt_str(&c.phone),
            fmt_opt_str(&c.ide_number),
            fmt_opt_str(&c.default_payment_terms),
            c.default_payment_terms_days
                .map(|d| d.to_string())
                .unwrap_or_default(),
            fmt_bool(c.active),
            c.version.to_string(),
            fmt_dt(c.created_at),
            fmt_dt(c.updated_at),
            fmt_opt_str(&c.vat_number),
        ])
        .map_err(|e| map_csv_err("contacts", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("contacts", e))
}

/// Sérialise les `Product` en CSV (catalogue, archives incluses).
pub fn serialize_products_csv<W: Write>(rows: &[Product], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "name",
        "description",
        "unit_price",
        "vat_rate",
        "default_revenue_account_id",
        "active",
        "version",
        "created_at",
        "updated_at",
        // Story 85-2 : en fin de ligne, aucune colonne d'avant ne bouge.
        "vat_code_id",
        "price_type",
        // Story 70-1a (#1832, F7) : en DERNIÈRE colonne, pour ne décaler aucune
        // colonne existante.
        "product_type",
    ])
    .map_err(|e| map_csv_err("products", e))?;
    for p in rows {
        csv.write_record([
            p.id.to_string(),
            p.company_id.to_string(),
            txt(p.name.clone()),
            fmt_opt_str(&p.description),
            // Story 70-1a (F1) : le MIROIR, dernier prix daté (éventuellement
            // futur) — le prix à une date se lit dans `product_prices.csv`.
            fmt_decimal_scale(p.unit_price_mirror, DEC_19_4),
            fmt_decimal_scale(p.vat_rate, DEC_5_2),
            fmt_opt_i64(p.default_revenue_account_id),
            fmt_bool(p.active),
            p.version.to_string(),
            fmt_dt(p.created_at),
            fmt_dt(p.updated_at),
            fmt_opt_i64(p.vat_code_id),
            p.price_type.as_str().to_string(),
            txt(p.product_type.clone()),
        ])
        .map_err(|e| map_csv_err("products", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("products", e))
}

/// Story 70-1a (#1832) — sérialise l'historique daté des prix des articles
/// (archives comprises), une ligne par entrée.
pub fn serialize_product_prices_csv<W: Write>(
    rows: &[ProductPrice],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record(["id", "product_id", "valid_from", "unit_price", "created_at"])
        .map_err(|e| map_csv_err("product_prices", e))?;
    for e in rows {
        csv.write_record([
            e.id.to_string(),
            e.product_id.to_string(),
            fmt_date(e.valid_from),
            fmt_decimal_scale(e.unit_price, DEC_19_4),
            fmt_dt(e.created_at),
        ])
        .map_err(|e| map_csv_err("product_prices", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("product_prices", e))
}

/// Sérialise les en-têtes `Invoice` en CSV (drafts + validated + paid).
pub fn serialize_invoices_csv<W: Write>(rows: &[Invoice], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "contact_id",
        "invoice_number",
        "status",
        "date",
        "due_date",
        "payment_terms",
        "total_amount",
        "rounding_amount",
        "journal_entry_id",
        "paid_at",
        // #262 : envoi e-mail (Epic 20) — omis jusqu'ici de l'export souveraineté.
        "emailed_at",
        "emailed_to",
        "project_id",
        // #262 : suspension de relance (Story 21-5a) — idem, désormais exportée.
        "dunning_paused_at",
        "dunning_paused_note",
        // Story 25-6-b (#387) : la preuve d'émission appartient aux données de
        // l'utilisateur. `pdf_storage_path` n'est PAS exporté : il se dérive de
        // l'empreinte (`{pdf_sha256}.pdf`) et ne désigne qu'un fichier du
        // serveur — les fichiers eux-mêmes ne sont pas dans ce CSV.
        "pdf_sha256",
        "pdf_frozen_at",
        "pdf_language",
        "version",
        "created_at",
        "updated_at",
        // Story 85-2 : en fin de ligne, aucune colonne d'avant ne bouge.
        "vat_rounding",
        "supply_country",
        "customer_vat_number",
        // Story 85-6b1 : la case d'autoliquidation, en fin de ligne.
        "reverse_charge",
        // Story 115-1 : l'origine du PDF, `kesh` ou `external`, en fin de ligne.
        "pdf_origin",
        // Story 115-3b : la facture émise ailleurs, en fin de ligne.
        "external_request_sha256",
        "external_total",
        "external_vat_total",
        "external_payment_reference",
        // Story 80-5a : le lien au bail, en fin de ligne.
        "lease_id",
        "lease_kind",
        "lease_period_start",
        "lease_period_end",
    ])
    .map_err(|e| map_csv_err("invoices", e))?;
    for i in rows {
        csv.write_record([
            i.id.to_string(),
            i.company_id.to_string(),
            i.contact_id.to_string(),
            fmt_opt_str(&i.invoice_number),
            txt(i.status.clone()),
            fmt_date(i.date),
            fmt_opt_date(i.due_date),
            fmt_opt_str(&i.payment_terms),
            fmt_decimal_scale(i.total_amount, DEC_19_4),
            fmt_decimal_scale(i.rounding_amount, DEC_19_4),
            fmt_opt_i64(i.journal_entry_id),
            fmt_opt_dt(i.paid_at),
            // Dernier envoi e-mail (Epic 20, Story 20-3b1).
            fmt_opt_dt(i.emailed_at),
            fmt_opt_str(&i.emailed_to),
            // Tag analytique document-level (Epic 19, Story 19-4).
            fmt_opt_i64(i.project_id),
            // Suspension de relance débiteur (Story 21-5a).
            fmt_opt_dt(i.dunning_paused_at),
            fmt_opt_str(&i.dunning_paused_note),
            // PDF émis figé (Story 25-6-b).
            fmt_opt_str(&i.pdf_sha256),
            fmt_opt_dt(i.pdf_frozen_at),
            fmt_opt_str(&i.pdf_language),
            i.version.to_string(),
            fmt_dt(i.created_at),
            fmt_dt(i.updated_at),
            // Documents codés (Story 85-2).
            i.vat_rounding.as_str().to_string(),
            fmt_opt_str(&i.supply_country),
            fmt_opt_str(&i.customer_vat_number),
            // Story 85-6b1 : vide pour `NULL`, `true`/`false` sinon.
            fmt_opt_bool(i.reverse_charge),
            // Story 115-1.
            i.pdf_origin.as_str().to_string(),
            // Story 115-3b.
            fmt_opt_str(&i.external_request_sha256),
            fmt_opt_decimal_scale(i.external_total, DEC_19_4),
            fmt_opt_decimal_scale(i.external_vat_total, DEC_19_4),
            fmt_opt_str(&i.external_payment_reference),
            // Story 80-5a : vides hors d'une facture de bail.
            fmt_opt_i64(i.lease_id),
            i.lease_kind
                .map(|k| k.as_str().to_string())
                .unwrap_or_default(),
            fmt_opt_date(i.lease_period_start),
            fmt_opt_date(i.lease_period_end),
        ])
        .map_err(|e| map_csv_err("invoices", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("invoices", e))
}

/// Sérialise les lignes `InvoiceLine` en CSV.
pub fn serialize_invoice_lines_csv<W: Write>(
    rows: &[InvoiceLine],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "invoice_id",
        "position",
        "description",
        "quantity",
        "unit_price",
        "vat_rate",
        "line_total",
        // Story 16-1a : compte de produit de la ligne. Vide = la ligne suit le
        // compte par défaut de la société. Trois causes, et la troisième est de
        // loin la plus fréquente : brouillon ; facture dont l'écriture a été
        // retouchée à la main, que le backfill de 16-1a-bis refuse
        // délibérément de reprendre (D-B2) ; facture `cancelled`, que le même
        // backfill exclut par construction (D-B5) — donc TOUTE facture ayant
        // reçu un avoir.
        "revenue_account_id",
        "created_at",
        // Story 49-1a (D14) : en DERNIÈRE colonne, pour ne décaler aucune
        // colonne existante. `priced`, `comment` ou `heading`.
        "line_type",
        // Story 85-2 : après `line_type`, même règle (fin de ligne).
        "vat_code_id",
        "price_type",
        // Story 80-5a : même règle (fin de ligne).
        "lease_nature",
    ])
    .map_err(|e| map_csv_err("invoice_lines", e))?;
    for il in rows {
        csv.write_record([
            il.id.to_string(),
            il.invoice_id.to_string(),
            il.position.to_string(),
            txt(il.description.clone()),
            fmt_decimal_scale(il.quantity, DEC_19_4),
            fmt_decimal_scale(il.unit_price, DEC_19_4),
            fmt_decimal_scale(il.vat_rate, DEC_5_2),
            fmt_decimal_scale(il.line_total, DEC_19_4),
            fmt_opt_i64(il.revenue_account_id),
            fmt_dt(il.created_at),
            il.line_type.as_str().to_string(),
            fmt_opt_i64(il.vat_code_id),
            il.price_type.as_str().to_string(),
            il.lease_nature
                .map(|n| n.as_str().to_string())
                .unwrap_or_default(),
        ])
        .map_err(|e| map_csv_err("invoice_lines", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("invoice_lines", e))
}

/// Sérialise les `BankAccount` en CSV.
///
/// Story 26-2a (#622, C-26-2-6) — `description` **juste après** `bank_name`
/// (texte libre : passe par `csv_sanitize`), vide si absente.
///
/// Story 28-4a (#642) — `closed_on` **juste après** `archived` : date de
/// clôture `AAAA-MM-JJ`, vide pour un compte ouvert.
///
/// Story 34-11a1 (#972, AC-9) — `iban` vide pour un compte sans IBAN ;
/// `account_kind` (`bank` / `credit_card`) et `card_last4` (vide sinon)
/// **en fin de ligne**, pour qu'un lecteur positionnel de l'export d'avant ne
/// voie aucune colonne bouger.
pub fn serialize_bank_accounts_csv<W: Write>(
    rows: &[BankAccount],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "bank_name",
        "description",
        "iban",
        "qr_iban",
        "is_primary",
        "journal_account_id",
        "archived",
        "closed_on",
        "version",
        "created_at",
        "updated_at",
        "account_kind",
        "card_last4",
        // Story 38-11b — réglages de prestataire, en fin de ligne.
        "provider",
        "provider_account",
        "fee_account_id",
        // Story 40-7b — compte bancaire de versement d'un compte Stripe.
        "payout_bank_account_id",
    ])
    .map_err(|e| map_csv_err("bank_accounts", e))?;
    for b in rows {
        csv.write_record([
            b.id.to_string(),
            b.company_id.to_string(),
            txt(b.bank_name.clone()),
            fmt_opt_str(&b.description),
            fmt_opt_str(&b.iban),
            fmt_opt_str(&b.qr_iban),
            fmt_bool(b.is_primary),
            fmt_opt_i64(b.journal_account_id),
            fmt_bool(b.archived),
            fmt_opt_date(b.closed_on),
            b.version.to_string(),
            fmt_dt(b.created_at),
            fmt_dt(b.updated_at),
            b.account_kind.as_str().to_string(),
            fmt_opt_str(&b.card_last4),
            fmt_opt_str(&b.provider_settings.provider),
            fmt_opt_str(&b.provider_settings.provider_account),
            fmt_opt_i64(b.provider_settings.fee_account_id),
            fmt_opt_i64(b.provider_settings.payout_bank_account_id),
        ])
        .map_err(|e| map_csv_err("bank_accounts", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("bank_accounts", e))
}

/// Sérialise les `BankImport` en CSV (historique d'imports CAMT.053 / CSV).
pub fn serialize_bank_imports_csv<W: Write>(
    rows: &[BankImport],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "bank_account_id",
        "filename",
        "file_hash",
        "source_format",
        "statement_id",
        "period_from",
        "period_to",
        "opening_balance",
        "closing_balance",
        "transaction_count",
        "imported_at",
        "imported_by_user_id",
    ])
    .map_err(|e| map_csv_err("bank_imports", e))?;
    for bi in rows {
        csv.write_record([
            bi.id.to_string(),
            bi.company_id.to_string(),
            bi.bank_account_id.to_string(),
            txt(bi.filename.clone()),
            txt(bi.file_hash.clone()),
            bi.source_format.as_str().to_string(),
            fmt_opt_str(&bi.statement_id),
            fmt_date(bi.period_from),
            fmt_date(bi.period_to),
            fmt_opt_decimal_scale(bi.opening_balance, DEC_18_2),
            fmt_opt_decimal_scale(bi.closing_balance, DEC_18_2),
            bi.transaction_count.to_string(),
            fmt_dt(bi.imported_at),
            bi.imported_by_user_id.to_string(),
        ])
        .map_err(|e| map_csv_err("bank_imports", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("bank_imports", e))
}

/// Sérialise les `BankTransaction` en CSV.
pub fn serialize_bank_transactions_csv<W: Write>(
    rows: &[BankTransaction],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "import_id",
        "bank_account_id",
        "booking_date",
        "value_date",
        "amount",
        "currency",
        "reference",
        "details",
        "end_to_end_id",
        "transaction_id",
        "counterparty_iban",
        "counterparty_name",
        "status",
        "matched_entry_id",
        "auto_match_rejected_at",
        "version",
        "created_at",
        "updated_at",
        // Story 38-11b — import d'un prestataire, en fin de ligne.
        "provider_type",
        "counterparty_email",
    ])
    .map_err(|e| map_csv_err("bank_transactions", e))?;
    for bt in rows {
        csv.write_record([
            bt.id.to_string(),
            bt.company_id.to_string(),
            bt.import_id.to_string(),
            bt.bank_account_id.to_string(),
            fmt_date(bt.booking_date),
            fmt_opt_date(bt.value_date),
            fmt_decimal_scale(bt.amount, DEC_18_2),
            txt(bt.currency.clone()),
            fmt_opt_str(&bt.reference),
            txt(bt.details.clone()),
            fmt_opt_str(&bt.end_to_end_id),
            fmt_opt_str(&bt.transaction_id),
            fmt_opt_str(&bt.counterparty_iban),
            fmt_opt_str(&bt.counterparty_name),
            bt.status.as_str().to_string(),
            fmt_opt_i64(bt.matched_entry_id),
            fmt_opt_dt(bt.auto_match_rejected_at),
            bt.version.to_string(),
            fmt_dt(bt.created_at),
            fmt_dt(bt.updated_at),
            fmt_opt_str(&bt.provider_type),
            fmt_opt_str(&bt.counterparty_email),
        ])
        .map_err(|e| map_csv_err("bank_transactions", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("bank_transactions", e))
}

/// Sérialise les `VatRate` en CSV (actifs + historiques).
pub fn serialize_vat_rates_csv<W: Write>(rows: &[VatRate], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        // Story 11-1 : `category` (discriminant métier) + `version` ajoutés à
        // l'export de souveraineté — sans `category`, un CSV historique serait
        // inexploitable pour reconstituer les calculs TVA par catégorie (11-2).
        "category",
        "label",
        "rate",
        "valid_from",
        "valid_to",
        "active",
        "version",
        "created_at",
        "updated_at",
        // Story 81-1c (AC-15) : en fin de ligne, les colonnes d'avant ne bougent pas.
        "jurisdiction",
    ])
    .map_err(|e| map_csv_err("vat_rates", e))?;
    for v in rows {
        csv.write_record([
            v.id.to_string(),
            v.company_id.to_string(),
            txt(v.category.clone()),
            txt(v.label.clone()),
            fmt_decimal_scale(v.rate, DEC_5_2),
            fmt_date(v.valid_from),
            fmt_opt_date(v.valid_to),
            fmt_bool(v.active),
            v.version.to_string(),
            fmt_dt(v.created_at),
            fmt_dt(v.updated_at),
            txt(v.jurisdiction.clone()),
        ])
        .map_err(|e| map_csv_err("vat_rates", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_rates", e))
}

/// Format d'un **cours de change** (Story 37-2) : toujours 10 décimales, la
/// précision de `exchange_rates.rate` (`DECIMAL(20,10)`, [`DEC_20_10`]). ⚠️ Jamais
/// à deux décimales, qui couperait le cours — un cours de 0.9123456789 exporté
/// 0.91 serait faux dans l'autre logiciel.
fn fmt_rate(d: Decimal) -> String {
    fmt_decimal_scale(d, DEC_20_10)
}

/// Format `Option<Decimal>` d'un cours → 10 décimales ou chaîne vide.
fn fmt_opt_rate(d: Option<Decimal>) -> String {
    d.map(fmt_rate).unwrap_or_default()
}

/// Sérialise les cours de change **retenus par la société** (Story 37-2,
/// `exchange_rates`) : cours à 10 décimales, source (`afc`, `manual`, ou la
/// valeur lue telle quelle), acquittement et auteur (`updated_by` vide = ligne
/// écrite par Kesh).
pub fn serialize_exchange_rates_csv<W: Write>(
    rows: &[kesh_db::repositories::exchange_rates::CompanyRate],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "currency",
        "kind",
        "rate_date",
        "rate",
        "source",
        "version",
        "acknowledged_rate",
        "acknowledged_at",
        "updated_by",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("exchange_rates", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.company_id.to_string(),
            txt(r.currency.clone()),
            r.kind.as_str().to_string(),
            fmt_date(r.rate_date),
            fmt_rate(r.rate),
            txt(r.source.as_str().to_string()),
            r.version.to_string(),
            fmt_opt_rate(r.acknowledged_rate),
            fmt_opt_dt(r.acknowledged_at),
            fmt_opt_i64(r.updated_by),
            fmt_dt(r.created_at),
            fmt_dt(r.updated_at),
        ])
        .map_err(|e| map_csv_err("exchange_rates", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("exchange_rates", e))
}

/// Sérialise les **codes TVA** de la société (Story tva1-1a, #394) : genre,
/// chiffre du formulaire, catégorie de taux, les trois méthodes de validité sous
/// leur nom de colonne, part déductible à deux décimales.
pub fn serialize_vat_codes_csv<W: Write>(
    rows: &[kesh_db::entities::VatCode],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "code",
        "label",
        "kind",
        "form_box",
        "rate_category",
        "valid_effective",
        "valid_net_tax_rate",
        "valid_flat_rate",
        "deductible_pct",
        "active",
        "version",
        "created_at",
        "updated_at",
        // Story 81-1c (AC-15) : en fin de ligne. `form_box` reste le chiffre
        // posé (le chiffre déduit du taux n'est pas une donnée).
        "jurisdiction",
        // Story 85-6b1 : l'attribut d'autoliquidation, en fin de ligne.
        "reverse_charge",
        // Story 86-1a : le code d'activité (TDFN, taux forfaitaire), en fin de
        // ligne, après l'attribut d'autoliquidation.
        "activity_id",
    ])
    .map_err(|e| map_csv_err("vat_codes", e))?;
    for c in rows {
        csv.write_record([
            c.id.to_string(),
            c.company_id.to_string(),
            txt(c.code.clone()),
            txt(c.label.clone()),
            txt(c.kind.clone()),
            c.form_box.map(|b| b.to_string()).unwrap_or_default(),
            fmt_opt_str(&c.rate_category),
            fmt_bool(c.valid_effective),
            fmt_bool(c.valid_net_tax_rate),
            fmt_bool(c.valid_flat_rate),
            fmt_decimal_scale(c.deductible_pct, DEC_5_2),
            fmt_bool(c.active),
            c.version.to_string(),
            fmt_dt(c.created_at),
            fmt_dt(c.updated_at),
            txt(c.jurisdiction.clone()),
            fmt_bool(c.reverse_charge),
            fmt_opt_i64(c.activity_id),
        ])
        .map_err(|e| map_csv_err("vat_codes", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_codes", e))
}

/// Sérialise les **équivalences** des codes TVA (Story tva1-1a) : pour une
/// méthode où le code n'est pas valide, le code à employer à sa place.
pub fn serialize_vat_code_equivalences_csv<W: Write>(
    rows: &[kesh_db::entities::VatCodeEquivalence],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record(["id", "code_id", "method", "equivalent_code_id"])
        .map_err(|e| map_csv_err("vat_code_equivalences", e))?;
    for e in rows {
        csv.write_record([
            e.id.to_string(),
            e.code_id.to_string(),
            txt(e.method.clone()),
            e.equivalent_code_id.to_string(),
        ])
        .map_err(|e| map_csv_err("vat_code_equivalences", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("vat_code_equivalences", e))
}

/// Sérialise les **inscriptions au registre de la TVA** (Story tva1-3) :
/// premier et dernier jour assujetti (`registered_to` inclus, vide = en
/// cours), numéro TVA normalisé.
pub fn serialize_vat_registrations_csv<W: Write>(
    rows: &[kesh_db::entities::VatRegistration],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "registered_from",
        "registered_to",
        "vat_number",
        "version",
        "created_at",
        "updated_at",
        // Story 81-1c (AC-15) : en fin de ligne, juridiction puis régime.
        "jurisdiction",
        "scheme",
    ])
    .map_err(|e| map_csv_err("vat_registrations", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.company_id.to_string(),
            fmt_date(r.registered_from),
            fmt_opt_date(r.registered_to),
            txt(r.vat_number.clone()),
            r.version.to_string(),
            fmt_dt(r.created_at),
            fmt_dt(r.updated_at),
            txt(r.jurisdiction.clone()),
            txt(r.scheme.clone()),
        ])
        .map_err(|e| map_csv_err("vat_registrations", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("vat_registrations", e))
}

/// Sérialise les **réglages TVA par année civile** (Story tva1-3) : méthode,
/// périodicité, mode, autorisation de l'AFC et conventions de saisie.
pub fn serialize_vat_years_csv<W: Write>(
    rows: &[kesh_db::entities::VatYear],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "year",
        "method",
        "periodicity",
        "consideration",
        "received_authorized_on",
        "afc_reference",
        "prices_include_vat",
        "round_payable_to_5ct",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("vat_years", e))?;
    for y in rows {
        csv.write_record([
            y.id.to_string(),
            y.company_id.to_string(),
            y.year.to_string(),
            txt(y.method.clone()),
            txt(y.periodicity.clone()),
            txt(y.consideration.clone()),
            fmt_opt_date(y.received_authorized_on),
            fmt_opt_str(&y.afc_reference),
            fmt_bool(y.prices_include_vat),
            fmt_bool(y.round_payable_to_5ct),
            y.version.to_string(),
            fmt_dt(y.created_at),
            fmt_dt(y.updated_at),
        ])
        .map_err(|e| map_csv_err("vat_years", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_years", e))
}

/// Sérialise les **activités TVA** de la société (Story 86-1a) : le numéro
/// `activityID` d'eCH-0217 et le libellé — un autre logiciel relit l'activité
/// d'un code TVA d'activité.
pub fn serialize_vat_activities_csv<W: Write>(
    rows: &[kesh_db::entities::VatActivity],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "activity_number",
        "label",
        "active",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("vat_activities", e))?;
    for a in rows {
        csv.write_record([
            a.id.to_string(),
            a.company_id.to_string(),
            txt(a.activity_number.clone()),
            txt(a.label.clone()),
            fmt_bool(a.active),
            a.version.to_string(),
            fmt_dt(a.created_at),
            fmt_dt(a.updated_at),
        ])
        .map_err(|e| map_csv_err("vat_activities", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_activities", e))
}

/// Sérialise les **taux nets** des activités (Story 86-1a) : pour une activité et
/// une année civile, la méthode, le taux à deux décimales (`DECIMAL(5,2)`), le
/// taux propre, la date d'octroi et la référence de l'AFC.
pub fn serialize_vat_net_rates_csv<W: Write>(
    rows: &[kesh_db::entities::VatNetRate],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "activity_id",
        "year",
        "method",
        "rate",
        "own_rate",
        "granted_on",
        "afc_reference",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("vat_net_rates", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.company_id.to_string(),
            r.activity_id.to_string(),
            r.year.to_string(),
            txt(r.method.clone()),
            fmt_decimal_scale(r.rate, DEC_5_2),
            fmt_bool(r.own_rate),
            fmt_opt_date(r.granted_on),
            fmt_opt_str(&r.afc_reference),
            r.version.to_string(),
            fmt_dt(r.created_at),
            fmt_dt(r.updated_at),
        ])
        .map_err(|e| map_csv_err("vat_net_rates", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_net_rates", e))
}

/// Sérialise les **décomptes de TVA** (Story 84-1, C-1-15) : une ligne par
/// version d'une période, statut et dépôt compris ; `figures` (l'instantané)
/// est écrit tel quel, en texte JSON. La colonne générée `current_slot` est
/// absente.
pub fn serialize_vat_returns_csv<W: Write>(
    rows: &[kesh_db::entities::vat_return::VatReturnRecord],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "year",
        "period",
        "period_start",
        "period_end",
        "kind",
        "revision",
        "status",
        "method",
        "periodicity",
        "consideration",
        "figures",
        "rounding_5ct",
        "xml_sha256",
        "rf_reference",
        "amount_due",
        "filed_at",
        "filed_by",
        "supersedes_id",
        "settlement_entry_id",
        "payment_entry_id",
        "reopened_at",
        "reopened_by",
        "reopen_reason",
        "version",
        "created_at",
        "created_by",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("vat_returns", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.company_id.to_string(),
            r.year.to_string(),
            r.period.to_string(),
            fmt_date(r.period_start),
            fmt_date(r.period_end),
            txt(r.kind.clone()),
            r.revision.to_string(),
            txt(r.status.clone()),
            txt(r.method.clone()),
            txt(r.periodicity.clone()),
            txt(r.consideration.clone()),
            txt(r.figures_json.clone()),
            fmt_bool(r.rounding_5ct),
            fmt_opt_str(&r.xml_sha256),
            fmt_opt_str(&r.rf_reference),
            fmt_opt_decimal_scale(r.amount_due, DEC_19_4),
            fmt_opt_dt(r.filed_at),
            fmt_opt_i64(r.filed_by),
            fmt_opt_i64(r.supersedes_id),
            fmt_opt_i64(r.settlement_entry_id),
            fmt_opt_i64(r.payment_entry_id),
            fmt_opt_dt(r.reopened_at),
            fmt_opt_i64(r.reopened_by),
            fmt_opt_str(&r.reopen_reason),
            r.version.to_string(),
            fmt_dt(r.created_at),
            r.created_by.to_string(),
            fmt_dt(r.updated_at),
        ])
        .map_err(|e| map_csv_err("vat_returns", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_returns", e))
}

/// Sérialise les **lignes comptées des décomptes de TVA** (Story 84-1) :
/// instantané par valeur, une ligne par (ligne d'écriture, chiffre, taux) ;
/// `form_box` vide pour une ligne comptée sans contribution.
pub fn serialize_vat_return_lines_csv<W: Write>(
    rows: &[kesh_db::entities::vat_return::VatReturnLineRecord],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "vat_return_id",
        "company_id",
        "journal_entry_id",
        "journal_entry_line_id",
        "entry_number",
        "entry_date",
        "account_id",
        "account_number",
        "vat_code_id",
        "vat_code",
        "rate_category",
        "vat_role",
        "line_amount",
        "form_box",
        "rate",
        "amount",
        "base_amount",
    ])
    .map_err(|e| map_csv_err("vat_return_lines", e))?;
    for l in rows {
        csv.write_record([
            l.id.to_string(),
            l.vat_return_id.to_string(),
            l.company_id.to_string(),
            l.journal_entry_id.to_string(),
            l.journal_entry_line_id.to_string(),
            l.entry_number.to_string(),
            fmt_date(l.entry_date),
            l.account_id.to_string(),
            txt(l.account_number.clone()),
            l.vat_code_id.to_string(),
            txt(l.vat_code.clone()),
            fmt_opt_str(&l.rate_category),
            txt(l.vat_role.clone()),
            fmt_decimal_scale(l.line_amount, DEC_19_4),
            l.form_box.map(|b| b.to_string()).unwrap_or_default(),
            fmt_opt_decimal_scale(l.rate, DEC_5_2),
            fmt_decimal_scale(l.amount, DEC_19_4),
            fmt_decimal_scale(l.base_amount, DEC_19_4),
        ])
        .map_err(|e| map_csv_err("vat_return_lines", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("vat_return_lines", e))
}

/// Sérialise la **liste des pièces des décomptes de TVA** (Story 84-1) ; les
/// fichiers eux-mêmes restent dans la seule sauvegarde.
pub fn serialize_vat_return_documents_csv<W: Write>(
    rows: &[kesh_db::entities::vat_return::VatReturnDocumentRecord],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "vat_return_id",
        "company_id",
        "kind",
        "storage_path",
        "original_filename",
        "mime_type",
        "size_bytes",
        "sha256",
        "uploaded_at",
        "uploaded_by",
    ])
    .map_err(|e| map_csv_err("vat_return_documents", e))?;
    for d in rows {
        csv.write_record([
            d.id.to_string(),
            d.vat_return_id.to_string(),
            d.company_id.to_string(),
            txt(d.kind.clone()),
            txt(d.storage_path.clone()),
            txt(d.original_filename.clone()),
            txt(d.mime_type.clone()),
            d.size_bytes.to_string(),
            txt(d.sha256.clone()),
            fmt_dt(d.uploaded_at),
            d.uploaded_by.to_string(),
        ])
        .map_err(|e| map_csv_err("vat_return_documents", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("vat_return_documents", e))
}

/// Sérialise l'**historique des comptabilisations annulées** des décomptes de
/// TVA (Story tva4b-1, C-0-11, C-1-15) : l'écriture de décompte contre-passée,
/// sa contre-passation, l'instant et l'auteur.
pub fn serialize_vat_return_settlement_cancellations_csv<W: Write>(
    rows: &[kesh_db::entities::vat_return::VatReturnSettlementCancellationRecord],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "vat_return_id",
        "journal_entry_id",
        "reversal_entry_id",
        "cancelled_at",
        "cancelled_by",
    ])
    .map_err(|e| map_csv_err("vat_return_settlement_cancellations", e))?;
    for c in rows {
        csv.write_record([
            c.id.to_string(),
            c.company_id.to_string(),
            c.vat_return_id.to_string(),
            c.journal_entry_id.to_string(),
            c.reversal_entry_id.to_string(),
            fmt_dt(c.cancelled_at),
            c.cancelled_by.to_string(),
        ])
        .map_err(|e| map_csv_err("vat_return_settlement_cancellations", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("vat_return_settlement_cancellations", e))
}

/// Sérialise les acomptes de TVA (Story 87-5a) — montants à quatre décimales,
/// comme les décomptes.
pub fn serialize_vat_instalments_csv<W: Write>(
    rows: &[kesh_db::entities::vat_instalment::VatInstalmentRecord],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "year",
        "sequence",
        "due_date",
        "amount",
        "rf_reference",
        "payment_entry_id",
        "note",
        "version",
        "created_at",
        "created_by",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("vat_instalments", e))?;
    for a in rows {
        csv.write_record([
            a.id.to_string(),
            a.company_id.to_string(),
            a.year.to_string(),
            a.sequence.to_string(),
            fmt_date(a.due_date),
            fmt_decimal_scale(a.amount, DEC_19_4),
            fmt_opt_str(&a.rf_reference),
            fmt_opt_i64(a.payment_entry_id),
            fmt_opt_str(&a.note),
            a.version.to_string(),
            fmt_dt(a.created_at),
            a.created_by.to_string(),
            fmt_dt(a.updated_at),
        ])
        .map_err(|e| map_csv_err("vat_instalments", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("vat_instalments", e))
}

/// Sérialise la **liste des pièces jointes aux écritures** (Story 41-3, #235),
/// à rattacher comprises : `journal_entry_id` vide, et les colonnes `former_…`
/// remplies. Les fichiers eux-mêmes restent dans la seule sauvegarde.
pub fn serialize_journal_entry_documents_csv<W: Write>(
    rows: &[kesh_db::entities::journal_entry_document::JournalEntryDocument],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "journal_entry_id",
        "storage_path",
        "original_filename",
        "size_bytes",
        "sha256",
        "uploaded_at",
        "uploaded_by",
        "former_entry_number",
        "former_entry_date",
        "former_entry_description",
    ])
    .map_err(|e| map_csv_err("journal_entry_documents", e))?;
    for d in rows {
        csv.write_record([
            d.id.to_string(),
            d.company_id.to_string(),
            d.journal_entry_id
                .map(|i| i.to_string())
                .unwrap_or_default(),
            txt(d.storage_path.clone()),
            txt(d.original_filename.clone()),
            d.size_bytes.to_string(),
            txt(d.sha256.clone()),
            fmt_dt(d.uploaded_at),
            d.uploaded_by.to_string(),
            d.former_entry_number
                .map(|n| n.to_string())
                .unwrap_or_default(),
            fmt_opt_date(d.former_entry_date),
            fmt_opt_str(&d.former_entry_description),
        ])
        .map_err(|e| map_csv_err("journal_entry_documents", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("journal_entry_documents", e))
}

/// Sérialise les fiches de bail (Story 80-1a, `leases`), archivées comprises :
/// garantie à deux décimales (`DECIMAL(19,2)`), taux de référence à
/// deux (`DECIMAL(4,2)`) ; chaque cellule de **texte
/// libre** passe par [`txt`] (une cellule `=1+1` ne sort pas en formule).
pub fn serialize_leases_csv<W: Write>(
    rows: &[kesh_db::entities::lease::Lease],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "contact_id",
        "unit_id",
        "start_date",
        "fixed_term",
        "end_date",
        "due_terms",
        "notice_months",
        "termination_terms",
        "reference_rate",
        "cpi_at_signature",
        "last_adjustment_date",
        "deposit_held",
        "deposit_amount",
        "deposit_bank",
        "deposit_date",
        "remark",
        "billing_months",
        "billing_anchor_month",
        "standing_order",
        "rent_account_id",
        "vat_code_id",
        "family_home",
        "joint_liability",
        "active",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("leases", e))?;
    for l in rows {
        csv.write_record([
            l.id.to_string(),
            l.company_id.to_string(),
            l.contact_id.to_string(),
            l.unit_id.to_string(),
            fmt_date(l.start_date),
            fmt_bool(l.fixed_term),
            fmt_opt_date(l.end_date),
            fmt_opt_str(&l.due_terms),
            l.notice_months.map(|n| n.to_string()).unwrap_or_default(),
            fmt_opt_str(&l.termination_terms),
            fmt_opt_decimal_scale(l.reference_rate, DEC_4_2),
            fmt_opt_str(&l.cpi_at_signature),
            fmt_opt_date(l.last_adjustment_date),
            fmt_bool(l.deposit_held),
            fmt_opt_decimal_scale(l.deposit_amount, DEC_19_2),
            fmt_opt_str(&l.deposit_bank),
            fmt_opt_date(l.deposit_date),
            fmt_opt_str(&l.remark),
            l.billing_months.to_string(),
            l.billing_anchor_month.to_string(),
            fmt_bool(l.standing_order),
            l.rent_account_id.to_string(),
            fmt_opt_i64(l.vat_code_id),
            fmt_bool(l.family_home),
            // Vide : la solidarité n'est pas renseignée.
            l.joint_liability.map(fmt_bool).unwrap_or_default(),
            fmt_bool(l.active),
            l.version.to_string(),
            fmt_dt(l.created_at),
            fmt_dt(l.updated_at),
        ])
        .map_err(|e| map_csv_err("leases", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("leases", e))
}

/// Sérialise l'historique daté des montants (Story 80-4b, `lease_amounts`) :
/// aucune cellule de texte libre ; loyer et charges à deux décimales
/// (`DECIMAL(19,2)`).
pub fn serialize_lease_amounts_csv<W: Write>(
    rows: &[kesh_db::entities::lease::LeaseAmount],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "lease_id",
        "valid_from",
        "rent_amount",
        "charges_regime",
        "charges_amount",
        "created_at",
    ])
    .map_err(|e| map_csv_err("lease_amounts", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.lease_id.to_string(),
            fmt_date(r.valid_from),
            fmt_decimal_scale(r.rent_amount, DEC_19_2),
            r.charges_regime.clone(),
            fmt_opt_decimal_scale(r.charges_amount, DEC_19_2),
            fmt_dt(r.created_at),
        ])
        .map_err(|e| map_csv_err("lease_amounts", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("lease_amounts", e))
}

/// Sérialise les personnes du bail (Story 116-3, `lease_parties`) : le contact, dont
/// le nom est dans `contacts.csv`, et son rôle (`tenant` : un cotitulaire).
pub fn serialize_lease_parties_csv<W: Write>(
    rows: &[kesh_db::entities::lease::LeaseParty],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record(["id", "lease_id", "contact_id", "role"])
        .map_err(|e| map_csv_err("lease_parties", e))?;
    for p in rows {
        csv.write_record([
            p.id.to_string(),
            p.lease_id.to_string(),
            p.contact_id.to_string(),
            p.role.as_str().to_string(),
        ])
        .map_err(|e| map_csv_err("lease_parties", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("lease_parties", e))
}

/// Sérialise les immeubles (Story 80-4a, `buildings`), archivés compris ; nom et
/// adresse, textes libres, ne sortent pas en formule ([`txt`]).
pub fn serialize_buildings_csv<W: Write>(
    rows: &[kesh_db::entities::building::Building],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "name",
        "address",
        "active",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("buildings", e))?;
    for b in rows {
        csv.write_record([
            b.id.to_string(),
            b.company_id.to_string(),
            txt(b.name.clone()),
            fmt_opt_str(&b.address),
            fmt_bool(b.active),
            b.version.to_string(),
            fmt_dt(b.created_at),
            fmt_dt(b.updated_at),
        ])
        .map_err(|e| map_csv_err("buildings", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("buildings", e))
}

/// Sérialise les objets des immeubles (Story 80-4a, `building_units`), archivés
/// compris ; libellé et description, textes libres, ne sortent pas en formule.
pub fn serialize_building_units_csv<W: Write>(
    rows: &[kesh_db::entities::building::BuildingUnit],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "building_id",
        "label",
        "unit_usage",
        "description",
        "floor_area",
        "volume",
        "active",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("building_units", e))?;
    for u in rows {
        csv.write_record([
            u.id.to_string(),
            u.building_id.to_string(),
            txt(u.label.clone()),
            u.unit_usage.clone(),
            fmt_opt_str(&u.description),
            fmt_opt_decimal_scale(u.floor_area, DEC_MESURE),
            fmt_opt_decimal_scale(u.volume, DEC_MESURE),
            fmt_bool(u.active),
            u.version.to_string(),
            fmt_dt(u.created_at),
            fmt_dt(u.updated_at),
        ])
        .map_err(|e| map_csv_err("building_units", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("building_units", e))
}

/// Sérialise les `DunningLevel` (Story 21-3, #231) — niveaux de rappel configurés.
pub fn serialize_dunning_levels_csv<W: Write>(
    rows: &[DunningLevel],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "level_number",
        "delay_days",
        "fee_amount",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("dunning_levels", e))?;
    for l in rows {
        csv.write_record([
            l.id.to_string(),
            l.company_id.to_string(),
            l.level_number.to_string(),
            l.delay_days.to_string(),
            fmt_decimal_scale(l.fee_amount, DEC_7_2),
            l.version.to_string(),
            fmt_dt(l.created_at),
            fmt_dt(l.updated_at),
        ])
        .map_err(|e| map_csv_err("dunning_levels", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("dunning_levels", e))
}

/// Sérialise un `CompanyDunningSettings` (1 row, lazy-create côté handler).
pub fn serialize_company_dunning_settings_csv<W: Write>(
    rows: &[CompanyDunningSettings],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "company_id",
        "grace_period_days",
        // Story 67-1a (D2) — le compte de produit des frais de rappel encaissés.
        "fee_income_account_id",
        "seeded_at",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("company_dunning_settings", e))?;
    for s in rows {
        csv.write_record([
            s.company_id.to_string(),
            s.grace_period_days.to_string(),
            fmt_opt_i64(s.fee_income_account_id),
            fmt_opt_dt(s.seeded_at),
            s.version.to_string(),
            fmt_dt(s.created_at),
            fmt_dt(s.updated_at),
        ])
        .map_err(|e| map_csv_err("company_dunning_settings", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("company_dunning_settings", e))
}

/// Sérialise l'historique `invoice_reminders` (Story 21-5a) — append-only, snapshots.
pub fn serialize_invoice_reminders_csv<W: Write>(
    rows: &[InvoiceReminder],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "invoice_id",
        "level_number",
        "fee_amount",
        "sent_at",
        "channel",
        "sent_to",
        "subject",
        "body",
        "note",
        "actor_user_id",
        "cancelled_at",
        "created_at",
    ])
    .map_err(|e| map_csv_err("invoice_reminders", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.company_id.to_string(),
            r.invoice_id.to_string(),
            r.level_number.to_string(),
            fmt_decimal_scale(r.fee_amount, DEC_7_2),
            fmt_dt(r.sent_at),
            txt(r.channel.clone()),
            fmt_opt_str(&r.sent_to),
            txt(r.subject.clone()),
            txt(r.body.clone()),
            fmt_opt_str(&r.note),
            r.actor_user_id.map(|v| v.to_string()).unwrap_or_default(),
            fmt_opt_dt(r.cancelled_at),
            fmt_dt(r.created_at),
        ])
        .map_err(|e| map_csv_err("invoice_reminders", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("invoice_reminders", e))
}

/// Sérialise un `CompanyInvoiceSettings` (1 row, lazy-create acceptée côté
/// handler — cf. §scope-tables row 14).
pub fn serialize_company_invoice_settings_csv<W: Write>(
    rows: &[CompanyInvoiceSettings],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "company_id",
        "invoice_number_format",
        "default_receivable_account_id",
        "default_revenue_account_id",
        "default_vat_payable_account_id",
        "default_vat_recoverable_account_id",
        "default_vat_decompte_account_id",
        "default_sales_journal",
        "journal_entry_description_template",
        "credit_note_number_format",
        "supplier_internal_number_format",
        "default_payable_account_id",
        "default_rounding_account_id",
        "round_to_5_centimes",
        "minimum_invoice_amount",
        "default_discount_account_id",
        "default_bank_fees_account_id",
        "default_bad_debt_account_id",
        // Story 43-1a (#823, C-43-24) — le plafond du règlement groupé.
        "group_settlement_max_difference",
        "version",
        "created_at",
        "updated_at",
        // Story 101-9a (#2050) — le seuil du compte d'arrondi, après `updated_at` : un
        // lecteur par position ne se décale pas (place publiée par la v0.27.0).
        "difference_rounding_threshold",
        // Story 85-2 : en fin de ligne, après le seuil publié par la v0.27.0 (reprise de
        // `main` dans l'Epic 85), aucune colonne d'avant ne bouge.
        "default_product_price_type",
        "price_display",
    ])
    .map_err(|e| map_csv_err("company_invoice_settings", e))?;
    for cis in rows {
        csv.write_record([
            cis.company_id.to_string(),
            txt(cis.invoice_number_format.clone()),
            fmt_opt_i64(cis.default_receivable_account_id),
            fmt_opt_i64(cis.default_revenue_account_id),
            fmt_opt_i64(cis.default_vat_payable_account_id),
            fmt_opt_i64(cis.default_vat_recoverable_account_id),
            fmt_opt_i64(cis.default_vat_decompte_account_id),
            cis.default_sales_journal.as_str().to_string(),
            txt(cis.journal_entry_description_template.clone()),
            txt(cis.credit_note_number_format.clone()),
            txt(cis.supplier_internal_number_format.clone()),
            fmt_opt_i64(cis.default_payable_account_id),
            fmt_opt_i64(cis.default_rounding_account_id),
            fmt_bool(cis.round_to_5_centimes),
            fmt_opt_decimal_scale(cis.minimum_invoice_amount, DEC_19_4),
            fmt_opt_i64(cis.default_discount_account_id),
            fmt_opt_i64(cis.default_bank_fees_account_id),
            fmt_opt_i64(cis.default_bad_debt_account_id),
            fmt_decimal_scale(cis.group_settlement_max_difference, DEC_19_4),
            cis.version.to_string(),
            fmt_dt(cis.created_at),
            fmt_dt(cis.updated_at),
            fmt_decimal_scale(cis.difference_rounding_threshold, DEC_19_4),
            cis.default_product_price_type.as_str().to_string(),
            cis.price_display.as_str().to_string(),
        ])
        .map_err(|e| map_csv_err("company_invoice_settings", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("company_invoice_settings", e))
}

/// Sérialise les `ReconciliationRule` en CSV (actives + soft-deleted).
pub fn serialize_reconciliation_rules_csv<W: Write>(
    rows: &[ReconciliationRule],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "label",
        "match_type",
        "match_value",
        "counterparty_account_id",
        "priority",
        "active",
        "default_project_id",
        "applied_count",
        "last_applied_at",
        "version",
        "created_at",
        "updated_at",
        // Story 38-11b — filtres facultatifs, en fin de ligne.
        "provider_type",
        "counterparty_email",
        "direction",
    ])
    .map_err(|e| map_csv_err("reconciliation_rules", e))?;
    for r in rows {
        csv.write_record([
            r.id.to_string(),
            r.company_id.to_string(),
            txt(r.label.clone()),
            r.match_type.as_str().to_string(),
            txt(r.match_value.clone()),
            r.counterparty_account_id.to_string(),
            r.priority.to_string(),
            fmt_bool(r.active),
            fmt_opt_i64(r.default_project_id),
            r.applied_count.to_string(),
            fmt_opt_dt(r.last_applied_at),
            r.version.to_string(),
            fmt_dt(r.created_at),
            fmt_dt(r.updated_at),
            fmt_opt_str(&r.provider_type),
            fmt_opt_str(&r.counterparty_email),
            fmt_opt_str(&r.direction),
        ])
        .map_err(|e| map_csv_err("reconciliation_rules", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("reconciliation_rules", e))
}

/// Sérialise les `BankProfile` en CSV (profils CSV configurés).
pub fn serialize_bank_profiles_csv<W: Write>(
    rows: &[BankProfile],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "bank_name",
        "filename_pattern",
        "column_mapping_json",
        "date_format",
        "decimal_separator",
        "field_separator",
        "encoding",
        "header_row_count",
        // Story 26-1 (#620) : juste après `header_row_count`, ordre du schéma.
        "debit_sign",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("bank_profiles", e))?;
    for bp in rows {
        csv.write_record([
            bp.id.to_string(),
            bp.company_id.to_string(),
            txt(bp.bank_name.clone()),
            fmt_opt_str(&bp.filename_pattern),
            txt(bp.column_mapping_json.clone()),
            txt(bp.date_format.clone()),
            txt(bp.decimal_separator.clone()),
            txt(bp.field_separator.clone()),
            fmt_opt_str(&bp.encoding),
            bp.header_row_count.to_string(),
            txt(bp.debit_sign.clone()),
            fmt_dt(bp.created_at),
            fmt_dt(bp.updated_at),
        ])
        .map_err(|e| map_csv_err("bank_profiles", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("bank_profiles", e))
}

// ===========================================================================
// Tests unit (Story 9-2b T2.6 + AC #30 / T10.1)
// ===========================================================================

// ---------------------------------------------------------------------------
// Story 25-5-a (#386) — les onze tables comptables qui manquaient
// ---------------------------------------------------------------------------
//
// ⛔ **Onze tables, et le trou était DEUX FOIS plus large que l'issue.** Elle en
// annonçait dix ; il y en avait vingt et une, dont `invoice_settlements`, née à
// l'Epic 24 — c'est-à-dire APRÈS l'écriture de l'issue. *L'export se périmait à
// chaque epic, en silence.* Les dix restantes sont exclues avec motif écrit,
// et la garde `export_couvre_toutes_les_tables` refuse désormais qu'une table
// soit ni exportée ni exclue.

pub fn serialize_credit_notes_csv<W: Write>(
    rows: &[CreditNote],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "contact_id",
        "invoice_id",
        "credit_note_number",
        "status",
        "date",
        "total_amount",
        "rounding_amount",
        "journal_entry_id",
        "version",
        "created_at",
        "updated_at",
        // Story 85-2 : en fin de ligne, aucune colonne d'avant ne bouge.
        "vat_rounding",
    ])
    .map_err(|e| map_csv_err("credit_notes", e))?;
    for cn in rows {
        csv.write_record([
            cn.id.to_string(),
            cn.company_id.to_string(),
            cn.contact_id.to_string(),
            cn.invoice_id.to_string(),
            fmt_opt_str(&cn.credit_note_number),
            txt(cn.status.clone()),
            fmt_date(cn.date),
            fmt_decimal_scale(cn.total_amount, DEC_19_4),
            fmt_decimal_scale(cn.rounding_amount, DEC_19_4),
            fmt_opt_i64(cn.journal_entry_id),
            cn.version.to_string(),
            fmt_dt(cn.created_at),
            fmt_dt(cn.updated_at),
            cn.vat_rounding.as_str().to_string(),
        ])
        .map_err(|e| map_csv_err("credit_notes", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("credit_notes", e))
}

pub fn serialize_credit_note_lines_csv<W: Write>(
    rows: &[CreditNoteLine],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "credit_note_id",
        "position",
        "description",
        "quantity",
        "unit_price",
        "vat_rate",
        "line_total",
        "revenue_account_id",
        "created_at",
        // Story 49-1a (D14) : en DERNIÈRE colonne, pour ne décaler aucune
        // colonne existante.
        "line_type",
        // Story 85-2 : après `line_type`, même règle (fin de ligne).
        "vat_code_id",
        "price_type",
    ])
    .map_err(|e| map_csv_err("credit_note_lines", e))?;
    for l in rows {
        csv.write_record([
            l.id.to_string(),
            l.credit_note_id.to_string(),
            l.position.to_string(),
            txt(l.description.clone()),
            fmt_decimal_scale(l.quantity, DEC_19_4),
            fmt_decimal_scale(l.unit_price, DEC_19_4),
            fmt_decimal_scale(l.vat_rate, DEC_5_2),
            fmt_decimal_scale(l.line_total, DEC_19_4),
            fmt_opt_i64(l.revenue_account_id),
            fmt_dt(l.created_at),
            l.line_type.as_str().to_string(),
            fmt_opt_i64(l.vat_code_id),
            l.price_type.as_str().to_string(),
        ])
        .map_err(|e| map_csv_err("credit_note_lines", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("credit_note_lines", e))
}

pub fn serialize_supplier_invoices_csv<W: Write>(
    rows: &[SupplierInvoice],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "contact_id",
        "supplier_invoice_number",
        "internal_number",
        "status",
        "invoice_date",
        "due_date",
        "total_amount",
        "creditor_iban",
        "creditor_qr_iban",
        "payment_reference",
        "expected_payment_amount",
        "project_id",
        "purchase_journal_entry_id",
        "settlement_type",
        "settlement_bank_account_id",
        "settlement_account_id",
        "settlement_journal_entry_id",
        // Story 43-1a (#823) — la ligne d'un règlement groupé.
        "settlement_journal_entry_line_id",
        "paid_at",
        "version",
        "created_at",
        "updated_at",
        // Story 85-2 : en fin de ligne, aucune colonne d'avant ne bouge.
        "prices_include_vat",
    ])
    .map_err(|e| map_csv_err("supplier_invoices", e))?;
    for si in rows {
        csv.write_record([
            si.id.to_string(),
            si.company_id.to_string(),
            si.contact_id.to_string(),
            fmt_opt_str(&si.supplier_invoice_number),
            fmt_opt_str(&si.internal_number),
            txt(si.status.clone()),
            fmt_date(si.invoice_date),
            fmt_opt_date(si.due_date),
            fmt_decimal_scale(si.total_amount, DEC_19_4),
            fmt_opt_str(&si.creditor_iban),
            fmt_opt_str(&si.creditor_qr_iban),
            fmt_opt_str(&si.payment_reference),
            fmt_opt_decimal_scale(si.expected_payment_amount, DEC_19_4),
            fmt_opt_i64(si.project_id),
            // Story v017-4a (#849, AC-4) : cellule vide pour un brouillon.
            fmt_opt_i64(si.purchase_journal_entry_id),
            fmt_opt_str(&si.settlement_type),
            fmt_opt_i64(si.settlement_bank_account_id),
            fmt_opt_i64(si.settlement_account_id),
            fmt_opt_i64(si.settlement_journal_entry_id),
            fmt_opt_i64(si.settlement_journal_entry_line_id),
            fmt_opt_dt(si.paid_at),
            si.version.to_string(),
            fmt_dt(si.created_at),
            fmt_dt(si.updated_at),
            fmt_bool(si.prices_include_vat),
        ])
        .map_err(|e| map_csv_err("supplier_invoices", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("supplier_invoices", e))
}

pub fn serialize_supplier_invoice_lines_csv<W: Write>(
    rows: &[SupplierInvoiceLine],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "supplier_invoice_id",
        "position",
        "description",
        "quantity",
        "unit_price",
        "vat_rate",
        "line_total",
        "expense_account_id",
        "created_at",
        // Story 85-2 : en fin de ligne, aucune colonne d'avant ne bouge.
        "vat_code_id",
        "vat_amount",
        "declared_base_amount",
    ])
    .map_err(|e| map_csv_err("supplier_invoice_lines", e))?;
    for l in rows {
        csv.write_record([
            l.id.to_string(),
            l.supplier_invoice_id.to_string(),
            l.position.to_string(),
            txt(l.description.clone()),
            fmt_decimal_scale(l.quantity, DEC_19_4),
            fmt_decimal_scale(l.unit_price, DEC_19_4),
            fmt_decimal_scale(l.vat_rate, DEC_5_2),
            fmt_decimal_scale(l.line_total, DEC_19_4),
            l.expense_account_id.to_string(),
            fmt_dt(l.created_at),
            fmt_opt_i64(l.vat_code_id),
            fmt_opt_decimal_scale(l.vat_amount, DEC_19_4),
            fmt_opt_decimal_scale(l.declared_base_amount, DEC_19_4),
        ])
        .map_err(|e| map_csv_err("supplier_invoice_lines", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("supplier_invoice_lines", e))
}

pub fn serialize_payment_batches_csv<W: Write>(
    rows: &[PaymentBatch],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "bank_account_id",
        "status",
        "requested_execution_date",
        "total_amount",
        "msg_id",
        "payment_info_id",
        "confirmed_at",
        "version",
        "created_at",
        "updated_at",
        // Story 89-1 (#1873) — en fin d'en-tête. Ni `pain001_download_tracked`
        // (état technique que la restauration réécrit), ni `pain001_xml` (le
        // fichier, déjà téléchargé, multiligne).
        "pain001_first_downloaded_at",
        "cancel_declaration",
    ])
    .map_err(|e| map_csv_err("payment_batches", e))?;
    for b in rows {
        csv.write_record([
            b.id.to_string(),
            b.company_id.to_string(),
            b.bank_account_id.to_string(),
            txt(b.status.clone()),
            fmt_date(b.requested_execution_date),
            fmt_decimal_scale(b.total_amount, DEC_19_4),
            txt(b.msg_id.clone()),
            txt(b.payment_info_id.clone()),
            fmt_opt_dt(b.confirmed_at),
            b.version.to_string(),
            fmt_dt(b.created_at),
            fmt_dt(b.updated_at),
            fmt_opt_dt(b.pain001_first_downloaded_at),
            fmt_opt_str(&b.cancel_declaration),
        ])
        .map_err(|e| map_csv_err("payment_batches", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("payment_batches", e))
}

pub fn serialize_payment_batch_items_csv<W: Write>(
    rows: &[PaymentBatchItem],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "payment_batch_id",
        "supplier_invoice_id",
        "position",
        "end_to_end_id",
        "amount",
        "created_at",
        // Story 89-1 (#1873) — la libération de la ligne, en fin d'en-tête.
        "released_at",
    ])
    .map_err(|e| map_csv_err("payment_batch_items", e))?;
    for it in rows {
        csv.write_record([
            it.id.to_string(),
            it.payment_batch_id.to_string(),
            it.supplier_invoice_id.to_string(),
            it.position.to_string(),
            txt(it.end_to_end_id.clone()),
            fmt_decimal_scale(it.amount, DEC_19_4),
            fmt_dt(it.created_at),
            fmt_opt_dt(it.released_at),
        ])
        .map_err(|e| map_csv_err("payment_batch_items", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("payment_batch_items", e))
}

pub fn serialize_invoice_settlements_csv<W: Write>(
    rows: &[InvoiceSettlement],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "invoice_id",
        "journal_entry_id",
        "amount",
        // Story 67-1a (M5) — la part de frais de rappel encaissée.
        "fee_amount",
        "settled_on",
        "settlement_type",
        "settlement_bank_account_id",
        "settlement_account_id",
        "write_off_nature",
        "write_off_vat",
        // Story 43-1a (#823) — la ligne de créance d'un règlement groupé.
        "journal_entry_line_id",
        "created_at",
    ])
    .map_err(|e| map_csv_err("invoice_settlements", e))?;
    for st in rows {
        csv.write_record([
            st.id.to_string(),
            st.company_id.to_string(),
            st.invoice_id.to_string(),
            st.journal_entry_id.to_string(),
            fmt_decimal_scale(st.amount, DEC_19_4),
            fmt_decimal_scale(st.fee_amount, DEC_19_2),
            fmt_date(st.settled_on),
            txt(st.settlement_type.clone()),
            fmt_opt_i64(st.settlement_bank_account_id),
            fmt_opt_i64(st.settlement_account_id),
            fmt_opt_str(&st.write_off_nature),
            // Story 25-4-d2a : la ventilation figée, en JSON (patron `details_json`).
            txt(st
                .write_off_vat
                .as_ref()
                .map(|v| v.to_string())
                .unwrap_or_default()),
            fmt_opt_i64(st.journal_entry_line_id),
            fmt_dt(st.created_at),
        ])
        .map_err(|e| map_csv_err("invoice_settlements", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("invoice_settlements", e))
}

/// ⚠️ **La table de correspondance des projets, sans laquelle
/// `journal_entry_lines.csv` porte des identifiants ORPHELINS** — l'export
/// exportait déjà le `project_id` des lignes, mais rien ne disait à quel projet
/// il correspondait (issue #386).
pub fn serialize_projects_csv<W: Write>(rows: &[Project], writer: W) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "parent_id",
        "code",
        "name",
        "description",
        "archived",
        "start_date",
        "end_date",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("projects", e))?;
    for p in rows {
        csv.write_record([
            p.id.to_string(),
            p.company_id.to_string(),
            fmt_opt_i64(p.parent_id),
            txt(p.code.clone()),
            txt(p.name.clone()),
            fmt_opt_str(&p.description),
            fmt_bool(p.archived),
            fmt_opt_date(p.start_date),
            fmt_opt_date(p.end_date),
            p.version.to_string(),
            fmt_dt(p.created_at),
            fmt_dt(p.updated_at),
        ])
        .map_err(|e| map_csv_err("projects", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("projects", e))
}

pub fn serialize_contact_persons_csv<W: Write>(
    rows: &[ContactPerson],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "contact_id",
        "first_name",
        "last_name",
        "role",
        "email",
        "phone",
        "active",
        "version",
        "created_at",
        "updated_at",
    ])
    .map_err(|e| map_csv_err("contact_persons", e))?;
    for cp in rows {
        csv.write_record([
            cp.id.to_string(),
            cp.company_id.to_string(),
            cp.contact_id.to_string(),
            txt(cp.first_name.clone()),
            txt(cp.last_name.clone()),
            fmt_opt_str(&cp.role),
            fmt_opt_str(&cp.email),
            fmt_opt_str(&cp.phone),
            fmt_bool(cp.active),
            cp.version.to_string(),
            fmt_dt(cp.created_at),
            fmt_dt(cp.updated_at),
        ])
        .map_err(|e| map_csv_err("contact_persons", e))?;
    }
    csv.flush().map_err(|e| map_flush_err("contact_persons", e))
}

/// La **piste de contrôle** (issue #386, V.6).
///
/// ⛔ **Non bornée** — cf. `audit_log::list_all_by_company` et son doc-comment :
/// la fonction paginée et `list_for_export` rejettent ou tronquent, ce qui est
/// juste pour un écran et faux pour la souveraineté.
///
/// ⚠️ `details_json` est un instantané JSON **écrit par l'application**, mais il
/// contient des valeurs saisies par l'utilisateur (libellés, motifs, noms) :
/// il passe par `txt` comme toute autre cellule de texte.
pub fn serialize_audit_log_csv<W: Write>(
    rows: &[AuditLogEntry],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "user_id",
        "actor_label",
        "actor_type",
        "actor_api_key_id",
        "action",
        "entity_type",
        "entity_id",
        "details_json",
        "company_id",
        "created_at",
    ])
    .map_err(|e| map_csv_err("audit_log", e))?;
    for e in rows {
        csv.write_record([
            e.id.to_string(),
            e.user_id.to_string(),
            txt(e.actor_label.clone()),
            e.actor_type.as_str().to_string(),
            fmt_opt_i64(e.actor_api_key_id),
            txt(e.action.clone()),
            txt(e.entity_type.clone()),
            e.entity_id.to_string(),
            txt(e
                .details_json
                .as_ref()
                .map(|v| v.to_string())
                .unwrap_or_default()),
            fmt_opt_i64(e.company_id),
            fmt_dt(e.created_at),
        ])
        .map_err(|err| map_csv_err("audit_log", err))?;
    }
    csv.flush().map_err(|e| map_flush_err("audit_log", e))
}

/// Les pièces fournisseurs **importées**, tous statuts (issue #386).
///
/// ⚠️ `storage_path` désigne un **fichier qui n'est PAS dans cet export** : les
/// justificatifs ne sont ni dans l'export de souveraineté, ni dans la
/// sauvegarde. C'est un manque connu, qui relève d'une story séparée sur la
/// sauvegarde. *Exporter le chemin sans le fichier vaut mieux que de taire les
/// deux : il dit au moins qu'une pièce existait.*
pub fn serialize_imported_supplier_invoices_csv<W: Write>(
    rows: &[ImportedSupplierInvoice],
    writer: W,
) -> Result<(), AppError> {
    let mut w = writer;
    write_csv_bom(&mut w)?;
    let mut csv = make_csv_writer(w);
    csv.write_record([
        "id",
        "company_id",
        "status",
        "supplier_invoice_id",
        "file_hash",
        "storage_path",
        "original_filename",
        "mime_type",
        "byte_size",
        "creditor_iban",
        "is_qr_iban",
        "creditor_address_type",
        "creditor_name",
        "creditor_line1",
        "creditor_line2",
        "creditor_postal_code",
        "creditor_town",
        "creditor_country",
        "reference_type",
        "reference_value",
        "amount",
        "currency",
        "unstructured_message",
        "billing_information",
        "version",
        "created_at",
        "updated_at",
        // Story v017-4a (#849, AC-7) — l'origine du lien, en dernière colonne
        // comme dans la table ; vide pour un lien antérieur à la 0.17.0.
        "link_origin",
    ])
    .map_err(|e| map_csv_err("imported_supplier_invoices", e))?;
    for i in rows {
        csv.write_record([
            i.id.to_string(),
            i.company_id.to_string(),
            txt(i.status.clone()),
            fmt_opt_i64(i.supplier_invoice_id),
            txt(i.file_hash.clone()),
            txt(i.storage_path.clone()),
            txt(i.original_filename.clone()),
            txt(i.mime_type.clone()),
            i.byte_size.to_string(),
            // Story 30-2a : les sept colonnes QR d'un document sans QR sont
            // `None` — cellule vide, jamais `None`/`null` littéral.
            fmt_opt_str(&i.creditor_iban),
            fmt_opt_bool(i.is_qr_iban),
            fmt_opt_str(&i.creditor_address_type),
            fmt_opt_str(&i.creditor_name),
            // Adresse « combinée » (type K) : toute l'adresse tient dans ces
            // deux lignes, NPA et localité restant vides (revue P1).
            fmt_opt_str(&i.creditor_line1),
            fmt_opt_str(&i.creditor_line2),
            fmt_opt_str(&i.creditor_postal_code),
            fmt_opt_str(&i.creditor_town),
            fmt_opt_str(&i.creditor_country),
            fmt_opt_str(&i.reference_type),
            fmt_opt_str(&i.reference_value),
            fmt_opt_decimal_scale(i.amount, DEC_19_4),
            fmt_opt_str(&i.currency),
            fmt_opt_str(&i.unstructured_message),
            fmt_opt_str(&i.billing_information),
            i.version.to_string(),
            fmt_dt(i.created_at),
            fmt_dt(i.updated_at),
            fmt_opt_str(&i.link_origin),
        ])
        .map_err(|e| map_csv_err("imported_supplier_invoices", e))?;
    }
    csv.flush()
        .map_err(|e| map_flush_err("imported_supplier_invoices", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;
    use kesh_db::entities::{AccountRole, AccountType, Journal as JournalEnum};
    use rust_decimal_macros::dec;

    /// Le texte d'un CSV sans son BOM, découpé en lignes non vides.
    fn lignes_du_csv(buf: &[u8]) -> Vec<String> {
        assert_eq!(&buf[..3], b"\xEF\xBB\xBF", "BOM attendu");
        std::str::from_utf8(&buf[3..])
            .unwrap()
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// Story 84-1 (AC-10) — une société sans décompte : chaque sérialiseur rend
    /// le BOM et son seul en-tête, `current_slot` absent.
    #[test]
    fn vat_returns_csv_vides_rendent_leur_seul_en_tete() {
        let mut buf = Vec::new();
        serialize_vat_returns_csv(&[], &mut buf).unwrap();
        let l = lignes_du_csv(&buf);
        assert_eq!(l.len(), 1);
        assert!(l[0].starts_with("id;company_id;year;period;"), "{}", l[0]);
        assert!(!l[0].contains("current_slot"));
        let mut buf = Vec::new();
        serialize_vat_return_lines_csv(&[], &mut buf).unwrap();
        let l = lignes_du_csv(&buf);
        assert_eq!(l.len(), 1);
        assert!(l[0].starts_with("id;vat_return_id;company_id;"), "{}", l[0]);
        let mut buf = Vec::new();
        serialize_vat_return_documents_csv(&[], &mut buf).unwrap();
        let l = lignes_du_csv(&buf);
        assert_eq!(l.len(), 1);
        assert!(l[0].ends_with("uploaded_at;uploaded_by"), "{}", l[0]);
    }

    /// Story 87-5a (AC-3) — les acomptes : l'en-tête seul sans ligne ; une ligne
    /// peuplée au montant à quatre décimales, cellules vides pour `None`.
    #[test]
    fn vat_instalments_csv_en_tete_et_ligne() {
        let mut buf = Vec::new();
        serialize_vat_instalments_csv(&[], &mut buf).unwrap();
        let l = lignes_du_csv(&buf);
        assert_eq!(
            l,
            vec![
                "id;company_id;year;sequence;due_date;amount;rf_reference;payment_entry_id;\
                 note;version;created_at;created_by;updated_at"
                    .to_string()
            ]
        );
        let ts = NaiveDate::from_ymd_opt(2027, 1, 2)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let a = kesh_db::entities::vat_instalment::VatInstalmentRecord {
            id: 7,
            company_id: 3,
            year: 2027,
            sequence: 1,
            due_date: NaiveDate::from_ymd_opt(2027, 5, 30).unwrap(),
            amount: Decimal::new(150000, 2),
            rf_reference: None,
            payment_entry_id: Some(812),
            note: None,
            version: 2,
            created_at: ts,
            created_by: 1,
            updated_at: ts,
        };
        let mut buf = Vec::new();
        serialize_vat_instalments_csv(&[a], &mut buf).unwrap();
        let l = lignes_du_csv(&buf);
        assert_eq!(l.len(), 2);
        assert!(l[1].starts_with("7;3;2027;1;"), "{}", l[1]);
        assert!(l[1].contains(";1500.0000;;812;;2;"), "{}", l[1]);
    }

    /// Story 37-2 : un cours retenu s'exporte à **10 décimales** (jamais
    /// coupé à 2 par une précision trop courte), sa source et son auteur tels quels
    /// (`updated_by` vide = copie de Kesh).
    #[test]
    fn exchange_rates_csv_exports_ten_decimals() {
        use kesh_db::repositories::exchange_rates::{CompanyRate, RateOrigin};
        let ts = NaiveDate::from_ymd_opt(2026, 1, 2)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let ligne = |source, rate, updated_by| CompanyRate {
            id: 7,
            company_id: 3,
            currency: "JPY".into(),
            kind: kesh_core::exchange_rates::RateKind::Month,
            rate_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            rate,
            source,
            version: 2,
            acknowledged_rate: None,
            acknowledged_at: None,
            updated_by,
            created_at: ts,
            updated_at: ts,
        };
        let mut buf = Vec::new();
        serialize_exchange_rates_csv(
            &[
                ligne(RateOrigin::Afc, dec!(0.0058123456), None),
                ligne(RateOrigin::Manual, dec!(0.91), Some(5)),
            ],
            &mut buf,
        )
        .unwrap();
        let texte = String::from_utf8(buf[3..].to_vec()).unwrap();
        let lignes: Vec<&str> = texte.split("\r\n").collect();
        assert!(lignes[0].starts_with("id;company_id;currency;kind;rate_date;rate;source"));
        assert_eq!(
            lignes[1],
            "7;3;JPY;month;2026-01-01;0.0058123456;afc;2;;;;2026-01-02T08:00:00Z;2026-01-02T08:00:00Z"
        );
        assert!(
            lignes[2].contains(";0.9100000000;manual;2;;;5;"),
            "{}",
            lignes[2]
        );
    }

    /// Story 26-1, AC11 (M11) : `debit_sign` est exporté, en-tête et
    /// valeur, juste après `header_row_count`.
    #[test]
    fn bank_profiles_csv_exports_debit_sign() {
        let ts = NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let bp = BankProfile {
            id: 1,
            company_id: 1,
            bank_name: "UBS".to_string(),
            filename_pattern: None,
            column_mapping_json: r#"{"date":2,"debit_credit_split":[5,6]}"#.to_string(),
            date_format: "%Y-%m-%d".to_string(),
            decimal_separator: ".".to_string(),
            field_separator: ";".to_string(),
            encoding: None,
            header_row_count: 9,
            debit_sign: "negative".to_string(),
            created_at: ts,
            updated_at: ts,
        };
        let mut buf = Vec::new();
        serialize_bank_profiles_csv(&[bp], &mut buf).unwrap();
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let headers: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        let pos = headers
            .iter()
            .position(|h| h == "debit_sign")
            .expect("en-tête debit_sign");
        assert_eq!(headers[pos - 1], "header_row_count");
        let row = rdr.records().next().unwrap().unwrap();
        assert_eq!(&row[pos], "negative");
        assert_eq!(&row[pos - 1], "9");
    }

    /// Une ligne d'un CSV sérialisé, par nom de colonne (BOM retiré).
    fn ligne_csv(buf: &[u8]) -> std::collections::BTreeMap<String, String> {
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let headers: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        let row = rdr.records().next().expect("une ligne").unwrap();
        assert!(rdr.records().next().is_none(), "une seule ligne");
        headers
            .into_iter()
            .zip(row.iter().map(String::from))
            .collect()
    }

    /// Story 86-1a (revue de code P2, L2) — une ligne de chacun des deux CSV neufs,
    /// et le code d'activité en fin de `vat_codes.csv` : chaque valeur sous sa
    /// colonne (une colonne permutée ou perdue rougit).
    #[test]
    fn activites_taux_nets_et_code_d_activite_ligne_par_ligne() {
        let ts = naive_dt(2026, 1, 2, 3, 4, 5);
        let a = kesh_db::entities::VatActivity {
            id: 7,
            company_id: 42,
            activity_number: "T0005".into(),
            label: "Conseil".into(),
            active: false,
            version: 2,
            created_at: ts,
            updated_at: ts,
        };
        let mut buf = Vec::new();
        serialize_vat_activities_csv(&[a], &mut buf).unwrap();
        let l = ligne_csv(&buf);
        let attendu: Vec<(&str, &str)> = vec![
            ("id", "7"),
            ("company_id", "42"),
            ("activity_number", "T0005"),
            ("label", "Conseil"),
            ("active", "false"),
            ("version", "2"),
            ("created_at", "2026-01-02T03:04:05Z"),
            ("updated_at", "2026-01-02T03:04:05Z"),
        ];
        assert_eq!(l.len(), attendu.len());
        for (k, v) in attendu {
            assert_eq!(l[k], v, "vat_activities.{k}");
        }

        let t = kesh_db::entities::VatNetRate {
            id: 9,
            company_id: 42,
            activity_id: 7,
            year: 2025,
            method: "flat_rate".into(),
            rate: rust_decimal::Decimal::new(21, 1),
            own_rate: false,
            granted_on: NaiveDate::from_ymd_opt(2025, 2, 1),
            afc_reference: Some("AFC-7".into()),
            version: 1,
            created_at: ts,
            updated_at: ts,
        };
        let mut buf = Vec::new();
        serialize_vat_net_rates_csv(&[t], &mut buf).unwrap();
        let l = ligne_csv(&buf);
        let attendu: Vec<(&str, &str)> = vec![
            ("id", "9"),
            ("company_id", "42"),
            ("activity_id", "7"),
            ("year", "2025"),
            ("method", "flat_rate"),
            ("rate", "2.10"),
            ("own_rate", "false"),
            ("granted_on", "2025-02-01"),
            ("afc_reference", "AFC-7"),
            ("version", "1"),
            ("created_at", "2026-01-02T03:04:05Z"),
            ("updated_at", "2026-01-02T03:04:05Z"),
        ];
        assert_eq!(l.len(), attendu.len());
        for (k, v) in attendu {
            assert_eq!(l[k], v, "vat_net_rates.{k}");
        }

        let code = |activity_id| kesh_db::entities::VatCode {
            id: 3,
            company_id: 42,
            code: "TD".into(),
            label: "Vente".into(),
            kind: "sale".into(),
            form_box: None,
            rate_category: Some("normal".into()),
            valid_effective: false,
            valid_net_tax_rate: true,
            valid_flat_rate: false,
            deductible_pct: rust_decimal::Decimal::ONE_HUNDRED,
            active: true,
            version: 0,
            created_at: ts,
            updated_at: ts,
            jurisdiction: "CH".into(),
            reverse_charge: true,
            activity_id,
        };
        for (valeur, attendu) in [(Some(7), "7"), (None, "")] {
            let mut buf = Vec::new();
            serialize_vat_codes_csv(&[code(valeur)], &mut buf).unwrap();
            let l = ligne_csv(&buf);
            assert_eq!(l["activity_id"], attendu);
            assert_eq!(l["reverse_charge"], "true");
        }
    }

    /// Story 86-1a (revue de code P2, M1) — le contrat de l'export est écrit :
    /// `docs/api-external.md` nomme les deux fichiers neufs et **chacune** de leurs
    /// colonnes, et `activity_id` après `reverse_charge` dans `vat_codes.csv`. Les
    /// colonnes se lisent des sérialiseurs : une colonne ajoutée sans la documenter
    /// rougit.
    #[test]
    fn le_contrat_des_activites_est_documente() {
        let doc = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/api-external.md"
        ));
        let debut = doc
            .find("l'export global et les activités TVA")
            .expect("paragraphe de l'export des activités");
        let fin = doc[debut..].find("\n\n").map_or(doc.len(), |f| debut + f);
        let para = doc[debut..fin]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let entete = |f: &dyn Fn(&mut Vec<u8>)| {
            let mut buf = Vec::new();
            f(&mut buf);
            let text = String::from_utf8(buf[3..].to_vec()).unwrap();
            text.lines()
                .next()
                .unwrap()
                .split(';')
                .map(|c| c.trim_matches('"').to_string())
                .collect::<Vec<_>>()
        };
        for (fichier, colonnes) in [
            (
                "vat_activities.csv",
                entete(&|b| serialize_vat_activities_csv(&[], b).unwrap()),
            ),
            (
                "vat_net_rates.csv",
                entete(&|b| serialize_vat_net_rates_csv(&[], b).unwrap()),
            ),
        ] {
            assert!(
                para.contains(&format!("`{fichier}`")),
                "{fichier} non nommé"
            );
            for c in colonnes {
                assert!(
                    para.contains(&format!("`{c}`")),
                    "{fichier} : colonne {c} non documentée"
                );
            }
        }
        let codes = entete(&|b| serialize_vat_codes_csv(&[], b).unwrap());
        assert_eq!(codes.last().map(String::as_str), Some("activity_id"));
        assert!(
            para.contains("`activity_id` après `reverse_charge`"),
            "vat_codes.csv : activity_id non documentée"
        );
    }

    fn naive_dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_time(NaiveTime::from_hms_opt(h, mi, s).unwrap())
    }

    fn sample_account() -> Account {
        Account {
            id: 1,
            company_id: 42,
            number: "1000".into(),
            name: "Caisse; \"principale\"".into(), // RFC 4180 escape test
            account_type: AccountType::Asset,
            parent_id: None,
            active: true,
            role: Some(AccountRole::Receivable),
            postable: true,
            currency: None,
            fx_gain_account_id: None,
            fx_loss_account_id: None,
            mirror_account_id: None,
            default_vat_code_id: None,
            frozen_full_through: None,
            frozen_amounts_through: None,
            version: 1,
            created_at: naive_dt(2026, 1, 1, 0, 0, 0),
            updated_at: naive_dt(2026, 1, 2, 12, 30, 45),
        }
    }

    /// Société minimale pour les tests d'export. Les champs non exportés sont
    /// remplis de valeurs neutres — seul l'en-tête CSV fait foi.
    fn sample_company() -> kesh_db::entities::Company {
        kesh_db::entities::Company {
            id: 1,
            name: "Test SA".into(),
            first_name: None,
            last_name: None,
            address: "Rue du Test 1, 1000 Lausanne".into(),
            address_street: "Rue du Test".into(),
            address_building: "1".into(),
            address_postal_code: "1000".into(),
            address_city: "Lausanne".into(),
            address_country: "CH".into(),
            ide_number: None,
            org_type: kesh_db::entities::OrgType::Pme,
            accounting_language: kesh_db::entities::Language::Fr,
            instance_language: kesh_db::entities::Language::Fr,
            email: None,
            phone: None,
            website: None,
            is_stub: false,
            books_locked_through: None,
            multi_currency_enabled: false,
            fx_gain_account_id: None,
            fx_loss_account_id: None,
            fx_transit_account_id: None,
            manages_leases: false,
            version: 1,
            created_at: naive_dt(2026, 1, 1, 0, 0, 0),
            updated_at: naive_dt(2026, 1, 1, 0, 0, 0),
        }
    }

    fn sample_entry() -> JournalEntry {
        JournalEntry {
            id: 10,
            company_id: 42,
            fiscal_year_id: 1,
            entry_number: 7,
            entry_date: NaiveDate::from_ymd_opt(2026, 5, 17).unwrap(),
            journal: JournalEnum::Ventes,
            description: "Vente test".into(),
            version: 1,
            reverses_entry_id: None,
            created_at: naive_dt(2026, 5, 17, 8, 15, 0),
            updated_at: naive_dt(2026, 5, 17, 8, 15, 0),
        }
    }

    fn sample_line() -> JournalEntryLine {
        JournalEntryLine {
            id: 100,
            entry_id: 10,
            account_id: 1,
            line_order: 1,
            debit: dec!(150.25),
            credit: dec!(0.00),
            project_id: None,
            lettering_key: None,
            lettering_origin: None,
            amount_currency: None,
            exchange_rate: None,
            rate_source: None,
            vat_code_id: None,
            vat_role: None,
            vat_group: None,
            vat_base_amount: None,
            vat_activity_id: None,
            account_currency: None,
        }
    }

    fn sample_invoice() -> Invoice {
        Invoice {
            id: 500,
            company_id: 42,
            contact_id: 7,
            invoice_number: Some("2026-0001".into()),
            status: "validated".into(),
            date: NaiveDate::from_ymd_opt(2026, 6, 1).unwrap(),
            due_date: Some(NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()),
            payment_terms: Some("30 jours".into()),
            total_amount: dec!(1234.50),
            rounding_amount: rust_decimal::Decimal::ZERO,
            journal_entry_id: Some(10),
            paid_at: None,
            emailed_at: Some(naive_dt(2026, 6, 2, 9, 30, 0)),
            emailed_to: Some("debiteur@example.ch".into()),
            project_id: None,
            dunning_paused_at: Some(naive_dt(2026, 6, 15, 14, 0, 0)),
            dunning_paused_note: Some("litige; \"en cours\"".into()), // RFC 4180 escape
            pdf_storage_path: Some(format!("{}.pdf", "ab".repeat(32))),
            pdf_sha256: Some("ab".repeat(32)),
            pdf_frozen_at: Some(naive_dt(2026, 6, 2, 9, 29, 0)),
            pdf_language: Some("DE".into()),
            pdf_origin: kesh_db::entities::PdfOrigin::External,
            external_request_sha256: Some("cd".repeat(32)),
            external_total: Some(dec!(1234.55)),
            external_vat_total: Some(dec!(92.5)),
            external_payment_reference: Some("RF18539007547034".into()),
            vat_rounding: Default::default(),
            supply_country: None,
            customer_vat_number: None,
            reverse_charge: None,
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
            version: 3,
            created_at: naive_dt(2026, 6, 1, 8, 0, 0),
            updated_at: naive_dt(2026, 6, 15, 14, 0, 0),
        }
    }

    // ----- Story 26-2a — bank_accounts : la description -----

    /// Story 26-2a (#622, AC5) — la colonne `description` suit `bank_name` ;
    /// vide sans description ; une valeur de formule est neutralisée par
    /// `csv_sanitize`.
    #[test]
    fn serialize_bank_accounts_csv_porte_la_description() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 10, 10)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let base = BankAccount {
            id: 7,
            company_id: 1,
            bank_name: "UBS".into(),
            description: Some("Épargne".into()),
            iban: Some("CH9300762011623852957".into()),
            qr_iban: None,
            account_kind: kesh_db::entities::BankAccountKind::Bank,
            card_last4: None,
            is_primary: false,
            journal_account_id: None,
            version: 1,
            archived: false,
            closed_on: None,
            created_at: now,
            updated_at: now,
            provider_settings: Default::default(),
        };
        let sans = BankAccount {
            id: 8,
            description: None,
            closed_on: chrono::NaiveDate::from_ymd_opt(2026, 1, 31),
            ..base.clone()
        };
        let formule = BankAccount {
            id: 9,
            description: Some("=1+1".into()),
            ..base.clone()
        };
        // Story 34-11a1 (#972, AC-9) — une carte sans IBAN.
        let carte = BankAccount {
            id: 10,
            bank_name: "Visa".into(),
            description: None,
            iban: None,
            account_kind: kesh_db::entities::BankAccountKind::CreditCard,
            card_last4: Some("1234".into()),
            ..base.clone()
        };
        // Story 38-11b — le solde EUR d'un compte PayPal, sans IBAN.
        let paypal = BankAccount {
            id: 11,
            bank_name: "PayPal".into(),
            description: None,
            iban: None,
            provider_settings: kesh_db::entities::BankAccountProvider {
                provider: Some("paypal".into()),
                provider_account: Some("PayPal www".into()),
                fee_account_id: Some(42),
                payout_bank_account_id: None,
            },
            ..base.clone()
        };
        // Story 40-7b — le solde USD d'un compte Stripe, avec son compte de versement.
        let stripe = BankAccount {
            id: 12,
            bank_name: "Stripe".into(),
            description: None,
            iban: None,
            provider_settings: kesh_db::entities::BankAccountProvider {
                provider: Some("stripe".into()),
                provider_account: Some("Stripe boutique".into()),
                fee_account_id: Some(42),
                payout_bank_account_id: Some(7),
            },
            ..base.clone()
        };
        let mut buf = Vec::new();
        serialize_bank_accounts_csv(&[base, sans, formule, carte, paypal, stripe], &mut buf)
            .expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "id;company_id;bank_name;description;iban;qr_iban;is_primary;\
             journal_account_id;archived;closed_on;version;created_at;updated_at;\
             account_kind;card_last4;provider;provider_account;fee_account_id;payout_bank_account_id",
            "en-tête complet"
        );
        // T-a10 (Story 28-4a) — `closed_on` vide pour un compte ouvert,
        // `AAAA-MM-JJ` pour un compte clos, juste après `archived`.
        let ouvert = lines.next().unwrap();
        assert!(ouvert.starts_with("7;1;UBS;Épargne;CH9300762011623852957;"));
        assert!(ouvert.contains(";false;;1;"), "closed_on vide : {ouvert}");
        assert!(
            ouvert.ends_with(";bank;;;;;"),
            "type, puis les réglages de prestataire vides : {ouvert}"
        );
        let clos = lines.next().unwrap();
        assert!(clos.starts_with("8;1;UBS;;CH9300762011623852957;"));
        assert!(
            clos.contains(";false;2026-01-31;1;"),
            "closed_on daté : {clos}"
        );
        let ligne_formule = lines.next().unwrap();
        assert!(
            !ligne_formule.starts_with("9;1;UBS;=1+1;"),
            "formule non neutralisée : {ligne_formule}"
        );
        assert!(ligne_formule.contains("=1+1"), "{ligne_formule}");
        let ligne_carte = lines.next().unwrap();
        assert!(
            ligne_carte.starts_with("10;1;Visa;;;;false;"),
            "IBAN vide pour une carte : {ligne_carte}"
        );
        assert!(
            ligne_carte.ends_with(";credit_card;1234;;;;"),
            "type et quatre chiffres, puis les réglages vides : {ligne_carte}"
        );
        let ligne_paypal = lines.next().unwrap();
        assert!(
            ligne_paypal.ends_with(";bank;;paypal;PayPal www;42;"),
            "réglages de prestataire en fin de ligne : {ligne_paypal}"
        );
        let ligne_stripe = lines.next().unwrap();
        assert!(
            ligne_stripe.ends_with(";bank;;stripe;Stripe boutique;42;7"),
            "compte de versement en dernière colonne : {ligne_stripe}"
        );
    }

    // ----- #262 — invoices serializer : complétude des colonnes souveraineté -----

    /// Garde anti-dérive (#262) : le header DOIT lister les colonnes de la struct
    /// `Invoice`, dans l'ordre — **toutes sauf une** : `pdf_storage_path`
    /// (Story 25-6-b), exemptée parce qu'elle se dérive de `pdf_sha256` et ne
    /// désigne qu'un fichier du serveur. 36 colonnes sur 37 (Stories 115-3b et 80-5a :
    /// recompté depuis la struct). Tout `ADD COLUMN` répercuté dans la
    /// struct force la mise à jour de l'export ET de ce test — symétrique de la
    /// discipline P5 (audit idempotence). Empêche qu'un champ (comme `emailed_*` /
    /// `dunning_paused_*`, jadis oubliés) manque silencieusement de l'export.
    #[test]
    fn serialize_invoices_csv_header_exhaustif() {
        let mut buf = Vec::new();
        serialize_invoices_csv(&[], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8"); // skip BOM
        let header = text.lines().next().expect("header");
        assert_eq!(
            header,
            "id;company_id;contact_id;invoice_number;status;date;due_date;\
             payment_terms;total_amount;rounding_amount;journal_entry_id;paid_at;emailed_at;emailed_to;\
             project_id;dunning_paused_at;dunning_paused_note;pdf_sha256;pdf_frozen_at;\
             pdf_language;version;created_at;updated_at;vat_rounding;supply_country;\
             customer_vat_number;reverse_charge;pdf_origin;external_request_sha256;\
             external_total;external_vat_total;external_payment_reference;lease_id;lease_kind;\
             lease_period_start;lease_period_end"
        );
    }

    /// Story 85-2 (AC-7) : les colonnes des documents codés, **en fin de ligne**,
    /// sur les neuf fichiers ; les colonnes d'avant ne bougent pas.
    #[test]
    fn documents_codes_colonnes_en_fin_de_ligne() {
        fn entete(f: impl FnOnce(&mut Vec<u8>)) -> Vec<String> {
            let mut buf = Vec::new();
            f(&mut buf);
            let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
            text.lines()
                .next()
                .expect("header")
                .split(';')
                .map(String::from)
                .collect()
        }
        let cas: Vec<(&str, Vec<String>, &[&str])> = vec![
            (
                "products",
                entete(|b| serialize_products_csv(&[], b).unwrap()),
                // Story 70-1a (reprise de main, v0.29.0) : `product_type` après les deux de la 85-4a.
                &["updated_at", "vat_code_id", "price_type", "product_type"],
            ),
            (
                "contacts",
                entete(|b| serialize_contacts_csv(&[], b).unwrap()),
                &["updated_at", "vat_number"],
            ),
            (
                "invoice_lines",
                entete(|b| serialize_invoice_lines_csv(&[], b).unwrap()),
                &[
                    "created_at",
                    "line_type",
                    "vat_code_id",
                    "price_type",
                    "lease_nature",
                ],
            ),
            (
                "credit_notes",
                entete(|b| serialize_credit_notes_csv(&[], b).unwrap()),
                &["updated_at", "vat_rounding"],
            ),
            (
                "credit_note_lines",
                entete(|b| serialize_credit_note_lines_csv(&[], b).unwrap()),
                &["created_at", "line_type", "vat_code_id", "price_type"],
            ),
            (
                "supplier_invoices",
                entete(|b| serialize_supplier_invoices_csv(&[], b).unwrap()),
                &["updated_at", "prices_include_vat"],
            ),
            (
                "supplier_invoice_lines",
                entete(|b| serialize_supplier_invoice_lines_csv(&[], b).unwrap()),
                &[
                    "created_at",
                    "vat_code_id",
                    "vat_amount",
                    "declared_base_amount",
                ],
            ),
            (
                "company_invoice_settings",
                entete(|b| serialize_company_invoice_settings_csv(&[], b).unwrap()),
                &[
                    "updated_at",
                    "difference_rounding_threshold",
                    "default_product_price_type",
                    "price_display",
                ],
            ),
            // Story 85-6b1 : la case et l'attribut d'autoliquidation, en fin de ligne ;
            // Story 115-1 : l'origine du PDF des factures ; Story 115-3b : la facture
            // émise ailleurs.
            (
                "invoices",
                entete(|b| serialize_invoices_csv(&[], b).unwrap()),
                &[
                    "vat_rounding",
                    "supply_country",
                    "customer_vat_number",
                    "reverse_charge",
                    "pdf_origin",
                    "external_request_sha256",
                    "external_total",
                    "external_vat_total",
                    "external_payment_reference",
                    "lease_id",
                    "lease_kind",
                    "lease_period_start",
                    "lease_period_end",
                ],
            ),
            (
                "vat_codes",
                entete(|b| serialize_vat_codes_csv(&[], b).unwrap()),
                &[
                    "updated_at",
                    "jurisdiction",
                    "reverse_charge",
                    "activity_id",
                ],
            ),
        ];
        for (table, colonnes, fin) in cas {
            assert_eq!(
                &colonnes[colonnes.len() - fin.len()..],
                fin,
                "{table} : colonnes neuves en fin de ligne"
            );
        }
    }

    /// #262 : les champs envoi e-mail (Epic 20) et suspension de relance (21-5a),
    /// jadis omis de l'export souveraineté, sont désormais bien sérialisés.
    #[test]
    fn serialize_invoices_csv_inclut_emailed_et_dunning_paused() {
        let mut buf = Vec::new();
        serialize_invoices_csv(&[sample_invoice()], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf).expect("utf8");
        assert!(
            text.contains("2026-06-02T09:30:00Z"),
            "emailed_at manquant: {text}"
        );
        assert!(
            text.contains("debiteur@example.ch"),
            "emailed_to manquant: {text}"
        );
        assert!(
            text.contains("2026-06-15T14:00:00Z"),
            "dunning_paused_at manquant: {text}"
        );
        // Note avec `;` et `"` → double-quoted + `""` interne (RFC 4180).
        assert!(
            text.contains("\"litige; \"\"en cours\"\"\""),
            "dunning_paused_note mal échappée: {text}"
        );
    }

    /// Story 25-6-b (#387, AC 5-bis) : l'empreinte, l'instant et la langue du
    /// PDF émis sont exportés ; le chemin de stockage ne l'est pas.
    #[test]
    fn serialize_invoices_csv_porte_le_pdf_fige() {
        let mut buf = Vec::new();
        serialize_invoices_csv(&[sample_invoice()], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf).expect("utf8");
        let row = text.lines().nth(1).expect("ligne de données");
        let sha = "ab".repeat(32);
        assert!(
            row.contains(&format!(";{sha};2026-06-02T09:29:00Z;DE;")),
            "pdf_sha256 / pdf_frozen_at / pdf_language manquants: {row}"
        );
        assert!(
            !row.contains(&format!("{sha}.pdf")),
            "pdf_storage_path ne doit pas sortir: {row}"
        );
        assert!(
            row.ends_with(&format!(
                ";external;{};1234.5500;92.5000;RF18539007547034;;;;",
                "cd".repeat(32)
            )),
            "origine du PDF ou facture émise ailleurs manquante: {row}"
        );
    }

    // ----- AC #30(a) — accounts serializer -----

    #[test]
    fn serialize_accounts_csv_bom_header_and_iso_dates() {
        let mut buf = Vec::new();
        serialize_accounts_csv(&[sample_account()], &mut buf).expect("serialize ok");
        // BOM UTF-8
        assert_eq!(&buf[0..3], &[0xEF, 0xBB, 0xBF], "missing UTF-8 BOM");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        // Header présent
        assert!(text.starts_with("id;company_id;number;name"), "{text}");
        // CRLF
        assert!(text.contains("\r\n"), "expected CRLF terminator");
        // RFC 4180 escape : nom contient `;` et `"` → double-quoted + `""` interne
        assert!(
            text.contains("\"Caisse; \"\"principale\"\"\""),
            "missing RFC 4180 escape, got: {text}"
        );
        // ISO 8601 UTC `Z` sur created_at
        assert!(
            text.contains("2026-01-02T12:30:45Z"),
            "missing ISO 8601 UTC, got: {text}"
        );
    }

    /// Story 14-3a — l'en-tête du CSV est écrit **à la main** : l'oubli d'une
    /// colonne y est silencieux (aucune erreur, juste une donnée qui disparaît
    /// de l'export global). Ce test fige donc l'en-tête complet.
    #[test]
    fn serialize_accounts_csv_includes_role_and_postable() {
        let mut buf = Vec::new();
        serialize_accounts_csv(&[sample_account()], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut lines = text.split("\r\n");

        assert_eq!(
            lines.next().unwrap(),
            "id;company_id;number;name;account_type;parent_id;active;role;postable;\
             currency;fx_gain_account_id;fx_loss_account_id;version;created_at;updated_at;\
             mirror_account_id;default_vat_code_id;frozen_full_through;frozen_amounts_through",
            "en-tête CSV des comptes (19 colonnes depuis la fusion des Epics 81 et 88 : \
             17 depuis la Story tva1-4a, 18 depuis la Story 88-1a, 16 depuis la 47-1)"
        );

        let row = lines.next().unwrap();
        assert!(
            row.contains(";Receivable;true;"),
            "le rôle et la postabilité doivent figurer dans la ligne : {row}"
        );
        // Story 37-1 : un compte CHF « par défaut » laisse les trois cellules vides.
        assert!(
            row.contains(";Receivable;true;;;;1;"),
            "devise et comptes propres vides : {row}"
        );
    }

    /// Cellules d'un CSV de comptes, lues par le nom de leur colonne (index
    /// tiré de l'en-tête) : une table par compte.
    fn accounts_csv_cells(rows: &[Account]) -> Vec<std::collections::HashMap<String, String>> {
        let mut buf = Vec::new();
        serialize_accounts_csv(rows, &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let en_tete: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        rdr.records()
            .map(|r| {
                let r = r.unwrap();
                en_tete
                    .iter()
                    .cloned()
                    .zip(r.iter().map(String::from))
                    .collect()
            })
            .collect()
    }

    /// Story 47-1 (AC-13) — un compte lié à un miroir : la cellule porte
    /// l'identifiant du miroir ; vide sans miroir. Story 88-1a : la colonne
    /// n'est plus la dernière, elle se lit à son index tiré de l'en-tête.
    #[test]
    fn serialize_accounts_csv_carries_the_mirror_account() {
        let mut compte = sample_account();
        compte.mirror_account_id = Some(42);
        let cellules = accounts_csv_cells(&[compte, sample_account()]);
        assert_eq!(cellules[0]["mirror_account_id"], "42");
        assert_eq!(
            cellules[1]["mirror_account_id"], "",
            "cellule vide sans miroir"
        );
    }

    /// Story 88-1a (AC-2) — les deux bornes de gel, en fin de ligne après
    /// `mirror_account_id` : `AAAA-MM-JJ`, ou cellule vide sans borne.
    #[test]
    fn serialize_accounts_csv_carries_the_freeze_bounds() {
        let mut compte = sample_account();
        compte.frozen_full_through = NaiveDate::from_ymd_opt(2025, 12, 31);
        compte.frozen_amounts_through = NaiveDate::from_ymd_opt(2026, 3, 31);
        let mut buf = Vec::new();
        serialize_accounts_csv(&[compte.clone(), sample_account()], &mut buf).expect("ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let header: Vec<&str> = text.split("\r\n").next().unwrap().split(';').collect();
        // Fusion des Epics 81 et 88 : le code TVA par défaut (tva1-4a) suit le
        // miroir, les deux bornes de gel le suivent.
        assert_eq!(
            &header[header.len() - 4..],
            &[
                "mirror_account_id",
                "default_vat_code_id",
                "frozen_full_through",
                "frozen_amounts_through"
            ],
            "les deux colonnes en fin de ligne, après le miroir et le code TVA par défaut"
        );
        let cellules = accounts_csv_cells(&[compte, sample_account()]);
        assert_eq!(cellules[0]["frozen_full_through"], "2025-12-31");
        assert_eq!(cellules[0]["frozen_amounts_through"], "2026-03-31");
        assert_eq!(cellules[1]["frozen_full_through"], "");
        assert_eq!(cellules[1]["frozen_amounts_through"], "");
    }

    /// Story tva1-4a (AC-7) — le code TVA par défaut, à son index tiré de
    /// l'en-tête ; vide sans défaut.
    #[test]
    fn serialize_accounts_csv_carries_the_default_vat_code() {
        let mut compte = sample_account();
        compte.default_vat_code_id = Some(9);
        let mut buf = Vec::new();
        serialize_accounts_csv(&[compte.clone()], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let header: Vec<&str> = text.split("\r\n").next().unwrap().split(';').collect();
        assert_eq!(header.len(), 19);
        let cellules = accounts_csv_cells(&[compte, sample_account()]);
        assert_eq!(cellules[0]["default_vat_code_id"], "9");
        assert_eq!(cellules[1]["default_vat_code_id"], "", "vide sans défaut");
    }

    /// Story 37-1 (AC-6) — un compte en devise avec comptes de différence
    /// propres : les trois cellules, à leur place (index tiré de l'en-tête).
    #[test]
    fn serialize_accounts_csv_carries_currency_and_own_fx_accounts() {
        let mut compte = sample_account();
        compte.role = None;
        compte.currency = Some("USD".into());
        compte.fx_gain_account_id = Some(7);
        compte.fx_loss_account_id = Some(8);
        let mut buf = Vec::new();
        serialize_accounts_csv(&[compte], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let en_tete: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        let ligne = rdr.records().next().unwrap().unwrap();
        let cellule = |nom: &str| {
            let i = en_tete.iter().position(|h| h == nom).expect(nom);
            ligne[i].to_string()
        };
        assert_eq!(cellule("currency"), "USD");
        assert_eq!(cellule("fx_gain_account_id"), "7");
        assert_eq!(cellule("fx_loss_account_id"), "8");
    }

    /// Story 80-6 (AC-11) — le réglage des loyers sort, en dernière colonne : les
    /// autres gardent leur rang.
    #[test]
    fn serialize_company_csv_porte_le_reglage_des_loyers_en_derniere_colonne() {
        for (reglage, attendu) in [(true, "true"), (false, "false")] {
            let mut societe = sample_company();
            societe.manages_leases = reglage;
            let mut buf = Vec::new();
            serialize_company_csv(&[societe], &mut buf).expect("serialize ok");
            let text = std::str::from_utf8(&buf[3..]).unwrap();
            let mut rdr = csv::ReaderBuilder::new()
                .delimiter(b';')
                .from_reader(text.as_bytes());
            let en_tete: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
            let fin = en_tete.len() - 1;
            assert_eq!(&en_tete[fin - 1..], ["updated_at", "manages_leases"]);
            let ligne = rdr.records().next().unwrap().unwrap();
            assert_eq!(&ligne[fin], attendu);
        }
    }

    /// Story 37-1 (AC-6) — le réglage multi-devises actif de la société, et le
    /// mode et les genres d'un exercice, sortent à leur place.
    #[test]
    fn serialize_company_and_fiscal_years_csv_carry_the_multi_currency_setting() {
        let mut societe = sample_company();
        societe.multi_currency_enabled = true;
        societe.fx_gain_account_id = Some(11);
        societe.fx_loss_account_id = Some(12);
        societe.fx_transit_account_id = Some(13);
        let mut buf = Vec::new();
        serialize_company_csv(&[societe], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let en_tete: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        let ligne = rdr.records().next().unwrap().unwrap();
        for (nom, attendu) in [
            ("multi_currency_enabled", "true"),
            ("fx_gain_account_id", "11"),
            ("fx_loss_account_id", "12"),
            ("fx_transit_account_id", "13"),
        ] {
            let i = en_tete.iter().position(|h| h == nom).expect(nom);
            assert_eq!(&ligne[i], attendu, "{nom}");
        }

        let exercice = FiscalYear {
            id: 3,
            company_id: 1,
            name: "Exercice 2027".into(),
            start_date: NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
            end_date: NaiveDate::from_ymd_opt(2027, 12, 31).unwrap(),
            status: kesh_db::entities::FiscalYearStatus::Open,
            multi_currency: true,
            opening_rate_kind: kesh_db::entities::RateKind::Month,
            closing_rate_kind: kesh_db::entities::RateKind::Day,
            created_at: naive_dt(2026, 1, 1, 0, 0, 0),
            updated_at: naive_dt(2026, 1, 1, 0, 0, 0),
        };
        let mut buf = Vec::new();
        serialize_fiscal_years_csv(&[exercice], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let en_tete: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        let ligne = rdr.records().next().unwrap().unwrap();
        for (nom, attendu) in [
            ("multi_currency", "true"),
            ("opening_rate_kind", "month"),
            ("closing_rate_kind", "day"),
        ] {
            let i = en_tete.iter().position(|h| h == nom).expect(nom);
            assert_eq!(&ligne[i], attendu, "{nom}");
        }
    }

    /// Un compte sans rôle exporte une cellule **vide**, pas la chaîne "null".
    #[test]
    fn serialize_accounts_csv_renders_absent_role_as_empty_cell() {
        let mut account = sample_account();
        account.role = None;
        account.postable = false;
        let mut buf = Vec::new();
        serialize_accounts_csv(&[account], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let row = text.split("\r\n").nth(1).unwrap();
        assert!(
            row.contains(";;false;"),
            "rôle absent → cellule vide, postable=false : {row}"
        );
        assert!(
            !row.contains("null"),
            "ne jamais écrire la chaîne 'null' : {row}"
        );
    }

    #[test]
    fn serialize_accounts_csv_empty_produces_bom_header_only() {
        let mut buf = Vec::new();
        serialize_accounts_csv(&[], &mut buf).expect("serialize empty ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        // Une seule ligne (le header) + CRLF terminator
        let data_lines: Vec<&str> = text.split("\r\n").filter(|l| !l.is_empty()).collect();
        assert_eq!(data_lines.len(), 1, "expected header only, got: {text}");
        assert!(data_lines[0].starts_with("id;company_id;number"), "{text}");
    }

    // ----- AC #30(b) — journal_entries serializer -----

    #[test]
    fn serialize_journal_entries_csv_iso_date_and_journal_enum() {
        let mut buf = Vec::new();
        serialize_journal_entries_csv(&[sample_entry()], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        // entry_date ISO 8601 (YYYY-MM-DD)
        assert!(
            text.contains("2026-05-17;"),
            "missing ISO date, got: {text}"
        );
        // journal enum string (as_str())
        assert!(text.contains(";Ventes;"), "missing journal enum: {text}");
    }

    /// Story 24-4a (#380) — **le lien de contre-passation doit être DANS l'export.**
    ///
    /// ⛔ Ce test existe parce que rien d'autre ne le tiendrait :
    /// `backup_inventory_matches_schema` ne compare que la liste des **tables**,
    /// jamais les colonnes d'un CSV, et les deux assertions du test voisin sont
    /// des sous-chaînes locales qui resteraient vraies sur un CSV à dix colonnes.
    /// Un revert partiel passerait donc au vert — dans l'artefact même que le
    /// réviseur consulte, et dont l'absence de trace est ce que l'art. 958f CO
    /// interdit.
    /// Story 24-4c (#380) — la borne du verrou dans l'export de souveraineté.
    ///
    /// ⛔ `serialize_company_csv` énumère ses colonnes À LA MAIN, et aucun test
    /// n'impose leur exhaustivité vis-à-vis du schéma : `backup_inventory_matches_schema`
    /// ne compare que la liste des **tables**, jamais les colonnes d'un CSV. La
    /// 24-4a a payé ce piège sur `journal_entries` ; ce test est là pour ne pas
    /// le repayer sur `companies`.
    #[test]
    fn serialize_company_csv_carries_the_books_lock() {
        let en_tete = {
            let mut buf = Vec::new();
            serialize_company_csv(&[], &mut buf).expect("serialize ok");
            String::from_utf8(buf[3..].to_vec()).unwrap()
        };
        assert!(
            en_tete.contains("books_locked_through"),
            "la colonne manque à l'en-tête : {en_tete}"
        );
        // ⚠️ snake_case, comme les autres : c'est un export TABLE, pas du JSON.
        assert!(
            !en_tete.contains("booksLockedThrough"),
            "en-tête en camelCase — cet export n'est pas une réponse JSON : {en_tete}"
        );

        let mut sans_verrou = sample_company();
        sans_verrou.books_locked_through = None;
        let mut verrouillee = sample_company();
        verrouillee.id = 2;
        verrouillee.books_locked_through = NaiveDate::from_ymd_opt(2026, 3, 31);

        let mut buf = Vec::new();
        serialize_company_csv(&[sans_verrou, verrouillee], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let lignes: Vec<&str> = text.lines().collect();
        assert_eq!(lignes.len(), 3, "en-tête + deux sociétés : {text}");

        // ⛔ Assertions POSITIONNELLES, index tiré de l'en-tête — un
        // `contains(";;")` resterait vert si un autre champ devenait vide.
        let colonne = en_tete
            .trim_end()
            .split(';')
            .position(|c| c == "books_locked_through")
            .expect("la colonne doit être à l'en-tête");
        assert_eq!(
            lignes[1].split(';').nth(colonne),
            Some(""),
            "une société sans verrou laisse la colonne VIDE : {}",
            lignes[1]
        );
        assert_eq!(
            lignes[2].split(';').nth(colonne),
            Some("2026-03-31"),
            "la borne est exportée telle quelle, en ISO : {}",
            lignes[2]
        );
    }

    #[test]
    fn serialize_journal_entries_csv_carries_the_reversal_link() {
        let en_tete = {
            let mut buf = Vec::new();
            serialize_journal_entries_csv(&[], &mut buf).expect("serialize ok");
            String::from_utf8(buf[3..].to_vec()).unwrap()
        };
        assert!(
            en_tete.contains("reverses_entry_id"),
            "la colonne manque à l'en-tête : {en_tete}"
        );
        // ⚠️ snake_case, comme les dix autres : c'est un export TABLE.
        assert!(
            !en_tete.contains("reversesEntryId"),
            "en-tête en camelCase — cet export n'est pas une réponse JSON : {en_tete}"
        );

        let mut ordinaire = sample_entry();
        ordinaire.reverses_entry_id = None;
        let mut contre_passation = sample_entry();
        contre_passation.id = 11;
        contre_passation.reverses_entry_id = Some(10);

        let mut buf = Vec::new();
        serialize_journal_entries_csv(&[ordinaire, contre_passation], &mut buf)
            .expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let lignes: Vec<&str> = text.lines().collect();
        assert_eq!(lignes.len(), 3, "en-tête + deux écritures : {text}");

        // ⛔ **Assertions POSITIONNELLES, et l'index vient de l'en-tête.** Un
        // `contains(";;")` ne discriminerait que par accident — il suffirait
        // qu'un autre champ du gabarit devienne vide pour qu'il reste vert sans
        // la colonne. *(Relevé en passe 2 de revue de code.)*
        let colonne = en_tete
            .trim_end()
            .split(';')
            .position(|c| c == "reverses_entry_id")
            .expect("la colonne doit être à l'en-tête");
        assert_eq!(
            lignes[1].split(';').nth(colonne),
            Some(""),
            "une écriture ordinaire laisse la colonne VIDE, jamais un 0 trompeur : {}",
            lignes[1]
        );
        assert_eq!(
            lignes[2].split(';').nth(colonne),
            Some("10"),
            "la contre-passation porte l'identifiant de son origine : {}",
            lignes[2]
        );
    }

    // ----- AC #30(c) — journal_entry_lines serializer -----

    #[test]
    fn serialize_journal_entry_lines_csv_decimal_column_scale() {
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[sample_line()], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        // Decimal à l'échelle de sa colonne (DECIMAL(19,4), Story 48-11) —
        // debit 150.25 → 150.2500 + credit 0.0000, project_id vide (ligne non
        // taguée, Story 19-2).
        assert!(
            text.contains(";150.2500;0.0000;;;;;;;;;;;\r\n"),
            "got: {text}"
        );
        // Header
        assert!(text.starts_with(
            "id;entry_id;account_id;line_order;debit;credit;project_id;lettering_key;lettering_origin;\
             amount_currency;exchange_rate;rate_source;vat_code_id;vat_role;vat_group;vat_base_amount;\
             vat_activity_id\r\n"
        ));
    }

    /// Story tva1-4a (AC-7) — une ligne codée s'exporte avec ses quatre
    /// attributs TVA en fin de ligne, la base à l'échelle de sa colonne.
    #[test]
    fn serialize_journal_entry_lines_csv_carries_vat_columns() {
        let mut line = sample_line();
        line.vat_code_id = Some(5);
        line.vat_role = Some("tax".into());
        line.vat_group = Some(2);
        line.vat_base_amount = Some(dec!(100));
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[line], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let lignes: Vec<&str> = text.lines().collect();
        assert_eq!(
            lignes[1],
            "100;10;1;1;150.2500;0.0000;;;;;;;5;tax;2;100.0000;"
        );
        // Story 86-3b (AC-9) — l'activité d'une ligne d'exportation, en fin de
        // ligne.
        let mut exportation = sample_line();
        exportation.vat_code_id = Some(7);
        exportation.vat_role = Some("base".into());
        exportation.vat_group = Some(1);
        exportation.vat_activity_id = Some(42);
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[exportation], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        assert_eq!(
            text.lines().nth(1).unwrap(),
            "100;10;1;1;150.2500;0.0000;;;;;;;7;base;1;;42"
        );
    }

    /// Story 37-3a (AC-8) — une ligne en devise s'exporte à l'échelle de ses
    /// colonnes : montant à 4 décimales, cours à 10, jamais ramenés à deux.
    #[test]
    fn serialize_journal_entry_lines_csv_foreign_line_keeps_column_scales() {
        let mut line = sample_line();
        line.debit = dec!(1125.83);
        line.amount_currency = Some(dec!(1234.56));
        line.exchange_rate = Some(dec!(0.9119281363));
        line.rate_source = Some("manual".into());
        line.account_currency = Some("USD".into());
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[line], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let lignes: Vec<&str> = text.lines().collect();
        assert_eq!(
            lignes[1],
            "100;10;1;1;1125.8300;0.0000;;;;1234.5600;0.9119281363;manual;;;;;"
        );
    }

    /// Story 48-11 (AC4) — `fmt_decimal_scale` écrit à l'échelle de la colonne,
    /// sans arrondi ni coupe : la fraction de centime paraît entière.
    #[test]
    fn fmt_decimal_scale_ecrit_a_l_echelle_de_la_colonne() {
        assert_eq!(fmt_decimal_scale(dec!(10.0050), DEC_19_4), "10.0050");
        assert_eq!(fmt_decimal_scale(dec!(150.25), DEC_19_4), "150.2500");
        assert_eq!(fmt_decimal_scale(dec!(0.125), DEC_19_4), "0.1250");
        assert_eq!(fmt_decimal_scale(dec!(8.10), DEC_5_2), "8.10");
        assert_eq!(
            fmt_decimal_scale(dec!(0.9123456789), DEC_20_10),
            "0.9123456789"
        );
        assert_eq!(fmt_opt_decimal_scale(None, DEC_19_4), "");
    }

    #[test]
    fn serialize_journal_entry_lines_csv_tagged_line_exports_project_id() {
        let mut line = sample_line();
        line.project_id = Some(7);
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[line], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        assert!(
            text.contains(";150.2500;0.0000;7;;;;;;;;;;\r\n"),
            "got: {text}"
        );
    }

    /// Story 15-1a-i (AC14) — l'export des lignes porte la marque du lettrage :
    /// la clé et l'origine d'une ligne lettrée, deux cellules vides sur une
    /// ligne ouverte.
    #[test]
    fn csv_export_carries_lettering_columns() {
        let mut lettree = sample_line();
        lettree.lettering_key = Some(100);
        lettree.lettering_origin = Some("manual".into());
        let mut ouverte = sample_line();
        ouverte.id = 101;
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[lettree, ouverte], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let lignes: Vec<&str> = text.lines().collect();
        assert_eq!(
            lignes[0],
            "id;entry_id;account_id;line_order;debit;credit;project_id;lettering_key;lettering_origin;\
             amount_currency;exchange_rate;rate_source;vat_code_id;vat_role;vat_group;vat_base_amount;\
             vat_activity_id"
        );
        assert_eq!(lignes[1], "100;10;1;1;150.2500;0.0000;;100;manual;;;;;;;;");
        assert_eq!(lignes[2], "101;10;1;1;150.2500;0.0000;;;;;;;;;;;");
    }

    #[test]
    fn serialize_journal_entry_lines_csv_empty_produces_bom_header_only() {
        let mut buf = Vec::new();
        serialize_journal_entry_lines_csv(&[], &mut buf).expect("serialize empty ok");
        assert_eq!(&buf[0..3], &[0xEF, 0xBB, 0xBF]);
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        assert_eq!(
            text.lines().count(),
            1,
            "expected header-only, got: {text:?}"
        );
    }

    // ----- Story 25-5-a, revue P1 -----

    /// `sent_to` et `note` d'un rappel sont du texte saisi : ils passent par
    /// `csv_sanitize` comme les autres cellules (ils lui échappaient).
    #[test]
    fn serialize_invoice_reminders_csv_neutralise_destinataire_et_note() {
        let dt = NaiveDate::from_ymd_opt(2026, 6, 1)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let r = InvoiceReminder {
            id: 1,
            company_id: 1,
            invoice_id: 1,
            level_number: 1,
            fee_amount: Decimal::ZERO,
            sent_at: dt,
            channel: "manual".into(),
            sent_to: Some("=HYPERLINK(\"x\")".into()),
            subject: "Rappel".into(),
            body: "Corps".into(),
            note: Some("+cmd|' /C calc'!A0".into()),
            actor_user_id: None,
            cancelled_at: None,
            created_at: dt,
        };
        let mut buf = Vec::new();
        serialize_invoice_reminders_csv(&[r], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
        assert!(
            text.contains("'=HYPERLINK"),
            "`sent_to` doit être neutralisé : {text}"
        );
        assert!(
            text.contains("'+cmd"),
            "`note` doit être neutralisée : {text}"
        );
    }

    /// Story 80-1a (AC-6) — la remarque d'un bail, texte libre saisi
    /// par un comptable ou une clé d'écriture, ne sort pas en formule ; montants
    /// et taux de référence à deux décimales.
    #[test]
    fn serialize_leases_csv_neutralise_la_remarque() {
        let dt = NaiveDate::from_ymd_opt(2026, 6, 1)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let l = kesh_db::entities::lease::Lease {
            id: 1,
            company_id: 1,
            contact_id: 1,
            unit_id: 12,
            start_date: NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
            fixed_term: false,
            end_date: None,
            due_terms: None,
            notice_months: Some(3),
            termination_terms: None,
            reference_rate: Some(Decimal::new(175, 2)),
            cpi_at_signature: None,
            last_adjustment_date: None,
            deposit_held: true,
            deposit_amount: Some(Decimal::new(4500, 0)),
            deposit_bank: None,
            deposit_date: None,
            remark: Some("=1+1".into()),
            billing_months: 3,
            billing_anchor_month: 2,
            standing_order: true,
            rent_account_id: 1,
            vat_code_id: Some(7),
            family_home: true,
            joint_liability: None,
            active: true,
            version: 1,
            created_at: dt,
            updated_at: dt,
        };
        let mut buf = Vec::new();
        let solidaire = |joint_liability| kesh_db::entities::lease::Lease {
            joint_liability,
            ..l.clone()
        };
        serialize_leases_csv(
            &[l.clone(), solidaire(Some(true)), solidaire(Some(false))],
            &mut buf,
        )
        .expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
        let ligne = text.lines().nth(1).expect("une ligne");
        let cellules: Vec<&str> = ligne.split(';').collect();
        assert_eq!(cellules[17], "'=1+1", "`remark` neutralisée : {ligne}");
        assert_eq!(cellules[3], "12", "objet : {ligne}");
        assert_eq!(
            cellules[18..21],
            ["3", "2", "true"],
            "périodicité : {ligne}"
        );
        assert_eq!(cellules[10], "1.75", "taux de référence : {ligne}");
        assert_eq!(cellules[22], "7", "code TVA, entier : {ligne}");
        assert_eq!(cellules[23], "true", "logement de la famille : {ligne}");
        // Story 116-3 — les trois états de la solidarité, « non renseigné » vide.
        let solidarites: Vec<&str> = text
            .lines()
            .skip(1)
            .map(|l| l.split(';').nth(24).expect("solidarité"))
            .collect();
        assert_eq!(solidarites, ["", "true", "false"]);
        assert_eq!(
            cellules[14], "4500.00",
            "garantie à deux décimales : {ligne}"
        );
    }

    /// Story 80-4a (AC-15) — les deux textes libres d'un immeuble ne sortent pas
    /// en formule (mutation M9).
    #[test]
    fn serialize_buildings_csv_neutralise_nom_et_adresse() {
        let dt = NaiveDate::from_ymd_opt(2026, 6, 1)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let b = kesh_db::entities::building::Building {
            id: 1,
            company_id: 2,
            name: "=1+1".into(),
            address: Some("@SOMME".into()),
            active: false,
            version: 3,
            created_at: dt,
            updated_at: dt,
        };
        let mut buf = Vec::new();
        serialize_buildings_csv(&[b], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
        let ligne = text.lines().nth(1).expect("une ligne");
        let cellules: Vec<&str> = ligne.split(';').collect();
        assert_eq!(cellules[2], "'=1+1", "nom : {ligne}");
        assert_eq!(cellules[3], "'@SOMME", "adresse : {ligne}");
    }

    /// Story 80-4a (AC-15) — de même pour un objet ; mesures à deux décimales
    /// (mutation M9).
    #[test]
    fn serialize_building_units_csv_neutralise_libelle_et_description() {
        let dt = NaiveDate::from_ymd_opt(2026, 6, 1)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let u = kesh_db::entities::building::BuildingUnit {
            id: 1,
            building_id: 2,
            label: "=1+1".into(),
            unit_usage: "annex".into(),
            description: Some("+41".into()),
            floor_area: Some(Decimal::new(855, 1)),
            volume: None,
            active: true,
            version: 1,
            created_at: dt,
            updated_at: dt,
        };
        let mut buf = Vec::new();
        serialize_building_units_csv(&[u], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
        let ligne = text.lines().nth(1).expect("une ligne");
        let cellules: Vec<&str> = ligne.split(';').collect();
        assert_eq!(cellules[2], "'=1+1", "libellé : {ligne}");
        assert_eq!(cellules[3], "annex", "usage : {ligne}");
        assert_eq!(cellules[4], "'+41", "description : {ligne}");
        assert_eq!((cellules[5], cellules[6]), ("85.50", ""), "{ligne}");
    }

    /// Une adresse « combinée » (type K) tient dans `creditor_line1` et
    /// `creditor_line2` : les deux colonnes sortent.
    #[test]
    fn serialize_imported_supplier_invoices_csv_porte_les_lignes_d_adresse() {
        let mut buf = Vec::new();
        serialize_imported_supplier_invoices_csv(&[], &mut buf).expect("serialize ok");
        let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
        let header = text.lines().next().expect("header");
        assert!(
            header.contains("creditor_name;creditor_line1;creditor_line2;creditor_postal_code"),
            "{header}"
        );
    }

    /// Story 30-2a (AC4) — un document **sans QR** sort avec des cellules
    /// vides pour ses colonnes QR, jamais `None` ni `null` littéral (tue M-a10).
    #[test]
    fn serialize_imported_supplier_invoices_csv_cellules_vides_sans_qr() {
        let ts = naive_dt(2026, 10, 15, 8, 0, 0);
        let row = ImportedSupplierInvoice {
            id: 7,
            company_id: 1,
            status: "to_complete".into(),
            supplier_invoice_id: None,
            file_hash: "abc".into(),
            storage_path: "abc.png".into(),
            original_filename: "ticket.png".into(),
            mime_type: "image/png".into(),
            byte_size: 10,
            creditor_iban: None,
            is_qr_iban: None,
            creditor_address_type: None,
            creditor_name: None,
            creditor_line1: None,
            creditor_line2: None,
            creditor_postal_code: None,
            creditor_town: None,
            creditor_country: None,
            reference_type: None,
            reference_value: None,
            amount: None,
            currency: None,
            unstructured_message: None,
            billing_information: None,
            version: 1,
            created_at: ts,
            updated_at: ts,
            link_origin: None,
        };
        let mut buf = Vec::new();
        serialize_imported_supplier_invoices_csv(&[row], &mut buf).expect("serialize ok");
        let text = std::str::from_utf8(&buf[3..]).unwrap();
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b';')
            .from_reader(text.as_bytes());
        let headers: Vec<String> = rdr.headers().unwrap().iter().map(String::from).collect();
        let record = rdr.records().next().unwrap().unwrap();
        for column in [
            "creditor_iban",
            "is_qr_iban",
            "creditor_address_type",
            "creditor_name",
            "creditor_country",
            "reference_type",
            "amount",
            "currency",
        ] {
            let pos = headers.iter().position(|h| h == column).expect(column);
            assert_eq!(&record[pos], "", "{column} : cellule vide attendue");
        }
        assert!(!text.contains("None") && !text.contains("null"), "{text}");
    }

    /// ⛔ **Garde d'exhaustivité des COLONNES** (Story 25-5-a, revue P2).
    ///
    /// La garde de `exports/global.rs` tient les **tables** ; rien ne tenait
    /// les **colonnes** — et sept des dix-neuf tables d'origine en omettaient,
    /// dont les noms et l'adresse structurée des contacts et de la société.
    /// Chaque en-tête est confronté au schéma de `test-schema/` (une source
    /// **indépendante** du sérialiseur, que `test_schema_guard.rs` tient
    /// lui-même égale au schéma réel) : toute colonne du schéma absente de
    /// l'en-tête fait rougir, sauf celles de [`COLONNES_HORS_EXPORT`], qui
    /// portent leur motif.
    #[test]
    fn chaque_colonne_du_schema_est_exportee_ou_ecartee() {
        const SCHEMA: &str = include_str!("../../../kesh-db/test-schema/0001_schema_squash.sql");
        fn entete(f: impl Fn(&mut Vec<u8>) -> Result<(), AppError>) -> Vec<String> {
            let mut buf = Vec::new();
            f(&mut buf).expect("serialize ok");
            let text = String::from_utf8(buf[3..].to_vec()).expect("utf8");
            text.lines()
                .next()
                .expect("header")
                .split(';')
                .map(str::to_string)
                .collect()
        }
        fn colonnes(table: &str) -> Vec<String> {
            let debut = SCHEMA
                .find(&format!("CREATE TABLE `{table}` ("))
                .unwrap_or_else(|| panic!("table `{table}` absente du schéma"));
            let bloc = &SCHEMA[debut..];
            let bloc = &bloc[..bloc.find(") ENGINE").expect("fin de table")];
            bloc.lines()
                .skip(1)
                .filter_map(|l| l.trim().strip_prefix('`'))
                .filter_map(|l| l.split('`').next())
                .map(str::to_string)
                .collect()
        }
        let tables: Vec<(&str, Vec<String>)> = vec![
            ("companies", entete(|w| serialize_company_csv(&[], w))),
            (
                "fiscal_years",
                entete(|w| serialize_fiscal_years_csv(&[], w)),
            ),
            ("accounts", entete(|w| serialize_accounts_csv(&[], w))),
            (
                "journal_entries",
                entete(|w| serialize_journal_entries_csv(&[], w)),
            ),
            (
                "journal_entry_lines",
                entete(|w| serialize_journal_entry_lines_csv(&[], w)),
            ),
            ("contacts", entete(|w| serialize_contacts_csv(&[], w))),
            ("products", entete(|w| serialize_products_csv(&[], w))),
            ("invoices", entete(|w| serialize_invoices_csv(&[], w))),
            (
                "invoice_lines",
                entete(|w| serialize_invoice_lines_csv(&[], w)),
            ),
            (
                "bank_accounts",
                entete(|w| serialize_bank_accounts_csv(&[], w)),
            ),
            (
                "bank_imports",
                entete(|w| serialize_bank_imports_csv(&[], w)),
            ),
            (
                "bank_transactions",
                entete(|w| serialize_bank_transactions_csv(&[], w)),
            ),
            ("vat_rates", entete(|w| serialize_vat_rates_csv(&[], w))),
            (
                "dunning_levels",
                entete(|w| serialize_dunning_levels_csv(&[], w)),
            ),
            (
                "company_dunning_settings",
                entete(|w| serialize_company_dunning_settings_csv(&[], w)),
            ),
            (
                "invoice_reminders",
                entete(|w| serialize_invoice_reminders_csv(&[], w)),
            ),
            (
                "company_invoice_settings",
                entete(|w| serialize_company_invoice_settings_csv(&[], w)),
            ),
            (
                "reconciliation_rules",
                entete(|w| serialize_reconciliation_rules_csv(&[], w)),
            ),
            (
                "bank_profiles",
                entete(|w| serialize_bank_profiles_csv(&[], w)),
            ),
            (
                "credit_notes",
                entete(|w| serialize_credit_notes_csv(&[], w)),
            ),
            (
                "credit_note_lines",
                entete(|w| serialize_credit_note_lines_csv(&[], w)),
            ),
            (
                "supplier_invoices",
                entete(|w| serialize_supplier_invoices_csv(&[], w)),
            ),
            (
                "supplier_invoice_lines",
                entete(|w| serialize_supplier_invoice_lines_csv(&[], w)),
            ),
            (
                "payment_batches",
                entete(|w| serialize_payment_batches_csv(&[], w)),
            ),
            (
                "payment_batch_items",
                entete(|w| serialize_payment_batch_items_csv(&[], w)),
            ),
            (
                "invoice_settlements",
                entete(|w| serialize_invoice_settlements_csv(&[], w)),
            ),
            ("projects", entete(|w| serialize_projects_csv(&[], w))),
            (
                "contact_persons",
                entete(|w| serialize_contact_persons_csv(&[], w)),
            ),
            ("audit_log", entete(|w| serialize_audit_log_csv(&[], w))),
            (
                "imported_supplier_invoices",
                entete(|w| serialize_imported_supplier_invoices_csv(&[], w)),
            ),
            (
                "exchange_rates",
                entete(|w| serialize_exchange_rates_csv(&[], w)),
            ),
            // Story tva1-1a (#394).
            ("vat_codes", entete(|w| serialize_vat_codes_csv(&[], w))),
            (
                "vat_code_equivalences",
                entete(|w| serialize_vat_code_equivalences_csv(&[], w)),
            ),
            // Story tva1-3.
            (
                "vat_registrations",
                entete(|w| serialize_vat_registrations_csv(&[], w)),
            ),
            ("vat_years", entete(|w| serialize_vat_years_csv(&[], w))),
            // Story 86-1a.
            (
                "vat_activities",
                entete(|w| serialize_vat_activities_csv(&[], w)),
            ),
            (
                "vat_net_rates",
                entete(|w| serialize_vat_net_rates_csv(&[], w)),
            ),
            // Story 84-1.
            ("vat_returns", entete(|w| serialize_vat_returns_csv(&[], w))),
            (
                "vat_return_lines",
                entete(|w| serialize_vat_return_lines_csv(&[], w)),
            ),
            (
                "vat_return_documents",
                entete(|w| serialize_vat_return_documents_csv(&[], w)),
            ),
            // Story tva4b-1.
            (
                "vat_return_settlement_cancellations",
                entete(|w| serialize_vat_return_settlement_cancellations_csv(&[], w)),
            ),
            // Story 87-5a.
            (
                "vat_instalments",
                entete(|w| serialize_vat_instalments_csv(&[], w)),
            ),
            // Story 41-3.
            (
                "journal_entry_documents",
                entete(|w| serialize_journal_entry_documents_csv(&[], w)),
            ),
            ("leases", entete(|w| serialize_leases_csv(&[], w))),
            (
                "lease_amounts",
                entete(|w| serialize_lease_amounts_csv(&[], w)),
            ),
            (
                "lease_parties",
                entete(|w| serialize_lease_parties_csv(&[], w)),
            ),
            ("buildings", entete(|w| serialize_buildings_csv(&[], w))),
            (
                "building_units",
                entete(|w| serialize_building_units_csv(&[], w)),
            ),
            // Story 70-1a (#1832).
            (
                "product_prices",
                entete(|w| serialize_product_prices_csv(&[], w)),
            ),
        ];
        // ⛔ Contre le REGISTRE, pas contre un nombre (revue P3) : une table
        // ajoutée demain à `TABLES_EXPORTEES` sans entrer ici échapperait,
        // sinon, à tout contrôle de ses colonnes.
        let ici: std::collections::BTreeSet<&str> = tables.iter().map(|(t, _)| *t).collect();
        let registre: std::collections::BTreeSet<&str> = crate::exports::global::TABLES_EXPORTEES
            .iter()
            .copied()
            .collect();
        assert_eq!(
            ici, registre,
            "la garde de colonnes doit couvrir exactement `TABLES_EXPORTEES`"
        );
        let mut manques = Vec::new();
        for (table, entete) in &tables {
            for col in colonnes(table) {
                let ecartee = COLONNES_HORS_EXPORT
                    .iter()
                    .any(|(t, c, _)| t == table && *c == col);
                // Le seul renommage : `bank_profiles.column_mapping` sort sous
                // `column_mapping_json`. Écrit en dur, pas en règle générale
                // (revue P3) : une règle couvrirait sans motif toute colonne future.
                let renommee = *table == "bank_profiles"
                    && col == "column_mapping"
                    && entete.iter().any(|h| h == "column_mapping_json");
                if !entete.contains(&col) && !ecartee && !renommee {
                    manques.push(format!("{table}.{col}"));
                }
            }
        }
        assert!(
            manques.is_empty(),
            "colonnes ni exportées ni écartées (ajouter au sérialiseur, ou à \
             COLONNES_HORS_EXPORT avec un motif) : {manques:?}"
        );
        for (t, c, motif) in COLONNES_HORS_EXPORT {
            assert!(!motif.trim().is_empty(), "{t}.{c} : motif vide");
            assert!(
                colonnes(t).iter().any(|x| x == c),
                "{t}.{c} : écartée mais absente du schéma — exemption périmée"
            );
            // Une colonne écartée qui entrerait dans l'en-tête garderait un
            // motif devenu faux (revue P3).
            let entete = &tables
                .iter()
                .find(|(n, _)| n == t)
                .expect("table écartée exportée")
                .1;
            assert!(
                !entete.iter().any(|h| h == c),
                "{t}.{c} : écartée mais exportée — exemption périmée"
            );
        }
    }

    /// Les colonnes du schéma **volontairement** absentes de l'export, avec
    /// leur motif. Chacune est une colonne **technique** : aucune ne porte une
    /// information que l'export ne dirait pas déjà ailleurs.
    const COLONNES_HORS_EXPORT: &[(&str, &str, &str)] = &[
        (
            "payment_batches",
            "pain001_xml",
            "fichier pain.001 gardé au premier téléchargement (Story 89-1, M-1) : un ordre de paiement, que le CSV ne doit jamais porter (décision de la fiche, B2-P2 MEDIUM-3) ; la date du premier téléchargement est exportée",
        ),
        (
            "payment_batches",
            "pain001_download_tracked",
            "marque technique du suivi des téléchargements (Story 89-1, M-8) : son état se lit dans `pain001_first_downloaded_at` (exporté) ; hors CSV par décision de la fiche (B2-P2 MEDIUM-3)",
        ),
        (
            "fiscal_years",
            "supplier_invoice_next_number",
            "compteur du numéro interne (Story 33-1a) : un compteur technique, comme les autres (`exports/global.rs`), que les numéros exportés rendent lisible",
        ),
        (
            "invoices",
            "pdf_storage_path",
            "chemin du PDF figé sous `KESH_DOCUMENTS_DIR` (Story 25-6-b) : dérivé de `pdf_sha256` (exporté, `{sha256}.pdf`), il ne désigne qu'un fichier du serveur — les fichiers ne sont pas dans ce CSV",
        ),
        (
            "invoices",
            "lease_rent_key",
            "colonne GÉNÉRÉE (unicité du loyer d'un bail par période, Story 80-5a) : recalculée de `lease_kind` et `lease_period_start`, exportés",
        ),
        (
            "accounts",
            "singleton_role",
            "colonne GÉNÉRÉE (unicité d'un rôle actif) : recalculée de `role` et `active`, exportés",
        ),
        (
            "vat_returns",
            "current_slot",
            "colonne GÉNÉRÉE (Story 84-1 : unicité partielle d'une version courante et d'un brouillon par période) : recalculée de `status`, exporté",
        ),
        (
            "contacts",
            "client_number_canonical",
            "forme de comparaison de `client_number` (exporté), jamais affichée",
        ),
        (
            "contacts",
            "client_number_uniq",
            "colonne GÉNÉRÉE (unicité des numéros actifs) : dérivée de `active` et de `client_number_canonical`, elle-même forme de `client_number` (exporté)",
        ),
        (
            "reconciliation_rules",
            "active_uniq",
            "colonne GÉNÉRÉE (unicité des règles actives) : dérivée de `active` et `match_value`, exportés",
        ),
        (
            "companies",
            "country",
            "code pays de la Story 5.3 que rien n'écrit (il vaut toujours son défaut, `CH`) : le pays réel est `address_country`, exporté. ⚠️ La QR-facture le lit pourtant — défaut tracé par #466",
        ),
        (
            "contacts",
            "country",
            "code pays de la Story 5.3 que rien n'écrit (il vaut toujours son défaut, `CH`) : le pays réel est `address_country`, exporté. ⚠️ La QR-facture le lit pourtant — défaut tracé par #466",
        ),
    ];
}
