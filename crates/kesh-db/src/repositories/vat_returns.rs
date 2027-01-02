//! Repository `vat_returns` — les décomptes de TVA déposés, leurs lignes
//! comptées et leurs pièces (Story 84-1, Epic 84 « TVA-4 »).
//!
//! **Multi-tenant** : toutes les fonctions exigent `company_id`. Une ligne d'une
//! autre société est **indiscernable** d'une ligne absente (`NotFound` / `None` ;
//! la route rend `404 VAT_RETURN_NOT_FOUND`, C-0-10).
//!
//! **Refus de règle** : [`DbError::VatReturnRefused`] portant un
//! [`RefusDecompte`] typé (C-1-17) ; une version périmée rend
//! [`DbError::OptimisticLockConflict`].
//!
//! **Horloge** : aucun horodatage d'une transition ne vient du serveur SQL ;
//! `created_at`, `filed_at` et `reopened_at` sont passés par l'appelant
//! (horloge injectable de l'API). `updated_at` reste celui du serveur
//! (technique).
//!
//! # Ordre unique des verrous (C-0-8, précisé par C-0-13)
//!
//! Pris **par le dépôt lui-même** (prendre deux fois la sentinelle dans une
//! transaction est sans effet) :
//!
//! 1. ligne `companies` de la société, `FOR UPDATE` (sentinelle,
//!    `bank_accounts::acquire_company_sentinel_lock`) ;
//! 2. ligne `vat_years (company_id, year)`, `FOR UPDATE` ;
//! 3. **dépôt seulement** : les exercices qui chevauchent
//!    `[period_start, period_end]`, `FOR UPDATE`, par `start_date` croissant —
//!    **avant** `vat_returns` : un écrivain du journal tient l'exercice puis lit
//!    `vat_returns` en partagé ;
//! 4. **toutes** les versions `vat_returns (company_id, year, period)`,
//!    `FOR UPDATE` — pour le dépôt d'une concordance `annual`, toutes les
//!    versions de l'année (C-0-16) ;
//! 5. **dépôt seulement** : les écritures comptées (`journal_entries`,
//!    `FOR UPDATE`, par `id` croissant, par paquets bornés).
//!
//! **Rang 4 bis — la ligne `vat_instalments`** (Story 87-5a,
//! [`super::vat_instalments`]) : après les versions `vat_returns`. Deux
//! règles : (i) un geste qui tient des versions `vat_returns` (rang 4) ne prend
//! **jamais** de verrou sur `vat_instalments` — il lit les acomptes sans
//! verrou (`vat_instalments::totals_by_year`) ; (ii) les gestes qui
//! verrouillent un acompte (`POST`, `PUT`, `DELETE` : sentinelle puis ligne ;
//! acceptation du rapprochement : sentinelle, exercice, ligne — le rang 2 est
//! sauté ; annulation : exercice puis ligne) ne prennent aucun verrou exclusif
//! sur une version `vat_returns` **après** la ligne d'acompte. Deux lectures de
//! `vat_returns` y restent : la lecture partagée du gel que font
//! `journal_entries::create_in_tx` et `reverse_in_tx` (rang 4, partagée, sur
//! des lignes d'une autre nature que celles que (i) interdit), et, à
//! l'annulation, la recherche verrouillante de
//! `vat_liabilities::find_by_payment_entry`, qui parcourt les sortes dans
//! l'ordre (`vat_returns`, rang 4, **puis** `vat_instalments`, rang 4 bis) —
//! ordre 3 → 4 → 4 bis, jamais l'inverse.
//!
//! Un geste saute les rangs qui ne le concernent pas, il ne les inverse jamais.
//! **Aucune lecture consistante (sans verrou) avant la fin des verrous** : sous
//! REPEATABLE READ, la vue de la transaction naît à la première lecture sans
//! verrou. Les fonctions qui reçoivent un `id` localisent la période par une
//! lecture **verrouillante** (`LOCK IN SHARE MODE`) de la ligne, juste après la
//! sentinelle ; les lignes du brouillon qui désignent les écritures à verrouiller
//! se lisent aussi en `LOCK IN SHARE MODE`. Les cycles restants avec les
//! écrivains du journal sont détectés par InnoDB (1213) : toute route qui appelle
//! une fonction de statut s'enveloppe de `retry_on_deadlock`.
//!
//! # Inventaire clos des écritures d'une ligne non brouillon (C-1-18)
//!
//! « Un décompte déposé ne se réécrit jamais » : aucune fonction ne modifie, sur
//! une ligne `filed`, `reopened` ou `superseded`, ni l'instantané (`figures`,
//! `rounding_5ct`, `method`, `periodicity`, `consideration`, lignes), ni la
//! période (`year`, `period`, bornes), ni le dépôt (`kind`, `revision`,
//! `supersedes_id`, `filed_at`, `filed_by`, `xml_sha256`, `created_*`), ni la
//! réouverture une fois posée, **tant que la version n'est pas rouverte de
//! nouveau** (seule [`mark_reopened_in_tx`] la remplace, sur une version `filed`
//! regelée par une concordance ; l'instant et le motif remplacés sont consignés à
//! l'audit `vat_return.reopened` par 84-4a : la ligne ne les garde plus).
//! **Seules** écritures admises après le dépôt :
//!
//! - les trois transitions `filed → reopened` ([`mark_reopened_in_tx`]),
//!   `reopened → superseded` ([`mark_filed_in_tx`] du rectificatif) et
//!   `reopened → filed` au dépôt d'une concordance annuelle
//!   ([`mark_reopened_refiled_in_tx`], C-0-16) — colonnes de statut, de
//!   réouverture (posées par la première, laissées telles par la troisième) et
//!   `version` ;
//! - `settlement_entry_id` (et `version`), écrite par **deux** fonctions de la
//!   Story tva4b-1 seulement : [`mark_settled_in_tx`] (la comptabilisation d'un
//!   décompte `filed` qui n'en porte pas) et [`clear_settlement_in_tx`]
//!   (l'annulation, sur un décompte non payé) ;
//! - `rf_reference` et `amount_due` (et `version`) : [`set_payment_in_tx`]
//!   seule (Story tva4b-3), sur un décompte non brouillon dont le paiement
//!   n'est pas rapproché (`payment_entry_id IS NULL`) ;
//! - `payment_entry_id` (et `version`), écrite hors de ce module par **deux**
//!   fonctions de la Story tva4b-4 seulement :
//!   [`super::vat_liabilities::mark_paid_in_tx`] (l'acceptation d'une
//!   proposition de rapprochement `vat_liability`, sur un décompte non
//!   brouillon non payé) et [`super::vat_liabilities::clear_payment_in_tx`]
//!   (l'annulation de ce rapprochement, gardée par l'écriture qu'elle retire).
//!
//! Toute fonction neuve qui écrit `vat_returns` s'inscrit à cet inventaire.
//! Aucune ligne de `vat_return_lines` d'un non-brouillon ne s'écrit ni ne se
//! supprime ; `vat_return_documents` ne se supprime jamais ;
//! `vat_return_settlement_cancellations` (l'historique des comptabilisations
//! annulées, tva4b-1) ne s'écrit que par insertion
//! ([`insert_settlement_cancellation_in_tx`]), jamais ne se met à jour ni ne se
//! supprime.
//!
//! # Lectures du gel
//!
//! Écrites par la Story 84-2 dans ce module (C-1-19, C-2-17), sur les index
//! `idx_vat_returns_company_status_period` et `idx_vat_return_lines_*` de la
//! migration ; le statut se lie par [`VatReturnStatus::as_str`], jamais par un
//! littéral. Seul `filed` gèle : [`filed_freeze_facts_in_tx`] (faits des
//! écrivains, du geste « attributs de ligne » et de l'écran) et
//! [`counted_line_in_rate_range_in_tx`] (les taux figés).

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::freezes::{FiledVatReturn, ReopenedVatPeriod, ordre_des_decomptes};
use kesh_core::accounting::vat_concordance::ReferenceDeDecompte;
use kesh_core::accounting::vat_returns::{
    DemandeCreation, InstantaneDecompte, LigneInstantanee, RefusDecompte, VatReturnKind,
    VatReturnStatus, VersionExistante, VersionRemplacee, controler_creation, controler_reouverture,
};
use sqlx::{Acquire, MySql, MySqlConnection, QueryBuilder, Transaction};

use crate::entities::vat_return::{
    VatReturnDocumentRecord, VatReturnLineRecord, VatReturnRecord,
    VatReturnSettlementCancellationRecord,
};
use crate::errors::{DbError, map_db_error};
use crate::repositories::bank_accounts::acquire_company_sentinel_lock;
pub use crate::repositories::journal_entries::Lecture;

/// Les colonnes lues d'un décompte (`current_slot` n'est pas lue) — partagées
/// avec [`super::vat_liabilities`] (Story tva4b-4).
pub(crate) const COLONNES: &str = "id, company_id, year, period, period_start, period_end, kind, revision, \
     status, method, periodicity, consideration, CAST(figures AS CHAR) AS figures_json, \
     rounding_5ct, xml_sha256, rf_reference, amount_due, filed_at, filed_by, supersedes_id, \
     settlement_entry_id, payment_entry_id, reopened_at, reopened_by, reopen_reason, version, \
     created_at, \
     created_by, updated_at";

/// Les colonnes lues d'une ligne comptée.
const COLONNES_LIGNES: &str = "id, vat_return_id, company_id, journal_entry_id, \
     journal_entry_line_id, entry_number, entry_date, account_id, account_number, vat_code_id, \
     vat_code, rate_category, vat_role, line_amount, form_box, rate, amount, base_amount";

/// Les colonnes lues d'une pièce (partagées avec
/// [`super::vat_return_documents`], Story 84-6a).
pub(crate) const COLONNES_PIECES: &str = "id, vat_return_id, company_id, kind, storage_path, \
     original_filename, mime_type, size_bytes, sha256, uploaded_at, uploaded_by";

/// Taille des paquets d'insertion et de verrouillage.
const PAQUET: usize = 500;

fn refus(r: RefusDecompte) -> DbError {
    DbError::VatReturnRefused(r)
}

/// La période d'un décompte, localisée par une lecture verrouillante.
struct Localisation {
    year: i16,
    period: i16,
    period_start: NaiveDate,
    period_end: NaiveDate,
    kind: String,
}

/// Rang 1 puis localisation de la ligne `id` (`LOCK IN SHARE MODE`, qui ne crée
/// pas de vue) ; `NotFound` pour un `id` absent ou d'une autre société.
async fn sentinelle_et_localisation(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<Localisation, DbError> {
    acquire_company_sentinel_lock(tx, company_id).await?;
    let ligne: Option<(i16, i16, NaiveDate, NaiveDate, String)> = sqlx::query_as(
        "SELECT year, period, period_start, period_end, kind FROM vat_returns \
         WHERE id = ? AND company_id = ? LOCK IN SHARE MODE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let (year, period, period_start, period_end, kind) = ligne.ok_or(DbError::NotFound)?;
    Ok(Localisation {
        year,
        period,
        period_start,
        period_end,
        kind,
    })
}

/// Le rang 3 de l'ordre des verrous : les exercices de la société qui
/// chevauchent `[du, au]`, `FOR UPDATE`, par `start_date` croissant (Story
/// tva4b-4, AC-8.3, C-4-17 : extrait de [`verrouiller_rangs_2_a_4`], qui
/// l'appelle quand `exercices` est posé, sans changement de la requête).
///
/// **Précondition** (que la visibilité publique n'impose plus) : l'appelant a
/// pris les rangs 1 et 2 de l'ordre des verrous, ou les saute, et **n'a pris
/// aucun rang 4** (aucune ligne `vat_returns`) — l'appeler après une ligne
/// `vat_returns` inverserait l'ordre. Interface de l'Epic 87 (acompte : rang 3
/// sans le rang 4 de l'année).
pub async fn verrouiller_exercices_du_paiement(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    du: NaiveDate,
    au: NaiveDate,
) -> Result<(), DbError> {
    let _: Vec<(i64,)> = sqlx::query_as(
        "SELECT id FROM fiscal_years WHERE company_id = ? AND start_date <= ? \
         AND end_date >= ? ORDER BY start_date FOR UPDATE",
    )
    .bind(company_id)
    .bind(au)
    .bind(du)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    Ok(())
}

/// Les rangs 2, 3 (si `exercices`) et 4 de l'ordre des verrous ; le rang 1 est
/// déjà pris. Rend les versions verrouillées : celles de la période, ou de
/// l'année entière si `period` vaut `None`. **Seul** endroit où ces rangs se
/// posent (DRY).
async fn verrouiller_rangs_2_a_4(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i16,
    period: Option<i16>,
    exercices: Option<(NaiveDate, NaiveDate)>,
) -> Result<Vec<VatReturnRecord>, DbError> {
    // Rang 2 — l'année de TVA (aucune ligne : verrou d'intervalle, sans effet).
    let _: Vec<(i64,)> =
        sqlx::query_as("SELECT id FROM vat_years WHERE company_id = ? AND year = ? FOR UPDATE")
            .bind(company_id)
            .bind(year)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    // Rang 3 — les exercices qui chevauchent la période (dépôt seulement).
    if let Some((du, au)) = exercices {
        verrouiller_exercices_du_paiement(tx, company_id, du, au).await?;
    }
    // Rang 4 — les versions de la période (ou de l'année).
    let versions = match period {
        Some(p) => {
            sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
                "SELECT {COLONNES} FROM vat_returns \
                 WHERE company_id = ? AND year = ? AND period = ? FOR UPDATE"
            )))
            .bind(company_id)
            .bind(year)
            .bind(p)
            .fetch_all(&mut **tx)
            .await
        }
        None => {
            sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
                "SELECT {COLONNES} FROM vat_returns \
                 WHERE company_id = ? AND year = ? FOR UPDATE"
            )))
            .bind(company_id)
            .bind(year)
            .fetch_all(&mut **tx)
            .await
        }
    }
    .map_err(map_db_error)?;
    Ok(versions)
}

/// Verrouille un décompte et les versions de sa période (rangs 1, 2 et 4) et
/// rend la ligne `id` verrouillée. Prend **elle-même** la sentinelle : les
/// appelants (84-6a, routes de contrôle de version) ne l'appellent pas
/// séparément. `NotFound` pour un `id` absent ou d'une autre société (la
/// sentinelle prise, rien d'autre).
pub async fn lock_for_update_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<VatReturnRecord, DbError> {
    let loc = sentinelle_et_localisation(tx, company_id, id).await?;
    let versions =
        verrouiller_rangs_2_a_4(tx, company_id, loc.year, Some(loc.period), None).await?;
    versions
        .into_iter()
        .find(|v| v.id == id)
        .ok_or(DbError::NotFound)
}

/// Lit une ligne `id` de la société, `FOR UPDATE`.
async fn relire_pour_maj(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
) -> Result<VatReturnRecord, DbError> {
    sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE id = ? AND company_id = ? FOR UPDATE"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_db_error)?
    .ok_or(DbError::NotFound)
}

fn version_existante(v: &VatReturnRecord) -> Result<VersionExistante, DbError> {
    Ok(VersionExistante {
        id: v.id,
        status: v.status()?,
        revision: v.revision,
    })
}

fn periode_u32(v: &VatReturnRecord) -> Result<u32, DbError> {
    u32::try_from(v.period)
        .map_err(|_| DbError::Invariant(format!("vat_returns {} : période {}", v.id, v.period)))
}

/// Crée un brouillon et ses lignes comptées (rangs 1, 2 et 4 ; année et
/// période **tirées de l'instantané**). Une version remplacée d'une autre
/// société ou d'une autre période rend `NotFound` (seules les versions
/// verrouillées de la période sont lues). Les règles de création sont celles de
/// [`controler_creation`] ; l'unicité partielle reste une défense
/// (`UniqueConstraintViolation`, inatteignable sous la sentinelle). Période,
/// bornes, réglages et arrondi viennent de l'instantané, jamais d'un second
/// argument ; `created_at` vient de l'appelant.
#[allow(clippy::too_many_arguments)]
pub async fn create_draft_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    user_id: i64,
    created_at: NaiveDateTime,
    kind: VatReturnKind,
    supersedes_id: Option<i64>,
    instantane: &InstantaneDecompte,
    lignes: &[LigneInstantanee],
) -> Result<VatReturnRecord, DbError> {
    let p = &instantane.period;
    p.controler_coherence()
        .map_err(|e| DbError::Invariant(e.to_string()))?;
    let year = i16::try_from(p.year)
        .map_err(|_| DbError::Invariant(format!("année hors de SMALLINT : {}", p.year)))?;
    let period = i16::try_from(p.number)
        .map_err(|_| DbError::Invariant(format!("période hors de SMALLINT : {}", p.number)))?;
    acquire_company_sentinel_lock(tx, company_id).await?;
    let versions = verrouiller_rangs_2_a_4(tx, company_id, year, Some(period), None).await?;
    let remplacee = match supersedes_id {
        None => None,
        Some(sid) => {
            let v = versions
                .iter()
                .find(|v| v.id == sid)
                .ok_or(DbError::NotFound)?;
            Some(VersionRemplacee {
                id: v.id,
                status: v.status()?,
                kind: v.kind()?,
                year: i32::from(v.year),
                period: periode_u32(v)?,
                revision: v.revision,
            })
        }
    };
    let existants = versions
        .iter()
        .map(version_existante)
        .collect::<Result<Vec<_>, _>>()?;
    let revision = controler_creation(
        &DemandeCreation {
            kind,
            year: p.year,
            period: p.number,
            remplacee,
        },
        &existants,
    )
    .map_err(refus)?;
    let resultat = sqlx::query(
        "INSERT INTO vat_returns (company_id, year, period, period_start, period_end, kind, \
         revision, status, method, periodicity, consideration, figures, rounding_5ct, \
         supersedes_id, created_at, created_by) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(company_id)
    .bind(year)
    .bind(period)
    .bind(p.calendar_from)
    .bind(p.calendar_till)
    .bind(kind.as_str())
    .bind(revision)
    .bind(VatReturnStatus::Draft.as_str())
    .bind(instantane.method.as_str())
    .bind(p.periodicity.as_str())
    .bind(instantane.consideration.as_str())
    .bind(instantane.vers_json())
    .bind(instantane.round_payable_to_5ct)
    .bind(supersedes_id)
    .bind(created_at)
    .bind(user_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    let id = i64::try_from(resultat.last_insert_id())
        .map_err(|_| DbError::Invariant("identifiant de décompte hors de i64".into()))?;
    for paquet in lignes.chunks(PAQUET) {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "INSERT INTO vat_return_lines (vat_return_id, company_id, journal_entry_id, \
             journal_entry_line_id, entry_number, entry_date, account_id, account_number, \
             vat_code_id, vat_code, rate_category, vat_role, line_amount, form_box, rate, \
             amount, base_amount) ",
        );
        qb.push_values(paquet, |mut b, l| {
            b.push_bind(id)
                .push_bind(company_id)
                .push_bind(l.journal_entry_id)
                .push_bind(l.journal_entry_line_id)
                .push_bind(l.entry_number)
                .push_bind(l.entry_date)
                .push_bind(l.account_id)
                .push_bind(l.account_number.clone())
                .push_bind(l.vat_code_id)
                .push_bind(l.vat_code.clone())
                .push_bind(l.rate_category.clone())
                .push_bind(l.vat_role.as_str())
                .push_bind(l.line_amount)
                .push_bind(l.form_box.map(i32::from))
                .push_bind(l.rate)
                .push_bind(l.amount)
                .push_bind(l.base_amount);
        });
        qb.build().execute(&mut **tx).await.map_err(map_db_error)?;
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Supprime un brouillon et ses lignes (`lock_for_update_in_tx` d'abord). Un
/// non-brouillon rend [`RefusDecompte::Immuable`] ; une version périmée,
/// `OptimisticLockConflict`. Les lignes sont supprimées **avant** la ligne (FK
/// `RESTRICT`, C-1-9) ; un brouillon qui porte une pièce est refusé par la FK
/// (`ForeignKeyViolation`). Rend le brouillon supprimé, tel que lu sous verrou
/// (l'audit de l'appelant le lit sans second verrou, Story 84-3a, revue P1 L6).
pub async fn delete_draft_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<VatReturnRecord, DbError> {
    let v = lock_for_update_in_tx(tx, company_id, id).await?;
    let status = v.status()?;
    if !status.est_supprimable() {
        return Err(refus(RefusDecompte::Immuable { status }));
    }
    if v.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    sqlx::query("DELETE FROM vat_return_lines WHERE vat_return_id = ? AND company_id = ?")
        .bind(id)
        .bind(company_id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    let r = sqlx::query("DELETE FROM vat_returns WHERE id = ? AND company_id = ? AND status = ?")
        .bind(id)
        .bind(company_id)
        .bind(VatReturnStatus::Draft.as_str())
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::Invariant(format!(
            "vat_returns {id} : brouillon verrouillé non supprimé"
        )));
    }
    Ok(v)
}

/// Verrouille un brouillon pour son dépôt : rangs 1 à 5 (sentinelle,
/// `vat_years`, **exercices qui chevauchent la période**, versions de la période
/// — de l'année entière pour un `annual`, C-0-16 —, puis écritures comptées).
/// Contrôle le statut `draft` ([`RefusDecompte::DejaDepose`] sur l'id visé sinon)
/// et la version.
///
/// **Toutes ses lectures sont verrouillantes** : l'appelant (84-3a) l'appelle
/// avant toute lecture ordinaire de la transaction, puis recalcule le formulaire
/// sur la même transaction — une création codée concurrente, qui tient
/// l'exercice de sa date, est soit commitée avant (vue par le recalcul), soit
/// après (elle lit alors `filed` et refuse, 84-2).
pub async fn lock_for_filing_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
) -> Result<VatReturnRecord, DbError> {
    let loc = sentinelle_et_localisation(tx, company_id, id).await?;
    let annuel = loc.kind == VatReturnKind::Annual.as_str();
    let versions = verrouiller_rangs_2_a_4(
        tx,
        company_id,
        loc.year,
        (!annuel).then_some(loc.period),
        Some((loc.period_start, loc.period_end)),
    )
    .await?;
    let v = versions
        .into_iter()
        .find(|v| v.id == id)
        .ok_or(DbError::NotFound)?;
    let status = v.status()?;
    if status != VatReturnStatus::Draft {
        return Err(refus(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status,
            revision: v.revision,
        }));
    }
    if v.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    // Rang 5 — les écritures comptées : lignes du brouillon lues en partagé,
    // puis écritures verrouillées par `id` croissant, par paquets.
    let mut ecritures: Vec<i64> = sqlx::query_scalar(
        "SELECT journal_entry_id FROM vat_return_lines \
         WHERE vat_return_id = ? AND company_id = ? ORDER BY journal_entry_id \
         LOCK IN SHARE MODE",
    )
    .bind(id)
    .bind(company_id)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    ecritures.dedup();
    for paquet in ecritures.chunks(PAQUET) {
        let mut qb: QueryBuilder<MySql> =
            QueryBuilder::new("SELECT id FROM journal_entries WHERE company_id = ");
        qb.push_bind(company_id).push(" AND id IN (");
        let mut sep = qb.separated(", ");
        for e in paquet {
            sep.push_bind(*e);
        }
        qb.push(") ORDER BY id FOR UPDATE");
        let _: Vec<(i64,)> = qb
            .build_query_as()
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?;
    }
    Ok(v)
}

/// Pose le dépôt d'un brouillon (`Draft → Filed`), à appeler après
/// [`lock_for_filing_in_tx`] dans la même transaction, **sans s'y fier** : la
/// ligne est relue `FOR UPDATE` et le statut ne change que par un
/// `UPDATE … WHERE status = 'draft'` vérifié — un appel rejoué rend
/// [`RefusDecompte::DejaDepose`], jamais un second dépôt. Pour un rectificatif,
/// la version remplacée passe **d'abord** `Reopened → Superseded` (même année et
/// période ; [`RefusDecompte::NonCorrigeable`] sinon), **puis** le brouillon
/// `Filed` : l'ordre tient l'unicité partielle. `filed_at` vient de l'appelant.
pub async fn mark_filed_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    user_id: i64,
    filed_at: NaiveDateTime,
    xml_sha256: Option<&str>,
) -> Result<VatReturnRecord, DbError> {
    let v = relire_pour_maj(tx, company_id, id).await?;
    let status = v.status()?;
    if status != VatReturnStatus::Draft || !status.peut_passer_a(VatReturnStatus::Filed) {
        return Err(refus(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status,
            revision: v.revision,
        }));
    }
    if let Some(sid) = v.supersedes_id {
        let ancienne = relire_pour_maj(tx, company_id, sid).await?;
        let st = ancienne.status()?;
        if !st.peut_passer_a(VatReturnStatus::Superseded)
            || ancienne.year != v.year
            || ancienne.period != v.period
        {
            return Err(refus(RefusDecompte::NonCorrigeable {
                status: Some(st),
                kind: Some(ancienne.kind()?),
                revision: Some(ancienne.revision),
            }));
        }
        let r = sqlx::query(
            "UPDATE vat_returns SET status = ?, version = version + 1 \
             WHERE id = ? AND company_id = ? AND status = ?",
        )
        .bind(VatReturnStatus::Superseded.as_str())
        .bind(sid)
        .bind(company_id)
        .bind(VatReturnStatus::Reopened.as_str())
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
        if r.rows_affected() != 1 {
            return Err(DbError::Invariant(format!(
                "vat_returns {sid} : version rouverte verrouillée non remplacée"
            )));
        }
    }
    let r = sqlx::query(
        "UPDATE vat_returns SET status = ?, filed_at = ?, filed_by = ?, xml_sha256 = ?, \
         version = version + 1 WHERE id = ? AND company_id = ? AND status = ?",
    )
    .bind(VatReturnStatus::Filed.as_str())
    .bind(filed_at)
    .bind(user_id)
    .bind(xml_sha256)
    .bind(id)
    .bind(company_id)
    .bind(VatReturnStatus::Draft.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(refus(RefusDecompte::DejaDepose {
            existing_id: v.id,
            status,
            revision: v.revision,
        }));
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Rouvre un décompte déposé (`Filed → Reopened`, `lock_for_update_in_tx`
/// d'abord) : [`controler_reouverture`] (un `filed` de genre `initial` ou
/// `correction` seulement), version, motif non blanc
/// ([`RefusDecompte::MotifRequis`] sinon ; la route le refuse avant en `400`).
/// `reopened_at` vient de l'appelant. Sur une version `filed` **regelée par une
/// concordance** (C-0-16, C-0-12), elle **remplace** les trois colonnes de
/// réouverture que la regel avait laissées ; la première réouverture reste à
/// l'audit (84-4a). Le rôle Administrateur est contrôlé par la route.
#[allow(clippy::too_many_arguments)]
pub async fn mark_reopened_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
    user_id: i64,
    reopened_at: NaiveDateTime,
    reason: &str,
) -> Result<VatReturnRecord, DbError> {
    let v = lock_for_update_in_tx(tx, company_id, id).await?;
    let status = v.status()?;
    controler_reouverture(status, v.kind()?).map_err(refus)?;
    if v.version != expected_version {
        return Err(DbError::OptimisticLockConflict);
    }
    if reason.trim().is_empty() {
        return Err(refus(RefusDecompte::MotifRequis));
    }
    let r = sqlx::query(
        "UPDATE vat_returns SET status = ?, reopened_at = ?, reopened_by = ?, \
         reopen_reason = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = ? AND version = ?",
    )
    .bind(VatReturnStatus::Reopened.as_str())
    .bind(reopened_at)
    .bind(user_id)
    .bind(reason)
    .bind(id)
    .bind(company_id)
    .bind(VatReturnStatus::Filed.as_str())
    .bind(expected_version)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Regèle les versions encore rouvertes d'une année au dépôt de sa concordance
/// annuelle (`Reopened → Filed`, C-0-16). Appelée par 84-5 seule, **après**
/// [`lock_for_filing_in_tx`] du décompte `annual` (dont le rang 4 a verrouillé
/// toutes les versions de l'année) et [`mark_filed_in_tx`], dans la même
/// transaction, **sans verrou neuf**.
///
/// `annual_id` est relu `FOR UPDATE` : absent ou d'une autre société →
/// `NotFound` ; genre autre qu'`annual` ou autre année →
/// [`RefusDecompte::GenreIncompatible`] ; concordance non déposée →
/// [`RefusDecompte::Immuable`]. Les colonnes de réouverture et de dépôt restent
/// inchangées (historique ; borne `reopened_at > filed_at` du gel, 84-2). Rend
/// les versions regelées, relues après l'`UPDATE` (vide si aucune).
pub async fn mark_reopened_refiled_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    year: i32,
    annual_id: i64,
) -> Result<Vec<VatReturnRecord>, DbError> {
    let annuel = relire_pour_maj(tx, company_id, annual_id).await?;
    if annuel.kind()? != VatReturnKind::Annual || i32::from(annuel.year) != year {
        return Err(refus(RefusDecompte::GenreIncompatible));
    }
    let status = annuel.status()?;
    if status != VatReturnStatus::Filed {
        return Err(refus(RefusDecompte::Immuable { status }));
    }
    // Les identifiants AVANT l'UPDATE, qui ôte le statut qui les désigne.
    let ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM vat_returns WHERE company_id = ? AND year = ? AND period >= 1 \
         AND status = ? ORDER BY period, id FOR UPDATE",
    )
    .bind(company_id)
    .bind(year)
    .bind(VatReturnStatus::Reopened.as_str())
    .fetch_all(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    debug_assert!(VatReturnStatus::Reopened.peut_passer_a(VatReturnStatus::Filed));
    let r = sqlx::query(
        "UPDATE vat_returns SET status = ?, version = version + 1 \
         WHERE company_id = ? AND year = ? AND period >= 1 AND status = ?",
    )
    .bind(VatReturnStatus::Filed.as_str())
    .bind(company_id)
    .bind(year)
    .bind(VatReturnStatus::Reopened.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != ids.len() as u64 {
        return Err(DbError::Invariant(format!(
            "regel de l'année {year} : {} versions lues, {} regelées",
            ids.len(),
            r.rows_affected()
        )));
    }
    let mut regelees = Vec::with_capacity(ids.len());
    for id in ids {
        regelees.push(relire_pour_maj(tx, company_id, id).await?);
    }
    Ok(regelees)
}

// ---------------------------------------------------------------------------
// Story tva4b-1 — l'écriture de décompte (comptabiliser, annuler)
// ---------------------------------------------------------------------------

/// Verrouille un décompte pour sa comptabilisation ou son annulation (AC-14) :
/// rang 1 (sentinelle et localisation), rang 2 (`vat_years`), rang 3
/// **l'exercice qui couvre `date`** (sauté sans date : aucune écriture ne
/// pourra alors s'écrire, le refus est certain), rang 4 toutes les versions de
/// la période. Rend la version `id` et toutes les versions verrouillées (elle
/// comprise). Le rang 5 (les écritures) est pris par la création ou la
/// contre-passation, qui reprennent l'exercice déjà tenu. `NotFound` pour un
/// `id` absent ou d'une autre société.
pub async fn lock_for_settlement_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    date: Option<NaiveDate>,
) -> Result<(VatReturnRecord, Vec<VatReturnRecord>), DbError> {
    let loc = sentinelle_et_localisation(tx, company_id, id).await?;
    let versions = verrouiller_rangs_2_a_4(
        tx,
        company_id,
        loc.year,
        Some(loc.period),
        date.map(|d| (d, d)),
    )
    .await?;
    let v = versions
        .iter()
        .find(|v| v.id == id)
        .cloned()
        .ok_or(DbError::NotFound)?;
    Ok((v, versions))
}

/// Verrouille un décompte pour son **paiement** proposé au rapprochement
/// (Story tva4b-4, AC-8.3) : rang 1 (sentinelle et localisation), rang 2
/// (`vat_years`), rang 3 **l'exercice qui couvre la date du paiement**
/// ([`verrouiller_exercices_du_paiement`]), rang 4 toutes les versions de la
/// période. **Toutes ses lectures sont verrouillantes** : le lot du
/// rapprochement a déjà ouvert sa vue, une lecture ordinaire y lirait un état
/// périmé. Rend la version `id` verrouillée ; `NotFound` pour un `id` absent
/// ou d'une autre société. L'écriture de paiement créée ensuite reprend
/// l'exercice déjà tenu.
pub async fn lock_for_payment_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    payment_date: NaiveDate,
) -> Result<VatReturnRecord, DbError> {
    let loc = sentinelle_et_localisation(tx, company_id, id).await?;
    let versions = verrouiller_rangs_2_a_4(
        tx,
        company_id,
        loc.year,
        Some(loc.period),
        Some((payment_date, payment_date)),
    )
    .await?;
    versions
        .into_iter()
        .find(|v| v.id == id)
        .ok_or(DbError::NotFound)
}

/// Pose l'écriture de décompte d'un décompte déposé (AC-15) : **seule**
/// écriture de `settlement_entry_id` vers une écriture, gardée par
/// `settlement_entry_id IS NULL AND status = 'filed'`. Les refus d'état sont
/// rendus par l'appelant, sous verrou, avant l'appel ; une garde qui ne tient
/// plus ici rend [`DbError::OptimisticLockConflict`] (ligne changée), jamais
/// une seconde comptabilisation. `version` + 1. Rend la ligne relue.
pub async fn mark_settled_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    entry_id: i64,
) -> Result<VatReturnRecord, DbError> {
    let r = sqlx::query(
        "UPDATE vat_returns SET settlement_entry_id = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND settlement_entry_id IS NULL AND status = ?",
    )
    .bind(entry_id)
    .bind(id)
    .bind(company_id)
    .bind(VatReturnStatus::Filed.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Retire l'écriture de décompte d'un décompte, à son annulation (AC-15) :
/// **seule** écriture qui remet `settlement_entry_id` à `NULL`, gardée par
/// `settlement_entry_id = entry_id AND payment_entry_id IS NULL` (un décompte
/// payé ne se décomptabilise pas). Une garde qui ne tient plus rend
/// [`DbError::OptimisticLockConflict`]. `version` + 1. Rend la ligne relue.
pub async fn clear_settlement_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    entry_id: i64,
) -> Result<VatReturnRecord, DbError> {
    let r = sqlx::query(
        "UPDATE vat_returns SET settlement_entry_id = NULL, version = version + 1 \
         WHERE id = ? AND company_id = ? AND settlement_entry_id = ? \
         AND payment_entry_id IS NULL",
    )
    .bind(id)
    .bind(company_id)
    .bind(entry_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Story tva4b-6 (AC-8, C-6-1) — le décompte de la société dont l'écriture
/// `entry_id` est l'**écriture de décompte** (`settlement_entry_id`), ou `None` :
/// écriture ordinaire, comptabilisation annulée (`settlement_entry_id` remis à
/// `NULL`), ou écriture d'une autre société. Lecture ordinaire (aucun verrou),
/// **une** requête sur l'index `uq_vat_returns_settlement_entry`, filtrée par
/// `company_id` **et** `settlement_entry_id`. La référence est celle de la
/// concordance ([`super::vat_concordance::ReferenceDeDecompteBrute`]) : un seul
/// type, une seule conversion.
pub async fn find_settlement_ref_of_entry<'e, E>(
    executor: E,
    company_id: i64,
    entry_id: i64,
) -> Result<Option<ReferenceDeDecompte>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let sql = format!(
        "SELECT {} FROM vat_returns vr WHERE vr.company_id = ? AND vr.settlement_entry_id = ?",
        super::vat_concordance::COLONNES_DE_LA_REFERENCE
    );
    let ligne = sqlx::query_as::<_, super::vat_concordance::ReferenceDeDecompteBrute>(
        sqlx::AssertSqlSafe(sql.as_str()),
    )
    .bind(company_id)
    .bind(entry_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)?;
    ligne.map(|l| l.lue()).transpose()
}

/// Story tva4b-6 (revue de code P1, M1) — le rôle d'une écriture dans la
/// **paire** d'une comptabilisation annulée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleDansLaPaire {
    /// L'écriture de décompte annulée (`journal_entry_id` de l'historique).
    Annulee,
    /// Sa contre-passation (`reversal_entry_id` de l'historique).
    ContrePassation,
}

/// Story tva4b-6 (revue de code P1, M1) — le décompte dont une écriture est
/// l'écriture de décompte annulée ou sa contre-passation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaireDeDecompteAnnulee {
    pub vat_return_id: i64,
    pub role: RoleDansLaPaire,
}

/// Story tva4b-6 (revue de code P1, M1) — le décompte de TVA dont `entry_id`
/// est l'écriture de décompte **annulée** ou sa **contre-passation**, lu dans
/// l'historique des annulations (`vat_return_settlement_cancellations`, deux
/// `UNIQUE`), filtré par `company_id` ; `None` si l'écriture n'y figure pas.
/// Lecture ordinaire : une ligne d'historique ne se modifie ni ne se supprime.
/// **Seule** requête de cette lecture : la garde des attributs (rang 5 bis de
/// `line_attributes`, Story tva4b-1) et le détail d'une écriture
/// (`vatSettlementCancelledOf`) la partagent.
pub async fn find_cancelled_settlement_pair_of_entry<'e, E>(
    executor: E,
    company_id: i64,
    entry_id: i64,
) -> Result<Option<PaireDeDecompteAnnulee>, DbError>
where
    E: sqlx::Executor<'e, Database = MySql>,
{
    let ligne = sqlx::query_as::<_, (i64, i64)>(
        "SELECT vat_return_id, CAST(0 AS SIGNED) FROM vat_return_settlement_cancellations \
         WHERE company_id = ? AND journal_entry_id = ? \
         UNION ALL \
         SELECT vat_return_id, CAST(1 AS SIGNED) FROM vat_return_settlement_cancellations \
         WHERE company_id = ? AND reversal_entry_id = ? \
         LIMIT 1",
    )
    .bind(company_id)
    .bind(entry_id)
    .bind(company_id)
    .bind(entry_id)
    .fetch_optional(executor)
    .await
    .map_err(map_db_error)?;
    Ok(ligne.map(|(vat_return_id, role)| PaireDeDecompteAnnulee {
        vat_return_id,
        role: if role == 0 {
            RoleDansLaPaire::Annulee
        } else {
            RoleDansLaPaire::ContrePassation
        },
    }))
}

/// Pose la référence RF et le montant à payer d'un décompte déposé (Story
/// tva4b-3, AC-8) : **seule** écriture de `rf_reference` et `amount_due`,
/// appelée **après** [`lock_for_update_in_tx`]. Gardée par la version, un statut
/// autre que `draft` et `payment_entry_id IS NULL` : les refus d'état sont
/// rendus par l'appelant sous les mêmes verrous ; une garde qui ne tient plus
/// ici rend [`DbError::OptimisticLockConflict`]. `version` + 1. Rend la ligne
/// relue. La référence est déjà normalisée par l'appelant (`CreditorReference`).
pub async fn set_payment_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    id: i64,
    expected_version: i32,
    rf_reference: Option<&str>,
    amount_due: rust_decimal::Decimal,
) -> Result<VatReturnRecord, DbError> {
    let r = sqlx::query(
        "UPDATE vat_returns SET rf_reference = ?, amount_due = ?, version = version + 1 \
         WHERE id = ? AND company_id = ? AND version = ? AND status <> ? \
         AND payment_entry_id IS NULL",
    )
    .bind(rf_reference)
    .bind(amount_due)
    .bind(id)
    .bind(company_id)
    .bind(expected_version)
    .bind(VatReturnStatus::Draft.as_str())
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if r.rows_affected() != 1 {
        return Err(DbError::OptimisticLockConflict);
    }
    relire_pour_maj(tx, company_id, id).await
}

/// Une ligne de l'historique des comptabilisations annulées, à insérer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSettlementCancellation {
    pub company_id: i64,
    pub vat_return_id: i64,
    /// L'écriture de décompte annulée.
    pub journal_entry_id: i64,
    /// Sa contre-passation.
    pub reversal_entry_id: i64,
    /// L'instant de l'horloge de l'application, lu après les verrous.
    pub cancelled_at: NaiveDateTime,
    pub cancelled_by: i64,
}

/// **Seule** écriture de `vat_return_settlement_cancellations` (AC-15) :
/// insertion, jamais de mise à jour ni de suppression. Une écriture ne s'y
/// inscrit qu'une fois (`UNIQUE`). Rend l'identifiant de la ligne.
pub async fn insert_settlement_cancellation_in_tx(
    tx: &mut Transaction<'_, MySql>,
    c: &NewSettlementCancellation,
) -> Result<i64, DbError> {
    let r = sqlx::query(
        "INSERT INTO vat_return_settlement_cancellations (company_id, vat_return_id, \
         journal_entry_id, reversal_entry_id, cancelled_at, cancelled_by) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(c.company_id)
    .bind(c.vat_return_id)
    .bind(c.journal_entry_id)
    .bind(c.reversal_entry_id)
    .bind(c.cancelled_at)
    .bind(c.cancelled_by)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    i64::try_from(r.last_insert_id())
        .map_err(|_| DbError::Invariant("identifiant d'annulation hors de i64".into()))
}

/// Une écriture de décompte encore passée d'une autre version de la période
/// (`previousEntries`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EcriturePassee {
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub return_id: i64,
    pub revision: i32,
}

/// Le « déjà passé » d'une période (AC-8, C-1-3) : pour les écritures de
/// décompte **encore passées** des versions `autres` (celles dont
/// `settlement_entry_id` n'est pas `NULL` ; la version comptabilisée est à
/// exclure par l'appelant), la somme `débit − crédit` par compte de **toutes**
/// leurs lignes, et la liste de ces écritures (par révision). Les écritures
/// d'une autre société ne sont jamais lues.
pub async fn settled_postings_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    autres: &[VatReturnRecord],
) -> Result<(BTreeMap<i64, rust_decimal::Decimal>, Vec<EcriturePassee>), DbError> {
    let mut passees: Vec<(&VatReturnRecord, i64)> = autres
        .iter()
        .filter_map(|v| v.settlement_entry_id.map(|e| (v, e)))
        .collect();
    passees.sort_by_key(|(v, _)| (v.revision, v.id));
    let mut sommes: BTreeMap<i64, rust_decimal::Decimal> = BTreeMap::new();
    let mut ecritures = Vec::with_capacity(passees.len());
    for (v, entry_id) in passees {
        let tete: Option<(i64, NaiveDate)> = sqlx::query_as(
            "SELECT entry_number, entry_date FROM journal_entries WHERE id = ? AND company_id = ?",
        )
        .bind(entry_id)
        .bind(company_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_db_error)?;
        let (entry_number, entry_date) = tete.ok_or_else(|| {
            DbError::Invariant(format!(
                "vat_returns {} : écriture de décompte {entry_id} introuvable",
                v.id
            ))
        })?;
        let lignes: Vec<(i64, rust_decimal::Decimal)> = sqlx::query_as(
            "SELECT account_id, SUM(debit - credit) FROM journal_entry_lines \
             WHERE entry_id = ? GROUP BY account_id",
        )
        .bind(entry_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?;
        for (account_id, montant) in lignes {
            *sommes.entry(account_id).or_default() += montant;
        }
        ecritures.push(EcriturePassee {
            entry_id,
            entry_number,
            entry_date,
            return_id: v.id,
            revision: v.revision,
        });
    }
    sommes.retain(|_, m| !m.is_zero());
    Ok((sommes, ecritures))
}

/// Un compte tel que l'écriture de décompte le lit (lignes de la proposition,
/// contrôle du compte d'arrondi, rôle de TVA des comptes du mouvement).
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CompteDuDecompte {
    pub id: i64,
    pub number: String,
    pub name: String,
    pub active: bool,
    pub postable: bool,
    pub currency: Option<String>,
    pub role: Option<crate::entities::AccountRole>,
    /// Un autre compte le désigne comme son miroir (Story 47-1).
    pub is_mirror: bool,
}

/// Les comptes `ids` de la société (les autres sont absents du résultat), par
/// `id` croissant ; `Lecture::Verrouillante` → `LOCK IN SHARE MODE`, jamais
/// `FOR UPDATE` (C-1-6 : `create_in_tx` lit les comptes en partagé).
pub async fn settlement_accounts_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    ids: &[i64],
    lecture: Lecture,
) -> Result<Vec<CompteDuDecompte>, DbError> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let verrou = match lecture {
        Lecture::Verrouillante => " LOCK IN SHARE MODE",
        Lecture::Conseil => "",
    };
    let sql = format!(
        "SELECT a.id, a.number, a.name, a.active, a.postable, a.currency, a.role, \
         EXISTS (SELECT 1 FROM accounts m WHERE m.company_id = a.company_id \
                 AND m.mirror_account_id = a.id) AS is_mirror \
         FROM accounts a WHERE a.company_id = ? AND a.id IN ({}) ORDER BY a.id{verrou}",
        vec!["?"; ids.len()].join(",")
    );
    let mut q =
        sqlx::query_as::<_, CompteDuDecompte>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in &ids {
        q = q.bind(id);
    }
    q.fetch_all(&mut *conn).await.map_err(map_db_error)
}

/// Les bornes qui peuvent déplacer la date de l'écriture de décompte (AC-9) :
/// le verrou de période, tous les exercices de la société, et les bornes de
/// gel des comptes `account_ids` (`accounts::freeze_bounds_in_tx`, en partagé
/// sous `Lecture::Verrouillante`).
pub async fn settlement_date_constraints_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    account_ids: &[i64],
    lecture: Lecture,
) -> Result<kesh_core::accounting::vat_settlement::ContraintesDeDate, DbError> {
    use kesh_core::accounting::vat_settlement::{ContraintesDeDate, ExerciceDeDate};
    let books_locked_through: Option<NaiveDate> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ?")
            .bind(company_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(map_db_error)?
            .flatten();
    let exercices: Vec<(NaiveDate, NaiveDate, String)> = sqlx::query_as(
        "SELECT start_date, end_date, status FROM fiscal_years WHERE company_id = ? \
         ORDER BY start_date",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let gels =
        crate::repositories::accounts::freeze_bounds_in_tx(conn, company_id, account_ids, lecture)
            .await?
            .into_iter()
            .map(|(id, _, f)| (id, f))
            .collect();
    Ok(ContraintesDeDate {
        books_locked_through,
        exercices: exercices
            .into_iter()
            .map(|(start_date, end_date, status)| ExerciceDeDate {
                start_date,
                end_date,
                closed: status == "Closed",
            })
            .collect(),
        gels,
    })
}

/// La concordance annuelle **comptabilisée** d'une année (`kind = annual`,
/// `settlement_entry_id` non nul), avec ses lignes comptées — l'avertissement
/// `VAT_SETTLEMENT_AFTER_ANNUAL` d'un rectificatif (AC-8, Q-1-2).
pub async fn settled_annual_of_year_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i16,
) -> Result<Option<(VatReturnRecord, Vec<VatReturnLineRecord>)>, DbError> {
    let v = sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? AND year = ? AND kind = ? \
         AND settlement_entry_id IS NOT NULL ORDER BY id LIMIT 1"
    )))
    .bind(company_id)
    .bind(year)
    .bind(VatReturnKind::Annual.as_str())
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)?;
    match v {
        None => Ok(None),
        Some(v) => {
            let lignes = list_lines_on(conn, company_id, v.id).await?;
            Ok(Some((v, lignes)))
        }
    }
}

/// L'historique des comptabilisations annulées de la société (export global
/// et sauvegarde ; tva4b-2 lit la table par sa propre requête, C-2-8).
pub async fn list_all_settlement_cancellations_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnSettlementCancellationRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_all_settlement_cancellations_by_company_on(&mut conn, company_id).await
}

/// [`list_all_settlement_cancellations_by_company`] sur une connexion (celle
/// d'un instantané : Story 110-5, #465) ; forme concrète, cf.
/// `vat_settings::list_all_registrations_by_company_on`.
pub async fn list_all_settlement_cancellations_by_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<VatReturnSettlementCancellationRecord>, DbError> {
    sqlx::query_as::<_, VatReturnSettlementCancellationRecord>(
        "SELECT id, company_id, vat_return_id, journal_entry_id, reversal_entry_id, \
         cancelled_at, cancelled_by FROM vat_return_settlement_cancellations \
         WHERE company_id = ? ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// Un décompte de la société, ou `None`.
pub async fn find_by_id<'a, A>(
    acq: A,
    company_id: i64,
    id: i64,
) -> Result<Option<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE id = ? AND company_id = ?"
    )))
    .bind(id)
    .bind(company_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Les décomptes d'une année, triés par `period`, `revision`, `id`.
pub async fn list_by_year<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
) -> Result<Vec<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_by_year_on(&mut conn, company_id, year).await
}

/// [`list_by_year`] sur une connexion donnée (Story 84-3a) : la forme non
/// générique que lit une transaction d'écriture (`&mut **tx`) ; la forme
/// générique sur `Acquire` rend non `Send` le futur d'un handler qui l'appelle
/// sur une transaction (borne sur toute durée de vie).
pub async fn list_by_year_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<Vec<VatReturnRecord>, DbError> {
    sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? AND year = ? \
         ORDER BY period, revision, id"
    )))
    .bind(company_id)
    .bind(year)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// Story 86-5a2 (AC-9) — les décomptes **déposés** (`filed` seul : ni
/// `reopened`, ni `superseded`, ni `draft`) de l'année et de la société, la
/// concordance annuelle comprise, par période, révision et identifiant ; leur
/// instantané se relit par [`VatReturnRecord::instantane`]. **Lecture simple,
/// sans verrou** (C-5a2-6) : elle sert un avertissement, qui ne protège rien,
/// et l'appelant tient déjà la sentinelle de société. Sur une connexion donnée
/// (`&mut **tx` d'une transaction).
pub async fn filed_snapshots_of_year_in_tx(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
) -> Result<Vec<VatReturnRecord>, DbError> {
    sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? AND year = ? AND status = ? \
         ORDER BY period, revision, id"
    )))
    .bind(company_id)
    .bind(year)
    .bind(VatReturnStatus::Filed.as_str())
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// La version déposée et non remplacée d'une période (`filed` ou `reopened` ;
/// au plus une, unicité `uq_vat_returns_slot`).
pub async fn find_current_for_period<'a, A>(
    acq: A,
    company_id: i64,
    year: i32,
    period: i32,
) -> Result<Option<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? AND year = ? AND period = ? \
         AND status IN (?, ?)"
    )))
    .bind(company_id)
    .bind(year)
    .bind(period)
    .bind(VatReturnStatus::Filed.as_str())
    .bind(VatReturnStatus::Reopened.as_str())
    .fetch_optional(&mut *conn)
    .await
    .map_err(map_db_error)
}

/// Les lignes comptées d'un décompte, triées par `entry_date`, `entry_number`,
/// `journal_entry_line_id`, `form_box` (`NULL` en dernier), `rate` décroissant ;
/// vide pour un décompte d'une autre société.
pub async fn list_lines<'a, A>(
    acq: A,
    company_id: i64,
    vat_return_id: i64,
) -> Result<Vec<VatReturnLineRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_lines_on(&mut conn, company_id, vat_return_id).await
}

/// [`list_lines`] sur une connexion donnée (Story 84-3a, motif de
/// [`list_by_year_on`]).
pub async fn list_lines_on(
    conn: &mut MySqlConnection,
    company_id: i64,
    vat_return_id: i64,
) -> Result<Vec<VatReturnLineRecord>, DbError> {
    sqlx::query_as::<_, VatReturnLineRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_LIGNES} FROM vat_return_lines \
         WHERE vat_return_id = ? AND company_id = ? \
         ORDER BY entry_date, entry_number, journal_entry_line_id, form_box IS NULL, form_box, \
         rate IS NULL, rate DESC, id"
    )))
    .bind(vat_return_id)
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// Tous les décomptes d'une société, triés par `id` (export de souveraineté).
pub async fn list_all_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_all_by_company_on(&mut conn, company_id).await
}

/// [`list_all_by_company`] sur une connexion (celle d'un instantané : Story
/// 110-5, #465) ; forme concrète, cf. `vat_settings::list_all_registrations_by_company_on`.
pub async fn list_all_by_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<VatReturnRecord>, DbError> {
    sqlx::query_as::<_, VatReturnRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES} FROM vat_returns WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// Toutes les lignes comptées d'une société, triées par `id` (export).
pub async fn list_all_lines_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnLineRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_all_lines_by_company_on(&mut conn, company_id).await
}

/// [`list_all_lines_by_company`] sur une connexion (Story 110-5, #465).
pub async fn list_all_lines_by_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<VatReturnLineRecord>, DbError> {
    sqlx::query_as::<_, VatReturnLineRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_LIGNES} FROM vat_return_lines WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

/// Toutes les pièces d'une société, triées par `id` (export).
pub async fn list_all_documents_by_company<'a, A>(
    acq: A,
    company_id: i64,
) -> Result<Vec<VatReturnDocumentRecord>, DbError>
where
    A: Acquire<'a, Database = MySql>,
{
    let mut conn = acq.acquire().await.map_err(map_db_error)?;
    list_all_documents_by_company_on(&mut conn, company_id).await
}

/// [`list_all_documents_by_company`] sur une connexion (Story 110-5, #465).
pub async fn list_all_documents_by_company_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<VatReturnDocumentRecord>, DbError> {
    sqlx::query_as::<_, VatReturnDocumentRecord>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLONNES_PIECES} FROM vat_return_documents WHERE company_id = ? ORDER BY id"
    )))
    .bind(company_id)
    .fetch_all(conn)
    .await
    .map_err(map_db_error)
}

// --- Lectures du gel (Story 84-2, AC-5, AC-9 ; C-1-19, C-2-17) ----------------

/// Les faits de gel des décomptes de TVA, lus par [`filed_freeze_facts_in_tx`]
/// (Story 84-2, AC-5) — les types de `kesh-core`, sans conversion
/// intermédiaire ; chaque liste triée par [`ordre_des_decomptes`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VatFreezeFacts {
    /// Les décomptes **déposés** dont la période contient l'une des dates
    /// (bornes incluses) : faits `vat_returns_filed` (portée b).
    pub filed: Vec<FiledVatReturn>,
    /// Par écriture, les décomptes **déposés** qui la comptent (une ligne de
    /// `vat_return_lines` la désigne par `journal_entry_id`, jamais par
    /// `journal_entry_line_id`, informatif — C-2-3) : faits
    /// `vat_returns_counting` (portée a). Une écriture que rien ne compte
    /// manque à la table.
    pub counting: BTreeMap<i64, Vec<FiledVatReturn>>,
    /// Les versions de **période** au statut `reopened` qui couvrent l'une des
    /// dates : faits `vat_periods_reopened` (exception de la concordance,
    /// Q-2-5). Elles ne gèlent rien.
    pub reopened: Vec<ReopenedVatPeriod>,
}

impl VatFreezeFacts {
    /// Les décomptes qui comptent l'écriture `entry_id` (vide sinon).
    pub fn counting_of(&self, entry_id: i64) -> Vec<FiledVatReturn> {
        self.counting.get(&entry_id).cloned().unwrap_or_default()
    }
}

/// Une ligne lue par [`filed_freeze_facts_in_tx`].
type LigneGel = (
    i64,
    NaiveDate,
    NaiveDate,
    String,
    String,
    Option<NaiveDateTime>,
    Option<NaiveDateTime>,
);

/// Le décompte déposé d'une ligne lue ; `Invariant` si un `filed` n'a pas
/// d'instant de dépôt (contrainte `chk_vat_returns_filed`).
fn decompte_depose(l: &LigneGel) -> Result<FiledVatReturn, DbError> {
    let (id, period_start, period_end, kind, _, filed_at, _) = l;
    Ok(FiledVatReturn {
        id: *id,
        period_start: *period_start,
        period_end: *period_end,
        annual: kind == VatReturnKind::Annual.as_str(),
        filed_at: filed_at.ok_or_else(|| {
            DbError::Invariant(format!("vat_returns {id} : déposé sans instant de dépôt"))
        })?,
    })
}

/// **La** lecture des faits de gel des décomptes de TVA (Story 84-2, AC-5) :
/// une fonction, **deux requêtes SQL au plus**, par `IN (…)`, filtre
/// `company_id` sur chaque table lue (M7) :
///
/// 1. par les `dates`, sur `vat_returns` (index
///    `idx_vat_returns_company_status_period`) — les listes `filed` et
///    `reopened`, triées par statut en Rust ; omise sans date ;
/// 2. par les `entry_ids`, jointure `vat_return_lines` → `vat_returns` (index
///    `idx_vat_return_lines_company_entry`) — la liste `counting` ; omise sans
///    écriture (création).
///
/// ⛔ **Ce que verrouille [`Lecture::Verrouillante`]** (écrivains du journal,
/// geste « attributs de ligne » — C-0-8, C-2-11) : les statuts **susceptibles
/// de changer**, `draft`, `filed` et `reopened`, en `LOCK IN SHARE MODE`, et le
/// statut `filed` se garde **après** la lecture, en Rust. Un filtre
/// `status = 'filed'` dans le SQL ne toucherait pas la ligne d'un brouillon en
/// cours de dépôt : l'écrivain ne l'attendrait pas, et une ligne codée créée
/// pendant le dépôt échapperait à l'instantané et au gel. Ainsi un écrivain
/// arrivé avant le verrou d'un dépôt, d'une réouverture ou d'un rectificatif le
/// fait attendre, et un écrivain arrivé après attend son `COMMIT` et lit le
/// statut posé. `superseded` est terminal. [`Lecture::Conseil`] (l'écran) ne
/// verrouille rien et filtre dans le SQL : `filed` et `reopened` par dates,
/// `filed` par écriture (A8).
///
/// Empreinte : sous REPEATABLE READ la lecture par dates pose des verrous
/// partagés sur les entrées d'index parcourues (quelques versions par
/// société et par période) ; la jointure en pose sur `vat_return_lines`
/// (immuables après le dépôt) — coût accepté (fiche 84-2, AC-5). Les deux
/// requêtes **forcent** leur index et ne trient pas (tri en Rust) : un parcours
/// de la clé primaire verrouillerait les décomptes des autres sociétés (revue de
/// code P1, M1 ; test `la_lecture_ne_tient_pas_les_decomptes_d_une_autre_societe`).
pub async fn filed_freeze_facts_in_tx(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    entry_ids: &[i64],
    dates: &[NaiveDate],
    lecture: Lecture,
) -> Result<VatFreezeFacts, DbError> {
    let (statuts, verrou): (&[VatReturnStatus], &str) = match lecture {
        Lecture::Verrouillante => (
            &[
                VatReturnStatus::Draft,
                VatReturnStatus::Filed,
                VatReturnStatus::Reopened,
            ],
            " LOCK IN SHARE MODE",
        ),
        Lecture::Conseil => (&[VatReturnStatus::Filed, VatReturnStatus::Reopened], ""),
    };
    let mut faits = VatFreezeFacts::default();

    let mut dates = dates.to_vec();
    dates.sort_unstable();
    dates.dedup();
    if !dates.is_empty() {
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "SELECT id, period_start, period_end, kind, status, filed_at, reopened_at \
             FROM vat_returns FORCE INDEX (idx_vat_returns_company_status_period) \
             WHERE company_id = ",
        );
        qb.push_bind(company_id).push(" AND status IN (");
        let mut sep = qb.separated(", ");
        for s in statuts {
            sep.push_bind(s.as_str());
        }
        qb.push(") AND (");
        for (i, date) in dates.iter().enumerate() {
            if i > 0 {
                qb.push(" OR ");
            }
            qb.push("(period_start <= ")
                .push_bind(*date)
                .push(" AND period_end >= ")
                .push_bind(*date)
                .push(")");
        }
        // Ni `ORDER BY` (les listes se trient en Rust) ni autre index : un
        // parcours de la clé primaire, sous `LOCK IN SHARE MODE`, verrouillerait
        // les lignes de toutes les sociétés (revue de code P1, M1).
        qb.push(")").push(verrou);
        let lignes: Vec<LigneGel> = qb
            .build_query_as()
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        for l in &lignes {
            let status = l.4.as_str();
            if status == VatReturnStatus::Filed.as_str() {
                faits.filed.push(decompte_depose(l)?);
            } else if status == VatReturnStatus::Reopened.as_str()
                && l.3 != VatReturnKind::Annual.as_str()
            {
                let reopened_at = l.6.ok_or_else(|| {
                    DbError::Invariant(format!("vat_returns {} : rouvert sans instant", l.0))
                })?;
                faits.reopened.push(ReopenedVatPeriod {
                    period_start: l.1,
                    period_end: l.2,
                    reopened_at,
                });
            }
        }
        faits.filed.sort_by_key(ordre_des_decomptes);
    }

    let mut ids = entry_ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if !ids.is_empty() {
        let statuts_ecriture: &[VatReturnStatus] = match lecture {
            Lecture::Verrouillante => statuts,
            Lecture::Conseil => &[VatReturnStatus::Filed],
        };
        let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
            "SELECT STRAIGHT_JOIN r.id, r.period_start, r.period_end, r.kind, r.status, \
             r.filed_at, r.reopened_at, l.journal_entry_id \
             FROM vat_return_lines l FORCE INDEX (idx_vat_return_lines_company_entry) \
             JOIN vat_returns r FORCE INDEX (PRIMARY) \
             ON r.id = l.vat_return_id AND r.company_id = l.company_id \
             WHERE l.company_id = ",
        );
        qb.push_bind(company_id)
            .push(" AND r.company_id = ")
            .push_bind(company_id)
            .push(" AND l.journal_entry_id IN (");
        let mut sep = qb.separated(", ");
        for id in &ids {
            sep.push_bind(*id);
        }
        qb.push(") AND r.status IN (");
        let mut sep = qb.separated(", ");
        for s in statuts_ecriture {
            sep.push_bind(s.as_str());
        }
        // Les lignes par l'index de l'écriture, puis chaque décompte par sa clé
        // primaire (`STRAIGHT_JOIN`) : seuls les décomptes qui comptent ces
        // écritures sont lus, donc verrouillés (revue de code P1, M1).
        qb.push(")").push(verrou);
        type LigneEcriture = (
            i64,
            NaiveDate,
            NaiveDate,
            String,
            String,
            Option<NaiveDateTime>,
            Option<NaiveDateTime>,
            i64,
        );
        let lignes: Vec<LigneEcriture> = qb
            .build_query_as()
            .fetch_all(&mut *conn)
            .await
            .map_err(map_db_error)?;
        for (id, debut, fin, kind, status, filed_at, reopened_at, entry_id) in lignes {
            if status != VatReturnStatus::Filed.as_str() {
                continue;
            }
            let d = decompte_depose(&(id, debut, fin, kind, status, filed_at, reopened_at))?;
            let liste = faits.counting.entry(entry_id).or_default();
            if !liste.iter().any(|x| x.id == d.id) {
                liste.push(d);
            }
        }
        for liste in faits.counting.values_mut() {
            liste.sort_by_key(ordre_des_decomptes);
        }
    }
    Ok(faits)
}

/// La première ligne comptée qui relève d'un taux (Story 84-2, AC-9) : la
/// plus petite date, puis le plus petit décompte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LigneCompteeDuTaux {
    pub vat_return_id: i64,
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub entry_date: NaiveDate,
}

/// La **première** ligne comptée d'un décompte **déposé** de la société dont
/// la `rate_category` (colonne par valeur de l'instantané, C-1-1 : `vat_codes`
/// n'est pas relu) est `rate_category` et dont la date est dans
/// `[from, to]` (bornes **incluses**, `None` = +∞), ou `None` (Story 84-2,
/// AC-9). Ne lit pas `vat_rates` (garde `vat_rates_acces_garde.rs`).
///
/// [`Lecture::Verrouillante`] (`LOCK IN SHARE MODE`), index
/// `idx_vat_return_lines_company_category_date`. Le filtre `filed` s'écrit dans
/// le SQL : les trois appelants (`vat_rates`) tiennent la sentinelle de la
/// société, que prennent aussi le dépôt, la réouverture et le rectificatif
/// (rang 1) — aucun statut ne change pendant la lecture.
pub async fn counted_line_in_rate_range_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    rate_category: &str,
    from: NaiveDate,
    to: Option<NaiveDate>,
) -> Result<Option<LigneCompteeDuTaux>, DbError> {
    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT STRAIGHT_JOIN r.id, r.period_start, r.period_end, l.entry_date \
         FROM vat_return_lines l FORCE INDEX (idx_vat_return_lines_company_category_date) \
         JOIN vat_returns r FORCE INDEX (PRIMARY) \
         ON r.id = l.vat_return_id AND r.company_id = l.company_id \
         WHERE l.company_id = ",
    );
    qb.push_bind(company_id)
        .push(" AND r.company_id = ")
        .push_bind(company_id)
        .push(" AND l.rate_category = ")
        .push_bind(rate_category)
        .push(" AND l.entry_date >= ")
        .push_bind(from);
    if let Some(to) = to {
        qb.push(" AND l.entry_date <= ").push_bind(to);
    }
    qb.push(" AND r.status = ")
        .push_bind(VatReturnStatus::Filed.as_str())
        .push(" ORDER BY l.entry_date, r.id LIMIT 1 LOCK IN SHARE MODE");
    let ligne: Option<(i64, NaiveDate, NaiveDate, NaiveDate)> = qb
        .build_query_as()
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?;
    Ok(ligne.map(
        |(vat_return_id, period_start, period_end, entry_date)| LigneCompteeDuTaux {
            vat_return_id,
            period_start,
            period_end,
            entry_date,
        },
    ))
}
