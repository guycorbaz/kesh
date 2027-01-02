//! Repository pour les écritures comptables en partie double.
//!
//! L'invariant central est l'**atomicité** : une écriture (en-tête +
//! lignes) est toujours créée ou rejetée en bloc.
//!
//! # Numérotation — ce que la contrainte garantit, et ce qu'elle ne garantit pas
//!
//! `SELECT MAX(entry_number) FOR UPDATE` + `UNIQUE (company_id,
//! fiscal_year_id, entry_number)` garantissent qu'**à un instant donné**, deux
//! écritures d'un même exercice ne portent jamais le même numéro.
//!
//! ⚠️ **Ils ne garantissent NI la continuité, NI l'univocité dans le temps** :
//!
//! - supprimer l'écriture n° 42 au milieu laisse un **trou définitif** ;
//! - supprimer la **dernière** laisse aussi un trou : depuis le compteur de la
//!   Story 25-2-c (#381), un numéro libéré n'est **jamais réattribué**
//!   (`un_numero_libere_n_est_jamais_reattribue`) — sans quoi il désignerait
//!   une écriture au contenu différent.
//!
//! Le commentaire de la migration `20260412000001_journal_entries.sql` affirme
//! « jamais de trou » : c'est **faux**, et ce fichier ne peut plus être corrigé
//! (P8 — son checksum est enregistré, le modifier empêche le démarrage).
//!
//! Pour un contrôleur, une séquence ni continue ni univoque est un signal
//! d'alarme. C'est pourquoi une erreur se corrige de préférence par
//! contre-passation — ou, tant que l'exercice est ouvert, par modification
//! tracée ([`update`], Story 15-8a), qui garde le numéro, si aucune de ses
//! lignes n'est lettrée (Story 15-1a-ii : délettrer d'abord). La suppression
//! ([`delete_by_id`], Story 15-8b) reste possible dans le même cadre que la
//! modification : elle creuse un trou, que son instantané d'audit
//! `journal_entry.deleted` explique. Suivi : issues du jalon « Vague 1 »
//! (audit du 2026-08-26).
//!
//! # Defense in depth
//!
//! Trois niveaux de garde-fou empêchent une écriture déséquilibrée :
//!
//! 1. `kesh_core::accounting::validate()` (logique pure, côté route)
//! 2. Contrainte DB `chk_jel_debit_credit_exclusive` (par ligne)
//! 3. Re-calcul `SUM(debit) = SUM(credit)` après INSERT dans ce
//!    repository (rollback si mismatch)
//!
//! # Modification (Story 15-8a, #532)
//!
//! Une écriture se modifie ([`update`]) tant que son exercice est ouvert,
//! qu'aucun exercice postérieur n'est clos, qu'aucune pièce ne la possède, que
//! sa période n'est pas verrouillée et qu'aucune de ses lignes n'est lettrée
//! (`lettering_guard`, Story 15-1a-ii) ; chaque modification est tracée avant
//! et après. La suppression ([`delete_by_id`], Story 15-8b) suit le même
//! cadre et la même garde, tracée par un instantané complet.
//!
//! # Immutabilité post-clôture (FR24, CO art. 957-964)
//!
//! Un `SELECT fiscal_years FOR UPDATE` en tête de transaction verrouille
//! l'exercice contre toute clôture concurrente. Si `status = 'Closed'`,
//! la création est refusée avec `DbError::FiscalYearClosed`.
//!
//! # Le filet sous un bilan clos (Story 15-12b, #543)
//!
//! Le bilan est cumulatif depuis l'origine : une écriture de N figure dans le
//! bilan de tout exercice postérieur. Aucune écriture ne se **crée** ni ne se
//! **supprime** donc dans un exercice dont un exercice postérieur est clos
//! (`DbError::LaterFiscalYearClosed`) — aux deux points de passage de toutes
//! les écritures du journal : `create_in_tx_inner` (les dix-neuf routes qui
//! créent une écriture, contre-passation comprise) et [`delete_in_tx`] (la
//! suppression par la route et la dévalidation d'une facture). La
//! modification ([`update`]) porte la même garde depuis la Story 15-8a. Depuis
//! la Story 15-12a, cet état n'est atteignable que par des données héritées.
//!
//! **Exceptions nommées** — deux écrivains suppriment des écritures sans passer
//! par [`delete_in_tx`] ni par le filet, et c'est voulu : ce sont des remises à
//! zéro de **toutes** les écritures d'une société, hors exploitation — il ne
//! reste ensuite aucune écriture dont un bilan clos dépende.
//! [`delete_all_by_company`] (teardown des tests, sans appelant de production)
//! et `reset_demo` de `kesh-seed` (remise à zéro de l'installation, qui vide
//! toutes les données de la société, exercices compris — Story 15-7b2).

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::mysql::MySqlPool;
use sqlx::{QueryBuilder, Row};

use kesh_core::accounting::freezes::{
    self, EditPermission, EtatEcriture, FiscalYearFact, Gel, GelFacts, Gesture, LineAmounts,
};
use kesh_core::accounting::vat_form::{
    EmpechementLigneNonServie, JugementLigneNonServie, RemedeLigneNonServie,
};
use kesh_core::listing::{SortBy, SortDirection};

use crate::entities::audit_log::{Acteur, NewAuditLogEntry};
use crate::entities::{
    ForeignAmount, Journal, JournalEntry, JournalEntryLine, JournalEntryWithLines, LineVat,
    NewJournalEntry, NewJournalEntryLine, RateProvenance,
};
use crate::errors::{
    ArchivedAccount, DbError, ExistingJournalEntry, ModificationBlocker, ModificationGuard,
    NonPostableAccount, ReversalBlocker, map_db_error,
};
use crate::repositories::audit_log;
use crate::repositories::duplicate_policy::DuplicatePolicy;
use crate::repositories::journal_entry_fx::{self, PorteeDevises};
use crate::util::search::escape_boolean_ft;

/// Colonnes d'un en-tête d'écriture. Visible du crate (Story 82-2a) : le geste
/// « attributs de ligne » (`line_attributes`) lit l'en-tête entier sous verrou.
pub(crate) const ENTRY_COLUMNS: &str = "id, company_id, fiscal_year_id, entry_number, entry_date, journal, description, \
     version, reverses_entry_id, created_at, updated_at";

/// Les colonnes **propres** d'une ligne, qualifiées (`jel.`), sans la devise du
/// compte — une macro pour que [`LINE_COLUMNS`] et [`LINE_OWN_COLUMNS`] n'en
/// fassent qu'une liste (Story 82-2a, DRY).
macro_rules! line_own_columns {
    () => {
        "jel.id, jel.entry_id, jel.account_id, jel.line_order, jel.debit, jel.credit, \
         jel.project_id, jel.lettering_key, jel.lettering_origin, jel.amount_currency, jel.exchange_rate, \
         jel.rate_source, jel.vat_code_id, jel.vat_role, jel.vat_group, jel.vat_base_amount, \
         jel.vat_activity_id"
    };
}

/// Colonnes d'une ligne, **qualifiées** (`jel.`), plus la devise du compte
/// (`a.currency AS account_currency`, Story 37-3a, AC-2) : s'emploie toujours
/// avec [`LINE_FROM`], qui porte la jointure.
const LINE_COLUMNS: &str = concat!(line_own_columns!(), ", a.currency AS account_currency");

/// Les colonnes propres d'une ligne, **sans jointure** (Story 82-2a) : pour une
/// lecture `FOR UPDATE` des lignes seules — la jointure de [`LINE_FROM`] y
/// verrouillerait aussi les comptes. La devise du compte s'y lit à part.
pub(crate) const LINE_OWN_COLUMNS: &str = line_own_columns!();

/// Source des lectures de lignes (Story 37-3a, AC-2) : la ligne et son compte,
/// dont elle lit la devise. Lectures **non verrouillantes** seulement — sous
/// `FOR UPDATE`, la jointure verrouillerait aussi les comptes.
const LINE_FROM: &str = "journal_entry_lines jel JOIN accounts a ON a.id = jel.account_id";

/// Lecture des lignes d'une écriture, par `line_order` (DRY : la jointure
/// s'écrit une fois).
fn lines_of_entry_sql() -> String {
    format!("SELECT {LINE_COLUMNS} FROM {LINE_FROM} WHERE jel.entry_id = ? ORDER BY jel.line_order")
}

/// Reprend, pour des lignes relues dans une transaction d'écriture, la devise
/// de leur compte telle que l'a lue la lecture **verrouillante** des comptes
/// (rang 1 de l'AC-4) — jamais celle de la jointure, dont l'instantané peut
/// précéder ce verrou (Story 37-3a, AC-4, devise des lignes relues).
fn take_controlled_currencies(
    lines: &mut [JournalEntryLine],
    devises: &std::collections::HashMap<i64, Option<String>>,
) {
    for l in lines {
        if let Some(d) = devises.get(&l.account_id) {
            l.account_currency = d.clone();
        }
    }
}

/// La ligne, déjà lue, est-elle une ligne de **réévaluation** de change ? Le
/// critère de [`has_revaluation_line`] (`BINARY rate_source = 'revaluation'`,
/// comparaison à l'octet), en Rust — partagé par le geste « attributs de
/// ligne » (82-2a) et la liste du recodage (Story 82-3b, AC-2), qui lisent les
/// lignes avant de juger.
pub(crate) fn est_ligne_de_reevaluation(l: &JournalEntryLine) -> bool {
    l.rate_source.as_deref()
        == Some(kesh_core::accounting::fx::RateProvenance::Revaluation.as_str())
}

/// L'écriture porte-t-elle une ligne de réévaluation (Story 37-3a, AC-7) ?
async fn has_revaluation_line(
    conn: &mut sqlx::MySqlConnection,
    entry_id: i64,
) -> Result<bool, DbError> {
    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM journal_entry_lines \
         WHERE entry_id = ? AND BINARY rate_source = ?",
    )
    .bind(entry_id)
    .bind(kesh_core::accounting::fx::RateProvenance::Revaluation.as_str())
    .fetch_one(conn)
    .await
    .map(|n| n > 0)
    .map_err(map_db_error)
}

/// Insère les lignes d'une écriture (Story 37-3a, AC-2) — les deux seuls
/// `INSERT INTO journal_entry_lines` de production, [`create_in_tx_inner`] et
/// [`update_in_tx`], passent ici. Une ligne en devise écrit ses trois colonnes
/// (jamais de devise) ; une ligne CHF ne les nomme pas.
///
/// **Colonnes de TVA (Story tva1-4a, AC-3)** : les deux `INSERT` écrivent
/// toujours les quatre colonnes de TVA (`NULL` liés pour une ligne sans
/// `vat`). Un schéma de test monté avant la migration `20261204000001` ne
/// convient donc plus tel quel : les montages des bases antérieures
/// (`tests/common/mod.rs`) y posent les colonnes neuves, comme celles des
/// lignes en devise (P6).
///
/// Une ligne en devise sans provenance est un invariant violé.
async fn insert_lines(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    entry_id: i64,
    lines: &[NewJournalEntryLine],
    document_project_id: Option<i64>,
) -> Result<(), DbError> {
    for (idx, line) in lines.iter().enumerate() {
        let line_order = (idx as i32) + 1;
        let project_id = line.project_id.or(document_project_id);
        let vat = line.vat.as_ref();
        let vat_code_id = vat.map(|v| v.code_id);
        let vat_role = vat.map(|v| v.role.as_str());
        let vat_group = vat.map(|v| v.group);
        let vat_base_amount = vat.and_then(|v| v.base_amount);
        // Story 86-3b (AC-2) — l'activité d'une ligne d'exportation.
        let vat_activity_id = vat.and_then(|v| v.activity_id);
        match &line.foreign {
            None => {
                sqlx::query(
                    "INSERT INTO journal_entry_lines \
                     (entry_id, account_id, line_order, debit, credit, project_id, \
                      vat_code_id, vat_role, vat_group, vat_base_amount, vat_activity_id) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(entry_id)
                .bind(line.account_id)
                .bind(line_order)
                .bind(line.debit)
                .bind(line.credit)
                .bind(project_id)
                .bind(vat_code_id)
                .bind(vat_role)
                .bind(vat_group)
                .bind(vat_base_amount)
                .bind(vat_activity_id)
                .execute(&mut **tx)
                .await
                .map_err(map_db_error)?;
            }
            Some(f) => {
                let source = f.source.ok_or_else(|| {
                    DbError::Invariant(format!(
                        "ligne {} en devise sans provenance à l'INSERT",
                        idx + 1
                    ))
                })?;
                sqlx::query(
                    "INSERT INTO journal_entry_lines \
                     (entry_id, account_id, line_order, debit, credit, project_id, \
                      amount_currency, exchange_rate, rate_source, \
                      vat_code_id, vat_role, vat_group, vat_base_amount, vat_activity_id) \
                     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(entry_id)
                .bind(line.account_id)
                .bind(line_order)
                .bind(line.debit)
                .bind(line.credit)
                .bind(project_id)
                .bind(f.amount)
                .bind(f.rate)
                .bind(source.as_str())
                .bind(vat_code_id)
                .bind(vat_role)
                .bind(vat_group)
                .bind(vat_base_amount)
                .bind(vat_activity_id)
                .execute(&mut **tx)
                .await
                .map_err(map_db_error)?;
            }
        }
    }
    Ok(())
}

/// Valide que chaque compte référencé par les lignes d'une écriture existe,
/// appartient à `company_id`, est actif et — si `enforce_postable` — imputable.
/// Appelée par [`create_in_tx`] (étape 2) et par [`update`] (étape 6, Story
/// 15-8a — toujours `enforce_postable = true`, sans exemption : une ligne
/// inchangée sur un compte devenu non imputable est refusée), les deux seuls
/// chemins d'écriture d'une ligne d'écriture.
///
/// **Ordre des refus** (Story 15-5a, #429 — « une seule raison, la plus
/// bloquante d'abord », patron de `validate_line_revenue_accounts_in_tx`) :
///
/// 1. un compte demandé **absent** (inconnu ou d'une autre société) ou
///    **archivé** → [`DbError::InactiveOrInvalidAccounts`]. Cette garde `active`
///    est **inconditionnelle** : elle ne dépend pas d'`enforce_postable` ;
/// 2. sinon, si `enforce_postable`, tout compte `postable = FALSE` →
///    [`DbError::AccountsNotPostable`], qui **nomme** tous ces comptes. Il n'est
///    construit qu'après le contrôle d'appartenance : un compte d'une autre
///    société ne livre jamais son numéro (KF-002).
///    **Story 47-1 (AC-6, R4)** : un compte désigné comme **miroir** par un
///    compte de la société y est joint **sans condition** — y compris quand
///    `enforce_postable` est faux (flux automatiques) — : aucune écriture ne
///    se passe sur un compte miroir. Lecture verrouillante séparée, par l'index
///    `idx_accounts_mirror`.
///
/// La décision se prend en Rust, et non par une clause `WHERE` : une clause
/// filtrerait le compte sans dire **pourquoi** il manque. La liste des flux qui
/// passent `enforce_postable = false` est au doc-comment de [`create_in_tx`].
///
/// **Rend la devise de chaque compte** (`accounts.currency`, `None` = devise
/// principale) — Story 37-3a, AC-4 : c'est la **seule** source de la devise
/// des lignes pour tous les contrôles qui suivent (la ligne ne stocke pas de
/// devise, CR-4). La devise ne se rend qu'après le contrôle d'appartenance
/// (KF-002 : un compte d'une autre société ne livre rien).
///
/// Lecture **`LOCK IN SHARE MODE`** (Story 37-3a, AC-4 *Concurrence* ; ⛔ pas
/// `FOR SHARE`, erreur de syntaxe sur MariaDB 10.11) : un changement de devise
/// d'un compte (37-1, `FOR UPDATE` sur le compte avant de compter ses lignes)
/// ne peut pas se glisser entre ce contrôle et l'`INSERT` des lignes — sans
/// quoi une ligne CHF atterrirait sur un compte devenu en devise. Le verrou
/// partagé est pris par **toute** écriture, chemins automatiques compris ; il
/// avance dans la transaction le partagé de clé étrangère que l'`INSERT` des
/// lignes prenait déjà sur `accounts` (même cycle connu avec le complément
/// d'ouverture, qui tient les comptes `FOR UPDATE` avant l'exercice ; défendu
/// par le rejeu). Jusqu'à la 37-3a, cette lecture était sans verrou (choix
/// C21 de la 15-5a).
///
/// **Rollback-agnostique** : rend l'erreur sans toucher à la transaction — le
/// caller décide du rollback.
///
/// Précondition : `account_ids` non vide (garanti par les callers, qui rejettent
/// une écriture sans lignes en amont — un `IN ()` serait du SQL invalide).
///
/// **Rend aussi le rôle et le type de chaque compte, en texte** (Story tva1-4b,
/// AC-4) : la même requête, au même verrou partagé, lit deux colonnes de plus —
/// un changement de rôle ou de type d'un compte se sérialise ainsi avec
/// l'`INSERT` des lignes. Ils ne s'analysent que si le contrôle de TVA court
/// (`vat_lines::controler_lignes`) ; le type de la table des devises ne change
/// pas.
async fn validate_lines_accounts_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    account_ids: &[i64],
    enforce_postable: bool,
) -> Result<
    (
        std::collections::HashMap<i64, Option<String>>,
        super::vat_lines::RolesEtTypes,
    ),
    DbError,
> {
    let placeholders = account_ids
        .iter()
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(",");
    // Ni `active` ni `postable` dans le `WHERE` : la raison d'un refus se
    // décide ci-dessous, en Rust (Story 15-5a).
    let accounts_sql = format!(
        "SELECT id, number, active, postable, currency, role, account_type FROM accounts \
         WHERE company_id = ? AND id IN ({placeholders}) LOCK IN SHARE MODE"
    );

    type Row = (
        i64,
        String,
        bool,
        bool,
        Option<String>,
        Option<String>,
        String,
    );
    let mut q =
        sqlx::query_as::<_, Row>(sqlx::AssertSqlSafe(accounts_sql.as_str())).bind(company_id);
    for id in account_ids {
        q = q.bind(id);
    }
    let found: Vec<Row> = q.fetch_all(&mut **tx).await.map_err(map_db_error)?;

    let mut unique_requested: Vec<i64> = account_ids.to_vec();
    unique_requested.sort_unstable();
    unique_requested.dedup();

    // (1) Absent (inconnu / autre société) ou archivé — prime sur tout.
    if found.len() != unique_requested.len() || found.iter().any(|r| !r.2) {
        return Err(DbError::InactiveOrInvalidAccounts);
    }
    let devises: std::collections::HashMap<i64, Option<String>> =
        found.iter().map(|r| (r.0, r.4.clone())).collect();
    let roles_types: super::vat_lines::RolesEtTypes = found
        .iter()
        .map(|r| (r.0, (r.5.clone(), r.6.clone())))
        .collect();

    // (2) Story 47-1 (AC-6, R4) — les comptes désignés comme MIROIR par un
    // compte de la société : aucune écriture, quel que soit `enforce_postable`
    // (les flux automatiques passent `false`). Seconde instruction
    // VERROUILLANTE, par l'index `idx_accounts_mirror`, et non un `EXISTS`
    // corrélé dans la première : sous REPEATABLE READ, une sous-requête non
    // verrouillante lirait l'instantané de la transaction, déjà ouvert par les
    // lectures qui précèdent (`books_locked_through`, appelants) ; une pose
    // commitée pendant l'attente du verrou sur la cible n'y serait pas vue. La
    // lecture verrouillante lit la dernière version commitée et pose ses
    // verrous d'intervalle, qui font aussi attendre une pose concurrente.
    // ⚠️ Coût assumé (revue P1 de la 47-1, L4 ; raisonné, non mesuré) : tant
    // qu'aucun compte de la société n'a de miroir, l'index ne porte que des
    // `(société, NULL, id)`, et le verrou d'intervalle de cette recherche couvre
    // l'écart où tombe l'`INSERT` d'un compte neuf de la même société. Une
    // création de compte peut donc attendre la fin d'une écriture comptable en
    // cours — attente transitoire, sans interblocage identifié (la création ne
    // tient rien que l'écriture attende).
    let mirrors_sql = format!(
        "SELECT DISTINCT mirror_account_id FROM accounts \
         WHERE company_id = ? AND mirror_account_id IN ({placeholders}) LOCK IN SHARE MODE"
    );
    let mut q =
        sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(mirrors_sql.as_str())).bind(company_id);
    for id in account_ids {
        q = q.bind(id);
    }
    let mirrors: std::collections::HashSet<i64> = q
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .collect();

    // (3) Non imputable (saisie manuelle seulement) ou miroir (toujours) : les
    // deux familles réunies dans UNE erreur, qui nomme les comptes — un compte
    // miroir est non imputable par construction (AC-4), même code, même
    // message (`ACCOUNT_NOT_POSTABLE`).
    let non_postable: Vec<NonPostableAccount> = found
        .into_iter()
        .filter(|r| (enforce_postable && !r.3) || mirrors.contains(&r.0))
        .map(|r| NonPostableAccount {
            account_id: r.0,
            account_number: r.1,
        })
        .collect();
    if !non_postable.is_empty() {
        return Err(DbError::accounts_not_postable(non_postable));
    }
    Ok((devises, roles_types))
}

/// Crée une écriture comptable (en-tête + lignes) dans une transaction
/// atomique. Wrapper pool-level : ouvre sa propre transaction et la
/// valide/rollback selon le résultat. Délègue à [`create_in_tx`] pour
/// tout le travail métier.
///
/// Le `fiscal_year_id` doit être pré-validé par le caller via
/// [`fiscal_years::find_covering_date`](super::fiscal_years::find_covering_date)
/// — il est re-vérifié ici avec `FOR UPDATE` pour capturer les races
/// avec une clôture concurrente.
///
/// `acteur` (Story 35-8a2, #431) : l'utilisateur, et la clé d'API quand c'est
/// elle qui appelle — la trace `journal_entry.created` porte alors la clé.
pub async fn create(
    pool: &MySqlPool,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
) -> Result<JournalEntryWithLines, DbError> {
    create_with_policy(pool, fiscal_year_id, acteur, new, DuplicatePolicy::Refuse).await
}

/// [`create`] avec la politique anti-doublon que demande l'appelant (Story
/// 53-1a, #1355, D2, D5) : [`DuplicatePolicy::Refuse`] refuse une écriture
/// identique à une écriture déjà saisie le même jour
/// ([`DbError::JournalEntryProbableDuplicate`]) ; [`DuplicatePolicy::Confirmed`]
/// (`confirmNotDuplicate: true`) l'enregistre et inscrit
/// `journal_entry.duplicate_confirmed` dans la même transaction.
pub async fn create_with_policy(
    pool: &MySqlPool,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
    policy: DuplicatePolicy,
) -> Result<JournalEntryWithLines, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    // Point d'entrée MANUEL (unique appelant `routes/journal_entries.rs`) :
    // la garde de postabilité s'applique (Story 14-3b, D-A0).
    match create_in_tx_with_policy(&mut tx, fiscal_year_id, acteur, new, true, policy).await {
        Ok(result) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(result)
        }
        Err(e) => {
            // Best-effort rollback. Si le rollback échoue lui-même, on
            // privilégie l'erreur métier originale — l'appelant la verra
            // en premier et le drop-guard SQLx annulera la tx en arrière-plan.
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// [`create_in_tx`] **soumise à la règle anti-doublon** (Story 53-1a, D2) : la
/// seule entrée, dans la transaction de l'appelant, qui passe une politique.
/// [`create_with_policy`] l'emploie, comme la conversion de devises
/// (Story 53-1b, `journal_entry_conversions`). `pub(crate)` : une saisie ne l'atteint que par la route.
pub(crate) async fn create_in_tx_with_policy(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
    enforce_postable: bool,
    policy: DuplicatePolicy,
) -> Result<JournalEntryWithLines, DbError> {
    create_in_tx_inner(
        tx,
        fiscal_year_id,
        acteur,
        new,
        enforce_postable,
        true,
        None,
        PorteeDevises::UneSeule,
        Some(policy),
    )
    .await
}

/// Cœur métier de [`create`] — accepte une transaction ouverte par le
/// caller et **ne commit/rollback PAS** (responsabilité du caller).
///
/// Utilisée à deux endroits :
/// 1. [`create`] (wrapper pool-level) — cas standard.
/// 2. [`invoices::validate_invoice`](super::invoices::validate_invoice)
///    (Story 5.2) — pour garantir l'atomicité { numérotation facture +
///    insertion écriture comptable + UPDATE invoices.status } dans une
///    seule transaction (impossible si `create` ouvre sa propre tx).
///
/// Contrat : en cas de succès, retourne `Ok(JournalEntryWithLines)` et
/// la tx contient les inserts. En cas d'erreur, bubble-up sans toucher
/// à la tx — le caller doit rollback ou laisser le drop-guard agir.
///
/// `enforce_postable` (Story 14-3b, D-A0) : `true` uniquement pour la SAISIE
/// MANUELLE (`create` pool-level). Les flux automatiques appelants directs
/// (invoices, credit_notes, supplier_invoices, reconciliation) passent `false` —
/// ils postent sur des comptes de config approuvés, potentiellement devenus
/// non-postables (14-3a), qu'on ne doit pas rejeter. Ceux de leurs comptes qui
/// viennent du **client** sont gardés **en amont** : les flux de rapprochement
/// contrôlent leur compte de contrepartie dans leurs handlers (Story 15-5b,
/// #427) — passer `true` ici rejetterait aussi le compte bancaire, compte de
/// configuration toléré devenu non imputable (D-A0).
///
/// `acteur` (Story 35-8a2, #431) : qui écrit — la trace `journal_entry.created`
/// porte la clé d'API quand l'appelant en a une. Un appelant sans acteur HTTP
/// passe `Acteur::utilisateur`, compté par la garde des acteurs.
pub async fn create_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
    enforce_postable: bool,
) -> Result<JournalEntryWithLines, DbError> {
    create_in_tx_inner(
        tx,
        fiscal_year_id,
        acteur,
        new,
        enforce_postable,
        true,
        None,
        PorteeDevises::UneSeule,
        None,
    )
    .await
}

/// [`create_in_tx`] pour l'écriture d'**ouverture** et son **complément**
/// (Story 37-3a, AC-4 rang 2 bis) : exemptés de la règle d'une seule devise
/// étrangère par écriture — ils reprennent les soldes de plusieurs comptes en
/// devise et ne se rapprochent d'aucun relevé (motif de R7). Ses deux seuls
/// appelants sont [`create_opening_entry`] et
/// `opening_complement::create_opening_complement_in_tx` (garde lexicale
/// `tests/chf_line_lexical.rs`).
pub(crate) async fn create_opening_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
    enforce_postable: bool,
) -> Result<JournalEntryWithLines, DbError> {
    create_in_tx_inner(
        tx,
        fiscal_year_id,
        acteur,
        new,
        enforce_postable,
        true,
        None,
        PorteeDevises::Ouverture,
        None,
    )
    .await
}

/// [`create_in_tx`] **sans valider les projets par ligne** — Story 43-1a (#823,
/// D7, C-43-20) : les projets viennent d'une pièce de la société, jamais d'une
/// saisie.
///
/// Le règlement groupé porte, sur la ligne de créance de chaque facture, le
/// projet de **sa** facture : une facture dont le projet a été archivé après sa
/// validation doit se régler en groupe comme seule (l'unitaire passe le projet
/// en en-tête, que `create_in_tx` ne revalide pas — test
/// `pay_succeeds_when_project_archived_after_tagging`). Même réglage que la
/// contre-passation, qui recopie les projets de l'origine.
///
/// ⛔ `pub(crate)` : seul appelant, `grouped_settlements` ; une saisie ne doit
/// jamais l'atteindre.
///
/// Portée des devises : [`PorteeDevises::UneSeule`] — le règlement groupé n'est
/// ni une ouverture ni un complément (reprise de `main` après l'Epic 37 ; garde
/// lexicale `tests/chf_line_lexical.rs`), et toutes ses lignes sont en CHF.
pub(crate) async fn create_copying_projects_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
    enforce_postable: bool,
) -> Result<JournalEntryWithLines, DbError> {
    create_in_tx_inner(
        tx,
        fiscal_year_id,
        acteur,
        new,
        enforce_postable,
        false,
        None,
        PorteeDevises::UneSeule,
        None,
    )
    .await
}

/// Corps de [`create_in_tx`], avec les deux réglages que la contre-passation
/// (Story 24-4a, #380) est seule à employer.
///
/// `enforce_project_taggable` — `true` partout sauf pour la contre-passation.
/// Celle-ci **copie** les tags de projet de l'écriture d'origine, elle ne les
/// choisit pas : les re-valider ferait échouer la correction d'une écriture dont
/// un projet a été archivé depuis, c'est-à-dire rendrait cette écriture
/// définitivement incorrigible. Le dépôt tranche déjà ainsi pour les flux
/// automatiques document-level (cf. `pay_succeeds_when_project_archived_after_tagging`).
///
/// ⚠️ **L'asymétrie avec le compte archivé est VOULUE** : un compte archivé fait
/// échouer la contre-passation (la garde `active` de
/// [`validate_lines_accounts_in_tx`] protège tous les flux, et poster sur un compte archivé le ressusciterait),
/// alors qu'un projet archivé est toléré. Étiqueter une ligne n'est pas écrire
/// dans un compte.
///
/// `reverses_entry_id` — l'écriture contre-passée, `None` pour toute écriture
/// ordinaire. L'`UNIQUE` de la colonne porte l'idempotence **structurellement**,
/// sans pré-`SELECT`, donc elle tient sous concurrence.
///
/// `duplicates` (Story 53-1a, #1355, D2) — la règle anti-doublon : `None` pour
/// tous les flux automatiques (`create_in_tx`, ouverture, copie de projets,
/// contre-passation), `Some(policy)` pour la saisie
/// ([`create_in_tx_with_policy`]). **Sur le chemin à politique, aucune lecture
/// ordinaire ne précède le verrou de l'exercice (étape 1)** : la borne du verrou
/// de période (étape 0-bis) se lit après lui, pour que l'instantané
/// `REPEATABLE READ` naisse après l'attente — même idiome que `update`
/// (« aucune lecture ordinaire avant le verrou »). Preuve : AC-7
/// (`journal_entry_duplicate.rs`, mutation M2).
#[allow(clippy::too_many_arguments)]
async fn create_in_tx_inner(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
    enforce_postable: bool,
    enforce_project_taggable: bool,
    reverses_entry_id: Option<i64>,
    portee: PorteeDevises,
    duplicates: Option<DuplicatePolicy>,
) -> Result<JournalEntryWithLines, DbError> {
    let mut new = new;

    // Étape 0 : validation des projets analytiques par-ligne (Story 19-2).
    // Elle précède l'étape 1 (le re-verrou de l'exercice) : sentinelle et
    // projets avant l'exercice, la convention de Pattern 5 (« Global Lock
    // Order »), qui RÉDUIT LA FRÉQUENCE des interblocages sans les exclure.
    // ⚠️ Elle ne précède PAS l'exercice que l'appelant a souvent déjà pris :
    // pour `journal_entries::create` elle vient avant l'exercice ; les flux qui
    // verrouillent l'exercice avant d'appeler `create_in_tx` (lot de
    // rapprochement par ventilation, rapprochement ventilé — l'étape 0 sur les
    // projets des lignes) prennent l'ordre INVERSE, exercice puis sentinelle et
    // projets. Un cycle reste donc possible ; la défense est le rejeu des deux
    // côtés (enveloppes de `kesh_db::retry` / `kesh_api::retry`).
    //
    // Périmètre : UNIQUEMENT les tags par-ligne explicites. `new.project_id`
    // (document-level 19-3) n'est PAS re-validé ici — les flux pay/cancel
    // stampent volontairement un projet potentiellement archivé après coup
    // (cf. test supplier `pay_succeeds_when_project_archived_after_tagging`).
    if enforce_project_taggable {
        let line_project_ids: Vec<i64> = new.lines.iter().filter_map(|l| l.project_id).collect();
        super::projects::validate_taggable_in_tx(tx, new.company_id, &line_project_ids).await?;
    }

    // Étape 1 : re-lock de l'exercice contre une clôture concurrente + bornes de dates.
    // Story 37-3a (AC-4 rang 2) : le mode de l'exercice se lit dans la même
    // ligne verrouillée (sérialisée avec l'activation de 37-1, qui l'écrit).
    let fy_row: Option<(i64, String, NaiveDate, NaiveDate, bool)> = sqlx::query_as(
        "SELECT id, status, start_date, end_date, multi_currency FROM fiscal_years \
         WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(fiscal_year_id)
    .bind(new.company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;

    // Étape 1-gel (Story 88-1b, AC-4) : LIRE les bornes de gel des comptes
    // des lignes, juste après le verrou de l'exercice et AVANT la lecture
    // ordinaire de l'étape 0-bis. Lecture VERROUILLANTE (`LOCK IN SHARE MODE`,
    // scopée par société) : elle ne fait pas naître l'instantané `REPEATABLE
    // READ`, que l'étape 0-bis continue de faire naître après l'attente de
    // l'exercice ; et une pose de gel concurrente (`FOR UPDATE` sur le compte)
    // se sérialise avec cette création. Ordre des verrous inchangé : exercice,
    // puis comptes en partagé. La lecture se fait ici ; le refus se juge à son
    // rang (AC-5 bis) — gel complet après `DateOutsideFiscalYear`, gel des
    // montants après le verrou de période.
    let comptes_des_lignes: Vec<i64> = new.lines.iter().map(|l| l.account_id).collect();
    let bornes_gel = super::accounts::freeze_bounds_in_tx(
        tx,
        new.company_id,
        &comptes_des_lignes,
        Lecture::Verrouillante,
    )
    .await?;
    // L'état proposé porte-t-il une ligne codée (C-2-7) ?
    let ligne_codee = new.lines.iter().any(|l| l.vat.is_some());
    // Étape 1-tva (Story 84-2, AC-5, AC-6) : LIRE les décomptes de TVA déposés
    // dont la période couvre la date (aucune écriture comptée : elle n'existe
    // pas), avec les bornes de gel et pour la même raison — lecture
    // VERROUILLANTE (`LOCK IN SHARE MODE` sur les statuts susceptibles de
    // changer), qui ne fait pas naître l'instantané de l'étape 0-bis et attend
    // un dépôt, une réouverture ou un rectificatif en cours. Ordre des verrous :
    // exercice, comptes, puis `vat_returns` en partagé (sous-suite de C-0-13).
    // Jugée à la position du verrou (étape 1-ter). Revue de code P1 (M1) : lue
    // seulement si l'écriture porte une ligne codée — sans elle, aucun gel de
    // TVA ne refuse une création (montants permis par `VatPeriodFiled`) et
    // aucune de ses lignes n'entre dans un instantané : ni lecture ni verrou.
    let faits_tva = faits_gel_tva_a_la_creation(
        tx,
        new.company_id,
        new.entry_date,
        ligne_codee,
        Lecture::Verrouillante,
    )
    .await?;

    // Étape 0-bis (Story 24-4c, #380) : LIRE la borne du verrou de période —
    // **après** le verrou de l'exercice (Story 53-1a, D3).
    //
    // ⛔ **Elle se lit ICI, après l'étape 1, et nulle part avant.** C'est la
    // première lecture ORDINAIRE de la transaction de saisie (l'étape 0 est
    // verrouillante) : elle fait naître l'instantané `REPEATABLE READ`, qui doit
    // naître APRÈS l'attente de l'exercice, faute de quoi la comparaison
    // anti-doublon de l'étape 3-bis ne verrait pas l'écriture qu'une saisie
    // concurrente vient de valider (AC-7, mutation M2). L'étiquette « 0-bis »
    // est gardée : `:600` et `update` y renvoient.
    //
    // ⛔ ELLE SE LIT ICI ET S'ÉVALUE PLUS BAS, et cette dissociation est
    // délibérée : le moment de la LECTURE n'est pas l'ordre des REFUS. Le
    // verrou de période parle EN DERNIER : dire « période verrouillée » à
    // quelqu'un qui s'est trompé d'exercice l'enverrait corriger la mauvaise
    // chose.
    //
    // ⚠️ Lecture NON verrouillante, volontairement. Prendre un `FOR SHARE`
    // bloquerait chaque création derrière toute pose de borne concurrente pour
    // un gain nul : le seul écart possible est qu'une écriture commitée à
    // l'instant même de la pose passe — ce qui est le comportement attendu d'une
    // borne, qui ferme le passé et non l'instant présent.
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(new.company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?
            .flatten();

    let exercice_multi_devises = fy_row.as_ref().is_some_and(|r| r.4);
    match fy_row {
        None => return Err(DbError::NotFound),
        Some((_, status, fy_start, fy_end, _)) => {
            // Story 88-2 (AC-3) — le RANG PRÉCOCE des exercices, une décision :
            // `writer_refusal` sur les seuls gels d'exercice (ni borne des
            // livres, pourtant lue, ni bornes de compte : le verrou parlerait
            // ici). L'exercice postérieur ne se lit que si celui de l'écriture
            // est ouvert (lecture conditionnelle inchangée).
            //
            // Étape 1-a (Story 15-12b, #543) — LE FILET : un exercice
            // POSTÉRIEUR est clos. Le bilan est cumulatif depuis l'origine
            // (`kesh-report/src/balance_sheet.rs`) : une écriture créée ici
            // changerait en silence le bilan de l'exercice clos. Précédence,
            // celle du `PUT` : `NotFound` → `FISCAL_YEAR_CLOSED` →
            // `LATER_FISCAL_YEAR_CLOSED` → `DATE_OUTSIDE_FISCAL_YEAR` →
            // `VAT_PERIOD_FILED` (Story 84-2) →
            // `ACCOUNT_FROZEN` (gel complet, Story 88-1b) → `PERIOD_LOCKED`
            // → `ACCOUNT_FROZEN` (gel des montants).
            //
            // ⚠️ Lecture NON verrouillante, et c'est un choix (C89, C100) : la
            // sûreté repose sur (α) l'invariant I du module `fiscal_years`, vrai
            // de tout état validé obtenu depuis un état sain, et (β) le verrou de
            // l'exercice de l'écriture, pris par la requête ci-dessus, sous lequel
            // il a été lu OUVERT : aucun postérieur ne peut se clôturer avant le
            // `COMMIT` (la clôture attend ses antérieurs ouverts). La lecture n'a
            // donc à voir que l'état HÉRITÉ (données antérieures, restauration),
            // qui ne peut que se résorber : une vue ancienne n'y produit qu'un
            // refus de trop, jamais une acceptation de trop. Un verrou ici
            // poserait des verrous d'intervalle sur `fiscal_years` dans les
            // dix-neuf routes qui créent une écriture, sans gain de garantie.
            // Angle mort assumé : la restauration EN VOL (doc-comment du module
            // `fiscal_years`).
            let closed = status == "Closed";
            let later_closed = if closed {
                None
            } else {
                super::fiscal_years::find_later_closed(tx, new.company_id, fy_start)
                    .await?
                    .map(|later| (later.id, later.name))
            };
            refuse_frozen(
                &fiscal_year_facts(closed, later_closed),
                &[EtatEcriture {
                    date: new.entry_date,
                    account_ids: &comptes_des_lignes,
                    coded: ligne_codee,
                }],
                Gesture::Amounts,
            )?;
            // Garde défensive symétrique à l'étape 5 de `update` — l'invariant
            // `entry_date ∈ [fy_start, fy_end]` est ce dont dépend l'équation du
            // bilan cumulatif (Story 14-1 Dev Note 4) : l'actif/passif cumulés
            // ignorent `fiscal_year_id`, mais `equity_result` (via income_statement)
            // le garde → l'égalité ne tient que si chaque écriture tombe dans les
            // bornes de son exercice. Le handler HTTP le garantit déjà via
            // `find_covering_date`, mais on l'impose ici pour tout caller de
            // `create_in_tx` (fix structurel : équation vraie par construction).
            if new.entry_date < fy_start || new.entry_date > fy_end {
                return Err(DbError::DateOutsideFiscalYear);
            }
        }
    }

    // Étapes 1-ter, 1-bis et 1-quater — Story 88-2 (AC-3) : la POSITION DU
    // VERROU DE PÉRIODE, **un** appel à `writer_refusal` sur tous les gels de
    // l'état proposé (gel complet, verrou de période, gel des montants), qui
    // rend la cause au rang :
    //
    // - 1-ter (Story 88-1b, AC-4, AC-5 bis) : le GEL COMPLET d'un compte des
    //   lignes, juste avant le verrou de période — le plus strict l'emporte : il
    //   refuse tout et se lève comme le verrou. Un compte inconnu ou d'une autre
    //   société n'a pas de borne (son refus reste celui de l'étape 2) ; un compte
    //   ARCHIVÉ de la société, gelé, rend `ACCOUNT_FROZEN` avant
    //   `INACTIVE_OR_INVALID_ACCOUNTS` (conséquence assumée du rang). ⚠️ La
    //   contre-passation traverse cette garde comme le verrou : datée après la
    //   borne, elle passe ; datée de l'origine gelée (annulations `OriginDate`),
    //   elle est refusée ici.
    //
    // - 1-bis (Story 24-4c, #380) : LE VERROU DE PÉRIODE, évalué en dernier
    //   des trois refus de date (cf. étape 0-bis).
    //
    // ⛔ Le seuil est INCLUSIF : une borne au 31.03 verrouille le 31.03. C'est
    // ce que « jusqu'au 31 mars inclus » veut dire, et l'écart d'un jour est
    // exactement le genre de défaut qu'aucun test ne rattrape s'il n'est pas
    // nommé.
    //
    // ⚠️ **La contre-passation TRAVERSE cette garde, elle ne la contourne pas.**
    // Celle du jour passe parce que sa date est celle du jour et que la borne
    // est strictement antérieure à aujourd'hui (garde de `companies::lock_books`)
    // — non parce qu'elle emprunterait un autre chemin. C'est ce qui rend la
    // propriété vraie par construction plutôt que par accident de câblage.
    // ⚠️ **Exception** (Story 29-1b, #232) : la contre-passation au début de
    // l'exercice suivant est datée du premier jour de cet exercice, qui peut se
    // trouver dans la période verrouillée — elle est alors refusée ici, en
    // `PeriodLocked`, comme toute écriture.
    //
    // - 1-quater (Story 88-1b, AC-4, AC-5 bis) : le GEL DES MONTANTS, juste
    //   après le verrou de période — une création (`Amounts`) y est refusée.
    //
    // - 1-tva (Story 84-2, AC-6) : la PÉRIODE DE TVA DÉPOSÉE, avant le gel
    //   complet (rang) — une création codée datée d'une période déposée et non
    //   rouverte est refusée `VAT_PERIOD_FILED` ; sans ligne codée, permise
    //   (la table). La contre-passation recopie les codes (C-4-10) : datée de
    //   l'origine dans une période déposée (annulations `OriginDate`), elle est
    //   refusée ici, comme le verrou de période la refuse sous la borne.
    refuse_frozen(
        &GelFacts {
            books_locked_through,
            accounts: bornes_gel,
            ..faits_tva
        },
        &[EtatEcriture {
            date: new.entry_date,
            account_ids: &comptes_des_lignes,
            coded: ligne_codee,
        }],
        Gesture::Amounts,
    )?;

    // Étape 2 : vérifier que tous les comptes existent, appartiennent
    // à la company, sont actifs et (saisie manuelle seulement) postables.
    if new.lines.is_empty() {
        return Err(DbError::Invariant(
            "NewJournalEntry sans lignes — devait être rejeté en amont".into(),
        ));
    }

    let account_ids: Vec<i64> = new.lines.iter().map(|l| l.account_id).collect();
    // Validation factorisée (helper rollback-agnostique). La garde de
    // postabilité dépend de `enforce_postable` (D-A0) ; un compte non imputable
    // est refusé sous son nom, `AccountsNotPostable` (Story 15-5a).
    let (devises, roles_types) =
        validate_lines_accounts_in_tx(tx, new.company_id, &account_ids, enforce_postable).await?;

    // Étape 2-bis (Story 37-3a, AC-4 rangs 2 à 5) : le contrôle central des
    // lignes en devise, sur la devise des comptes lue au rang 1.
    journal_entry_fx::controler_lignes(
        tx,
        &journal_entry_fx::Contexte {
            company_id: new.company_id,
            fiscal_year_id,
            exercice_multi_devises,
            entry_date: new.entry_date,
            devises: &devises,
            portee,
            contre_passation: reverses_entry_id.is_some(),
            avant: None,
        },
        &mut new.lines,
    )
    .await?;

    // Étape 2-ter (Story tva1-4b, AC-4, AC-5) : les contrôles de fond d'une
    // écriture CODÉE — réglage TVA de la date, codes, taux —, après les comptes
    // et les devises, avant le compteur et la règle anti-doublon (qui reste le
    // dernier refus). Le verrou de période (étape 1-bis) les précède déjà : à la
    // création, l'ordre des étapes n'est pas celui du `PUT`. ⛔ Ni lecture ni
    // contrôle sans ligne codée, ni pour une contre-passation (C-4-10 : elle
    // recopie les attributs sans contrôle) — `controle_tva_requis` est la seule
    // porte.
    let vat_warnings = if kesh_core::accounting::vat_lines::controle_tva_requis(
        new.lines.iter().map(|l| l.vat.as_ref()),
        reverses_entry_id.is_some(),
    ) {
        super::vat_lines::controler_lignes(
            tx,
            new.company_id,
            new.entry_date,
            &new.lines,
            &roles_types,
            &std::collections::HashSet::new(),
        )
        .await?
    } else {
        Vec::new()
    };

    // Étape 3 : consommer le prochain entry_number au COMPTEUR.
    //
    // ⛔ **Story 25-2-c (#381) — remplace un `COALESCE(MAX(entry_number), 0) + 1`.**
    // L'`UNIQUE (company_id, fiscal_year_id, entry_number)` garantissait
    // l'unicité à un instant donné, jamais l'univocité DANS LE TEMPS : supprimer
    // la dernière écriture libérait son numéro, qu'une écriture au contenu
    // différent reprenait ensuite — sans que rien ne le signale. Un compteur ne
    // redescend pas.
    //
    // ⚠️ **La sérialisation change de nature, pas d'existence** : le `MAX + 1`
    // s'appuyait sur un *gap lock* de l'index ; c'est désormais le verrou de
    // ligne du compteur qui l'assure. L'`UNIQUE` reste le filet.
    let next_number =
        super::journal_entry_number_sequences::next_number_for(tx, new.company_id, fiscal_year_id)
            .await?;

    // Étape 3-bis (Story 53-1a, #1355, D1, D3, D6) : la règle anti-doublon, **en
    // dernier des refus** (après forme, exercice, verrou de période, comptes,
    // devises) et avant tout `INSERT`. Elle ne s'applique qu'à la saisie
    // (`Some(policy)`) ; les flux automatiques passent `None` (D2).
    //
    // ⛔ **Toutes les lectures ordinaires de cette transaction se font APRÈS le
    // verrou de l'exercice (étape 1).** Toute écriture d'une société à une date
    // appartient à l'unique exercice qui la couvre, et tout geste qui fait naître,
    // disparaître ou change une donnée comparée tient cet exercice `FOR UPDATE`
    // jusqu'à son `COMMIT` : la comparaison est donc exacte, **pourvu que
    // l'instantané `REPEATABLE READ` naisse après l'obtention de l'exercice**
    // (même idiome que `update`, étape 1 : « aucune lecture ordinaire avant le
    // verrou »). Une lecture ordinaire ajoutée AVANT l'étape 1 fait naître
    // l'instantané avant l'attente : la saisie concurrente ne voit pas l'écriture
    // qui vient d'être validée, et écrit un doublon (test
    // `une_saisie_concurrente_attend_l_exercice_puis_voit_l_ecriture`, mutation
    // M2). Aucun verrou n'est posé sur `journal_entries` (C-15-8-23 : pas de
    // verrou d'intervalle sur l'index de date).
    let doublon_confirme: Option<ExistingJournalEntry> = match duplicates {
        None => None,
        Some(policy) => match find_duplicate_in_tx(tx, &new).await? {
            Some(existing) if policy == DuplicatePolicy::Refuse => {
                return Err(DbError::JournalEntryProbableDuplicate { existing });
            }
            found => found,
        },
    };

    // Étape 4 : INSERT de l'en-tête.
    //
    // ⛔ **La colonne `reverses_entry_id` n'entre dans l'INSERT que si elle a
    // quelque chose à dire.** Ce n'est pas une coquetterie : plusieurs tests du
    // dépôt montent le schéma à un point de migration ANTÉRIEUR puis exercent le
    // vrai chemin applicatif (`invoice_lines_revenue_account_backfill`). Nommer
    // une colonne née le 2026-08-28 dans un INSERT joué contre le schéma de
    // juillet donne `1054 Unknown column` — un rouge sur un fichier que la story
    // ne touche pas, et que seul le gate réellement exécuté révèle.
    let header_result = if let Some(reverses) = reverses_entry_id {
        sqlx::query(
            "INSERT INTO journal_entries \
             (company_id, fiscal_year_id, entry_number, entry_date, journal, description, \
              reverses_entry_id) \
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(new.company_id)
        .bind(fiscal_year_id)
        .bind(next_number)
        .bind(new.entry_date)
        .bind(new.journal)
        .bind(&new.description)
        .bind(reverses)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
    } else {
        sqlx::query(
            "INSERT INTO journal_entries \
             (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(new.company_id)
        .bind(fiscal_year_id)
        .bind(next_number)
        .bind(new.entry_date)
        .bind(new.journal)
        .bind(&new.description)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?
    };

    let last_id = header_result.last_insert_id();
    if last_id == 0 {
        return Err(DbError::Invariant(
            "last_insert_id == 0 après INSERT journal_entries".into(),
        ));
    }
    let entry_id = i64::try_from(last_id)
        .map_err(|_| DbError::Invariant(format!("last_insert_id {last_id} dépasse i64::MAX")))?;

    // Étape 5 : INSERT des lignes avec line_order séquentiel. Le tag
    // analytique par-ligne (19-2, écritures manuelles) prime sur le tag
    // document-level (19-3, propagation facture) — aucun flux ne fournit
    // les deux à la fois. Les lignes en devise écrivent leurs trois colonnes
    // (Story 37-3a).
    insert_lines(tx, entry_id, &new.lines, new.project_id).await?;

    // Étape 6 : double-check balance applicative (defense in depth).
    let row = sqlx::query(
        "SELECT COALESCE(SUM(debit), 0) AS d, COALESCE(SUM(credit), 0) AS c \
         FROM journal_entry_lines WHERE entry_id = ?",
    )
    .bind(entry_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let total_debit: Decimal = row.try_get("d").map_err(map_db_error)?;
    let total_credit: Decimal = row.try_get("c").map_err(map_db_error)?;

    if total_debit != total_credit {
        return Err(DbError::Invariant(format!(
            "balance DB incohérente après INSERT : débit={total_debit}, crédit={total_credit}"
        )));
    }

    // Étape 7 : re-fetch entry + lines pour le retour.
    let entry = sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(format!(
        "SELECT {ENTRY_COLUMNS} FROM journal_entries WHERE id = ?"
    )))
    .bind(entry_id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let mut lines =
        sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
            .bind(entry_id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    take_controlled_currencies(&mut lines, &devises);

    // Étape 8 (Story 3.5) : INSERT audit_log avant le COMMIT.
    // Le caller qui appelle create_in_tx peut ajouter son propre audit
    // (ex. validate_invoice ajoute « invoice.validated » en complément).
    let mut snapshot = entry_snapshot_json(&entry, &lines);
    with_vat_warnings(&mut snapshot, &vat_warnings);
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "journal_entry.created".to_string(),
            "journal_entry".to_string(),
            entry_id,
            Some(snapshot),
        ),
    )
    .await?;

    // Story 53-1a (D5) : le refus que la politique `Confirmed` a levé s'inscrit
    // au journal, dans la même transaction, sur l'écriture créée.
    if let Some(existing) = doublon_confirme {
        audit_log::insert_in_tx(
            tx,
            NewAuditLogEntry::par(
                acteur,
                "journal_entry.duplicate_confirmed".to_string(),
                "journal_entry".to_string(),
                entry_id,
                Some(serde_json::json!({
                    "journalEntryId": existing.id,
                    "entryNumber": existing.entry_number,
                })),
            ),
        )
        .await?;
    }

    Ok(JournalEntryWithLines {
        entry,
        lines,
        vat_warnings,
    })
}

/// Story tva1-4b (AC-5, principe 5 de la conception) — pose la clé
/// `vatWarnings` à la **racine** des détails d'audit d'une écriture quand il y a
/// des avertissements de TVA ; sans avertissement, les détails restent ceux
/// d'avant la story, à l'octet.
pub(crate) fn with_vat_warnings(
    details: &mut serde_json::Value,
    warnings: &[kesh_core::accounting::vat_lines::AvertissementTva],
) {
    if warnings.is_empty() {
        return;
    }
    if let Some(o) = details.as_object_mut() {
        o.insert(
            "vatWarnings".into(),
            super::vat_lines::avertissements_json(warnings),
        );
    }
}

/// La clé d'égalité d'une ligne pour la règle anti-doublon (Story 53-1a, D1) :
/// compte, débit, crédit (en **valeur** décimale), projet effectif, montant en
/// devise. La devise suit le compte ; cours et provenance n'entrent pas.
type CleDeLigne = (i64, Decimal, Decimal, Option<i64>, Option<Decimal>);

/// Une ligne lue pour la comparaison : l'écriture, puis [`CleDeLigne`].
type LigneLue = (i64, i64, Decimal, Decimal, Option<i64>, Option<Decimal>);

/// Cherche une écriture **identique** à `new` dans la société (Story 53-1a,
/// #1355, D1) : même date, même journal, même libellé (égalité exacte, casse
/// comprise, comparée **ici** et non en SQL, dont la collation ignore la casse)
/// et même multiensemble de lignes. Les écritures contre-passées et les
/// contre-passations sont **exclues** (Q3) ; aucune fenêtre de temps (Q2). Rend
/// la plus petite en identifiant.
///
/// Lectures **ordinaires** : leur exactitude tient à l'instantané né après le
/// verrou de l'exercice (cf. l'étape 3-bis de [`create_in_tx_inner`]).
async fn find_duplicate_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    new: &NewJournalEntry,
) -> Result<Option<ExistingJournalEntry>, DbError> {
    // Plage sur `idx_journal_entries_company_date`, sous-requête par
    // `uq_journal_entries_reverses`.
    let candidats: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT je.id, je.entry_number, je.description FROM journal_entries je \
         WHERE je.company_id = ? AND je.entry_date = ? AND je.journal = ? \
           AND je.reverses_entry_id IS NULL \
           AND NOT EXISTS (SELECT 1 FROM journal_entries r WHERE r.reverses_entry_id = je.id) \
         ORDER BY je.id",
    )
    .bind(new.company_id)
    .bind(new.entry_date)
    .bind(new.journal)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let candidats: Vec<(i64, i64)> = candidats
        .into_iter()
        .filter(|(_, _, libelle)| *libelle == new.description)
        .map(|(id, numero, _)| (id, numero))
        .collect();
    if candidats.is_empty() {
        return Ok(None);
    }

    let mut requete = QueryBuilder::<sqlx::MySql>::new(
        "SELECT entry_id, account_id, debit, credit, project_id, amount_currency \
         FROM journal_entry_lines WHERE entry_id IN (",
    );
    let mut ids = requete.separated(", ");
    for (id, _) in &candidats {
        ids.push_bind(*id);
    }
    requete.push(")");
    let lignes: Vec<LigneLue> = requete
        .build_query_as()
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?;

    let mut voulues: Vec<CleDeLigne> = new
        .lines
        .iter()
        .map(|l| {
            (
                l.account_id,
                l.debit,
                l.credit,
                l.project_id.or(new.project_id),
                l.foreign.as_ref().map(|f| f.amount),
            )
        })
        .collect();
    voulues.sort();

    for (id, numero) in candidats {
        let mut existantes: Vec<CleDeLigne> = lignes
            .iter()
            .filter(|(entry_id, ..)| *entry_id == id)
            .map(|(_, compte, debit, credit, projet, devise)| {
                (*compte, *debit, *credit, *projet, *devise)
            })
            .collect();
        existantes.sort();
        if existantes == voulues {
            return Ok(Some(ExistingJournalEntry {
                id,
                entry_number: numero,
                entry_date: new.entry_date,
            }));
        }
    }
    Ok(None)
}

/// Compte les écritures d'une company, **tous exercices confondus**.
///
/// Story 14-4 — garde « company vierge » du bilan d'ouverture (P3-BH3-1) :
/// la génération de l'écriture d'ouverture n'est autorisée que si ce compte
/// vaut `0`. Générique sur `Executor` (idiome projet, cf.
/// `reconciliation::find_contacts_by_ids`) : appelée sur `&mut *tx` **sous le
/// lock** dans [`create_opening_entry`], et sur `&pool` pour le
/// `GET /opening-balances/status` (P3-ECH-LOW-2 — pas deux fns dupliquées).
pub async fn count_by_company<'e, E>(executor: E, company_id: i64) -> Result<i64, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
        .bind(company_id)
        .fetch_one(executor)
        .await
        .map_err(map_db_error)
}

/// Crée l'**écriture d'ouverture** du bilan de départ (Story 14-4, D5/P1-C1).
///
/// Fn repo dédiée — miroir du pattern `invoices::validate_invoice` (own tx +
/// [`create_in_tx`] direct). **NE PAS** réutiliser [`create`] : le wrapper est
/// auto-contenu (ouvre/commit sa propre tx) et n'offre aucun point d'injection
/// pour le re-check « company vierge » sous le lock — la garde anti-course
/// serait irréalisable (finding P1-C1).
///
/// Algorithme (chaque garde **sous** les verrous — priorité des gardes alignée
/// sur `GET /status`, amendement ECH3-2 propagé au chemin d'écriture en Pass 4) :
///
/// 1. `tx = pool.begin()` puis sentinel `SELECT id FROM companies WHERE id=?
///    FOR UPDATE` (`None` → `NotFound`).
/// 2. `SELECT id, status FROM fiscal_years WHERE id=? AND company_id=? FOR UPDATE`
///    → `None` → `NotFound` (le statut est examiné à l'étape 4).
///    Puis (**2-bis**, Story 53-3, #513) le **type des comptes visés, lu sous
///    verrou** : [`super::accounts::lock_types_by_ids_in_tx`] (`LOCK IN SHARE MODE`, scopée
///    société) — **avant** `count_by_company`, première lecture cohérente de la
///    transaction : lue vue ouverte, elle rendrait `ER_CHECKREAD` (1020) sous
///    `innodb_snapshot_isolation` (MariaDB ≥ 11.6, #669 ; sans effet sous
///    10.11). Le verrou partagé tenu jusqu'au commit est celui que
///    `validate_lines_accounts_in_tx` prendra ensuite sur les mêmes lignes :
///    avancé, non neuf. Le refus se juge à l'étape 4-bis.
/// 3. [`count_by_company`] `(&mut *tx)` **sous le lock** → `> 0` →
///    `Invariant(FY_OPENING_ALREADY_HAS_ENTRIES_KEY)` (garde double-ouverture
///    company-wide, P3-BH3-1 — évaluée AVANT le statut clos : sur
///    « clos + écritures », le verdict doit être `ALREADY_HAS_ENTRIES`, pas le
///    conseil trompeur « rouvrez l'exercice »).
/// 4. Statut `Closed` → `Invariant(FY_OPENING_FIRST_YEAR_CLOSED_KEY)`.
///    Puis (**4-bis**) un compte lu `Revenue` ou `Expense` →
///    `Invariant(FY_OPENING_NON_BALANCE_ACCOUNT_KEY)`, sans rien écrire ni
///    auditer. Un id absent du résultat (inconnu, autre société) n'est pas
///    refusé ici : `INACTIVE_OR_INVALID_ACCOUNTS` de `create_in_tx` (KF-002).
/// 5. [`create_in_tx`] (`enforce_postable = true` — la grille n'offre que des
///    comptes postables, saisie manuelle assistée) : re-lock ré-entrant même tx,
///    validation comptes/équilibre/date, INSERT, audit `journal_entry.created`.
/// 6. `commit`.
///
/// **Note atomicité** : l'écriture d'ouverture n'a aucun `project_id` (DTO sans
/// champ projet) → `create_in_tx` court-circuite l'Étape 0 (validation projets)
/// et ne prend aucun verrou de projet : elle reprend `fiscal_years` (ré-entrant),
/// `accounts` en partage et le compteur de numéros — l'ordre reste sentinelle
/// puis exercice, la convention de Pattern 5, qui réduit la fréquence des
/// interblocages sans les exclure (P3-ECH confirmé) : la route est rejouée
/// (enveloppe `retry_on_deadlock`, Story 15-5e2).
///
/// **Verrous, dans l'ordre** (Story 53-3) : `companies` X → `fiscal_years` X →
/// `accounts` S (les lignes visées, étape 2-bis, avant `count_by_company` pour
/// ne pas ouvrir la vue : #669) → compteur de numéros. Le verrou `accounts` est
/// celui que `validate_lines_accounts_in_tx` prend ensuite : **avancé, non neuf**,
/// donc aucune arête neuve dans le graphe des attentes. Les gestes qui
/// **modifient** un compte existant (dont le retypage, `accounts::update`,
/// `archive_guarded`, `reactivate`, `apply_groups`, et `accounts::create`, qui
/// rend son parent non imputable) prennent `companies` d'abord, en partage, ou
/// en `FOR UPDATE` quand le geste change ou pose des comptes en devise propres
/// (`update`, `create`) : ils s'excluent de cette fonction dès son sentinel.
/// Les créations en lot (`bulk_create`, `bulk_create_from_chart`) n'insèrent
/// que des comptes neufs, qu'aucune requête déjà lancée ne peut viser.
///
/// **Portée exacte de la sérialisation** (Pass 1 BH-1 + Pass 3 BH3-1 code
/// review) : la garde « company vierge » est **company-wide**, donc le verrou
/// qui la protège l'est aussi — **sentinel `companies FOR UPDATE`** en tête de
/// transaction (Pattern 5, idiome projet : `bank_accounts`, `projects`,
/// `invoices`). Ce sentinel sérialise **toutes** les générations d'ouverture
/// concurrentes de la company entre elles, *y compris* quand deux requêtes ont
/// résolu des « premiers exercices » **différents** (un exercice antérieur créé
/// entre les deux pré-checks hors-lock) — sans lui, chacune verrouillerait une
/// ligne `fiscal_years` distincte, les deux liraient `count == 0` et
/// commiteraient un **doublon d'ouverture** (bilan doublé, Pass 3 BH3-1).
/// L'ordre `companies → fiscal_years` suit la convention de Pattern 5
/// (`companies → projects → fiscal_years`), qui réduit la fréquence des
/// interblocages sans les exclure : les flux qui prennent l'exercice avant la
/// sentinelle (rapprochements par règle, ventilation, manuel à projet) en
/// forment l'inverse, et les deux côtés sont rejoués.
///
/// Une écriture normale postée concurremment dans un **autre** exercice ne se
/// sérialise pas avec la génération (elle ne prend pas le sentinel) — mais
/// l'entrelacement est **bénin** : l'état final (ouverture + écriture normale)
/// est identique à l'ordre séquentiel légal « génération puis écriture » ; et
/// toute écriture **commitée avant** le lock est vue par le `count_by_company`
/// sous le lock (→ refus). Résidu restant (une seule génération concurrente à
/// la création d'un exercice antérieur) : **mauvais millésime, pas de doublon**
/// — limitation L4 documentée du story file, remédiation = marqueur L3.
///
/// Les conflits métier sont émis en `DbError::Invariant(<KEY>)` namespacés
/// (pattern D7 de 14-2), re-mappés en messages distincts localisés par
/// `map_opening_balances_error` côté route.
pub async fn create_opening_entry(
    pool: &MySqlPool,
    company_id: i64,
    fiscal_year_id: i64,
    acteur: Acteur,
    new: NewJournalEntry,
) -> Result<JournalEntryWithLines, DbError> {
    use super::fiscal_years::{
        FY_OPENING_ALREADY_HAS_ENTRIES_KEY, FY_OPENING_FIRST_YEAR_CLOSED_KEY,
        FY_OPENING_NON_BALANCE_ACCOUNT_KEY,
    };

    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // Étape 1 (Pass 3 BH3-1) : sentinel company-wide — la garde « company
    // vierge » porte sur TOUTE la company, le verrou qui la protège aussi.
    // Sans lui, deux générations ayant résolu des premiers exercices
    // DIFFÉRENTS verrouilleraient des lignes distinctes et commiteraient un
    // doublon d'ouverture (portée exacte : cf. doc de la fn).
    let company_row: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM companies WHERE id = ? FOR UPDATE")
            .bind(company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
    if company_row.is_none() {
        let _ = tx.rollback().await;
        return Err(DbError::NotFound);
    }

    // Étape 2 : lock de la ligne du premier exercice — statut vivant + borne
    // de dates, et sérialisation avec les écritures concurrentes de CE même
    // exercice ainsi que toute clôture.
    let fy_row: Option<(i64, String)> = sqlx::query_as(
        "SELECT id, status FROM fiscal_years WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(fiscal_year_id)
    .bind(company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_db_error)?;

    let fy_status = match fy_row {
        None => {
            let _ = tx.rollback().await;
            return Err(DbError::NotFound);
        }
        Some((_, status)) => status,
    };

    // Étape 2-bis (Story 53-3, #513) : type des comptes visés, lu SOUS VERROU
    // (`LOCK IN SHARE MODE`) dans la transaction qui écrit — le contrôle fait
    // par le handler, dans une transaction jetée, laissait une fenêtre où un
    // compte retypé en `Revenue`/`Expense` recevait une ligne d'ouverture.
    // Placée **avant** `count_by_company` (première lecture cohérente, qui fige
    // l'instantané REPEATABLE READ) : verrous d'abord, lectures ensuite, refus
    // à leur place (étape 4-bis). Cf. doc de `accounts::lock_types_by_ids_in_tx`.
    let account_ids: Vec<i64> = new.lines.iter().map(|l| l.account_id).collect();
    let types = super::accounts::lock_types_by_ids_in_tx(&mut tx, company_id, &account_ids).await?;

    // Étape 3 : garde « company vierge » SOUS le lock (P3-BH3-1), évaluée
    // AVANT le statut clos (priorité amendée ECH3-2, propagée au chemin
    // d'écriture en Pass 4 — BH4/ECH4 convergés) : sur « clos + écritures »,
    // le POST doit rendre le même verdict que GET /status
    // (`ALREADY_HAS_ENTRIES`), pas le conseil trompeur « rouvrez l'exercice ».
    let count = count_by_company(&mut *tx, company_id).await?;
    if count > 0 {
        let _ = tx.rollback().await;
        return Err(DbError::Invariant(
            FY_OPENING_ALREADY_HAS_ENTRIES_KEY.to_string(),
        ));
    }

    // Étape 4 : statut vivant du premier exercice (après la garde
    // company-vierge — même ordre que le GET /status et le pré-check handler).
    if fy_status == "Closed" {
        let _ = tx.rollback().await;
        return Err(DbError::Invariant(
            FY_OPENING_FIRST_YEAR_CLOSED_KEY.to_string(),
        ));
    }

    // Étape 4-bis (Story 53-3) : refus d'un compte de produits ou de charges,
    // après les gardes « société vierge » et de statut (même ordre des verdicts
    // qu'avant). Un id absent de `types` (inconnu, autre société) n'est pas
    // refusé ici : il retombe dans `InactiveOrInvalidAccounts` de `create_in_tx`
    // (anti-énumération, contrat AC-B de la 14-4).
    if types
        .iter()
        .any(|(_, ty)| ty == "Revenue" || ty == "Expense")
    {
        let _ = tx.rollback().await;
        return Err(DbError::Invariant(
            FY_OPENING_NON_BALANCE_ACCOUNT_KEY.to_string(),
        ));
    }

    // Étape 5 : création atomique dans la même tx (re-lock ré-entrant).
    // Story 37-3a (AC-4 rang 2 bis) : exemptée de la règle d'une devise.
    match create_opening_in_tx(&mut tx, fiscal_year_id, acteur, new, true).await {
        Ok(result) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(result)
        }
        Err(e) => {
            // Best-effort rollback, miroir `create` (l'erreur métier prime).
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Retourne une écriture avec ses lignes, scopée à une company pour
/// éviter toute fuite cross-tenant.
///
/// **P10 defense in depth** : le paramètre `company_id` est obligatoire.
/// Une écriture d'une autre company retourne `None`, jamais de donnée.
/// Pattern à reproduire pour toute future route `GET /journal-entries/:id`.
pub async fn find_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
) -> Result<Option<JournalEntryWithLines>, DbError> {
    let entry_opt = sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(format!(
        "SELECT {ENTRY_COLUMNS} FROM journal_entries WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(map_db_error)?;

    let Some(entry) = entry_opt else {
        return Ok(None);
    };

    let lines = sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
        .bind(entry.id)
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    Ok(Some(JournalEntryWithLines {
        entry,
        lines,
        vat_warnings: Vec::new(),
    }))
}

/// Limites hard sur la pagination (borne défensive, la source canonique
/// est le route handler).
const MAX_LIMIT: i64 = 500;

/// Valeur maximale safe pour un filtre `amount_max` absent, exactement
/// alignée avec le maximum stockable en `DECIMAL(19,4)` : 15 chiffres
/// entiers + 4 décimales = `999'999'999'999'999.9999`.
///
/// Utilisé comme borne supérieure pour une sous-requête `HAVING SUM(debit)
/// BETWEEN ? AND ?` : tout `SUM(debit)` d'une écriture réelle sera
/// strictement inférieur à cette borne.
fn decimal_max_safe() -> Decimal {
    // `from_str` est infaillible pour un literal valide — le `expect`
    // ne panique jamais et sert de documentation d'invariant.
    Decimal::from_str("999999999999999.9999").expect("literal decimal constant must parse")
}

/// Paramètres de recherche, tri et pagination pour `list_by_company_paginated`.
#[derive(Debug, Clone)]
pub struct JournalEntryListQuery {
    pub description: Option<String>,
    /// Ne garder que les écritures **touchant ce compte** (issue #374).
    ///
    /// ⚠️ Le scoping multi-tenant reste porté par `company_id` sur
    /// `journal_entries` : `journal_entry_lines` **n'a pas de `company_id`**, et
    /// la sous-requête ne peut donc pas se scoper elle-même. C'est le `WHERE
    /// company_id` de la requête englobante qui l'enferme.
    pub account_id: Option<i64>,
    pub amount_min: Option<Decimal>,
    pub amount_max: Option<Decimal>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    pub journal: Option<Journal>,
    pub sort_by: SortBy,
    pub sort_dir: SortDirection,
    pub limit: i64,
    pub offset: i64,
}

impl Default for JournalEntryListQuery {
    fn default() -> Self {
        Self {
            description: None,
            account_id: None,
            amount_min: None,
            amount_max: None,
            date_from: None,
            date_to: None,
            journal: None,
            sort_by: SortBy::default(),
            sort_dir: SortDirection::default(),
            limit: 50,
            offset: 0,
        }
    }
}

/// Résultat paginé retourné par `list_by_company_paginated`.
#[derive(Debug)]
pub struct JournalEntryListResult {
    pub items: Vec<JournalEntryWithLines>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

/// Pousse les clauses WHERE dynamiques dans un `QueryBuilder`.
///
/// **CRITIQUE** : cette fonction doit être appelée sur DEUX `QueryBuilder`
/// DISTINCTS (count + items) — un `QueryBuilder` encode un état mutable et
/// ne peut pas être réutilisé après un `build_*`.
///
/// Préconditions : `qb` vient d'être initialisé avec le SELECT préfixe
/// (ex: `QueryBuilder::new("SELECT COUNT(*) FROM journal_entries")`).
fn push_where_clauses(
    qb: &mut QueryBuilder<sqlx::MySql>,
    company_id: i64,
    query: &JournalEntryListQuery,
) {
    qb.push(" WHERE company_id = ");
    qb.push_bind(company_id);

    if let Some(ref desc) = query.description {
        let trimmed = desc.trim();
        if !trimmed.is_empty() {
            // Story 7-4 / KF-005 : `description` migrée vers FULLTEXT BOOLEAN
            // MODE (prefix wildcard auto-append).
            let escaped = escape_boolean_ft(trimmed);
            if escaped.is_empty() {
                // Edge case (Pass 1 F4) : input non-vide entièrement composé
                // d'opérateurs BOOLEAN MODE strippés (ex. `"+++"`). Pas de
                // colonne LIKE-friendly à fallback (description est la seule
                // colonne search). On force 0 résultats : le pré-refactor
                // `LIKE '%+++%'` retournait 0 par construction, on préserve
                // cette sémantique explicitement (pas de retour de toutes
                // les écritures par skip silencieux).
                qb.push(" AND FALSE");
            } else {
                let bool_query = format!("{escaped}*");
                qb.push(" AND MATCH(description) AGAINST(");
                qb.push_bind(bool_query);
                qb.push(" IN BOOLEAN MODE)");
            }
        }
    }

    if let Some(date_from) = query.date_from {
        qb.push(" AND entry_date >= ");
        qb.push_bind(date_from);
    }

    if let Some(date_to) = query.date_to {
        qb.push(" AND entry_date <= ");
        qb.push_bind(date_to);
    }

    if let Some(journal) = query.journal {
        qb.push(" AND journal = ");
        qb.push_bind(journal);
    }

    // Filtre par compte (#374) — le contournement le plus direct au manque de
    // grand livre, et utile en soi : « montre-moi tout ce qui a touché 1020 ».
    // `EXISTS` plutôt que `IN` : il s'arrête à la première ligne trouvée.
    if let Some(account_id) = query.account_id {
        qb.push(
            " AND EXISTS (SELECT 1 FROM journal_entry_lines jel \
             WHERE jel.entry_id = journal_entries.id AND jel.account_id = ",
        );
        qb.push_bind(account_id);
        qb.push(")");
    }

    // Filtre par plage de montants — sous-requête sur la somme des débits
    // par écriture (en partie double, SUM(debit) == SUM(credit)).
    if query.amount_min.is_some() || query.amount_max.is_some() {
        let min_val = query.amount_min.unwrap_or(Decimal::ZERO);
        let max_val = query.amount_max.unwrap_or_else(decimal_max_safe);
        qb.push(" AND id IN (SELECT entry_id FROM journal_entry_lines GROUP BY entry_id HAVING SUM(debit) BETWEEN ");
        qb.push_bind(min_val);
        qb.push(" AND ");
        qb.push_bind(max_val);
        qb.push(")");
    }
}

/// Liste paginée des écritures d'une company avec filtres et tri.
///
/// Deux queries séquentielles :
/// 1. `SELECT COUNT(*)` avec les filtres (pour le total).
/// 2. `SELECT ... ORDER BY ... LIMIT OFFSET` avec les filtres (pour les items).
///
/// Les lignes sont chargées ensuite via des SELECTs N+1 (acceptable pour
/// `limit <= 500` et un volume PME).
pub async fn list_by_company_paginated(
    pool: &MySqlPool,
    company_id: i64,
    query: JournalEntryListQuery,
) -> Result<JournalEntryListResult, DbError> {
    // Clamp défensif — la source de vérité est le route handler.
    let clamped_limit = query.limit.clamp(1, MAX_LIMIT);
    let clamped_offset = query.offset.max(0);

    // --- Query 1 : count total (deux QueryBuilder distincts, critique) ---
    let mut count_qb: QueryBuilder<sqlx::MySql> =
        QueryBuilder::new("SELECT COUNT(*) FROM journal_entries");
    push_where_clauses(&mut count_qb, company_id, &query);

    let total: i64 = count_qb
        .build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(map_db_error)?;

    // --- Query 2 : items paginés ---
    let mut items_qb: QueryBuilder<sqlx::MySql> =
        QueryBuilder::new(format!("SELECT {ENTRY_COLUMNS} FROM journal_entries"));
    push_where_clauses(&mut items_qb, company_id, &query);

    // ORDER BY secondaire stable sur entry_number DESC pour éviter
    // les rangs instables en cas de dates/journaux identiques.
    let sort_col = query.sort_by.as_sql_column();
    let sort_dir_sql = query.sort_dir.as_sql_keyword();
    items_qb.push(format!(
        " ORDER BY {sort_col} {sort_dir_sql}, entry_number DESC LIMIT "
    ));
    items_qb.push_bind(clamped_limit);
    items_qb.push(" OFFSET ");
    items_qb.push_bind(clamped_offset);

    let entries: Vec<JournalEntry> = items_qb
        .build_query_as::<JournalEntry>()
        .fetch_all(pool)
        .await
        .map_err(map_db_error)?;

    // --- Charger les lignes de chaque entry (N+1 acceptable limit ≤ 500) ---
    let mut items = Vec::with_capacity(entries.len());
    for entry in entries {
        let lines =
            sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
                .bind(entry.id)
                .fetch_all(pool)
                .await
                .map_err(map_db_error)?;
        items.push(JournalEntryWithLines {
            entry,
            lines,
            vat_warnings: Vec::new(),
        });
    }

    Ok(JournalEntryListResult {
        items,
        total,
        offset: clamped_offset,
        limit: clamped_limit,
    })
}

/// Helper — produit un snapshot JSON d'une écriture (en-tête + lignes)
/// pour l'audit log (`before`/`after`).
///
/// Contient les champs utiles pour une reconstitution partielle :
/// id, entryNumber, entryDate, journal, description, version, lines.
/// Les montants sont sérialisés comme strings (évite erreurs d'arrondi JSON).
///
/// Visible du crate (Story 82-2a, AC-8) : l'audit du geste « attributs de
/// ligne » porte le même instantané que le `PUT`.
pub(crate) fn entry_snapshot_json(
    entry: &JournalEntry,
    lines: &[JournalEntryLine],
) -> serde_json::Value {
    serde_json::json!({
        "id": entry.id,
        "entryNumber": entry.entry_number,
        "entryDate": entry.entry_date.to_string(),
        "journal": entry.journal.as_str(),
        "description": entry.description,
        "version": entry.version,
        "lines": lines.iter().map(line_snapshot_json).collect::<Vec<_>>()
    })
}

/// Une ligne de l'instantané d'audit. Story 37-3a (AC-8) : la clé `foreign`
/// (`{ currency, amount, rate, rateSource }`, devise lue sur le compte) n'est
/// posée que pour une ligne en devise — l'audit d'une écriture CHF reste
/// identique octet pour octet.
fn line_snapshot_json(l: &JournalEntryLine) -> serde_json::Value {
    let mut v = serde_json::json!({
        "lineOrder": l.line_order,
        "accountId": l.account_id,
        "debit": l.debit.to_string(),
        "credit": l.credit.to_string(),
        "projectId": l.project_id,
    });
    if let Some(f) = l.foreign() {
        v["foreign"] = serde_json::json!({
            "currency": f.currency,
            "amount": f.amount.normalize().to_string(),
            "rate": f.rate.normalize().to_string(),
            "rateSource": f.source.as_str(),
        });
    }
    // Story tva1-4a (AC-3) : la clé `vat` n'est posée que pour une ligne codée
    // — l'audit d'une écriture sans TVA reste identique à l'octet. Lue sur les
    // colonnes (un rôle illisible s'écrit tel quel, il ne disparaît pas).
    if let Some(code_id) = l.vat_code_id {
        let mut vat = serde_json::json!({
            "codeId": code_id,
            "role": l.vat_role,
            "group": l.vat_group,
        });
        if let Some(base) = l.vat_base_amount {
            vat["baseAmount"] = serde_json::Value::String(base.to_string());
        }
        // Story 86-3b (AC-6) : `activityId` seulement quand il est posé — l'audit
        // d'une ligne sans activité reste identique à l'octet.
        if let Some(activity_id) = l.vat_activity_id {
            vat["activityId"] = activity_id.into();
        }
        v["vat"] = vat;
    }
    v
}

// ---------------------------------------------------------------------------
// Modification d'une écriture (Story 15-8a, #532)
// ---------------------------------------------------------------------------

/// Les traces d'annulation d'une facture fournisseur qui peuvent nommer un
/// **paiement détaché** — fragment SQL **partagé** (Story v0172-annulees, #868,
/// AC-6, V2-12) par les deux seules lectures de ce lien : [`modification_guard`]
/// (de l'écriture vers la facture annulée qui la nomme) et
/// `supplier_invoices::unvalidate_in_tx` (de la facture vers les paiements que
/// nomment ses traces). Chacune ajoute son propre `AND …`.
///
/// Lie, dans l'ordre : `al.company_id`, `si.company_id`. Borné par société des
/// deux côtés (filtre strict du journal d'audit).
pub(crate) const DETACHED_SETTLEMENT_TRACES: &str = "supplier_invoices si \
     JOIN audit_log al ON al.entity_type = 'supplier_invoice' AND al.entity_id = si.id \
      AND al.action = 'supplier_invoice.cancelled' AND al.company_id = ? \
     WHERE si.company_id = ?";

/// L'identifiant du paiement détaché d'une trace de [`DETACHED_SETTLEMENT_TRACES`]
/// — **une chaîne** (`JSON_VALUE`), `NULL` pour une facture annulée non payée.
/// ⛔ Le seul site du dépôt qui lit ce chemin JSON (contrôle d'AC-6).
pub(crate) const DETACHED_SETTLEMENT_ENTRY: &str =
    "JSON_VALUE(al.details_json, '$.settlementJournalEntryId')";

/// **Garde d'écriture** de la modification (Story 15-8a, D2) : ce qui empêche
/// une écriture d'être modifiée, hors exercices clos et verrou de période.
///
/// Rend le **premier** motif de [`reversal_blockers`] **hors**
/// `AccountArchived` — l'inventaire des propriétaires n'est pas réécrit ; un
/// compte archivé n'est pas un gel (on le remplace, et l'enregistrement le
/// refuse tant qu'il reste) — sinon le **paiement détaché** d'une facture
/// fournisseur annulée (C-15-8-20), sinon `None`.
///
/// ⛔ **Une connexion, pas un `Executor` générique** (C-15-8-24) : le corps
/// enchaîne plusieurs lectures ([`reversal_blockers`] en fait deux), ce qu'un
/// exécuteur consommé par valeur interdit. Une connexion se reprête
/// (`&mut *conn`). [`update`] passe sa transaction (déréférencée en connexion)
/// — la garde se lit DANS la transaction, sous le verrou de l'écriture ;
/// [`modification_blocker`] passe la transaction de lecture de la route.
///
/// # Le paiement détaché — une lecture d'AUDIT, palliatif de #541
///
/// `supplier_invoices::cancel_in_tx` annule une facture fournisseur **payée** en
/// contre-passant l'achat **sans** contre-passer le règlement, puis remet
/// `settlement_journal_entry_id` à `NULL` : plus aucune colonne ne référence ce
/// paiement. La seule trace en base est l'audit du geste,
/// `supplier_invoice.cancelled`, `details_json.settlementJournalEntryId`. On la
/// lit ici. Trois réserves, assumées (C-15-8-25) :
///
/// 1. elle **révise** l'arbitrage de la 25-3-c (« règlement libre, comme si
///    aucune facture n'y était liée ») : ce paiement devient gelé à la
///    modification, mais reste **contre-passable** ;
/// 2. **faux positif possible après restauration** : l'import d'un
///    `.keshbackup` fusionne `audit_log` ; une trace d'une **autre histoire**
///    peut se joindre par `entity_id` à une facture `cancelled` restaurée qui
///    porte le même `id`. Improbable, limite dite au manuel administrateur. Le
///    filtre `si.status = 'cancelled'` neutralise le cas bénin (archive plus
///    ancienne de la même installation, où la facture est encore `paid`) ;
/// 3. **coût** : `JSON_VALUE(...)` ne s'indexe pas — la requête balaie les
///    factures annulées de la société et leurs lignes d'audit
///    (`idx_audit_log_entity`), à chaque `GET` de fiche et chaque `PUT`.
///    Acceptable au volume actuel ; argument de plus pour #541.
///
/// Bornée par société **des deux côtés** (`si.company_id`, `al.company_id`,
/// filtre strict du journal d'audit) : une trace sans société n'est pas lue —
/// faux négatif résiduel, nommé.
///
/// ⚠️ `JSON_VALUE` rend une **chaîne** : l'identifiant est lié en chaîne, pour
/// une comparaison exacte plutôt qu'une conversion numérique implicite.
///
/// ⚠️ **Réserve 2, étendue par la Story v0172-annulees** (#868, limite L2) : la
/// même trace étrangère peut aussi faire **refuser le repassage en brouillon**
/// d'une facture annulée restaurée (`SUPPLIER_INVOICE_DETACHED_PAYMENT`), en
/// désignant un paiement sans rapport — la lecture est partagée
/// ([`DETACHED_SETTLEMENT_TRACES`]). Et c'est pourquoi la dévalidation d'une
/// annulée **refuse** tant que le paiement nommé existe non contre-passé : ce
/// gel lit la facture **par son statut** `cancelled`, et un brouillon le
/// lèverait en silence.
pub async fn modification_guard(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
) -> Result<Option<ModificationGuard>, DbError> {
    // ⚠️ `AccountArchived` est le DERNIER motif de `reversal_blockers` : le
    // filtrer ne change pas le premier motif restant. Ne pas réordonner — la
    // précédence est celle de la contre-passation (24-4a D6).
    let owned = reversal_blockers(&mut *conn, company_id, id)
        .await?
        .into_iter()
        .find(|(blocker, _, _)| *blocker != ReversalBlocker::AccountArchived);
    if let Some((blocker, document_id, document_label)) = owned {
        return Ok(Some(ModificationGuard::Owned {
            blocker,
            document_id,
            document_label,
        }));
    }

    // Story 87-3a (revue P4, M-1, D-18) — une écriture de transition convenu ↔
    // reçu, ou sa contre-passation : elle ne se modifie ni ne se supprime.
    if let Some(year) = super::vat_mode_transitions::annee_de_l_ecriture_de_transition_in(
        &mut *conn, company_id, id,
    )
    .await?
    {
        return Ok(Some(ModificationGuard::VatTransitionEntry { year }));
    }

    let detached: Option<(i64, Option<String>, Option<String>)> =
        sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT si.id, si.internal_number, si.supplier_invoice_number \
         FROM {DETACHED_SETTLEMENT_TRACES} \
           AND si.status = 'cancelled' AND {DETACHED_SETTLEMENT_ENTRY} = ? \
         ORDER BY si.id LIMIT 1"
        )))
        .bind(company_id)
        .bind(company_id)
        .bind(id.to_string())
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?;

    Ok(detached.map(|(supplier_invoice_id, interne, fournisseur)| {
        ModificationGuard::DetachedSupplierSettlement {
            supplier_invoice_id,
            supplier_invoice_label: kesh_core::invoice_format::supplier_invoice_short_label(
                interne.as_deref(),
                fournisseur.as_deref(),
            ),
        }
    }))
}

/// Convertit une garde d'écriture en refus (Story 15-8a, D2) : une écriture
/// **contre-passée** garde le code de la 24-4a, [`DbError::EntryIsReversed`] ;
/// toute autre garde rend [`DbError::EntryNotModifiable`]. Partagée par
/// [`update`] et — Story 15-8b — par la suppression.
pub fn modification_refusal(guard: ModificationGuard) -> DbError {
    match guard {
        ModificationGuard::Owned {
            blocker: ReversalBlocker::AlreadyReversed,
            ..
        } => DbError::EntryIsReversed,
        other => DbError::EntryNotModifiable(other),
    }
}

// ---------------------------------------------------------------------------
// Story 88-2 — les gels, une décision (`kesh_core::accounting::freezes`)
// ---------------------------------------------------------------------------

/// Les faits du **rang précoce** d'un écrivain (AC-3) : l'exercice de
/// l'écriture (statut seul — les écrivains ne lisent pas son nom) et
/// l'exercice postérieur clos. ⛔ Ni borne des livres ni bornes de compte : le
/// verrou de période et les gels de compte parlent à leur propre position.
fn fiscal_year_facts(closed: bool, later_closed: Option<(i64, String)>) -> GelFacts {
    GelFacts {
        fiscal_year: Some(FiscalYearFact { closed, name: None }),
        later_closed,
        ..GelFacts::default()
    }
}

/// **La** conversion d'un gel en refus d'écrivain (Story 88-2, AC-3), avec la
/// date tentée de l'état qui porte ce gel. Les gels de compte passent par le
/// constructeur unique de [`DbError::AccountFrozen`]
/// (`accounts::freeze_refusal`).
///
/// Story 84-2 (AC-7) — **le seul** constructeur de [`DbError::VatReturnFrozen`]
/// et de [`DbError::VatPeriodFiled`] (`attempted` = la date de l'état qui
/// refuse).
pub(crate) fn refusal_of(gel: &Gel, attempted: NaiveDate) -> DbError {
    match gel {
        Gel::FiscalYearClosed { .. } => DbError::FiscalYearClosed,
        Gel::LaterFiscalYearClosed {
            fiscal_year_id,
            fiscal_year_name,
        } => DbError::LaterFiscalYearClosed {
            fiscal_year_id: *fiscal_year_id,
            fiscal_year_name: fiscal_year_name.clone(),
        },
        Gel::PeriodLocked { through } => DbError::PeriodLocked {
            locked_through: *through,
            attempted,
        },
        Gel::AccountFrozenFull { .. } | Gel::AccountFrozenAmounts { .. } => match gel.frozen_by() {
            Some(by) => super::accounts::freeze_refusal(by, attempted),
            None => DbError::Invariant(format!("gel de compte sans compte : {gel:?}")),
        },
        Gel::VatReturnFrozen {
            vat_return_id,
            period_start,
            period_end,
        } => DbError::VatReturnFrozen {
            vat_return_id: *vat_return_id,
            period_start: *period_start,
            period_end: *period_end,
        },
        Gel::VatPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            ..
        } => DbError::VatPeriodFiled {
            vat_return_id: *vat_return_id,
            period_start: *period_start,
            period_end: *period_end,
            attempted,
        },
    }
}

/// Le **jugement du gel de TVA** d'une écriture à créer, tel que l'étape 1-tva
/// de [`create_in_tx`] le fait (Story 85-5, AC-1 ; correctif #2167) : sans ligne
/// codée (`codee` faux), rien n'est lu (permis) ; sinon les décomptes déposés
/// dont la période couvre `date` sont lus ([`faits_gel_tva_a_la_creation`], en
/// `lecture`) et [`refuse_frozen`] rend `VAT_PERIOD_FILED` si l'un la gèle. Seuls
/// les faits de TVA sont jugés : l'exercice, le verrou de période et les bornes
/// de gel des comptes restent ceux de `create_in_tx`.
///
/// Appelée par la décision de codage d'une diminution
/// ([`super::diminutions_tva::juger_gel_version_codee`]) et par celle du solde
/// d'une facture ([`super::solde_tva::decider_codage_du_solde`], bras (c)), qui
/// **lisent** ainsi le gel avant de choisir entre la version codée et le repli
/// non codé : le repli ne contourne jamais le gel de la version codée.
///
/// Story 85-5, revue de code P3 (M1) — **la même fonction** annonce, en lecture
/// `Conseil`, le gel de la contre-passation d'une écriture codée qu'on annule
/// (queue commune, [`super::settlement_cancellation::settlement_entry_cancel_blocker`],
/// rang `VatPeriodFiled`) : `cancellable` lit le gel que le socle opposera au clic.
///
/// `account_ids` n'a d'effet que si les faits de gel portent des bornes de
/// compte : [`faits_gel_tva_a_la_creation`] n'en lit aucune, si bien que la
/// liste est aujourd'hui inerte ; seule la période de TVA déposée est jugée.
pub(crate) async fn refuser_si_periode_tva_deposee(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    date: NaiveDate,
    account_ids: &[i64],
    codee: bool,
    lecture: Lecture,
) -> Result<(), DbError> {
    let faits = faits_gel_tva_a_la_creation(conn, company_id, date, codee, lecture).await?;
    refuse_frozen(
        &faits,
        &[EtatEcriture {
            date,
            account_ids,
            coded: true,
        }],
        Gesture::Amounts,
    )
}

/// La **lecture** des faits de gel de TVA d'une écriture à créer, partagée par
/// l'étape 1-tva de [`create_in_tx`] et par [`refuser_si_periode_tva_deposee`] :
/// sans ligne codée (`codee` faux), rien n'est lu (aucun gel de TVA ne refuse
/// alors une création) et les faits sont vides ; sinon les décomptes déposés
/// dont la période couvre `date` sont lus par [`vat_gel_facts`], en `lecture`.
/// Le jugement ([`refuse_frozen`]) reste à l'appelant, à son rang.
async fn faits_gel_tva_a_la_creation(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    date: NaiveDate,
    codee: bool,
    lecture: Lecture,
) -> Result<GelFacts, DbError> {
    if codee {
        vat_gel_facts(conn, company_id, None, &[date], lecture).await
    } else {
        Ok(GelFacts::default())
    }
}

/// Les faits de gel des décomptes de TVA (Story 84-2, AC-5) : la lecture
/// unique ([`super::vat_returns::filed_freeze_facts_in_tx`]) devenue
/// [`GelFacts`] pour l'écriture `entry_id` (`None` à la création).
async fn vat_gel_facts(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    entry_id: Option<i64>,
    dates: &[NaiveDate],
    lecture: Lecture,
) -> Result<GelFacts, DbError> {
    let ids: Vec<i64> = entry_id.into_iter().collect();
    let f = super::vat_returns::filed_freeze_facts_in_tx(conn, company_id, &ids, dates, lecture)
        .await?;
    Ok(GelFacts {
        vat_returns_counting: entry_id.map(|id| f.counting_of(id)).unwrap_or_default(),
        vat_returns_filed: f.filed,
        vat_periods_reopened: f.reopened,
        ..GelFacts::default()
    })
}

/// **Une** décision d'écrivain (Story 88-2, AC-1 bis, AC-3) : les gels de
/// chaque état (`gels_from_facts`, un appel par état), concaténés dans l'ordre
/// reçu — au `PUT`, « avant » puis « après » —, jugés par **un** appel à
/// `writer_refusal` ; la cause retenue est convertie en refus avec la date de
/// son état. Tout verdict autre que `Allowed` est un refus : l'écrivain n'a
/// aucun canal d'accusé.
fn refuse_frozen(
    faits: &GelFacts,
    etats: &[EtatEcriture<'_>],
    geste: Gesture,
) -> Result<(), DbError> {
    let mut gels: Vec<Gel> = Vec::new();
    let mut dates: Vec<NaiveDate> = Vec::new();
    for etat in etats {
        for gel in freezes::gels_from_facts(faits, *etat) {
            gels.push(gel);
            dates.push(etat.date);
        }
    }
    match freezes::writer_refusal(&gels, geste) {
        Some(i) => Err(refusal_of(&gels[i], dates[i])),
        None => Ok(()),
    }
}

/// Mode de lecture d'une garde — **une** requête, un paramètre : pas deux
/// fonctions qui divergeraient. Employé par `lettering_guard` (ce module) et,
/// depuis la Story 88-1b, par la lecture des bornes de gel
/// (`accounts::freeze_bounds_in_tx`), si bien que le refus d'un geste et la
/// prédiction d'une lecture lisent par le même code.
///
/// Visible du crate (Story 88-1b, AC-3) : appelants dans `journal_entries`,
/// `accounts`, `letterings` et `project_reassignment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lecture {
    /// Lecture verrouillante, dont le verrou est celui de l'appelant (`FOR
    /// UPDATE` pour les lignes du lettrage, `LOCK IN SHARE MODE` pour les
    /// bornes d'un compte) — dans les transactions des gestes, sous le verrou
    /// de l'en-tête (défense en profondeur : une lecture courante ne dépend
    /// d'aucune vue).
    Verrouillante,
    /// Sans verrou — [`modification_blocker`] et la lecture détaillée d'un
    /// lettrage (`letterings::find_group_detail`), dans la transaction de
    /// lecture de la route : l'écran conseille, le geste tranche. Une lecture
    /// verrouillante y attendrait derrière tout geste en cours.
    Conseil,
}

/// Les lignes d'une écriture (identifiant, marque), par `uq_jel_entry_order` /
/// `idx_jel_entry`. ⛔ Ni `ORDER BY id`, ni `LIMIT`, ni filtre sur
/// `lettering_key` : sous `FOR UPDATE` en `REPEATABLE READ`, un plan qui
/// parcourrait la clé primaire verrouillerait chaque ligne parcourue — la
/// table entière à chaque `PUT`. Le premier groupe se choisit en Rust.
const LETTERING_GUARD_SQL: &str =
    "SELECT id, lettering_key FROM journal_entry_lines WHERE entry_id = ?";

/// **Marque de lettrage** (Story 15-1a-ii, AC8) : une écriture dont **une**
/// ligne est lettrée ne se modifie ni ne se supprime — elle se délettre
/// d'abord. Rend [`ModificationGuard::Lettered`] avec le code du **premier**
/// groupe (ordre `id` des lignes), `None` si aucune ligne n'est lettrée.
///
/// ⛔ **Fonction DISTINCTE de [`modification_guard`]** : `delete_in_tx` n'évalue
/// celle-ci que sous `enforce_ownership`, alors que la marque est une étape
/// **propre et inconditionnelle** — elle tient aussi sous la dévalidation
/// d'une facture (`enforce_ownership = false`), où elle est inatteignable
/// aujourd'hui (une facture lettrée a un règlement ou un avoir, refusés avant).
///
/// ⛔ **Rang : après tout refus que le délettrage ne peut lever** (C126) —
/// après le verrou de période sur les trois chemins (`delete_in_tx` étape
/// 3-quinquies, `update_in_tx` étape 7-bis, [`modification_blocker`] dernier).
/// Quand elle parle, l'écriture est en période ouverte et n'appartient à
/// aucune pièce : son groupe est `manual`, et le délettrage que le message
/// prescrit aboutit (hors geste concurrent).
///
/// ⛔ **Non scopée par société, donc PRIVÉE au module** (revue de code P1,
/// B-3/E-1) : la requête ne lit que `journal_entry_lines` par `entry_id`, et
/// c'est l'appelant qui a déjà établi que l'écriture `id` appartient à la
/// société (verrou joint ou lecture de l'en-tête). Une jointure sur
/// `journal_entries.company_id` aurait fermé le trou pour un appelant futur,
/// mais sous `FOR UPDATE` son plan peut partir de l'index de société et
/// verrouiller les en-têtes qu'il parcourt — d'où la visibilité restreinte
/// plutôt qu'un verrou de plus. Un appelant hors de ce module passe par
/// [`update`], [`delete_by_id`] ou [`modification_blocker`], qui scopent.
async fn lettering_guard(
    conn: &mut sqlx::MySqlConnection,
    id: i64,
    lecture: Lecture,
) -> Result<Option<ModificationGuard>, DbError> {
    let sql = match lecture {
        Lecture::Verrouillante => format!("{LETTERING_GUARD_SQL} FOR UPDATE"),
        Lecture::Conseil => LETTERING_GUARD_SQL.to_string(),
    };
    let lignes: Vec<(i64, Option<i64>)> = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?;
    Ok(lignes
        .into_iter()
        .filter_map(|(line_id, key)| key.map(|k| (line_id, k)))
        .min_by_key(|(line_id, _)| *line_id)
        .map(|(_, key)| ModificationGuard::Lettered {
            code: super::letterings::code_of(key),
        }))
}

/// Ce que l'écran dit d'une écriture (Story 88-2, AC-6) : le motif qui
/// interdit de la modifier ([`ModificationBlocker`], `None` : modifiable) et,
/// geste par geste, ce que ses gels permettent ([`EditPermission`]) — **un**
/// calcul, sur les mêmes faits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModificationState {
    pub blocker: Option<ModificationBlocker>,
    pub permission: EditPermission,
}

/// **La** lecture des faits de gel d'une écriture **existante**, pour l'écran
/// seul (Story 88-2, AC-2) : l'exercice et son nom, l'exercice postérieur clos
/// (lu seulement si l'exercice de l'écriture est ouvert, comme avant), la borne
/// des livres, les bornes des comptes de ses lignes — scopés par société, en
/// [`Lecture::Conseil`] (aucun verrou), dans la transaction de lecture de
/// l'appelant. Rend aussi la date et les comptes de l'écriture (son état).
///
/// ⛔ Les écrivains ne l'appellent pas : ils lisent leurs faits à leurs rangs,
/// sous leurs verrous.
async fn screen_freeze_facts(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
) -> Result<FaitsEcran, DbError> {
    screen_freeze_facts_many(conn, company_id, &[id])
        .await?
        .remove(&id)
        .ok_or(DbError::NotFound)
}

/// Les faits d'écran d'une écriture ([`screen_freeze_facts_many`]) : ses faits
/// de gel, sa date, les comptes de ses lignes et si l'une d'elles porte un code
/// TVA (Story 84-2, AC-5 : structure nommée).
#[derive(Debug, Clone)]
pub(crate) struct FaitsEcran {
    pub faits: GelFacts,
    pub date: NaiveDate,
    pub comptes: Vec<i64>,
    /// Au moins une ligne porte `vat_code_id` (C-2-7).
    pub coded: bool,
}

impl FaitsEcran {
    /// L'état de l'écriture, tel que les gels le jugent.
    pub(crate) fn etat(&self) -> EtatEcriture<'_> {
        EtatEcriture {
            date: self.date,
            account_ids: &self.comptes,
            coded: self.coded,
        }
    }

    /// Les gels de l'écriture, et ce qu'ils permettent.
    pub(crate) fn permission(&self) -> EditPermission {
        freezes::edit_permission(&freezes::gels_from_facts(&self.faits, self.etat()))
    }
}

/// [`screen_freeze_facts`] **en lot** (Story 82-3b, AC-3) : les faits d'écran
/// de plusieurs écritures en un **nombre borné** de requêtes, quel que soit le
/// nombre d'écritures — les écritures et leurs exercices (une requête),
/// l'exercice postérieur clos **par exercice ouvert distinct**, la borne des
/// livres (une), les comptes des lignes (une), les bornes de gel de tous ces
/// comptes (une, [`super::accounts::freeze_bounds_in_tx`] en
/// [`Lecture::Conseil`]), et, depuis la Story 84-2 (AC-5), les faits des
/// décomptes de TVA déposés de toutes ces écritures et de leurs dates (deux
/// requêtes au plus, [`super::vat_returns::filed_freeze_facts_in_tx`] en
/// [`Lecture::Conseil`]). Sans verrou, dans la transaction de lecture de
/// l'appelant ; scopé par société. Une écriture absente (ou d'une autre
/// société) manque au résultat. Les faits de chaque écriture sont **ceux**
/// de la lecture unitaire : bornes des seuls comptes de ses lignes, décomptes
/// qui la comptent, décomptes et périodes rouvertes qui couvrent sa date.
pub(crate) async fn screen_freeze_facts_many(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    entry_ids: &[i64],
) -> Result<std::collections::HashMap<i64, FaitsEcran>, DbError> {
    use std::collections::HashMap;
    let mut ids = entry_ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let marques = vec!["?"; ids.len()].join(", ");
    let sql = format!(
        "SELECT je.id, fy.id, fy.status, fy.start_date, fy.name, je.entry_date \
         FROM journal_entries je \
         JOIN fiscal_years fy ON fy.id = je.fiscal_year_id AND fy.company_id = je.company_id \
         WHERE je.company_id = ? AND je.id IN ({marques})"
    );
    type Ligne = (i64, i64, String, NaiveDate, String, NaiveDate);
    let mut q = sqlx::query_as::<_, Ligne>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in &ids {
        q = q.bind(id);
    }
    let ecritures = q.fetch_all(&mut *conn).await.map_err(map_db_error)?;
    if ecritures.is_empty() {
        return Ok(HashMap::new());
    }

    // L'exercice postérieur clos, une lecture par exercice ouvert distinct.
    let mut posterieurs: HashMap<i64, Option<(i64, String)>> = HashMap::new();
    for (_, fy_id, status, start, _, _) in &ecritures {
        if status == "Closed" || posterieurs.contains_key(fy_id) {
            continue;
        }
        let later = super::fiscal_years::find_later_closed(&mut *conn, company_id, *start)
            .await?
            .map(|later| (later.id, later.name));
        posterieurs.insert(*fy_id, later);
    }
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?
            .flatten();
    let presentes: Vec<i64> = ecritures.iter().map(|e| e.0).collect();
    let sql = format!(
        "SELECT entry_id, account_id, vat_code_id IS NOT NULL FROM journal_entry_lines \
         WHERE entry_id IN ({})",
        vec!["?"; presentes.len()].join(", ")
    );
    let mut q = sqlx::query_as::<_, (i64, i64, bool)>(sqlx::AssertSqlSafe(sql.as_str()));
    for id in &presentes {
        q = q.bind(id);
    }
    let mut comptes_par_ecriture: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut codees: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for (entry_id, account_id, codee) in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
        comptes_par_ecriture
            .entry(entry_id)
            .or_default()
            .push(account_id);
        if codee {
            codees.insert(entry_id);
        }
    }
    let tous: Vec<i64> = comptes_par_ecriture.values().flatten().copied().collect();
    let bornes =
        super::accounts::freeze_bounds_in_tx(conn, company_id, &tous, Lecture::Conseil).await?;
    let dates: Vec<NaiveDate> = ecritures.iter().map(|e| e.5).collect();
    let tva = super::vat_returns::filed_freeze_facts_in_tx(
        conn,
        company_id,
        &presentes,
        &dates,
        Lecture::Conseil,
    )
    .await?;

    let mut out = HashMap::with_capacity(ecritures.len());
    for (id, fy_id, status, _, fy_name, entry_date) in ecritures {
        let closed = status == "Closed";
        let comptes = comptes_par_ecriture.remove(&id).unwrap_or_default();
        let accounts = bornes
            .iter()
            .filter(|(a, _, _)| comptes.contains(a))
            .cloned()
            .collect();
        let later_closed = if closed {
            None
        } else {
            posterieurs.get(&fy_id).cloned().flatten()
        };
        // Les faits de TVA de cette écriture : ceux de la lecture unitaire
        // (décomptes et périodes rouvertes qui couvrent SA date).
        let couvre = |debut: NaiveDate, fin: NaiveDate| debut <= entry_date && entry_date <= fin;
        out.insert(
            id,
            FaitsEcran {
                faits: GelFacts {
                    fiscal_year: Some(FiscalYearFact {
                        closed,
                        name: Some(fy_name),
                    }),
                    later_closed,
                    books_locked_through,
                    accounts,
                    vat_returns_filed: tva
                        .filed
                        .iter()
                        .filter(|d| couvre(d.period_start, d.period_end))
                        .cloned()
                        .collect(),
                    vat_returns_counting: tva.counting_of(id),
                    vat_periods_reopened: tva
                        .reopened
                        .iter()
                        .filter(|r| couvre(r.period_start, r.period_end))
                        .cloned()
                        .collect(),
                },
                date: entry_date,
                comptes,
                coded: codees.contains(&id),
            },
        );
    }
    Ok(out)
}

/// **Motif d'écran et permission** (Story 15-8a, D8 ; Story 88-2, AC-6) :
/// pourquoi la fiche n'offre pas « Modifier », et ce que les gels permettent.
///
/// Les faits se lisent **une fois** ([`screen_freeze_facts`]) et deviennent
/// l'[`EditPermission`] ; le motif se lit sur ce même calcul pour ses rangs de
/// gel. Ordre du motif = celui des refus du `PUT` qui ne dépendent pas du
/// corps : exercice clos, exercice postérieur clos, garde d'écriture
/// ([`modification_guard`]), réévaluation, **gel complet d'un compte** (Story
/// 88-2, juste avant le verrou), verrou de période sur la date **présente**,
/// puis la marque de lettrage (`lettering_guard`, Story 15-1a-ii), en dernier.
/// Le gel des montants ne produit **aucun** motif : un `PUT` d'attributs y
/// passe ; c'est `permission.amounts` qui dit qu'on n'y supprime ni ne déplace
/// rien. De même les deux gels d'un décompte de TVA déposé (Story 84-2, C-2-6) :
/// journal, libellé et comptes analytiques restent modifiables, et
/// `permission` dit ce qui est figé.
///
/// Lecture **sans verrou**, dans la transaction de lecture de l'appelant —
/// un instantané pour toutes ses lectures (Story 15-1b-0, D2 ; en `REPEATABLE
/// READ`, niveau par défaut d'InnoDB que Kesh ne configure pas) : l'écran
/// conseille, le `PUT` tranche — sous verrou.
///
/// ⛔ **Une transaction, pas une connexion** (C-15-1b-0-4) : avec une
/// connexion, un `pool.acquire()` compilerait et rouvrirait un instantané par
/// lecture ; le type fait du compilateur la garde de ce lecteur.
///
/// Écriture introuvable (ou d'une autre société) → [`DbError::NotFound`].
pub async fn modification_state(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
) -> Result<ModificationState, DbError> {
    let conn: &mut sqlx::MySqlConnection = tx;

    let permission = screen_freeze_facts(&mut *conn, company_id, id)
        .await?
        .permission();
    let gel = |pred: fn(&Gel) -> bool| permission.freezes.iter().find(|g| pred(g)).cloned();

    let blocker = 'motif: {
        if gel(|g| matches!(g, Gel::FiscalYearClosed { .. })).is_some() {
            break 'motif Some(ModificationBlocker::FiscalYearClosed);
        }
        if let Some(Gel::LaterFiscalYearClosed {
            fiscal_year_name, ..
        }) = gel(|g| matches!(g, Gel::LaterFiscalYearClosed { .. }))
        {
            break 'motif Some(ModificationBlocker::LaterFiscalYearClosed { fiscal_year_name });
        }
        if let Some(guard) = modification_guard(&mut *conn, company_id, id).await? {
            break 'motif Some(ModificationBlocker::Guard(guard));
        }
        // Story 37-3a (AC-7) — l'écriture de réévaluation, au rang de l'étape
        // 3-bis du `PUT` : après la garde d'écriture, avant le verrou de période
        // et la marque de lettrage.
        if has_revaluation_line(&mut *conn, id).await? {
            break 'motif Some(ModificationBlocker::FxRevaluation);
        }
        // Story 88-2 (AC-6) — le gel complet, juste avant le verrou de période.
        if let Some(motif) = gel(|g| matches!(g, Gel::AccountFrozenFull { .. }))
            .and_then(ModificationBlocker::account_frozen_full)
        {
            break 'motif Some(motif);
        }
        if let Some(Gel::PeriodLocked { through }) = gel(|g| matches!(g, Gel::PeriodLocked { .. }))
        {
            break 'motif Some(ModificationBlocker::PeriodLocked {
                locked_through: through,
            });
        }
        // Story 15-1a-ii (AC8) — la marque de lettrage, DERNIER motif (C126).
        if let Some(guard) = lettering_guard(&mut *conn, id, Lecture::Conseil).await? {
            break 'motif Some(ModificationBlocker::Guard(guard));
        }
        None
    };
    Ok(ModificationState {
        blocker,
        permission,
    })
}

/// **Motif d'écran** seul (Story 15-8a, D8) — enveloppe de
/// [`modification_state`] (Story 88-2, AC-6), gardée pour ses appelants qui
/// n'ont pas l'usage de la permission. Mêmes lectures, même ordre.
pub async fn modification_blocker(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
) -> Result<Option<ModificationBlocker>, DbError> {
    Ok(modification_state(tx, company_id, id).await?.blocker)
}

/// Compare l'état persisté (en-tête + lignes) au corps — `true` si aucun champ
/// métier ne diffère (KF-004 : court-circuit no-op, sans `version` ni audit).
///
/// Les lignes se comparent dans l'ordre (`line_order`) : l'ordre fait partie de
/// l'écriture telle qu'elle se lit.
///
/// Story 37-3a (AC-2) : les trois champs stockés de la partie en devise
/// (montant, cours, provenance ; montants en valeur) entrent dans la
/// comparaison — la devise suit le compte, déjà comparé. Appelée **après** la
/// résolution de la provenance (AC-4, rang 4) : elle ne compare jamais un
/// `None`.
///
/// ⛔ **DRY (Story 88-1b, AC-1)** : la comparaison des « montants » (date,
/// comptes, débit, crédit, partie en devise, ordre des lignes) est celle de
/// [`freezes::classify_update`], la même que juge le gel des montants ; s'y
/// ajoutent ici les attributs — journal, libellé, comptes analytiques et, depuis
/// la Story tva1-4a (AC-3), les attributs TVA de chaque ligne
/// ([`vat_columns_match`]) : un `PUT` qui ne change qu'un code n'est pas un
/// no-op. Au regard des gels, la TVA d'une ligne est un attribut (le gel des
/// montants la laisse modifiable, conception de l'Epic 82).
fn is_no_op_change(
    before_entry: &JournalEntry,
    before_lines: &[JournalEntryLine],
    updated: &NewJournalEntry,
) -> bool {
    update_gesture(before_entry.entry_date, before_lines, updated) == Gesture::OtherAttributes
        && before_entry.journal == updated.journal
        && before_entry.description == updated.description
        && before_lines.iter().zip(updated.lines.iter()).all(|(b, c)| {
            b.project_id == c.project_id.or(updated.project_id)
                && vat_columns_match(b, c.vat.as_ref())
        })
}

/// La partie « montants » d'une ligne persistée (vue de `kesh-core`).
fn stored_line_amounts(l: &JournalEntryLine) -> LineAmounts<'_> {
    LineAmounts {
        account_id: l.account_id,
        debit: l.debit,
        credit: l.credit,
        foreign: l
            .amount_currency
            .map(|amount| (amount, l.exchange_rate, l.rate_source.as_deref())),
    }
}

/// La partie « montants » d'une ligne du corps (vue de `kesh-core`), après la
/// résolution de la provenance (étape 6-bis du `PUT`).
fn new_line_amounts(l: &NewJournalEntryLine) -> LineAmounts<'_> {
    LineAmounts {
        account_id: l.account_id,
        debit: l.debit,
        credit: l.credit,
        foreign: l
            .foreign
            .as_ref()
            .map(|f| (f.amount, Some(f.rate), f.source.map(|s| s.as_str()))),
    }
}

/// Le geste d'un `PUT` au regard des gels (Story 88-1b, AC-5 ; Story 88-2 :
/// un [`Gesture`]) : [`freezes::classify_update`] sur l'état persisté et le
/// corps.
///
/// Story 84-2 (AC-4, C-2-4) : à montants identiques, un `PUT` dont les
/// attributs de TVA d'une ligne diffèrent ([`vat_columns_match`], ligne à ligne
/// dans l'ordre) est `VatAttributes`, non plus `OtherAttributes` — la règle
/// s'écrit **ici, une fois** ; `classify_update` ne voit que les montants. Sans
/// effet sur les gels d'avant le décompte déposé : `VatAttributes` et
/// `OtherAttributes` y ont le même sort pour un écrivain.
fn update_gesture(
    before_date: NaiveDate,
    before_lines: &[JournalEntryLine],
    updated: &NewJournalEntry,
) -> Gesture {
    let avant: Vec<LineAmounts<'_>> = before_lines.iter().map(stored_line_amounts).collect();
    let apres: Vec<LineAmounts<'_>> = updated.lines.iter().map(new_line_amounts).collect();
    match freezes::classify_update(before_date, &avant, updated.entry_date, &apres) {
        Gesture::OtherAttributes
            if !before_lines
                .iter()
                .zip(updated.lines.iter())
                .all(|(b, c)| vat_columns_match(b, c.vat.as_ref())) =>
        {
            Gesture::VatAttributes
        }
        g => g,
    }
}

/// Story tva1-4a (AC-3) : les attributs TVA d'une ligne persistée égalent-ils
/// ceux du corps ? Compare les **colonnes** (et non [`JournalEntryLine::vat`]),
/// pour qu'un rôle illisible ne se confonde pas avec « sans TVA ». Un `PUT` qui
/// ne change qu'un code n'est donc pas un no-op.
///
/// Visible du crate (Story 82-2a) : le « rien à faire » du geste « attributs
/// de ligne » compare de même.
pub(crate) fn vat_columns_match(b: &JournalEntryLine, c: Option<&LineVat>) -> bool {
    match c {
        None => {
            b.vat_code_id.is_none()
                && b.vat_role.is_none()
                && b.vat_group.is_none()
                && b.vat_base_amount.is_none()
                && b.vat_activity_id.is_none()
        }
        Some(v) => {
            b.vat_code_id == Some(v.code_id)
                && b.vat_role.as_deref() == Some(v.role.as_str())
                && b.vat_group == Some(v.group)
                && b.vat_base_amount == v.base_amount
                // Story 86-3b (AC-5) : l'activité compte au « rien à faire ».
                && b.vat_activity_id == v.activity_id
        }
    }
}

/// Issue de [`update_in_tx`] : la transaction se valide seulement si quelque
/// chose a changé.
enum UpdateOutcome {
    /// Corps identique à l'état présent : rien n'a été écrit.
    NoOp(JournalEntryWithLines),
    /// Écriture réécrite, audit posé.
    Updated(JournalEntryWithLines),
}

/// Modifie une écriture (Story 15-8a, #532) — date, journal, libellé et lignes —
/// tant que son exercice est ouvert, qu'aucun exercice postérieur n'est clos,
/// qu'aucune pièce ne la possède, que sa date (ancienne et nouvelle) est
/// hors de la période verrouillée et qu'aucune de ses lignes n'est lettrée
/// (Story 15-1a-ii).
///
/// ⛔ **Ni `entry_number`, ni `fiscal_year_id`, ni `id`, ni `created_at`, ni
/// `reverses_entry_id` ne sont écrits.** La date peut changer, dans l'exercice :
/// l'ordre des numéros peut alors cesser de suivre celui des dates.
///
/// Chaque modification effective écrit `journal_entry.updated`, avec
/// l'instantané **avant et après** (lignes comprises) et l'acteur — utilisateur
/// ou clé d'API (`for_actor`) : c'est ce qui rend la correction apparente
/// (art. 958f CO, Olico art. 3).
///
/// # Sérialisation — le verrou d'abord, aucune lecture ordinaire avant lui
///
/// Le dépôt tourne en `REPEATABLE READ` : la vue de lecture naît à la
/// **première lecture ordinaire**. Une lecture ordinaire posée avant le
/// `FOR UPDATE` de l'écriture figerait une vue antérieure à l'attente de ce
/// verrou — une contre-passation commitée pendant l'attente resterait invisible
/// à la garde, et le `PUT` réécrirait une écriture déjà contre-passée. D'où
/// l'étape 1, **premier acte** de la transaction (testé à deux connexions,
/// `update_waits_for_a_concurrent_reversal_then_refuses`).
///
/// La vue s'ouvre ensuite à l'étape 1-bis (projets déjà présents, lecture
/// ordinaire — exacte, l'écriture tenue en exclusif rend ses lignes stables ;
/// **pas** de `LOCK IN SHARE MODE`, qui poserait un verrou d'intervalle sur les
/// lignes avant l'exercice, C-15-8-23). Ce que cela coûte, et pourquoi la garde
/// reste juste :
///
/// - tout ce qui change la garde passe par la ligne verrouillée de l'écriture
///   (contre-passation : verrou de l'origine ; pièce : verrou partagé de clé
///   étrangère) ;
/// - le **paiement détaché** n'y passe pas, mais il est sûr par l'**atomicité**
///   du commit de l'annulation : colonne remise à `NULL` et ligne d'audit dans
///   la même transaction, lues dans la même vue — la garde voit l'une ou
///   l'autre, jamais aucune ;
/// - l'exercice et les exercices postérieurs se lisent par des lectures
///   **verrouillantes** (état courant) ;
/// - ⚠️ la borne `books_locked_through` est lue **ordinairement**, dans la vue :
///   une pose de borne commitée pendant l'attente des exercices n'est pas vue —
///   même tolérance qu'à la création ; de même un archivage de compte concurrent
///   (verrou des comptes hors périmètre, choix C21 de la 15-5a).
///
/// # Ordre des verrous
///
/// **écriture → [sentinelle `companies` → projets nouveaux] → exercice →
/// exercices postérieurs (par `start_date` croissant) → comptes des lignes
/// nouvelles (étape 6) puis des lignes anciennes et nouvelles, en partagé, par
/// `id` (étape 6-ter, bornes de gel, Story 88-1b) → lignes de l'écriture
/// (étape 7-bis, `FOR UPDATE`, Story 15-1a-ii) → (comptes, en partagé, par
/// les clés étrangères de l'`INSERT` ; intervalle des lignes, au `DELETE`)**.
/// L'écriture se verrouille **seule** : la verrouiller avec son exercice puis
/// prendre les projets inverserait l'ordre de la création
/// (`companies → projects → fiscal_years`). Aucun chemin ne prend la sentinelle
/// ou un projet **puis** le verrou d'une écriture existante (vérifié au sol à la
/// Story 15-8a : sentinelles par `acquire_company_sentinel_lock` et en SQL
/// littéral, neuf appelants de `validate_taggable_in_tx` — créations et
/// brouillons seulement).
///
/// ⛔ **Cet ordre n'est pas sans cycle** — le dépôt n'a pas d'ordre de
/// verrouillage unique. Trois cycles **hérités** (ils existent déjà entre la
/// création et ces chemins), chacun valant pour l'exercice de l'écriture **et**
/// pour chaque exercice postérieur que l'étape 1-ter verrouille, et un
/// quatrième, **non hérité** (Story 15-1a-ii) :
///
/// - **exercice ↔ compte** : le `PUT` tient l'exercice puis demande le verrou
///   partagé d'un compte (étapes 6 et 6-ter, et clé étrangère à l'`INSERT` des
///   lignes ; depuis la Story 88-1b, aussi les comptes des lignes
///   **anciennes**) ; une pose ou une levée de gel concurrente tient le compte
///   `FOR UPDATE` (rejouée de son côté) ; le règlement
///   client et le complément 25-7 tiennent un compte `FOR UPDATE` puis
///   demandent l'exercice ;
/// - **exercice ↔ `companies`** : le `PUT` tient la sentinelle (projets
///   nouveaux) puis demande l'exercice ; une création, une contre-passation, un
///   règlement tiennent l'exercice puis prennent le verrou partagé de clé
///   étrangère `company_id` à l'`INSERT INTO journal_entries` ;
/// - **projet ↔ exercice** : le `PUT` tient un projet nouveau puis demande
///   l'exercice ; une contre-passation d'une écriture du même exercice portant
///   ce projet tient l'origine et son exercice, puis le verrou partagé de clé
///   étrangère du projet à l'insertion des lignes copiées ;
/// - **lignes ↔ écriture** (Story 15-1a-ii) : l'acte 1 du lettrage verrouille
///   une ligne **puis** son écriture ; le `PUT` tient l'écriture, puis
///   verrouille ses lignes à l'étape 7-bis — rejoué comme les autres.
///
/// InnoDB casse un tel cycle par l'erreur **1213**, que le handler **rejoue**
/// (enveloppe `DbError` [`crate::retry::retry_on_deadlock`]). Un cycle non
/// détecté finit par l'expiration du délai (**1205**, non rejouée) : un 500. Le
/// `PUT` a sa ligne dans la table « Where This Applies » de Pattern 5
/// (`docs/MULTI-TENANT-SCOPING-PATTERNS.md`), cycles et test compris.
///
/// Deux coûts, assumés : le verrou des exercices postérieurs porte sur **tout**
/// l'intervalle `start_date > ?` (le statut n'est pas indexé) — un `PUT` sur un
/// exercice ancien sérialise, le temps de sa transaction, les créations des
/// exercices postérieurs ; et un `PUT` voué au refus dont le corps ajoute un
/// projet prend quand même la sentinelle `companies` jusqu'à son rollback.
///
/// # Ordre des refus
///
/// 404 → exercice clos (400) → exercice postérieur clos (400) → garde d'écriture
/// (409 : `ENTRY_IS_REVERSED`, `IS_A_REVERSAL`, code de la pièce,
/// `DETACHED_SUPPLIER_SETTLEMENT`) → écriture de réévaluation (409
/// `ENTRY_IS_FX_REVALUATION`, étape 3-bis, Story 37-3a) → version (409) → date
/// hors de l'exercice **de l'écriture** (400) → projet (404/409) → comptes (400
/// `INACTIVE_OR_INVALID_ACCOUNTS`, puis `ACCOUNT_NOT_POSTABLE`, **sans
/// exemption** : une ligne inchangée sur un compte devenu non imputable est
/// refusée, C-15-8-4) → contrôle central des lignes en devise (étape 6-bis,
/// Story 37-3a : `MULTI_CURRENCY_DISABLED`, `FX_MULTIPLE_CURRENCIES` si
/// l'ensemble des devises s'élargit, accord ligne-compte, provenance des seules
/// lignes `afc` nouvelles ou modifiées) → décompte de TVA déposé (étape
/// 6-bis-tva, Story 84-2 : `409 VAT_RETURN_FROZEN` pour une écriture comptée,
/// puis `409 VAT_PERIOD_FILED` pour une ligne codée d'une période déposée, état
/// « avant » puis « après ») → contrôles de fond d'une écriture codée
/// (étape 6-ter, Story tva1-4b : les dix refus `VAT_*` (400), seulement si une
/// ligne porte `vat`) → gel complet d'un compte, état « avant » puis « après »
/// (409 `ACCOUNT_FROZEN`, étape 6-quater, Story 88-1b) → verrou de période,
/// ancienne puis nouvelle date (400) → gel des montants, état « avant » puis
/// « après », pour tout geste autre qu'un changement d'attributs (409
/// `ACCOUNT_FROZEN`, étape 7-gel ; la TVA d'une ligne est un attribut)
/// → marque de lettrage (409 `ENTRY_LETTERED`, étape 7-bis, Story 15-1a-ii :
/// elle parle après tout refus que le délettrage ne lèverait pas, C126).
/// Le court-circuit **no-op** vient après toutes les gardes (KF-004) : un `PUT`
/// identique sur une écriture gelée rend le refus, pas un 200 trompeur — sauf
/// sous gel des montants seul, où l'identique reste un no-op (C-1b-2).
#[allow(clippy::too_many_arguments)]
pub async fn update(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    updated: NewJournalEntry,
) -> Result<JournalEntryWithLines, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    // En cas d'erreur, le drop de `tx` fait le rollback.
    match update_in_tx(&mut tx, company_id, id, version, acteur, updated).await? {
        UpdateOutcome::NoOp(unchanged) => {
            tx.rollback().await.map_err(map_db_error)?;
            Ok(unchanged)
        }
        UpdateOutcome::Updated(after) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(after)
        }
    }
}

/// Corps de [`update`], dans la transaction qu'il a ouverte (cf. son doc).
async fn update_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    version: i32,
    acteur: Acteur,
    updated: NewJournalEntry,
) -> Result<UpdateOutcome, DbError> {
    let mut updated = updated;
    // Étape 1 — PREMIER ACTE : le verrou de l'écriture, seule. Aucune lecture
    // ordinaire avant lui (cf. « Sérialisation »).
    // ⚠️ Les tests de concurrence reconnaissent cette requête à son texte
    // (`je.version`, `FOR UPDATE`) : la changer, c'est changer leurs motifs.
    let locked: Option<(i32, NaiveDate, i64)> = sqlx::query_as(
        "SELECT je.version, je.entry_date, je.fiscal_year_id FROM journal_entries je \
         WHERE je.id = ? AND je.company_id = ? FOR UPDATE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let (entry_version, old_date, fiscal_year_id) = locked.ok_or(DbError::NotFound)?;

    // Étape 1-bis — projets. Lecture ORDINAIRE des projets déjà présents (la
    // vue s'ouvre ici, après le verrou de l'écriture : ses lignes sont
    // stables). *Grandfathering* : un projet déjà présent sur l'écriture n'est
    // pas revalidé — archiver un projet ne rend pas l'écriture inéditable, et il
    // peut passer d'une ligne à l'autre de la même écriture (19-2, BH-M1).
    // Les projets NOUVEAUX se verrouillent ici (sentinelle puis projets), mais
    // leur REFUS est gardé et rendu à l'étape 6 : rendu ici, il parlerait avant
    // l'exercice clos et le gel.
    let prior_project_ids: Vec<i64> = sqlx::query_scalar(
        "SELECT DISTINCT project_id FROM journal_entry_lines \
         WHERE entry_id = ? AND project_id IS NOT NULL",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let new_project_ids: Vec<i64> = updated
        .lines
        .iter()
        .filter_map(|l| l.project_id)
        .filter(|pid| !prior_project_ids.contains(pid))
        .collect();
    let pending_project_refusal =
        match super::projects::validate_taggable_in_tx(tx, company_id, &new_project_ids).await {
            Ok(()) => None,
            Err(e @ (DbError::NotFound | DbError::IllegalStateTransition(_))) => Some(e),
            // Erreur de base (interblocage compris, que le handler rejoue).
            Err(e) => return Err(e),
        };

    // Étape 1-ter — l'exercice de l'écriture, puis les exercices postérieurs
    // clos : derniers verrous, lus à l'état COURANT.
    // Story 37-3a (AC-4 rang 2) : le mode de l'exercice, dans la même ligne.
    let fy: Option<(String, NaiveDate, NaiveDate, bool)> = sqlx::query_as(
        "SELECT status, start_date, end_date, multi_currency FROM fiscal_years \
         WHERE id = ? AND company_id = ? FOR UPDATE",
    )
    .bind(fiscal_year_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let (fy_status, fy_start, fy_end, exercice_multi_devises) = fy.ok_or_else(|| {
        DbError::Invariant(format!(
            "écriture {id} : exercice {fiscal_year_id} introuvable"
        ))
    })?;
    let later_closed =
        super::fiscal_years::find_later_closed_in_tx(tx, company_id, fy_start).await?;

    // Étape 1-quater — la borne du verrou de période, lue ordinairement (même
    // tolérance qu'à la création, cf. « Sérialisation »).
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?
            .flatten();

    // Étapes 2 et 2-bis — Story 88-2 (AC-3), le RANG PRÉCOCE des exercices :
    // **un** appel à `writer_refusal` sur les seuls gels d'exercice — exercice
    // clos (étape 2), puis exercice postérieur clos (étape 2-bis, C-15-8-22 :
    // son bilan cumulatif reprend l'écriture). Le geste n'est pas encore connu
    // (`before_lines` se lit à l'étape 6-bis, à ne pas avancer) : il est jugé en
    // `OtherAttributes`, le moins exigeant — un gel d'exercice n'y est jamais
    // permis, et la cause est celle qu'aurait rendue le vrai geste.
    refuse_frozen(
        &fiscal_year_facts(
            fy_status == "Closed",
            later_closed.map(|later| (later.id, later.name)),
        ),
        &[EtatEcriture {
            date: old_date,
            account_ids: &[],
            coded: false,
        }],
        Gesture::OtherAttributes,
    )?;

    // Étape 3 — la garde d'écriture, DANS la transaction, sous le verrou.
    if let Some(guard) = modification_guard(tx, company_id, id).await? {
        return Err(modification_refusal(guard));
    }

    // Étape 3-bis (Story 37-3a, AC-7) — une écriture de réévaluation ne se
    // modifie pas (elle se supprime) ; avant la version : le motif réel prime.
    // Hors `ModificationGuard`, que la suppression partage.
    if has_revaluation_line(tx, id).await? {
        return Err(DbError::EntryIsFxRevaluation);
    }

    // Étape 4 — version (après le gel : le motif réel prime sur « rechargez »).
    if entry_version != version {
        return Err(DbError::OptimisticLockConflict);
    }

    // Étape 5 — la nouvelle date reste dans l'exercice DE L'ÉCRITURE
    // (C-15-8-3 : une écriture ne change pas d'exercice, son numéro en dépend).
    if updated.entry_date < fy_start || updated.entry_date > fy_end {
        return Err(DbError::DateOutsideFiscalYear);
    }

    // Étape 6 — le refus de projet gardé à 1-bis, puis les comptes, sans
    // exemption (C-15-8-4) : les deux refus de la saisie (15-5a).
    if let Some(e) = pending_project_refusal {
        return Err(e);
    }
    if updated.lines.is_empty() {
        return Err(DbError::Invariant(
            "NewJournalEntry sans lignes — devait être rejeté en amont".into(),
        ));
    }
    let account_ids: Vec<i64> = updated.lines.iter().map(|l| l.account_id).collect();
    let (devises, roles_types) =
        validate_lines_accounts_in_tx(tx, company_id, &account_ids, true).await?;

    // Étape 6-bis (Story 37-3a, AC-4) — les lignes d'avant, lues ici (et non
    // plus à l'étape 8), sous le verrou de l'écriture : la règle d'une devise
    // (rang 2 bis) et la provenance gardée d'une ligne identique (rang 4) les
    // lisent. Puis le contrôle central des lignes en devise. La devise de ces
    // lignes vient de la jointure, non de la lecture verrouillante : un compte
    // qui porte des lignes a sa devise verrouillée (37-1, AC-4), la jointure
    // ne peut donc pas en lire une autre (revue de code P1).
    let before_lines: Vec<JournalEntryLine> =
        sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
            .bind(id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    journal_entry_fx::controler_lignes(
        tx,
        &journal_entry_fx::Contexte {
            company_id,
            fiscal_year_id,
            exercice_multi_devises,
            entry_date: updated.entry_date,
            devises: &devises,
            portee: PorteeDevises::UneSeule,
            contre_passation: false,
            avant: Some((&before_lines, old_date)),
        },
        &mut updated.lines,
    )
    .await?;

    // Les deux états du `PUT`, « avant » (ancienne date, comptes et codes
    // anciens) puis « après » (nouvelle date, comptes et codes du corps), et le
    // geste, classé sur les lignes APRÈS le contrôle central des lignes en
    // devise (provenance résolue), comme le no-op — jamais sur le corps brut.
    // Story 84-2 (AC-6) : le geste se calcule ICI, juste après l'étape 6-bis,
    // pour l'étape 6-bis-tva.
    let comptes_avant: Vec<i64> = before_lines.iter().map(|l| l.account_id).collect();
    let comptes_apres: Vec<i64> = updated.lines.iter().map(|l| l.account_id).collect();
    let etats = [
        EtatEcriture {
            date: old_date,
            account_ids: &comptes_avant,
            coded: before_lines.iter().any(|l| l.vat_code_id.is_some()),
        },
        EtatEcriture {
            date: updated.entry_date,
            account_ids: &comptes_apres,
            coded: updated.lines.iter().any(|l| l.vat.is_some()),
        },
    ];
    let geste = update_gesture(old_date, &before_lines, &updated);

    // Étape 6-bis-tva (Story 84-2, AC-6) — les DÉCOMPTES DE TVA DÉPOSÉS, un
    // appel propre de `refuse_frozen`, AVANT les contrôles de TVA (6-ter) : un
    // état figé parle avant un contenu refusé (« code inactif » sur une
    // écriture comptée enverrait corriger la mauvaise chose). Faits lus pour
    // l'écriture (comptée ?) et ses deux dates, en lecture VERROUILLANTE
    // (après l'écriture et l'exercice : `vat_returns` en partagé, sous-suite de
    // l'ordre C-0-13). États « avant » puis « après » ; au rang :
    // `VAT_RETURN_FROZEN` (l'écriture comptée : montants, date, comptes,
    // lignes, codes — non le journal, le libellé ni les comptes analytiques),
    // puis `VAT_PERIOD_FILED` (une ligne codée de la période déposée, avant ou
    // après). Les gels de compte et le verrou gardent leur position (6-quater,
    // 7, 7-gel).
    refuse_frozen(
        &vat_gel_facts(
            tx,
            company_id,
            Some(id),
            &[old_date, updated.entry_date],
            Lecture::Verrouillante,
        )
        .await?,
        &etats,
        geste,
    )?;

    // Étape 6-ter (Story tva1-4b, AC-4, AC-5) — les contrôles de fond d'une
    // écriture CODÉE, à la date d'APRÈS la modification, avec les codes des
    // lignes d'avant (exception du rang 2, C-4-15). Après les comptes et les
    // devises, avant le verrou de période (et, depuis la fusion des Epics 81
    // et 88, avant les gels, jugés dans le même appel que ce verrou). Ni
    // lecture ni contrôle sans ligne codée (`controle_tva_requis`).
    let vat_warnings = if kesh_core::accounting::vat_lines::controle_tva_requis(
        updated.lines.iter().map(|l| l.vat.as_ref()),
        false,
    ) {
        let codes_avant: std::collections::HashSet<i64> =
            before_lines.iter().filter_map(|l| l.vat_code_id).collect();
        super::vat_lines::controler_lignes(
            tx,
            company_id,
            updated.entry_date,
            &updated.lines,
            &roles_types,
            &codes_avant,
        )
        .await?
    } else {
        Vec::new()
    };

    // Étape 6-ter-gel (Story 88-1b, AC-5) — les bornes de gel des comptes des
    // lignes ANCIENNES et NOUVELLES, en un appel, sous `LOCK IN SHARE MODE`
    // (après le verrou de l'écriture et les exercices : comptes en partagé,
    // par `id`). Le geste se classe sur les lignes APRÈS le contrôle central
    // des lignes en devise (provenance résolue), comme le no-op — jamais sur
    // le corps brut. Les deux états, « avant » (date et comptes anciens) et
    // « après » (date et comptes nouveaux), sont jugés.
    let bornes_gel = super::accounts::freeze_bounds_in_tx(
        tx,
        company_id,
        &[comptes_avant.as_slice(), comptes_apres.as_slice()].concat(),
        Lecture::Verrouillante,
    )
    .await?;

    // Étapes 6-quater, 7 et 7-gel — Story 88-2 (AC-1 bis, AC-3) : la POSITION
    // DU VERROU DE PÉRIODE, **un** appel à `writer_refusal` sur la tranche des
    // gels des deux états, « avant » (ancienne date, comptes anciens) puis
    // « après » (nouvelle date, comptes nouveaux), chacun jugé à sa date et sur
    // ses comptes (`gels_from_facts`, jamais leur produit). Au rang :
    //
    // - 6-quater (Story 88-1b, AC-5 bis) — le GEL COMPLET, avant le verrou de
    //   période : lecture seule, tout `PUT` est refusé, l'identique compris
    //   (C-1b-2) ;
    // - 7 — verrou de période, seuil INCLUSIF : l'ancienne date, puis la
    //   nouvelle. Le verrou parle en dernier des refus de date, comme à la
    //   création ; un `PUT` d'attributs seuls y est refusé (accusé, sans canal) ;
    // - 7-gel (Story 88-1b, AC-5 bis) — le GEL DES MONTANTS, après le verrou de
    //   période : seul un `PUT` qui ne change que le journal, le libellé ou les
    //   comptes analytiques passe (`OtherAttributes`, C-1b-8) ; l'identique
    //   reste un no-op.
    //
    // À rang égal, l'état « avant » parle d'abord.
    refuse_frozen(
        &GelFacts {
            books_locked_through,
            accounts: bornes_gel,
            ..GelFacts::default()
        },
        &etats,
        geste,
    )?;

    // Étape 7-bis (Story 15-1a-ii, AC8) — la marque de lettrage, APRÈS le
    // verrou de période (C126) et avant le court-circuit no-op : un `PUT`
    // identique sur une écriture lettrée rend le refus. Lecture VERROUILLANTE
    // des lignes — ordre écriture → lignes, opposé à l'acte 1 du lettrage :
    // cycle connu, rejoué (cf. « Ordre des verrous »).
    if let Some(guard) = lettering_guard(tx, id, Lecture::Verrouillante).await? {
        return Err(modification_refusal(guard));
    }

    // Étape 8 — instantané « avant » ; court-circuit no-op APRÈS toutes les
    // gardes (KF-004).
    let before_entry: JournalEntry = sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(
        format!("SELECT {ENTRY_COLUMNS} FROM journal_entries WHERE id = ?"),
    ))
    .bind(id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if is_no_op_change(&before_entry, &before_lines, &updated) {
        // Les avertissements calculés sont rendus ; aucune entrée d'audit.
        return Ok(UpdateOutcome::NoOp(JournalEntryWithLines {
            entry: before_entry,
            lines: before_lines,
            vat_warnings,
        }));
    }
    let before_json = entry_snapshot_json(&before_entry, &before_lines);

    // Étape 9 — lignes supprimées puis réinsérées, en-tête réécrit. Seules
    // `entry_date`, `journal`, `description`, `version` et `updated_at` bougent.
    sqlx::query("DELETE FROM journal_entry_lines WHERE entry_id = ?")
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    sqlx::query(
        "UPDATE journal_entries SET entry_date = ?, journal = ?, description = ?, \
         version = version + 1, updated_at = CURRENT_TIMESTAMP(3) \
         WHERE id = ? AND company_id = ?",
    )
    .bind(updated.entry_date)
    .bind(updated.journal)
    .bind(&updated.description)
    .bind(id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    insert_lines(tx, id, &updated.lines, updated.project_id).await?;

    // Étape 10 — recontrôle de l'équilibre (défense en profondeur).
    let row = sqlx::query(
        "SELECT COALESCE(SUM(debit), 0) AS d, COALESCE(SUM(credit), 0) AS c \
         FROM journal_entry_lines WHERE entry_id = ?",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let total_debit: Decimal = row.try_get("d").map_err(map_db_error)?;
    let total_credit: Decimal = row.try_get("c").map_err(map_db_error)?;
    if total_debit != total_credit {
        return Err(DbError::Invariant(format!(
            "balance DB incohérente après modification : débit={total_debit}, crédit={total_credit}"
        )));
    }

    // Étape 11 — instantané « après », audit par acteur, dans la transaction.
    let after_entry = sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(format!(
        "SELECT {ENTRY_COLUMNS} FROM journal_entries WHERE id = ?"
    )))
    .bind(id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let mut after_lines =
        sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
            .bind(id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    take_controlled_currencies(&mut after_lines, &devises);
    let after_json = entry_snapshot_json(&after_entry, &after_lines);
    let mut details = serde_json::json!({ "before": before_json, "after": after_json });
    with_vat_warnings(&mut details, &vat_warnings);
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "journal_entry.updated",
            "journal_entry",
            id,
            Some(details),
        ),
    )
    .await?;

    Ok(UpdateOutcome::Updated(JournalEntryWithLines {
        entry: after_entry,
        lines: after_lines,
        vat_warnings,
    }))
}

/// Supprime une écriture et ses lignes (CASCADE), avec enregistrement
/// audit atomique — **le chemin de la route** `DELETE
/// /api/v1/journal-entries/{id}` (Story 15-8b, #532).
///
/// Ouvre la transaction et appelle [`delete_in_tx`] avec
/// `enforce_ownership = true` : la suppression suit **le cadre de la
/// modification** ([`update`], Story 15-8a) — exercice ouvert, aucun exercice
/// postérieur clos, ni contre-passée ni contre-passation, aucune pièce, pas un
/// paiement détaché, date postérieure à la borne du verrou de période, aucun
/// compte gelé à sa date (Story 88-1b), aucune
/// ligne lettrée (Story 15-1a-ii). Les
/// refus, leur ordre et la sérialisation sont au doc-comment de
/// [`delete_in_tx`] — c'est cette fonction-ci qu'on ouvre en premier quand on
/// cherche pourquoi un `DELETE` échoue, d'où ce renvoi explicite (un
/// doc-comment périmé à cet endroit a déjà égaré une journée de revue, 24-4b).
/// Sur erreur, le drop de la transaction fait le rollback.
///
/// `acteur` : sa clé d'API est `Some` quand la route est appelée par une clé —
/// la trace `journal_entry.deleted` porte alors la clé (C-15-8-8), et non le
/// seul créateur de la clé. Un seul paramètre depuis la Story 35-8a2 (#431).
///
/// ⚠️ **Le numéro n'est jamais réattribué** (compteur de la 25-2-c) : la
/// suppression creuse un trou, expliqué par l'instantané de l'audit.
pub async fn delete_by_id(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    acteur: Acteur,
) -> Result<(), DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    // En cas d'Err, `delete_in_tx` ne rollback pas (n'a qu'un &mut) : `tx` est
    // droppé ici, ce qui déclenche le rollback automatique sqlx.
    delete_in_tx(&mut tx, company_id, id, acteur, true).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(())
}

/// Supprime une écriture dans une transaction fournie par l'appelant,
/// **sans** BEGIN/COMMIT : verrou de l'écriture et de son exercice, gardes,
/// instantané, audit `journal_entry.deleted`, détachement des pièces jointes
/// (`journal_entry_documents::detach_in_tx`, Story 41-3 : elles restent, avec le
/// numéro, la date et le libellé de l'écriture), `DELETE` (les lignes suivent
/// par CASCADE). Permet à un autre repository de supprimer l'écriture liée dans la
/// MÊME transaction atomique (`invoices::unvalidate`).
///
/// N'exécute **pas** de rollback en cas d'erreur (n'a qu'un `&mut` sur la tx) :
/// l'appelant, propriétaire de la transaction, en est responsable (le drop de
/// `Transaction` déclenche le rollback automatique sqlx).
///
/// # Ordre des refus — testé paire par paire (Story 15-8b, AC 4-bis)
///
/// Par étape (les étiquettes sont celles des commentaires du corps) :
///
/// - **2** — écriture introuvable ou d'une autre société → [`DbError::NotFound`] ;
/// - **3** — exercice de l'écriture clos → [`DbError::FiscalYearClosed`] ;
/// - **2-bis** — un exercice **postérieur** clos →
///   [`DbError::LaterFiscalYearClosed`] : le bilan est cumulatif, supprimer
///   une écriture de N réécrirait le bilan d'un N+1 clos (C-15-8-22). Lu sous
///   verrou avant l'étape 3, rendu après elle ; **quel que soit**
///   `enforce_ownership` depuis la Story 15-12b (#543) ;
/// - **3-bis** — écriture contre-passée → [`DbError::EntryIsReversed`] ;
/// - **3-ter** (`enforce_ownership`) — la garde de la modification
///   ([`modification_guard`] → [`modification_refusal`]) : contre-passation,
///   pièce, rapprochement bancaire, paiement détaché →
///   [`DbError::EntryNotModifiable`] ;
/// - **3-ter-tva** (Story 84-2 ; **quel que soit** `enforce_ownership`) —
///   l'écriture est comptée par un décompte de TVA déposé →
///   [`DbError::VatReturnFrozen`] ; puis, une ligne codée et la date dans une
///   période déposée → [`DbError::VatPeriodFiled`] (sans ligne codée :
///   permise) ;
/// - **3-ter-ter** (Story 88-1b ; **quel que soit** `enforce_ownership`) —
///   une ligne sur un compte **gelé complètement** à la date de l'écriture →
///   [`DbError::AccountFrozen`] (niveau `full`) : juste avant le verrou de
///   période ;
/// - **3-quater** — date ≤ `books_locked_through` (seuil inclusif) →
///   [`DbError::PeriodLocked`] : le verrou de période parle avant le gel des
///   montants et la marque de lettrage ;
/// - **3-quater-bis** (Story 88-1b) — une ligne sur un compte gelé **pour
///   les montants** → [`DbError::AccountFrozen`] (niveau `amounts`) ;
/// - **3-quinquies** (Story 15-1a-ii, AC8 ; **quel que soit**
///   `enforce_ownership`) — une ligne lettrée (`lettering_guard`) →
///   [`DbError::EntryNotModifiable`] (`ENTRY_LETTERED`) : après tout refus que
///   le délettrage ne lèverait pas (C126), donc après 2-bis par construction
///   (C117). Inatteignable par la dévalidation d'une facture client (une facture
///   lettrée a un règlement ou un avoir) ; **atteignable** depuis la Story
///   v0172-annulees par le repassage en brouillon d'une facture fournisseur
///   annulée dont une ligne est lettrée hors des paires `reversal` de son
///   annulation (AC-4 d).
///
/// ⛔ **La garde est la seule barrière pour trois refus** : la contre-passation
/// elle-même (la clé `RESTRICT` ne protège que l'origine), le paiement détaché
/// (aucune colonne ne le référence) et surtout l'écriture **rapprochée** —
/// `bank_transactions.matched_entry_id` est en `ON DELETE SET NULL` : sans la
/// garde, la suppression réussirait et laisserait la transaction bancaire
/// `reconciled` sans lien, en silence.
///
/// # Sérialisation (règle de la 15-8a, D2)
///
/// Le **premier acte** est le `SELECT … FOR UPDATE` joint (écriture **et**
/// exercice) ; les exercices postérieurs se verrouillent juste après
/// ([`super::fiscal_years::find_later_closed_in_tx`]), **avant** toute lecture
/// ordinaire. La première lecture ordinaire (`reversed_by`, étape 3-bis) ouvre donc
/// la vue **après** l'attente d'une contre-passation ou d'une clôture
/// concurrente : elle voit leur commit. Une lecture ordinaire placée avant le
/// verrou figerait une vue antérieure, et la garde ne verrait pas la
/// contre-passation (test `delete_waits_for_a_concurrent_reversal_then_refuses`,
/// `kesh-db/tests/journal_entries_modification.rs`). ⚠️ Ces tests reconnaissent
/// la requête de l'étape 2 à son texte (`je.fiscal_year_id`, `FOR UPDATE`) : la
/// changer, c'est changer leurs motifs.
///
/// Depuis la Story 88-1b, l'étape 3-ter-bis prend les **comptes** de
/// l'écriture en partagé (`LOCK IN SHARE MODE`, par `id`, bornes de gel),
/// après l'écriture et son exercice : cycle hérité exercice ↔ compte avec le
/// règlement client et le complément 25-7 (qui tiennent un compte `FOR UPDATE`
/// puis l'exercice), et avec une pose de gel concurrente ; défendu par le
/// rejeu des routes (`journal_entries::delete`, `invoices::unvalidate`,
/// `supplier_invoices::unvalidate`). La garde de lettrage (étape 3-quinquies,
/// Story 15-1a-ii) verrouille ensuite
/// les **lignes** de l'écriture : ordre écriture → lignes, opposé à l'acte 1 du
/// lettrage (ligne → écriture) — cycle connu, défendu par le rejeu de la route
/// (`retry_on_deadlock`, `"journal_entries::delete"`).
///
/// # `enforce_ownership` — qui passe quoi
///
/// - **`true`** : [`delete_by_id`], donc la route. L'étape 3-ter s'applique.
/// - **`false`** : `invoices::unvalidate` (25-2-b-1, #440) — la facture
///   supprime **sa** propre écriture, sous ses propres gardes (non réglée, même
///   partiellement, non créditée, sans rappel, non envoyée, non rapprochée) : la
///   garde « possédée par une facture » n'y aurait pas de sens ; et, **second
///   appelant** depuis la Story v017-4a (#849), `supplier_invoices::unvalidate_in_tx`,
///   qui supprime l'écriture d'achat sous ses propres gardes (non payée, hors lot
///   `generated`, non rapprochée) — et, depuis la Story v0172-annulees (#868),
///   pour une facture **annulée**, **deux** écritures par geste : la
///   contre-passation d'abord (elle n'est contre-passée par rien), puis l'achat,
///   dont l'étape 3-bis passe alors (`reversed_by` ne rend plus rien) ; ses
///   gardes propres y ajoutent le paiement détaché non contre-passé et le
///   rapprochement de la contre-passation. Les étapes 2-bis,
///   3, 3-bis, 3-ter-ter, 3-quater, 3-quater-bis et 3-quinquies tiennent quand
///   même (le gel de compte depuis la Story 88-1b) — l'étape 2-bis depuis la
///   Story 15-12b (#543) : avant elle, l'exercice postérieur clos n'était pas
///   contrôlé sur ce chemin (C-15-8-29).
///
/// ⛔ **Le drapeau vit ICI et non chez l'appelant** : une garde posée dans
/// `delete_by_id` laisserait `delete_in_tx` nu, et un futur appelant obtiendrait
/// le contournement sans le savoir et sans que rien ne rougisse.
pub(crate) async fn delete_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    enforce_ownership: bool,
) -> Result<(), DbError> {
    // Étape 2 — PREMIER ACTE : verrou de l'écriture et de son exercice. La date
    // et le début d'exercice viennent avec : ni seconde lecture de la ligne, ni
    // lecture ordinaire avant le verrou (cf. « Sérialisation »).
    let locked: Option<(i64, String, NaiveDate, NaiveDate)> = sqlx::query_as(
        "SELECT je.fiscal_year_id, fy.status, je.entry_date, fy.start_date \
         FROM journal_entries je \
         JOIN fiscal_years fy ON fy.id = je.fiscal_year_id \
         WHERE je.id = ? AND je.company_id = ? \
         FOR UPDATE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let (_fy_id, fy_status, entry_date, fy_start) = match locked {
        None => return Err(DbError::NotFound),
        Some(row) => row,
    };

    // Étape 2-bis (Story 15-8b, C-15-8-22) — les exercices POSTÉRIEURS clos,
    // verrouillés et lus à l'état courant, juste après le verrou joint et avant
    // toute lecture ordinaire. SANS CONDITION depuis la Story 15-12b (#543) :
    // la dévalidation d'une facture (`enforce_ownership = false`) supprime elle
    // aussi une écriture que le bilan cumulatif d'un exercice clos reprend
    // (ancien choix C-15-8-29, qui laissait ce chemin sans contrôle).
    let later_closed =
        super::fiscal_years::find_later_closed_in_tx(tx, company_id, fy_start).await?;

    // Étape 3 et étape 2-bis, verdict — Story 88-2 (AC-3), le RANG PRÉCOCE des
    // exercices : **un** appel à `writer_refusal` sur les seuls gels
    // d'exercice. L'exercice de l'écriture clos parle avant l'exercice
    // postérieur (AC 4-bis ; lu avant l'étape 3 pour le verrou, le postérieur
    // parle après lui — c'est le rang).
    refuse_frozen(
        &fiscal_year_facts(
            fy_status == "Closed",
            later_closed.map(|later| (later.id, later.name)),
        ),
        &[EtatEcriture {
            date: entry_date,
            account_ids: &[],
            coded: false,
        }],
        Gesture::Amounts,
    )?;

    // Étape 3-bis (Story 24-4a, #380) : une écriture CONTRE-PASSÉE ne se
    // supprime pas — la supprimer effacerait la correction, ce que l'art. 958f
    // CO interdit précisément.
    //
    // ⚠️ La FK `RESTRICT` refuserait de toute façon, mais avec une 1451 au
    // message opaque. La garde est ici pour que l'utilisateur lise POURQUOI.
    if reversed_by(&mut **tx, company_id, id).await?.is_some() {
        return Err(DbError::EntryIsReversed);
    }

    // Étape 3-ter (Story 15-8b, #532) : la garde de la MODIFICATION, dans la
    // transaction, sous le verrou — remplace le gel inconditionnel de la 24-4b.
    // Une pièce, une contre-passation, un rapprochement ou un paiement détaché
    // ne se suppriment pas plus qu'ils ne se modifient.
    //
    // ⛔ APRÈS l'étape 3-bis (une écriture contre-passée garde son code de la
    // 24-4a) et AVANT le verrou de période (une facture ancienne répond par sa
    // pièce, qui dit où la corriger — c'est aussi ce que l'écran affiche).
    if enforce_ownership && let Some(guard) = modification_guard(tx, company_id, id).await? {
        return Err(modification_refusal(guard));
    }

    // Étape 3-ter-bis (Story 88-1b, AC-6) : les LIGNES de l'écriture, lues
    // UNE fois ici (l'écriture est tenue `FOR UPDATE` depuis l'étape 2 : ses
    // lignes sont stables) — elles servent la garde du gel et l'instantané de
    // l'étape 4 (DRY) ; puis les bornes de gel de leurs comptes, sous `LOCK IN
    // SHARE MODE` (comptes en partagé, par `id`, après l'écriture et son
    // exercice). La garde vit ICI, non chez l'appelant : elle tient quel que
    // soit `enforce_ownership` (la dévalidation d'une facture en hérite).
    let before_lines: Vec<JournalEntryLine> =
        sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
            .bind(id)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    let comptes: Vec<i64> = before_lines.iter().map(|l| l.account_id).collect();
    let bornes_gel =
        super::accounts::freeze_bounds_in_tx(tx, company_id, &comptes, Lecture::Verrouillante)
            .await?;
    // Étape 3-ter-tva (Story 84-2, AC-5, AC-6) : les décomptes de TVA déposés
    // qui comptent l'écriture ou couvrent sa date, en lecture VERROUILLANTE
    // (après l'écriture, son exercice et ses comptes). Jugés à la position du
    // verrou, quel que soit `enforce_ownership` (la dévalidation d'une facture
    // et d'une facture fournisseur en hérite).
    let faits_tva = vat_gel_facts(
        tx,
        company_id,
        Some(id),
        &[entry_date],
        Lecture::Verrouillante,
    )
    .await?;

    // Étape 3-quater (Story 25-2-b-zero, #443) : LIRE la borne du VERROU DE
    // PÉRIODE. Une écriture datée d'une période verrouillée ne disparaît pas —
    // sans quoi les totaux d'un trimestre déjà déclaré changeraient en silence,
    // le rapport TVA se recalculant à la volée.
    //
    // ⚠️ Lecture NON verrouillante, pour la raison écrite à l'étape 0-bis de
    // `create_in_tx_inner`. Seuil INCLUSIF, le même qu'à la création.
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?
            .flatten();

    // Étapes 3-ter-ter, 3-quater et 3-quater-bis — Story 88-2 (AC-3) : la
    // POSITION DU VERROU DE PÉRIODE, **un** appel à `writer_refusal` sur tous
    // les gels de l'écriture, au rang : le GEL COMPLET (Story 88-1b, AC-5 bis),
    // le VERROU DE PÉRIODE, puis le GEL DES MONTANTS — une suppression
    // (`Amounts`) est refusée par chacun. Ils parlent avant la marque de
    // lettrage (3-quinquies). Story 84-2 (AC-6) : avant le gel complet, au
    // rang, l'ÉCRITURE COMPTÉE par un décompte déposé (`VAT_RETURN_FROZEN`),
    // puis l'écriture CODÉE d'une période déposée (`VAT_PERIOD_FILED`) ; une
    // écriture sans code de la période reste supprimable (la table).
    refuse_frozen(
        &GelFacts {
            books_locked_through,
            accounts: bornes_gel,
            ..faits_tva
        },
        &[EtatEcriture {
            date: entry_date,
            account_ids: &comptes,
            coded: before_lines.iter().any(|l| l.vat_code_id.is_some()),
        }],
        Gesture::Amounts,
    )?;

    // Étape 3-quinquies (Story 15-1a-ii, AC8) : la MARQUE DE LETTRAGE, hors du
    // drapeau `enforce_ownership`, APRÈS le verrou de période (C126) — quand
    // elle parle, le délettrage qu'elle prescrit aboutit. Lecture VERROUILLANTE
    // des lignes : ordre écriture → lignes, cycle connu avec l'acte 1 du
    // lettrage, défendu par le rejeu (cf. « Sérialisation »).
    if let Some(guard) = lettering_guard(tx, id, Lecture::Verrouillante).await? {
        return Err(modification_refusal(guard));
    }

    // Étape 4 : snapshot avant suppression (les lignes, lues à 3-ter-bis).
    let before_entry: JournalEntry = sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(
        format!("SELECT {ENTRY_COLUMNS} FROM journal_entries WHERE id = ?"),
    ))
    .bind(id)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_db_error)?;

    let snapshot = entry_snapshot_json(&before_entry, &before_lines);

    // Étape 5 : INSERT audit_log AVANT le DELETE (ordre critique — la
    // trace doit exister avant que la source disparaisse). Par ACTEUR : une
    // suppression par clé d'API porte la clé (C-15-8-8).
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "journal_entry.deleted",
            "journal_entry",
            id,
            Some(snapshot),
        ),
    )
    .await?;

    // Étape 5-bis (Story 41-3, #235) : les pièces jointes survivent à
    // l'écriture. Elles sont détachées ICI, avec le numéro, la date et le
    // libellé lus à l'étape 4 sous le verrou ; la clé étrangère
    // (`ON DELETE SET NULL`) les détacherait aussi, mais sans ce contexte. Quel
    // que soit `enforce_ownership` : la dévalidation d'une facture en hérite.
    super::journal_entry_documents::detach_in_tx(tx, &before_entry).await?;

    // Étape 6 : DELETE (les lignes suivent par CASCADE).
    sqlx::query("DELETE FROM journal_entries WHERE id = ?")
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;

    Ok(())
}

/// Story 9-2b T3.2.1 — Liste **toutes** les écritures d'une company sans
/// pagination ni filtre, pour l'export global ZIP (souveraineté).
///
/// Distincte de [`list_by_company_paginated`] (qui charge aussi les lignes par
/// N+1 pour l'UI). Cette fn retourne uniquement les en-têtes ; les lignes sont
/// fournies en un seul JOIN par [`list_all_lines_by_company`] pour éviter le
/// N+1 sur 5 000+ écritures (spec §scope-tables).
///
/// Tri stable `entry_date, id` (cohérent format d'export reproductible).
pub async fn list_all_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<JournalEntry>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(format!(
        "SELECT {ENTRY_COLUMNS} FROM journal_entries \
         WHERE company_id = ? \
         ORDER BY entry_date, id"
    )))
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Story 9-2b T3.2.2 — Liste **toutes** les lignes d'écriture d'une company
/// via un **single-query JOIN** (anti-N+1).
///
/// `JournalEntryLine` n'a pas de `company_id` direct ground-truth
/// (`entities/journal_entry.rs:144-151`) — le scoping multi-tenant passe par
/// `journal_entries.company_id` via `JOIN`.
///
/// Tri `entry_id, line_order` pour stabilité d'export (les lignes d'une même
/// entry sont contiguës et ordonnées).
pub async fn list_all_lines_by_company<'e, E>(
    executor: E,
    company_id: i64,
) -> Result<Vec<JournalEntryLine>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_as::<_, JournalEntryLine>(
        "SELECT jel.id, jel.entry_id, jel.account_id, jel.line_order, jel.debit, jel.credit, \
                jel.project_id, jel.lettering_key, jel.lettering_origin, \
                jel.amount_currency, jel.exchange_rate, jel.rate_source, \
                jel.vat_code_id, jel.vat_role, jel.vat_group, jel.vat_base_amount, \
                jel.vat_activity_id, a.currency AS account_currency \
         FROM journal_entry_lines jel \
         JOIN journal_entries je ON jel.entry_id = je.id \
         JOIN accounts a ON a.id = jel.account_id \
         WHERE je.company_id = ? \
         ORDER BY jel.entry_id, jel.line_order",
    )
    .bind(company_id)
    .fetch_all(executor)
    .await
    .map_err(map_db_error)
}

/// Supprime toutes les écritures d'une company.
///
/// Les lignes suivent par `ON DELETE CASCADE`.
///
/// ⚠️ **Ce doc-comment annonçait « utilisé par `reset_demo` » — c'était faux**, et
/// cette erreur a coûté une passe de revue à la Story 24-4a. `reset_demo`
/// (`kesh-seed`) pose `SET FOREIGN_KEY_CHECKS=0` et fait ses propres `DELETE` en
/// SQL brut ; il n'emprunte pas ce chemin. Les seuls appelants sont les
/// **teardowns des tests** de ce module. Un commentaire périmé coûte ce qu'un
/// compteur faux coûte ailleurs.
///
/// ⛔ **Le `NULL` préalable n'est pas un raffinement, il est nécessaire.**
/// `reverses_entry_id` est une clé étrangère **auto-référente** en `RESTRICT`, et
/// InnoDB vérifie les FK **ligne par ligne, sans différer** : sur un `DELETE`
/// monolithique, si l'origine est traitée avant sa contre-passation, la
/// contrainte déclenche une 1451. Le résultat dépendrait donc de l'ordre de
/// parcours — un échec **intermittent**, ce qui est pire qu'un échec franc.
pub async fn delete_all_by_company(pool: &MySqlPool, company_id: i64) -> Result<u64, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    sqlx::query("UPDATE journal_entries SET reverses_entry_id = NULL WHERE company_id = ?")
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;
    let rows = sqlx::query("DELETE FROM journal_entries WHERE company_id = ?")
        .bind(company_id)
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?
        .rows_affected();
    tx.commit().await.map_err(map_db_error)?;
    Ok(rows)
}

/// Un motif de refus de contre-passation : le motif, l'identifiant de la pièce
/// qui le porte, et son étiquette lisible (numéro de pièce ou de compte).
pub type ReversalBlockerHit = (ReversalBlocker, Option<i64>, Option<String>);

// ---------------------------------------------------------------------------
// Propriété des écritures, par lot (Story 15-1b-0)
// ---------------------------------------------------------------------------

/// Le type d'une pièce propriétaire, dans l'ordre de précédence de
/// [`reversal_blockers`] (rangs 3 à 8) — l'ordre des variants EST cet ordre
/// (`Ord` dérivé), et [`document_owners`] trie chaque vecteur par lui.
///
/// Les trois méthodes sont la **source unique** (Story 15-1b-0, D1 ;
/// C-15-1b-0-2) de la correspondance type → motif, de la liste R5 des lignes
/// de pièce et des chaînes sérialisées — jamais une seconde liste ailleurs.
/// Un type de pièce propriétaire neuf s'ajoute ici et dans [`document_owners`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DocumentKind {
    /// Facture client (`invoices.journal_entry_id`) — rang 3.
    Invoice,
    /// Avoir (`credit_notes.journal_entry_id`) — rang 4.
    CreditNote,
    /// Facture fournisseur, achat **ou** règlement
    /// (`supplier_invoices.purchase_journal_entry_id`,
    /// `settlement_journal_entry_id`) — rang 5.
    SupplierInvoice,
    /// Règlement de facture client (`invoice_settlements.journal_entry_id`) —
    /// rang 6.
    Settlement,
    /// Transaction bancaire rapprochée (`bank_transactions.matched_entry_id`) —
    /// rang 7.
    BankTransaction,
    /// Décompte de TVA dont c'est l'écriture de décompte
    /// (`vat_returns.settlement_entry_id`, Story tva4b-1) — rang 8, après la
    /// transaction bancaire. L'écriture se contre-passe par l'annulation de la
    /// comptabilisation (`DELETE /vat-returns/{id}/settlement`), seule autorité
    /// ([`ReversalAuthority::VatReturn`]).
    VatReturn,
}

impl DocumentKind {
    /// Le motif de contre-passation que porte ce type — la table de
    /// correspondance, écrite UNE fois, employée par [`reversal_blockers`]
    /// (pour rendre [`ReversalBlockerHit`]) et par le refus R5 du lettrage
    /// manuel (`letterings::first_document_owner`, pour
    /// [`DbError::LetteringLineOwnedByDocument`]).
    pub fn reversal_blocker(self) -> ReversalBlocker {
        match self {
            Self::Invoice => ReversalBlocker::OwnedByInvoice,
            Self::CreditNote => ReversalBlocker::OwnedByCreditNote,
            Self::SupplierInvoice => ReversalBlocker::OwnedBySupplierInvoice,
            Self::Settlement => ReversalBlocker::OwnedBySettlement,
            Self::BankTransaction => ReversalBlocker::MatchedBankTransaction,
            Self::VatReturn => ReversalBlocker::OwnedByVatReturn,
        }
    }

    /// R5 : ce type fait-il d'une ligne une **ligne de pièce**, non lettrable à
    /// la main ? Vrai pour la facture, l'avoir, la facture fournisseur et le
    /// règlement ; **faux pour la transaction bancaire** — une ligne seulement
    /// rapprochée reste lettrable (`a_bank_matched_entry_is_not_a_document`).
    /// Employé par `letterings::first_document_owner` et par la vue des postes
    /// ouverts (15-1b) — jamais une seconde liste.
    pub fn blocks_manual_lettering(self) -> bool {
        match self {
            Self::Invoice | Self::CreditNote | Self::SupplierInvoice | Self::Settlement => true,
            // Story tva4b-1 (C-1-8) : lettrer la ligne du compte de décompte
            // avec son paiement est légitime et ne change aucun montant.
            Self::BankTransaction | Self::VatReturn => false,
        }
    }

    /// La valeur sérialisée : `invoice`, `creditNote`, `supplierInvoice`,
    /// `settlement`, `bankTransaction` — celle de `documentType` dans l'audit
    /// du lettrage (`letterings::DocumentRef`, typé par ce type) et de
    /// `document.type` de la vue des postes ouverts (15-1b).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::CreditNote => "creditNote",
            Self::SupplierInvoice => "supplierInvoice",
            Self::Settlement => "settlement",
            Self::BankTransaction => "bankTransaction",
            Self::VatReturn => "vatReturn",
        }
    }

    /// Le code de ce type dans la colonne `kind` de la requête de
    /// [`document_owners`] (0 à 5) — l'inverse de [`DocumentKind::from_rank`].
    /// ⚠️ Rien à voir avec les « rangs 3 à 8 » de la précédence de
    /// [`reversal_blockers`] : ce n'est qu'un identifiant de transport.
    const fn rank(self) -> i64 {
        match self {
            Self::Invoice => 0,
            Self::CreditNote => 1,
            Self::SupplierInvoice => 2,
            Self::Settlement => 3,
            Self::BankTransaction => 4,
            Self::VatReturn => 5,
        }
    }

    fn from_rank(rank: i64) -> Result<Self, DbError> {
        [
            Self::Invoice,
            Self::CreditNote,
            Self::SupplierInvoice,
            Self::Settlement,
            Self::BankTransaction,
            Self::VatReturn,
        ]
        .into_iter()
        .find(|k| k.rank() == rank)
        .ok_or_else(|| {
            DbError::Invariant(format!("document_owners : type de pièce {rank} inconnu"))
        })
    }
}

/// La pièce qui possède une écriture (Story 15-1b-0, D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentOwner {
    pub kind: DocumentKind,
    /// Identifiant de la pièce (facture, avoir, facture fournisseur, ligne
    /// `invoice_settlements`, transaction bancaire).
    pub id: i64,
    /// Numéro de la pièce quand elle en a un (facture, avoir, facture
    /// fournisseur), sinon `None` — lu sur la MÊME ligne que `id`. Pour une facture
    /// fournisseur, celui **du fournisseur** ; le numéro interne est à côté.
    pub number: Option<String>,
    /// Pour [`DocumentKind::SupplierInvoice`] : le numéro interne (Story 33-1b, #926) ;
    /// `None` sinon.
    pub internal_number: Option<String>,
    /// Pour [`DocumentKind::Settlement`] : la facture réglée
    /// (`invoice_settlements.invoice_id`) ; `None` sinon.
    pub invoice_id: Option<i64>,
    /// Pour [`DocumentKind::Settlement`] : le numéro de la facture réglée
    /// (`None` aussi si elle n'en a pas) ; `None` sinon.
    pub invoice_number: Option<String>,
}

impl DocumentOwner {
    /// Ce qui nomme la pièce dans un refus (Story 33-1b, C-e331-20) : pour une facture
    /// fournisseur, la forme courte, le numéro interne d'abord ; pour une autre pièce,
    /// son numéro tel quel.
    pub fn display_label(&self) -> Option<String> {
        if self.kind == DocumentKind::SupplierInvoice {
            kesh_core::invoice_format::supplier_invoice_short_label(
                self.internal_number.as_deref(),
                self.number.as_deref(),
            )
        } else {
            self.number.clone()
        }
    }
}

/// Taille d'une tranche de [`document_owners`] : une instruction par tranche.
const DOCUMENT_OWNERS_BATCH: usize = 500;

/// Story 86-9 (revue Pt2p4) — `FROM … WHERE` des contre-passations `r` de l'achat `p`
/// d'une facture fournisseur **annulée**, datées du jour de l'achat (Story 63-1) : la
/// même période, la même méthode, deux lignes qui se compensent. À compléter par
/// `AND …` ; `r`, `p`, `sa`, `lp` et `lr` sont pris.
///
/// Revue Pt2p5 (M1) : les deux écritures doivent être encore **en miroir**, ligne pour
/// ligne : à chaque position (`line_order`, unique dans l'écriture et gardé par la
/// contre-passation), même compte, débit et crédit échangés, mêmes code, rôle, activité
/// et base déclarée de TVA ; aucune ligne de plus d'un côté. Un
/// recodage d'un seul côté rompt la compensation, et l'ancien message revient.
const ANNULATION_DE_MEME_DATE: &str = "FROM journal_entries r \
     JOIN journal_entries p ON p.id = r.reverses_entry_id AND p.company_id = r.company_id \
     JOIN supplier_invoices sa ON sa.purchase_journal_entry_id = p.id \
                              AND sa.company_id = p.company_id \
     WHERE BINARY sa.status = 'cancelled' AND r.entry_date = p.entry_date \
       AND NOT EXISTS (SELECT 1 FROM journal_entry_lines lp WHERE lp.entry_id = p.id \
             AND NOT EXISTS (SELECT 1 FROM journal_entry_lines lr WHERE lr.entry_id = r.id \
                   AND lr.line_order = lp.line_order AND lr.account_id = lp.account_id \
                   AND lr.debit = lp.credit AND lr.credit = lp.debit \
                   AND lr.vat_code_id <=> lp.vat_code_id AND lr.vat_role <=> lp.vat_role \
                   AND lr.vat_activity_id <=> lp.vat_activity_id \
                   AND lr.vat_base_amount <=> lp.vat_base_amount)) \
       AND NOT EXISTS (SELECT 1 FROM journal_entry_lines lr WHERE lr.entry_id = r.id \
             AND NOT EXISTS (SELECT 1 FROM journal_entry_lines lp WHERE lp.entry_id = p.id \
                   AND lr.line_order = lp.line_order))";

/// **La propriété d'un lot d'écritures** (Story 15-1b-0, D1) : pour chaque
/// écriture du lot, les pièces qui la possèdent — facture, avoir, facture
/// fournisseur, règlement, transaction bancaire, décompte de TVA (tva4b-1).
///
/// - Rendu : une table `écriture → Vec<DocumentOwner>`, chaque vecteur **dans
///   l'ordre de précédence** de [`DocumentKind`]. Une écriture **sans**
///   propriétaire est **absente** de la table — jamais présente avec un
///   vecteur vide ; une écriture d'une autre société, ou inexistante, l'est
///   aussi.
/// - **Au plus un propriétaire par type et par écriture : le plus petit
///   `id`.** Hors règlement groupé, une pièce par type (invariant applicatif,
///   non une contrainte) ; sur des données qui le violent, le choix est
///   déterministe, et `id` et `number` sortent **de la même ligne** (table
///   dérivée `GROUP BY` + `MIN(id)` jointe en retour sur `id`). ⚠️ Depuis la
///   Story 43-1a (#823), une écriture de **règlement groupé** porte plusieurs
///   règlements clients (unicité `(journal_entry_id, invoice_id)`) ou paie
///   plusieurs factures fournisseur : le motif `OwnedBySettlement` (ou
///   `OwnedBySupplierInvoice`) nomme alors **le plus petit** d'entre eux. Le
///   gel est juste — l'écriture est possédée —, le message ne nomme qu'une
///   pièce (limite assumée de la fiche) ; le groupe se défait par le
///   dé-rapprochement de sa transaction.
/// - **Forme** : une instruction par tranche de 500 écritures, `UNION ALL` de
///   six blocs bornés par la liste et par `je.company_id`. Le bloc
///   fournisseur lit ses **deux** colonnes par un `UNION ALL` dans sa dérivée
///   — ⛔ jamais un `CASE` qui n'en choisirait qu'une par facture : l'achat et
///   le règlement d'une même facture, présents dans un même lot, seraient
///   l'un des deux perdus (une ligne de règlement rendue libre, en silence).
/// - Liste vide → table vide **sans requête** ; doublons dédupliqués et triés
///   avant découpage (tranches déterministes).
///
/// ⛔ **Une connexion, pas un `Executor` générique** (C-15-1b-10, patron
/// C-15-8-24 de [`modification_guard`]) : la fonction enchaîne plusieurs
/// instructions. Une transaction se passe déréférencée (`&mut **tx`), une
/// connexion se reprête (`&mut *conn`).
pub async fn document_owners(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    entry_ids: &[i64],
) -> Result<BTreeMap<i64, Vec<DocumentOwner>>, DbError> {
    #[derive(sqlx::FromRow)]
    struct OwnerRow {
        entry_id: i64,
        kind: i64,
        id: i64,
        number: Option<String>,
        internal_number: Option<String>,
        invoice_id: Option<i64>,
        invoice_number: Option<String>,
    }

    let ids: Vec<i64> = entry_ids
        .iter()
        .copied()
        .collect::<BTreeSet<i64>>()
        .into_iter()
        .collect();
    let mut owners: BTreeMap<i64, Vec<DocumentOwner>> = BTreeMap::new();
    for tranche in ids.chunks(DOCUMENT_OWNERS_BATCH) {
        let liste = vec!["?"; tranche.len()].join(",");
        // Chaque bloc : une dérivée `entry_id → MIN(id)` bornée par la liste,
        // jointe en retour sur `id` (numéro de la même ligne), puis sur
        // l'écriture de la société. Colonnes typées par CAST pour que
        // l'`UNION ALL` ne dépende pas du premier bloc. Story 34-11b (#972) :
        // l'écriture d'un virement porte deux transactions, une de chaque
        // côté ; le motif `MATCHED_BANK_TRANSACTION` n'en nomme qu'une (la
        // plus petite) — une suffit à refuser.
        let sql = format!(
            "SELECT d.entry_id, CAST({inv} AS SIGNED) AS kind, i.id, \
                    CAST(i.invoice_number AS CHAR) AS number, \
                    CAST(NULL AS CHAR) AS internal_number, \
                    CAST(NULL AS SIGNED) AS invoice_id, CAST(NULL AS CHAR) AS invoice_number \
               FROM (SELECT journal_entry_id AS entry_id, MIN(id) AS id FROM invoices \
                      WHERE journal_entry_id IN ({liste}) GROUP BY journal_entry_id) d \
               JOIN invoices i ON i.id = d.id \
               JOIN journal_entries je ON je.id = d.entry_id AND je.company_id = ? \
             UNION ALL \
             SELECT d.entry_id, CAST({cn} AS SIGNED), c.id, CAST(c.credit_note_number AS CHAR), \
                    CAST(NULL AS CHAR), CAST(NULL AS SIGNED), CAST(NULL AS CHAR) \
               FROM (SELECT journal_entry_id AS entry_id, MIN(id) AS id FROM credit_notes \
                      WHERE journal_entry_id IN ({liste}) GROUP BY journal_entry_id) d \
               JOIN credit_notes c ON c.id = d.id \
               JOIN journal_entries je ON je.id = d.entry_id AND je.company_id = ? \
             UNION ALL \
             SELECT d.entry_id, CAST({si} AS SIGNED), s.id, CAST(s.supplier_invoice_number AS CHAR), \
                    CAST(s.internal_number AS CHAR), CAST(NULL AS SIGNED), CAST(NULL AS CHAR) \
               FROM (SELECT u.entry_id, MIN(u.id) AS id FROM ( \
                       SELECT purchase_journal_entry_id AS entry_id, id FROM supplier_invoices \
                        WHERE purchase_journal_entry_id IN ({liste}) \
                       UNION ALL \
                       SELECT settlement_journal_entry_id AS entry_id, id FROM supplier_invoices \
                        WHERE settlement_journal_entry_id IN ({liste}) \
                     ) u GROUP BY u.entry_id) d \
               JOIN supplier_invoices s ON s.id = d.id \
               JOIN journal_entries je ON je.id = d.entry_id AND je.company_id = ? \
             UNION ALL \
             SELECT d.entry_id, CAST({st} AS SIGNED), st.id, CAST(NULL AS CHAR), \
                    CAST(NULL AS CHAR), CAST(st.invoice_id AS SIGNED), CAST(inv.invoice_number AS CHAR) \
               FROM (SELECT journal_entry_id AS entry_id, MIN(id) AS id FROM invoice_settlements \
                      WHERE journal_entry_id IN ({liste}) GROUP BY journal_entry_id) d \
               JOIN invoice_settlements st ON st.id = d.id \
               JOIN invoices inv ON inv.id = st.invoice_id \
               JOIN journal_entries je ON je.id = d.entry_id AND je.company_id = ? \
             UNION ALL \
             SELECT d.entry_id, CAST({bt} AS SIGNED), d.id, CAST(NULL AS CHAR), \
                    CAST(NULL AS CHAR), CAST(NULL AS SIGNED), CAST(NULL AS CHAR) \
               FROM (SELECT matched_entry_id AS entry_id, MIN(id) AS id FROM bank_transactions \
                      WHERE matched_entry_id IN ({liste}) GROUP BY matched_entry_id) d \
               JOIN journal_entries je ON je.id = d.entry_id AND je.company_id = ? \
             UNION ALL \
             SELECT d.entry_id, CAST({vr} AS SIGNED), d.id, CAST(NULL AS CHAR), \
                    CAST(NULL AS CHAR), CAST(NULL AS SIGNED), CAST(NULL AS CHAR) \
               FROM (SELECT settlement_entry_id AS entry_id, MIN(id) AS id FROM vat_returns \
                      WHERE settlement_entry_id IN ({liste}) GROUP BY settlement_entry_id) d \
               JOIN journal_entries je ON je.id = d.entry_id AND je.company_id = ?",
            vr = DocumentKind::VatReturn.rank(),
            inv = DocumentKind::Invoice.rank(),
            cn = DocumentKind::CreditNote.rank(),
            si = DocumentKind::SupplierInvoice.rank(),
            st = DocumentKind::Settlement.rank(),
            bt = DocumentKind::BankTransaction.rank(),
        );
        let mut query = sqlx::query_as::<_, OwnerRow>(sqlx::AssertSqlSafe(sql.as_str()));
        // Ordre des marqueurs : par bloc, la (ou les deux) liste(s), puis la
        // société — le fournisseur en porte deux.
        for listes in [1, 1, 2, 1, 1, 1] {
            for _ in 0..listes {
                for id in tranche {
                    query = query.bind(*id);
                }
            }
            query = query.bind(company_id);
        }
        let rows = query.fetch_all(&mut *conn).await.map_err(map_db_error)?;
        for row in rows {
            owners.entry(row.entry_id).or_default().push(DocumentOwner {
                kind: DocumentKind::from_rank(row.kind)?,
                id: row.id,
                number: row.number,
                internal_number: row.internal_number,
                invoice_id: row.invoice_id,
                invoice_number: row.invoice_number,
            });
        }
    }
    // ⛔ Le tri est la SEULE garantie de l'ordre de précédence : un `UNION ALL`
    // sans `ORDER BY` ne garantit pas l'ordre de ses blocs, même si MariaDB les
    // rend en pratique dans l'ordre d'écriture. Garde défensive, que les tests
    // ne peuvent pas faire rougir (revue P1, A-4 = B-2 = E5).
    for vecteur in owners.values_mut() {
        vecteur.sort_by_key(|o| o.kind);
    }
    Ok(owners)
}

/// Story 86-9 (revue P1 du point bloquant, H1 ; **provisoire**, à confirmer par le
/// décideur TVA) — le geste que Kesh permet sur chaque écriture d'une ligne de TVA
/// que la méthode de l'année ne compte pas :
///
/// - une écriture **sans pièce**, ni contre-passation ni contre-passée →
///   [`RemedeLigneNonServie::EditEntry`] (`PUT`) ;
/// - l'écriture d'une **facture client** qui se dévalide (mêmes empêchements que
///   `invoices::unvalidate` : réglée, créditée, rappelée, envoyée, rapprochée) →
///   `UnvalidateInvoice` ;
/// - l'écriture d'**achat** d'une facture fournisseur validée, hors lot de paiement
///   en cours et non rapprochée → `UnvalidateSupplierInvoice` ;
/// - tout le reste, et toute écriture qu'un **gel sans levée ici** fige — exercice
///   clos, exercice postérieur clos, décompte de TVA déposé — → `None`.
///
/// Avec le geste, **ce qui l'empêche ou le retient**
/// ([`EmpechementLigneNonServie`], revue Pt2p2, M3), tous les faits et non le premier :
/// l'écran les nomme.
///
/// ⚠️ Le verrou de période et le gel d'un compte **se lèvent** par un geste de
/// l'utilisateur : ils ne changent pas le geste rendu, mais sont nommés à côté de
/// lui. La marque de lettrage, que le refus nomme, ne l'est pas. Lecture **sans verrou**, en un nombre borné de requêtes : le
/// geste, lui, tranche.
pub async fn remedes_des_lignes_non_servies(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    entry_ids: &[i64],
) -> Result<std::collections::HashMap<i64, JugementLigneNonServie>, DbError> {
    use EmpechementLigneNonServie as E;
    use std::collections::{HashMap, HashSet};
    let faits = screen_freeze_facts_many(&mut *conn, company_id, entry_ids).await?;
    if faits.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<i64> = faits.keys().copied().collect();
    let owners = document_owners(&mut *conn, company_id, &ids).await?;
    // Les paiements détachés d'une facture fournisseur annulée (cf.
    // `modification_guard`) : jamais modifiables.
    let mut figees: HashSet<i64> =
        sqlx::query_scalar::<_, Option<i64>>(sqlx::AssertSqlSafe(format!(
            "SELECT CAST({DETACHED_SETTLEMENT_ENTRY} AS SIGNED) FROM {DETACHED_SETTLEMENT_TRACES} \
           AND si.status = 'cancelled'"
        )))
        .bind(company_id)
        .bind(company_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .flatten()
        .collect();
    // Ce qui empêche la pièce de l'écriture de repasser en brouillon.
    let mut pieces: HashMap<i64, Vec<E>> = HashMap::new();
    let mut achats: HashSet<i64> = HashSet::new();
    for tranche in ids.chunks(DOCUMENT_OWNERS_BATCH) {
        let liste = vec!["?"; tranche.len()].join(",");
        // Une contre-passation, une écriture contre-passée, une réévaluation.
        let figees_sql = format!(
            "SELECT je.id FROM journal_entries je \
             WHERE je.company_id = ? AND je.id IN ({liste}) \
               AND (je.reverses_entry_id IS NOT NULL \
                 OR EXISTS (SELECT 1 FROM journal_entries r \
                            WHERE r.reverses_entry_id = je.id AND r.company_id = je.company_id) \
                 OR EXISTS (SELECT 1 FROM journal_entry_lines l \
                            WHERE l.entry_id = je.id AND BINARY l.rate_source = ?))"
        );
        let mut q =
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(figees_sql.as_str())).bind(company_id);
        for id in tranche {
            q = q.bind(*id);
        }
        figees.extend(
            q.bind(kesh_core::accounting::fx::RateProvenance::Revaluation.as_str())
                .fetch_all(&mut *conn)
                .await
                .map_err(map_db_error)?,
        );
        // Les mêmes empêchements que `invoices::unvalidate`, plus la distinction
        // d'un règlement qui s'annule et d'un solde qui ne s'annule pas (reste
        // soldé, ou facture payée avant les lignes de règlement). Revue Pt2p3 (L3) :
        // un règlement qui s'annule est « simple » s'il est le seul de la facture,
        // unitaire (`journal_entry_line_id` nul). Revue Pt2p5 (L2) : seul le règlement
        // groupé porte une ligne et partage son écriture avec d'autres factures ; un
        // groupe d'une seule facture, admis avec un écart ou des frais de rappel, porte
        // aussi sa ligne. La condition « l'écriture règle une autre facture », jamais
        // vraie sans la première, est retirée.
        let clients_sql = format!(
            "SELECT i.journal_entry_id, i.paid_at IS NOT NULL, i.emailed_at IS NOT NULL, \
                    EXISTS (SELECT 1 FROM credit_notes c WHERE c.invoice_id = i.id), \
                    EXISTS (SELECT 1 FROM invoice_reminders m WHERE m.invoice_id = i.id), \
                    EXISTS (SELECT 1 FROM invoice_settlements st WHERE st.invoice_id = i.id), \
                    EXISTS (SELECT 1 FROM invoice_settlements st WHERE st.invoice_id = i.id \
                              AND BINARY st.settlement_type = 'write_off'), \
                    (SELECT COUNT(*) FROM invoice_settlements st WHERE st.invoice_id = i.id) = 1 \
                    AND NOT EXISTS (SELECT 1 FROM invoice_settlements st \
                                     WHERE st.invoice_id = i.id \
                                       AND st.journal_entry_line_id IS NOT NULL) \
               FROM invoices i \
              WHERE i.company_id = ? AND i.journal_entry_id IN ({liste})"
        );
        let mut q = sqlx::query_as::<_, (i64, bool, bool, bool, bool, bool, bool, bool)>(
            sqlx::AssertSqlSafe(clients_sql.as_str()),
        )
        .bind(company_id);
        for id in tranche {
            q = q.bind(*id);
        }
        for (id, payee, envoyee, creditee, rappelee, reglee, soldee, simple) in
            q.fetch_all(&mut *conn).await.map_err(map_db_error)?
        {
            let annulable = reglee && !soldee;
            pieces.entry(id).or_default().extend(
                [
                    (envoyee, E::InvoiceEmailed),
                    (creditee, E::InvoiceCredited),
                    (rappelee, E::InvoiceReminded),
                    (annulable && simple, E::InvoiceSettled),
                    (annulable && !simple, E::InvoiceSettledJointly),
                    (!annulable && (payee || reglee), E::InvoicePaid),
                ]
                .into_iter()
                .filter_map(|(vrai, e)| vrai.then_some(e)),
            );
        }
        let fournisseurs_sql = format!(
            "SELECT s.purchase_journal_entry_id, BINARY s.status = 'paid', \
                    BINARY s.status <> 'open' AND BINARY s.status <> 'paid', \
                    EXISTS (SELECT 1 {} AND pbi.supplier_invoice_id = s.id), \
                    BINARY s.status = 'cancelled' AND EXISTS (SELECT 1 {ANNULATION_DE_MEME_DATE} \
                              AND p.id = s.purchase_journal_entry_id) \
               FROM supplier_invoices s \
              WHERE s.company_id = ? AND s.purchase_journal_entry_id IN ({liste})",
            super::payment_batches::OPEN_BATCH_LINE_SQL
        );
        let mut q = sqlx::query_as::<_, (i64, bool, bool, bool, bool)>(sqlx::AssertSqlSafe(
            fournisseurs_sql.as_str(),
        ))
        .bind(company_id);
        for id in tranche {
            q = q.bind(*id);
        }
        for (id, payee, annulee, en_lot, compensee) in
            q.fetch_all(&mut *conn).await.map_err(map_db_error)?
        {
            achats.insert(id);
            pieces.entry(id).or_default().extend(
                [
                    (payee, E::SupplierInvoicePaid),
                    (annulee, E::EntryFixed),
                    (en_lot, E::SupplierInvoiceInBatch),
                    (compensee, E::SupplierInvoiceCancelled),
                ]
                .into_iter()
                .filter_map(|(vrai, e)| vrai.then_some(e)),
            );
        }
        // Revue Pt2p4 — la contre-passation de l'annulation d'une facture fournisseur,
        // datée de l'achat (Story 63-1) : elle compense l'achat, non compté comme elle.
        let annulations_sql = format!(
            "SELECT r.id {ANNULATION_DE_MEME_DATE} \
                AND r.company_id = ? AND r.id IN ({liste})"
        );
        let mut q = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(annulations_sql.as_str()))
            .bind(company_id);
        for id in tranche {
            q = q.bind(*id);
        }
        for id in q.fetch_all(&mut *conn).await.map_err(map_db_error)? {
            pieces
                .entry(id)
                .or_default()
                .push(E::SupplierInvoiceCancelled);
        }
    }

    Ok(faits
        .into_iter()
        .map(|(id, f)| {
            let mut empechements = pieces.remove(&id).unwrap_or_default();
            if figees.contains(&id) {
                empechements.push(E::EntryFixed);
            }
            empechements.extend(f.permission().freezes.iter().map(|g| match g {
                Gel::FiscalYearClosed { .. } | Gel::LaterFiscalYearClosed { .. } => {
                    E::FiscalYearClosed
                }
                Gel::VatReturnFrozen { .. } | Gel::VatPeriodFiled { .. } => E::VatReturnFiled,
                Gel::PeriodLocked { .. } => E::PeriodLocked,
                Gel::AccountFrozenFull { .. } | Gel::AccountFrozenAmounts { .. } => {
                    E::AccountFrozen
                }
            }));
            let kinds: Vec<DocumentKind> = owners
                .get(&id)
                .map(|o| o.iter().map(|o| o.kind).collect())
                .unwrap_or_default();
            // La pièce dont l'écriture suit l'état. L'écriture de paiement d'une
            // facture fournisseur, sans ligne lue ci-dessus, n'est pas l'achat.
            let geste = match kinds.as_slice() {
                [] => RemedeLigneNonServie::EditEntry,
                k if k.contains(&DocumentKind::Invoice) => RemedeLigneNonServie::UnvalidateInvoice,
                k if k.contains(&DocumentKind::SupplierInvoice) && achats.contains(&id) => {
                    RemedeLigneNonServie::UnvalidateSupplierInvoice
                }
                _ => RemedeLigneNonServie::None,
            };
            if kinds.contains(&DocumentKind::BankTransaction) {
                empechements.push(E::BankMatched);
            }
            if geste == RemedeLigneNonServie::None
                && kinds.iter().any(|k| *k != DocumentKind::BankTransaction)
            {
                empechements.push(E::OtherDocument);
            }
            empechements.sort_unstable();
            empechements.dedup();
            let leve = |e: &E| matches!(e, E::PeriodLocked | E::AccountFrozen);
            let remede = if empechements.iter().all(leve) {
                geste
            } else {
                RemedeLigneNonServie::None
            };
            (
                id,
                JugementLigneNonServie {
                    remede,
                    empechements,
                },
            )
        })
        .collect())
}

/// Recense ce qui **empêche** de contre-passer une écriture (Story 24-4a, #380).
///
/// Rend `None` quand l'écriture est contre-passable, et `Some((motif, id de la
/// pièce))` sinon — c'est-à-dire le **premier** des motifs de
/// [`reversal_blockers`], qui porte seul la logique (Story 25-3-a-1) : deux
/// lectures, un instantané dès que l'appelant tient une transaction (cf.
/// [`reversal_blockers`]).
///
/// ⚠️ La **précédence** est l'ordre des motifs de [`reversal_blockers`], et elle
/// est figée : les causes se cumulent, et le champ exposé à l'écran est scalaire.
///
/// ⚠️ **Le compte archivé EST évalué ici**, en dernier de la précédence — parce
/// que l'AC 11 exige que l'écran masque le bouton **avant** le clic. Ne le
/// contrôler qu'à l'écriture ferait afficher un bouton qui échoue.
///
/// Son refus à l'ÉCRITURE reste un **400** qui NOMME les comptes à réactiver
/// ([`DbError::ReversalAccountsArchived`]) ; ce code-ci ne sert que la lecture.
pub async fn reversal_blocker(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
) -> Result<Option<ReversalBlockerHit>, DbError> {
    Ok(reversal_blockers(conn, company_id, id)
        .await?
        .into_iter()
        .next())
}

/// **Tous** les motifs qui empêchent de contre-passer une écriture, dans l'ordre
/// de précédence (Story 25-3-a-1).
///
/// ⛔ **Pourquoi la liste, et pas seulement le premier.** Une contre-passation
/// « au titre de son propriétaire » ([`reverse_owned_in_tx`]) lève **un** motif
/// — celui de la pièce qu'elle annule — et doit voir les **suivants**. Un
/// règlement encaissé par rapprochement bancaire porte `OwnedBySettlement`
/// (rang 6) **et** `MatchedBankTransaction` (rang 7) : ne connaître que le
/// premier ferait contre-passer en silence un paiement que la banque dit
/// rapproché.
///
/// **Deux lectures** (Story 15-1b-0, D2) : la sienne pour les rangs 1, 2 et 8
/// (contre-passation, contre-passée, compte archivé), et [`document_owners`]
/// pour les rangs 3 à 8 — la propriété n'est écrite qu'une fois. Elles lisent
/// **un instantané** dès que l'appelant tient une transaction : en `REPEATABLE
/// READ`, l'instantané se fige à la première lecture et vaut pour la seconde.
/// ⚠️ Cette propriété repose sur le **niveau d'isolation par défaut**
/// d'InnoDB, que Kesh ne configure pas. Sur une connexion nue (autocommit),
/// chaque lecture a le sien.
///
/// Écriture introuvable (ou d'une autre société) → [`DbError::NotFound`].
pub async fn reversal_blockers(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    id: i64,
) -> Result<Vec<ReversalBlockerHit>, DbError> {
    /// Les trois causes que la propriété ne couvre pas, telles que la requête
    /// les rend.
    #[derive(sqlx::FromRow)]
    struct BlockerRow {
        reverses_entry_id: Option<i64>,
        reversed_by: Option<i64>,
        archived_account_number: Option<String>,
    }

    let row: Option<BlockerRow> = sqlx::query_as(
        "SELECT \
           je.reverses_entry_id, \
           (SELECT r.id FROM journal_entries r \
             WHERE r.reverses_entry_id = je.id AND r.company_id = je.company_id LIMIT 1) AS reversed_by, \
           (SELECT a.number FROM journal_entry_lines jel \
             JOIN accounts a ON a.id = jel.account_id \
             WHERE jel.entry_id = je.id AND a.active = FALSE \
             ORDER BY a.number LIMIT 1) AS archived_account_number \
         FROM journal_entries je \
         WHERE je.id = ? AND je.company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;

    let row = row.ok_or(DbError::NotFound)?;

    // ⚠️ Ordre = précédence. Ne pas réordonner sans réordonner la spec (D6).
    // ⚠️ Le NUMÉRO de la pièce accompagne son identifiant quand il existe : un
    // message qui dit « la facture F-2026-014 » se comprend, un `documentId: 47`
    // ne se comprend pas. Toutes les pièces n'en ont pas — un règlement et une
    // transaction bancaire n'ont que leur identifiant.
    let mut blockers: Vec<ReversalBlockerHit> = Vec::new();
    if row.reverses_entry_id.is_some() {
        blockers.push((ReversalBlocker::IsAReversal, row.reverses_entry_id, None));
    }
    if row.reversed_by.is_some() {
        blockers.push((ReversalBlocker::AlreadyReversed, row.reversed_by, None));
    }
    // Rangs 3 à 7 — dans l'ordre de `DocumentKind`, que `document_owners` trie.
    if let Some(owners) = document_owners(&mut *conn, company_id, &[id])
        .await?
        .remove(&id)
    {
        for owner in owners {
            let etiquette = owner.display_label();
            blockers.push((owner.kind.reversal_blocker(), Some(owner.id), etiquette));
        }
    }
    if row.archived_account_number.is_some() {
        // ⛔ En dernier : c'est le seul motif que l'utilisateur peut lever
        // lui-même (réactiver le compte), et l'annoncer avant un motif de
        // propriété ferait croire qu'une facture deviendrait contre-passable.
        //
        // ⚠️ L'étiquette porte le **numéro du compte**, et `document_id` reste
        // `None` : un compte n'est pas une pièce. Sans ce numéro, l'écran dirait
        // « réactivez-LE » sans dire lequel, sur une écriture qui peut porter dix
        // lignes — le refus qui NOMME (le 400 de l'écriture) étant devenu
        // inatteignable depuis que le bouton est masqué. *(Passe 2 de revue.)*
        blockers.push((
            ReversalBlocker::AccountArchived,
            None,
            row.archived_account_number,
        ));
    }
    Ok(blockers)
}

/// Rend l'écriture qui **contre-passe** celle-ci, s'il en existe une.
///
/// Dérivé de l'`UNIQUE` — pas de seconde colonne à tenir cohérente (D2).
///
/// ⚠️ **Scopée par `company_id` par DÉFENSE EN PROFONDEUR.** Aujourd'hui une
/// contre-passation naît toujours dans la société de son origine ([`reverse`]
/// reprend le `company_id` de l'appelant), si bien que le filtre est redondant.
/// Mais la sûreté de la lecture reposerait alors entièrement sur un invariant
/// d'ÉCRITURE, que rien n'oblige à tenir — et `reversal_blocker`, elle, filtre.
/// Deux lectures voisines qui ne se scopent pas pareil finissent par diverger.
pub async fn reversed_by<'e, E>(
    executor: E,
    company_id: i64,
    id: i64,
) -> Result<Option<i64>, DbError>
where
    E: sqlx::Executor<'e, Database = sqlx::MySql>,
{
    sqlx::query_scalar::<_, i64>(
        "SELECT id FROM journal_entries WHERE reverses_entry_id = ? AND company_id = ?",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)
}

/// Contre-passe une écriture **dans une transaction fournie**, sans `BEGIN` ni
/// `COMMIT` (Story 25-3-zero).
///
/// ⛔ **Pourquoi cette fonction existe.** Annuler un règlement ou un
/// rapprochement suppose, dans **une seule** transaction : contre-passer
/// l'écriture, défaire l'état dérivé — ligne de règlement côté client,
/// colonnes de statut côté fournisseur, lien de rapprochement côté banque — et
/// journaliser. Avec [`reverse`], qui commite elle-même, c'est impossible : la
/// contre-passation serait validée **avant** le reste, et un échec ultérieur
/// laisserait une écriture inverse sans son effet. *Une facture qui se dit
/// impayée alors que le grand livre dit le contraire.*
///
/// ⛔ **ET C'EST CE QUI EMPÊCHE UNE SECONDE CONTRE-PASSATION.**
/// `supplier_invoices::cancel` réécrivait la sienne à la main — elle ne posait
/// jamais `reverses_entry_id` et ne consultait jamais [`reversal_blocker`]
/// (#454). Depuis la Story 25-3-c, elle passe par ce socle. ⚠️ Toute
/// annulation qui contre-passe une écriture passe par ici : ne pas en réécrire
/// une à la main.
///
/// N'exécute **pas** de rollback en cas d'erreur (n'a qu'un `&mut` sur la
/// transaction) : l'appelant, propriétaire, en est responsable — le drop de
/// `Transaction` déclenche le rollback automatique de `sqlx`.
///
/// `dating` (Story 53-6a, #1674) : la datation de l'inverse —
/// [`CancellationDating::Today`], la date du jour lue **une fois** sur l'horloge
/// de la requête par l'appelant (Story 35-5a0, #929, #1022, #907 : la
/// contre-passation ne lit pas l'heure elle-même ;
/// `kesh-api/tests/date_du_jour_garde.rs` inventorie ceux qui la lisent), ou
/// [`CancellationDating::OriginDate`], la date de l'écriture d'origine, dans son
/// exercice — celle du dé-rapprochement et, depuis la Story 63-1, des trois
/// annulations depuis la fiche (règlement ou solde client, paiement fournisseur,
/// facture fournisseur).
///
/// `acteur` (Story 35-8a2, #431) : qui contre-passe — l'écriture inverse, la
/// trace `journal_entry.reversed` et le lettrage `reversal` portent sa clé d'API
/// quand il en a une.
pub async fn reverse_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    dating: CancellationDating,
) -> Result<JournalEntryWithLines, DbError> {
    reverse_in_tx_inner(tx, company_id, id, acteur, None, dating.into(), None).await
}

/// Ce qu'un appelant a **qualité** pour lever quand il contre-passe l'écriture
/// d'une pièce qu'il annule (Story 25-3-a-1).
///
/// ⛔ **Une autorité est ÉTROITE** : elle lève **un** motif, **pour une pièce
/// nommée**, et laisse la précédence se poursuivre. Un règlement client ne lève
/// pas le motif d'un autre règlement, et un règlement encaissé par
/// rapprochement reste refusé en `MatchedBankTransaction` — c'est le
/// dé-rapprochement (25-3-b) qui défait ce lien, pas l'annulation.
///
/// ⚠️ Une variante par geste d'annulation, **et seulement celles qu'un geste
/// exerce**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReversalAuthority {
    /// Annulation d'un règlement client : lève `OwnedBySettlement` pour la
    /// ligne `invoice_settlements` nommée, et pour elle seule.
    ClientSettlement { settlement_id: i64 },
    /// Annulation d'un règlement fournisseur (Story 25-3-a-2) : lève
    /// `OwnedBySupplierInvoice` pour la facture nommée — **et pour son écriture
    /// de RÈGLEMENT seulement**.
    ///
    /// ⛔ `reversal_blocker` attribue le même motif, avec le même identifiant de
    /// pièce, à l'écriture d'**achat** de la facture. La correspondance
    /// motif + pièce ne suffit donc pas : [`reverse_in_tx_inner`] vérifie en
    /// base que l'écriture est bien `settlement_journal_entry_id` de cette
    /// facture, et retire l'autorité sinon. ⚠️ Le contrôle vit **dans le
    /// socle**, pas dans le geste : le geste ne passe jamais que l'écriture de
    /// règlement, le contrôle y serait vrai par construction, donc intestable.
    SupplierSettlement { supplier_invoice_id: i64 },
    /// Annulation d'une facture fournisseur (Story 25-3-c, #454) : lève
    /// `OwnedBySupplierInvoice` pour la facture nommée — **et pour son écriture
    /// d'ACHAT seulement**. Symétrique exact de `SupplierSettlement` : le même
    /// contrôle en base, sur l'autre colonne.
    SupplierPurchase { supplier_invoice_id: i64 },
    /// Annulation de la comptabilisation d'un décompte de TVA (Story tva4b-1) :
    /// lève `OwnedByVatReturn` pour le décompte nommé, et pour lui seul. Aucun
    /// contrôle de rôle de colonne : une seule colonne possède
    /// (`vat_returns.settlement_entry_id`).
    VatReturn { vat_return_id: i64 },
}

impl ReversalAuthority {
    /// L'autorité lève-t-elle ce motif, porté par cette pièce ?
    fn exempts(self, blocker: ReversalBlocker, document_id: Option<i64>) -> bool {
        match self {
            Self::ClientSettlement { settlement_id } => {
                blocker == ReversalBlocker::OwnedBySettlement && document_id == Some(settlement_id)
            }
            Self::SupplierSettlement {
                supplier_invoice_id,
            }
            | Self::SupplierPurchase {
                supplier_invoice_id,
            } => {
                blocker == ReversalBlocker::OwnedBySupplierInvoice
                    && document_id == Some(supplier_invoice_id)
            }
            Self::VatReturn { vat_return_id } => {
                blocker == ReversalBlocker::OwnedByVatReturn && document_id == Some(vat_return_id)
            }
        }
    }
}

/// Contre-passe une écriture **au titre de son propriétaire**, dans une
/// transaction fournie (Story 25-3-a-1).
///
/// Même logique que [`reverse_in_tx`] — c'est la **même** fonction interne —,
/// à ceci près que le motif que l'`authority` a qualité pour lever n'est pas
/// opposé. Tous les autres le restent, dans leur ordre.
///
/// `dating` : la datation de l'inverse (Story 53-6a), cf. [`reverse_in_tx`]. Le
/// dé-rapprochement et, depuis la Story 63-1, les trois gestes depuis la fiche
/// passent `OriginDate` ; `Today` ne sert plus qu'aux tests de la queue (#1759).
pub async fn reverse_owned_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    authority: ReversalAuthority,
    dating: CancellationDating,
) -> Result<JournalEntryWithLines, DbError> {
    reverse_in_tx_inner(
        tx,
        company_id,
        id,
        acteur,
        Some(authority),
        dating.into(),
        None,
    )
    .await
}

/// La datation qu'une **annulation** choisit pour sa contre-passation — le type
/// public **étroit** des deux entrées [`reverse_in_tx`] et
/// [`reverse_owned_in_tx`] (Story 53-6a, #1674, D2, remède (i) de la validation
/// P2).
///
/// ⛔ **Pourquoi pas [`ReversalDating`] lui-même** : rendu public, il rendrait
/// `NextFiscalYearStart` passable à `reverse_owned_in_tx`, **avec une
/// autorité** — combinaison que le socle n'a jamais connue (aucune annulation de
/// pièce ne date au début de l'exercice suivant). Ce type n'expose que les deux
/// datations d'une annulation ; il se convertit en [`ReversalDating`], qui reste
/// privé, et la contre-passation reste **une** fonction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancellationDating {
    /// Datée **du jour** reçu (lu une fois sur l'horloge de la requête, Story
    /// 35-5a0), dans l'exercice ouvert qui le couvre — `/reverse` seul (et les
    /// tests de la queue, #1759) : depuis la Story 63-1, aucune annulation
    /// depuis la fiche ne le passe plus.
    Today(NaiveDate),
    /// Datée de l'**écriture d'origine**, dans **son** exercice, qui doit être
    /// ouvert (rouvert compris) — le dé-rapprochement (Story 53-6a, Q1 du
    /// Project Lead du 2026-11-27) et, depuis la Story 63-1 (#1752, #1753,
    /// #1754), le règlement ou solde client, le paiement fournisseur et la
    /// facture fournisseur : une annulation ne fausse jamais deux exercices.
    OriginDate,
}

impl From<CancellationDating> for ReversalDating {
    fn from(dating: CancellationDating) -> Self {
        match dating {
            CancellationDating::Today(today) => Self::Today(today),
            CancellationDating::OriginDate => Self::OriginDate,
        }
    }
}

/// La **datation** d'une contre-passation — paramètre interne de
/// [`reverse_in_tx_inner`], la contre-passation unique (Story 29-1b, #232).
///
/// ⛔ Ce n'est pas un second chemin : les trois valeurs passent par la **même**
/// fonction, et ne diffèrent qu'à l'étape (4) — l'exercice et la date de
/// l'écriture inverse. Liaison, lettrage, refus et audit sont communs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReversalDating {
    /// Datée **du jour**, dans l'exercice ouvert qui couvre ce jour — la
    /// contre-passation historique (Story 24-4a), celle de `/reverse` seul (et
    /// des tests de la queue, #1759). Le jour est celui que l'appelant a lu sur
    /// l'horloge de la requête (Story 35-5a0).
    Today(NaiveDate),
    /// Datée du **premier jour de l'exercice qui suit** celui de l'origine,
    /// dans cet exercice — pour les transitoires de fin d'exercice
    /// (`/reverse-at-next-fiscal-year-start`).
    NextFiscalYearStart,
    /// Datée de l'**écriture d'origine**, dans son exercice — le
    /// dé-rapprochement (Story 53-6a, #1674) et les trois annulations depuis la
    /// fiche (Story 63-1, #1752, #1753, #1754).
    OriginDate,
}

/// Ce que la règle de datation dit de l'écriture inverse — verdict **pur**,
/// sans base (Story 53-6a, AC-13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReversalDateVerdict {
    /// L'inverse se date de ce jour, dans l'exercice **ouvert** qui le couvre —
    /// que la contre-passation **confirme** ensuite par une lecture
    /// verrouillante.
    Dated(NaiveDate),
    /// L'inverse se date au premier jour de l'exercice qui suit celui de
    /// l'origine : la date se lit en base (`NextFiscalYearStart`), le verrou de
    /// période se juge alors sur elle.
    FirstDayOfNextFiscalYear,
    /// Datation `OriginDate`, exercice de l'origine **clos** : refus
    /// (`FISCAL_YEAR_CLOSED`, Q6 — on ne rouvre pas d'office).
    FiscalYearClosed,
    /// La date de l'inverse est **sous la borne** du verrou de période (seuil
    /// **inclusif**, celui de `create_in_tx_inner`, étape 1-bis) : refus
    /// `PERIOD_LOCKED` (Q2).
    PeriodLocked {
        locked_through: NaiveDate,
        attempted: NaiveDate,
    },
}

/// La règle de datation d'une contre-passation, **une fois** (Story 53-6a,
/// AC-13) : selon la datation, l'état de l'exercice de l'origine et la borne du
/// verrou de période, la date de l'inverse ou le motif qui la refuse.
///
/// - `Today(d)` : datée de `d` ; l'exercice de l'origine n'importe pas (une
///   écriture d'un exercice clos se contre-passe au jour, dans l'exercice
///   ouvert) ; `d <= borne` → `PeriodLocked`.
/// - `OriginDate` : exercice de l'origine clos → `FiscalYearClosed` (avant
///   tout) ; sinon datée de `origin_date`, et `origin_date <= borne` →
///   `PeriodLocked`.
/// - `NextFiscalYearStart` : la date se lit en base —
///   `FirstDayOfNextFiscalYear`, quels que soient l'état et la borne.
///
/// ⛔ « Rouvert » n'existe pas ici : un exercice rouvert est `Open` comme un
/// autre (il se teste en base, AC-3). Lecteurs : la queue commune des
/// annulations (rang `PeriodLocked`, `settlement_cancellation`) et l'étape (4)
/// de la contre-passation (sans borne : c'est `create_in_tx_inner` qui oppose le
/// verrou, avec ses deux dates — une seule garde par motif).
fn reversal_date_verdict(
    dating: ReversalDating,
    origin_date: NaiveDate,
    origin_fiscal_year_closed: bool,
    books_locked_through: Option<NaiveDate>,
) -> ReversalDateVerdict {
    let attempted = match dating {
        ReversalDating::NextFiscalYearStart => {
            return ReversalDateVerdict::FirstDayOfNextFiscalYear;
        }
        ReversalDating::OriginDate if origin_fiscal_year_closed => {
            return ReversalDateVerdict::FiscalYearClosed;
        }
        ReversalDating::OriginDate => origin_date,
        ReversalDating::Today(today) => today,
    };
    match books_locked_through {
        Some(locked_through) if attempted <= locked_through => ReversalDateVerdict::PeriodLocked {
            locked_through,
            attempted,
        },
        _ => ReversalDateVerdict::Dated(attempted),
    }
}

/// [`reversal_date_verdict`] pour une datation d'annulation — l'entrée de la
/// queue commune (`settlement_cancellation`), hors du module.
pub(crate) fn cancellation_date_verdict(
    dating: CancellationDating,
    origin_date: NaiveDate,
    origin_fiscal_year_closed: bool,
    books_locked_through: Option<NaiveDate>,
) -> ReversalDateVerdict {
    reversal_date_verdict(
        dating.into(),
        origin_date,
        origin_fiscal_year_closed,
        books_locked_through,
    )
}

/// Story 88-2 (AC-3, AC-9) — la conversion d'un gel en refus d'écrivain, sans
/// base : chaque variante, l'identifiant de l'exercice postérieur conservé, la
/// date tentée portée, la variante inerte rendue en `Invariant`.
#[cfg(test)]
mod conversion_des_gels {
    use super::{DbError, Gel, refusal_of};
    use chrono::NaiveDate;
    use kesh_core::accounting::freezes::FreezeLevel;

    fn d(m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, j).unwrap()
    }

    /// Revue de code P1 de 88-2 (L2) — le motif `ACCOUNT_FROZEN_FULL` ne porte
    /// qu'un gel complet.
    #[test]
    fn le_motif_de_gel_complet_ne_porte_qu_un_gel_complet() {
        use crate::errors::ModificationBlocker;
        let complet = Gel::AccountFrozenFull {
            account_id: 5,
            account_number: "1000".into(),
            through: d(3, 31),
        };
        let motif = ModificationBlocker::account_frozen_full(complet).expect("gel complet");
        assert_eq!(motif.code(), "ACCOUNT_FROZEN_FULL");
        assert_eq!(motif.label().as_deref(), Some("1000"));
        for autre in [
            Gel::PeriodLocked { through: d(3, 31) },
            Gel::AccountFrozenAmounts {
                account_id: 5,
                account_number: "1000".into(),
                through: d(3, 31),
            },
        ] {
            assert_eq!(ModificationBlocker::account_frozen_full(autre), None);
        }
    }

    #[test]
    fn chaque_gel_devient_son_refus() {
        assert!(matches!(
            refusal_of(
                &Gel::FiscalYearClosed {
                    fiscal_year_name: None
                },
                d(3, 1)
            ),
            DbError::FiscalYearClosed
        ));
        match refusal_of(
            &Gel::LaterFiscalYearClosed {
                fiscal_year_id: 77,
                fiscal_year_name: "2027".into(),
            },
            d(3, 1),
        ) {
            DbError::LaterFiscalYearClosed {
                fiscal_year_id,
                fiscal_year_name,
            } => assert_eq!((fiscal_year_id, fiscal_year_name.as_str()), (77, "2027")),
            autre => panic!("{autre:?}"),
        }
        match refusal_of(&Gel::PeriodLocked { through: d(3, 31) }, d(3, 2)) {
            DbError::PeriodLocked {
                locked_through,
                attempted,
            } => assert_eq!((locked_through, attempted), (d(3, 31), d(3, 2))),
            autre => panic!("{autre:?}"),
        }
        for (gel, niveau) in [
            (
                Gel::AccountFrozenFull {
                    account_id: 5,
                    account_number: "1000".into(),
                    through: d(3, 31),
                },
                FreezeLevel::Full,
            ),
            (
                Gel::AccountFrozenAmounts {
                    account_id: 5,
                    account_number: "1000".into(),
                    through: d(3, 31),
                },
                FreezeLevel::Amounts,
            ),
        ] {
            match refusal_of(&gel, d(3, 3)) {
                DbError::AccountFrozen {
                    account_id,
                    account_number,
                    level,
                    frozen_through,
                    attempted,
                } => {
                    assert_eq!((account_id, account_number.as_str()), (5, "1000"));
                    assert_eq!(
                        (level, frozen_through, attempted),
                        (niveau, d(3, 31), d(3, 3))
                    );
                }
                autre => panic!("{autre:?}"),
            }
        }
        // Story 84-2 (AC-7) — les deux gels de TVA, chacun son refus.
        let r = refusal_of(
            &Gel::VatReturnFrozen {
                vat_return_id: 7,
                period_start: d(1, 1),
                period_end: d(3, 31),
            },
            d(3, 1),
        );
        assert!(
            matches!(
                r,
                DbError::VatReturnFrozen { vat_return_id: 7, period_start, period_end }
                    if period_start == d(1, 1) && period_end == d(3, 31)
            ),
            "{r:?}"
        );
        let r = refusal_of(
            &Gel::VatPeriodFiled {
                vat_return_id: 7,
                period_start: d(1, 1),
                period_end: d(3, 31),
                lignes_codees: true,
            },
            d(3, 1),
        );
        assert!(
            matches!(
                r,
                DbError::VatPeriodFiled { vat_return_id: 7, period_start, period_end, attempted }
                    if period_start == d(1, 1) && period_end == d(3, 31) && attempted == d(3, 1)
            ),
            "{r:?}"
        );
    }
}

/// Story 53-6a (#1674, AC-13) — la règle de datation, sans base : chaque
/// datation × exercice de l'origine ouvert/clos × borne absente, antérieure,
/// égale, postérieure à la date de l'inverse.
#[cfg(test)]
mod verdict_de_datation {
    use super::{ReversalDateVerdict as V, ReversalDating as D, reversal_date_verdict};
    use chrono::NaiveDate;

    fn j(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    #[test]
    fn la_table_des_cas() {
        let origine = j(3, 14);
        let jour = j(11, 20);
        let verrou = |borne: NaiveDate, tentee: NaiveDate| V::PeriodLocked {
            locked_through: borne,
            attempted: tentee,
        };
        // (datation, exercice de l'origine clos, borne, verdict attendu)
        let cas: [(D, bool, Option<NaiveDate>, V); 24] = [
            // OriginDate, exercice ouvert : datée de l'origine, sauf sous la borne.
            (D::OriginDate, false, None, V::Dated(origine)),
            (D::OriginDate, false, Some(j(3, 13)), V::Dated(origine)),
            (
                D::OriginDate,
                false,
                Some(j(3, 14)),
                verrou(j(3, 14), origine),
            ),
            (
                D::OriginDate,
                false,
                Some(j(3, 15)),
                verrou(j(3, 15), origine),
            ),
            // OriginDate, exercice clos : refus, quelle que soit la borne.
            (D::OriginDate, true, None, V::FiscalYearClosed),
            (D::OriginDate, true, Some(j(3, 13)), V::FiscalYearClosed),
            (D::OriginDate, true, Some(j(3, 14)), V::FiscalYearClosed),
            (D::OriginDate, true, Some(j(3, 15)), V::FiscalYearClosed),
            // Today : datée du jour, l'exercice de l'origine n'importe pas.
            (D::Today(jour), false, None, V::Dated(jour)),
            (D::Today(jour), false, Some(j(11, 19)), V::Dated(jour)),
            (
                D::Today(jour),
                false,
                Some(j(11, 20)),
                verrou(j(11, 20), jour),
            ),
            (
                D::Today(jour),
                false,
                Some(j(11, 21)),
                verrou(j(11, 21), jour),
            ),
            (D::Today(jour), true, None, V::Dated(jour)),
            (D::Today(jour), true, Some(j(11, 19)), V::Dated(jour)),
            (
                D::Today(jour),
                true,
                Some(j(11, 20)),
                verrou(j(11, 20), jour),
            ),
            (
                D::Today(jour),
                true,
                Some(j(11, 21)),
                verrou(j(11, 21), jour),
            ),
            // NextFiscalYearStart : la date se lit en base.
            (
                D::NextFiscalYearStart,
                false,
                None,
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                false,
                Some(j(3, 13)),
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                false,
                Some(j(3, 14)),
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                false,
                Some(j(3, 15)),
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                true,
                None,
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                true,
                Some(j(3, 13)),
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                true,
                Some(j(3, 14)),
                V::FirstDayOfNextFiscalYear,
            ),
            (
                D::NextFiscalYearStart,
                true,
                Some(j(3, 15)),
                V::FirstDayOfNextFiscalYear,
            ),
        ];
        for (dating, clos, borne, attendu) in cas {
            assert_eq!(
                reversal_date_verdict(dating, origine, clos, borne),
                attendu,
                "{dating:?}, clos {clos}, borne {borne:?}"
            );
        }
    }
}

/// Contre-passe une écriture **au premier jour de l'exercice qui suit le
/// sien**, dans une transaction fournie (Story 29-1b, #232).
///
/// Même fonction interne que [`reverse_in_tx`] — mêmes verrous dans le même
/// ordre, mêmes refus, même liaison et même lettrage —, à l'étape (4) près :
/// l'exercice visé est le **premier exercice de la société dont la date de
/// début suit la fin de l'exercice de l'origine**, et la date est son premier
/// jour. Refus propres : [`DbError::NextFiscalYearMissing`] (aucun exercice ne
/// suit), [`DbError::NextFiscalYearClosed`] (il est clôturé).
///
/// ⚠️ Sans autorité (aucune annulation de pièce ne date au début de l'exercice
/// suivant) : l'étape (1-bis) ne s'exécute pas. Comme [`reverse_in_tx`],
/// n'exécute ni `COMMIT` ni rollback : l'appelant possède la transaction.
pub async fn reverse_at_next_fiscal_year_start_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    acteur: Acteur,
) -> Result<JournalEntryWithLines, DbError> {
    reverse_in_tx_inner(
        tx,
        company_id,
        id,
        acteur,
        None,
        ReversalDating::NextFiscalYearStart,
        None,
    )
    .await
}

/// Story 87-7a (AC-4, AC-6) — la contre-passation d'une écriture **de
/// transition** : l'écriture nommée par l'audit, et si l'utilisateur a confirmé
/// malgré les gestes faits depuis.
#[derive(Debug, Clone, Copy)]
struct ControleTransition<'a> {
    ecriture: &'a super::vat_mode_transitions::EcritureNommee,
    confirmee: bool,
    /// L'écriture du règlement annulé, quand sa régularisation part avec lui : la
    /// facture bouge dans le même geste, l'avis est sans objet.
    reglement_annule: Option<i64>,
}

/// Une ligne de l'origine lue par la contre-passation : `(id, account_id,
/// debit, credit, project_id, lettering_key, amount_currency, exchange_rate,
/// rate_source, vat_code_id, vat_role, vat_group, vat_base_amount,
/// vat_activity_id)` — Story
/// 15-1a-ii (R6), Story 37-3a (AC-7 : les trois colonnes en devise, sans
/// jointure — la devise suit le compte, inchangé), Story tva1-4a (AC-6 : les
/// quatre colonnes de TVA, recopiées telles quelles).
type OriginLine = (
    i64,
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<i64>,
    Option<Decimal>,
    Option<Decimal>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<i16>,
    Option<Decimal>,
    // Story 86-3b (AC-2) — l'activité d'une exportation, recopiée.
    Option<i64>,
);

/// La contre-passation, **écrite une seule fois** (25-3-zero, 25-3-a-1).
///
/// ⚠️ **Ordre des verrous et cycles** (Story 15-12a, #543) : l'étape (1)
/// verrouille l'origine et **son** exercice par clé primaire ; l'étape (4)
/// cherche l'exercice **du jour** (`find_open_covering_date`), dont le parcours
/// part du premier exercice de la société et verrouille donc les exercices
/// **antérieurs** à l'origine **après** elle. C'est l'ordre inverse de la
/// clôture (`fiscal_years::close`, qui tient ses antérieurs puis l'exercice) et
/// de la création (`fiscal_years::create`, qui tient ses antérieurs puis ses
/// postérieurs) : une contre-passation d'une écriture de N peut interbloquer
/// avec `close(N)` ou avec la création d'un exercice antérieur à N. Ces cycles
/// existent quel que soit le plan, et se résolvent par le **rejeu** des deux
/// côtés : les routes de la contre-passation et des quatre annulations qui
/// passent par ici sont `Rejouee`, la clôture et la création d'un exercice le
/// sont aussi (Story 15-12a, AC 6 ; test 13 d de `fiscal_years_repository.rs`).
///
/// ⚠️ **Cycle lignes ↔ écriture** (Story 15-1a-ii, R6) : l'étape (2) lit les
/// lignes de l'origine `FOR UPDATE` **après** son en-tête (étape 1) ; l'acte 1
/// du lettrage (`letterings::create_group_in_tx`) prend les lignes **puis**
/// l'en-tête. Une contre-passation et un lettrage concurrents de la même
/// écriture peuvent donc s'interbloquer : même défense, le rejeu des routes
/// de la contre-passation et des quatre annulations (toutes `Rejouee`), et
/// celui du lettrage.
///
/// ⚠️ **Cycle avec la création d'un exercice POSTÉRIEUR** (Story 29-1b, P2 F L4) :
/// quand un exercice M antérieur à N existe, `fiscal_years::create` d'un
/// exercice postérieur parcourt les exercices par `find_overlapping`
/// (`start_date <= ?`) — il prend M puis demande N, que la contre-passation
/// tient depuis l'étape (1), tandis qu'elle demande M dans le parcours de
/// `find_open_covering_date`. Cycle déjà présent sur le chemin du jour, de même
/// nature que les autres, résolu par le même rejeu.
///
/// # La datation (Story 29-1b, #232)
///
/// `dating` ne change que l'étape (4). [`ReversalDating::OriginDate`] (Story
/// 53-6a, #1674) : la date de l'origine, lue à l'étape (1) par la même requête
/// verrouillante, dans **son** exercice, **confirmé** ouvert par
/// `find_open_covering_date` (`None` → `FiscalYearClosed`, filet du rang 2 de la
/// queue ; un autre exercice → `Invariant`) ; son parcours s'arrête à
/// l'exercice de l'origine, il verrouille donc **moins** que celui du jour
/// quand l'annulation est faite plus tard, dans le même ordre ascendant.
/// [`ReversalDating::Today`] : l'exercice
/// ouvert du jour, daté du jour. [`ReversalDating::NextFiscalYearStart`] :
/// l'exercice qui suit celui de l'origine — **trouvé** par une lecture
/// ordinaire (`fiscal_years::find_next_after`, celle du contrôle K7, sur la
/// fin d'exercice lue à l'étape (1) par la même requête verrouillante), puis
/// **confirmé** par `find_open_covering_date` sur son premier jour, qui est la
/// date de l'écriture inverse. La suite (`create_in_tx_inner` et tous ses
/// refus — `PeriodLocked`, `LaterFiscalYearClosed` —, le lettrage, l'audit)
/// est celle du chemin du jour ; l'audit porte en plus `"dating"`.
///
/// **Mêmes verrous, dans le même ordre** que le chemin du jour (AC12) :
/// origine et son exercice (1), lignes de l'origine (2), le parcours de
/// `find_open_covering_date` (4), puis ceux de `create_in_tx_inner`. La seule
/// lecture ajoutée est **ordinaire** et placée **après** le recensement des
/// empêchements : la vue est née au plus tard au recensement — sur le chemin
/// sans autorité, celui de [`reverse_at_next_fiscal_year_start_in_tx`], **là
/// exactement**, l'étape (1) étant verrouillante et l'étape (1-bis) ne
/// s'exécutant pas. ⚠️ Avec une autorité fournisseur, l'étape (1-bis) est une
/// lecture ordinaire antérieure, et un appelant de [`reverse_in_tx`] a souvent
/// lu avant l'appel : la phrase ne vaut qu'avec sa condition. Le parcours de
/// `find_open_covering_date` s'arrête au premier jour de l'exercice suivant :
/// il verrouille **moins** de lignes que celui du jour quand le geste est fait
/// plus tard (on est en N+2, N+1 encore ouvert), **davantage** quand il est
/// fait avant le début de l'exercice suivant (on est encore en N : N+1 et la
/// clé qui le suit) — même ordre ascendant, même table, jamais d'autres
/// tables. « Mêmes verrous » vaut donc pour l'**ordre**, non pour l'ensemble ;
/// les cycles que ce surplus rend possibles (un écrivain qui tient N+1 puis
/// demande N) sont de la classe connue, et toutes ces routes sont rejouées
/// (revue P1, E-5).
///
/// **Sur quoi repose la sûreté** : *une contre-passation n'écrit jamais dans un
/// N+1 clos* parce que la date et l'exercice sont **confirmés** par
/// `find_open_covering_date` — lecture **verrouillante** de N+1, qui lit l'état
/// validé le plus récent et le tient jusqu'au `COMMIT`. Elle donne le refus
/// nommé (`NEXT_FISCAL_YEAR_CLOSED`) et ne dépend d'aucun détail de
/// `fiscal_years::close` ; l'écriture dans un exercice clos est de toute façon
/// refusée, en second lieu, par le re-verrou de l'exercice dans
/// `create_in_tx_inner` (`FISCAL_YEAR_CLOSED`). Le verrou de N tenu dès
/// l'étape (1) en a une **conséquence utile, non une garantie** : comme
/// `close(N+1)` verrouille ses antérieurs à son étape (b'), la clôture de N+1
/// **attend** une contre-passation en cours — **si N est le premier exercice
/// de la société**. S'il existe un exercice M antérieur à N, `close(N+1)` tient
/// M puis demande N, tandis que la contre-passation tient N puis demande M :
/// c'est le cycle connu avec la clôture, résolu par le rejeu des deux routes —
/// non une attente. La **réouverture** de N+1 ne prend pas N : elle peut
/// changer l'état lu entre la vue et la confirmation, et c'est la confirmation
/// qui décide.
///
/// ⛔ **Le statut de N+1 n'est jugé QUE par cette confirmation** (C-29-1-27) :
/// le `status` de la lecture ordinaire n'est pas lu. ⚠️ **Angle mort assumé,
/// vérifié en revue de code et non par un test** : aucune mutation ni aucun
/// test ne tue une confirmation **non verrouillante** (une lecture ordinaire à
/// la place de `find_open_covering_date`) — seule sa suppression totale l'est
/// (M-b3).
///
/// ⚠️ **Angle mort de l'exercice intercalé** (C-29-1-11) : un exercice créé
/// **après** la naissance de la vue, entre N et le suivant lu, n'est pas vu —
/// la contre-passation se daterait au début du suivant lu. Sur le chemin
/// **pool** ([`reverse_at_next_fiscal_year_start`]), l'intercalé ne peut naître
/// après la vue qu'au prix d'un plan atypique : sa création parcourt N par
/// `find_overlapping`, et la contre-passation tient N dès l'étape (1), avant sa
/// vue — la création l'attend, ou s'est validée avant le verrou, et la vue la
/// voit. L'angle mort est réel pour [`reverse_at_next_fiscal_year_start_in_tx`],
/// dont l'appelant a pu lire avant l'appel.
async fn reverse_in_tx_inner(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    authority: Option<ReversalAuthority>,
    dating: ReversalDating,
    transition: Option<ControleTransition<'_>>,
) -> Result<JournalEntryWithLines, DbError> {
    // (1) Verrou sur l'origine, puis recensement des empêchements. La fin de
    // l'exercice de l'origine (`fy.end_date`) est lue par la MÊME requête — mêmes
    // lignes verrouillées, aucun verrou ajouté (Story 29-1b, AC11) ; de même la
    // date de l'origine, son exercice et l'état de celui-ci, pour `OriginDate`
    // (Story 53-6a, D2).
    type OriginHead = (i64, i64, String, NaiveDate, NaiveDate, i64, String);
    let origin: Option<OriginHead> = sqlx::query_as(
        "SELECT je.id, je.entry_number, fy.name, fy.end_date, je.entry_date, \
                je.fiscal_year_id, fy.status \
         FROM journal_entries je \
         JOIN fiscal_years fy ON fy.id = je.fiscal_year_id \
         WHERE je.id = ? AND je.company_id = ? FOR UPDATE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let (
        _,
        entry_number,
        origin_fy_name,
        origin_fy_end,
        origin_date,
        origin_fy_id,
        origin_fy_status,
    ) = origin.ok_or(DbError::NotFound)?;

    // (1-bis) ⛔ Une autorité fournisseur ne vaut que pour l'écriture de SON
    // rôle — règlement (25-3-a-2) ou achat (25-3-c) — de la facture nommée :
    // `reversal_blockers` rattache les deux écritures à la même pièce. Faute de
    // correspondance, l'autorité est retirée et le motif est opposé comme sans
    // elle. ⚠️ La colonne est choisie par le `match`, en littéral SQL complet —
    // jamais interpolée.
    let role_check = match authority {
        Some(ReversalAuthority::SupplierSettlement {
            supplier_invoice_id,
        }) => Some((
            supplier_invoice_id,
            "SELECT id FROM supplier_invoices \
             WHERE id = ? AND company_id = ? AND settlement_journal_entry_id = ?",
        )),
        Some(ReversalAuthority::SupplierPurchase {
            supplier_invoice_id,
        }) => Some((
            supplier_invoice_id,
            "SELECT id FROM supplier_invoices \
             WHERE id = ? AND company_id = ? AND purchase_journal_entry_id = ?",
        )),
        Some(ReversalAuthority::ClientSettlement { .. })
        | Some(ReversalAuthority::VatReturn { .. })
        | None => None,
    };
    let authority = match role_check {
        Some((supplier_invoice_id, sql)) => {
            let plays_the_role: Option<i64> = sqlx::query_scalar(sql)
                .bind(supplier_invoice_id)
                .bind(company_id)
                .bind(id)
                .fetch_optional(&mut **tx)
                .await
                .map_err(map_db_error)?;
            plays_the_role.and(authority)
        }
        None => authority,
    };

    // ⛔ **`AccountArchived` est le seul motif que l'ÉCRITURE ne traite pas
    // ici.** Le recensement le rend pour que l'écran masque le bouton avant
    // le clic (AC 11) ; mais s'arrêter dessus produirait un 409 muet, là où
    // l'écriture doit rendre un **400 qui NOMME les comptes à réactiver**
    // (étape 3 ci-dessous). Un refus qui ne dit pas quel compte n'est pas
    // utilisable.
    //
    // ⛔ **Le motif levé par l'autorité est SAUTÉ, pas la liste.** Le premier
    // motif restant est opposé — `AccountArchived` étant le dernier de la
    // précédence, le sauter revient exactement à l'ancien `match` sur le
    // premier motif quand aucune autorité n'est donnée.
    let refused = reversal_blockers(tx, company_id, id)
        .await?
        .into_iter()
        .find(|(blocker, document_id, _)| {
            *blocker != ReversalBlocker::AccountArchived
                && !authority.is_some_and(|a| a.exempts(*blocker, *document_id))
        });
    if let Some((blocker, document_id, document_label)) = refused {
        return Err(DbError::EntryNotReversable {
            blocker,
            document_id,
            document_label,
        });
    }

    // (1-ter) Story 87-7a (AC-2) — une écriture de transition ne se
    // contre-passe pas dans l'exercice suivant ; après le recensement : sa
    // contre-passation, ou une écriture déjà contre-passée, garde son motif.
    if dating == ReversalDating::NextFiscalYearStart
        && super::vat_mode_transitions::ecriture_nommee_in(tx, company_id, id)
            .await?
            .is_some()
    {
        return Err(DbError::VatTransitionEntryOwnDate);
    }

    // (2) Lignes de l'origine, dans l'ordre CONTRACTUEL, inversées D ↔ C.
    //
    // ⛔ `ORDER BY line_order` et non `id` : `uq_jel_entry_order` fait de
    // `line_order` la position, et le `project_id` se reprend POSITIONNELLEMENT
    // — une écriture manuelle porte un tag par ligne (Story 19-2), là où le
    // gabarit `cancel` n'a qu'un projet document-level à propager.
    //
    // Story 15-1a-ii (R6) — lecture ÉTENDUE (`id`, `lettering_key`) et
    // VERROUILLANTE : la contre-passation lettre chaque ligne libre avec son
    // miroir, et juge « déjà lettrée » sur cette lecture courante. Ordre :
    // en-tête de l'origine (étape 1) → ses lignes, opposé à l'acte 1 du
    // lettrage (ligne → en-tête) — cycle connu, défendu par le rejeu de la
    // contre-passation et des annulations qui l'appellent (toutes `Rejouee`).
    let origin_lines: Vec<OriginLine> = sqlx::query_as(
        "SELECT id, account_id, debit, credit, project_id, lettering_key, \
                amount_currency, exchange_rate, rate_source, \
                vat_code_id, vat_role, vat_group, vat_base_amount, vat_activity_id \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order FOR UPDATE",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if origin_lines.is_empty() {
        return Err(DbError::Invariant(
            "écriture sans ligne : rien à contre-passer".into(),
        ));
    }

    // (3) Comptes archivés depuis — refus qui NOMME, cf. `ReversalAccountsArchived`.
    let account_ids: Vec<i64> = origin_lines.iter().map(|l| l.1).collect();
    let archived = archived_accounts_in_tx(tx, company_id, &account_ids).await?;
    if !archived.is_empty() {
        return Err(DbError::ReversalAccountsArchived(archived));
    }

    // Story 37-3a (AC-7) — les trois colonnes en devise sont recopiées
    // (réévaluation comprise), côtés inversés, sur le même compte ; la devise
    // annoncée est absente (chemin interne). Une provenance illisible est un
    // invariant violé (`chk_jel_fx_rate_source` l'interdit).
    //
    // Story tva1-4a (AC-6, C-4-10) — les quatre colonnes de TVA sont recopiées
    // telles quelles (même code, rôle, groupe, base ; le sens vient du côté,
    // inversé) et NE SONT PAS contrôlées : une contre-passation reste possible
    // sur une année où le code n'aurait plus cours. Une ligne au rôle illisible
    // est un invariant violé (`chk_jel_vat_role` l'interdit) ; des colonnes
    // incomplètes, de même (`chk_jel_vat_all_or_none`).
    let mut reversal_lines: Vec<NewJournalEntryLine> = Vec::with_capacity(origin_lines.len());
    for (
        _,
        account_id,
        debit,
        credit,
        project_id,
        _,
        amount,
        rate,
        source,
        vat_code_id,
        vat_role,
        vat_group,
        vat_base_amount,
        vat_activity_id,
    ) in &origin_lines
    {
        let foreign = match (amount, rate, source) {
            (Some(amount), Some(rate), Some(source)) => Some(ForeignAmount {
                declared_currency: None,
                amount: *amount,
                rate: *rate,
                source: Some(
                    source
                        .parse::<RateProvenance>()
                        .map_err(DbError::Invariant)?,
                ),
                rate_derived: false,
            }),
            _ => None,
        };
        let vat = match (vat_code_id, vat_role, vat_group) {
            (None, None, None) => None,
            (Some(code_id), Some(role), Some(group)) => Some(LineVat {
                code_id: *code_id,
                role: role.parse().map_err(DbError::Invariant)?,
                group: *group,
                base_amount: *vat_base_amount,
                // Story 86-3b (AC-2) : la contre-passation annule la ligne,
                // part de l'activité comprise.
                activity_id: *vat_activity_id,
            }),
            _ => {
                return Err(DbError::Invariant(
                    "ligne à contre-passer aux colonnes de TVA incomplètes".into(),
                ));
            }
        };
        reversal_lines.push(NewJournalEntryLine {
            account_id: *account_id,
            debit: *credit,
            credit: *debit,
            project_id: *project_id,
            foreign,
            vat,
        });
    }

    // (4) L'exercice et la date de l'écriture inverse — verrouillés APRÈS
    // l'exercice de l'origine : cycle possible avec une clôture ou une création
    // d'exercice, résolu par le rejeu (doc-comment ci-dessus, Story 15-12a).
    let (entry_date, fy) = match dating {
        // L'exercice ouvert du JOUR.
        ReversalDating::Today(today) => {
            let fy = super::fiscal_years::find_open_covering_date(tx, company_id, today)
                .await?
                .ok_or(DbError::FiscalYearInvalid)?;
            (today, fy)
        }
        // Story 29-1b (#232) — le premier exercice qui suit celui de l'origine,
        // TROUVÉ par une lecture ordinaire (placée ici, après le recensement :
        // la vue ne naît pas plus tôt, garde T-b4), puis CONFIRMÉ par la lecture
        // verrouillante. ⛔ Le `status` de la lecture ordinaire n'est PAS lu :
        // seule la confirmation juge l'exercice ouvert (C-29-1-27).
        ReversalDating::NextFiscalYearStart => {
            let next = super::fiscal_years::find_next_after(&mut **tx, company_id, origin_fy_end)
                .await?
                .ok_or_else(|| DbError::NextFiscalYearMissing {
                    fiscal_year_name: origin_fy_name.clone(),
                })?;
            let fy = super::fiscal_years::find_open_covering_date(tx, company_id, next.start_date)
                .await?
                .ok_or_else(|| DbError::NextFiscalYearClosed {
                    fiscal_year_id: next.id,
                    fiscal_year_name: next.name.clone(),
                })?;
            // Les exercices ne se chevauchent pas (`find_overlapping` à la
            // création) : l'exercice ouvert qui couvre ce premier jour EST
            // celui qu'on a trouvé. Autre chose serait un défaut structurel.
            if fy.id != next.id {
                return Err(DbError::Invariant(format!(
                    "contre-passation : l'exercice {} couvre le premier jour de l'exercice {}",
                    fy.id, next.id
                )));
            }
            (next.start_date, fy)
        }
        // Story 53-6a (#1674, D2) — la date de l'ORIGINE, dans SON exercice,
        // CONFIRMÉ ouvert par la lecture verrouillante. La règle de datation
        // (`reversal_date_verdict`) dit la date ; la borne du verrou de période
        // n'y est pas passée : `create_in_tx_inner` l'oppose ensuite, avec ses
        // deux dates (une seule garde par motif).
        ReversalDating::OriginDate => {
            let entry_date = match reversal_date_verdict(
                dating,
                origin_date,
                origin_fy_status == "Closed",
                None,
            ) {
                ReversalDateVerdict::Dated(date) => date,
                // Filet : la queue commune refuse l'exercice clos avant (rang 2).
                ReversalDateVerdict::FiscalYearClosed => return Err(DbError::FiscalYearClosed),
                other => {
                    return Err(DbError::Invariant(format!(
                        "contre-passation à la date de l'origine : verdict {other:?}"
                    )));
                }
            };
            // ⚠️ Mutant équivalent assumé (D2, M7 ; revue P1, L6) : l'étape (1)
            // verrouille, **pour tout appelant**, l'écriture d'origine et son
            // exercice (`… JOIN fiscal_years … FOR UPDATE`). Quand cette lecture
            // relit la même ligne, la transaction la tient déjà : une lecture
            // ordinaire verrait le même état, pour le dé-rapprochement comme pour
            // un appelant futur. Ce qui garde sa valeur, c'est le contrôle
            // `fy.id != origin_fy_id` ci-dessous (état forgé, AC-12 a), non le
            // mode de lecture.
            let fy = super::fiscal_years::find_open_covering_date(tx, company_id, entry_date)
                .await?
                .ok_or(DbError::FiscalYearClosed)?;
            // Les exercices ne se chevauchent pas : l'exercice ouvert qui couvre
            // la date de l'origine EST le sien. Autre chose serait un défaut
            // structurel (patron de `NextFiscalYearStart`).
            if fy.id != origin_fy_id {
                return Err(DbError::Invariant(format!(
                    "contre-passation : l'exercice {} couvre la date de l'origine, \
                     qui est dans l'exercice {origin_fy_id}",
                    fy.id
                )));
            }
            (entry_date, fy)
        }
    };

    // (4-bis) Story 87-7a (AC-4, AC-6) — la pièce de la transition a bougé
    // depuis : refus levé par la confirmation, dont l'audit garde les faits.
    // Après l'exercice de l'origine, avant les gels et la période déposée (et
    // avant `LATER_FISCAL_YEAR_CLOSED`), que la création oppose.
    let depuis = match transition {
        Some(t) if t.reglement_annule.is_none() => {
            super::vat_mode_transitions::gestes_depuis_in(tx, company_id, t.ecriture).await?
        }
        _ => None,
    };
    if let (Some(d), Some(t)) = (&depuis, transition)
        && !t.confirmee
    {
        return Err(DbError::VatTransitionEntrySettled(Box::new(d.clone())));
    }

    // Le nom de l'exercice DE L'ORIGINE lève l'ambiguïté du numéro, qui
    // REPART À 1 à chaque exercice. Celui de la contre-passation
    // n'apprendrait rien.
    let description = if fy.name == origin_fy_name {
        format!("Contre-passation écriture n° {entry_number}")
    } else {
        format!("Contre-passation écriture n° {entry_number} ({origin_fy_name})")
    };

    let mut created = create_in_tx_inner(
        tx,
        fy.id,
        acteur,
        NewJournalEntry {
            company_id,
            entry_date,
            journal: Journal::OD,
            description,
            // ⛔ `None` au niveau document : les projets sont repris PAR LIGNE.
            project_id: None,
            lines: reversal_lines,
        },
        // Les comptes viennent de l'origine : exiger la postabilité rendrait
        // l'écriture incorrigible à cause d'un changement de config postérieur.
        false,
        // Idem pour les projets — les tags sont COPIÉS, pas choisis.
        false,
        Some(id),
        // Exemptée de la règle d'une devise et de `FX_RATE_NOT_AFC` par
        // `reverses_entry_id`, non de `MULTI_CURRENCY_DISABLED` (Story 37-3a).
        PorteeDevises::UneSeule,
        // Aucun flux automatique ne change de règle (Story 53-1a, D2).
        None,
    )
    .await?;

    // ⚠️ L'action reste LITTÉRALE — une action choisie par `match` serait un
    // site indirect pour `audit_label_registry.rs`. Seuls les détails diffèrent :
    // le chemin du jour garde son JSON octet pour octet (T-b2), le chemin neuf
    // y ajoute sa datation (Story 29-1b, AC11).
    let mut details = match dating {
        ReversalDating::Today(_) => serde_json::json!({
            "reversalJournalEntryId": created.entry.id,
        }),
        ReversalDating::NextFiscalYearStart => serde_json::json!({
            "reversalJournalEntryId": created.entry.id,
            "dating": "nextFiscalYearStart",
        }),
        // Story 53-6a (#1674, D2).
        ReversalDating::OriginDate => serde_json::json!({
            "reversalJournalEntryId": created.entry.id,
            "dating": "originDate",
        }),
    };
    // Story 87-7a (AC-7) — les faits que l'utilisateur a confirmés ; sans objet,
    // le JSON est inchangé.
    if let (Some(d), Some(o)) = (&depuis, details.as_object_mut()) {
        o.insert("settledTransitionAcknowledged".into(), d.details());
    }
    if let (Some(reglement), Some(o)) = (
        transition.and_then(|t| t.reglement_annule),
        details.as_object_mut(),
    ) {
        o.insert("cancelledSettlementEntryId".into(), reglement.into());
    }
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "journal_entry.reversed".to_string(),
            "journal_entry".to_string(),
            id,
            Some(details),
        ),
    )
    .await?;

    // (5) Story 15-1a-ii (R6, C97) — la contre-passation LETTRE ce qui est
    // libre : chaque ligne de l'origine sur un compte lettrable, non lettrée,
    // forme avec son miroir (même POSITION — `create_in_tx_inner` renumérote
    // `idx + 1`) un groupe `reversal`. Une ligne déjà lettrée garde son groupe,
    // et son miroir reste ouvert : c'est la créance (ou la dette) que la
    // contre-passation fait renaître. Mode `System` : l'exercice de l'écriture
    // inverse (celui du jour, ou celui qui suit l'origine — Story 29-1b), tenu
    // `FOR UPDATE` à l'étape (4), couvre le miroir — aucune règle des périodes
    // sur l'origine, qui peut être close (la contre-passation l'accepte).
    //
    // ⛔ L'appariement est POSITIONNEL : `zip` s'arrêterait en silence au plus
    // court, laissant des lignes non lettrées sans aucun signal si les deux
    // longueurs divergeaient un jour (revue de code P1, B-1/E-2). Défaut
    // structurel, donc `Invariant`, pas un refus métier.
    if origin_lines.len() != created.lines.len() {
        return Err(DbError::Invariant(format!(
            "contre-passation : {} ligne(s) d'origine pour {} ligne(s) miroir",
            origin_lines.len(),
            created.lines.len()
        )));
    }
    let mut lettered_any = false;
    for (origin_line, mirror) in origin_lines.iter().zip(created.lines.iter()) {
        let (origin_line_id, account_id, lettering_key) =
            (origin_line.0, origin_line.1, origin_line.5);
        if lettering_key.is_some() {
            continue;
        }
        if !super::letterings::is_letterable_account(tx, company_id, account_id).await? {
            continue;
        }
        super::letterings::create_group_in_tx(
            tx,
            company_id,
            &[origin_line_id, mirror.id],
            super::letterings::Origin::Reversal,
            super::letterings::Mode::System {
                held_open_fiscal_year_id: fy.id,
            },
            // L'acteur de la contre-passation, clé comprise (Story 35-8a2, #431 :
            // l'écart R3 est levé).
            acteur,
        )
        .await?;
        lettered_any = true;
    }

    // ⛔ (6) La valeur rendue est RELUE après le lettrage (C116) : sans quoi le
    // `201` dirait `letteringCode: null` sur une ligne que la base porte
    // lettrée. Ici et non dans la route : tous les appelants de
    // `reverse_in_tx` (annulations, dé-rapprochement) reçoivent une valeur exacte.
    if lettered_any {
        // La devise des lignes copiées est celle des lignes que la création
        // vient de rendre (lecture verrouillante des comptes) : on la garde.
        let devises: std::collections::HashMap<i64, Option<String>> = created
            .lines
            .iter()
            .map(|l| (l.account_id, l.account_currency.clone()))
            .collect();
        created.lines =
            sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(lines_of_entry_sql()))
                .bind(created.entry.id)
                .fetch_all(&mut **tx)
                .await
                .map_err(map_db_error)?;
        take_controlled_currencies(&mut created.lines, &devises);
    }

    Ok(created)
}

/// Contre-passe une écriture, transaction comprise : [`reverse_confirmed`] sans
/// confirmation.
pub async fn reverse(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    aujourd_hui: NaiveDate,
) -> Result<JournalEntryWithLines, DbError> {
    reverse_confirmed(pool, company_id, id, acteur, aujourd_hui, false).await
}

/// Contre-passe une écriture, transaction comprise.
///
/// ⚠️ **Mince enveloppement de [`reverse_in_tx`], qui porte toute la logique**
/// (Story 25-3-zero) : `BEGIN`, appel, `COMMIT`. Rien ne doit revenir ici —
/// sinon les appelants transactionnels ne l'auraient pas.
///
/// **Sauf pour une écriture de transition TVA** (Story 87-7a), que seul ce chemin
/// atteint : elle se contre-passe à **sa** date, la pièce verrouillée en première
/// instruction et sa version incrémentée ([`reverse_transition_in_tx`]).
/// `confirmee` : `acknowledgeSettledTransition` ; sans effet sur toute autre
/// écriture. La recherche se fait **avant** `BEGIN`, sur une connexion rendue
/// avant d'ouvrir la transaction : une lecture dans la transaction figerait son
/// instantané avant le verrou de la pièce. L'audit qui nomme l'écriture ne change
/// plus : rien n'est à relire sous verrou.
pub async fn reverse_confirmed(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    aujourd_hui: NaiveDate,
    confirmee: bool,
) -> Result<JournalEntryWithLines, DbError> {
    let nommee = {
        let mut conn = pool.acquire().await.map_err(map_db_error)?;
        super::vat_mode_transitions::ecriture_nommee_in(&mut conn, company_id, id).await?
    };
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let resultat = match &nommee {
        Some(ecriture) => {
            let transition = ControleTransition {
                ecriture,
                confirmee,
                reglement_annule: None,
            };
            reverse_transition_in_tx(&mut tx, company_id, acteur, transition).await
        }
        None => {
            let today = CancellationDating::Today(aujourd_hui);
            reverse_in_tx(&mut tx, company_id, id, acteur, today).await
        }
    };
    match resultat {
        Ok(created) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(created)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Story 87-7a (AC-1, AC-5) — la contre-passation d'une écriture de transition :
/// verrou de la pièce, **première instruction** de la transaction ;
/// contre-passation à la date de l'origine, avec l'avis, de l'écriture et de celles
/// de la même confirmation sur la pièce, chacune à sa date ; version de la pièce
/// incrémentée. `VatPeriodFiled` y prend son texte propre.
async fn reverse_transition_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    acteur: Acteur,
    transition: ControleTransition<'_>,
) -> Result<JournalEntryWithLines, DbError> {
    let piece = transition.ecriture.piece;
    super::vat_mode_transitions::verrouiller_la_piece_in(tx, company_id, piece).await?;
    let id = transition.ecriture.journal_entry_id;
    let created = reverse_a_sa_date_in_tx(tx, company_id, id, acteur, transition).await?;
    // Le reste du groupe : la correction du 1er janvier ne se défait pas sans ses
    // régularisations, ni l'inverse. L'avis a porté sur le groupe entier ; une
    // régularisation déjà contre-passée avec son règlement n'est plus vivante.
    let autres =
        super::vat_mode_transitions::groupe_vivant_in(tx, company_id, transition.ecriture).await?;
    let confirmee = ControleTransition {
        confirmee: true,
        ..transition
    };
    for autre in autres {
        reverse_a_sa_date_in_tx(tx, company_id, autre, acteur, confirmee).await?;
    }
    super::vat_mode_transitions::incrementer_la_version_in(tx, company_id, piece).await?;
    Ok(created)
}

/// Contre-passe la régularisation `ecriture` avec le règlement qu'elle suivait
/// (`settlement_entry_id`), dans la transaction de l'annulation, à sa date. L'audit
/// `journal_entry.reversed` nomme le règlement (`cancelledSettlementEntryId`).
pub(crate) async fn reverse_regularisation_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    acteur: Acteur,
    ecriture: &super::vat_mode_transitions::EcritureNommee,
    settlement_entry_id: i64,
) -> Result<JournalEntryWithLines, DbError> {
    let transition = ControleTransition {
        ecriture,
        confirmee: false,
        reglement_annule: Some(settlement_entry_id),
    };
    let id = ecriture.journal_entry_id;
    reverse_a_sa_date_in_tx(tx, company_id, id, acteur, transition).await
}

/// La contre-passation, à **sa** date, de l'écriture de transition `id`.
/// `VatPeriodFiled` y prend le texte des transitions, sauf pour une régularisation
/// qui part avec son règlement : le refus est alors celui de l'annulation.
async fn reverse_a_sa_date_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    id: i64,
    acteur: Acteur,
    transition: ControleTransition<'_>,
) -> Result<JournalEntryWithLines, DbError> {
    reverse_in_tx_inner(
        tx,
        company_id,
        id,
        acteur,
        None,
        ReversalDating::OriginDate,
        Some(transition),
    )
    .await
    .map_err(|e| match e {
        DbError::VatPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            attempted,
        } if transition.reglement_annule.is_none() => DbError::VatTransitionPeriodFiled {
            vat_return_id,
            period_start,
            period_end,
            attempted,
        },
        autre => autre,
    })
}

/// Contre-passe une écriture au premier jour de l'exercice suivant,
/// transaction comprise (Story 29-1b, #232).
///
/// ⚠️ Mince enveloppement de [`reverse_at_next_fiscal_year_start_in_tx`],
/// calqué sur [`reverse`] : `BEGIN`, appel, `COMMIT`. La route l'appelle sous
/// `retry_on_deadlock`.
pub async fn reverse_at_next_fiscal_year_start(
    pool: &MySqlPool,
    company_id: i64,
    id: i64,
    acteur: Acteur,
) -> Result<JournalEntryWithLines, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    match reverse_at_next_fiscal_year_start_in_tx(&mut tx, company_id, id, acteur).await {
        Ok(created) => {
            tx.commit().await.map_err(map_db_error)?;
            Ok(created)
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}

/// Les comptes de `account_ids` qui sont **archivés** (`active = FALSE`).
///
/// ⛔ Existe parce que `enforce_postable = false` NE lève PAS la garde
/// `active` de [`validate_lines_accounts_in_tx`], qui est inconditionnelle.
async fn archived_accounts_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    account_ids: &[i64],
) -> Result<Vec<ArchivedAccount>, DbError> {
    if account_ids.is_empty() {
        return Ok(Vec::new());
    }
    let placeholders = account_ids
        .iter()
        .map(|_| "?")
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT id, number FROM accounts \
         WHERE company_id = ? AND active = FALSE AND id IN ({placeholders}) \
         ORDER BY number"
    );
    let mut q =
        sqlx::query_as::<_, (i64, String)>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in account_ids {
        q = q.bind(id);
    }
    let rows = q.fetch_all(&mut **tx).await.map_err(map_db_error)?;
    Ok(rows
        .into_iter()
        .map(|(account_id, account_number)| ArchivedAccount {
            account_id,
            account_number: Some(account_number),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{NewJournalEntry, NewJournalEntryLine};
    use crate::repositories::{accounts, fiscal_years};
    use chrono::{Datelike, NaiveDate};
    use kesh_core::accounting::Journal as CoreJournal;
    use rust_decimal_macros::dec;

    async fn test_pool() -> MySqlPool {
        dotenvy::dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("DATABASE_URL required for DB tests");
        MySqlPool::connect(&url).await.expect("DB connect failed")
    }

    /// Nettoie les écritures de test puis retourne
    /// `(company_id, fiscal_year_id, admin_user_id, jour)`.
    ///
    /// Story 3.5 : le `admin_user_id` est récupéré ici et propagé aux
    /// tests pour satisfaire la nouvelle signature de `create` qui
    /// requiert un `user_id` pour l'audit log.
    ///
    /// Story 35-5c (#929, D1) : `jour` est le jour suisse lu **une fois**, celui
    /// de l'exercice ouvert que garantit `setup` ; chaque test date ses pièces de
    /// ce jour au lieu de relire l'horloge — une exécution qui chevauche minuit le
    /// 31 décembre créait sinon l'exercice d'une année et une pièce de la
    /// suivante. Ce module ne lit pas `KESH_TEST_INSTANT` (`kesh-db` reçoit la
    /// date de ses appelants) : sa sûreté de nuit tient à ce seul jour.
    async fn setup(pool: &MySqlPool) -> (i64, i64, i64, NaiveDate) {
        // Récupérer la première company (créée par seed_demo).
        let company_id: i64 = sqlx::query_scalar("SELECT id FROM companies LIMIT 1")
            .fetch_one(pool)
            .await
            .expect("need at least one company in DB for tests (run seed-demo)");

        // Nettoyer les écritures existantes pour éviter les interférences.
        delete_all_by_company(pool, company_id).await.unwrap();

        // Story 25-2-b-zero (#443) — retirer toute borne du verrou de période.
        // Auto-réparation, comme l'exercice ouvert plus bas (#140) : une borne
        // laissée par un test interrompu ferait refuser la création de toute
        // écriture datée de la période, sur des tests sans rapport (KF-039).
        sqlx::query("UPDATE companies SET books_locked_through = NULL WHERE id = ?")
            .bind(company_id)
            .execute(pool)
            .await
            .unwrap();

        // Garantir un exercice OUVERT couvrant aujourd'hui (auto-réparation #140).
        let today = kesh_core::horloge::jour_suisse(chrono::Utc::now());
        let fy = ensure_open_fiscal_year(pool, company_id, today).await;

        // Récupérer l'admin user pour l'audit log (dupliqué depuis
        // audit_log::tests story 3.3 — voir spec 3.5 Dev Notes L1).
        let admin_user_id: i64 =
            sqlx::query_scalar("SELECT id FROM users WHERE role = 'Admin' LIMIT 1")
                .fetch_one(pool)
                .await
                .expect("need at least one admin user (run seed-demo or bootstrap)");

        (company_id, fy.id, admin_user_id, today)
    }

    /// Garantit qu'un exercice fiscal **ouvert** couvre `date` et le retourne.
    ///
    /// Auto-réparation #140 : la suite dépend d'un exercice ouvert couvrant le
    /// jour J, récupéré via `find_covering_date`. Or un run précédent peut
    /// laisser l'exercice clos (p. ex. `update_no_op_in_closed_fy_*` clôt sans
    /// recréer), tout comme une clôture manuelle en base dev pendant le
    /// dogfooding. Dans ces cas, `setup` récupérait un exercice `Closed` et tous
    /// les tests suivants échouaient en `FiscalYearClosed`. On rétablit donc un
    /// exercice ouvert : si l'exercice couvrant est clos, on le supprime (après
    /// purge des écritures pour respecter la FK) et on en recrée un ouvert pour
    /// l'année calendaire ; si aucun exercice ne couvre la date, on en crée un.
    /// Même pattern delete+recreate que `test_create_rejects_closed_fiscal_year`.
    async fn ensure_open_fiscal_year(
        pool: &MySqlPool,
        company_id: i64,
        date: NaiveDate,
    ) -> crate::entities::FiscalYear {
        use crate::entities::FiscalYearStatus;

        if let Some(fy) = fiscal_years::find_covering_date(pool, company_id, date)
            .await
            .expect("find_covering_date")
        {
            if fy.status == FiscalYearStatus::Open {
                return fy;
            }
            // Exercice couvrant mais clos → purge des écritures puis suppression
            // (un exercice clos ne peut pas être rouvert par politique métier).
            delete_all_by_company(pool, company_id).await.unwrap();
            // Story 25-2-c (#381) — le compteur de numéros référence l'exercice
            // (FK RESTRICT), et il porte une ligne dès la PREMIÈRE écriture.
            // Sans ce nettoyage, la suppression ci-dessous échoue et emporte
            // tous les tests qui passent après celui qui clôt l'exercice.
            sqlx::query("DELETE FROM journal_entry_number_sequences WHERE fiscal_year_id = ?")
                .bind(fy.id)
                .execute(pool)
                .await
                .expect("delete entry-number counter");
            sqlx::query("DELETE FROM fiscal_years WHERE id = ?")
                .bind(fy.id)
                .execute(pool)
                .await
                .expect("delete closed fiscal year");
        }

        let year = date.year();
        fiscal_years::create_for_seed(
            pool,
            crate::entities::NewFiscalYear {
                company_id,
                name: format!("Exercice {year}"),
                start_date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
                end_date: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
            },
        )
        .await
        .expect("create open fiscal year for tests")
    }

    /// Récupère 2 comptes actifs pour les tests (premier actif puis un autre).
    async fn two_accounts(pool: &MySqlPool, company_id: i64) -> (i64, i64) {
        let accs = accounts::list_by_company(pool, company_id, false)
            .await
            .unwrap();
        assert!(accs.len() >= 2, "need ≥ 2 active accounts (run seed-demo)");
        (accs[0].id, accs[1].id)
    }

    fn mk_entry(
        company_id: i64,
        date: NaiveDate,
        lines: Vec<NewJournalEntryLine>,
    ) -> NewJournalEntry {
        NewJournalEntry {
            company_id,
            entry_date: date,
            journal: CoreJournal::Banque.into(),
            description: "Test entry".to_string(),
            project_id: None,
            lines,
        }
    }

    /// Story 53-1a (#1355) — la même écriture sous un **libellé distinct** : la saisie
    /// (`create`) refuse une écriture identique à une écriture du même jour ; un test
    /// qui en crée plusieurs sans que le doublon soit son objet les rend distinctes.
    fn avec_libelle(mut e: NewJournalEntry, libelle: &str) -> NewJournalEntry {
        e.description = libelle.to_string();
        e
    }

    /// Story 3.5 — vérifie que `create` insère bien une entrée `audit_log`
    /// avec `action = "journal_entry.created"` et un `details_json`
    /// contenant le snapshot direct (PAS de wrapper `{before, after}`).
    #[tokio::test]
    async fn test_create_writes_audit_log() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(42),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(42),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        let created = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();

        let audit_entries = audit_log::find_by_entity(&pool, "journal_entry", created.entry.id, 10)
            .await
            .unwrap();

        let created_audit = audit_entries
            .iter()
            .find(|e| e.action == "journal_entry.created")
            .expect("audit entry with action journal_entry.created must exist");

        assert_eq!(created_audit.user_id, admin_user_id);
        assert_eq!(created_audit.entity_type, "journal_entry");
        assert_eq!(created_audit.entity_id, created.entry.id);

        let details = created_audit
            .details_json
            .as_ref()
            .expect("details_json must be present");

        // Convention projet : snapshot direct (pas de wrapper {before, after}).
        assert!(
            details.get("before").is_none(),
            "create audit must NOT wrap in {{before, after}} — expected direct snapshot"
        );
        assert!(
            details.get("after").is_none(),
            "create audit must NOT wrap in {{before, after}} — expected direct snapshot"
        );

        // Le snapshot doit contenir les champs clés de l'écriture.
        assert_eq!(
            details.get("description").and_then(|v| v.as_str()),
            Some("Test entry")
        );
        let lines = details
            .get("lines")
            .and_then(|v| v.as_array())
            .expect("lines array must be present in snapshot");
        assert_eq!(lines.len(), 2);
    }

    #[tokio::test]
    async fn test_create_balanced_entry() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(100),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(100),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );

        let created = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();
        // ⚠️ Story 25-2-c (#381) — l'égalité à 1 est tombée, et c'est l'effet
        // VOULU du compteur. `setup` efface les écritures (`delete_all_by_company`)
        // mais **pas** le compteur, qui par construction ne redescend pas : sur la
        // base partagée, la première écriture d'un test ne porte plus le n° 1.
        // Ce test-ci vérifie la création et ses LIGNES ; la numérotation a ses
        // propres tests, et c'est là qu'elle doit être éprouvée.
        assert!(created.entry.entry_number >= 1);
        assert_eq!(created.lines.len(), 2);
        assert_eq!(created.lines[0].line_order, 1);
        assert_eq!(created.lines[1].line_order, 2);
        assert_eq!(created.lines[0].debit, dec!(100));
        assert_eq!(created.lines[1].credit, dec!(100));
    }

    #[tokio::test]
    async fn test_create_sequential_numbering() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // ⚠️ Story 25-2-c (#381) — la boucle attendait `1..=3`. La propriété
        // qu'elle voulait dire est la CONTIGUÏTÉ, et celle-là tient toujours ;
        // c'est son ANCRE qui est tombée. Le compteur ne redescendant pas, et
        // `setup` n'effaçant que les écritures, le point de départ dépend de ce
        // que la base partagée a déjà servi. On capte donc le premier numéro
        // rendu au lieu de le postuler.
        let mut attendu: Option<i64> = None;
        for _ in 0..3 {
            let new = mk_entry(
                company_id,
                today,
                vec![
                    NewJournalEntryLine {
                        account_id: a1,
                        debit: dec!(50),
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: a2,
                        debit: dec!(0),
                        credit: dec!(50),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            );
            let created = create_with_policy(
                &pool,
                fy_id,
                Acteur::utilisateur(admin_user_id),
                new,
                // Confirmed : la boucle de `test_create_sequential_numbering`, trois écritures identiques (même date,
                // mêmes lignes, même libellé) ; sous `Refuse` la deuxième serait refusée comme
                // doublon probable (#1994).
                DuplicatePolicy::Confirmed,
            )
            .await
            .unwrap();
            match attendu {
                None => attendu = Some(created.entry.entry_number + 1),
                Some(n) => {
                    assert_eq!(
                        created.entry.entry_number, n,
                        "les numéros doivent se suivre sans saut"
                    );
                    attendu = Some(n + 1);
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Story 25-2-c (#381) — le numéro vient d'un compteur, non d'un MAX + 1.
    // -----------------------------------------------------------------------

    /// Deux lignes équilibrées de 10.–, pour ne pas répéter le même bloc.
    fn paire(a1: i64, a2: i64) -> Vec<NewJournalEntryLine> {
        vec![
            NewJournalEntryLine {
                account_id: a1,
                debit: dec!(10),
                credit: dec!(0),
                project_id: None,
                foreign: None,
                vat: None,
            },
            NewJournalEntryLine {
                account_id: a2,
                debit: dec!(0),
                credit: dec!(10),
                project_id: None,
                foreign: None,
                vat: None,
            },
        ]
    }

    /// ⛔ **LE TEST DÉCISIF DE LA STORY.** C'est lui qui dit si le but est
    /// atteint ; sans lui, rien ne prouverait quoi que ce soit.
    ///
    /// Sous le `MAX + 1`, supprimer la **dernière** écriture libérait son numéro,
    /// qu'une écriture au contenu différent reprenait ensuite. Le trou du milieu
    /// est **visible** — un contrôleur le voit et demande l'explication ; la
    /// réattribution, elle, est **muette**. C'est elle que le compteur ferme.
    ///
    /// ⚠️ L'assertion est **relationnelle** et non absolue : le compteur ne
    /// redescendant pas, et `setup` n'effaçant que les écritures, exiger une
    /// valeur exacte ferait rougir ce test pour une raison étrangère à ce qu'il
    /// mesure.
    #[tokio::test]
    async fn un_numero_libere_n_est_jamais_reattribue() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Numéro 1"),
        )
        .await
        .unwrap();
        create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Numéro 2"),
        )
        .await
        .unwrap();
        let troisieme = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Numéro 3"),
        )
        .await
        .unwrap();
        let libere = troisieme.entry.entry_number;

        // Supprimer LA DERNIÈRE — c'est le seul cas qui produisait la
        // réattribution. `enforce_ownership = false` : le chemin de la
        // dévalidation ; la route (`delete_by_id`, Story 15-8b) passe par le
        // même compteur, sous la garde de la modification.
        let mut tx = pool.begin().await.unwrap();
        delete_in_tx(
            &mut tx,
            company_id,
            troisieme.entry.id,
            Acteur::utilisateur(admin),
            false,
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();

        let suivante = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, today, paire(a1, a2)),
        )
        .await
        .unwrap();

        assert!(
            suivante.entry.entry_number > libere,
            "le numéro {libere} vient d'être RÉATTRIBUÉ à une écriture au contenu différent — \
             c'est le symptôme muet de #381 ; reçu {}",
            suivante.entry.entry_number
        );
    }

    /// AC 3 — **le trou subsiste, et c'est assumé.** Le combler exigerait de
    /// renuméroter des écritures existantes, ce que la modification interdit
    /// (Story 15-8a, C-15-8-3 : le numéro d'une écriture ne change jamais).
    /// Ce test fixe cette limite par écrit : si un jour la numérotation se met à
    /// reboucher les trous, il rougira et forcera la conversation.
    #[tokio::test]
    async fn le_trou_du_milieu_subsiste_et_c_est_assume() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let premiere = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Trou 1"),
        )
        .await
        .unwrap();
        let milieu = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Trou 2"),
        )
        .await
        .unwrap();
        let troisieme = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Trou 3"),
        )
        .await
        .unwrap();

        let mut tx = pool.begin().await.unwrap();
        delete_in_tx(
            &mut tx,
            company_id,
            milieu.entry.id,
            Acteur::utilisateur(admin),
            false,
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();

        // Le numéro du milieu manque, et rien ne le réattribue non plus.
        assert_eq!(
            troisieme.entry.entry_number - premiere.entry.entry_number,
            2,
            "les trois numéros se suivaient"
        );
        let suivante = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            avec_libelle(mk_entry(company_id, today, paire(a1, a2)), "Trou 4"),
        )
        .await
        .unwrap();
        assert!(
            suivante.entry.entry_number > troisieme.entry.entry_number,
            "le trou ne se rebouche pas : la suivante continue après la dernière"
        );
    }

    /// AC 9 — deux créations **concurrentes** dans le même exercice n'obtiennent
    /// jamais le même numéro. Le `MAX + 1` s'appuyait sur un *gap lock* ; c'est
    /// désormais le verrou de ligne du compteur qui sérialise.
    #[tokio::test]
    async fn deux_creations_concurrentes_n_obtiennent_pas_le_meme_numero() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // L'objet est la numérotation concurrente, non le doublon (Story 53-1a) : les
        // deux créations sont identiques à dessein, la politique `Confirmed` lève le
        // refus de doublon (des libellés distincts conviendraient aussi).
        let (g, d) = tokio::join!(
            create_with_policy(
                &pool,
                fy_id,
                Acteur::utilisateur(admin),
                mk_entry(company_id, today, paire(a1, a2)),
                DuplicatePolicy::Confirmed
            ),
            create_with_policy(
                &pool,
                fy_id,
                Acteur::utilisateur(admin),
                mk_entry(company_id, today, paire(a1, a2)),
                DuplicatePolicy::Confirmed
            ),
        );

        let (g, d) = (g.unwrap(), d.unwrap());
        assert_ne!(
            g.entry.entry_number, d.entry.entry_number,
            "deux créations simultanées ont reçu le MÊME numéro — la sérialisation a cédé"
        );
    }

    /// AC 4 — l'**invariant d'amorçage** : le compteur est toujours strictement
    /// au-dessus du plus grand numéro en service. C'est ce que la migration pose
    /// sur une base existante, et ce que chaque création préserve.
    ///
    /// ⚠️ Testé comme invariant plutôt qu'en rejouant la migration : sur la base
    /// partagée elle a déjà tourné, et la rejouer ne prouverait rien de plus que
    /// ce que le gate de migrations vérifie déjà.
    #[tokio::test]
    async fn le_compteur_reste_au_dessus_du_plus_grand_numero_en_service() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, today, paire(a1, a2)),
        )
        .await
        .unwrap();

        let (max, next): (i64, i64) = sqlx::query_as(
            "SELECT COALESCE(MAX(je.entry_number), 0), s.next_number \
               FROM journal_entry_number_sequences s \
               LEFT JOIN journal_entries je \
                 ON je.company_id = s.company_id AND je.fiscal_year_id = s.fiscal_year_id \
              WHERE s.company_id = ? AND s.fiscal_year_id = ? \
              GROUP BY s.next_number",
        )
        .bind(company_id)
        .bind(fy_id)
        .fetch_one(&pool)
        .await
        .expect("le compteur doit exister après une création");

        assert!(
            next > max,
            "le compteur ({next}) doit rester au-dessus du plus grand numéro en service ({max}) — \
             sinon la prochaine écriture réattribuerait un numéro"
        );
    }

    /// Le **plancher** de l'allocateur voit une écriture arrivée hors de lui
    /// **pendant** la transaction, et pas seulement avant.
    ///
    /// Sous `REPEATABLE READ`, un `SELECT` non verrouillant lit l'instantané pris
    /// à la **première** lecture de la transaction — dans `create_in_tx`, celle de
    /// `books_locked_through`. Un plancher lu sans verrou ignorerait donc une
    /// écriture validée entre-temps, rendrait un numéro déjà pris, et l'`UNIQUE`
    /// refuserait l'insertion : le rattrapage raterait précisément le cas pour
    /// lequel il existe. Seule une lecture **verrouillante** lit le dernier état
    /// validé. *(Passe 1 de revue, relevé par deux lentilles indépendantes.)*
    ///
    /// Le montage reproduit la course de façon déterministe : l'instantané est
    /// ouvert AVANT l'insertion concurrente, l'allocateur appelé APRÈS.
    #[tokio::test]
    async fn le_plancher_voit_une_ecriture_validee_pendant_la_transaction() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Le compteur existe et porte une valeur connue.
        create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, today, paire(a1, a2)),
        )
        .await
        .unwrap();
        let compteur: i64 = sqlx::query_scalar(
            "SELECT next_number FROM journal_entry_number_sequences \
             WHERE company_id = ? AND fiscal_year_id = ?",
        )
        .bind(company_id)
        .bind(fy_id)
        .fetch_one(&pool)
        .await
        .unwrap();

        // Transaction A : sa première lecture non verrouillante fige l'instantané.
        let mut tx = pool.begin().await.unwrap();
        let _: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
                .bind(company_id)
                .fetch_one(&mut *tx)
                .await
                .unwrap();

        // Hors de A, et hors de l'allocateur : une écriture validée qui porte
        // EXACTEMENT le numéro que le compteur s'apprête à rendre — le seul cas
        // où le rater produit une collision. Le compteur, lui, n'en sait rien.
        let hors_bande = compteur;
        let hors_bande_id = sqlx::query(
            "INSERT INTO journal_entries \
             (company_id, fiscal_year_id, entry_number, entry_date, journal, description) \
             VALUES (?, ?, ?, ?, 'OD', 'hors allocateur')",
        )
        .bind(company_id)
        .bind(fy_id)
        .bind(hors_bande)
        .bind(today)
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id();

        let rendu = super::super::journal_entry_number_sequences::next_number_for(
            &mut tx, company_id, fy_id,
        )
        .await
        .unwrap();
        tx.rollback().await.unwrap();

        // L'écriture hors bande a été validée HORS de `tx` : le `rollback` ne
        // l'emporte pas. La supprimer avant l'assertion, pour qu'elle parte même
        // si le test rougit — un résidu est ce qui fait tomber le gate SUIVANT
        // (KF-039). *(Passe 2 de revue.)*
        sqlx::query("DELETE FROM journal_entries WHERE id = ?")
            .bind(hors_bande_id)
            .execute(&pool)
            .await
            .unwrap();

        assert!(
            rendu > hors_bande,
            "le plancher doit voir l'écriture n° {hors_bande} validée pendant la transaction ; \
             l'allocateur a rendu {rendu}, que l'UNIQUE aurait refusé"
        );
    }

    // -----------------------------------------------------------------------
    // Story 25-2-b-zero (#443) — le verrou de période protège aussi de la
    // suppression.
    // -----------------------------------------------------------------------

    /// Pose (`Some`) ou retire (`None`) la borne du verrou de période, en SQL
    /// direct.
    ///
    /// ⚠️ Pas par `companies::lock_books` : elle refuse de RECULER une borne, si
    /// bien qu'un test ne pourrait pas poser la sienne derrière celle d'un run
    /// précédent. Et la borne se retire **avant** l'assertion, pour partir même
    /// si le test rougit : une borne laissée posée ferait tomber le gate suivant
    /// (KF-039).
    async fn poser_borne(pool: &MySqlPool, company_id: i64, borne: Option<NaiveDate>) {
        sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
            .bind(borne)
            .bind(company_id)
            .execute(pool)
            .await
            .unwrap();
    }

    /// Crée une écriture datée **du jour**, pose la borne à `borne`, tente
    /// `delete_in_tx(…, enforce_ownership)`, retire la borne, et rend le
    /// résultat — la ligne existe-t-elle encore, en second.
    ///
    /// ⚠️ **L'écriture est datée du jour, et c'est ce qui rend le montage sûr
    /// toute l'année.** `setup` ne garantit qu'un exercice couvrant AUJOURD'HUI ;
    /// une date passée (« il y a trente jours ») tombe hors de l'exercice civil
    /// qu'`ensure_open_fiscal_year` recrée, chaque mois de janvier, et la
    /// création paniquerait avant d'atteindre la garde. La borne, posée en SQL,
    /// n'a pas à être dans le passé : on la place sur le jour même, ou la veille.
    /// *(Passe 1 de revue.)*
    ///
    /// ⚠️ **Aucun `unwrap` entre la pose et le retrait de la borne** : un
    /// `commit` ou un `rollback` qui paniquerait la laisserait posée sur la
    /// société partagée. Les erreurs sont recueillies, la borne retirée, puis
    /// seulement les erreurs levées.
    ///
    /// `recul` place la borne `recul` jours avant la date de l'écriture — `0` :
    /// le jour même. Le jour n'est calculé qu'**une fois** : l'évaluer deux fois
    /// ferait rougir le test du seuil à tort si minuit passait entre les deux.
    /// *(Passe 2 de revue.)* ⚠️ Une borne au jour même est un état de
    /// laboratoire — `lock_books` la refuserait —, sans conséquence ici : la
    /// garde est une pure comparaison de dates.
    async fn supprimer_sous_borne(
        recul: Option<i64>,
        enforce_ownership: bool,
    ) -> (Result<(), DbError>, bool) {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, jour) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let borne = recul.map(|jours| jour - chrono::Duration::days(jours));
        let entree = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, jour, paire(a1, a2)),
        )
        .await
        .unwrap();

        poser_borne(&pool, company_id, borne).await;
        let resultat = async {
            let mut tx = pool.begin().await.map_err(map_db_error)?;
            let r = delete_in_tx(
                &mut tx,
                company_id,
                entree.entry.id,
                Acteur::utilisateur(admin),
                enforce_ownership,
            )
            .await;
            if r.is_ok() {
                tx.commit().await.map_err(map_db_error)?;
            } else {
                tx.rollback().await.map_err(map_db_error)?;
            }
            r
        }
        .await;
        poser_borne(&pool, company_id, None).await;

        let reste: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE id = ?")
            .bind(entree.entry.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        (resultat, reste == 1)
    }

    /// ⛔ Le cas que #443 décrit : sur le chemin de la dévalidation (`false`),
    /// une écriture datée **du jour même de la borne** ne
    /// disparaît pas. Le seuil est inclusif, comme à la création.
    #[tokio::test]
    async fn la_suppression_refuse_une_ecriture_datee_du_jour_de_la_borne() {
        let (resultat, reste) = supprimer_sous_borne(Some(0), false).await;
        assert!(
            matches!(resultat, Err(DbError::PeriodLocked { locked_through, attempted })
                if locked_through == attempted),
            "attendu PeriodLocked au seuil, obtenu {resultat:?}"
        );
        assert!(
            reste,
            "l'écriture d'une période verrouillée doit rester en base"
        );
    }

    /// Une écriture datée du lendemain de la borne est hors de la période
    /// verrouillée.
    #[tokio::test]
    async fn la_suppression_accepte_une_ecriture_datee_du_lendemain_de_la_borne() {
        let (resultat, reste) = supprimer_sous_borne(Some(1), false).await;
        assert!(
            resultat.is_ok(),
            "attendu Ok hors période verrouillée, obtenu {resultat:?}"
        );
        assert!(!reste, "l'écriture hors période doit être supprimée");
    }

    /// Sans borne, rien ne change.
    #[tokio::test]
    async fn la_suppression_sans_borne_est_inchangee() {
        let (resultat, reste) = supprimer_sous_borne(None, false).await;
        assert!(
            resultat.is_ok(),
            "attendu Ok sans borne, obtenu {resultat:?}"
        );
        assert!(!reste);
    }

    /// ⛔ L'ORDRE (Story 15-8b, AC 4-bis) : sur le chemin de la route
    /// (`enforce_ownership = true`), une écriture **manuelle** de période
    /// verrouillée rend `PeriodLocked` — rien d'autre ne la retient.
    #[tokio::test]
    async fn la_route_refuse_une_ecriture_manuelle_de_periode_verrouillee() {
        let (resultat, reste) = supprimer_sous_borne(Some(0), true).await;
        assert!(
            matches!(resultat, Err(DbError::PeriodLocked { .. })),
            "attendu PeriodLocked, obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// Les causes de refus qu'un test de précédence monte ENSEMBLE sur une même
    /// écriture (Story 15-8b, AC 4-bis).
    #[derive(Default, Clone, Copy)]
    struct Causes {
        /// l'exercice de l'écriture est clos
        exercice_clos: bool,
        /// un exercice postérieur est clos
        posterieur_clos: bool,
        /// une facture (brouillon) référence l'écriture visée
        facture: bool,
        /// l'écriture visée a été contre-passée
        contre_passee: bool,
        /// l'écriture visée EST une contre-passation
        contre_passation: bool,
        /// la borne du verrou de période est posée au jour de l'écriture
        borne: bool,
    }

    /// Monte `causes` sur une écriture datée du jour, puis tente
    /// `delete_in_tx(…, enforce_ownership = true)` — **tout dans une seule
    /// transaction, annulée à la fin** : ni la clôture d'un exercice, ni la
    /// facture, ni la borne ne survivent au test, même s'il rougit (KF-039 —
    /// ces tests partagent la base). Rend le résultat et si l'écriture visée
    /// existe encore après le refus (lu dans la transaction, avant l'annulation).
    async fn supprimer_avec(causes: Causes) -> (Result<(), DbError>, bool) {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, jour) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let origine = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, jour, paire(a1, a2)),
        )
        .await
        .unwrap();

        let mut tx = pool.begin().await.unwrap();
        let mut cible = origine.entry.id;
        if causes.contre_passee || causes.contre_passation {
            let inverse = reverse_in_tx(
                &mut tx,
                company_id,
                origine.entry.id,
                Acteur::utilisateur(admin),
                CancellationDating::Today(jour),
            )
            .await
            .unwrap();
            if causes.contre_passation {
                cible = inverse.entry.id;
            }
        }
        if causes.facture {
            let contact_id = sqlx::query(
                "INSERT INTO contacts (company_id, contact_type, name) \
                 VALUES (?, 'Entreprise', 'Client 15-8b')",
            )
            .bind(company_id)
            .execute(&mut *tx)
            .await
            .unwrap()
            .last_insert_id() as i64;
            sqlx::query(
                "INSERT INTO invoices (company_id, contact_id, invoice_number, status, date, journal_entry_id) \
                 VALUES (?, ?, 'F-158B-1', 'draft', ?, ?)",
            )
            .bind(company_id)
            .bind(contact_id)
            .bind(jour)
            .bind(cible)
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        if causes.posterieur_clos {
            let fin: NaiveDate =
                sqlx::query_scalar("SELECT end_date FROM fiscal_years WHERE id = ?")
                    .bind(fy_id)
                    .fetch_one(&mut *tx)
                    .await
                    .unwrap();
            let debut = fin + chrono::Duration::days(1);
            sqlx::query(
                "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
                 VALUES (?, 'Exercice postérieur 15-8b', ?, ?, 'Closed') \
                 ON DUPLICATE KEY UPDATE status = 'Closed'",
            )
            .bind(company_id)
            .bind(debut)
            .bind(debut + chrono::Duration::days(364))
            .execute(&mut *tx)
            .await
            .unwrap();
        }
        if causes.exercice_clos {
            sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
                .bind(fy_id)
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        if causes.borne {
            sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
                .bind(jour)
                .bind(company_id)
                .execute(&mut *tx)
                .await
                .unwrap();
        }

        let resultat =
            delete_in_tx(&mut tx, company_id, cible, Acteur::utilisateur(admin), true).await;
        let reste: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE id = ?")
            .bind(cible)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        (resultat, reste == 1)
    }

    /// ⛔ **Le test d'ordre qui remplace celui du gel** (Story 15-8b, AC 4-bis,
    /// findings R3-1/F2) : une écriture **de facture** sous la borne →
    /// `EntryNotModifiable(Owned { OwnedByInvoice, .. })`, et non `PeriodLocked`
    /// — la pièce dit où corriger, c'est aussi ce que l'écran affiche.
    /// ⛔ Mutation tuée : permuter les étapes 3-ter et 3-quater.
    #[tokio::test]
    async fn la_garde_parle_avant_le_verrou_de_periode() {
        let (resultat, reste) = supprimer_avec(Causes {
            facture: true,
            borne: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(
                resultat,
                Err(DbError::EntryNotModifiable(ModificationGuard::Owned {
                    blocker: ReversalBlocker::OwnedByInvoice,
                    ..
                }))
            ),
            "attendu OwnedByInvoice, obtenu {resultat:?}"
        );
        assert!(reste, "l'écriture refusée doit rester");
    }

    /// AC 4-bis — exercice clos ET pièce → `FiscalYearClosed`.
    #[tokio::test]
    async fn l_exercice_clos_parle_avant_la_piece() {
        let (resultat, reste) = supprimer_avec(Causes {
            exercice_clos: true,
            facture: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(resultat, Err(DbError::FiscalYearClosed)),
            "obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// AC 4-bis — exercice clos ET exercice postérieur clos → `FiscalYearClosed`.
    /// ⛔ Mutation tuée : rendre le verdict de 2-bis avant l'étape 3.
    #[tokio::test]
    async fn l_exercice_clos_parle_avant_l_exercice_posterieur() {
        let (resultat, reste) = supprimer_avec(Causes {
            exercice_clos: true,
            posterieur_clos: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(resultat, Err(DbError::FiscalYearClosed)),
            "obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// AC 4-bis — exercice postérieur clos ET pièce → `LaterFiscalYearClosed`.
    #[tokio::test]
    async fn l_exercice_posterieur_parle_avant_la_piece() {
        let (resultat, reste) = supprimer_avec(Causes {
            posterieur_clos: true,
            facture: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(resultat, Err(DbError::LaterFiscalYearClosed { .. })),
            "obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// AC 4-bis — exercice postérieur clos ET écriture contre-passée →
    /// `LaterFiscalYearClosed`.
    #[tokio::test]
    async fn l_exercice_posterieur_parle_avant_la_contre_passation() {
        let (resultat, reste) = supprimer_avec(Causes {
            posterieur_clos: true,
            contre_passee: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(resultat, Err(DbError::LaterFiscalYearClosed { .. })),
            "obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// AC 4-bis — exercice clos ET écriture contre-passée → `FiscalYearClosed`.
    #[tokio::test]
    async fn l_exercice_clos_parle_avant_la_contre_passee() {
        let (resultat, reste) = supprimer_avec(Causes {
            exercice_clos: true,
            contre_passee: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(resultat, Err(DbError::FiscalYearClosed)),
            "obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// AC 4-bis — une contre-passation sous la borne → `IS_A_REVERSAL`, pas
    /// `PeriodLocked`. ⛔ La base ne refuserait pas : la clé `RESTRICT` ne
    /// protège que l'origine.
    #[tokio::test]
    async fn la_contre_passation_parle_avant_le_verrou_de_periode() {
        let (resultat, reste) = supprimer_avec(Causes {
            contre_passation: true,
            borne: true,
            ..Causes::default()
        })
        .await;
        assert!(
            matches!(
                resultat,
                Err(DbError::EntryNotModifiable(ModificationGuard::Owned {
                    blocker: ReversalBlocker::IsAReversal,
                    ..
                }))
            ),
            "obtenu {resultat:?}"
        );
        assert!(reste);
    }

    /// Le chemin de la dévalidation (`enforce_ownership = false`) refuse, lui
    /// aussi, l'exercice postérieur clos (Story 15-12b, #543, AC 10). Ce test
    /// FIXAIT l'ancien comportement (C-15-8-29 : la dévalidation l'ignorait),
    /// « pour qu'il rougisse quand #543 sera corrigée » : il est inversé.
    ///
    /// ⛔ Tue la mutation (vi) — rétablir `if enforce_ownership` devant la
    /// lecture de l'étape 2-bis de `delete_in_tx`.
    #[tokio::test]
    async fn la_devalidation_voit_l_exercice_posterieur() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, jour) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let e = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, jour, paire(a1, a2)),
        )
        .await
        .unwrap();
        let mut tx = pool.begin().await.unwrap();
        let fin: NaiveDate = sqlx::query_scalar("SELECT end_date FROM fiscal_years WHERE id = ?")
            .bind(fy_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let debut = fin + chrono::Duration::days(1);
        sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, 'Exercice postérieur 15-8b', ?, ?, 'Closed') \
             ON DUPLICATE KEY UPDATE status = 'Closed'",
        )
        .bind(company_id)
        .bind(debut)
        .bind(debut + chrono::Duration::days(364))
        .execute(&mut *tx)
        .await
        .unwrap();
        let r = delete_in_tx(
            &mut tx,
            company_id,
            e.entry.id,
            Acteur::utilisateur(admin),
            false,
        )
        .await;
        tx.rollback().await.unwrap();
        assert!(
            matches!(r, Err(DbError::LaterFiscalYearClosed { ref fiscal_year_name, .. })
                if fiscal_year_name == "Exercice postérieur 15-8b"),
            "obtenu {r:?}"
        );
        let restante: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE id = ?")
            .bind(e.entry.id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(restante, 1, "l'écriture refusée n'est pas supprimée");
    }

    /// Story 15-1a-ii (AC8) — monte, **dans `tx`**, une écriture manuelle datée
    /// du jour lettrée avec la ligne d'une autre (compte `Asset` créé dans la
    /// transaction, lettrable), par la primitive en mode `Manual`. Rend
    /// `(écriture lettrée, code du groupe)`. Tout s'efface au rollback de
    /// l'appelant : la base est partagée (KF-039). Story 35-5c : `jour` est
    /// celui que `setup` a lu, non une seconde lecture de l'horloge.
    async fn lettrer_dans(
        tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
        company_id: i64,
        fy_id: i64,
        admin: i64,
        contrepartie: i64,
        jour: NaiveDate,
    ) -> (i64, String) {
        let lettrable = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type, postable) \
             VALUES (?, 'LT151A2', 'Lettrable 15-1a-ii', 'Asset', TRUE)",
        )
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let cible = create_in_tx(
            tx,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, jour, paire(lettrable, contrepartie)),
            false,
        )
        .await
        .unwrap();
        let partenaire = create_in_tx(
            tx,
            fy_id,
            Acteur::utilisateur(admin),
            mk_entry(company_id, jour, paire(contrepartie, lettrable)),
            false,
        )
        .await
        .unwrap();
        let ligne = |e: &JournalEntryWithLines| {
            e.lines
                .iter()
                .find(|l| l.account_id == lettrable)
                .unwrap()
                .id
        };
        let groupe = super::super::letterings::create_group_in_tx(
            tx,
            company_id,
            &[ligne(&cible), ligne(&partenaire)],
            super::super::letterings::Origin::Manual,
            super::super::letterings::Mode::Manual,
            super::super::letterings::Actor {
                user_id: admin,
                api_key_id: None,
            },
        )
        .await
        .expect("lettrage du montage");
        (cible.entry.id, groupe.code)
    }

    /// Story 15-1a-ii (AC8) — la garde de lettrage tient **hors du drapeau** :
    /// `delete_in_tx(…, enforce_ownership = false)` (le chemin de la
    /// dévalidation) sur une écriture lettrée → `Lettered`, comme `true`.
    /// ⛔ Mutation tuée : placer l'étape 3-quinquies sous `enforce_ownership`.
    #[tokio::test]
    async fn la_marque_de_lettrage_tient_hors_du_drapeau() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (_, a2) = two_accounts(&pool, company_id).await;
        for enforce_ownership in [false, true] {
            let mut tx = pool.begin().await.unwrap();
            let (cible, code) = lettrer_dans(&mut tx, company_id, fy_id, admin, a2, today).await;
            let r = delete_in_tx(
                &mut tx,
                company_id,
                cible,
                Acteur::utilisateur(admin),
                enforce_ownership,
            )
            .await;
            tx.rollback().await.unwrap();
            assert!(
                matches!(
                    r,
                    Err(DbError::EntryNotModifiable(ModificationGuard::Lettered { code: ref c }))
                        if *c == code
                ),
                "enforce_ownership = {enforce_ownership} : obtenu {r:?}"
            );
        }
    }

    /// Story 15-1a-ii (AC8, C117) — précédence avec la 15-12b : une écriture
    /// lettrée dans N, N+1 clos (posé par SQL direct) → `LaterFiscalYearClosed`
    /// sur les deux chemins (`false` et `true`). ⛔ Mutation tuée : placer la
    /// marque avant l'étape 2-bis.
    #[tokio::test]
    async fn delete_of_a_lettered_entry_under_a_later_closed_year_says_later_closed() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (_, a2) = two_accounts(&pool, company_id).await;
        for enforce_ownership in [false, true] {
            let mut tx = pool.begin().await.unwrap();
            let (cible, _) = lettrer_dans(&mut tx, company_id, fy_id, admin, a2, today).await;
            let fin: NaiveDate =
                sqlx::query_scalar("SELECT end_date FROM fiscal_years WHERE id = ?")
                    .bind(fy_id)
                    .fetch_one(&mut *tx)
                    .await
                    .unwrap();
            let debut = fin + chrono::Duration::days(1);
            sqlx::query(
                "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
                 VALUES (?, 'Exercice postérieur 15-1a-ii', ?, ?, 'Closed') \
                 ON DUPLICATE KEY UPDATE status = 'Closed'",
            )
            .bind(company_id)
            .bind(debut)
            .bind(debut + chrono::Duration::days(364))
            .execute(&mut *tx)
            .await
            .unwrap();
            let r = delete_in_tx(
                &mut tx,
                company_id,
                cible,
                Acteur::utilisateur(admin),
                enforce_ownership,
            )
            .await;
            tx.rollback().await.unwrap();
            assert!(
                matches!(r, Err(DbError::LaterFiscalYearClosed { .. })),
                "enforce_ownership = {enforce_ownership} : obtenu {r:?}"
            );
        }
    }

    /// Story 15-1a-ii (AC8, C126) — sur le chemin de la dévalidation
    /// (`false`) aussi, le verrou de période parle avant la marque : écriture
    /// lettrée datée du jour de la borne (posée après le lettrage) →
    /// `PeriodLocked`. ⛔ Mutation tuée : la marque avant l'étape 3-quater.
    #[tokio::test]
    async fn delete_in_tx_of_a_lettered_entry_in_a_locked_period_says_period_locked() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin, today) = setup(&pool).await;
        let (_, a2) = two_accounts(&pool, company_id).await;
        let mut tx = pool.begin().await.unwrap();
        let (cible, _) = lettrer_dans(&mut tx, company_id, fy_id, admin, a2, today).await;
        sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
            .bind(today)
            .bind(company_id)
            .execute(&mut *tx)
            .await
            .unwrap();
        let r = delete_in_tx(
            &mut tx,
            company_id,
            cible,
            Acteur::utilisateur(admin),
            false,
        )
        .await;
        tx.rollback().await.unwrap();
        assert!(
            matches!(r, Err(DbError::PeriodLocked { .. })),
            "obtenu {r:?}"
        );
    }

    #[tokio::test]
    async fn test_create_rejects_closed_fiscal_year() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Clore l'exercice (Story 3.7 : signature audit-aware avec user_id +
        // company_id pour défense en profondeur multi-tenant — Code Review F2).
        fiscal_years::close(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            company_id,
            fy_id,
        )
        .await
        .unwrap();

        let new = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(100),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(100),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );

        let result = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new).await;
        assert!(
            matches!(result, Err(DbError::FiscalYearClosed)),
            "expected FiscalYearClosed, got {:?}",
            result
        );

        // Nettoyer : impossible de rouvrir un exercice clos — on doit
        // supprimer et recréer. Passer par SQL direct pour ce test.
        // P13 : supprimer d'abord les éventuelles écritures référençant
        // cet exercice pour éviter un échec FK RESTRICT si un test
        // concurrent en a inséré (garde-fou défensif).
        delete_all_by_company(&pool, company_id).await.unwrap();
        // Story 25-2-c (#381) — l'inventaire des référents de `fiscal_years` que
        // ce commentaire annonçait s'est allongé : le compteur de numéros
        // d'écriture en fait partie, avec la même FK RESTRICT.
        sqlx::query("DELETE FROM journal_entry_number_sequences WHERE fiscal_year_id = ?")
            .bind(fy_id)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM fiscal_years WHERE id = ?")
            .bind(fy_id)
            .execute(&pool)
            .await
            .unwrap();

        // Recréer pour les tests suivants (Story 3.7 : pas d'audit log, contexte test).
        let year = today.year();
        fiscal_years::create_for_seed(
            &pool,
            crate::entities::NewFiscalYear {
                company_id,
                name: format!("Exercice {year}"),
                start_date: NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
                end_date: NaiveDate::from_ymd_opt(year, 12, 31).unwrap(),
            },
        )
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn test_find_covering_date_none() {
        let pool = test_pool().await;
        let (company_id, _fy_id, _admin_user_id, _) = setup(&pool).await;

        // Date très ancienne — aucun exercice ne la couvre.
        let old = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
        let result = fiscal_years::find_covering_date(&pool, company_id, old)
            .await
            .unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_find_covering_date_open() {
        let pool = test_pool().await;
        let (company_id, fy_id, _admin_user_id, today) = setup(&pool).await;

        let result = fiscal_years::find_covering_date(&pool, company_id, today)
            .await
            .unwrap();
        let fy = result.expect("fiscal year should cover today");
        assert_eq!(fy.id, fy_id);
    }

    #[tokio::test]
    async fn test_find_by_id_returns_lines_in_order() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(30),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(20),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(50),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );

        let created = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();
        let fetched = find_by_id(&pool, company_id, created.entry.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(fetched.lines.len(), 3);
        assert_eq!(fetched.lines[0].line_order, 1);
        assert_eq!(fetched.lines[1].line_order, 2);
        assert_eq!(fetched.lines[2].line_order, 3);
    }

    #[tokio::test]
    async fn test_list_paginated_default() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Créer 3 écritures à la même date.
        for _ in 0..3 {
            create_with_policy(
                &pool,
                fy_id,
                Acteur::utilisateur(admin_user_id),
                mk_entry(
                    company_id,
                    today,
                    vec![
                        NewJournalEntryLine {
                            account_id: a1,
                            debit: dec!(10),
                            credit: dec!(0),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                        NewJournalEntryLine {
                            account_id: a2,
                            debit: dec!(0),
                            credit: dec!(10),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                    ],
                ),
                // Confirmed : la boucle de `test_list_paginated_default`, trois écritures identiques (même date,
                // mêmes lignes, même libellé) ; sous `Refuse` la deuxième serait refusée comme
                // doublon probable (#1994).
                DuplicatePolicy::Confirmed,
            )
            .await
            .unwrap();
        }

        let result = list_by_company_paginated(&pool, company_id, JournalEntryListQuery::default())
            .await
            .unwrap();

        assert!(result.items.len() >= 3);
        assert!(result.total >= 3);
        assert_eq!(result.offset, 0);
        assert_eq!(result.limit, 50);
        // Tri par entry_number DESC à date égale (secondary sort stable).
        assert!(result.items[0].entry.entry_number > result.items[1].entry.entry_number);
    }

    #[tokio::test]
    async fn test_list_filter_description() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Créer 2 écritures avec descriptions distinctes.
        let mut entry1 = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(100),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(100),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        entry1.description = "Facture fournisseur ABC".to_string();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), entry1)
            .await
            .unwrap();

        let mut entry2 = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(50),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(50),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        entry2.description = "Virement bancaire XYZ".to_string();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), entry2)
            .await
            .unwrap();

        // Filtre par « facture ».
        let query = JournalEntryListQuery {
            description: Some("facture".to_string()),
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        assert_eq!(result.total, 1);
        assert!(result.items[0].entry.description.contains("Facture"));

        // Filtre par « virement ».
        let query = JournalEntryListQuery {
            description: Some("virement".to_string()),
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        assert_eq!(result.total, 1);
        assert!(result.items[0].entry.description.contains("Virement"));
    }

    /// Story 7-4 / KF-005 / T9.4 — adapté du précédent
    /// `test_list_filter_description_escapes_percent` qui vérifiait
    /// l'échappement applicatif du `%` dans la clause LIKE.
    ///
    /// Sémantique nouvelle (BOOLEAN MODE) : `%` est remplacé par une espace
    /// par `escape_boolean_ft` (liste de 12 caractères, #2074). Le test
    /// vérifie que (i) la query passe sans erreur SQL et (ii) le row
    /// `"Remise 500% client"` est trouvé via le token `500` (puis match
    /// `500*` du prefix wildcard).
    /// Le seed a été ajusté pour que la 2e écriture ne contienne aucun
    /// token préfixé par `50` (sinon BOOLEAN MODE matcherait aussi).
    #[tokio::test]
    async fn test_list_filter_description_handles_special_chars() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let mut e1 = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(10),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(10),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        // Utilise `500` (3 chars, ≥ innodb_ft_min_token_size par défaut)
        // pour que le tokenizer indexe le token. `50` (2 chars) serait
        // filtré et la recherche retournerait 0.
        e1.description = "Remise 500% client".to_string();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), e1)
            .await
            .unwrap();

        let mut e2 = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(20),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(20),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        // Pas de token préfixé `500` pour ne pas être capté par `500*`.
        e2.description = "Achat fournisseur ABC".to_string();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), e2)
            .await
            .unwrap();

        // Recherche « 500% » : le `%` est remplacé par une espace avant la
        // requête (#2074). La query `MATCH AGAINST '500*' IN BOOLEAN MODE`
        // tokenize en `500` + prefix wildcard → matche
        // `"Remise 500% client"` via le token `500` mais pas
        // `"Achat fournisseur ABC"`.
        let query = JournalEntryListQuery {
            description: Some("500%".to_string()),
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        assert_eq!(
            result.total, 1,
            "le `%` doit être remplacé par une espace et ne matcher que le token `500`"
        );
        assert!(result.items[0].entry.description.contains("500%"));
    }

    /// Régression Pass 1 F4 : un input non-vide entièrement composé
    /// d'opérateurs BOOLEAN MODE (ex. `"+++"`) doit retourner 0 résultats,
    /// PAS la totalité du journal (skip silencieux pré-patch).
    #[tokio::test]
    async fn test_filter_by_description_pure_operators_returns_zero() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Seed 2 écritures — si le skip silencieux régressait, on les
        // retrouverait toutes au lieu d'avoir 0 résultats.
        for desc in ["TestEntry Alpha", "TestEntry Beta"] {
            let mut entry = mk_entry(
                company_id,
                today,
                vec![
                    NewJournalEntryLine {
                        account_id: a1,
                        debit: dec!(1),
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: a2,
                        debit: dec!(0),
                        credit: dec!(1),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            );
            entry.description = desc.to_string();
            create(&pool, fy_id, Acteur::utilisateur(admin_user_id), entry)
                .await
                .unwrap();
        }

        for gibberish in ["+++", "***", "()()", "~~~"] {
            let result = list_by_company_paginated(
                &pool,
                company_id,
                JournalEntryListQuery {
                    description: Some(gibberish.to_string()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
            assert_eq!(
                result.total, 0,
                "input pure-opérateurs `{gibberish}` doit retourner 0, pas tout le journal"
            );
            assert!(result.items.is_empty());
        }
    }

    /// Régression detector inversé pour KF-005 v0.1 : asserte que la
    /// recherche par fragment-mid-word est PERDUE en BOOLEAN MODE +
    /// prefix wildcard. Si une future migration MariaDB ajoute le suffix
    /// wildcard support, ou si Kesh migre vers Sphinx/Manticore (v0.3+),
    /// OU si la config `innodb_ft_min_token_size=1` est appliquée, ce
    /// test FAILERA et devra être inversé pour asserter le nouveau
    /// comportement (match attendu).
    #[tokio::test]
    async fn test_search_no_longer_matches_mid_word() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let mut entry = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(10),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(10),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        entry.description = "TestSalaire Mensuel".to_string();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), entry)
            .await
            .unwrap();

        // « alaire » fragment mid-word de « TestSalaire » → 0 résultat.
        let mid = list_by_company_paginated(
            &pool,
            company_id,
            JournalEntryListQuery {
                description: Some("alaire".to_string()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(
            mid.total, 0,
            "régression mid-word search documentée : `alaire` ne doit plus matcher `TestSalaire`"
        );

        // Préfixe `testsal` matche bien.
        let prefix = list_by_company_paginated(
            &pool,
            company_id,
            JournalEntryListQuery {
                description: Some("testsal".to_string()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(
            prefix
                .items
                .iter()
                .any(|e| e.entry.description.contains("TestSalaire")),
            "préfixe `testsal` doit matcher `TestSalaire` via FULLTEXT prefix wildcard"
        );
    }

    #[tokio::test]
    async fn test_list_filter_amount_range() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // 3 écritures à 100, 500, 1000.
        for amount in [dec!(100), dec!(500), dec!(1000)] {
            create(
                &pool,
                fy_id,
                Acteur::utilisateur(admin_user_id),
                mk_entry(
                    company_id,
                    today,
                    vec![
                        NewJournalEntryLine {
                            account_id: a1,
                            debit: amount,
                            credit: dec!(0),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                        NewJournalEntryLine {
                            account_id: a2,
                            debit: dec!(0),
                            credit: amount,
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                    ],
                ),
            )
            .await
            .unwrap();
        }

        // Filtre [200, 800] — doit retourner uniquement 500.
        let query = JournalEntryListQuery {
            amount_min: Some(dec!(200)),
            amount_max: Some(dec!(800)),
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        assert_eq!(result.total, 1);
    }

    #[tokio::test]
    async fn test_list_filter_journal() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Créer 2 écritures Banque + 1 Ventes.
        for i in 0..2 {
            let mut e = mk_entry(
                company_id,
                today,
                vec![
                    NewJournalEntryLine {
                        account_id: a1,
                        debit: dec!(10),
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: a2,
                        debit: dec!(0),
                        credit: dec!(10),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            );
            e.journal = CoreJournal::Banque.into();
            // Libellés distincts : le test filtre par journal, non par doublon (53-1a).
            e.description = format!("Banque {i}");
            create(&pool, fy_id, Acteur::utilisateur(admin_user_id), e)
                .await
                .unwrap();
        }
        let mut ventes = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(20),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(20),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        ventes.journal = CoreJournal::Ventes.into();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), ventes)
            .await
            .unwrap();

        // Filtre Banque → 2 écritures.
        let query = JournalEntryListQuery {
            journal: Some(CoreJournal::Banque.into()),
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        assert_eq!(result.total, 2);
    }

    #[tokio::test]
    async fn test_list_pagination_offset_limit() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Créer 5 écritures.
        for _ in 0..5 {
            create_with_policy(
                &pool,
                fy_id,
                Acteur::utilisateur(admin_user_id),
                mk_entry(
                    company_id,
                    today,
                    vec![
                        NewJournalEntryLine {
                            account_id: a1,
                            debit: dec!(10),
                            credit: dec!(0),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                        NewJournalEntryLine {
                            account_id: a2,
                            debit: dec!(0),
                            credit: dec!(10),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                    ],
                ),
                // Confirmed : la boucle de `test_list_pagination_offset_limit`, cinq écritures identiques (même date,
                // mêmes lignes, même libellé) ; sous `Refuse` la deuxième serait refusée comme
                // doublon probable (#1994).
                DuplicatePolicy::Confirmed,
            )
            .await
            .unwrap();
        }

        // Page 1 : limit=2, offset=0.
        let page1 = list_by_company_paginated(
            &pool,
            company_id,
            JournalEntryListQuery {
                limit: 2,
                offset: 0,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(page1.items.len(), 2);
        assert_eq!(page1.total, 5);
        assert_eq!(page1.limit, 2);
        assert_eq!(page1.offset, 0);

        // Page 2 : limit=2, offset=2.
        let page2 = list_by_company_paginated(
            &pool,
            company_id,
            JournalEntryListQuery {
                limit: 2,
                offset: 2,
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(page2.items.len(), 2);
        assert_eq!(page2.offset, 2);

        // Les écritures ne se chevauchent pas.
        let page1_ids: Vec<i64> = page1.items.iter().map(|i| i.entry.id).collect();
        let page2_ids: Vec<i64> = page2.items.iter().map(|i| i.entry.id).collect();
        for id in &page2_ids {
            assert!(!page1_ids.contains(id), "pages se chevauchent");
        }
    }

    #[tokio::test]
    async fn test_list_sort_by_entry_number_asc() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        for _ in 0..3 {
            create_with_policy(
                &pool,
                fy_id,
                Acteur::utilisateur(admin_user_id),
                mk_entry(
                    company_id,
                    today,
                    vec![
                        NewJournalEntryLine {
                            account_id: a1,
                            debit: dec!(10),
                            credit: dec!(0),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                        NewJournalEntryLine {
                            account_id: a2,
                            debit: dec!(0),
                            credit: dec!(10),
                            project_id: None,
                            foreign: None,
                            vat: None,
                        },
                    ],
                ),
                // Confirmed : la boucle de `test_list_sort_by_entry_number_asc`, trois écritures identiques (même date,
                // mêmes lignes, même libellé) ; sous `Refuse` la deuxième serait refusée comme
                // doublon probable (#1994).
                DuplicatePolicy::Confirmed,
            )
            .await
            .unwrap();
        }

        let query = JournalEntryListQuery {
            sort_by: SortBy::EntryNumber,
            sort_dir: SortDirection::Asc,
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        assert!(result.items.len() >= 3);
        // Tri ascendant : 1, 2, 3...
        for i in 0..result.items.len() - 1 {
            assert!(
                result.items[i].entry.entry_number <= result.items[i + 1].entry.entry_number,
                "Tri ascendant cassé"
            );
        }
    }

    /// Filtre par compte (#374) — le contournement direct au manque de grand
    /// livre.
    ///
    /// ⚠️ Ce test travaille sur la **base partagée**, où d'autres tests ont déjà
    /// mouvementé `a1` et `a2`. Il ne peut donc pas compter en absolu : il crée
    /// un **compte neuf** et vérifie que le filtre rend exactement ce qui le
    /// touche — et rien de ce qui ne le touche pas.
    #[tokio::test]
    async fn test_list_filter_by_account() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Un compte que ce test est seul à mouvementer.
        let suffixe = chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default();
        let neuf = accounts::create(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            crate::entities::account::NewAccount {
                company_id,
                number: format!("9{}", suffixe % 900_000 + 100_000),
                name: "Compte du test de filtre".to_string(),
                account_type: crate::entities::AccountType::Expense,
                parent_id: None,
                role: None,
                postable: true,
                currency: None,
                own_fx_accounts: None,
                mirror_account_id: None,
                default_vat_code_id: None,
            },
        )
        .await
        .unwrap();

        // Une écriture qui le touche, une qui ne le touche pas.
        let mut touche = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: neuf.id,
                    debit: dec!(42),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(42),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        touche.description = "Touche le compte neuf".to_string();
        let attendue = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), touche)
            .await
            .unwrap();

        let mut ailleurs = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(7),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a2,
                    debit: dec!(0),
                    credit: dec!(7),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        ailleurs.description = "Ne le touche pas".to_string();
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), ailleurs)
            .await
            .unwrap();

        let result = list_by_company_paginated(
            &pool,
            company_id,
            JournalEntryListQuery {
                account_id: Some(neuf.id),
                ..Default::default()
            },
        )
        .await
        .unwrap();

        assert_eq!(result.total, 1, "une seule écriture touche ce compte");
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].entry.id, attendue.entry.id);

        // ⚠️ Le total doit être celui du FILTRE, pas celui de la company : un
        // `COUNT(*)` qui oublierait la clause rendrait une pagination fausse
        // sans qu'aucune page ne paraisse anormale.
        let sans_filtre =
            list_by_company_paginated(&pool, company_id, JournalEntryListQuery::default())
                .await
                .unwrap();
        assert!(
            sans_filtre.total > result.total,
            "le filtre doit réduire le total ({} vs {})",
            sans_filtre.total,
            result.total
        );
    }

    #[tokio::test]
    async fn test_list_count_accurate_after_filter() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Créer 3 écritures : 2 matchent le filtre, 1 non.
        for desc in ["Match 1", "Match 2", "Autre"] {
            let mut e = mk_entry(
                company_id,
                today,
                vec![
                    NewJournalEntryLine {
                        account_id: a1,
                        debit: dec!(10),
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: a2,
                        debit: dec!(0),
                        credit: dec!(10),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            );
            e.description = desc.to_string();
            create(&pool, fy_id, Acteur::utilisateur(admin_user_id), e)
                .await
                .unwrap();
        }

        let query = JournalEntryListQuery {
            description: Some("Match".to_string()),
            limit: 1, // limit petit pour forcer la pagination
            ..Default::default()
        };
        let result = list_by_company_paginated(&pool, company_id, query)
            .await
            .unwrap();
        // Total doit refléter TOUTES les matches, pas seulement la page.
        assert_eq!(result.total, 2);
        assert_eq!(result.items.len(), 1);
    }

    #[tokio::test]
    async fn test_check_constraint_rejects_debit_and_credit_same_line() {
        let pool = test_pool().await;
        let (company_id, _fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, _a2) = two_accounts(&pool, company_id).await;

        // Créer d'abord une entry valide pour récupérer un entry_id.
        // On va ensuite tenter un INSERT direct d'une ligne invalide.
        let new = mk_entry(
            company_id,
            today,
            vec![
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(10),
                    credit: dec!(0),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
                NewJournalEntryLine {
                    account_id: a1,
                    debit: dec!(0),
                    credit: dec!(10),
                    project_id: None,
                    foreign: None,
                    vat: None,
                },
            ],
        );
        let created = create(&pool, _fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();

        // Tentative d'INSERT direct d'une ligne avec debit > 0 ET credit > 0.
        let direct_result = sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, 99, 5, 5)",
        )
        .bind(created.entry.id)
        .bind(a1)
        .execute(&pool)
        .await;

        assert!(direct_result.is_err(), "CHECK constraint should reject");
        let err = map_db_error(direct_result.unwrap_err());
        assert!(
            matches!(err, DbError::CheckConstraintViolation(_)),
            "expected CheckConstraintViolation, got {:?}",
            err
        );
    }

    // -----------------------------------------------------------------------
    // Story 19-2 — tag analytique par-ligne (écritures manuelles)
    // -----------------------------------------------------------------------

    /// Insère un projet analytique et retourne son id (calque le helper 19-3
    /// de `tests/supplier_invoices_repository.rs`).
    ///
    /// Idempotent inter-runs : la DB de test est partagée et `setup()` ne purge
    /// que les écritures — un projet laissé par un run précédent violerait
    /// l'unicité `(company_id, code)`. On supprime d'abord le reliquat (sans
    /// FK restante : les lignes d'écriture ont été purgées par `setup()`).
    async fn mk_project(pool: &MySqlPool, company_id: i64, code: &str, archived: bool) -> i64 {
        sqlx::query("DELETE FROM projects WHERE company_id = ? AND code = ?")
            .bind(company_id)
            .bind(code)
            .execute(pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO projects (company_id, code, name, archived, version) \
             VALUES (?, ?, ?, ?, 0)",
        )
        .bind(company_id)
        .bind(code)
        .bind(code)
        .bind(archived)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
    }

    fn line(account_id: i64, debit: Decimal, credit: Decimal) -> NewJournalEntryLine {
        NewJournalEntryLine {
            account_id,
            debit,
            credit,
            project_id: None,
            foreign: None,
            vat: None,
        }
    }

    fn tagged_line(
        account_id: i64,
        debit: Decimal,
        credit: Decimal,
        project_id: i64,
    ) -> NewJournalEntryLine {
        NewJournalEntryLine {
            account_id,
            debit,
            credit,
            project_id: Some(project_id),
            foreign: None,
            vat: None,
        }
    }

    /// AC15 — tags par-ligne mixtes (2 projets distincts + 1 ligne sans tag)
    /// persistés et relus tels quels par `find_by_id` (LINE_COLUMNS).
    #[tokio::test]
    async fn test_create_line_projects_mixed() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let p1 = mk_project(&pool, company_id, "P19-2-MIX-A", false).await;
        let p2 = mk_project(&pool, company_id, "P19-2-MIX-B", false).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                tagged_line(a1, dec!(30), dec!(0), p1),
                tagged_line(a1, dec!(20), dec!(0), p2),
                line(a2, dec!(0), dec!(50)),
            ],
        );
        let created = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();

        let read = find_by_id(&pool, company_id, created.entry.id)
            .await
            .unwrap()
            .expect("entry must exist");
        let tags: Vec<Option<i64>> = read.lines.iter().map(|l| l.project_id).collect();
        assert_eq!(tags, vec![Some(p1), Some(p2), None]);
    }

    /// AC15 — un projet archivé sur une ligne est rejeté (`IllegalStateTransition`).
    #[tokio::test]
    async fn test_create_line_project_archived_rejected() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let archived = mk_project(&pool, company_id, "P19-2-ARCH", true).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                tagged_line(a1, dec!(10), dec!(0), archived),
                line(a2, dec!(0), dec!(10)),
            ],
        );
        let err = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap_err();
        assert!(
            matches!(err, DbError::IllegalStateTransition(_)),
            "expected IllegalStateTransition, got {err:?}"
        );
    }

    /// AC15 — projet inexistant → `NotFound` (aucune écriture créée).
    #[tokio::test]
    async fn test_create_line_project_unknown_rejected() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                tagged_line(a1, dec!(10), dec!(0), 999_999_999),
                line(a2, dec!(0), dec!(10)),
            ],
        );
        let err = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::NotFound), "got {err:?}");
    }

    /// AC15 — projet d'une AUTRE company → `NotFound` (IDOR-safe, scoping
    /// `company_id` dans `validate_taggable_in_tx`).
    #[tokio::test]
    async fn test_create_line_project_cross_company_rejected() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Company étrangère éphémère + projet actif chez elle.
        let other_company: i64 = sqlx::query(
            "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
             VALUES ('Cross 19-2', 'Rue Test 1', 'Independant', 'FR', 'FR')",
        )
        .execute(&pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let foreign_project = mk_project(&pool, other_company, "P19-2-FOREIGN", false).await;

        let new = mk_entry(
            company_id,
            today,
            vec![
                tagged_line(a1, dec!(10), dec!(0), foreign_project),
                line(a2, dec!(0), dec!(10)),
            ],
        );
        let err = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap_err();
        assert!(matches!(err, DbError::NotFound), "got {err:?}");

        // Cleanup de la company éphémère (le projet suit par FK... non : pas de
        // CASCADE — suppression explicite du projet d'abord).
        sqlx::query("DELETE FROM projects WHERE id = ?")
            .bind(foreign_project)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM companies WHERE id = ?")
            .bind(other_company)
            .execute(&pool)
            .await
            .unwrap();
    }

    /// AC15 — fallback document-level 19-3 préservé : lignes sans tag +
    /// `new.project_id` Some → toutes les lignes stampées (`or()`).
    #[tokio::test]
    async fn test_create_entry_level_fallback_stamps_lines() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let p = mk_project(&pool, company_id, "P19-2-DOC", false).await;

        let mut new = mk_entry(
            company_id,
            today,
            vec![line(a1, dec!(42), dec!(0)), line(a2, dec!(0), dec!(42))],
        );
        new.project_id = Some(p);
        let created = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new)
            .await
            .unwrap();

        assert!(
            created.lines.iter().all(|l| l.project_id == Some(p)),
            "toutes les lignes doivent porter le tag document-level, got {:?}",
            created
                .lines
                .iter()
                .map(|l| l.project_id)
                .collect::<Vec<_>>()
        );
    }

    // ─── Story 14-3b : garde de postabilité à la saisie manuelle (chantier A) ───

    /// Bascule `postable` d'un compte directement en SQL — plus simple que de
    /// créer un sous-compte pour déclencher la règle `is_postable`. Restauré par
    /// le caller (base de test partagée entre `#[tokio::test]`).
    async fn set_postable(pool: &MySqlPool, account_id: i64, postable: bool) {
        sqlx::query("UPDATE accounts SET postable = ? WHERE id = ?")
            .bind(postable)
            .bind(account_id)
            .execute(pool)
            .await
            .unwrap();
    }

    /// AC-A / D-A0 — `create` pool-level (SAISIE MANUELLE, `enforce_postable =
    /// true`) : accepte une écriture sur des comptes postables, refuse une ligne
    /// visant un compte non-postable — sous son nom, `AccountsNotPostable`,
    /// depuis la Story 15-5a (#429 ; auparavant `InactiveOrInvalidAccounts`).
    #[tokio::test]
    async fn test_create_manual_rejects_non_postable_line() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        // Cas OK — comptes postables (état seed).
        let ok = mk_entry(
            company_id,
            today,
            vec![line(a1, dec!(10), dec!(0)), line(a2, dec!(0), dec!(10))],
        );
        create(&pool, fy_id, Acteur::utilisateur(admin_user_id), ok)
            .await
            .expect("écriture manuelle sur comptes postables acceptée");
        delete_all_by_company(&pool, company_id).await.unwrap();

        // Cas KO — a2 devient non-postable.
        set_postable(&pool, a2, false).await;
        let ko = mk_entry(
            company_id,
            today,
            vec![line(a1, dec!(10), dec!(0)), line(a2, dec!(0), dec!(10))],
        );
        let result = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), ko).await;
        set_postable(&pool, a2, true).await; // restaurer AVANT l'assert (base partagée)
        // Story 15-5a — réécrit à dessein : le refus nomme le compte, `(id, n°)`.
        let a2_number = account_number(&pool, a2).await;
        match result {
            Err(DbError::AccountsNotPostable(list)) => {
                let named: Vec<(i64, String)> = list
                    .iter()
                    .map(|a| (a.account_id, a.account_number.clone()))
                    .collect();
                assert_eq!(named, vec![(a2, a2_number)]);
            }
            other => panic!(
                "compte non-postable en saisie manuelle → AccountsNotPostable, obtenu {other:?}"
            ),
        }
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    async fn account_number(pool: &MySqlPool, account_id: i64) -> String {
        sqlx::query_scalar("SELECT number FROM accounts WHERE id = ?")
            .bind(account_id)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn set_active(pool: &MySqlPool, account_id: i64, active: bool) {
        sqlx::query("UPDATE accounts SET active = ? WHERE id = ?")
            .bind(active)
            .bind(account_id)
            .execute(pool)
            .await
            .unwrap();
    }

    /// Story 15-5a (AC3, T6 ii) — DEUX comptes non imputables dans la même
    /// écriture : un seul refus les nomme tous deux, triés par numéro
    /// (ordre lexicographique, C31). Les comptes ne diffèrent d'un compte
    /// accepté que par `postable`.
    #[tokio::test]
    async fn test_create_manual_names_every_non_postable_account_sorted() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        set_postable(&pool, a1, false).await;
        set_postable(&pool, a2, false).await;
        let ko = mk_entry(
            company_id,
            today,
            vec![line(a2, dec!(10), dec!(0)), line(a1, dec!(0), dec!(10))],
        );
        let result = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), ko).await;
        set_postable(&pool, a1, true).await;
        set_postable(&pool, a2, true).await;

        let mut expected = vec![
            (a1, account_number(&pool, a1).await),
            (a2, account_number(&pool, a2).await),
        ];
        expected.sort_by(|x, y| x.1.cmp(&y.1).then(x.0.cmp(&y.0)));
        match result {
            Err(DbError::AccountsNotPostable(list)) => {
                let named: Vec<(i64, String)> = list
                    .iter()
                    .map(|a| (a.account_id, a.account_number.clone()))
                    .collect();
                assert_eq!(named, expected);
            }
            other => {
                panic!("attendu AccountsNotPostable nommant les deux comptes, obtenu {other:?}")
            }
        }
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// Story 15-5a (AC3, T6 iii) — un compte ARCHIVÉ et un compte non imputable
    /// dans la même écriture : le défaut le plus bloquant gagne,
    /// `InactiveOrInvalidAccounts`.
    #[tokio::test]
    async fn test_create_manual_archived_wins_over_non_postable() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        set_active(&pool, a1, false).await;
        set_postable(&pool, a2, false).await;
        let ko = mk_entry(
            company_id,
            today,
            vec![line(a1, dec!(10), dec!(0)), line(a2, dec!(0), dec!(10))],
        );
        let result = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), ko).await;
        set_active(&pool, a1, true).await;
        set_postable(&pool, a2, true).await;
        assert!(
            matches!(result, Err(DbError::InactiveOrInvalidAccounts)),
            "archivé + non imputable → InactiveOrInvalidAccounts (priorité), obtenu {result:?}"
        );
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// AC-A / D-A0 (non-régression) — un flux automatique (`create_in_tx` avec
    /// `enforce_postable = false`) poste SANS erreur sur un compte non-postable.
    /// Reproduit le cas « facture dont le compte produit est devenu non-postable ».
    #[tokio::test]
    async fn test_create_in_tx_auto_flow_allows_non_postable() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        set_postable(&pool, a2, false).await;
        let new = mk_entry(
            company_id,
            today,
            vec![line(a1, dec!(10), dec!(0)), line(a2, dec!(0), dec!(10))],
        );
        let mut tx = pool.begin().await.unwrap();
        let committed = create_in_tx(
            &mut tx,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            new,
            false,
        )
        .await
        .is_ok();
        if committed {
            tx.commit().await.unwrap();
        } else {
            let _ = tx.rollback().await;
        }
        set_postable(&pool, a2, true).await;
        assert!(
            committed,
            "flux automatique (enforce_postable=false) doit accepter un compte non-postable"
        );
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// AC-E — le compte de résultat (`CurrentYearResult`, non-postable par
    /// construction `is_postable`) est refusé à la saisie manuelle — sous son
    /// nom, `AccountsNotPostable`, depuis la Story 15-5a (#429).
    #[tokio::test]
    async fn test_create_manual_rejects_result_account() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, _a2) = two_accounts(&pool, company_id).await;

        let result_account_id: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM accounts \
             WHERE company_id = ? AND role = 'CurrentYearResult' AND active = TRUE LIMIT 1",
        )
        .bind(company_id)
        .fetch_optional(&pool)
        .await
        .unwrap();
        // Story 15-5a — le test passait À VIDE sur la base de dev seedée
        // (`scripts/seed-dev-db.sql` ne pose aucun compte de rôle
        // `CurrentYearResult`) : il rendait vert sans rien exercer. Faute de
        // compte de résultat, on en crée un temporaire, supprimé en fin de test.
        let (rid, temporary) = match result_account_id {
            Some(rid) => (rid, false),
            None => {
                let id = sqlx::query(
                    "INSERT INTO accounts (company_id, number, name, account_type, role, postable) \
                     VALUES (?, '2979', 'Résultat de l''exercice (test 15-5a)', 'Liability', \
                     'CurrentYearResult', FALSE)",
                )
                .bind(company_id)
                .execute(&pool)
                .await
                .unwrap()
                .last_insert_id() as i64;
                (id, true)
            }
        };
        let postable: bool = sqlx::query_scalar("SELECT postable FROM accounts WHERE id = ?")
            .bind(rid)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(
            !postable,
            "le compte de résultat doit être non-postable (14-3a)"
        );

        let new = mk_entry(
            company_id,
            today,
            vec![line(a1, dec!(10), dec!(0)), line(rid, dec!(0), dec!(10))],
        );
        let res = create(&pool, fy_id, Acteur::utilisateur(admin_user_id), new).await;
        // Story 15-5a — réécrit à dessein : nouveau code, le compte est nommé.
        match res {
            Err(DbError::AccountsNotPostable(list)) => {
                let ids: Vec<i64> = list.iter().map(|a| a.account_id).collect();
                assert_eq!(ids, vec![rid]);
            }
            other => {
                if temporary {
                    let _ = sqlx::query("DELETE FROM accounts WHERE id = ?")
                        .bind(rid)
                        .execute(&pool)
                        .await;
                }
                panic!(
                    "saisie manuelle sur le compte de résultat → AccountsNotPostable, obtenu {other:?}"
                )
            }
        }
        delete_all_by_company(&pool, company_id).await.unwrap();
        if temporary {
            sqlx::query("DELETE FROM accounts WHERE id = ?")
                .bind(rid)
                .execute(&pool)
                .await
                .unwrap();
        }
    }

    // -----------------------------------------------------------------------
    // Story 25-3-zero — la composabilité, seule propriété que le refactor apporte
    // -----------------------------------------------------------------------

    /// ⛔ **LE test de cette story.** Tout le reste n'est qu'un déplacement de
    /// lignes, prouvé sans régression par les tests existants (non modifiés).
    /// Ce que `reverse_in_tx` apporte et que [`reverse`] ne pouvait pas donner,
    /// c'est de **participer à la transaction de l'appelant** — donc de
    /// disparaître avec elle si la suite échoue.
    ///
    /// Sans cette propriété, annuler un règlement laisserait, en cas d'échec
    /// après la contre-passation, **une écriture inverse sans son effet** : une
    /// facture qui se dit impayée quand le grand livre dit le contraire.
    #[tokio::test]
    async fn reverse_in_tx_disparait_avec_le_rollback_de_l_appelant() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let origine = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![
                    NewJournalEntryLine {
                        account_id: a1,
                        debit: dec!(17),
                        credit: dec!(0),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                    NewJournalEntryLine {
                        account_id: a2,
                        debit: dec!(0),
                        credit: dec!(17),
                        project_id: None,
                        foreign: None,
                        vat: None,
                    },
                ],
            ),
        )
        .await
        .expect("création de l'écriture d'origine");

        // Clés des groupes `reversal` posés dans la transaction (R6), relues après.
        let mut cles_du_lettrage: Vec<i64>;
        // L'appelant ouvre SA transaction, contre-passe, puis échoue.
        {
            let mut tx = pool.begin().await.unwrap();
            let inverse = reverse_in_tx(
                &mut tx,
                company_id,
                origine.entry.id,
                Acteur::utilisateur(admin_user_id),
                CancellationDating::Today(today),
            )
            .await
            .expect("la contre-passation doit réussir dans la transaction");
            assert_eq!(
                inverse.entry.reverses_entry_id,
                Some(origine.entry.id),
                "l'écriture inverse pointe l'origine"
            );

            // ⛔ **Et elle existe VRAIMENT EN BASE, à l'intérieur de la
            // transaction.** Sans cette lecture-ci, le test ne distinguerait pas
            // « écrite puis annulée » de « jamais écrite » : les deux assertions
            // qui suivent le bloc sont **négatives**, donc satisfaites aussi bien
            // par un `reverse_in_tx` qui ne ferait rien. *Un test de rollback
            // qui ne prouve pas l'écriture ne prouve pas le rollback.*
            let vue_dans_la_tx: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?",
            )
            .bind(origine.entry.id)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
            assert_eq!(
                vue_dans_la_tx, 1,
                "l'écriture inverse doit être VISIBLE en base dans la transaction, \
                 avant tout rollback"
            );

            // Story 15-1a-ii (R6, AC10 ; revue de code P1, A1) — la
            // contre-passation LETTRE chaque ligne libre avec son miroir et
            // audite chaque groupe. Même exigence que ci-dessus : prouver
            // l'écriture DANS la transaction, sans quoi les assertions négatives
            // d'après le rollback passeraient aussi pour un R6 qui ne fait rien.
            let lignes_dans_la_tx: Vec<(i64, Option<i64>, Option<String>)> = sqlx::query_as(
                "SELECT entry_id, lettering_key, lettering_origin FROM journal_entry_lines \
                 WHERE entry_id IN (?, ?) ORDER BY entry_id, line_order",
            )
            .bind(origine.entry.id)
            .bind(inverse.entry.id)
            .fetch_all(&mut *tx)
            .await
            .unwrap();
            assert_eq!(
                lignes_dans_la_tx.len(),
                4,
                "deux lignes d'origine, deux miroirs"
            );
            for (entry_id, key, origin) in &lignes_dans_la_tx {
                assert!(
                    key.is_some() && origin.as_deref() == Some("reversal"),
                    "ligne de l'écriture {entry_id} : groupe `reversal` attendu dans la \
                     transaction (comptes du montage lettrables), lu {key:?} / {origin:?}"
                );
            }
            cles_du_lettrage = lignes_dans_la_tx
                .iter()
                .filter_map(|(_, k, _)| *k)
                .collect();
            cles_du_lettrage.sort_unstable();
            cles_du_lettrage.dedup();
            assert_eq!(
                cles_du_lettrage.len(),
                2,
                "un groupe par paire origine/miroir"
            );
            let audits_dans_la_tx: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM audit_log WHERE action = 'lettering.created' \
                 AND entity_type = 'lettering' AND entity_id IN (?, ?)",
            )
            .bind(cles_du_lettrage[0])
            .bind(cles_du_lettrage[1])
            .fetch_one(&mut *tx)
            .await
            .unwrap();
            assert_eq!(
                audits_dans_la_tx, 2,
                "un audit `lettering.created` par groupe, VISIBLE dans la transaction"
            );

            // ⚠️ Le rollback est IMPLICITE : `tx` est droppée sans `commit`,
            // exactement comme si l'étape suivante de l'appelant avait échoué.
        }

        // ⛔ Rien ne doit subsister : ni l'écriture inverse, ni le lien.
        let inverses: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE reverses_entry_id = ?")
                .bind(origine.entry.id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            inverses, 0,
            "⛔ une écriture inverse a SURVÉCU au rollback de l'appelant : \
             `reverse_in_tx` a commité pour son compte"
        );

        // ⚠️ **Redondante avec l'assertion précédente, et gardée exprès** :
        // `reversed_by` exécute le même prédicat que le `COUNT(*)` ci-dessus.
        // Elle documente le chemin qu'emprunte la PRODUCTION pour poser la même
        // question — mais elle ne vaut pas une garde de plus, et ne doit pas
        // être comptée comme telle.
        let apres = reversed_by(&pool, company_id, origine.entry.id)
            .await
            .unwrap();
        assert!(
            apres.is_none(),
            "l'origine ne doit porter aucune contre-passation après le rollback"
        );

        // ⛔ Story 15-1a-ii (A1) — ni la marque des lignes d'origine, ni l'audit
        // des groupes ne survivent : le lettrage de la contre-passation vit dans
        // la transaction de l'APPELANT, pas dans une transaction à lui.
        let marques_apres: Vec<(Option<i64>, Option<String>)> = sqlx::query_as(
            "SELECT lettering_key, lettering_origin FROM journal_entry_lines WHERE entry_id = ?",
        )
        .bind(origine.entry.id)
        .fetch_all(&pool)
        .await
        .unwrap();
        assert_eq!(marques_apres.len(), 2, "les lignes de l'origine subsistent");
        assert!(
            marques_apres
                .iter()
                .all(|(k, o)| k.is_none() && o.is_none()),
            "⛔ une marque `reversal` a SURVÉCU au rollback de l'appelant : {marques_apres:?}"
        );
        let audits_apres: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE action = 'lettering.created' \
             AND entity_type = 'lettering' AND entity_id IN (?, ?)",
        )
        .bind(cles_du_lettrage[0])
        .bind(cles_du_lettrage[1])
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            audits_apres, 0,
            "⛔ un audit `lettering.created` a SURVÉCU au rollback de l'appelant"
        );

        // Nettoyage : la base est partagée.
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    // ─── Story 15-8a (#532) : la modification, rétablie ───
    //
    // Tests de l'ancien `update`, retirés par la 24-4b (`git show 08e20353`),
    // repris un par un contre la signature de la 15-8a (`actor_api_key_id`,
    // aujourd'hui l'`Acteur` entier, Story 35-8a2), plus
    // le jumeau `non imputable` et l'inversion du grandfathering de postabilité.

    /// Trois comptes actifs distincts issus du seed.
    async fn three_accounts(pool: &MySqlPool, company_id: i64) -> (i64, i64, i64) {
        let accs = accounts::list_by_company(pool, company_id, false)
            .await
            .unwrap();
        assert!(accs.len() >= 3, "need ≥ 3 active accounts (run seed-demo)");
        (accs[0].id, accs[1].id, accs[2].id)
    }

    /// Le corps identique à l'état présent d'une écriture.
    fn identical_payload(company_id: i64, current: &JournalEntryWithLines) -> NewJournalEntry {
        NewJournalEntry {
            company_id,
            entry_date: current.entry.entry_date,
            journal: current.entry.journal,
            description: current.entry.description.clone(),
            project_id: None,
            lines: current
                .lines
                .iter()
                .map(|l| NewJournalEntryLine {
                    account_id: l.account_id,
                    debit: l.debit,
                    credit: l.credit,
                    project_id: l.project_id,
                    foreign: None,
                    vat: None,
                })
                .collect(),
        }
    }

    async fn updated_audit_count(pool: &MySqlPool, entry_id: i64) -> i64 {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'journal_entry' \
             AND entity_id = ? AND action = 'journal_entry.updated'",
        )
        .bind(entry_id)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    /// KF-004 · AC 3 — corps identique (en-tête + lignes dans le même ordre,
    /// comptes actifs et imputables, exercice ouvert) → ni `version`, ni
    /// `updated_at`, ni DELETE+INSERT des lignes, ni audit `journal_entry.updated`.
    #[tokio::test]
    async fn update_no_op_returns_unchanged_entity_no_lines_churn() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(100), dec!(0)), line(a2, dec!(0), dec!(100))],
            ),
        )
        .await
        .unwrap();
        let line_ids_initial: Vec<i64> = created.lines.iter().map(|l| l.id).collect();

        let result = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            identical_payload(company_id, &created),
        )
        .await
        .unwrap();

        assert_eq!(result.entry.version, created.entry.version);
        assert_eq!(result.entry.updated_at, created.entry.updated_at);
        let line_ids_after: Vec<i64> = result.lines.iter().map(|l| l.id).collect();
        assert_eq!(
            line_ids_after, line_ids_initial,
            "no-op : pas de DELETE+INSERT, IDs lignes identiques"
        );
        assert_eq!(updated_audit_count(&pool, created.entry.id).await, 0);
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// KF-004 · AC 5 — exercice clôturé entre la création et un `PUT` identique :
    /// `FiscalYearClosed`, AVANT le no-op (pas de 200 trompeur). Seule cause montée.
    #[tokio::test]
    async fn update_no_op_in_closed_fy_returns_fiscal_year_closed() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(50), dec!(0)), line(a2, dec!(0), dec!(50))],
            ),
        )
        .await
        .unwrap();

        fiscal_years::close(
            &pool,
            crate::entities::Acteur::utilisateur(admin_user_id),
            company_id,
            fy_id,
        )
        .await
        .unwrap();

        let result = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            identical_payload(company_id, &created),
        )
        .await;
        // Nettoyage AVANT l'assertion (base partagée) : `setup` rétablit un
        // exercice ouvert couvrant aujourd'hui (auto-réparation #140).
        setup(&pool).await;
        assert!(
            matches!(result, Err(DbError::FiscalYearClosed)),
            "expected FiscalYearClosed, got {result:?}"
        );
    }

    /// KF-004 · AC 4 — un compte de l'écriture archivé depuis : le `PUT`
    /// identique rend `InactiveOrInvalidAccounts`, pas un no-op (C-15-8-18).
    #[tokio::test]
    async fn update_no_op_with_inactive_account_returns_inactive_error() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(75), dec!(0)), line(a2, dec!(0), dec!(75))],
            ),
        )
        .await
        .unwrap();

        set_active(&pool, a1, false).await;
        let result = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            identical_payload(company_id, &created),
        )
        .await;
        set_active(&pool, a1, true).await; // restaurer AVANT l'assert (base partagée)
        delete_all_by_company(&pool, company_id).await.unwrap();
        assert!(
            matches!(result, Err(DbError::InactiveOrInvalidAccounts)),
            "expected InactiveOrInvalidAccounts, got {result:?}"
        );
    }

    /// AC 4 · C-15-8-18 — jumeau du précédent : un compte rendu non imputable
    /// depuis → le `PUT` identique rend `AccountsNotPostable`, qui le nomme.
    #[tokio::test]
    async fn update_no_op_with_non_postable_account_returns_not_postable() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(75), dec!(0)), line(a2, dec!(0), dec!(75))],
            ),
        )
        .await
        .unwrap();

        set_postable(&pool, a1, false).await;
        let result = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            identical_payload(company_id, &created),
        )
        .await;
        set_postable(&pool, a1, true).await;
        delete_all_by_company(&pool, company_id).await.unwrap();
        let number = account_number(&pool, a1).await;
        match result {
            Err(DbError::AccountsNotPostable(list)) => {
                assert_eq!(list.numbers(), vec![number.as_str()]);
            }
            other => panic!("expected AccountsNotPostable, got {other:?}"),
        }
    }

    /// KF-004 · AC 1 · AC 3 — modifier le seul libellé : `version` + 1, une
    /// entrée `journal_entry.updated` dont `before`/`after` portent les lignes.
    #[tokio::test]
    async fn update_partial_change_bumps_version() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(33), dec!(0)), line(a2, dec!(0), dec!(33))],
            ),
        )
        .await
        .unwrap();

        let mut payload = identical_payload(company_id, &created);
        payload.description = "Description modifiée".into();
        let result = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            payload,
        )
        .await
        .unwrap();
        assert_eq!(result.entry.version, created.entry.version + 1);
        assert_eq!(result.entry.description, "Description modifiée");
        assert_eq!(result.entry.entry_number, created.entry.entry_number);

        let details: serde_json::Value = sqlx::query_scalar(
            "SELECT details_json FROM audit_log WHERE entity_type = 'journal_entry' \
             AND entity_id = ? AND action = 'journal_entry.updated'",
        )
        .bind(created.entry.id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(details["before"]["description"], "Test entry");
        assert_eq!(details["after"]["description"], "Description modifiée");
        assert_eq!(details["before"]["lines"].as_array().unwrap().len(), 2);
        assert_eq!(details["after"]["lines"][0]["accountId"], a1);
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// AC15 (19-2) — un `PUT` qui ne change QUE le projet d'une ligne n'est PAS
    /// un no-op : version bumpée et tag persisté.
    #[tokio::test]
    async fn test_update_project_only_change_is_not_noop() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let p = mk_project(&pool, company_id, "P19-2-NOOP", false).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(10), dec!(0)), line(a2, dec!(0), dec!(10))],
            ),
        )
        .await
        .unwrap();

        let mut payload = identical_payload(company_id, &created);
        payload.lines = vec![
            tagged_line(a1, dec!(10), dec!(0), p),
            line(a2, dec!(0), dec!(10)),
        ];
        let updated = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            payload,
        )
        .await
        .unwrap();

        assert_eq!(
            updated.entry.version,
            created.entry.version + 1,
            "changement de projet ≠ no-op"
        );
        assert_eq!(updated.lines[0].project_id, Some(p));
        assert_eq!(updated.lines[1].project_id, None);
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// AC15/DC2 (19-2) · C-15-8-4 — *grandfathering* des projets : un tag DÉJÀ
    /// présent reste éditable après archivage du projet, un NOUVEAU projet
    /// archivé est refusé.
    #[tokio::test]
    async fn test_update_grandfathers_preexisting_archived_project() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let p = mk_project(&pool, company_id, "P19-2-GRAND", false).await;
        let q = mk_project(&pool, company_id, "P19-2-GRAND-Q", true).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![
                    tagged_line(a1, dec!(10), dec!(0), p),
                    line(a2, dec!(0), dec!(10)),
                ],
            ),
        )
        .await
        .unwrap();

        sqlx::query("UPDATE projects SET archived = TRUE WHERE id = ?")
            .bind(p)
            .execute(&pool)
            .await
            .unwrap();

        // (a) Libellé corrigé en conservant le tag P archivé → OK.
        let mut payload = identical_payload(company_id, &created);
        payload.description = "Libellé corrigé (grandfathering)".to_string();
        let updated = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            payload,
        )
        .await
        .expect("le tag pré-existant archivé doit être toléré à l'édition");
        assert_eq!(updated.lines[0].project_id, Some(p));

        // (b) Un AUTRE projet archivé (Q, jamais tagué ici) → refus.
        let mut payload = identical_payload(company_id, &updated);
        payload.lines[1].project_id = Some(q);
        let err = update(
            &pool,
            company_id,
            updated.entry.id,
            updated.entry.version,
            Acteur::utilisateur(admin_user_id),
            payload,
        )
        .await
        .unwrap_err();
        delete_all_by_company(&pool, company_id).await.unwrap();
        assert!(
            matches!(err, DbError::IllegalStateTransition(_)),
            "nouveau projet archivé doit être refusé, got {err:?}"
        );
    }

    /// Review Pass 1 BH-M1 (19-2) — un tag archivé se DÉPLACE d'une ligne à
    /// l'autre de la même écriture.
    #[tokio::test]
    async fn test_update_moves_archived_tag_between_lines() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2) = two_accounts(&pool, company_id).await;
        let p = mk_project(&pool, company_id, "P19-2-MOVE", false).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![
                    tagged_line(a1, dec!(10), dec!(0), p),
                    line(a2, dec!(0), dec!(10)),
                ],
            ),
        )
        .await
        .unwrap();

        sqlx::query("UPDATE projects SET archived = TRUE WHERE id = ?")
            .bind(p)
            .execute(&pool)
            .await
            .unwrap();

        let mut payload = identical_payload(company_id, &created);
        payload.lines = vec![
            line(a1, dec!(10), dec!(0)),
            tagged_line(a2, dec!(0), dec!(10), p),
        ];
        let updated = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            payload,
        )
        .await
        .expect("déplacer un tag archivé au sein de la même écriture doit passer");
        assert_eq!(updated.lines[0].project_id, None);
        assert_eq!(updated.lines[1].project_id, Some(p));
        delete_all_by_company(&pool, company_id).await.unwrap();
    }

    /// AC 4 · C-15-8-4 — ⛔ **inverse** l'ancien
    /// `test_update_grandfathers_non_postable_by_account` : il n'y a plus
    /// d'exemption par compte. Un compte devenu non imputable APRÈS coup fait
    /// refuser (a) l'édition du seul libellé, (b) l'ajout d'une ligne sur ce
    /// même compte — chacun sous `AccountsNotPostable`, qui le nomme.
    #[tokio::test]
    async fn test_update_refuses_a_line_on_an_account_made_non_postable() {
        let pool = test_pool().await;
        let (company_id, fy_id, admin_user_id, today) = setup(&pool).await;
        let (a1, a2, _a3) = three_accounts(&pool, company_id).await;

        let created = create(
            &pool,
            fy_id,
            Acteur::utilisateur(admin_user_id),
            mk_entry(
                company_id,
                today,
                vec![line(a1, dec!(50), dec!(0)), line(a2, dec!(0), dec!(50))],
            ),
        )
        .await
        .unwrap();

        set_postable(&pool, a1, false).await;

        let mut edit = identical_payload(company_id, &created);
        edit.description = "Édition libellé".to_string();
        let libelle = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            edit,
        )
        .await;

        let mut added = identical_payload(company_id, &created);
        added.lines = vec![
            line(a1, dec!(30), dec!(0)),
            line(a1, dec!(20), dec!(0)),
            line(a2, dec!(0), dec!(50)),
        ];
        let ligne = update(
            &pool,
            company_id,
            created.entry.id,
            created.entry.version,
            Acteur::utilisateur(admin_user_id),
            added,
        )
        .await;

        set_postable(&pool, a1, true).await; // restaurer avant les asserts
        delete_all_by_company(&pool, company_id).await.unwrap();
        let number = account_number(&pool, a1).await;
        for (cas, result) in [("libellé", libelle), ("ligne ajoutée", ligne)] {
            match result {
                Err(DbError::AccountsNotPostable(list)) => {
                    assert_eq!(list.numbers(), vec![number.as_str()], "{cas}");
                }
                other => panic!("{cas} : AccountsNotPostable attendu, obtenu {other:?}"),
            }
        }
    }

    /// Le corps de `reverse_in_tx_inner`, lu dans ce source même : de sa
    /// signature à la première accolade fermante en colonne 0.
    fn corps_de_la_contre_passation(src: &str) -> &str {
        let debut = src
            .find("async fn reverse_in_tx_inner(")
            .expect("signature de reverse_in_tx_inner");
        let fin = src[debut..]
            .find("\n}\n")
            .expect("fin de reverse_in_tx_inner");
        &src[debut..debut + fin]
    }

    /// T-b4 (Story 29-1b, AC12) — **la naissance de la vue ne bouge pas** : dans
    /// le corps de `reverse_in_tx_inner`, la lecture ordinaire de l'exercice
    /// suivant (`find_next_after`) apparaît **une fois**, et **après** l'appel
    /// `reversal_blockers(` — la première lecture ordinaire du chemin sans
    /// autorité. La placer avant ferait naître la vue plus tôt. Tue M-b9.
    ///
    /// ⚠️ Ce que la garde ne voit pas (revue P1, E-4) : elle ne connaît que le
    /// **nom** `find_next_after(`. Une autre lecture ordinaire ajoutée avant le
    /// recensement sous un autre nom (`find_by_id`, un `sqlx::query` direct), ou
    /// placée **dans** une fonction appelée avant lui, lui échappe — c'est à la
    /// revue de code de la voir.
    ///
    /// Cas de contrôle : sur un corps synthétique où la lecture précède le
    /// recensement, le détecteur rend bien l'ordre fautif.
    #[test]
    fn t_b4_la_lecture_de_l_exercice_suivant_suit_le_recensement() {
        fn ordre(corps: &str) -> (usize, Vec<usize>) {
            let recensement = corps
                .find("reversal_blockers(")
                .expect("appel de reversal_blockers");
            let lectures = corps
                .match_indices("find_next_after(")
                .map(|(i, _)| i)
                .collect();
            (recensement, lectures)
        }
        let corps = corps_de_la_contre_passation(include_str!("journal_entries.rs"));
        let (recensement, lectures) = ordre(corps);
        assert_eq!(lectures.len(), 1, "une seule lecture de l'exercice suivant");
        assert!(
            lectures[0] > recensement,
            "la lecture de l'exercice suivant précède `reversal_blockers` : la vue naîtrait plus tôt"
        );

        let synthetique =
            "let n = find_next_after(&mut **tx, c, d); let r = reversal_blockers(tx, c, id);";
        let (recensement, lectures) = ordre(synthetique);
        assert!(
            lectures[0] < recensement,
            "le détecteur voit l'ordre fautif"
        );
    }

    /// Story 37-3a (AC-2) — une ligne en devise **sans provenance** qui
    /// atteindrait l'`INSERT` est un invariant violé, jamais une ligne écrite.
    /// (Le contrôle central qualifie toujours la ligne avant : ce chemin n'est
    /// atteignable que par un appel direct.)
    #[tokio::test]
    async fn insert_lines_refuse_une_ligne_sans_provenance() {
        let pool = test_pool().await;
        let (company_id, fy_id, _, jour) = setup(&pool).await;
        let account_id: i64 =
            sqlx::query_scalar("SELECT id FROM accounts WHERE company_id = ? LIMIT 1")
                .bind(company_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let mut tx = pool.begin().await.unwrap();
        let entry_id = sqlx::query(
            "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
             journal, description) VALUES (?, ?, 987654, ?, 'OD', 'Invariant')",
        )
        .bind(company_id)
        .bind(fy_id)
        .bind(jour)
        .execute(&mut *tx)
        .await
        .unwrap()
        .last_insert_id() as i64;
        let ligne = NewJournalEntryLine {
            account_id,
            debit: dec!(9.12),
            credit: Decimal::ZERO,
            project_id: None,
            foreign: Some(ForeignAmount {
                declared_currency: None,
                amount: dec!(10),
                rate: dec!(0.912),
                source: None,
                rate_derived: false,
            }),
            vat: None,
        };
        let e = insert_lines(&mut tx, entry_id, &[ligne], None)
            .await
            .unwrap_err();
        assert!(matches!(e, DbError::Invariant(_)), "{e:?}");
        let ecrites: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ?")
                .bind(entry_id)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(ecrites, 0, "aucune ligne écrite");
        tx.rollback().await.unwrap();
    }

    /// Story 37-3a (AC-4) — `verifier_provenances` refuse une ligne en devise
    /// sans provenance et accepte une ligne CHF ou qualifiée.
    #[test]
    fn verifier_provenances_refuse_un_none() {
        let ligne =
            |source: Option<crate::entities::RateProvenance>, fx: bool| NewJournalEntryLine {
                account_id: 1,
                debit: dec!(9.12),
                credit: Decimal::ZERO,
                project_id: None,
                foreign: fx.then(|| ForeignAmount {
                    declared_currency: None,
                    amount: dec!(10),
                    rate: dec!(0.912),
                    source,
                    rate_derived: false,
                }),
                vat: None,
            };
        use crate::entities::RateProvenance as P;
        assert!(journal_entry_fx::verifier_provenances(&[ligne(None, false)]).is_ok());
        assert!(journal_entry_fx::verifier_provenances(&[ligne(Some(P::Afc), true)]).is_ok());
        assert!(matches!(
            journal_entry_fx::verifier_provenances(&[ligne(None, true)]),
            Err(DbError::Invariant(_))
        ));
    }
}
