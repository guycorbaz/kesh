//! Repository pour `FiscalYear`.
//!
//! **Pas de `delete`** : conformément au Code des obligations suisse
//! (art. 957-964), les exercices comptables ne sont jamais supprimés.
//! Les transitions autorisées sont `Open` → `Closed` via [`close`] et, depuis
//! la Story 14-2 (modèle « verrou réversible tracé »), `Closed` → `Open`
//! via [`reopen`] — réservée aux administrateurs, avec **motif obligatoire** et
//! **trace d'audit** (`fiscal_year.reopened`). La réouverture reste disciplinée
//! par une garde LIFO (aucun exercice postérieur ne doit rester clos).
//!
//! ## Story 15-12a — l'invariant I : les exercices se clôturent dans l'ordre
//!
//! **Invariant I** : *pour chaque société, les exercices clôturés forment un
//! préfixe de l'ordre chronologique* — aucun exercice ouvert ne précède un
//! exercice clôturé. Le bilan est cumulatif depuis l'origine
//! (`kesh-report/src/balance_sheet.rs`) : toute écriture de N figure dans le
//! bilan de N+1, si bien qu'« N ouvert, N+1 clos » laisserait un bilan clos
//! changer en silence (#543).
//!
//! Trois transitions le tiennent :
//! - **clôture** ([`close`]) : refusée tant qu'un exercice antérieur est ouvert
//!   ([`DbError::EarlierFiscalYearOpen`]) — le préfixe ne s'allonge que par son
//!   premier exercice ouvert ;
//! - **création** ([`create`]) : refusée si un exercice postérieur à la date de
//!   début demandée est clôturé ([`DbError::LaterFiscalYearClosed`]) ;
//! - **réouverture** ([`reopen`]) : garde LIFO (Story 14-2) — le préfixe ne
//!   raccourcit que par son dernier exercice.
//!
//! ⚠️ **Portée** : I est vrai de tout état obtenu **par ces trois transitions à
//! partir d'un état sain**. Il ne l'est pas des installations qui portent déjà
//! l'état fautif — données d'une version antérieure, restauration d'une
//! sauvegarde (`admin::full_import`, qui accepte une sauvegarde fautive) — ni
//! d'un état écrit hors de [`close`] / [`reopen`] (SQL direct, future
//! transition qui écrirait `fiscal_years.status` : la preuve tomberait). Ces
//! états ne repassent par aucune transition et ne peuvent que se résorber
//! (clôture du plus ancien ouvert, réouvertures LIFO). Tout consommateur de
//! l'invariant doit **tolérer** l'état hérité ou l'écrire comme limite.
//! [`create_for_seed`] et [`create_if_absent_in_tx`] ne peuvent pas produire
//! l'état fautif (une société neuve, un seul exercice ; ou aucun exercice
//! préexistant) et ne portent pas la garde.
//!
//! ⚠️ **Angle mort assumé — la restauration en vol** : `admin::full_import` ne
//! se sérialise qu'avec les autres imports (verrou `_kesh_version`), pas avec
//! la clôture ni les écrivains — cas préexistant de toute écriture en vol
//! pendant une restauration. Un écrivain dont la vue précède une restauration
//! peut lire, par le filet ci-dessous, la table `fiscal_years` d'avant, alors
//! que son verrou porte sur la ligne restaurée.
//!
//! ## Story 15-12b — le filet sous un bilan clos, pour l'état hérité
//!
//! L'état hérité est **toléré** sans être réparé d'office : aucune écriture ne
//! se crée ni ne se supprime dans un exercice suivi d'un exercice clos
//! ([`DbError::LaterFiscalYearClosed`], aux deux points de passage
//! `journal_entries::create_in_tx_inner` et `journal_entries::delete_in_tx`),
//! et l'écran des exercices le signale avec la marche à suivre — clôturer
//! l'exercice ouvert le plus ancien, puis les suivants ; sinon rouvrir les
//! exercices clos en commençant par le plus récent (LIFO).
//!
//! **Pourquoi la création d'écriture lit sans verrou** ([`find_later_closed`]) :
//! (α) l'invariant I est vrai de tout état validé obtenu depuis un état sain ;
//! (β) l'écrivain tient le verrou de **son** exercice, lu ouvert, jusqu'à son
//! `COMMIT` — et la clôture d'un postérieur attend ses antérieurs ouverts. Sous
//! (α) et (β), aucun postérieur clos n'apparaît pendant l'écriture si l'état
//! était sain ; s'il était hérité, il ne peut que se résorber, et une vue
//! ancienne ne produit qu'un refus de trop. ⚠️ La preuve tombe si une
//! transition écrit `fiscal_years.status` hors de [`close`] / [`reopen`].
//!
//! **La vue est figée AVANT le verrou, et la preuve en tient compte.** Sous
//! REPEATABLE READ, des lectures ordinaires précèdent le `FOR UPDATE` de
//! l'exercice dans `create_in_tx_inner` (postabilité, projets, verrou de
//! période) : [`find_later_closed`] lit donc une vue **antérieure** à l'attente
//! de ce verrou — le piège que `docs/MULTI-TENANT-SCOPING-PATTERNS.md` décrit
//! pour le `PUT`. Sans conséquence ici : une vue ancienne ne manque un
//! postérieur clos que s'il a été clos **après** elle, alors que N est relu
//! ouvert sous verrou (lecture courante) ; or [`close`] verrouille un à un tous
//! ses antérieurs (étape (b')), dont N, et refuse de clore tant que N est
//! ouvert — cela n'arrive pas depuis un état sain. Dans l'état hérité, les
//! postérieurs clos ne font que se résorber : la vue ancienne rend au pire un
//! refus de trop, jamais une acceptation de trop. *(Revue de code P1 de la
//! Story 15-12b, B-2.)*
//!
//! ## Story 3.7 — Lock ordering & audit
//!
//! Les fns mutatrices [`create`], [`update_name`], [`close`], [`reopen`] ouvrent
//! leur propre transaction interne et auditent via `audit_log::insert_in_tx`.
//! Ces fonctions mutatrices ne verrouillent que `fiscal_years` (et l'audit).
//!
//! **Ordre des verrous** (Story 15-12a, C119) :
//! - **la clôture** acquiert ses exercices antérieurs connus **un par un, par
//!   clé primaire, dans l'ordre chronologique — ordre fixé par le code**, puis
//!   l'exercice, puis relit les antérieurs ouverts sous verrou (étapes (a)-(e)
//!   du doc-comment de [`close`]) ;
//! - **la réouverture, la garde 15-8a (`journal_entries::update` /
//!   `delete_in_tx`) et la création** prennent leur exercice (ou leurs
//!   pré-contrôles) puis **parcourent** les postérieurs
//!   (`FIND_LATER_CLOSED_SQL`), dans l'ordre du **plan** — ascendant sous l'index
//!   `uq_fiscal_years_company_start_date`, constaté par `EXPLAIN` (descriptif,
//!   Story 15-12a T0) ;
//! - [`find_open_covering_date`] parcourt un intervalle dans l'ordre du plan :
//!   convention de fréquence.
//!
//! ⛔ Ce n'est **pas** « l'ordre ascendant de toutes les acquisitions » : un
//! `ORDER BY` fixe le résultat d'un parcours, pas l'ordre de ses verrous. Les
//! flux qui verrouillent l'exercice d'une **origine** puis cherchent
//! l'exercice **du jour** — la contre-passation
//! (`journal_entries::reverse_in_tx_inner`) et les quatre annulations qui la
//! portent — prennent l'ordre inverse : leurs cycles avec la clôture **et avec
//! la création** existent, et se résolvent par le **rejeu** des deux côtés (les
//! cinq routes de ces flux et `create_fiscal_year` / `close_fiscal_year` sont
//! rejouées ; Story 15-5e1, Pattern 5 : l'ordre réduit la fréquence, le rejeu
//! est la défense). Deux flux **non rejoués** gardent un cycle possible,
//! écrits au registre des routes (`audit_route_registry.rs`, point (iv)) : le
//! renommage ([`update_name`]) avec la clôture (il tient l'exercice puis son
//! homonyme) — rare, et sans enjeu ; et la **réouverture** ([`reopen`]) avec la
//! contre-passation d'une écriture d'un exercice postérieur : la réouverture
//! tient Z puis parcourt les postérieurs, la contre-passation tient son origine
//! Q > Z puis parcourt depuis le premier exercice, donc demande Z — si la
//! réouverture est la victime, l'administrateur reçoit un 500 et recommence
//! (préexistant à la Story 15-12a, qui ne le change pas).
//!
//! [`find_open_covering_date`], en revanche, verrouille l'exercice **au sein
//! d'une transaction métier** qui prend d'autres verrous (validation d'une
//! facture, règlements, rapprochements, écritures…) : l'ordre de chaque flux
//! est à son doc-comment (pour la validation, celui de
//! `invoices::validate_invoice`), et la place de l'exercice n'y est qu'une
//! convention de fréquence — la défense contre l'interblocage est le rejeu
//! (Story 15-5e1).
//!
//! Le pré-check `find_overlapping` + `find_by_name` (FOR UPDATE) au sein
//! de `create` distingue les deux UNIQUE constraints existantes
//! (`uq_fiscal_years_company_name` et `uq_fiscal_years_company_start_date`)
//! et couvre le cas d'overlap d'intervalles fermés non détecté par les
//! contraintes DB.

use chrono::NaiveDate;
use serde_json::json;
use sqlx::mysql::MySqlPool;

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::{FiscalYear, FiscalYearStatus, NewFiscalYear, RateKind};
use crate::errors::{DbError, map_db_error};
use crate::repositories::MAX_LIST_LIMIT;
use crate::repositories::audit_log;
use crate::repositories::exchange_rates;
use crate::repositories::fx_revaluation;

const FIND_BY_ID_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years WHERE id = ?";

// Story 3.7 P3-M3 : list_by_company trié `start_date DESC` (le plus récent en
// tête), cohérent avec l'AC #1 de la page UI.
const LIST_BY_COMPANY_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years WHERE company_id = ? ORDER BY start_date DESC LIMIT ?";

/// Verrou d'un exercice **par clé primaire, scopé à la société** — texte unique
/// de [`update_name`], [`reopen`] et de l'étape (c) de [`close`] (Story 15-12a,
/// extrait des deux copies qui existaient).
///
/// ⚠️ Les tests de concurrence de la Story 15-12a reconnaissent l'étape (c) de
/// la clôture à ce texte (`attendre_une_requete_en_cours`, motifs
/// `"SELECT id, company_id"`, `"WHERE id = "`, `"FOR UPDATE"`) : sa liste de
/// colonnes l'oppose à [`LOCK_EARLIER_BY_ID_SQL`]. La changer, c'est changer
/// leurs motifs.
const LOCK_IN_COMPANY_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years WHERE id = ? AND company_id = ? FOR UPDATE";

/// Étape (b) de [`close`] et de `fx_revaluation::post` : les exercices
/// **antérieurs**, **tous statuts**, sans verrou, dans l'ordre chronologique
/// (Story 15-12a, C119) — lus sur le pool, **avant** `begin` (Story 37-5).
const LIST_EARLIER_SQL: &str = "SELECT id FROM fiscal_years \
     WHERE company_id = ? AND start_date < ? ORDER BY start_date ASC";

/// Étape (b') de [`close`] : verrou d'un antérieur **par clé primaire** — la
/// boucle Rust qui l'exécute fixe l'ordre des verrous, que l'optimiseur ne
/// choisit plus (C119). Liste de colonnes réduite à `id` : c'est ce qui
/// l'oppose, dans les motifs des tests, à [`LOCK_IN_COMPANY_SQL`].
const LOCK_EARLIER_BY_ID_SQL: &str =
    "SELECT id FROM fiscal_years WHERE id = ? AND company_id = ? FOR UPDATE";

/// Le **plus ancien** exercice antérieur **ouvert** — texte **sans verrou**,
/// partagé par l'étape (d) de [`close`] (qui y ajoute `FOR UPDATE`, par
/// [`earlier_open_locking_sql`]) et par [`find_earliest_earlier_open`] (lecture
/// ordinaire du contrôle K1 de la préparation de clôture, Story 29-1a, #232) :
/// un seul texte, jamais deux requêtes qui finiraient par diverger (C-29-1-18).
const EARLIER_OPEN_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years \
     WHERE company_id = ? AND start_date < ? AND status = 'Open' \
     ORDER BY start_date ASC LIMIT 1";

/// Étape (d) de [`close`] : [`EARLIER_OPEN_SQL`] en lecture **verrouillante** —
/// donc sur l'état validé le plus récent, non sur la vue fixée à l'étape (a).
/// C'est elle qui rend le verdict [`DbError::EarlierFiscalYearOpen`]. **Seule
/// source** du texte verrouillant : `close` l'exécute, et le test T-a15 la
/// compare à l'ancienne constante — il voit donc ce que `close` exécute.
///
/// ⚠️ Rend, octet pour octet, le texte qu'exécutait `close` avant la Story
/// 29-1a, qui porte aussi le `ORDER BY start_date ASC` … `FOR UPDATE` que les
/// tests de la Story 15-8a attendent pour [`FIND_LATER_CLOSED_SQL`] : aucune
/// clôture ne tourne pendant leurs attentes (vérifié, Story 15-12a T0).
fn earlier_open_locking_sql() -> String {
    format!("{EARLIER_OPEN_SQL} FOR UPDATE")
}

/// Le premier exercice de la société qui **commence après** une date — texte
/// sans verrou de [`find_next_after`].
const NEXT_AFTER_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years \
     WHERE company_id = ? AND start_date > ? \
     ORDER BY start_date ASC LIMIT 1";

// --- Story 3.7 — clés Invariant namespacées (Pass 2 HP2-M4) ---

/// Pré-check `create` a détecté un chevauchement avec un exercice existant.
pub const FY_OVERLAP_KEY: &str = "fiscal_year:overlap";

/// Pré-check `create` ou `update_name` a détecté un nom déjà utilisé sur la
/// même company (autre row).
pub const FY_NAME_DUPLICATE_KEY: &str = "fiscal_year:name-duplicate";

/// `update_name` a reçu un nom vide (après trim).
pub const FY_NAME_EMPTY_KEY: &str = "fiscal_year:name-empty";

/// `create` ou `update_name` a reçu un nom dépassant `FY_NAME_MAX_LEN`
/// caractères (longueur de la colonne DB `VARCHAR(50)`). Story 3.7 Code
/// Review Pass 1 F3 — pré-validé applicativement pour renvoyer un 400
/// `VALIDATION_ERROR` au lieu d'un 500 `DataTooLong`.
pub const FY_NAME_TOO_LONG_KEY: &str = "fiscal_year:name-too-long";

/// Longueur maximale du nom d'un exercice (colonne DB `name VARCHAR(50)`).
pub const FY_NAME_MAX_LEN: usize = 50;

// --- Story 14-2 — clés Invariant namespacées pour `reopen` (décision D7) ---
//
// `reopen` émet ses conflits métier via `DbError::Invariant(<KEY>)` plutôt que
// via le générique `DbError::IllegalStateTransition` : ce dernier a un `Display`
// **log-only** (`kesh-api/errors.rs`, message figé « Transition d'état interdite »),
// donc deux `IllegalStateTransition("…")` distincts produiraient le **même**
// message client. Le mapper `map_reopen_error` (route) re-mappe chaque clé vers
// un `AppError::IllegalState(t(...))` (409) à **message distinct localisé**.

/// `reopen` a reçu un exercice déjà `Open` (désambiguïsé **avant** la garde LIFO).
pub const FY_REOPEN_ALREADY_OPEN_KEY: &str = "fiscal_year:reopen-already-open";

/// `reopen` est bloqué par la garde LIFO : un exercice de `start_date`
/// strictement postérieure est encore `Closed` (il faut le rouvrir d'abord).
pub const FY_REOPEN_LIFO_BLOCKED_KEY: &str = "fiscal_year:reopen-lifo-blocked";

/// Garde-fou défensif : l'`UPDATE` de `reopen` n'a affecté aucune ligne et le
/// re-SELECT trouve un statut hors schéma (ne devrait jamais survenir sous
/// REPEATABLE READ / `FOR UPDATE`). Retombe vers le mapping global (500).
pub const FY_REOPEN_UNEXPECTED_KEY: &str = "fiscal_year:reopen-unexpected";

/// Longueur maximale du motif de réouverture (décision D4, miroir exact de
/// `PAUSE_NOTE_MAX = 500` de `dunning_reminders.rs`). Le motif vit dans
/// `audit_log.details_json` (rétention 10 ans, sans purge) — cette borne évite
/// qu'un motif de plusieurs Mo grossisse le journal d'audit.
pub const REOPEN_MOTIF_MAX: usize = 500;

// --- Story 14-4 — clés Invariant namespacées pour l'écriture d'ouverture ---
//
// Émises par `journal_entries::create_opening_entry` (bilan d'ouverture, D5) :
// même pattern D7 que `reopen` — `DbError::Invariant(<KEY>)` re-mappé côté
// route par `map_opening_balances_error`, jamais le générique
// `IllegalStateTransition` (Display log-only).

/// `create_opening_entry` a trouvé le premier exercice `Closed` (re-check sous
/// le `FOR UPDATE` — le pré-check handler hors-lock émet le même outcome,
/// finding P3-AA-2).
pub const FY_OPENING_FIRST_YEAR_CLOSED_KEY: &str = "fiscal_year:opening-first-year-closed";

/// `create_opening_entry` a trouvé une company non-vierge
/// (`journal_entries::count_by_company > 0` sous le lock) : l'écriture
/// d'ouverture n'est autorisée que si la company n'a AUCUNE écriture, dans
/// AUCUN exercice (garde double-ouverture, finding P3-BH3-1).
pub const FY_OPENING_ALREADY_HAS_ENTRIES_KEY: &str = "fiscal_year:opening-already-has-entries";

/// `create_opening_entry` a lu, **sous verrou**, une ligne visant un compte de
/// produits ou de charges (`Revenue` / `Expense`) : un bilan d'ouverture ne
/// touche que des comptes de bilan (Story 53-3, #513). Émise après les gardes
/// « société vierge » et de statut, avant le contrôle des comptes de
/// `create_in_tx` ; re-mappée par `map_opening_balances_error` en
/// `error-opening-balances-non-balance-account`.
pub const FY_OPENING_NON_BALANCE_ACCOUNT_KEY: &str = "fiscal_year:opening-non-balance-account";

/// Construit le snapshot JSON utilisé par les entrées d'audit log.
fn snapshot_json(fy: &FiscalYear) -> serde_json::Value {
    json!({
        "id": fy.id,
        "companyId": fy.company_id,
        "name": fy.name,
        "startDate": fy.start_date,
        "endDate": fy.end_date,
        "status": fy.status.as_str(),
        "multiCurrency": fy.multi_currency,
        "openingRateKind": fy.opening_rate_kind.as_str(),
        "closingRateKind": fy.closing_rate_kind.as_str(),
        "createdAt": fy.created_at,
        "updatedAt": fy.updated_at,
    })
}

/// Construit l'entrée d'audit log à partir d'un snapshot direct ou d'un
/// wrapper `{before, after}`.
fn build_audit_entry(
    acteur: Acteur,
    action: &str,
    entity_id: i64,
    details: serde_json::Value,
) -> NewAuditLogEntry {
    NewAuditLogEntry::par(acteur, action, "fiscal_year", entity_id, Some(details))
}

// --- Création ---

/// Crée un nouvel exercice comptable avec audit log.
///
/// Algorithme (Story 3.7 Pass 1 H-5 + H-6) :
/// 1. `tx = pool.begin()`, puis lecture de `companies.multi_currency_enabled`
///    `LOCK IN SHARE MODE` (Story 37-1 : ordre « `companies` → exercices »)
///    → `DbError::NotFound` si la société n'existe pas
/// 2. `find_overlapping FOR UPDATE` → `Invariant(FY_OVERLAP_KEY)` si chevauchement
/// 3. `find_by_name FOR UPDATE` → `Invariant(FY_NAME_DUPLICATE_KEY)` si nom déjà pris
/// 4. **Garde de l'invariant I** (Story 15-12a, #543) : [`find_later_closed_in_tx`]
///    (lecture verrouillante) → `DbError::LaterFiscalYearClosed` nommant le plus
///    proche exercice **postérieur clos** — un exercice ne se crée pas avant un
///    exercice clôturé. Après les pré-contrôles : un chevauchement parle d'abord.
///    **Puis, dans une société multi-devises** (Story 37-1, D-CR7-2) : le plus
///    proche exercice postérieur **mono-devise** refuse la création →
///    `DbError::LaterFiscalYearMonoCurrency`.
/// 5. INSERT … SELECT … FROM companies : l'exercice prend le mode de la société
///    et le genre d'ouverture de son précédent ([`NEW_FY_DERIVED_COLUMNS`])
/// 6. INSERT audit_log avec snapshot direct
/// 7. COMMIT
///
/// Le verrou de l'étape 4 est éprouvé par le test 13 b3 de la Story 15-12a
/// (voir le commentaire au site). Interblocages possibles avec une clôture
/// concurrente (mesuré, Story 15-12a T0 : quand un exercice antérieur existe) et avec une contre-passation ou une
/// annulation d'une écriture postérieure : la route appelle cette fonction dans
/// `retry_on_deadlock("fiscal_years::create", …)` (transaction unique, sûre à
/// relancer).
///
/// Les contraintes DB (`uq_fiscal_years_company_name`,
/// `uq_fiscal_years_company_start_date`, `chk_fiscal_years_dates`) restent
/// un filet de sécurité : sous race extrême, elles renvoient
/// `UniqueConstraintViolation` ou `CheckConstraintViolation` que le caller
/// remappe en messages génériques.
pub async fn create(
    pool: &MySqlPool,
    acteur: Acteur,
    new: NewFiscalYear,
) -> Result<FiscalYear, DbError> {
    // Story 3.7 Code Review Pass 1 F3 — pré-validation applicative de la
    // longueur du nom (VARCHAR(50) en DB) pour renvoyer un message
    // `VALIDATION_ERROR` au lieu d'un 500 `Data too long for column`.
    if new.name.chars().count() > FY_NAME_MAX_LEN {
        return Err(DbError::Invariant(FY_NAME_TOO_LONG_KEY.to_string()));
    }

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Story 37-1 (AC-3 bis, D-CR7-2) : le mode de la société, lu en partage EN
    // TÊTE de transaction, avant les verrous d'exercice des pré-contrôles
    // (ordre « companies → exercices », celui de l'activation). L'`INSERT …
    // SELECT … FROM companies` relit la même ligne, tenue jusqu'au COMMIT :
    // même valeur. Société inexistante → `NotFound`.
    let multi_currency: bool = match sqlx::query_scalar(
        "SELECT multi_currency_enabled FROM companies WHERE id = ? LOCK IN SHARE MODE",
    )
    .bind(new.company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?
    {
        Some(m) => m,
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
    };

    // Pré-check 1 : overlap d'intervalles fermés.
    if find_overlapping(&mut tx, new.company_id, new.start_date, new.end_date)
        .await?
        .is_some()
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_OVERLAP_KEY.to_string()));
    }

    // Pré-check 2 : nom déjà utilisé sur cette company.
    if find_by_name(&mut tx, new.company_id, &new.name)
        .await?
        .is_some()
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_NAME_DUPLICATE_KEY.to_string()));
    }

    // Garde de l'invariant I (Story 15-12a) : aucun exercice clôturé après
    // celui qu'on crée. Lecture verrouillante : elle tient les postérieurs
    // qu'elle parcourt jusqu'au COMMIT, si bien qu'une clôture concurrente d'un
    // postérieur attend la création (puis la voit en relecture (d)) ou
    // interbloque avec elle (et la route rejoue). Ce que prouve chaque test
    // (revue P1, A1) : le 13 b3 (`close_waits_for_a_creation_whose_guard_holds_
    // the_later_year`) prouve CE verrou — il rougit si on le retire ; les
    // 13 b1 / b2 prouvent la propriété « jamais X ouvert sous Y clos » contre une
    // clôture déjà en cours, mais la création y bute dès `find_overlapping`
    // (verrou de borne de son parcours, dépendant du plan) et lit ensuite Y clos
    // ici : ils tueraient le retrait de la garde, non son seul verrou.
    if let Some(later) = find_later_closed_in_tx(&mut tx, new.company_id, new.start_date).await? {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::LaterFiscalYearClosed {
            fiscal_year_id: later.id,
            fiscal_year_name: later.name,
        });
    }

    // Story 37-1 (D-CR7-2) : dans une société multi-devises, aucun exercice ne
    // se crée avant un exercice mono-devise (clos à l'activation, peut-être
    // rouvert). Après la garde de l'invariant I : un exercice clos parle
    // d'abord. Lecture simple suffisante : sous le partage de `companies`, la
    // société ne change pas de mode, et le mode d'un exercice existant ne
    // change plus.
    if multi_currency {
        let later_mono: Option<(i64, String)> = sqlx::query_as(FIND_LATER_MONO_CURRENCY_SQL)
            .bind(new.company_id)
            .bind(new.start_date)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
        if let Some((fiscal_year_id, fiscal_year_name)) = later_mono {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::LaterFiscalYearMonoCurrency {
                fiscal_year_id,
                fiscal_year_name,
            });
        }
    }

    let id = insert_fiscal_year_in_tx(&mut tx, &new).await?;

    let fy = fetch_fiscal_year_in_tx(&mut tx, id).await?;

    // Story 37-2 (AC-3 bis) : un exercice multi-devises reçoit la copie des
    // cours déjà récupérés de ses unités utiles, pour les devises des comptes
    // de la société, dans cette transaction (la société est déjà tenue en
    // partage, en tête). Le nombre copié va au détail de l'audit (`copied`).
    let mut details = snapshot_json(&fy);
    if fy.multi_currency {
        let units = kesh_core::exchange_rates::unites_utiles_exercice(&fy.exercice_devises());
        let copied =
            exchange_rates::copy_fetched_in_tx(&mut tx, fy.company_id, &units, None).await?;
        details["copied"] = json!(copied);
    }

    // Audit log : snapshot direct (1 état).
    audit_log::insert_in_tx(
        &mut tx,
        build_audit_entry(acteur, "fiscal_year.created", fy.id, details),
    )
    .await?;

    tx.commit().await.map_err(map_db_error)?;
    Ok(fy)
}

/// Variante de `create` pour le seed démo : pas d'entrée `fiscal_year.created`,
/// pas de `user_id`.
///
/// Story 3.7 T1.8, amendée par la Story 15-7b1 — cette fonction n'écrit pas
/// d'entrée d'audit propre : **la démonstration est tracée par sa synthèse**
/// (`installation.demo_seeded`, qui porte `fiscal_year_id`), écrite dans la
/// dernière transaction de `seed_demo`, pas par fait de domaine. *(La
/// comparaison d'origine avec `bulk_create_from_chart` ne tient plus :
/// l'onboarding de production trace le chargement du plan, Story 15-7a2.)* La
/// tx interne fait toujours les pré-checks d'overlap et de nom pour respecter
/// les UNIQUE constraints même en seed.
///
/// **Sans la garde de l'invariant I** (Story 15-12a) : le seed crée un seul
/// exercice dans une société neuve (`kesh-seed`), il ne peut pas produire un
/// exercice ouvert antérieur à un exercice clos.
pub async fn create_for_seed(pool: &MySqlPool, new: NewFiscalYear) -> Result<FiscalYear, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    if find_overlapping(&mut tx, new.company_id, new.start_date, new.end_date)
        .await?
        .is_some()
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_OVERLAP_KEY.to_string()));
    }

    if find_by_name(&mut tx, new.company_id, &new.name)
        .await?
        .is_some()
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_NAME_DUPLICATE_KEY.to_string()));
    }

    let id = insert_fiscal_year_in_tx(&mut tx, &new).await?;
    let fy = fetch_fiscal_year_in_tx(&mut tx, id).await?;

    tx.commit().await.map_err(map_db_error)?;
    Ok(fy)
}

/// Crée un fiscal_year dans la transaction du caller **uniquement si aucun
/// exercice n'existe déjà pour cette company**.
///
/// Story 3.7 Pass 1 H-4 + Pass 2 HP2-H1 — utilisé par
/// `routes/onboarding::finalize` pour auto-créer un exercice à la fin du
/// flow Path B sans risque TOCTOU.
///
/// L'INSERT atomique `INSERT … SELECT … FROM dual WHERE NOT EXISTS` exécuté
/// dans la même transaction que la sous-requête garantit qu'aucun doublon
/// n'est créé sous finalize concurrent.
///
/// - Si `rows_affected == 1` → INSERT effectif → audit log inséré → `Some(fy)`.
/// - Si `rows_affected == 0` → un fiscal_year existait déjà → idempotent → `None`.
///
/// Le helper EST responsable de l'audit log (cohérent avec la décision story 3.5).
///
/// **Sans la garde de l'invariant I** (Story 15-12a) : n'insère que si la société
/// n'a **aucun** exercice — il n'y a donc aucun exercice clos après lui.
pub async fn create_if_absent_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    acteur: Acteur,
    new: NewFiscalYear,
) -> Result<Option<FiscalYear>, DbError> {
    // Pass 2 HP2-H1 : `FROM dual` requis pour portabilité MariaDB.
    //
    // Story 3.7 Code Review Pass 1 F1 — sous MariaDB REPEATABLE READ, deux
    // finalize concurrents peuvent tous deux passer le `WHERE NOT EXISTS`
    // (chaque tx voit le même snapshot pré-INSERT). Le second commit frappe
    // alors `uq_fiscal_years_company_name` ou `uq_fiscal_years_company_start_date`
    // → on catch ces UniqueConstraintViolation pour rester idempotent
    // (`Ok(None)` au lieu de remonter une 500 au client).
    //
    // Story 37-1 (AC-3 bis) : `FROM companies c` au lieu de `FROM dual` — le
    // mode de la société et le genre d'ouverture viennent du fragment partagé
    // des trois chemins de création ([`NEW_FY_DERIVED_COLUMNS`] ; sans aucun
    // exercice, le genre d'ouverture est toujours `day`). La transaction de
    // l'assistant tient déjà `companies` `FOR UPDATE`.
    let sql = format!(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status, \
             multi_currency, opening_rate_kind) \
         SELECT c.id, ?, ?, ?, 'Open', {NEW_FY_DERIVED_COLUMNS} FROM companies c \
         WHERE c.id = ? AND NOT EXISTS (SELECT 1 FROM fiscal_years WHERE company_id = ?)"
    );
    let rows_affected = match sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(&new.name)
        .bind(new.start_date)
        .bind(new.end_date)
        .bind(new.start_date)
        .bind(new.company_id)
        .bind(new.company_id)
        .execute(&mut **tx)
        .await
    {
        Ok(result) => result.rows_affected(),
        Err(err) => match map_db_error(err) {
            // Code Review Pass 2 G2 — log explicite quand le catch fire pour
            // observabilité. Aujourd'hui les 2 UNIQUE constraints du schéma
            // (`uq_fiscal_years_company_name`, `uq_fiscal_years_company_start_date`)
            // sont toutes deux scopées `(company_id, ...)` — l'idempotence est
            // sémantiquement correcte. Si une 3e UNIQUE est ajoutée plus tard,
            // ce warn permet de détecter le silence en prod.
            DbError::UniqueConstraintViolation(msg) => {
                tracing::warn!(
                    company_id = new.company_id,
                    name = %new.name,
                    constraint_msg = %msg,
                    "create_if_absent_in_tx: UniqueConstraintViolation silenced as idempotent — \
                     verify constraint matches uq_fiscal_years_company_*"
                );
                return Ok(None);
            }
            other => return Err(other),
        },
    };

    if rows_affected == 0 {
        return Ok(None);
    }

    // Le INSERT a réussi : retrouver l'id par (company_id, name) — name est
    // unique par company.
    let id: i64 =
        sqlx::query_scalar("SELECT id FROM fiscal_years WHERE company_id = ? AND name = ?")
            .bind(new.company_id)
            .bind(&new.name)
            .fetch_one(&mut **tx)
            .await
            .map_err(map_db_error)?;

    let fy = sqlx::query_as::<_, FiscalYear>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_db_error)?;

    audit_log::insert_in_tx(
        tx,
        build_audit_entry(acteur, "fiscal_year.created", fy.id, snapshot_json(&fy)),
    )
    .await?;

    Ok(Some(fy))
}

/// Renomme un exercice (le seul champ mutable). Audit log avec wrapper
/// `{before, after}`.
///
/// Story 3.7 Pass 1 H-7 — pas d'optimistic version (pas de colonne `version`
/// sur `fiscal_years` en v0.1). Le SELECT FOR UPDATE fige le before-snapshot
/// dans la même transaction que l'UPDATE.
///
/// Renommage **autorisé sur exercices Closed** (Pass 1 M-3) — le CO art.
/// 957-964 protège l'intégrité des montants/dates, pas un libellé descriptif.
///
/// Story 3.7 Code Review Pass 1 F2 — `company_id` ajouté à la signature et
/// au SQL `WHERE` pour défense en profondeur multi-tenant. Le handler reste
/// censé pré-vérifier via `find_by_id_in_company` (404 anti-énumération),
/// mais le repo lui-même refuse désormais toute mutation cross-tenant.
pub async fn update_name(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    new_name: String,
) -> Result<FiscalYear, DbError> {
    let trimmed_name = new_name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err(DbError::Invariant(FY_NAME_EMPTY_KEY.to_string()));
    }
    // Story 3.7 Code Review Pass 1 F3 — pré-validation longueur (VARCHAR(50)).
    if trimmed_name.chars().count() > FY_NAME_MAX_LEN {
        return Err(DbError::Invariant(FY_NAME_TOO_LONG_KEY.to_string()));
    }

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // SELECT FOR UPDATE scopé `(id, company_id)` — fige le before-snapshot
    // ET empêche toute mutation cross-tenant si le pre-check du handler est
    // contourné (Code Review Pass 1 F2).
    let before_opt = sqlx::query_as::<_, FiscalYear>(LOCK_IN_COMPANY_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let before = match before_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(fy) => fy,
    };

    // Pré-check duplicate name (autre row même company) pour distinguer cette
    // erreur de l'overlap. On exclut la row courante (renommer en son propre
    // nom = no-op autorisé).
    let conflict_opt: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM fiscal_years \
         WHERE company_id = ? AND name = ? AND id <> ? \
         FOR UPDATE",
    )
    .bind(company_id)
    .bind(&trimmed_name)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?;

    if conflict_opt.is_some() {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_NAME_DUPLICATE_KEY.to_string()));
    }

    sqlx::query("UPDATE fiscal_years SET name = ? WHERE id = ? AND company_id = ?")
        .bind(&trimmed_name)
        .bind(id)
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let after = fetch_fiscal_year_in_tx(&mut tx, id).await?;

    let audit_details = json!({
        "before": snapshot_json(&before),
        "after": snapshot_json(&after),
    });
    audit_log::insert_in_tx(
        &mut tx,
        build_audit_entry(acteur, "fiscal_year.updated", id, audit_details),
    )
    .await?;

    tx.commit().await.map_err(map_db_error)?;
    Ok(after)
}

// --- Story 37-2 — genres d'ouverture et de clôture (AC-5, U4) ---

/// L'exercice **suivant** d'un exercice — celui de la société qui commence le
/// lendemain de sa fin (`start_date = end_date + 1 jour` : un exercice séparé
/// par un trou n'est pas « suivant », comme en 37-1 AC-3 bis) —, lu
/// `FOR UPDATE`. Modèle : [`NEXT_AFTER_SQL`], sans verrou.
const NEXT_ADJACENT_LOCK_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years WHERE company_id = ? AND start_date = ? FOR UPDATE";

/// Ce que [`update_rate_kinds_in_tx`] a fait à l'exercice suivant (U4).
#[derive(Debug, Clone)]
pub struct NextOpeningUpdate {
    /// L'exercice suivant avant.
    pub before: FiscalYear,
    /// L'exercice suivant après (identique à `before` s'il n'est pas touché).
    pub after: FiscalYear,
    /// Vrai si son genre d'ouverture a pris le genre de clôture réglé ; faux
    /// s'il est clos (`reason: "closed"`).
    pub applied: bool,
}

/// Résultat de [`update_rate_kinds_in_tx`], pour l'audit et la réponse de
/// l'appelant.
#[derive(Debug, Clone)]
pub struct RateKindsUpdate {
    /// L'exercice réglé avant.
    pub before: FiscalYear,
    /// L'exercice réglé après.
    pub after: FiscalYear,
    /// L'exercice suivant, quand le genre de clôture change, qu'il existe et
    /// que l'appelant demande de l'y appliquer ; `None` sinon.
    pub next: Option<NextOpeningUpdate>,
    /// Lignes de cours copiées sur les unités neuves (AC-3 bis).
    pub copied: u64,
}

impl RateKindsUpdate {
    /// Faux pour un no-op (mêmes genres) : rien n'est écrit, aucun audit.
    pub fn changed(&self) -> bool {
        self.before.opening_rate_kind != self.after.opening_rate_kind
            || self.before.closing_rate_kind != self.after.closing_rate_kind
    }
}

/// Règle les genres d'ouverture et de clôture d'un exercice
/// (`PUT /api/v1/fiscal-years/{id}/rate-kinds`, Story 37-2 AC-5), dans la
/// transaction de l'appelant, qui écrit l'audit et la rejoue sur
/// interblocage.
///
/// Verrous, dans l'ordre : l'exercice `FOR UPDATE` (portée société), puis —
/// seulement si le genre de clôture change et que `apply_to_next_opening` est
/// vrai — l'exercice suivant `FOR UPDATE` (ordre chronologique, celui des
/// autres routes d'exercice), puis `companies` en partage par la clé
/// étrangère de la copie. Refus, relus sous le verrou : exercice absent ou
/// d'une autre société → [`DbError::NotFound`] ; exercice mono-devise →
/// [`DbError::MultiCurrencyDisabled`] (`fiscal_year_id`) ; exercice clos →
/// [`DbError::FiscalYearClosed`]. Mêmes genres → rien d'écrit
/// ([`RateKindsUpdate::changed`] faux).
///
/// Exercice suivant (U4) : ouvert, son genre d'ouverture prend le genre de
/// clôture réglé (son mode n'est pas relu) ; clos, il n'est pas touché
/// (`applied` faux). Aucune écriture comptable n'est modifiée. Les unités
/// **neuves** des deux exercices reçoivent la copie des cours déjà récupérés
/// ([`exchange_rates::copy_fetched_in_tx`], insertion seule).
pub async fn update_rate_kinds_in_tx(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
    opening: RateKind,
    closing: RateKind,
    apply_to_next_opening: bool,
) -> Result<RateKindsUpdate, DbError> {
    let before = sqlx::query_as::<_, FiscalYear>(LOCK_IN_COMPANY_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
    if !before.multi_currency {
        return Err(DbError::MultiCurrencyDisabled {
            fiscal_year_id: Some(id),
        });
    }
    if before.status == FiscalYearStatus::Closed {
        return Err(DbError::FiscalYearClosed);
    }
    if before.opening_rate_kind == opening && before.closing_rate_kind == closing {
        return Ok(RateKindsUpdate {
            after: before.clone(),
            before,
            next: None,
            copied: 0,
        });
    }

    let next_before = if closing != before.closing_rate_kind && apply_to_next_opening {
        match before.end_date.succ_opt() {
            Some(lendemain) => sqlx::query_as::<_, FiscalYear>(NEXT_ADJACENT_LOCK_SQL)
                .bind(company_id)
                .bind(lendemain)
                .fetch_optional(&mut *conn)
                .await
                .map_err(map_db_error)?,
            None => None,
        }
    } else {
        None
    };

    sqlx::query(
        "UPDATE fiscal_years SET opening_rate_kind = ?, closing_rate_kind = ? \
         WHERE id = ? AND company_id = ?",
    )
    .bind(opening.as_str())
    .bind(closing.as_str())
    .bind(id)
    .bind(company_id)
    .execute(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let after = sqlx::query_as::<_, FiscalYear>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_one(&mut *conn)
        .await
        .map_err(map_db_error)?;

    let mut neuves = unites_neuves(&before, &after);
    let next = match next_before {
        None => None,
        Some(nb) if nb.status == FiscalYearStatus::Closed => Some(NextOpeningUpdate {
            after: nb.clone(),
            before: nb,
            applied: false,
        }),
        Some(nb) => {
            sqlx::query("UPDATE fiscal_years SET opening_rate_kind = ? WHERE id = ?")
                .bind(closing.as_str())
                .bind(nb.id)
                .execute(&mut *conn)
                .await
                .map_err(map_db_error)?;
            let na = sqlx::query_as::<_, FiscalYear>(FIND_BY_ID_SQL)
                .bind(nb.id)
                .fetch_one(&mut *conn)
                .await
                .map_err(map_db_error)?;
            if na.multi_currency {
                neuves.extend(unites_neuves(&nb, &na));
            }
            Some(NextOpeningUpdate {
                before: nb,
                after: na,
                applied: true,
            })
        }
    };

    let units: Vec<_> = neuves.into_iter().collect();
    let copied = exchange_rates::copy_fetched_in_tx(conn, company_id, &units, None).await?;
    Ok(RateKindsUpdate {
        before,
        after,
        next,
        copied,
    })
}

/// Les unités de cours utiles de `after` qui ne l'étaient pas de `before`
/// (le même exercice, avant et après un changement de genre).
fn unites_neuves(
    before: &FiscalYear,
    after: &FiscalYear,
) -> std::collections::BTreeSet<kesh_core::exchange_rates::RateUnit> {
    use kesh_core::exchange_rates::unites_utiles_exercice;
    let avant: std::collections::BTreeSet<_> = unites_utiles_exercice(&before.exercice_devises())
        .into_iter()
        .collect();
    unites_utiles_exercice(&after.exercice_devises())
        .into_iter()
        .filter(|u| !avant.contains(u))
        .collect()
}

/// Retrouve un exercice par son id (sans scope multi-tenant).
///
/// Conservé pour compatibilité avec les call sites internes au crate
/// (ex. `kesh-seed` qui n'a pas de notion de current_user). Les routes API
/// doivent utiliser [`find_by_id_in_company`] pour le scope multi-tenant.
pub async fn find_by_id(pool: &MySqlPool, id: i64) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(map_db_error)
}

/// Retrouve un exercice par id **scopé à une company** (Story 3.7 Pass 1 H-3).
///
/// Pattern multi-tenant Anti-Pattern 4 fix : query scopée directement au lieu
/// du fetch-then-check côté handler.
///
/// Retourne `None` si l'exercice n'existe pas OU appartient à une autre
/// company (réponse 404 anti-énumération côté handler).
pub async fn find_by_id_in_company(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(
        "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
         FROM fiscal_years WHERE id = ? AND company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// Retourne l'exercice (ouvert OU clos) qui couvre une date donnée pour
/// une company, ou `None` si aucun exercice ne correspond.
///
/// **Lock-free** : cette fonction est utilisée comme pré-check côté
/// route handler pour distinguer les erreurs `NO_FISCAL_YEAR` et
/// `FISCAL_YEAR_CLOSED`. Le vrai lock contre les clôtures concurrentes
/// est repris dans `journal_entries::create` via `SELECT ... FOR UPDATE`.
///
/// Code Review Pass 1 F14 — ordre déterministe : si plusieurs exercices
/// couvrent la même date (cas anormal — bypass DB ou dette historique),
/// on priorise `Open` puis `start_date` le plus récent. Sous les UNIQUE
/// constraints actuelles ce cas ne peut survenir mais l'ordre déterministe
/// est une défense en profondeur cheap.
pub async fn find_covering_date(
    pool: &MySqlPool,
    company_id: i64,
    date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(
        "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
         FROM fiscal_years \
         WHERE company_id = ? AND start_date <= ? AND end_date >= ? \
         ORDER BY status DESC, start_date DESC \
         LIMIT 1",
    )
    .bind(company_id)
    .bind(date)
    .bind(date)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// L'exercice qui couvre `date`, **quel que soit son statut**, dans une
/// transaction fournie (Story 25-2-b-1, #440).
///
/// ⚠️ Distincte de [`find_open_covering_date`], qui filtre `status = 'Open'` :
/// la garde du numéro compare **deux exercices couvrants** pour savoir si une
/// date reste dans le sien, et un exercice **clos** en est un. Filtrer sur
/// l'ouverture ferait refuser un déplacement de date à l'intérieur d'un exercice
/// clos pour la mauvaise raison — et dirait « mauvais exercice » là où il
/// faudrait dire « exercice clos ».
///
/// Lecture **non verrouillante** : elle ne décide d'aucune écriture sur
/// `fiscal_years`, et prendre un `FOR UPDATE` ici inverserait l'ordre des
/// verrous de `invoices::update`, qui tient déjà la facture.
pub async fn find_covering_date_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(
        "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
         FROM fiscal_years \
         WHERE company_id = ? AND start_date <= ? AND end_date >= ? \
         LIMIT 1",
    )
    .bind(company_id)
    .bind(date)
    .bind(date)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Exercice **ouvert** couvrant une date — requête partagée par
/// [`find_open_covering_date`] (verrouillante) et [`has_open_covering_date`]
/// (lecture seule), pour que les deux ne divergent jamais.
const OPEN_COVERING_DATE_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years \
     WHERE company_id = ? AND start_date <= ? AND end_date >= ? AND status = 'Open' \
     LIMIT 1";

/// Retourne l'exercice **ouvert** qui couvre une date donnée, avec lock
/// `SELECT ... FOR UPDATE` — utilisé dans une transaction multi-étapes
/// (ex. `invoices::validate_invoice` Story 5.2) pour empêcher une
/// clôture concurrente entre le check et la fin de la transaction.
///
/// Distinct de [`find_covering_date`] : (a) filtre `status = 'Open'`
/// (ignorent les exercices clos), (b) prend un `Transaction` au lieu
/// d'un `Pool` (doit s'exécuter dans la transaction métier du caller),
/// (c) applique `FOR UPDATE` sur la row trouvée.
///
/// Place du verrou : la place de l'exercice dans l'ordre d'un flux est une
/// **convention de fréquence** (Pattern 5, « Global Lock Order » ; l'ordre de
/// la validation est au doc-comment canonique de `invoices::validate_invoice`) :
/// elle réduit les interblocages, elle ne les exclut pas — des flux prennent
/// l'exercice avant la sentinelle et les projets, d'autres après. La défense
/// est le **rejeu** des routes qui écrivent au journal (Story 15-5e1 ;
/// enveloppes de [`crate::retry`]).
pub async fn find_open_covering_date(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(sqlx::AssertSqlSafe(format!(
        "{OPEN_COVERING_DATE_SQL} FOR UPDATE"
    )))
    .bind(company_id)
    .bind(date)
    .bind(date)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Un exercice **ouvert** couvre-t-il cette date ? **Sans verrou** — pour une
/// lecture qui annonce à l'écran ce que l'écriture refuserait (Story 25-3-a-1).
///
/// ⚠️ Ne sert **qu'à la lecture** : une écriture passe par
/// [`find_open_covering_date`], dont le `FOR UPDATE` sérialise avec une
/// clôture concurrente. Même prédicat, par construction (`OPEN_COVERING_DATE_SQL`).
pub async fn has_open_covering_date<'e, E>(
    executor: E,
    company_id: i64,
    date: NaiveDate,
) -> Result<bool, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    Ok(sqlx::query_as::<_, FiscalYear>(OPEN_COVERING_DATE_SQL)
        .bind(company_id)
        .bind(date)
        .bind(date)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)?
        .is_some())
}

/// Retourne le premier exercice de la company qui chevauche l'intervalle
/// `[start_date, end_date]` (intervalles fermés), ou `None`.
///
/// Story 3.7 Pass 1 H-6 — couvre les cas non détectés par les UNIQUE
/// constraints DB (ex. exercice Jan-Dec 2027 + tentative Jul 2027-Jun 2028 :
/// `start_date` différents mais intervalles chevauchants).
///
/// Doit être appelé dans une transaction caller — applique `FOR UPDATE`
/// pour empêcher une création concurrente entre le check et l'INSERT.
///
/// **Algèbre du chevauchement** (Code Review Pass 1 F4) : deux intervalles
/// fermés `[E.start, E.end]` (existant) et `[N.start, N.end]` (nouveau)
/// se chevauchent ssi `E.start <= N.end ∧ E.end >= N.start`. Les binds
/// ci-dessous appliquent cette formule — l'ordre `(end_date, start_date)`
/// est délibéré et NE doit PAS être réordonné pour suivre l'ordre des
/// paramètres de la fonction sous peine de casser la détection.
pub async fn find_overlapping(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(
        "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
         FROM fiscal_years \
         WHERE company_id = ? AND start_date <= ? AND end_date >= ? \
         LIMIT 1 FOR UPDATE",
    )
    .bind(company_id)
    // start_date <= ?  → bind end_date du nouvel exercice (E.start <= N.end)
    .bind(end_date)
    // end_date   >= ?  → bind start_date du nouvel exercice (E.end >= N.start)
    .bind(start_date)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Retourne le premier exercice **clos** de la company dont la `start_date`
/// est **strictement postérieure** à `start_date`, ou `None` (Story 14-2, D3).
///
/// Sert la garde LIFO de [`reopen`] : on ne rouvre un exercice que si aucun
/// exercice plus récent n'est encore `Closed` (imposer un ordre de réouverture
/// « du plus récent clos vers l'ancien »). `ORDER BY start_date ASC LIMIT 1`
/// retourne **le plus proche postérieur clos** — celui que le frontend nomme
/// dans son tooltip (alignement client/serveur, finding P3-F4).
///
/// Doit être appelé dans la transaction du caller ; applique `FOR UPDATE` pour
/// se sérialiser avec une clôture/réouverture concurrente (comme
/// [`find_overlapping`]).
///
/// **Hypothèse de verrouillage** (finding P1-M6) : le filtre `status = 'Closed'`
/// n'est **pas** indexé (seul `uq_fiscal_years_company_start_date
/// (company_id, start_date)` l'est). Le `FOR UPDATE` s'appuie donc sur le
/// **next-key locking** InnoDB du range scan `start_date > ?` pour verrouiller
/// le gap et empêcher une clôture concurrente d'un exercice postérieur de se
/// glisser après le check. L'hypothèse vaut sous le plan par l'index
/// `uq_fiscal_years_company_start_date`, constaté par `EXPLAIN` (descriptif,
/// Story 15-12a T0, une et plusieurs sociétés). Ce qui l'éprouve aujourd'hui :
/// pour la garde de [`create`], le test 13 b3 de la Story 15-12a
/// (`close_waits_for_a_creation_whose_guard_holds_the_later_year` — sous un plan
/// quelconque, le parcours tient le postérieur ouvert qu'il lit) ; pour la
/// modification et la suppression, les tests de concurrence de la Story 15-8a
/// (`journal_entries_modification.rs`, modification et suppression contre une
/// clôture en cours d'un exercice postérieur — transition simulée par SQL).
/// L'ancien test de course `reopen`/`close` a été remplacé par la Story 15-12a
/// (test 13 a, qui éprouve la relecture verrouillante de la clôture, non cette
/// hypothèse-ci).
///
/// Appelée par [`reopen`] (garde LIFO), [`create`] (garde de l'invariant I,
/// Story 15-12a) et `journal_entries::update` / `delete_in_tx` (garde 15-8a ;
/// pour `delete_in_tx`, sur tous ses chemins — dévalidation comprise — depuis la
/// Story 15-12b). La **création** d'écriture lit, elle, sans verrou
/// ([`find_later_closed`]) : raison au doc-comment du module.
pub async fn find_later_closed_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    start_date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(sqlx::AssertSqlSafe(format!(
        "{FIND_LATER_CLOSED_SQL} FOR UPDATE"
    )))
    .bind(company_id)
    .bind(start_date)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Le `SELECT` du plus proche exercice postérieur clos, partagé par
/// [`find_later_closed_in_tx`] (qui y ajoute `FOR UPDATE`) et
/// [`find_later_closed`] (lecture ordinaire) — un seul texte, jamais deux
/// requêtes écrites à la main qui finiraient par diverger (Story 15-8a, C-15-8-24).
///
/// ⚠️ Les tests de concurrence de la Story 15-8a reconnaissent la requête
/// verrouillante à son texte (`attendre_une_requete_en_cours`, motifs
/// `ORDER BY start_date ASC` et `FOR UPDATE`) : le changer, c'est changer leurs
/// motifs. Depuis la Story 15-12a, le texte verrouillant de l'étape (d) de
/// [`close`] ([`earlier_open_locking_sql`]) porte aussi ce texte ; les attentes de la 15-8a restent sans ambiguïté tant qu'aucune
/// clôture ne tourne pendant elles (vérifié en T0 ; sinon, passer au motif
/// `"start_date > "`).
const FIND_LATER_CLOSED_SQL: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years \
     WHERE company_id = ? AND start_date > ? AND status = 'Closed' \
     ORDER BY start_date ASC LIMIT 1";

/// Le plus proche exercice **postérieur mono-devise** d'une société (Story
/// 37-1, D-CR7-2) : `(id, name)`. Requête propre, distincte de
/// [`FIND_LATER_CLOSED_SQL`] (partagé par d'autres appelants, et reconnu à son
/// texte par des tests de concurrence) ; lecture simple, sans `FOR UPDATE`
/// (voir [`create`]).
const FIND_LATER_MONO_CURRENCY_SQL: &str = "SELECT id, name FROM fiscal_years \
     WHERE company_id = ? AND start_date > ? AND multi_currency = FALSE \
     ORDER BY start_date LIMIT 1";

/// Variante **non verrouillante** de [`find_later_closed_in_tx`]. Quatre
/// appelants :
///
/// - le motif d'écran de `GET /journal-entries/{id}` (Story 15-8a, D8) — « un
///   exercice postérieur est clos » —, lu sans verrou sur une connexion qui
///   enchaîne d'autres lectures (d'où `&mut MySqlConnection` plutôt qu'un
///   `Executor` pris par valeur) ; la modification, elle, relit sous verrou ;
/// - **le filet de la création d'écriture** (`journal_entries::create_in_tx_inner`,
///   Story 15-12b, #543), dans la transaction de l'écrivain.
///   Sans verrou **par choix** (C89, C100) : la preuve est au doc-comment du
///   module — un verrou n'y ajouterait aucune garantie, et poserait des verrous
///   d'intervalle sur `fiscal_years` dans les dix-neuf routes qui créent une
///   écriture ;
/// - la **règle des périodes du lettrage** : le mode `Manual` des primitives
///   (`letterings::lock_fiscal_years_of_group`, étape (c), Story 15-1a-i) et
///   [`super::letterings::open_period_rule`] (Story 15-1a2-0), sans verrou.
pub async fn find_later_closed(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    start_date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(FIND_LATER_CLOSED_SQL)
        .bind(company_id)
        .bind(start_date)
        .fetch_optional(conn)
        .await
        .map_err(map_db_error)
}

/// Le **plus ancien** exercice ouvert de la société qui commence avant
/// `start_date`, **sans verrou** — le contrôle K1 de la préparation de clôture
/// (Story 29-1a, #232, `closing_checks`). Même texte que l'étape (d) de
/// [`close`], moins le `FOR UPDATE` ([`EARLIER_OPEN_SQL`]) : l'écran annonce ce
/// que la clôture refuserait, la clôture reste l'autorité.
pub async fn find_earliest_earlier_open<'e, E>(
    executor: E,
    company_id: i64,
    start_date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, FiscalYear>(EARLIER_OPEN_SQL)
        .bind(company_id)
        .bind(start_date)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)
}

/// Le **premier** exercice de la société dont `start_date > end_date` — tous
/// statuts, **sans verrou** ([`NEXT_AFTER_SQL`], `ORDER BY start_date ASC LIMIT
/// 1`). Le contrôle K7 de la préparation de clôture (Story 29-1a, #232) et
/// l'étape (4) de la contre-passation au début de l'exercice suivant (Story
/// 29-1b) l'appellent tous deux (C-29-1-18). Le `status` rendu est celui de la
/// vue de l'appelant : un chemin d'écriture le confirme sous verrou.
pub async fn find_next_after<'e, E>(
    executor: E,
    company_id: i64,
    end_date: NaiveDate,
) -> Result<Option<FiscalYear>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, FiscalYear>(NEXT_AFTER_SQL)
        .bind(company_id)
        .bind(end_date)
        .fetch_optional(executor)
        .await
        .map_err(map_db_error)
}

/// Retourne l'exercice qui porte ce nom dans la company, ou `None`.
///
/// Story 3.7 Pass 1 H-5 — distingue le cas « nom déjà utilisé » du cas
/// « overlap » avant l'INSERT, pour fournir un message i18n précis.
pub async fn find_by_name(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    name: &str,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(
        "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
         FROM fiscal_years \
         WHERE company_id = ? AND name = ? \
         LIMIT 1 FOR UPDATE",
    )
    .bind(company_id)
    .bind(name)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)
}

/// Retourne le **premier exercice** de la company (le plus ancien par
/// `start_date`), ou `None` si la company n'a aucun exercice.
///
/// Story 14-4 (bilan d'ouverture) : l'écriture d'ouverture est datée au
/// `start_date` de cet exercice. Ne PAS dériver le premier exercice de
/// [`list_by_company`] (tri **DESC**, le plus récent en tête — Piège 8).
///
/// Tie-break `id ASC` (P1-L-3) : déterminisme défensif si deux exercices
/// partageaient une même `start_date`. État inatteignable sous la contrainte
/// `uq_fiscal_years_company_start_date UNIQUE (company_id, start_date)` — le
/// tie-break est une défense en profondeur cheap, pas un chemin exerçable.
pub async fn find_first_by_company(
    pool: &MySqlPool,
    company_id: i64,
) -> Result<Option<FiscalYear>, DbError> {
    sqlx::query_as::<_, FiscalYear>(
        "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
         FROM fiscal_years WHERE company_id = ? \
         ORDER BY start_date ASC, id ASC LIMIT 1",
    )
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)
}

/// Liste les exercices d'une company, **triés par date de début décroissante**
/// (le plus récent en tête). Story 3.7 Pass 2 HP2-M8.
///
/// Limité à `MAX_LIST_LIMIT` exercices. Une entreprise a typiquement moins
/// de 100 exercices sur toute sa durée de vie, donc la limite n'est pas
/// atteignable en pratique mais garantit une borne défensive contre les OOM.
pub async fn list_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<FiscalYear>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, FiscalYear>(LIST_BY_COMPANY_SQL)
        .bind(company_id)
        .bind(MAX_LIST_LIMIT)
        .fetch_all(executor)
        .await
        .map_err(map_db_error)
}

/// Étape (b) de [`close`] et de `fx_revaluation::post` : les identifiants des
/// exercices de la société qui commencent **avant** `start_date`, tous statuts,
/// dans l'ordre chronologique — **lecture ordinaire sur le pool**, à faire
/// **avant** `begin` (Story 37-5) : dans la transaction, elle fixerait
/// l'instantané avant les verrous.
pub async fn list_earlier_ids(
    pool: &MySqlPool,
    company_id: i64,
    start_date: NaiveDate,
) -> Result<Vec<i64>, DbError> {
    sqlx::query_scalar(LIST_EARLIER_SQL)
        .bind(company_id)
        .bind(start_date)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)
}

/// L'exercice verrouillé par [`lock_with_earlier_in_tx`], et le plus ancien
/// antérieur ouvert relu sous verrou.
#[derive(Debug, Clone)]
pub struct LockedFiscalYear {
    /// L'exercice, lu `FOR UPDATE` (étape (c)).
    pub target: FiscalYear,
    /// Le plus ancien exercice antérieur **ouvert**, relu en lecture
    /// verrouillante (étape (d)) ; `None` s'il n'y en a pas.
    pub earliest_open: Option<FiscalYear>,
}

/// Étapes (b') à (d) de [`close`], partagées avec `fx_revaluation::post`
/// (Story 37-5, DRY : un texte copié divergerait) : chaque antérieur de
/// `earlier` verrouillé par clé primaire, un par un, dans l'ordre reçu
/// (`LOCK_EARLIER_BY_ID_SQL`), puis l'exercice `FOR UPDATE`
/// (`LOCK_IN_COMPANY_SQL`), puis la relecture **verrouillante** du plus ancien
/// antérieur ouvert (`earlier_open_locking_sql()`).
///
/// Aucune lecture ordinaire : l'instantané de la transaction ne naît pas ici.
/// Rend `None` si l'exercice n'existe pas dans la société. Ne juge rien : à
/// l'appelant de refuser l'exercice clos ou l'antérieur ouvert, chacun selon
/// son code. Ne touche pas à la transaction en cas d'erreur.
pub async fn lock_with_earlier_in_tx(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
    earlier: &[i64],
) -> Result<Option<LockedFiscalYear>, DbError> {
    // (b') Chacun verrouillé, un par un, dans cet ordre — l'ordre des verrous est
    // celui de cette boucle. Un exercice disparu entre-temps est ignoré.
    for earlier_id in earlier {
        let _: Option<i64> = sqlx::query_scalar(LOCK_EARLIER_BY_ID_SQL)
            .bind(earlier_id)
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?;
    }

    // (c) L'exercice lui-même, par clé primaire.
    let Some(target) = sqlx::query_as::<_, FiscalYear>(LOCK_IN_COMPANY_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?
    else {
        return Ok(None);
    };

    // (d) Relecture verrouillante : le plus ancien antérieur ouvert, sur l'état
    // validé le plus récent.
    let earliest_open =
        sqlx::query_as::<_, FiscalYear>(sqlx::AssertSqlSafe(earlier_open_locking_sql()))
            .bind(company_id)
            .bind(target.start_date)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?;
    Ok(Some(LockedFiscalYear {
        target,
        earliest_open,
    }))
}

/// Clôture un exercice (`Open` → `Closed`) avec audit log — **dans l'ordre** :
/// refusée tant qu'un exercice antérieur de la société est ouvert (Story 15-12a,
/// #543 ; invariant I, doc du module).
///
/// La réouverture d'un exercice clos est possible depuis la Story 14-2 (via
/// [`reopen`], Admin + motif + audit) ; `close` reste un verrou Comptable+ sans
/// motif. Re-clore un exercice déjà clos = erreur d'idempotence.
///
/// Story 3.7 Code Review Pass 1 F2 — `company_id` scope toutes les requêtes :
/// une clôture cross-tenant est rejetée en `NotFound`.
///
/// # Étapes, et l'ordre des verrous (Story 15-12a, C119)
///
/// - **(a)** lecture **non verrouillante** de Y entier, **sur le pool, avant
///   `begin`** ([`find_by_id_in_company`]) — `start_date` est immuable (aucun
///   `UPDATE` ne l'écrit) ; absente → `NotFound`. Depuis la Story 37-5 (CR-8),
///   (a) et (b) ne sont plus dans la transaction : une lecture ordinaire y
///   fixerait l'instantané **avant** les verrous, et la relecture des soldes de
///   l'étape (d-bis) verrait l'état d'avant une écriture commitée pendant
///   l'attente ;
/// - **(b)** liste des exercices **antérieurs**, **tous statuts**, sans verrou,
///   sur le pool ([`list_earlier_ids`], `LIST_EARLIER_SQL`, `ORDER BY
///   start_date ASC`) — un antérieur clos dans la vue peut être en cours de
///   réouverture ; puis, **seulement** si Y est multi-devises, la requête
///   `EXISTS` de K9 et, si elle trouve un compte, les cours par défaut des
///   devises de ces comptes (`fx_revaluation::resolve_default_rates`) — aucun
///   cours ne se lit sous verrou ;
/// - **(b')** **chacun verrouillé, un par un, dans cet ordre**, par clé primaire
///   (`LOCK_EARLIER_BY_ID_SQL`), dans une boucle Rust : l'ordre des verrous est
///   fixé par le code, non par le plan de l'optimiseur. Un exercice listé puis
///   disparu (`onboarding::reset`) est ignoré : la relecture (d) fait foi ;
/// - **(c)** verrou de Y par clé primaire (`LOCK_IN_COMPANY_SQL`) — Y disparu
///   depuis (a) → `NotFound` ; Y clos → « déjà clos »
///   (`IllegalStateTransition`) ;
/// - **(d)** **relecture verrouillante** du plus ancien antérieur ouvert
///   (`earlier_open_locking_sql()`) : lecture verrouillante, donc sur l'état
///   **validé le plus récent**, non sur la vue fixée en (a). C'est elle qui rend
///   le verdict [`DbError::EarlierFiscalYearOpen`] — l'invariant I en dépend,
///   quel que soit le plan ;
/// - **(d-bis)** (Story 37-5, K9) — genre de clôture relu sur la ligne
///   verrouillée de Y : changé depuis (a) → [`DbError::OptimisticLockConflict`] ;
///   puis, **si la ligne verrouillée est multi-devises**, les lignes de la
///   réévaluation (`fx_revaluation::lines_for_fiscal_year`, la fonction de
///   l'aperçu et de K9), comptes et soldes lus **après les verrous**, aux cours
///   résolus en (b) : un écart non nul, ou une devise sans cours sur un compte à
///   solde non nul → [`DbError::ForeignAccountsNotRevalued`] (échec fermé : un
///   compte en devise apparu après (b) n'a pas de cours résolu, et refuse) ; un
///   calcul hors bornes → [`DbError::FxRevaluationValueOutOfRange`] ;
/// - **(e)** `UPDATE`, audit `fiscal_year.closed`, `COMMIT`.
///
/// **Pourquoi un par un** : une lecture verrouillante par intervalle
/// (`… ORDER BY start_date ASC FOR UPDATE`) ne fixe que l'ordre de son
/// **résultat** ; InnoDB verrouille dans l'ordre du **parcours**, que choisit
/// l'optimiseur (index `uq_fiscal_years_company_start_date`, l'autre index
/// préfixé par `company_id`, ou la clé primaire suivie d'un `filesort`). L'ordre
/// des `id` diverge de celui des dates dès qu'un exercice antérieur est créé
/// après un postérieur.
///
/// **Ce que cette forme perd, et ce qui le rend** :
/// - les verrous de clé suivante d'un parcours : un exercice antérieur à Y
///   **créé** après la vue de (a) — un fantôme — n'est ni listé en (b) ni
///   verrouillé en (b'). La relecture (d) le voit (état validé) — non éprouvé
///   par un test : aucun montage simple ne force une création validée entre (a)
///   et (c), la session qui arrête la clôture tenant un exercice que la
///   création parcourt aussi (revue P1, B-2). Et une
///   telle création ne peut plus se valider une fois Y tenu par (c) : sa garde
///   [`find_later_closed_in_tx`] examine Y et l'attend — sauf si un exercice
///   clos s'interpose, auquel cas elle est refusée de toute façon. Dans les
///   tests, la création bute même plus tôt, dans `find_overlapping`, dont le
///   parcours s'arrête sur Y (13 b1) ou sur M (13 b2). Réciproquement, une
///   création dont la garde a passé **tient** Y : la clôture l'attend en (c) et
///   la voit en (d) (13 b3, qui prouve le verrou de la garde) ;
/// - un coût : (b') tient en écriture **tous** les antérieurs, clos ou non,
///   jusqu'au `COMMIT` ; l'insertion d'une ligne de journal dans l'un d'eux
///   (verrou partagé de clé étrangère sur l'exercice parent) attend la clôture
///   (revue P1, B-6). Une clôture est brève et rare : accepté ;
/// - une requête par exercice antérieur (quelques-unes par société) ;
/// - (d) reste un parcours d'intervalle, dont les acquisitions **nouvelles**
///   (les fantômes, et sous un autre plan d'autres lignes de la société)
///   dépendent du plan : un cycle qui y naîtrait est absorbé par le rejeu.
///
/// **Pourquoi cet ordre** : la clôture acquiert ses antérieurs **avant** Y.
/// Verrouiller Y d'abord l'exposerait au cycle avec une réouverture de Y-1 (qui
/// tient Y-1 puis demande les postérieurs). `reopen` est rejouée depuis la Story
/// 33-1a : cet ordre reste, pour éviter le cycle plutôt que d'en dépendre.
///
/// ⚠️ **Ce n'est pas l'ordre de tous les flux** : la contre-passation et les
/// quatre annulations tiennent l'exercice d'une origine, puis parcourent depuis
/// le premier exercice pour trouver celui du jour. Cycle possible avec la
/// clôture quel que soit le plan (mesuré en T0 : la victime est la clôture) —
/// résolu par le **rejeu** des deux côtés : la route appelle cette fonction
/// dans `retry_on_deadlock("fiscal_years::close", …)` (au plus trois
/// tentatives ; un dépassement du délai d'attente, `1205`, n'est pas rejoué).
///
/// Retourne :
/// - `DbError::NotFound` si l'exercice n'existe pas dans cette company ;
/// - `DbError::IllegalStateTransition` s'il est déjà clos (prime sur la garde :
///   l'état de l'exercice lui-même parle d'abord, même dans un état hérité) ;
/// - `DbError::EarlierFiscalYearOpen` si un exercice antérieur est ouvert — le
///   **plus ancien**, qu'il faut clôturer d'abord ;
/// - `DbError::OptimisticLockConflict` si le genre de clôture a changé depuis
///   la lecture (a) (Story 37-5, (d-bis)) ;
/// - `DbError::ForeignAccountsNotRevalued` si un compte de bilan en devise n'est
///   pas réévalué au cours par défaut (Story 37-5, contrôle K9) ;
/// - `DbError::FxRevaluationValueOutOfRange` si le calcul de K9 sort des bornes.
///
/// La signature ne change pas avec la Story 37-5 : la clôture lit l'exercice et
/// résout les cours **elle-même**, si bien qu'aucun appelant ne peut
/// contourner K9 en oubliant de les passer.
pub async fn close(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
) -> Result<FiscalYear, DbError> {
    // (a) L'exercice entier, sans verrou, sur le pool (avant `begin`).
    let Some(before) = find_by_id_in_company(pool, company_id, id).await? else {
        return Err(DbError::NotFound);
    };

    // (b) Les antérieurs, tous statuts, sans verrou, dans l'ordre chronologique ;
    // puis les cours par défaut de K9 — exercice multi-devises seulement.
    let earlier = list_earlier_ids(pool, company_id, before.start_date).await?;
    let rates = if before.multi_currency {
        let mut conn = pool.acquire().await.map_err(map_db_error)?;
        fx_revaluation::default_rates_for_candidates(&mut conn, company_id, &before).await?
    } else {
        Default::default()
    };

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // (b') à (d) — la fonction partagée avec `fx_revaluation::post`.
    let Some(locked) = lock_with_earlier_in_tx(&mut tx, company_id, id, &earlier).await? else {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::NotFound);
    };
    let target = locked.target;
    if target.status == FiscalYearStatus::Closed {
        tx.rollback().await.map_err(map_db_error)?;
        // Story 14-2 (D6) : re-clore un exercice déjà clos reste une erreur
        // d'idempotence. Le `Display` (log-only) n'atteint jamais le client.
        return Err(DbError::IllegalStateTransition(format!(
            "fiscal_year {id} déjà clos (re-clôture no-op)"
        )));
    }
    if let Some(open) = locked.earliest_open {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::EarlierFiscalYearOpen {
            fiscal_year_id: open.id,
            fiscal_year_name: open.name,
        });
    }

    // (d-bis) Story 37-5 — genre de clôture inchangé, puis K9 sur la ligne
    // verrouillée : comptes et soldes lus après les verrous.
    if target.closing_rate_kind != before.closing_rate_kind {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::OptimisticLockConflict);
    }
    if target.multi_currency {
        let lines =
            match fx_revaluation::lines_for_fiscal_year(&mut tx, company_id, &target, &rates).await
            {
                Ok(lines) => lines,
                Err(e) => {
                    tx.rollback().await.map_err(map_db_error)?;
                    return Err(e);
                }
            };
        if let Some(e) = lines
            .iter()
            .find_map(fx_revaluation::RevaluationLine::out_of_range)
        {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(e);
        }
        let not_revalued = fx_revaluation::not_revalued(&lines);
        if not_revalued.count > 0 {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::ForeignAccountsNotRevalued(not_revalued));
        }
    }

    // (e) La transition.
    let rows_affected = sqlx::query(
        "UPDATE fiscal_years SET status = 'Closed' \
         WHERE id = ? AND company_id = ? AND status = 'Open'",
    )
    .bind(id)
    .bind(company_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();
    if rows_affected == 0 {
        // Défensif : Y est tenu par (c) et lu ouvert ; seul un trigger
        // inattendu ou une isolation plus faible mènerait ici.
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(format!(
            "fiscal_year {id} est Open mais l'UPDATE n'a affecté aucune ligne \
             (race condition ou trigger inattendu)"
        )));
    }

    let fy = fetch_fiscal_year_in_tx(&mut tx, id).await?;

    audit_log::insert_in_tx(
        &mut tx,
        build_audit_entry(acteur, "fiscal_year.closed", fy.id, snapshot_json(&fy)),
    )
    .await?;

    tx.commit().await.map_err(map_db_error)?;
    Ok(fy)
}

/// Rouvre un exercice clôturé (`Closed` → `Open`) avec audit log tracé du motif
/// (Story 14-2, décision D2 — calquée sur [`update_name`], PAS sur [`close`]).
///
/// Modèle « verrou réversible tracé » : la clôture reste un verrou, mais un
/// **administrateur** peut le lever avec un **motif obligatoire** (validé au
/// handler, D4) et une **trace d'audit** (`fiscal_year.reopened`). L'exercice
/// rouvert redevient éditable (les gardes de `journal_entries` lisent le statut
/// vivant → l'édition se ré-active « gratuitement », sans toucher ce module).
///
/// Algorithme :
/// 1. `tx = pool.begin()`
/// 2. `SELECT … WHERE id=? AND company_id=? FOR UPDATE` → `before` (fige le
///    snapshot ET refuse les mutations cross-tenant ; `None` → `NotFound`).
/// 3. **Désambiguïsation « déjà ouvert » AVANT la garde LIFO** (finding P1-M4) :
///    `before.status == Open` → `Invariant(FY_REOPEN_ALREADY_OPEN_KEY)` (évite
///    d'attribuer à tort ce cas au message LIFO et une query LIFO superflue).
/// 4. **Garde LIFO** (D3) : [`find_later_closed_in_tx`] → si un exercice
///    postérieur est encore `Closed` → `Invariant(FY_REOPEN_LIFO_BLOCKED_KEY)`.
/// 5. `UPDATE … SET status='Open' WHERE id=? AND company_id=? AND status='Closed'`.
/// 6. `rows_affected == 0` (course : statut changé après le `before`) → re-SELECT :
///    `Open` → `ALREADY_OPEN` ; `None` → `NotFound` ; sinon `UNEXPECTED` (défensif).
/// 7. `after = fetch` → audit `fiscal_year.reopened` `{before, after, motif}` → `commit`.
///
/// Le motif est écrit **tel quel** dans `audit_log.details_json` (décision D1 :
/// aucune colonne dédiée, aucune migration). Sa validation (non vide, ≤
/// [`REOPEN_MOTIF_MAX`]) est faite **au handler** (D4 : caller de production
/// unique = la route Admin).
///
/// Verrou : `reopen` ne touche que `fiscal_years` (+ insert `audit_log`) — table
/// isolée, aucune chaîne cross-table (doc module). Le `FOR UPDATE` sérialise avec
/// une clôture/édition concurrente.
///
/// Les conflits métier sont émis en `DbError::Invariant(<KEY>)` namespacés (D7,
/// re-mappés en 409 à message distinct par `map_reopen_error` côté route) —
/// **jamais** en `IllegalStateTransition` (dont le `Display` est log-only).
pub async fn reopen(
    pool: &MySqlPool,
    acteur: Acteur,
    company_id: i64,
    id: i64,
    motif: String,
) -> Result<FiscalYear, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // SELECT FOR UPDATE scopé `(id, company_id)` — fige le before-snapshot ET
    // empêche toute mutation cross-tenant si le pré-check du handler est
    // contourné (miroir `update_name`).
    let before_opt = sqlx::query_as::<_, FiscalYear>(LOCK_IN_COMPANY_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?;

    let before = match before_opt {
        None => {
            tx.rollback().await.map_err(map_db_error)?;
            return Err(DbError::NotFound);
        }
        Some(fy) => fy,
    };

    // (P1-M4) Désambiguïsation « déjà ouvert » AVANT la garde LIFO : évite
    // d'attribuer ce cas au message LIFO et court-circuite une query superflue.
    if before.status == FiscalYearStatus::Open {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_REOPEN_ALREADY_OPEN_KEY.to_string()));
    }

    // (D3) Garde LIFO : refuser la réouverture si un exercice postérieur est
    // encore clos (imposer un ordre « du plus récent clos vers l'ancien »).
    if find_later_closed_in_tx(&mut tx, company_id, before.start_date)
        .await?
        .is_some()
    {
        tx.rollback().await.map_err(map_db_error)?;
        return Err(DbError::Invariant(FY_REOPEN_LIFO_BLOCKED_KEY.to_string()));
    }

    let rows_affected = sqlx::query(
        "UPDATE fiscal_years SET status = 'Open' \
         WHERE id = ? AND company_id = ? AND status = 'Closed'",
    )
    .bind(id)
    .bind(company_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?
    .rows_affected();

    if rows_affected == 0 {
        // Course : le statut a changé entre le `before` (Closed) et l'UPDATE.
        // Re-SELECT pour désambiguïser (le `before` == Closed a déjà été vu).
        let current: Option<(String,)> =
            sqlx::query_as("SELECT status FROM fiscal_years WHERE id = ? AND company_id = ?")
                .bind(id)
                .bind(company_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(map_db_error)?;
        tx.rollback().await.map_err(map_db_error)?;
        return match current {
            None => Err(DbError::NotFound),
            Some((status,)) if status == "Open" => {
                Err(DbError::Invariant(FY_REOPEN_ALREADY_OPEN_KEY.to_string()))
            }
            // Défensif : sous REPEATABLE READ / `FOR UPDATE` cette branche ne
            // devrait jamais survenir. Retombe vers un 500 via le mapping global.
            Some(_) => Err(DbError::Invariant(FY_REOPEN_UNEXPECTED_KEY.to_string())),
        };
    }

    let after = fetch_fiscal_year_in_tx(&mut tx, id).await?;

    let audit_details = json!({
        "before": snapshot_json(&before),
        "after": snapshot_json(&after),
        "motif": motif,
    });
    audit_log::insert_in_tx(
        &mut tx,
        build_audit_entry(acteur, "fiscal_year.reopened", id, audit_details),
    )
    .await?;

    tx.commit().await.map_err(map_db_error)?;
    Ok(after)
}

// --- Helpers privés ---

/// Les deux colonnes **dérivées** d'un exercice créé (Story 37-1, AC-3 bis),
/// fragment de liste de `SELECT` partagé par les trois chemins de création
/// ([`create`] et [`create_for_seed`] par [`insert_fiscal_year_in_tx`],
/// [`create_if_absent_in_tx`]) — à placer dans un `INSERT … SELECT … FROM
/// companies c`, sous les colonnes `(multi_currency, opening_rate_kind)` :
///
/// - `multi_currency` ← `companies.multi_currency_enabled`, lu **dans la
///   transaction qui insère** ;
/// - `opening_rate_kind` ← le genre de **clôture** de l'exercice de la société
///   qui finit la veille de `start_date`, `'day'` sinon (premier exercice, ou
///   exercice précédé d'un trou). `closing_rate_kind` prend le défaut de la
///   colonne (`'day'`).
///
/// ⚠️ Porte **un** paramètre : la `start_date` de l'exercice créé. Sous
/// REPEATABLE READ, InnoDB pose des verrous **partagés** sur les lignes que lit
/// l'`INSERT … SELECT` — la ligne `companies` et l'exercice précédent.
const NEW_FY_DERIVED_COLUMNS: &str = "c.multi_currency_enabled, \
     COALESCE((SELECT p.closing_rate_kind FROM fiscal_years p \
               WHERE p.company_id = c.id AND p.end_date = ? - INTERVAL 1 DAY), 'day')";

/// `INSERT … SELECT … FROM companies` d'un exercice (`create`,
/// `create_for_seed`) : mode et genre d'ouverture par
/// [`NEW_FY_DERIVED_COLUMNS`]. Une société inexistante n'insère rien →
/// `DbError::NotFound`.
async fn insert_fiscal_year_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    new: &NewFiscalYear,
) -> Result<i64, DbError> {
    let sql = format!(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, \
             multi_currency, opening_rate_kind) \
         SELECT c.id, ?, ?, ?, {NEW_FY_DERIVED_COLUMNS} FROM companies c WHERE c.id = ?"
    );
    let result = sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(&new.name)
        .bind(new.start_date)
        .bind(new.end_date)
        .bind(new.start_date)
        .bind(new.company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    if result.rows_affected() == 0 {
        return Err(DbError::NotFound);
    }

    let last_id = result.last_insert_id();
    if last_id == 0 {
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT fiscal_year".into(),
        ));
    }
    i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))
}

async fn fetch_fiscal_year_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    id: i64,
) -> Result<FiscalYear, DbError> {
    let fy_opt = sqlx::query_as::<_, FiscalYear>(FIND_BY_ID_SQL)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;

    fy_opt
        .ok_or_else(|| DbError::Invariant(format!("fiscal_year {id} introuvable après opération")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T-a15 (Story 29-1a, AC3-bis) — `earlier_open_locking_sql()`, la fonction
    /// même que l'étape (d) de [`close`] exécute, rend **octet pour octet** le
    /// texte d'avant la factorisation. La référence est recopiée ici, figée :
    /// les motifs des tests de concurrence 15-8a et 15-12a reconnaissent ce
    /// texte, et une dérive de `EARLIER_OPEN_SQL` changerait leur sens.
    #[test]
    fn le_texte_verrouillant_de_la_cloture_est_inchange() {
        // Le texte de l'ancienne constante de l'étape (d), retirée à la Story 29-1a.
        const REFERENCE_FIGEE: &str = "SELECT id, company_id, name, start_date, end_date, status, multi_currency, opening_rate_kind, closing_rate_kind, created_at, updated_at \
     FROM fiscal_years \
     WHERE company_id = ? AND start_date < ? AND status = 'Open' \
     ORDER BY start_date ASC LIMIT 1 FOR UPDATE";
        assert_eq!(earlier_open_locking_sql(), REFERENCE_FIGEE);
        // La lecture ordinaire de K1 ne verrouille rien.
        assert!(!EARLIER_OPEN_SQL.to_uppercase().contains("FOR UPDATE"));
        assert!(!NEXT_AFTER_SQL.to_uppercase().contains("FOR UPDATE"));
    }
}
