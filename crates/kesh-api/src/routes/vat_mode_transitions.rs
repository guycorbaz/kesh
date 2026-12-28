//! Story 87-3a — `GET|POST /api/v1/vat-transitions/{year}` : la transition
//! convenu ↔ reçu (art. 106 OTVA), proposée puis confirmée (AC-6, AC-7).
//!
//! La lecture et le calcul sont ceux de `services::transition_tva` ; la
//! confirmation les rejoue dans **une** transaction, sous les verrous de
//! l'AC-7, et écrit une écriture par pièce, une par geste régularisé, et une entrée d'audit
//! `vat_transition.posted` (`kesh_db::repositories::vat_mode_transitions`).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use kesh_db::errors::map_db_error;
use kesh_db::repositories::{bank_accounts, vat_mode_transitions as depot};
use serde::Deserialize;

use crate::AppState;
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::retry::retry_app_on_deadlock;
use crate::services::acces::ContexteAcces;
use crate::services::parametres::annee_du_chemin;
use crate::services::transition_tva::{
    self, EXIGENCE_CONFIRMER_TRANSITION, VueTransition, calculer, totaux, vue,
};

use super::tx::{begin, commit};

/// Le corps de la confirmation.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConfirmBody {
    /// L'empreinte de la proposition lue (AC-4, C-3a-7).
    pub proposal_fingerprint: String,
}

impl_validation_extractor!(ConfirmExtractor, ConfirmBody, "proposalFingerprint");

/// `GET /api/v1/vat-transitions/{year}` (AC-6) : tout rôle, clés d'API
/// comprises ; aucune écriture, aucune trace.
pub async fn get_vat_transition(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(year): Path<String>,
) -> Result<Json<VueTransition>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    Ok(Json(
        transition_tva::transition_de_l_annee(&acces, &state.lecture(), year).await?,
    ))
}

/// `POST /api/v1/vat-transitions/{year}` (AC-7) : Administrateur et Comptable,
/// clé `read-write` ; rejouée sur interblocage. `201` et la vue relue (`posted`
/// rempli) ; `200` et la vue pour une proposition vide (rien d'écrit).
pub async fn post_vat_transition(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(year): Path<String>,
    ConfirmExtractor(body): ConfirmExtractor,
) -> Result<Response, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    acces.exiger(EXIGENCE_CONFIRMER_TRANSITION)?;
    let langue = crate::helpers::get_company_for(&current_user, &state.pool)
        .await?
        .accounting_language
        .as_str()
        .to_string();
    let (ecrit, v) = retry_app_on_deadlock("vat_transitions::post", || {
        confirmer(
            &state,
            &current_user,
            year,
            &body.proposal_fingerprint,
            &langue,
        )
    })
    .await?;
    let status = if ecrit {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(v)).into_response())
}

/// Le libellé normalisé de l'écriture d'une pièce, dans la langue comptable
/// (marques BiDi retirées) : « Transition TVA {N} (art. 106 OTVA) — {pièce} ».
fn libelle(state: &AppState, langue: &str, year: i32, piece: &str) -> String {
    let mut args = kesh_i18n::FluentArgs::new();
    args.set("year", year.to_string());
    args.set("piece", piece.to_string());
    state
        .i18n
        .format(
            &kesh_i18n::Locale::from(langue),
            "vat-transitions-entry-description",
            Some(&args),
        )
        .replace(['\u{2068}', '\u{2069}'], "")
        .chars()
        .take(kesh_reconciliation::provider_review::ENTRY_DESCRIPTION_MAX_CHARS)
        .collect()
}

/// La transaction de la confirmation (AC-7) ; rend `(écrit, vue)`.
async fn confirmer(
    state: &AppState,
    user: &CurrentUser,
    year: i32,
    fingerprint: &str,
    langue: &str,
) -> Result<(bool, VueTransition), AppError> {
    let company_id = user.company_id;
    let mut tx = begin(state).await?;
    // (1) Verrous de tête, dans l'ordre de `vat_returns.rs` : la sentinelle de
    //     la société, puis le réglage de l'année.
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let _: Option<i64> =
        sqlx::query_scalar("SELECT id FROM vat_years WHERE company_id = ? AND year = ? FOR UPDATE")
            .bind(company_id)
            .bind(year)
            .fetch_optional(&mut *tx)
            .await
            .map_err(map_db_error)?;
    // (3) Le verrou des pièces, AVANT toute lecture non verrouillante : un
    //     règlement concurrent attend, ou a commité avant et change l'empreinte.
    depot::verrouiller_les_pieces_in(&mut tx, company_id, year - 1).await?;
    // (2, 4) Le calcul, sous les verrous.
    let aujourd_hui = state.horloge.aujourd_hui();
    let c = calculer(&mut tx, company_id, year, aujourd_hui).await?;
    let sens = c.sens.map_err(|na| AppError::VatTransitionNotApplicable {
        reason: na.reason(year),
    })?;
    if c.non_inscrite {
        return Err(AppError::VatTransitionNotApplicable {
            reason: transition_tva::BLOCKER_NON_INSCRITE,
        });
    }
    if c.pas_encore {
        return Err(AppError::VatTransitionNotYetDue {
            year,
            entry_date: c.entry_date,
        });
    }
    if let Some(p) = &c.posted {
        let v = vue(&mut tx, company_id, &c).await?;
        let entries = serde_json::to_value(v.posted.map(|x| x.entries).unwrap_or_default())
            .map_err(|e| AppError::Internal(format!("transition : {e}")))?;
        debug_assert!(!p.entries.is_empty());
        return Err(AppError::VatTransitionAlreadyPosted { year, entries });
    }
    // Deux transitions qui concernent une même pièce se confirment dans l'ordre.
    if let Some(h) = c.hors_ordre {
        return Err(AppError::VatTransitionOutOfOrder {
            year,
            blocking_year: h.annee,
            reason: h.raison,
            pieces: h.pieces,
        });
    }
    let (Some(proposition), Some(f)) = (&c.proposition, &c.fingerprint) else {
        return Err(AppError::Internal(
            "transition : proposition absente".into(),
        ));
    };
    if f != fingerprint {
        return Err(AppError::VatTransitionProposalChanged { year });
    }
    if proposition.est_vide() {
        let v = vue(&mut tx, company_id, &c).await?;
        commit(tx).await?;
        return Ok((false, v));
    }
    // (4 bis) Les comptes exigés, sous verrou partagé, avec leurs refus ; un
    //     compte relu autre que celui de l'aperçu change la proposition.
    let requis = kesh_core::accounting::vat_mode_transition::comptes_requis(sens, proposition);
    let comptes = depot::comptes_cibles_in_tx(&mut tx, company_id, requis).await?;
    if comptes != c.comptes {
        return Err(AppError::VatTransitionProposalChanged { year });
    }
    let mut details = serde_json::json!({
        "year": year,
        "direction": sens.as_str(),
        "fingerprint": f,
        "totals": totaux(sens, proposition),
        "ignored": proposition.ignorees.iter()
            .map(|i| transition_tva::IgnoreeVue::de(i).pour_l_audit())
            .collect::<Vec<_>>(),
    });
    if let Some(t) = transition_tva::totaux_des_regularisations(sens, proposition) {
        details["regularizationTotals"] = serde_json::json!(t);
    }
    // (5, 6) Une écriture par pièce et par régularisation, chacune dans l'exercice de
    // sa date, puis l'audit ; le premier refus annule tout.
    let transition = depot::TransitionAEcrire {
        company_id,
        year,
        sens,
        comptes: &comptes,
        acteur: user.acteur(),
        libelle: &|piece| libelle(state, langue, year, piece),
    };
    depot::ecrire_in_tx(&mut tx, &transition, &proposition.pieces, details).await?;
    // (7) La vue relue dans la transaction (`posted` rempli).
    let relu = calculer(&mut tx, company_id, year, aujourd_hui).await?;
    let v = vue(&mut tx, company_id, &relu).await?;
    commit(tx).await?;
    Ok((true, v))
}
