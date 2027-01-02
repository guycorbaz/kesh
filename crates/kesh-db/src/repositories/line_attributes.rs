//! Le geste « attributs de ligne » — Story 82-2a (conception TVA-2.2) :
//! modifier le code TVA, le rôle, le groupe et la base déclarée d'une ligne, son
//! compte analytique et le libellé de l'écriture, **sans remplacer les lignes**.
//!
//! Le `PUT` d'une écriture supprime puis réinsère toutes ses lignes (leurs
//! identifiants changent) et n'a aucun canal d'accusé. Ce geste met les lignes
//! à jour **en place** (`UPDATE … WHERE id = ?`) : identifiants, ordre,
//! montants, comptes, lettrage et partie en devise restent intacts. Il ne juge
//! **ni** les montants, **ni** la date, **ni** les comptes : il n'en change
//! aucun.
//!
//! # Le patron
//!
//! La réaffectation analytique d'une facture (Story 36-16a,
//! [`super::project_reassignment`]) : sentinelle de société, écritures puis
//! lignes `FOR UPDATE` par `id` croissant, exercices `FOR UPDATE` par
//! `start_date`, refus de l'exposition, puis seulement les `UPDATE`.
//!
//! # Ordre des verrous et des refus (AC-3)
//!
//! 1. sentinelle `companies … FOR UPDATE`, qui rend `books_locked_through` lue
//!    sous ce verrou — prise par l'**appelant** ([`apply_one`] pour la route,
//!    la route de lot du recodage pour elle) et passée dans [`Ctx`] ;
//! 2. en-têtes puis lignes des écritures de l'appel `FOR UPDATE`, par `id`
//!    croissant (lignes **sans jointure** : une jointure sur `accounts`
//!    verrouillerait les comptes) ; écriture absente ou d'une autre société →
//!    `404` ; **`version`** périmée → `409 OPTIMISTIC_LOCK_CONFLICT` ; `lineId`
//!    qui n'est pas une ligne de l'écriture →
//!    [`DbError::LineAttributesUnknownLine`] ;
//! 3. **rien à faire** (chaque attribut demandé égale déjà l'état en base, en
//!    valeur ; le libellé comparé après `trim`) → rien d'écrit, ni contrôle de
//!    gel ni de TVA ;
//! 4. écriture de **réévaluation** → `409 ENTRY_IS_FX_REVALUATION`, quel que
//!    soit l'attribut ;
//! 5. **garde de propriété** (`modification_guard`), pour le **libellé et le
//!    compte analytique seulement**, et seulement quand l'un d'eux change ; les
//!    attributs de TVA n'y sont pas soumis (une écriture de pièce, une
//!    contre-passée ou une contre-passation se recodent) ; la marque de lettrage
//!    n'empêche rien ; **sauf** l'écriture de décompte d'un décompte de TVA
//!    (Story tva4b-1, AC-20) **et la paire d'une comptabilisation annulée**
//!    (l'écriture annulée et sa contre-passation, nommées par
//!    `vat_return_settlement_cancellations`) : un attribut de TVA qui change y
//!    rend `409 OWNED_BY_VAT_RETURN` (5 bis) ; **ni** une écriture de transition
//!    convenu ↔ reçu (art. 106 OTVA) ou sa contre-passation (Story 87-3a, revue
//!    P5, M-1) : `409 VAT_TRANSITION_ENTRY` (5 bis, avant le décompte) ;
//! 6. **comptes analytiques nouveaux** (absents de l'écriture avant) :
//!    `projects::validate_taggable_in_tx` — jugés **avant** les gels, au rang de
//!    36-16a (le `PUT`, lui, diffère ce refus après eux) ;
//! 7. **faits de gel sous verrou**
//!    ([`super::project_reassignment::entry_gel_facts_in_tx`]) : exercices `FOR
//!    UPDATE` par `start_date`, exercices postérieurs clos, bornes de gel des
//!    comptes de toutes les lignes en partagé ; puis, **si le déclencheur de TVA
//!    est vrai** ([`tva_changee`]), le rôle et le type de ces comptes, même
//!    verrou partagé, même ordre ([`lire_roles_types_in_tx`]) ;
//! 8. **décision des gels** : `freezes::edit_permission`, pour chaque geste en
//!    jeu (`VatAttributes` si un `vat` change, `OtherAttributes` si le libellé
//!    ou un compte analytique change) — un refus d'abord (le plus strict au
//!    rang, puis `VatAttributes` avant `OtherAttributes`, puis la plus petite
//!    écriture), puis l'accusé ;
//! 9. **contrôles de TVA** de la Story tva1-4b sur l'écriture **après**
//!    modification, quand le déclencheur est vrai — après les gels, non avant
//!    comme au `PUT` (C-82-2-17) ;
//! 10. les `UPDATE`, l'audit `journal_entry.line_attributes_changed` et la
//!     relecture, **dans la transaction de l'appelant**, qui fait le `COMMIT`.
//!
//! **Aucun `UPDATE` ne précède le pas 10** : un refus n'écrit rien. Les étapes
//! se jugent pour **toutes** les écritures de l'appel avant l'étape suivante :
//! le refus rendu est le premier dans l'ordre des étapes, puis des `id`.
//!
//! # Cycles de verrous connus
//!
//! - exercice ↔ `companies` (clôture, acceptation par rapprochement) ;
//! - lignes ↔ écriture avec l'acte 1 du lettrage ;
//! - compte en partagé ↔ pose d'un gel `FOR UPDATE` ;
//! - écriture `FOR UPDATE` ↔ sentinelle de société, avec la contre-passation, le
//!   `PUT` et toute création d'écriture (le geste prend la sentinelle puis
//!   l'écriture, elles l'écriture puis la sentinelle en partagé) ;
//! - lignes `FOR UPDATE` ↔ compte en partagé, avec le changement d'un compte
//!   (`accounts::has_journal_line_locked` tient le compte puis une ligne) ;
//! - au lot du recodage (un appel par écriture, chacun dans son point de
//!   sauvegarde), les exercices ne suivent plus l'ordre global des
//!   `start_date` : cycle possible avec une clôture.
//!
//! Tous sont bornés par le **rejeu** (`retry_on_deadlock` à la route, rejeu du
//! lot entier au recodage) ; la `version` rend le rejeu sûr.
//!
//! # Le contrat de [`apply_in_tx`] (AC-9)
//!
//! Par appel : (a) **rien d'écrit sur un refus** (une erreur pendant le pas 10 —
//! `Invariant`, base — laisse la transaction dans un état que l'**appelant**
//! annule, par `ROLLBACK` ou `ROLLBACK TO SAVEPOINT`) ; (b) le jugement de
//! **toutes** les écritures de l'appel, ou le premier refus. Le sort d'un refus
//! est le choix de l'appelant : tout-ou-rien (un appel pour le lot) ou
//! `{ accepted, failed }` (un appel par écriture, par `id` croissant, chacun
//! dans son point de sauvegarde, la sentinelle prise une fois avant le premier ;
//! l'accusé se juge alors par écriture). Aucun « à blanc » n'est offert : un
//! aperçu appelle la fonction dans un point de sauvegarde qu'il annule, ou lit
//! `edit_permission` et [`super::vat_lines::controler_tva_in_tx`] sans écrire.
//!
//! **Le geste n'infère jamais un code** : il pose ce que le client envoie.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use kesh_core::accounting::freezes::{self, EditPermission, EtatEcriture, Gel, Gesture, Verdict};
use kesh_core::accounting::vat_lines::{AvertissementTva, LigneACoder, LineVat};
use kesh_core::chart_of_accounts::{AccountRole, AccountType};
use sqlx::{MySql, MySqlPool, Transaction};

use crate::entities::audit_log::Acteur;
use crate::entities::{JournalEntry, JournalEntryLine, NewAuditLogEntry};
use crate::errors::{DbError, map_db_error};
use crate::errors::{ModificationGuard, ReversalBlocker};
use crate::repositories::journal_entries::{
    DocumentKind, ENTRY_COLUMNS, LINE_OWN_COLUMNS, Lecture, document_owners, entry_snapshot_json,
    est_ligne_de_reevaluation, modification_guard, modification_refusal, refusal_of,
    vat_columns_match, with_vat_warnings,
};
use crate::repositories::project_reassignment::{
    self, EntryGelFacts, LockedEntry, LockedLine, exposure_of, lock_company_sentinel_in_tx,
};
use crate::repositories::{audit_log, projects, vat_lines};

/// Un attribut demandé : **absent = inchangé**, `null` = retiré, valeur = posée
/// (patron `DefaultVatCodeChange` de la Story tva1-4a).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Change<T> {
    /// Champ absent : l'attribut ne change pas.
    #[default]
    Unchanged,
    /// `null` : l'attribut est retiré.
    Clear,
    /// L'attribut posé (un `vat` posé remplace l'objet entier).
    Set(T),
}

impl<T: Clone> Change<T> {
    /// L'attribut après le changement, depuis l'actuel.
    pub fn resolve(&self, current: Option<T>) -> Option<T> {
        match self {
            Self::Unchanged => current,
            Self::Clear => None,
            Self::Set(v) => Some(v.clone()),
        }
    }
}

/// Les attributs demandés pour **une** ligne, désignée par son identifiant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineAttributesChange {
    pub line_id: i64,
    pub vat: Change<LineVat>,
    pub project_id: Change<i64>,
}

/// Les attributs demandés pour **une** écriture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryAttributesChange {
    pub entry_id: i64,
    /// La `version` de l'écriture, exigée.
    pub version: i32,
    /// `None` = libellé inchangé ; `Some` = le libellé (comparé et écrit après
    /// `trim` ; sa forme — non vide, longueur — est jugée par l'appelant).
    pub description: Option<String>,
    pub lines: Vec<LineAttributesChange>,
}

/// Le contexte d'un appel à [`apply_in_tx`].
#[derive(Debug, Clone, Copy)]
pub struct Ctx {
    pub company_id: i64,
    /// L'auteur (la clé d'API quand il y en a une), porté par l'audit.
    pub acteur: Acteur,
    /// L'auteur est un Administrateur **en session** (pas une clé d'API).
    pub may_acknowledge: bool,
    /// L'auteur a accusé l'avertissement de période close.
    pub acknowledge: bool,
    /// La borne du verrou des livres, lue **sous la sentinelle** par l'appelant.
    pub books_locked_through: Option<NaiveDate>,
}

/// Ce que rend le geste pour une écriture : l'écriture et ses lignes (par
/// `line_order`) lues **dans la transaction**, les avertissements de TVA, et
/// si elle a changé.
#[derive(Debug, Clone)]
pub struct AppliedEntry {
    pub entry: JournalEntry,
    pub lines: Vec<JournalEntryLine>,
    pub warnings: Vec<AvertissementTva>,
    pub changed: bool,
}

/// Un refus du geste, qui **nomme l'écriture** (le lot du recodage le présente
/// par écriture).
#[derive(Debug)]
pub struct LineAttributesError {
    pub entry_id: i64,
    pub error: DbError,
}

impl std::fmt::Display for LineAttributesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "écriture {} : {}", self.entry_id, self.error)
    }
}

impl std::error::Error for LineAttributesError {}

/// Une écriture de l'appel, lue sous verrou, et ce que le geste y changerait.
struct Plan<'a> {
    change: &'a EntryAttributesChange,
    entry: JournalEntry,
    /// Les lignes avant, par `line_order`.
    lines: Vec<JournalEntryLine>,
    /// Les lignes après, par `line_order`.
    after: Vec<JournalEntryLine>,
    /// Le libellé après (celui d'avant s'il ne change pas).
    description: String,
    vat_changed: bool,
    other_changed: bool,
}

impl Plan<'_> {
    fn changed(&self) -> bool {
        self.vat_changed || self.other_changed
    }

    /// Les gestes en jeu, `VatAttributes` d'abord (ordre des ex æquo, AC-4).
    fn gestures(&self) -> Vec<Gesture> {
        let mut g = Vec::new();
        if self.vat_changed {
            g.push(Gesture::VatAttributes);
        }
        if self.other_changed {
            g.push(Gesture::OtherAttributes);
        }
        g
    }

    fn locked_entry(&self) -> LockedEntry {
        LockedEntry {
            id: self.entry.id,
            fiscal_year_id: self.entry.fiscal_year_id,
            entry_date: self.entry.entry_date,
        }
    }
}

/// Pose les colonnes de TVA d'une ligne depuis `vat` (les quatre ensemble,
/// `NULL` ensemble au retrait).
fn set_vat_columns(l: &mut JournalEntryLine, vat: Option<&LineVat>) {
    l.vat_code_id = vat.map(|v| v.code_id);
    l.vat_role = vat.map(|v| v.role.as_str().to_string());
    l.vat_group = vat.map(|v| v.group);
    l.vat_base_amount = vat.and_then(|v| v.base_amount);
    // Story 86-3b (AC-5) : l'activité voyage avec `vat`.
    l.vat_activity_id = vat.and_then(|v| v.activity_id);
}

/// L'état d'après d'une ligne demandée, et si son `vat` ou son compte
/// analytique change (comparés **en valeur** : `1.0 == 1.00`).
fn apply_line(l: &JournalEntryLine, c: &LineAttributesChange) -> (JournalEntryLine, bool, bool) {
    let mut after = l.clone();
    let vat_changed = match &c.vat {
        Change::Unchanged => false,
        Change::Clear => !vat_columns_match(l, None),
        Change::Set(v) => !vat_columns_match(l, Some(v)),
    };
    if vat_changed {
        let v = c.vat.resolve(None);
        set_vat_columns(&mut after, v.as_ref());
    }
    let project = c.project_id.resolve(l.project_id);
    let project_changed = project != l.project_id;
    after.project_id = project;
    (after, vat_changed, project_changed)
}

/// **Le déclencheur des contrôles de TVA** (AC-6, C-82-2-14) : vrai si et
/// seulement si le geste **change** au moins un attribut de TVA d'une ligne
/// (pose, changement ou retrait) **et** que l'écriture après modification porte
/// au moins une ligne codée. C'est **lui seul** qui ouvre les lectures du
/// réglage, des codes, des comptes et des taux. Il ne connaît pas la
/// contre-passation : on contrôle une contre-passation qu'on recode.
pub fn tva_changee(avant: &[JournalEntryLine], changes: &[LineAttributesChange]) -> bool {
    let mut change = false;
    let mut codee_apres = false;
    for l in avant {
        match changes.iter().find(|c| c.line_id == l.id) {
            Some(c) => {
                let (after, vat_changed, _) = apply_line(l, c);
                change |= vat_changed;
                codee_apres |= after.vat_code_id.is_some();
            }
            None => codee_apres |= l.vat_code_id.is_some(),
        }
    }
    change && codee_apres
}

/// Lignes en base → [`LigneACoder`] (AC-6) : rang = `line_order`, débit,
/// crédit, `vat` ([`JournalEntryLine::vat`]), rôle et type du compte. Fonction
/// pure ; un compte absent de `comptes` est un invariant rompu (la lecture
/// [`lire_roles_types_in_tx`] les rend tous).
pub fn lignes_a_coder(
    lines: &[JournalEntryLine],
    comptes: &HashMap<i64, (Option<AccountRole>, AccountType)>,
) -> Result<Vec<LigneACoder>, DbError> {
    lines
        .iter()
        .map(|l| {
            let (role, account_type) = comptes.get(&l.account_id).ok_or_else(|| {
                DbError::Invariant(format!("compte {} absent du contrôle", l.account_id))
            })?;
            Ok(LigneACoder {
                rang: usize::try_from(l.line_order).unwrap_or_default(),
                debit: l.debit,
                credit: l.credit,
                vat: l.vat(),
                role: *role,
                account_type: *account_type,
            })
        })
        .collect()
}

/// Le rôle et le type des comptes `account_ids` de la société, **sans refus de
/// validité** (un compte archivé, non imputable ou miroir est lu comme un
/// autre : le geste ne change aucun compte, C-82-2-19) — par la requête commune
/// `accounts::roles_types_by_ids` (`FORCE INDEX (PRIMARY)`, `ORDER BY id`).
///
/// `lecture` : [`Lecture::Verrouillante`] (verrou partagé) au geste, pas 7 ;
/// [`Lecture::Conseil`] (sans verrou) à la liste et à l'aperçu du recodage, qui
/// n'écrivent pas. Un compte demandé absent du résultat, ou un rôle ou un type
/// inconnu, est un invariant rompu ([`DbError::Invariant`]).
pub(crate) async fn lire_roles_types_in_tx(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    account_ids: &[i64],
    lecture: Lecture,
) -> Result<HashMap<i64, (Option<AccountRole>, AccountType)>, DbError> {
    let mut ids = account_ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let lus = super::accounts::roles_types_by_ids(conn, company_id, &ids, lecture).await?;
    let mut out = HashMap::with_capacity(lus.len());
    for (id, role, account_type) in lus {
        out.insert(id, vat_lines::role_et_type(role.as_deref(), &account_type)?);
    }
    if let Some(manquant) = ids.iter().find(|id| !out.contains_key(id)) {
        return Err(DbError::Invariant(format!(
            "compte {manquant} d'une ligne introuvable dans la société"
        )));
    }
    Ok(out)
}

/// `?, ?, …` pour une liste `IN (…)` de `n ≥ 1` éléments.
fn placeholders(n: usize) -> String {
    vec!["?"; n].join(", ")
}

/// Les en-têtes des écritures `ids` (triés) et leurs lignes, **`FOR UPDATE`**,
/// par `id` croissant ; les lignes sans jointure (leur devise de compte est lue
/// à part, ordinairement : un compte qui porte des lignes a sa devise
/// verrouillée, Story 37-1). Une écriture absente (inconnue ou d'une autre
/// société) → `Err(id)`.
///
/// Visible du crate (Story 82-3b, AC-4 pas 1) : le recodage lit sous ce même
/// verrou l'état sur lequel il attribue les groupes, avant d'appeler
/// [`apply_in_tx`], qui reprend ces verrous déjà tenus.
pub(crate) async fn lock_full_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    ids: &[i64],
) -> Result<Result<(Vec<JournalEntry>, Vec<JournalEntryLine>), i64>, DbError> {
    let sql = format!(
        "SELECT {ENTRY_COLUMNS} FROM journal_entries \
         WHERE company_id = ? AND id IN ({}) ORDER BY id FOR UPDATE",
        placeholders(ids.len())
    );
    let mut q =
        sqlx::query_as::<_, JournalEntry>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for id in ids {
        q = q.bind(id);
    }
    let entries = q.fetch_all(&mut **tx).await.map_err(map_db_error)?;
    if let Some(absent) = ids.iter().find(|id| !entries.iter().any(|e| e.id == **id)) {
        return Ok(Err(*absent));
    }

    let sql = format!(
        "SELECT {LINE_OWN_COLUMNS}, CAST(NULL AS CHAR(3)) AS account_currency \
         FROM journal_entry_lines jel WHERE jel.entry_id IN ({}) ORDER BY jel.id FOR UPDATE",
        placeholders(ids.len())
    );
    let mut q = sqlx::query_as::<_, JournalEntryLine>(sqlx::AssertSqlSafe(sql.as_str()));
    for id in ids {
        q = q.bind(id);
    }
    let mut lines = q.fetch_all(&mut **tx).await.map_err(map_db_error)?;

    let mut comptes: Vec<i64> = lines.iter().map(|l| l.account_id).collect();
    comptes.sort_unstable();
    comptes.dedup();
    if !comptes.is_empty() {
        let sql = format!(
            "SELECT id, currency FROM accounts WHERE company_id = ? AND id IN ({})",
            placeholders(comptes.len())
        );
        let mut q = sqlx::query_as::<_, (i64, Option<String>)>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(company_id);
        for id in &comptes {
            q = q.bind(id);
        }
        let devises: HashMap<i64, Option<String>> = q
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)?
            .into_iter()
            .collect();
        for l in &mut lines {
            l.account_currency = devises.get(&l.account_id).cloned().flatten();
        }
    }
    lines.sort_by_key(|l| (l.entry_id, l.line_order));
    Ok(Ok((entries, lines)))
}

/// Le refus de l'accusé (AC-5) : `403` hors Administrateur en session, `409`
/// sans accusé.
fn refuse_unacknowledged(
    exposure: crate::errors::ClosedPeriodExposure,
    ctx: &Ctx,
) -> Result<(), DbError> {
    if exposure.entry_count == 0 {
        return Ok(());
    }
    if !ctx.may_acknowledge {
        return Err(DbError::LineAttributesClosedPeriodAdminOnly(exposure));
    }
    if !ctx.acknowledge {
        return Err(DbError::LineAttributesClosedPeriod(exposure));
    }
    Ok(())
}

/// Les gels d'une écriture qui demandent l'accusé pour au moins un geste en
/// jeu — **tous**, non la seule cause du verdict (AC-5).
fn gels_a_accuser(permission: &EditPermission, gestures: &[Gesture]) -> Vec<Gel> {
    permission
        .freezes
        .iter()
        .filter(|g| {
            gestures.iter().any(|ge| {
                matches!(
                    freezes::verdict_of(g, *ge),
                    Verdict::NeedsAcknowledgement(_)
                )
            })
        })
        .cloned()
        .collect()
}

/// Juge et applique les attributs demandés pour une suite d'écritures, dans la
/// transaction de l'appelant (AC-9 ; ordre des verrous et des refus en tête du
/// module). L'appelant ouvre la transaction, prend la sentinelle **une fois**
/// ([`lock_company_sentinel_in_tx`]) et passe sa borne dans
/// [`Ctx::books_locked_through`], puis fait le `COMMIT`.
///
/// Rend une [`AppliedEntry`] par écriture, dans l'ordre des `id` ; un refus
/// nomme l'écriture. Deux écritures de même identifiant dans l'appel, ou deux
/// éléments d'une écriture pour la même ligne, sont un invariant rompu
/// (l'appelant les refuse en forme).
pub async fn apply_in_tx(
    tx: &mut Transaction<'_, MySql>,
    ctx: &Ctx,
    changes: &[EntryAttributesChange],
) -> Result<Vec<AppliedEntry>, LineAttributesError> {
    let mut changes: Vec<&EntryAttributesChange> = changes.iter().collect();
    changes.sort_by_key(|c| c.entry_id);
    let Some(premiere) = changes.first().map(|c| c.entry_id) else {
        return Ok(Vec::new());
    };
    let refus = |entry_id: i64| move |error: DbError| LineAttributesError { entry_id, error };
    if changes.windows(2).any(|w| w[0].entry_id == w[1].entry_id) {
        return Err(refus(premiere)(DbError::Invariant(
            "attributs de ligne : une écriture demandée deux fois".into(),
        )));
    }
    let company_id = ctx.company_id;

    // (2) En-têtes puis lignes, sous verrou ; écriture absente, version,
    //     lignes demandées.
    let ids: Vec<i64> = changes.iter().map(|c| c.entry_id).collect();
    let (entries, all_lines) = match lock_full_in_tx(tx, company_id, &ids)
        .await
        .map_err(refus(premiere))?
    {
        Ok(lus) => lus,
        Err(absent) => return Err(refus(absent)(DbError::NotFound)),
    };
    let mut plans: Vec<Plan<'_>> = Vec::with_capacity(changes.len());
    for c in &changes {
        let entry = entries
            .iter()
            .find(|e| e.id == c.entry_id)
            .cloned()
            .ok_or_else(|| refus(c.entry_id)(DbError::NotFound))?;
        if entry.version != c.version {
            return Err(refus(c.entry_id)(DbError::OptimisticLockConflict));
        }
        let lines: Vec<JournalEntryLine> = all_lines
            .iter()
            .filter(|l| l.entry_id == c.entry_id)
            .cloned()
            .collect();
        let mut vues: HashSet<i64> = HashSet::new();
        for (i, lc) in c.lines.iter().enumerate() {
            if !lines.iter().any(|l| l.id == lc.line_id) {
                return Err(refus(c.entry_id)(DbError::LineAttributesUnknownLine {
                    position: i + 1,
                }));
            }
            if !vues.insert(lc.line_id) {
                return Err(refus(c.entry_id)(DbError::Invariant(format!(
                    "attributs de ligne : ligne {} demandée deux fois",
                    lc.line_id
                ))));
            }
        }
        // (3) L'état d'après, et ce qui change.
        let mut after = Vec::with_capacity(lines.len());
        let (mut vat_changed, mut project_changed) = (false, false);
        for l in &lines {
            match c.lines.iter().find(|lc| lc.line_id == l.id) {
                Some(lc) => {
                    let (a, v, p) = apply_line(l, lc);
                    vat_changed |= v;
                    project_changed |= p;
                    after.push(a);
                }
                None => after.push(l.clone()),
            }
        }
        let description = c
            .description
            .as_deref()
            .map(str::trim)
            .map_or_else(|| entry.description.clone(), str::to_string);
        let description_changed = description != entry.description;
        plans.push(Plan {
            change: c,
            entry,
            lines,
            after,
            description,
            vat_changed,
            other_changed: description_changed || project_changed,
        });
    }

    // (3) Rien à faire : rien d'écrit, aucun contrôle.
    if plans.iter().all(|p| !p.changed()) {
        return Ok(plans
            .into_iter()
            .map(|p| AppliedEntry {
                entry: p.entry,
                lines: p.lines,
                warnings: Vec::new(),
                changed: false,
            })
            .collect());
    }

    // (4) Une écriture de réévaluation ne se modifie pas (le `PUT` la refuse
    //     de même) — lu sur les lignes verrouillées.
    for p in plans.iter().filter(|p| p.changed()) {
        if p.lines.iter().any(est_ligne_de_reevaluation) {
            return Err(refus(p.entry.id)(DbError::EntryIsFxRevaluation));
        }
    }

    // (5) La garde de propriété, pour le libellé et le compte analytique
    //     seulement, quand l'un d'eux change.
    for p in plans.iter().filter(|p| p.other_changed) {
        if let Some(guard) = modification_guard(tx, company_id, p.entry.id)
            .await
            .map_err(refus(p.entry.id))?
        {
            return Err(refus(p.entry.id)(modification_refusal(guard)));
        }
    }
    // (5 bis) Story tva4b-1 (AC-20) — l'écriture de décompte d'un décompte de
    //     TVA ne se recode pas : un code posé en ferait une ligne comptée par
    //     un décompte suivant (double comptage). Story 87-3a (revue P5, M-1,
    //     D-18) : une écriture de transition convenu ↔ reçu (art. 106 OTVA), ou
    //     sa contre-passation, non plus — ses lignes de TVA disent le compte et
    //     le montant que la transition a portés, lus par le formulaire, la
    //     concordance et le solde du règlement. Les attributs de TVA restent
    //     libres sur toute autre écriture de pièce. Revue de code P1 (M1) : la
    //     paire d'une comptabilisation annulée (l'écriture annulée et sa
    //     contre-passation) non plus — remise à `NULL`, `settlement_entry_id` ne
    //     la nomme plus, l'historique des annulations la nomme ; hors de la
    //     période déposée (date déplacée, période rouverte), un code posé sur
    //     l'une des deux serait compté par un décompte suivant.
    for p in plans.iter().filter(|p| p.vat_changed) {
        if let Some(year) = super::vat_mode_transitions::annee_de_l_ecriture_de_transition_in(
            tx, company_id, p.entry.id,
        )
        .await
        .map_err(refus(p.entry.id))?
        {
            return Err(refus(p.entry.id)(modification_refusal(
                ModificationGuard::VatTransitionEntry { year },
            )));
        }
        let proprietaire = document_owners(tx, company_id, &[p.entry.id])
            .await
            .map_err(refus(p.entry.id))?
            .remove(&p.entry.id)
            .and_then(|v| v.into_iter().find(|o| o.kind == DocumentKind::VatReturn))
            .map(|o| o.id);
        let proprietaire = match proprietaire {
            Some(id) => Some(id),
            None => decompte_d_une_paire_annulee(tx, company_id, p.entry.id)
                .await
                .map_err(refus(p.entry.id))?,
        };
        if let Some(vat_return_id) = proprietaire {
            return Err(refus(p.entry.id)(modification_refusal(
                ModificationGuard::Owned {
                    blocker: ReversalBlocker::OwnedByVatReturn,
                    document_id: Some(vat_return_id),
                    document_label: None,
                },
            )));
        }
    }

    // (6) Les comptes analytiques nouveaux (absents de l'écriture avant).
    for p in plans.iter().filter(|p| p.changed()) {
        let avant: HashSet<i64> = p.lines.iter().filter_map(|l| l.project_id).collect();
        let mut nouveaux: Vec<i64> = p
            .after
            .iter()
            .filter_map(|l| l.project_id)
            .filter(|pid| !avant.contains(pid))
            .collect();
        nouveaux.sort_unstable();
        nouveaux.dedup();
        projects::validate_taggable_in_tx(tx, company_id, &nouveaux)
            .await
            .map_err(refus(p.entry.id))?;
    }

    // (7) Les faits de gel, sous verrou : exercices, exercices postérieurs
    //     clos, bornes des comptes de toutes les lignes ; puis, si le
    //     déclencheur de TVA est vrai, le rôle et le type de ces comptes.
    let changing: Vec<&Plan<'_>> = plans.iter().filter(|p| p.changed()).collect();
    let locked: Vec<LockedEntry> = changing.iter().map(|p| p.locked_entry()).collect();
    let locked_lines: Vec<LockedLine> = changing
        .iter()
        .flat_map(|p| {
            p.lines.iter().map(|l| LockedLine {
                id: l.id,
                entry_id: l.entry_id,
                project_id: l.project_id,
                account_id: l.account_id,
                vat_code_id: l.vat_code_id,
            })
        })
        .collect();
    let faits: Vec<EntryGelFacts> = project_reassignment::entry_gel_facts_in_tx(
        tx,
        company_id,
        &locked,
        &locked_lines,
        ctx.books_locked_through,
    )
    .await
    .map_err(refus(premiere))?;
    let controles: Vec<bool> = changing
        .iter()
        .map(|p| tva_changee(&p.lines, &p.change.lines))
        .collect();
    let comptes_tva: Vec<i64> = changing
        .iter()
        .zip(&controles)
        .filter(|(_, c)| **c)
        .flat_map(|(p, _)| p.lines.iter().map(|l| l.account_id))
        .collect();
    let roles_types = if comptes_tva.is_empty() {
        HashMap::new()
    } else {
        lire_roles_types_in_tx(tx, company_id, &comptes_tva, Lecture::Verrouillante)
            .await
            .map_err(refus(premiere))?
    };

    // (8) La décision des gels : `edit_permission`, une seule décision, pour
    //     chaque geste en jeu ; un refus d'abord (le plus strict au rang, puis
    //     `VatAttributes`, puis la plus petite écriture), puis l'accusé.
    let mut permissions: Vec<EditPermission> = Vec::with_capacity(changing.len());
    let mut refus_retenu: Option<(u8, bool, i64, Gel, NaiveDate)> = None;
    for (p, f) in changing.iter().zip(&faits) {
        // Story 84-2 (AC-8) : l'état jugé porte une ligne codée si une ligne
        // la porte AVANT ou APRÈS le geste (la date ne change pas).
        let gels = freezes::gels_from_facts(
            &f.facts,
            EtatEcriture {
                date: p.entry.entry_date,
                account_ids: &f.account_ids,
                coded: f.coded || p.after.iter().any(|l| l.vat_code_id.is_some()),
            },
        );
        let permission = freezes::edit_permission(&gels);
        for geste in p.gestures() {
            if let Verdict::Refused(gel) = permission.verdict(geste) {
                // Ex æquo au rang : `VatAttributes` (faux) avant
                // `OtherAttributes` (vrai) **dans tout le lot**, puis la plus
                // petite écriture — non l'indice du geste dans son écriture,
                // qui mettrait à égalité le libellé seul de l'une et la TVA
                // d'une autre.
                let cle = (gel.rank(), geste == Gesture::OtherAttributes, p.entry.id);
                if refus_retenu
                    .as_ref()
                    .is_none_or(|(r, g, e, _, _)| cle < (*r, *g, *e))
                {
                    refus_retenu = Some((cle.0, cle.1, cle.2, gel.clone(), p.entry.entry_date));
                }
            }
        }
        permissions.push(permission);
    }
    if let Some((_, _, entry_id, gel, date)) = refus_retenu {
        return Err(refus(entry_id)(refusal_of(&gel, date)));
    }
    let a_accuser: Vec<Vec<Gel>> = changing
        .iter()
        .zip(&permissions)
        .map(|(p, perm)| gels_a_accuser(perm, &p.gestures()))
        .collect();
    let exposure = exposure_of(
        faits
            .iter()
            .zip(&a_accuser)
            .map(|(f, g)| (f.fiscal_year_start, f.fiscal_year_id, g.clone()))
            .collect(),
    );
    let premiere_exposee = changing
        .iter()
        .zip(&a_accuser)
        .find(|(_, g)| !g.is_empty())
        .map_or(premiere, |(p, _)| p.entry.id);
    refuse_unacknowledged(exposure, ctx).map_err(refus(premiere_exposee))?;

    // (9) Les contrôles de TVA, sur l'écriture après modification, quand le
    //     déclencheur est vrai.
    let mut avertissements: Vec<Vec<AvertissementTva>> = Vec::with_capacity(changing.len());
    for (p, controle) in changing.iter().zip(&controles) {
        if !*controle {
            avertissements.push(Vec::new());
            continue;
        }
        let lignes = lignes_a_coder(&p.after, &roles_types).map_err(refus(p.entry.id))?;
        let codes_avant: HashSet<i64> = p.lines.iter().filter_map(|l| l.vat_code_id).collect();
        let w = vat_lines::controler_tva_in_tx(
            tx,
            company_id,
            p.entry.entry_date,
            &lignes,
            &codes_avant,
        )
        .await
        .map_err(refus(p.entry.id))?;
        avertissements.push(w);
    }

    // (10) Les `UPDATE`, l'audit et la relecture, écriture par écriture.
    let mut appliquees: HashMap<i64, AppliedEntry> = HashMap::new();
    for ((p, w), gels) in changing.iter().zip(avertissements).zip(&a_accuser) {
        let entry_id = p.entry.id;
        write_attributes_in_tx(tx, company_id, p)
            .await
            .map_err(refus(entry_id))?;
        let (entry_apres, lignes_apres) = match lock_full_in_tx(tx, company_id, &[entry_id])
            .await
            .map_err(refus(entry_id))?
        {
            Ok((mut e, l)) if e.len() == 1 => (e.remove(0), l),
            _ => {
                return Err(refus(entry_id)(DbError::Invariant(format!(
                    "attributs de ligne : écriture {entry_id} introuvable après modification"
                ))));
            }
        };
        let mut details = serde_json::json!({
            "before": entry_snapshot_json(&p.entry, &p.lines),
            "after": entry_snapshot_json(&entry_apres, &lignes_apres),
            "closedPeriodsAcknowledged": !gels.is_empty(),
        });
        with_vat_warnings(&mut details, &w);
        audit_log::insert_in_tx(
            tx,
            NewAuditLogEntry::par(
                ctx.acteur,
                "journal_entry.line_attributes_changed",
                "journal_entry",
                entry_id,
                Some(details),
            ),
        )
        .await
        .map_err(refus(entry_id))?;
        appliquees.insert(
            entry_id,
            AppliedEntry {
                entry: entry_apres,
                lines: lignes_apres,
                warnings: w,
                changed: true,
            },
        );
    }

    Ok(plans
        .into_iter()
        .map(|p| match appliquees.remove(&p.entry.id) {
            Some(a) => a,
            None => AppliedEntry {
                entry: p.entry,
                lines: p.lines,
                warnings: Vec::new(),
                changed: false,
            },
        })
        .collect())
}

/// Story tva4b-1 (revue de code P1, M1) — le décompte de TVA dont `entry_id`
/// est l'écriture de décompte **annulée** ou sa **contre-passation**, lu dans
/// l'historique des annulations (`vat_return_settlement_cancellations`, deux
/// `UNIQUE`) ; `None` si l'écriture n'y figure pas. Lecture ordinaire, dans la
/// transaction du geste, après le verrou des écritures : une ligne
/// d'historique ne se modifie ni ne se supprime. Story tva4b-6 (revue de code
/// P1, M1) : la requête est celle du détail d'une écriture
/// ([`super::vat_returns::find_cancelled_settlement_pair_of_entry`]), partagée.
async fn decompte_d_une_paire_annulee(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    entry_id: i64,
) -> Result<Option<i64>, DbError> {
    Ok(
        super::vat_returns::find_cancelled_settlement_pair_of_entry(
            &mut **tx, company_id, entry_id,
        )
        .await?
        .map(|p| p.vat_return_id),
    )
}

/// Les deux écritures du geste (AC-7) : pour chaque ligne qui change, ses
/// quatre colonnes de TVA (ensemble) et son compte analytique ; puis le libellé,
/// la `version` et `updated_at` de l'écriture. `rows_affected` contrôlé (1).
///
/// ⛔ **Sans garde propre** : son seul appelant, [`apply_in_tx`], juge les gels
/// par `edit_permission` **avant** elle (inventaire par appelant (d) de
/// `kesh-api/tests/journal_frozen_inventory.rs`).
async fn write_attributes_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    p: &Plan<'_>,
) -> Result<(), DbError> {
    for (avant, apres) in p.lines.iter().zip(&p.after) {
        // Une ligne sans changement n'est pas réécrite (rien à y écrire). Le
        // contrôle ci-dessous compte les lignes TROUVÉES : sqlx pose
        // `CLIENT_FOUND_ROWS` (comme le relève `letterings.rs`, R7 point 4).
        let inchangee = avant.vat_code_id == apres.vat_code_id
            && avant.vat_role == apres.vat_role
            && avant.vat_group == apres.vat_group
            && avant.vat_base_amount == apres.vat_base_amount
            && avant.vat_activity_id == apres.vat_activity_id
            && avant.project_id == apres.project_id;
        if inchangee {
            continue;
        }
        let fait = sqlx::query(
            "UPDATE journal_entry_lines SET vat_code_id = ?, vat_role = ?, vat_group = ?, \
             vat_base_amount = ?, vat_activity_id = ?, project_id = ? \
             WHERE id = ? AND entry_id = ?",
        )
        .bind(apres.vat_code_id)
        .bind(apres.vat_role.as_deref())
        .bind(apres.vat_group)
        .bind(apres.vat_base_amount)
        .bind(apres.vat_activity_id)
        .bind(apres.project_id)
        .bind(apres.id)
        .bind(p.entry.id)
        .execute(&mut **tx)
        .await
        .map_err(map_db_error)?;
        if fait.rows_affected() != 1 {
            return Err(DbError::Invariant(format!(
                "attributs de ligne : la ligne {} n'a pas changé ({} rangée(s))",
                apres.id,
                fait.rows_affected()
            )));
        }
    }
    let fait = sqlx::query(
        "UPDATE journal_entries SET description = ?, version = version + 1, \
         updated_at = CURRENT_TIMESTAMP(3) WHERE id = ? AND company_id = ?",
    )
    .bind(&p.description)
    .bind(p.entry.id)
    .bind(company_id)
    .execute(&mut **tx)
    .await
    .map_err(map_db_error)?;
    if fait.rows_affected() != 1 {
        return Err(DbError::Invariant(format!(
            "attributs de ligne : l'écriture {} n'a pas changé de version",
            p.entry.id
        )));
    }
    Ok(())
}

/// **L'enveloppe de la route** (AC-9) : ouvre la transaction, prend la
/// sentinelle, appelle [`apply_in_tx`] avec **une** écriture, fait le `COMMIT`
/// (même sans rien à faire) et déballe le refus. C'est ce que la route passe à
/// `retry_on_deadlock` : la transaction est rejouée entière, la `version` rend
/// le rejeu sûr.
pub async fn apply_one(
    pool: &MySqlPool,
    acteur: Acteur,
    may_acknowledge: bool,
    company_id: i64,
    change: EntryAttributesChange,
    acknowledge: bool,
) -> Result<AppliedEntry, DbError> {
    let mut tx = pool.begin().await.map_err(map_db_error)?;
    let books_locked_through = lock_company_sentinel_in_tx(&mut tx, company_id).await?;
    let ctx = Ctx {
        company_id,
        acteur,
        may_acknowledge,
        acknowledge,
        books_locked_through,
    };
    let mut done = apply_in_tx(&mut tx, &ctx, std::slice::from_ref(&change))
        .await
        .map_err(|e| e.error)?;
    let applied = done
        .pop()
        .ok_or_else(|| DbError::Invariant("attributs de ligne : aucune écriture rendue".into()))?;
    tx.commit().await.map_err(map_db_error)?;
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kesh_core::accounting::vat_lines::VatLineRole;
    use rust_decimal_macros::dec;
    use sqlx::MySqlPool;

    fn ligne(id: i64, vat: Option<LineVat>, project_id: Option<i64>) -> JournalEntryLine {
        let mut l = JournalEntryLine {
            id,
            entry_id: 1,
            account_id: 10 + id,
            line_order: i32::try_from(id).unwrap(),
            debit: dec!(10),
            credit: dec!(0),
            project_id,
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
        };
        set_vat_columns(&mut l, vat.as_ref());
        l
    }

    fn tva(code_id: i64, role: VatLineRole, base: Option<rust_decimal::Decimal>) -> LineVat {
        LineVat {
            code_id,
            role,
            group: 1,
            base_amount: base,
            activity_id: None,
        }
    }

    fn change(line_id: i64, vat: Change<LineVat>, project_id: Change<i64>) -> LineAttributesChange {
        LineAttributesChange {
            line_id,
            vat,
            project_id,
        }
    }

    #[test]
    fn le_declencheur_s_ouvre_sur_une_tva_changee() {
        let avant = [ligne(1, None, None), ligne(2, None, None)];
        let c = [change(
            1,
            Change::Set(tva(7, VatLineRole::Base, None)),
            Change::Unchanged,
        )];
        assert!(tva_changee(&avant, &c));
    }

    #[test]
    fn le_declencheur_reste_ferme_sur_un_compte_analytique_seul() {
        let avant = [ligne(1, Some(tva(7, VatLineRole::Base, None)), None)];
        let c = [change(1, Change::Unchanged, Change::Set(3))];
        assert!(!tva_changee(&avant, &c));
        assert!(
            !tva_changee(&avant, &[]),
            "libellé seul : aucune ligne citée"
        );
    }

    #[test]
    fn le_declencheur_reste_ferme_quand_tous_les_codes_sont_retires() {
        let avant = [
            ligne(1, Some(tva(7, VatLineRole::Base, None)), None),
            ligne(2, Some(tva(7, VatLineRole::Tax, Some(dec!(10)))), None),
        ];
        let c = [
            change(1, Change::Clear, Change::Unchanged),
            change(2, Change::Clear, Change::Unchanged),
        ];
        assert!(!tva_changee(&avant, &c));
        // Une seule retirée : l'autre reste codée, le contrôle court.
        assert!(tva_changee(&avant, &c[..1]));
    }

    #[test]
    fn le_declencheur_ignore_une_valeur_egale_a_l_echelle_pres() {
        let avant = [ligne(
            1,
            Some(tva(7, VatLineRole::Tax, Some(dec!(1.0)))),
            None,
        )];
        let c = [change(
            1,
            Change::Set(tva(7, VatLineRole::Tax, Some(dec!(1.00)))),
            Change::Unchanged,
        )];
        assert!(!tva_changee(&avant, &c), "1.0 = 1.00 : rien ne change");
    }

    /// La contre-passation n'est pas un cas du déclencheur : il ne la connaît
    /// pas, et une contre-passation qu'on recode se contrôle (AC-6).
    #[test]
    fn le_declencheur_ne_connait_pas_la_contre_passation() {
        let avant = [ligne(1, Some(tva(7, VatLineRole::Base, None)), None)];
        let c = [change(
            1,
            Change::Set(tva(8, VatLineRole::Base, None)),
            Change::Unchanged,
        )];
        assert!(tva_changee(&avant, &c));
    }

    #[test]
    fn lignes_a_coder_prend_le_rang_dans_l_ecriture() {
        let mut l = ligne(5, Some(tva(7, VatLineRole::Base, None)), None);
        l.line_order = 3;
        let comptes = HashMap::from([(l.account_id, (None, AccountType::Expense))]);
        let a = lignes_a_coder(&[l.clone()], &comptes).unwrap();
        assert_eq!(a[0].rang, 3);
        assert_eq!(a[0].vat, l.vat());
        assert!(matches!(
            lignes_a_coder(&[l], &HashMap::new()),
            Err(DbError::Invariant(_))
        ));
    }

    /// `Lecture::Conseil` ne tient pas le compte : une transaction concurrente
    /// le prend en exclusif sans attendre ; sous `Lecture::Verrouillante`, elle
    /// attend (sonde `NOWAIT` refusée).
    #[sqlx::test(migrations = "./test-schema")]
    async fn la_lecture_conseil_ne_tient_pas_les_comptes(pool: MySqlPool) {
        let s = crate::test_fixtures::seed_accounting_company(&pool)
            .await
            .unwrap();
        let compte = s.accounts["4000"];
        let sonde = "SELECT id FROM accounts WHERE id = ? FOR UPDATE NOWAIT";
        for (lecture, libre) in [(Lecture::Conseil, true), (Lecture::Verrouillante, false)] {
            let mut tx = pool.begin().await.unwrap();
            let lus = lire_roles_types_in_tx(&mut tx, s.company_id, &[compte], lecture)
                .await
                .unwrap();
            assert_eq!(lus[&compte].1, AccountType::Expense);
            assert_eq!(
                crate::test_fixtures::sonde_verrou_nowait(&pool, sonde, compte).await,
                libre,
                "{lecture:?}"
            );
            tx.rollback().await.unwrap();
        }
    }

    /// Un compte demandé absent (d'une autre société) est un invariant rompu.
    #[sqlx::test(migrations = "./test-schema")]
    async fn un_compte_absent_de_la_lecture_est_un_invariant(pool: MySqlPool) {
        let s = crate::test_fixtures::seed_accounting_company(&pool)
            .await
            .unwrap();
        let mut tx = pool.begin().await.unwrap();
        let r = lire_roles_types_in_tx(
            &mut tx,
            s.company_id,
            &[s.accounts["4000"], 999_999],
            Lecture::Conseil,
        )
        .await;
        assert!(matches!(r, Err(DbError::Invariant(_))), "{r:?}");
    }

    #[test]
    fn change_resout_les_trois_etats() {
        assert_eq!(Change::<i64>::Unchanged.resolve(Some(1)), Some(1));
        assert_eq!(Change::<i64>::Clear.resolve(Some(1)), None);
        assert_eq!(Change::Set(2).resolve(Some(1)), Some(2));
    }
}
