//! Repository pour la réconciliation bancaire (Story 8-4).
//!
//! Helpers :
//!
//! - [`InvoiceDateWindow`] : **la** fenêtre de dates dans laquelle une
//!   facture peut être réglée par une transaction (Story 28-7, #548) —
//!   seule définition du dépôt, lue par la proposition
//!   ([`find_unpaid_invoices_for_window`]) **et** par l'acceptation
//!   (`accept_one_invoice`, `kesh-api`). Sa borne basse porte sur la
//!   **date d'ancrage** de la facture (Story 29-2, #529) :
//!   [`invoice_payment_anchor`], la plus tardive de sa date, de son
//!   échéance et du jour de Zurich de son dernier rappel non annulé (Story
//!   36-10, #1053), lue par l'acceptation au moyen de
//!   [`invoice_payment_anchor_date`] et par la proposition au moyen de
//!   [`INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL`].
//! - [`invoice_exigibility_date`], [`imputation_order`] et
//!   [`INVOICE_EXIGIBILITY_DATE_SQL`] : la **date d'exigibilité** d'une
//!   facture et l'**ordre d'imputation** qui en découle (art. 87 CO ;
//!   Story 29-5, #668) — le départage, à score égal, des candidates d'un
//!   paiement, et l'ordre de la troncature de la proposition.
//! - [`find_unpaid_invoices_for_window`] : charge les factures
//!   candidates pour le matching d'une transaction bancaire — filtre
//!   multi-tenant + [`InvoiceDateWindow`] + reste dû entre la plus petite
//!   valeur que l'acceptation n'estime pas trop-perçue
//!   ([`least_due_without_overpayment`], Story 29-6, #665)
//!   et le montant plus `underpayment_tolerance` (paiement partiel), dans
//!   l'ordre d'imputation (date d'exigibilité,
//!   date, `id` croissants ; Story 29-5), 50 au plus.
//!   **PAS de filtre currency** (S4-1 Pass 4 revert : colonne
//!   `invoices.currency` n'existe pas v0.1 mono-CHF, cf. L38).
//! - [`find_invoices_slightly_overpaid_for_window`] : les factures que cette
//!   borne basse écarte, à `overpayment_tolerance` près — jamais proposées,
//!   lues pour qu'une règle d'affectation ne prenne pas leur place en silence
//!   (Story 29-6, #665, revue de code P1). Pas de filtre currency non plus.
//! - [`find_underpaid_rents_for_window`] : les **loyers** que le paiement laisse
//!   en partie dus, au-delà de `underpayment_tolerance` — proposés en paiement
//!   partiel si le payeur ou le numéro les désigne (Story 116-2a, #223) ;
//!   [`has_open_rent`] dit s'il y en a à chercher ;
//!   [`count_abandoned_rents_by_lease`] rappelle les différences déjà
//!   abandonnées pour un bail ; [`find_open_rents_by_contact`] liste les loyers
//!   que chaque locataire doit encore (Story 116-2b) ; [`find_customer_names`] et
//!   [`find_lease_party_names`] rendent les noms auxquels se compare celui du
//!   payeur d'un loyer (Story 116-2c).
//! - [`find_open_supplier_invoices_for_window`],
//!   [`find_open_supplier_invoice_in_account_batch`],
//!   [`find_supplier_invoices_masking`] : les factures **fournisseur** d'un
//!   débit — candidates, facture du lot en cours sur le compte, factures qui
//!   masquent la règle (Story 30-1b, #686) ; [`PayableDocument`] rend
//!   l'exigibilité et l'ordre d'imputation communs aux deux sortes de factures.
//! - [`find_pending_transactions_for_account`] : charge les
//!   transactions `status='pending'` non-rejetées (`auto_match_rejected_at IS NULL`)
//!   pour un compte donné, multi-tenant scoped, paginées (`limit` fourni
//!   par la route : défaut 100, plafond 500, sentinelle `limit + 1` pour
//!   `hasMore` — cf. `DEFAULT_PROPOSALS_LIMIT` / `MAX_PROPOSALS_LIMIT`,
//!   `kesh-api/src/routes/reconciliation.rs`).
//! - [`find_contacts_by_ids`] : batch-load Contacts par liste d'IDs
//!   (M5 Pass 1 + MP4-3 Pass 4 — évite N×M queries dans le handler
//!   GET proposals 4-pass architecture).
//! - [`find_by_ids_for_account`] : pré-vol par lot de POST /accept et
//!   POST /reject (1 SELECT IN avant le verrou). **Story 27-4** : sans
//!   filtre de statut ni de rejet (remplace `find_pending_by_ids`, qui
//!   filtrait et faisait refuser tout le lot en 400) — l'appelant classe
//!   chaque ligne et refuse par proposition dans `failed[]`.
//! - [`find_by_id_for_account_for_update`] : relecture **verrouillante**
//!   (lecture courante) d'une transaction par le rejet, quand son
//!   `UPDATE` n'a touché aucune ligne (Story 27-4, AC4), et lecture de
//!   l'annulation d'un rejet, sous verrou, avant son `UPDATE` (Story 28-5a).
//! - [`find_pending_by_id_for_account`] : recharge UNE
//!   `BankTransaction` pending par id (C2 Pass 1 — TOCTOU fix : appelé
//!   inside lock dans `accept_one` pour fermer la fenêtre entre le
//!   pré-flight batch et l'UPDATE).
//!
//! Tous les helpers utilisent l'Executor générique pour accepter
//! `&MySqlPool` (preview) ou `&mut Transaction<MySql>` (handler create
//! dans tx ouverte).

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::dates::borne_basse_stockable;
use kesh_core::horloge::{debut_du_jour_suisse, jour_suisse};
use rust_decimal::Decimal;
use sqlx::{MySql, QueryBuilder};
use std::collections::HashMap;

use crate::entities::bank_transaction::BankTransaction;
use crate::entities::contact::Contact;
use crate::entities::invoice::Invoice;
use crate::entities::supplier_invoice::SupplierInvoice;
use crate::errors::{DbError, map_db_error};
use crate::repositories::invoice_reminders::UNPAID_FEES_JOIN_SQL;
use crate::repositories::invoice_settlements::{
    HALF_CENTIME, INVOICE_AMOUNT_DUE_DERIVED_SQL, amount_due_derived_joins,
    least_due_without_overpayment,
};

// Colonnes Invoice pour SELECT — la liste unique de `repositories::invoices`
// (Story 25-6-b).
use super::invoices::INVOICE_COLUMNS;

/// Facture candidate à la réconciliation, accompagnée de son **reste dû** et
/// de son **TTC**.
///
/// - `amount_due` (#420, Story 25-4-c) — le montant réellement comparé à
///   l'encaissement bancaire : `TTC − avoir émis − Σ règlements`. Une facture
///   déjà réglée en partie attend son **solde**, pas son TTC ; comparer le TTC
///   l'excluait des candidates du virement qui la soldait.
/// - `total_ttc` (#246, Story 21-2b) — conservé pour l'**affichage** seulement
///   (« reste dû sur 1 000.00 »), jamais pour comparer. `invoice.total_amount`
///   est le HT et ne matcherait jamais une facture avec TVA.
///
/// Le reste dû est **brut** (jusqu'à 4 décimales) : l'arrondi au centime est
/// la Story 25-4-c3 (#476), pas celle-ci.
///
/// `#[sqlx(flatten)]` : **premier usage du workspace** — `Invoice` dérive
/// `FromRow` et le SELECT liste ses colonnes via `INVOICE_COLUMNS`, donc le
/// flatten hydrate proprement. `pub` (pas `pub(crate)`) : consommé et
/// destructuré par `kesh-api` (crate séparé).
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UnpaidInvoiceCandidate {
    #[sqlx(flatten)]
    pub invoice: Invoice,
    pub amount_due: Decimal,
    pub total_ttc: Decimal,
    /// Les frais de rappel **non encaissés** (Story 67-1a, D27, D28 : `F − Σ
    /// fee_amount`, `F` au dernier rappel non annulé de chaque niveau), lus par
    /// jointure (`invoice_reminders::UNPAID_FEES_JOIN_SQL`), `0` sans rappel. Le
    /// montant que la proposition accepte en plus du reste dû.
    pub dunning_fees: Decimal,
    /// L'instant UTC du dernier rappel **non annulé**, `None` sans rappel (Story
    /// 116-2b) : le second terme de [`Self::anchor_date`].
    pub last_reminder_at: Option<NaiveDateTime>,
}

impl UnpaidInvoiceCandidate {
    /// La **date d'ancrage** de la candidate, par [`invoice_payment_anchor`] : ce que
    /// lit l'acceptation au moyen de [`invoice_payment_anchor_date`]. Un loyer est
    /// proposé même au-delà de la fenêtre (Story 116-2b) : l'ancre dit s'il l'est.
    pub fn anchor_date(&self) -> NaiveDate {
        invoice_payment_anchor(
            invoice_exigibility_date(&self.invoice),
            self.last_reminder_at,
        )
    }
}

/// Colonnes BankTransaction pour SELECT (cohérent bank_transactions::COLUMNS).
/// Story 38-11b — reprend la source unique, non plus une copie.
const BANK_TX_COLUMNS: &str = super::bank_transactions::COLUMNS;

/// Un paiement règle une facture au plus **30 jours après sa date
/// d'ancrage** — la plus tardive de sa date, de son échéance et de son
/// dernier rappel non annulé ([`invoice_payment_anchor`]) ; borne de
/// [`InvoiceDateWindow::earliest_anchor_date`].
///
/// Au-delà, le paiement n'est ni proposé ni accepté — sauf celui d'un loyer,
/// sans limite d'ancienneté (Story 116-2b). Jusqu'à la Story 29-2
/// (#529), les 30 jours couraient de la seule date de la facture : un
/// paiement après l'échéance, ou après un rappel, n'était jamais proposé.
/// Le nom de la constante reste : c'est le `details.window_days` du contrat
/// d'API.
pub const INVOICE_WINDOW_DAYS_AFTER_INVOICE: i64 = 30;

/// La table dérivée du **dernier rappel non annulé** de chaque facture
/// (alias `rmd`, colonne `last_sent_at`), à placer après `FROM invoices i …`
/// (Story 29-2, #529). **Prérequis : alias `i` sur `invoices`.**
///
/// Un rappel **annulé** (`cancelled_at` posé) n'y compte pas : l'annulation
/// d'un Admin retire déjà la ligne du niveau courant des rappels
/// (`entities::invoice_reminder`) ; elle la retire aussi de l'ancre.
///
/// Patron des jointures du reste dû (`invoice_settlements`) : sans paramètre
/// lié ; la jointure par `invoice_id` porte le scope, la facture étant
/// filtrée par `i.company_id = ?`. Alias `rmd`, distinct de `lt`, `cnt`,
/// `cl_ttc` et `st`, avec lesquels il cohabite dans la proposition.
///
/// ⚠️ **Coût, angle mort écrit (C-29-2-17)** : le scope porte la justesse,
/// pas le coût. Sans `company_id` dans le sous-`SELECT`, la dérivée peut
/// agréger les rappels de **toutes** les sociétés, et la proposition la lit
/// une fois par transaction en attente. MariaDB peut pousser la jointure
/// dans la dérivée (`split_materialized`, index
/// `idx_invoice_reminders_invoice`), sans que cela ait été mesuré ici. Sans
/// effet à l'échelle d'une installation à une société ; un filtre par
/// société demanderait un paramètre lié de plus dans les deux lecteurs.
///
/// ⚠️ **Site jumeau** de la notion « dernier rappel non annulé » :
/// `repositories::dunning_eligibility` (`MAX(sent_at) AS last_reminder_at …
/// cancelled_at IS NULL GROUP BY invoice_id`). Qui change la notion
/// d'annulation change les deux ; elles ne sont pas factorisées (C-29-2-12 :
/// les agrégats diffèrent, et celle de l'éligibilité prend un `company_id`
/// lié).
///
/// Macro et non `const` : `concat!` n'accepte que des littéraux, et la
/// requête scalaire d'[`invoice_payment_anchor_date`] s'y compose.
/// `last_sent_at` est un **instant** UTC : son jour se prend en Rust
/// ([`invoice_payment_anchor`]), jamais par `DATE()` (Story 36-10).
macro_rules! invoice_payment_anchor_join_sql {
    () => {
        "LEFT JOIN (SELECT invoice_id, MAX(sent_at) AS last_sent_at FROM invoice_reminders \
         WHERE cancelled_at IS NULL GROUP BY invoice_id) rmd ON rmd.invoice_id = i.id"
    };
}

/// La **date d'exigibilité** d'une facture, en SQL : `X = max(F, E)`, `F` sa
/// date, `E` son échéance, `E` absente valant `F` (Story 29-5, #668).
/// **Prérequis : alias `i` sur `invoices`.** Seconde écriture de
/// [`invoice_exigibility_date`], tenue d'accord avec elle par le test
/// `exigibility_date_sql_and_rust_agree` (`tests/reconciliation_repository.rs`).
///
/// ⛔ **`COALESCE` obligatoire** : en MariaDB, `GREATEST` rend `NULL` dès
/// qu'un argument l'est, et un `NULL` trié en `ASC` passe **en tête** — une
/// facture sans échéance passerait devant toutes les autres (ou, dans
/// l'ancre, sortirait des candidates, `NULL >= ?` étant faux). Le `GREATEST`
/// sur `i.date` couvre une échéance antérieure à la date (données d'avant
/// #245). Le `CAST(… AS DATE)` fait du type rendu une garantie : il est
/// décodé en `NaiveDate`.
///
/// Macro et non `const` seule : `concat!` n'accepte que des littéraux, et le
/// prédicat de l'ancre et la requête scalaire de l'acceptation la composent
/// (C-29-2-15 ; Story 36-10). Elle est donc définie **avant** eux : une
/// `macro_rules!` n'est visible qu'après sa définition dans le texte.
macro_rules! invoice_exigibility_date_sql {
    () => {
        "CAST(GREATEST(i.date, COALESCE(i.due_date, i.date)) AS DATE)"
    };
}

/// `invoice_exigibility_date_sql!` en `const`, pour les requêtes composées
/// par `format!` (l'`ORDER BY` de [`find_unpaid_invoices_for_window`]).
pub const INVOICE_EXIGIBILITY_DATE_SQL: &str = invoice_exigibility_date_sql!();

/// La **date d'ancrage** d'une facture, la règle : `A = max(X, R)`, `X` sa
/// date d'exigibilité ([`INVOICE_EXIGIBILITY_DATE_SQL`], `max(F, E)`, `F` sa
/// date, `E` son échéance), `R` le **jour de Zurich** de son dernier rappel
/// non annulé ([`jour_suisse`]), `R` absent ne comptant pas (Story 29-2,
/// #529 ; jour de Zurich depuis la Story 36-10, #1053 — jusque-là
/// `DATE(rmd.last_sent_at)`, le jour **UTC**, si bien qu'un même rappel avait
/// deux jours : celui de Zurich pour le rappel suivant, `dunning_eligibility`,
/// et celui d'UTC pour la réconciliation).
///
/// `sent_at` est un instant UTC (`DATETIME(6)`, l'envoi par e-mail comme le
/// rappel manuel, que l'écran construit en instant UTC). Le premier terme
/// porte `F` à lui seul : un rappel non annulé antérieur à la date ne fait
/// pas descendre l'ancre au-dessous de `F` (mutation M14 de la 29-2, tuée par
/// le cas l de `the_anchor_is_the_latest_of_date_due_date_and_last_reminder`).
///
/// **Deux écritures, une règle**, tenues d'accord par le test
/// `proposal_and_acceptance_agree_on_the_zurich_day_of_the_last_reminder`
/// (`tests/reconciliation_repository.rs`) : celle-ci, lue par l'acceptation
/// ([`invoice_payment_anchor_date`], puis [`InvoiceDateWindow::check`]), et le
/// prédicat de la proposition, [`INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL`]. Le
/// jour de Zurich ne se calcule pas en SQL : `CONVERT_TZ` dépendrait des
/// tables de fuseaux du serveur de chaque installation, et rendrait `NULL`
/// sans elles (C-36-10-3).
pub fn invoice_payment_anchor(
    exigibility_date: NaiveDate,
    last_sent_at: Option<NaiveDateTime>,
) -> NaiveDate {
    match last_sent_at {
        Some(r) => exigibility_date.max(jour_suisse(r.and_utc())),
        None => exigibility_date,
    }
}

/// Le prédicat `A >= e` de la proposition, sans calcul de jour en SQL
/// (Story 36-10, #1053) : `max(X, R) >= e ⟺ X >= e OR R >= e`, et
/// `jour_suisse(r) >= e ⟺ r >= debut_du_jour_suisse(e)`. **Deux `?`**, liés
/// dans cet ordre : les deux valeurs de [`liaisons_de_l_ancre`], seule écriture
/// des liaisons, partagée par les deux lecteurs du prédicat. Un `last_sent_at`
/// `NULL` (aucun rappel non annulé) rend le second terme faux : la facture
/// n'est candidate que par son exigibilité, ce qui est la règle.
/// **Prérequis : alias `i` sur `invoices` et la jointure
/// [`INVOICE_PAYMENT_ANCHOR_JOIN_SQL`].** Seconde écriture de
/// [`invoice_payment_anchor`] : un `OR` et non un pré-filtre élargi suivi d'un
/// tri en Rust, que le `LIMIT 50` couperait avant le tri.
pub const INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL: &str = concat!(
    "(",
    invoice_exigibility_date_sql!(),
    " >= ? OR rmd.last_sent_at >= ?)"
);

/// Les deux valeurs que lie [`INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL`], dans
/// l'ordre de ses `?` : `e` (`earliest_anchor_date`), puis le premier instant
/// du jour `e` à Zurich ([`debut_du_jour_suisse`]), en `NaiveDateTime` UTC,
/// ramené au plancher de la plage de la base ([`borne_basse_stockable`], comme
/// le filtre du journal d'audit). **Seule écriture des liaisons** : les deux
/// lecteurs du prédicat ([`find_unpaid_invoices_for_window`],
/// [`find_invoices_slightly_overpaid_for_window`]) l'appellent (Story 36-10,
/// revue P1, E1-1), si bien que les tests de l'un tiennent l'autre. Le plancher
/// n'agit que pour un paiement de janvier de l'an 1000 ; la borne `DATE` `e`
/// d'à côté peut alors sortir de la plage, comme avant la story.
pub(crate) fn liaisons_de_l_ancre(earliest_anchor_date: NaiveDate) -> (NaiveDate, NaiveDateTime) {
    (
        earliest_anchor_date,
        borne_basse_stockable(debut_du_jour_suisse(earliest_anchor_date).naive_utc()),
    )
}

/// `invoice_payment_anchor_join_sql!` en `const`, pour les requêtes
/// composées par `format!`.
pub const INVOICE_PAYMENT_ANCHOR_JOIN_SQL: &str = invoice_payment_anchor_join_sql!();

/// La requête scalaire d'[`invoice_payment_anchor_date`] : les deux termes de
/// l'ancre, l'exigibilité et l'instant du dernier rappel non annulé, sur les
/// mêmes macros que la proposition ; [`invoice_payment_anchor`] les combine.
const INVOICE_PAYMENT_ANCHOR_TERMS_SQL: &str = concat!(
    "SELECT ",
    invoice_exigibility_date_sql!(),
    ", rmd.last_sent_at FROM invoices i ",
    invoice_payment_anchor_join_sql!(),
    " WHERE i.company_id = ? AND i.id = ?"
);

/// Un paiement peut précéder la facture qu'il règle d'**un jour** au plus
/// (borne de [`InvoiceDateWindow::latest_invoice_date`]).
///
/// La date de paiement est une date bancaire, la date de facture une date
/// métier locale : l'écart de fuseau suffit à faire paraître un paiement
/// « la veille ». Un paiement antérieur de plus d'un jour — un acompte, par
/// exemple — ne règle pas cette facture : Kesh n'a pas de modèle d'acompte,
/// il se rapproche à la main. Un loyer fait exception
/// ([`RENT_ADVANCE_ALLOWED_SQL`]).
pub const PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS: i64 = 1;

/// Cette facture admet-elle un règlement daté jusqu'à **un mois** avant sa
/// date ? (Story 116-1, #223) — **la seule écriture de la condition**, lue par
/// la proposition, l'acceptation, le règlement groupé et sa recherche, le
/// règlement depuis la fiche et `settlementAllowedFrom`. Elle n'a pas
/// d'équivalent en Rust : [`rent_advance_allowed`] l'exécute.
/// **Prérequis : alias `i` sur `invoices`.**
///
/// Vraie pour une facture de **loyer** dont aucune ligne n'est soumise à la
/// TVA. La TVA se juge sur le **code** de la ligne — un code qui porte une
/// catégorie de taux est une vente imposable, quel que soit son montant — et,
/// pour une ligne sans code, sur son taux. Une avance sur une prestation
/// imposable appellerait l'impôt à l'encaissement : ce loyer garde le jour de
/// tolérance. C'est l'endroit à changer si cette règle change.
///
/// ⚠️ `<=>`, jamais `=` : `lease_kind` est vide sur une facture ordinaire, et
/// l'expression doit valoir faux, non `NULL`.
///
/// Forme **corrélée**, admise ici dans une liste : elle lit
/// `idx_invoice_lines_invoice` et ne s'évalue que pour les loyers.
///
/// La contrainte `chk_invoices_paid_at_after_date` est plus large sur ce seul
/// point : elle ne lit pas les lignes, donc pas la TVA.
pub const RENT_ADVANCE_ALLOWED_SQL: &str = "(i.lease_kind <=> 'rent' AND NOT EXISTS (\
     SELECT 1 FROM invoice_lines ral LEFT JOIN vat_codes rac ON rac.id = ral.vat_code_id \
     WHERE ral.invoice_id = i.id AND (ral.vat_rate > 0 OR rac.rate_category IS NOT NULL)))";

/// [`RENT_ADVANCE_ALLOWED_SQL`] pour une facture, dont l'état n'est pas lu.
/// Scopée société (KF-002) : `false` si la facture n'y existe pas. Lecture
/// ordinaire, sans verrou : les lignes et le lien au bail d'une facture validée
/// ne changent plus, ni la catégorie de taux d'un code employé par une ligne
/// (`409 VAT_CODE_IN_USE`, [`super::vat_codes::EMPLOIS`]).
pub async fn rent_advance_allowed<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<bool, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_scalar::<_, bool>(sqlx::AssertSqlSafe(format!(
        "SELECT EXISTS(SELECT 1 FROM invoices i \
         WHERE i.company_id = ? AND i.id = ? AND {RENT_ADVANCE_ALLOWED_SQL})"
    )))
    .bind(company_id)
    .bind(invoice_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

/// Le premier jour où une facture datée `invoice_date` peut être réglée quand
/// l'anticipation est permise : un mois **calendaire** plus tôt, ramené au
/// dernier jour du mois court (31 mars → 28 février).
///
/// ⚠️ Se calcule toujours depuis la date de la **facture**, comme en SQL
/// (`i.date - INTERVAL 1 MONTH`) : la date du paiement plus un mois donnerait un
/// autre jour aux fins de mois.
pub fn rent_advance_from(invoice_date: NaiveDate) -> NaiveDate {
    invoice_date
        .checked_sub_months(chrono::Months::new(1))
        .unwrap_or(NaiveDate::MIN)
}

/// Parmi les factures `invoice_ids`, celles qui peuvent être réglées d'avance
/// **aujourd'hui** — validées, non soldées, [`RENT_ADVANCE_ALLOWED_SQL`] —, avec
/// le premier jour admis ([`rent_advance_from`]). Une requête pour toute une
/// page. Scopée société (KF-002).
pub async fn rent_advance_dates<'e, E>(
    executor: E,
    company_id: i64,
    invoice_ids: &[i64],
) -> Result<HashMap<i64, NaiveDate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if invoice_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
        "SELECT i.id, i.date FROM invoices i \
         WHERE i.status = 'validated' AND i.paid_at IS NULL \
           AND {RENT_ADVANCE_ALLOWED_SQL} AND i.company_id = "
    ));
    qb.push_bind(company_id);
    qb.push(" AND i.id IN (");
    let mut ids = qb.separated(", ");
    for id in invoice_ids {
        ids.push_bind(*id);
    }
    qb.push(")");
    let rows: Vec<(i64, NaiveDate)> = qb
        .build_query_as()
        .fetch_all(executor)
        .await
        .map_err(map_db_error)?;
    Ok(rows
        .into_iter()
        .map(|(id, date)| (id, rent_advance_from(date)))
        .collect())
}

/// La date de paiement d'une transaction bancaire : sa **date de valeur**,
/// à défaut sa date de comptabilisation.
///
/// C'est la date que lisent la fenêtre ([`InvoiceDateWindow::for_transaction`])
/// et le règlement écrit à l'acceptation (`paid_at`, `settled_on`, date de
/// l'écriture d'encaissement).
pub fn payment_date(tx: &BankTransaction) -> NaiveDate {
    tx.value_date.unwrap_or(tx.booking_date)
}

/// La **date d'exigibilité** d'une facture : `X = max(F, E)`, `F` sa date,
/// `E` son échéance, `E` absente valant `F` (Story 29-5, #668).
///
/// **Le critère légal.** Faute de déclaration du débiteur (art. 86 CO), le
/// paiement s'impute — en substance, art. 87 CO (RS 220), texte cité d'après
/// un résumé, Fedlex n'ayant pas été relu à la source — sur la dette
/// **exigible** ; entre plusieurs, sur celle qui a fait l'objet des
/// premières poursuites, à défaut sur la dette **échue la première**
/// (al. 1) ; entre dettes échues en même temps, proportionnellement
/// (al. 2) ; si aucune n'est échue, sur la moins garantie (al. 3).
///
/// **La facture sans échéance** est exigible dès sa date — en substance,
/// art. 75 CO pour une obligation sans terme —, et Kesh la tient aussi pour
/// **échue** à cette date : c'est une **convention** (C-29-5-12), non une
/// lecture du texte. Conséquence : une facture sans échéance datée au plus
/// tard du jour du paiement compte toujours pour échue, et l'al. 3 ne la vise
/// jamais. Le `max` couvre une échéance antérieure à la date (données
/// d'avant #245) : `X = F`.
///
/// ⛔ Jamais une comparaison d'`Option<NaiveDate>` : `None < Some(_)` en Rust
/// placerait une facture **sans** échéance avant toutes les autres.
///
/// **Deux écritures** : celle-ci, et [`INVOICE_EXIGIBILITY_DATE_SQL`] pour la
/// requête ; le test `exigibility_date_sql_and_rust_agree`
/// (`tests/reconciliation_repository.rs`) les tient d'accord.
///
/// **Générique depuis la Story 30-1b** (#686, AC-b1) : la même règle vaut
/// pour une facture fournisseur ([`PayableDocument`]), sans changer son
/// résultat pour une facture client.
pub fn invoice_exigibility_date<D: PayableDocument + ?Sized>(document: &D) -> NaiveDate {
    let date = document.document_date();
    date.max(document.due_date().unwrap_or(date))
}

/// Un document qu'un paiement peut régler : une facture client ([`Invoice`])
/// ou une facture fournisseur ([`SupplierInvoice`]) — Story 30-1b (#686,
/// AC-b1).
///
/// Il ne porte que ce que lisent l'[exigibilité](invoice_exigibility_date) et
/// l'[ordre d'imputation](imputation_order) : l'identifiant, la date et
/// l'échéance. Une seule règle pour les deux sortes de factures (DRY) : le
/// paiement d'un fournisseur s'impute comme celui d'un client (art. 87 CO).
pub trait PayableDocument {
    /// L'identifiant du document dans sa table (`invoices.id` ou
    /// `supplier_invoices.id`) — le dernier départage de l'ordre d'imputation.
    fn document_id(&self) -> i64;
    /// La date du document (`invoices.date`, `supplier_invoices.invoice_date`).
    fn document_date(&self) -> NaiveDate;
    /// L'échéance, s'il y en a une.
    fn due_date(&self) -> Option<NaiveDate>;
}

impl PayableDocument for Invoice {
    fn document_id(&self) -> i64 {
        self.id
    }
    fn document_date(&self) -> NaiveDate {
        self.date
    }
    fn due_date(&self) -> Option<NaiveDate> {
        self.due_date
    }
}

impl PayableDocument for SupplierInvoice {
    fn document_id(&self) -> i64 {
        self.id
    }
    fn document_date(&self) -> NaiveDate {
        self.invoice_date
    }
    fn due_date(&self) -> Option<NaiveDate> {
        self.due_date
    }
}

/// L'**ordre d'imputation** de deux factures candidates d'un même paiement :
/// [date d'exigibilité](invoice_exigibility_date) `X` croissante, puis date
/// `F` croissante, puis identifiant croissant (Story 29-5, #668 ; art. 87 CO).
///
/// **Pourquoi cela suffit à « d'abord les échues »** : pour un paiement de
/// date `D`, une facture est échue si `X ≤ D`, non échue si `X > D` ; toute
/// facture échue a donc une `X` plus petite que toute facture non échue.
/// Trier par `X` place les échues en tête **sans lire `D`**, puis, parmi
/// elles, celle échue la première (al. 1). ⚠️ Cette équivalence ne vaut que
/// tant que l'ordre des **non échues** est lui aussi `X` croissante : qui les
/// ordonnera un jour autrement (garanties, al. 3) devra réintroduire la date
/// du paiement dans la clé.
///
/// **Choix par défaut, écrits** : parmi les non échues, la plus proche de
/// son échéance d'abord — l'al. 3 renvoie aux garanties, que Kesh ignore
/// (C-29-5-5) ; à échéance égale, la plus ancienne, puis l'identifiant — Kesh
/// propose **une** facture et n'impute pas proportionnellement (al. 2) ;
/// l'identifiant rend l'ordre total et déterministe.
///
/// **Ce que l'ordre ne fait pas** :
/// - **il ne touche pas au score**, qui reste la première clé de
///   `propose_matches` (`kesh-reconciliation`). Une facture désignée par la
///   référence **et** au montant exact passe devant toute facture que la
///   référence ne désigne pas aussi (art. 86 : la déclaration du débiteur
///   prime). Le montant pesant plus que la référence (0,50 contre 0,40), une
///   facture au montant exact **du même client** passe devant une facture
///   désignée dont le montant diffère de quelques centimes ; celle d'un
///   **autre** client **peut** y passer — leurs scores peuvent être égaux
///   (0,40 + 0,10 contre 0,50), et c'est alors cet ordre qui tranche ;
/// - il ne vaut, en droit, qu'entre dettes d'un **même débiteur** : entre
///   factures de clients différents que rien ne distingue, c'est un ordre par
///   défaut (C-29-5-7) — la proposition reste une proposition ;
/// - il n'impute pas proportionnellement (al. 2), ne lit pas les
///   **poursuites** (Kesh n'en enregistre aucune) ni les **rappels**, qui
///   n'en sont pas (C-29-5-3).
///
/// **Générique depuis la Story 30-1b** ([`PayableDocument`]) : deux factures
/// fournisseur de même note se départagent par la même règle.
pub fn imputation_order<D: PayableDocument + ?Sized>(a: &D, b: &D) -> std::cmp::Ordering {
    invoice_exigibility_date(a)
        .cmp(&invoice_exigibility_date(b))
        .then_with(|| a.document_date().cmp(&b.document_date()))
        .then_with(|| a.document_id().cmp(&b.document_id()))
}

/// La fenêtre de dates dans laquelle une transaction peut régler une facture
/// (Story 28-7, #548 ; Story 29-2, #529) : `F ≤ D + 1 jour` — ou, pour un
/// loyer sans TVA, `F − 1 mois ≤ D` ([`InvoiceDateAllowance`], Story 116-1) —
/// **et** `A ≥ D − 30 jours`, `D` étant la [date de paiement](payment_date), `F` la
/// date de la facture et `A` sa **date d'ancrage**
/// ([`invoice_payment_anchor`] : la plus tardive de `F`, de l'échéance et
/// du jour de Zurich du dernier rappel non annulé), bornes incluses. Une facture sans échéance
/// ni rappel (`A = F`) garde la fenêtre `D − 30 ≤ F ≤ D + 1` de la 28-7. Un
/// **loyer** n'a pas de borne basse ([`InvoiceDateAllowance::no_age_limit`], Story
/// 116-2b).
///
/// ⛔ **La borne haute reste sur `F`**, jamais sur `A` : la porter sur l'ancre
/// ferait disparaître toute facture non échue (paiement avant l'échéance).
///
/// **Une seule définition, deux lecteurs.** La proposition
/// ([`find_unpaid_invoices_for_window`], appelée par `get_proposals`) et
/// l'acceptation (`accept_one_invoice`, `kesh-api`) la lisent toutes deux :
/// une facture proposée est une facture que l'acceptation admet, et
/// réciproquement. Avant la Story 28-7, la proposition cherchait
/// `± 30 jours` autour de la date de comptabilisation, et proposait des
/// factures que l'acceptation refusait ensuite.
///
/// **Pourquoi l'acceptation fait foi** (C-28-7-1) : admettre un paiement
/// antérieur à sa facture change ce que Kesh écrit au journal — un règlement
/// daté avant la créance, et un compte débiteurs créditeur dans l'intervalle.
/// Pour un loyer, payé d'avance par usage, c'est voulu (Story 116-1) ; pour
/// toute autre facture, non. La proposition, l'acceptation, le règlement groupé
/// et sa recherche, le règlement saisi depuis la fiche (`settle_invoice`, qui
/// lit [`payment_is_too_early`](Self::payment_is_too_early)) appliquent la même
/// borne.
///
/// **Sites qui bornent la date de facture par rapport à une date de
/// paiement sans lire cette fenêtre** ; non résolus, assumés (C-28-7-7) :
/// - `write_off_invoice` (`repositories::invoice_settlements_write`, le solde
///   par escompte, perte, frais ou arrondi) : un jour de tolérance sur une date
///   **saisie**, loyer compris — une perte ne s'anticipe pas ;
/// - la contrainte `chk_invoices_paid_at_after_date` (migration
///   `20270112000001_rent_early_settlement.sql`, copiée dans le squash de
///   `test-schema`) : un jour, ou un mois pour un loyer. Elle ne lit pas la
///   TVA, et ne se desserre que par une migration.
///
/// Aucune borne n'est ramenée à la plage d'une colonne `DATE` : `check`
/// compare exactement ce que comparait l'acceptation. Une transaction datée
/// aux extrémités de cette plage est un angle mort écrit (C-28-7-12).
///
/// **La fenêtre fournisseur** (Story 30-1b, #686, AC-b2, C-30-1-13) : la même
/// structure et le même [`check`](Self::check), d'autres bornes —
/// `F ≤ D + 7 jours` ([`SUPPLIER_PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS`] : un
/// achat payé en ligne dont la facture est émise à l'expédition) et
/// `X ≥ D − 365 jours` ([`SUPPLIER_INVOICE_WINDOW_DAYS_AFTER_EXIGIBILITY`]),
/// `X` étant la date d'**exigibilité** `max(F, échéance)`
/// ([`SUPPLIER_INVOICE_EXIGIBILITY_DATE_SQL`], [`invoice_exigibility_date`]) —
/// une facture fournisseur n'a pas de rappel. Construite par
/// [`for_supplier_payment_date`](Self::for_supplier_payment_date). ⛔ Elle ne
/// lit jamais `created_at` ni la date du jour : la facture peut être **saisie**
/// des mois après le paiement, c'est l'usage nominal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvoiceDateWindow {
    /// La date du paiement, `D`, d'où sortent les deux bornes ; l'anticipation
    /// d'un loyer se juge sur elle (Story 116-1).
    pub payment_date: NaiveDate,
    /// Date d'ancrage la plus ancienne admise : `D − 30 jours` (Story 29-2 ;
    /// `earliest_invoice_date` jusque-là, quand la borne portait sur `F`) ;
    /// pour une facture fournisseur, l'exigibilité la plus ancienne admise,
    /// `D − 365 jours`. Un loyer peut être plus ancien
    /// ([`InvoiceDateAllowance::no_age_limit`], Story 116-2b).
    pub earliest_anchor_date: NaiveDate,
    /// Date de facture la plus récente admise **sans anticipation** :
    /// `D + 1 jour` (fournisseur : `D + 7 jours`). Un loyer sans TVA peut être
    /// daté plus tard : [`Self::payment_is_too_early`] en juge.
    pub latest_invoice_date: NaiveDate,
    /// La tolérance de la borne haute, en jours (1 client, 7 fournisseur) —
    /// le `details.tolerance_days` du refus `payment_date_before_invoice_date`
    /// (Story 30-1b).
    pub tolerance_days: i64,
    /// La largeur de la borne basse, en jours (30 client, hors loyer ; 365 fournisseur) —
    /// le `details.window_days` du refus `payment_date_outside_window`.
    pub window_days: i64,
}

/// Un paiement fournisseur peut précéder sa facture de **sept jours** au plus
/// (Story 30-1b, AC-b2) : un achat payé en ligne, facturé à l'expédition.
pub const SUPPLIER_PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS: i64 = 7;

/// Un paiement fournisseur règle une facture au plus **un an après son
/// exigibilité** (Story 30-1b, AC-b2), y compris à cheval sur deux exercices.
pub const SUPPLIER_INVOICE_WINDOW_DAYS_AFTER_EXIGIBILITY: i64 = 365;

/// Ce qu'une facture donnée admet **au-delà** de la fenêtre commune (Story
/// 116-1). [`Default`] : rien — une facture fournisseur, une facture ordinaire.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InvoiceDateAllowance {
    /// Un paiement daté jusqu'à un mois avant la facture
    /// ([`rent_advance_allowed`]).
    pub rent_advance: bool,
    /// Un paiement tardif, sans limite d'ancienneté : une facture de **loyer**
    /// (Story 116-2b, #223). Le locataire en retard de plusieurs mois règle ainsi le
    /// plus ancien, et non le plus récent. Même règle, en SQL, à
    /// `unpaid_invoices_in_window_sql`.
    pub no_age_limit: bool,
}

/// Pourquoi une facture sort de l'[`InvoiceDateWindow`] d'une transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceDateRefusal {
    /// La facture est datée de plus d'un jour **après** le paiement — de plus
    /// d'un mois pour un loyer sans TVA : le paiement la précède de trop
    /// (raison d'API `payment_date_before_invoice_date`).
    PaymentBeforeInvoice,
    /// Le paiement arrive plus de 30 jours après la date d'ancrage de la
    /// facture — la plus tardive de sa date, de son échéance et de son
    /// dernier rappel non annulé (raison d'API `payment_date_outside_window`).
    /// Jamais pour un loyer (Story 116-2b).
    PaymentTooLate,
}

impl InvoiceDateWindow {
    /// La fenêtre d'une date de paiement `d` : ancre `≥ d − 30`, date de
    /// facture `≤ d + 1`.
    pub fn for_payment_date(d: NaiveDate) -> Self {
        Self::with_days(
            d,
            PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS,
            INVOICE_WINDOW_DAYS_AFTER_INVOICE,
        )
    }

    /// La fenêtre d'une transaction, sur sa [date de paiement](payment_date).
    pub fn for_transaction(tx: &BankTransaction) -> Self {
        Self::for_payment_date(payment_date(tx))
    }

    /// La fenêtre **fournisseur** d'une date de paiement `d` (Story 30-1b,
    /// AC-b2) : exigibilité `≥ d − 365`, date de facture `≤ d + 7`.
    pub fn for_supplier_payment_date(d: NaiveDate) -> Self {
        Self::with_days(
            d,
            SUPPLIER_PAYMENT_BEFORE_INVOICE_TOLERANCE_DAYS,
            SUPPLIER_INVOICE_WINDOW_DAYS_AFTER_EXIGIBILITY,
        )
    }

    /// La fenêtre fournisseur d'une transaction, sur sa
    /// [date de paiement](payment_date).
    pub fn for_supplier_transaction(tx: &BankTransaction) -> Self {
        Self::for_supplier_payment_date(payment_date(tx))
    }

    /// Une seule construction des bornes, pour les deux sortes de factures.
    fn with_days(d: NaiveDate, tolerance_days: i64, window_days: i64) -> Self {
        Self {
            payment_date: d,
            earliest_anchor_date: d - chrono::Duration::days(window_days),
            latest_invoice_date: d + chrono::Duration::days(tolerance_days),
            tolerance_days,
            window_days,
        }
    }

    /// Le paiement précède-t-il de trop une facture datée `invoice_date` ? La
    /// borne haute seule : `F > D + tolérance`, et, si l'anticipation est
    /// permise, `F − 1 mois > D`.
    pub fn payment_is_too_early(
        &self,
        invoice_date: NaiveDate,
        allowance: InvoiceDateAllowance,
    ) -> bool {
        invoice_date > self.latest_invoice_date
            && !(allowance.rent_advance && rent_advance_from(invoice_date) <= self.payment_date)
    }

    /// Le paiement arrive-t-il après la fenêtre d'une facture ancrée à `anchor_date` ?
    /// La borne basse seule : `A < D − 30`, sans égard à ce que la facture admet.
    pub fn payment_is_too_late(&self, anchor_date: NaiveDate) -> bool {
        anchor_date < self.earliest_anchor_date
    }

    /// Une facture datée `invoice_date`, de date d'ancrage `anchor_date`
    /// (lue par [`invoice_payment_anchor_date`]), est-elle dans la fenêtre,
    /// compte tenu de ce qu'elle admet (`allowance`) ?
    ///
    /// # Errors
    ///
    /// Dans cet ordre :
    /// - [`InvoiceDateRefusal::PaymentBeforeInvoice`] si le paiement
    ///   [précède de trop](Self::payment_is_too_early) la facture ;
    /// - [`InvoiceDateRefusal::PaymentTooLate`] si
    ///   `anchor_date < earliest_anchor_date`, sauf ancienneté levée.
    pub fn check(
        &self,
        invoice_date: NaiveDate,
        anchor_date: NaiveDate,
        allowance: InvoiceDateAllowance,
    ) -> Result<(), InvoiceDateRefusal> {
        if self.payment_is_too_early(invoice_date, allowance) {
            return Err(InvoiceDateRefusal::PaymentBeforeInvoice);
        }
        if self.payment_is_too_late(anchor_date) && !allowance.no_age_limit {
            return Err(InvoiceDateRefusal::PaymentTooLate);
        }
        Ok(())
    }
}

/// La **date d'ancrage** d'une facture ([`invoice_payment_anchor`]) — la
/// lecture de l'acceptation (`accept_one_invoice`, `kesh-api`), qui la compare
/// ensuite par [`InvoiceDateWindow::check`] (Story 29-2, #529).
///
/// Lit l'exigibilité et l'instant du dernier rappel non annulé, sur la même
/// jointure que la proposition ([`find_unpaid_invoices_for_window`]), puis
/// les combine en Rust par [`invoice_payment_anchor`] — le jour de Zurich du
/// rappel (Story 36-10, #1053). La proposition en a la seconde écriture,
/// [`INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL`], tenue d'accord par un test.
/// Scopée société (KF-002) : `Ok(None)` si la facture n'existe pas dans
/// `company_id`.
///
/// `SELECT` ordinaire, **sans** `FOR UPDATE` : ne prend aucun verrou.
pub async fn invoice_payment_anchor_date<'e, E>(
    executor: E,
    company_id: i64,
    invoice_id: i64,
) -> Result<Option<NaiveDate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let termes =
        sqlx::query_as::<_, (NaiveDate, Option<NaiveDateTime>)>(INVOICE_PAYMENT_ANCHOR_TERMS_SQL)
            .bind(company_id)
            .bind(invoice_id)
            .fetch_optional(executor)
            .await
            .map_err(map_db_error)?;
    Ok(termes
        .map(|(exigibilite, dernier_rappel)| invoice_payment_anchor(exigibilite, dernier_rappel)))
}

/// Charge les factures candidates pour la réconciliation d'une
/// transaction bancaire (Story 8-4 §candidate-window).
///
/// Filtres :
/// 1. `company_id` (KF-002 Pattern 1, multi-tenant scoping).
/// 2. `status = 'validated' AND paid_at IS NULL AND journal_entry_id IS NOT NULL`
///    (factures éligibles à la réconciliation v0.1).
/// 3. `date <= window.latest_invoice_date` (ou, pour un loyer sans TVA,
///    `date - 1 mois <= window.payment_date`, [`RENT_ADVANCE_ALLOWED_SQL`],
///    Story 116-1) `AND <ancre> >= window.earliest_anchor_date` — la fenêtre de l'acceptation ([`InvoiceDateWindow`], Story 28-7), dont
///    la borne basse porte sur la date d'ancrage
///    ([`INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL`], sur la jointure
///    [`INVOICE_PAYMENT_ANCHOR_JOIN_SQL`] ; Story 29-2, #529 ; jour de Zurich
///    du dernier rappel, Story 36-10, #1053). Un **loyer** n'a pas de borne basse
///    (Story 116-2b, #223).
///    Résultat trié dans l'**ordre d'imputation** ([`imputation_order`] :
///    [`INVOICE_EXIGIBILITY_DATE_SQL`], puis `date`, puis `id`, croissants ;
///    Story 29-5, #668 — `date ASC, id ASC` jusque-là, C-28-7-10) **avant**
///    le `LIMIT 50`, pour que la troncature n'écarte jamais, parmi des
///    candidates de même score, celle que `propose_matches` placerait en
///    tête : les deux ordres coïncident, si bien que les candidates gardées
///    forment un préfixe de l'ordre d'imputation dans chaque classe de score.
///    ⚠️ La troncature reste aveugle au **score** : une facture désignée par
///    sa référence peut encore être écartée au-delà de 50 candidates
///    (C-28-7-10). Ce qui a changé, c'est la victime : au-delà de 50, sont
///    écartées les factures dont l'**exigibilité est la plus lointaine** —
///    par exemple une facture désignée, à 60 jours net, derrière cinquante
///    factures de même reste dû plus tôt exigibles —, et non plus les plus
///    récentes par date. Même fragilité, autre population. Aucun index ne
///    sert cet ordre (tri de quelques factures ouvertes de même montant).
/// 4. **Reste dû** `BETWEEN least_due_without_overpayment(tx_amount) AND
///    tx_amount + underpayment_tolerance` (#420, Story 25-4-c ; borne basse,
///    Story 29-6, #665) — après le HT (#246 : une facture avec TVA ne
///    matchait jamais) puis le TTC (une facture réglée en partie ne matchait
///    jamais son solde). Le reste dû est pris **brut**.
///    - **Borne basse** : le plus petit reste que l'acceptation
///      (`invoice_settlements::classify_payment`) n'estime pas trop-perçu,
///      [`least_due_without_overpayment`] — `tx − 0.005`,
///      l'écart d'arrondi au centime d'un reste à quatre décimales. Un
///      paiement qui dépasse le reste de plus d'un demi-centime est un
///      trop-perçu, refusé à l'acceptation : la proposition ne l'offre plus.
///    - **Borne haute** : `tx + underpayment_tolerance`, un paiement
///      **partiel** de quelques centimes, accepté en `Ordinary` (la facture
///      reste ouverte pour la différence).
///
///    Le filtre est **dans la requête**, avant `ORDER BY … LIMIT 50` : posé
///    après coup, des trop-perçus occuperaient des places du `LIMIT 50` et
///    feraient disparaître une facture valable au-delà (C-29-6-3).
///    ⛔ Pas de `ROUND` ici : la borne basse est calculée en Rust et **liée** ;
///    l'arrondi a UNE définition, `invoice_settlements::amount_due_to_centime`,
///    appliquée par l'appelant au score et à l'affichage (Story 25-4-c3-b).
///
/// ⛔ **Forme jointe** ([`amount_due_derived_joins`] +
/// [`INVOICE_AMOUNT_DUE_DERIVED_SQL`]) : c'est une liste, la forme corrélée y
/// serait réévaluée par ligne — un N+1 déguisé.
///
/// **Pas de filtre currency v0.1** — colonne inexistante (cf. L38 + S4-1 Pass 4).
///
/// **Multi-tenant safety (KF-002 Pattern 1)** : filtrage systématique
/// par `company_id`.
///
/// **Index** : `idx_invoices_company_validated_unpaid_date` créé en
/// migration `20260507100001_reconciliation_8_4.sql` (couvre le `WHERE` ;
/// le filtre du reste dû est appliqué en `HAVING` après retrait des non-éligibles).
pub async fn find_unpaid_invoices_for_window<'e, E>(
    executor: E,
    company_id: i64,
    window: InvoiceDateWindow,
    tx_amount: Decimal,
    underpayment_tolerance: Decimal,
) -> Result<Vec<UnpaidInvoiceCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (e, debut_de_e) = liaisons_de_l_ancre(window.earliest_anchor_date);
    // Story 67-1a (D6, H2) : en plus du reste dû, le montant **exact** `reste dû +
    // frais` — à l'arrondi au centime près, la tolérance sous le reste dû ne
    // s'appliquant pas à `R + F`. Un montant entre les deux n'est jamais proposé.
    sqlx::query_as::<_, UnpaidInvoiceCandidate>(sqlx::AssertSqlSafe(unpaid_invoices_in_window_sql(
        "",
        "(amount_due BETWEEN ? AND ? + ?) \
         OR (dunning_fees > 0 AND amount_due + dunning_fees >= ? AND amount_due + dunning_fees < ?)",
        UNPAID_INVOICES_LIMIT,
    )))
    .bind(company_id)
    .bind(window.latest_invoice_date)
    .bind(window.payment_date)
    .bind(e)
    .bind(debut_de_e)
    .bind(least_due_without_overpayment(tx_amount))
    .bind(tx_amount)
    .bind(underpayment_tolerance)
    .bind(least_due_without_overpayment(tx_amount))
    .bind(tx_amount + HALF_CENTIME)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Story 29-6 (#665, revue de code P1, E1) — les factures que la proposition
/// **n'offre plus** parce que le paiement les dépasse de quelques centimes :
/// mêmes filtres 1 à 3 et même ordre que [`find_unpaid_invoices_for_window`],
/// reste dû `>= tx_amount − overpayment_tolerance` et
/// `< least_due_without_overpayment(tx_amount)` — exactement celles que la
/// borne basse d'avant la story (`tx_amount − 0.05`) chargeait et que la
/// story écarte.
///
/// **Elles ne sont jamais proposées.** Leur seul lecteur, `get_proposals`, les
/// note comme il notait les candidates avant la story et, si l'une porte un
/// indice (référence liée à la facture — sa référence QR ou son numéro,
/// Story 72-0 —, contrepartie liée au nom de son
/// client), **n'applique pas la règle d'affectation** à la transaction. Avant
/// la story, cette facture était candidate et passait devant la règle ; sans
/// ce garde, la règle deviendrait la proposition, et *Accepter* porterait en
/// produit le paiement d'un client identifié, la facture restant due — le
/// faux rattachement muet (`CLAUDE.md`, *Un appariement automatique propose,
/// il ne crée jamais*). La ligne reste « Aucune correspondance ».
///
/// Les deux intervalles du reste dû sont **disjoints** et se touchent à
/// `least_due_without_overpayment(tx_amount)` : une facture est candidate,
/// ou lue ici, ou dans aucune des deux listes. 50 au plus, dans l'ordre
/// d'imputation ; chaque liste a son propre `LIMIT`, celle-ci n'occupe
/// aucune place de l'autre.
pub async fn find_invoices_slightly_overpaid_for_window<'e, E>(
    executor: E,
    company_id: i64,
    window: InvoiceDateWindow,
    tx_amount: Decimal,
    overpayment_tolerance: Decimal,
) -> Result<Vec<UnpaidInvoiceCandidate>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (e, debut_de_e) = liaisons_de_l_ancre(window.earliest_anchor_date);
    // Story 67-1a (H1) : la garde s'étend aux factures où `reste dû < paiement ≤
    // reste dû + frais` sans être exactement `reste dû + frais` — le filtre est
    // **dans la requête**, avant le `LIMIT 50` : des factures sans rappel n'occupent
    // aucune place de la bande élargie. Les deux intervalles (candidates / lues ici)
    // restent disjoints : la bande « exacte » de `R + F` est exclue de la première
    // alternative, et la seconde exige `R + F` au moins un demi-centime au-dessus.
    sqlx::query_as::<_, UnpaidInvoiceCandidate>(sqlx::AssertSqlSafe(unpaid_invoices_in_window_sql(
        "",
        "(amount_due >= ? - ? AND amount_due < ? \
           AND NOT (dunning_fees > 0 AND amount_due + dunning_fees >= ? \
                    AND amount_due + dunning_fees < ?)) \
         OR (dunning_fees > 0 AND amount_due < ? AND amount_due + dunning_fees >= ?)",
        UNPAID_INVOICES_LIMIT,
    )))
    .bind(company_id)
    .bind(window.latest_invoice_date)
    .bind(window.payment_date)
    .bind(e)
    .bind(debut_de_e)
    .bind(tx_amount)
    .bind(overpayment_tolerance)
    .bind(least_due_without_overpayment(tx_amount))
    .bind(least_due_without_overpayment(tx_amount))
    .bind(tx_amount + HALF_CENTIME)
    .bind(least_due_without_overpayment(tx_amount))
    .bind(tx_amount + HALF_CENTIME)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Le plafond de [`find_unpaid_invoices_for_window`] et de
/// [`find_invoices_slightly_overpaid_for_window`].
const UNPAID_INVOICES_LIMIT: i64 = 50;

/// Le plafond de [`find_underpaid_rents_for_window`] (Story 116-2a, AC-3). Un
/// loyer payé en moins n'a pas de montant qui le désigne : tous les loyers ouverts
/// supérieurs au paiement sont lus, d'où un plafond plus haut que
/// [`UNPAID_INVOICES_LIMIT`], et jamais muet ([`UnderpaidRents::truncated`]).
pub const UNDERPAID_RENTS_LIMIT: i64 = 200;

/// Le résultat de [`find_underpaid_rents_for_window`].
#[derive(Debug, Clone)]
pub struct UnderpaidRents {
    /// Au plus [`UNDERPAID_RENTS_LIMIT`] loyers, dans l'ordre d'imputation.
    pub rents: Vec<UnpaidInvoiceCandidate>,
    /// Vrai si d'autres loyers répondaient aux critères au-delà du plafond.
    pub truncated: bool,
}

/// Story 116-2a (#223, AC-1) — les **loyers** (`lease_kind = 'rent'`) dont le
/// reste dû dépasse le paiement de plus de `underpayment_tolerance` : mêmes
/// filtres 1 à 3, même fenêtre de dates et même ordre que
/// [`find_unpaid_invoices_for_window`], dont la borne haute (`tx_amount +
/// underpayment_tolerance`, comprise) commence celle-ci : une facture n'est
/// jamais dans les deux listes.
///
/// ⚠️ Le montant n'y dit rien : l'appelant ne propose que les loyers que
/// l'**identité** désigne (référence complète, nom ferme ou douteux). Une facture
/// ordinaire ou un décompte de charges n'en font jamais partie (D2).
pub async fn find_underpaid_rents_for_window<'e, E>(
    executor: E,
    company_id: i64,
    window: InvoiceDateWindow,
    tx_amount: Decimal,
    underpayment_tolerance: Decimal,
) -> Result<UnderpaidRents, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let (e, debut_de_e) = liaisons_de_l_ancre(window.earliest_anchor_date);
    // Un de plus que le plafond : dit, sans compter, s'il a coupé.
    let mut rents = sqlx::query_as::<_, UnpaidInvoiceCandidate>(sqlx::AssertSqlSafe(
        unpaid_invoices_in_window_sql(
            "AND i.lease_kind = 'rent'",
            "amount_due > ? + ?",
            UNDERPAID_RENTS_LIMIT + 1,
        ),
    ))
    .bind(company_id)
    .bind(window.latest_invoice_date)
    .bind(window.payment_date)
    .bind(e)
    .bind(debut_de_e)
    .bind(tx_amount)
    .bind(underpayment_tolerance)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)?;
    let limit = usize::try_from(UNDERPAID_RENTS_LIMIT).unwrap_or(usize::MAX);
    let truncated = rents.len() > limit;
    rents.truncate(limit);
    Ok(UnderpaidRents { rents, truncated })
}

/// La société a-t-elle un loyer validé et ouvert ? (Story 116-2a, AC-1.) Une
/// lecture par page de propositions, qui épargne à une société sans loyer celle
/// de [`find_underpaid_rents_for_window`] à chaque crédit. Le reste dû n'est pas
/// lu : `true` ne promet pas qu'un loyer soit candidat.
pub async fn has_open_rent<'e, E>(executor: E, company_id: i64) -> Result<bool, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM invoices \
         WHERE company_id = ? AND lease_kind = 'rent' AND status = 'validated' \
           AND paid_at IS NULL AND journal_entry_id IS NOT NULL)",
    )
    .bind(company_id)
    .fetch_one(executor)
    .await
    .map_err(map_db_error)
}

/// Story 116-2a (#223, AC-10) — par bail, le nombre de **loyers** dont une
/// différence a été abandonnée dans les douze mois qui précèdent `today` (le jour
/// anniversaire exclu). Un bail sans abandon est absent de la table. Rappel
/// d'écran : il ne bloque rien.
///
/// Un loyer compte une fois, dès qu'un de ses règlements est :
/// - un solde depuis la fiche (`write_off`), quelle que soit sa nature ; ou
/// - le **seul** règlement d'une écriture groupée (`journal_entry_line_id` non
///   nul) dont le montant soldé, frais de rappel compris, dépasse d'un
///   demi-centime au moins le montant reçu, celui de la première ligne de
///   l'écriture (la banque, cf. `grouped_settlements::difference_account_of`).
///
/// L'écart d'un règlement de **plusieurs** factures ne compte pas : aucune ne le
/// porte. Annuler un règlement supprime sa ligne : il ne compte plus.
///
/// Scopée société (KF-002). Les baux sont lus par tranches de
/// [`MAX_IN_CLAUSE_IDS`].
pub async fn count_abandoned_rents_by_lease(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    lease_ids: &[i64],
    today: NaiveDate,
) -> Result<HashMap<i64, i64>, DbError> {
    let unique: std::collections::BTreeSet<i64> = lease_ids.iter().copied().collect();
    let unique: Vec<i64> = unique.into_iter().collect();
    let mut out = HashMap::new();
    for chunk in unique.chunks(MAX_IN_CLAUSE_IDS) {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "SELECT i.lease_id, COUNT(DISTINCT i.id) \
             FROM invoices i \
             JOIN invoice_settlements s ON s.invoice_id = i.id AND s.company_id = i.company_id \
             WHERE i.lease_kind = 'rent' AND i.company_id = ",
        );
        qb.push_bind(company_id);
        qb.push(" AND s.settled_on > ");
        qb.push_bind(today);
        qb.push(" - INTERVAL 12 MONTH AND i.lease_id IN (");
        let mut ids = qb.separated(", ");
        for id in chunk {
            ids.push_bind(*id);
        }
        qb.push(
            ") AND (s.settlement_type = 'write_off' \
                OR (s.journal_entry_line_id IS NOT NULL \
                    AND NOT EXISTS (SELECT 1 FROM invoice_settlements o \
                                    WHERE o.journal_entry_id = s.journal_entry_id AND o.id <> s.id) \
                    AND s.amount + s.fee_amount - \
                        (SELECT l.debit FROM journal_entry_lines l \
                         WHERE l.entry_id = s.journal_entry_id ORDER BY l.line_order LIMIT 1) \
                        >= ",
        );
        qb.push_bind(HALF_CENTIME);
        qb.push(")) GROUP BY i.lease_id");
        let rows: Vec<(i64, i64)> = qb
            .build_query_as()
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        out.extend(rows);
    }
    Ok(out)
}

/// Un loyer ouvert d'un locataire ([`find_open_rents_by_contact`]).
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct OpenRent {
    pub contact_id: i64,
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub lease_id: i64,
    /// L'objet loué et son immeuble.
    pub unit_label: String,
    pub building_name: String,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    /// Le reste dû **brut**, frais de rappel non compris.
    pub amount_due: Decimal,
    pub due_date: Option<NaiveDate>,
}

/// Story 116-2b (#223, AC-5) — par client, **tous** ses loyers validés à reste dû
/// positif, tous baux confondus, dans l'ordre d'imputation. Ni le montant d'un
/// paiement ni le plafond des candidates ne les bornent : la ligne annonce ce que le
/// locataire doit encore. Un client sans loyer ouvert est absent de la table.
///
/// Scopée société (KF-002). Les clients sont lus par tranches de
/// [`MAX_IN_CLAUSE_IDS`].
pub async fn find_open_rents_by_contact(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    contact_ids: &[i64],
) -> Result<HashMap<i64, Vec<OpenRent>>, DbError> {
    let unique: std::collections::BTreeSet<i64> = contact_ids.iter().copied().collect();
    let unique: Vec<i64> = unique.into_iter().collect();
    let mut out: HashMap<i64, Vec<OpenRent>> = HashMap::new();
    for chunk in unique.chunks(MAX_IN_CLAUSE_IDS) {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(format!(
            "SELECT i.contact_id, i.id AS invoice_id, i.invoice_number, i.lease_id, \
                    bu.label AS unit_label, bg.name AS building_name, \
                    i.lease_period_start AS period_start, i.lease_period_end AS period_end, \
                    {INVOICE_AMOUNT_DUE_DERIVED_SQL} AS amount_due, i.due_date \
             FROM invoices i {joins} \
             JOIN leases le ON le.id = i.lease_id \
             JOIN building_units bu ON bu.id = le.unit_id \
             JOIN buildings bg ON bg.id = bu.building_id \
             WHERE i.lease_kind = 'rent' AND i.status = 'validated' \
               AND i.paid_at IS NULL AND i.journal_entry_id IS NOT NULL \
               AND i.company_id = ",
            joins = amount_due_derived_joins(),
        ));
        qb.push_bind(company_id);
        qb.push(" AND i.contact_id IN (");
        let mut ids = qb.separated(", ");
        for id in chunk {
            ids.push_bind(*id);
        }
        qb.push(format!(
            ") HAVING amount_due > 0 \
             ORDER BY {INVOICE_EXIGIBILITY_DATE_SQL} ASC, i.date ASC, i.id ASC"
        ));
        let rows: Vec<OpenRent> = qb
            .build_query_as()
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        for rent in rows {
            out.entry(rent.contact_id).or_default().push(rent);
        }
    }
    Ok(out)
}

/// Story 116-2c (#223, O1) — l'identifiant et le nom des contacts de la société cochés
/// *Client*, **archivés compris** : l'ordre permanent d'un ancien locataire peut courir
/// encore. Lu une fois par page de propositions, et seulement si un loyer y figure.
///
/// Scopée société (KF-002).
pub async fn find_customer_names(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
) -> Result<Vec<(i64, String)>, DbError> {
    sqlx::query_as("SELECT id, name FROM contacts WHERE company_id = ? AND is_client = TRUE")
        .bind(company_id)
        .fetch_all(conn)
        .await
        .map_err(map_db_error)
}

/// Story 116-2c (#223, O2) — par bail, l'identifiant et le nom des contacts notés parmi ses
/// personnes, quel que soit leur rôle, clients ou non, archivés ou non. Le locataire de la
/// fiche n'en est pas ; un bail sans personne est absent de la table.
///
/// Scopée société par le bail (KF-002). Les baux sont lus par tranches de
/// [`MAX_IN_CLAUSE_IDS`].
pub async fn find_lease_party_names(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    lease_ids: &[i64],
) -> Result<HashMap<i64, Vec<(i64, String)>>, DbError> {
    let unique: std::collections::BTreeSet<i64> = lease_ids.iter().copied().collect();
    let unique: Vec<i64> = unique.into_iter().collect();
    let mut out: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    for chunk in unique.chunks(MAX_IN_CLAUSE_IDS) {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "SELECT lp.lease_id, c.id, c.name \
             FROM lease_parties lp \
             JOIN leases le ON le.id = lp.lease_id \
             JOIN contacts c ON c.id = lp.contact_id \
             WHERE le.company_id = ",
        );
        qb.push_bind(company_id);
        qb.push(" AND lp.lease_id IN (");
        let mut ids = qb.separated(", ");
        for id in chunk {
            ids.push_bind(*id);
        }
        qb.push(")");
        let rows: Vec<(i64, i64, String)> = qb
            .build_query_as()
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        for (lease, contact, name) in rows {
            out.entry(lease).or_default().push((contact, name));
        }
    }
    Ok(out)
}

/// La requête commune de [`find_unpaid_invoices_for_window`], de
/// [`find_invoices_slightly_overpaid_for_window`] et de
/// [`find_underpaid_rents_for_window`] : filtres 1 à 3, ordre
/// d'imputation, au plus `limit` lignes ; la condition `having` sur le reste dû
/// diffère. `and_where` (vide, ou `AND …` sans `?`) restreint d'abord les factures
/// lues. Les cinq premiers `?` sont `company_id`, `latest_invoice_date`,
/// `payment_date` (l'anticipation d'un loyer, Story 116-1), puis les deux valeurs de [`liaisons_de_l_ancre`] (les deux `?` de
/// [`INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL`], Story 36-10) ; ceux de `having`
/// suivent.
///
/// Un **loyer** échappe à la borne d'ancienneté (Story 116-2b, #223) : seule la limite
/// `limit` le borne. Seconde écriture, en Rust, à
/// [`InvoiceDateAllowance::no_age_limit`] ; les deux sont tenues d'accord par le test
/// `borne_des_loyers_sql_et_rust_d_accord`.
fn unpaid_invoices_in_window_sql(and_where: &str, having: &str, limit: i64) -> String {
    // Story 67-1a : `having` peut citer `dunning_fees` (alias du SELECT), comme
    // `amount_due`.
    // Alias `i` requis par les tables dérivées du reste dû (`… ON … = i.id`).
    // Elles n'exposent que `invoice_id` et leur agrégat : les colonnes de
    // `INVOICE_COLUMNS` restent sans ambiguïté. Filtre en HAVING pour
    // référencer l'alias `amount_due` sans dupliquer l'expression (SQL
    // n'autorise pas un alias de SELECT dans le WHERE). L'ancre, elle, se lit
    // dans le WHERE : elle ne cite que `i` et la table dérivée `rmd`, aucun
    // alias de SELECT.
    format!(
        "SELECT {INVOICE_COLUMNS}, {due} AS amount_due, {ttc} AS total_ttc, \
                COALESCE(uf.unpaid_fees, 0) AS dunning_fees, \
                rmd.last_sent_at AS last_reminder_at \
         FROM invoices i {joins} {UNPAID_FEES_JOIN_SQL} {INVOICE_PAYMENT_ANCHOR_JOIN_SQL} \
         WHERE i.company_id = ? \
           AND i.status = 'validated' \
           AND i.paid_at IS NULL \
           AND i.journal_entry_id IS NOT NULL \
           AND (i.date <= ? \
                OR (i.date - INTERVAL 1 MONTH <= ? AND {RENT_ADVANCE_ALLOWED_SQL})) \
           AND (i.lease_kind <=> 'rent' OR {INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL}) {and_where} \
         HAVING {having} \
         ORDER BY {INVOICE_EXIGIBILITY_DATE_SQL} ASC, i.date ASC, i.id ASC \
         LIMIT {limit}",
        due = INVOICE_AMOUNT_DUE_DERIVED_SQL,
        ttc = crate::repositories::invoices::INVOICE_TTC_DERIVED_SQL,
        joins = amount_due_derived_joins(),
    )
}

// ---------------------------------------------------------------------------
// Story 30-1b (#686) — les factures fournisseur d'un débit
// ---------------------------------------------------------------------------
//
// Trois lectures, **ordinaires** toutes trois (aucun verrou, C-30-1-39), pour
// chaque débit CHF de la page de propositions — trois requêtes par débit, sur
// `idx_supplier_invoices_company_status` (les factures `open` de la société),
// le prédicat de montant n'étant pas indexé : négligeable à l'échelle d'une
// personne ou d'une PME. Ce qu'elles partagent : le `FROM supplier_invoices si`
// et l'expression d'exigibilité [`SUPPLIER_INVOICE_EXIGIBILITY_DATE_SQL`],
// donc l'ordre d'imputation.
//
// - [`find_open_supplier_invoices_for_window`] : les **candidates** ;
// - [`find_open_supplier_invoice_in_account_batch`] : la facture qui
//   **bloque** la ligne — engagée dans un lot de paiement en cours sur le
//   compte de la transaction ;
// - [`find_supplier_invoices_masking`] : les factures qui **masquent** la
//   règle d'affectation sans être proposées.
//
// ⛔ Aucune ne lit les factures **payées** : une garde « dépense déjà réglée
// par un autre chemin » sur-bloque (une mensualité payée bloquerait le débit
// de la suivante) ; ce cas est l'angle mort L1, territoire de #671
// (C-30-1-34 et C-30-1-40, retirés).

/// La **date d'exigibilité** d'une facture fournisseur, en SQL :
/// `max(F, échéance)`, l'échéance absente valant `F` (Story 30-1b, AC-b2).
/// **Prérequis : alias `si` sur `supplier_invoices`.** Seconde écriture de
/// [`invoice_exigibility_date`] sur une [`SupplierInvoice`], tenue d'accord
/// avec elle par `supplier_exigibility_date_sql_and_rust_agree`
/// (`tests/reconciliation_repository.rs`). Même forme que
/// [`INVOICE_EXIGIBILITY_DATE_SQL`] : `COALESCE` obligatoire (`GREATEST` rend
/// `NULL` dès qu'un argument l'est), `CAST(… AS DATE)` pour un type rendu
/// garanti.
pub const SUPPLIER_INVOICE_EXIGIBILITY_DATE_SQL: &str =
    "CAST(GREATEST(si.invoice_date, COALESCE(si.due_date, si.invoice_date)) AS DATE)";

/// La facture fournisseur engagée dans un lot `generated` par une ligne non
/// libérée (`EXISTS` de [`find_open_supplier_invoices_for_window`]) — écrite à
/// partir de [`super::payment_batches::OPEN_BATCH_LINE_SQL`] (Story 89-1, M-3).
fn supplier_invoice_in_generated_batch_sql() -> String {
    use super::payment_batches::OPEN_BATCH_LINE_SQL;
    format!("SELECT 1 {OPEN_BATCH_LINE_SQL} AND pbi.supplier_invoice_id = si.id")
}

/// L'ordre d'imputation, en SQL, des factures fournisseur
/// ([`imputation_order`] : exigibilité, date, `id` croissants).
fn supplier_imputation_order_sql() -> String {
    format!("{SUPPLIER_INVOICE_EXIGIBILITY_DATE_SQL} ASC, si.invoice_date ASC, si.id ASC")
}

/// Les factures fournisseur **candidates** au règlement d'un débit de valeur
/// absolue `amount` (Story 30-1b, #686, AC-b3), 50 au plus :
///
/// 1. `company_id` (KF-002) ;
/// 2. `status = 'open'` ;
/// 3. `total_amount = amount` — égalité **exacte** en décimal
///    (`DECIMAL(19,4)` contre `DECIMAL(18,2)`) : le règlement fournisseur est
///    binaire, du TTC entier (C-30-1-5). Un TTC à plus de deux décimales n'est
///    jamais candidat (angle mort L2, #687) — depuis la v0.17.0, seulement une
///    facture enregistrée avant : la création refuse une ligne sous le centime
///    (`purchase_lines_form`) ;
/// 4. **jamais** une facture engagée dans un lot de paiement `generated` (le
///    fichier pain.001 est peut-être déjà à la banque) ;
/// 5. la fenêtre fournisseur de l'[`InvoiceDateWindow`]
///    (`for_supplier_transaction`) : `F ≤ D + 7` et exigibilité `≥ D − 365` ;
/// 6. l'**ordre d'imputation** avant le `LIMIT 50`, comme les factures client.
pub async fn find_open_supplier_invoices_for_window<'e, E>(
    executor: E,
    company_id: i64,
    window: InvoiceDateWindow,
    amount: Decimal,
) -> Result<Vec<SupplierInvoice>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    use super::supplier_invoices::SUPPLIER_INVOICE_COLUMNS_SI;
    sqlx::query_as::<_, SupplierInvoice>(sqlx::AssertSqlSafe(format!(
        "SELECT {SUPPLIER_INVOICE_COLUMNS_SI} FROM supplier_invoices si \
         WHERE si.company_id = ? AND si.status = 'open' AND si.total_amount = ? \
           AND NOT EXISTS ({in_batch}) \
           AND si.invoice_date <= ? AND {SUPPLIER_INVOICE_EXIGIBILITY_DATE_SQL} >= ? \
         ORDER BY {order} LIMIT 50",
        in_batch = supplier_invoice_in_generated_batch_sql(),
        order = supplier_imputation_order_sql(),
    )))
    .bind(company_id)
    .bind(amount)
    .bind(window.latest_invoice_date)
    .bind(window.earliest_anchor_date)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// La facture fournisseur engagée dans un lot de paiement en cours sur le
/// compte de la transaction : rendue par
/// [`find_open_supplier_invoice_in_account_batch`] (Story 30-1b, AC-b3).
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct SupplierInvoiceInAccountBatch {
    pub supplier_invoice_id: i64,
    /// Le numéro de la facture chez le fournisseur, s'il y en a un.
    pub supplier_invoice_number: Option<String>,
    /// Le numéro interne de la facture (Story 33-1b, #926).
    pub internal_number: Option<String>,
    pub payment_batch_id: i64,
}

/// **La** fonction source du critère « une facture fournisseur **validée**, au
/// montant **exact**, est engagée dans un lot `generated` **de ce compte** »
/// (Story 30-1b, #686, AC-b3, C-30-1-39) — la première dans l'ordre
/// d'imputation (`LIMIT 1` : un test d'existence, rien n'est coupé).
///
/// **Pourquoi ce critère efface toute la ligne** (AC-b5) : le loyer de janvier
/// et celui de février, même fournisseur, même montant ; janvier part dans un
/// lot pain.001 et la banque débite janvier. Février serait candidat, et
/// *Accepter* le réglerait avec le débit de janvier — puis la confirmation du
/// lot réglerait janvier : un seul débit, deux règlements. Kesh ne propose
/// rien et le dit (`notice`).
///
/// **Quatre lecteurs, aucun autre texte ne décide de ce critère** : la
/// proposition (`get_proposals`), l'acceptation d'une facture fournisseur
/// (`supplier_invoices::lock_for_bank_settlement_in_tx`, étape (d), reprise
/// par le règlement groupé fournisseur), l'acceptation d'une règle
/// (`accept_one_rule`, rejeu du masquage) et la recherche des candidates d'un
/// groupe (`get_group_candidates`, `heldByPaymentBatch`, Story 43-2).
///
/// **Lecture ordinaire** : un lot commis après la naissance de la vue de la
/// transaction appelante n'est pas vu — tolérance écrite (C-30-1-39).
pub async fn find_open_supplier_invoice_in_account_batch<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    amount: Decimal,
) -> Result<Option<SupplierInvoiceInAccountBatch>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    // Story 89-1 (M-3, B3-P3 LOW-2) — le lot d'une ligne non libérée
    // (`OPEN_BATCH_LINE_SQL`), en sous-requête corrélée : dans la liste
    // SELECT pour le lot, dans le WHERE pour l'existence. Ordre des liaisons :
    // compte (SELECT), société, montant, compte (WHERE).
    use super::payment_batches::OPEN_BATCH_LINE_SQL;
    let du_lot = format!(
        "{OPEN_BATCH_LINE_SQL} AND pbi.supplier_invoice_id = si.id \
         AND pb.company_id = si.company_id AND pb.bank_account_id = ?"
    );
    sqlx::query_as::<_, SupplierInvoiceInAccountBatch>(sqlx::AssertSqlSafe(format!(
        "SELECT si.id AS supplier_invoice_id, si.supplier_invoice_number, si.internal_number, \
                (SELECT pb.id {du_lot} ORDER BY pb.id LIMIT 1) AS payment_batch_id \
         FROM supplier_invoices si \
         WHERE si.company_id = ? AND si.status = 'open' AND si.total_amount = ? \
           AND EXISTS (SELECT 1 {du_lot}) \
         ORDER BY {order} LIMIT 1",
        order = supplier_imputation_order_sql(),
    )))
    .bind(bank_account_id)
    .bind(company_id)
    .bind(amount)
    .bind(bank_account_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// L'écart au plus duquel une facture fournisseur validée **masque** la règle
/// d'affectation d'un débit (5 centimes, la borne de la Story 29-6 ; au-delà,
/// angle mort L5).
pub fn supplier_masking_tolerance() -> Decimal {
    Decimal::new(5, 2)
}

/// Le plafond de [`find_supplier_invoices_masking`]. Une liste **pleine**
/// (autant de lignes rendues) est tenue pour **masquante** par prudence : la
/// règle n'est pas proposée.
pub const SUPPLIER_MASKING_LIMIT: i64 = 200;

/// Les factures fournisseur qui **masquent** la règle d'affectation d'un débit
/// de valeur absolue `amount` (Story 30-1b, #686, AC-b3, AC-b5) : **validées**,
/// TTC à [`supplier_masking_tolerance`] au plus du débit, **sans borne de
/// dates** ni jointure aux lots (une ligne par facture) ; le montant exact
/// d'abord, puis l'ordre d'imputation ; [`SUPPLIER_MASKING_LIMIT`] au plus.
///
/// **Jamais proposées.** L'appelant (`get_proposals`) en retire les candidates
/// (par identifiant) et, si l'une des autres porte un **indice** — référence ou
/// fournisseur, lus sur les sous-scores —, ne propose pas la règle : sans cela,
/// *Accepter* la règle porterait en charge un paiement que l'utilisateur va
/// rattacher à la facture (patron de la 29-6). Lues pour **tout** débit CHF,
/// qu'une règle active existe ou non.
pub async fn find_supplier_invoices_masking<'e, E>(
    executor: E,
    company_id: i64,
    amount: Decimal,
) -> Result<Vec<SupplierInvoice>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    use super::supplier_invoices::SUPPLIER_INVOICE_COLUMNS_SI;
    let tolerance = supplier_masking_tolerance();
    sqlx::query_as::<_, SupplierInvoice>(sqlx::AssertSqlSafe(format!(
        "SELECT {SUPPLIER_INVOICE_COLUMNS_SI} FROM supplier_invoices si \
         WHERE si.company_id = ? AND si.status = 'open' \
           AND si.total_amount BETWEEN ? AND ? \
         ORDER BY (si.total_amount = ?) DESC, {order} LIMIT ?",
        order = supplier_imputation_order_sql(),
    )))
    .bind(company_id)
    .bind(amount - tolerance)
    .bind(amount + tolerance)
    .bind(amount)
    .bind(SUPPLIER_MASKING_LIMIT)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Charge les transactions bancaires `pending` non-rejetées pour un
/// compte donné, scopées multi-tenant, paginées via `limit`.
///
/// Filtres :
/// - `company_id` (KF-002 Pattern 1).
/// - `bank_account_id` (scope local).
/// - `status = 'pending'`.
/// - `auto_match_rejected_at IS NULL` (exclut les transactions
///   rejetées manuellement, réservées pour 8-5 manual).
///
/// Tri par `booking_date DESC, id DESC` pour présenter les
/// transactions récentes d'abord (UX nominal).
pub async fn find_pending_transactions_for_account<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    limit: i64,
) -> Result<Vec<BankTransaction>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(format!(
        "SELECT {BANK_TX_COLUMNS} FROM bank_transactions \
         WHERE company_id = ? \
           AND bank_account_id = ? \
           AND status = 'pending' \
           AND auto_match_rejected_at IS NULL \
         ORDER BY booking_date DESC, id DESC \
         LIMIT ?",
    )))
    .bind(company_id)
    .bind(bank_account_id)
    .bind(limit)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Batch-load Contacts par liste d'IDs (MP4-3 Pass 4 — éviter N×M
/// queries dans le handler GET proposals 4-pass architecture).
/// Retourne une `HashMap<i64, Contact>` keyed par `contact.id`.
///
/// **Multi-tenant safety** : filtre `company_id`.
/// **Soft-delete** (cf. L37) : ne filtre PAS `active = false` v0.1
/// — si un contact est désactivé entre import et reconciliation, le
/// matching produit quand même un contact_score (poids 0.10 donc
/// impact mineur).
pub async fn find_contacts_by_ids<'e, E>(
    executor: E,
    company_id: i64,
    ids: &[i64],
) -> Result<HashMap<i64, Contact>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    if ids.len() > MAX_IN_CLAUSE_IDS {
        return Err(DbError::Sqlx(sqlx::Error::Protocol(format!(
            "find_contacts_by_ids: ids.len()={} exceeds MAX_IN_CLAUSE_IDS={MAX_IN_CLAUSE_IDS}",
            ids.len()
        ))));
    }
    // Build IN clause manuellement avec placeholders.
    let placeholders = std::iter::repeat_n("?", ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT {cols} FROM contacts \
         WHERE company_id = ? AND id IN ({placeholders})",
        cols = super::contacts::COLUMNS,
    );
    let mut q = sqlx::query_as::<_, Contact>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in ids {
        q = q.bind(id);
    }
    let rows = q.fetch_all(executor).await.map_err(map_db_error)?;
    Ok(rows.into_iter().map(|c| (c.id, c)).collect())
}

/// [`find_contacts_by_ids`] **par tranches** de [`MAX_IN_CLAUSE_IDS`]
/// identifiants (Story 30-1b, #686, P5 R1-7) : la proposition réunit en un
/// lot les contacts des factures client et fournisseur de jusqu'à 500
/// transactions, au-delà de la borne d'une seule clause `IN`. Les doublons
/// sont retirés avant le découpage ; l'identifiant `0` (aucun contact) aussi.
pub async fn find_contacts_by_ids_chunked(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    ids: &[i64],
) -> Result<HashMap<i64, Contact>, DbError> {
    let unique: std::collections::BTreeSet<i64> =
        ids.iter().copied().filter(|&id| id > 0).collect();
    let unique: Vec<i64> = unique.into_iter().collect();
    let mut out = HashMap::with_capacity(unique.len());
    for chunk in unique.chunks(MAX_IN_CLAUSE_IDS) {
        out.extend(find_contacts_by_ids(&mut *conn, company_id, chunk).await?);
    }
    Ok(out)
}

/// Helper inline pour charger une `Invoice` par id scopée multi-tenant.
/// Utilisé par le handler accept (step 5) — équivalent à
/// `FIND_INVOICE_SCOPED_SQL` d'`invoices.rs:41` mais accessible
/// publiquement.
pub async fn find_invoice_by_id_for_company<'e, E>(
    executor: E,
    company_id: i64,
    id: i64,
) -> Result<Option<Invoice>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_COLUMNS} FROM invoices WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// La facture émise hors de Kesh dont l'original porte la référence QR `qrr`
/// (Story 120-1, #2092). `qrr` est donnée **sans blancs** ; la référence gardée
/// (`external_payment_reference`) se compare tous blancs retirés — `\h` et `\v` de
/// PCRE couvrent ceux de [`char::is_whitespace`], l'espace insécable compris, comme la
/// notation de la réconciliation.
///
/// Si plusieurs factures la portent : une facture validée non soldée d'abord, puis le
/// plus petit identifiant. Lecture ordinaire, bornée par `company_id`, quel que soit
/// l'état de la facture.
pub async fn find_invoice_by_external_qrr<'e, E>(
    executor: E,
    company_id: i64,
    qrr: &str,
) -> Result<Option<Invoice>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, Invoice>(sqlx::AssertSqlSafe(format!(
        "SELECT {INVOICE_COLUMNS} FROM invoices \
         WHERE company_id = ? AND external_payment_reference IS NOT NULL \
           AND REGEXP_REPLACE(external_payment_reference, ?, '') = ? \
         ORDER BY (status = 'validated' AND paid_at IS NULL) DESC, id \
         LIMIT 1"
    )))
    .bind(company_id)
    .bind(r"[\h\v]+")
    .bind(qrr)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Cap maximum de la liste `ids` pour éviter un IN clause unbounded
/// (M9 Pass 1 code review). MariaDB tolère des IN larges mais le
/// chemin nominal de réconciliation traite des batches < 100 ; cap
/// défensif à 500 pour éviter un payload abusif.
///
/// **Publique depuis la Story 27-4** (C-27-4-20) : les routes
/// `POST /reconciliation/accept` et `/reject` refusent en `400` un lot
/// de plus de `MAX_IN_CLAUSE_IDS` identifiants **avant** toute lecture,
/// en lisant cette constante — une seule borne, pas de second littéral.
/// Elle borne aussi [`find_contacts_by_ids`], d'où son nom générique.
pub const MAX_IN_CLAUSE_IDS: usize = 500;

/// Lecture par lot des transactions d'un compte, **sans filtre de
/// statut ni de rejet** (Story 27-4, AC11 — remplace
/// `find_pending_by_ids`).
///
/// Scopée `company_id` **et** `bank_account_id` : un identifiant
/// supprimé, d'une autre société ou d'un autre compte est simplement
/// absent de la `HashMap` rendue, par le **même** chemin — c'est ce qui
/// garantit l'anti-énumération du refus `BANK_TRANSACTION_NOT_FOUND`.
///
/// Pourquoi aucun filtre : la **classification** (éligible, rapprochée,
/// rejetée, introuvable) est faite par l'appelant, une seule fois, par
/// la fonction pure des routes de réconciliation, qui appelle
/// [`super::bank_imports::is_reconciled`]. Filtrer ici ferait de toute
/// transaction non éligible une « introuvable ».
///
/// Appelants : le pré-vol de `post_accept` et celui de `post_reject`
/// (`kesh-api/src/routes/reconciliation.rs`), hors transaction et hors
/// verrou.
///
/// Retourne `Err(DbError::Sqlx(Protocol))` si
/// `ids.len() > MAX_IN_CLAUSE_IDS` (les routes refusent le lot en `400`
/// avant d'arriver ici).
pub async fn find_by_ids_for_account<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    ids: &[i64],
) -> Result<HashMap<i64, BankTransaction>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    if ids.len() > MAX_IN_CLAUSE_IDS {
        return Err(DbError::Sqlx(sqlx::Error::Protocol(format!(
            "find_by_ids_for_account: ids.len()={} exceeds MAX_IN_CLAUSE_IDS={MAX_IN_CLAUSE_IDS}",
            ids.len()
        ))));
    }
    let placeholders = std::iter::repeat_n("?", ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT {BANK_TX_COLUMNS} FROM bank_transactions \
         WHERE company_id = ? AND bank_account_id = ? \
           AND id IN ({placeholders})"
    );
    let mut q = sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(bank_account_id);
    for id in ids {
        q = q.bind(id);
    }
    let rows = q.fetch_all(executor).await.map_err(map_db_error)?;
    Ok(rows.into_iter().map(|t| (t.id, t)).collect())
}

/// Recharge UNE `BankTransaction` `status='pending'` (sans filtre
/// `auto_match_rejected_at`) par id pour un compte donné, scopée
/// multi-tenant. Utilisé par `accept_one` (C2 Pass 1 — TOCTOU fix)
/// pour rafraîchir l'état dans le lock après le pré-flight batch
/// hors-lock.
///
/// **Comme [`find_by_ids_for_account`]** (qui a remplacé
/// `find_pending_by_ids` à la Story 27-4), ce helper ne filtre
/// PAS `auto_match_rejected_at IS NULL`. Une transaction rejetée
/// manuellement entre le pré-flight et le lock peut encore être
/// acceptée (pattern « j'ai rejeté trop vite, je rétracte ») — le
/// caller laisse le step 4 status check trancher.
///
/// **Naming caveat (dette `dette-naming-reconciliation-helpers` —
/// F8'' Pass 3 Opus 8-5a-base)** : malgré le nom, ce helper ne
/// filtre PAS `status='pending'` côté SQL. Il appelle juste « par
/// id pour un compte ». Le filtre status est délégué au caller
/// (8-4 `accept_one` step 4). 8-5a-base introduit
/// [`find_strictly_pending_by_id_for_account`] qui, lui, filtre
/// strictement `status='pending'` côté SQL — utilisé par le flow
/// manual où l'on ne veut pas réutiliser une transaction déjà
/// `reconciled`.
pub async fn find_pending_by_id_for_account<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    id: i64,
) -> Result<Option<BankTransaction>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(bank_tx_by_id_for_account_sql("")))
        .bind(company_id)
        .bind(bank_account_id)
        .bind(id)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)
}

/// Texte SQL de la lecture d'une transaction par identifiant, scopée
/// `(company_id, bank_account_id)`, sans filtre de statut — partagé par
/// [`find_pending_by_id_for_account`] (`suffix` vide) et
/// [`find_by_id_for_account_for_update`] (`suffix` = `" FOR UPDATE"`),
/// pour que les deux lectures ne divergent pas (Story 27-4, C-27-4-32).
fn bank_tx_by_id_for_account_sql(suffix: &str) -> String {
    format!(
        "SELECT {BANK_TX_COLUMNS} FROM bank_transactions \
         WHERE company_id = ? AND bank_account_id = ? AND id = ?{suffix}"
    )
}

/// Relit UNE transaction par identifiant, scopée `(company_id,
/// bank_account_id)`, sans filtre de statut, par une **lecture
/// verrouillante** (`FOR UPDATE`) — Story 27-4, AC4 (C-27-4-21).
///
/// **Lecture courante, et c'est tout son objet.** Sous REPEATABLE READ,
/// une `SELECT` ordinaire dans la transaction d'un lot lit la vue
/// cohérente ouverte par la première lecture du lot ; une transaction
/// supprimée (avec son import) **après** cette ouverture y apparaîtrait
/// encore. `FOR UPDATE` lit la dernière version validée et la verrouille
/// jusqu'à la fin de la transaction (verrou d'intervalle si la ligne est
/// absente) : l'appelant sait ce que la ligne est **maintenant**.
///
/// Deux appelants, dans `kesh-api/src/routes/reconciliation.rs` :
///
/// - `reject_batch`, quand l'`UPDATE` du rejet n'a touché aucune ligne — la
///   ligne relue est reclassée (introuvable, rapprochée, rejetée). Le verrou
///   porte sur une ligne que l'`UPDATE` qui précède visait déjà : même ordre,
///   aucun cycle neuf ;
/// - `unreject_once` (Story 28-5a, #526), qui lit la ligne sous le verrou du
///   compte **avant** son `UPDATE` et la classe (`classify_unreject`) : une
///   transaction supprimée avec son import pendant l'attente est vue absente
///   (`404`), là où la vue cohérente la verrait encore.
///
/// ⚠️ Appelée **hors** transaction (autocommit), elle ne verrouille rien
/// au-delà de l'instruction : réservée à un exécuteur transactionnel.
pub async fn find_by_id_for_account_for_update<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    id: i64,
) -> Result<Option<BankTransaction>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(bank_tx_by_id_for_account_sql(
        " FOR UPDATE",
    )))
    .bind(company_id)
    .bind(bank_account_id)
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Charge UNE `BankTransaction` **strictement** `status='pending'` par
/// id, scopée multi-tenant `(company_id, bank_account_id, id)`. Utilisé
/// par le flow `/manual` (8-5a-base) et `/split` (8-5a-bis) pour
/// pré-flight ownership AVANT lock ET inside lock.
///
/// Retourne `None` si introuvable, status ≠ 'pending', cross-tenant,
/// ou cross-account. Couvre en un seul code 4 cas — le caller mappe
/// vers `RECONCILIATION_TRANSACTION_NOT_PENDING` 404.
///
/// **Distinct de `find_pending_by_id_for_account` (8-4)** qui ne
/// filtre PAS `status` (cf. `dette-naming-reconciliation-helpers`).
pub async fn find_strictly_pending_by_id_for_account<'e, E>(
    executor: E,
    company_id: i64,
    bank_account_id: i64,
    id: i64,
) -> Result<Option<BankTransaction>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    sqlx::query_as::<_, BankTransaction>(sqlx::AssertSqlSafe(format!(
        "SELECT {BANK_TX_COLUMNS} FROM bank_transactions \
         WHERE company_id = ? AND bank_account_id = ? AND id = ? \
           AND status = 'pending'"
    )))
    .bind(company_id)
    .bind(bank_account_id)
    .bind(id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Passe la transaction `bank_transaction_id` à `reconciled`, pointée sur
/// l'écriture `journal_entry_id`, **sous contrôle de version** — Story 38-11c2
/// (AC-8), extraite de l'étape 13 d'`accept_one_rule` (`kesh-api`), qui
/// l'appelle désormais, avec le moteur d'acceptation des prestataires
/// (`routes::provider_accept`).
///
/// L'`UPDATE` ne touche la ligne que si elle est encore `pending` et à la
/// version `expected_version` lue par l'appelant ; `auto_match_rejected_at`
/// est effacé, la version incrémentée. Rend `Ok(true)` si **une** ligne a été
/// mise à jour, `Ok(false)` sinon (rapprochée entre-temps : l'appelant le rend
/// `RECONCILIATION_ALREADY_RECONCILED`).
///
/// Appelée sous le **verrou nommé du compte** de la transaction, que tient
/// l'appelant, sur une transaction `pending` relue sous ce verrou
/// (`bank_account_closed_inventory`, invariant I1). L'erreur de base est
/// rendue **telle quelle** (`DbError::Sqlx`, jamais reclassée par
/// `map_db_error`) : un interblocage (1213) y reste reconnaissable par
/// `kesh_db::retry::is_deadlock_error`.
pub async fn mark_reconciled_in_tx(
    tx: &mut sqlx::Transaction<'_, MySql>,
    company_id: i64,
    bank_transaction_id: i64,
    journal_entry_id: i64,
    expected_version: i32,
) -> Result<bool, DbError> {
    let result = sqlx::query(
        "UPDATE bank_transactions \
         SET matched_entry_id = ?, status = 'reconciled', \
             auto_match_rejected_at = NULL, updated_at = NOW(3), \
             version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = 'pending' \
           AND version = ?",
    )
    .bind(journal_entry_id)
    .bind(bank_transaction_id)
    .bind(company_id)
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(DbError::Sqlx)?;
    Ok(result.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    //! Tests purs de la fenêtre de dates (Story 28-7, AC6) — aucune base.

    use super::*;
    use crate::entities::bank_transaction::BankTransactionStatus;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn days(n: i64) -> chrono::Duration {
        chrono::Duration::days(n)
    }

    /// Story 36-10 (revue P1, E1-1, B1-6) — les deux liaisons du prédicat de
    /// l'ancre, partagées par les deux lecteurs : `e`, puis le premier instant
    /// du jour `e` à Zurich (été, hiver), ramené au plancher `1000-01-01
    /// 00:00:00` pour un `e` de l'an 999. Attendus écrits en clair.
    #[test]
    fn liaisons_de_l_ancre_jour_de_zurich_et_plancher() {
        let instant = |s: &str| {
            NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").expect("instant de test valide")
        };
        assert_eq!(
            liaisons_de_l_ancre(date(2026, 5, 16)),
            (date(2026, 5, 16), instant("2026-05-15 22:00:00"))
        );
        assert_eq!(
            liaisons_de_l_ancre(date(2026, 1, 16)),
            (date(2026, 1, 16), instant("2026-01-15 23:00:00"))
        );
        assert_eq!(
            liaisons_de_l_ancre(date(999, 12, 15)),
            (date(999, 12, 15), instant("1000-01-01 00:00:00"))
        );
    }

    fn tx(booking_date: NaiveDate, value_date: Option<NaiveDate>) -> BankTransaction {
        let at = date(2026, 6, 1).and_hms_opt(0, 0, 0).unwrap();
        BankTransaction {
            id: 1,
            company_id: 1,
            import_id: 1,
            bank_account_id: 1,
            booking_date,
            value_date,
            amount: Decimal::new(10_000, 2),
            currency: "CHF".into(),
            reference: None,
            details: String::new(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: None,
            status: BankTransactionStatus::Pending,
            matched_entry_id: None,
            auto_match_rejected_at: None,
            version: 1,
            created_at: at,
            updated_at: at,
            counterparty_email: None,
            provider_type: None,
        }
    }

    /// Une facture qui n'admet rien de plus que la fenêtre commune.
    const RIEN: InvoiceDateAllowance = InvoiceDateAllowance {
        rent_advance: false,
        no_age_limit: false,
    };

    /// Story 116-1 — l'anticipation : un mois calendaire depuis la date de la
    /// **facture**, ramené au dernier jour du mois court ; la borne basse et la
    /// fenêtre commune ne bougent pas.
    #[test]
    fn check_admits_a_rent_up_to_one_calendar_month_ahead() {
        let loyer = InvoiceDateAllowance {
            rent_advance: true,
            ..RIEN
        };
        for (f, premier_jour) in [
            (date(2027, 1, 1), date(2026, 12, 1)),
            (date(2027, 3, 31), date(2027, 2, 28)),
            (date(2028, 3, 31), date(2028, 2, 29)),
            (date(2027, 7, 31), date(2027, 6, 30)),
        ] {
            assert_eq!(rent_advance_from(f), premier_jour);
            let le = InvoiceDateWindow::for_payment_date;
            assert_eq!(le(premier_jour).check(f, f, loyer), Ok(()), "{f}");
            let trop_tot = Err(InvoiceDateRefusal::PaymentBeforeInvoice);
            assert_eq!(le(premier_jour - days(1)).check(f, f, loyer), trop_tot);
            assert_eq!(le(premier_jour).check(f, f, RIEN), trop_tot);
            assert_eq!(le(f - days(1)).check(f, f, loyer), Ok(()), "la veille");
            assert_eq!(
                le(f + days(31)).check(f, f, loyer),
                Err(InvoiceDateRefusal::PaymentTooLate)
            );
        }
    }

    #[test]
    fn the_window_of_a_payment_date_is_thirty_days_before_to_one_day_after() {
        let d = date(2026, 6, 15);
        let w = InvoiceDateWindow::for_payment_date(d);
        assert_eq!(w.earliest_anchor_date, d - days(30));
        assert_eq!(w.latest_invoice_date, d + days(1));
    }

    /// Story 29-2 (#529) — `check(F, A)` : la borne haute porte sur la date de
    /// facture `F`, la borne basse sur la date d'ancrage `A`. Une facture sans
    /// échéance ni rappel (`A = F`) garde la fenêtre de la Story 28-7.
    #[test]
    fn check_admits_the_bounds_and_refuses_one_day_beyond_each() {
        let d = date(2026, 6, 15);
        let w = InvoiceDateWindow::for_payment_date(d);
        // A = F : la fenêtre d'avant la story, inchangée.
        for (k, expected) in [
            (1, Ok(())),
            (2, Err(InvoiceDateRefusal::PaymentBeforeInvoice)),
            (0, Ok(())),
            (-1, Ok(())),
            (-30, Ok(())),
            (-31, Err(InvoiceDateRefusal::PaymentTooLate)),
        ] {
            assert_eq!(
                w.check(d + days(k), d + days(k), RIEN),
                expected,
                "F = A = D{k:+}"
            );
        }
        // L'ancre seule porte la borne basse.
        assert_eq!(
            w.check(d - days(45), d - days(30), RIEN),
            Ok(()),
            "A = D − 30"
        );
        assert_eq!(
            w.check(d - days(45), d - days(31), RIEN),
            Err(InvoiceDateRefusal::PaymentTooLate),
            "A = D − 31"
        );
        // La date de facture seule porte la borne haute, ancre dans la fenêtre.
        assert_eq!(
            w.check(d + days(1), d + days(31), RIEN),
            Ok(()),
            "F = D + 1"
        );
        assert_eq!(
            w.check(d + days(2), d + days(32), RIEN),
            Err(InvoiceDateRefusal::PaymentBeforeInvoice),
            "F = D + 2, A dans la fenêtre"
        );
    }

    /// L'ordre des refus : `PaymentBeforeInvoice` d'abord, même quand l'ancre
    /// est aussi hors de la fenêtre (impossible si `A ≥ F`, mais `check` est
    /// public) — mutation M8.
    #[test]
    fn check_refuses_payment_before_invoice_first() {
        let d = date(2026, 6, 15);
        let w = InvoiceDateWindow::for_payment_date(d);
        assert_eq!(
            w.check(d + days(2), d - days(31), RIEN),
            Err(InvoiceDateRefusal::PaymentBeforeInvoice)
        );
    }

    /// Une facture non échue : l'ancre au-delà de `D + 1` (échéance future)
    /// ne déclenche pas `PaymentBeforeInvoice` — la borne haute ne lit que la
    /// date de facture (mutation M10b).
    #[test]
    fn check_admits_an_invoice_not_yet_due() {
        let d = date(2026, 6, 15);
        let w = InvoiceDateWindow::for_payment_date(d);
        assert_eq!(w.check(d - days(10), d + days(20), RIEN), Ok(()), "cas j");
        assert_eq!(w.check(d - days(45), d + days(15), RIEN), Ok(()), "cas k");
    }

    /// T-b4 (Story 30-1b, AC-b2) — la fenêtre **fournisseur** : `F ≤ D + 7`
    /// et `X ≥ D − 365`, `X = max(F, échéance)`, bornes incluses ; `check`
    /// est celui du client, réutilisé tel quel. Les nombres de jours de la
    /// fenêtre sont portés par elle, pour le refus (`tolerance_days`,
    /// `window_days`).
    #[test]
    fn the_supplier_window_is_seven_days_before_to_one_year_after_exigibility() {
        let d = date(2026, 6, 15);
        let w = InvoiceDateWindow::for_supplier_payment_date(d);
        assert_eq!(w.latest_invoice_date, d + days(7));
        assert_eq!(w.earliest_anchor_date, d - days(365));
        assert_eq!(w.tolerance_days, 7);
        assert_eq!(w.window_days, 365);
        // Le client garde ses nombres.
        let c = InvoiceDateWindow::for_payment_date(d);
        assert_eq!((c.tolerance_days, c.window_days), (1, 30));

        let x = |f: NaiveDate, e: Option<NaiveDate>| f.max(e.unwrap_or(f));
        let cases = [
            ("F = D + 7", d + days(7), None, Ok(())),
            (
                "F = D + 8",
                d + days(8),
                None,
                Err(InvoiceDateRefusal::PaymentBeforeInvoice),
            ),
            ("X = D − 365, échéance nulle", d - days(365), None, Ok(())),
            (
                "X = D − 366",
                d - days(366),
                None,
                Err(InvoiceDateRefusal::PaymentTooLate),
            ),
            (
                "F hors fenêtre, échéance postérieure dedans",
                d - days(400),
                Some(d - days(300)),
                Ok(()),
            ),
            (
                "échéance antérieure à la date : X = F",
                d - days(366),
                Some(d - days(380)),
                Err(InvoiceDateRefusal::PaymentTooLate),
            ),
        ];
        for (name, f, e, expected) in cases {
            assert_eq!(w.check(f, x(f, e), RIEN), expected, "{name}");
        }
        assert_eq!(
            InvoiceDateWindow::for_supplier_transaction(&tx(d, Some(d - days(2)))),
            InvoiceDateWindow::for_supplier_payment_date(d - days(2)),
            "la date de valeur, à défaut de comptabilisation"
        );
    }

    #[test]
    fn the_payment_date_is_the_value_date_when_there_is_one() {
        let booking = date(2026, 6, 15);
        let value = date(2026, 6, 10);
        let t = tx(booking, Some(value));
        assert_eq!(payment_date(&t), value);
        assert_eq!(
            InvoiceDateWindow::for_transaction(&t),
            InvoiceDateWindow::for_payment_date(value)
        );
    }

    #[test]
    fn the_payment_date_falls_back_to_the_booking_date() {
        let booking = date(2026, 6, 15);
        let t = tx(booking, None);
        assert_eq!(payment_date(&t), booking);
        assert_eq!(
            InvoiceDateWindow::for_transaction(&t),
            InvoiceDateWindow::for_payment_date(booking)
        );
    }

    // -----------------------------------------------------------------------
    // Story 29-5 (#668) — date d'exigibilité et ordre d'imputation
    // -----------------------------------------------------------------------

    /// Une facture validée de date `f` et d'échéance `e`, le reste à défaut.
    fn inv(id: i64, f: NaiveDate, e: Option<NaiveDate>) -> Invoice {
        let at = date(2026, 1, 1).and_hms_opt(0, 0, 0).unwrap();
        Invoice {
            id,
            company_id: 1,
            contact_id: 1,
            invoice_number: None,
            status: "validated".into(),
            date: f,
            due_date: e,
            payment_terms: None,
            total_amount: Decimal::new(10_000, 2),
            rounding_amount: Decimal::ZERO,
            journal_entry_id: Some(1),
            paid_at: None,
            emailed_at: None,
            emailed_to: None,
            project_id: None,
            dunning_paused_at: None,
            dunning_paused_note: None,
            pdf_storage_path: None,
            pdf_sha256: None,
            pdf_frozen_at: None,
            pdf_language: None,
            pdf_origin: Default::default(),
            external_request_sha256: None,
            external_total: None,
            external_vat_total: None,
            external_payment_reference: None,
            vat_rounding: Default::default(),
            supply_country: None,
            customer_vat_number: None,
            reverse_charge: None,
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
            version: 1,
            created_at: at,
            updated_at: at,
        }
    }

    /// AC4 — `X = max(F, E)`, `E` absente valant `F` : les quatre positions
    /// de l'échéance par rapport à la date (mutations M2, M4).
    #[test]
    fn the_exigibility_date_is_the_later_of_date_and_due_date() {
        let f = date(2026, 5, 20);
        assert_eq!(invoice_exigibility_date(&inv(1, f, None)), f, "E nulle");
        assert_eq!(
            invoice_exigibility_date(&inv(1, f, Some(date(2026, 6, 19)))),
            date(2026, 6, 19),
            "E > F"
        );
        assert_eq!(invoice_exigibility_date(&inv(1, f, Some(f))), f, "E = F");
        assert_eq!(
            invoice_exigibility_date(&inv(1, f, Some(date(2026, 5, 10)))),
            f,
            "E < F"
        );
    }

    /// AC4 — les six lignes du tableau d'exemples de la fiche, `D` =
    /// 2026-06-15 : A créée d'abord (plus petit `id`), l'attendu écrit en dur.
    /// La sixième tue M3 (comparaison d'`Option`, `None` en tête).
    #[test]
    fn the_imputation_order_follows_the_examples_of_the_story() {
        use std::cmp::Ordering::{Greater, Less};
        let d = |m: u32, j: u32| date(2026, m, j);
        // (ligne, A, B, A comparée à B)
        let rows = [
            (
                1,
                inv(1, d(5, 26), Some(d(7, 25))),
                inv(2, d(6, 10), Some(d(6, 15))),
                Greater,
            ),
            (
                2,
                inv(1, d(5, 20), Some(d(6, 14))),
                inv(2, d(5, 25), Some(d(6, 5))),
                Greater,
            ),
            (
                3,
                inv(1, d(5, 20), None),
                inv(2, d(5, 25), Some(d(6, 20))),
                Less,
            ),
            (
                4,
                inv(1, d(5, 20), Some(d(6, 10))),
                inv(2, d(5, 25), Some(d(6, 10))),
                Less,
            ),
            (
                5,
                inv(1, d(5, 20), Some(d(5, 10))),
                inv(2, d(5, 15), None),
                Greater,
            ),
            (
                6,
                inv(1, d(6, 1), None),
                inv(2, d(5, 20), Some(d(5, 25))),
                Greater,
            ),
        ];
        for (row, a, b, expected) in rows {
            assert_eq!(imputation_order(&a, &b), expected, "ligne {row} : A / B");
            assert_eq!(
                imputation_order(&b, &a),
                expected.reverse(),
                "ligne {row} : B / A"
            );
        }
    }

    /// AC4 — `X` et `F` égales : l'identifiant départage (mutation M13), et
    /// l'ordre reste total (une facture égale à elle-même).
    #[test]
    fn the_imputation_order_falls_back_to_the_invoice_id() {
        let f = date(2026, 5, 20);
        let e = Some(date(2026, 6, 19));
        assert_eq!(
            imputation_order(&inv(101, f, e), &inv(102, f, e)),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            imputation_order(&inv(102, f, e), &inv(101, f, e)),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            imputation_order(&inv(101, f, e), &inv(101, f, e)),
            std::cmp::Ordering::Equal
        );
    }
}
