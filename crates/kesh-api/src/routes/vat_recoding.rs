//! Le recodage des écritures sans code TVA (Story 82-3b ; conception TVA § 8,
//! points 2 et 4) :
//!
//! - `GET /api/v1/vat-recoding/lines` — les écritures d'une période et de
//!   comptes choisis qui portent une ligne sans code, avec le code proposé, le
//!   verdict des gels et les contrôles de TVA à blanc (**conseil**, lecture sans
//!   verrou, dans une transaction de lecture) ;
//! - `POST /api/v1/vat-recoding/apply` — le lot : `{ accepted, failed }`, un
//!   point de sauvegarde par écriture, le geste « attributs de ligne » de la
//!   Story 82-2a pour chacune (qui **tranche**, sous verrou), rejoué en entier
//!   sur interblocage.
//!
//! Administrateur et Comptable (`comptable_routes`). Les formes JSON, et
//! [`FailedRecoding`] avec ses `details` pris à la source de la réponse
//! unitaire ([`crate::errors::details_d_element`]), vivent ici : la route de
//! l'appariement (Story 82-4) les réemploie (C-82-3b-17).

use std::collections::HashSet;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::vat_lines::{AvertissementTva, RefusTva};
use serde::{Deserialize, Serialize};

use kesh_db::entities::Role;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::errors::DbError;
use kesh_db::repositories::line_attributes::AppliedEntry;
use kesh_db::repositories::vat_lines::avertissement_json;
use kesh_db::repositories::vat_recoding::{
    self, CompteRefuse, EcritureAppariee, EcritureListee, ElementAppariement, ElementRecodage,
    FiltreAppariement, FiltrePage, GesteDeLot, GesteRecodage, LigneListee, MAX_RECODING_ENTRIES,
    MAX_RECODING_LINES, PaireConfirmee, PropositionLigne, SortElement,
};

use crate::AppState;
use crate::errors::{AppError, details_d_element};
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::routes::journal_entries::{GestureVerdictResponse, VatLineResponse};
use crate::routes::vat::requete;

use super::tx::begin;

/// Comptes au plus dans `accountIds`.
pub const MAX_RECODING_ACCOUNT_IDS: usize = 200;
/// Écritures par page, par défaut.
pub const DEFAULT_RECODING_PAGE: usize = 50;
/// Écritures par page, au plus (`limit`).
pub const MAX_RECODING_PAGE: usize = 200;

fn champ(nom: &str, message: impl std::fmt::Display) -> AppError {
    AppError::Validation(format!("{nom} : {message}"))
}

// ---------------------------------------------------------------------------
// Curseur
// ---------------------------------------------------------------------------

/// Le curseur opaque d'une page : `AAAA-MM-JJ:id` de la dernière écriture
/// rendue, en hexadécimal.
pub fn encoder_curseur(date: NaiveDate, id: i64) -> String {
    format!("{date}:{id}")
        .bytes()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Le curseur lu, ou `None` s'il est mal formé.
pub fn decoder_curseur(s: &str) -> Option<(NaiveDate, i64)> {
    if s.is_empty() || !s.len().is_multiple_of(2) || s.len() > 64 {
        return None;
    }
    let octets: Vec<u8> = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect::<Option<_>>()?;
    let texte = String::from_utf8(octets).ok()?;
    let (date, id) = texte.split_once(':')?;
    let date = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    let id = id.parse::<i64>().ok().filter(|id| *id > 0)?;
    Some((date, id))
}

// ---------------------------------------------------------------------------
// GET /api/v1/vat-recoding/lines
// ---------------------------------------------------------------------------

/// Paramètres de `GET /api/v1/vat-recoding/lines`. `from` et `to` portent
/// `dates_recues::date_opt` (plage 1000-9999 ; garde `dates_recues_garde.rs`) et
/// sont exigés par le handler, qui nomme le paramètre absent.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecodingLinesQuery {
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub to: Option<NaiveDate>,
    pub account_ids: Option<String>,
    pub cursor: Option<String>,
    pub limit: Option<String>,
}

/// `accountIds` : entiers séparés par des virgules, 200 au plus.
fn analyser_comptes(s: &str) -> Result<Vec<i64>, AppError> {
    let ids: Vec<i64> = s
        .split(',')
        .map(|x| {
            x.trim()
                .parse::<i64>()
                .ok()
                .filter(|id| *id > 0)
                .ok_or_else(|| champ("accountIds", format!("« {x} » n'est pas un identifiant")))
        })
        .collect::<Result<_, _>>()?;
    if ids.len() > MAX_RECODING_ACCOUNT_IDS {
        return Err(champ(
            "accountIds",
            format!("{MAX_RECODING_ACCOUNT_IDS} comptes au plus"),
        ));
    }
    Ok(ids)
}

/// `limit` : 1 à 200, défaut 50 ; hors bornes refusé, jamais écrêté
/// (C-82-3b-20).
fn analyser_limit(s: Option<&str>) -> Result<usize, AppError> {
    let Some(s) = s else {
        return Ok(DEFAULT_RECODING_PAGE);
    };
    s.trim()
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=MAX_RECODING_PAGE).contains(n))
        .ok_or_else(|| {
            champ(
                "limit",
                format!("entier de 1 à {MAX_RECODING_PAGE} attendu"),
            )
        })
}

/// La page rendue.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecodingLinesResponse {
    pub first_assessed_year: Option<i32>,
    pub totals: RecodingTotals,
    pub entries: Vec<RecodingEntryResponse>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecodingTotals {
    pub lines_without_code: i64,
}

/// L'identité d'une écriture listée — la projection commune au recodage et à
/// l'appariement (Story 82-4a, C-82-4a-2), aplatie dans chaque réponse.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnteteEcritureResponse {
    pub entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub journal: kesh_core::accounting::Journal,
    pub description: String,
    pub version: i32,
    pub reverses_entry_id: Option<i64>,
    pub reverses_entry_number: Option<i64>,
    pub reversed_by_entry_id: Option<i64>,
    pub reversed_by_entry_number: Option<i64>,
    pub vat_attributes: GestureVerdictResponse,
    pub fx_revaluation: bool,
}

impl EnteteEcritureResponse {
    fn de(e: &EcritureListee) -> Self {
        Self {
            entry_id: e.entry.id,
            entry_number: e.entry.entry_number,
            entry_date: e.entry.entry_date,
            journal: e.entry.journal.into(),
            description: e.entry.description.clone(),
            version: e.entry.version,
            reverses_entry_id: e.entry.reverses_entry_id,
            reverses_entry_number: e.reverses_entry_number,
            reversed_by_entry_id: e.reversed_by.map(|(id, _)| id),
            reversed_by_entry_number: e.reversed_by.map(|(_, n)| n),
            vat_attributes: GestureVerdictResponse::from(&e.vat_attributes),
            fx_revaluation: e.fx_revaluation,
        }
    }
}

/// Une écriture de la liste du recodage.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecodingEntryResponse {
    #[serde(flatten)]
    pub entete: EnteteEcritureResponse,
    pub lines: Vec<RecodingLineResponse>,
    pub check: serde_json::Value,
}

/// Une ligne d'une écriture listée — commune au recodage et à l'appariement.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneEcritureResponse {
    pub line_id: i64,
    pub line_order: i32,
    pub account_id: i64,
    pub account_number: String,
    pub debit: String,
    pub credit: String,
    /// L'attribut actuel, forme de `JournalEntryLineResponse.vat` : omis sans
    /// TVA.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat: Option<VatLineResponse>,
}

impl LigneEcritureResponse {
    fn de(l: &LigneListee) -> Self {
        Self {
            line_id: l.line.id,
            line_order: l.line.line_order,
            account_id: l.line.account_id,
            account_number: l.account_number.clone(),
            debit: l.line.debit.to_string(),
            credit: l.line.credit.to_string(),
            vat: l.line.vat().map(VatLineResponse::from),
        }
    }
}

/// Une ligne d'une écriture listée par le recodage.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecodingLineResponse {
    #[serde(flatten)]
    pub ligne: LigneEcritureResponse,
    pub candidate: bool,
    /// Candidates seulement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal: Option<serde_json::Value>,
}

/// `check` : `{ warnings }` ou `{ refusal: { code, line, group, reason? } }` —
/// codes, jamais de message (C-82-3b-14).
pub fn check_json(check: &Result<Vec<AvertissementTva>, RefusTva>) -> serde_json::Value {
    match check {
        Ok(w) => serde_json::json!({
            "warnings": w.iter().map(avertissement_json).collect::<Vec<_>>()
        }),
        Err(r) => {
            let mut refus = serde_json::json!({
                "code": r.code.as_str(),
                "line": r.ligne,
                "group": r.groupe,
            });
            if let Some(m) = r.motif_non_assujetti {
                refus["reason"] = m.as_str().into();
            }
            serde_json::json!({ "refusal": refus })
        }
    }
}

fn proposal_json(p: &PropositionLigne) -> serde_json::Value {
    match p {
        PropositionLigne::Code {
            code_id,
            source,
            group,
        } => serde_json::json!({ "vatCodeId": code_id, "source": source.as_str(), "group": group }),
        PropositionLigne::Aucune(r) => {
            serde_json::json!({ "vatCodeId": null, "reason": r.as_str() })
        }
    }
}

impl From<EcritureListee> for RecodingEntryResponse {
    fn from(e: EcritureListee) -> Self {
        Self {
            entete: EnteteEcritureResponse::de(&e),
            check: check_json(&e.check),
            lines: e
                .lines
                .iter()
                .map(|l| RecodingLineResponse {
                    ligne: LigneEcritureResponse::de(l),
                    candidate: l.candidate,
                    proposal: l.proposal.as_ref().map(proposal_json),
                })
                .collect(),
        }
    }
}

/// `GET /api/v1/vat-recoding/lines?from=&to=&accountIds=&cursor=&limit=` —
/// Story 82-3b (AC-2, AC-3). Lecture **sans verrou** dans une transaction de
/// lecture (un instantané pour la page), jamais validée. Une clé `read` d'un
/// Administrateur ou d'un Comptable est admise (méthode sûre).
pub async fn list_recoding_lines(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<RecodingLinesQuery>, QueryRejection>,
) -> Result<Json<RecodingLinesResponse>, AppError> {
    let q = requete(query)?;
    let from = q
        .from
        .ok_or_else(|| champ("from", "paramètre requis (AAAA-MM-JJ)"))?;
    let to =
        q.to.ok_or_else(|| champ("to", "paramètre requis (AAAA-MM-JJ)"))?;
    if from > to {
        return Err(champ("to", "la fin précède le début"));
    }
    let comptes = q.account_ids.as_deref().map(analyser_comptes).transpose()?;
    let apres = match q.cursor.as_deref() {
        None => None,
        Some(c) => Some(decoder_curseur(c).ok_or_else(|| champ("cursor", "curseur mal formé"))?),
    };
    let limit = analyser_limit(q.limit.as_deref())?;
    let company_id = current_user.company_id;

    let mut tx = begin(&state).await?;
    let comptes = match vat_recoding::comptes_selectionnes(&mut tx, company_id, comptes.as_deref())
        .await?
    {
        Ok(c) => c,
        Err(CompteRefuse::Inconnu(id)) => {
            return Err(champ("accountIds", format!("compte {id} inconnu")));
        }
        Err(CompteRefuse::CompteDeTva(id)) => {
            return Err(champ(
                "accountIds",
                format!(
                    "le compte {id} est un compte de TVA : ses lignes se rattachent par l'appariement"
                ),
            ));
        }
    };
    let page = vat_recoding::lire_page(
        &mut tx,
        company_id,
        &FiltrePage {
            from,
            to,
            comptes: &comptes,
            apres,
            limit,
        },
    )
    .await?;
    tx.rollback()
        .await
        .map_err(|e| AppError::Internal(format!("rollback tx: {e}")))?;
    Ok(Json(RecodingLinesResponse {
        first_assessed_year: page.first_assessed_year,
        totals: RecodingTotals {
            lines_without_code: page.lines_without_code,
        },
        entries: page.entries.into_iter().map(Into::into).collect(),
        next_cursor: page.next_cursor.map(|(d, id)| encoder_curseur(d, id)),
    }))
}

// ---------------------------------------------------------------------------
// POST /api/v1/vat-recoding/apply
// ---------------------------------------------------------------------------

/// Une ligne à coder.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecodingLineItem {
    pub line_id: i64,
    pub vat_code_id: i64,
}

/// Une écriture du lot.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecodingEntryItem {
    pub entry_id: i64,
    pub version: i32,
    pub lines: Vec<RecodingLineItem>,
}

/// Corps de `POST /api/v1/vat-recoding/apply`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplyRecodingRequest {
    pub entries: Vec<RecodingEntryItem>,
    #[serde(default)]
    pub acknowledge_closed_periods: bool,
}

impl_validation_extractor!(
    ApplyRecodingBody,
    ApplyRecodingRequest,
    "`entries` : liste de { `entryId` i64, `version` i32, `lines` : liste de { `lineId` i64, `vatCodeId` i64 } } ; `acknowledgeClosedPeriods` booléen facultatif"
);

/// Une ligne recodée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedRecodingLine {
    pub line_id: i64,
    pub vat_code_id: i64,
    pub group: i16,
}

/// Une écriture recodée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedRecoding {
    pub entry_id: i64,
    pub version: i32,
    pub lines: Vec<AcceptedRecodingLine>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<serde_json::Value>,
}

/// Un élément refusé : identifiant métier, code constant, `details` structuré
/// pris à la source de la réponse unitaire — jamais un message
/// (`CLAUDE.md` § *Pattern batch*, C-82-3b-14).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedRecoding {
    pub entry_id: i64,
    pub error_code: String,
    pub details: Option<serde_json::Value>,
}

impl FailedRecoding {
    /// Depuis un refus d'élément : le code de la réponse unitaire
    /// ([`vat_recoding::code_d_element`]).
    pub fn refus(entry_id: i64, e: &DbError) -> Self {
        Self {
            entry_id,
            error_code: vat_recoding::code_d_element(e).to_string(),
            details: details_d_element(e),
        }
    }
}

/// Réponse `200` du lot.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyRecodingResponse<A: Serialize> {
    pub accepted: Vec<A>,
    pub failed: Vec<FailedRecoding>,
}

/// Les sorts d'un lot en `{ accepted, failed }` (générique : réemployé par
/// l'appariement, 82-4).
pub fn reponse_de_lot<T, A: Serialize>(
    sorts: Vec<SortElement<T>>,
    accepter: impl Fn(T) -> A,
) -> ApplyRecodingResponse<A> {
    let mut r = ApplyRecodingResponse {
        accepted: Vec::new(),
        failed: Vec::new(),
    };
    for (id, sort) in sorts {
        match sort {
            Ok(t) => r.accepted.push(accepter(t)),
            Err(e) => r.failed.push(FailedRecoding::refus(id, &e)),
        }
    }
    r
}

/// Une écriture recodée en réponse : les lignes demandées, leur code et leur
/// groupe relus dans la transaction.
fn accepted_of(element: Option<&ElementRecodage>, a: AppliedEntry) -> AcceptedRecoding {
    let lines = element
        .map(|e| e.lines.as_slice())
        .unwrap_or_default()
        .iter()
        .filter_map(|(line_id, _)| a.lines.iter().find(|l| l.id == *line_id))
        .filter_map(|l| {
            Some(AcceptedRecodingLine {
                line_id: l.id,
                vat_code_id: l.vat_code_id?,
                group: l.vat_group?,
            })
        })
        .collect();
    AcceptedRecoding {
        entry_id: a.entry.id,
        version: a.entry.version,
        lines,
        warnings: a.warnings.iter().map(avertissement_json).collect(),
    }
}

/// Refus de forme du lot, **avant toute lecture** (`400 VALIDATION_ERROR`) :
/// lot vide, bornes, identifiants non positifs, doublons, écriture sans ligne.
/// Rend les éléments triés par `entryId` croissant (ordre des verrous).
fn elements_du_corps(req: ApplyRecodingRequest) -> Result<Vec<ElementRecodage>, AppError> {
    if req.entries.is_empty() {
        return Err(champ("entries", "lot vide"));
    }
    if req.entries.len() > MAX_RECODING_ENTRIES {
        return Err(champ(
            "entries",
            format!("{MAX_RECODING_ENTRIES} écritures au plus"),
        ));
    }
    let total: usize = req.entries.iter().map(|e| e.lines.len()).sum();
    if total > MAX_RECODING_LINES {
        return Err(champ(
            "entries",
            format!("{MAX_RECODING_LINES} lignes au plus"),
        ));
    }
    let mut ecritures = HashSet::new();
    let mut lignes = HashSet::new();
    let mut out = Vec::with_capacity(req.entries.len());
    for (i, e) in req.entries.into_iter().enumerate() {
        if e.entry_id <= 0 {
            return Err(champ(
                &format!("entries[{i}].entryId"),
                "entier positif attendu",
            ));
        }
        if !ecritures.insert(e.entry_id) {
            return Err(champ(
                &format!("entries[{i}].entryId"),
                format!("écriture {} en double", e.entry_id),
            ));
        }
        if e.lines.is_empty() {
            return Err(champ(&format!("entries[{i}].lines"), "aucune ligne"));
        }
        for (k, l) in e.lines.iter().enumerate() {
            if l.line_id <= 0 || l.vat_code_id <= 0 {
                return Err(champ(
                    &format!("entries[{i}].lines[{k}]"),
                    "lineId et vatCodeId : entiers positifs attendus",
                ));
            }
            if !lignes.insert(l.line_id) {
                return Err(champ(
                    &format!("entries[{i}].lines[{k}].lineId"),
                    format!("ligne {} en double", l.line_id),
                ));
            }
        }
        out.push(ElementRecodage {
            entry_id: e.entry_id,
            version: e.version,
            lines: e.lines.iter().map(|l| (l.line_id, l.vat_code_id)).collect(),
        });
    }
    out.sort_by_key(|e| e.entry_id);
    Ok(out)
}

/// Une tentative du lot : transaction `READ COMMITTED` (chaque élément juge le
/// dernier état validé, comme le geste seul ; aucune garde du chemin ne repose
/// sur un verrou d'intervalle — revue de code P1 de 82-3a, M-2), sentinelle une
/// fois (les réglages de TVA se relisent par écriture), la boucle
/// ([`vat_recoding::appliquer_lot`]), `COMMIT`.
///
/// Générique sur l'élément (Story 82-4a, revue de code P1, L2) : le recodage
/// ([`ElementRecodage`]) et l'appariement ([`ElementAppariement`]) passent par
/// la même tentative ; seuls l'identifiant de l'élément (`id`) et la forme de
/// l'élément accepté (`accepter`, qui reçoit l'élément demandé) diffèrent.
#[allow(clippy::too_many_arguments)]
async fn lot_une_fois<E, A>(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    acteur: Acteur,
    may_acknowledge: bool,
    acknowledge: bool,
    elements: &[E],
    id: fn(&E) -> i64,
    accepter: fn(Option<&E>, AppliedEntry) -> A,
) -> Result<ApplyRecodingResponse<A>, AppError>
where
    E: Sync,
    A: Serialize,
    GesteRecodage: GesteDeLot<E, Accepte = AppliedEntry>,
{
    let mut tx = kesh_db::pool::begin_read_committed(pool).await?;
    let geste =
        GesteRecodage::preparer(&mut tx, company_id, acteur, may_acknowledge, acknowledge).await?;
    let sorts = vat_recoding::appliquer_lot(&mut tx, elements, id, &geste).await?;
    tx.commit()
        .await
        .map_err(|e| AppError::Internal(format!("commit tx: {e}")))?;
    Ok(reponse_de_lot(sorts, |a: AppliedEntry| {
        let element = elements.iter().find(|e| id(e) == a.entry.id);
        accepter(element, a)
    }))
}

/// `POST /api/v1/vat-recoding/apply` — Story 82-3b (AC-4). Administrateur et
/// Comptable, en session ou par clé `read-write`. Le serveur pose le rôle
/// `base` et attribue le groupe ; le client n'envoie qu'un code par ligne.
/// L'accusé (`acknowledgeClosedPeriods`) ne vaut que pour un Administrateur en
/// session. Réponse `200` `{ accepted, failed }` ; erreurs globales : `400` de
/// forme, `401`, `403`, `500`.
///
/// ⚠️ **Rejoué sur interblocage** (`retry_app_on_deadlock`, dans le corps du
/// handler) : un interblocage remonte avant tout retour au point de
/// sauvegarde, et le lot est rejoué en entier ; la `version` rend le rejeu sûr.
pub async fn apply_recoding(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    ApplyRecodingBody(req): ApplyRecodingBody,
) -> Result<Json<ApplyRecodingResponse<AcceptedRecoding>>, AppError> {
    let acknowledge = req.acknowledge_closed_periods;
    let elements = elements_du_corps(req)?;
    let company_id = current_user.company_id;
    let acteur = Acteur::from(&current_user);
    let may_acknowledge = current_user.role == Role::Admin && current_user.api_key_id.is_none();
    let reponse = crate::retry::retry_app_on_deadlock("vat_recoding::apply", || {
        let pool = state.pool.clone();
        let elements = elements.clone();
        async move {
            lot_une_fois(
                &pool,
                company_id,
                acteur,
                may_acknowledge,
                acknowledge,
                &elements,
                |e: &ElementRecodage| e.entry_id,
                accepted_of,
            )
            .await
        }
    })
    .await?;
    Ok(Json(reponse))
}

// ---------------------------------------------------------------------------
// Story 82-4a — GET /api/v1/vat-recoding/pairings
// ---------------------------------------------------------------------------

/// Paramètres de `GET /api/v1/vat-recoding/pairings` : ceux de la lecture du
/// recodage, sans `accountIds` (C-82-4a-5). `from` et `to` portent
/// `dates_recues::date_opt` (plage 1000-9999 ; garde `dates_recues_garde.rs`)
/// et sont exigés par le handler, qui nomme le paramètre absent.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingsQuery {
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub to: Option<NaiveDate>,
    pub cursor: Option<String>,
    pub limit: Option<String>,
}

/// La page rendue : l'enveloppe du recodage, `totals` près.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingsResponse {
    pub first_assessed_year: Option<i32>,
    pub totals: PairingsTotals,
    pub entries: Vec<PairingEntryResponse>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingsTotals {
    pub vat_lines_to_pair: i64,
}

/// Une écriture de la page : la projection commune, son appariement et les
/// contrôles à blanc après pose de toutes ses paires.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingEntryResponse {
    #[serde(flatten)]
    pub entete: EnteteEcritureResponse,
    pub lines: Vec<LigneEcritureResponse>,
    pub pairing: PairingResponse,
    pub check: serde_json::Value,
}

/// L'appariement d'une écriture.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingResponse {
    /// La raison d'écriture (toutes ses lignes de TVA sont alors dans
    /// `toAttach`).
    pub reason: Option<&'static str>,
    pub pairs: Vec<ProposedPair>,
    pub to_attach: Vec<ToAttach>,
}

/// Une paire proposée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposedPair {
    pub tax_line_id: i64,
    pub vat_code_id: i64,
    pub group: i16,
    pub base_line_ids: Vec<i64>,
    pub new_base_line_ids: Vec<i64>,
}

/// Une ligne de TVA à rattacher.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToAttach {
    pub line_id: i64,
    pub reason: &'static str,
}

impl From<EcritureAppariee> for PairingEntryResponse {
    fn from(e: EcritureAppariee) -> Self {
        let a = e.appariement;
        Self {
            entete: EnteteEcritureResponse::de(&e.ecriture),
            lines: e
                .ecriture
                .lines
                .iter()
                .map(LigneEcritureResponse::de)
                .collect(),
            pairing: PairingResponse {
                reason: a.raison_ecriture.map(|r| r.as_str()),
                pairs: a
                    .paires
                    .into_iter()
                    .map(|p| ProposedPair {
                        tax_line_id: p.tax_line_id,
                        vat_code_id: p.code_id,
                        group: p.groupe,
                        base_line_ids: p.bases,
                        new_base_line_ids: p.bases_a_coder,
                    })
                    .collect(),
                to_attach: a
                    .a_rattacher
                    .into_iter()
                    .map(|(line_id, r)| ToAttach {
                        line_id,
                        reason: r.as_str(),
                    })
                    .collect(),
            },
            check: check_json(&e.ecriture.check),
        }
    }
}

/// `GET /api/v1/vat-recoding/pairings?from=&to=&cursor=&limit=` — Story 82-4a
/// (AC-2, AC-3). Les écritures de la période qui portent une ligne **sans
/// code sur un compte de TVA**, le lien base ↔ TVA que Kesh propose et la
/// raison de ce qu'il laisse à rattacher. Lecture **sans verrou** dans une
/// transaction de lecture, jamais validée ; mêmes rôles, clés, refus de forme
/// et borne basse que `GET /vat-recoding/lines`.
pub async fn list_pairings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<PairingsQuery>, QueryRejection>,
) -> Result<Json<PairingsResponse>, AppError> {
    let q = requete(query)?;
    let from = q
        .from
        .ok_or_else(|| champ("from", "paramètre requis (AAAA-MM-JJ)"))?;
    let to =
        q.to.ok_or_else(|| champ("to", "paramètre requis (AAAA-MM-JJ)"))?;
    if from > to {
        return Err(champ("to", "la fin précède le début"));
    }
    let apres = match q.cursor.as_deref() {
        None => None,
        Some(c) => Some(decoder_curseur(c).ok_or_else(|| champ("cursor", "curseur mal formé"))?),
    };
    let limit = analyser_limit(q.limit.as_deref())?;
    let mut tx = begin(&state).await?;
    let page = vat_recoding::lire_page_appariement(
        &mut tx,
        current_user.company_id,
        &FiltreAppariement {
            from,
            to,
            apres,
            limit,
        },
    )
    .await?;
    tx.rollback()
        .await
        .map_err(|e| AppError::Internal(format!("rollback tx: {e}")))?;
    Ok(Json(PairingsResponse {
        first_assessed_year: page.first_assessed_year,
        totals: PairingsTotals {
            vat_lines_to_pair: page.vat_lines_to_pair,
        },
        entries: page.entries.into_iter().map(Into::into).collect(),
        next_cursor: page.next_cursor.map(|(d, id)| encoder_curseur(d, id)),
    }))
}

// ---------------------------------------------------------------------------
// Story 82-4a — POST /api/v1/vat-recoding/pairings/apply
// ---------------------------------------------------------------------------

/// Une paire confirmée.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PairingItem {
    pub tax_line_id: i64,
    pub vat_code_id: i64,
    pub base_line_ids: Vec<i64>,
}

/// Une écriture du lot.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PairingEntryItem {
    pub entry_id: i64,
    pub version: i32,
    pub pairs: Vec<PairingItem>,
}

/// Corps de `POST /api/v1/vat-recoding/pairings/apply`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplyPairingsRequest {
    pub entries: Vec<PairingEntryItem>,
    #[serde(default)]
    pub acknowledge_closed_periods: bool,
}

impl_validation_extractor!(
    ApplyPairingsBody,
    ApplyPairingsRequest,
    "`entries` : liste de { `entryId` i64, `version` i32, `pairs` : liste de { `taxLineId` i64, `vatCodeId` i64, `baseLineIds` : liste d'i64 } } ; `acknowledgeClosedPeriods` booléen facultatif"
);

/// Une paire posée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedPair {
    pub tax_line_id: i64,
    pub vat_code_id: i64,
    pub group: i16,
    pub base_line_ids: Vec<i64>,
}

/// Une écriture appariée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedPairing {
    pub entry_id: i64,
    pub version: i32,
    pub pairs: Vec<AcceptedPair>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<serde_json::Value>,
}

/// Une écriture appariée en réponse : les paires confirmées, leur code et le
/// groupe posé, relus dans la transaction (les groupes peuvent différer de
/// l'aperçu, C-82-4a-9).
fn accepted_pairing_of(element: Option<&ElementAppariement>, a: AppliedEntry) -> AcceptedPairing {
    let mut pairs: Vec<AcceptedPair> = element
        .map(|e| e.pairs.as_slice())
        .unwrap_or_default()
        .iter()
        .filter_map(|p| {
            let l = a.lines.iter().find(|l| l.id == p.tax_line_id)?;
            Some(AcceptedPair {
                tax_line_id: p.tax_line_id,
                vat_code_id: l.vat_code_id?,
                group: l.vat_group?,
                base_line_ids: p.base_line_ids.clone(),
            })
        })
        .collect();
    pairs.sort_by_key(|p| p.tax_line_id);
    AcceptedPairing {
        entry_id: a.entry.id,
        version: a.entry.version,
        pairs,
        warnings: a.warnings.iter().map(avertissement_json).collect(),
    }
}

/// Refus de forme du lot d'appariement, **avant toute lecture** (`400
/// VALIDATION_ERROR`) : lot vide, bornes (écritures ; lignes **citées** —
/// chaque `taxLineId` et chaque élément de `baseLineIds`, C-82-4a-10),
/// identifiants non positifs, écriture en double, ligne citée deux fois dans le
/// lot, écriture sans paire, paire sans base. Rend les éléments triés par
/// `entryId` croissant (ordre des verrous).
fn elements_d_appariement(req: ApplyPairingsRequest) -> Result<Vec<ElementAppariement>, AppError> {
    if req.entries.is_empty() {
        return Err(champ("entries", "lot vide"));
    }
    if req.entries.len() > MAX_RECODING_ENTRIES {
        return Err(champ(
            "entries",
            format!("{MAX_RECODING_ENTRIES} écritures au plus"),
        ));
    }
    let citees: usize = req
        .entries
        .iter()
        .flat_map(|e| &e.pairs)
        .map(|p| 1 + p.base_line_ids.len())
        .sum();
    if citees > MAX_RECODING_LINES {
        return Err(champ(
            "entries",
            format!("{MAX_RECODING_LINES} lignes citées au plus"),
        ));
    }
    let mut ecritures = HashSet::new();
    let mut lignes = HashSet::new();
    let mut out = Vec::with_capacity(req.entries.len());
    for (i, e) in req.entries.into_iter().enumerate() {
        if e.entry_id <= 0 {
            return Err(champ(
                &format!("entries[{i}].entryId"),
                "entier positif attendu",
            ));
        }
        if !ecritures.insert(e.entry_id) {
            return Err(champ(
                &format!("entries[{i}].entryId"),
                format!("écriture {} en double", e.entry_id),
            ));
        }
        if e.pairs.is_empty() {
            return Err(champ(&format!("entries[{i}].pairs"), "aucune paire"));
        }
        for (k, p) in e.pairs.iter().enumerate() {
            let nom = format!("entries[{i}].pairs[{k}]");
            if p.base_line_ids.is_empty() {
                return Err(champ(&format!("{nom}.baseLineIds"), "aucune base"));
            }
            if p.tax_line_id <= 0 || p.vat_code_id <= 0 || p.base_line_ids.iter().any(|b| *b <= 0) {
                return Err(champ(
                    &nom,
                    "taxLineId, vatCodeId et baseLineIds : entiers positifs attendus",
                ));
            }
            for l in std::iter::once(&p.tax_line_id).chain(&p.base_line_ids) {
                if !lignes.insert(*l) {
                    return Err(champ(&nom, format!("ligne {l} citée deux fois")));
                }
            }
        }
        out.push(ElementAppariement {
            entry_id: e.entry_id,
            version: e.version,
            pairs: e
                .pairs
                .into_iter()
                .map(|p| PaireConfirmee {
                    tax_line_id: p.tax_line_id,
                    vat_code_id: p.vat_code_id,
                    base_line_ids: p.base_line_ids,
                })
                .collect(),
        });
    }
    out.sort_by_key(|e| e.entry_id);
    Ok(out)
}

/// `POST /api/v1/vat-recoding/pairings/apply` — Story 82-4a (AC-4).
/// Administrateur et Comptable, en session ou par clé `read-write`. Le client
/// confirme des paires telles que la lecture les a proposées ; le serveur les
/// **recalcule** sous verrou (une paire qui n'est plus proposée à l'identique
/// → `VAT_PAIRING_NO_LONGER_MATCHES`), attribue rôles et groupes, et pose par le
/// geste « attributs de ligne ». Réponse `200` `{ accepted, failed }` ;
/// erreurs globales : `400` de forme, `401`, `403`, `500`.
///
/// ⚠️ **Rejoué sur interblocage** (`retry_app_on_deadlock`, dans le corps du
/// handler) : le lot entier ; la `version` rend le rejeu sûr.
pub async fn apply_pairings(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    ApplyPairingsBody(req): ApplyPairingsBody,
) -> Result<Json<ApplyRecodingResponse<AcceptedPairing>>, AppError> {
    let acknowledge = req.acknowledge_closed_periods;
    let elements = elements_d_appariement(req)?;
    let company_id = current_user.company_id;
    let acteur = Acteur::from(&current_user);
    let may_acknowledge = current_user.role == Role::Admin && current_user.api_key_id.is_none();
    let reponse = crate::retry::retry_app_on_deadlock("vat_recoding::apply_pairings", || {
        let pool = state.pool.clone();
        let elements = elements.clone();
        async move {
            lot_une_fois(
                &pool,
                company_id,
                acteur,
                may_acknowledge,
                acknowledge,
                &elements,
                |e: &ElementAppariement| e.entry_id,
                accepted_pairing_of,
            )
            .await
        }
    })
    .await?;
    Ok(Json(reponse))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_curseur_fait_l_aller_retour() {
        let d = NaiveDate::from_ymd_opt(2024, 3, 4).unwrap();
        let c = encoder_curseur(d, 812);
        assert_eq!(decoder_curseur(&c), Some((d, 812)));
        for mal in ["", "zz", "abc", "00", &encoder_curseur(d, 0)] {
            assert_eq!(decoder_curseur(mal), None, "{mal}");
        }
    }

    #[test]
    fn limit_hors_bornes_refuse() {
        assert_eq!(analyser_limit(None).unwrap(), DEFAULT_RECODING_PAGE);
        assert_eq!(analyser_limit(Some("200")).unwrap(), 200);
        for mal in ["0", "201", "-1", "x"] {
            assert!(analyser_limit(Some(mal)).is_err(), "{mal}");
        }
    }

    #[test]
    fn comptes_bornes_et_forme() {
        let deux_cent_un = (1..=201)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert!(analyser_comptes(&deux_cent_un).is_err());
        assert!(analyser_comptes("1,x").is_err());
        assert_eq!(analyser_comptes("3, 4").unwrap(), vec![3, 4]);
    }

    /// AC-1 : la boucle de lot rend, pour un autre geste, la même forme
    /// `{ accepted, failed }`, `details` pris à la source unitaire.
    #[test]
    fn la_forme_du_lot_est_generique() {
        let sorts: Vec<SortElement<i64>> = vec![
            (1, Ok(10)),
            (2, Err(DbError::OptimisticLockConflict)),
            (
                3,
                Err(DbError::VatRecodingRefused(
                    kesh_db::errors::RefusRecodage::BeforeFirstYear { year: Some(2024) },
                )),
            ),
        ];
        let r = reponse_de_lot(sorts, |n| serde_json::json!({ "id": n }));
        let j = serde_json::to_value(&r).unwrap();
        assert_eq!(j["accepted"], serde_json::json!([{ "id": 10 }]));
        assert_eq!(
            j["failed"],
            serde_json::json!([
                { "entryId": 2, "errorCode": "OPTIMISTIC_LOCK_CONFLICT", "details": null },
                { "entryId": 3, "errorCode": "VAT_RECODING_BEFORE_FIRST_YEAR",
                  "details": { "firstAssessedYear": 2024 } },
            ])
        );
    }
}
