//! Le recodage des lignes sans code TVA — lecture, aperçu et lot (Story 82-3b ;
//! conception TVA § 8 points 2 et 4, § 11 risques 7 et 8).
//!
//! # La lecture ([`lire_page`])
//!
//! Sur une période à partir de la **première année assujettie réglée**
//! ([`premiere_annee_assujettie_reglee`]) et des comptes choisis
//! ([`comptes_selectionnes`]), les écritures qui portent au moins une ligne
//! **sans code TVA** sur un de ces comptes, par (`entry_date`, `id`), paginées
//! par curseur ; pour chacune, **toutes** ses lignes, la proposition des
//! candidates ([`kesh_core::accounting::vat_lines::proposer_code`], raisons sans
//! proposition de [`kesh_core::accounting::vat_recoding`]), le verdict des gels
//! du geste `VatAttributes` ([`super::journal_entries::screen_freeze_facts_many`])
//! et les contrôles de TVA **à blanc** de l'écriture après pose des codes
//! proposés ([`kesh_core::accounting::vat_lines::controler_lignes`]). Lecture
//! **sans verrou**, dans la transaction de lecture de l'appelant, en un nombre
//! de requêtes **borné** par page (non par écriture). **L'écran conseille, le
//! geste tranche.**
//!
//! # Le lot ([`appliquer_lot`], [`GesteRecodage`])
//!
//! Une transaction, la sentinelle de société prise une fois, les écritures par
//! `entryId` croissant, **un point de sauvegarde par élément**, nommé par son
//! **rang** (jamais par une donnée reçue). Pour chaque écriture,
//! [`apply_entry_in_tx`] lit sous verrou l'état sur lequel attribuer les
//! groupes, refuse ce que le recodage refuse (borne basse, année en reçu, TDFN
//! ou taux forfaitaire avec ligne de TVA, ligne déjà codée), puis appelle le
//! geste « attributs de ligne » ([`super::line_attributes::apply_in_tx`]), qui
//! juge `version`, lignes, réévaluation, gels, accusé et contrôles de TVA,
//! écrit en place et trace l'audit. Un refus d'élément
//! ([`refus_d_element`]) annule son point de sauvegarde et passe au suivant ;
//! toute autre erreur — **un interblocage d'abord** — remonte au lot entier,
//! que la route rejoue.
//!
//! **Ordre des verrous** : sentinelle `companies`, puis, écriture par écriture
//! (par `id` croissant), l'écriture et ses lignes `FOR UPDATE`, ses exercices
//! `FOR UPDATE`, les comptes de ses lignes en partagé (ordre de 82-2a). L'ordre
//! global n'est donc pas celui de la réaffectation analytique (36-16a :
//! toutes les écritures, puis les exercices par `start_date`) : un cycle est
//! possible, borné par le rejeu (`docs/MULTI-TENANT-SCOPING-PATTERNS.md`,
//! Pattern 5). Les verrous d'un élément refusé restent tenus jusqu'au `COMMIT`
//! (InnoDB ne les libère pas au `ROLLBACK TO SAVEPOINT`).
//!
//! Les pièces de lecture, la boucle de lot et [`refus_d_element`] sont
//! **génériques sur l'élément** : la route de l'appariement (Story 82-4) les
//! réemploie (C-82-3b-16, C-82-3b-17).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::future::Future;

use chrono::NaiveDate;
use kesh_core::accounting::freezes::{Gesture, Verdict};
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_lines::{
    self as core_vat_lines, AvertissementTva, CodeLu, EntreeProposition, LigneACoder, LineVat,
    RefusTva, SourceProposition, TauxALaDate, VatLineRole,
};
use kesh_core::accounting::vat_recoding::{
    self as core_recodage, Appariement, EntreeAppariement, FaitsEcriture, LigneCodee,
    LigneEcriture, Paire, RaisonSansProposition,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, StatutTva, premiere_annee_assujettie_reglee, statut_a_la_date,
};
use kesh_core::chart_of_accounts::{AccountRole, AccountType};
use sqlx::{MySql, MySqlConnection, Transaction};

use crate::entities::{JournalEntry, JournalEntryLine};
use crate::errors::{DbError, ModificationGuard, RefusRecodage, ReversalBlocker, map_db_error};
use crate::repositories::journal_entries::{
    ENTRY_COLUMNS, LINE_OWN_COLUMNS, Lecture, est_ligne_de_reevaluation,
};
use crate::repositories::line_attributes::{
    self, AppliedEntry, Change, Ctx, EntryAttributesChange, LineAttributesChange,
};
use crate::repositories::{vat_codes, vat_lines, vat_rates, vat_settings};

/// Écritures au plus par lot (`POST /vat-recoding/apply`, C-82-3b-5).
pub const MAX_RECODING_ENTRIES: usize = 200;
/// Lignes au plus par lot, toutes écritures comptées (C-82-3b-5).
pub const MAX_RECODING_LINES: usize = 1000;
/// Lignes au plus par page de lecture, **toutes** lignes des écritures
/// comptées : la page s'arrête avant l'écriture qui dépasserait (la première
/// est toujours rendue ; une écriture porte au plus 500 lignes).
pub const MAX_RECODING_PAGE_LINES: usize = 5000;

/// `?, ?, …` pour une liste `IN (…)` de `n ≥ 1` éléments.
fn marques(n: usize) -> String {
    vec!["?"; n].join(", ")
}

// ---------------------------------------------------------------------------
// Réglages et borne basse
// ---------------------------------------------------------------------------

/// Les inscriptions et les réglages d'année de la société, convertis pour
/// `kesh-core`, lus dans la transaction de l'appelant. Une énumération
/// inconnue d'une année est un invariant rompu.
pub async fn reglages_on(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<(Vec<Inscription>, Vec<ReglageAnnee>), DbError> {
    let (registrations, years) = vat_settings::load_for_company_on(conn, company_id).await?;
    let inscriptions = registrations.iter().map(|r| r.inscription()).collect();
    let annees = years
        .iter()
        .map(|y| {
            y.reglage().ok_or_else(|| {
                DbError::Invariant(format!("vat_years {} : énumération inconnue", y.id))
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((inscriptions, annees))
}

/// Le 1er janvier d'une année.
fn premier_janvier(year: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(NaiveDate::MIN)
}

/// Le refus de la borne basse pour une date, `None` si la date est dans la
/// période recodable (Story 82-3b, AC-2, AC-4 pas 2).
pub fn refus_de_borne(premiere: Option<i32>, date: NaiveDate) -> Option<DbError> {
    match premiere {
        None => Some(DbError::VatRecodingRefused(
            RefusRecodage::BeforeFirstYear { year: None },
        )),
        Some(y) if date < premier_janvier(y) => Some(DbError::VatRecodingRefused(
            RefusRecodage::BeforeFirstYear { year: Some(y) },
        )),
        Some(_) => None,
    }
}

// ---------------------------------------------------------------------------
// Sélection des comptes
// ---------------------------------------------------------------------------

/// Un compte cité que le filtre refuse (`400 VALIDATION_ERROR` nommant
/// `accountIds`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompteRefuse {
    /// Inconnu ou d'une autre société.
    Inconnu(i64),
    /// Un compte de TVA : ses lignes relèvent de l'appariement (Story 82-4).
    CompteDeTva(i64),
}

/// Les comptes du filtre (AC-2) : `None` = les comptes de la société qui
/// portent un défaut (`default_vat_code_id IS NOT NULL`), archivés compris,
/// hors comptes de TVA ; `Some(ids)` = ces comptes, chacun de la société et
/// hors comptes de TVA, sinon le premier refusé (par `id`). Lecture ordinaire.
pub async fn comptes_selectionnes(
    conn: &mut MySqlConnection,
    company_id: i64,
    account_ids: Option<&[i64]>,
) -> Result<Result<Vec<i64>, CompteRefuse>, DbError> {
    let lus: Vec<(i64, Option<String>, String)> = match account_ids {
        None => sqlx::query_as(
            "SELECT id, role, account_type FROM accounts \
             WHERE company_id = ? AND default_vat_code_id IS NOT NULL ORDER BY id",
        )
        .bind(company_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(map_db_error)?,
        Some([]) => Vec::new(),
        Some(ids) => {
            let sql = format!(
                "SELECT id, role, account_type FROM accounts \
                 WHERE company_id = ? AND id IN ({}) ORDER BY id",
                marques(ids.len())
            );
            let mut q = sqlx::query_as(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
            for id in ids {
                q = q.bind(id);
            }
            q.fetch_all(&mut *conn).await.map_err(map_db_error)?
        }
    };
    if let Some(ids) = account_ids {
        let mut tries = ids.to_vec();
        tries.sort_unstable();
        tries.dedup();
        if let Some(absent) = tries
            .iter()
            .find(|id| !lus.iter().any(|(l, _, _)| l == *id))
        {
            return Ok(Err(CompteRefuse::Inconnu(*absent)));
        }
    }
    let mut out = Vec::with_capacity(lus.len());
    for (id, role, account_type) in lus {
        let (role, _) = vat_lines::role_et_type(role.as_deref(), &account_type)?;
        if role.is_some_and(|r| r.is_vat_account()) {
            if account_ids.is_some() {
                return Ok(Err(CompteRefuse::CompteDeTva(id)));
            }
            continue;
        }
        out.push(id);
    }
    Ok(Ok(out))
}

// ---------------------------------------------------------------------------
// La page
// ---------------------------------------------------------------------------

/// Le filtre d'une page.
#[derive(Debug, Clone)]
pub struct FiltrePage<'a> {
    pub from: NaiveDate,
    pub to: NaiveDate,
    /// Les comptes retenus ([`comptes_selectionnes`]).
    pub comptes: &'a [i64],
    /// Reprise après l'écriture `(date, id)` de la page précédente.
    pub apres: Option<(NaiveDate, i64)>,
    /// Écritures par page (1 à 200, jugé par la route).
    pub limit: usize,
}

/// La proposition d'une ligne candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropositionLigne {
    /// Un code proposé, sa source et le groupe qu'il prendrait.
    Code {
        code_id: i64,
        source: SourceProposition,
        group: i16,
    },
    /// Aucune proposition, et pourquoi.
    Aucune(RaisonSansProposition),
}

/// Une ligne d'une écriture listée.
#[derive(Debug, Clone)]
pub struct LigneListee {
    pub line: JournalEntryLine,
    pub account_number: String,
    /// La ligne est une candidate du filtre (sans code, compte retenu).
    pub candidate: bool,
    /// Candidates seulement.
    pub proposal: Option<PropositionLigne>,
}

/// Une écriture listée.
#[derive(Debug, Clone)]
pub struct EcritureListee {
    pub entry: JournalEntry,
    pub reverses_entry_number: Option<i64>,
    /// L'écriture qui contre-passe celle-ci : `(id, numéro)`.
    pub reversed_by: Option<(i64, i64)>,
    /// Le verdict des gels pour le geste `VatAttributes` (conseil).
    pub vat_attributes: Verdict,
    pub fx_revaluation: bool,
    /// Les contrôles à blanc : avertissements, ou le refus de 81-4b.
    pub check: Result<Vec<AvertissementTva>, RefusTva>,
    pub lines: Vec<LigneListee>,
}

/// Une page de la lecture.
#[derive(Debug, Clone)]
pub struct PageRecodage {
    pub first_assessed_year: Option<i32>,
    /// Les candidates du **filtre entier** (non de la page).
    pub lines_without_code: i64,
    pub entries: Vec<EcritureListee>,
    pub next_cursor: Option<(NaiveDate, i64)>,
}

/// Ce qu'on lit d'un compte d'une ligne de la page.
#[derive(Debug, Clone)]
struct CompteLu {
    number: String,
    default_vat_code_id: Option<i64>,
    role: Option<AccountRole>,
    account_type: AccountType,
}

/// Les codes de la société lus pour la page : chaque code, et les
/// équivalences de chaque code (méthode, cible, cible lue).
struct CodesLus {
    codes: HashMap<i64, CodeLu>,
    equivalences: HashMap<i64, Vec<(VatMethod, i64, CodeLu)>>,
    /// Story 86-3 (AC-3b) — les codes qui portent une activité
    /// (`vat_codes.activity_id`), tirés de la même lecture.
    codes_a_activite: Vec<i64>,
}

impl CodesLus {
    /// Story 86-9 (R-10, revue P1 M1) — les avertissements à blanc `w`, suivis de
    /// ceux des lignes que le formulaire ne comptera pas, par la fonction de la
    /// saisie (`controler_tva_in_tx`) : l'aperçu dit ce que l'écriture dira.
    fn avec_lignes_non_servies(
        &self,
        mut w: Vec<AvertissementTva>,
        lignes: &[LigneACoder],
        statut: &StatutTva,
    ) -> Vec<AvertissementTva> {
        let a_activite: HashSet<i64> = self.codes_a_activite.iter().copied().collect();
        w.extend(core_vat_lines::avertissements_lignes_non_servies(
            lignes,
            statut,
            &self.codes,
            &a_activite,
        ));
        w
    }
}

async fn lire_codes(tx: &mut Transaction<'_, MySql>, company_id: i64) -> Result<CodesLus, DbError> {
    let mut codes = HashMap::new();
    let mut codes_a_activite = Vec::new();
    for c in vat_codes::list_by_company_in_tx(tx, company_id, true).await? {
        if c.activity_id.is_some() {
            codes_a_activite.push(c.id);
        }
        codes.insert(c.id, vat_lines::code_lu(&c)?);
    }
    let mut equivalences: HashMap<i64, Vec<(VatMethod, i64, CodeLu)>> = HashMap::new();
    for e in vat_codes::list_equivalences_by_company_in_tx(tx, company_id).await? {
        let (Some(methode), Some(cible)) = (e.method(), codes.get(&e.equivalent_code_id)) else {
            continue;
        };
        equivalences.entry(e.code_id).or_default().push((
            methode,
            e.equivalent_code_id,
            cible.clone(),
        ));
    }
    Ok(CodesLus {
        codes,
        equivalences,
        codes_a_activite,
    })
}

/// La proposition d'une candidate avant l'attribution des groupes : le code et
/// sa source, ou la raison sans proposition.
type PropositionBrute = Result<(i64, SourceProposition), RaisonSansProposition>;

/// Les périodes de taux de la page, par juridiction : lues **une fois** pour
/// l'intervalle des dates de la page ([`vat_rates::periodes_des_categories`]),
/// puis résolues date par date en mémoire ([`vat_rates::taux_resolu`]) —
/// aucune lecture par date (revue de code P1, M-1).
type PeriodesTaux = HashMap<Juridiction, Vec<crate::entities::VatRate>>;

/// Lit les périodes de taux de toutes les catégories des codes de la société,
/// pour `[du, au]` : une requête par juridiction présente parmi les codes (une
/// seule aujourd'hui), quel que soit le nombre de dates de la page.
async fn lire_periodes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    codes: &HashMap<i64, CodeLu>,
    du: NaiveDate,
    au: NaiveDate,
) -> Result<PeriodesTaux, DbError> {
    let mut categories: BTreeMap<Juridiction, Vec<String>> = BTreeMap::new();
    for c in codes.values() {
        if let Some(cat) = &c.rate_category {
            categories
                .entry(c.jurisdiction)
                .or_default()
                .push(cat.clone());
        }
    }
    let mut out = HashMap::new();
    for (j, mut cats) in categories {
        cats.sort_unstable();
        cats.dedup();
        let p = vat_rates::periodes_des_categories(&mut **tx, company_id, j, &cats, du, au).await?;
        out.insert(j, p);
    }
    Ok(out)
}

/// Lit une page (AC-2, AC-3), dans la transaction de lecture de l'appelant,
/// sans verrou. `from` avant le 1er janvier de la première année assujettie
/// réglée → [`DbError::VatRecodingRefused`] (`BeforeFirstYear`) ; aucune année
/// → page vide (`first_assessed_year: None`).
pub async fn lire_page(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    filtre: &FiltrePage<'_>,
) -> Result<PageRecodage, DbError> {
    let s = selectionner(tx, company_id, filtre).await?;
    let entries = if s.ids.is_empty() {
        Vec::new()
    } else {
        projeter(
            tx,
            company_id,
            &s.ids,
            filtre.comptes,
            &s.inscriptions,
            &s.annees,
        )
        .await?
    };
    Ok(PageRecodage {
        first_assessed_year: s.first_assessed_year,
        lines_without_code: s.total,
        entries,
        next_cursor: s.next_cursor,
    })
}

/// La sélection d'une page, commune au recodage et à l'appariement (Story
/// 82-4a, C-82-4a-2) : la borne basse, le compte des lignes **sans code** du
/// filtre entier sur les comptes retenus, les écritures de la page qui en
/// portent au moins une (par date puis `id`, reprise après le curseur, au plus
/// `limit`, et au plus [`MAX_RECODING_PAGE_LINES`] lignes), et les réglages lus.
struct Selection {
    first_assessed_year: Option<i32>,
    total: i64,
    ids: Vec<i64>,
    next_cursor: Option<(NaiveDate, i64)>,
    inscriptions: Vec<Inscription>,
    annees: Vec<ReglageAnnee>,
}

/// Story tva4b-1 (AC-20) — le prédicat qui écarte l'écriture de décompte d'un
/// décompte de TVA (alias `je`) : écrit une fois, lu par les deux requêtes de
/// [`selectionner`]. Revue de code P1 (M1) : la paire d'une comptabilisation
/// annulée (l'écriture annulée et sa contre-passation, nommées par
/// `vat_return_settlement_cancellations`) est écartée de même — le geste la
/// refuserait aussi (`line_attributes` 5 bis).
const HORS_ECRITURE_DE_DECOMPTE: &str = "NOT EXISTS (SELECT 1 FROM vat_returns vr \
     WHERE vr.company_id = je.company_id AND vr.settlement_entry_id = je.id) \
     AND NOT EXISTS (SELECT 1 FROM vat_return_settlement_cancellations vc \
     WHERE vc.company_id = je.company_id AND vc.journal_entry_id = je.id) \
     AND NOT EXISTS (SELECT 1 FROM vat_return_settlement_cancellations vc \
     WHERE vc.company_id = je.company_id AND vc.reversal_entry_id = je.id)";

async fn selectionner(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    filtre: &FiltrePage<'_>,
) -> Result<Selection, DbError> {
    let (inscriptions, annees) = reglages_on(tx, company_id).await?;
    let premiere = premiere_annee_assujettie_reglee(&inscriptions, &annees);
    let vide = |first_assessed_year, inscriptions, annees| Selection {
        first_assessed_year,
        total: 0,
        ids: Vec::new(),
        next_cursor: None,
        inscriptions,
        annees,
    };
    let Some(annee) = premiere else {
        return Ok(vide(None, inscriptions, annees));
    };
    if let Some(refus) = refus_de_borne(premiere, filtre.from) {
        return Err(refus);
    }
    if filtre.comptes.is_empty() || filtre.to < filtre.from {
        return Ok(vide(Some(annee), inscriptions, annees));
    }

    // Le compte des candidates du filtre entier. Story tva4b-1 (AC-20) :
    // l'écriture de décompte d'un décompte de TVA n'est jamais proposée (le
    // geste la refuserait, `line_attributes` 5 bis) — un seul site, partagé par
    // le recodage et l'appariement.
    let comptes_in = marques(filtre.comptes.len());
    let sql = format!(
        "SELECT COUNT(*) FROM journal_entries je \
         JOIN journal_entry_lines jel ON jel.entry_id = je.id \
         WHERE je.company_id = ? AND je.entry_date BETWEEN ? AND ? \
           AND jel.vat_code_id IS NULL AND jel.account_id IN ({comptes_in}) \
           AND {HORS_ECRITURE_DE_DECOMPTE}"
    );
    let mut q = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(filtre.from)
        .bind(filtre.to);
    for id in filtre.comptes {
        q = q.bind(id);
    }
    let lines_without_code = q.fetch_one(&mut **tx).await.map_err(map_db_error)?;

    // Les écritures de la page et leur nombre de lignes.
    let (curseur, apres_date, apres_id) = match filtre.apres {
        Some((d, id)) => (
            " AND (je.entry_date > ? OR (je.entry_date = ? AND je.id > ?))",
            Some(d),
            Some(id),
        ),
        None => ("", None, None),
    };
    let sql = format!(
        "SELECT je.id, je.entry_date, \
           (SELECT COUNT(*) FROM journal_entry_lines c WHERE c.entry_id = je.id) \
         FROM journal_entries je \
         WHERE je.company_id = ? AND je.entry_date BETWEEN ? AND ?{curseur} \
           AND EXISTS (SELECT 1 FROM journal_entry_lines jel WHERE jel.entry_id = je.id \
             AND jel.vat_code_id IS NULL AND jel.account_id IN ({comptes_in})) \
           AND {HORS_ECRITURE_DE_DECOMPTE} \
         ORDER BY je.entry_date, je.id LIMIT ?"
    );
    let mut q = sqlx::query_as::<_, (i64, NaiveDate, i64)>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id)
        .bind(filtre.from)
        .bind(filtre.to);
    if let (Some(d), Some(id)) = (apres_date, apres_id) {
        q = q.bind(d).bind(d).bind(id);
    }
    for id in filtre.comptes {
        q = q.bind(id);
    }
    let lus = q
        .bind((filtre.limit + 1) as i64)
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?;
    let mut retenues: Vec<(i64, NaiveDate)> = Vec::new();
    let mut lignes_comptees = 0usize;
    for (id, date, n) in lus.iter().take(filtre.limit) {
        let n = usize::try_from(*n).unwrap_or(usize::MAX);
        if !retenues.is_empty() && lignes_comptees.saturating_add(n) > MAX_RECODING_PAGE_LINES {
            break;
        }
        lignes_comptees = lignes_comptees.saturating_add(n);
        retenues.push((*id, *date));
    }
    let next_cursor = if lus.len() > retenues.len() {
        retenues.last().map(|(id, d)| (*d, *id))
    } else {
        None
    };
    Ok(Selection {
        first_assessed_year: Some(annee),
        total: lines_without_code,
        ids: retenues.iter().map(|(id, _)| *id).collect(),
        next_cursor,
        inscriptions,
        annees,
    })
}

/// Ce que la projection d'une page lit **une fois**, commun au recodage et à
/// l'appariement (Story 82-4a, C-82-4a-2) : en-têtes, lignes, comptes de toutes
/// les lignes, paires contre-passées, faits de gel en lot, codes et
/// équivalences, périodes de taux de l'intervalle des dates.
struct ContextePage {
    entetes: HashMap<i64, JournalEntry>,
    lignes_par: BTreeMap<i64, Vec<JournalEntryLine>>,
    comptes_lus: HashMap<i64, CompteLu>,
    numeros: HashMap<i64, i64>,
    contre_passee_par: HashMap<i64, (i64, i64)>,
    faits: HashMap<i64, super::journal_entries::FaitsEcran>,
    codes: CodesLus,
    periodes: PeriodesTaux,
    /// Rôle et type de chaque compte lu, pour les contrôles à blanc.
    types: HashMap<i64, (Option<AccountRole>, AccountType)>,
}

/// Une écriture de la page, prise au contexte : ses lignes, le verdict des
/// gels du geste `VatAttributes`, la date qui le juge, et sa paire
/// contre-passée.
struct EcritureLue {
    entry: JournalEntry,
    lignes: Vec<JournalEntryLine>,
    verdict: Verdict,
    date: NaiveDate,
    fx_revaluation: bool,
    reverses_entry_number: Option<i64>,
    reversed_by: Option<(i64, i64)>,
}

impl ContextePage {
    /// Prend l'écriture `id` (absente : `None`).
    fn prendre(&mut self, id: i64) -> Result<Option<EcritureLue>, DbError> {
        let Some(entry) = self.entetes.remove(&id) else {
            return Ok(None);
        };
        let lignes = self.lignes_par.remove(&id).unwrap_or_default();
        let faits_ecran = self
            .faits
            .remove(&id)
            .ok_or_else(|| DbError::Invariant(format!("écriture {id} absente des faits de gel")))?;
        let date = faits_ecran.date;
        // Story 84-2 (AC-8) : l'état `coded` lu par les faits d'écran ; une
        // écriture de la période déposée est annoncée refusée
        // (`VAT_PERIOD_FILED`, la table refuse `VatAttributes` même sans code).
        let permission = faits_ecran.permission();
        let verdict = permission.verdict(Gesture::VatAttributes).clone();
        let fx_revaluation = lignes.iter().any(est_ligne_de_reevaluation);
        let reverses_entry_number = entry
            .reverses_entry_id
            .and_then(|r| self.numeros.get(&r).copied());
        let reversed_by = self.contre_passee_par.get(&id).copied();
        Ok(Some(EcritureLue {
            entry,
            lignes,
            verdict,
            date,
            fx_revaluation,
            reverses_entry_number,
            reversed_by,
        }))
    }

    /// Le compte d'une ligne de la page.
    fn compte(&self, account_id: i64) -> Result<&CompteLu, DbError> {
        self.comptes_lus
            .get(&account_id)
            .ok_or_else(|| DbError::Invariant(format!("compte {account_id} d'une ligne non lu")))
    }

    /// Les lignes listées d'une écriture, sans candidate ni proposition
    /// (l'appariement), ou avec (le recodage, par `marquer`).
    fn listees(
        &self,
        lignes: Vec<JournalEntryLine>,
        marquer: impl Fn(i64) -> (bool, Option<PropositionLigne>),
    ) -> Result<Vec<LigneListee>, DbError> {
        lignes
            .into_iter()
            .map(|l| {
                let (candidate, proposal) = marquer(l.id);
                Ok(LigneListee {
                    candidate,
                    proposal,
                    account_number: self.compte(l.account_id)?.number.clone(),
                    line: l,
                })
            })
            .collect()
    }
}

/// Lit le contexte de la page `ids` — un nombre **borné** de requêtes.
async fn lire_contexte(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    ids: &[i64],
) -> Result<ContextePage, DbError> {
    let in_ids = marques(ids.len());
    // En-têtes.
    let sql = format!(
        "SELECT {ENTRY_COLUMNS} FROM journal_entries WHERE company_id = ? AND id IN ({in_ids})"
    );
    let mut q =
        sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in ids {
        q = q.bind(id);
    }
    let entetes: HashMap<i64, JournalEntry> = q
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .map(|e| (e.id, e))
        .collect();

    // Lignes (avec la devise du compte, lecture ordinaire).
    let sql = format!(
        "SELECT {LINE_OWN_COLUMNS}, a.currency AS account_currency \
         FROM journal_entry_lines jel JOIN accounts a ON a.id = jel.account_id \
         WHERE jel.entry_id IN ({in_ids}) ORDER BY jel.entry_id, jel.line_order"
    );
    let mut q = sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(sql.as_str()));
    for id in ids {
        q = q.bind(id);
    }
    let mut lignes_par: BTreeMap<i64, Vec<JournalEntryLine>> = BTreeMap::new();
    for l in q.fetch_all(&mut **tx).await.map_err(map_db_error)? {
        lignes_par.entry(l.entry_id).or_default().push(l);
    }

    // Comptes de toutes les lignes : rôle et type par la lecture du geste
    // (sans verrou), numéro et défaut à part.
    let mut comptes: Vec<i64> = lignes_par
        .values()
        .flatten()
        .map(|l| l.account_id)
        .collect();
    comptes.sort_unstable();
    comptes.dedup();
    let roles =
        line_attributes::lire_roles_types_in_tx(tx, company_id, &comptes, Lecture::Conseil).await?;
    let sql = format!(
        "SELECT id, number, default_vat_code_id FROM accounts \
         WHERE company_id = ? AND id IN ({})",
        marques(comptes.len().max(1))
    );
    let mut q = sqlx::query_as::<_, (i64, String, Option<i64>)>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id);
    if comptes.is_empty() {
        q = q.bind(0_i64);
    }
    for id in &comptes {
        q = q.bind(id);
    }
    let mut comptes_lus: HashMap<i64, CompteLu> = HashMap::new();
    for (id, number, default_vat_code_id) in q.fetch_all(&mut **tx).await.map_err(map_db_error)? {
        let (role, account_type) = *roles.get(&id).ok_or_else(|| {
            DbError::Invariant(format!("compte {id} absent de la lecture des rôles"))
        })?;
        comptes_lus.insert(
            id,
            CompteLu {
                number,
                default_vat_code_id,
                role,
                account_type,
            },
        );
    }

    // Paires contre-passées : numéros des écritures contre-passées et des
    // contre-passations, lus même hors de la page (une requête).
    let mut paires: Vec<i64> = entetes
        .values()
        .filter_map(|e| e.reverses_entry_id)
        .collect();
    paires.sort_unstable();
    paires.dedup();
    let sql = format!(
        "SELECT id, entry_number, reverses_entry_id FROM journal_entries \
         WHERE company_id = ? AND (id IN ({}) OR reverses_entry_id IN ({in_ids}))",
        marques(paires.len().max(1))
    );
    let mut q = sqlx::query_as::<_, (i64, i64, Option<i64>)>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(company_id);
    if paires.is_empty() {
        q = q.bind(0_i64);
    }
    for id in &paires {
        q = q.bind(id);
    }
    for id in ids {
        q = q.bind(id);
    }
    let mut numeros: HashMap<i64, i64> = HashMap::new();
    let mut contre_passee_par: HashMap<i64, (i64, i64)> = HashMap::new();
    for (id, numero, reverses) in q.fetch_all(&mut **tx).await.map_err(map_db_error)? {
        numeros.insert(id, numero);
        if let Some(r) = reverses {
            contre_passee_par.insert(r, (id, numero));
        }
    }

    // Gels, en lot.
    let faits = super::journal_entries::screen_freeze_facts_many(tx, company_id, ids).await?;

    // Codes et équivalences, lus une fois ; périodes de taux de l'intervalle
    // des dates de la page, lues une fois (une requête par juridiction).
    let codes = lire_codes(tx, company_id).await?;
    // L'intervalle se prend aux dates des faits de gel, celles qui jugent
    // chaque écriture plus bas.
    let du = faits.values().map(|f| f.date).min();
    let au = faits.values().map(|f| f.date).max();
    let periodes = match (du, au) {
        (Some(du), Some(au)) => lire_periodes(tx, company_id, &codes.codes, du, au).await?,
        _ => HashMap::new(),
    };
    // Rôle et type de chaque compte lu, pour les contrôles à blanc : une fois
    // pour la page (revue de code P1, L-4).
    let types: HashMap<i64, (Option<AccountRole>, AccountType)> = comptes_lus
        .iter()
        .map(|(id, c)| (*id, (c.role, c.account_type)))
        .collect();
    Ok(ContextePage {
        entetes,
        lignes_par,
        comptes_lus,
        numeros,
        contre_passee_par,
        faits,
        codes,
        periodes,
        types,
    })
}

/// La projection du recodage des écritures `ids` (triées comme `ids`) :
/// le contexte commun ([`lire_contexte`]), puis, par écriture, les
/// propositions des candidates et les contrôles à blanc.
async fn projeter(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    ids: &[i64],
    comptes_retenus: &[i64],
    inscriptions: &[Inscription],
    annees: &[ReglageAnnee],
) -> Result<Vec<EcritureListee>, DbError> {
    let mut ctx = lire_contexte(tx, company_id, ids).await?;
    let retenus: HashSet<i64> = comptes_retenus.iter().copied().collect();
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(EcritureLue {
            entry,
            lignes,
            verdict,
            date,
            fx_revaluation,
            reverses_entry_number,
            reversed_by,
        }) = ctx.prendre(*id)?
        else {
            continue;
        };
        let (codes, types, periodes) = (&ctx.codes, &ctx.types, &ctx.periodes);
        let statut = statut_a_la_date(inscriptions, annees, entry.entry_date);
        let compte = |l: &JournalEntryLine| ctx.compte(l.account_id);
        let faits_ecriture = faits_de(&lignes, |a| ctx.comptes_lus.get(&a).and_then(|c| c.role));
        let raison = core_recodage::raison_d_ecriture(&statut, &faits_ecriture);

        // Propositions des candidates.
        let mut propositions: Vec<(i64, PropositionBrute)> = Vec::new();
        for l in &lignes {
            if l.vat_code_id.is_some() || !retenus.contains(&l.account_id) {
                continue;
            }
            if let Some(r) = raison {
                propositions.push((l.id, Err(r)));
                continue;
            }
            let entree = entree_du_compte(compte(l)?.default_vat_code_id, codes, &statut);
            let p = core_vat_lines::proposer_code(entree);
            match (p.code_id, p.source) {
                (Some(code_id), Some(source)) => propositions.push((l.id, Ok((code_id, source)))),
                _ => {
                    let r = core_recodage::classer_candidate(&entree, &p)
                        .unwrap_or(RaisonSansProposition::NoDefault);
                    propositions.push((l.id, Err(r)));
                }
            }
        }
        let existantes = lignes_codees(&lignes);
        let nouvelles: Vec<(i64, i64)> = propositions
            .iter()
            .filter_map(|(lid, p)| p.as_ref().ok().map(|(c, _)| (*lid, *c)))
            .collect();
        let groupes: HashMap<i64, i16> = core_recodage::attribuer_groupes(&existantes, &nouvelles)
            .map_err(|_| DbError::Invariant(format!("écriture {id} : aucun groupe libre")))?
            .into_iter()
            .collect();

        // Contrôles à blanc : seulement si quelque chose serait posé.
        let refusee = matches!(verdict, Verdict::Refused(_));
        let check = if nouvelles.is_empty() || refusee || fx_revaluation {
            Ok(Vec::new())
        } else {
            let mut apres = lignes.clone();
            for l in &mut apres {
                if let Some((code_id, group)) = nouvelles
                    .iter()
                    .find(|(lid, _)| *lid == l.id)
                    .map(|(_, c)| (*c, groupes[&l.id]))
                {
                    poser(l, code_id, group);
                }
            }
            let a_coder = line_attributes::lignes_a_coder(&apres, types)?;
            let codes_avant: HashSet<i64> = lignes.iter().filter_map(|l| l.vat_code_id).collect();
            let taux = taux_a_la_date(&apres, &codes.codes, date, periodes);
            core_vat_lines::controler_lignes(&a_coder, &statut, &codes.codes, &codes_avant, &taux)
                .map(|w| codes.avec_lignes_non_servies(w, &a_coder, &statut))
        };

        let listees = ctx.listees(lignes, |line_id| {
            let p = propositions.iter().find(|(lid, _)| *lid == line_id);
            let proposal = p.map(|(lid, p)| match p {
                Ok((code_id, source)) => PropositionLigne::Code {
                    code_id: *code_id,
                    source: *source,
                    group: groupes[lid],
                },
                Err(r) => PropositionLigne::Aucune(*r),
            });
            (p.is_some(), proposal)
        })?;
        out.push(EcritureListee {
            entry,
            reverses_entry_number,
            reversed_by,
            vat_attributes: verdict,
            fx_revaluation,
            check,
            lines: listees,
        });
    }
    Ok(out)
}

/// Les faits d'une écriture pour [`core_recodage::raison_d_ecriture`], depuis
/// ses lignes et le rôle de leurs comptes.
fn faits_de(
    lignes: &[JournalEntryLine],
    role: impl Fn(i64) -> Option<AccountRole>,
) -> FaitsEcriture {
    let mut f = FaitsEcriture::default();
    for l in lignes {
        let codee = l.vat_code_id.is_some();
        f.porte_une_ligne_codee |= codee;
        if role(l.account_id).is_some_and(|r| r.is_vat_account()) {
            f.porte_une_ligne_de_compte_de_tva = true;
            f.porte_une_ligne_de_tva_sans_code |= !codee;
        }
    }
    f
}

/// Les lignes codées d'une écriture, pour [`core_recodage::attribuer_groupes`].
fn lignes_codees(lignes: &[JournalEntryLine]) -> Vec<LigneCodee> {
    lignes
        .iter()
        .filter_map(|l| l.vat())
        .map(|v| LigneCodee {
            code_id: v.code_id,
            role: v.role,
            group: v.group,
        })
        .collect()
}

/// Pose un code en rôle `base` sur une ligne (aperçu).
fn poser(l: &mut JournalEntryLine, code_id: i64, group: i16) {
    poser_role(l, code_id, VatLineRole::Base, group);
}

/// Pose un code, un rôle et un groupe sur une ligne (aperçu).
fn poser_role(l: &mut JournalEntryLine, code_id: i64, role: VatLineRole, group: i16) {
    l.vat_code_id = Some(code_id);
    l.vat_role = Some(role.as_str().to_string());
    l.vat_group = Some(group);
    l.vat_base_amount = None;
}

/// L'entrée de la proposition d'une ligne dont le compte porte le défaut
/// `defaut_id` (Story 82-3b ; réemployée par l'appariement, Story 82-4a).
fn entree_du_compte<'a>(
    defaut_id: Option<i64>,
    codes: &'a CodesLus,
    statut: &'a StatutTva,
) -> EntreeProposition<'a> {
    let defaut = defaut_id.and_then(|d| codes.codes.get(&d).map(|c| (d, c)));
    let equivalences = defaut
        .and_then(|(d, _)| codes.equivalences.get(&d))
        .map_or(&[][..], Vec::as_slice);
    EntreeProposition {
        saisi: None,
        article: None,
        equivalences_article: &[],
        defaut,
        equivalences,
        // Intégration des Epics 82 et 83 : la famille d'acquisition (83-4a, AC-15) n'est qu'un
        // ordre d'affichage du sélecteur de la saisie ; elle ne choisit aucun code
        // (`proposer_code` n'en tire que `Proposition::acquisition`), et le recodage ne
        // l'affiche pas — aucune lecture des acquisitions ici.
        acquisitions: &[],
        statut,
        // Story 85-4a (C-4a-19) : le recodage d'écritures ne filtre pas par genre.
        genre_de_document: None,
        codes_a_activite: &codes.codes_a_activite,
    }
}

/// Les taux à `date` des catégories des codes donnés, résolus **en mémoire**
/// dans les périodes lues ([`lire_periodes`]), sans requête.
fn taux_de_codes<'a>(
    codes: impl IntoIterator<Item = &'a CodeLu>,
    date: NaiveDate,
    periodes: &PeriodesTaux,
) -> TauxALaDate {
    let mut taux = TauxALaDate::new();
    for c in codes {
        let Some(cat) = &c.rate_category else {
            continue;
        };
        let t = periodes
            .get(&c.jurisdiction)
            .and_then(|p| vat_rates::taux_resolu(p, cat, date));
        taux.insert((c.jurisdiction, cat.clone()), t);
    }
    taux
}

/// Les taux des catégories des codes de `lignes` à `date`, résolus **en
/// mémoire** dans les périodes lues pour la page ([`lire_periodes`]), sans
/// requête (revue de code P1, M-1).
fn taux_a_la_date(
    lignes: &[JournalEntryLine],
    codes: &HashMap<i64, CodeLu>,
    date: NaiveDate,
    periodes: &PeriodesTaux,
) -> TauxALaDate {
    taux_de_codes(
        lignes
            .iter()
            .filter_map(|l| l.vat_code_id.and_then(|id| codes.get(&id))),
        date,
        periodes,
    )
}

// ---------------------------------------------------------------------------
// Story 82-4a — l'appariement des lignes de TVA : la lecture
// ---------------------------------------------------------------------------

/// Les comptes de TVA de la société (les six rôles de
/// [`AccountRole::is_vat_account`], archivés compris), par `id` : les comptes
/// dont les lignes sans code s'apparient. Lecture ordinaire.
pub async fn comptes_de_tva(
    conn: &mut MySqlConnection,
    company_id: i64,
) -> Result<Vec<i64>, DbError> {
    let lus: Vec<(i64, Option<String>, String)> = sqlx::query_as(
        "SELECT id, role, account_type FROM accounts \
         WHERE company_id = ? AND role IS NOT NULL ORDER BY id",
    )
    .bind(company_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(map_db_error)?;
    let mut out = Vec::new();
    for (id, role, account_type) in lus {
        let (role, _) = vat_lines::role_et_type(role.as_deref(), &account_type)?;
        if role.is_some_and(|r| r.is_vat_account()) {
            out.push(id);
        }
    }
    Ok(out)
}

/// Le filtre d'une page de l'appariement (Story 82-4a, AC-2) : la période, le
/// curseur, la taille ; pas de filtre de comptes (C-82-4a-5).
#[derive(Debug, Clone, Copy)]
pub struct FiltreAppariement {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub apres: Option<(NaiveDate, i64)>,
    pub limit: usize,
}

/// Une écriture de la page de l'appariement : la projection du recodage (sans
/// candidate ni proposition ; `check` = les contrôles à blanc après pose de
/// **toutes** ses paires) et son appariement.
#[derive(Debug, Clone)]
pub struct EcritureAppariee {
    pub ecriture: EcritureListee,
    pub appariement: Appariement,
}

/// Une page de l'appariement.
#[derive(Debug, Clone)]
pub struct PageAppariement {
    pub first_assessed_year: Option<i32>,
    /// Les lignes sans code sur un compte de TVA du **filtre entier**.
    pub vat_lines_to_pair: i64,
    pub entries: Vec<EcritureAppariee>,
    pub next_cursor: Option<(NaiveDate, i64)>,
}

/// Les lignes d'une écriture pour [`core_recodage::apparier`] : rôle du
/// compte, attributs actuels, et, pour une ligne **sans code hors compte de
/// TVA**, le code de [`core_vat_lines::proposer_code`] (défaut du compte,
/// équivalence, statut à la date). `compte` rend le rôle et le défaut d'un
/// compte ; un compte absent est un invariant rompu.
fn lignes_d_appariement(
    lignes: &[JournalEntryLine],
    compte: impl Fn(i64) -> Option<(Option<AccountRole>, Option<i64>)>,
    codes: &CodesLus,
    statut: &StatutTva,
) -> Result<Vec<LigneEcriture>, DbError> {
    lignes
        .iter()
        .map(|l| {
            let (role, defaut) = compte(l.account_id).ok_or_else(|| {
                DbError::Invariant(format!("compte {} d'une ligne non lu", l.account_id))
            })?;
            let proposition = (l.vat_code_id.is_none()
                && !role.is_some_and(|r| r.is_vat_account()))
            .then(|| core_vat_lines::proposer_code(entree_du_compte(defaut, codes, statut)))
            .and_then(|p| p.code_id);
            Ok(LigneEcriture {
                line_id: l.id,
                rang: usize::try_from(l.line_order).unwrap_or_default(),
                debit: l.debit,
                credit: l.credit,
                role_compte: role,
                vat: l.vat(),
                proposition,
            })
        })
        .collect()
}

/// Pose les paires sur les lignes (aperçu) : les bases à coder en `base`, la
/// ligne de TVA en `tax`, au groupe de la paire.
fn poser_paires(lignes: &mut [JournalEntryLine], paires: &[Paire]) {
    for p in paires {
        for l in lignes.iter_mut() {
            if p.bases_a_coder.contains(&l.id) {
                poser_role(l, p.code_id, VatLineRole::Base, p.groupe);
            } else if l.id == p.tax_line_id {
                poser_role(l, p.code_id, VatLineRole::Tax, p.groupe);
            }
        }
    }
}

/// Lit une page de l'appariement (Story 82-4a, AC-2, AC-3), dans la
/// transaction de lecture de l'appelant, **sans verrou** : la sélection du
/// recodage ([`selectionner`]) sur les comptes de TVA ([`comptes_de_tva`]) — mêmes
/// borne basse, curseur, borne de lignes —, la projection commune, puis, par
/// écriture, [`core_recodage::apparier`] et les contrôles à blanc après pose de
/// toutes ses paires. N'écrit rien.
pub async fn lire_page_appariement(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    filtre: &FiltreAppariement,
) -> Result<PageAppariement, DbError> {
    let comptes = comptes_de_tva(tx, company_id).await?;
    let s = selectionner(
        tx,
        company_id,
        &FiltrePage {
            from: filtre.from,
            to: filtre.to,
            comptes: &comptes,
            apres: filtre.apres,
            limit: filtre.limit,
        },
    )
    .await?;
    let entries = if s.ids.is_empty() {
        Vec::new()
    } else {
        projeter_appariement(tx, company_id, &s.ids, &s.inscriptions, &s.annees).await?
    };
    Ok(PageAppariement {
        first_assessed_year: s.first_assessed_year,
        vat_lines_to_pair: s.total,
        entries,
        next_cursor: s.next_cursor,
    })
}

/// La projection de l'appariement des écritures `ids` (AC-2).
async fn projeter_appariement(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    ids: &[i64],
    inscriptions: &[Inscription],
    annees: &[ReglageAnnee],
) -> Result<Vec<EcritureAppariee>, DbError> {
    let mut ctx = lire_contexte(tx, company_id, ids).await?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(e) = ctx.prendre(*id)? else {
            continue;
        };
        let statut = statut_a_la_date(inscriptions, annees, e.entry.entry_date);
        let lignes = lignes_d_appariement(
            &e.lignes,
            |a| {
                ctx.comptes_lus
                    .get(&a)
                    .map(|c| (c.role, c.default_vat_code_id))
            },
            &ctx.codes,
            &statut,
        )?;
        let taux = taux_de_codes(ctx.codes.codes.values(), e.date, &ctx.periodes);
        let appariement = core_recodage::apparier(&EntreeAppariement {
            statut: &statut,
            lignes: &lignes,
            codes: &ctx.codes.codes,
            taux: &taux,
        })
        .map_err(|_| DbError::Invariant(format!("écriture {id} : aucun groupe libre")))?;
        // Contrôles à blanc : seulement si une paire serait posée sur une
        // écriture que les gels n'interdisent pas.
        let refusee = matches!(e.verdict, Verdict::Refused(_));
        let check = if appariement.paires.is_empty() || refusee || e.fx_revaluation {
            Ok(Vec::new())
        } else {
            let mut apres = e.lignes.clone();
            poser_paires(&mut apres, &appariement.paires);
            let a_coder = line_attributes::lignes_a_coder(&apres, &ctx.types)?;
            let codes_avant: HashSet<i64> = e.lignes.iter().filter_map(|l| l.vat_code_id).collect();
            core_vat_lines::controler_lignes(
                &a_coder,
                &statut,
                &ctx.codes.codes,
                &codes_avant,
                &taux,
            )
            .map(|w| ctx.codes.avec_lignes_non_servies(w, &a_coder, &statut))
        };
        let lines = ctx.listees(e.lignes, |_| (false, None))?;
        out.push(EcritureAppariee {
            ecriture: EcritureListee {
                entry: e.entry,
                reverses_entry_number: e.reverses_entry_number,
                reversed_by: e.reversed_by,
                vat_attributes: e.verdict,
                fx_revaluation: e.fx_revaluation,
                check,
                lines,
            },
            appariement,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Le lot
// ---------------------------------------------------------------------------

/// **Refus d'élément ou erreur du lot** (AC-4) : `true` pour un refus métier
/// d'**une** écriture, rangé dans `failed[]` après `ROLLBACK TO SAVEPOINT` ;
/// `false` pour tout le reste, rendu tel quel au lot entier, sans retour au
/// point de sauvegarde.
///
/// L'ensemble clos des `errorCode` d'un élément refusé (`DbError::error_code`) :
/// `NOT_FOUND`, `OPTIMISTIC_LOCK_CONFLICT`, `FISCAL_YEAR_CLOSED`,
/// `LATER_FISCAL_YEAR_CLOSED`, `ACCOUNT_FROZEN`, `VAT_RETURN_FROZEN`,
/// `VAT_PERIOD_FILED` (Story 84-2), `PERIOD_LOCKED` (le code TVA figé sous
/// verrou de période, décision du mainteneur, Epic 84), `ENTRY_IS_FX_REVALUATION`,
/// `LINE_ATTRIBUTES_CLOSED_PERIOD`, `LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY`,
/// `LINE_ATTRIBUTES_UNKNOWN_LINE`, les codes `VAT_*` des contrôles de fond
/// (`VatLineRefused`), les `VAT_RECODING_*` et, depuis la Story 82-4a,
/// `VAT_PAIRING_NO_LONGER_MATCHES` (`VatRecodingRefused`, variante entière : une
/// variante de [`RefusRecodage`] ajoutée s'y range sans retouche) et, depuis la
/// Story tva4b-1, `OWNED_BY_VAT_RETURN` (le seul `EntryNotModifiable` d'élément ;
/// son code se lit par [`code_d_element`], qui rend le code du motif).
///
/// ⛔ **`match` exhaustif, sans bras `_`** : une variante neuve de [`DbError`]
/// doit y être classée (garde-fou défensif du *Pattern batch*). Un
/// **interblocage** (`DbError::Sqlx`) n'est **jamais** un refus d'élément :
/// InnoDB a déjà annulé la transaction entière, et le `ROLLBACK TO SAVEPOINT`
/// échouerait (1305) ; il remonte, et la route rejoue le lot.
pub fn refus_d_element(e: &DbError) -> bool {
    match e {
        DbError::NotFound
        | DbError::OptimisticLockConflict
        | DbError::FiscalYearClosed
        | DbError::LaterFiscalYearClosed { .. }
        | DbError::AccountFrozen { .. }
        // Story 84-2 (AC-8) — les deux gels d'un décompte de TVA déposé.
        | DbError::VatReturnFrozen { .. }
        | DbError::VatPeriodFiled { .. }
        // Epic 84, décision du mainteneur — sous verrou de période, le code
        // TVA d'une ligne est figé : le refus vise l'écriture, non le lot.
        | DbError::PeriodLocked { .. }
        | DbError::EntryIsFxRevaluation
        | DbError::LineAttributesClosedPeriod(_)
        | DbError::LineAttributesClosedPeriodAdminOnly(_)
        | DbError::LineAttributesUnknownLine { .. }
        | DbError::VatLineRefused(_)
        | DbError::VatRecodingRefused(_)
        // Story tva4b-1 (AC-20, revue de code P1, H1) — l'écriture de décompte
        // d'un décompte de TVA (ou la paire annulée) refusée par la règle 5 bis
        // de `line_attributes` : un refus de l'écriture nommée, non du lot. Les
        // autres gardes de modification restent des erreurs du lot (bras
        // `EntryNotModifiable(_)` ci-dessous) : aucun geste du recodage ne
        // change un libellé ni un compte analytique.
        | DbError::EntryNotModifiable(ModificationGuard::Owned {
            blocker: ReversalBlocker::OwnedByVatReturn,
            ..
        })
        // Story 87-3a (D-18) — une écriture de transition : refus de l'élément.
        | DbError::EntryNotModifiable(ModificationGuard::VatTransitionEntry { .. }) => true,
        // Story 85-4a : un refus de document de vente codé ne naît pas du
        // recodage d'une écriture (aucun chemin ne l'y produit).
        DbError::VatDocumentRefused(_)
        | DbError::UniqueConstraintViolation(_)
        | DbError::ForeignKeyViolation(_)
        | DbError::CheckConstraintViolation(_)
        | DbError::IllegalStateTransition(_)
        // Story 84-1 — un refus de décompte de TVA n'est rendu par aucun geste
        // du recodage : s'il en sortait un, il viendrait du lot entier.
        | DbError::VatReturnRefused(_)
        // Story 84-2 — le refus d'un changement de taux : aucun geste du
        // recodage ne touche un taux.
        | DbError::VatRateFrozen { .. }
        // Story 70-1a / 70-1c (reprise de main v0.29.0) — les refus des prix
        // datés d'un article : aucun geste du recodage ne touche un article.
        | DbError::ProductPriceLastEntry
        | DbError::ProductPricePastForbidden
        | DbError::ProductPriceTodayLocked
        | DbError::ProductPriceNotToday
        | DbError::LaterFiscalYearMonoCurrency { .. }
        | DbError::FxAccountInvalid { .. }
        | DbError::MultiCurrencyIrreversible
        | DbError::MultiCurrencyDisabled { .. }
        | DbError::VatCodeReferenceRefused { .. }
        | DbError::VatDefaultOnVatAccount { .. }
        | DbError::CurrencyUnknown { .. }
        | DbError::RateUnavailable { .. }
        | DbError::AccountCurrencyLocked
        | DbError::AccountForeignParentHasEntries { .. }
        | DbError::AccountCurrencyInUse { .. }
        | DbError::AccountCurrencyProviderLinked { .. }
        | DbError::AccountInForeignCurrency { .. }
        | DbError::AccountIsFxDifferenceAccount { .. }
        | DbError::MirrorAccountInvalid { .. }
        | DbError::AccountIsMirror { .. }
        | DbError::FxMultipleCurrencies { .. }
        | DbError::FxLine(_)
        | DbError::AccountRequiresCurrency { .. }
        | DbError::FxAccountInChf { .. }
        | DbError::FxCurrencyMismatch { .. }
        | DbError::FxRateNotAfc { .. }
        | DbError::FxRevaluationAccountInvalid { .. }
        | DbError::FxRevaluationValueOutOfRange { .. }
        | DbError::ForeignAccountsNotRevalued(_)
        | DbError::EarlierFiscalYearOpen { .. }
        | DbError::NextFiscalYearMissing { .. }
        | DbError::NextFiscalYearClosed { .. }
        | DbError::InactiveOrInvalidAccounts
        | DbError::DefaultInvoiceAccountsUnavailable(_)
        | DbError::AccountsNotPostable(_)
        | DbError::DesignatedAccountsNotPostable(_)
        | DbError::DesignatedAccountsWrongType(_)
        | DbError::NumberFormatUnrenderable { .. }
        | DbError::RoundingAccountNotConfigured { .. }
        | DbError::WriteOffAccountNotConfigured { .. }
        | DbError::DunningFeeAccountNotConfigured
        | DbError::DunningFeeAccountInvalid { .. }
        | DbError::ReminderFeeCollected { .. }
        | DbError::InvoiceBelowMinimum { .. }
        | DbError::InvoiceExternalMismatch(_)
        | DbError::VatRatesNotValidAtDate { .. }
        | DbError::SupplierLineNotInCentimes { .. }
        | DbError::SupplierLineOutOfRange { .. }
        | DbError::SupplierInvoiceTotalOutOfRange
        | DbError::DateOutsideFiscalYear
        | DbError::AccountHasEntries { .. }
        | DbError::AccountDesignatedInSettings { .. }
        | DbError::AccountLinkedToBankAccount { .. }
        | DbError::SettlementAccountIsCreditCard { .. }
        | DbError::BankAccountIsProvider { .. }
        | DbError::BankTransactionPostedByProvider { .. }
        | DbError::BankTransactionPossiblyBooked { .. }
        | DbError::AccountRoleAlreadyAssigned { .. }
        | DbError::AccountParentArchived { .. }
        | DbError::AccountParentCycle { .. }
        | DbError::AccountParentHasEntries { .. }
        | DbError::AccountParentBankLinked { .. }
        | DbError::AccountParentDesignated { .. }
        | DbError::AccountGroupInvalid { .. }
        | DbError::AccountParentNotFound
        | DbError::AccountRoleInvalidForType { .. }
        | DbError::InvalidRevenueAccounts(_)
        | DbError::CreditNoteRevenueAccountsArchived(_)
        | DbError::CreditNoteBlockedBySettlement { .. }
        | DbError::SaleVatNotFound { .. }
        // Story 87-1a — refus de la validation d'une pièce en reçu, jamais
        // rendus par le recodage (qui écarte les années en reçu).
        | DbError::VatDeferredAccountMissing { .. }
        | DbError::VatDeferredAccountAmbiguous { .. }
        // Story 87-2a — refus du transfert d'un règlement, jamais rendu par le
        // recodage.
        | DbError::VatDeferredBalanceInconsistent { .. }
        // Story 87-3a — refus des gestes sur une pièce transitionnée, jamais
        // rendu par le recodage.
        | DbError::VatTransitionPostedForPiece { .. }
        | DbError::VatTransitionEntrySettled(_)
        // Story 87-8 — question de la validation d'une facture, jamais rendue par
        // le recodage.
        | DbError::VatStatusToConfirm(_)
        | DbError::VatTransitionEntryOwnDate
        | DbError::VatTransitionAccountWithoutRole { .. }
        | DbError::VatTransitionPeriodFiled { .. }
        | DbError::EntryNotReversable { .. }
        | DbError::ReversalAccountsArchived(_)
        | DbError::CreditNoteAccountsArchived(_)
        | DbError::SettlementCounterpartyIsClaimAccount { .. }
        | DbError::BankAccountLedgerIsClaimAccount { .. }
        | DbError::ClaimAccountLinkedToBankAccount { .. }
        | DbError::InvoiceNotUnvalidatable { .. }
        | DbError::SettlementNotCancellable { .. }
        | DbError::ReconciliationNotCancellable { .. }
        | DbError::ReconciliationCancelChanged { .. }
        | DbError::SupplierInvoiceNotCancellable { .. }
        | DbError::InvoiceNumberFiscalYearMismatch
        | DbError::InvoiceMustBeUnvalidatedFirst
        | DbError::SupplierInvoiceMustBeUnvalidatedFirst
        | DbError::SupplierInvoiceHasPaymentBatchHistory { .. }
        // Epic 101 (fusion dans release/2026-12-18) — les refus de création d'un
        // lot de paiement : aucun geste du recodage ne crée de lot.
        | DbError::PaymentBatchAccountNotSwiss { .. }
        | DbError::PaymentBatchAccountIsQrIban { .. }
        // Epic 72 (fusion dans release/2026-12-22) — décocher « Client » : aucun
        // geste du recodage ne modifie un contact.
        | DbError::ContactClientHasInvoices { .. }
        // Réactivation d'un contact (#2304) : idem.
        | DbError::ContactClientNumberTaken { .. }
        | DbError::SupplierInvoiceNotUnvalidatable { .. }
        | DbError::SupplierInvoiceDuplicate { .. }
        | DbError::SupplierInvoiceProbableDuplicate { .. }
        | DbError::JournalEntryProbableDuplicate { .. }
        | DbError::EntryIsReversed
        | DbError::EntryNotModifiable(_)
        | DbError::ProjectReassignmentClosedPeriod(_)
        | DbError::ProjectReassignmentClosedPeriodAdminOnly(_)
        | DbError::ProjectReassignmentGroupedSettlement { .. }
        | DbError::LetteringTooFewLines
        | DbError::LetteringTooManyLines { .. }
        | DbError::LetteringAccountsDiffer
        | DbError::LetteringAccountNotLetterable
        | DbError::LetteringAllLinesInClosedPeriods
        | DbError::LetteringLineOwnedByDocument { .. }
        | DbError::LetteringLineAlreadyLettered { .. }
        | DbError::LetteringUnbalanced { .. }
        | DbError::LetteringIsDocument
        | DbError::LetteringConcurrentChange
        | DbError::LetteringProposalsTooManyLines { .. }
        | DbError::FiscalYearInvalid
        | DbError::OpeningComplementRefused { .. }
        | DbError::ConfigurationRequired(_)
        | DbError::BankAccountClosed { .. }
        | DbError::PaymentBatchAccountHasNoIban { .. }
        // Fusion de la v0.25.0 : les refus des frais de rappel (67-1a) et des lots de
        // paiement téléchargés (89-1) ne naissent pas d'un recodage ni d'un appariement.
        | DbError::DunningFeeAccountRequired
        | DbError::PaymentBatchFileDownloaded { .. }
        | DbError::PaymentBatchFileNotDownloaded { .. }
        | DbError::PaymentBatchCancelled { .. }
        | DbError::PaymentBatchFilePartlyReleased { .. }
        | DbError::PaymentBatchItemNotReleasable { .. }
        // #2297 : un nom trop long pour la banque ne se juge qu'au lot de paiement.
        | DbError::PaymentBatchCompanyNameTooLong { .. }
        | DbError::PaymentBatchCreditorNameTooLong { .. }
        // Reprise de main (v0.29.0) dans l'Epic 80 : les refus de la fiche de bail
        // (80-1a), des immeubles et des objets (80-4a) ne naissent ni d'un recodage ni
        // d'un appariement.
        | DbError::Lease(_)
        | DbError::Building(_)
        | DbError::ConnectionUnavailable(_)
        | DbError::InvalidInput(_)
        | DbError::Invariant(_)
        | DbError::DataLengthOrRange(_)
        | DbError::Sqlx(_) => false,
    }
}

/// Le `errorCode` d'un **élément refusé** (`failed[].errorCode`) : celui de la
/// réponse unitaire du même refus. `DbError::error_code` rend un repli
/// générique pour `EntryNotModifiable` (le code exposé y est celui de la garde) :
/// la garde est lue ici, comme le fait le mappage unitaire de `kesh-api`
/// (Story tva4b-1, revue de code P1, H1 — `OWNED_BY_VAT_RETURN`).
pub fn code_d_element(e: &DbError) -> &'static str {
    match e {
        DbError::EntryNotModifiable(guard) => guard.code(),
        autre => autre.error_code(),
    }
}

/// Un geste appliqué **à un élément** d'un lot, dans la transaction du lot —
/// le recodage ([`GesteRecodage`]) ou l'appariement (Story 82-4).
pub trait GesteDeLot<E: Sync>: Sync {
    /// Ce que rend un élément accepté.
    type Accepte: Send;
    /// Juge et applique l'élément. Un refus rend la [`DbError`] que
    /// [`refus_d_element`] classe ; rien d'écrit n'en reste (le point de
    /// sauvegarde est annulé par [`appliquer_lot`]).
    fn appliquer<'a>(
        &'a self,
        tx: &'a mut Transaction<'static, MySql>,
        element: &'a E,
    ) -> impl Future<Output = Result<Self::Accepte, DbError>> + Send + 'a;
}

/// Le sort d'un élément d'un lot : son identifiant métier, et ce qu'il a rendu
/// (accepté) ou le refus d'élément.
pub type SortElement<T> = (i64, Result<T, DbError>);

/// **La boucle du lot** (AC-4), générique sur l'élément : pour chaque
/// élément, dans l'ordre reçu, `SAVEPOINT sp_<rang>` (le **rang**, jamais une
/// donnée reçue), le geste, puis `RELEASE SAVEPOINT` (accepté) ou, pour un
/// refus d'élément ([`refus_d_element`]), `ROLLBACK TO SAVEPOINT` et l'élément
/// suivant. Un interblocage est reconnu **avant** toute autre chose et remonte,
/// comme toute erreur qui n'est pas un refus d'élément : `Err` du lot entier,
/// sans retour au point de sauvegarde ni élément suivant. Un `SAVEPOINT`, un
/// `RELEASE` ou un `ROLLBACK TO` en échec remonte aussi (jamais un refus).
pub async fn appliquer_lot<E: Sync, G: GesteDeLot<E>>(
    tx: &mut Transaction<'static, MySql>,
    elements: &[E],
    id: fn(&E) -> i64,
    geste: &G,
) -> Result<Vec<SortElement<G::Accepte>>, DbError> {
    let mut sorts = Vec::with_capacity(elements.len());
    for (rang, element) in elements.iter().enumerate() {
        let point = format!("sp_{rang}");
        sqlx::query(sqlx::AssertSqlSafe(format!("SAVEPOINT {point}")))
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;
        match geste.appliquer(tx, element).await {
            Ok(accepte) => {
                sqlx::query(sqlx::AssertSqlSafe(format!("RELEASE SAVEPOINT {point}")))
                    .execute(&mut **tx)
                    .await
                    .map_err(map_db_error)?;
                sorts.push((id(element), Ok(accepte)));
            }
            Err(e) => {
                if crate::retry::is_deadlock_error(&e) || !refus_d_element(&e) {
                    return Err(e);
                }
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "ROLLBACK TO SAVEPOINT {point}"
                )))
                .execute(&mut **tx)
                .await
                .map_err(map_db_error)?;
                sorts.push((id(element), Err(e)));
            }
        }
    }
    Ok(sorts)
}

/// Un élément du lot de recodage : une écriture, sa `version`, et les lignes à
/// coder `(lineId, vatCodeId)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementRecodage {
    pub entry_id: i64,
    pub version: i32,
    pub lines: Vec<(i64, i64)>,
}

/// Le geste de recodage d'une écriture, avec ce que le lot lit **une fois**
/// sous la sentinelle : le contexte du geste. Les réglages de TVA ne sont
/// **pas** lus une fois pour le lot : [`apply_entry_in_tx`] les relit à chaque
/// écriture, comme les contrôles de 81-4b qu'appelle le geste (aucun écrivain
/// des réglages ne prend la sentinelle ; revue de code P1, L-1).
#[derive(Debug, Clone)]
pub struct GesteRecodage {
    pub ctx: Ctx,
}

impl GesteRecodage {
    /// Prend la sentinelle de société (**une fois**, avant le premier
    /// élément) ; `ctx.books_locked_through` est la borne qu'elle rend.
    pub async fn preparer(
        tx: &mut Transaction<'_, MySql>,
        company_id: i64,
        acteur: crate::entities::audit_log::Acteur,
        may_acknowledge: bool,
        acknowledge: bool,
    ) -> Result<Self, DbError> {
        let books_locked_through =
            super::project_reassignment::lock_company_sentinel_in_tx(tx, company_id).await?;
        Ok(Self {
            ctx: Ctx {
                company_id,
                acteur,
                may_acknowledge,
                acknowledge,
                books_locked_through,
            },
        })
    }
}

impl GesteDeLot<ElementRecodage> for GesteRecodage {
    type Accepte = AppliedEntry;

    fn appliquer<'a>(
        &'a self,
        tx: &'a mut Transaction<'static, MySql>,
        element: &'a ElementRecodage,
    ) -> impl Future<Output = Result<AppliedEntry, DbError>> + Send + 'a {
        apply_entry_in_tx(tx, self, element)
    }
}

/// Le premier pas commun aux éléments du lot, recodage et appariement (Story
/// 82-4a, revue de code P1, L2) : l'écriture et ses lignes `FOR UPDATE`
/// (lecture du geste) ; absente ou d'une autre société → `NotFound` ; si
/// `version` est donnée, une `version` différente → `OptimisticLockConflict`
/// (jugée **avant** les réglages et tout recalcul, C-82-4a-11 ; le recodage
/// laisse ce jugement au geste) ; les réglages de TVA, **relus pour cette
/// écriture** (non une fois pour le lot, au plus près des contrôles de 81-4b
/// que le geste rejoue ; lecture ordinaire, `READ COMMITTED`), puis la borne
/// basse (première année assujettie réglée ; société sans année réglée
/// comprise). Rend l'écriture, ses lignes et le statut TVA à sa date.
async fn ecriture_du_lot_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
    version: Option<i32>,
) -> Result<(JournalEntry, Vec<JournalEntryLine>, StatutTva), DbError> {
    let (entries, lignes) =
        match line_attributes::lock_full_in_tx(tx, company_id, &[entry_id]).await? {
            Ok(lus) => lus,
            Err(_) => return Err(DbError::NotFound),
        };
    let entry = entries.into_iter().next().ok_or(DbError::NotFound)?;
    if version.is_some_and(|v| v != entry.version) {
        return Err(DbError::OptimisticLockConflict);
    }
    let (inscriptions, annees) = reglages_on(tx, company_id).await?;
    let premiere = premiere_annee_assujettie_reglee(&inscriptions, &annees);
    if let Some(refus) = refus_de_borne(premiere, entry.entry_date) {
        return Err(refus);
    }
    let statut = statut_a_la_date(&inscriptions, &annees, entry.entry_date);
    Ok((entry, lignes, statut))
}

/// Recode **une** écriture (AC-4, pas 1 à 6), dans la transaction du lot et
/// son point de sauvegarde :
///
/// 1. l'écriture et ses lignes `FOR UPDATE` (lecture du geste) ; absente ou
///    d'une autre société → `NotFound` ;
/// 2. les réglages de TVA, **relus pour cette écriture** (non une fois pour
///    le lot), puis la borne basse (première année assujettie réglée) — les
///    pas 1 et 2 par [`ecriture_du_lot_in_tx`], sans jugement de `version` ;
/// 3. [`core_recodage::raison_d_ecriture`] à la date : `ReceivedMode` et
///    `NetRateVatLine` refusent ; `VatLineToPair` et `EntryPartlyCoded` non (le
///    code est choisi par l'utilisateur). Les rôles des comptes se lisent
///    **sans verrou** (une lecture partagée avant les exercices romprait
///    l'ordre des verrous du geste) ;
/// 4. une ligne citée déjà codée → `LineAlreadyCoded` (un `lineId` étranger
///    est ignoré ici : le geste le refuse) ;
/// 5. les groupes ([`core_recodage::attribuer_groupes`] sur l'état verrouillé ;
///    aucun numéro libre : invariant) ;
/// 6. le geste ([`line_attributes::apply_in_tx`]), rôle `base` : `version`,
///    lignes, réévaluation, gels, accusé, contrôles de TVA, écriture, audit.
pub async fn apply_entry_in_tx(
    tx: &mut Transaction<'_, MySql>,
    geste: &GesteRecodage,
    element: &ElementRecodage,
) -> Result<AppliedEntry, DbError> {
    let company_id = geste.ctx.company_id;
    // (1) et (2) — la `version` est jugée par le geste, au pas 6.
    let (_, lignes, statut) = ecriture_du_lot_in_tx(tx, company_id, element.entry_id, None).await?;
    // (3)
    let comptes: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    let roles =
        line_attributes::lire_roles_types_in_tx(tx, company_id, &comptes, Lecture::Conseil).await?;
    let faits = faits_de(&lignes, |a| roles.get(&a).and_then(|(r, _)| *r));
    match core_recodage::raison_d_ecriture(&statut, &faits) {
        Some(RaisonSansProposition::ReceivedMode) => {
            return Err(DbError::VatRecodingRefused(RefusRecodage::ReceivedMode));
        }
        Some(RaisonSansProposition::NetRateVatLine) => {
            let method = match &statut {
                StatutTva::Assujetti { reglage, .. } => reglage.method,
                StatutTva::NonAssujetti { .. } => {
                    return Err(DbError::Invariant(
                        "recodage : taux net sans assujettissement".into(),
                    ));
                }
            };
            return Err(DbError::VatRecodingRefused(RefusRecodage::NetRateVatLine {
                method,
            }));
        }
        _ => {}
    }
    // (4)
    for (line_id, _) in &element.lines {
        if lignes
            .iter()
            .any(|l| l.id == *line_id && l.vat_code_id.is_some())
        {
            return Err(DbError::VatRecodingRefused(
                RefusRecodage::LineAlreadyCoded { line_id: *line_id },
            ));
        }
    }
    // (5)
    let groupes = core_recodage::attribuer_groupes(&lignes_codees(&lignes), &element.lines)
        .map_err(|_| {
            DbError::Invariant(format!(
                "recodage : aucun groupe libre dans l'écriture {}",
                element.entry_id
            ))
        })?;
    // (6)
    let change = EntryAttributesChange {
        entry_id: element.entry_id,
        version: element.version,
        description: None,
        lines: element
            .lines
            .iter()
            .zip(&groupes)
            .map(|((line_id, code_id), (_, group))| LineAttributesChange {
                line_id: *line_id,
                vat: Change::Set(LineVat {
                    code_id: *code_id,
                    role: VatLineRole::Base,
                    group: *group,
                    base_amount: None,
                    activity_id: None,
                }),
                project_id: Change::Unchanged,
            })
            .collect(),
    };
    let mut faites = line_attributes::apply_in_tx(tx, &geste.ctx, std::slice::from_ref(&change))
        .await
        .map_err(|e| e.error)?;
    faites
        .pop()
        .ok_or_else(|| DbError::Invariant("recodage : aucune écriture rendue".into()))
}

// ---------------------------------------------------------------------------
// Story 82-4a — l'appariement des lignes de TVA : l'application
// ---------------------------------------------------------------------------

/// Une paire confirmée par le client : la ligne de TVA, le code et les bases
/// telles que la lecture les a proposées (ni rôle ni groupe : le serveur les
/// recalcule).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaireConfirmee {
    pub tax_line_id: i64,
    pub vat_code_id: i64,
    pub base_line_ids: Vec<i64>,
}

/// Un élément du lot d'appariement : une écriture, sa `version`, ses paires
/// confirmées (au moins une ; sélection partielle admise, C-82-4a-9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementAppariement {
    pub entry_id: i64,
    pub version: i32,
    pub pairs: Vec<PaireConfirmee>,
}

/// Le geste de recodage porte le contexte du lot (sentinelle prise une fois) ;
/// il applique aussi l'élément d'appariement (Story 82-4a, C-82-4a-2 : la
/// boucle [`appliquer_lot`] et la préparation réemployées).
impl GesteDeLot<ElementAppariement> for GesteRecodage {
    type Accepte = AppliedEntry;

    fn appliquer<'a>(
        &'a self,
        tx: &'a mut Transaction<'static, MySql>,
        element: &'a ElementAppariement,
    ) -> impl Future<Output = Result<AppliedEntry, DbError>> + Send + 'a {
        apply_pairing_in_tx(tx, self, element)
    }
}

/// Le recalcul de l'appariement d'une écriture lue sous verrou (AC-4, pas 2) :
/// statut à la date, codes, équivalences et taux par des lectures
/// ordinaires ; rôles et types des comptes **sans verrou**
/// ([`Lecture::Conseil`]) et défauts par une lecture ordinaire — **jamais** une
/// lecture partagée avant les exercices que [`line_attributes::apply_in_tx`]
/// verrouille (ordre des verrous de 82-2a, C-82-4a-12). Rend les lignes lues
/// pour l'appariement et l'appariement.
pub(crate) async fn recalculer_appariement(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry: &JournalEntry,
    lignes: &[JournalEntryLine],
    statut: &StatutTva,
) -> Result<(Vec<LigneEcriture>, Appariement), DbError> {
    let comptes: Vec<i64> = lignes.iter().map(|l| l.account_id).collect();
    let roles =
        line_attributes::lire_roles_types_in_tx(tx, company_id, &comptes, Lecture::Conseil).await?;
    let mut ids = comptes.clone();
    ids.sort_unstable();
    ids.dedup();
    let sql = format!(
        "SELECT id, default_vat_code_id FROM accounts WHERE company_id = ? AND id IN ({})",
        marques(ids.len().max(1))
    );
    let mut q =
        sqlx::query_as::<_, (i64, Option<i64>)>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    if ids.is_empty() {
        q = q.bind(0_i64);
    }
    for id in &ids {
        q = q.bind(id);
    }
    let defauts: HashMap<i64, Option<i64>> = q
        .fetch_all(&mut **tx)
        .await
        .map_err(map_db_error)?
        .into_iter()
        .collect();
    let codes = lire_codes(tx, company_id).await?;
    let periodes = lire_periodes(
        tx,
        company_id,
        &codes.codes,
        entry.entry_date,
        entry.entry_date,
    )
    .await?;
    let taux = taux_de_codes(codes.codes.values(), entry.entry_date, &periodes);
    let lignes_app = lignes_d_appariement(
        lignes,
        |a| {
            roles
                .get(&a)
                .map(|(r, _)| (*r, defauts.get(&a).copied().flatten()))
        },
        &codes,
        statut,
    )?;
    let appariement = core_recodage::apparier(&EntreeAppariement {
        statut,
        lignes: &lignes_app,
        codes: &codes.codes,
        taux: &taux,
    })
    .map_err(|_| {
        DbError::Invariant(format!(
            "appariement : aucun groupe libre dans l'écriture {}",
            entry.id
        ))
    })?;
    Ok((lignes_app, appariement))
}

/// Les paires recalculées qui correspondent, **à l'identique** (ligne de TVA,
/// code, ensemble des bases), aux paires confirmées ; la première paire
/// confirmée absente (par `taxLineId` croissant) →
/// [`RefusRecodage::PairingNoLongerMatches`].
fn paires_confirmees(
    recalculees: &[Paire],
    confirmees: &[PaireConfirmee],
) -> Result<Vec<Paire>, DbError> {
    let mut triees: Vec<&PaireConfirmee> = confirmees.iter().collect();
    triees.sort_by_key(|p| p.tax_line_id);
    let mut out = Vec::with_capacity(triees.len());
    for c in triees {
        let mut bases = c.base_line_ids.clone();
        bases.sort_unstable();
        let trouvee = recalculees.iter().find(|p| {
            let mut b = p.bases.clone();
            b.sort_unstable();
            p.tax_line_id == c.tax_line_id && p.code_id == c.vat_code_id && b == bases
        });
        match trouvee {
            Some(p) => out.push(p.clone()),
            None => {
                return Err(DbError::VatRecodingRefused(
                    RefusRecodage::PairingNoLongerMatches {
                        tax_line_id: c.tax_line_id,
                    },
                ));
            }
        }
    }
    Ok(out)
}

/// Apparie **une** écriture (Story 82-4a, AC-4), dans la transaction du lot et
/// son point de sauvegarde :
///
/// 1. l'écriture et ses lignes `FOR UPDATE` ; absente ou d'une autre société →
///    `NotFound` ; `version` différente → `OptimisticLockConflict`, jugée
///    **avant** le recalcul (C-82-4a-11) ; la borne basse (société sans année
///    réglée comprise) ;
/// 2. le recalcul ([`recalculer_appariement`]) : chaque paire confirmée doit
///    figurer à l'identique parmi les paires proposées, sinon
///    `VAT_PAIRING_NO_LONGER_MATCHES` ; les groupes des seules paires
///    confirmées ([`core_recodage::grouper_paires`]) ;
/// 3. le geste ([`line_attributes::apply_in_tx`]) : bases à coder en `base`,
///    ligne de TVA en `tax` — gels, accusé, contrôles de 81-4b, écriture en
///    place, audit.
pub async fn apply_pairing_in_tx(
    tx: &mut Transaction<'_, MySql>,
    geste: &GesteRecodage,
    element: &ElementAppariement,
) -> Result<AppliedEntry, DbError> {
    let company_id = geste.ctx.company_id;
    // (1) — le pas commun du lot, `version` jugée avant le recalcul.
    let (entry, lignes, statut) =
        ecriture_du_lot_in_tx(tx, company_id, element.entry_id, Some(element.version)).await?;
    // (2)
    let (lignes_app, appariement) =
        recalculer_appariement(tx, company_id, &entry, &lignes, &statut).await?;
    let mut retenues = paires_confirmees(&appariement.paires, &element.pairs)?;
    core_recodage::grouper_paires(&lignes_app, &mut retenues).map_err(|_| {
        DbError::Invariant(format!(
            "appariement : aucun groupe libre dans l'écriture {}",
            element.entry_id
        ))
    })?;
    // (3)
    let set = |code_id, role, group| {
        Change::Set(LineVat {
            code_id,
            role,
            group,
            base_amount: None,
            activity_id: None,
        })
    };
    let mut changes = Vec::new();
    for p in &retenues {
        for b in &p.bases_a_coder {
            changes.push(LineAttributesChange {
                line_id: *b,
                vat: set(p.code_id, VatLineRole::Base, p.groupe),
                project_id: Change::Unchanged,
            });
        }
        changes.push(LineAttributesChange {
            line_id: p.tax_line_id,
            vat: set(p.code_id, VatLineRole::Tax, p.groupe),
            project_id: Change::Unchanged,
        });
    }
    let change = EntryAttributesChange {
        entry_id: element.entry_id,
        version: element.version,
        description: None,
        lines: changes,
    };
    let mut faites = line_attributes::apply_in_tx(tx, &geste.ctx, std::slice::from_ref(&change))
        .await
        .map_err(|e| e.error)?;
    faites
        .pop()
        .ok_or_else(|| DbError::Invariant("appariement : aucune écriture rendue".into()))
}

// Les tests du dépôt sont en module en ligne (et non en fichier `#[path]`) :
// la garde des acteurs d'audit (`audit_acteur_garde.rs`, angle mort 2) lit un
// fichier de `src` entier comme de la production, mais masque un `mod` en ligne
// sous `#[cfg(test)]`.

#[cfg(test)]
mod tests {
    //! Tests du dépôt du recodage (Story 82-3b) : classement des refus d'élément,
    //! boucle de lot générique, faits de gel en lot, lecture d'une page (requêtes
    //! en nombre borné, aucun verrou). Fixtures fictives ; aucun code du jeu
    //! suisse n'est nommé (les codes sont créés par les tests).

    use super::*;
    use crate::entities::audit_log::Acteur;
    use crate::entities::journal_entry::Journal;
    use crate::entities::{NewJournalEntry, VatRegistrationFields};
    use crate::errors::ClosedPeriodExposure;
    use crate::repositories::journal_entries;
    use crate::test_fixtures::{SeededCompany, chf_line, seed_accounting_company};
    use kesh_core::accounting::freezes::{self, EtatEcriture, FreezeLevel};
    use kesh_core::accounting::vat_lines::CodeRefusTva;
    use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;
    use sqlx::MySqlPool;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    // --- refus_d_element --------------------------------------------------------

    fn exposition() -> ClosedPeriodExposure {
        ClosedPeriodExposure {
            entry_count: 1,
            fiscal_years: Vec::new(),
            locked_through: None,
        }
    }

    /// Les refus d'élément, un par variante classée `true`.
    fn refus_d_element_attendus() -> Vec<DbError> {
        vec![
            DbError::NotFound,
            DbError::OptimisticLockConflict,
            DbError::FiscalYearClosed,
            DbError::LaterFiscalYearClosed {
                fiscal_year_id: 1,
                fiscal_year_name: "Exercice".into(),
            },
            DbError::AccountFrozen {
                account_id: 1,
                account_number: "4000".into(),
                level: FreezeLevel::Full,
                frozen_through: d(2024, 12, 31),
                attempted: d(2024, 3, 1),
            },
            DbError::PeriodLocked {
                locked_through: d(2024, 1, 1),
                attempted: d(2024, 1, 1),
            },
            DbError::EntryIsFxRevaluation,
            DbError::LineAttributesClosedPeriod(exposition()),
            DbError::LineAttributesClosedPeriodAdminOnly(exposition()),
            DbError::LineAttributesUnknownLine { position: 1 },
            DbError::VatLineRefused(RefusTva {
                code: CodeRefusTva::CodeNotFound,
                ligne: 1,
                groupe: None,
                motif_non_assujetti: None,
                motif_activite: None,
                activite: None,
                piece_en_attente: false,
            }),
            DbError::VatRecodingRefused(RefusRecodage::BeforeFirstYear { year: None }),
            DbError::VatRecodingRefused(RefusRecodage::LineAlreadyCoded { line_id: 1 }),
            DbError::VatRecodingRefused(RefusRecodage::ReceivedMode),
            DbError::VatRecodingRefused(RefusRecodage::NetRateVatLine {
                method: VatMethod::NetTaxRate,
            }),
            // Story tva4b-1 (revue de code P1, H1).
            DbError::EntryNotModifiable(ModificationGuard::Owned {
                blocker: ReversalBlocker::OwnedByVatReturn,
                document_id: Some(7),
                document_label: None,
            }),
        ]
    }

    /// L'ensemble clos des `errorCode` d'un élément refusé (AC-4, § 10).
    const CODES_D_ELEMENT: &[&str] = &[
        "NOT_FOUND",
        "OPTIMISTIC_LOCK_CONFLICT",
        "FISCAL_YEAR_CLOSED",
        "LATER_FISCAL_YEAR_CLOSED",
        "ACCOUNT_FROZEN",
        "PERIOD_LOCKED",
        "ENTRY_IS_FX_REVALUATION",
        "LINE_ATTRIBUTES_CLOSED_PERIOD",
        "LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY",
        "LINE_ATTRIBUTES_UNKNOWN_LINE",
        "VAT_RECODING_BEFORE_FIRST_YEAR",
        "VAT_RECODING_LINE_ALREADY_CODED",
        "VAT_RECODING_RECEIVED_MODE",
        "VAT_RECODING_NET_RATE_VAT_LINE",
        "OWNED_BY_VAT_RETURN",
    ];

    #[test]
    fn chaque_refus_d_element_est_classe_et_rend_un_code_de_l_ensemble() {
        for e in refus_d_element_attendus() {
            assert!(refus_d_element(&e), "{e:?} est un refus d'élément");
            let code = code_d_element(&e);
            assert!(
                CODES_D_ELEMENT.contains(&code) || code.starts_with("VAT_"),
                "{e:?} rend {code}, hors de l'ensemble clos"
            );
        }
    }

    #[test]
    fn les_erreurs_non_metier_sont_des_erreurs_du_lot() {
        for e in [
            DbError::Invariant("x".into()),
            DbError::Sqlx(sqlx::Error::RowNotFound),
            DbError::ConnectionUnavailable("x".into()),
            DbError::InvalidInput("x".into()),
            DbError::DataLengthOrRange("x".into()),
            DbError::UniqueConstraintViolation("x".into()),
            DbError::ProjectReassignmentClosedPeriod(exposition()),
            DbError::EntryIsReversed,
            // Les autres gardes de modification restent des erreurs du lot.
            DbError::EntryNotModifiable(ModificationGuard::Owned {
                blocker: ReversalBlocker::OwnedByInvoice,
                document_id: Some(1),
                document_label: None,
            }),
            DbError::EntryNotModifiable(ModificationGuard::Lettered { code: "A".into() }),
        ] {
            assert!(!refus_d_element(&e), "{e:?} n'est pas un refus d'élément");
        }
    }

    // --- appliquer_lot -----------------------------------------------------------

    /// Un geste d'essai, **autre** que le recodage : écrit l'identifiant dans une
    /// table temporaire, puis refuse `2` (refus d'élément) ou `99` (erreur du lot).
    struct GesteEssai;

    impl GesteDeLot<i64> for GesteEssai {
        type Accepte = i64;

        async fn appliquer<'a>(
            &'a self,
            tx: &'a mut Transaction<'static, MySql>,
            element: &'a i64,
        ) -> Result<i64, DbError> {
            sqlx::query("INSERT INTO essai_lot (id) VALUES (?)")
                .bind(element)
                .execute(&mut **tx)
                .await
                .map_err(map_db_error)?;
            match element {
                2 => Err(DbError::OptimisticLockConflict),
                99 => Err(DbError::Invariant("erreur du lot".into())),
                n => Ok(n * 10),
            }
        }
    }

    async fn lot_d_essai(
        pool: &MySqlPool,
        elements: &[i64],
    ) -> (Result<Vec<SortElement<i64>>, DbError>, Vec<i64>) {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("CREATE TEMPORARY TABLE essai_lot (id BIGINT PRIMARY KEY)")
            .execute(&mut *tx)
            .await
            .unwrap();
        let r = appliquer_lot(&mut tx, elements, |e| *e, &GesteEssai).await;
        let ecrits: Vec<i64> = sqlx::query_scalar("SELECT id FROM essai_lot ORDER BY id")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        (r, ecrits)
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn la_boucle_annule_le_seul_element_refuse(pool: MySqlPool) {
        let (r, ecrits) = lot_d_essai(&pool, &[1, 2, 3]).await;
        let sorts = r.unwrap();
        assert_eq!(sorts.len(), 3);
        assert!(matches!(sorts[0], (1, Ok(10))));
        assert!(matches!(
            sorts[1],
            (2, Err(DbError::OptimisticLockConflict))
        ));
        assert!(matches!(sorts[2], (3, Ok(30))));
        assert_eq!(ecrits, vec![1, 3], "rien d'écrit pour l'élément refusé");
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn une_erreur_du_lot_remonte_sans_element_suivant(pool: MySqlPool) {
        let (r, ecrits) = lot_d_essai(&pool, &[1, 99, 3]).await;
        assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
        assert_eq!(
            ecrits,
            vec![1, 99],
            "ni retour au point de sauvegarde, ni élément suivant"
        );
    }

    // --- faits de gel en lot -----------------------------------------------------

    fn admin(s: &SeededCompany) -> Acteur {
        Acteur::utilisateur(s.admin_user_id)
    }

    async fn ecriture(
        pool: &MySqlPool,
        s: &SeededCompany,
        date: NaiveDate,
        lignes: &[(&str, Decimal, Decimal)],
    ) -> i64 {
        journal_entries::create(
            pool,
            s.fiscal_year_id,
            admin(s),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: date,
                journal: Journal::OD,
                description: "Écriture à recoder".into(),
                project_id: None,
                lines: lignes
                    .iter()
                    .map(|(c, dt, ct)| chf_line(s.accounts[c], *dt, *ct))
                    .collect(),
            },
        )
        .await
        .expect("écriture de montage")
        .entry
        .id
    }

    async fn vente(pool: &MySqlPool, s: &SeededCompany, date: NaiveDate) -> i64 {
        ecriture(
            pool,
            s,
            date,
            &[
                ("1100", dec!(100), Decimal::ZERO),
                ("3000", Decimal::ZERO, dec!(100)),
            ],
        )
        .await
    }

    #[sqlx::test(migrations = "./test-schema")]
    async fn les_faits_en_lot_egalent_les_faits_unitaires(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        let a = vente(&pool, &s, d(2024, 3, 1)).await;
        let b = ecriture(
            &pool,
            &s,
            d(2024, 6, 1),
            &[
                ("4000", dec!(50), Decimal::ZERO),
                ("1000", Decimal::ZERO, dec!(50)),
            ],
        )
        .await;
        sqlx::query("UPDATE accounts SET frozen_amounts_through = ? WHERE id = ?")
            .bind(d(2024, 12, 31))
            .bind(s.accounts["4000"])
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
            .bind(d(2024, 4, 30))
            .bind(s.company_id)
            .execute(&pool)
            .await
            .unwrap();
        let mut tx = pool.begin().await.unwrap();
        let lot =
            journal_entries::screen_freeze_facts_many(&mut tx, s.company_id, &[b, a, 999_999])
                .await
                .unwrap();
        assert_eq!(lot.len(), 2, "une écriture absente manque au résultat");
        for id in [a, b] {
            let unitaire = journal_entries::modification_state(&mut tx, s.company_id, id)
                .await
                .unwrap();
            let f = &lot[&id];
            let permission = freezes::edit_permission(&freezes::gels_from_facts(
                &f.faits,
                EtatEcriture {
                    date: f.date,
                    account_ids: &f.comptes,
                    coded: f.coded,
                },
            ));
            assert_eq!(permission, unitaire.permission, "écriture {id}");
        }
        tx.rollback().await.unwrap();
    }

    // --- lecture d'une page -------------------------------------------------------

    /// Inscrit la société dès 2020 et règle 2024 (effective, convenu) ; crée un
    /// code de vente imposable valide en effective, posé en défaut sur 3000.
    async fn societe_assujettie(pool: &MySqlPool, s: &SeededCompany) -> i64 {
        // Le code prend la catégorie `normal`, dont le semis pose le taux 2024 :
        // l'aperçu lit donc les périodes de taux et les résout à chaque date.
        let mut tx = pool.begin().await.unwrap();
        vat_settings::create_registration_in_tx(
            &mut tx,
            s.company_id,
            &VatRegistrationFields {
                registered_from: d(2020, 1, 1),
                registered_to: None,
                vat_number: "CHE123456789".into(),
            },
        )
        .await
        .unwrap();
        vat_settings::create_year_in_tx(
            &mut tx,
            s.company_id,
            &ReglageAnnee {
                year: 2024,
                method: VatMethod::Effective,
                periodicity: VatPeriodicity::Quarterly,
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        let code: i64 = sqlx::query_scalar(
            "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'ESSAI', 'Libellé', 'sale', 'normal', TRUE, FALSE, FALSE, 100) RETURNING id",
        )
        .bind(s.company_id)
        .fetch_one(pool)
        .await
        .unwrap();
        sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
            .bind(code)
            .bind(s.accounts["3000"])
            .execute(pool)
            .await
            .unwrap();
        code
    }

    /// Le nombre d'instructions envoyées par la connexion (`Questions`).
    async fn instructions(conn: &mut MySqlConnection) -> i64 {
        let (_, v): (String, String) = sqlx::query_as("SHOW SESSION STATUS LIKE 'Questions'")
            .fetch_one(conn)
            .await
            .unwrap();
        v.parse().unwrap()
    }

    /// Les instructions d'une page de toute la période.
    async fn requetes_d_une_page(pool: &MySqlPool, s: &SeededCompany) -> (i64, usize) {
        let mut tx = pool.begin().await.unwrap();
        let comptes = comptes_selectionnes(&mut tx, s.company_id, None)
            .await
            .unwrap()
            .unwrap();
        let avant = instructions(&mut tx).await;
        let page = lire_page(
            &mut tx,
            s.company_id,
            &FiltrePage {
                from: d(2024, 1, 1),
                to: d(2024, 12, 31),
                comptes: &comptes,
                apres: None,
                limit: 200,
            },
        )
        .await
        .unwrap();
        let apres = instructions(&mut tx).await;
        tx.rollback().await.unwrap();
        (apres - avant - 1, page.entries.len())
    }

    /// Une vente de `montant` à `date` (montants distincts : une écriture
    /// identique à la même date serait refusée en doublon probable).
    async fn vente_de(pool: &MySqlPool, s: &SeededCompany, date: NaiveDate, montant: u32) -> i64 {
        let m = Decimal::from(montant);
        ecriture(
            pool,
            s,
            date,
            &[("1100", m, Decimal::ZERO), ("3000", Decimal::ZERO, m)],
        )
        .await
    }

    /// AC-3 : le nombre de requêtes d'une page ne croît ni avec le nombre
    /// d'écritures ni avec le nombre de leurs **dates distinctes** (faits de gel
    /// en lot, codes une fois, périodes de taux de l'intervalle lues une fois et
    /// résolues en mémoire — revue de code P1, M-1). Chaque écriture a sa propre
    /// date (une année de saisie), et chacune porte une proposition : la page
    /// joue donc les contrôles à blanc, et la résolution des taux, pour chaque
    /// date (avant le correctif, une lecture de taux par date distincte).
    #[sqlx::test(migrations = "./test-schema")]
    async fn une_page_lit_en_un_nombre_borne_de_requetes(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        societe_assujettie(&pool, &s).await;
        let jour = |k: u32| d(2024, 1, 1) + chrono::Days::new(u64::from(k) * 7);
        for k in 0..3u32 {
            vente_de(&pool, &s, jour(k), 100 + k).await;
        }
        let (trois, n) = requetes_d_une_page(&pool, &s).await;
        assert_eq!(n, 3);
        for k in 3..30u32 {
            vente_de(&pool, &s, jour(k), 100 + k).await;
        }
        let (trente, n) = requetes_d_une_page(&pool, &s).await;
        assert_eq!(n, 30);
        assert_eq!(
            trois, trente,
            "même nombre de requêtes pour 3 et 30 écritures de dates toutes distinctes"
        );
    }

    /// Une page de toute l'année 2024, comptes par défaut, après `apres`.
    async fn page_2024(
        pool: &MySqlPool,
        s: &SeededCompany,
        apres: Option<(NaiveDate, i64)>,
    ) -> (Vec<i64>, PageRecodage) {
        let mut tx = pool.begin().await.unwrap();
        let comptes = comptes_selectionnes(&mut tx, s.company_id, None)
            .await
            .unwrap()
            .unwrap();
        let page = lire_page(
            &mut tx,
            s.company_id,
            &FiltrePage {
                from: d(2024, 1, 1),
                to: d(2024, 12, 31),
                comptes: &comptes,
                apres,
                limit: 200,
            },
        )
        .await
        .unwrap();
        tx.rollback().await.unwrap();
        (comptes, page)
    }

    /// AC-2, taille d'une page (revue de code P1, M-2) : onze écritures de 500
    /// lignes chacune (499 débits, un crédit sur le compte à défaut) ; la page
    /// s'arrête **avant** l'écriture qui dépasserait `MAX_RECODING_PAGE_LINES`
    /// (dix écritures, 5000 lignes), bien en deçà de `limit` ; `nextCursor` est
    /// la dernière écriture rendue, et la reprise rend la onzième, sans curseur.
    #[sqlx::test(migrations = "./test-schema")]
    async fn une_page_s_arrete_avant_de_depasser_la_borne_de_lignes(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        societe_assujettie(&pool, &s).await;
        let mut ids = Vec::new();
        for k in 0..11u32 {
            let date = d(2024, 2, 1 + k);
            let mut lignes: Vec<_> = (0..499)
                .map(|_| chf_line(s.accounts["1100"], dec!(1), Decimal::ZERO))
                .collect();
            lignes.push(chf_line(s.accounts["3000"], Decimal::ZERO, dec!(499)));
            let id = journal_entries::create(
                &pool,
                s.fiscal_year_id,
                admin(&s),
                NewJournalEntry {
                    company_id: s.company_id,
                    entry_date: date,
                    journal: Journal::OD,
                    description: format!("Écriture pleine {k}"),
                    project_id: None,
                    lines: lignes,
                },
            )
            .await
            .expect("écriture de 500 lignes")
            .entry
            .id;
            ids.push((date, id));
        }
        let (_, page) = page_2024(&pool, &s, None).await;
        assert_eq!(
            page.lines_without_code, 11,
            "le compte porte sur le filtre entier"
        );
        assert_eq!(
            page.entries.iter().map(|e| e.entry.id).collect::<Vec<_>>(),
            ids[..10].iter().map(|(_, id)| *id).collect::<Vec<_>>(),
            "dix écritures, 5000 lignes : la onzième dépasserait la borne"
        );
        let lignes: usize = page.entries.iter().map(|e| e.lines.len()).sum();
        assert_eq!(lignes, MAX_RECODING_PAGE_LINES);
        assert_eq!(page.next_cursor, Some(ids[9]), "reprise après la dixième");
        let (_, suite) = page_2024(&pool, &s, page.next_cursor).await;
        assert_eq!(
            suite.entries.iter().map(|e| e.entry.id).collect::<Vec<_>>(),
            vec![ids[10].1]
        );
        assert_eq!(suite.next_cursor, None, "dernière page");
    }

    /// AC-2, comptes archivés (revue de code P1, M-2) : un compte archivé qui
    /// porte un défaut est dans la sélection par défaut, et sa ligne sans code
    /// est candidate, avec la proposition de son défaut.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_compte_archive_a_defaut_est_retenu_par_defaut(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        let code = societe_assujettie(&pool, &s).await;
        let id = vente(&pool, &s, d(2024, 3, 1)).await;
        sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
            .bind(s.accounts["3000"])
            .execute(&pool)
            .await
            .unwrap();
        let (comptes, page) = page_2024(&pool, &s, None).await;
        assert!(comptes.contains(&s.accounts["3000"]), "{comptes:?}");
        let e = page
            .entries
            .iter()
            .find(|e| e.entry.id == id)
            .expect("l'écriture est listée");
        let l = e
            .lines
            .iter()
            .find(|l| l.line.account_id == s.accounts["3000"])
            .unwrap();
        assert!(l.candidate, "la ligne du compte archivé est candidate");
        assert!(
            matches!(
                l.proposal,
                Some(PropositionLigne::Code { code_id, source: SourceProposition::Compte, .. })
                    if code_id == code
            ),
            "{:?}",
            l.proposal
        );
    }

    /// AC-3 : la lecture d'une page ne prend aucun verrou (ni écriture, ni
    /// compte) : une transaction concurrente les prend sans attendre.
    #[sqlx::test(migrations = "./test-schema")]
    async fn la_lecture_d_une_page_ne_tient_aucun_verrou(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        societe_assujettie(&pool, &s).await;
        let id = vente(&pool, &s, d(2024, 3, 1)).await;
        let mut tx = pool.begin().await.unwrap();
        let comptes = comptes_selectionnes(&mut tx, s.company_id, None)
            .await
            .unwrap()
            .unwrap();
        let page = lire_page(
            &mut tx,
            s.company_id,
            &FiltrePage {
                from: d(2024, 1, 1),
                to: d(2024, 12, 31),
                comptes: &comptes,
                apres: None,
                limit: 50,
            },
        )
        .await
        .unwrap();
        assert_eq!(page.entries.len(), 1);
        for (sonde, cible) in [
            (
                "SELECT id FROM journal_entries WHERE id = ? FOR UPDATE NOWAIT",
                id,
            ),
            (
                "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT",
                s.accounts["3000"],
            ),
            (
                "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT",
                s.accounts["1100"],
            ),
        ] {
            assert!(
                crate::test_fixtures::sonde_verrou_nowait(&pool, sonde, cible).await,
                "{sonde} ({cible}) : libre"
            );
        }
        tx.rollback().await.unwrap();
    }

    // --- Story 82-4a — l'appariement ------------------------------------------

    /// AC-4 : le refus « ne correspond plus » est un refus d'élément, de code
    /// `VAT_PAIRING_NO_LONGER_MATCHES` (ensemble clos complété).
    #[test]
    fn la_paire_qui_ne_correspond_plus_est_un_refus_d_element() {
        let e =
            DbError::VatRecodingRefused(RefusRecodage::PairingNoLongerMatches { tax_line_id: 7 });
        assert!(refus_d_element(&e));
        assert_eq!(e.error_code(), "VAT_PAIRING_NO_LONGER_MATCHES");
    }

    /// Un compte de TVA due ajouté à la société de montage ; rend son id.
    async fn compte_tva_due(pool: &MySqlPool, s: &SeededCompany) -> i64 {
        sqlx::query_scalar(
            "INSERT INTO accounts (company_id, number, name, account_type, role) \
             VALUES (?, '2200', 'TVA due', 'Liability', 'VatPayable') RETURNING id",
        )
        .bind(s.company_id)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    /// Une vente à TVA due sans code : 108.10 = 100 + 8.10.
    async fn vente_avec_tva(pool: &MySqlPool, s: &SeededCompany, tva: i64) -> i64 {
        journal_entries::create(
            pool,
            s.fiscal_year_id,
            admin(s),
            NewJournalEntry {
                company_id: s.company_id,
                entry_date: d(2024, 3, 1),
                journal: Journal::OD,
                description: "Vente à apparier".into(),
                project_id: None,
                lines: vec![
                    chf_line(s.accounts["1100"], dec!(108.10), Decimal::ZERO),
                    chf_line(s.accounts["3000"], Decimal::ZERO, dec!(100)),
                    chf_line(tva, Decimal::ZERO, dec!(8.10)),
                ],
            },
        )
        .await
        .expect("vente de montage")
        .entry
        .id
    }

    /// AC-4 (C-82-4a-12) : le recalcul, sur une écriture tenue `FOR UPDATE`,
    /// propose la paire sans prendre **aucun** verrou sur les comptes — une
    /// transaction concurrente les prend sans attendre.
    #[sqlx::test(migrations = "./test-schema")]
    async fn le_recalcul_ne_verrouille_aucun_compte(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        let code = societe_assujettie(&pool, &s).await;
        let tva = compte_tva_due(&pool, &s).await;
        let id = vente_avec_tva(&pool, &s, tva).await;
        let mut tx = pool.begin().await.unwrap();
        let (entries, lignes) = line_attributes::lock_full_in_tx(&mut tx, s.company_id, &[id])
            .await
            .unwrap()
            .unwrap();
        let (inscriptions, annees) = reglages_on(&mut tx, s.company_id).await.unwrap();
        let statut = statut_a_la_date(&inscriptions, &annees, entries[0].entry_date);
        let (_, appariement) =
            recalculer_appariement(&mut tx, s.company_id, &entries[0], &lignes, &statut)
                .await
                .unwrap();
        assert_eq!(appariement.paires.len(), 1, "{appariement:?}");
        assert_eq!(appariement.paires[0].code_id, code);
        for cible in [s.accounts["1100"], s.accounts["3000"], tva] {
            assert!(
                crate::test_fixtures::sonde_verrou_nowait(
                    &pool,
                    "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT",
                    cible
                )
                .await,
                "compte {cible} : libre"
            );
        }
        tx.rollback().await.unwrap();
    }

    /// AC-2 : la page de l'appariement lit en un nombre borné de requêtes (la
    /// projection commune), quel que soit le nombre d'écritures.
    #[sqlx::test(migrations = "./test-schema")]
    async fn une_page_d_appariement_lit_en_un_nombre_borne_de_requetes(pool: MySqlPool) {
        let s = seed_accounting_company(&pool).await.unwrap();
        societe_assujettie(&pool, &s).await;
        let tva = compte_tva_due(&pool, &s).await;
        let jour = |k: u32| d(2024, 1, 1) + chrono::Days::new(u64::from(k) * 7);
        let mesure = |pool: MySqlPool, cid: i64| async move {
            let mut tx = pool.begin().await.unwrap();
            let avant = instructions(&mut tx).await;
            let page = lire_page_appariement(
                &mut tx,
                cid,
                &FiltreAppariement {
                    from: d(2024, 1, 1),
                    to: d(2024, 12, 31),
                    apres: None,
                    limit: 200,
                },
            )
            .await
            .unwrap();
            let apres = instructions(&mut tx).await;
            tx.rollback().await.unwrap();
            (apres - avant - 1, page.entries.len())
        };
        let ecrire = |k: u32| {
            let pool = pool.clone();
            let s = &s;
            async move {
                let m = Decimal::from(100 + k);
                let t = (m * dec!(0.081)).round_dp(2);
                journal_entries::create(
                    &pool,
                    s.fiscal_year_id,
                    admin(s),
                    NewJournalEntry {
                        company_id: s.company_id,
                        entry_date: jour(k),
                        journal: Journal::OD,
                        description: format!("Vente {k}"),
                        project_id: None,
                        lines: vec![
                            chf_line(s.accounts["1100"], m + t, Decimal::ZERO),
                            chf_line(s.accounts["3000"], Decimal::ZERO, m),
                            chf_line(tva, Decimal::ZERO, t),
                        ],
                    },
                )
                .await
                .expect("vente")
            }
        };
        for k in 0..3 {
            ecrire(k).await;
        }
        let (trois, n) = mesure(pool.clone(), s.company_id).await;
        assert_eq!(n, 3);
        for k in 3..20 {
            ecrire(k).await;
        }
        let (vingt, n) = mesure(pool.clone(), s.company_id).await;
        assert_eq!(n, 20);
        assert_eq!(trois, vingt);
    }
}
