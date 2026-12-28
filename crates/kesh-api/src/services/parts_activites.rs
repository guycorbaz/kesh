//! Les parts des activités dans le chiffre d'affaires — Story 86-3 (AC-11), Epic 86
//! (TDFN et taux forfaitaires).
//!
//! Une **lecture sans trace qui rend directement** (règle R5, patron de
//! `formulaire_tva::periodes_de_l_annee_tva`) : `acces.exiger` en première
//! instruction, puis tout se lit sur **un** instantané de lecture cohérent
//! ([`ReadSnapshot`]) pris au pool de la `Lecture` — réglages, lignes codées,
//! codes, taux nets et activités (`vat_activities::lire_parts`, Story 86-3,
//! AC-10). Le jour est celui de l'horloge de la `Lecture` (jour de Zurich) : il
//! donne `derniere_annee_close` (l'année en cours n'est jamais comptée) et
//! `provisional`. Aucune écriture (R4), aucune trace : la route informe, elle
//! n'ajoute, ne retire ni ne modifie aucun taux (décision Q-3-1 du décideur TVA).
//!
//! **Un seul calcul** : les parts et les deux avertissements annuels sont ceux de
//! `kesh_core::accounting::vat_activity_shares::calculer_parts` ; ce module ne
//! fait que lire et présenter.

use chrono::{Datelike, NaiveDate};
use kesh_core::accounting::vat_activity_shares::{AvertissementDePart, periodes, seuil_pct};
use kesh_core::accounting::vat_form::est_provisoire;
use kesh_core::types::format_two_decimals;
use kesh_db::entities::Role;
use kesh_db::repositories::vat_activities;
use kesh_db::snapshot::ReadSnapshot;
use serde::Serialize;

use crate::errors::AppError;
use crate::services::acces::{ContexteAcces, Exigence};
use crate::services::poignees::Lecture;

/// Lire les parts : tous rôles (lectures de TVA, clés d'API comprises) ; jamais
/// servi au MCP (« aucun outil MCP », C-3-15, C-3-17).
pub const EXIGENCE_PARTS_ACTIVITES: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Une année du tableau (`years[]`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnneeDesParts {
    pub year: i32,
    pub method: Option<&'static str>,
    pub provisional: bool,
    /// L'année compte dans la chaîne des trois années (année close, TDFN, total positif).
    pub counted: bool,
    pub activities_turnover: String,
    pub exempt_turnover: String,
    pub unallocated_exempt_turnover: String,
    pub notification_procedure_turnover: String,
    pub total: String,
}

/// Le chiffre et la part d'une activité pour une année (`activities[].shares[]`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartDeLActivite {
    pub year: i32,
    pub turnover: String,
    pub share_pct: Option<String>,
}

/// Le taux net de l'année demandée d'une activité (`netRate`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TauxNetDeLActivite {
    pub rate: String,
    pub method: &'static str,
    pub own_rate: bool,
}

/// Une activité du tableau (`activities[]`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiviteDesParts {
    pub activity_id: i64,
    pub activity_number: String,
    pub label: String,
    pub active: bool,
    pub net_rate: Option<TauxNetDeLActivite>,
    pub shares: Vec<PartDeLActivite>,
}

/// Un avertissement annuel (`warnings[]`) : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`
/// porte `rateRequiredFrom`, `VAT_NET_RATE_LAPSED` porte `lapsedFrom`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AvertissementDesParts {
    pub code: &'static str,
    pub activity_id: i64,
    pub first_year: i32,
    pub last_year: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_required_from: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lapsed_from: Option<i32>,
}

/// La réponse de `GET /api/v1/vat-activities/shares?year=`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartsDesActivites {
    pub year: i32,
    pub method: Option<&'static str>,
    pub provisional: bool,
    pub threshold_pct: String,
    pub periods_before_lapse: i32,
    pub years: Vec<AnneeDesParts>,
    pub activities: Vec<ActiviteDesParts>,
    pub warnings: Vec<AvertissementDesParts>,
}

/// Le 31 décembre de `year` ; une année hors du calendrier est un invariant rompu
/// (`annee_du_chemin` borne à 1000 … 9999).
fn fin_d_annee(year: i32) -> Result<NaiveDate, AppError> {
    NaiveDate::from_ymd_opt(year, 12, 31)
        .ok_or_else(|| AppError::Internal(format!("année {year} hors du calendrier")))
}

/// Les parts des activités de l'année `year` (AC-11). `200` pour toute année
/// (C-3-9) : hors TDFN et taux forfaitaire, les activités sans chiffre et aucun
/// avertissement.
pub async fn parts_des_activites(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
) -> Result<PartsDesActivites, AppError> {
    acces.exiger(EXIGENCE_PARTS_ACTIVITES)?;
    let aujourd_hui = lecture.aujourd_hui();
    let derniere_annee_close = aujourd_hui.year() - 1;
    let mut instantane = ReadSnapshot::begin(lecture.pool()).await?;
    let lues = vat_activities::lire_parts(
        instantane.conn(),
        acces.company_id(),
        year,
        derniere_annee_close,
    )
    .await?;
    instantane.finish().await?;

    let mut years = Vec::with_capacity(lues.parts.annees_du_tableau.len());
    for t in &lues.parts.annees_du_tableau {
        years.push(AnneeDesParts {
            year: t.annee,
            method: t.methode.map(|m| m.as_str()),
            provisional: est_provisoire(fin_d_annee(t.annee)?, aujourd_hui),
            counted: t.comptee,
            activities_turnover: format_two_decimals(t.chiffre_activites),
            exempt_turnover: format_two_decimals(t.chiffre_exonere),
            unallocated_exempt_turnover: format_two_decimals(t.chiffre_exonere_non_ventile),
            notification_procedure_turnover: format_two_decimals(t.chiffre_procedure_declaration),
            total: format_two_decimals(t.total),
        });
    }
    let mut activities = Vec::with_capacity(lues.parts.parts.len());
    for p in &lues.parts.parts {
        let a = lues
            .activites
            .iter()
            .find(|a| a.id == p.activity_id)
            .ok_or_else(|| {
                AppError::Internal(format!("activité {} des parts non lue", p.activity_id))
            })?;
        activities.push(ActiviteDesParts {
            activity_id: a.id,
            activity_number: a.activity_number.clone(),
            label: a.label.clone(),
            active: a.active,
            net_rate: p.taux.map(|t| TauxNetDeLActivite {
                rate: format_two_decimals(t.rate),
                method: t.method.as_str(),
                own_rate: t.own_rate,
            }),
            shares: p
                .par_annee
                .iter()
                .map(|x| PartDeLActivite {
                    year: x.annee,
                    turnover: format_two_decimals(x.chiffre),
                    share_pct: x.part_pct.map(format_two_decimals),
                })
                .collect(),
        });
    }
    let warnings = lues
        .parts
        .avertissements
        .iter()
        .map(|w| match *w {
            AvertissementDePart::DepassementRegulier {
                activity_id,
                premiere,
                derniere,
                des,
            } => AvertissementDesParts {
                code: w.code(),
                activity_id,
                first_year: premiere,
                last_year: derniere,
                rate_required_from: Some(des),
                lapsed_from: None,
            },
            AvertissementDePart::TauxCaduc {
                activity_id,
                premiere,
                derniere,
                caduc_des,
            } => AvertissementDesParts {
                code: w.code(),
                activity_id,
                first_year: premiere,
                last_year: derniere,
                rate_required_from: None,
                lapsed_from: Some(caduc_des),
            },
        })
        .collect();
    Ok(PartsDesActivites {
        year,
        method: lues.methode.map(|m| m.as_str()),
        provisional: est_provisoire(fin_d_annee(year)?, aujourd_hui),
        threshold_pct: format_two_decimals(seuil_pct()),
        periods_before_lapse: periodes(),
        years,
        activities,
        warnings,
    })
}
