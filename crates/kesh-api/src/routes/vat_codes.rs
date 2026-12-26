//! Routes `/api/v1/vat-codes` — les codes TVA d'une société (Story tva1-1a, #394).
//!
//! - `GET /vat-codes` (tout rôle, clés d'API comprises) : les codes actifs, ou
//!   tous avec `?includeInactive=true`, triés par genre (ordre de
//!   `VatCodeKind`) puis par code, octet par octet (en Rust : la collation de la
//!   base est insensible à la casse). Story 81-1c : chaque code porte sa
//!   `jurisdiction` ; avec `?date=AAAA-MM-JJ`, `atDate` (taux de sa catégorie
//!   dans sa juridiction et chiffre du décompte suisse à cette date, fixe ou
//!   déduit du taux).
//! - `GET /vat-codes/proposal?accountId=…&date=AAAA-MM-JJ` (tout rôle, clés
//!   d'API comprises ; Story tva1-4b, AC-3) : le code proposé pour un compte à
//!   une date — défaut du compte, ou son équivalent pour la méthode en vigueur.
//!   Lecture seule ; le serveur ne recopie jamais un défaut d'office (C-4-14).
//! - `POST`, `PUT /{id}`, `DELETE /{id}`, `POST /swiss-set` (Administrateur,
//!   montées dans `admin_routes`, fermées aux clés d'API).
//!
//! Toute mutation exige l'onboarding terminé, prend le verrou de société et
//! écrit son audit dans la même transaction. Les corps se lisent par un
//! extracteur `impl_validation_extractor!` (tout rejet → `400
//! VALIDATION_ERROR`), et `kind`, `methods`, `equivalences[].method` et
//! `deductiblePct` se reçoivent en chaîne pour que le refus **nomme le champ**
//! (AC-11, choix C-1-25).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::str::FromStr;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_chiffres::chiffre_du_code;
use kesh_core::accounting::vat_codes::{
    LABEL_MAX_LEN, MethodSet, VatCodeKind, VatCodeRuleError, VatCodeRules, VatMethod,
    activite_admise, est_categorie_refusee, valider_code, vente_imposable,
};
use kesh_core::accounting::vat_lines::GenreDeDocument;
use kesh_core::accounting::vat_settings::StatutTva;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{MySql, Transaction};

use kesh_db::entities::audit_log::NewAuditLogEntry;
use kesh_db::entities::{VatCode, VatCodeEquivalence, VatCodeFields};
use kesh_db::errors::DbError;
use kesh_db::repositories::{
    accounts, audit_log, bank_accounts, products, sale_documents_vat, vat_activities, vat_codes,
    vat_lines, vat_rates,
};

use crate::AppState;
use crate::dates_recues::borner;
use crate::errors::AppError;
use crate::extractors::impl_validation_extractor;
use crate::middleware::auth::CurrentUser;
use crate::routes::limits::scale_within;
use crate::routes::vat::{assert_onboarding_complete, requete};

use super::tx::{begin, commit};

/// Longueur maximale du code, alignée sur le schéma (`code VARCHAR(16)`) ; celle
/// du libellé (`label VARCHAR(128)`) est `kesh_core::…::vat_codes::LABEL_MAX_LEN`
/// (Story 86-1b : la proposition des codes d'activité la lit aussi).
const CODE_MAX_LEN: usize = 16;

/// Query params de `GET /api/v1/vat-codes`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListVatCodesQuery {
    /// `true` : codes actifs et inactifs ; `false` ou absent : actifs seuls.
    /// Reçu en chaîne pour qu'une autre valeur rende `400 VALIDATION_ERROR`
    /// en JSON, et non le rejet en texte d'Axum (revue de code P1, L-3).
    #[serde(default)]
    pub include_inactive: Option<String>,
    /// Story 81-1c (AC-12) — `AAAA-MM-JJ` : chaque code porte alors `atDate`
    /// (taux et chiffre à cette date). Même analyse et même refus que le
    /// `?date=` de `GET /vat-rates` (bornes de date stockable).
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date: Option<NaiveDate>,
}

impl ListVatCodesQuery {
    /// La valeur de `includeInactive`, ou le refus qui nomme le paramètre.
    fn include_inactive(&self) -> Result<bool, AppError> {
        lire_include_inactive(self.include_inactive.as_deref())
    }
}

/// La valeur d'un paramètre `includeInactive` reçu en chaîne : absent ou
/// `false` → `false`, `true` → `true`, toute autre valeur → `400
/// VALIDATION_ERROR` qui le nomme. Seule lecture du paramètre (Story 86-1b,
/// AC-4 : `GET /vat-codes` et `GET /vat-activities`).
pub(crate) fn lire_include_inactive(brut: Option<&str>) -> Result<bool, AppError> {
    match brut {
        None | Some("false") => Ok(false),
        Some("true") => Ok(true),
        Some(autre) => Err(champ(
            "includeInactive",
            format!("« {autre} » n'est pas un booléen (true ou false)"),
        )),
    }
}

/// Une équivalence, en réponse.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquivalenceResponse {
    pub method: String,
    pub equivalent_code_id: i64,
}

/// Le taux et le chiffre d'un code à une date (Story 81-1c, AC-12).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AtDateResponse {
    /// La date demandée.
    pub date: NaiveDate,
    /// Le taux de la catégorie du code **dans sa juridiction** à la date, chaîne
    /// décimale ; `null` sans catégorie ou sans taux.
    pub rate: Option<Decimal>,
    /// Le chiffre du décompte suisse à la date : fixe, ou déduit du taux
    /// (`vat_chiffres::chiffre_du_code`) ; `null` sans chiffre.
    pub form_box: Option<u16>,
}

/// Représentation JSON d'un code TVA — jamais `companyId`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatCodeResponse {
    pub id: i64,
    pub code: String,
    pub label: String,
    pub kind: String,
    /// Le chiffre **posé** du décompte suisse (`null` pour un chiffre déduit du
    /// taux à la date ou un régime sans chiffre) ; le chiffre à une date est dans
    /// `atDate.formBox`.
    pub form_box: Option<i16>,
    pub rate_category: Option<String>,
    /// Méthodes de validité, dans l'ordre de déclaration ; jamais vide.
    pub methods: Vec<&'static str>,
    /// Part déductible, chaîne décimale (`"100.00"`).
    pub deductible_pct: String,
    pub active: bool,
    /// Verrou optimiste — à renvoyer au `PUT` et au `DELETE`.
    pub version: i32,
    /// `true` si le code est employé (cible d'une équivalence aujourd'hui).
    pub in_use: bool,
    pub equivalences: Vec<EquivalenceResponse>,
    /// Juridiction du code (`CH` = décompte suisse ; Story 81-1c, AC-4).
    /// Toujours rendue ; jamais acceptée en écriture.
    pub jurisdiction: String,
    /// Story 85-6b1 (AC-1) — l'attribut « autoliquidation par le preneur » ;
    /// toujours rendu.
    pub reverse_charge: bool,
    /// Story 86-1b (AC-3) — l'activité du code d'activité (TDFN, taux
    /// forfaitaire) ; `null` sans activité, toujours rendue.
    pub activity_id: Option<i64>,
    /// Taux et chiffre à la date de `?date=` (Story 81-1c, AC-12) ; absent sans
    /// `date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at_date: Option<AtDateResponse>,
}

impl VatCodeResponse {
    fn build(c: VatCode, in_use: bool, eqs: Vec<&VatCodeEquivalence>) -> Self {
        let methods = c
            .methods()
            .to_vec()
            .into_iter()
            .map(|m| m.as_str())
            .collect();
        Self {
            id: c.id,
            jurisdiction: c.jurisdiction,
            reverse_charge: c.reverse_charge,
            activity_id: c.activity_id,
            at_date: None,
            code: c.code,
            label: c.label,
            kind: c.kind,
            form_box: c.form_box,
            rate_category: c.rate_category,
            methods,
            deductible_pct: c.deductible_pct.to_string(),
            active: c.active,
            version: c.version,
            in_use,
            equivalences: eqs
                .into_iter()
                .map(|e| EquivalenceResponse {
                    method: e.method.clone(),
                    equivalent_code_id: e.equivalent_code_id,
                })
                .collect(),
        }
    }
}

/// Une équivalence, reçue.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EquivalenceBody {
    /// Méthode, reçue en chaîne (refus qui nomme l'entrée).
    pub method: String,
    pub equivalent_code_id: i64,
}

/// Champs d'un code, reçus par `POST` et `PUT`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VatCodeBody {
    pub code: String,
    pub label: String,
    /// Genre, reçu en chaîne.
    pub kind: String,
    #[serde(default)]
    pub form_box: Option<i64>,
    #[serde(default)]
    pub rate_category: Option<String>,
    /// Méthodes, reçues en chaînes.
    pub methods: Vec<String>,
    /// Part déductible, chaîne décimale ; `"100"` par défaut.
    #[serde(default)]
    pub deductible_pct: Option<String>,
    /// `true` par défaut.
    #[serde(default)]
    pub active: Option<bool>,
    #[serde(default)]
    pub equivalences: Vec<EquivalenceBody>,
    /// Story 85-6b1 (AC-1) — l'attribut « autoliquidation par le preneur » :
    /// absent (`None`) = `false` au `POST`, valeur enregistrée gardée au `PUT`
    /// (C-6b1-3) ; `null` (`Some(None)`) refusé, champ `reverseCharge`.
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub reverse_charge: Option<Option<bool>>,
    /// Story 86-1b (AC-3, Q-1b-1) — l'activité du code : absent (`None`) =
    /// aucune au `POST`, valeur enregistrée gardée au `PUT` ; `null`
    /// (`Some(None)`) = aucune (au `PUT`, l'activité est retirée) ; nombre =
    /// l'activité posée (strictement positif).
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub activity_id: Option<Option<i64>>,
}

/// Corps de `PUT /api/v1/vat-codes/{id}` : les champs et la `version`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateVatCodeBody {
    #[serde(flatten)]
    pub fields: VatCodeBody,
    pub version: i32,
}

/// Corps de `DELETE /api/v1/vat-codes/{id}`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteVatCodeBody {
    pub version: i32,
}

impl_validation_extractor!(
    CreateVatCodeExtractor,
    VatCodeBody,
    "`code`, `label`, `kind`, `methods` (chaînes), `formBox`, `rateCategory`, `deductiblePct` (chaîne), `active`, `equivalences`, `reverseCharge` (booléen), `activityId` (entier ou null)"
);
impl_validation_extractor!(
    UpdateVatCodeExtractor,
    UpdateVatCodeBody,
    "`code`, `label`, `kind`, `methods` (chaînes), `formBox`, `rateCategory`, `deductiblePct` (chaîne), `active`, `equivalences`, `reverseCharge` (booléen), `activityId` (entier ou null), `version` i32"
);
impl_validation_extractor!(DeleteVatCodeExtractor, DeleteVatCodeBody, "`version` i32");

/// Refus `400` qui nomme le champ.
fn champ(nom: &str, message: impl std::fmt::Display) -> AppError {
    AppError::Validation(format!("{nom} : {message}"))
}

/// Ce que le corps dit, analysé : les champs du code et ses équivalences.
#[derive(Debug)]
struct Analyse {
    fields: VatCodeFields,
    equivalences: Vec<(VatMethod, i64)>,
}

/// Quand se lève le refus de règle de `valider_code` (Story 81-1c, AC-10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Regles {
    /// Tout de suite, dans l'analyse (`POST`).
    Levees,
    /// Rendu sans être levé (`PUT`) : le handler le lève **après** la lecture du
    /// code et le contrôle de version, sauf `PUT` de désactivation seule
    /// ([`ne_fait_que_desactiver`]).
    Differees,
}

/// Analyse et contrôle de forme d'un corps (AC-11), sans base. Le refus de
/// règle de `valider_code` est levé ([`Regles::Levees`]) ou rendu
/// ([`Regles::Differees`], second membre, sous sa **variante** : Story 86-1b,
/// AC-3, la tolérance de l'existant la juge) ; une erreur de **forme** est
/// toujours levée.
fn analyser(
    b: &VatCodeBody,
    regles: Regles,
) -> Result<(Analyse, Option<VatCodeRuleError>), AppError> {
    let code = b.code.trim();
    if code.is_empty() {
        return Err(champ("code", "le code est requis"));
    }
    if code.chars().count() > CODE_MAX_LEN {
        return Err(champ(
            "code",
            format!("le code ne peut dépasser {CODE_MAX_LEN} caractères"),
        ));
    }
    let label = b.label.trim();
    if label.is_empty() {
        return Err(champ("label", "le libellé est requis"));
    }
    if label.chars().count() > LABEL_MAX_LEN {
        return Err(champ(
            "label",
            format!("le libellé ne peut dépasser {LABEL_MAX_LEN} caractères"),
        ));
    }
    let kind = VatCodeKind::from_str(&b.kind).map_err(|e| champ("kind", e))?;
    let form_box = match b.form_box {
        None => None,
        Some(n) => Some(u16::try_from(n).map_err(|_| {
            champ(
                "formBox",
                format!("le chiffre {n} du formulaire n'est pas admis"),
            )
        })?),
    };
    let rate_category = b
        .rate_category
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if b.methods.is_empty() {
        return Err(champ(
            "methods",
            "un code doit être valide pour au moins une méthode",
        ));
    }
    let mut methods = MethodSet::default();
    for (i, m) in b.methods.iter().enumerate() {
        let m = VatMethod::from_str(m).map_err(|e| champ(&format!("methods[{i}]"), e))?;
        if methods.contains(m) {
            return Err(champ(
                &format!("methods[{i}]"),
                format!("la méthode « {m} » est répétée"),
            ));
        }
        methods.insert(m);
    }
    let deductible_pct = match b.deductible_pct.as_deref() {
        None => Decimal::new(10000, 2),
        Some(s) => {
            let d = Decimal::from_str(s.trim()).map_err(|_| {
                champ(
                    "deductiblePct",
                    format!("« {s} » n'est pas un nombre décimal"),
                )
            })?;
            if !scale_within(&d, 2) {
                return Err(champ(
                    "deductiblePct",
                    "la part déductible ne peut avoir plus de deux décimales",
                ));
            }
            d
        }
    };
    // Story 85-6b1 (AC-1) : absent = `false` ici (le `PUT` le remplace ensuite par
    // la valeur enregistrée, [`attribut_effectif`]) ; `null` refusé.
    let reverse_charge = match b.reverse_charge {
        None => false,
        Some(Some(v)) => v,
        Some(None) => {
            return Err(champ(
                "reverseCharge",
                "l'attribut d'autoliquidation est un booléen (true ou false)",
            ));
        }
    };
    // Story 86-1b (AC-3, Q-1b-1) : absent ou `null` = aucune activité ici (le
    // `PUT` garde ensuite la valeur enregistrée pour un corps sans le champ,
    // [`attribut_effectif`]) ; un nombre non positif est refusé.
    let activity_id = match b.activity_id {
        None | Some(None) => None,
        Some(Some(n)) if n > 0 => Some(n),
        Some(Some(n)) => {
            return Err(champ(
                "activityId",
                format!("l'identifiant d'activité {n} n'est pas admis"),
            ));
        }
    };
    let regle = regle_du_code(
        kind,
        form_box,
        rate_category.as_deref(),
        methods,
        deductible_pct,
        reverse_charge,
        activity_id,
    );
    let regle = match (regle, regles) {
        (Some(e), Regles::Levees) => return Err(refus_de_regle(e)),
        (r, _) => r,
    };

    let mut vues = BTreeSet::new();
    let mut equivalences = Vec::with_capacity(b.equivalences.len());
    for (i, e) in b.equivalences.iter().enumerate() {
        let nom = format!("equivalences[{i}]");
        let m =
            VatMethod::from_str(&e.method).map_err(|err| champ(&format!("{nom}.method"), err))?;
        if !vues.insert(m) {
            return Err(champ(
                &nom,
                format!("une seule équivalence par méthode (« {m} » répétée)"),
            ));
        }
        if methods.contains(m) {
            return Err(champ(
                &nom,
                format!("le code est déjà valide pour la méthode « {m} »"),
            ));
        }
        equivalences.push((m, e.equivalent_code_id));
    }

    Ok((
        Analyse {
            fields: VatCodeFields {
                code: code.to_string(),
                label: label.to_string(),
                kind,
                form_box,
                rate_category,
                methods,
                deductible_pct,
                active: b.active.unwrap_or(true),
                reverse_charge,
                activity_id,
            },
            equivalences,
        },
        regle,
    ))
}

/// Le refus de règle de `valider_code`, rendu sous sa **variante** (Story 86-1b,
/// AC-3 : la tolérance de l'existant reconnaît `ActivityRequired` par la
/// variante, non par le champ) ; [`refus_de_regle`] le convertit au moment de le
/// lever.
fn regle_du_code(
    kind: VatCodeKind,
    form_box: Option<u16>,
    rate_category: Option<&str>,
    methods: MethodSet,
    deductible_pct: Decimal,
    reverse_charge: bool,
    activity_id: Option<i64>,
) -> Option<VatCodeRuleError> {
    valider_code(&VatCodeRules {
        kind,
        form_box,
        rate_category,
        methods,
        deductible_pct,
        reverse_charge,
        activity: activity_id.is_some(),
    })
    .err()
}

/// Le refus `400 VALIDATION_ERROR` d'une règle de `valider_code`, qui nomme son
/// champ — la seule conversion.
fn refus_de_regle(e: VatCodeRuleError) -> AppError {
    champ(e.champ(), e)
}

/// Story 85-6b1 (AC-1, C-6b1-3) — au `PUT`, l'attribut **effectif** : celui du corps
/// s'il est présent, sinon la valeur enregistrée (un client qui ignore le champ ne
/// l'efface pas). Rend le refus de règle **recalculé** sur cette valeur (règle
/// différée), que le handler lève comme celui d'`analyser`.
///
/// Story 86-1b (AC-3, Q-1b-1) — même règle pour l'activité : un corps **sans**
/// `activityId` garde l'activité enregistrée ; `null` la retire, un nombre la
/// pose (valeurs lues par `analyser`).
fn attribut_effectif(b: &VatCodeBody, lu: &VatCode, a: &mut Analyse) -> Option<VatCodeRuleError> {
    if b.reverse_charge.is_none() {
        a.fields.reverse_charge = lu.reverse_charge;
    }
    if b.activity_id.is_none() {
        a.fields.activity_id = lu.activity_id;
    }
    let f = &a.fields;
    regle_du_code(
        f.kind,
        f.form_box,
        f.rate_category.as_deref(),
        f.methods,
        f.deductible_pct,
        f.reverse_charge,
        f.activity_id,
    )
}

/// Story 86-1b (AC-3, C-1-11, C-1-16) — le refus de règle d'un `PUT` est-il
/// **toléré** ? Seul `ActivityRequired` peut l'être (reconnu par sa variante) :
/// - jamais levé pour un code lu d'une autre juridiction que `CH` (la règle ne
///   vaut que pour la classification suisse) ;
/// - pour un code `CH`, non levé quand le code lu **est déjà** une vente sans
///   chiffre et sans activité valide en TDFN ou au taux forfaitaire, et que le
///   corps ne le rend valide pour aucune de ces deux méthodes de plus.
fn regle_toleree(
    regle: &VatCodeRuleError,
    lu: &VatCode,
    jurisdiction: Juridiction,
    a: &Analyse,
) -> bool {
    if *regle != VatCodeRuleError::ActivityRequired {
        return false;
    }
    if jurisdiction != Juridiction::CH {
        return true;
    }
    let avant = lu.methods();
    let apres = a.fields.methods;
    // Story 86-4c (AC-1) : le prédicat unique de la vente imposable.
    lu.kind()
        .is_some_and(|k| vente_imposable(k, lu.form_box_u16()))
        && lu.activity_id.is_none()
        && (avant.net_tax_rate || avant.flat_rate)
        && (!apres.net_tax_rate || avant.net_tax_rate)
        && (!apres.flat_rate || avant.flat_rate)
}

/// Story 81-1c (AC-10, C-1c-28) — `true` si le corps analysé d'un `PUT` ne fait
/// que **désactiver** le code lu : `active` à `false`, et code, libellé, genre,
/// chiffre, catégorie, méthodes, part déductible et équivalences **égaux** à ceux
/// du code lu (`active` et `version` exceptés). Comparaison stricte : le code et
/// la catégorie à l'octet, les équivalences comme **ensembles** de couples
/// méthode-cible (l'ordre du corps n'y compte pas). À évaluer après
/// `controler_en_base`, qui ramène la catégorie à sa graphie canonique.
///
/// C'est la seule exception aux règles de `valider_code` au `PUT` : désactiver un
/// code employé qui ne suit plus les règles reste possible ; sa réactivation,
/// non.
fn ne_fait_que_desactiver(lu: &VatCode, eqs_lues: &[VatCodeEquivalence], a: &Analyse) -> bool {
    let f = &a.fields;
    let lues: BTreeSet<(String, i64)> = eqs_lues
        .iter()
        .map(|e| (e.method.clone(), e.equivalent_code_id))
        .collect();
    let recues: BTreeSet<(String, i64)> = a
        .equivalences
        .iter()
        .map(|(m, id)| (m.as_str().to_string(), *id))
        .collect();
    !f.active
        && f.code.as_bytes() == lu.code.as_bytes()
        && f.label == lu.label
        && lu.kind() == Some(f.kind)
        && lu.form_box_u16() == f.form_box
        && f.rate_category.as_deref().map(str::as_bytes)
            == lu.rate_category.as_deref().map(str::as_bytes)
        && lu.methods() == f.methods
        && lu.deductible_pct == f.deductible_pct
        // Story 85-6b1 (AC-1) : l'attribut effectif aussi.
        && lu.reverse_charge == f.reverse_charge
        // Story 86-1b (AC-3) : l'activité effective aussi.
        && lu.activity_id == f.activity_id
        && lues == recues
}

/// Contrôles qui lisent la base, sous le verrou de société : la catégorie
/// existe parmi les taux de la société ; chaque cible d'équivalence est un
/// code de la société, autre que le code lui-même, valide pour la méthode, et
/// actif si l'équivalence est **neuve**.
///
/// La catégorie saisie est remplacée par sa graphie **canonique**, celle des
/// taux : la base la compare en `utf8mb4_unicode_ci`, si bien que `"Exempt"`,
/// `"EXEMPT"` ou `"exémpt"` y désignent `exempt`, et `"NORMAL"` désigne
/// `normal`. Le refus de la catégorie `exempt` porte sur cette graphie
/// canonique (revue de code P1, H-1, #394).
///
/// Une équivalence déjà portée par le code (même méthode, même cible) se garde
/// même si sa cible a été désactivée depuis : un `PUT` qui renvoie les
/// équivalences inchangées n'est pas refusé (revue de code P1, M-1, AC-11).
///
/// Story 81-1c (AC-4) : la catégorie se contrôle contre les taux de la
/// **juridiction du code** (`CH` pour tout code créé par l'API ; au `PUT`, celle
/// du code lu, que le corps ne change pas).
///
/// Story 86-1b (AC-3) : l'activité posée se lit **avec** la société (absente ou
/// d'une autre société → refus qui nomme `activityId`) ; inactive, ou sur un code
/// d'une autre juridiction que `CH` (`activite_admise`), elle n'est admise que si
/// le code la porte déjà (`activite_lue`).
///
/// Revue de code P3 de la Story 86-1b : `genre_lu` est le genre du code lu au
/// `PUT` (`None` au `POST`) ; quand le corps le change, les équivalences déjà
/// portées se rejugent aussi (même genre, même juridiction), la juridiction du
/// code ne changeant jamais par le corps.
async fn controler_en_base(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    jurisdiction: Juridiction,
    self_id: Option<i64>,
    activite_lue: Option<i64>,
    genre_lu: Option<VatCodeKind>,
    a: &mut Analyse,
) -> Result<(), AppError> {
    let genre_change = genre_lu.is_some_and(|g| g != a.fields.kind);
    if let Some(cat) = a.fields.rate_category.clone() {
        let canonique =
            vat_rates::canonical_category_in_tx(tx, company_id, jurisdiction, &cat).await?;
        let Some(canonique) = canonique else {
            return Err(champ(
                "rateCategory",
                format!("aucun taux de la société ne porte la catégorie « {cat} »"),
            ));
        };
        if est_categorie_refusee(&canonique) {
            return Err(champ("rateCategory", VatCodeRuleError::ExemptCategory));
        }
        a.fields.rate_category = Some(canonique);
    }
    let deja: Vec<VatCodeEquivalence> = match self_id {
        Some(id) => vat_codes::equivalences_of_in_tx(tx, id).await?,
        None => Vec::new(),
    };
    for (i, (m, cible_id)) in a.equivalences.iter().enumerate() {
        let nom = format!("equivalences[{i}]");
        if Some(*cible_id) == self_id {
            return Err(champ(&nom, "un code ne peut être son propre équivalent"));
        }
        let cible = vat_codes::find_by_id_for_company(tx, company_id, *cible_id)
            .await?
            .ok_or_else(|| champ(&nom, "le code équivalent est introuvable"))?;
        let neuve = !deja
            .iter()
            .any(|e| e.method == m.as_str() && e.equivalent_code_id == *cible_id);
        if neuve && !cible.active {
            return Err(champ(&nom, "le code équivalent est inactif"));
        }
        // Revue de code P2 de la Story 86-1b (L5) : une équivalence **neuve** relie
        // deux codes de même genre et de même juridiction (une vente ne se résout
        // pas en achat, un code suisse en code étranger) ; une équivalence déjà
        // portée se garde, comme celle d'une cible devenue inactive — sauf si le
        // genre du code change (revue de code P3) : elle se rejuge alors.
        if neuve || genre_change {
            equivalence_admise(a.fields.kind, jurisdiction, &cible).map_err(|m| champ(&nom, m))?;
        }
        if !cible.methods().contains(*m) {
            return Err(champ(
                &nom,
                format!("le code équivalent n'est pas valide pour la méthode « {m} »"),
            ));
        }
    }
    if let Some(activity_id) = a.fields.activity_id {
        let activite = vat_activities::find_by_id_for_company(&mut **tx, company_id, activity_id)
            .await?
            .ok_or_else(|| champ("activityId", "l'activité est introuvable"))?;
        let neuve = activite_lue != Some(activity_id);
        if !activite.active && neuve {
            return Err(champ("activityId", "l'activité est inactive"));
        }
        // Revue de code P1 (L1) : une activité déjà portée (posée hors de l'API,
        // sur un code d'une autre juridiction) n'empêche ni de modifier ni de
        // désactiver le code ; seule une activité **neuve** se juge ici.
        if neuve {
            activite_admise(jurisdiction).map_err(refus_de_regle)?;
        }
    }
    Ok(())
}

/// Revue de code P2 de la Story 86-1b (L5) — une équivalence neuve d'un code de
/// genre `kind` et de juridiction `jurisdiction` vers `cible` est-elle admise ?
/// Même genre et même juridiction ; sinon le motif du refus (`400
/// VALIDATION_ERROR` nommant l'équivalence). Seul contrôle du genre et de la
/// juridiction d'une équivalence : `PUT`/`POST /vat-codes` et la confirmation des
/// codes d'activité (`routes/vat_activities.rs`) l'appellent.
pub(crate) fn equivalence_admise(
    kind: VatCodeKind,
    jurisdiction: Juridiction,
    cible: &VatCode,
) -> Result<(), &'static str> {
    if cible.kind() != Some(kind) {
        return Err("le code équivalent n'est pas du même genre (vente, achat…)");
    }
    if cible.juridiction() != Some(jurisdiction) {
        return Err("le code équivalent n'est pas de la même juridiction");
    }
    Ok(())
}

/// Instantané d'un code pour l'audit (`snake_case`).
pub(crate) fn snapshot(c: &VatCode, eqs: &[VatCodeEquivalence]) -> serde_json::Value {
    serde_json::json!({
        "code": c.code,
        "label": c.label,
        "kind": c.kind,
        "form_box": c.form_box,
        "rate_category": c.rate_category,
        "methods": c.methods().to_vec().iter().map(|m| m.as_str()).collect::<Vec<_>>(),
        "deductible_pct": c.deductible_pct.to_string(),
        "active": c.active,
        // Story 85-6b1 (AC-1) : l'attribut d'autoliquidation.
        "reverse_charge": c.reverse_charge,
        // Story 86-1b (AC-3) : l'activité.
        "activity_id": c.activity_id,
        "version": c.version,
        "equivalences": eqs.iter().map(|e| serde_json::json!({
            "method": e.method,
            "equivalent_code_id": e.equivalent_code_id,
        })).collect::<Vec<_>>(),
    })
}

/// La réponse d'un code relu dans la transaction.
pub(crate) async fn response_in_tx(
    tx: &mut Transaction<'_, MySql>,
    c: VatCode,
    eqs: &[VatCodeEquivalence],
) -> Result<VatCodeResponse, AppError> {
    let in_use = !vat_codes::references_of_in_tx(tx, c.id).await?.is_empty();
    Ok(VatCodeResponse::build(c, in_use, eqs.iter().collect()))
}

/// Query params de `GET /api/v1/vat-codes/proposal`, reçus en chaînes et
/// analysés à la main pour que le refus nomme le paramètre.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalQuery {
    #[serde(default)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
    /// Story 85-4a (AC-4) — le contexte de la proposition, énumération fermée
    /// ([`ContexteDeProposition`]) : `sale_document` pour une ligne de facture
    /// client. Absent : réponses de l'Epic 81 inchangées.
    #[serde(default)]
    pub context: Option<String>,
    /// Story 85-4a (AC-4) — l'article de la ligne (seulement avec un contexte).
    #[serde(default)]
    pub product_id: Option<String>,
}

/// Story 85-4a (AC-4, C-4a-19) — le contexte d'une proposition, lu en
/// énumération fermée : `sale_document` → genre `Vente` ; `purchase_document` →
/// genre `Achat` (Story 85-7a, AC-3). Une valeur inconnue → `400`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContexteDeProposition {
    /// Une ligne de facture client.
    DocumentDeVente,
    /// Story 85-7a — une ligne de facture fournisseur.
    DocumentDAchat,
}

impl ContexteDeProposition {
    /// La valeur du paramètre `context`, ou `None` si elle est inconnue.
    pub fn depuis(s: &str) -> Option<Self> {
        match s {
            "sale_document" => Some(Self::DocumentDeVente),
            "purchase_document" => Some(Self::DocumentDAchat),
            _ => None,
        }
    }

    /// Le genre de document de la proposition.
    pub fn genre(&self) -> GenreDeDocument {
        match self {
            Self::DocumentDeVente => GenreDeDocument::Vente,
            Self::DocumentDAchat => GenreDeDocument::Achat,
        }
    }
}

/// Réponse de `GET /api/v1/vat-codes/proposal` (AC-3).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalResponse {
    /// Le code proposé, `null` si aucun.
    pub vat_code_id: Option<i64>,
    /// `account`, `equivalence` ou `null`.
    pub source: Option<&'static str>,
    /// La méthode de l'année de la date, `null` hors assujettissement.
    pub method: Option<&'static str>,
    /// Story 83-4a (AC-15) — le code d'acquisition de la famille du code proposé
    /// (même chiffre de déduction, même catégorie), que l'écran met en tête du
    /// groupe des acquisitions ; `null` sinon. Champ additif.
    pub acquisition_code_id: Option<i64>,
}

/// `GET /api/v1/vat-codes/proposal?accountId=…&date=AAAA-MM-JJ` — le code TVA
/// proposé pour un compte à une date (Story tva1-4b, AC-3) : le défaut du compte
/// s'il est actif, valide pour la méthode en vigueur et offert à cette méthode
/// (le code sans impôt préalable ne l'est qu'en méthode effective, Story
/// 85-8a2), sinon son équivalent,
/// sinon rien ; hors assujettissement, le défaut seulement s'il est admis.
/// `accountId` d'une autre société → `404`. Les lectures se font dans une
/// transaction de lecture (C-4b-p3-2), jamais validée.
pub async fn get_vat_code_proposal(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<ProposalQuery>, QueryRejection>,
) -> Result<Json<ProposalResponse>, AppError> {
    let q = requete(query)?;
    let identifiant = |v: Option<&str>, nom: &'static str| -> Result<Option<i64>, AppError> {
        match v.map(str::trim) {
            None | Some("") => Ok(None),
            Some(s) => s
                .parse::<i64>()
                .map(Some)
                .map_err(|_| champ(nom, format!("« {s} » n'est pas un identifiant"))),
        }
    };
    // Story 85-4a (AC-4) : `context` en énumération fermée ; `productId`
    // seulement avec lui ; `accountId` facultatif dans ce contexte.
    let contexte = match q.context.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(s) => Some(
            ContexteDeProposition::depuis(s)
                .ok_or_else(|| champ("context", format!("« {s} » n'est pas un contexte connu")))?,
        ),
    };
    let product_id = identifiant(q.product_id.as_deref(), "productId")?;
    // Story 85-7a (AC-3) : une facture fournisseur n'a pas d'article ; sa ligne a
    // toujours un compte de charge.
    let de_vente = contexte == Some(ContexteDeProposition::DocumentDeVente);
    if product_id.is_some() && !de_vente {
        return Err(champ(
            "productId",
            "paramètre admis seulement avec context=sale_document",
        ));
    }
    let account_id = identifiant(q.account_id.as_deref(), "accountId")?;
    if account_id.is_none() && !de_vente {
        return Err(champ("accountId", "paramètre requis"));
    }
    let date = match q.date.as_deref() {
        None | Some("") => return Err(champ("date", "paramètre requis (AAAA-MM-JJ)")),
        Some(s) => {
            let d = NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .map_err(|_| champ("date", format!("« {s} » n'est pas une date AAAA-MM-JJ")))?;
            borner(d, "date")?;
            d
        }
    };
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    let lu = match contexte {
        None => {
            // `account_id` présent : contrôlé ci-dessus.
            let compte = account_id.ok_or_else(|| champ("accountId", "paramètre requis"))?;
            vat_lines::proposer_code(&mut tx, company_id, compte, date).await?
        }
        Some(c) => {
            // Un compte ou un article d'une autre société → `404`, comme avant.
            if let Some(compte) = account_id
                && accounts::find_by_id_in_company(&mut *tx, compte, company_id)
                    .await?
                    .is_none()
            {
                let _ = tx.rollback().await;
                return Err(AppError::Database(DbError::NotFound));
            }
            let code_article = match product_id {
                Some(pid) => match products::find_by_id_with(&mut *tx, company_id, pid).await? {
                    Some(p) => p.vat_code_id,
                    None => {
                        let _ = tx.rollback().await;
                        return Err(AppError::Database(DbError::NotFound));
                    }
                },
                None => None,
            };
            match c.genre() {
                GenreDeDocument::Vente => {
                    let lue = sale_documents_vat::proposer_pour_une_ligne_de_vente(
                        &mut tx,
                        company_id,
                        date,
                        account_id,
                        code_article,
                    )
                    .await?;
                    Some((lue.proposition, lue.statut))
                }
                GenreDeDocument::Achat => {
                    // `accountId` présent : contrôlé ci-dessus. La proposition
                    // de l'enregistrement d'une facture fournisseur (DRY).
                    let compte =
                        account_id.ok_or_else(|| champ("accountId", "paramètre requis"))?;
                    let lue = kesh_db::repositories::supplier_documents_vat::proposer_pour_une_ligne_d_achat(
                        &mut tx, company_id, date, compte,
                    )
                    .await?;
                    Some((lue.proposition, lue.statut))
                }
            }
        }
    };
    tx.rollback()
        .await
        .map_err(|e| AppError::Internal(format!("rollback tx: {e}")))?;
    let (proposition, statut) = lu.ok_or(AppError::Database(DbError::NotFound))?;
    Ok(Json(ProposalResponse {
        vat_code_id: proposition.code_id,
        source: proposition.source.map(|s| s.as_str()),
        method: match statut {
            StatutTva::Assujetti { reglage, .. } => Some(reglage.method.as_str()),
            StatutTva::NonAssujetti { .. } => None,
        },
        acquisition_code_id: proposition.acquisition,
    }))
}

/// `GET /api/v1/vat-codes` — les codes de la société de l'appelant.
pub async fn list_vat_codes(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<ListVatCodesQuery>, QueryRejection>,
) -> Result<Json<Vec<VatCodeResponse>>, AppError> {
    let q = requete(query)?;
    let include_inactive = q.include_inactive()?;
    let company_id = current_user.company_id;
    let mut codes = vat_codes::list_by_company(&state.pool, company_id, include_inactive).await?;
    let eqs = vat_codes::list_equivalences_by_company(&state.pool, company_id).await?;
    let in_use: HashSet<i64> = vat_codes::in_use_ids(&state.pool, company_id).await?;
    // Genre dans l'ordre de déclaration (un genre inconnu, que la base refuse,
    // irait en dernier), puis code octet par octet.
    codes.sort_by(|a, b| {
        let ka = a.kind().map(|k| k as u8).unwrap_or(u8::MAX);
        let kb = b.kind().map(|k| k as u8).unwrap_or(u8::MAX);
        ka.cmp(&kb)
            .then_with(|| a.code.as_bytes().cmp(b.code.as_bytes()))
    });
    // Story 81-1c (AC-12) : le taux de chaque (juridiction, catégorie) des codes
    // à la date, lu une fois par couple, non par code.
    let mut taux: HashMap<(String, String), Option<Decimal>> = HashMap::new();
    if let Some(date) = q.date {
        for c in &codes {
            let Some(cat) = c.rate_category.clone() else {
                continue;
            };
            let cle = (c.jurisdiction.clone(), cat);
            if taux.contains_key(&cle) {
                continue;
            }
            let lu = match c.juridiction() {
                Some(jur) => {
                    vat_rates::find_for_category_at_date(&state.pool, company_id, jur, &cle.1, date)
                        .await?
                        .map(|r| r.rate)
                }
                None => None,
            };
            taux.insert(cle, lu);
        }
    }
    Ok(Json(
        codes
            .into_iter()
            .map(|c| {
                let id = c.id;
                let at_date = q.date.map(|date| AtDateResponse {
                    date,
                    rate: c.rate_category.as_ref().and_then(|cat| {
                        taux.get(&(c.jurisdiction.clone(), cat.clone()))
                            .copied()
                            .flatten()
                    }),
                    form_box: c.kind().and_then(|k| {
                        chiffre_du_code(k, c.form_box_u16(), c.rate_category.as_deref(), date)
                    }),
                });
                let own = eqs.iter().filter(|e| e.code_id == id).collect();
                let mut r = VatCodeResponse::build(c, in_use.contains(&id), own);
                r.at_date = at_date;
                r
            })
            .collect(),
    ))
}

/// `POST /api/v1/vat-codes` — crée un code (Administrateur). `201`.
pub async fn create_vat_code(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    CreateVatCodeExtractor(body): CreateVatCodeExtractor,
) -> Result<(StatusCode, Json<VatCodeResponse>), AppError> {
    let a = analyser_creation(&body)?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let (created, eqs) = creer_code_in_tx(&mut tx, &current_user, a).await?;
    let resp = response_in_tx(&mut tx, created, &eqs).await?;
    commit(tx).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

/// Un corps de création de code analysé (forme et règles de `valider_code`,
/// levées), prêt pour [`creer_code_in_tx`].
pub(crate) struct CodeACreer(Analyse);

/// Story 86-1b (AC-7, DRY) — l'analyse d'un corps de création, celle de `POST
/// /vat-codes` (refus de règle levés) ; la confirmation des codes d'activité
/// l'appelle pour chacune de ses entrées.
pub(crate) fn analyser_creation(b: &VatCodeBody) -> Result<CodeACreer, AppError> {
    analyser(b, Regles::Levees).map(|(a, _)| CodeACreer(a))
}

/// Story 86-1b (AC-7, DRY) — crée un code analysé, **sous le verrou de
/// société** : contrôles en base (code suisse, C-1c-13), doublon (`409
/// VAT_CODE_DUPLICATE`), écriture, équivalences, audit `vat_code.created`. Le
/// corps de `POST /vat-codes` et de la confirmation des codes d'activité.
pub(crate) async fn creer_code_in_tx(
    tx: &mut Transaction<'_, MySql>,
    current_user: &CurrentUser,
    a: CodeACreer,
) -> Result<(VatCode, Vec<VatCodeEquivalence>), AppError> {
    let CodeACreer(mut a) = a;
    let company_id = current_user.company_id;
    // Story 81-1c (C-1c-13) : l'API ne crée qu'un code suisse.
    controler_en_base(tx, company_id, Juridiction::CH, None, None, None, &mut a).await?;
    if vat_codes::code_exists_in_tx(tx, company_id, &a.fields.code, None).await? {
        return Err(AppError::VatCodeDuplicate {
            code: a.fields.code.clone(),
        });
    }
    let created = vat_codes::create_in_tx(tx, company_id, &a.fields).await?;
    vat_codes::replace_equivalences_in_tx(tx, created.id, &a.equivalences).await?;
    let eqs = vat_codes::equivalences_of_in_tx(tx, created.id).await?;
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_code.created",
            "vat_code",
            created.id,
            Some(snapshot(&created, &eqs)),
        ),
    )
    .await?;
    Ok((created, eqs))
}

/// `PUT /api/v1/vat-codes/{id}` — remplace un code (Administrateur). Un code
/// employé ne change ni de genre, ni de chiffre, ni de catégorie, ni de
/// méthodes, ni d'activité (`409 VAT_CODE_IN_USE`).
///
/// Story 81-1c (AC-10) — **ordre** : la **forme** du corps se contrôle avant
/// toute lecture (`400`) ; le code se lit (`404`), sa version se contrôle
/// (`409`), puis les contrôles en base ; les **règles** de `valider_code` se
/// lèvent ensuite, sauf `PUT` de désactivation seule ([`ne_fait_que_desactiver`])
/// — la seule exception, qui permet de désactiver un code hors des règles (sa
/// réactivation reste refusée). La juridiction du code est gardée : le corps ne
/// la porte pas.
pub async fn update_vat_code(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    UpdateVatCodeExtractor(body): UpdateVatCodeExtractor,
) -> Result<Json<VatCodeResponse>, AppError> {
    let (mut a, _regle_sans_attribut_lu) = analyser(&body.fields, Regles::Differees)?;
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let mut tx = begin(&state).await?;
    bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
    let before = vat_codes::find_by_id_for_company(&mut tx, company_id, id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    if before.version != body.version {
        return Err(AppError::Database(DbError::OptimisticLockConflict));
    }
    // Story 85-6b1 (AC-1) : la règle différée s'évalue sur l'attribut effectif.
    let regle = attribut_effectif(&body.fields, &before, &mut a);
    let jurisdiction = before.juridiction().ok_or_else(|| {
        AppError::Internal(format!(
            "vat_codes {id} : juridiction mal formée {:?}",
            before.jurisdiction
        ))
    })?;
    controler_en_base(
        &mut tx,
        company_id,
        jurisdiction,
        Some(id),
        before.activity_id,
        before.kind(),
        &mut a,
    )
    .await?;
    // Story 86-1b (AC-3, C-1-11, C-1-16) : `ActivityRequired` toléré pour un code
    // déjà dans ce cas qui n'élargit pas ses méthodes, et pour un code hors `CH`.
    let regle = regle.filter(|r| !regle_toleree(r, &before, jurisdiction, &a));
    if let Some(refus) = regle {
        let eqs_lues = vat_codes::equivalences_of_in_tx(&mut tx, id).await?;
        if !ne_fait_que_desactiver(&before, &eqs_lues, &a) {
            return Err(refus_de_regle(refus));
        }
    }
    if vat_codes::code_exists_in_tx(&mut tx, company_id, &a.fields.code, Some(id)).await? {
        return Err(AppError::VatCodeDuplicate {
            code: a.fields.code.clone(),
        });
    }
    let change_le_sens = before.kind() != Some(a.fields.kind)
        || before.form_box_u16() != a.fields.form_box
        || before.rate_category != a.fields.rate_category
        || before.methods() != a.fields.methods
        // Story 86-1b (AC-3) : un code employé ne change pas d'activité.
        || before.activity_id != a.fields.activity_id;
    if change_le_sens
        && !vat_codes::references_of_in_tx(&mut tx, id)
            .await?
            .is_empty()
    {
        return Err(AppError::VatCodeInUse { id });
    }
    let eqs_before = vat_codes::equivalences_of_in_tx(&mut tx, id).await?;
    let updated = vat_codes::update_in_tx(&mut tx, company_id, id, &a.fields, body.version).await?;
    vat_codes::replace_equivalences_in_tx(&mut tx, id, &a.equivalences).await?;
    let eqs = vat_codes::equivalences_of_in_tx(&mut tx, id).await?;
    audit_log::insert_in_tx(
        &mut tx,
        NewAuditLogEntry::for_actor(
            current_user.user_id,
            current_user.api_key_id,
            "vat_code.updated",
            "vat_code",
            id,
            Some(serde_json::json!({
                "before": snapshot(&before, &eqs_before),
                "after": snapshot(&updated, &eqs),
            })),
        ),
    )
    .await?;
    let resp = response_in_tx(&mut tx, updated, &eqs).await?;
    commit(tx).await?;
    Ok(Json(resp))
}

/// `DELETE /api/v1/vat-codes/{id}` — supprime un code **sans emploi**
/// (Administrateur). `204`.
///
/// Story tva1-4a (AC-7, C-0-4, C-4a-p6-1) — **intégrité sans verrou neuf** :
/// le décompte des emplois est une lecture non verrouillante ; une ligne
/// d'écriture ou un compte qui pose le code entre ce décompte et la suppression
/// fait échouer le `DELETE` sur sa clé étrangère `RESTRICT` (MariaDB 1451),
/// traduite ici en `409 VAT_CODE_IN_USE` ([`delete_fk_to_in_use`]). Le geste
/// est **rejoué sur interblocage** (enveloppe `AppError`
/// `retry_app_on_deadlock`) : le contrôle de clé étrangère du `DELETE` peut
/// attendre les lignes qu'un `PUT` d'écriture supprime puis réinsère ; au
/// second passage, le décompte voit les lignes validées et rend `409`.
pub async fn delete_vat_code(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    DeleteVatCodeExtractor(body): DeleteVatCodeExtractor,
) -> Result<StatusCode, AppError> {
    assert_onboarding_complete(&state.pool).await?;
    let company_id = current_user.company_id;
    let (user_id, api_key_id, version) =
        (current_user.user_id, current_user.api_key_id, body.version);
    crate::retry::retry_app_on_deadlock("vat_codes::delete", || {
        let state = state.clone();
        async move {
            let mut tx = begin(&state).await?;
            bank_accounts::acquire_company_sentinel_lock(&mut tx, company_id).await?;
            let existing = vat_codes::find_by_id_for_company(&mut tx, company_id, id)
                .await?
                .ok_or(AppError::Database(DbError::NotFound))?;
            if existing.version != version {
                return Err(AppError::Database(DbError::OptimisticLockConflict));
            }
            if !vat_codes::references_of_in_tx(&mut tx, id)
                .await?
                .is_empty()
            {
                return Err(AppError::VatCodeInUse { id });
            }
            let eqs = vat_codes::equivalences_of_in_tx(&mut tx, id).await?;
            let deleted = vat_codes::delete_in_tx(&mut tx, company_id, id, version)
                .await
                .map_err(|e| delete_fk_to_in_use(AppError::Database(e), id))?;
            audit_log::insert_in_tx(
                &mut tx,
                NewAuditLogEntry::for_actor(
                    user_id,
                    api_key_id,
                    "vat_code.deleted",
                    "vat_code",
                    id,
                    Some(snapshot(&deleted, &eqs)),
                ),
            )
            .await?;
            commit(tx).await?;
            Ok(())
        }
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Story tva1-4a (AC-7) — traduction, **dans la route du `DELETE`**, d'une
/// 1451 (`Cannot delete or update a parent row`) levée par la suppression du
/// code `id` en `409 VAT_CODE_IN_USE` (`details.id`, l'identifiant du chemin :
/// le message de MariaDB ne porte pas celui du parent). Toute 1451 sur ce
/// `DELETE` est un emploi : les clés vers `vat_codes` sont triées
/// (`toute_cle_vers_vat_codes_est_triee`), et la seule qui n'en est pas un
/// (`vat_code_equivalences.code_id`) est `ON DELETE CASCADE`. Toute autre
/// erreur est rendue **inchangée** — un interblocage (1213) en particulier,
/// que le rejeu doit reconnaître.
fn delete_fk_to_in_use(err: AppError, id: i64) -> AppError {
    match err {
        AppError::Database(DbError::ForeignKeyViolation(ref m))
            if m.contains("Cannot delete or update a parent row") =>
        {
            AppError::VatCodeInUse { id }
        }
        autre => autre,
    }
}

/// `POST /api/v1/vat-codes/swiss-set` — installe le jeu suisse (Administrateur) :
/// n'ajoute que ce qui manque, aux deux exceptions de `install_swiss_set_in_tx`
/// près (anciens codes d'acquisition retirés, Story 83-4a ; code à option
/// restreint, Story 86-4c) ; `200` et le compte rendu. S'inscrit à l'audit si
/// quelque chose est installé, retiré ou restreint.
pub async fn install_swiss_set(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
) -> Result<Json<serde_json::Value>, AppError> {
    assert_onboarding_complete(&state.pool).await?;
    let mut tx = begin(&state).await?;
    let report = vat_codes::install_swiss_set_in_tx(&mut tx, current_user.company_id).await?;
    vat_codes::trace_swiss_set_in_tx(
        &mut tx,
        current_user.user_id,
        current_user.api_key_id,
        &report,
    )
    .await?;
    commit(tx).await?;
    Ok(Json(report.to_json(true)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Code de production de ce fichier (avant la première ligne
    /// `#[cfg(test)]`), lignes de commentaire `//` écartées (patron
    /// `code_de_production` de `routes/admin.rs`) : les sondes ci-dessous, qui
    /// portent les mêmes chaînes, ne sont pas lues comme le corps réel.
    fn code_de_production() -> String {
        include_str!("vat_codes.rs")
            .lines()
            .take_while(|l| l.trim() != "#[cfg(test)]")
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Contrôle pur (Story tva1-4a, AC-7, C-4a-p6-1) : dans le code `code`, le
    /// corps de `delete_vat_code` (de sa signature à la première ligne réduite
    /// à `}`) passe par le rejeu `retry_app_on_deadlock("vat_codes::delete"`
    /// **avant** `delete_in_tx`. Rend la raison d'un refus.
    fn delete_passe_par_le_rejeu(code: &str) -> Result<(), String> {
        let debut = code
            .find("pub async fn delete_vat_code(")
            .ok_or("delete_vat_code introuvable")?;
        let fin = debut
            + code[debut..]
                .find("\n}")
                .ok_or("fin de delete_vat_code introuvable")?;
        let corps = &code[debut..fin];
        let rejeu = corps
            .find("retry_app_on_deadlock(\"vat_codes::delete\"")
            .ok_or("le DELETE d'un code n'est pas rejoué")?;
        let suppression = corps
            .find("delete_in_tx")
            .ok_or("delete_in_tx absent du corps")?;
        if suppression < rejeu {
            return Err("delete_in_tx précède le rejeu".into());
        }
        Ok(())
    }

    /// AC-7 — `delete_vat_code` passe par le rejeu, dans l'ordre.
    #[test]
    fn delete_vat_code_est_rejoue_sur_interblocage() {
        delete_passe_par_le_rejeu(&code_de_production()).unwrap();
    }

    /// Sondes anti-test-muet : un corps sans le rejeu, et un corps où
    /// `delete_in_tx` précède le rejeu, sont refusés.
    #[test]
    fn le_controle_du_rejeu_refuse_les_formes_fautives() {
        let sans = "pub async fn delete_vat_code(\n    vat_codes::delete_in_tx(a);\n}\n";
        assert!(delete_passe_par_le_rejeu(sans).is_err());
        let avant = "pub async fn delete_vat_code(\n    vat_codes::delete_in_tx(a);\n    \
                     crate::retry::retry_app_on_deadlock(\"vat_codes::delete\", f);\n}\n";
        assert!(delete_passe_par_le_rejeu(avant).is_err());
        let bon = "pub async fn delete_vat_code(\n    \
                   crate::retry::retry_app_on_deadlock(\"vat_codes::delete\", || {\n        \
                   vat_codes::delete_in_tx(a);\n    });\n}\n";
        assert!(delete_passe_par_le_rejeu(bon).is_ok());
    }

    /// AC-7 — la traduction du `DELETE` : une 1451 devient `VAT_CODE_IN_USE`
    /// (`id` du chemin) ; toute autre erreur passe inchangée, un interblocage
    /// (1213) compris, que le rejeu reconnaît avant et après.
    #[test]
    fn delete_fk_to_in_use_ne_traduit_que_la_1451() {
        let parent = AppError::Database(DbError::ForeignKeyViolation(
            "Cannot delete or update a parent row: a foreign key constraint fails \
             (`k`.`journal_entry_lines`, CONSTRAINT `fk_jel_vat_code` …)"
                .into(),
        ));
        assert!(matches!(
            delete_fk_to_in_use(parent, 7),
            AppError::VatCodeInUse { id: 7 }
        ));
        let enfant = AppError::Database(DbError::ForeignKeyViolation(
            "Cannot add or update a child row: …".into(),
        ));
        assert!(matches!(
            delete_fk_to_in_use(enfant, 7),
            AppError::Database(DbError::ForeignKeyViolation(m)) if m.starts_with("Cannot add")
        ));
        // Un interblocage est un `DbError::Sqlx` (1213), qu'aucun test sans
        // serveur ne fabrique (`MySqlDatabaseError` n'a pas de constructeur
        // public) : la variante `Sqlx` passe inchangée — c'est elle que
        // `is_app_deadlock` lit —, et un non-interblocage reste reconnu comme tel.
        let sqlx_err = AppError::Database(DbError::Sqlx(sqlx::Error::PoolTimedOut));
        assert!(!crate::retry::is_app_deadlock(&sqlx_err));
        assert!(matches!(
            delete_fk_to_in_use(sqlx_err, 7),
            AppError::Database(DbError::Sqlx(sqlx::Error::PoolTimedOut))
        ));
        assert!(matches!(
            delete_fk_to_in_use(AppError::Database(DbError::NotFound), 7),
            AppError::Database(DbError::NotFound)
        ));
    }

    fn body(kind: &str, form_box: Option<i64>, cat: Option<&str>, methods: &[&str]) -> VatCodeBody {
        VatCodeBody {
            code: " X1 ".into(),
            label: "Libellé".into(),
            kind: kind.into(),
            form_box,
            rate_category: cat.map(str::to_string),
            methods: methods.iter().map(|s| s.to_string()).collect(),
            deductible_pct: None,
            active: None,
            equivalences: vec![],
            reverse_charge: None,
            activity_id: None,
        }
    }

    /// Story 85-6b1 (AC-1) — l'attribut d'autoliquidation au corps d'un code : absent =
    /// `false`, `null` refusé (champ `reverseCharge`), admis sur une vente 221 sans
    /// catégorie, refusé (levé au `POST`, différé au `PUT`) sur une vente imposable.
    #[test]
    fn analyse_l_attribut_d_autoliquidation() {
        let (a, regle) = analyser(
            &body("sale", Some(221), None, &["effective"]),
            Regles::Levees,
        )
        .unwrap();
        assert!(regle.is_none());
        assert!(!a.fields.reverse_charge);
        let dedie = VatCodeBody {
            reverse_charge: Some(Some(true)),
            ..body("sale", Some(221), None, &["effective"])
        };
        let (a, regle) = analyser(&dedie, Regles::Levees).unwrap();
        assert!(regle.is_none());
        assert!(a.fields.reverse_charge);
        let nul = VatCodeBody {
            reverse_charge: Some(None),
            ..body("sale", Some(221), None, &["effective"])
        };
        let m = message(analyser(&nul, Regles::Differees).unwrap_err());
        assert!(m.starts_with("reverseCharge :"), "{m}");
        let impose = VatCodeBody {
            reverse_charge: Some(Some(true)),
            ..body("sale", None, Some("normal"), &["effective"])
        };
        let m = message(analyser(&impose, Regles::Levees).unwrap_err());
        assert!(m.starts_with("reverseCharge :"), "{m}");
        let (_, regle) = analyser(&impose, Regles::Differees).unwrap();
        assert!(
            message(refus_de_regle(regle.expect("règle différée"))).starts_with("reverseCharge :")
        );
    }

    /// Story 85-6b1 (AC-1, C-6b1-3) — au `PUT`, un attribut absent garde la valeur
    /// enregistrée, et la règle s'évalue sur cette valeur effective ; présent, il
    /// remplace.
    #[test]
    fn put_attribut_absent_garde_la_valeur_lue() {
        let mut lu = code_lu(Some(221), None, true);
        lu.reverse_charge = true;
        let b = body("sale", Some(221), None, &["effective"]);
        let (mut a, _) = analyser(&b, Regles::Differees).unwrap();
        assert!(attribut_effectif(&b, &lu, &mut a).is_none());
        assert!(a.fields.reverse_charge, "absent : la valeur lue est gardée");
        // Absent, mais le genre change vers une vente imposable : le refus nomme
        // `reverseCharge` (il faut envoyer `false`).
        let b = body("sale", None, Some("normal"), &["effective"]);
        let (mut a, _) = analyser(&b, Regles::Differees).unwrap();
        let refus = attribut_effectif(&b, &lu, &mut a).expect("refus");
        assert!(message(refus_de_regle(refus)).starts_with("reverseCharge :"));
        // Présent à `false` : il remplace.
        let b = VatCodeBody {
            reverse_charge: Some(Some(false)),
            ..body("sale", Some(221), None, &["effective"])
        };
        let (mut a, _) = analyser(&b, Regles::Differees).unwrap();
        assert!(attribut_effectif(&b, &lu, &mut a).is_none());
        assert!(!a.fields.reverse_charge);
    }

    fn message(e: AppError) -> String {
        match e {
            AppError::Validation(m) => m,
            autre => panic!("attendu Validation, reçu {autre:?}"),
        }
    }

    #[test]
    fn analyse_rogne_le_code_et_pose_les_defauts() {
        let (a, regle) = analyser(
            &body("sale", None, Some("normal"), &["effective"]),
            Regles::Levees,
        )
        .unwrap();
        assert!(regle.is_none());
        assert_eq!(a.fields.code, "X1");
        assert_eq!(a.fields.deductible_pct, Decimal::new(10000, 2));
        assert!(a.fields.active);
    }

    /// Story 81-1c (AC-10) — le refus de règle est levé au `POST`, rendu sans être
    /// levé au `PUT` ; une erreur de forme est toujours levée.
    #[test]
    fn analyse_leve_ou_differe_la_regle() {
        let b = body("acquisition", Some(383), Some("normal"), &["effective"]);
        let m = message(analyser(&b, Regles::Levees).unwrap_err());
        assert!(m.starts_with("formBox :"), "{m}");
        let (_, regle) = analyser(&b, Regles::Differees).unwrap();
        let m = message(refus_de_regle(regle.expect("règle différée")));
        // Story 83-4a (AC-12) : une acquisition à 383 rend `FormBoxNotAllowed`.
        assert!(
            m.starts_with("formBox :") && m.contains("n'est pas admis"),
            "{m}"
        );
        let forme = VatCodeBody {
            kind: "inconnu".into(),
            ..b
        };
        assert!(analyser(&forme, Regles::Differees).is_err());
    }

    fn code_lu(form_box: Option<i16>, cat: Option<&str>, active: bool) -> VatCode {
        let t = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        VatCode {
            id: 9,
            company_id: 1,
            code: "X1".into(),
            label: "Libellé".into(),
            kind: "acquisition".into(),
            form_box,
            rate_category: cat.map(str::to_string),
            valid_effective: true,
            valid_net_tax_rate: false,
            valid_flat_rate: false,
            deductible_pct: Decimal::new(10000, 2),
            active,
            version: 3,
            created_at: t,
            updated_at: t,
            jurisdiction: "CH".into(),
            reverse_charge: false,
            activity_id: None,
        }
    }

    fn equivalence(method: &str, cible: i64) -> VatCodeEquivalence {
        VatCodeEquivalence {
            id: cible * 10,
            code_id: 9,
            method: method.into(),
            equivalent_code_id: cible,
        }
    }

    fn analyse_put(b: VatCodeBody) -> Analyse {
        analyser(&b, Regles::Differees).unwrap().0
    }

    /// Story 81-1c (AC-10, C-1c-28) — `ne_fait_que_desactiver`.
    #[test]
    fn ne_fait_que_desactiver_vrai_et_faux() {
        let lu = code_lu(Some(383), Some("normal"), true);
        let eqs = [equivalence("net_tax_rate", 4), equivalence("flat_rate", 5)];
        let corps = |active: Option<bool>| {
            let mut b = body("acquisition", Some(383), Some("normal"), &["effective"]);
            b.active = active;
            b.equivalences = vec![
                // Ordre inverse de celui du code lu : comparé comme ensemble.
                EquivalenceBody {
                    method: "flat_rate".into(),
                    equivalent_code_id: 5,
                },
                EquivalenceBody {
                    method: "net_tax_rate".into(),
                    equivalent_code_id: 4,
                },
            ];
            b
        };
        // Vrai : corps égal, `active` à `false`, équivalences dans un autre ordre.
        assert!(ne_fait_que_desactiver(
            &lu,
            &eqs,
            &analyse_put(corps(Some(false)))
        ));
        // Un code déjà inactif : admis (sans effet).
        let inactif = code_lu(Some(383), Some("normal"), false);
        assert!(ne_fait_que_desactiver(
            &inactif,
            &eqs,
            &analyse_put(corps(Some(false)))
        ));
        // Faux : `active` à `true` (réactivation) ou absent (défaut `true`).
        assert!(!ne_fait_que_desactiver(
            &inactif,
            &eqs,
            &analyse_put(corps(Some(true)))
        ));
        assert!(!ne_fait_que_desactiver(
            &lu,
            &eqs,
            &analyse_put(corps(None))
        ));
        // Faux : un champ diffère.
        let mut b = corps(Some(false));
        b.label = "Autre".into();
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
        let mut b = corps(Some(false));
        b.code = "x1".into();
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
        let mut b = corps(Some(false));
        b.rate_category = Some("NORMAL".into());
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
        let mut b = corps(Some(false));
        b.form_box = None;
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
        let mut b = corps(Some(false));
        b.deductible_pct = Some("80".into());
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
        // Faux : une équivalence diffère.
        let mut b = corps(Some(false));
        b.equivalences.pop();
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
        // Story 86-1b (AC-3) — faux : l'activité diffère.
        let mut b = corps(Some(false));
        b.activity_id = Some(Some(12));
        assert!(!ne_fait_que_desactiver(&lu, &eqs, &analyse_put(b)));
    }

    /// Un code de vente imposable lu, de méthodes `m`, avec ou sans activité.
    fn vente_lue(m: MethodSet, activity_id: Option<i64>) -> VatCode {
        VatCode {
            kind: "sale".into(),
            valid_effective: m.effective,
            valid_net_tax_rate: m.net_tax_rate,
            valid_flat_rate: m.flat_rate,
            activity_id,
            ..code_lu(None, Some("normal"), true)
        }
    }

    /// Story 86-1b (AC-3, Q-1b-1) — au `PUT`, `activityId` absent garde l'activité
    /// lue ; `null` la retire (refus `ActivityRequired`, l'activité n'est pas
    /// retirée en silence) ; un nombre la remplace ; un nombre non positif est
    /// refusé à l'analyse.
    #[test]
    fn put_activite_absente_gardee_nulle_retiree_nombre_posee() {
        let tdfn = MethodSet {
            effective: false,
            net_tax_rate: true,
            flat_rate: false,
        };
        let lu = vente_lue(tdfn, Some(7));
        let b = body("sale", None, Some("normal"), &["net_tax_rate"]);
        let (mut a, _) = analyser(&b, Regles::Differees).unwrap();
        assert!(attribut_effectif(&b, &lu, &mut a).is_none());
        assert_eq!(a.fields.activity_id, Some(7), "absent : gardée");
        let nul = VatCodeBody {
            activity_id: Some(None),
            ..body("sale", None, Some("normal"), &["net_tax_rate"])
        };
        let (mut a, _) = analyser(&nul, Regles::Differees).unwrap();
        assert_eq!(
            attribut_effectif(&nul, &lu, &mut a),
            Some(VatCodeRuleError::ActivityRequired)
        );
        assert_eq!(a.fields.activity_id, None, "null : retirée");
        let autre = VatCodeBody {
            activity_id: Some(Some(8)),
            ..body("sale", None, Some("normal"), &["net_tax_rate"])
        };
        let (mut a, _) = analyser(&autre, Regles::Differees).unwrap();
        assert!(attribut_effectif(&autre, &lu, &mut a).is_none());
        assert_eq!(a.fields.activity_id, Some(8), "nombre : posée");
        for n in [0, -3] {
            let b = VatCodeBody {
                activity_id: Some(Some(n)),
                ..body("sale", None, Some("normal"), &["net_tax_rate"])
            };
            let m = message(analyser(&b, Regles::Differees).unwrap_err());
            assert!(m.starts_with("activityId :"), "{m}");
        }
        // Au `POST`, absent = aucune activité : la vente TDFN est refusée.
        let m = message(analyser(&b, Regles::Levees).unwrap_err());
        assert!(m.starts_with("activityId :"), "{m}");
    }

    /// Story 86-1b (AC-3, C-1-11, C-1-16) — la tolérance de l'existant.
    #[test]
    fn tolerance_de_l_existant() {
        let ntr = MethodSet {
            effective: false,
            net_tax_rate: true,
            flat_rate: false,
        };
        let ch = Juridiction::CH;
        let de: Juridiction = "DE".parse().unwrap();
        let ar = VatCodeRuleError::ActivityRequired;
        let lu = vente_lue(ntr, None);
        // Méthodes inchangées : tolérée.
        let a = analyse_put(body("sale", None, Some("normal"), &["net_tax_rate"]));
        assert!(regle_toleree(&ar, &lu, ch, &a));
        // `flat_rate` ajoutée : refusée.
        let a = analyse_put(body(
            "sale",
            None,
            Some("normal"),
            &["net_tax_rate", "flat_rate"],
        ));
        assert!(!regle_toleree(&ar, &lu, ch, &a));
        // Un autre refus nommant `activityId` n'est jamais toléré.
        let a = analyse_put(body("sale", None, Some("normal"), &["net_tax_rate"]));
        assert!(!regle_toleree(
            &VatCodeRuleError::ActivityNotTaxableSale,
            &lu,
            ch,
            &a
        ));
        // Code lu valide en `effective` seule : ajouter TDFN est refusé.
        let lu_eff = vente_lue(MethodSet::EFFECTIVE, None);
        let a = analyse_put(body(
            "sale",
            None,
            Some("normal"),
            &["effective", "net_tax_rate"],
        ));
        assert!(!regle_toleree(&ar, &lu_eff, ch, &a));
        // Hors `CH` : toujours tolérée, même en élargissant.
        assert!(regle_toleree(&ar, &lu_eff, de, &a));
    }

    #[test]
    fn chaque_refus_nomme_son_champ() {
        let cas: Vec<(VatCodeBody, &str)> = vec![
            (
                VatCodeBody {
                    code: "  ".into(),
                    ..body("sale", None, Some("normal"), &["effective"])
                },
                "code :",
            ),
            (
                VatCodeBody {
                    code: "X".repeat(17),
                    ..body("sale", None, Some("normal"), &["effective"])
                },
                "code :",
            ),
            (
                VatCodeBody {
                    label: "L".repeat(129),
                    ..body("sale", None, Some("normal"), &["effective"])
                },
                "label :",
            ),
            (body("vente", None, None, &["effective"]), "kind :"),
            (body("sale", None, Some("normal"), &[]), "methods :"),
            (
                body("sale", None, Some("normal"), &["tdfn"]),
                "methods[0] :",
            ),
            (
                body("sale", None, Some("normal"), &["effective", "effective"]),
                "methods[1] :",
            ),
            (
                body("sale", None, Some("exempt"), &["effective"]),
                "rateCategory :",
            ),
            (
                body("outside", Some(220), None, &["effective"]),
                "formBox :",
            ),
            (body("outside", Some(-1), None, &["effective"]), "formBox :"),
            (
                VatCodeBody {
                    deductible_pct: Some("abc".into()),
                    ..body("purchase", Some(400), Some("normal"), &["effective"])
                },
                "deductiblePct :",
            ),
            (
                VatCodeBody {
                    deductible_pct: Some("50.123".into()),
                    ..body("purchase", Some(400), Some("normal"), &["effective"])
                },
                "deductiblePct :",
            ),
            (
                VatCodeBody {
                    deductible_pct: Some("100.01".into()),
                    ..body("purchase", Some(400), Some("normal"), &["effective"])
                },
                "deductiblePct :",
            ),
            (
                VatCodeBody {
                    equivalences: vec![EquivalenceBody {
                        method: "tdfn".into(),
                        equivalent_code_id: 1,
                    }],
                    ..body("sale", None, Some("normal"), &["effective"])
                },
                "equivalences[0].method :",
            ),
            (
                VatCodeBody {
                    equivalences: vec![EquivalenceBody {
                        method: "effective".into(),
                        equivalent_code_id: 1,
                    }],
                    ..body("sale", None, Some("normal"), &["effective"])
                },
                "equivalences[0] :",
            ),
            (
                VatCodeBody {
                    equivalences: vec![
                        EquivalenceBody {
                            method: "flat_rate".into(),
                            equivalent_code_id: 1,
                        },
                        EquivalenceBody {
                            method: "flat_rate".into(),
                            equivalent_code_id: 2,
                        },
                    ],
                    ..body("sale", None, Some("normal"), &["effective"])
                },
                "equivalences[1] :",
            ),
        ];
        for (b, prefixe) in cas {
            let m = message(analyser(&b, Regles::Levees).expect_err(prefixe));
            assert!(m.starts_with(prefixe), "{prefixe} attendu, reçu « {m} »");
        }
    }
}
