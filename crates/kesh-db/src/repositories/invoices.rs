//! Repository CRUD pour `Invoice` + `InvoiceLine` (Story 5.1).
//!
//! Pattern strictement calqué sur `contacts.rs` / `products.rs` :
//! - Mutations avec audit log atomique (rollback explicite si audit échoue).
//! - Convention `details_json` : snapshot direct pour create/delete,
//!   wrapper `{before, after}` pour update.
//! - Liste paginée via deux `QueryBuilder` distincts (COUNT + SELECT).
//!
//! Spécificités factures :
//! - Relation 1-N avec `invoice_lines` (FK ON DELETE CASCADE).
//! - `total_amount` recalculé par le backend (source de vérité = lignes).
//! - `update` utilise le pattern **replace-all** sur les lignes (DELETE
//!   puis INSERT, dans la même transaction).
//! - `update` charge l'entité initiale avec `SELECT ... FOR UPDATE` depuis
//!   KF-020 (closes #49) — divergence intentionnelle du pattern optimiste de
//!   `products.rs` car l'`update` invoice traverse un check no-op (`is_no_op_change`)
//!   qui pouvait fuiter un snapshot stale d'une tx parallèle (race KF-004
//!   résiduelle). `delete` utilise aussi `SELECT … FOR UPDATE` pour garantir
//!   l'atomicité snapshot + check statut + DELETE. Détails du lock-ordering
//!   d'`update()` dans son docblock fonction.
//! - la facture d'un bail (Story 80-5a) ne naît que de [`create_for_lease`], et son
//!   brouillon ne change que par le montant et la désignation de ses lignes.

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::QueryBuilder;
use sqlx::mysql::MySqlPool;
use sqlx::{MySql, Transaction};

use kesh_core::accounting::VatRounding;
use kesh_core::accounting::piece_externe::{ComparaisonExterne, comparer};
use kesh_core::accounting::pied::{ArrondiPied, LignePied, Pied, pied};
use kesh_core::invoice_format;
use kesh_core::listing::SortDirection;

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::invoice::{
    ExternalOriginal, Invoice, InvoiceLine, InvoiceUpdate, NewInvoice, NewInvoiceLine, PdfOrigin,
};
use crate::entities::lease::{LeaseKind, LeaseLineNature};
use crate::errors::{
    DbError, LeaseRefusal, NumberedDocument, RefusDePeriode, UnvalidationBlocker, map_db_error,
};
use crate::repositories::audit_log;
use crate::repositories::buildings::conclude;
use crate::repositories::company_invoice_settings::{DesignatedRole, GeneratedLines};
use crate::repositories::invoice_settlements::{
    INVOICE_AMOUNT_DUE_DERIVED_SQL, INVOICE_AMOUNT_SETTLED_DERIVED_SQL, amount_due_derived_joins,
};
use crate::repositories::journal_entries;
use crate::repositories::lease_invoices;
use crate::util::search::{escape_boolean_ft, escape_like};

/// Colonnes de `invoice_lines`, dans l'ordre des champs de [`InvoiceLine`].
// pub(crate) : réutilisé par `repositories::credit_notes` (snapshot des lignes
// de la facture d'origine) — une seule liste de colonnes à maintenir. Story
// 16-1a : la duplication précédente est ce qui rendait l'ajout d'une colonne
// silencieusement incomplet (échec `query_as` au runtime, pas à la compilation).
//
// Story 49-1a : la forme préfixée de l'export (`il.`) était une seconde liste en
// dur ; la macro les tire toutes deux d'une seule énumération.
macro_rules! invoice_line_columns {
    ($p:literal) => {
        concat!(
            $p,
            "id, ",
            $p,
            "invoice_id, ",
            $p,
            "position, ",
            $p,
            "description, ",
            $p,
            "quantity, ",
            $p,
            "unit_price, ",
            $p,
            "vat_rate, ",
            $p,
            "line_total, ",
            $p,
            "revenue_account_id, ",
            $p,
            "line_type, ",
            $p,
            "vat_code_id, ",
            $p,
            "price_type, ",
            $p,
            "lease_nature, ",
            $p,
            "created_at"
        )
    };
}
pub(crate) const LINE_COLUMNS: &str = invoice_line_columns!("");

/// Les colonnes de [`Invoice`], dans l'ordre de l'entité — **la seule liste**
/// (Story 25-6-b, #387). Elles étaient énumérées en dur à quatre endroits, et
/// un oubli échouait à l'exécution (`FromRow`), jamais à la compilation. Macro
/// et non `const` : `concat!` n'accepte que des littéraux, et les requêtes
/// constantes s'y composent.
macro_rules! invoice_columns {
    () => {
        "id, company_id, contact_id, invoice_number, status, date, due_date, payment_terms, \
         total_amount, rounding_amount, journal_entry_id, paid_at, emailed_at, emailed_to, project_id, \
         dunning_paused_at, dunning_paused_note, pdf_storage_path, pdf_sha256, pdf_frozen_at, \
         pdf_language, pdf_origin, external_request_sha256, external_total, external_vat_total, \
         external_payment_reference, vat_rounding, supply_country, customer_vat_number, reverse_charge, \
         lease_id, lease_kind, lease_period_start, lease_period_end, version, created_at, updated_at"
    };
}

/// [`invoice_columns!`] en `const`, pour les requêtes composées par `format!`.
pub(crate) const INVOICE_COLUMNS: &str = invoice_columns!();

/// Toujours scopé par `company_id` (anti-IDOR multi-tenant).
// pub(crate) : réutilisé par `repositories::credit_notes` (lock de la
// facture d'origine) — une seule liste de colonnes à maintenir.
pub(crate) const FIND_INVOICE_SCOPED_SQL: &str = concat!(
    "SELECT ",
    invoice_columns!(),
    " FROM invoices WHERE id = ? AND company_id = ?"
);

/// Snapshot JSON d'une facture (entête + lignes) pour l'audit log.
fn invoice_snapshot_json(inv: &Invoice, lines: &[InvoiceLine]) -> serde_json::Value {
    let lines_json: Vec<serde_json::Value> = lines
        .iter()
        .map(|l| {
            serde_json::json!({
                "id": l.id,
                "position": l.position,
                "description": l.description,
                "quantity": l.quantity.to_string(),
                "unitPrice": l.unit_price.to_string(),
                "vatRate": l.vat_rate.to_string(),
                "lineTotal": l.line_total.to_string(),
                // Story 16-1a : compte de produit de la ligne. `null` sur un
                // brouillon (repli sur le défaut société) ; toujours renseigné
                // dans le snapshot « after » d'une validation, la
                // matérialisation de D2 précédant l'audit — sauf sur une ligne
                // non chiffrée, qui n'a jamais de compte (Story 49-1a).
                "revenueAccountId": l.revenue_account_id,
                // Story 49-1a (AC7) : le type figure au « before » et à l'« after ».
                "lineType": l.line_type.as_str(),
                // Story 85-2 : le code TVA et le type du prix de la ligne.
                "vatCodeId": l.vat_code_id,
                "priceType": l.price_type.as_str(),
                // Story 80-5a : la nature de la ligne d'une facture de bail.
                "leaseNature": l.lease_nature,
            })
        })
        .collect();
    let mut snapshot = serde_json::json!({
        "id": inv.id,
        "companyId": inv.company_id,
        "contactId": inv.contact_id,
        "invoiceNumber": inv.invoice_number,
        "status": inv.status,
        "date": inv.date.to_string(),
        "dueDate": inv.due_date.map(|d| d.to_string()),
        "paymentTerms": inv.payment_terms,
        "totalAmount": inv.total_amount.to_string(),
        // P14 (review pass 3 A) : format RFC3339 pour round-trip ISO-8601
        // standard (parseurs externes compatibles). `paid_at` est stocké en
        // UTC naïf ; l'on affiche donc le suffixe 'Z' sans conversion.
        "paidAt": inv.paid_at.map(|dt| dt.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()),
        // P14 (review pass 3 A) : journal_entry_id tracé en audit pour
        // permettre de détecter une rupture du lien JE lors d'un mark_as_paid.
        "journalEntryId": inv.journal_entry_id,
        // Story 25-6-b (#387) : l'empreinte du PDF figé. Au snapshot « avant »
        // d'une dévalidation, c'est la trace du document détaché (AC 5).
        "pdfSha256": inv.pdf_sha256,
        // Story 115-1 : un PDF d'origine reste après la dévalidation, celui de
        // Kesh se détache. L'origine dit lequel des deux s'est produit.
        "pdfOrigin": inv.pdf_origin.as_str(),
        // Story 85-2 : la règle d'arrondi figée, le pays et le numéro TVA du
        // client figés à la validation (85-4a).
        "vatRounding": inv.vat_rounding.as_str(),
        "supplyCountry": inv.supply_country,
        "customerVatNumber": inv.customer_vat_number,
        // Story 85-6b1 : la case d'autoliquidation (`null`, `true`, `false`).
        "reverseCharge": inv.reverse_charge,
        // Story 80-5a : le bail, le genre et la période (`null` hors d'un bail).
        "leaseId": inv.lease_id,
        "leaseKind": inv.lease_kind,
        "leasePeriodStart": inv.lease_period_start,
        "leasePeriodEnd": inv.lease_period_end,
        "version": inv.version,
        "lines": lines_json,
    });
    // Story 115-3b : l'original d'une facture émise ailleurs, absent des autres.
    if let (Some(sha256), Some(total), Some(vat_total)) = (
        &inv.external_request_sha256,
        inv.external_total,
        inv.external_vat_total,
    ) {
        snapshot["external"] = serde_json::json!({
            "requestSha256": sha256,
            "totalInclVat": total.to_string(),
            "vatTotal": vat_total.to_string(),
            "paymentReference": inv.external_payment_reference,
        });
    }
    snapshot
}

/// Colonne de tri pour la liste des factures (whitelist anti-injection).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InvoiceSortBy {
    #[default]
    Date,
    DueDate,
    /// Le HT comptable (`i.total_amount`) — gardé pour les clients de l'API et
    /// l'outil MCP ; les écrans trient sur [`Self::TotalTtc`].
    TotalAmount,
    /// Le total TVA comprise, arrondi figé compris (Story 90-1, #1874) : le
    /// montant que montrent la liste des factures et l'Échéancier.
    /// **Prérequis** : les tables dérivées d'`amount_due_derived_joins()` (`lt`)
    /// dans la requête — c'est le cas de [`list_by_company_paginated`] et de
    /// [`list_for_export`].
    TotalTtc,
    ContactName,
    CreatedAt,
}

impl InvoiceSortBy {
    /// Colonne SQL qualifiée (compatible JOIN), ou expression pour `TotalTtc`.
    /// Jamais NULL pour `TotalTtc` (`COALESCE` + `rounding_amount NOT NULL`) :
    /// le `IS NULL` d'en-tête du tri reste valide, et sans effet.
    pub fn as_sql_column(&self) -> &'static str {
        match self {
            Self::Date => "i.date",
            Self::DueDate => "i.due_date",
            Self::TotalAmount => "i.total_amount",
            Self::TotalTtc => INVOICE_TTC_DERIVED_SQL,
            Self::ContactName => "c.name",
            Self::CreatedAt => "i.created_at",
        }
    }
}

/// Filtre dérivé « statut de paiement » — non stocké en DB.
///
/// Toujours combiné avec `status = 'validated'` côté handler échéancier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PaymentStatusFilter {
    #[default]
    All,
    Paid,
    Unpaid,
    Overdue,
}

/// Filtre « rappels suspendus » (Story 21-6a, D10) — dérivé de
/// `invoices.dunning_paused_at`, non stocké.
///
/// `All` est le défaut et un **no-op délibéré** : `push_where_clauses` est
/// partagé par la liste, son COUNT et l'export CSV, et les items de
/// l'échéancier passent par `list_by_company_paginated`. Un défaut filtrant
/// ferait disparaître les factures suspendues de l'échéancier — soit
/// exactement le défaut D10 que cette story ferme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PausedFilter {
    #[default]
    All,
    Paused,
    NotPaused,
}

/// **Source unique** de la formule SQL du TTC d'UNE ligne (facture ou avoir) —
/// Story 25-4-a (#455). Rend un **littéral** (`concat!`), pour que les
/// constantes qui la composent restent des `&'static str`.
///
/// `$p` est le préfixe de colonne : `"l."`, `"cl."`, ou `""` dans une table
/// dérivée sans alias. Arrondi **par ligne**, half-away-from-zero : miroir de
/// `kesh_core::accounting::vat::line_vat_amount` — la forme des pièces
/// `per_line` seulement (Story 85-3) ; une pièce `per_rate` passe par
/// [`tva_par_taux_sql!`], le choix étant fait par [`line_ttc_selon_regle_sql!`].
///
/// ⛔ Ne pas recopier la formule à la main : la TVA de l'avoir a été soustraite
/// au HT pendant des mois (#455) parce que la grandeur « avoir » n'empruntait
/// pas cette formule-ci.
macro_rules! line_ttc_sql {
    ($p:literal) => {
        concat!(
            $p,
            "line_total + ROUND(",
            $p,
            "line_total * ",
            $p,
            "vat_rate / 100, 2)"
        )
    };
}
pub(crate) use line_ttc_sql;

/// Story 85-3 (AC-7) — le prédicat « même groupe de TVA » de la ligne `$l` :
/// même pièce (`$fk`), même taux. **Point d'insertion unique** du prédicat de type
/// de ligne : la story 8.3 de l'Epic 88 (88-3a) y ajoute la restriction aux lignes
/// `net` (sous-groupe arrondi à part, C-3-12) et fait valoir `line_total` pour une
/// ligne `gross`, sans réécrire le calcul par taux. Tant que 8.3 n'est pas livrée,
/// aucune ligne `gross` n'existe (aucune route n'expose `priceType` ; le refus
/// nommé viendra avec le champ, story 85-4a) : l'expression les traite comme `net`.
macro_rules! meme_groupe_tva_sql {
    ($m:literal, $l:literal, $fk:literal) => {
        concat!(
            $m,
            ".",
            $fk,
            " = ",
            $l,
            ".",
            $fk,
            " AND ",
            $m,
            ".vat_rate = ",
            $l,
            ".vat_rate"
        )
    };
}

/// Story 85-3 (AC-6, forme (c)) — le **terme de TVA par taux** d'une ligne `$l`
/// d'une pièce `per_rate` : la TVA du taux, `ROUND(Σ line_total du taux × taux /
/// 100, 2)`, portée par la **première** ligne du taux (plus petit `id`), zéro sur
/// les autres. Chaque sous-requête est une recherche d'index sur la clé de la
/// pièce ; la seule référence extérieure est celle de leur `WHERE` (MariaDB 10.11
/// n'accepte pas de référence extérieure dans une table dérivée). **Écrit à un seul
/// endroit** : les six formes (factures et avoirs, scalaires et jointes) passent par
/// [`line_ttc_selon_regle_sql!`]. Miroir de `kesh_core::accounting::pied::pied`
/// (`PerRate`), tenu égal par `tests/invoice_ttc_parity.rs`.
macro_rules! tva_par_taux_sql {
    ($table:literal, $l:literal, $fk:literal) => {
        concat!(
            "CASE WHEN ",
            $l,
            ".id = (SELECT MIN(m.id) FROM ",
            $table,
            " m WHERE ",
            $crate::repositories::invoices::meme_groupe_tva_sql!("m", $l, $fk),
            ") THEN ROUND((SELECT SUM(n.line_total) FROM ",
            $table,
            " n WHERE ",
            $crate::repositories::invoices::meme_groupe_tva_sql!("n", $l, $fk),
            ") * ",
            $l,
            ".vat_rate / 100, 2) ELSE 0 END"
        )
    };
}
pub(crate) use meme_groupe_tva_sql;
pub(crate) use tva_par_taux_sql;

/// Story 85-3 (AC-6) — le TTC d'une ligne **selon la règle de sa pièce**
/// (`$regle`, colonne `vat_rounding` de l'en-tête) : `per_rate` → montant plus
/// [`tva_par_taux_sql!`] ; sinon (`per_line`, pièces d'avant l'Epic 85) →
/// [`line_ttc_sql!`], la forme d'avant, au centime près la même. `$lp` est le
/// préfixe de colonne de la ligne (`"l."`), `$l` son alias (`"l"`).
macro_rules! line_ttc_selon_regle_sql {
    ($regle:literal, $table:literal, $l:literal, $lp:literal, $fk:literal) => {
        concat!(
            "CASE WHEN ",
            $regle,
            " = 'per_rate' THEN ",
            $lp,
            "line_total + ",
            $crate::repositories::invoices::tva_par_taux_sql!($table, $l, $fk),
            " ELSE ",
            $crate::repositories::invoices::line_ttc_sql!($lp),
            " END"
        )
    };
}
pub(crate) use line_ttc_selon_regle_sql;

/// Forme **scalaire par facture** du TTC canonique (#246, Story 21-2a) —
/// sous-requête corrélée. **Prérequis : alias `i` sur `invoices`.**
///
/// Miroir SQL exact du pied (`kesh_core::accounting::pied::pied`), **selon la
/// règle de la pièce** (Story 85-3) : `per_line` → TVA arrondie par ligne
/// (`ROUND(x, 2)` MariaDB sur DECIMAL = half-away-from-zero =
/// `MidpointAwayFromZero` de `line_vat_amount`) ; `per_rate` → TVA arrondie une
/// fois par taux ([`tva_par_taux_sql!`]). Asservie au pied par le test de parité.
///
/// `pub` (PAS `pub(crate)`) : consommée par `repositories::reconciliation`
/// (21-2b) et par `kesh-report` (balance âgée 21-7) — source de vérité unique.
///
/// ⛔ **Arrondi figé compris** (Story 25-4-c4-a, #494) : `+ i.rounding_amount`,
/// l'écart à 5 centimes posé à la validation (0 pour une pièce émise sans
/// arrondi ou un brouillon).
pub const INVOICE_TTC_SUBQUERY_SQL: &str = concat!(
    "((SELECT COALESCE(SUM(",
    line_ttc_selon_regle_sql!("i.vat_rounding", "invoice_lines", "l", "l.", "invoice_id"),
    "), 0) FROM invoice_lines l WHERE l.invoice_id = i.id) + i.rounding_amount)"
);

/// Forme **agrégat multi-factures** du TTC canonique (#246) — table dérivée à
/// joindre (alias `lt`), puis `SUM(COALESCE(lt.ttc, 0))` côté requête externe.
/// **Prérequis : alias `i` sur `invoices`.**
///
/// Choix de la table dérivée plutôt que la corrélée dans le `SUM()` externe :
/// raison de **performance** (la corrélée serait ré-évaluée par ligne et par
/// `CASE`), pas un interdit SQL (MariaDB accepte les deux — vérifié).
///
/// Story 85-3 : la dérivée ne voit pas l'alias `i` ; elle joint l'en-tête (`h`)
/// pour lire la règle de chaque pièce, et `lt.ttc` reste le TTC de la règle.
pub const INVOICE_TTC_DERIVED_JOIN_SQL: &str = concat!(
    "LEFT JOIN (SELECT l.invoice_id, SUM(",
    line_ttc_selon_regle_sql!("h.vat_rounding", "invoice_lines", "l", "l.", "invoice_id"),
    ") AS ttc FROM invoice_lines l INNER JOIN invoices h ON h.id = l.invoice_id \
     GROUP BY l.invoice_id) lt ON lt.invoice_id = i.id"
);

/// Le TTC d'une ligne de liste, sur la table dérivée de
/// [`INVOICE_TTC_DERIVED_JOIN_SQL`], **arrondi figé compris** (Story 25-4-c4-a) :
/// la table dérivée somme les lignes par facture, selon la règle de la pièce (elle
/// joint l'en-tête `h` pour la lire, Story 85-3) ; l'arrondi de l'en-tête s'ajoute
/// **hors** de cette somme, qui le compterait une fois par ligne.
/// ⛔ Toute projection `total_ttc` d'une liste passe par ici, jamais par
/// `lt.ttc` nu.
pub const INVOICE_TTC_DERIVED_SQL: &str = "(COALESCE(lt.ttc, 0) + i.rounding_amount)";

/// Le prédicat **« facture ouverte »** d'une créance client : validée et non
/// payée (Story 72-1, #2083, D2). **Prérequis : alias `i` sur `invoices`.**
///
/// Écrit une fois, lu par les trois lectures qui calculent un solde par client :
/// la balance âgée (`kesh_report::aged_receivables`), la liste des factures
/// ouvertes du compte client ([`super::customer_accounts::open_invoices`]) et
/// l'échéancier ([`due_dates_summary`]) — si bien que le solde du compte, la
/// ligne de la balance âgée et le total de l'échéancier ne peuvent pas diverger
/// sur ce qu'est une facture ouverte.
///
/// **Sites laissés en l'état** (inventaire clos, fiche 72-1, D2) : les filtres
/// « non payées » et « en retard » de la liste des factures (même texte), et les
/// prédicats de l'éligibilité au rappel et des candidates du rapprochement, qui
/// ajoutent leurs propres conditions et ne calculent aucun solde par client. Un
/// `grep "paid_at IS NULL"` les retrouve.
pub const OPEN_RECEIVABLE_INVOICE_SQL: &str = "i.status = 'validated' AND i.paid_at IS NULL";

/// TTC canonique d'UNE facture (#246) via la forme scalaire — pour les
/// call-sites qui n'ont pas les lignes chargées (ex. re-score de la
/// réconciliation, 21-2b). Générique sur l'executor (utilisable en tx).
/// Renvoie 0 pour une facture sans lignes ; `NotFound` si l'id n'existe pas.
pub async fn total_ttc<'e, E>(executor: E, invoice_id: i64) -> Result<Decimal, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar::<_, Decimal>(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_TTC_SUBQUERY_SQL} FROM invoices i WHERE i.id = ?"
    )))
    .bind(invoice_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

// ---------------------------------------------------------------------------
// Story 85-3 — le pied d'une facture ou d'un avoir, lu par tous les consommateurs
// ---------------------------------------------------------------------------

/// Une ligne de facture telle que le pied la lit (`kesh_core::accounting::pied`) :
/// montant, taux, code, compte de produit tel que porté par la ligne (`None` =
/// compte par défaut, que seul le générateur d'écriture résout), type du prix.
pub fn ligne_pied_de_facture(l: &InvoiceLine) -> LignePied {
    LignePied {
        montant: l.line_total,
        taux: l.vat_rate,
        code_id: l.vat_code_id,
        compte_id: l.revenue_account_id,
        type_prix: l.price_type,
    }
}

/// Une ligne d'avoir telle que le pied la lit.
pub fn ligne_pied_d_avoir(l: &crate::entities::CreditNoteLine) -> LignePied {
    LignePied {
        montant: l.line_total,
        taux: l.vat_rate,
        code_id: l.vat_code_id,
        compte_id: l.revenue_account_id,
        type_prix: l.price_type,
    }
}

/// Le pied de lignes déjà converties, refus du calcul en erreur interne (500) :
/// aucune route n'écrit encore de ligne `gross` (`priceType` n'est pas exposé ;
/// le refus nommé viendra avec le champ, story 85-4a, C-0-7) et une répartition
/// incohérente ne se produit pas sur des montants de base (AC-4). Une ligne
/// `gross` en base ferait répondre en 500 la validation, l'avoir, mais aussi le
/// détail de la pièce, son PDF et l'e-mail, jusqu'à la story 8.3 (C-3-27).
pub fn pied_des_lignes(
    lignes: &[LignePied],
    regle: VatRounding,
    arrondi: ArrondiPied,
) -> Result<Pied, DbError> {
    pied(lignes, regle, arrondi).map_err(|e| DbError::Invariant(format!("pied de document : {e}")))
}

/// Le pied d'une facture, **selon sa règle** (`vat_rounding`) : arrondi figé
/// (`rounding_amount`, zéro pour un brouillon). Le total à payer de la QR, du
/// PDF, de l'e-mail et du détail (Story 85-3, AC-8).
pub fn pied_de_facture(invoice: &Invoice, lines: &[InvoiceLine]) -> Result<Pied, DbError> {
    pied_des_lignes(
        &lines.iter().map(ligne_pied_de_facture).collect::<Vec<_>>(),
        invoice.vat_rounding,
        ArrondiPied::Fige(invoice.rounding_amount),
    )
}

/// Les montants de l'original d'une facture **créée comme émise ailleurs** (Story
/// 115-3b), comparés au brut de ses lignes : la création, la validation et la
/// lecture passent toutes ici. `None` pour une facture de Kesh.
pub fn comparaison_externe(
    invoice: &Invoice,
    lines: &[InvoiceLine],
) -> Result<Option<ComparaisonExterne>, DbError> {
    let (Some(total), Some(tva)) = (invoice.external_total, invoice.external_vat_total) else {
        return Ok(None);
    };
    let pied = pied_des_lignes(
        &lines.iter().map(ligne_pied_de_facture).collect::<Vec<_>>(),
        invoice.vat_rounding,
        ArrondiPied::Fige(Decimal::ZERO),
    )?;
    let taxees = lines
        .iter()
        .filter(|l| l.line_total > Decimal::ZERO && l.vat_rate > Decimal::ZERO)
        .count();
    Ok(Some(comparer(&pied, taxees, total, tva)))
}

/// La comparaison si ses écarts sont admis, sinon le refus.
fn exiger_les_ecarts_admis(c: &ComparaisonExterne) -> Result<(), DbError> {
    if c.refus.is_some() {
        return Err(DbError::InvoiceExternalMismatch(c.clone()));
    }
    Ok(())
}

/// L'avertissement d'un écart de TVA admis : l'écriture porte la TVA de Kesh.
fn avertissement_tva_externe(c: &ComparaisonExterne) -> Option<serde_json::Value> {
    (!c.ecart_tva().is_zero()).then(|| {
        serde_json::json!({
            "code": "INVOICE_EXTERNAL_VAT_DIFFERENCE",
            "details": {
                "vatTotal": kesh_core::types::format_two_decimals(c.tva_originale),
                "computedVat": kesh_core::types::format_two_decimals(c.tva_calculee),
            },
        })
    })
}

/// Le pied d'un avoir, selon sa règle (recopiée de sa facture, C-0-6) et son
/// arrondi recopié (AC-13).
pub fn pied_d_avoir(
    cn: &crate::entities::CreditNote,
    lines: &[crate::entities::CreditNoteLine],
) -> Result<Pied, DbError> {
    pied_des_lignes(
        &lines.iter().map(ligne_pied_d_avoir).collect::<Vec<_>>(),
        cn.vat_rounding,
        ArrondiPied::Fige(cn.rounding_amount),
    )
}

/// Paramètres de recherche, tri et pagination.
#[derive(Debug, Clone, Default)]
pub struct InvoiceListQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub contact_id: Option<i64>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    /// Filtre échéancier (dérivé de `paid_at` + `due_date`, Story 5.4).
    pub payment_status: Option<PaymentStatusFilter>,
    /// Plafond `due_date <= ?` (Story 5.4).
    pub due_before: Option<NaiveDate>,
    /// Filtre « rappels suspendus » (Story 21-6a). `None`/`All` = no-op.
    pub paused: Option<PausedFilter>,
    pub sort_by: InvoiceSortBy,
    pub sort_direction: SortDirection,
    pub limit: i64,
    pub offset: i64,
}

/// Projection légère (liste) : entête + `contact_name` via JOIN,
/// sans les lignes (optimisation liste paginée).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceListItem {
    pub id: i64,
    pub company_id: i64,
    pub contact_id: i64,
    pub contact_name: String,
    pub invoice_number: Option<String>,
    pub status: String,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    pub total_amount: Decimal,
    /// TTC canonique (#246) — colonne SQL calculée (table dérivée `lt` depuis
    /// la Story 25-4-b1 ; `invoice_ttc_parity.rs` la tient égale à la forme
    /// corrélée), la projection ne charge pas les lignes.
    pub total_ttc: Decimal,
    /// Story 25-4-b1 (#416) — total déjà réglé, forme jointe.
    pub amount_settled: Decimal,
    /// Story 25-4-b1 (#416) — **reste dû** : TTC − avoir émis − Σ règlements,
    /// forme jointe (`INVOICE_AMOUNT_DUE_DERIVED_SQL`). Peut être négatif
    /// (trop-perçu hérité) : jamais écrêté.
    pub amount_due: Decimal,
    pub paid_at: Option<NaiveDateTime>,
    /// Story 21-6a (D10) — suspension des rappels, exposée en liste (badge).
    ///
    /// ⚠️ **Tout ajout de champ ici doit être projeté par les DEUX SELECT qui
    /// désérialisent vers `InvoiceListItem`** — `list_by_company_paginated` et
    /// `list_for_export` — dont les listes de colonnes sont des littéraux
    /// **dupliqués** (pas une constante partagée, contrairement à
    /// `FIND_INVOICE_SCOPED_SQL`). Un oubli échoue au **runtime**
    /// (`ColumnNotFound`), pas à la compilation : c'est la régression qu'a
    /// payée la Story 21-5a sur le struct `Invoice`.
    pub dunning_paused_at: Option<NaiveDateTime>,
    pub dunning_paused_note: Option<String>,
    /// Story 115-3b — créée comme émise ailleurs. `pdf_origin` ne le dit pas : une
    /// facture de Kesh peut avoir reçu son original.
    pub created_as_external: bool,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug)]
pub struct InvoiceListResult {
    pub items: Vec<InvoiceListItem>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

/// Les clauses `WHERE` de la liste et de l'export. `aujourd_hui` borne le
/// filtre « échues » (`due_date < aujourd_hui`) : la date du jour de Zurich,
/// lue **une fois** par l'appelant (Story 35-5b, #929), liée par `push_bind`.
fn push_where_clauses(
    qb: &mut QueryBuilder<sqlx::MySql>,
    company_id: i64,
    query: &InvoiceListQuery,
    aujourd_hui: NaiveDate,
) {
    qb.push(" WHERE i.company_id = ");
    qb.push_bind(company_id);

    // N3 (review pass 3 B) : un filtre `payment_status` non-`All` impose
    // implicitement `status='validated'`. Si le caller passe aussi
    // `query.status = Some("draft"|"cancelled")`, la combinaison est
    // contradictoire et produirait une liste vide silencieuse. On émet
    // alors la garde `status='validated'` cohérente avec la sémantique
    // « payment_status l'emporte » et on ignore le `query.status` incohérent
    // (le caller a clairement voulu filtrer par statut de paiement).
    let payment_status_active = matches!(
        query.payment_status.unwrap_or_default(),
        PaymentStatusFilter::Paid | PaymentStatusFilter::Unpaid | PaymentStatusFilter::Overdue,
    );
    if let Some(ref status) = query.status
        && (!payment_status_active || status == "validated")
    {
        qb.push(" AND i.status = ");
        qb.push_bind(status.clone());
    }
    // sinon : ignoré silencieusement — la garde `status='validated'`
    // sera émise par le bloc `payment_status` ci-dessous.

    if let Some(cid) = query.contact_id {
        qb.push(" AND i.contact_id = ");
        qb.push_bind(cid);
    }

    if let Some(df) = query.date_from {
        qb.push(" AND i.date >= ");
        qb.push_bind(df);
    }

    if let Some(dt) = query.date_to {
        qb.push(" AND i.date <= ");
        qb.push_bind(dt);
    }

    // `due_before` : borne haute inclusive (`<=`), cohérente avec `date_to`.
    // Le nom historique « before » est conservé pour compatibilité API externe
    // (queryParam `dueBefore`) ; la sémantique est bien « jusqu'à et y compris ».
    if let Some(db) = query.due_before {
        qb.push(" AND i.due_date <= ");
        qb.push_bind(db);
    }

    // Story 5.4 — filtre dérivé du paid_at / due_date. La date du jour est
    // celle de Zurich, passée par l'appelant et liée (Story 35-5b, #929) :
    // le SQL ne lit plus l'horloge du serveur de base.
    //
    // P1 (review pass 1) : tout filtre de paiement non-All implique
    // `status='validated'` (une facture draft/cancelled n'a pas de sémantique
    // de paiement). Enforcé ici côté repository en défense en profondeur,
    // indépendamment du `query.status` passé par le caller.
    match query.payment_status.unwrap_or_default() {
        PaymentStatusFilter::All => {}
        PaymentStatusFilter::Paid => {
            qb.push(" AND i.status = 'validated' AND i.paid_at IS NOT NULL");
        }
        PaymentStatusFilter::Unpaid => {
            qb.push(" AND i.status = 'validated' AND i.paid_at IS NULL");
        }
        PaymentStatusFilter::Overdue => {
            // E6 (review pass 2) : `due_date IS NULL` → NULL < aujourd'hui = NULL
            // → filtre false → la facture n'est jamais comptée comme overdue.
            // Comportement intentionnel : une facture sans échéance explicite
            // ne peut pas être « en retard ». Le défaut `due_date = invoice.date`
            // posé par le handler `create_invoice` (Story 5.2) garantit que ce
            // cas ne se produit pas en pratique pour les factures créées via
            // Kesh ; une éventuelle `due_date` NULL provient de données legacy.
            qb.push(" AND i.status = 'validated' AND i.paid_at IS NULL AND i.due_date < ");
            qb.push_bind(aujourd_hui);
        }
    }

    // Story 21-6a (D10) — filtre « rappels suspendus ». SQL littéral (aucune
    // valeur utilisateur → pas de `push_bind`), calqué sur `payment_status`.
    //
    // `All` (défaut) est un no-op : ce helper sert AUSSI l'export CSV et les
    // items de l'échéancier (`list_due_dates_handler` appelle
    // `list_by_company_paginated`). Une facture suspendue doit y rester
    // visible — elle ne sort QUE de la liste « à rappeler »
    // (`dunning_eligibility`). Verrouillé par un test e2e dédié.
    match query.paused.unwrap_or_default() {
        PausedFilter::All => {}
        PausedFilter::Paused => {
            qb.push(" AND i.dunning_paused_at IS NOT NULL");
        }
        PausedFilter::NotPaused => {
            qb.push(" AND i.dunning_paused_at IS NULL");
        }
    }

    if let Some(ref search) = query.search {
        let trimmed = search.trim();
        if !trimmed.is_empty() {
            // Story 7-4 / KF-005 : `c.name` migré vers FULLTEXT BOOLEAN
            // MODE (bénéficie de l'index `ft_contacts_name`).
            // `invoice_number` et `payment_terms` restent LIKE (formats
            // structurés courts, peu volumineux).
            let escaped = escape_boolean_ft(trimmed);
            let like_pattern = format!("%{}%", escape_like(trimmed));
            if escaped.is_empty() {
                qb.push(" AND (COALESCE(i.invoice_number, '') LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR COALESCE(i.payment_terms, '') LIKE ");
                qb.push_bind(like_pattern);
                qb.push(" ESCAPE '\\\\')");
            } else {
                let bool_query = format!("{escaped}*");
                qb.push(" AND (MATCH(c.name) AGAINST(");
                qb.push_bind(bool_query);
                qb.push(" IN BOOLEAN MODE) OR COALESCE(i.invoice_number, '') LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR COALESCE(i.payment_terms, '') LIKE ");
                qb.push_bind(like_pattern);
                qb.push(" ESCAPE '\\\\')");
            }
        }
    }
}

/// Recalcule `line_total` à partir de (quantity × unit_price), arrondi à 4 décimales.
fn compute_line_total(qty: Decimal, unit_price: Decimal) -> Decimal {
    (qty * unit_price).round_dp(4)
}

/// `line_total` d'une ligne à créer : `quantity × unit_price` pour une ligne
/// chiffrée, **zéro** pour un commentaire ou un titre (Story 49-1a, AC6).
fn new_line_total(l: &NewInvoiceLine) -> Decimal {
    if l.line_type.is_priced() {
        compute_line_total(l.quantity, l.unit_price)
    } else {
        Decimal::ZERO
    }
}

/// Somme les `line_total` d'un ensemble de `NewInvoiceLine` — des seules
/// lignes chiffrées (Story 49-1a : une ligne non chiffrée vaut zéro) : le net
/// qu'écrit `invoices.total_amount`, annoncé aussi par l'état du mois des loyers.
pub fn compute_total(lines: &[NewInvoiceLine]) -> Decimal {
    lines
        .iter()
        .filter(|l| l.line_type.is_priced())
        .fold(Decimal::ZERO, |acc, l| acc + new_line_total(l))
}

/// Story 49-1a (D10) : une ligne `comment` ou `heading` porte des valeurs
/// **neutres** — quantité, prix unitaire et taux à zéro, aucun compte. Le dépôt
/// refuse toute autre forme par `DbError::Invariant` au lieu de la normaliser en
/// silence : le gestionnaire HTTP a déjà pré-validé (comme pour une liste vide),
/// une ligne non neutre ici est une erreur de l'appelant. Le rang cité est
/// `idx + 1`, celui de la liste entière, tous types confondus (D11).
fn ensure_unpriced_lines_are_neutral(lines: &[NewInvoiceLine]) -> Result<(), DbError> {
    for (idx, l) in lines.iter().enumerate() {
        if l.line_type.is_priced() {
            continue;
        }
        let neutral = l.quantity.is_zero()
            && l.unit_price.is_zero()
            && l.vat_rate.is_zero()
            && l.revenue_account_id.is_none();
        if !neutral {
            return Err(DbError::Invariant(format!(
                "ligne {} : une ligne de type {} ne porte ni quantité, ni prix, ni taux, ni compte",
                idx + 1,
                l.line_type
            )));
        }
    }
    Ok(())
}

/// Insère les lignes d'une facture dans la transaction ; `natures`, vide hors d'une
/// facture de bail (Story 80-5a), se lit au rang de la ligne.
async fn insert_lines(
    tx: &mut Transaction<'_, MySql>,
    invoice_id: i64,
    lines: &[NewInvoiceLine],
    natures: &[Option<LeaseLineNature>],
) -> Result<Vec<InvoiceLine>, DbError> {
    ensure_unpriced_lines_are_neutral(lines)?;
    let mut out = Vec::with_capacity(lines.len());
    for (idx, l) in lines.iter().enumerate() {
        let line_total = new_line_total(l);
        let res = sqlx::query(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, \
             unit_price, vat_rate, line_total, revenue_account_id, line_type, vat_code_id, \
             price_type, lease_nature) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(invoice_id)
        .bind(idx as i32)
        .bind(&l.description)
        .bind(l.quantity)
        .bind(l.unit_price)
        .bind(l.vat_rate)
        .bind(line_total)
        // Story 16-1a : `None` est persisté tel quel (liaison tardive D2) —
        // la matérialisation du compte effectif a lieu à la validation, pas ici.
        .bind(l.revenue_account_id)
        .bind(l.line_type)
        // Story 85-2 : code et type du prix, écrits tels que portés (aucune
        // règle au dépôt).
        .bind(l.vat_code_id)
        .bind(l.price_type.as_str())
        .bind(natures.get(idx).copied().flatten())
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;

        let id = i64::try_from(res.last_insert_id())
            .map_err(|_| DbError::Invariant("last_insert_id dépasse i64::MAX".into()))?;

        let line = sqlx::query_as::<_, InvoiceLine>(sqlx::AssertSqlSafe(format!(
            "SELECT {LINE_COLUMNS} FROM invoice_lines WHERE id = ?"
        )))
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;
        out.push(line);
    }
    Ok(out)
}

/// Charge les lignes d'une facture ordonnées par position.
async fn fetch_lines(
    executor: &mut Transaction<'_, MySql>,
    invoice_id: i64,
) -> Result<Vec<InvoiceLine>, DbError> {
    sqlx::query_as::<_, InvoiceLine>(sqlx::AssertSqlSafe(format!(
        "SELECT {LINE_COLUMNS} FROM invoice_lines WHERE invoice_id = ? ORDER BY position ASC"
    )))
    .bind(invoice_id)
    .fetch_all(&mut **executor)
    .await
    .map_err(map_db_error)
}

/// Lit le compte de produit par défaut de la société, **sans verrou ni
/// création paresseuse** (Story 16-1a, D3-bis).
///
/// `create` / `update` ne lisaient jusqu'ici jamais `company_invoice_settings`.
/// L'exemption de postabilité de D3-bis en a besoin — mais **surtout pas** via
/// [`company_invoice_settings::get_or_create_default_in_tx`], qui **écrit**
/// (`INSERT IGNORE`) et prend un `SELECT … FOR UPDATE` : ce serait un verrou
/// supplémentaire dans une transaction dont l'ordre est déjà contraint
/// (`companies → projects → invoices`).
///
/// Ligne absente ou colonne `NULL` → `None` : l'exemption ne s'applique alors à
/// aucun compte, et la contrainte `postable` joue sans exception.
pub(crate) async fn read_default_revenue_account_id(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<Option<i64>, DbError> {
    let found: Option<Option<i64>> = sqlx::query_scalar(
        "SELECT default_revenue_account_id FROM company_invoice_settings WHERE company_id = ?",
    )
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(found.flatten())
}

/// Contrôle **batché** les comptes de produit référencés par les lignes d'une
/// facture (Story 16-1a — D3, D3-bis, D6). Réutilisé à la **saisie** et au
/// **posting** : un seul jeu de règles, donc pas de dérive entre les deux.
///
/// `sites` associe à chaque compte à contrôler le numéro de ligne **1-based**
/// qui le porte ; `None` désigne le compte de produit par défaut de la société
/// (AC8-bis), qu'aucune ligne ne porte.
///
/// # Pourquoi batché
///
/// Une facture peut porter jusqu'à `MAX_LINES = 200` lignes sur autant de
/// comptes distincts. Une boucle ferait jusqu'à 200 allers-retours DB par
/// création, modification **et** validation. Une seule requête `IN (…)` sur
/// les ids dédupliqués suffit — patron de [`projects::validate_taggable_in_tx`].
///
/// # Pourquoi tous les défauts d'un coup
///
/// Le message nomme **toutes** les lignes fautives, pas seulement la première :
/// quand un compte partagé est archivé, plusieurs lignes tombent ensemble, et
/// un message qui n'en nomme qu'une impose autant d'allers-retours que de
/// lignes.
///
/// # Critères
///
/// Société, `active`, `account_type = Revenue`, et `postable` — ce dernier
/// **exempté** pour le compte égal à `default_revenue_account_id` (D3-bis).
/// Sans cette exemption, une ligne qui ne précise rien se poste sans problème
/// sur un défaut non-imputable, tandis que la même ligne désignant
/// explicitement ce même compte serait rejetée : résultat comptable identique,
/// verdict opposé.
///
/// # Verrouillage
///
/// `SELECT` **sans `FOR UPDATE`**, délibérément — cf. les commentaires des sites
/// d'appel. La race d'archivage résiduelle (fenêtre de quelques ms) est la même
/// dette LOW acceptée qu'en 19-3 / 19-4.
async fn validate_line_revenue_accounts_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    sites: &[(Option<i32>, i64)],
    default_revenue_account_id: Option<i64>,
) -> Result<(), DbError> {
    use crate::entities::account::AccountType;
    use crate::errors::{RejectedRevenueAccount, RevenueAccountRejection};

    if sites.is_empty() {
        return Ok(());
    }

    let mut ids: Vec<i64> = sites.iter().map(|(_, id)| *id).collect();
    ids.sort_unstable();
    ids.dedup();

    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT id, number, active, account_type, postable FROM accounts \
         WHERE company_id = ? AND id IN ({placeholders})"
    );
    let mut q = sqlx::query_as::<_, (i64, String, bool, AccountType, bool)>(sqlx::AssertSqlSafe(
        sql.as_str(),
    ))
    .bind(company_id);
    for id in &ids {
        q = q.bind(id);
    }
    let rows = q.fetch_all(&mut **tx).await.map_err(map_db_error)?;

    let by_id: std::collections::HashMap<i64, (String, bool, AccountType, bool)> = rows
        .into_iter()
        .map(|(id, number, active, account_type, postable)| {
            (id, (number, active, account_type, postable))
        })
        .collect();

    let mut rejected: Vec<RejectedRevenueAccount> = Vec::new();
    for (line_number, account_id) in sites {
        let Some((number, active, account_type, postable)) = by_id.get(account_id) else {
            rejected.push(RejectedRevenueAccount {
                line_number: *line_number,
                account_id: *account_id,
                account_number: None,
                reason: RevenueAccountRejection::UnknownOrCrossCompany,
            });
            continue;
        };
        // Une seule raison par site — la plus bloquante d'abord. Empiler les
        // quatre n'aiderait pas : l'utilisateur corrige en choisissant un autre
        // compte, quel que soit le nombre de critères violés. L'échelle est la
        // fonction pure partagée avec la fiche de bail (Story 80-1a).
        let reason = crate::errors::revenue_account_rejection(
            *active,
            *account_type,
            *postable,
            Some(*account_id) == default_revenue_account_id,
        );
        if let Some(reason) = reason {
            rejected.push(RejectedRevenueAccount {
                line_number: *line_number,
                account_id: *account_id,
                account_number: Some(number.clone()),
                reason,
            });
        }
    }

    if rejected.is_empty() {
        // Story 37-3a (AC-5) — un compte de produit en devise est refusé à
        // l'enregistrement de la pièce (400 `ACCOUNT_IN_FOREIGN_CURRENCY`) :
        // la facture se comptabilise en CHF.
        super::accounts::refuse_foreign_currency_accounts_in_tx(tx, company_id, &ids).await
    } else {
        // Ordre stable pour des messages déterministes : le compte par défaut
        // de la société (`None`) en tête, puis les lignes par numéro croissant.
        rejected.sort_by_key(|r| (r.line_number.is_some(), r.line_number, r.account_id));
        Err(DbError::InvalidRevenueAccounts(rejected))
    }
}

/// Construit la liste des sites à contrôler à partir des comptes explicitement
/// choisis sur les lignes (Story 16-1a). Les lignes sans compte (`None`) ne
/// produisent aucun site — leur compte effectif est le défaut société, dont le
/// contrôle relève d'AC8-bis et n'a lieu qu'au posting.
fn explicit_line_account_sites<T, F>(lines: &[T], account_of: F) -> Vec<(Option<i32>, i64)>
where
    F: Fn(&T) -> Option<i64>,
{
    lines
        .iter()
        .enumerate()
        .filter_map(|(idx, l)| account_of(l).map(|account_id| (Some(idx as i32 + 1), account_id)))
        .collect()
}

/// Une ligne **chiffrée** sans compte explicite : celle qui poste sur le compte
/// de produit par défaut de la société et que la validation matérialise
/// (Story 16-1a, D2). Une ligne non chiffrée n'a jamais de compte et ne poste
/// rien (Story 49-1a, AC8).
fn priced_line_without_account(l: &InvoiceLine) -> bool {
    l.line_type.is_priced() && l.revenue_account_id.is_none()
}

/// Crée une facture brouillon + ses lignes + audit log, atomiquement.
pub async fn create(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewInvoice,
) -> Result<(Invoice, Vec<InvoiceLine>), DbError> {
    create_avec_avertissements(pool, acteur, new, &[]).await
}

/// Story 85-4a (AC-6) — [`create`], l'entrée d'audit portant les
/// avertissements de l'enregistrement (`vatWarnings`, s'il y en a).
pub async fn create_avec_avertissements(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewInvoice,
    avertissements: &[serde_json::Value],
) -> Result<(Invoice, Vec<InvoiceLine>), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = create_in_tx(&mut tx, acteur, &new, None, None, avertissements.to_vec()).await;
    let (facture, lignes, _) = conclude(tx, r).await?;
    Ok((facture, lignes))
}

/// Crée le brouillon d'une facture **émise ailleurs** (Story 115-3b, refs #1609) :
/// le même chemin que [`create`], avec le numéro, les montants et la règle
/// d'arrondi de l'original, comparés aux lignes avant d'être gardés. Rend aussi
/// les avertissements, celui de l'écart de TVA compris.
///
/// # Errors
/// - [`DbError::InvoiceExternalMismatch`] : un écart hors de sa borne, rien d'écrit ;
/// - [`DbError::UniqueConstraintViolation`] sur `uq_invoices_number`
///   ([`DbError::names_unique_key`]) : le numéro est pris. À l'appelant de relire
///   la facture ([`find_by_number`]) et de dire si c'est la même demande.
pub async fn create_external(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewInvoice,
    original: ExternalOriginal,
    avertissements: &[serde_json::Value],
) -> Result<(Invoice, Vec<InvoiceLine>, Vec<serde_json::Value>), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let r = create_in_tx(
        &mut tx,
        acteur,
        &new,
        None,
        Some(&original),
        avertissements.to_vec(),
    )
    .await;
    conclude(tx, r).await
}

/// Ce qui lie une facture à un bail à sa création (Story 80-5a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LienDeBail {
    /// Le bail.
    pub lease_id: i64,
    /// La `version` de la fiche qui a servi au calcul de la facture.
    pub lease_version: i32,
    /// Loyer ou décompte.
    pub kind: LeaseKind,
    /// Premier jour de la période facturée.
    pub period_start: NaiveDate,
    /// Dernier jour de la période facturée.
    pub period_end: NaiveDate,
    /// La nature de chaque ligne, au rang de la ligne ; `None` pour un texte.
    pub natures: Vec<Option<LeaseLineNature>>,
}

/// Une facture et ses lignes, ou le refus de sa période.
pub type FactureOuRefus = Result<(Invoice, Vec<InvoiceLine>), RefusDePeriode>;

/// Crée le brouillon d'une facture **liée à un bail** (Story 80-5a), lignes, lien et
/// audit compris — **seul chemin** qui pose un lien et des natures de ligne.
///
/// En une transaction : verrou de la fiche (société seule, sans la jointure sur le
/// locataire), lecture verrouillante des factures de loyer du bail qui touchent la
/// période, puis écriture. Une facture de loyer annulée par un avoir compte : sa
/// période reste facturée.
///
/// Rend `Ok(Err(_))` pour un [`RefusDePeriode`], propre au bail ;
/// `uq_invoices_lease_rent`, qui tient même sans le verrou, se traduit aussi en
/// refus. Rend `Err` pour une erreur : [`DbError::OptimisticLockConflict`] si la
/// fiche est archivée ou d'une autre `version` (elle a changé depuis le calcul),
/// [`DbError::Invariant`] si elle est d'une autre société.
pub async fn create_for_lease(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewInvoice,
    lien: LienDeBail,
    avertissements: &[serde_json::Value],
) -> Result<FactureOuRefus, DbError> {
    if lien.natures.len() != new.lines.len() {
        return Err(DbError::Invariant(format!(
            "facture du bail {} : {} natures pour {} lignes",
            lien.lease_id,
            lien.natures.len(),
            new.lines.len()
        )));
    }
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    match refus_de_la_periode_in_tx(&mut tx, new.company_id, &lien).await {
        Ok(None) => {}
        Ok(Some(refus)) => {
            tx.rollback().await.map_err(map_db_error)?;
            return Ok(Err(refus));
        }
        Err(e) => return conclude(tx, Err(e)).await,
    }
    let r = create_in_tx(
        &mut tx,
        acteur,
        &new,
        Some(&lien),
        None,
        avertissements.to_vec(),
    )
    .await;
    match conclude(tx, r).await {
        Ok((facture, lignes, _)) => Ok(Ok((facture, lignes))),
        Err(DbError::UniqueConstraintViolation(m)) if m.contains("uq_invoices_lease_rent") => {
            Ok(Err(RefusDePeriode::DejaFacturee(None)))
        }
        Err(e) => Err(e),
    }
}

/// Verrouille la fiche du bail, puis juge sa période contre ses factures de loyer
/// ([`create_for_lease`]). Une facture de décompte n'est jugée par aucune.
async fn refus_de_la_periode_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    lien: &LienDeBail,
) -> Result<Option<RefusDePeriode>, DbError> {
    let (active, version): (bool, i32) = sqlx::query_as(
        "SELECT active, version FROM leases WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(lien.lease_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or_else(|| {
        DbError::Invariant(format!(
            "bail {} introuvable dans la société {company_id}",
            lien.lease_id
        ))
    })?;
    if !active || version != lien.lease_version {
        return Err(DbError::OptimisticLockConflict);
    }
    if lien.kind != LeaseKind::Rent {
        return Ok(None);
    }
    let periode = (lien.period_start, lien.period_end);
    let factures = lease_invoices::factures_de_loyer(
        tx,
        company_id,
        &[lien.lease_id],
        periode,
        lease_invoices::Verrou::Partage,
    )
    .await?;
    Ok(lease_invoices::refus_de_periode(
        &factures,
        lien.lease_id,
        periode,
    ))
}

/// Le corps commun de [`create`], de [`create_external`] et de [`create_for_lease`],
/// dans la transaction de l'appelant. Rend aussi les avertissements, celui de l'écart
/// de TVA d'un original compris.
async fn create_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acteur: Acteur,
    new: &NewInvoice,
    lien: Option<&LienDeBail>,
    original: Option<&ExternalOriginal>,
    mut avertissements: Vec<serde_json::Value>,
) -> Result<(Invoice, Vec<InvoiceLine>, Vec<serde_json::Value>), DbError> {
    if new.lines.is_empty() {
        // Défense en profondeur : le handler pré-valide (400 INVALID_INPUT).
        // Ici `Invariant` signale un appel incorrect du repository (bug interne).
        return Err(DbError::Invariant(
            "repository invoices::create appelé avec lines vide (handler doit pré-valider)".into(),
        ));
    }

    // Story 49-1a (D10) : avant toute lecture, pour qu'un compte posé sur un
    // commentaire rende `Invariant`, non un refus de compte de produit.
    ensure_unpriced_lines_are_neutral(&new.lines)?;
    let total = compute_total(&new.lines);

    // Projet analytique optionnel (Story 19-4) : existe, même company, non
    // archivé. Sentinel `companies` puis FOR UPDATE projets (Pattern 5).
    if let Some(pid) = new.project_id {
        super::projects::validate_taggable_in_tx(tx, new.company_id, &[pid]).await?;
    }

    // Story 16-1a (AC7) — comptes de produit explicitement choisis sur les
    // lignes : société, actif, type `Revenue`, imputable (exemption D3-bis pour
    // le compte égal au défaut société). Contrôle batché en une requête (D6).
    // Les lignes sans compte ne sont PAS contrôlées ici : leur compte effectif
    // est le défaut société, résolu et re-validé seulement au posting (AC8-bis).
    {
        // Story 49-1a (AC6) : seules les lignes chiffrées portent un compte.
        let sites = explicit_line_account_sites(&new.lines, |l| {
            l.line_type
                .is_priced()
                .then_some(l.revenue_account_id)
                .flatten()
        });
        if !sites.is_empty() {
            let default_revenue = read_default_revenue_account_id(tx, new.company_id).await?;
            validate_line_revenue_accounts_in_tx(tx, new.company_id, &sites, default_revenue)
                .await?;
        }
    }

    let result = sqlx::query(
        "INSERT INTO invoices (company_id, contact_id, date, due_date, payment_terms, \
         total_amount, project_id, vat_rounding, reverse_charge, invoice_number, pdf_origin, \
         external_request_sha256, external_total, external_vat_total, \
         external_payment_reference, lease_id, lease_kind, lease_period_start, \
         lease_period_end) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(new.company_id)
    .bind(new.contact_id)
    .bind(new.date)
    .bind(new.due_date)
    .bind(&new.payment_terms)
    .bind(total)
    .bind(new.project_id)
    // Story 85-2 (C-2-6) : la règle d'arrondi n'est écrite QUE par cet
    // `INSERT` ; `supply_country` et `customer_vat_number` restent NULL
    // (posés par la validation, 85-4a).
    // Story 115-3b : celle de l'original l'emporte.
    .bind(
        original
            .map_or(new.vat_rounding, |o| o.vat_rounding)
            .as_str(),
    )
    // Story 85-6b1 : la case du brouillon, telle quelle (`NULL` = proposition).
    .bind(new.reverse_charge)
    // Story 115-3b : `NULL` et `kesh` pour une facture de Kesh, comme les défauts
    // de la base.
    .bind(original.map(|o| &o.number))
    .bind(
        match original {
            Some(_) => PdfOrigin::External,
            None => PdfOrigin::Kesh,
        }
        .as_str(),
    )
    .bind(original.map(|o| &o.request_sha256))
    .bind(original.map(|o| o.total))
    .bind(original.map(|o| o.vat_total))
    .bind(original.and_then(|o| o.payment_reference.as_ref()))
    // Story 80-5a : le lien au bail, `NULL` hors de `create_for_lease`.
    .bind(lien.map(|l| l.lease_id))
    .bind(lien.map(|l| l.kind))
    .bind(lien.map(|l| l.period_start))
    .bind(lien.map(|l| l.period_end))
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let last_id = result.last_insert_id();
    if last_id == 0 {
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT invoices".into(),
        ));
    }
    let invoice_id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    let natures = lien.map_or(&[][..], |l| &l.natures);
    let lines = insert_lines(tx, invoice_id, &new.lines, natures).await?;

    let invoice = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
        .bind(invoice_id)
        .bind(new.company_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;

    // Story 115-3b : les montants de l'original face aux lignes écrites.
    if let Some(c) = comparaison_externe(&invoice, &lines)? {
        exiger_les_ecarts_admis(&c)?;
        avertissements.extend(avertissement_tva_externe(&c));
    }

    let mut details = invoice_snapshot_json(&invoice, &lines);
    super::sale_documents_vat::avec_avertissements(&mut details, &avertissements);
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "invoice.created".to_string(),
            "invoice".to_string(),
            invoice.id,
            Some(details),
        ),
    )
    .await?;
    Ok((invoice, lines, avertissements))
}

/// La facture qui porte ce numéro dans la société (Story 115-3b), comparé comme
/// `uq_invoices_number` : ni la casse, ni les accents ne distinguent.
pub async fn find_by_number(
    pool: &MySqlPool,
    company_id: i64,
    number: &str,
) -> Result<Option<Invoice>, DbError> {
    sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_COLUMNS} FROM invoices WHERE company_id = ? AND invoice_number = ?"
    )))
    .bind(company_id)
    .bind(number)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// Le format de numéros de la société, s'il rendrait `number` à une **prochaine**
/// facture de Kesh (Story 115-3b) : pour un de ses exercices, à son prochain rang
/// ou plus loin ([`invoice_format::renders_from`]). L'année de `date`, celle d'avant
/// et celle d'après comptent aussi, prises comme nom d'exercice, tant que des
/// exercices n'en couvrent pas tous les jours : un exercice peut encore y commencer.
/// Lecture sans verrou ni écriture, aucun numéro consommé.
pub async fn number_format_reaching(
    pool: &MySqlPool,
    company_id: i64,
    number: &str,
    date: NaiveDate,
) -> Result<Option<String>, DbError> {
    use crate::repositories::company_invoice_settings as reglages;
    let format = reglages::find_by_company(pool, company_id)
        .await?
        .map_or_else(
            || reglages::DEFAULT_INVOICE_NUMBER_FORMAT.to_string(),
            |s| s.invoice_number_format,
        );
    let exercices: Vec<(String, NaiveDate, NaiveDate, i64)> = sqlx::query_as(
        "SELECT f.name, f.start_date, f.end_date, COALESCE(s.next_number, 1) \
         FROM fiscal_years f \
         LEFT JOIN invoice_number_sequences s \
           ON s.fiscal_year_id = f.id AND s.company_id = f.company_id \
         WHERE f.company_id = ?",
    )
    .bind(company_id)
    .fetch_all(pool)
    .await
    .map_err(map_db_error)?;
    let atteint = |annee: i32, nom: &str, rang: i64| {
        invoice_format::renders_from(&format, annee, nom, rang, number)
    };
    let a_un_jour_libre = |annee: i32| {
        NaiveDate::from_ymd_opt(annee, 1, 1).is_some_and(|premier| {
            premier
                .iter_days()
                .take_while(|j| j.year() == annee)
                .any(|j| {
                    !exercices
                        .iter()
                        .any(|(_, debut, fin, _)| (*debut..=*fin).contains(&j))
                })
        })
    };
    let pris = exercices
        .iter()
        .any(|(nom, debut, _, rang)| atteint(debut.year(), nom, *rang))
        || (date.year() - 1..=date.year() + 1)
            .any(|annee| atteint(annee, &annee.to_string(), 1) && a_un_jour_libre(annee));
    Ok(pris.then_some(format))
}

/// Verrouille et retourne une facture scopée company, sous tx (`SELECT … FOR UPDATE`).
/// Utilisé pour re-vérifier l'état (status/paid_at) sous verrou avant une écriture
/// dépendante (ex. enregistrement d'un rappel manuel — évite un TOCTOU avec un
/// `mark_as_paid` concurrent). `None` si absente / cross-tenant.
pub async fn find_scoped_for_update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<Invoice>, DbError> {
    sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
        "{FIND_INVOICE_SCOPED_SQL} FOR UPDATE"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Retourne une facture par ID, sans ses lignes, scopée par `company_id`.
pub async fn find_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<Invoice>, DbError> {
    sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Nombre de factures **émises** d'un contact dans une société (Story 72-6a,
/// D1) : validées (payées ou non), ou annulées par un avoir émis — la définition
/// de « facture du compte » de la chronologie du compte client
/// ([`CHRONOLOGY_INVOICE_SQL`]). Un brouillon ne compte pas.
///
/// Prend un exécuteur : le pool, ou la transaction de `contacts::update`
/// (`&mut *tx`). Lecture cohérente, sans verrou.
pub async fn count_issued_by_contact<'e, E>(
    executor: E,
    company_id: i64,
    contact_id: i64,
) -> Result<i64, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM invoices i \
         WHERE i.company_id = ? AND i.contact_id = ? AND {}",
        crate::repositories::customer_accounts::CHRONOLOGY_INVOICE_SQL
    )))
    .bind(company_id)
    .bind(contact_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

/// Comme [`count_issued_by_contact`], pour plusieurs contacts en **une seule**
/// requête groupée (liste des contacts, Story 72-6a, D5). Les contacts sans
/// facture émise valent `0` dans la table rendue.
pub async fn count_issued_by_contacts(
    pool: &MySqlPool,
    company_id: i64,
    contact_ids: &[i64],
) -> Result<std::collections::HashMap<i64, i64>, DbError> {
    let mut counts: std::collections::HashMap<i64, i64> =
        contact_ids.iter().map(|id| (*id, 0)).collect();
    if contact_ids.is_empty() {
        return Ok(counts);
    }
    let mut qb = QueryBuilder::<MySql>::new(
        "SELECT i.contact_id, COUNT(*) FROM invoices i WHERE i.company_id = ",
    );
    qb.push_bind(company_id);
    qb.push(format!(
        " AND {} AND i.contact_id IN (",
        crate::repositories::customer_accounts::CHRONOLOGY_INVOICE_SQL
    ));
    let mut sep = qb.separated(", ");
    for id in contact_ids {
        sep.push_bind(*id);
    }
    qb.push(") GROUP BY i.contact_id");
    let rows: Vec<(i64, i64)> = qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
    for (contact_id, n) in rows {
        counts.insert(contact_id, n);
    }
    Ok(counts)
}

/// Retourne une facture par ID avec ses lignes, scopée par `company_id`.
pub async fn find_by_id_with_lines(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<(Invoice, Vec<InvoiceLine>)>, DbError> {
    let mut conn = pool.acquire().await.map_err(map_db_error)?;
    find_with_lines_in_tx(&mut conn, company_id, id).await
}

/// Comme [`find_by_id_with_lines`], sur la connexion d'une transaction : une
/// écriture y lit ce qu'elle va committer, pour le rendre sans seconde lecture
/// (Story 33-6, #450).
pub async fn find_with_lines_in_tx(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
) -> Result<Option<(Invoice, Vec<InvoiceLine>)>, DbError> {
    let invoice_opt = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?;

    let Some(invoice) = invoice_opt else {
        return Ok(None);
    };

    let lines = sqlx::query_as::<_, InvoiceLine>(sqlx::AssertSqlSafe(format!(
        "SELECT {LINE_COLUMNS} FROM invoice_lines WHERE invoice_id = ? ORDER BY position ASC"
    )))
    .bind(id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;

    Ok(Some((invoice, lines)))
}

/// Pose ` ORDER BY …` (sans `LIMIT`) : l'ordre de la liste des factures **et** de
/// l'export CSV de l'échéancier (#1929), écrit une fois.
///
/// NULL en dernier quel que soit le sens (P7, review pass 3 A) : MariaDB trie
/// NULL en premier en ASC et en dernier en DESC ; on force « NULLs last » pour
/// une pagination stable (notamment `InvoiceSortBy::DueDate`, où les factures
/// legacy sans `due_date` finissent en bas). À égalité, identifiant décroissant.
///
/// Liste blanche : seuls `as_sql_column()` et `as_sql_keyword()` (`&'static str`)
/// entrent dans le SQL. **Prérequis** : les deux appelants posent les jointures
/// d'`amount_due_derived_joins()` (expression `TotalTtc`).
fn push_order_by(qb: &mut QueryBuilder<sqlx::MySql>, query: &InvoiceListQuery) {
    qb.push(" ORDER BY ");
    qb.push(query.sort_by.as_sql_column());
    qb.push(" IS NULL, ");
    qb.push(query.sort_by.as_sql_column());
    qb.push(" ");
    qb.push(query.sort_direction.as_sql_keyword());
    qb.push(", i.id DESC");
}

/// Liste paginée + filtres dynamiques (JOIN contacts). `aujourd_hui` borne le
/// filtre « échues » (date de Zurich, Story 35-5b).
pub async fn list_by_company_paginated(
    pool: &MySqlPool,
    company_id: i64,
    query: InvoiceListQuery,
    aujourd_hui: NaiveDate,
) -> Result<InvoiceListResult, DbError> {
    let mut count_qb: QueryBuilder<sqlx::MySql> = QueryBuilder::new(
        "SELECT COUNT(*) FROM invoices i INNER JOIN contacts c ON c.id = i.contact_id",
    );
    push_where_clauses(&mut count_qb, company_id, &query, aujourd_hui);
    let total: i64 = count_qb
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    let mut items_qb: QueryBuilder<sqlx::MySql> = QueryBuilder::new(format!(
        "SELECT i.id, i.company_id, i.contact_id, c.name AS contact_name, \
         i.invoice_number, i.status, i.date, i.due_date, i.payment_terms, \
         i.total_amount, {ttc} AS total_ttc, \
         {settled} AS amount_settled, {due} AS amount_due, \
         i.paid_at, i.dunning_paused_at, i.dunning_paused_note, \
         i.external_request_sha256 IS NOT NULL AS created_as_external, \
         i.version, i.created_at, i.updated_at \
         FROM invoices i INNER JOIN contacts c ON c.id = i.contact_id {joins}",
        ttc = INVOICE_TTC_DERIVED_SQL,
        settled = INVOICE_AMOUNT_SETTLED_DERIVED_SQL,
        due = INVOICE_AMOUNT_DUE_DERIVED_SQL,
        joins = amount_due_derived_joins(),
    ));
    push_where_clauses(&mut items_qb, company_id, &query, aujourd_hui);
    push_order_by(&mut items_qb, &query);
    items_qb.push(" LIMIT ");
    items_qb.push_bind(query.limit);
    items_qb.push(" OFFSET ");
    items_qb.push_bind(query.offset);

    let items: Vec<InvoiceListItem> = items_qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    Ok(InvoiceListResult {
        items,
        total,
        offset: query.offset,
        limit: query.limit,
    })
}

/// Agrégat pour la page « Échéancier » (Story 5.4).
///
/// Calculé sur les factures validées impayées (`status = 'validated'
/// AND paid_at IS NULL`), filtrées par les mêmes prédicats que
/// [`list_by_company_paginated`] *à l'exception* de `payment_status`
/// (volontairement ignoré — cf. doc de [`due_dates_summary`]).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DueDatesSummary {
    pub unpaid_count: i64,
    pub unpaid_total: Decimal,
    pub overdue_count: i64,
    pub overdue_total: Decimal,
}

/// Calcule le résumé échéancier (1 requête SQL, 4 colonnes).
///
/// **Filtres appliqués** (alignés avec spec §74) : `contact_id`, `search`,
/// `date_from`, `date_to`, `due_before` — le summary suit la même fenêtre
/// d'observation que la liste pour rester cohérent avec l'UX de filtrage.
/// **Filtres ignorés** : `payment_status` (le bascule d'onglet
/// `Paid/Unpaid/Overdue` ne doit pas remettre à zéro le KPI), `status`
/// (toujours `validated`), `paid_at IS NULL` (implicite).
///
/// P2 (review pass 3 B) : restauration des filtres temporels après que la
/// passe 2 a constaté que la spec §74 les inclut explicitement.
///
/// `aujourd_hui` borne les échues (`due_date < aujourd_hui`) : la date du jour
/// de Zurich, la même que celle de la page (Story 35-5b, #929), liée deux fois
/// dans le `SELECT`, **avant** les liens du `WHERE`.
pub async fn due_dates_summary(
    pool: &MySqlPool,
    company_id: i64,
    query: &InvoiceListQuery,
    aujourd_hui: NaiveDate,
) -> Result<DueDatesSummary, DbError> {
    // CAST AS SIGNED pour forcer BIGINT : MariaDB SUM(CASE…) retourne
    // DECIMAL par défaut, incompatible avec Rust i64.
    // Story 25-4-b1 (#416) : les KPI de l'échéancier sont des RESTES DUS —
    // TTC − avoir émis − Σ règlements, forme jointe — et non plus le TTC
    // émis (#246, 21-2a), qui comptait une facture de 1 000.— réglée à
    // 900.— pour 1 000.—.
    let mut qb: QueryBuilder<sqlx::MySql> = QueryBuilder::new(format!(
        "SELECT \
            COUNT(*) AS unpaid_count, \
            COALESCE(SUM({due}), CAST(0 AS DECIMAL(19,4))) AS unpaid_total, \
            CAST(COALESCE(SUM(CASE WHEN i.due_date < ",
        due = INVOICE_AMOUNT_DUE_DERIVED_SQL,
    ));
    qb.push_bind(aujourd_hui);
    qb.push(
        " THEN 1 ELSE 0 END), 0) AS SIGNED) AS overdue_count, \
            COALESCE(SUM(CASE WHEN i.due_date < ",
    );
    qb.push_bind(aujourd_hui);
    qb.push(format!(
        " THEN {due} ELSE 0 END), CAST(0 AS DECIMAL(19,4))) AS overdue_total \
         FROM invoices i INNER JOIN contacts c ON c.id = i.contact_id \
         {joins}",
        due = INVOICE_AMOUNT_DUE_DERIVED_SQL,
        joins = amount_due_derived_joins(),
    ));
    qb.push(" WHERE i.company_id = ");
    qb.push_bind(company_id);
    // Story 72-1 (D2) : le prédicat « ouverte », écrit une fois.
    qb.push(format!(" AND {OPEN_RECEIVABLE_INVOICE_SQL}"));

    if let Some(cid) = query.contact_id {
        qb.push(" AND i.contact_id = ");
        qb.push_bind(cid);
    }
    if let Some(df) = query.date_from {
        qb.push(" AND i.date >= ");
        qb.push_bind(df);
    }
    if let Some(dt) = query.date_to {
        qb.push(" AND i.date <= ");
        qb.push_bind(dt);
    }
    if let Some(db) = query.due_before {
        qb.push(" AND i.due_date <= ");
        qb.push_bind(db);
    }
    if let Some(ref search) = query.search {
        let trimmed = search.trim();
        if !trimmed.is_empty() {
            // Story 7-4 / KF-005 : 2e callsite (cf. T6.3). Même logique
            // que list_by_company_paginated — `c.name` via FULLTEXT,
            // colonnes invoice structurées en LIKE.
            let escaped = escape_boolean_ft(trimmed);
            let like_pattern = format!("%{}%", escape_like(trimmed));
            if escaped.is_empty() {
                qb.push(" AND (COALESCE(i.invoice_number, '') LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR COALESCE(i.payment_terms, '') LIKE ");
                qb.push_bind(like_pattern);
                qb.push(" ESCAPE '\\\\')");
            } else {
                let bool_query = format!("{escaped}*");
                qb.push(" AND (MATCH(c.name) AGAINST(");
                qb.push_bind(bool_query);
                qb.push(" IN BOOLEAN MODE) OR COALESCE(i.invoice_number, '') LIKE ");
                qb.push_bind(like_pattern.clone());
                qb.push(" ESCAPE '\\\\' OR COALESCE(i.payment_terms, '') LIKE ");
                qb.push_bind(like_pattern);
                qb.push(" ESCAPE '\\\\')");
            }
        }
    }

    let row: (i64, Decimal, i64, Decimal) = qb
        .build_query_as()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    Ok(DueDatesSummary {
        unpaid_count: row.0,
        unpaid_total: row.1,
        overdue_count: row.2,
        overdue_total: row.3,
    })
}

/// Compare l'état persisté (header + lignes) au payload — `true` si aucun
/// champ métier ne diffère (KF-004 : court-circuit no-op pour ne pas bumper
/// version inutilement).
///
/// Comparaison ligne-par-ligne dans l'ordre — `line_order` est sémantique
/// (l'ordre détermine l'affichage PDF). `total_amount` n'est pas comparé
/// directement : il est dérivé des lignes via `compute_total`, donc lignes
/// identiques ⇒ total identique par construction.
fn is_no_op_change(
    before_inv: &Invoice,
    before_lines: &[InvoiceLine],
    changes: &InvoiceUpdate,
) -> bool {
    if before_inv.contact_id != changes.contact_id
        || before_inv.date != changes.date
        || before_inv.due_date != changes.due_date
        || before_inv.payment_terms != changes.payment_terms
        || before_inv.project_id != changes.project_id
        // Story 85-6b1 : changer seulement la case est une modification.
        || before_inv.reverse_charge != changes.reverse_charge
    {
        return false;
    }
    if before_lines.len() != changes.lines.len() {
        return false;
    }
    before_lines.iter().zip(changes.lines.iter()).all(|(b, c)| {
        b.description == c.description
            && b.quantity == c.quantity
            && b.unit_price == c.unit_price
            && b.vat_rate == c.vat_rate
            // Story 16-1a : sans cette comparaison, changer UNIQUEMENT le
            // compte de produit d'une ligne serait vu comme un no-op — la
            // modification serait silencieusement perdue avec un `200 OK`.
            && b.revenue_account_id == c.revenue_account_id
            // Story 49-1a (AC7) : même défaut pour le type — changer seulement
            // le type d'une ligne est une modification.
            && b.line_type == c.line_type
            // Story 85-2 : idem pour le code TVA et le type du prix.
            && b.vat_code_id == c.vat_code_id
            && b.price_type == c.price_type
    })
}

/// L'enregistrement `changes` contredit-il le PDF **d'origine** du brouillon
/// `avant` (Story 115-1) ? Oui si le client, la date ou un montant change :
/// base ou TVA d'un taux, au pied de la facture. Le libellé, le compte de
/// produit, le code TVA, l'échéance, les conditions et le projet ne disent ni à
/// qui, ni quand, ni combien. Toujours `false` pour une facture de Kesh, dont le
/// PDF s'est déjà détaché à la dévalidation.
fn contredit_l_original(
    avant: &Invoice,
    lignes_avant: &[InvoiceLine],
    changes: &InvoiceUpdate,
    lignes_apres: &[InvoiceLine],
) -> Result<bool, DbError> {
    if avant.pdf_origin != PdfOrigin::External {
        return Ok(false);
    }
    if avant.contact_id != changes.contact_id || avant.date != changes.date {
        return Ok(true);
    }
    let montants = |lignes: &[InvoiceLine]| -> Result<Vec<_>, DbError> {
        let pied = pied_de_facture(avant, lignes)?;
        Ok(pied
            .par_taux
            .into_iter()
            .map(|t| (t.taux, t.net, t.tva))
            .collect())
    };
    Ok(montants(lignes_avant)? != montants(lignes_apres)?)
}

/// Le premier champ que `changes` toucherait sur le brouillon d'une facture de bail
/// et qui ne se change pas (Story 80-5a), avec le rang de sa ligne à partir de 1.
///
/// Seuls changent la désignation et le prix de chaque ligne. Une ligne **sans code
/// TVA** peut en recevoir un, proposé ou choisi : sans quoi une facture refusée à la
/// validation faute de code n'aurait d'issue que son effacement. Le taux d'une ligne
/// codée suit le code et n'est pas jugé ; celui d'une ligne sans code ne change pas.
fn champ_verrouille(
    before: &Invoice,
    before_lines: &[InvoiceLine],
    changes: &InvoiceUpdate,
) -> Option<(&'static str, Option<usize>)> {
    let entete = [
        ("contactId", before.contact_id != changes.contact_id),
        ("date", before.date != changes.date),
        ("dueDate", before.due_date != changes.due_date),
        (
            "paymentTerms",
            before.payment_terms != changes.payment_terms,
        ),
        ("projectId", before.project_id != changes.project_id),
        (
            "reverseCharge",
            before.reverse_charge != changes.reverse_charge,
        ),
        ("lines", before_lines.len() != changes.lines.len()),
    ];
    if let Some((champ, _)) = entete.into_iter().find(|(_, change)| *change) {
        return Some((champ, None));
    }
    before_lines
        .iter()
        .zip(&changes.lines)
        .enumerate()
        .find_map(|(rang, (b, c))| {
            [
                ("lineType", b.line_type != c.line_type),
                ("quantity", b.quantity != c.quantity),
                (
                    "revenueAccountId",
                    b.revenue_account_id != c.revenue_account_id,
                ),
                (
                    "vatCodeId",
                    b.vat_code_id.is_some() && b.vat_code_id != c.vat_code_id,
                ),
                (
                    "vatRate",
                    c.vat_code_id.is_none() && b.vat_rate != c.vat_rate,
                ),
                ("priceType", b.price_type != c.price_type),
            ]
            .into_iter()
            .find(|(_, change)| *change)
            .map(|(champ, _)| (champ, Some(rang + 1)))
        })
}

/// Met à jour une facture brouillon : replace-all sur les lignes +
/// recalcul `total_amount` + audit wrapper `{before, after}`.
///
/// **PDF d'origine** (Story 115-1) : une correction qui le contredit
/// ([`contredit_l_original`]) le détache, sans quoi l'envoi porterait au client
/// un document que les livres ne disent plus. `pdf_origin` reste `external` :
/// Kesh ne rend rien à sa place tant qu'un original n'est pas joint. L'empreinte
/// détachée est au « avant » de l'audit, le fichier reste sur le disque.
///
/// **Ordre des locks (canonique, KF-020 #49 closed)** :
///
/// 1. `invoices` : `SELECT ... FOR UPDATE` sur la facture (scope `company_id`),
///    fenêtre [BEGIN..COMMIT/ROLLBACK].
/// 2. `invoice_lines` : SELECT (lecture sans lock — `before_lines`) puis
///    DELETE+INSERT (locks ligne par ligne via FK CASCADE), fenêtre
///    [post-no-op-check..pré-UPDATE].
/// 3. `invoices` : UPDATE conditionnel (version-check), fenêtre [final].
/// 4. `audit_log` : INSERT.
///
/// Toutes les acquisitions séquentielles sur le même row d'`invoices` (id,
/// company_id), donc aucun deadlock self-induit. Si une autre tx prend les
/// mêmes locks dans le même ordre (ex. `delete()`, `validate_invoice()`,
/// `mark_as_paid()`), la sérialisation par X-lock invoices garantit l'absence
/// de deadlock inter-transactions sur les invoices/invoice_lines.
pub async fn update(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    expected_version: i32,
    acteur: Acteur,
    changes: InvoiceUpdate,
) -> Result<(Invoice, Vec<InvoiceLine>), DbError> {
    update_avec_avertissements(pool, company_id, id, expected_version, acteur, changes, &[]).await
}

/// Story 85-4a (AC-6) — [`update`], l'entrée d'audit portant les
/// avertissements de l'enregistrement (`vatWarnings`, s'il y en a). Les lignes
/// reçues sont celles **telles qu'elles seront écrites** (proposition posée,
/// taux recalculé) : le comparateur no-op les juge ainsi (C-4a-21).
pub async fn update_avec_avertissements(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    expected_version: i32,
    acteur: Acteur,
    changes: InvoiceUpdate,
    avertissements: &[serde_json::Value],
) -> Result<(Invoice, Vec<InvoiceLine>), DbError> {
    if changes.lines.is_empty() {
        return Err(DbError::Invariant(
            "repository invoices::update appelé avec lines vide (handler doit pré-valider)".into(),
        ));
    }
    // Story 49-1a (D10) : comme à la création, avant toute lecture.
    ensure_unpriced_lines_are_neutral(&changes.lines)?;

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Projet analytique (Story 19-4) : validé UNIQUEMENT si la valeur change
    // (grandfathering du tag inchangé — un projet archivé après la pose du tag
    // ne bloque pas l'édition des autres champs du brouillon, leçon 19-2).
    // Pré-lecture NON verrouillée scopée company, AVANT le FOR UPDATE facture,
    // pour suivre l'ordre de la création, companies → projects → invoices
    // (le sentinel du helper ne doit jamais être pris en détenant la ligne
    // facture — inversion ABBA avec create). Race bénigne : la valeur re-lue
    // sous lock plus bas fait foi pour le no-op check.
    let prior_project_id: Option<i64> =
        sqlx::query_scalar("SELECT project_id FROM invoices WHERE id = ? AND company_id = ?")
            .bind(id)
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?
            .flatten();
    if let Some(pid) = changes.project_id
        && changes.project_id != prior_project_id
        && let Err(e) = super::projects::validate_taggable_in_tx(&mut tx, company_id, &[pid]).await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    // KF-020 (closes #49) : SELECT … FOR UPDATE pour fermer la race no-op
    // résiduelle KF-004. Sous REPEATABLE READ + plain SELECT, une tx parallèle
    // qui commit entre notre BEGIN et le no-op check pouvait laisser fuiter un
    // snapshot stale en `200 OK`. Avec FOR UPDATE, le X-lock attend la fin de
    // la tx concurrente et la lecture post-lock retourne v=N+1 → la
    // version-check applicative déclenche le 409 attendu.
    let before_invoice_opt = sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
        "{FIND_INVOICE_SCOPED_SQL} FOR UPDATE"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let before_invoice = match before_invoice_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(inv) if inv.status != "draft" => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::IllegalStateTransition(format!(
                "impossible de modifier une facture de statut '{}'",
                inv.status
            )));
        }
        Some(inv) if inv.version != expected_version => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::OptimisticLockConflict);
        }
        Some(inv) => inv,
    };

    let before_lines = match fetch_lines(&mut tx, id).await {
        Ok(l) => l,
        Err(e) => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(e);
        }
    };

    // Story 80-5a — la facture d'un bail ne change que par le montant et la
    // désignation de ses lignes. Jugé ici, avant la garde d'exercice et le no-op,
    // pour que la cause dite soit la bonne.
    if before_invoice.lease_id.is_some()
        && let Some((field, line)) = champ_verrouille(&before_invoice, &before_lines, &changes)
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Lease(LeaseRefusal::InvoiceFieldLocked {
            field,
            line,
        }));
    }

    // Story 25-2-b-1 (#440) — UN BROUILLON NUMÉROTÉ NE CHANGE PAS D'EXERCICE.
    //
    // ⛔ Le numéro est tiré du compteur de l'exercice qui couvre la date
    // (`invoice_number_sequences`, `UNIQUE (company_id, fiscal_year_id)`), et son
    // millésime vient de cet exercice. Redater une facture **dévalidée** dans un
    // autre exercice lui ferait donc porter le numéro d'une séquence qui n'est
    // pas la sienne — sans qu'aucune contrainte ne s'y oppose, et sans que rien
    // ne le signale.
    //
    // ⚠️ **On compare deux exercices COUVRANTS, jamais le numéro lui-même** :
    // `invoices` ne porte aucun `fiscal_year_id`, et un gabarit peut n'avoir
    // aucun marqueur d'année (`{SEQ}` seul suffit) — l'exercice d'origine n'est
    // pas reconstructible depuis le numéro. C'est un invariant inductif : tant
    // que cette garde tient, l'exercice qui couvre la date d'une facture
    // numérotée **est** celui qui a émis son numéro.
    //
    // ⚠️ Un brouillon **sans** numéro n'est pas concerné : rien n'a encore été
    // émis, et le déplacer est légitime. Ni une facture créée comme émise ailleurs
    // (Story 115-3b) : son numéro ne vient d'aucun compteur de Kesh.
    if before_invoice.invoice_number.is_some()
        && before_invoice.external_request_sha256.is_none()
        && changes.date != before_invoice.date
    {
        let fy_avant =
            super::fiscal_years::find_covering_date_in_tx(&mut tx, company_id, before_invoice.date)
                .await;
        let fy_apres =
            super::fiscal_years::find_covering_date_in_tx(&mut tx, company_id, changes.date).await;
        let (fy_avant, fy_apres) = match (fy_avant, fy_apres) {
            (Ok(a), Ok(b)) => (a, b),
            _ => {
                tx.rollback().await.map_err(map_db_error)?;
                return Err(DbError::FiscalYearInvalid);
            }
        };
        let meme_exercice = match (&fy_avant, &fy_apres) {
            (Some(a), Some(b)) => a.id == b.id,
            // Aucun exercice ne couvre la date proposée : la validation le
            // refuserait de toute façon, mais le dire ICI nomme la vraie cause.
            _ => false,
        };
        if !meme_exercice {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::InvoiceNumberFiscalYearMismatch);
        }
    }

    // KF-004 : court-circuit no-op AVANT le DELETE/INSERT.
    // CRITIQUE : ce check DOIT précéder le DELETE — sinon les IDs des lignes
    // seraient détruits puis régénérés, polluant le test no-op et bumpant
    // inutilement les compteurs AUTO_INCREMENT.
    // KF-020 closed (#49) : le SELECT FOR UPDATE ci-dessus garantit que
    // `before_invoice` ne peut pas être un snapshot stale d'une tx parallèle —
    // si une autre tx était en train de modifier l'invoice, notre lock attend
    // sa fin avant de lire. La version-check applicative ci-dessus rejette
    // alors v=N+1 != expected_version=N avec 409. La race no-op résiduelle
    // décrite dans Story 7-3 §race-condition est donc fermée pour invoices.
    if is_no_op_change(&before_invoice, &before_lines, &changes) {
        tx.rollback().await.map_err(map_db_error)?;
        return Ok((before_invoice, before_lines));
    }

    // Story 16-1a (AC7) — mêmes critères qu'à la création. Placé APRÈS les
    // gardes 404 / statut / version pour que celles-ci gardent la priorité :
    // une facture inexistante ou en conflit de version doit répondre 404/409,
    // pas « compte de ligne invalide ». Placé APRÈS le court-circuit no-op pour
    // ne pas rejeter un enregistrement qui ne change **rien du tout**.
    //
    // ⚠️ Il n'y a **AUCUN grandfathering par ligne**, contrairement au tag
    // projet ci-dessus qui, lui, compare `changes.project_id` à sa valeur
    // antérieure. Ici tous les comptes explicites de `changes.lines` sont
    // re-validés, sans comparaison avec `before_lines`, dès que l'enregistrement
    // n'est pas un no-op intégral. Conséquence assumée : un brouillon dont une
    // ligne pointe un compte archivé entre-temps devient inéditable — corriger
    // sa date exige d'abord de réactiver le compte ou de retirer la ligne.
    // C'est ce qu'AC7 prescrit (« création **et** modification », sans clause de
    // grandfathering) et c'est défendable — le brouillon ne serait de toute
    // façon pas validable — mais c'est un choix, pas une évidence.
    // (Revue de code 16-1a passe 2 : le commentaire d'origine annonçait
    // l'inverse de ce que fait le code.)
    {
        // Story 49-1a (AC6) : seules les lignes chiffrées portent un compte.
        let sites = explicit_line_account_sites(&changes.lines, |l| {
            l.line_type
                .is_priced()
                .then_some(l.revenue_account_id)
                .flatten()
        });
        if !sites.is_empty() {
            let default_revenue = match read_default_revenue_account_id(&mut tx, company_id).await {
                Ok(d) => d,
                Err(e) => {
                    tx.rollback().await.map_err(map_db_error)?;
                    return Err(e);
                }
            };
            if let Err(e) =
                validate_line_revenue_accounts_in_tx(&mut tx, company_id, &sites, default_revenue)
                    .await
            {
                tx.rollback().await.map_err(map_db_error)?;
                return Err(e);
            }
        }
    }

    // Replace-all : DELETE anciennes lignes puis INSERT nouvelles.
    sqlx::query("DELETE FROM invoice_lines WHERE invoice_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

    // Story 80-5a : les natures d'une facture de bail reviennent à leur rang (le
    // nombre de lignes n'a pas changé, contrôlé plus haut) ; `None` ailleurs.
    let natures: Vec<_> = before_lines.iter().map(|l| l.lease_nature).collect();
    let new_lines = match insert_lines(&mut tx, id, &changes.lines, &natures).await {
        Ok(l) => l,
        Err(e) => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(e);
        }
    };

    let total = compute_total(&changes.lines);
    let detacher = contredit_l_original(&before_invoice, &before_lines, &changes, &new_lines)?;

    let rows = sqlx::query(
        "UPDATE invoices SET contact_id = ?, date = ?, due_date = ?, payment_terms = ?, \
         total_amount = ?, project_id = ?, reverse_charge = ?, \
         pdf_storage_path = IF(?, NULL, pdf_storage_path), \
         pdf_sha256 = IF(?, NULL, pdf_sha256), \
         pdf_frozen_at = IF(?, NULL, pdf_frozen_at), \
         pdf_language = IF(?, NULL, pdf_language), version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND status = 'draft'",
    )
    .bind(changes.contact_id)
    .bind(changes.date)
    .bind(changes.due_date)
    .bind(&changes.payment_terms)
    .bind(total)
    .bind(changes.project_id)
    .bind(changes.reverse_charge)
    .bind(detacher)
    .bind(detacher)
    .bind(detacher)
    .bind(detacher)
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows == 0 {
        // Re-query pour distinguer NotFound (ligne supprimée entre SELECT et UPDATE)
        // vs OptimisticLockConflict (version changée).
        let still_exists = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
            .bind(id)
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        tx.rollback().await.map_err(map_db_error)?;
        return Err(match still_exists {
            None => DbError::NotFound,
            Some(_) => DbError::OptimisticLockConflict,
        });
    }

    let after_invoice = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let mut audit_details = serde_json::json!({
        "before": invoice_snapshot_json(&before_invoice, &before_lines),
        "after": invoice_snapshot_json(&after_invoice, &new_lines),
    });
    super::sale_documents_vat::avec_avertissements(&mut audit_details, avertissements);

    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "invoice.updated".to_string(),
            "invoice".to_string(),
            id,
            Some(audit_details),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    tx.commit().await.map_err(map_db_error)?;
    Ok((after_invoice, new_lines))
}

/// Supprime une facture brouillon (CASCADE sur lignes) + audit.
/// Utilise `SELECT … FOR UPDATE` pour garantir l'atomicité snapshot/DELETE.
pub async fn delete(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    user_id: i64,
) -> Result<(), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let current_opt = sqlx::query_as::<_, Invoice>(concat!(
        "SELECT ",
        invoice_columns!(),
        " FROM invoices WHERE id = ? AND company_id = ? FOR UPDATE"
    ))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let current = match current_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        // Brouillon : suppression inchangée (aucune écriture comptable).
        Some(inv) if inv.status == "draft" => inv,
        // ⛔ **Story 25-2-b-2 (#440) — la suppression ne traite plus QUE les
        // brouillons.** Le chemin #219 supprimait une facture validée et son
        // écriture d'un seul geste, sous trois gardes ; la destruction d'une
        // écriture était donc un **effet de bord du verbe « supprimer »**.
        //
        // Le geste existe toujours, mais il se nomme : `unvalidate` repasse la
        // facture en brouillon, garde son numéro et supprime l'écriture sous
        // **neuf** empêchements — les trois d'ici, plus le règlement partiel,
        // l'envoi au client, le rapprochement bancaire, l'exercice postérieur
        // clos (Story 15-12b, #543), la contre-passation et le verrou de
        // période. ⚠️ Ces trois gardes ne disparaissent donc pas : elles ont
        // déménagé, et se sont élargies.
        //
        // ⚠️ Ce bras rend un code PROPRE, et non le fourre-tout
        // `IllegalStateTransition` du bras suivant : l'utilisateur doit
        // apprendre **quel geste** débloque le sien, pas seulement que le sien
        // est refusé.
        Some(inv) if inv.status == "validated" => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::InvoiceMustBeUnvalidatedFirst);
        }
        // Tout autre statut (ex. `cancelled`) reste non supprimable.
        Some(inv) => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::IllegalStateTransition(format!(
                "impossible de supprimer une facture de statut '{}'",
                inv.status
            )));
        }
    };

    let lines = match fetch_lines(&mut tx, id).await {
        Ok(l) => l,
        Err(e) => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(e);
        }
    };
    let snapshot = invoice_snapshot_json(&current, &lines);

    let rows = sqlx::query("DELETE FROM invoices WHERE id = ? AND company_id = ?")
        .bind(id)
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();

    if rows == 0 {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::NotFound);
    }

    if let Err(e) = audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::user(
            user_id,
            "invoice.deleted".to_string(),
            "invoice".to_string(),
            id,
            Some(snapshot),
        ),
    )
    .await
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(e);
    }

    // ⛔ **Story 25-2-b-2 (#440) — le bloc qui supprimait l'écriture est PARTI,
    // et son retrait est la moitié qui compte.** Le bras `validated` du `match`
    // ci-dessus refuse désormais ; ce bloc-ci vivait **hors** de ce `match`, et
    // le laisser aurait été inoffensif en apparence — un brouillon n'ayant pas
    // de `journal_entry_id`, le `if let` ne se serait jamais déclenché. C'est
    // précisément ce qui le rendait dangereux : **rien n'aurait rougi**, et
    // le drapeau `false` de `delete_in_tx` aurait gardé ici un second appelant
    // fantôme, prêt à revivre au premier chemin qui rattacherait une écriture
    // à un brouillon.
    //
    // `unvalidate` est désormais le **seul** appelant de production à passer
    // `false` — et elle, elle ne supprime pas une facture : elle la ramène au
    // brouillon. *(Annoté à la Story v017-4a, #849 : seul appelant côté facture
    // client ; `supplier_invoices::unvalidate_in_tx` en est le second, pour
    // l'écriture d'achat d'une facture fournisseur.)*

    tx.commit().await.map_err(map_db_error)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Story 5.2 — Validation & numérotation
// ---------------------------------------------------------------------------

/// Dévalide une facture : elle repasse en **brouillon**, garde son **numéro**,
/// et son écriture comptable est supprimée (Story 25-2-b-1, #440).
///
/// # Ce que ce chemin remplace
///
/// La suppression directe d'une facture validée (#219) détruisait l'écriture
/// comme **effet de bord du verbe « supprimer »**. Ici le geste est nommé,
/// audité, et il laisse la facture en place : on peut la corriger puis la
/// revalider, ou l'effacer ensuite comme un brouillon ordinaire.
///
/// # Les empêchements, et pourquoi leur ORDRE est figé
///
/// Cinq motifs sont contrôlés ici, **avant** l'appel à
/// [`journal_entries::delete_in_tx`] ; quatre autres y vivent déjà (exercice
/// clos, exercice postérieur clos, écriture contre-passée, période verrouillée)
/// et parlent après — plus la marque de lettrage
/// (`ModificationGuard::Lettered`, Story 15-1a-ii), tenue au même point de
/// passage mais inatteignable par la dévalidation (une facture lettrée a un
/// règlement ou un avoir, refusés avant), qui parle en dernier. La précédence
/// complète, par code d'erreur :
///
/// `INVOICE_HAS_SETTLEMENTS → INVOICE_CREDITED → INVOICE_HAS_REMINDERS →
/// INVOICE_EMAILED → MATCHED_BANK_TRANSACTION → FISCAL_YEAR_CLOSED →
/// LATER_FISCAL_YEAR_CLOSED → ENTRY_IS_REVERSED → PERIOD_LOCKED →
/// ENTRY_LETTERED`.
///
/// `LATER_FISCAL_YEAR_CLOSED` (Story 15-12b, #543) : un exercice postérieur à
/// celui de l'écriture est clos, et son bilan cumulatif la reprend — la
/// supprimer changerait ce bilan en silence. Avant la Story 15-12b, ce chemin ne
/// le contrôlait pas (C-15-8-29).
///
/// ⛔ **Le motif 7 (rapprochement) ne peut PAS attendre `delete_in_tx`** : la FK
/// `bank_transactions.matched_entry_id` est `ON DELETE SET NULL`, et le lien
/// s'effacerait **en silence** au moment de la suppression.
///
/// # Le numéro survit, et c'est un critère
///
/// `invoice_number` n'est **pas** effacé : [`validate_invoice`] le reprend tel
/// quel. Sans cela, chaque cycle dévalider/revalider brûlerait un numéro du
/// compteur — qui ne redescend jamais — et creuserait un trou dans la séquence
/// des **factures**, là où la story ne veut fermer que celle des écritures.
pub async fn unvalidate(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    acteur: Acteur,
    version: i32,
) -> Result<(Invoice, Vec<InvoiceLine>), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // Étape 1 : verrouiller la facture. Tout ce qui suit lit son état.
        let current = sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
            "{FIND_INVOICE_SCOPED_SQL} FOR UPDATE"
        )))
        .bind(invoice_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let current = match current {
            None => return Err(DbError::NotFound),
            Some(inv) if inv.status != "validated" => {
                return Err(DbError::IllegalStateTransition(format!(
                    "seule une facture validée se dévalide (statut actuel : '{}')",
                    inv.status
                )));
            }
            Some(inv) => inv,
        };

        // Étape 2 : le verrou optimiste, avant les empêchements — inutile de
        // dire POURQUOI c'est refusé si l'état lu n'est plus celui du client.
        if current.version != version {
            return Err(DbError::OptimisticLockConflict);
        }

        // Étape 3 : les cinq empêchements, dans l'ordre de précédence.
        //
        // (1) RÉGLÉE, même partiellement. ⛔ La lecture est DOUBLE et les deux
        // moitiés sont nécessaires : `paid_at` n'est posé qu'au résiduel nul
        // (il rate le règlement partiel), et `invoice_settlements` n'existe que
        // depuis le 2026-08-28, sans rattrapage (elle rate les factures réglées
        // avant). L'une sans l'autre laisse passer un cas réel.
        let settlement: Option<(i64,)> =
            sqlx::query_as("SELECT id FROM invoice_settlements WHERE invoice_id = ? LIMIT 1")
                .bind(invoice_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        if settlement.is_some() || current.paid_at.is_some() {
            return Err(DbError::InvoiceNotUnvalidatable {
                blocker: UnvalidationBlocker::Settled,
                document_id: settlement.map(|(id,)| id),
                document_label: current.invoice_number.clone(),
            });
        }

        // (2) CRÉDITÉE par un avoir : l'avoir EST déjà la contre-passation.
        let credited: Option<(i64, Option<String>)> = sqlx::query_as(
            "SELECT id, credit_note_number FROM credit_notes WHERE invoice_id = ? LIMIT 1",
        )
        .bind(invoice_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;
        if let Some((cn_id, cn_number)) = credited {
            return Err(DbError::InvoiceNotUnvalidatable {
                blocker: UnvalidationBlocker::Credited,
                document_id: Some(cn_id),
                document_label: cn_number,
            });
        }

        // (2 bis) Story 87-3a (AC-11, C-3a-10) — TRANSITIONNÉE (art. 106 OTVA) :
        // la dévalidation supprimerait la vente et laisserait la correction de
        // la transition au grand livre. Contre-passée, la transition et sa
        // contre-passation s'annulent à la même date (Story 87-7a) : admise.
        super::vat_mode_transitions::refuser_si_transition_in(
            &mut tx,
            company_id,
            super::vat_transfert::PieceRef::Invoice(invoice_id),
            super::vat_mode_transitions::GesteSurPiece::DevalidationFacture,
        )
        .await?;

        // (3) HISTORIQUE DE RAPPELS : le dévalider effacerait la preuve du
        // recouvrement (#260) — `invoice_reminders` est en CASCADE.
        let reminded: Option<(i64,)> =
            sqlx::query_as("SELECT id FROM invoice_reminders WHERE invoice_id = ? LIMIT 1")
                .bind(invoice_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        if let Some((reminder_id,)) = reminded {
            return Err(DbError::InvoiceNotUnvalidatable {
                blocker: UnvalidationBlocker::HasReminders,
                document_id: Some(reminder_id),
                document_label: current.invoice_number.clone(),
            });
        }

        // (4) ENVOYÉE AU CLIENT : refus SEC, non levable par confirmation.
        //
        // ⚠️ La garde n'attrape que ce que Kesh SAIT avoir envoyé : un PDF
        // téléchargé puis transmis à la main ne laisse aucune trace. Et pendant
        // l'expédition d'un e-mail, `emailed_at` n'étant posé qu'APRÈS l'envoi,
        // une dévalidation concurrente peut encore passer. Limite écrite, non
        // comblée : marquer avant d'expédier coûterait plus cher (cf. fiche).
        if current.emailed_at.is_some() {
            return Err(DbError::InvoiceNotUnvalidatable {
                blocker: UnvalidationBlocker::Emailed,
                document_id: None,
                document_label: current.emailed_to.clone(),
            });
        }

        // (5) ÉCRITURE RAPPROCHÉE d'une transaction bancaire.
        if let Some(je_id) = current.journal_entry_id {
            let matched: Option<(i64,)> = sqlx::query_as(
                "SELECT id FROM bank_transactions WHERE matched_entry_id = ? LIMIT 1",
            )
            .bind(je_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
            if let Some((tx_id,)) = matched {
                return Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::MatchedBankTransaction,
                    document_id: Some(tx_id),
                    document_label: current.invoice_number.clone(),
                });
            }
        }

        let lines = fetch_lines(&mut tx, invoice_id).await?;
        let snapshot = invoice_snapshot_json(&current, &lines);

        // Étape 4 : UN SEUL `UPDATE`.
        //
        // ⛔ Deux `UPDATE` dans l'ordre « `NULL` d'abord » violeraient
        // `chk_invoices_validated_has_je` (`status <> 'validated' OR
        // journal_entry_id IS NOT NULL`) dès le premier. Et un seul geste tient
        // aussi le `version + 1`, que deux écritures rendraient ambigu.
        //
        // ⚠️ `invoice_number` n'est PAS touché : c'est le critère du numéro
        // conservé.
        //
        // Story 25-4-c4-a : l'arrondi figé retombe à 0 — un brouillon n'en porte
        // pas, et la prochaine validation le recalculera d'après le réglage du
        // moment, avec son écriture.
        //
        // Story 25-6-b (#387, AC 5) : le PDF figé est DÉTACHÉ — les quatre
        // colonnes repassent à `NULL` dans le même geste ; son empreinte reste
        // au snapshot de l'audit. Le fichier, nommé par son empreinte, reste
        // sur le disque. À la revalidation, le premier rendu fige un nouveau
        // document.
        //
        // Story 115-1 (AC7) : un PDF d'ORIGINE, lui, RESTE. Kesh ne l'a pas
        // produit et ne pourrait pas le refaire. Un brouillon peut donc porter un PDF ;
        // une correction qui le contredit le détache ([`contredit_l_original`]).
        //
        // Story 85-4a (AC-12) : le pays et le numéro TVA du client, figés à la
        // validation, repassent à `NULL` dans ce même `UPDATE` unique.
        // Story 85-6b1 (C-6b-6) : `reverse_charge` n'est **pas** touchée — la case
        // devient le choix du brouillon ; un `PUT` qui omet `reverseCharge` la garde
        // (C-6b-7), seul un `null` explicite la remet à la proposition.
        let rows = sqlx::query(
            "UPDATE invoices SET status = 'draft', journal_entry_id = NULL, \
             rounding_amount = 0, \
             pdf_storage_path = IF(pdf_origin = 'external', pdf_storage_path, NULL), \
             pdf_sha256 = IF(pdf_origin = 'external', pdf_sha256, NULL), \
             pdf_frozen_at = IF(pdf_origin = 'external', pdf_frozen_at, NULL), \
             pdf_language = IF(pdf_origin = 'external', pdf_language, NULL), \
             supply_country = NULL, \
             customer_vat_number = NULL, version = version + 1 \
             WHERE id = ? AND company_id = ? AND version = ? AND status = 'validated'",
        )
        .bind(invoice_id)
        .bind(company_id)
        .bind(version)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows != 1 {
            return Err(DbError::OptimisticLockConflict);
        }

        // Étape 5 : l'écriture part APRÈS que la facture a lâché sa référence —
        // la FK `journal_entry_id` est `ON DELETE RESTRICT`.
        //
        // ⚠️ `enforce_ownership = false` (Story 15-8b) : la garde de la
        // modification — dont « possédée par une facture » — n'a pas de sens
        // ici, c'est la facture qui supprime SA propre écriture, sous ses
        // propres gardes. Celles de `delete_in_tx` qui ne dépendent pas du
        // drapeau — exercice clos, exercice postérieur clos (Story 15-12b,
        // #543 ; ancien C-15-8-29), contre-passation, période verrouillée
        // (#443) — tiennent, et la marque de lettrage (Story 15-1a-ii),
        // inatteignable ici, aussi. L'acteur (utilisateur et clé d'API) est
        // celui de l'appelant : la suppression de l'écriture porte la clé.
        if let Some(je_id) = current.journal_entry_id {
            journal_entries::delete_in_tx(&mut tx, company_id, je_id, acteur, false).await?;
        }

        // Étape 6 : l'audit NOMME le geste, avec l'état d'avant.
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "invoice.unvalidated".to_string(),
                "invoice".to_string(),
                invoice_id,
                Some(snapshot),
            ),
        )
        .await?;

        let after = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
            .bind(invoice_id)
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;

        // ⛔ **Les lignes sortent AVEC la facture, et c'est délibéré.** Elles
        // sont déjà en main, lues dans cette transaction ; les faire relire par
        // l'appelant après le commit rouvrirait la fenêtre que la revue P3 de
        // la Story 5.2 avait fermée sur `validate_invoice_handler` — une
        // suppression concurrente du brouillon, et l'appelant reçoit un `404`
        // alors que la dévalidation a bien eu lieu et a été auditée.
        //
        // ⚠️ La dévalidation ne touche pas `invoice_lines` : les lignes lues
        // avant l'`UPDATE` sont celles d'après.
        Ok((after, lines))
    }
    .await;

    match result {
        Ok(payload) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(payload)
        }
        Err(e) => {
            tx.rollback().await.map_err(map_db_error)?;
            Err(e)
        }
    }
}

/// Résultat d'une validation réussie (facture validée + lignes + écriture
/// comptable générée). Les lignes sont retournées pour permettre au
/// handler HTTP de construire la réponse sans re-fetch post-commit
/// (review P3 — évite une fenêtre de race sur les lignes).
///
/// ⚠️ Ce doc-comment s'était retrouvé **collé à `unvalidate`** — insérée juste
/// au-dessus sans ligne vide —, si bien que rustdoc l'attachait à elle et
/// laissait cette struct nue. Relevé en passe 2 de revue.
#[derive(Debug)]
pub struct ValidatedInvoice {
    pub invoice: Invoice,
    pub lines: Vec<InvoiceLine>,
    pub journal_entry: crate::entities::JournalEntryWithLines,
    /// Story 85-4a (AC-6) — les avertissements de la validation (`warnings` de
    /// la réponse, `vatWarnings` de l'audit) : ceux de l'écriture, `line`
    /// converti en position de ligne de facture, l'année non servie, le pays.
    pub warnings: Vec<serde_json::Value>,
    /// Story 72-6b (#2083) : `true` si la validation a **posé** le rôle « client »
    /// sur le contact de la facture (il ne l'avait pas) ; `false` s'il l'avait déjà.
    pub client_role_added: bool,
}

/// Génère les lignes d'écriture comptable de la validation d'une facture de
/// vente, **TVA due comprise** (Story 18-1b, axe b).
///
/// Produit, dans cet **ordre canonique** (le `line_order` est posé séquentiellement
/// par [`journal_entries::create_in_tx`]) :
/// - (0) **débit créance** (compte `receivable`) = `total_ht + total_vat` (TTC) ;
/// - (1..M) **crédit produit**, **une ligne par compte de produit effectif** dont le
///   montant agrégé est strictement `> 0`, triées par `account_id` croissant (itération
///   `BTreeMap` ASC) — Story 16-1a, décision D4. La somme de ces lignes vaut `total_ht`
///   (= `invoices.total_amount`, DC9) ;
/// - (M+1..N) **crédit TVA due** (compte `vat_payable`), **une ligne par taux** dont le
///   montant agrégé est strictement `> 0` (DC2 + F-OPUS-1), triées par taux croissant
///   (itération `BTreeMap` ASC).
///
/// Le **compte de produit effectif** d'une ligne est `line.revenue_account_id`, ou
/// `default_revenue_account_id` quand la ligne ne précise rien (`None`). Conséquence
/// voulue : les lignes `None` et celles qui désignent **explicitement** le compte par
/// défaut de la société fusionnent en une **seule** ligne de crédit — elles produisent
/// le même résultat comptable, elles doivent produire la même écriture (invariant D3-bis).
///
/// `total_vat` est la TVA **par taux du pied** (Story 85-3, AC-11), selon la règle de la
/// pièce (`regle`) : arrondie **par ligne** puis sommée pour une pièce `per_line` (DC7,
/// les pièces d'avant l'Epic 85, écriture inchangée), arrondie **une fois par taux** pour
/// une pièce `per_rate`. Le débit créance vaut donc `Pied.brut` et chaque ligne de TVA
/// la TVA du taux : l'écriture s'équilibre et reste égale au pied pour les deux règles.
/// La forme de l'écriture ne change pas.
///
/// # Équilibre par construction
///
/// Deux répartitions indépendantes, chacune neutre pour l'équilibre :
///
/// 1. **Le HT, ventilé par compte** (16-1a). `Σ_comptes (Σ_lignes line_total) = Σ_lignes
///    line_total = total_ht` **exactement** : la ventilation ne fait que partitionner les
///    mêmes `line_total`, et **aucun arrondi n'intervient sur le HT** (l'arrondi half-up
///    par ligne ne concerne que la TVA). Un compte dont l'agrégat vaut `0` est filtré et
///    contribue `0` — le filtre ne peut donc pas faire diverger la somme. Comme
///    `line_total >= 0` (F-OPUS-2), un agrégat nul implique que toutes ses lignes sont
///    nulles.
/// 2. **La TVA, ventilée par taux** (18-1b). `total_vat` est calculé sur **tous** les taux
///    (avant le filtre `> 0`). Chaque montant agrégé par taux est `>= 0`, donc un taux
///    filtré (montant `== 0`) contribue 0 au débit créance ET 0 aux crédits.
///
/// Le débit créance vaut `total_ht + total_vat` et somme exactement les **mêmes** montants
/// que l'ensemble des crédits (produits + TVA) → `Σ debit == Σ credit`, vérifié par
/// `create_in_tx`. Passer de une à M lignes de crédit produit ne change que la
/// **cardinalité** de l'écriture, jamais ses totaux.
///
/// # Erreurs
///
/// - [`DbError::ConfigurationRequired`] (`"default_vat_payable_account_id"`) si au moins
///   une ligne TVA due doit être émise (`total_vat > 0`) mais `vat_payable_account_id` est
///   `None`. Une facture sans TVA > 0 (tout à taux 0/exempt) **n'exige pas** ce compte.
///
/// # Hypothèse (F-OPUS-2) — avoirs hors-scope
///
/// Suppose `line.line_total >= 0` (factures de vente). Les avoirs / notes de crédit
/// (Epic 12) devront passer par une **contre-passation** (swap débit↔crédit), PAS par un
/// montant négatif (les contraintes `chk_jel_*_nonneg` l'interdisent) — **ne pas réutiliser
/// ce helper tel quel** pour les avoirs.
// Visibilité : `repositories::credit_notes` en a besoin pour le test qui
// vérifie que l'écriture de facture et sa contre-passation s'annulent **compte
// par compte** (Story 16-1a, D5). Ce test doit voir les deux générateurs à la
// fois, et c'est le garde-fou du mode de défaillance le plus grave de la story.
// Aucun appel de production hors de ce module.
//
// `pub(in crate::repositories)` et non `pub(crate)` (revue passe 3) : la portée
// couvre exactement le besoin — le module frère `credit_notes` — sans exposer à
// tout `kesh-db` un générateur qui court-circuiterait, s'il était appelé
// ailleurs, la re-validation D3/D3-bis et la matérialisation D2 de
// `validate_invoice`. La phrase ci-dessus devient une garantie du compilateur
// plutôt qu'une convention.
pub(in crate::repositories) fn generate_invoice_journal_lines(
    lines: &[InvoiceLine],
    regle: VatRounding,
    receivable_account_id: i64,
    default_revenue_account_id: i64,
    vat_payable_account_id: Option<i64>,
) -> Result<GeneratedLines, DbError> {
    use crate::entities::NewJournalEntryLine;
    use std::collections::{BTreeMap, BTreeSet};

    // Story 15-5d (C39) — les rôles de réglage effectivement écrits : la créance
    // toujours, la TVA due dans la seule branche qui l'écrit.
    let mut roles: BTreeSet<DesignatedRole> = BTreeSet::new();
    roles.insert(DesignatedRole::Receivable);

    let mut total_ht = Decimal::ZERO;
    // Montant HT agrégé par compte de produit effectif (Story 16-1a, D4).
    // `BTreeMap` : itération ASC native sur `account_id` → écritures
    // déterministes, donc tests stables. Même patron que `vat_by_rate`.
    let mut ht_by_account: BTreeMap<i64, Decimal> = BTreeMap::new();
    for line in lines {
        debug_assert!(
            line.line_total >= Decimal::ZERO,
            "F-OPUS-2 violé : line_total < 0 (ligne {}) — les avoirs passent par \
             contre-passation, pas ce helper",
            line.id
        );
        total_ht += line.line_total;
        // Repli sur le compte par défaut de la société : une ligne `None` et une
        // ligne désignant explicitement ce même compte tombent sur la MÊME clé,
        // donc fusionnent (invariant D3-bis).
        let effective_account = line
            .revenue_account_id
            .unwrap_or(default_revenue_account_id);
        *ht_by_account
            .entry(effective_account)
            .or_insert(Decimal::ZERO) += line.line_total;
    }

    // Montant TVA par taux du PIED (Story 85-3, AC-11), règle de la pièce : taux et
    // montants > 0, ordre ASC (ordre AC6) — la projection que le lecteur de la TVA
    // de la vente (avoir, solde) recoupe (Story 85-1, C-1-8). NE PAS réarrondir.
    let lignes_pied: Vec<LignePied> = lines
        .iter()
        .map(|l| LignePied {
            compte_id: Some(l.revenue_account_id.unwrap_or(default_revenue_account_id)),
            ..ligne_pied_de_facture(l)
        })
        .collect();
    let pied = pied_des_lignes(&lignes_pied, regle, ArrondiPied::Fige(Decimal::ZERO))?;
    let vat_by_rate = pied.tva_attendue_par_taux();
    let total_vat: Decimal = vat_by_rate.values().copied().sum();
    debug_assert_eq!(
        pied.brut,
        total_ht + total_vat,
        "débit créance = brut du pied"
    );

    let mut entry_lines = Vec::with_capacity(1 + ht_by_account.len() + vat_by_rate.len());
    // (0) Débit créance TTC = HT + TVA = brut du pied.
    entry_lines.push(NewJournalEntryLine {
        account_id: receivable_account_id,
        debit: pied.brut,
        credit: Decimal::ZERO,
        project_id: None,
        // Story 37-3a (AC-5) : les chemins automatiques n'écrivent qu'en CHF.
        foreign: None,
        vat: None,
    });
    // (1..M) Crédit produit HT, une ligne par compte effectif, montant > 0,
    // `account_id` croissant. Σ de ces lignes == total_ht (aucun arrondi sur le
    // HT — cf. « Équilibre par construction » ci-dessus).
    for (account_id, amount) in &ht_by_account {
        if *amount > Decimal::ZERO {
            entry_lines.push(NewJournalEntryLine {
                account_id: *account_id,
                debit: Decimal::ZERO,
                credit: *amount,
                project_id: None,
                foreign: None,
                vat: None,
            });
        }
    }

    // (2..N) Crédit TVA due par taux > 0. La config du compte TVA due n'est requise
    // QUE si une ligne doit réellement être émise (F-OPUS-1 + AC5).
    if total_vat > Decimal::ZERO {
        let vat_account = vat_payable_account_id.ok_or_else(|| {
            DbError::ConfigurationRequired("default_vat_payable_account_id".into())
        })?;
        roles.insert(DesignatedRole::VatPayable);
        for amount in vat_by_rate.values() {
            if *amount > Decimal::ZERO {
                entry_lines.push(NewJournalEntryLine {
                    account_id: vat_account,
                    debit: Decimal::ZERO,
                    credit: *amount,
                    project_id: None,
                    foreign: None,
                    vat: None,
                });
            }
        }
    }

    Ok(GeneratedLines {
        lines: entry_lines,
        roles,
    })
}

/// L'écriture de vente **avec l'arrondi à 5 centimes** (Story 25-4-c4-a, #494) :
/// [`generate_invoice_journal_lines`], puis, si `rounding` porte un écart non nul,
/// le débit de créance porté au **TTC arrondi** et l'écart en **ligne finale** sur
/// le compte de différences d'arrondi — au **crédit** s'il est positif (le total
/// monte), au **débit** s'il est négatif.
///
/// ⛔ **La créance reste la PREMIÈRE ligne au débit.** Le règlement manuel, le
/// solde du reste, le rapprochement et l'avoir la lisent par
/// `jel.debit > 0 ORDER BY jel.id LIMIT 1`
/// (`invoice_settlements::sale_receivable_account`) : un arrondi négatif, écrit
/// au débit, doit donc venir après elle.
///
/// ⛔ **L'arrondi reste la DERNIÈRE ligne** (Story 15-6a, #523). L'avoir l'y
/// relit et la recoupe avec l'arrondi figé sur la facture
/// (`invoice_settlements::sale_rounding_account`) : une ligne ajoutée après lui
/// bloquerait tous les avoirs de factures arrondies (`DbError::Invariant`).
pub(in crate::repositories) fn generate_invoice_journal_lines_rounded(
    lines: &[InvoiceLine],
    regle: VatRounding,
    receivable_account_id: i64,
    default_revenue_account_id: i64,
    vat_payable_account_id: Option<i64>,
    rounding: Option<(i64, Decimal)>,
) -> Result<GeneratedLines, DbError> {
    let mut generated = generate_invoice_journal_lines(
        lines,
        regle,
        receivable_account_id,
        default_revenue_account_id,
        vat_payable_account_id,
    )?;
    poser_l_arrondi(&mut generated, rounding);
    Ok(generated)
}

/// **La** pose de l'arrondi à 5 centimes d'une écriture de vente (Story
/// 25-4-c4-a ; extraite à la Story 85-4a pour être partagée par l'écriture
/// codée) : la créance, **première** ligne, portée au total arrondi, et l'écart
/// en **dernière** ligne — au crédit s'il est positif, au débit s'il est négatif.
fn poser_l_arrondi(generated: &mut GeneratedLines, rounding: Option<(i64, Decimal)>) {
    if let Some((account_id, amount)) = rounding.filter(|(_, a)| !a.is_zero()) {
        generated.lines[0].debit += amount;
        generated.lines.push(crate::entities::NewJournalEntryLine {
            account_id,
            debit: if amount < Decimal::ZERO {
                -amount
            } else {
                Decimal::ZERO
            },
            credit: if amount > Decimal::ZERO {
                amount
            } else {
                Decimal::ZERO
            },
            project_id: None,
            foreign: None,
            vat: None,
        });
    }
}

/// Story 85-4a (AC-8) — l'écriture **codée** d'une vente d'une année servie,
/// écrite à côté de [`generate_invoice_journal_lines_rounded`] (conservée pour
/// les années non servies), dans le même ordre invariant : la créance
/// (**première**, au débit, `Pied.brut` puis l'arrondi par [`poser_l_arrondi`],
/// d'où `Pied.total`), les bases par (compte, code) — par ligne chiffrée pour une
/// pièce `per_line` (C-4a-25) —, une ligne de TVA par (code, taux) non nulle sur
/// le compte de TVA due, puis l'arrondi (**dernière**). Le pied est calculé sur
/// les lignes **matérialisées** (compte effectif posé, 85-3 P2-L4) ; les crédits
/// viennent de `kesh_core::accounting::vat_lines::assembler_vente_codee`.
///
/// Story 86-4a (AC-3, AC-5, AC-7, C-4-1) — `ecriture` : en
/// [`EcritureTva::Tdfn`](super::sale_documents_vat::EcritureTva), les bases
/// sont TVA comprise (`assembler_vente_tdfn`), aucune ligne de TVA n'est écrite
/// et le rôle `VatPayable` n'est pas réclamé (aucun compte de TVA due exigé).
pub(in crate::repositories) fn generate_coded_invoice_journal_lines(
    lines: &[InvoiceLine],
    regle: VatRounding,
    receivable_account_id: i64,
    vat_payable_account_id: Option<i64>,
    rounding: Option<(i64, Decimal)>,
    ecriture: super::sale_documents_vat::EcritureTva,
) -> Result<GeneratedLines, DbError> {
    use super::sale_documents_vat::EcritureTva;
    use crate::entities::NewJournalEntryLine;
    use kesh_core::accounting::vat::line_vat_amount;
    use kesh_core::accounting::vat_lines::{
        LigneDeVenteCodee, assembler_vente_codee, assembler_vente_tdfn,
    };
    use std::collections::BTreeSet;

    let mut roles: BTreeSet<DesignatedRole> = BTreeSet::new();
    roles.insert(DesignatedRole::Receivable);
    let lignes_pied: Vec<LignePied> = lines.iter().map(ligne_pied_de_facture).collect();
    let pied = pied_des_lignes(&lignes_pied, regle, ArrondiPied::Fige(Decimal::ZERO))?;
    let avec_tva =
        ecriture == EcritureTva::Effective && pied.par_taux.iter().any(|t| t.tva > Decimal::ZERO);
    let compte_tva = if avec_tva {
        roles.insert(DesignatedRole::VatPayable);
        vat_payable_account_id.ok_or_else(|| {
            DbError::ConfigurationRequired("default_vat_payable_account_id".into())
        })?
    } else {
        0
    };
    let par_ligne: Vec<LigneDeVenteCodee> = match regle {
        VatRounding::PerLine => lines
            .iter()
            .filter(|l| super::sale_documents_vat::est_chiffree(l))
            .map(|l| {
                Ok(LigneDeVenteCodee {
                    position: l.position,
                    compte_id: l.revenue_account_id.ok_or_else(|| {
                        DbError::Invariant(format!("ligne {} sans compte de produit", l.id))
                    })?,
                    code_id: l.vat_code_id.ok_or_else(|| {
                        DbError::Invariant(format!("ligne {} sans code TVA", l.id))
                    })?,
                    montant: l.line_total,
                    // La fonction même que le pied somme en `per_line` (AC-5).
                    tva: line_vat_amount(l.line_total, l.vat_rate),
                })
            })
            .collect::<Result<_, DbError>>()?,
        VatRounding::PerRate => Vec::new(),
    };
    let par_ligne = matches!(regle, VatRounding::PerLine).then_some(par_ligne.as_slice());
    let credits = match ecriture {
        EcritureTva::Effective => assembler_vente_codee(&pied, par_ligne, compte_tva),
        EcritureTva::Tdfn => assembler_vente_tdfn(&pied, par_ligne),
    }
    .map_err(|e| DbError::Invariant(format!("écriture codée : {e}")))?;
    let mut entry_lines = Vec::with_capacity(1 + credits.len() + 1);
    entry_lines.push(NewJournalEntryLine {
        account_id: receivable_account_id,
        debit: pied.brut,
        credit: Decimal::ZERO,
        project_id: None,
        foreign: None,
        vat: None,
    });
    for c in credits {
        entry_lines.push(NewJournalEntryLine {
            account_id: c.compte_id,
            debit: Decimal::ZERO,
            credit: c.credit,
            project_id: None,
            foreign: None,
            vat: Some(c.vat),
        });
    }
    let mut generated = GeneratedLines {
        lines: entry_lines,
        roles,
    };
    poser_l_arrondi(&mut generated, rounding);
    Ok(generated)
}

/// Valide une facture brouillon : lui attribue un numéro définitif,
/// génère l'écriture comptable associée, et bascule son statut en
/// `validated`. Le tout dans une transaction atomique.
///
/// # Ordre des locks (canonique — Story 5.2, réécrit par la Story 15-5e1)
///
/// L'ordre **réel**, numéroté comme les étapes du code :
///
/// ```text
/// (1)        invoices                  FOR UPDATE sur la facture
/// (1 bis)    projects                  lu SANS verrou
/// (2)        company_invoice_settings  INSERT IGNORE puis FOR UPDATE
///                                      (get_or_create_default_in_tx)
/// (2 bis')   accounts                  compte de différences d'arrondi, FOR UPDATE,
///                                      seulement s'il y a un écart
/// (2 bis', suite) accounts             comptes désignés (créance, TVA due),
///                                      LOCK IN SHARE MODE (partagé), ORDER BY id
///                                      — Story 15-5d, lock_designated_accounts_in_tx ;
///                                      tous les candidats, même la TVA due d'une
///                                      facture sans TVA
/// (2 taux)   vat_rates                 lu SANS verrou — les taux des lignes chiffrées
///                                      à la date de la facture (Story tva1-2a)
/// (2 quater) accounts                  verrou PARTAGÉ sur le compte de produit par la
///                                      clé étrangère de invoice_lines.revenue_account_id,
///                                      SEULEMENT si une ligne n'a pas encore de compte
///                                      de produit (UPDATE invoice_lines de
///                                      matérialisation)
/// (2 différé) accounts                 comptes de TVA due DIFFÉRÉE candidats
///                                      (Story 87-1a), LOCK IN SHARE MODE, ORDER BY id,
///                                      SEULEMENT pour une année en contre-prestations
///                                      reçues (méthode effective) ; après (2 sexies)
/// (3)        fiscal_years              find_open_covering_date
/// (4)-(5)    invoice_number_sequences  le compteur, FOR UPDATE, SEULEMENT si la
///                                      facture n'a pas encore de numéro (une
///                                      revalidation reprend le sien sans le toucher)
/// (7)        journal_entries           create_in_tx — après l'exercice, le compteur des
///                                      écritures FOR UPDATE
///                                      (journal_entry_number_sequences) ; l'insertion
///                                      reprend des verrous PARTAGÉS : companies
///                                      (fk_journal_entries_company), chaque compte
///                                      écrit (fk_jel_account), chaque projet tagué
///                                      (fk_jel_project)
/// (8 bis)    contacts                  FOR UPDATE, après l'`UPDATE` de la facture
///                                      (Story 72-6b : pose du rôle « client »,
///                                      `contacts::ensure_client_in_tx`)
/// ```
///
/// **Cycles rares, sans perte, non codés** (Story 72-6b, revue P1, L-1). La pose
/// du rôle (8 bis) ajoute deux cycles possibles, tous deux rejoués sur
/// interblocage. (a) Un contact à la fois client et fournisseur : la création ou la
/// modification d'une facture fournisseur tient le contact `FOR UPDATE`
/// (`supplier_invoices::lock_supplier_in_tx`) puis demande un verrou partagé sur le
/// compte de ses lignes ; la validation tient le compte d'arrondi (2 bis') puis
/// demande le contact. Il faut un écart d'arrondi et une ligne fournisseur sur le
/// compte d'arrondi (6940 des plans livrés, de type charge). (b) Le repassage d'une
/// facture fournisseur annulée tient l'exercice puis le fournisseur et balaie les
/// exercices postérieurs ; une validation datée dans l'un d'eux le tient puis
/// demande le contact (selon le plan d'exécution, non rejoué).
///
/// L'étape (2 ter) ne prend aucun verrou. Le contrôle des taux, juste avant elle
/// (Story tva1-2a, #395), non plus : lecture simple dans la transaction, comme le
/// projet `(1 bis)` — aucun verrou neuf, donc aucune inversion d'ordre ; une
/// désactivation de taux commitée entre cette lecture et le commit de la
/// validation peut passer (fenêtre de la milliseconde, même dette acceptée que
/// le projet archivé, Story 19-4).
///
/// Les comptes désignés de `(2 bis', suite)` et les comptes de produit de
/// `(2 quater)` sont tous deux verrouillés **en partagé** : deux verrous
/// partagés sont compatibles, leur ordre relatif n'ouvre donc aucun cycle entre
/// eux, **quel que soit le type** des comptes. Ce n'est pas une disjonction de
/// types qui le garantit : le type d'un compte désigné est désormais refusé à
/// l'usage (Story 35-3, #537), mais **après** le verrou
/// ([`super::company_invoice_settings::DesignatedAccountsSnapshot`]), si bien
/// qu'un compte retypé peut encore se retrouver des deux côtés au moment où les
/// verrous se prennent (revue de code P1, B-3).
/// Le verrou des comptes désignés est
/// **partagé** : il suffit contre l'archivage et le passage à non imputable,
/// qui écrivent la ligne du compte, et il reste compatible avec les verrous
/// partagés que `fk_jel_account` pose sur ces comptes dans les flux qui
/// prennent l'exercice d'abord (règlement, solde du reste, rapprochement,
/// avoir). Il suit l'arrondi, comme le solde du reste (arrondi, puis TVA due).
/// Il **révise la limite L2** de D-A0 (Story 14-3b) pour la créance et la TVA
/// due.
///
/// **La règle.** Cet ordre est une **convention qui réduit la fréquence** des
/// interblocages entre les flux qui la suivent ; il ne peut pas les exclure,
/// puisque l'insertion des lignes de l'écriture reprend `accounts` **après**
/// l'exercice. La ligne des réglages, tenue `FOR UPDATE` jusqu'au commit,
/// ordonne la plupart des flux d'une même société ; un interblocage entre eux
/// reste possible — l'`INSERT IGNORE` d'une ligne déjà présente y pose un verrou
/// partagé, et deux transactions qui le tiennent puis demandent l'exclusif
/// s'interbloquent — et il est rejoué. **La défense est le rejeu des routes**
/// (enveloppes [`crate::retry::retry_on_deadlock`] et
/// `kesh_api::retry::retry_app_on_deadlock`, Story 15-5e1) : la victime d'un
/// 1213 est annulée en entier et rejouée sans que l'utilisateur le voie.
///
/// # Erreurs
///
/// - [`DbError::NotFound`] : facture absente ou hors scope company.
/// - [`DbError::IllegalStateTransition`] : statut ≠ `draft`.
/// - [`DbError::VatRatesNotValidAtDate`] (Story tva1-2a, #395) : un taux d'une
///   ligne chiffrée n'est pas en vigueur à `invoice.date` (échu, futur,
///   désactivé, inconnu), `basis = DocumentDate`. Dans l'ordre des refus : après
///   la pièce à zéro, le montant minimum et le compte d'arrondi, avant les
///   comptes de produit `(2 ter)`, l'exercice et les suivants. Rien n'est écrit.
/// - [`DbError::FiscalYearInvalid`] : aucun exercice ouvert pour `invoice.date`.
/// - [`DbError::ConfigurationRequired`] : comptes par défaut absents.
/// - [`DbError::OptimisticLockConflict`] : race sur l'UPDATE final (défensif).
/// - [`DbError::NumberFormatUnrenderable`] (Story 35-1, #948) : le numéro ne peut
///   pas être produit par le format des réglages — au rendu, juste après
///   l'exercice (trop long, accolade dans le nom de l'exercice, format illisible) ;
///   à l'UPDATE final, s'il est déjà attribué dans la société (`duplicate`). Une
///   facture qui reprend son numéro (dévalidée) n'y passe pas.
///
/// **Ordre des refus de la garde à l'usage** (Story 15-5d, #429). Le verrou de
/// `(2 bis', suite)` ne refuse rien, il ne déplace donc aucun refus. Le refus
/// des comptes désignés vient **après** tous les autres — total nul, montant
/// minimum, compte d'arrondi, comptes de produit des lignes (`(2 ter)` :
/// [`DbError::InvalidRevenueAccounts`], raison `NotPostable` pour un compte non
/// imputable), exercice ([`DbError::FiscalYearInvalid`], bien que le verrou le
/// précède), TVA due **absente** (`ConfigurationRequired` du générateur) — et
/// juste avant `create_in_tx`, sur les seuls rôles **écrits** (la TVA due
/// seulement si `total_vat > 0`) :
/// - [`DbError::InactiveOrInvalidAccounts`] : un compte désigné écrit absent,
///   d'une autre société ou archivé ;
/// - [`DbError::DesignatedAccountsWrongType`] : sinon, les comptes désignés
///   écrits dont le type n'est plus celui de leur réglage, tous nommés (400
///   `DESIGNATED_ACCOUNT_WRONG_TYPE`, Story 35-3) ;
/// - [`DbError::DesignatedAccountsNotPostable`] : sinon, les comptes désignés
///   écrits non imputables, tous nommés (400 `ACCOUNT_NOT_POSTABLE`).
///
/// **Ordre des refus en contre-prestations reçues** (Story 87-1a, AC-5) : la pièce
/// est codée comme en convenu, puis différée. (2 quinquies) `VAT_SALE_CODE_EXPECTED`,
/// rangs 1 à 7, `VAT_CODE_REQUIRED` ; (2 sexies) `DESIGNATED_ACCOUNT_WRONG_TYPE` par
/// le **rôle** du compte de TVA due ordinaire (le règlement y transférera la TVA) ;
/// (3) exercice ; numérotation ; `ConfigurationRequired` du générateur codé (le
/// compte de TVA due reste exigé, C-1a-6) ; **puis**
/// [`DbError::VatDeferredAccountMissing`] et
/// [`DbError::VatDeferredAccountAmbiguous`] (un seul compte actif, imputable, en
/// CHF porte le rôle `VatPayableDeferred`) ; puis la garde à l'usage sur les seuls
/// rôles encore écrits — la TVA due, différée, n'y est plus. Un refus après la
/// numérotation n'en consomme aucune (transaction annulée).
///
/// **Statut TVA** (Story 87-8) : une facture qui porte de la TVA hors de toute
/// inscription, ou dont l'année n'est pas réglée, se valide avec l'avertissement
/// `VAT_STATUS_TO_CONFIRM` ; pour le demander avant, [`validate_invoice_confirmed`].
pub async fn validate_invoice(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    acteur: Acteur,
) -> Result<ValidatedInvoice, DbError> {
    validate_invoice_confirmed(pool, company_id, invoice_id, acteur, None).await
}

/// [`validate_invoice`], avec l'accord de l'appelant sur le statut TVA (Story 87-8,
/// `acknowledgeVatStatus`), jugé juste après les contrôles de code (2 quinquies),
/// avant l'exercice et la numérotation : `Some(false)` →
/// [`DbError::VatStatusToConfirm`] s'il y a lieu, rien n'est écrit ; `Some(true)` →
/// validée, l'accord à l'audit ; `None` → validée et avertie. Sans effet quand rien
/// n'est à confirmer.
pub async fn validate_invoice_confirmed(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    acteur: Acteur,
    accord_statut_tva: Option<bool>,
) -> Result<ValidatedInvoice, DbError> {
    valider(
        pool,
        company_id,
        invoice_id,
        acteur,
        accord_statut_tva,
        None,
    )
    .await?
    .map_err(|refus| {
        tracing::error!(invoice_id, ?refus, "refus du lot des loyers hors du lot");
        DbError::Invariant(format!("facture {invoice_id} : refus du lot hors du lot"))
    })
}

/// Pourquoi la validation des loyers d'un mois laisse une facture (Story 80-5a-bis) :
/// un refus que [`validate_invoice`] ne connaît pas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusDuLotDeLoyers {
    /// Ce n'est pas une facture de loyer.
    PasUnLoyer,
    /// Des factures sans bail semblent payer la même période : leurs identifiants.
    /// L'utilisateur juge, et valide celle-ci seule si elle est due.
    AutresFactures(Vec<i64>),
}

/// Valide une facture **de loyer** dans le lot d'un mois (Story 80-5a-bis) : le chemin
/// de [`validate_invoice`], pour la seule `version` que l'utilisateur a vue.
///
/// Sous le verrou de la facture, sans aucune lecture avant lui, et dans cet ordre :
/// introuvable, pas un loyer, statut, `version` ([`DbError::OptimisticLockConflict`]),
/// autre facture de la même période, puis les refus de la validation, statut TVA à
/// confirmer compris ([`DbError::VatStatusToConfirm`]).
pub async fn validate_rent_invoice(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    version: i32,
    acteur: Acteur,
) -> Result<Result<ValidatedInvoice, RefusDuLotDeLoyers>, DbError> {
    // Le lot ne confirme rien à la place de l'utilisateur : une facture dont le statut TVA
    // est à confirmer reste brouillon, et se valide depuis sa fiche.
    valider(
        pool,
        company_id,
        invoice_id,
        acteur,
        Some(false),
        Some(version),
    )
    .await
}

/// Le corps commun de [`validate_invoice`] (`version_vue` nulle, aucun refus du lot) et
/// de [`validate_rent_invoice`].
async fn valider(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    acteur: Acteur,
    accord_statut_tva: Option<bool>,
    version_vue: Option<i32>,
) -> Result<Result<ValidatedInvoice, RefusDuLotDeLoyers>, DbError> {
    use crate::entities::{Journal, NewJournalEntry};
    use crate::repositories::{
        company_invoice_settings, fiscal_years, invoice_number_sequences, journal_entries,
    };

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // (1) Lock facture + check draft.
        let invoice_before = sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
            "{FIND_INVOICE_SCOPED_SQL} FOR UPDATE"
        )))
        .bind(invoice_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let invoice_before = match invoice_before {
            None => return Err(DbError::NotFound),
            Some(inv) if version_vue.is_some() && inv.lease_kind != Some(LeaseKind::Rent) => {
                return Ok(Err(RefusDuLotDeLoyers::PasUnLoyer));
            }
            Some(inv) if inv.status != "draft" => {
                return Err(DbError::IllegalStateTransition(format!(
                    "impossible de valider une facture de statut '{}'",
                    inv.status
                )));
            }
            Some(inv) if version_vue.is_some_and(|vue| vue != inv.version) => {
                return Err(DbError::OptimisticLockConflict);
            }
            Some(inv) => inv,
        };
        if version_vue.is_some() {
            let periodes =
                lease_invoices::periodes_des_brouillons(&mut tx, &[&invoice_before]).await?;
            let autres = lease_invoices::autres_factures(&mut tx, company_id, &periodes).await?;
            let ids: Vec<i64> = autres.into_iter().flatten().map(|f| f.id).collect();
            if !ids.is_empty() {
                return Ok(Err(RefusDuLotDeLoyers::AutresFactures(ids)));
            }
        }

        let mut lines_before = fetch_lines(&mut tx, invoice_id).await?;

        // (1 bis) Story 19-4 — re-validation du projet analytique AU POSTING :
        // le projet peut avoir été archivé entre le brouillon et la validation,
        // et toute nouvelle entrée au grand livre doit être sur projet actif
        // (équivalence avec 19-3 où création fournisseur = posting immédiat).
        // SELECT simple SANS verrou, volontairement : on détient déjà la ligne
        // facture (FOR UPDATE ci-dessus) — prendre le sentinel companies ici
        // créerait une inversion ABBA avec create/update (qui prennent
        // sentinel AVANT la ligne facture). La race d'archivage résiduelle
        // (fenêtre ms) est la même dette LOW acceptée qu'en 19-3 (LOW-1).
        // Existence/company déjà garanties (FK + validation à la pose du tag).
        if let Some(pid) = invoice_before.project_id {
            let archived: Option<bool> =
                sqlx::query_scalar("SELECT archived FROM projects WHERE id = ? AND company_id = ?")
                    .bind(pid)
                    .bind(company_id)
                    .fetch_optional(&mut *tx)
                    .await
                    .map_err(map_db_error)?;
            match archived {
                None => return Err(DbError::NotFound),
                Some(true) => {
                    return Err(DbError::IllegalStateTransition(
                        "le projet analytique est archivé".into(),
                    ));
                }
                Some(false) => {}
            }
        }

        // (2) Config company (lazy create si absente).
        let settings =
            company_invoice_settings::get_or_create_default_in_tx(&mut tx, company_id).await?;

        let receivable_account_id = settings.default_receivable_account_id.ok_or_else(|| {
            DbError::ConfigurationRequired("default_receivable_account_id".into())
        })?;
        let revenue_account_id = settings
            .default_revenue_account_id
            .ok_or_else(|| DbError::ConfigurationRequired("default_revenue_account_id".into()))?;

        // (2 bis) Story 16-1a (D4-bis / AC13-bis) — pièce entièrement à zéro.
        //
        // `validate_line` autorise `unit_price = 0`, donc une facture dont
        // toutes les lignes sont à zéro est constructible. Elle produisait
        // jusqu'ici une ligne d'écriture `debit = 0, credit = 0` qui viole
        // `chk_jel_debit_credit_exclusive` → **500 SQL**. Le filtre `> 0` de la
        // ventilation change la forme du défaut sans le corriger (il ne reste
        // plus qu'une ligne de créance à zéro). On ferme donc le trou ici, avec
        // une erreur métier actionnable, avant toute construction d'écriture.
        //
        // `total_ht == 0` suffit à caractériser le cas : `line_total >= 0`
        // (CHECK DB), donc une somme nulle implique que **toutes** les lignes
        // sont nulles, donc que la TVA l'est aussi.
        let total_ht: Decimal = lines_before.iter().map(|l| l.line_total).sum();
        if total_ht == Decimal::ZERO {
            return Err(DbError::InvalidInput("invoiceTotalZero".into()));
        }

        // (2 bis') Story 25-4-c4-a (#494) — l'arrondi à 5 centimes, calculé ICI,
        // avant toute écriture, et figé plus bas sur la facture. Dans cet ordre :
        // un total ARRONDI nul (pièce minuscule, 0.02 → 0.00) est refusé comme une
        // pièce à zéro, AVANT de réclamer un compte d'arrondi qu'elle ne mérite pas ;
        // puis, s'il y a un écart, le compte, sous le verrou de la facture (1).
        // Story 85-3 (AC-8) : le pied de la pièce, selon SA règle (figée à la
        // création, C-3-2), arrondi CALCULÉ sur son brut — celui que la
        // validation fige et que l'écriture, la QR et le PDF reprennent.
        //
        // Story 115-3b : une facture émise ailleurs ne suit aucun réglage de la
        // société. Son total est celui de l'original ; l'écart admis avec les lignes
        // devient son arrondi, un écart plus grand refuse.
        let externe = comparaison_externe(&invoice_before, &lines_before)?;
        let mut pied_valide = pied_des_lignes(
            &lines_before
                .iter()
                .map(ligne_pied_de_facture)
                .collect::<Vec<_>>(),
            invoice_before.vat_rounding,
            match externe {
                Some(_) => ArrondiPied::Fige(Decimal::ZERO),
                None => ArrondiPied::Calcule {
                    actif: settings.round_to_5_centimes,
                },
            },
        )?;
        if pied_valide.total.is_zero() {
            return Err(DbError::InvalidInput("invoiceTotalZero".into()));
        }
        if let Some(c) = &externe {
            exiger_les_ecarts_admis(c)?;
            pied_valide = pied_valide.avec_arrondi(c.arrondi());
            // Un original à 0.00 sur des lignes de 0.02 : aucune créance à écrire.
            if pied_valide.total.is_zero() {
                return Err(DbError::InvalidInput("invoiceTotalZero".into()));
            }
        }
        let rounding_amount = pied_valide.arrondi;
        // (2 bis'') Story 25-4-e (#495) — le montant minimum, comparé au total
        // ARRONDI (celui que le client paiera ; le brut si l'arrondi est désactivé),
        // avant de réclamer un compte d'arrondi. Égal au seuil : accepté.
        //
        // ⛔ Comparé AU CENTIME (revue de code P1, lentille A) : arrondi désactivé, le
        // total garde jusqu'à quatre décimales, et 4.995 aurait été refusé sous un
        // seuil de 5.00 avec un message affichant « 5.00 inférieur à 5.00 ». Le
        // montant comparé est celui que le client paie, et celui que le message nomme.
        if let Some(minimum) = settings.minimum_invoice_amount
            && externe.is_none()
        {
            let total = kesh_core::types::Money::new(pied_valide.total)
                .round_to_centimes()
                .amount();
            if total < minimum {
                return Err(DbError::InvoiceBelowMinimum { total, minimum });
            }
        }
        let rounding = if rounding_amount.is_zero() {
            None
        } else {
            let account_id = company_invoice_settings::rounding_account_for_write(
                &mut tx,
                company_id,
                crate::errors::RoundingContext::Issuance,
            )
            .await?;
            Some((account_id, rounding_amount))
        };

        // (2 bis', suite) Story 15-5d (#429) — les comptes DÉSIGNÉS que cette
        // validation peut écrire (créance, TVA due), verrouillés EN PARTAGÉ
        // (`LOCK IN SHARE MODE`, `ORDER BY id`), après le compte d'arrondi et
        // AVANT l'exercice (3). Rien n'est refusé ici : le contrôle des seuls
        // rôles écrits vient après la génération (7). Pourquoi partagé, pourquoi
        // à cette place : doc-comment de `lock_designated_accounts_in_tx`.
        let designated = company_invoice_settings::lock_designated_accounts_in_tx(
            &mut tx,
            company_id,
            &DesignatedRole::candidate_ids(&DesignatedRole::SALE, &settings),
        )
        .await?;

        // (2 taux) Story tva1-2a (#395, AC-5, choix C-2-4) — les taux des lignes
        // chiffrées, à la date de la facture, par le contrôle unique du dépôt.
        // Avant toute consommation de numéro ou écriture : c'est ce qui refuse un
        // brouillon saisi avant la mise à jour à un taux hors date, et un taux
        // désactivé entre l'enregistrement et la validation. Lecture SANS verrou,
        // dans la transaction (`&mut *tx` : sous REPEATABLE READ, le pool ne
        // verrait pas le même état) — cf. doc-comment, ordre des locks.
        // Taux suisses seuls (Story 81-1c, C-1c-14).
        super::vat_rates::ensure_rates_valid(
            &mut *tx,
            company_id,
            kesh_core::accounting::juridiction::Juridiction::CH,
            super::vat_rates::PorteeTaux::ALaDate(invoice_before.date),
            crate::errors::VatRateBasis::DocumentDate,
            &super::vat_rates::rates_of_priced_lines(&lines_before),
        )
        .await?;

        // (2 ter) Story 16-1a (AC8, AC8-bis) — re-validation AU POSTING des
        // comptes de produit effectivement postés.
        //
        // Nécessaire même si la saisie a déjà contrôlé : entre le brouillon et
        // la validation, un compte a pu être archivé, retypé (`Revenue →
        // Expense`, jamais vérifié par `create_in_tx`) ou rendu non-imputable.
        //
        // L'ensemble contrôlé est celui des comptes **effectivement postés** :
        // les comptes explicites des lignes, PLUS le compte par défaut de la
        // société dès qu'au moins une ligne est `NULL`. Sans ce second terme,
        // le seul cas qui existe en production aujourd'hui — toutes les lignes
        // à `NULL` — échapperait entièrement au contrôle, et un défaut archivé
        // ou retypé retomberait sur le `400 INACTIVE_OR_INVALID_ACCOUNTS`
        // générique et anonyme que cette re-validation existe pour éliminer.
        //
        // `SELECT` **sans `FOR UPDATE`**, volontairement : on détient déjà la
        // ligne facture (FOR UPDATE en (1)) — prendre le sentinel `companies`
        // ici créerait l'inversion ABBA que documente la re-validation du
        // projet analytique ci-dessus. La race d'archivage résiduelle (fenêtre
        // ms) est la même dette LOW acceptée qu'en 19-3 / 19-4.
        //
        // `settings` est déjà chargé : on le réutilise, on ne relit pas.
        {
            // Story 49-1a (AC8 a, d) : seules les lignes chiffrées postent ; un
            // commentaire (compte `NULL` par contrainte) ne fait pas exiger le
            // compte par défaut.
            let mut sites = explicit_line_account_sites(&lines_before, |l| {
                l.line_type
                    .is_priced()
                    .then_some(l.revenue_account_id)
                    .flatten()
            });
            if lines_before.iter().any(priced_line_without_account) {
                // `None` en numéro de ligne : aucune ligne ne porte ce compte,
                // le message le nomme « le compte de produit par défaut de la
                // société ».
                sites.push((None, revenue_account_id));
            }
            validate_line_revenue_accounts_in_tx(
                &mut tx,
                company_id,
                &sites,
                settings.default_revenue_account_id,
            )
            .await?;
        }

        // (2 quater) Story 16-1a (D2 / AC9-bis) — MATÉRIALISATION du compte
        // effectif, dans la même transaction, AVANT la création de l'écriture.
        //
        // Sans elle, une ligne `NULL` resterait une **référence tardive à un
        // état de configuration mutable** : la facture crédite le défaut tel
        // qu'il est à T1, puis l'avoir — qui recopie `NULL` dans son snapshot —
        // débite le défaut tel qu'il est à T2. Si l'administrateur a changé le
        // défaut entre-temps, les deux écritures ne s'annulent plus et laissent
        // un résidu permanent : bilan équilibré, compte de résultat faux,
        // aucun signal.
        //
        // Après ce point, la facture est **auto-descriptive** et le système n'a
        // plus qu'un seul instant de résolution. Portée exacte : les factures
        // validées **par ce chemin**. Celles validées avant le déploiement n'y
        // repassent jamais (`update` rejette tout statut ≠ `draft`) : c'est le
        // backfill de la Story 16-1a-bis qui les a reprises, hors de ce chemin.
        // Il en reste `NULL` (écriture retouchée à la main, facture
        // `cancelled`), donc ne JAMAIS écrire de post-condition globale du type
        // `COUNT(*) = 0` sur `invoice_lines` : elle serait fausse.
        // État des lignes AVANT matérialisation, figé pour le seul snapshot
        // d'audit « before » (bloc 9). `lines_before` est mutée juste en
        // dessous et ne peut donc plus témoigner de l'état d'origine : sans
        // cette copie, `before` et `after` afficheraient tous deux le compte
        // matérialisé, et la transition `NULL` → compte effectif — la seule
        // que cette story introduit — deviendrait irrécupérable depuis le
        // journal d'audit.
        let lines_pre_materialization = lines_before.clone();

        // Story 49-1a (AC8 b) : `AND line_type = 'priced'` est OBLIGATOIRE —
        // poser un compte sur un commentaire violerait
        // `chk_invoice_lines_unpriced_neutral` (500 SQL à la validation).
        if lines_before.iter().any(priced_line_without_account) {
            sqlx::query(
                "UPDATE invoice_lines SET revenue_account_id = ? \
                 WHERE invoice_id = ? AND revenue_account_id IS NULL AND line_type = 'priced'",
            )
            .bind(revenue_account_id)
            .bind(invoice_id)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?;

            // La copie en mémoire doit suivre : `lines_before` a été chargée
            // AVANT cet UPDATE et sert ensuite deux fois — pour le snapshot
            // d'audit « after », et comme `ValidatedInvoice.lines` rendu tel
            // quel dans la réponse HTTP, délibérément non re-fetché post-commit
            // (garantie anti-race documentée sur `ValidatedInvoice`). Sans
            // cette mutation, l'audit et la réponse afficheraient `null` pour
            // des lignes que la base vient de matérialiser — contredisant
            // l'invariant que la story introduit. Mutation en mémoire, donc,
            // et surtout PAS de re-fetch DB.
            //
            // Le snapshot « before » n'est PAS concerné : il lit
            // `lines_pre_materialization`, figée juste au-dessus.
            for line in &mut lines_before {
                if priced_line_without_account(line) {
                    line.revenue_account_id = Some(revenue_account_id);
                }
            }
        }

        // (2 quinquies) Story 85-4a (AC-7) — les contrôles de code, sur les
        // POSITIONS des lignes de facture (comptes matérialisés ci-dessus) :
        // statut TVA de la date, genre de toutes les lignes codées, rangs 1 à 7
        // de l'Epic 81 (avertissements jetés), puis `VAT_CODE_REQUIRED`. Avant
        // l'exercice et la numérotation : un refus annule tout, matérialisation
        // comprise, sans consommer de numéro. Lectures non verrouillantes.
        let (service, statut) = super::sale_documents_vat::controler_validation(
            &mut tx,
            company_id,
            invoice_before.date,
            &lines_before,
        )
        .await?;
        // (2 quinquies bis) Story 87-8 — le statut TVA à confirmer.
        let avis_statut_tva = super::sale_documents_vat::AvisStatutTva::de(
            &statut,
            invoice_before.date,
            pied_valide.par_taux.iter().map(|t| t.tva).sum(),
        );
        if let (Some(avis), Some(false)) = (avis_statut_tva, accord_statut_tva) {
            return Err(DbError::VatStatusToConfirm(avis));
        }
        // (2 sexies) Story 85-4a (Q-4a-3, tranchée par le coordinateur) — une
        // année servie écrit ses lignes de TVA sur le compte de TVA due désigné,
        // que le contrôle de l'Epic 81 (rangs 6 et 6 bis) exige au rôle
        // `VatPayable`. Un compte sans ce rôle (ou au rôle d'une TVA étrangère)
        // est refusé ICI, avant l'exercice et la numérotation, en nommant le
        // compte (`400 DESIGNATED_ACCOUNT_WRONG_TYPE`), et non à la seconde passe.
        // `match` exhaustif sans bras `_` (AC-8) : une variante neuve rougit ici.
        let ecrit_une_tva_codee = match service {
            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::Servi => {
                pied_valide.par_taux.iter().any(|t| t.tva > Decimal::ZERO)
            }
            // Story 86-4a (AC-7, test 9) : en TDFN, aucune ligne de TVA due.
            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::ServiParTdfn
            | kesh_core::accounting::vat_lines::ServiceDocumentsCodes::NonAssujetti
            | kesh_core::accounting::vat_lines::ServiceDocumentsCodes::NonServi(_) => false,
        };
        if ecrit_une_tva_codee {
            super::sale_documents_vat::controler_le_role_de_la_tva_due(
                &mut tx,
                company_id,
                settings.default_vat_payable_account_id,
            )
            .await?;
        }
        // (2 différé) Story 87-1a (AC-5) — année en contre-prestations reçues
        // (méthode effective et reçu, `est_recu`, statut de (2 quinquies), lu à
        // `invoice.date` : C-0-6, C-1a-17) : les comptes de TVA due DIFFÉRÉE
        // candidats, verrouillés EN PARTAGÉ, après (2 sexies) et avant l'exercice.
        // Rien n'est refusé ici : le choix et ses refus viennent après la
        // génération (`vat_received::appliquer_mode_recu`). Hors reçu, rien n'est lu.
        let candidats_differes = super::vat_received::CandidatsDifferes::lire_in_tx(
            &mut tx, company_id, &statut, true, false,
        )
        .await?;

        // (3) Fiscal year ouvert couvrant invoice.date.
        let fy = fiscal_years::find_open_covering_date(&mut tx, company_id, invoice_before.date)
            .await?
            .ok_or(DbError::FiscalYearInvalid)?;

        // (4) et (5) — LE NUMÉRO : tiré du compteur, ou REPRIS s'il existe.
        //
        // ⛔ **Une facture dévalidée garde son numéro** (Story 25-2-b-1, #440),
        // et la revalidation le reprend **sans toucher au compteur**. Tirer un
        // numéro neuf à chaque cycle en brûlerait un : `invoice_number_sequences`
        // ne redescend jamais, et la séquence des FACTURES se creuserait de
        // trous — précisément le défaut que la 25-2-c a fermé pour les écritures.
        //
        // ⚠️ Le compteur n'est donc **pas** verrouillé sur ce chemin : une
        // revalidation ne sérialise plus rien, et c'est voulu — elle ne consomme
        // aucun numéro.
        //
        // ⚠️ `year` se calcule AVANT le `match` : il sert aussi au libellé de
        // l'écriture, plus bas, y compris quand le numéro est repris.
        let year = fy
            .start_date
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .ok()
            .ok_or_else(|| {
                DbError::Invariant(format!(
                    "fiscal_year start_date inattendu : {}",
                    fy.start_date
                ))
            })?;
        let invoice_number = match invoice_before.invoice_number.clone() {
            Some(numero) => numero,
            None => {
                let seq =
                    invoice_number_sequences::next_number_for(&mut tx, company_id, fy.id).await?;
                // Story 35-1 (#948, D4) : un numéro impossible à produire est un
                // refus typé (400 `NUMBER_FORMAT_UNRENDERABLE`), non un 500 ; la
                // transaction est annulée et le numéro tiré avec elle.
                invoice_format::render(&settings.invoice_number_format, year, &fy.name, seq)
                    .map_err(|e| {
                        DbError::number_render_failed(
                            NumberedDocument::Invoice,
                            &e,
                            &settings.invoice_number_format,
                            &fy.name,
                        )
                    })?
            }
        };

        // (6) Contact name pour le libellé écriture ; Story 85-4a (AC-12) : le
        // pays de l'adresse (`address_country`, jamais `contacts.country`, qui
        // vaut toujours `CH`) et le numéro TVA, figés plus bas sur la facture.
        let (contact_name, supply_country, customer_vat_number): (
            String,
            Option<String>,
            Option<String>,
        ) = sqlx::query_as(
            "SELECT name, address_country, vat_number FROM contacts \
             WHERE id = ? AND company_id = ?",
        )
        .bind(invoice_before.contact_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| {
            // Review P10 : la FK contacts n'est pas ON DELETE CASCADE
            // côté invoices, mais un contact archivé/supprimé par une
            // voie directe (maintenance, cross-company bug) remonterait
            // 500 Invariant. On préfère 404 NotFound (surface client
            // actionnable) — le handler mappe déjà NotFound → 404.
            let _ = invoice_before.contact_id; // ID présent dans le log log au niveau handler
            DbError::NotFound
        })?;

        let entry_description = invoice_format::render_journal_entry_description(
            &settings.journal_entry_description_template,
            year,
            &invoice_number,
            &contact_name,
        );

        // (7) Créer l'écriture comptable dans la même tx — TVA due comprise
        // (Story 18-1b). La génération des lignes (créance TTC + produit HT + N
        // lignes TVA due par taux) est centralisée dans le helper, pour qu'Epic 16
        // (compte produit par ligne) s'y branche sans 2e refactor de cette fonction.
        let journal: Journal = settings.default_sales_journal;

        // Story 85-4a (AC-8, AC-9) — le générateur choisi par le verdict du
        // prédicat partagé, `match` exhaustif sans bras `_` (une variante neuve,
        // 86-4a, rougit ici) : codé pour une année servie, l'ancien sinon, avec
        // `VAT_DOCUMENT_NOT_CODED` pour une année assujettie non servie.
        let mut warnings: Vec<serde_json::Value> =
            avis_statut_tva.iter().map(|a| a.avertissement()).collect();
        // Story 115-3b : l'écart de TVA admis, et l'original qui manque encore.
        if let Some(c) = &externe {
            warnings.extend(avertissement_tva_externe(c));
            if invoice_before.pdf_sha256.is_none() {
                warnings.push(serde_json::json!({ "code": "INVOICE_ORIGINAL_PDF_MISSING" }));
            }
        }
        let mut generated = match service {
            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::Servi => {
                generate_coded_invoice_journal_lines(
                    &lines_before,
                    invoice_before.vat_rounding,
                    receivable_account_id,
                    settings.default_vat_payable_account_id,
                    rounding,
                    super::sale_documents_vat::EcritureTva::Effective,
                )?
            }
            // Story 86-4a (AC-7) : TDFN ou forfait convenus, TVA comprise.
            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::ServiParTdfn => {
                generate_coded_invoice_journal_lines(
                    &lines_before,
                    invoice_before.vat_rounding,
                    receivable_account_id,
                    settings.default_vat_payable_account_id,
                    rounding,
                    super::sale_documents_vat::EcritureTva::Tdfn,
                )?
            }
            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::NonServi(raison) => {
                warnings.push(super::sale_documents_vat::avertissement_document_non_code(
                    raison,
                ));
                generate_invoice_journal_lines_rounded(
                    &lines_before,
                    invoice_before.vat_rounding,
                    receivable_account_id,
                    revenue_account_id,
                    settings.default_vat_payable_account_id,
                    rounding,
                )?
            }
            kesh_core::accounting::vat_lines::ServiceDocumentsCodes::NonAssujetti => {
                generate_invoice_journal_lines_rounded(
                    &lines_before,
                    invoice_before.vat_rounding,
                    receivable_account_id,
                    revenue_account_id,
                    settings.default_vat_payable_account_id,
                    rounding,
                )?
            }
        };
        // Story 87-1a (AC-4, AC-5) — en reçu, base et TVA en rôles différés, la
        // TVA sur le compte différé ; le rôle désigné `VatPayable`, plus écrit, est
        // retiré des rôles que juge `check_written` (C-1a-6). Ses refus
        // (`VatDeferredAccountMissing`, `…Ambiguous`) suivent ceux du générateur
        // (`ConfigurationRequired`) et précèdent ceux de `check_written`. Hors
        // reçu : rien.
        super::vat_received::appliquer_mode_recu(
            &mut tx,
            company_id,
            &statut,
            &mut generated,
            &candidats_differes,
        )
        .await?;
        // Le groupe → code des lignes codées, pour convertir `line` des
        // avertissements de l'écriture réelle (AC-6).
        let code_du_groupe: std::collections::HashMap<i16, i64> = generated
            .lines
            .iter()
            .filter_map(|l| l.vat.as_ref().map(|v| (v.group, v.code_id)))
            .collect();
        // Story 15-5d (#429) — la garde à l'usage : les seuls comptes de réglage
        // que l'écriture écrit (la TVA due seulement si `total_vat > 0`), sur
        // l'instantané verrouillé en (2 bis', suite). Absent ou archivé →
        // `InactiveOrInvalidAccounts` ; sinon, type contraire au réglage →
        // `DesignatedAccountsWrongType` (Story 35-3) ; sinon, non imputable →
        // `DesignatedAccountsNotPostable`.
        designated.check_written(&generated.roles, &settings)?;
        let entry_lines = generated.lines;

        let je = journal_entries::create_in_tx(
            &mut tx,
            fy.id,
            // L'acteur de l'appelant, clé d'API comprise (Story 110-2, #431).
            acteur,
            NewJournalEntry {
                company_id,
                entry_date: invoice_before.date,
                journal,
                description: entry_description,
                // Story 19-4 : le tag document-level de la facture est propagé
                // sur toutes les lignes de l'écriture de vente (via le bind
                // `line.project_id.or(new.project_id)` de create_in_tx).
                project_id: invoice_before.project_id,
                lines: entry_lines,
            },
            // Flux automatique (validation de facture) : garde de postabilité
            // désactivée (Story 14-3b, D-A0) — poste sur des comptes de config.
            false,
        )
        .await
        // Story 85-4a (AC-7) : un refus de codage de cette seconde passe est un
        // défaut structurel — les lignes d'écriture sont déduites de celles que
        // le pré-contrôle vient de passer.
        .map_err(|e| match e {
            DbError::VatLineRefused(r) => {
                tracing::error!(
                    invoice_id,
                    code = r.code.as_str(),
                    ligne = r.ligne,
                    "écriture codée de la validation refusée à la seconde passe"
                );
                DbError::Invariant(format!(
                    "écriture codée refusée à la seconde passe : {} (ligne {})",
                    r.code.as_str(),
                    r.ligne
                ))
            }
            autre => autre,
        })?;
        warnings.extend(super::sale_documents_vat::avertissements_de_l_ecriture(
            &je.vat_warnings,
            &code_du_groupe,
            &lines_before,
        ));
        warnings.extend(
            super::sale_documents_vat::avertissements_pays_figes(
                &mut tx,
                company_id,
                &super::sale_documents_vat::ClientDuDocument {
                    pays: supply_country.clone(),
                    numero_tva: customer_vat_number.clone(),
                },
                &lines_before,
            )
            .await?,
        );
        // Story 85-6b1 (AC-7, AC-8) — la case d'autoliquidation FIGÉE : la proposition
        // sur les codes des lignes et les valeurs que la validation fige, par la même
        // fonction qu'au brouillon ; la case effective (le choix du brouillon, sinon la
        // proposition) s'écrit dans l'UPDATE ci-dessous, ses avertissements à côté.
        let case = super::sale_documents_vat::case_autoliquidation(
            &mut *tx,
            company_id,
            &super::sale_documents_vat::ClientDuDocument {
                pays: supply_country.clone(),
                numero_tva: customer_vat_number.clone(),
            },
            &super::sale_documents_vat::LigneDuDocument::de_la_facture(&lines_before),
            invoice_before.reverse_charge,
        )
        .await?;
        warnings.extend(case.avertissements);
        // Story 87-6a1 (revue P2, M-1) : la TVA que cette écriture porte au différé
        // alors que la transition vers le convenu est passée — jamais un refus.
        warnings.extend(
            super::vat_mode_transitions::signaler_differe_remis_in(
                &mut tx,
                company_id,
                super::vat_mode_transitions::COTES_CLIENT,
                &[je.entry.id],
                invoice_before.date,
            )
            .await
            .iter()
            .map(|r| r.avertissement()),
        );

        // (8) UPDATE invoices → validated.
        // Review Q5 (pass 2) : le check `status = 'draft'` dans le WHERE est
        // redondant avec le `SELECT ... FOR UPDATE` de (1) qui garantit que
        // `invoice_before.status = 'draft'` jusqu'au commit. Conservé en
        // défense en profondeur contre un refactor futur qui retirerait le
        // FOR UPDATE initial (le check version suffit mais est moins robuste
        // si le lock disparaît).
        let rows = sqlx::query(
            "UPDATE invoices SET status = 'validated', invoice_number = ?, \
             journal_entry_id = ?, rounding_amount = ?, supply_country = ?, \
             customer_vat_number = ?, reverse_charge = ?, version = version + 1 \
             WHERE id = ? AND company_id = ? AND version = ? AND status = 'draft'",
        )
        .bind(&invoice_number)
        .bind(je.entry.id)
        .bind(rounding_amount)
        // Story 85-4a (AC-12) : pays et numéro TVA du client FIGÉS ; `NULL`
        // s'il n'en a pas (jamais un `CH` par défaut, C-4a-4).
        .bind(&supply_country)
        .bind(&customer_vat_number)
        // Story 85-6b1 (AC-7) : la case effective, figée (jamais `NULL` désormais).
        .bind(case.effective)
        .bind(invoice_id)
        .bind(company_id)
        .bind(invoice_before.version)
        .execute(&mut *tx)
        .await
        // Story 35-1 (#948, D5) : un numéro déjà attribué dans la société
        // (`uq_invoices_number`) — format sans compteur, sans exercice sur deux
        // exercices… — est le refus typé de D4, cause `duplicate`, et non le
        // générique `409 RESOURCE_CONFLICT`. Un numéro repris (facture dévalidée)
        // est celui de la même ligne : il ne heurte rien.
        .map_err(|e| {
            map_db_error(e).into_number_duplicate(
                "uq_invoices_number",
                NumberedDocument::Invoice,
                &settings.invoice_number_format,
                &fy.name,
                &invoice_number,
            )
        })?
        .rows_affected();

        if rows == 0 {
            // Défensif : race entre SELECT FOR UPDATE et UPDATE (ne devrait pas arriver).
            return Err(DbError::OptimisticLockConflict);
        }

        let invoice_after = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
            .bind(invoice_id)
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;

        // (8 bis) Story 72-6b (#2083, D1) : valider une facture pose le rôle
        // « client » du contact, dans cette transaction, avant l'audit
        // `invoice.validated` (la ligne `contact.updated` le précède).
        let client_role_added = super::contacts::ensure_client_in_tx(
            &mut tx,
            company_id,
            invoice_before.contact_id,
            invoice_id,
            acteur,
        )
        .await?;

        // (9) Audit log.
        let mut audit_details = serde_json::json!({
            "before": invoice_snapshot_json(&invoice_before, &lines_pre_materialization),
            "after": invoice_snapshot_json(&invoice_after, &lines_before),
            // Story 87-1a (AC-10, C-1a-19) : l'instantané de l'écriture, par la
            // sérialisation de `journal_entry.created` (attributs TVA imbriqués sur
            // les lignes codées, rôles différés compris) — aucune forme neuve.
            "journalEntry": super::journal_entries::entry_snapshot_json(&je.entry, &je.lines),
        });
        // Story 85-4a (AC-6) : les avertissements de la validation à l'audit.
        super::sale_documents_vat::avec_avertissements(&mut audit_details, &warnings);
        if avis_statut_tva.is_some() && accord_statut_tva == Some(true) {
            audit_details["vatStatusAcknowledged"] = true.into();
        }

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                "invoice.validated".to_string(),
                "invoice".to_string(),
                invoice_id,
                Some(audit_details),
            ),
        )
        .await?;

        Ok(Ok(ValidatedInvoice {
            invoice: invoice_after,
            lines: lines_before,
            journal_entry: je,
            warnings,
            client_role_added,
        }))
    }
    .await;

    match result {
        Ok(Ok(v)) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(Ok(v))
        }
        refus => {
            let _ = tx.rollback().await;
            refus
        }
    }
}

// ---------------------------------------------------------------------------
// Story 24-3 (#372) — `mark_as_paid` / `unmark_as_paid` SUPPRIMÉS
//
// ⛔ Ils datent de la Story 5.4, où « payé » n'était qu'un marqueur : le
// doc-comment de `mark_as_paid` disait en toutes lettres « Ne crée AUCUNE
// écriture comptable ». Depuis la 24-2, un règlement PRODUIT son écriture, et
// depuis la 24-3 il en produit une quel que soit le mode — espèces comprise. Un
// marquage qui n'écrit rien n'a plus d'usage légitime, et son annulation
// gratuite non plus.
//
// Remplacés par `repositories::invoice_settlements_write::settle_invoice`.
//
// ⚠️ **Une seule de leurs gardes restait vraie et a été PORTÉE** : un règlement
// ne précède pas sa facture, avec la tolérance d'un jour qui absorbe l'écart
// entre date de valeur bancaire et date métier locale. Les autres — verrou
// optimiste, « déjà non payée », concurrence 409 — n'ont plus d'objet :
// enregistrer un règlement n'est pas modifier la facture, c'est y ajouter un
// fait, et deux faits concurrents ne se contredisent pas.
//
// ⚠️ **Annuler un règlement demande une CONTRE-PASSATION** — issue #414 :
// `invoice_settlements_write::cancel_settlement` pour le client (Story
// 25-3-a-1), `supplier_invoices::cancel_settlement` pour le fournisseur (25-3-a-2).
// ---------------------------------------------------------------------------

/// Suspend (`paused = true`) ou reprend (`paused = false`) les rappels débiteurs d'une
/// facture (Story 21-5a, item 10). ⚠️ Le doc-comment disait « calqué sur
/// `mark_as_paid` » — cette fonction a été supprimée par la Story 24-3 (#372).
/// Le patron décrit ci-dessous reste celui qu'elle appliquait : `SELECT … FOR UPDATE`
/// scopé company, verrou optimiste `version`, audit dans la même tx. La reprise remet
/// `dunning_paused_at` ET `dunning_paused_note` à NULL (M4). Une facture suspendue
/// reste dans la balance âgée / l'échéancier — elle ne sort que de la liste « à rappeler ».
pub async fn set_dunning_pause(
    pool: &MySqlPool,
    acteur: Acteur,
    id: i64,
    company_id: i64,
    expected_version: i32,
    paused: bool,
    note: Option<String>,
) -> Result<Invoice, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let before_opt = sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
            "{FIND_INVOICE_SCOPED_SQL} FOR UPDATE"
        )))
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

        let before = match before_opt {
            None => return Err(DbError::NotFound),
            Some(inv) if inv.version != expected_version => {
                return Err(DbError::OptimisticLockConflict);
            }
            Some(inv) => inv,
        };

        // Garde anti-transition (transpose `alreadyUnpaid`) : reprise d'une facture
        // non suspendue → InvalidInput (évite un faux 409 + audit spurious).
        if !paused && before.dunning_paused_at.is_none() {
            return Err(DbError::InvalidInput("notPaused".to_string()));
        }

        let rows = if paused {
            sqlx::query(
                "UPDATE invoices SET dunning_paused_at = UTC_TIMESTAMP(6), \
                 dunning_paused_note = ?, version = version + 1 \
                 WHERE id = ? AND company_id = ? AND version = ?",
            )
            .bind(note.as_deref())
            .bind(id)
            .bind(company_id)
            .bind(expected_version)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?
            .rows_affected()
        } else {
            sqlx::query(
                "UPDATE invoices SET dunning_paused_at = NULL, dunning_paused_note = NULL, \
                 version = version + 1 \
                 WHERE id = ? AND company_id = ? AND version = ?",
            )
            .bind(id)
            .bind(company_id)
            .bind(expected_version)
            .execute(&mut *tx)
            .await
            .map_err(map_db_error)?
            .rows_affected()
        };

        if rows == 0 {
            return Err(DbError::OptimisticLockConflict);
        }

        let after = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
            .bind(id)
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;

        let action = if paused {
            "invoice.dunning_paused"
        } else {
            "invoice.dunning_resumed"
        };
        let details = serde_json::json!({
            "paused": paused,
            "note": note,
        });
        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::par(
                acteur,
                action.to_string(),
                "invoice".to_string(),
                id,
                Some(details),
            ),
        )
        .await?;

        Ok(after)
    }
    .await;

    match result {
        Ok(v) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Marque une facture « envoyée par e-mail » (Story 20-3b1, décision #16
/// epic-20) : pose `emailed_at = NOW(6)` + `emailed_to` (snapshot du
/// destinataire réellement utilisé) et écrit l'audit `invoice.emailed`
/// (avec `to` + `subject`) dans la même transaction.
///
/// **Pas de verrou optimiste** : l'envoi ne modifie pas l'état comptable ;
/// une course entre deux envois = deux renvois légitimes, tous deux audités
/// (le renvoi écrase `emailed_at`/`emailed_to`). Défense en profondeur : ne
/// s'applique qu'à une facture `validated` (le chemin d'envoi l'a déjà
/// garanti via le rendu PDF).
pub async fn mark_emailed(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    to: &str,
    subject: &str,
    user_id: i64,
    actor_api_key_id: Option<i64>,
) -> Result<Invoice, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        // Pas de condition `status = 'validated'` ici (review 20-3b1 Pass 1
        // ECH-1) : le handler d'envoi l'a déjà exigée avant le rendu PDF, et
        // si le statut a basculé (avoir → 'cancelled') entre l'envoi SMTP et
        // ce marquage, l'e-mail est PARTI — le fait doit être tracé
        // (emailed_at + audit) plutôt que perdu sur un rows==0.
        let rows = sqlx::query(
            "UPDATE invoices SET emailed_at = NOW(6), emailed_to = ? \
             WHERE id = ? AND company_id = ?",
        )
        .bind(to)
        .bind(id)
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();

        if rows == 0 {
            // Facture absente (supprimée #219 pendant l'envoi) ou autre
            // company. Le handler mappe ce cas en 409 EMAIL_SENT_INVOICE_GONE
            // (l'e-mail est déjà parti) + trace d'audit best-effort.
            return Err(DbError::NotFound);
        }

        let after = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
            .bind(id)
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(map_db_error)?;

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                user_id,
                actor_api_key_id,
                "invoice.emailed".to_string(),
                "invoice".to_string(),
                id,
                Some(serde_json::json!({ "to": to, "subject": subject })),
            ),
        )
        .await?;

        Ok(after)
    }
    .await;

    match result {
        Ok(v) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(v)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Le PDF d'une facture à figer — ce que le service de `kesh-api` a écrit
/// sous `KESH_DOCUMENTS_DIR` (Story 25-6-b, #387).
#[derive(Debug, Clone)]
pub struct FrozenPdf {
    /// Chemin relatif à `KESH_DOCUMENTS_DIR` (`{sha256}.pdf`).
    pub storage_path: String,
    /// SHA-256 hexadécimal (64 caractères) des octets écrits.
    pub sha256: String,
    /// Langue du rendu, `FR` / `DE` / `IT` / `EN` (CHECK `chk_invoices_frozen_pdf`).
    pub language: String,
}

/// Pose le PDF figé d'une facture **non encore figée** (Story 25-6-b, AC 2).
///
/// Un seul `UPDATE` conditionnel, et l'audit `invoice.pdf_frozen` dans la même
/// transaction — l'empreinte n'existe jamais sans sa trace. Les gardes :
///
/// - `pdf_storage_path IS NULL` : un rendu concurrent a pu figer avant nous ;
///   on ne remplace jamais un document posé ;
/// - `status = 'validated'` : une dévalidation (ou un avoir) intercalée entre
///   le rendu et la pose laisserait sinon un PDF **de Kesh** figé sur un
///   brouillon (un brouillon peut porter un PDF d'origine, gardé par
///   [`unvalidate`]) ;
/// - `version = expected_version` : la version **lue au rendu** — une
///   séquence dévalidation → modification → revalidation passerait la seule
///   garde de statut et figerait des lignes périmées ;
/// - `pdf_origin = 'kesh'` : le PDF d'une facture émise hors de Kesh ne se rend
///   pas (Story 115-1). Une défense : le service refuse avant.
///
/// ⚠️ Le gel **ne touche pas** `version` : une dévalidation ou un avoir lancés
/// depuis une fiche ouverte avant le téléchargement tomberaient sinon en 409.
///
/// Retourne `true` si la pose a eu lieu, `false` si une garde l'a refusée —
/// à l'appelant de relire la facture pour savoir laquelle.
pub async fn freeze_pdf(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    expected_version: i32,
    pdf: &FrozenPdf,
    user_id: i64,
    actor_api_key_id: Option<i64>,
) -> Result<bool, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let rows = sqlx::query(
            "UPDATE invoices SET pdf_storage_path = ?, pdf_sha256 = ?, \
             pdf_frozen_at = NOW(3), pdf_language = ? \
             WHERE id = ? AND company_id = ? AND pdf_storage_path IS NULL \
             AND status = 'validated' AND version = ? AND pdf_origin = 'kesh'",
        )
        .bind(&pdf.storage_path)
        .bind(&pdf.sha256)
        .bind(&pdf.language)
        .bind(invoice_id)
        .bind(company_id)
        .bind(expected_version)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows != 1 {
            return Ok(false);
        }

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                user_id,
                actor_api_key_id,
                "invoice.pdf_frozen",
                "invoice",
                invoice_id,
                Some(serde_json::json!({
                    "pdfSha256": pdf.sha256,
                    "pdfLanguage": pdf.language,
                })),
            ),
        )
        .await?;
        Ok(true)
    }
    .await;

    match result {
        Ok(applied) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(applied)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Pose le PDF **d'origine** d'une facture (Story 115-1) : les quatre colonnes
/// du PDF et `pdf_origin = 'external'`. `pdf_frozen_at` est l'instant du dépôt.
///
/// Aucune règle ici : l'appelant tient le verrou de la facture
/// ([`find_scoped_for_update_in_tx`]), a jugé le geste, et écrit l'audit dans la
/// même transaction. Ne touche pas `version`, comme [`freeze_pdf`].
///
/// # Errors
/// [`DbError::NotFound`] si la facture n'existe pas dans la société.
pub async fn set_original_pdf_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    pdf: &FrozenPdf,
) -> Result<(), DbError> {
    let rows = sqlx::query(
        "UPDATE invoices SET pdf_storage_path = ?, pdf_sha256 = ?, \
         pdf_frozen_at = NOW(3), pdf_language = ?, pdf_origin = 'external' \
         WHERE id = ? AND company_id = ?",
    )
    .bind(&pdf.storage_path)
    .bind(&pdf.sha256)
    .bind(&pdf.language)
    .bind(invoice_id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows == 1 {
        Ok(())
    } else {
        Err(DbError::NotFound)
    }
}

/// Remplace le PDF figé d'une facture dont le fichier a disparu — le geste
/// d'administrateur de l'arbitrage 7 (Story 25-6-b, AC 3-bis).
///
/// Gardes : `pdf_sha256 = old_sha256` (deux refigeages concurrents, un seul
/// réussit), `status = 'validated'` (un avoir intercalé refuse) et
/// `pdf_origin = 'kesh'` (un original ne se refait pas, Story 115-1). L'audit
/// `invoice.pdf_refrozen` porte l'**ancienne** et la **nouvelle** empreinte,
/// dans la même transaction. Retourne `true` si le remplacement a eu lieu.
pub async fn refreeze_pdf(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    old_sha256: &str,
    pdf: &FrozenPdf,
    user_id: i64,
    actor_api_key_id: Option<i64>,
) -> Result<bool, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    let result = async {
        let rows = sqlx::query(
            "UPDATE invoices SET pdf_storage_path = ?, pdf_sha256 = ?, \
             pdf_frozen_at = NOW(3), pdf_language = ? \
             WHERE id = ? AND company_id = ? AND pdf_sha256 = ? \
             AND status = 'validated' AND pdf_origin = 'kesh'",
        )
        .bind(&pdf.storage_path)
        .bind(&pdf.sha256)
        .bind(&pdf.language)
        .bind(invoice_id)
        .bind(company_id)
        .bind(old_sha256)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
        if rows != 1 {
            return Ok(false);
        }

        audit_log::insert_in_tx(
            &mut tx,
            NewAuditLogEntry::for_actor(
                user_id,
                actor_api_key_id,
                "invoice.pdf_refrozen",
                "invoice",
                invoice_id,
                Some(serde_json::json!({
                    "oldPdfSha256": old_sha256,
                    "pdfSha256": pdf.sha256,
                    "pdfLanguage": pdf.language,
                })),
            ),
        )
        .await?;
        Ok(true)
    }
    .await;

    match result {
        Ok(applied) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(applied)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Charge jusqu'à `max_rows` factures validées filtrées (pour l'export CSV).
///
/// Contrairement à [`list_by_company_paginated`], pas de LIMIT/OFFSET exposé :
/// le handler passe `max_rows + 1` pour détecter le dépassement (> 10_000).
/// Tri : celui de la requête (`sort_by`, `sort_direction`), comme la liste
/// (`push_order_by`).
///
/// # Retour
///
/// `(rows, truncated)` — `truncated = true` ssi le plafond de défense
/// (50_000) a silencieusement rabaissé le `max_rows` demandé par le caller.
/// Dans ce cas le handler doit alerter l'utilisateur plutôt qu'exploiter
/// un résultat partiel comme s'il était complet.
///
/// `aujourd_hui` borne le filtre « échues » (date de Zurich, Story 35-5b) : la
/// route la lit une fois et la passe aussi à la mise en forme du CSV.
pub async fn list_for_export(
    pool: &MySqlPool,
    company_id: i64,
    query: &InvoiceListQuery,
    aujourd_hui: NaiveDate,
    max_rows: i64,
) -> Result<(Vec<InvoiceListItem>, bool), DbError> {
    // P3 (review pass 1) : plafond absolu 50_000 en défense en profondeur.
    // La règle métier « > 10_000 → 400 » reste appliquée côté handler ;
    // ce clamp évite un scan complet si un caller passe une valeur aberrante.
    //
    // F3 (review pass 2) : borne basse à 1 (et non 0) pour éviter qu'un appel
    // avec `max_rows <= 0` se traduise silencieusement en `LIMIT 0` (retour
    // vide interprété à tort comme « aucune facture »).
    //
    // P3 (review pass 3 A) : `truncated` remonte au caller quand le clamp
    // haut a réellement rabaissé l'intent — plus de troncature silencieuse.
    const HARD_CAP: i64 = 50_000;
    let truncated = max_rows > HARD_CAP;
    let effective = max_rows.clamp(1, HARD_CAP);

    let mut items_qb: QueryBuilder<sqlx::MySql> = QueryBuilder::new(format!(
        "SELECT i.id, i.company_id, i.contact_id, c.name AS contact_name, \
         i.invoice_number, i.status, i.date, i.due_date, i.payment_terms, \
         i.total_amount, {ttc} AS total_ttc, \
         {settled} AS amount_settled, {due} AS amount_due, \
         i.paid_at, i.dunning_paused_at, i.dunning_paused_note, \
         i.external_request_sha256 IS NOT NULL AS created_as_external, \
         i.version, i.created_at, i.updated_at \
         FROM invoices i INNER JOIN contacts c ON c.id = i.contact_id {joins}",
        ttc = INVOICE_TTC_DERIVED_SQL,
        settled = INVOICE_AMOUNT_SETTLED_DERIVED_SQL,
        due = INVOICE_AMOUNT_DUE_DERIVED_SQL,
        joins = amount_due_derived_joins(),
    ));
    push_where_clauses(&mut items_qb, company_id, query, aujourd_hui);
    // P13 (review pass 3 A) : défense en profondeur — l'export ne doit
    // jamais fuiter de drafts même si le handler oublie le filtre `status`.
    items_qb.push(" AND i.status = 'validated'");
    // Même ordre que la liste (#1929) : un seul helper, écrit une fois.
    push_order_by(&mut items_qb, query);
    items_qb.push(" LIMIT ");
    items_qb.push_bind(effective);

    let rows: Vec<InvoiceListItem> = items_qb
        .build_query_as()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;
    Ok((rows, truncated))
}

/// Story 9-2b T3.2.4 — Liste **toutes** les factures d'une company sans filtre
/// `status`, pour l'export global ZIP (souveraineté : drafts + validated +
/// paid + archived).
///
/// Distincte de [`list_for_export`] (qui force `status = 'validated'`) et de
/// [`list_by_company_paginated`]. Tri stable `id ASC`.
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<Invoice>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, Invoice>(concat!(
        "SELECT ",
        invoice_columns!(),
        " FROM invoices WHERE company_id = ? ORDER BY id"
    ))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Story 9-2b T3.2.5 — Liste **toutes** les lignes de facture d'une company
/// via un **single-query JOIN** (anti-N+1).
///
/// `InvoiceLine` n'a pas de `company_id` direct ground-truth
/// (`entities/invoice.rs:41-51`) — le scoping multi-tenant passe par
/// `invoices.company_id` via `JOIN`.
///
/// Tri `invoice_id, position` pour stabilité d'export (les lignes d'une même
/// facture sont contiguës et ordonnées).
pub async fn list_all_lines_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<InvoiceLine>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, InvoiceLine>(concat!(
        "SELECT ",
        invoice_line_columns!("il."),
        " FROM invoice_lines il \
         JOIN invoices i ON il.invoice_id = i.id \
         WHERE i.company_id = ? \
         ORDER BY il.invoice_id, il.position"
    ))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

// ---------------------------------------------------------------------------
// Tests d'intégration DB (Story 5.1)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {

    /// Pose `paid_at` **en montage de test**, sans passer par la comptabilité.
    ///
    /// ⚠️ **C'est délibérément un `UPDATE` brut.** Les tests qui l'appellent
    /// portent sur les FILTRES de l'échéancier — ils ont besoin d'« une facture
    /// dont `paid_at` est posé », pas d'un règlement comptable. Depuis la Story
    /// 24-3, la seule façon légitime de payer une facture est
    /// `invoice_settlements_write::settle_invoice`, qui exige un plan comptable,
    /// une écriture de vente et un exercice ouvert : y coupler un test de filtre
    /// le rendrait fragile à des changements sans rapport avec ce qu'il mesure.
    async fn set_paid_at_for_test(
        pool: &MySqlPool,
        invoice_id: i64,
        paid_at: chrono::NaiveDateTime,
    ) {
        sqlx::query("UPDATE invoices SET paid_at = ? WHERE id = ?")
            .bind(paid_at)
            .bind(invoice_id)
            .execute(pool)
            .await
            .expect("montage : pose de paid_at");
    }

    use super::*;
    use crate::entities::NewJournalEntryLine;
    use crate::entities::contact::{ContactType, NewContact};
    use crate::repositories::contacts;
    use rust_decimal_macros::dec;
    use sqlx::QueryBuilder;
    use uuid::Uuid;

    /// Story 111-7 (#1443), AC4 : table des cas du total de ligne, **copiée à
    /// l'identique** dans `frontend/src/lib/features/invoices/invoice-helpers.test.ts`
    /// (`TABLE_TOTAL_DE_LIGNE`). Elle fige l'arrondi du serveur : quatre décimales,
    /// **au pair** en cas d'égalité exacte (`round_dp`, `MidpointNearestEven`).
    /// Changer cet arrondi fait rougir ce test ; changer celui de l'écran fait
    /// rougir le test Vitest. Angle mort assumé : une dérive entre les deux
    /// copies ne rougit rien — toute modification se reporte dans les deux.
    const TABLE_TOTAL_DE_LIGNE: &[(&str, &str, &str)] = &[
        // Égalités exactes au dix-millième : arrondi au pair.
        ("0.5", "0.0001", "0.0000"),
        ("1.5", "0.0003", "0.0004"),
        ("0.5", "0.0003", "0.0002"), // non discriminant : demi au pair et demi vers le haut donnent 0.0002
        ("2.5", "0.0001", "0.0002"),
        // Produits non équidistants : inchangés.
        ("4.5", "200.00", "900.0000"),
        ("0.1", "0.2", "0.0200"),
        ("1", "10.0049", "10.0049"),
    ];

    #[test]
    fn compute_line_total_arrondit_au_pair_table_partagee() {
        use std::str::FromStr;
        for (qty, prix, attendu) in TABLE_TOTAL_DE_LIGNE {
            let obtenu = compute_line_total(
                Decimal::from_str(qty).unwrap(),
                Decimal::from_str(prix).unwrap(),
            );
            // Comparaison en `Decimal` (valeur), non par `format!` à précision
            // fixe : la garde `arrondi_centime_garde` (famille 1) interdit toute
            // précision fixe `{x:.N}` hors de sa liste close (sur un `Decimal`,
            // elle tronque au lieu d'arrondir).
            assert_eq!(
                obtenu,
                Decimal::from_str(attendu).unwrap(),
                "compute_line_total({qty}, {prix})"
            );
        }
    }

    // P9 (review pass 3 A) : unit tests pure `escape_like`. Sans Pool DB —
    // valide simplement que les métacaractères LIKE sont neutralisés avant
    // d'être passés à la requête paramétrée (complément aux tests d'intégration).
    #[test]
    fn test_escape_like_percent() {
        assert_eq!(escape_like("5%"), "5\\%");
    }

    #[test]
    fn test_escape_like_underscore() {
        assert_eq!(escape_like("a_b"), "a\\_b");
    }

    #[test]
    fn test_escape_like_backslash() {
        assert_eq!(escape_like("c:\\path"), "c:\\\\path");
    }

    #[test]
    fn test_escape_like_combined() {
        // Ordre critique : backslash d'abord sinon on double-échappe
        // les backslashes introduits par % et _.
        assert_eq!(escape_like("100%_done\\"), "100\\%\\_done\\\\");
    }

    #[test]
    fn test_escape_like_passthrough() {
        assert_eq!(escape_like("plain text"), "plain text");
    }

    // -----------------------------------------------------------------------
    // Tests unitaires `generate_invoice_journal_lines` (Story 18-1b, T-B3) —
    // sans DB : le helper est sans I/O, testable sur le `Vec` retourné.
    // -----------------------------------------------------------------------

    /// Construit une `InvoiceLine` minimale pour les tests du helper TVA
    /// (seuls `line_total` et `vat_rate` importent).
    fn make_line(line_total: Decimal, vat_rate: Decimal) -> InvoiceLine {
        make_line_on(line_total, vat_rate, None)
    }

    /// Variante de [`make_line`] portant un compte de produit explicite
    /// (Story 16-1a). `None` = repli sur le défaut société.
    fn make_line_on(
        line_total: Decimal,
        vat_rate: Decimal,
        revenue_account_id: Option<i64>,
    ) -> InvoiceLine {
        InvoiceLine {
            revenue_account_id,
            line_type: crate::entities::LineType::Priced,
            vat_code_id: None,
            price_type: Default::default(),
            lease_nature: None,
            id: 1,
            invoice_id: 1,
            position: 1,
            description: "ligne test".into(),
            quantity: dec!(1),
            unit_price: line_total,
            vat_rate,
            line_total,
            created_at: NaiveDate::from_ymd_opt(2026, 1, 1)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap(),
        }
    }

    const RECEIVABLE: i64 = 1100;
    const REVENUE: i64 = 3000;
    const VAT_DUE: i64 = 2200;

    fn sum_debit(lines: &[NewJournalEntryLine]) -> Decimal {
        lines.iter().map(|l| l.debit).sum()
    }
    fn sum_credit(lines: &[NewJournalEntryLine]) -> Decimal {
        lines.iter().map(|l| l.credit).sum()
    }

    /// (a) Facture mono-taux 8.1 % → 3 lignes (créance TTC, produit HT, 1×2200) + équilibre.
    #[test]
    fn gen_lines_single_rate() {
        let lines = [make_line(dec!(1000.00), dec!(8.10))];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 3, "créance + produit + 1 ligne TVA");
        // (0) créance TTC = 1000 + 81 = 1081.
        assert_eq!(je[0].account_id, RECEIVABLE);
        assert_eq!(je[0].debit, dec!(1081.00));
        assert_eq!(je[0].credit, Decimal::ZERO);
        // (1) produit HT = 1000.
        assert_eq!(je[1].account_id, REVENUE);
        assert_eq!(je[1].credit, dec!(1000.00));
        // (2) TVA due = 81.
        assert_eq!(je[2].account_id, VAT_DUE);
        assert_eq!(je[2].credit, dec!(81.00));
        assert_eq!(sum_debit(&je), sum_credit(&je), "équilibre");
    }

    /// Story 85-3 (AC-11, M5) — une pièce `per_rate` : la TVA du taux est arrondie
    /// une fois (9,99 × 8,1 % = 0,80919 → 0,81, contre 0,40 + 0,40 par ligne), le
    /// débit créance est le brut du pied et l'écriture s'équilibre ; la même pièce
    /// en `per_line` garde l'ancienne écriture.
    #[test]
    fn gen_lines_per_rate_takes_the_vat_of_the_rate() {
        let lines = [
            make_line(dec!(4.9950), dec!(8.10)),
            make_line(dec!(4.9950), dec!(8.10)),
        ];
        for (regle, tva) in [
            (VatRounding::PerRate, dec!(0.81)),
            (VatRounding::PerLine, dec!(0.80)),
        ] {
            let je =
                generate_invoice_journal_lines(&lines, regle, RECEIVABLE, REVENUE, Some(VAT_DUE))
                    .unwrap()
                    .lines;
            assert_eq!(je.len(), 3, "{regle}");
            assert_eq!(
                je[0].debit,
                dec!(9.99) + tva,
                "{regle} : débit = brut du pied"
            );
            assert_eq!(je[2].credit, tva, "{regle} : TVA du taux");
            assert_eq!(sum_debit(&je), sum_credit(&je), "{regle} : équilibre");
            let pied = pied_des_lignes(
                &lines.iter().map(ligne_pied_de_facture).collect::<Vec<_>>(),
                regle,
                ArrondiPied::Fige(Decimal::ZERO),
            )
            .unwrap();
            assert_eq!(je[0].debit, pied.brut, "{regle}");
        }
    }

    /// (b) Facture entièrement à taux 0 → 2 lignes, AUCUNE ligne 2200 (F-OPUS-1).
    #[test]
    fn gen_lines_zero_rate_no_vat_line() {
        let lines = [
            make_line(dec!(500.00), dec!(0)),
            make_line(dec!(250.00), dec!(0)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 2, "créance + produit, aucune TVA");
        assert!(
            je.iter().all(|l| l.account_id != VAT_DUE),
            "aucune ligne sur le compte TVA due"
        );
        assert_eq!(je[0].debit, dec!(750.00), "créance = HT (pas de TVA)");
        assert_eq!(je[1].credit, dec!(750.00));
        assert_eq!(sum_debit(&je), sum_credit(&je));
    }

    /// (c) Multi-taux 8.1 % + 2.6 % → 2 lignes 2200 distinctes, ordonnées par taux croissant.
    #[test]
    fn gen_lines_multi_rate_sorted_ascending() {
        // Volontairement ordre d'entrée inversé (8.1 avant 2.6) pour vérifier le tri.
        let lines = [
            make_line(dec!(1000.00), dec!(8.10)),
            make_line(dec!(500.00), dec!(2.60)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 4, "créance + produit + 2 lignes TVA");
        // total TVA = 81.00 (8.1%) + 13.00 (2.6%) = 94 ; créance = 1500 + 94 = 1594.
        assert_eq!(je[0].debit, dec!(1594.00));
        assert_eq!(je[1].credit, dec!(1500.00));
        // Lignes TVA triées par taux croissant : 2.60 (13.00) AVANT 8.10 (81.00).
        assert_eq!(
            je[2].credit,
            dec!(13.00),
            "2.6 % en premier (taux croissant)"
        );
        assert_eq!(je[3].credit, dec!(81.00), "8.1 % en second");
        assert_eq!(sum_debit(&je), sum_credit(&je));
    }

    /// (d) Multi-taux 8.1 % + 0 % → 1 SEULE ligne 2200 (taux > 0 uniquement).
    #[test]
    fn gen_lines_mixed_positive_and_zero_rate() {
        let lines = [
            make_line(dec!(1000.00), dec!(8.10)),
            make_line(dec!(400.00), dec!(0)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(
            je.len(),
            3,
            "créance + produit + 1 ligne TVA (taux 0 exclu)"
        );
        // créance = 1400 HT + 81 TVA = 1481 ; produit = 1400.
        assert_eq!(je[0].debit, dec!(1481.00));
        assert_eq!(je[1].credit, dec!(1400.00));
        assert_eq!(je[2].credit, dec!(81.00));
        assert_eq!(sum_debit(&je), sum_credit(&je));
    }

    /// (e) Taux > 0 mais base infime → arrondi 0.00 → AUCUNE ligne 2200 (F-OPUS-1).
    #[test]
    fn gen_lines_rate_rounds_to_zero() {
        // line_vat_amount(0.01, 8.1) = round(0.00081) = 0.00.
        let lines = [make_line(dec!(0.01), dec!(8.10))];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 2, "TVA arrondie à 0 → pas de ligne 2200");
        assert_eq!(je[0].debit, dec!(0.01), "créance = HT (TVA nulle)");
        assert_eq!(sum_debit(&je), sum_credit(&je));
    }

    /// (e2) DC7 — somme des montants arrondis PAR LIGNE (pas arrondi de la base agrégée).
    #[test]
    fn gen_lines_dc7_sum_of_per_line_rounding() {
        // 2 lignes 0.07 @ 8.1 % : round(0.00567) = 0.01 chacune → agrégat 0.02.
        // (Un arrondi de la base agrégée 0.14 @ 8.1 % donnerait round(0.01134) = 0.01 — incorrect.)
        let lines = [
            make_line(dec!(0.07), dec!(8.10)),
            make_line(dec!(0.07), dec!(8.10)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 3, "une seule ligne TVA (même taux)");
        assert_eq!(
            je[2].credit,
            dec!(0.02),
            "0.01 + 0.01 (somme par ligne, DC7)"
        );
        // créance = 0.14 + 0.02 = 0.16.
        assert_eq!(je[0].debit, dec!(0.16));
        assert_eq!(sum_debit(&je), sum_credit(&je));
    }

    /// (f) TVA > 0 mais compte TVA due NON configuré (None) → ConfigurationRequired.
    #[test]
    fn gen_lines_config_required_when_vat_account_missing() {
        let lines = [make_line(dec!(1000.00), dec!(8.10))];
        let err =
            generate_invoice_journal_lines(&lines, VatRounding::PerLine, RECEIVABLE, REVENUE, None)
                .unwrap_err();
        match err {
            DbError::ConfigurationRequired(field) => {
                assert_eq!(field, "default_vat_payable_account_id");
            }
            other => panic!("attendu ConfigurationRequired, reçu {other:?}"),
        }
    }

    /// (f-bis) Compte TVA due None mais facture SANS TVA → pas d'erreur (compte non requis).
    #[test]
    fn gen_lines_no_vat_account_ok_when_no_vat() {
        let lines = [make_line(dec!(1000.00), dec!(0))];
        let je =
            generate_invoice_journal_lines(&lines, VatRounding::PerLine, RECEIVABLE, REVENUE, None)
                .unwrap()
                .lines;
        assert_eq!(je.len(), 2, "pas de TVA → compte TVA due non requis");
        assert_eq!(sum_debit(&je), sum_credit(&je));
    }

    // -----------------------------------------------------------------------
    // Story 16-1a (AC15) — ventilation du crédit produit par compte effectif.
    //
    // Les huit tests ci-dessus sont la NON-RÉGRESSION mono-compte d'AC12 :
    // leurs fixtures ont toutes `revenue_account_id: None`, donc un seul compte
    // effectif, donc la même cardinalité et les mêmes montants qu'avant la
    // story — aucune de leurs assertions n'a été retouchée.
    // -----------------------------------------------------------------------

    const REVENUE_SERVICES: i64 = 3200;
    const REVENUE_GOODS: i64 = 3400;

    /// Somme des crédits portés par un compte donné.
    fn credit_on(lines: &[NewJournalEntryLine], account_id: i64) -> Decimal {
        lines
            .iter()
            .filter(|l| l.account_id == account_id)
            .map(|l| l.credit)
            .sum()
    }

    /// (g) Deux comptes explicites → deux lignes de crédit distinctes, et le
    /// compte par défaut n'apparaît pas (aucune ligne ne s'y replie).
    #[test]
    fn gen_lines_ventilates_two_explicit_accounts() {
        let lines = [
            make_line_on(dec!(1000.00), dec!(0), Some(REVENUE_SERVICES)),
            make_line_on(dec!(400.00), dec!(0), Some(REVENUE_GOODS)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 3, "créance + 2 crédits produit, pas de TVA");
        assert_eq!(je[0].debit, dec!(1400.00), "créance = HT total");
        assert_eq!(credit_on(&je, REVENUE_SERVICES), dec!(1000.00));
        assert_eq!(credit_on(&je, REVENUE_GOODS), dec!(400.00));
        assert_eq!(
            credit_on(&je, REVENUE),
            Decimal::ZERO,
            "aucune ligne ne se replie sur le défaut société"
        );
        assert_eq!(sum_debit(&je), sum_credit(&je), "équilibre");
    }

    /// (h) Multi-comptes × multi-taux : les deux ventilations sont
    /// **indépendantes** — 2 comptes et 2 taux donnent 1 + 2 + 2 lignes, pas un
    /// produit cartésien.
    #[test]
    fn gen_lines_ventilates_accounts_and_rates_independently() {
        let lines = [
            make_line_on(dec!(1000.00), dec!(8.10), Some(REVENUE_SERVICES)),
            make_line_on(dec!(500.00), dec!(2.60), Some(REVENUE_SERVICES)),
            make_line_on(dec!(400.00), dec!(8.10), Some(REVENUE_GOODS)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 5, "créance + 2 comptes produit + 2 taux de TVA");
        // HT ventilé : 1500 sur 3200, 400 sur 3400.
        assert_eq!(credit_on(&je, REVENUE_SERVICES), dec!(1500.00));
        assert_eq!(credit_on(&je, REVENUE_GOODS), dec!(400.00));
        // TVA agrégée par TAUX, sans considération de compte de produit :
        // 8.1 % sur 1400 = 81.00 + 32.40 ; 2.6 % sur 500 = 13.00.
        assert_eq!(credit_on(&je, VAT_DUE), dec!(126.40));
        assert_eq!(je[0].debit, dec!(2026.40), "créance = 1900 HT + 126.40 TVA");
        assert_eq!(sum_debit(&je), sum_credit(&je), "équilibre");
    }

    /// (i) Un compte dont l'agrégat vaut zéro est filtré — sans quoi la ligne
    /// violerait `chk_jel_debit_credit_exclusive` (debit = 0 ET credit = 0).
    #[test]
    fn gen_lines_filters_zero_amount_account() {
        let lines = [
            make_line_on(dec!(1000.00), dec!(0), Some(REVENUE_SERVICES)),
            make_line_on(dec!(0.00), dec!(0), Some(REVENUE_GOODS)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 2, "le compte à montant nul est filtré");
        assert!(
            je.iter().all(|l| l.account_id != REVENUE_GOODS),
            "aucune ligne sur le compte à zéro"
        );
        assert_eq!(sum_debit(&je), sum_credit(&je), "équilibre");
    }

    /// (j) **Invariant D3-bis** : une ligne `None` et une ligne désignant
    /// explicitement le compte par défaut de la société tombent sur la même
    /// clé, donc **fusionnent en une seule** ligne de crédit. Résultat
    /// comptable identique ⇒ écriture identique.
    #[test]
    fn gen_lines_merges_null_and_explicit_default_account() {
        let merged = [
            make_line_on(dec!(600.00), dec!(0), None),
            make_line_on(dec!(400.00), dec!(0), Some(REVENUE)),
        ];
        let je = generate_invoice_journal_lines(
            &merged,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 2, "une SEULE ligne de crédit produit");
        assert_eq!(credit_on(&je, REVENUE), dec!(1000.00));

        // Et l'écriture est bit-à-bit celle d'une facture dont les deux lignes
        // seraient `None` : c'est l'invariant, pas seulement la cardinalité.
        let all_null = [
            make_line_on(dec!(600.00), dec!(0), None),
            make_line_on(dec!(400.00), dec!(0), None),
        ];
        let je_null = generate_invoice_journal_lines(
            &all_null,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), je_null.len());
        for (a, b) in je.iter().zip(je_null.iter()) {
            assert_eq!(
                (a.account_id, a.debit, a.credit),
                (b.account_id, b.debit, b.credit)
            );
        }
    }

    /// (k) Ordre déterministe : les lignes de crédit produit sortent par
    /// `account_id` **croissant**, quel que soit l'ordre de saisie. Sans quoi
    /// les écritures ne seraient pas reproductibles et les tests instables.
    #[test]
    fn gen_lines_revenue_accounts_sorted_ascending() {
        // Ordre d'entrée volontairement décroissant.
        let lines = [
            make_line_on(dec!(100.00), dec!(0), Some(REVENUE_GOODS)),
            make_line_on(dec!(200.00), dec!(0), Some(REVENUE_SERVICES)),
            make_line_on(dec!(300.00), dec!(0), Some(REVENUE)),
        ];
        let je = generate_invoice_journal_lines(
            &lines,
            VatRounding::PerLine,
            RECEIVABLE,
            REVENUE,
            Some(VAT_DUE),
        )
        .unwrap()
        .lines;
        assert_eq!(je.len(), 4, "créance + 3 comptes produit");
        let accounts: Vec<i64> = je[1..].iter().map(|l| l.account_id).collect();
        assert_eq!(
            accounts,
            vec![REVENUE, REVENUE_SERVICES, REVENUE_GOODS],
            "3000 < 3200 < 3400"
        );
        assert_eq!(sum_debit(&je), sum_credit(&je), "équilibre");
    }

    async fn test_pool() -> MySqlPool {
        dotenvy::dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL required for DB tests");
        MySqlPool::connect(&url).await.expect("DB connect failed")
    }

    async fn get_company_id(pool: &MySqlPool) -> i64 {
        let row: (i64,) = sqlx::query_as("SELECT id FROM companies LIMIT 1")
            .fetch_one(pool)
            .await
            .expect("need at least one company in DB for tests");
        row.0
    }

    async fn get_admin_user_id(pool: &MySqlPool) -> i64 {
        let row: (i64,) = sqlx::query_as("SELECT id FROM users WHERE role = 'Admin' LIMIT 1")
            .fetch_one(pool)
            .await
            .expect("need at least one Admin user in DB for tests");
        row.0
    }

    fn short_uuid() -> String {
        Uuid::new_v4().simple().to_string()[..8].to_string()
    }

    async fn create_test_contact(pool: &MySqlPool, company_id: i64, user_id: i64) -> i64 {
        let suffix = short_uuid();
        let contact = contacts::create(
            pool,
            crate::entities::Acteur::utilisateur(user_id),
            NewContact {
                vat_number: None,
                company_id,
                contact_type: ContactType::Entreprise,
                name: format!("TestInvoiceContact_{suffix}"),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: false,
                address: None,
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: Some("30 jours net".into()),
                default_payment_terms_days: None,
                language: None,
                salutation: crate::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .expect("create_test_contact");
        contact.id
    }

    async fn cleanup_invoices(pool: &MySqlPool, ids: &[i64]) {
        if ids.is_empty() {
            return;
        }
        let mut qb: QueryBuilder<sqlx::MySql> =
            QueryBuilder::new("DELETE FROM invoices WHERE id IN (");
        let mut sep = qb.separated(", ");
        for id in ids {
            sep.push_bind(*id);
        }
        sep.push_unseparated(")");
        qb.build().execute(pool).await.ok();
    }

    async fn cleanup_contacts(pool: &MySqlPool, ids: &[i64]) {
        if ids.is_empty() {
            return;
        }
        let mut qb: QueryBuilder<sqlx::MySql> =
            QueryBuilder::new("DELETE FROM contacts WHERE id IN (");
        let mut sep = qb.separated(", ");
        for id in ids {
            sep.push_bind(*id);
        }
        sep.push_unseparated(")");
        qb.build().execute(pool).await.ok();
    }

    fn sample_line(desc: &str, qty: Decimal, price: Decimal) -> NewInvoiceLine {
        NewInvoiceLine {
            revenue_account_id: None,
            line_type: crate::entities::LineType::Priced,
            vat_code_id: None,
            price_type: Default::default(),
            description: desc.to_string(),
            quantity: qty,
            unit_price: price,
            vat_rate: dec!(8.10),
        }
    }

    /// La date du jour de ces tests : **fixe** (Story 35-5b, D9). Le module ne
    /// lit aucune horloge — ni `KESH_TEST_INSTANT`, ni l'heure réelle : les
    /// dépôts reçoivent cette date (filtre « échues », synthèse), les pièces du
    /// montage la portent, et l'exercice de la base de dev (2020-2030) la couvre.
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()
    }

    #[tokio::test]
    async fn test_create_with_lines_computes_total() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let new = NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id,
            contact_id,
            date: today(),
            due_date: None,
            payment_terms: Some("30 jours net".into()),
            lines: vec![
                sample_line("Conseil", dec!(4.5), dec!(200.00)),
                sample_line("Logo", dec!(1), dec!(500.00)),
            ],
            project_id: None,
        };
        let (inv, lines) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            new,
        )
        .await
        .unwrap();
        assert_eq!(inv.status, "draft");
        assert_eq!(inv.version, 1);
        assert_eq!(inv.total_amount, dec!(1400.0000));
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].line_total, dec!(900.0000));
        assert_eq!(lines[0].position, 0);
        assert_eq!(lines[1].position, 1);

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_create_writes_audit_log() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("Item A", dec!(2), dec!(100.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "invoice", inv.id, 10)
            .await
            .unwrap();
        let created = entries
            .iter()
            .find(|e| e.action == "invoice.created")
            .expect("invoice.created audit entry");
        let details = created.details_json.as_ref().unwrap();
        assert_eq!(
            details.get("totalAmount").and_then(|v| v.as_str()),
            Some("200.0000")
        );
        assert!(details.get("lines").and_then(|v| v.as_array()).is_some());

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_update_replaces_all_lines() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![
                    sample_line("Old A", dec!(1), dec!(100.00)),
                    sample_line("Old B", dec!(1), dec!(100.00)),
                ],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let (updated, new_lines) = update(
            &pool,
            company_id,
            inv.id,
            inv.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![
                    sample_line("New 1", dec!(1), dec!(50.00)),
                    sample_line("New 2", dec!(1), dec!(50.00)),
                    sample_line("New 3", dec!(1), dec!(50.00)),
                ],
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(updated.version, 2);
        assert_eq!(updated.total_amount, dec!(150.0000));
        assert_eq!(new_lines.len(), 3);
        assert_eq!(new_lines[0].position, 0);
        assert_eq!(new_lines[2].position, 2);

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_update_optimistic_lock_conflict() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let err = update(
            &pool,
            company_id,
            inv.id,
            999,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X2", dec!(1), dec!(20.00))],
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::OptimisticLockConflict));

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_update_rejects_non_draft() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        // Bascule validated + journal_entry stub (respecte la CHECK
        // chk_invoices_validated_has_je de la Story 5.2).
        let (_v, je_id) = force_validate(&pool, company_id, inv.id).await;

        let err = update(
            &pool,
            company_id,
            inv.id,
            inv.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("Y", dec!(1), dec!(10.00))],
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)));

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_journal_entries(&pool, &[je_id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_update_writes_audit_log_wrapper() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("Before", dec!(1), dec!(100.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let _ = update(
            &pool,
            company_id,
            inv.id,
            inv.version,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("After", dec!(2), dec!(50.00))],
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap();

        let entries = audit_log::find_by_entity(&pool, "invoice", inv.id, 10)
            .await
            .unwrap();
        let upd = entries
            .iter()
            .find(|e| e.action == "invoice.updated")
            .expect("invoice.updated audit entry");
        let details = upd.details_json.as_ref().unwrap();
        assert!(details.get("before").is_some());
        assert!(details.get("after").is_some());

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_delete_cascades_lines() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, lines) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![
                    sample_line("L1", dec!(1), dec!(10.00)),
                    sample_line("L2", dec!(1), dec!(20.00)),
                ],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let line_id = lines[0].id;

        delete(&pool, company_id, inv.id, admin_user_id)
            .await
            .unwrap();

        let found: Option<(i64,)> = sqlx::query_as("SELECT id FROM invoice_lines WHERE id = ?")
            .bind(line_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
        assert!(found.is_none(), "CASCADE must delete lines");

        cleanup_contacts(&pool, &[contact_id]).await;
    }

    /// ⛔ **Le test du SUCCÈS est devenu le test du REFUS** (Story 25-2-b-2,
    /// #440) — et il est **renommé**, ce qui n'est pas cosmétique :
    /// `…_removes_invoice_and_je` affirmerait un résultat que ce test ne mesure
    /// plus. *Un nom qui affirme l'ancien résultat est un test muet.*
    ///
    /// Après cette story, **aucun succès n'existe plus sur ce chemin** : une
    /// facture validée se dévalide d'abord. Ce que le test garde de son état
    /// d'avant, c'est le contrôle que **rien n'a bougé** — ni la facture, ni
    /// son écriture : un refus qui détruirait à moitié serait pire que le
    /// chemin retiré.
    #[tokio::test]
    async fn test_delete_validated_requires_unvalidate_first() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (id, _v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            today(),
            None,
            dec!(10.00),
        )
        .await;

        let err = delete(&pool, company_id, id, admin_user_id)
            .await
            .unwrap_err();

        // ⛔ Un code PROPRE, et non le fourre-tout `IllegalStateTransition` :
        // l'utilisateur doit apprendre QUEL geste débloque le sien.
        assert!(
            matches!(err, DbError::InvoiceMustBeUnvalidatedFirst),
            "attendu InvoiceMustBeUnvalidatedFirst, obtenu {err:?}"
        );

        // La facture est intacte, et toujours validée.
        let inv: Option<(String, Option<i64>)> =
            sqlx::query_as("SELECT status, journal_entry_id FROM invoices WHERE id = ?")
                .bind(id)
                .fetch_optional(&pool)
                .await
                .unwrap();
        let (statut, je_lie) = inv.expect("la facture ne doit PAS être supprimée");
        assert_eq!(statut, "validated");
        assert_eq!(je_lie, Some(je_id), "le lien vers l'écriture est intact");

        // L'écriture comptable est intacte, elle aussi.
        let je: Option<(i64,)> = sqlx::query_as("SELECT id FROM journal_entries WHERE id = ?")
            .bind(je_id)
            .fetch_optional(&pool)
            .await
            .unwrap();
        assert!(je.is_some(), "l'écriture ne doit PAS être supprimée");

        // Et rien n'est tracé : un refus n'est pas un geste.
        let inv_audit = audit_log::find_by_entity(&pool, "invoice", id, 10)
            .await
            .unwrap();
        assert!(
            !inv_audit.iter().any(|e| e.action == "invoice.deleted"),
            "aucun `invoice.deleted` ne doit être journalisé sur un refus"
        );

        // Nettoyage : la facture ne part qu'une fois dévalidée — ce qui vérifie
        // au passage que le chemin de sortie annoncé par le refus existe.
        unvalidate(
            &pool,
            company_id,
            id,
            crate::entities::Acteur::utilisateur(admin_user_id),
            2,
        )
        .await
        .expect("la dévalidation est le chemin que le refus désigne");
        delete(&pool, company_id, id, admin_user_id)
            .await
            .expect("un brouillon se supprime");
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    /// #219 — un statut ni `draft` ni `validated` (ex. `cancelled`) reste
    /// non supprimable.
    #[tokio::test]
    async fn test_delete_rejects_cancelled() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();
        sqlx::query("UPDATE invoices SET status = 'cancelled' WHERE id = ?")
            .bind(inv.id)
            .execute(&pool)
            .await
            .unwrap();

        let err = delete(&pool, company_id, inv.id, admin_user_id)
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::IllegalStateTransition(_)));

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_delete_writes_audit_log() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();
        delete(&pool, company_id, inv.id, admin_user_id)
            .await
            .unwrap();

        let entries = audit_log::find_by_entity(&pool, "invoice", inv.id, 10)
            .await
            .unwrap();
        assert!(entries.iter().any(|e| e.action == "invoice.deleted"));

        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_list_filters_by_status_and_date_range() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("L", dec!(1), dec!(50.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                status: Some("draft".into()),
                contact_id: Some(contact_id),
                date_from: Some(today()),
                date_to: Some(today()),
                limit: 100,
                offset: 0,
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();
        assert!(result.items.iter().any(|i| i.id == inv.id));

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_find_by_id_returns_lines_ordered_by_position() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![
                    sample_line("A", dec!(1), dec!(10.00)),
                    sample_line("B", dec!(1), dec!(20.00)),
                    sample_line("C", dec!(1), dec!(30.00)),
                ],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let (_, lines) = find_by_id_with_lines(&pool, company_id, inv.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(lines.len(), 3);
        for (idx, l) in lines.iter().enumerate() {
            assert_eq!(l.position, idx as i32);
        }

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_db_rejects_quantity_zero_via_direct_insert() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let err = sqlx::query(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, \
             unit_price, vat_rate, line_total) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(inv.id)
        .bind(99)
        .bind("bad")
        .bind(dec!(0))
        .bind(dec!(10.00))
        .bind(dec!(8.10))
        .bind(dec!(0))
        .execute(&pool)
        .await
        .unwrap_err();
        assert!(matches!(
            map_db_error(err),
            DbError::CheckConstraintViolation(_)
        ));

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_db_rejects_invalid_status_via_direct_update() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let err = sqlx::query("UPDATE invoices SET status = 'bogus' WHERE id = ?")
            .bind(inv.id)
            .execute(&pool)
            .await
            .unwrap_err();
        assert!(matches!(
            map_db_error(err),
            DbError::CheckConstraintViolation(_)
        ));

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_list_orders_by_date_desc_by_default() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let old_date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let mid_date = NaiveDate::from_ymd_opt(2026, 2, 15).unwrap();
        let new_date = NaiveDate::from_ymd_opt(2026, 4, 10).unwrap();

        let mut ids = Vec::new();
        for d in [old_date, mid_date, new_date] {
            let (inv, _) = create(
                &pool,
                crate::entities::Acteur::utilisateur(admin_user_id),
                NewInvoice {
                    vat_rounding: Default::default(),
                    reverse_charge: None,
                    company_id,
                    contact_id,
                    date: d,
                    due_date: None,
                    payment_terms: None,
                    lines: vec![sample_line("L", dec!(1), dec!(10.00))],
                    project_id: None,
                },
            )
            .await
            .unwrap();
            ids.push(inv.id);
        }

        let result = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                contact_id: Some(contact_id),
                limit: 100,
                offset: 0,
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();

        // Filtre contact restreint les résultats à nos 3 factures → tri date DESC.
        let dates: Vec<NaiveDate> = result.items.iter().map(|i| i.date).collect();
        assert_eq!(dates, vec![new_date, mid_date, old_date]);

        cleanup_invoices(&pool, &ids).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_list_filter_excludes_out_of_range_dates() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let inside = NaiveDate::from_ymd_opt(2026, 3, 15).unwrap();
        let outside = NaiveDate::from_ymd_opt(2025, 12, 31).unwrap();

        let (inv_in, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: inside,
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("L", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let (inv_out, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: outside,
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("L", dec!(1), dec!(10.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                contact_id: Some(contact_id),
                date_from: Some(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
                date_to: Some(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()),
                limit: 100,
                offset: 0,
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();

        assert!(result.items.iter().any(|i| i.id == inv_in.id));
        assert!(
            !result.items.iter().any(|i| i.id == inv_out.id),
            "out-of-range invoice must be excluded by date filter"
        );

        cleanup_invoices(&pool, &[inv_in.id, inv_out.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    // -----------------------------------------------------------------------
    // Story 5.4 — Échéancier factures
    // -----------------------------------------------------------------------

    /// Assure un `fiscal_years` couvrant une plage large pour la company de
    /// test (idempotent). Crée aussi un `journal_entries` stub et bascule
    /// l'invoice en `validated` avec la FK — nécessaire pour satisfaire la
    /// CHECK `chk_invoices_validated_has_je` (Story 5.2 mig 20260417000002).
    /// ⛔ **Rouvre l'exercice qu'elle rend, et ce n'est pas une commodité.**
    ///
    /// Ces tests tournent sur une base **partagée et persistante**, et plusieurs
    /// d'entre eux ferment cet exercice-là pour éprouver la garde
    /// `FiscalYearClosed`, puis le rouvrent **après** leurs assertions. Qu'une
    /// assertion panique — une mutation de contrôle, une régression — et la
    /// réouverture ne s'exécute jamais : l'exercice reste `Closed`, et **tous**
    /// les tests suivants qui valident une facture rougissent, sur un module
    /// que la branche ne touche pas. C'est **KF-039** (#310), et c'est arrivé
    /// pendant le développement de la 25-2-b-2.
    ///
    /// Le nettoyage confié à l'appelant ne survit pas à son propre échec. Le
    /// remettre **ici**, au montage, le rend inconditionnel — comme le
    /// `setup()` de `journal_entries::tests` efface toute borne de période
    /// laissée derrière. *Un résidu se neutralise là où on le lit, pas là où on
    /// l'a créé.*
    ///
    /// ⛔ **ET ELLE LE DIT — la réparation est BAVARDE, délibérément.** Muette,
    /// elle désarmerait la réparation jumelle de `journal_entries::tests` :
    /// `ensure_open_fiscal_year` ne purge les écritures, le compteur et
    /// l'exercice **que** s'il le trouve `Closed`, et retourne sans rien faire
    /// dès qu'il est `Open`. Rouvrir en silence ferait donc sauter sa purge —
    /// deux résidus survivraient, et **le seul symptôme qui trahissait la mort
    /// d'un run aurait disparu**. *On aurait échangé un rouge diagnosticable
    /// contre un vert trompeur.* Un run qui a dû réparer doit le dire.
    ///
    /// ⚠️ **Constat daté, non garantie** : au 2026-09-23, aucun appelant ne
    /// ferme l'exercice puis ne rappelle ce montage — les deux seules
    /// fermetures du module le font **après** `create_and_validate`. Rien ne
    /// l'impose, et un futur test qui inverserait cet ordre verrait sa
    /// fermeture annulée sous lui. Il échouerait bruyamment — le refus attendu
    /// n'arriverait pas —, mais le diagnostic partirait du mauvais bout.
    async fn ensure_fiscal_year(pool: &MySqlPool, company_id: i64) -> i64 {
        if let Some((id,)) =
            // ⚠️ `ORDER BY id` : la lecture non déterministe était sans
            // conséquence, l'ÉCRITURE qui la suit en a une. Un second exercice
            // sur cette société — aucun montage n'en crée aujourd'hui — ferait
            // sinon rouvrir l'un d'eux au hasard.
            sqlx::query_as::<_, (i64,)>(
                "SELECT id FROM fiscal_years WHERE company_id = ? ORDER BY id LIMIT 1",
            )
            .bind(company_id)
            .fetch_optional(pool)
            .await
            .unwrap()
        {
            let repare = sqlx::query(
                "UPDATE fiscal_years SET status = 'Open' WHERE id = ? AND status <> 'Open'",
            )
            .bind(id)
            .execute(pool)
            .await
            .unwrap()
            .rows_affected();
            if repare == 1 {
                eprintln!(
                    "⚠️  ensure_fiscal_year : exercice {id} trouvé CLOS et rouvert — un run \
                     précédent est mort avant son nettoyage (KF-039). Des écritures et une ligne \
                     de `journal_entry_number_sequences` peuvent subsister : reconstruire la base \
                     avant de diagnostiquer un rouge."
                );
            }
            return id;
        }
        let res = sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, 'Test5.4Exercice', '2020-01-01', '2030-12-31', 'Open')",
        )
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
        res.last_insert_id() as i64
    }

    /// Un rappel minimal, pour le motif 3 (Story 25-2-b-1, #440).
    async fn insert_stub_reminder(pool: &MySqlPool, company_id: i64, invoice_id: i64) -> i64 {
        sqlx::query(
            "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, \
             sent_at, channel, subject, body) \
             VALUES (?, ?, 1, 0.00, NOW(6), 'manual', 'stub', 'stub')",
        )
        .bind(company_id)
        .bind(invoice_id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    }

    /// Une transaction bancaire **rapprochée** de `je_id`, pour le motif 7.
    ///
    /// ⚠️ Elle exige un compte bancaire et un import : l'état n'est atteignable
    /// par aucun chemin de l'application (le rapprochement pointe une écriture
    /// neuve ou, par le rattachement — Story 29-8 —, celle d'un **règlement**,
    /// jamais celle de vente), il se construit donc à la main — et c'est
    /// précisément pourquoi la garde existe, la FK étant `ON DELETE SET NULL`.
    async fn insert_stub_bank_transaction(pool: &MySqlPool, company_id: i64, je_id: i64) -> i64 {
        let account_id = sqlx::query(
            "INSERT INTO bank_accounts (company_id, bank_name, iban) VALUES (?, 'Stub', ?)",
        )
        .bind(company_id)
        .bind(format!("CH93007620116238529{:02}", je_id % 100))
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let import_id = sqlx::query(
            "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
             source_format, period_from, period_to, imported_by_user_id) \
             VALUES (?, ?, 'stub.xml', ?, 'CAMT053_V04', ?, ?, \
             (SELECT id FROM users WHERE company_id = ? LIMIT 1))",
        )
        .bind(company_id)
        .bind(account_id)
        .bind(format!("{:064}", je_id))
        .bind(today())
        .bind(today())
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        sqlx::query(
            "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, \
             booking_date, amount, currency, details, matched_entry_id) \
             VALUES (?, ?, ?, ?, 100.00, 'CHF', 'stub', ?)",
        )
        .bind(company_id)
        .bind(import_id)
        .bind(account_id)
        .bind(today())
        .bind(je_id)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    }

    async fn insert_stub_journal_entry(pool: &MySqlPool, company_id: i64, fy_id: i64) -> i64 {
        let (max_n,): (Option<i64>,) = sqlx::query_as(
            "SELECT MAX(entry_number) FROM journal_entries \
             WHERE company_id = ? AND fiscal_year_id = ?",
        )
        .bind(company_id)
        .bind(fy_id)
        .fetch_one(pool)
        .await
        .unwrap();
        let next_n = max_n.unwrap_or(0) + 1;
        let res = sqlx::query(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, \
             entry_date, journal, description) VALUES (?, ?, ?, ?, 'Ventes', 'stub-5.4')",
        )
        .bind(company_id)
        .bind(fy_id)
        .bind(next_n)
        .bind(today())
        .execute(pool)
        .await
        .unwrap();
        res.last_insert_id() as i64
    }

    /// Bascule une facture brouillon en `validated` avec un journal_entry
    /// stub lié, sans passer par validate_invoice (qui requiert la config
    /// complète company_invoice_settings + sequences). Retourne
    /// `(new_version, journal_entry_id)` — ce dernier est utile pour le
    /// cleanup car `ON DELETE RESTRICT` empêche la purge tant qu'une
    /// invoice référence la je.
    async fn force_validate(pool: &MySqlPool, company_id: i64, invoice_id: i64) -> (i32, i64) {
        let fy_id = ensure_fiscal_year(pool, company_id).await;
        let je_id = insert_stub_journal_entry(pool, company_id, fy_id).await;
        sqlx::query(
            "UPDATE invoices SET status = 'validated', journal_entry_id = ?, \
             version = version + 1 WHERE id = ?",
        )
        .bind(je_id)
        .bind(invoice_id)
        .execute(pool)
        .await
        .unwrap();
        let (v,): (i32,) = sqlx::query_as("SELECT version FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .fetch_one(pool)
            .await
            .unwrap();
        (v, je_id)
    }

    async fn cleanup_journal_entries(pool: &MySqlPool, ids: &[i64]) {
        if ids.is_empty() {
            return;
        }
        let mut qb: QueryBuilder<sqlx::MySql> =
            QueryBuilder::new("DELETE FROM journal_entries WHERE id IN (");
        let mut sep = qb.separated(", ");
        for id in ids {
            sep.push_bind(*id);
        }
        sep.push_unseparated(")");
        qb.build().execute(pool).await.ok();
    }

    // -----------------------------------------------------------------------
    // Story 25-2-b-1 (#440) — la dévalidation.
    // -----------------------------------------------------------------------

    /// Dévalide et rend `(résultat, statut, numéro, écriture encore là ?)`.
    ///
    /// ⚠️ Le montage passe par `force_validate` : il pose un état validé sans
    /// consommer le compteur de numéros, ce qui convient aux empêchements. **Le
    /// test du NUMÉRO, lui, emprunte le vrai chemin** — c'est tout son objet.
    async fn devalider(
        pool: &MySqlPool,
        company_id: i64,
        invoice_id: i64,
        user_id: i64,
        version: i32,
        je_id: i64,
    ) -> (Result<Invoice, DbError>, String, Option<String>, bool) {
        let r = unvalidate(
            pool,
            company_id,
            invoice_id,
            crate::entities::Acteur::utilisateur(user_id),
            version,
        )
        .await
        .map(|(invoice, _lines)| invoice);
        let (statut, numero): (String, Option<String>) =
            sqlx::query_as("SELECT status, invoice_number FROM invoices WHERE id = ?")
                .bind(invoice_id)
                .fetch_one(pool)
                .await
                .unwrap();
        let reste: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE id = ?")
            .bind(je_id)
            .fetch_one(pool)
            .await
            .unwrap();
        (r, statut, numero, reste == 1)
    }

    /// Efface la facture **puis** son écriture — dans cet ordre, la FK
    /// `journal_entry_id` étant `ON DELETE RESTRICT`.
    ///
    /// ⛔ **`cleanup_journal_entries` ne suffit PAS** : son `.ok()` avale
    /// l'échec de clé étrangère, et la facture reste, liée à une écriture. Le
    /// `delete_all_by_company` du montage de `journal_entries::tests` échoue
    /// alors au run suivant, sur un module que la branche ne touche pas — c'est
    /// **KF-039** (#310), et ces tests l'ont réveillée avant de le corriger ici.
    async fn nettoyer_facture(pool: &MySqlPool, invoice_id: i64, je_id: i64) {
        sqlx::query("DELETE FROM invoice_lines WHERE invoice_id = ?")
            .bind(invoice_id)
            .execute(pool)
            .await
            .ok();
        sqlx::query("DELETE FROM invoices WHERE id = ?")
            .bind(invoice_id)
            .execute(pool)
            .await
            .unwrap();
        cleanup_journal_entries(pool, &[je_id]).await;
    }

    /// ⛔ **LE CHEMIN NOMINAL.** La facture repasse en brouillon, **garde son
    /// numéro**, et son écriture disparaît — dans cet ordre, la FK étant
    /// `RESTRICT`.
    #[tokio::test]
    async fn devalider_repasse_en_brouillon_garde_le_numero_et_supprime_l_ecriture() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            None,
            dec!(100),
        )
        .await;
        // ⚠️ Le numéro porte l'`id` : `UNIQUE (company_id, invoice_number)` rend
        // un numéro FIXE non rejouable, et le test échouerait au deuxième run
        // sur un `Duplicate entry` — mode d'échec KF-039, commis ici même à la
        // première rédaction.
        let numero_attendu = format!("F-TEST-DEVAL-{id}");
        sqlx::query("UPDATE invoices SET invoice_number = ? WHERE id = ?")
            .bind(&numero_attendu)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, statut, numero, ecriture_restante) =
            devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(r.is_ok(), "dévalidation refusée : {r:?}");
        assert_eq!(statut, "draft");
        assert_eq!(
            numero.as_deref(),
            Some(numero_attendu.as_str()),
            "le numéro doit SURVIVRE : sans cela, chaque cycle en brûlerait un"
        );
        assert!(
            !ecriture_restante,
            "l'écriture comptable doit avoir disparu"
        );

        // L'audit NOMME le geste.
        let actions: Vec<(String,)> = sqlx::query_as(
            "SELECT action FROM audit_log WHERE entity_type = 'invoice' AND entity_id = ?",
        )
        .bind(id)
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(
            actions.iter().any(|(a,)| a == "invoice.unvalidated"),
            "audit `invoice.unvalidated` attendu, obtenu {actions:?}"
        );

        // La facture est un brouillon sans écriture : elle part seule.
        sqlx::query("DELETE FROM invoice_lines WHERE invoice_id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .ok();
        sqlx::query("DELETE FROM invoices WHERE id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }

    /// Motif 1 — RÉGLÉE, et c'est `paid_at` **seul** qui est posé ici : le cas
    /// des factures réglées avant la création d'`invoice_settlements`.
    #[tokio::test]
    async fn devalider_refuse_une_facture_payee_sans_ligne_de_reglement() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 2).unwrap(),
            None,
            dec!(100),
        )
        .await;
        sqlx::query("UPDATE invoices SET paid_at = NOW(3) WHERE id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, statut, _, ecriture_restante) =
            devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(
                r,
                Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::Settled,
                    ..
                })
            ),
            "attendu Settled, obtenu {r:?}"
        );
        assert_eq!(statut, "validated", "le refus ne doit RIEN changer");
        assert!(ecriture_restante);
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// Motif 4 — ENVOYÉE : refus **sec**, non levable.
    /// ⛔ **L'AUTRE MOITIÉ du motif 1**, et le code dit lui-même qu'elle est
    /// indispensable : la lecture est un `OU` entre `invoice_settlements` et
    /// `paid_at`, et le test jumeau ne pose que le second. Sans ce test-ci,
    /// retirer `settlement.is_some() ||` ne ferait rougir **rien** — le
    /// règlement **partiel**, qui ne pose pas `paid_at`, passerait.
    ///
    /// *(Trou trouvé en passe 1 de revue, lentille C. Le compte rendu de
    /// l'implémentation affirmait pourtant les cinq empêchements prouvés.)*
    #[tokio::test]
    async fn devalider_refuse_un_reglement_partiel_sans_paid_at() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 3).unwrap(),
            None,
            dec!(100),
        )
        .await;
        // Le règlement porte SA propre écriture (`journal_entry_id` est UNIQUE
        // et NOT NULL), distincte de celle de la facture.
        let fy_id = ensure_fiscal_year(&pool, company_id).await;
        let je_reglement = insert_stub_journal_entry(&pool, company_id, fy_id).await;
        // ⚠️ `chk_invoice_settlements_counterparty` exige une contrepartie :
        // un compte interne OU un compte bancaire, jamais ni l'un ni l'autre.
        let compte_id: i64 =
            sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? LIMIT 1")
                .bind(company_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        sqlx::query(
            "INSERT INTO invoice_settlements (company_id, invoice_id, journal_entry_id, \
             amount, settled_on, settlement_type, settlement_account_id) \
             VALUES (?, ?, ?, ?, ?, 'internal_account', ?)",
        )
        .bind(company_id)
        .bind(id)
        .bind(je_reglement)
        .bind(dec!(40))
        .bind(today())
        .bind(compte_id)
        .execute(&pool)
        .await
        .unwrap();
        // ⚠️ `paid_at` reste NULL : c'est tout l'objet du test.
        let paid_at: Option<chrono::NaiveDateTime> =
            sqlx::query_scalar("SELECT paid_at FROM invoices WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(paid_at.is_none(), "le montage doit laisser `paid_at` NULL");

        let (r, statut, _, ecriture_restante) =
            devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(
                r,
                Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::Settled,
                    ..
                })
            ),
            "un règlement PARTIEL doit refuser, sans `paid_at` ; obtenu {r:?}"
        );
        assert_eq!(statut, "validated");
        assert!(ecriture_restante);

        sqlx::query("DELETE FROM invoice_settlements WHERE invoice_id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        cleanup_journal_entries(&pool, &[je_reglement]).await;
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// Le **motif 2**, qu'aucun test n'atteignait — ni de dépôt ni E2E.
    ///
    /// ⚠️ La facture n'est ni payée ni réglée : sans cela, le motif 1 parlerait
    /// le premier et ce test certifierait le mauvais empêchement.
    #[tokio::test]
    async fn devalider_refuse_une_facture_creditee() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 4).unwrap(),
            None,
            dec!(100),
        )
        .await;
        let cn = sqlx::query(
            "INSERT INTO credit_notes (company_id, contact_id, invoice_id, status, date) \
             VALUES (?, ?, ?, 'draft', ?)",
        )
        .bind(company_id)
        .bind(contact_id)
        .bind(id)
        .bind(today())
        .execute(&pool)
        .await
        .unwrap();
        let cn_id = cn.last_insert_id() as i64;

        let (r, statut, _, ecriture_restante) =
            devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(
                r,
                Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::Credited,
                    ..
                })
            ),
            "attendu Credited, obtenu {r:?}"
        );
        assert_eq!(statut, "validated");
        assert!(ecriture_restante);

        // L'avoir référence la facture (RESTRICT) : il part en premier.
        sqlx::query("DELETE FROM credit_notes WHERE id = ?")
            .bind(cn_id)
            .execute(&pool)
            .await
            .unwrap();
        nettoyer_facture(&pool, id, je_id).await;
    }

    #[tokio::test]
    async fn devalider_refuse_une_facture_envoyee_au_client() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 3).unwrap(),
            None,
            dec!(100),
        )
        .await;
        sqlx::query("UPDATE invoices SET emailed_at = NOW(3), emailed_to = ? WHERE id = ?")
            .bind("client@example.invalid")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, statut, _, _) = devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(
                r,
                Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::Emailed,
                    ..
                })
            ),
            "attendu Emailed, obtenu {r:?}"
        );
        assert_eq!(statut, "validated");
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// Motif 7 — ÉCRITURE RAPPROCHÉE. ⚠️ L'état se construit à la main : aucun
    /// chemin de l'application ne rapproche l'écriture de **vente** (des six
    /// chemins, les cinq sites de `reconciliation.rs` rapprochent une écriture
    /// **neuve**, le rattachement de la Story 29-8 l'écriture d'un
    /// **règlement**). La
    /// garde n'en est pas moins nécessaire — la FK est `ON DELETE SET NULL`, et
    /// sans elle le lien s'effacerait **en silence**.
    #[tokio::test]
    async fn devalider_refuse_une_ecriture_rapprochee() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 4).unwrap(),
            None,
            dec!(100),
        )
        .await;
        let bank_tx_id = insert_stub_bank_transaction(&pool, company_id, je_id).await;

        let (r, statut, _, _) = devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(
                r,
                Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::MatchedBankTransaction,
                    ..
                })
            ),
            "attendu MatchedBankTransaction, obtenu {r:?}"
        );
        assert_eq!(statut, "validated");
        // ⚠️ Le helper crée TROIS lignes : la transaction, son import et le
        // compte bancaire. N'effacer que la première laisse deux orphelines par
        // run sur la base partagée — la fuite que `nettoyer_facture` ne connaît
        // pas (KF-039, #310).
        let (import_id, account_id): (i64, i64) = sqlx::query_as(
            "SELECT bi.id, bi.bank_account_id FROM bank_transactions bt \
             JOIN bank_imports bi ON bi.id = bt.import_id WHERE bt.id = ?",
        )
        .bind(bank_tx_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        sqlx::query("DELETE FROM bank_transactions WHERE id = ?")
            .bind(bank_tx_id)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM bank_imports WHERE id = ?")
            .bind(import_id)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM bank_accounts WHERE id = ?")
            .bind(account_id)
            .execute(&pool)
            .await
            .unwrap();
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// ⛔ **LA PRÉCÉDENCE**, et elle se vérifie de part et d'autre de l'appel à
    /// `delete_in_tx` : la facture porte **un rappel** (motif 3, contrôlé ici)
    /// **et** son exercice est clos (motif 5, contrôlé dans `delete_in_tx`).
    /// C'est le rappel qui doit parler — sans quoi l'ordre annoncé par la fiche
    /// ne serait qu'une intention.
    #[tokio::test]
    async fn devalider_rend_le_premier_empechement_de_l_ordre() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 5).unwrap(),
            None,
            dec!(100),
        )
        .await;
        insert_stub_reminder(&pool, company_id, id).await;
        let fy_id: i64 =
            sqlx::query_scalar("SELECT fiscal_year_id FROM journal_entries WHERE id = ?")
                .bind(je_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
            .bind(fy_id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, _, _, _) = devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(
                r,
                Err(DbError::InvoiceNotUnvalidatable {
                    blocker: UnvalidationBlocker::HasReminders,
                    ..
                })
            ),
            "le rappel (motif 3) parle AVANT l'exercice clos (motif 5) ; obtenu {r:?}"
        );

        sqlx::query("UPDATE fiscal_years SET status = 'Open' WHERE id = ?")
            .bind(fy_id)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM invoice_reminders WHERE invoice_id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// ⛔ **Le verrou optimiste parle AVANT les empêchements**, et c'est ce test
    /// qui le prouve : la facture est **envoyée** (motif 4) *et* la version est
    /// périmée. Sans le contrôle en tête de fonction, c'est `INVOICE_EMAILED`
    /// qui sortirait — un motif métier pour un état que le client ne voit déjà
    /// plus.
    ///
    /// ⚠️ *Le test voisin ne suffisait pas* : l'`UPDATE` porte lui-même
    /// `AND version = ?`, si bien qu'un conflit ressort même sans le contrôle
    /// initial. Retirer celui-ci ne faisait rougir aucun test — mutation jouée,
    /// survécue, d'où celui-ci.
    /// Le motif **5**, et il n'était asserté NULLE PART sur le chemin facture.
    ///
    /// ⛔ La 25-2-b-2 supprime `test_delete_validated_in_closed_fy_is_rejected`
    /// au motif que la b-1 en reprend la propriété. Elle ne la reprenait pas :
    /// la fiche avait vérifié que la contrepartie était **prescrite**, non
    /// qu'elle **existait**. Le test de précédence pose bien un exercice clos,
    /// mais il assert que le **rappel** parle avant — donc il n'établit jamais
    /// que l'exercice clos, seul, refuse.
    ///
    /// *Une couverture qu'on supprime au nom d'un équivalent qui n'existe pas
    /// disparaît sans que rien ne rougisse.*
    #[tokio::test]
    async fn devalider_refuse_un_exercice_clos() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 6).unwrap(),
            None,
            dec!(100),
        )
        .await;
        // ⚠️ Aucun empêchement d'`unvalidate` n'est posé : sans cela, l'un des
        // motifs 1 à 4 ou 7 parlerait avant et le test certifierait un autre
        // refus que celui qu'il annonce.
        let fy_id: i64 =
            sqlx::query_scalar("SELECT fiscal_year_id FROM journal_entries WHERE id = ?")
                .bind(je_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
            .bind(fy_id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, statut, _, ecriture_restante) =
            devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(r, Err(DbError::FiscalYearClosed)),
            "attendu FiscalYearClosed, obtenu {r:?}"
        );
        assert_eq!(statut, "validated", "le refus ne doit RIEN changer");
        assert!(ecriture_restante);

        sqlx::query("UPDATE fiscal_years SET status = 'Open' WHERE id = ?")
            .bind(fy_id)
            .execute(&pool)
            .await
            .unwrap();
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// Le motif **6** vit dans `delete_in_tx`, pas dans `unvalidate` : rien ne
    /// prouverait qu'il **remonte** si aucun test ne le traversait par la
    /// dévalidation. Le test de précédence, lui, montre l'inverse — un
    /// empêchement d'`unvalidate` qui parle avant, donc sans jamais atteindre
    /// `delete_in_tx`.
    #[tokio::test]
    async fn devalider_refuse_une_periode_verrouillee() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let date = NaiveDate::from_ymd_opt(2026, 3, 5).unwrap();
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            date,
            None,
            dec!(100),
        )
        .await;
        // ⚠️ La borne se pose sur la date de l'ÉCRITURE, qu'il faut lire : le
        // stub de `force_validate` est daté de `today()`, non de la date de
        // la facture. Une borne posée sur cette dernière laisse passer, et le
        // test rougit pour une raison de montage — c'est arrivé ici.
        let entry_date: NaiveDate =
            sqlx::query_scalar("SELECT entry_date FROM journal_entries WHERE id = ?")
                .bind(je_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
            .bind(entry_date)
            .bind(company_id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, statut, _, ecriture_restante) =
            devalider(&pool, company_id, id, admin_user_id, v, je_id).await;

        assert!(
            matches!(r, Err(DbError::PeriodLocked { .. })),
            "attendu PeriodLocked, obtenu {r:?}"
        );
        assert_eq!(statut, "validated", "le refus ne doit RIEN changer");
        assert!(
            ecriture_restante,
            "l'écriture survit : la transaction est annulée en entier"
        );

        sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
            .bind(company_id)
            .execute(&pool)
            .await
            .unwrap();
        nettoyer_facture(&pool, id, je_id).await;
    }

    #[tokio::test]
    async fn devalider_le_verrou_parle_avant_les_empechements() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 7).unwrap(),
            None,
            dec!(100),
        )
        .await;
        sqlx::query("UPDATE invoices SET emailed_at = NOW(3) WHERE id = ?")
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();

        let (r, statut, _, _) = devalider(&pool, company_id, id, admin_user_id, v - 1, je_id).await;

        assert!(
            matches!(r, Err(DbError::OptimisticLockConflict)),
            "la version périmée parle avant l'empêchement « envoyée » ; obtenu {r:?}"
        );
        assert_eq!(statut, "validated");
        nettoyer_facture(&pool, id, je_id).await;
    }

    /// Le verrou optimiste : une version périmée est refusée, et **avant** les
    /// empêchements — inutile de dire pourquoi c'est bloqué si l'état lu n'est
    /// plus celui du client.
    #[tokio::test]
    async fn devalider_refuse_une_version_perimee() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let (id, v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            NaiveDate::from_ymd_opt(2026, 3, 6).unwrap(),
            None,
            dec!(100),
        )
        .await;

        let (r, statut, _, _) = devalider(&pool, company_id, id, admin_user_id, v - 1, je_id).await;

        assert!(
            matches!(r, Err(DbError::OptimisticLockConflict)),
            "attendu OptimisticLockConflict, obtenu {r:?}"
        );
        assert_eq!(statut, "validated");
        nettoyer_facture(&pool, id, je_id).await;
    }

    async fn create_and_validate(
        pool: &MySqlPool,
        company_id: i64,
        admin_user_id: i64,
        contact_id: i64,
        date: NaiveDate,
        due_date: Option<NaiveDate>,
        amount: Decimal,
    ) -> (i64, i32, i64) {
        let (inv, _) = create(
            pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date,
                due_date,
                payment_terms: None,
                lines: vec![sample_line("X", dec!(1), amount)],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let (v, je_id) = force_validate(pool, company_id, inv.id).await;
        (inv.id, v, je_id)
    }

    /// N3 (review pass 3 B) : si `payment_status` est actif (non-`All`), un
    /// `query.status` contradictoire (ex. `draft` ou `cancelled`) est ignoré
    /// silencieusement au profit de la garde implicite `status='validated'`.
    /// Ce test verrouille la sémantique « payment_status l'emporte ».
    #[tokio::test]
    async fn test_payment_status_overrides_contradictory_status_filter() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        // Une facture validée + payée pour qu'elle apparaisse sous Paid.
        let (id, _v, je_id) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            today(),
            Some(today()),
            dec!(42.00),
        )
        .await;
        set_paid_at_for_test(&pool, id, chrono::Utc::now().naive_utc()).await;

        // status='draft' contradictoire avec payment_status=Paid : le repo
        // doit ignorer le `status` et émettre `status='validated'` via le
        // bloc payment_status, retournant 1 ligne au lieu de 0 silencieux.
        let res = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                status: Some("draft".into()),
                payment_status: Some(PaymentStatusFilter::Paid),
                contact_id: Some(contact_id),
                limit: 100,
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();
        assert!(
            res.items.iter().any(|i| i.id == id),
            "facture validée+payée doit apparaître malgré status='draft' (payment_status l'emporte)"
        );

        cleanup_invoices(&pool, &[id]).await;
        cleanup_journal_entries(&pool, &[je_id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_list_filter_overdue() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let t = today();
        let past = t - chrono::Duration::days(30);
        let future = t + chrono::Duration::days(30);

        // 3 validated invoices : overdue-unpaid / overdue-paid / future-unpaid.
        let (id_overdue_unpaid, _, je1) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            past,
            Some(past),
            dec!(100.00),
        )
        .await;
        let (id_overdue_paid, _v_op, je2) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            past,
            Some(past),
            dec!(200.00),
        )
        .await;
        set_paid_at_for_test(&pool, id_overdue_paid, chrono::Utc::now().naive_utc()).await;
        let (id_future_unpaid, _, je3) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            t,
            Some(future),
            dec!(300.00),
        )
        .await;

        let result = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                status: Some("validated".into()),
                contact_id: Some(contact_id),
                payment_status: Some(PaymentStatusFilter::Overdue),
                limit: 100,
                offset: 0,
                ..Default::default()
            },
            t,
        )
        .await
        .unwrap();

        let ids: Vec<i64> = result.items.iter().map(|i| i.id).collect();
        assert!(ids.contains(&id_overdue_unpaid));
        assert!(
            !ids.contains(&id_overdue_paid),
            "une facture overdue mais payée doit être exclue"
        );
        assert!(
            !ids.contains(&id_future_unpaid),
            "une facture future non payée n'est pas overdue"
        );

        cleanup_invoices(
            &pool,
            &[id_overdue_unpaid, id_overdue_paid, id_future_unpaid],
        )
        .await;
        cleanup_journal_entries(&pool, &[je1, je2, je3]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_due_dates_summary_computes_correct_totals() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let t = today();
        let past = t - chrono::Duration::days(10);
        let future = t + chrono::Duration::days(10);

        let (id_overdue, _, je1) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            past,
            Some(past),
            dec!(100.00),
        )
        .await;
        let (id_unpaid_not_overdue, _, je2) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            t,
            Some(future),
            dec!(50.00),
        )
        .await;
        let (id_paid, _v_p, je3) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            t,
            Some(future),
            dec!(500.00),
        )
        .await;
        set_paid_at_for_test(&pool, id_paid, chrono::Utc::now().naive_utc()).await;

        let summary = due_dates_summary(
            &pool,
            company_id,
            &InvoiceListQuery {
                contact_id: Some(contact_id),
                ..Default::default()
            },
            t,
        )
        .await
        .unwrap();

        // Summary = unpaid only. Les 2 impayées (overdue + not-overdue), pas la payée.
        // #246 (21-2a) : totaux en TTC (lignes @ 8.1 %). 100 → 108.10, 50 → 54.05.
        assert_eq!(summary.unpaid_count, 2);
        assert_eq!(summary.unpaid_total, dec!(162.1500));
        assert_eq!(summary.overdue_count, 1);
        assert_eq!(summary.overdue_total, dec!(108.1000));

        cleanup_invoices(&pool, &[id_overdue, id_unpaid_not_overdue, id_paid]).await;
        cleanup_journal_entries(&pool, &[je1, je2, je3]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    #[tokio::test]
    async fn test_due_dates_summary_ignores_payment_status_filter() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (id_unpaid_a, _, je1) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            today(),
            Some(today()),
            dec!(10.00),
        )
        .await;
        let (id_unpaid_b, _, je2) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            today(),
            Some(today()),
            dec!(20.00),
        )
        .await;
        let (id_paid, _v_p, je3) = create_and_validate(
            &pool,
            company_id,
            admin_user_id,
            contact_id,
            today(),
            Some(today()),
            dec!(999.00),
        )
        .await;
        set_paid_at_for_test(&pool, id_paid, chrono::Utc::now().naive_utc()).await;

        // Avec payment_status = Paid → summary doit toujours compter les impayées.
        let summary = due_dates_summary(
            &pool,
            company_id,
            &InvoiceListQuery {
                contact_id: Some(contact_id),
                payment_status: Some(PaymentStatusFilter::Paid),
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();

        // #246 (21-2a) : TTC (lignes @ 8.1 %). 10 → 10.81, 20 → 21.62.
        assert_eq!(summary.unpaid_count, 2);
        assert_eq!(summary.unpaid_total, dec!(32.4300));

        cleanup_invoices(&pool, &[id_unpaid_a, id_unpaid_b, id_paid]).await;
        cleanup_journal_entries(&pool, &[je1, je2, je3]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    /// KF-020 (closes #49) : sous concurrence `update` (mutation) vs `update`
    /// no-op avec le même `expected_version`, le `SELECT FOR UPDATE` ajouté
    /// dans `update` doit garantir qu'aucun client ne reçoit un snapshot stale
    /// déguisé en `200 OK`.
    ///
    /// Avant le fix : la race documentée Story 7-3 §race-condition pouvait
    /// laisser fuiter un état v=N à B alors que A avait commit v=N+1 entre le
    /// BEGIN et le no-op check de B (cf. spec issue #49 T0-T6).
    ///
    /// Après le fix, les seules issues valides sous tokio::join sont :
    /// - **(A=Ok v=N+1, B=Ok v=N)** — B a acquis le X-lock en premier, no-op,
    ///   ROLLBACK ; A a ensuite acquis le lock, vu v=N (B n'a rien commité),
    ///   modifié, commit v=N+1.
    /// - **(A=Ok v=N+1, B=Err OptimisticLockConflict)** — A a acquis le lock
    ///   en premier, modifié, commit v=N+1 ; B a attendu, lu v=N+1,
    ///   version-check applicative N != N+1 → 409.
    ///
    /// L'issue **(A=Ok v=N+1, B=Ok v=N) où B a démarré APRÈS le commit de A**
    /// est éliminée par le X-lock (B serait bloqué par le lock de A jusqu'à
    /// son commit, puis lirait v=N+1 → 409). Le détecter empiriquement de
    /// l'extérieur exigerait des hooks DB-side (cf. KF-021 #50 pour le test
    /// déterministe via barrière SQL).
    ///
    /// Ce test est une **régression sanity-check** : 30 itérations tokio::join
    /// avec assertion d'invariants. Sans le fix, il pourrait passer
    /// occasionnellement (par chance d'ordering), mais devrait flaker quand
    /// le pool est bien chargé. Le test `KF-021 #50` couvrira la détection
    /// déterministe.
    #[tokio::test]
    async fn test_update_concurrent_no_op_vs_mutation_no_stale_snapshot_kf020() {
        dotenvy::dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL required for DB tests");
        // M-3 review remediation : 6 connexions = 2 pour tokio::join (A+B) + 1
        // pour create() séquentiel + 1 pour fetch_one final + 2 marge — évite
        // pool starvation si Tokio scheduling synchronise temporairement les
        // 4 phases sur la même boucle.
        let pool = sqlx::mysql::MySqlPoolOptions::new()
            .max_connections(6)
            .connect(&url)
            .await
            .expect("pool connect");

        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;
        let mut invoices_to_clean: Vec<i64> = Vec::with_capacity(30);

        for iteration in 0..30 {
            // Setup : invoice v=1 avec 1 ligne « Item original ».
            let (inv, _lines) = create(
                &pool,
                crate::entities::Acteur::utilisateur(admin_user_id),
                NewInvoice {
                    vat_rounding: Default::default(),
                    reverse_charge: None,
                    company_id,
                    contact_id,
                    date: today(),
                    due_date: None,
                    payment_terms: Some("30 jours net".into()),
                    lines: vec![sample_line("Item original", dec!(1), dec!(100.00))],
                    project_id: None,
                },
            )
            .await
            .expect("create invoice");
            invoices_to_clean.push(inv.id);
            assert_eq!(
                inv.version, 1,
                "iteration {iteration} : v=1 attendu après create"
            );

            let pool_a = pool.clone();
            let pool_b = pool.clone();
            let id = inv.id;
            let expected_version = inv.version;

            // Task A : mutation effective (description différente).
            let task_a = async move {
                update(
                    &pool_a,
                    company_id,
                    id,
                    expected_version,
                    crate::entities::Acteur::utilisateur(admin_user_id),
                    InvoiceUpdate {
                        contact_id,
                        date: today(),
                        due_date: None,
                        payment_terms: Some("30 jours net".into()),
                        lines: vec![sample_line("Item modifié par A", dec!(1), dec!(100.00))],
                        project_id: None,
                        reverse_charge: None,
                    },
                )
                .await
            };

            // Task B : payload no-op strictement identique à l'état v=1.
            let task_b = async move {
                update(
                    &pool_b,
                    company_id,
                    id,
                    expected_version,
                    crate::entities::Acteur::utilisateur(admin_user_id),
                    InvoiceUpdate {
                        contact_id,
                        date: today(),
                        due_date: None,
                        payment_terms: Some("30 jours net".into()),
                        lines: vec![sample_line("Item original", dec!(1), dec!(100.00))],
                        project_id: None,
                        reverse_charge: None,
                    },
                )
                .await
            };

            let (res_a, res_b) = tokio::join!(task_a, task_b);

            // Lecture finale de l'invoice pour vérifier l'invariant DB.
            let final_invoice = sqlx::query_as::<_, Invoice>(FIND_INVOICE_SCOPED_SQL)
                .bind(id)
                .bind(company_id)
                .fetch_one(&pool)
                .await
                .expect("fetch final invoice");

            // H-1 review remediation : MariaDB peut résoudre un deadlock en
            // rollback-ant l'une ou l'autre tx. Dans ce scenario à 2 acteurs sur
            // un seul row, c'est statistiquement très rare (gap-locks
            // invoice_lines uniquement), mais possible. On accepte
            // `DbError::Sqlx` (avec une trace explicite) au lieu de panic
            // brut — cela évite que CI fail spuriously sur une cause valide
            // mais transitoire. Si A *succeeds*, on assert v=N+1.
            match res_a {
                Ok((ref a_invoice, ref _a_lines)) => {
                    assert_eq!(
                        a_invoice.version, 2,
                        "iteration {iteration} : A.version doit être N+1=2 (mutation effective)"
                    );
                }
                Err(DbError::Sqlx(ref err)) => {
                    eprintln!(
                        "iteration {iteration} : A a perdu un deadlock (rare, accepté) : {err}"
                    );
                    // Si A a deadlock, le DB final reste à v=1 — l'invariant 3
                    // ci-dessous l'attrapera proprement. On continue.
                }
                Err(ref other) => {
                    panic!(
                        "iteration {iteration} : A doit être Ok ou Sqlx(deadlock), got {other:?}"
                    );
                }
            }

            // Invariant 2 : B est soit Ok(v=1, no-op préservé) soit
            // OptimisticLockConflict. Sous deadlock rare, B peut aussi être
            // Sqlx(deadlock) — accepté avec trace.
            match &res_b {
                Ok((b_invoice, _b_lines)) => {
                    assert_eq!(
                        b_invoice.version, 1,
                        "iteration {iteration} : B.version doit être 1 (no-op préserve la version)",
                    );
                    // B a acquis le lock en premier → ROLLBACK no-op ; A,
                    // bloquée pendant la durée de la tx de B, prend le lock
                    // ensuite, voit v=1, modifie, commit v=2.
                }
                Err(DbError::OptimisticLockConflict) => {
                    // A a acquis le lock en premier → commit v=2 → B a vu v=2 → 409. ✓
                }
                Err(DbError::Sqlx(err)) => {
                    eprintln!(
                        "iteration {iteration} : B a perdu un deadlock (rare, accepté) : {err}"
                    );
                }
                Err(other) => {
                    panic!(
                        "iteration {iteration} : B doit être Ok(v=1), OptimisticLockConflict, ou Sqlx(deadlock), got {other:?}"
                    );
                }
            }

            // Invariant 3 : DB final cohérent avec res_a.
            // - Si A=Ok : commit v=2 appliqué.
            // - Si A=Err(Sqlx(deadlock)) : pas de commit, DB reste v=1.
            // - B=Ok(v=1) ou Err(*) ne mute jamais le DB (no-op rollback ou échec).
            let expected_db_version = if res_a.is_ok() { 2 } else { 1 };
            assert_eq!(
                final_invoice.version,
                expected_db_version,
                "iteration {iteration} : DB final v={expected_db_version} attendu (res_a={:?})",
                res_a.as_ref().map(|(i, _)| i.version)
            );
            // total_amount = sum(qty × unit_price) HT, sans TVA (cf. compute_total).
            // Mutation A garde 1×100, donc total inchangé numériquement
            // quel que soit l'outcome — c'est version=2 qui prouve la mutation.
            assert_eq!(
                final_invoice.total_amount,
                dec!(100.0000),
                "iteration {iteration} : DB final total HT inchangé (1×100, sans TVA)"
            );
        }

        cleanup_invoices(&pool, &invoices_to_clean).await;
        cleanup_contacts(&pool, &[contact_id]).await;
        pool.close().await;
    }

    fn line_to_new(l: &InvoiceLine) -> NewInvoiceLine {
        NewInvoiceLine {
            revenue_account_id: None,
            line_type: l.line_type,
            vat_code_id: l.vat_code_id,
            price_type: l.price_type,
            description: l.description.clone(),
            quantity: l.quantity,
            unit_price: l.unit_price,
            vat_rate: l.vat_rate,
        }
    }

    /// KF-004 : payload identique (header + lignes même ordre) → pas de bump
    /// version, `updated_at` inchangé, **mêmes IDs DB pour les lignes** (pas de
    /// DELETE+INSERT), pas d'audit_log `invoice.updated`. `total_amount` reste
    /// cohérent avec les lignes par construction (compute_total est pure).
    #[tokio::test]
    async fn update_no_op_returns_unchanged_entity_no_lines_churn() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, lines) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: Some("30 jours net".into()),
                lines: vec![
                    sample_line("Conseil", dec!(2), dec!(150.00)),
                    sample_line("Hébergement", dec!(1), dec!(50.00)),
                ],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let version_initial = inv.version;
        let updated_at_initial = inv.updated_at;
        let total_initial = inv.total_amount;
        let line_ids_initial: Vec<i64> = lines.iter().map(|l| l.id).collect();

        let (result_inv, result_lines) = update(
            &pool,
            company_id,
            inv.id,
            version_initial,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id: inv.contact_id,
                date: inv.date,
                due_date: inv.due_date,
                payment_terms: inv.payment_terms.clone(),
                lines: lines.iter().map(line_to_new).collect(),
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(result_inv.version, version_initial, "version inchangée");
        assert_eq!(
            result_inv.updated_at, updated_at_initial,
            "updated_at inchangé"
        );
        assert_eq!(result_inv.total_amount, total_initial);
        let line_ids_after: Vec<i64> = result_lines.iter().map(|l| l.id).collect();
        assert_eq!(
            line_ids_after, line_ids_initial,
            "no-op : pas de DELETE+INSERT, IDs lignes identiques"
        );

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'invoice' AND entity_id = ? AND action = 'invoice.updated'",
        )
        .bind(inv.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count.0, 0);

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    /// KF-004 régression : modifier `unit_price` d'une ligne → bump version,
    /// DELETE+INSERT effectif (les IDs lignes changent), audit log présent.
    #[tokio::test]
    async fn update_line_change_bumps_version() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, lines) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("Item A", dec!(1), dec!(100.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let version_initial = inv.version;

        let mut new_lines: Vec<NewInvoiceLine> = lines.iter().map(line_to_new).collect();
        new_lines[0].unit_price = dec!(120.00);

        let (result_inv, _result_lines) = update(
            &pool,
            company_id,
            inv.id,
            version_initial,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id: inv.contact_id,
                date: inv.date,
                due_date: inv.due_date,
                payment_terms: inv.payment_terms.clone(),
                lines: new_lines,
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(result_inv.version, version_initial + 1);

        let count: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'invoice' AND entity_id = ? AND action = 'invoice.updated'",
        )
        .bind(inv.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count.0, 1);

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    /// KF-004 régression : permuter l'ordre des lignes (mêmes contenus) → bump
    /// version. `line_order` est sémantique (détermine l'affichage PDF).
    #[tokio::test]
    async fn update_line_reorder_bumps_version() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;
        let contact_id = create_test_contact(&pool, company_id, admin_user_id).await;

        let (inv, lines) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![
                    sample_line("Ligne A", dec!(1), dec!(100.00)),
                    sample_line("Ligne B", dec!(1), dec!(200.00)),
                ],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let version_initial = inv.version;

        let reordered: Vec<NewInvoiceLine> = vec![line_to_new(&lines[1]), line_to_new(&lines[0])];

        let (result_inv, result_lines) = update(
            &pool,
            company_id,
            inv.id,
            version_initial,
            crate::entities::Acteur::utilisateur(admin_user_id),
            InvoiceUpdate {
                contact_id: inv.contact_id,
                date: inv.date,
                due_date: inv.due_date,
                payment_terms: inv.payment_terms.clone(),
                lines: reordered,
                project_id: None,
                reverse_charge: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(result_inv.version, version_initial + 1);

        // Story 49-2 (T3, AC3) : l'ordre reçu est l'ordre enregistré — la réponse de
        // `update` comme la relecture rendent [B, A] aux positions [0, 1].
        let ordre = |ls: &[InvoiceLine]| -> Vec<(String, i32)> {
            ls.iter()
                .map(|l| (l.description.clone(), l.position))
                .collect()
        };
        let attendu = vec![("Ligne B".to_string(), 0), ("Ligne A".to_string(), 1)];
        assert_eq!(ordre(&result_lines), attendu);
        let (_, relues) = find_by_id_with_lines(&pool, company_id, inv.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(ordre(&relues), attendu);

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }

    // -------------------------------------------------------------------
    // Story 7-4 / KF-005 — search inline tests (T6.4 + Pass 1 F1)
    // -------------------------------------------------------------------

    async fn create_named_contact(
        pool: &MySqlPool,
        company_id: i64,
        user_id: i64,
        name: &str,
    ) -> i64 {
        contacts::create(
            pool,
            crate::entities::Acteur::utilisateur(user_id),
            NewContact {
                vat_number: None,
                company_id,
                contact_type: ContactType::Entreprise,
                name: name.into(),
                first_name: None,
                last_name: None,
                is_client: true,
                is_supplier: false,
                address: None,
                address_street: None,
                address_building: None,
                address_postal_code: None,
                address_city: None,
                address_country: None,
                email: None,
                phone: None,
                ide_number: None,
                client_number: None,
                default_payment_terms: Some("30 jours net".into()),
                default_payment_terms_days: None,
                language: None,
                salutation: crate::entities::contact::Salutation::Neutre,
            },
        )
        .await
        .expect("create_named_contact")
        .id
    }

    /// T6.4 + Pass 1 F1 : couvre le path FULLTEXT `MATCH(c.name)` dans
    /// `list_by_company_paginated` ET `due_dates_summary` (les 2 callsites
    /// refactorés Story 7-4). Sans ce test, la query SQL générée pour
    /// `MATCH(c.name) AGAINST(...)` ne serait jamais exercée par la suite
    /// de tests — un bug dans la composition JOIN + multi-tenant + FULLTEXT
    /// passerait inaperçu.
    #[tokio::test]
    async fn test_filter_by_search_matches_contact_name_fulltext() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;

        // Marker unique 8 chars pour éviter la collision avec d'autres
        // tests qui partagent le même pool DB. Token ≥ 3 chars (indexable
        // via `innodb_ft_min_token_size = 3`).
        let suffix = short_uuid();
        let marker_marie = format!("KFFiveMa{suffix}");
        let marker_pierre = format!("KFFivePi{suffix}");

        let contact_marie = create_named_contact(
            &pool,
            company_id,
            admin_user_id,
            &format!("TestSearchInv {marker_marie} SARL"),
        )
        .await;
        let contact_pierre = create_named_contact(
            &pool,
            company_id,
            admin_user_id,
            &format!("TestSearchInv {marker_pierre} SARL"),
        )
        .await;

        let due = today();
        let (inv_marie, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id: contact_marie,
                date: today(),
                due_date: Some(due),
                payment_terms: None,
                lines: vec![sample_line("Conseil", dec!(1), dec!(100.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();
        let (inv_pierre, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id: contact_pierre,
                date: today(),
                due_date: Some(due),
                payment_terms: None,
                lines: vec![sample_line("Conseil", dec!(1), dec!(200.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        // (1) list_by_company_paginated — search par marker Marie via
        //     `MATCH(c.name) AGAINST('marker*' IN BOOLEAN MODE)`.
        let result = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                search: Some(marker_marie.clone()),
                limit: 100,
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();
        assert!(
            result.items.iter().any(|i| i.id == inv_marie.id),
            "list_by_company_paginated : search par `{marker_marie}` doit retourner la facture Marie"
        );
        assert!(
            !result.items.iter().any(|i| i.id == inv_pierre.id),
            "list_by_company_paginated : la facture Pierre NE doit PAS matcher le marker Marie"
        );

        // (2) due_dates_summary — même search filter. On valide les
        //     deux factures pour qu'elles entrent dans le summary
        //     (`status='validated' AND paid_at IS NULL`).
        let (_, je_marie) = force_validate(&pool, company_id, inv_marie.id).await;
        let (_, je_pierre) = force_validate(&pool, company_id, inv_pierre.id).await;

        let summary = due_dates_summary(
            &pool,
            company_id,
            &InvoiceListQuery {
                search: Some(marker_marie.clone()),
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();
        assert_eq!(
            summary.unpaid_count, 1,
            "due_dates_summary : search par `{marker_marie}` doit retourner unpaid_count=1 (Marie uniquement)"
        );
        assert_eq!(
            summary.unpaid_total,
            // #246 (21-2a) : TTC (100 @ 8.1 % → 108.10).
            dec!(108.1000),
            "due_dates_summary : unpaid_total (TTC) = total facture Marie uniquement"
        );

        cleanup_invoices(&pool, &[inv_marie.id, inv_pierre.id]).await;
        cleanup_journal_entries(&pool, &[je_marie, je_pierre]).await;
        cleanup_contacts(&pool, &[contact_marie, contact_pierre]).await;
    }

    /// Pass 1 F4 (régression) : un input non-vide entièrement composé
    /// d'opérateurs BOOLEAN MODE doit retourner 0 résultats côté invoices
    /// (le fallback LIKE sur `invoice_number`/`payment_terms` est actif,
    /// mais ne matche pas un input gibberish). Vérifie l'absence de skip
    /// silencieux (qui retournerait toutes les factures de la company).
    ///
    /// Pass 2 polish : sanity check positif en début de test pour
    /// distinguer un fail "search retourne 0 systématiquement" (bug grave)
    /// d'un fail "gibberish ne matche pas" (comportement attendu).
    #[tokio::test]
    async fn test_filter_by_search_pure_operators_returns_zero() {
        let pool = test_pool().await;
        let company_id = get_company_id(&pool).await;
        let admin_user_id = get_admin_user_id(&pool).await;

        let suffix = short_uuid();
        let marker = format!("KFFiveF4Inv{suffix}");
        let contact_id = create_named_contact(
            &pool,
            company_id,
            admin_user_id,
            &format!("TestF4Inv {marker} SARL"),
        )
        .await;
        let (inv, _) = create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            NewInvoice {
                vat_rounding: Default::default(),
                reverse_charge: None,
                company_id,
                contact_id,
                date: today(),
                due_date: None,
                payment_terms: None,
                lines: vec![sample_line("L", dec!(1), dec!(50.00))],
                project_id: None,
            },
        )
        .await
        .unwrap();

        // Sanity positive : le marker unique DOIT matcher la facture seedée
        // (sinon le path FULLTEXT MATCH(c.name) est cassé et le test
        // gibberish vacuously-pass avec 0 résultats systématiques).
        let sanity = list_by_company_paginated(
            &pool,
            company_id,
            InvoiceListQuery {
                search: Some(marker.clone()),
                limit: 100,
                ..Default::default()
            },
            today(),
        )
        .await
        .unwrap();
        assert!(
            sanity.items.iter().any(|i| i.id == inv.id),
            "sanity check : search par marker `{marker}` doit matcher la facture seedée — \
             si ça fail, le path search est cassé et les assertions gibberish ci-dessous sont vacuous"
        );

        for gibberish in ["+++", "***", "()()", "~~~"] {
            let result = list_by_company_paginated(
                &pool,
                company_id,
                InvoiceListQuery {
                    search: Some(gibberish.into()),
                    limit: 100,
                    ..Default::default()
                },
                today(),
            )
            .await
            .unwrap();
            // L'invoice ne contient ni `+++` ni `***` etc. dans
            // invoice_number ou payment_terms (`30 jours net`) → 0 match.
            assert!(
                !result.items.iter().any(|i| i.id == inv.id),
                "input pure-opérateurs `{gibberish}` ne doit pas matcher la facture seedée"
            );
        }

        cleanup_invoices(&pool, &[inv.id]).await;
        cleanup_contacts(&pool, &[contact_id]).await;
    }
}
