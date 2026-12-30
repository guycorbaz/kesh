//! Changer le compte analytique d'une pièce **et de toutes ses écritures**,
//! après coup — Story 36-16a (#1167).
//!
//! Le geste ne touche ni montant, ni compte du plan, ni date, ni numéro, ni
//! lettrage, ni rapprochement : seulement `project_id`, sur la pièce et sur
//! **toutes les lignes** de ses écritures (l'invariant des créations, où
//! `NewJournalEntry::project_id` est posé sur chaque ligne), et les `version`
//! de ce qui change.
//!
//! # Le patron, réemployé par les Stories 36-16b et 36-16c
//!
//! Les fonctions génériques de ce module ([`lock_company_sentinel_in_tx`],
//! [`entry_ids_in_tx`], [`lock_entries_and_lines_in_tx`],
//! [`period_exposure_in_tx`], [`reassign_lines_in_tx`]) ne connaissent pas la
//! pièce ; [`reassign_invoice`] les enchaîne pour la facture client.
//!
//! # Ordre des verrous et des refus (fiche 36-16a, D9 ; C-36-16-13)
//!
//! 1. sentinelle `companies … FOR UPDATE`, **toujours**, qui lit aussi
//!    `books_locked_through` : la pose du verrou des livres
//!    (`companies::lock_books`, même ligne `FOR UPDATE`) est sérialisée avec le
//!    geste ;
//! 2. la pièce `FOR UPDATE` (`404`), puis sa `version` (`409
//!    OPTIMISTIC_LOCK_CONFLICT`) ;
//! 3. l'ensemble relu **sous verrou, après la pièce** — une lecture ordinaire
//!    manquerait un règlement commité depuis l'instantané ; pour la facture
//!    client, un règlement **groupé** (ligne attribuée,
//!    `invoice_settlements.journal_entry_line_id` non nul) y est refusé aussitôt
//!    → `409 PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT` (Story 43-6), avant
//!    l'étape 4 : ce refus précède donc le « rien à faire » et tous les refus
//!    qui suivent, et aucune ligne des autres factures du groupe n'est
//!    verrouillée ;
//! 4. en-têtes puis lignes de ces écritures `FOR UPDATE`, par `id` croissant ;
//!    court-circuit « rien à faire » (`200`, rien d'écrit) ;
//! 5. le compte visé (`projects::validate_taggable_in_tx`), **seulement s'il
//!    diffère** du compte actuel de la pièce ;
//! 6. les exercices des écritures qui changeraient, **tous** `FOR UPDATE` par
//!    `start_date` croissant, leur statut lu sous ce verrou ; **puis**, pour
//!    chacun resté ouvert, l'exercice postérieur clos, verrouillé
//!    ([`fiscal_years::find_later_closed_in_tx`]) ;
//!    6 bis. (Story 88-1b, AC-8) une écriture qui changerait, **gelée
//!    complètement** à sa date → `409 ACCOUNT_FROZEN` ([`refuse_if_frozen`],
//!    garde générique du patron, qu'hérite tout geste futur) : les comptes de
//!    toutes ses lignes, en partagé (`LOCK IN SHARE MODE`, par `id`), après les
//!    exercices ; avant le refus de l'exposition, qu'un accusé lèverait (le gel
//!    des montants ne l'empêche pas) ;
//! 7. l'exposition → `403` (pas un Administrateur en session) ou `409` (sans
//!    accusé) ;
//! 8. les `UPDATE`, les audits (une trace par écriture modifiée, puis celle de
//!    la facture), le `COMMIT`.
//!
//! **Aucun `UPDATE` ne précède l'étape 8** : un refus n'écrit rien. Les cycles
//! connus (facture ↔ `companies` avec la validation, le règlement, le solde,
//! l'annulation d'un règlement et l'avoir ; exercice ↔ `companies` avec
//! l'acceptation par rapprochement ; et, plus généralement, toute route qui
//! insère une écriture ou prend la sentinelle) sont bornés par le rejeu des
//! deux côtés : toutes ces routes sont `Rejouee`, le geste compris.

use chrono::NaiveDate;
use kesh_core::accounting::freezes::{self, EtatEcriture, FiscalYearFact, Gel, GelFacts};
use rust_decimal::Decimal;
use sqlx::{MySql, MySqlPool, Transaction};

use crate::entities::NewAuditLogEntry;
use crate::entities::audit_log::Acteur;
use crate::entities::invoice::{Invoice, InvoiceLine};
use crate::errors::{ClosedPeriodExposure, DbError, map_db_error};
use crate::repositories::{audit_log, fiscal_years, invoice_settlements, invoices, projects};

/// Une écriture de l'ensemble, son en-tête verrouillé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedEntry {
    pub id: i64,
    pub fiscal_year_id: i64,
    pub entry_date: NaiveDate,
}

/// Une ligne d'écriture de l'ensemble, verrouillée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedLine {
    pub id: i64,
    pub entry_id: i64,
    pub project_id: Option<i64>,
    /// Le compte de la ligne (Story 88-1b, AC-8) — lu par la même lecture
    /// verrouillante, pour la garde du gel ([`refuse_if_frozen`]).
    pub account_id: i64,
    /// Le code TVA de la ligne (Story 84-2, AC-5) — lu par la même lecture
    /// verrouillante, sans seconde lecture : l'état `coded` du gel de la
    /// période déposée.
    pub vat_code_id: Option<i64>,
}

/// Ce que rend le geste sur une facture client : la facture et ses lignes lues
/// **dans la transaction**, le réglé et le reste dû (pour la même réponse
/// qu'un `GET`), et les écritures qui ont changé — vide si rien n'était à
/// faire, ou pour un brouillon.
#[derive(Debug, Clone)]
pub struct ReassignedInvoice {
    pub invoice: Invoice,
    pub lines: Vec<InvoiceLine>,
    pub amount_settled: Decimal,
    pub amount_due: Decimal,
    pub journal_entry_ids: Vec<i64>,
}

/// Étape 1 — la sentinelle de société, `FOR UPDATE`, qui rend aussi la borne du
/// verrou des livres lue **sous ce verrou**. Société absente → `NotFound`.
pub async fn lock_company_sentinel_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
) -> Result<Option<NaiveDate>, DbError> {
    let row: Option<Option<NaiveDate>> =
        sqlx::query_scalar("SELECT books_locked_through FROM companies WHERE id = ? FOR UPDATE")
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;
    row.ok_or(DbError::NotFound)
}

/// Les identifiants des écritures d'une pièce, triés et sans doublon :
/// `base_ids` (celles que la pièce relie aujourd'hui), plus, si
/// `include_reversals`, les écritures qui contre-passent l'une d'elles
/// (`reverses_entry_id`).
///
/// - **Faux pour la facture client** : une écriture encore liée n'y a jamais de
///   contre-passation (la vente se supprime à la dévalidation, le règlement
///   annulé perd sa ligne, l'avoir ne se contre-passe pas).
/// - **Vrai pour la facture fournisseur** (Story 36-16b : contre-passation de
///   l'achat d'une facture annulée).
///
/// Lecture ordinaire des contre-passations : elle suit la sentinelle de société,
/// que toute création d'écriture prend en partagé (clé étrangère
/// `company_id`) — aucune contre-passation ne peut naître entre cette lecture et
/// la fin du geste. Les en-têtes sont verrouillés ensuite par
/// [`lock_entries_and_lines_in_tx`].
pub async fn entry_ids_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    base_ids: &[i64],
    include_reversals: bool,
) -> Result<Vec<i64>, DbError> {
    let mut ids: Vec<i64> = base_ids.to_vec();
    if include_reversals && !base_ids.is_empty() {
        let placeholders = placeholders(base_ids.len());
        let sql = format!(
            "SELECT id FROM journal_entries \
             WHERE company_id = ? AND reverses_entry_id IN ({placeholders})"
        );
        let mut q =
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
        for id in base_ids {
            q = q.bind(id);
        }
        ids.extend(q.fetch_all(&mut **tx).await.map_err(map_db_error)?);
    }
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// Étapes 3 et 4 — les en-têtes des écritures `ids` puis leurs lignes,
/// `FOR UPDATE`, par `id` croissant. Une écriture absente (ou d'une autre
/// société) est un invariant rompu : une pièce ne relie que ses écritures.
///
/// `FORCE INDEX` : quand ces écritures portent une grande part des lignes de la
/// table, `ORDER BY id` fait choisir à MariaDB le parcours de la clé primaire,
/// qui verrouille **toutes** les lignes, celles des autres écritures comprises
/// (gardé par `joindre_ne_retient_pas_les_lignes_d_une_autre_ecriture`). Avant
/// lui, joindre a rendu quelques `500` dans
/// `course_supprimer_une_ecriture_contre_joindre_a_une_autre` : cause probable,
/// non établie.
pub async fn lock_entries_and_lines_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    ids: &[i64],
) -> Result<(Vec<LockedEntry>, Vec<LockedLine>), DbError> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let placeholders = placeholders(ids.len());
    let sql = format!(
        "SELECT id, fiscal_year_id, entry_date FROM journal_entries \
         WHERE company_id = ? AND id IN ({placeholders}) ORDER BY id FOR UPDATE"
    );
    let mut q = sqlx::query_as::<_, (i64, i64, NaiveDate)>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id);
    for id in ids {
        q = q.bind(id);
    }
    let entries: Vec<LockedEntry> = q
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .map(|(id, fiscal_year_id, entry_date)| LockedEntry {
            id,
            fiscal_year_id,
            entry_date,
        })
        .collect();
    if entries.len() != ids.len() {
        return Err(DbError::Invariant(format!(
            "changement de compte analytique : {} écriture(s) liée(s) attendue(s), {} trouvée(s)",
            ids.len(),
            entries.len()
        )));
    }

    let sql = format!(
        "SELECT id, entry_id, project_id, account_id, vat_code_id FROM journal_entry_lines \
         FORCE INDEX (uq_jel_entry_order) \
         WHERE entry_id IN ({placeholders}) ORDER BY id FOR UPDATE"
    );
    let mut q = sqlx::query_as::<_, (i64, i64, Option<i64>, i64, Option<i64>)>(
        sqlx::AssertSqlSafe(sql.as_str()),
    );
    for id in ids {
        q = q.bind(id);
    }
    let lines = q
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .map(
            |(id, entry_id, project_id, account_id, vat_code_id)| LockedLine {
                id,
                entry_id,
                project_id,
                account_id,
                vat_code_id,
            },
        )
        .collect();
    Ok((entries, lines))
}

/// Étape 6 bis (Story 88-1b, AC-8, C-1b-4, C-1b-7) — **la garde générique du
/// gel** pour tout geste du patron : une écriture de `changing` (celles qui
/// changeraient) gelée **complètement** à sa date → [`DbError::AccountFrozen`],
/// avant tout `UPDATE`. Le gel des montants ne l'empêche pas (le compte
/// analytique est un attribut). Les comptes sont ceux de **toutes** les lignes
/// de ces écritures (`lines`, lues sous verrou par
/// [`lock_entries_and_lines_in_tx`]) ; leurs bornes sous `LOCK IN SHARE MODE`.
///
/// Story 88-2 (AC-4) — la décision est celle d'`edit_permission` sur le geste
/// `OtherAttributes`, gels de compte seuls (`accounts::first_full_freeze_in_tx`) :
/// seul un `Refused` refuse ici. L'accusé des périodes closes reste celui de
/// [`period_exposure_in_tx`] / [`refuse_if_exposed`], seule source de l'accusé.
///
/// ⛔ [`reassign_lines_in_tx`] n'a pas de garde propre : tout appelant appelle
/// celle-ci **avant** elle (inventaire par appelant de
/// `kesh-api/tests/journal_frozen_inventory.rs`). Rang : après le calcul de
/// l'exposition, **avant** son refus (`refuse_if_exposed`) — un refus que
/// l'accusé ne lève pas parle avant celui qu'il lève.
pub async fn refuse_if_frozen(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    changing: &[LockedEntry],
    lines: &[LockedLine],
) -> Result<(), DbError> {
    let ecritures: Vec<(i64, NaiveDate, Vec<i64>)> = changing
        .iter()
        .map(|e| {
            let comptes = lines
                .iter()
                .filter(|l| l.entry_id == e.id)
                .map(|l| l.account_id)
                .collect();
            (e.id, e.entry_date, comptes)
        })
        .collect();
    match super::accounts::first_full_freeze_in_tx(
        tx,
        company_id,
        &ecritures,
        super::journal_entries::Lecture::Verrouillante,
    )
    .await?
    {
        Some((by, date)) => Err(super::accounts::freeze_refusal(by, date)),
        None => Ok(()),
    }
}

/// Les écritures qui changeraient : celles dont au moins une ligne ne porte pas
/// `target` (un `NULL` compris). Une écriture dont toutes les lignes le portent
/// déjà n'est pas touchée — sa `version` ne bouge pas.
pub fn entries_that_change(
    entries: &[LockedEntry],
    lines: &[LockedLine],
    target: Option<i64>,
) -> Vec<LockedEntry> {
    entries
        .iter()
        .filter(|e| {
            lines
                .iter()
                .any(|l| l.entry_id == e.id && l.project_id != target)
        })
        .cloned()
        .collect()
}

/// Étape 6 — l'exposition des écritures `changing` à une période close.
///
/// Les exercices de ces écritures sont **tous** verrouillés d'abord, **par
/// `start_date` croissant** (l'ordre de la clôture et du `PUT` d'une écriture),
/// leur statut lu **sous ce verrou** ; **puis**, pour chaque exercice resté
/// ouvert, le plus proche exercice postérieur clos, lu en lecture verrouillante.
/// Une clôture concurrente attend donc le geste, ou le geste attend la clôture et
/// lit `Closed`. `fiscal_years` nomme les exercices **clos en cause** : celui de
/// l'écriture s'il est clos, sinon l'exercice postérieur clos qui l'expose.
///
/// `books_locked_through` est la borne lue sous la sentinelle (étape 1) ; le
/// seuil est **inclusif**, comme partout ailleurs.
///
/// Story 82-2a (AC-4, C-82-2-11) — **réécrite sur** [`entry_gel_facts_in_tx`]
/// (DRY : une lecture des faits de gel pour le patron et pour le geste
/// « attributs de ligne »), sans changement de contrat : même ordre de verrous,
/// mêmes exercices nommés, dans le même ordre. Les gels d'exercice et de période
/// en naissent par `gels_from_facts`, sans compte : aucune borne de compte n'est
/// lue ici, la garde du gel de compte restant [`refuse_if_frozen`].
pub async fn period_exposure_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    changing: &[LockedEntry],
    books_locked_through: Option<NaiveDate>,
) -> Result<ClosedPeriodExposure, DbError> {
    let faits = entry_gel_facts_in_tx(tx, company_id, changing, &[], books_locked_through).await?;
    // Story 84-2 (C-2-18) : les faits de TVA y sont lus comme ailleurs, mais
    // l'exposition ne retient que les gels qui ne permettent pas le geste
    // (`OtherAttributes`) — un décompte déposé le permet, il n'expose rien.
    let par_ecriture: Vec<(NaiveDate, i64, Vec<Gel>)> = faits
        .iter()
        .map(|f| {
            (
                f.fiscal_year_start,
                f.fiscal_year_id,
                freezes::gels_from_facts(
                    &f.facts,
                    EtatEcriture {
                        date: f.entry_date,
                        account_ids: &[],
                        coded: f.coded,
                    },
                )
                .into_iter()
                .filter(|g| {
                    freezes::verdict_of(g, freezes::Gesture::OtherAttributes)
                        != freezes::Verdict::Allowed
                })
                .collect(),
            )
        })
        .collect();
    Ok(exposure_of(par_ecriture))
}

/// L'exposition d'un ensemble d'écritures à une période close, **depuis leurs
/// gels** (Story 82-2a, AC-5 : une seule source) : chaque élément porte la date
/// de début et l'identifiant de l'exercice de l'écriture, et les gels qui
/// l'exposent — exercice clos, exercice postérieur clos, verrou de période ;
/// un élément sans gel n'est pas exposé. `fiscal_years` nomme les exercices
/// clos en cause, sans doublon, dans l'ordre des exercices (date de début, puis
/// identifiant) ; `locked_through` est la borne d'un `PeriodLocked`.
pub(crate) fn exposure_of(mut items: Vec<(NaiveDate, i64, Vec<Gel>)>) -> ClosedPeriodExposure {
    items.sort_by_key(|(start, fy_id, _)| (*start, *fy_id));
    let mut entry_count = 0usize;
    let mut fiscal_years: Vec<String> = Vec::new();
    let mut locked_through: Option<NaiveDate> = None;
    for (_, _, gels) in &items {
        if gels.is_empty() {
            continue;
        }
        entry_count += 1;
        for gel in gels {
            let nom = match gel {
                Gel::FiscalYearClosed { fiscal_year_name } => fiscal_year_name.clone(),
                Gel::LaterFiscalYearClosed {
                    fiscal_year_name, ..
                } => Some(fiscal_year_name.clone()),
                Gel::PeriodLocked { through } => {
                    locked_through = Some(*through);
                    None
                }
                _ => None,
            };
            if let Some(nom) = nom
                && !fiscal_years.contains(&nom)
            {
                fiscal_years.push(nom);
            }
        }
    }
    ClosedPeriodExposure {
        entry_count,
        fiscal_years,
        locked_through,
    }
}

/// Les faits de gel d'une écriture, lus sous verrou par
/// [`entry_gel_facts_in_tx`].
#[derive(Debug, Clone)]
pub struct EntryGelFacts {
    pub entry_id: i64,
    pub entry_date: NaiveDate,
    pub fiscal_year_id: i64,
    /// Date de début de l'exercice : l'ordre des verrous et des noms.
    pub fiscal_year_start: NaiveDate,
    /// Les comptes des lignes reçues de l'écriture, triés, sans doublon.
    pub account_ids: Vec<i64>,
    /// Une ligne reçue de l'écriture porte un code TVA **avant** le geste
    /// (Story 84-2, AC-5 : lu sur les lignes verrouillées, `LockedLine`).
    pub coded: bool,
    /// Les faits : exercice nommé, exercice postérieur clos, borne des livres,
    /// bornes des comptes de l'écriture, décomptes de TVA déposés qui la
    /// comptent ou couvrent sa date, périodes rouvertes (Story 84-2).
    pub facts: GelFacts,
}

/// **La** lecture des faits de gel d'un ensemble d'écritures (Story 82-2a,
/// AC-4), sous les verrous du patron, **dans cet ordre** :
///
/// 1. (a) les exercices de **toutes** les écritures, `FOR UPDATE` par
///    `start_date` croissant, leur statut et leur nom lus sous ce verrou ;
/// 2. (b) pour chaque exercice resté ouvert, le plus proche exercice postérieur
///    clos ([`fiscal_years::find_later_closed_in_tx`], verrouillante) ;
/// 3. les bornes de gel des comptes de **toutes** les lignes `lines`
///    (`accounts::freeze_bounds_in_tx`, en partagé, par `id`) — aucune lecture
///    si `lines` est vide.
///
/// Rend des faits **par écriture**, dans l'ordre de `entries`. Recevoir toutes
/// les écritures d'un appel garde l'ordre des verrous : l'appeler écriture par
/// écriture verrouillerait les exercices hors de l'ordre des `start_date`.
/// `books_locked_through` est la borne lue sous la sentinelle par l'appelant.
/// Une écriture dont l'exercice est clos ne cherche pas d'exercice postérieur
/// (le sien est la cause).
///
/// ⚠️ Réserve héritée (revue P2 de la 36-16a, P2-1, #1218) : un exercice
/// intermédiaire, sans écriture de l'ensemble, n'est verrouillé qu'en (b), par
/// le balayage de `find_later_closed_in_tx` ; un cycle avec un `PUT` y est
/// possible, détecté par InnoDB et rejoué par la route.
///
/// 4. (Story 84-2, AC-5, C-2-18) les faits des décomptes de TVA de toutes les
///    écritures et de leurs dates, par la lecture unique
///    [`super::vat_returns::filed_freeze_facts_in_tx`], en
///    [`super::journal_entries::Lecture::Verrouillante`] — après les exercices
///    et les comptes (sous-suite de l'ordre des verrous : `vat_returns` après
///    les exercices). La réaffectation et l'exposition, qui ne jugent que
///    `OtherAttributes` (permis par les deux gels de TVA), la lisent aussi :
///    une fonction, une lecture partagée de plus.
pub async fn entry_gel_facts_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entries: &[LockedEntry],
    lines: &[LockedLine],
    books_locked_through: Option<NaiveDate>,
) -> Result<Vec<EntryGelFacts>, DbError> {
    let mut fy_ids: Vec<i64> = entries.iter().map(|e| e.fiscal_year_id).collect();
    fy_ids.sort_unstable();
    fy_ids.dedup();

    // L'ordre des verrous se lit sur `start_date`, par une lecture ordinaire :
    // la date de début d'un exercice qui porte des écritures ne change pas.
    let mut ordered: Vec<(i64, NaiveDate)> = Vec::new();
    if !fy_ids.is_empty() {
        let sql = format!(
            "SELECT id, start_date FROM fiscal_years WHERE company_id = ? AND id IN ({})",
            placeholders(fy_ids.len())
        );
        let mut q = sqlx::query_as::<_, (i64, NaiveDate)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
        for id in &fy_ids {
            q = q.bind(id);
        }
        ordered = q.fetch_all(&mut **tx).await.map_err(map_db_error)?;
        ordered.sort_by_key(|(id, start)| (*start, *id));
    }

    // (a) Tous les exercices de l'ensemble, verrouillés par `start_date`
    //     croissant, leur statut lu sous ce verrou — avant toute recherche
    //     d'exercice postérieur, pour que l'ordre des verrous reste celui de la
    //     clôture (revue P1, A-5).
    //     ⚠️ Réserve (revue P2, P2-1, #1218) : l'ordre est croissant sur les
    //     exercices de l'ENSEMBLE, non sur les exercices intermédiaires. Un
    //     exercice ouvert situé entre deux exercices de l'ensemble, sans écriture
    //     de la pièce, n'est verrouillé qu'en (b), par le balayage de
    //     `find_later_closed_in_tx` — après l'exercice suivant de l'ensemble. Un
    //     `PUT` d'écriture dans cet exercice intermédiaire peut alors former un
    //     cycle avec le geste ; InnoDB le détecte, et la route le rejoue
    //     (`retry_on_deadlock`, `Rejouee`) : un rejeu, jamais une écriture
    //     fausse.
    let mut locked_years: Vec<(i64, String, NaiveDate, bool)> = Vec::new();
    for (fy_id, _) in &ordered {
        let (name, start_date, status): (String, NaiveDate, String) = sqlx::query_as(
            "SELECT name, start_date, status FROM fiscal_years \
             WHERE id = ? AND company_id = ? FOR UPDATE",
        )
        .bind(fy_id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| DbError::Invariant(format!("exercice {fy_id} introuvable")))?;
        locked_years.push((*fy_id, name, start_date, status == "Closed"));
    }

    // (b) Pour chaque exercice resté ouvert, le plus proche exercice postérieur
    //     clos (lecture verrouillante). L'exercice exposé est nommé par
    //     l'exercice **clos en cause** — le sien, ou ce postérieur —, comme le
    //     garde de la modification d'une écriture (`journal_entries.rs`,
    //     `LaterFiscalYearClosed { fiscal_year_name: later.name }`).
    //     Résultat par exercice : `(id, nom, début, clos, postérieur clos)`.
    type ExerciceLu = (i64, String, NaiveDate, bool, Option<(i64, String)>);
    let mut years: Vec<ExerciceLu> = Vec::with_capacity(locked_years.len());
    for (fy_id, name, start_date, closed) in locked_years {
        let later = if closed {
            None
        } else {
            fiscal_years::find_later_closed_in_tx(tx, company_id, start_date)
                .await?
                .map(|later| (later.id, later.name))
        };
        years.push((fy_id, name, start_date, closed, later));
    }

    // (c) Les bornes de gel des comptes de toutes les lignes reçues, en partagé,
    //     après les exercices (aucune lecture sans ligne).
    let account_ids: Vec<i64> = lines.iter().map(|l| l.account_id).collect();
    let bounds = super::accounts::freeze_bounds_in_tx(
        tx,
        company_id,
        &account_ids,
        super::journal_entries::Lecture::Verrouillante,
    )
    .await?;

    // (d) Les faits des décomptes de TVA (Story 84-2), en partagé, après les
    //     exercices et les comptes.
    let entry_ids: Vec<i64> = entries.iter().map(|e| e.id).collect();
    let dates: Vec<NaiveDate> = entries.iter().map(|e| e.entry_date).collect();
    let tva = super::vat_returns::filed_freeze_facts_in_tx(
        tx,
        company_id,
        &entry_ids,
        &dates,
        super::journal_entries::Lecture::Verrouillante,
    )
    .await?;

    entries
        .iter()
        .map(|e| {
            let (_, name, start, closed, later) = years
                .iter()
                .find(|(id, ..)| *id == e.fiscal_year_id)
                .ok_or_else(|| {
                    DbError::Invariant(format!("exercice {} introuvable", e.fiscal_year_id))
                })?;
            let mut comptes: Vec<i64> = lines
                .iter()
                .filter(|l| l.entry_id == e.id)
                .map(|l| l.account_id)
                .collect();
            comptes.sort_unstable();
            comptes.dedup();
            let accounts = bounds
                .iter()
                .filter(|(id, _, _)| comptes.contains(id))
                .cloned()
                .collect();
            let couvre =
                |debut: NaiveDate, fin: NaiveDate| debut <= e.entry_date && e.entry_date <= fin;
            Ok(EntryGelFacts {
                entry_id: e.id,
                entry_date: e.entry_date,
                fiscal_year_id: e.fiscal_year_id,
                fiscal_year_start: *start,
                account_ids: comptes,
                coded: lines
                    .iter()
                    .any(|l| l.entry_id == e.id && l.vat_code_id.is_some()),
                facts: GelFacts {
                    fiscal_year: Some(FiscalYearFact {
                        closed: *closed,
                        name: Some(name.clone()),
                    }),
                    later_closed: later.clone(),
                    books_locked_through,
                    accounts,
                    vat_returns_filed: tva
                        .filed
                        .iter()
                        .filter(|d| couvre(d.period_start, d.period_end))
                        .cloned()
                        .collect(),
                    vat_returns_counting: tva.counting_of(e.id),
                    vat_periods_reopened: tva
                        .reopened
                        .iter()
                        .filter(|r| couvre(r.period_start, r.period_end))
                        .cloned()
                        .collect(),
                },
            })
        })
        .collect()
}

/// Le refus de l'étape 7 : rien si aucune écriture exposée ne changerait ;
/// sinon `403` pour qui n'est pas un Administrateur en session
/// (`may_acknowledge` faux), quel que soit l'accusé, et `409` pour un
/// Administrateur qui n'a pas accusé.
pub fn refuse_if_exposed(
    exposure: &ClosedPeriodExposure,
    may_acknowledge: bool,
    acknowledge: bool,
) -> Result<(), DbError> {
    if exposure.entry_count == 0 {
        return Ok(());
    }
    if !may_acknowledge {
        return Err(DbError::ProjectReassignmentClosedPeriodAdminOnly(
            exposure.clone(),
        ));
    }
    if !acknowledge {
        return Err(DbError::ProjectReassignmentClosedPeriod(exposure.clone()));
    }
    Ok(())
}

/// Étape 8 — toutes les lignes des écritures `entry_ids` prennent `project_id`
/// (un `NULL` compris), et la `version` de chacune augmente d'une unité. Rien
/// d'autre ne change.
pub async fn reassign_lines_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_ids: &[i64],
    project_id: Option<i64>,
) -> Result<(), DbError> {
    if entry_ids.is_empty() {
        return Ok(());
    }
    let placeholders = placeholders(entry_ids.len());
    let sql =
        format!("UPDATE journal_entry_lines SET project_id = ? WHERE entry_id IN ({placeholders})");
    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str())).bind(project_id);
    for id in entry_ids {
        q = q.bind(id);
    }
    q.execute(&mut **tx).await.map_err(map_db_error)?;

    let sql = format!(
        "UPDATE journal_entries SET version = version + 1 \
         WHERE company_id = ? AND id IN ({placeholders})"
    );
    let mut q = sqlx::query(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in entry_ids {
        q = q.bind(id);
    }
    let done = q.execute(&mut **tx).await.map_err(map_db_error)?;
    if done.rows_affected() != entry_ids.len() as u64 {
        return Err(DbError::Invariant(
            "changement de compte analytique : version d'écriture non incrémentée".into(),
        ));
    }
    Ok(())
}

/// Étape 8 — **une trace par écriture modifiée** (Story 110-3, #1450) : action
/// `journal_entry.project_reassigned`, entité `journal_entry`, au nom de
/// l'`acteur` (la clé d'API quand il y en a une), dans la transaction du geste.
/// Elle se lit dans l'*Historique* de l'écriture ; la trace de la facture
/// (`invoice.project_reassigned`) reste, écrite **après** celles-ci.
///
/// `changed_ids` : les écritures dont une ligne ne portait pas `to_project_id`
/// (celles de [`reassign_lines_in_tx`]) ; `lines` : les lignes verrouillées
/// **avant** l'`UPDATE` (leur compte antérieur est `fromProjectId`).
///
/// Les `details` sont construits **une fois** et répétés tels quels dans toutes
/// les traces du geste (schéma unique sous ce code, réservé aussi à la Story
/// 48-2a, qui y ajoute `visitedEntryId` à la place de `invoiceId`) :
/// `{ invoiceId, lines: [{ entryId, lineId, fromProjectId, toProjectId }],
/// journalEntryIds, closedPeriodsAcknowledged }`. `lines` ne porte que les
/// lignes **qui changent** (compte différent de la cible, `NULL` compris),
/// de toutes les écritures changées, par `lineId` croissant ;
/// `closedPeriodsAcknowledged` est celui du **geste** (une écriture exposée a
/// changé), non celui de l'écriture.
///
/// Les traces s'écrivent par identifiant d'écriture croissant ; un échec fait
/// échouer le geste entier (même `tx`).
pub async fn audit_reassigned_entries_in_tx(
    tx: &mut Transaction<'_, MySql>,
    acteur: Acteur,
    changed_ids: &[i64],
    lines: &[LockedLine],
    to_project_id: Option<i64>,
    invoice_id: i64,
    closed_periods_acknowledged: bool,
) -> Result<(), DbError> {
    if changed_ids.is_empty() {
        return Ok(());
    }
    let changed_lines: Vec<serde_json::Value> = lines
        .iter()
        .filter(|l| changed_ids.contains(&l.entry_id) && l.project_id != to_project_id)
        .map(|l| {
            serde_json::json!({
                "entryId": l.entry_id,
                "lineId": l.id,
                "fromProjectId": l.project_id,
                "toProjectId": to_project_id,
            })
        })
        .collect();
    let details = serde_json::json!({
        "invoiceId": invoice_id,
        "lines": changed_lines,
        "journalEntryIds": changed_ids,
        "closedPeriodsAcknowledged": closed_periods_acknowledged,
    });
    for entry_id in changed_ids {
        audit_log::insert_in_tx(
            tx,
            NewAuditLogEntry::par(
                acteur,
                "journal_entry.project_reassigned",
                "journal_entry",
                *entry_id,
                Some(details.clone()),
            ),
        )
        .await?;
    }
    Ok(())
}

/// Change le compte analytique d'une **facture client**, quel que soit son
/// statut, et de toutes ses écritures : la vente, les règlements (rapprochés
/// compris) et le solde du reste d'une facture payée ; la vente et l'avoir
/// d'une facture annulée (Story 36-16a, #1167).
///
/// - `version` est celle de la facture, exigée : périmée → `409
///   OPTIMISTIC_LOCK_CONFLICT`, même si le compte ne change pas.
/// - **Règlement groupé** (Story 43-6, #823) — un règlement de la facture porte
///   une ligne attribuée : son écriture porte aussi la banque, l'écart éventuel
///   et les créances des autres factures, que le geste réécrirait. → `409
///   PROJECT_REASSIGNMENT_GROUPED_SETTLEMENT`, juste après la version, avant
///   le « rien à faire » et tout autre refus ; rien n'est écrit. Après
///   l'annulation du rapprochement du groupe, la facture redevient
///   réimputable.
/// - **Rien à faire** — la facture et toutes les lignes portent déjà
///   `project_id` — : rien n'est écrit, ni version, ni audit (`200`).
/// - Sinon la `version` de la facture augmente d'une unité. ⛔ **C'est ce qui
///   protège l'encaissement par rapprochement** : il lit la facture sans verrou
///   et ne l'écrit qu'à `version = ?` (`routes/reconciliation.rs`, invariant
///   « tout écrit qui change le reste dû incrémente `version` ») ; une
///   acceptation fondée sur un instantané antérieur au geste est refusée en
///   `race_during_update`, et l'écriture à l'ancien compte n'est pas
///   conservée.
/// - `may_acknowledge` dit si l'auteur est un Administrateur **en session**
///   (pas une clé d'API) ; `acknowledge`, s'il a accusé l'avertissement de
///   période close. Cf. [`refuse_if_exposed`].
/// - Les traces sont écrites **avant le `COMMIT`**, par l'`acteur` (la clé d'API
///   quand il y en a une) : d'abord une `journal_entry.project_reassigned` par
///   écriture modifiée ([`audit_reassigned_entries_in_tx`]), puis
///   `invoice.project_reassigned` (la facture, toujours, même brouillon) ; un
///   échec de l'une d'elles fait échouer le geste entier.
#[allow(clippy::too_many_arguments)]
pub async fn reassign_invoice(
    pool: &MySqlPool,
    acteur: Acteur,
    may_acknowledge: bool,
    company_id: i64,
    invoice_id: i64,
    project_id: Option<i64>,
    version: i32,
    acknowledge: bool,
) -> Result<ReassignedInvoice, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;

    // (1) La sentinelle, et la borne du verrou des livres sous elle.
    let books_locked_through = lock_company_sentinel_in_tx(&mut tx, company_id).await?;

    // (2) La facture, puis sa version.
    let (from_project_id, current_version, sale_entry_id): (Option<i64>, i32, Option<i64>) =
        sqlx::query_as(
            "SELECT project_id, version, journal_entry_id FROM invoices \
             WHERE id = ? AND company_id = ? FOR UPDATE",
        )
        .bind(invoice_id)
        .bind(company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(map_db_error)?
        .ok_or(DbError::NotFound)?;
    if current_version != version {
        return Err(DbError::OptimisticLockConflict);
    }

    // (3) L'ensemble, relu sous verrou après la facture : la vente, les
    //     règlements (et le solde du reste), l'avoir.
    let mut base_ids: Vec<i64> = sale_entry_id.into_iter().collect();
    let settlements: Vec<(i64, Option<i64>)> = sqlx::query_as(
        "SELECT journal_entry_id, journal_entry_line_id FROM invoice_settlements \
         WHERE invoice_id = ? AND company_id = ? ORDER BY id FOR UPDATE",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(map_db_error)?;
    // (3 bis) Story 43-6 — un règlement groupé (ligne attribuée) : l'écriture
    //     porte la banque et les autres factures ; refus, avant tout verrou de
    //     ligne et avant le « rien à faire ».
    if let Some(journal_entry_id) = settlements
        .iter()
        .filter(|(_, line)| line.is_some())
        .map(|(entry, _)| *entry)
        .min()
    {
        return Err(DbError::ProjectReassignmentGroupedSettlement {
            invoice_id,
            journal_entry_id,
        });
    }
    base_ids.extend(settlements.into_iter().map(|(entry, _)| entry));
    let credit_notes: Vec<Option<i64>> = sqlx::query_scalar(
        "SELECT journal_entry_id FROM credit_notes \
         WHERE invoice_id = ? AND company_id = ? ORDER BY id FOR UPDATE",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(map_db_error)?;
    base_ids.extend(credit_notes.into_iter().flatten());
    let ids = entry_ids_in_tx(&mut tx, company_id, &base_ids, false).await?;

    // (4) En-têtes et lignes, puis « rien à faire ».
    let (entries, lines) = lock_entries_and_lines_in_tx(&mut tx, company_id, &ids).await?;
    let changing = entries_that_change(&entries, &lines, project_id);
    if from_project_id == project_id && changing.is_empty() {
        let read = read_invoice_in_tx(&mut tx, company_id, invoice_id, Vec::new()).await?;
        tx.commit().await.map_err(map_db_error)?;
        return Ok(read);
    }

    // (5) Le compte visé, seulement s'il diffère de l'actuel (un compte actuel
    //     archivé, visé de nouveau, réaligne les lignes sans refus).
    if project_id != from_project_id
        && let Some(target) = project_id
    {
        projects::validate_taggable_in_tx(&mut tx, company_id, &[target]).await?;
    }

    // (6) et (7) L'exposition à une période close, et son refus.
    let exposure =
        period_exposure_in_tx(&mut tx, company_id, &changing, books_locked_through).await?;
    // (6 bis) Story 88-1b (AC-8) — une écriture qui changerait, gelée
    //     complètement : refus, avant celui de l'exposition (C-1b-4).
    refuse_if_frozen(&mut tx, company_id, &changing, &lines).await?;
    refuse_if_exposed(&exposure, may_acknowledge, acknowledge)?;

    // (8) Les écritures, la facture, l'audit.
    let changed_ids: Vec<i64> = changing.iter().map(|e| e.id).collect();
    reassign_lines_in_tx(&mut tx, company_id, &changed_ids, project_id).await?;
    let marked = sqlx::query(
        "UPDATE invoices SET project_id = ?, version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ?",
    )
    .bind(project_id)
    .bind(invoice_id)
    .bind(company_id)
    .execute(&mut *tx)
    .await
    .map_err(map_db_error)?;
    if marked.rows_affected() != 1 {
        return Err(DbError::Invariant(
            "changement de compte analytique : la facture n'a pas pu être mise à jour".into(),
        ));
    }
    // Les traces des écritures modifiées d'abord, puis celle de la facture
    // (Story 110-3) : même transaction, même acteur.
    audit_reassigned_entries_in_tx(
        &mut tx,
        acteur,
        &changed_ids,
        &lines,
        project_id,
        invoice_id,
        exposure.entry_count > 0,
    )
    .await?;
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::par(
            acteur,
            "invoice.project_reassigned",
            "invoice",
            invoice_id,
            Some(serde_json::json!({
                "fromProjectId": from_project_id,
                "toProjectId": project_id,
                "journalEntryIds": changed_ids,
                "closedPeriodsAcknowledged": exposure.entry_count > 0,
            })),
        ),
    )
    .await?;

    let read = read_invoice_in_tx(&mut tx, company_id, invoice_id, changed_ids).await?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(read)
}

/// La facture, ses lignes, le réglé et le reste dû, lus dans la transaction du
/// geste — la réponse égale le `GET` qui la suit, sans seconde lecture après le
/// `COMMIT` (patron de la Story 33-6, #450).
async fn read_invoice_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    invoice_id: i64,
    journal_entry_ids: Vec<i64>,
) -> Result<ReassignedInvoice, DbError> {
    let (invoice, lines) = invoices::find_with_lines_in_tx(&mut *tx, company_id, invoice_id)
        .await?
        .ok_or_else(|| {
            DbError::Invariant(format!(
                "facture {invoice_id} introuvable dans la transaction de son changement de compte analytique"
            ))
        })?;
    let amount_settled = invoice_settlements::amount_settled(&mut **tx, invoice_id).await?;
    let amount_due = invoice_settlements::amount_due(&mut **tx, invoice_id).await?;
    Ok(ReassignedInvoice {
        invoice,
        lines,
        amount_settled,
        amount_due,
        journal_entry_ids,
    })
}

/// `?, ?, …` pour une liste `IN (…)` de `n` éléments (`n ≥ 1`).
fn placeholders(n: usize) -> String {
    vec!["?"; n].join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: i64) -> LockedEntry {
        LockedEntry {
            id,
            fiscal_year_id: 1,
            entry_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        }
    }

    fn line(id: i64, entry_id: i64, project_id: Option<i64>) -> LockedLine {
        LockedLine {
            id,
            entry_id,
            project_id,
            account_id: 1,
            vat_code_id: None,
        }
    }

    #[test]
    fn an_entry_changes_when_one_of_its_lines_differs_null_included() {
        let entries = [entry(1), entry(2), entry(3)];
        let lines = [
            line(1, 1, Some(7)),
            line(2, 1, Some(7)),
            line(3, 2, Some(7)),
            line(4, 2, None),
            line(5, 3, Some(8)),
        ];
        let ids: Vec<i64> = entries_that_change(&entries, &lines, Some(7))
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(ids, vec![2, 3]);
        let ids: Vec<i64> = entries_that_change(&entries, &lines, None)
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(
            ids,
            vec![1, 2, 3],
            "retirer le compte change toute ligne qui en porte un"
        );
    }

    fn exposure(entry_count: usize) -> ClosedPeriodExposure {
        ClosedPeriodExposure {
            entry_count,
            fiscal_years: vec!["2025".into()],
            locked_through: None,
        }
    }

    #[test]
    fn nothing_exposed_is_never_refused() {
        assert!(refuse_if_exposed(&exposure(0), false, false).is_ok());
    }

    #[test]
    fn a_non_admin_is_refused_with_or_without_acknowledgement() {
        for ack in [false, true] {
            assert!(matches!(
                refuse_if_exposed(&exposure(2), false, ack),
                Err(DbError::ProjectReassignmentClosedPeriodAdminOnly(e)) if e.entry_count == 2
            ));
        }
    }

    #[test]
    fn an_admin_must_acknowledge() {
        assert!(matches!(
            refuse_if_exposed(&exposure(1), true, false),
            Err(DbError::ProjectReassignmentClosedPeriod(_))
        ));
        assert!(refuse_if_exposed(&exposure(1), true, true).is_ok());
    }

    #[test]
    fn placeholders_match_the_count() {
        assert_eq!(placeholders(1), "?");
        assert_eq!(placeholders(3), "?, ?, ?");
    }
}
