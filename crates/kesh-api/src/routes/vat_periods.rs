//! Routes `/api/v1/vat-periods` — les périodes de TVA d'une année et le
//! formulaire de décompte de chacune (Story 83-1b, TVA-3), et ses exports
//! (Story 83-2a).
//!
//! - `GET /vat-periods/{year}` : la liste des périodes de l'année réglée
//!   (bornes calendaires et assujetties, caractère provisoire, disponibilité du
//!   formulaire et son motif) — sans trace, comme `GET /vat-settings` ;
//! - `GET /vat-periods/{year}/{period}/form` : le formulaire de décompte de la
//!   période (méthode effective), trace `report.generated` (`vat-form`) ;
//! - `GET /vat-periods/{year}/{period}/form/export?format=pdf|csv` : le PDF du
//!   formulaire (dans la langue de la comptabilité) ou le CSV des lignes
//!   comptées, trace `report.exported` (Story 83-2a) ;
//! - `GET /vat-periods/{year}/{period}/concordance` : la concordance de la
//!   période — l'impôt du formulaire en regard du mouvement des comptes de TVA,
//!   et les lignes qui expliquent la différence —, trace `report.generated`
//!   (`vat-concordance`, Story 83-3a).
//!
//! Tous rôles, clés d'API comprises (`authenticated_routes`) ; la société est
//! celle de `current_user`, jamais un paramètre. Les handlers passent par les
//! services (`services::formulaire_tva`, `services::rapports`), jamais par le
//! pool. Refus : `400 VALIDATION_ERROR` (format de l'export, puis année du
//! chemin), `409 VAT_FORM_UNAVAILABLE` (motif), `404 VAT_PERIOD_NOT_FOUND`
//! (numéro) — aucun n'écrit de trace.
//!
//! - `GET /vat-periods/{year}/{period}/xml?submissionType=1|2&rounding=cent|fiveCents`
//!   (Story 83-5b) : le décompte au format eCH-0217 2.0.0 que le portail de
//!   l'AFC importe, son compte rendu dans l'en-tête `Kesh-Vat-Xml-Report` ;
//!   refus `400` (paramètres, puis année), `409
//!   VAT_XML_SUBMISSION_TYPE_NOT_SERVED`, ceux du formulaire, `409
//!   VAT_XML_FORM_NOT_FILEABLE`, `422 VAT_XML_REJECTED` ; trace `report.exported`
//!   (format `xml`) après une génération réussie.

use std::collections::BTreeMap;

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::{Extension, Json};
use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::CHIFFRES_COUVERTS;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_concordance::ConcordanceTva;
use kesh_core::accounting::vat_form::{
    AvertissementFormulaire, CHIFFRE_CORRECTION_PREALABLE, CodeAvertissementFormulaire,
    FormulaireTva, OmissionDuChiffreDAffaires, OrigineLigneNonServie, PeriodeDuFormulaire,
    RaisonLigneNonServie, VarianteVenteNonServie,
};
use kesh_core::types::CheNumber;
use kesh_i18n::{FluentArgs, I18nBundle, Locale};
use kesh_report::{
    CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE, VatFormPdfEntete, VatFormPdfLabels,
    format_swiss_amount, lignes_non_comptees, render_vat_form_csv, render_vat_form_pdf,
};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::AppState;
use crate::errors::AppError;
use crate::middleware::auth::CurrentUser;
use crate::routes::reports::{
    BornesDuFichier, attendu, build_export_response_with_locale, load_pdf_context, mesurer,
    render_csv_to_vec, validate_format,
};
use crate::routes::vat_settings::annee_du_chemin;
use crate::services::acces::ContexteAcces;
use crate::services::formulaire_tva::{
    self, FormulaireAffiche, PeriodesDeLAnnee, cle_du_titre_d_avertissement, numero_tva_a_la_date,
};
use crate::services::rapports::{self, Affichage, Export, FormatExport};
use crate::services::vat_xml::{self, DemandeXml, NOM_EN_TETE_DU_COMPTE_RENDU, XmlTva};

/// GET /api/v1/vat-periods/{year}
pub async fn get_vat_periods(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(year): Path<String>,
) -> Result<Json<PeriodesDeLAnnee>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let periodes = formulaire_tva::periodes_de_l_annee_tva(&acces, &state.lecture(), year).await?;
    Ok(Json(periodes))
}

/// GET /api/v1/vat-periods/{year}/{period}/form — le formulaire et, à côté, l'avis
/// des pièces écrites sans code TVA (`uncodedDocuments`, omis quand il est vide),
/// lu avant la trace : son échec n'en laisse aucune.
pub async fn get_vat_period_form(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
) -> Result<Json<FormulaireAffiche>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let rapport =
        rapports::formulaire_tva_rapport(&acces, &state.lecture(), year, &period, Affichage)
            .await?;
    let uncoded_documents =
        formulaire_tva::pieces_sans_code_de_la_periode(&acces, &state.lecture(), year, &period)
            .await?;
    Ok(Json(FormulaireAffiche {
        form: rapport.afficher(&state.trace()).await,
        uncoded_documents,
    }))
}

/// GET /api/v1/vat-periods/{year}/{period}/concordance (Story 83-3a, AC-10) :
/// l'impôt du formulaire en regard du mouvement des comptes de TVA, et chaque
/// ligne qui explique la différence. Mêmes refus que le formulaire, dans le même
/// ordre ; trace `report.generated` (`vat-concordance`).
pub async fn get_vat_period_concordance(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
) -> Result<Json<ConcordanceTva>, AppError> {
    let year = annee_du_chemin(&year)?;
    let acces = ContexteAcces::depuis_api(&current_user);
    let rapport =
        rapports::concordance_tva_rapport(&acces, &state.lecture(), year, &period, Affichage)
            .await?;
    Ok(Json(rapport.afficher(&state.trace()).await))
}

/// Paramètres de l'export du formulaire : le format seul.
#[derive(Debug, Deserialize)]
pub struct ExportFormulaireQuery {
    /// `pdf` ou `csv` (minuscules strictes).
    pub format: Option<String>,
}

/// GET /api/v1/vat-periods/{year}/{period}/form/export?format=pdf|csv
/// (Story 83-2a, AC-1).
///
/// Ordre des contrôles : `format` (`validate_format`), puis `year`
/// (`annee_du_chemin`), puis **exactement** les refus du formulaire, par le
/// service tracé de 83-1b en `Export(format)` ; puis les lectures propres à
/// l'export (identité de la société, inscriptions suisses) — un échec de l'une
/// d'elles abandonne le `Rapport` sans trace. Le rendu se fait dans la fermeture
/// d'`exporter` (synchrone) : libellés, numéro TVA choisi au dernier jour
/// assujetti, bornes du nom de fichier ; la trace suit un rendu réussi. Jamais
/// refusé pour un avertissement (C-2-6).
pub async fn export_vat_period_form(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
    Query(query): Query<ExportFormulaireQuery>,
) -> Result<Response, AppError> {
    let format = validate_format(&query.format)?;
    let year = annee_du_chemin(&year)?;

    let span = tracing::info_span!(
        "report_export",
        report_type = "vat-form",
        format = format.as_str(),
        byte_size = tracing::field::Empty,
        duration_ms = tracing::field::Empty
    );
    let _enter = span.enter();
    let start = std::time::Instant::now();

    let acces = ContexteAcces::depuis_api(&current_user);
    let lecture = state.lecture();
    let rapport =
        rapports::formulaire_tva_rapport(&acces, &lecture, year, &period, Export(format)).await?;
    let (mut ctx, company_name) = load_pdf_context(&acces, &lecture).await?;
    let inscriptions = formulaire_tva::inscriptions_suisses(&acces, &lecture).await?;
    let locale = Locale::from(ctx.locale.as_str());
    ctx.section_labels.header_period = texte(&state.i18n, &locale, "vat-form-period-label", None);
    let aujourd_hui = lecture.aujourd_hui();

    let mut nom: Option<(String, BornesDuFichier)> = None;
    let body = rapport
        .exporter(&state.trace(), |form| {
            nom = Some(nom_du_fichier(&state.i18n, &locale, &form.period));
            let body = match format {
                FormatExport::Pdf => {
                    let fin = form.period.till.unwrap_or(form.period.calendar_till);
                    let entete = VatFormPdfEntete {
                        vat_number: numero_tva_a_la_date(&inscriptions, fin).map(numero_affiche),
                        established_on: aujourd_hui,
                    };
                    let labels = libelles_du_pdf(&state.i18n, &locale, form);
                    render_vat_form_pdf(form, &ctx, &entete, &labels)?
                }
                FormatExport::Csv => render_csv_to_vec(|w| render_vat_form_csv(form, w))?,
            };
            mesurer(&span, start, &body);
            Ok(body)
        })
        .await?;

    let (slug, bornes) = attendu(nom)?;
    build_export_response_with_locale(format, body, &slug, &company_name, bornes, &ctx.locale)
}

/// Paramètres du fichier XML (Story 83-5b, AC-1) : extraits en **chaînes** et
/// jugés à la main (un `Query` typé ferait refuser `submissionType=x`, ou un
/// paramètre répété, par l'extracteur, hors du corps de l'API).
#[derive(Debug, Default)]
pub struct XmlTvaQuery {
    /// `1` (défaut) ou `2` ; `3` refusé (`409`).
    pub submission_type: Option<String>,
    /// `cent` ou `fiveCents` ; absent : l'arrondi de l'année.
    pub rounding: Option<String>,
    /// Story 86-9 — `true` : l'utilisateur confirme que le fichier laisse de côté les
    /// lignes que Kesh ne compte pas.
    pub acknowledge_lines_not_counted: Option<String>,
}

impl XmlTvaQuery {
    /// Lit les paires brutes de la requête ; un paramètre connu répété est
    /// refusé (`400` au corps de l'API), un paramètre inconnu est ignoré.
    fn lire(paires: Vec<(String, String)>) -> Result<Self, AppError> {
        let mut lu = Self::default();
        for (nom, valeur) in paires {
            let place = match nom.as_str() {
                "submissionType" => &mut lu.submission_type,
                "rounding" => &mut lu.rounding,
                "acknowledgeLinesNotCounted" => &mut lu.acknowledge_lines_not_counted,
                _ => continue,
            };
            if place.replace(valeur).is_some() {
                return Err(AppError::Validation(format!(
                    "{nom} : le paramètre ne peut être donné qu'une fois"
                )));
            }
        }
        Ok(lu)
    }
}

/// Le type MIME du fichier XML.
const TYPE_DU_XML: &str = "application/xml; charset=utf-8";

/// GET /api/v1/vat-periods/{year}/{period}/xml (Story 83-5b, AC-1).
///
/// Ordre des contrôles : forme des paramètres (`400`, y compris répétés), type 3 (`409`), année
/// du chemin (`400`), puis le service (`vat_xml::xml_tva`), qui rend
/// exactement les refus du formulaire, puis les siens. Le handler n'assemble
/// que la réponse : le nom du fichier aux bornes du fichier (C-5b-18), le
/// compte rendu dans l'en-tête `Kesh-Vat-Xml-Report`.
pub async fn export_vat_xml(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((year, period)): Path<(String, String)>,
    Query(paires): Query<Vec<(String, String)>>,
) -> Result<Response, AppError> {
    let query = XmlTvaQuery::lire(paires)?;
    // Story 84-5 (AC-14.2, C-5-10) : le type 3 reste refusé ici (un delta ne se
    // tire pas d'une période du grand livre) ; le refus renvoie à la concordance
    // annuelle de l'année du chemin, si elle se lit.
    let type_de_depot =
        vat_xml::lire_type_de_depot(query.submission_type.as_deref()).map_err(|e| match e {
            AppError::VatXmlSubmissionTypeNotServed {
                submission_type, ..
            } => AppError::VatXmlSubmissionTypeNotServed {
                submission_type,
                year: annee_du_chemin(&year).ok(),
            },
            autre => autre,
        })?;
    let arrondi = vat_xml::lire_arrondi(query.rounding.as_deref())?;
    let acknowledge_lines_not_counted = match query.acknowledge_lines_not_counted.as_deref() {
        None | Some("false") => false,
        Some("true") => true,
        Some(autre) => {
            return Err(AppError::Validation(format!(
                "acknowledgeLinesNotCounted : « {autre} » n'est pas une confirmation (true ou false)"
            )));
        }
    };
    let year = annee_du_chemin(&year)?;

    let span = tracing::info_span!(
        "report_export",
        report_type = "vat-form",
        format = "xml",
        byte_size = tracing::field::Empty,
        duration_ms = tracing::field::Empty
    );
    let _enter = span.enter();
    let start = std::time::Instant::now();

    let acces = ContexteAcces::depuis_api(&current_user);
    let fichier = vat_xml::xml_tva(
        &acces,
        &state.lecture(),
        &state.trace(),
        DemandeXml {
            year,
            period,
            type_de_depot,
            arrondi,
            acknowledge_lines_not_counted,
        },
    )
    .await?;
    mesurer(&span, start, fichier.xml.as_bytes());
    reponse_du_xml(&state.i18n, fichier)
}

/// Le nom du fichier XML (C-5b-18, C-5b-22) : bornes du fichier, suffixes
/// provisoire puis rectificatif, dans la langue de la comptabilité.
fn nom_du_xml(i18n: &I18nBundle, f: &XmlTva) -> (String, String) {
    let locale_bcp47 = crate::util::map_language_to_bcp47(&f.accounting_language);
    let locale = Locale::from(locale_bcp47);
    let (slug, bornes) = nom_du_fichier_aux_bornes(
        i18n,
        &locale,
        (f.du, f.au),
        f.provisoire,
        f.rectificatif,
        f.concordance,
    );
    (
        crate::routes::reports::build_filename(&slug, &f.company_name, bornes, "xml"),
        locale_bcp47.to_string(),
    )
}

/// La réponse du fichier XML : le corps nu, son type, sa disposition et le
/// compte rendu encodé en pourcent.
fn reponse_du_xml(i18n: &I18nBundle, f: XmlTva) -> Result<Response, AppError> {
    let en_tete = vat_xml::valeur_de_l_en_tete(&f.compte_rendu);
    reponse_du_xml_avec(i18n, f, en_tete)
}

/// [`reponse_du_xml`], la valeur de l'en-tête du compte rendu donnée (Story
/// 84-3a : le XML d'un décompte déposé y ajoute ses propres champs) ; même nom
/// de fichier, même type, même disposition.
pub(crate) fn reponse_du_xml_avec(
    i18n: &I18nBundle,
    f: XmlTva,
    en_tete: String,
) -> Result<Response, AppError> {
    let (nom, locale) = nom_du_xml(i18n, &f);
    let disposition = crate::util::build_content_disposition(&nom, &locale)?;
    let compte_rendu = HeaderValue::from_str(&en_tete)
        .map_err(|e| AppError::Internal(format!("en-tête du compte rendu : {e}")))?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, TYPE_DU_XML)
        .header(header::CONTENT_DISPOSITION, disposition)
        .header(NOM_EN_TETE_DU_COMPTE_RENDU, compte_rendu)
        .body(Body::from(f.xml))
        .map_err(|e| AppError::Internal(format!("response build: {e}")))
}

// ---------------------------------------------------------------------------
// Présentation de l'export (Story 83-2a) : fonctions pures
// ---------------------------------------------------------------------------

/// Une clé résolue dans la locale, les marques d'isolation de Fluent (U+2068,
/// U+2069) **retirées** : Helvetica ne les écrit pas (patron `errors::t_args`).
/// Une clé absente d'une locale retombe sur `fr-CH` (`kesh-i18n`).
fn texte(i18n: &I18nBundle, locale: &Locale, cle: &str, args: Option<&FluentArgs<'_>>) -> String {
    i18n.format(locale, cle, args)
        .replace(['\u{2068}', '\u{2069}'], "")
}

/// Le numéro TVA tel qu'imprimé : `CHE-xxx.xxx.xxx` s'il est un numéro IDE
/// valide, sinon tel qu'enregistré.
fn numero_affiche(numero: &str) -> String {
    CheNumber::new(numero).map_or_else(|_| numero.to_string(), |n| n.formatted())
}

/// Le slug du type et les bornes du nom de fichier (AC-2) : `vat-form-filename`
/// dans la langue de la comptabilité, bornes **calendaires** de la période
/// (C-2-5), suffixe `vat-form-filename-provisional` si la période est
/// provisoire (slugifiés par `build_filename`).
fn nom_du_fichier(
    i18n: &I18nBundle,
    locale: &Locale,
    period: &PeriodeDuFormulaire,
) -> (String, BornesDuFichier) {
    nom_du_fichier_aux_bornes(
        i18n,
        locale,
        (period.calendar_from, period.calendar_till),
        period.provisional,
        false,
        false,
    )
}

/// Le slug du type et les bornes d'un nom de fichier du décompte, **seule**
/// écriture du nom (Story 83-2a, AC-2 ; Story 83-5b, C-5b-22) : bornes données
/// (calendaires pour le PDF et le CSV, assujetties pour le XML, C-5b-18),
/// suffixe `vat-form-filename-provisional` si la période est provisoire, puis
/// `vat-xml-filename-corrective` pour un décompte rectificatif, ou
/// `vat-xml-filename-annual` pour une concordance annuelle (Story 84-5, AC-14).
fn nom_du_fichier_aux_bornes(
    i18n: &I18nBundle,
    locale: &Locale,
    (du, au): (NaiveDate, NaiveDate),
    provisoire: bool,
    rectificatif: bool,
    concordance: bool,
) -> (String, BornesDuFichier) {
    let slug = texte(i18n, locale, "vat-form-filename", None);
    let mut suffixes = Vec::new();
    if provisoire {
        suffixes.push(texte(i18n, locale, "vat-form-filename-provisional", None));
    }
    if rectificatif {
        suffixes.push(texte(i18n, locale, "vat-xml-filename-corrective", None));
    }
    if concordance {
        suffixes.push(texte(i18n, locale, "vat-xml-filename-annual", None));
    }
    (slug, BornesDuFichier { du, au, suffixes })
}

/// La clé du libellé d'un chiffre : `vat-codes-box-<n>` pour un chiffre d'un
/// code (`CHIFFRES_COUVERTS`), sinon `vat-form-box-<n>` (200, 289, 299, 399,
/// 479, 500, 510).
fn cle_du_chiffre(chiffre: u16) -> String {
    if CHIFFRES_COUVERTS.contains(&chiffre) {
        format!("vat-codes-box-{chiffre}")
    } else {
        format!("vat-form-box-{chiffre}")
    }
}

/// Le libellé d'une catégorie de taux : `vat-category-<c>`, ou la catégorie
/// elle-même pour une catégorie propre à la société (sans clé), jamais la clé
/// brute.
fn libelle_de_categorie(i18n: &I18nBundle, locale: &Locale, categorie: &str) -> String {
    let cle = format!("vat-category-{categorie}");
    let v = texte(i18n, locale, &cle, None);
    if v == cle { categorie.to_string() } else { v }
}

/// Le nom de la période (`vat-form-period-<périodicité en kebab>`).
fn nom_de_la_periode(i18n: &I18nBundle, locale: &Locale, period: &PeriodeDuFormulaire) -> String {
    let mut args = FluentArgs::new();
    args.set("number", period.number.to_string());
    args.set("year", period.year.to_string());
    let cle = format!(
        "vat-form-period-{}",
        period.periodicity.as_str().replace('_', "-")
    );
    texte(i18n, locale, &cle, Some(&args))
}

/// Story 86-5b (AC-18, C-5b-8, C-5b-15) — les clés qui dépendent de la méthode
/// de l'année : titre du PDF, en-têtes des colonnes du taux et de la base de la
/// section II, et, en méthode simple, libellés du 415 et du total 479 (`None` :
/// la clé de [`cle_du_chiffre`]). **Seule** correspondance méthode → clés du PDF,
/// par un `match` exhaustif sans bras par défaut ; les clés sont celles de
/// l'écran (`vatFormRateColumnLabels`, `vatFormBoxLabelFor`).
struct ClesDeLaMethode {
    titre: &'static str,
    colonne_taux: &'static str,
    colonne_base: &'static str,
    /// `(clé du 415, clé du 479)` d'une méthode simple.
    credit_d_impot: Option<(&'static str, &'static str)>,
}

fn cles_de_la_methode(methode: VatMethod) -> ClesDeLaMethode {
    const SIMPLE: Option<(&str, &str)> =
        Some(("vat-form-box-415-simple", "vat-form-box-479-simple"));
    match methode {
        VatMethod::Effective => ClesDeLaMethode {
            titre: "vat-form-pdf-title",
            colonne_taux: "vat-form-column-rate",
            colonne_base: "vat-form-column-base",
            credit_d_impot: None,
        },
        VatMethod::NetTaxRate => ClesDeLaMethode {
            titre: "vat-form-pdf-title-net-tax-rate",
            colonne_taux: "vat-form-column-net-rate",
            colonne_base: "vat-form-column-turnover-gross",
            credit_d_impot: SIMPLE,
        },
        VatMethod::FlatRate => ClesDeLaMethode {
            titre: "vat-form-pdf-title-flat-rate",
            colonne_taux: "vat-form-column-flat-rate",
            colonne_base: "vat-form-column-turnover-gross",
            credit_d_impot: SIMPLE,
        },
    }
}

/// Story 86-9 (revue Pt2p2, L1) — la clé « ce qu'est la ligne », la même que l'écran
/// (`line-not-served.ts`) ; une raison absente rend le texte général.
fn cle_de_la_ligne_non_comptee(w: &AvertissementFormulaire) -> &'static str {
    use RaisonLigneNonServie as R;
    let contre_passee = w.origin == Some(OrigineLigneNonServie::Reversal);
    match w.reason {
        None => "vat-form-line-not-served-detail",
        Some(R::SaleWithoutActivity) => match w.variant {
            Some(VarianteVenteNonServie::Option) => "vat-form-line-not-served-what-sale-option",
            Some(VarianteVenteNonServie::Reduction) => {
                "vat-form-line-not-served-what-sale-reduction"
            }
            Some(VarianteVenteNonServie::Taxable) | None => {
                "vat-form-line-not-served-what-sale-without-activity"
            }
        },
        Some(R::ActivityCodeNotValidForMethod) => {
            "vat-form-line-not-served-what-activity-code-not-valid"
        }
        Some(R::ActivityCodeInEffective) => {
            "vat-form-line-not-served-what-activity-code-in-effective"
        }
        Some(R::SaleTaxLine) if contre_passee => {
            "vat-form-line-not-served-what-sale-tax-line-reversal"
        }
        Some(R::SaleTaxLine) => "vat-form-line-not-served-what-sale-tax-line",
        Some(R::InputTaxLine) if contre_passee => {
            "vat-form-line-not-served-what-input-tax-line-reversal"
        }
        Some(R::InputTaxLine) => "vat-form-line-not-served-what-input-tax-line",
        Some(R::CorrectionNotCounted) => "vat-form-line-not-served-what-correction",
    }
}

/// Le texte d'une ligne non comptée au PDF : ce qu'elle est, puis ce que son omission
/// fait au chiffre d'affaires déclaré (une vente seulement). En méthode effective, où il
/// se déclare hors taxe, la phrase dit que le montant est TVA comprise.
fn texte_de_la_ligne_non_comptee(
    i18n: &I18nBundle,
    locale: &Locale,
    methode: VatMethod,
    w: &AvertissementFormulaire,
) -> String {
    let attendue = w.expected.as_deref().unwrap_or(methode.as_str());
    let mut args = FluentArgs::new();
    args.set(
        "expected",
        texte(
            i18n,
            locale,
            &format!("vat-method-{}", attendue.replace('_', "-")),
            None,
        ),
    );
    let quoi = texte(i18n, locale, cle_de_la_ligne_non_comptee(w), Some(&args));
    let Some(ecart) = w.turnover_gap else {
        return quoi;
    };
    let cle = match (ecart.is_sign_negative(), methode) {
        (false, VatMethod::Effective) => "vat-form-line-not-served-turnover-too-low-gross",
        (false, _) => "vat-form-line-not-served-turnover-too-low",
        (true, VatMethod::Effective) => "vat-form-line-not-served-turnover-not-reduced-gross",
        (true, _) => "vat-form-line-not-served-turnover-not-reduced",
    };
    format!(
        "{quoi} {}",
        phrase_du_montant(i18n, locale, cle, ecart.abs())
    )
}

fn phrase_du_montant(i18n: &I18nBundle, locale: &Locale, cle: &str, montant: Decimal) -> String {
    let mut args = FluentArgs::new();
    args.set("amount", format_swiss_amount(montant));
    texte(i18n, locale, cle, Some(&args))
}

/// Les totaux des lignes non comptées : ce qui manque au chiffre d'affaires déclaré, et ce
/// dont il n'est pas réduit, sans les compenser ; une somme nulle ne se dit pas. En
/// méthode effective, des ventes TVA comprise, comme la phrase par ligne (revue Pt2p3, L2).
fn totaux_des_lignes_non_comptees(
    i18n: &I18nBundle,
    locale: &Locale,
    form: &FormulaireTva,
) -> Vec<String> {
    let o = OmissionDuChiffreDAffaires::des_ecarts(form.warnings.iter().map(|w| w.turnover_gap));
    let (trop_bas, non_reduit) = if form.method == VatMethod::Effective {
        (
            "vat-form-line-not-served-total-too-low-gross",
            "vat-form-line-not-served-total-not-reduced-gross",
        )
    } else {
        (
            "vat-form-line-not-served-total-too-low",
            "vat-form-line-not-served-total-not-reduced",
        )
    };
    [
        (trop_bas, o.turnover_too_low),
        (non_reduit, o.turnover_not_reduced),
    ]
    .into_iter()
    .filter(|(_, m)| !m.is_zero())
    .map(|(cle, m)| phrase_du_montant(i18n, locale, cle, m))
    .collect()
}

/// Les libellés du PDF, résolus dans la langue de la comptabilité **à partir
/// du formulaire rendu** (AC-5) : un par chiffre présent (plus 399 et 479), par
/// ligne par taux (même rang), par ligne par activité (même rang, Story 86-5b),
/// par code d'avertissement présent, plus les libellés fixes ; titre, en-têtes
/// et libellés du 415 et du 479 selon la méthode ([`cles_de_la_methode`]).
fn libelles_du_pdf(i18n: &I18nBundle, locale: &Locale, form: &FormulaireTva) -> VatFormPdfLabels {
    let t = |cle: &str| texte(i18n, locale, cle, None);
    let cles = cles_de_la_methode(form.method);
    let mut boxes: BTreeMap<u16, String> = form
        .figures
        .iter()
        .map(|f| (f.chiffre, t(&cle_du_chiffre(f.chiffre))))
        .collect();
    for total in [CHIFFRE_TOTAL_IMPOT_DU, CHIFFRE_TOTAL_IMPOT_PREALABLE] {
        boxes.insert(total, t(&cle_du_chiffre(total)));
    }
    if let Some((cle_415, cle_479)) = cles.credit_d_impot {
        if boxes.contains_key(&CHIFFRE_CORRECTION_PREALABLE) {
            boxes.insert(CHIFFRE_CORRECTION_PREALABLE, t(cle_415));
        }
        boxes.insert(CHIFFRE_TOTAL_IMPOT_PREALABLE, t(cle_479));
    }
    let activities = form
        .supplies_per_activity
        .iter()
        .flatten()
        .map(|a| {
            let mut args = FluentArgs::new();
            args.set("number", a.activity_number.clone());
            args.set("label", a.label.clone());
            texte(i18n, locale, "vat-form-activity-line", Some(&args))
        })
        .collect();
    let par_categorie = |cle: &str, categorie: &str| {
        let mut args = FluentArgs::new();
        args.set("category", libelle_de_categorie(i18n, locale, categorie));
        texte(i18n, locale, cle, Some(&args))
    };
    let bloquants = form.warnings.iter().filter(|w| w.blocking).count();
    let mut args = FluentArgs::new();
    args.set("blocking", bloquants.to_string());
    args.set("other", (form.warnings.len() - bloquants).to_string());
    let warnings: BTreeMap<CodeAvertissementFormulaire, String> = CodeAvertissementFormulaire::ALL
        .into_iter()
        .filter(|c| form.warnings.iter().any(|w| w.code == *c))
        .map(|c| (c, t(&cle_du_titre_d_avertissement(c.as_str()))))
        .collect();
    VatFormPdfLabels {
        title: t(cles.titre),
        period_name: nom_de_la_periode(i18n, locale, &form.period),
        uid: t("vat-form-uid"),
        established_on: t("vat-form-established-on"),
        provisional: t("vat-form-provisional"),
        warnings_count: texte(i18n, locale, "vat-form-warnings-count", Some(&args)),
        not_fileable: t("vat-form-pdf-not-fileable"),
        section_turnover: t("vat-form-section-turnover"),
        section_tax: t("vat-form-section-tax"),
        section_other: t("vat-form-section-other"),
        column_box: t("vat-form-column-box"),
        column_rate: t(cles.colonne_taux),
        column_base: t(cles.colonne_base),
        column_tax: t("vat-form-column-tax"),
        column_amount: t("vat-form-column-amount"),
        boxes,
        supplies: form
            .supplies_per_rate
            .iter()
            .map(|l| par_categorie("vat-form-supply-rate", &l.category))
            .collect(),
        acquisitions: form
            .acquisitions
            .iter()
            .map(|l| par_categorie("vat-form-acquisition-rate", &l.category))
            .collect(),
        activities,
        acquisition_total: t("vat-form-acquisition-total"),
        acquisition_mixed_rates: t("vat-form-acquisition-mixed-rates"),
        payable_rounded: t("vat-form-payable-rounded"),
        warnings,
        not_counted_title: t("vat-form-pdf-lines-not-counted"),
        not_counted: lignes_non_comptees(form)
            .map(|w| texte_de_la_ligne_non_comptee(i18n, locale, form.method, w))
            .collect(),
        not_counted_totals: totaux_des_lignes_non_comptees(i18n, locale, form),
        // Story 83-3b (AC-10) — les mêmes clés que l'écran (C-2-13).
        // Story 86-5b (passes P3, P4) : en méthode simple, la section ne parle pas d'impôt préalable ;
        // son titre est court, la ligne du 415 qui suit portant l'intitulé du formulaire TDFN.
        corrections_title: t(if cles.credit_d_impot.is_some() {
            "vat-form-corrections-title-simple"
        } else {
            "vat-form-corrections-title"
        }),
        column_entry: t("vat-form-column-entry"),
        non_deductible_title: t("vat-form-non-deductible-title"),
        non_deductible_note: t("vat-form-non-deductible-note"),
        non_deductible_pct: t("vat-form-non-deductible-column-pct"),
        non_deductible_base: t("vat-form-non-deductible-column-base"),
        expected_tax: t("vat-form-non-deductible-column-expected-tax"),
        expected_deductible: t("vat-form-non-deductible-column-expected-deductible"),
        expected_non_deductible: t("vat-form-non-deductible-column-expected-non-deductible"),
        deducted_tax: t("vat-form-non-deductible-column-deducted-tax"),
        unknown_rate: t("vat-form-non-deductible-unknown-rate"),
        rate_language: crate::helpers::langue_taux(*locale),
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use kesh_core::accounting::vat_chiffres::{
        CHIFFRE_ACQUISITION_2024 as ACQUISITION, CHIFFRE_VENTE_NORMAL_2024 as VENTE_NORMAL,
        CHIFFRE_VENTE_REDUIT_2024 as VENTE_REDUIT,
    };
    use kesh_core::accounting::vat_codes::VatCodeKind;
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_form::{
        AvertissementFormulaire, CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_DEGREVEMENT_ULTERIEUR,
        CHIFFRE_PREALABLE_CHARGES, CHIFFRES_DU_FORMULAIRE, CorrectionDuFormulaire, LigneParTaux,
        MontantDuChiffre, PartNonDeductible, TotauxDuFormulaire,
    };
    use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};

    use super::*;
    use crate::routes::reports::build_filename;

    const LOCALES: [&str; 4] = ["fr-CH", "de-CH", "it-CH", "en-CH"];

    fn bundle() -> I18nBundle {
        I18nBundle::load(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales"),
        )
        .expect("catalogues")
    }

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    fn periode(provisional: bool, periodicity: VatPeriodicity) -> PeriodeDuFormulaire {
        PeriodeDuFormulaire {
            year: 2025,
            number: 2,
            periodicity,
            calendar_from: d(2025, 4, 1),
            calendar_till: d(2025, 6, 30),
            from: Some(d(2025, 4, 15)),
            till: Some(d(2025, 6, 30)),
            provisional,
        }
    }

    fn ligne(chiffre: u16, category: &str, rate: Decimal) -> LigneParTaux {
        LigneParTaux {
            chiffre,
            category: category.into(),
            rate,
            base: Decimal::ONE_HUNDRED,
            tax: rate,
        }
    }

    /// Tous les chiffres, deux taux par section, une catégorie propre à la
    /// société, un avertissement de chaque code, période provisoire.
    fn formulaire_complet() -> FormulaireTva {
        FormulaireTva {
            period: periode(true, VatPeriodicity::Quarterly),
            method: VatMethod::Effective,
            consideration: VatConsideration::Agreed,
            round_payable_to_5ct: true,
            figures: CHIFFRES_DU_FORMULAIRE
                .iter()
                .map(|c| MontantDuChiffre {
                    chiffre: *c,
                    amount: Decimal::ZERO,
                })
                .collect(),
            supplies_per_rate: vec![
                ligne(VENTE_NORMAL, "normal", Decimal::new(810, 2)),
                ligne(VENTE_REDUIT, "reduced", Decimal::new(260, 2)),
                ligne(VENTE_NORMAL, "maison", Decimal::new(500, 2)),
            ],
            supplies_per_activity: None,
            acquisitions: vec![
                ligne(ACQUISITION, "normal", Decimal::new(810, 2)),
                ligne(ACQUISITION, "special", Decimal::new(380, 2)),
            ],
            totals: TotauxDuFormulaire {
                tax_due: Decimal::ZERO,
                input_tax: Decimal::ZERO,
                payable: Decimal::ZERO,
                payable_rounded: Decimal::ZERO,
                acquisition_base: Decimal::ZERO,
                acquisition_tax: Decimal::ZERO,
            },
            lines: Vec::new(),
            warnings: CodeAvertissementFormulaire::ALL
                .iter()
                .map(|c| AvertissementFormulaire::nouveau(*c))
                .collect(),
            corrections: corrections_de_test(),
            non_deductible: parts_non_deductibles_de_test(),
        }
    }

    /// Story 83-3b (AC-10) — deux corrections (dont un motif long, à saut de
    /// ligne), pour que les libellés neufs du PDF passent les contrôles cp1252.
    fn corrections_de_test() -> Vec<CorrectionDuFormulaire> {
        [
            (CHIFFRE_DEGREVEMENT_ULTERIEUR, "Dégrèvement ultérieur"),
            (
                CHIFFRE_CORRECTION_PREALABLE,
                "Part privée du véhicule d’entreprise, usage mixte\nselon le carnet de bord de l’exercice",
            ),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (chiffre, reason))| CorrectionDuFormulaire {
            chiffre,
            entry_id: 10 + i as i64,
            entry_number: 1234 + i as i64,
            entry_date: d(2025, 5, 12),
            vat_code_id: 3,
            vat_code: "COR".into(),
            reason: reason.into(),
            amount: Decimal::new(-123_456, 2),
        })
        .collect()
    }

    /// Story 83-3b (AC-10) — une part non déductible à taux connu, une à taux
    /// inconnu (attendus `null`).
    fn parts_non_deductibles_de_test() -> Vec<PartNonDeductible> {
        [Some(Decimal::new(810, 2)), None]
            .into_iter()
            .map(|rate| PartNonDeductible {
                vat_code_id: 5,
                vat_code: "IPM50".into(),
                kind: VatCodeKind::Purchase,
                chiffre: Some(CHIFFRE_PREALABLE_CHARGES),
                category: Some("normal".into()),
                rate,
                deductible_pct: Decimal::new(50, 0),
                base: Decimal::new(123_456_789, 2),
                expected_tax: rate.map(|_| Decimal::new(9_999_999, 2)),
                expected_deductible: rate.map(|_| Decimal::new(4_999_999, 2)),
                expected_non_deductible: rate.map(|_| Decimal::new(5_000_000, 2)),
                deducted_tax: Decimal::new(9_876_543, 2),
            })
            .collect()
    }

    /// Tous les textes des libellés.
    fn textes(l: &VatFormPdfLabels) -> Vec<String> {
        let mut v = vec![
            l.title.clone(),
            l.period_name.clone(),
            l.uid.clone(),
            l.established_on.clone(),
            l.provisional.clone(),
            l.warnings_count.clone(),
            l.not_fileable.clone(),
            l.section_turnover.clone(),
            l.section_tax.clone(),
            l.section_other.clone(),
            l.column_box.clone(),
            l.column_rate.clone(),
            l.column_base.clone(),
            l.column_tax.clone(),
            l.column_amount.clone(),
            l.acquisition_total.clone(),
            l.acquisition_mixed_rates.clone(),
            l.payable_rounded.clone(),
            l.not_counted_title.clone(),
            l.corrections_title.clone(),
            l.column_entry.clone(),
            l.non_deductible_title.clone(),
            l.non_deductible_note.clone(),
            l.non_deductible_pct.clone(),
            l.non_deductible_base.clone(),
            l.expected_tax.clone(),
            l.expected_deductible.clone(),
            l.expected_non_deductible.clone(),
            l.deducted_tax.clone(),
            l.unknown_rate.clone(),
        ];
        v.extend(l.boxes.values().cloned());
        v.extend(l.supplies.iter().cloned());
        v.extend(l.activities.iter().cloned());
        v.extend(l.acquisitions.iter().cloned());
        v.extend(l.warnings.values().cloned());
        v
    }

    /// AC-5 (a, b) — dans les quatre locales, chaque libellé du PDF (et ceux de
    /// l'en-tête et du nom de fichier) est résolu (jamais la clé brute), tient en
    /// cp1252 et ne porte aucune marque d'isolation ; les nombres des variables
    /// sont écrits.
    #[test]
    fn les_libelles_des_quatre_locales_tiennent_en_cp1252() {
        let i18n = bundle();
        let mut fautes = Vec::new();
        for code in LOCALES {
            let locale = Locale::from(code);
            let form = formulaire_complet();
            let l = libelles_du_pdf(&i18n, &locale, &form);
            assert_eq!(l.boxes.len(), CHIFFRES_DU_FORMULAIRE.len() + 2);
            assert_eq!(l.warnings.len(), CodeAvertissementFormulaire::ALL.len());
            assert_eq!(l.supplies.len(), 3);
            assert_eq!(l.acquisitions.len(), 2);
            let mut tous = textes(&l);
            for p in VatPeriodicity::ALL {
                tous.push(nom_de_la_periode(&i18n, &locale, &periode(true, p)));
            }
            tous.push(texte(&i18n, &locale, "vat-form-period-label", None));
            let (slug, bornes) = nom_du_fichier(&i18n, &locale, &form.period);
            tous.push(slug);
            tous.extend(bornes.suffixes);
            for t in &tous {
                // Une clé non résolue se rend telle quelle (`vat-form-…`) ; le slug
                // anglais `vat-settlement` est, lui, une valeur.
                let cle_brute = ["vat-form-", "vat-codes-", "vat-category-"]
                    .iter()
                    .any(|p| t.starts_with(p));
                if t.is_empty() || cle_brute {
                    fautes.push(format!("{code} : libellé non résolu « {t} »"));
                }
                for c in t.chars().filter(|c| !kesh_report::est_cp1252(*c)) {
                    fautes.push(format!("{code} : « {t} » porte U+{:04X}", c as u32));
                }
            }
            assert!(
                // Six bloquants depuis la Story 86-5a1 (deux codes neufs).
                l.warnings_count.contains(&format!("{}", 6)),
                "{code} : {}",
                l.warnings_count
            );
            assert!(l.period_name.contains("2025") && l.period_name.contains('2'));
            // La catégorie propre à la société : son nom, jamais la clé.
            assert!(
                l.supplies[2].contains("maison"),
                "{code} : {}",
                l.supplies[2]
            );
        }
        assert!(fautes.is_empty(), "{fautes:#?}");
    }

    /// AC-2 — le nom du fichier : bornes calendaires, slug traduit, suffixe
    /// « provisoire » traduit et slugifié.
    #[test]
    fn le_nom_du_fichier() {
        let i18n = bundle();
        let nom = |code: &str, provisoire: bool, ext: &str| {
            let (slug, bornes) = nom_du_fichier(
                &i18n,
                &Locale::from(code),
                &periode(provisoire, VatPeriodicity::Quarterly),
            );
            build_filename(&slug, "Société Fictive SA", bornes, ext)
        };
        assert_eq!(
            nom("fr-CH", false, "pdf"),
            "kesh-decompte-tva-societe-fictive-sa-2025-04-01_2025-06-30.pdf"
        );
        assert_eq!(
            nom("fr-CH", true, "pdf"),
            "kesh-decompte-tva-societe-fictive-sa-2025-04-01_2025-06-30-provisoire.pdf"
        );
        assert_eq!(
            nom("de-CH", true, "csv"),
            "kesh-mwst-abrechnung-societe-fictive-sa-2025-04-01_2025-06-30-provisorisch.csv"
        );
        assert!(nom("en-CH", false, "csv").starts_with("kesh-vat-settlement-"));
        assert!(nom("it-CH", true, "csv").contains("rendiconto-iva"));
        assert!(nom("it-CH", true, "csv").ends_with("-provvisorio.csv"));
    }

    /// Story 83-3b (AC-10, C-3b-6) — avec les **vrais** libellés des quatre
    /// locales, le PDF d'un formulaire à corrections et à part non déductible
    /// (dont une entrée à taux inconnu) porte ses deux sections, et, sur chaque
    /// ligne qui finit par un montant, le texte du libellé finit avant
    /// l'abscisse du montant (abscisses relues par `poses`, largeurs par
    /// `kesh_qrbill::largeur_mm`, corps du texte du PDF : 10 pt).
    ///
    /// Périmètre exact (revue de code P1, L3) : toute pose est mesurée en police
    /// **maigre**, ce qui est juste pour les lignes à montant des sections de
    /// 83-3b (maigres) et n'est qu'une approximation, plus étroite que le gras,
    /// pour les lignes de totaux de 83-2a ; une ligne par taux n'est comparée
    /// qu'à son dernier montant, non à la colonne du taux.
    #[test]
    fn les_vrais_libelles_des_quatre_locales_tiennent_avant_les_montants() {
        use kesh_report::PdfContext;
        use kesh_report::texte_pdf::{TextePose, poses};
        const CORPS_PT: f32 = 10.0;
        // L'extracteur décode en Latin-1 : les octets 0x80 à 0x9F de WinAnsi s'y lisent en
        // caractères de contrôle, que `largeur_mm` compterait zéro. On les rend à cp1252.
        const C1: [char; 32] = [
            '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž',
            '\u{8F}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ',
            '\u{9D}', 'ž', 'Ÿ',
        ];
        let en_cp1252 = |t: &str| -> String {
            t.chars()
                .map(|c| match c as u32 {
                    0x80..=0x9F => C1[(c as u32 - 0x80) as usize],
                    _ => c,
                })
                .collect()
        };
        let est_montant = |t: &str| {
            let t = t.strip_prefix('-').unwrap_or(t);
            t.split_once('.').is_some_and(|(e, f)| {
                f.len() == 2
                    && f.chars().all(|c| c.is_ascii_digit())
                    && !e.is_empty()
                    && e.chars().all(|c| c.is_ascii_digit() || c == '\'')
            })
        };
        let i18n = bundle();
        let mut fautes = Vec::new();
        for code in LOCALES {
            let locale = Locale::from(code);
            let form = formulaire_complet();
            let l = libelles_du_pdf(&i18n, &locale, &form);
            let pdf = render_vat_form_pdf(
                &form,
                &PdfContext::fr_ch_default("Societe Test"),
                &VatFormPdfEntete {
                    vat_number: None,
                    established_on: d(2025, 7, 10),
                },
                &l,
            )
            .expect("rendu");
            let p = poses(&pdf);
            // L'extracteur décode en Latin-1 (l'apostrophe WinAnsi `0x92` s'y lit
            // `\u{92}`) : la comparaison porte sur les seules lettres et chiffres ASCII.
            let ascii =
                |t: &str| -> String { t.chars().filter(char::is_ascii_alphanumeric).collect() };
            let textes: Vec<String> = p.iter().map(|x| ascii(&x.texte)).collect();
            for attendu in [&l.corrections_title, &l.non_deductible_title] {
                assert!(
                    textes.iter().any(|t| t.contains(&ascii(attendu))),
                    "{code} : {attendu} absent"
                );
            }
            // Les lignes : poses consécutives de même ordonnée.
            let mut groupes: Vec<Vec<&TextePose>> = Vec::new();
            for x in &p {
                match groupes.last_mut() {
                    Some(g) if (g[0].y_pt - x.y_pt).abs() < 0.01 => g.push(x),
                    _ => groupes.push(vec![x]),
                }
            }
            let mut vues = 0;
            for g in &groupes {
                let Some(dernier) = g.last() else { continue };
                if g.len() < 2 || !est_montant(&dernier.texte) {
                    continue;
                }
                vues += 1;
                for x in &g[..g.len() - 1] {
                    if est_montant(&x.texte) {
                        continue;
                    }
                    let fin = x.x_pt
                        + kesh_qrbill::largeur_mm(&en_cp1252(&x.texte), CORPS_PT, false) * 72.0
                            / 25.4;
                    if fin >= dernier.x_pt {
                        fautes.push(format!(
                            "{code} : « {} » déborde sur « {} »",
                            x.texte, dernier.texte
                        ));
                    }
                }
            }
            assert!(vues > 20, "{code} : {vues} lignes à montant relues");
        }
        assert!(fautes.is_empty(), "{fautes:#?}");
    }

    #[test]
    fn le_numero_affiche() {
        assert_eq!(numero_affiche("CHE109322551"), "CHE-109.322.551");
        assert_eq!(numero_affiche("XYZ"), "XYZ");
    }

    // -----------------------------------------------------------------------
    // Story 83-5b — le nom du fichier XML et l'en-tête du compte rendu
    // -----------------------------------------------------------------------

    use crate::services::vat_xml::{
        BORNE_DES_EN_TETES, BORNE_EN_TETE_DU_COMPTE_RENDU, CodeKesh, CompteRendu, ConstatRendu,
        rendre_finding,
    };
    use kesh_vat::{Finding, FindingCode};

    fn xml_tva(
        langue: &str,
        provisoire: bool,
        rectificatif: bool,
        compte_rendu: CompteRendu,
    ) -> XmlTva {
        XmlTva {
            xml: String::new(),
            company_name: "Société Fictive SA".into(),
            accounting_language: langue.into(),
            du: d(2025, 4, 15),
            au: d(2025, 6, 30),
            provisoire,
            rectificatif,
            concordance: false,
            compte_rendu,
        }
    }

    fn compte_rendu_vide() -> CompteRendu {
        CompteRendu {
            submission_type: 1,
            rounding: "cent",
            payable_tax: "0.00".into(),
            ledger_payable: "0.00".into(),
            warnings: Vec::new(),
            notices: Vec::new(),
            form_warnings: BTreeMap::new(),
        }
    }

    /// C-5b-18, C-5b-22 — bornes du fichier, suffixes provisoire puis
    /// rectificatif, traduits et slugifiés, dans la langue de la comptabilité.
    #[test]
    fn le_nom_du_fichier_xml() {
        let i18n = bundle();
        let nom = |langue, p, r| nom_du_xml(&i18n, &xml_tva(langue, p, r, compte_rendu_vide())).0;
        assert_eq!(
            nom("FR", false, false),
            "kesh-decompte-tva-societe-fictive-sa-2025-04-15_2025-06-30.xml"
        );
        assert_eq!(
            nom("FR", true, true),
            "kesh-decompte-tva-societe-fictive-sa-2025-04-15_2025-06-30-provisoire-rectificatif.xml"
        );
        assert!(nom("DE", false, true).ends_with("-berichtigung.xml"));
        assert!(nom("IT", true, true).ends_with("-provvisorio-rettificativo.xml"));
        assert!(nom("EN", false, true).ends_with("-corrective.xml"));
        assert_eq!(
            nom_du_xml(&i18n, &xml_tva("DE", false, false, compte_rendu_vide())).1,
            "de-CH"
        );
    }

    fn constat(code: FindingCode, message: &str, params: &[(&'static str, &str)]) -> Finding {
        Finding {
            code,
            message: message.into(),
            params: params.iter().map(|(n, v)| (*n, (*v).to_string())).collect(),
        }
    }

    /// Le compte rendu du pire cas, ses messages traduits dans `locale` :
    /// tous les avertissements de la crate et de Kesh réunis (deux TVA-0003),
    /// la remarque, `formWarnings` à tous les codes du formulaire.
    fn pire_cas(i18n: &I18nBundle, locale: &str) -> CompteRendu {
        let loc = Locale::from(locale);
        let traduire = |cle: &str, args: &FluentArgs<'_>| {
            let s = texte(i18n, &loc, cle, Some(args));
            (s != cle).then_some(s)
        };
        let montant = "-99999999999999.99";
        let crate_ = [
            constat(
                FindingCode::Tva0003,
                "x",
                &[
                    ("rule", "month_bounds"),
                    ("from", "2025-04-15"),
                    ("till", "2025-06-30"),
                ],
            ),
            constat(
                FindingCode::Tva0003,
                "x",
                &[
                    ("rule", "duration"),
                    ("method", "effective"),
                    ("from", "2025-04-15"),
                    ("till", "2025-06-30"),
                    ("months", "3"),
                    ("allowed", "1, 3, 12"),
                ],
            ),
            constat(
                FindingCode::Portal383MixedRates,
                "x",
                &[
                    ("rates", "2.6 %, 3.8 %, 8.1 %"),
                    ("rate", "8.1"),
                    ("turnover", montant),
                    ("difference", "-0.004999"),
                ],
            ),
        ];
        let mut warnings: Vec<ConstatRendu> = crate_
            .iter()
            .map(|f| rendre_finding(f, &traduire))
            .collect();
        for code in CodeKesh::ALL {
            if matches!(
                code,
                CodeKesh::PayableDiffersFromLedger | CodeKesh::PeriodProvisional
            ) {
                let params: Vec<(&'static str, String)> = code
                    .params()
                    .iter()
                    .map(|p| (*p, montant.to_string()))
                    .collect();
                let cle = crate::services::vat_xml::cle_de_kesh(code);
                let mut args = FluentArgs::new();
                for (n, v) in &params {
                    args.set(*n, v.clone());
                }
                warnings.push(ConstatRendu {
                    code: code.as_str().into(),
                    message: traduire(&cle, &args),
                    params: params
                        .iter()
                        .map(|(n, v)| ((*n).to_string(), v.clone()))
                        .collect(),
                });
            }
        }
        let notice = constat(
            FindingCode::Portal500510FalseDifference,
            kesh_vat::checks::PORTAL_500_510_NOTICE,
            &[],
        );
        CompteRendu {
            submission_type: 2,
            rounding: "fiveCents",
            payable_tax: montant.into(),
            ledger_payable: montant.into(),
            warnings,
            notices: vec![rendre_finding(&notice, &traduire)],
            form_warnings: CodeAvertissementFormulaire::ALL
                .iter()
                .map(|c| (c.as_str().to_string(), 9999))
                .collect(),
        }
    }

    /// C-5b-20 — le pire cas, dans chacune des quatre locales : la valeur encodée
    /// tient en 3 072 octets, **messages compris** ; tous les en-têtes de la
    /// réponse (type, disposition au nom le plus long, longueur, compte rendu)
    /// en 4 096.
    #[test]
    fn le_compte_rendu_du_pire_cas_tient_dans_ses_bornes() {
        let i18n = bundle();
        let mut plus_long = 0;
        for (locale, langue) in [
            ("fr-CH", "FR"),
            ("de-CH", "DE"),
            ("it-CH", "IT"),
            ("en-CH", "EN"),
        ] {
            let cr = pire_cas(&i18n, locale);
            assert!(
                cr.warnings
                    .iter()
                    .all(|w| w.message.as_ref().is_some_and(|m| !m.is_empty()))
            );
            let valeur = crate::services::vat_xml::valeur_de_l_en_tete(&cr);
            let json: serde_json::Value = serde_json::from_str(
                &crate::services::vat_xml::decoder_en_pourcent(&valeur).unwrap(),
            )
            .unwrap();
            assert!(
                json["warnings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|w| w.get("message").is_some()),
                "{locale} : le pire cas ne doit pas perdre ses messages ({} octets)",
                valeur.len()
            );
            assert!(
                valeur.len() <= BORNE_EN_TETE_DU_COMPTE_RENDU,
                "{locale} : {} octets",
                valeur.len()
            );
            let mut f = xml_tva(langue, true, true, cr);
            // Le nom de société le plus long : le slug du nom de société est borné à
            // 20 caractères (revue P1, L3).
            f.company_name = "Société Fictive Anonyme Suisse Romande Holding SA".into();
            let reponse = reponse_du_xml(&i18n, f).unwrap();
            let mut total = 0;
            for (nom, v) in reponse.headers() {
                total += nom.as_str().len() + v.len() + 4;
            }
            // `Content-Length` et `Date`, que le serveur ajoute : le corps est au plus de
            // quelques dizaines de kilo-octets (sept chiffres comptés) ; la date, de
            // la forme `Sun, 06 Nov 1994 08:49:37 GMT`, fait 29 octets.
            total += "content-length".len() + 7 + 4;
            total += "date".len() + "Sun, 06 Nov 1994 08:49:37 GMT".len() + 4;
            assert!(
                total <= BORNE_DES_EN_TETES,
                "{locale} : en-têtes de {total} octets"
            );
            plus_long = plus_long.max(valeur.len());
        }
        assert!(
            plus_long > 1000,
            "montage : un pire cas réel ({plus_long} octets)"
        );
    }

    /// Story 86-5b — un formulaire TDFN de test : la liste simple des chiffres,
    /// deux activités (une sans taux net), ni ligne par taux de vente.
    fn formulaire_simple(method: VatMethod) -> FormulaireTva {
        use kesh_core::accounting::vat_form::{
            CHIFFRE_PAR_ACTIVITE, CHIFFRES_DU_FORMULAIRE_SIMPLE, LigneParActivite,
        };
        let mut f = formulaire_complet();
        f.method = method;
        f.figures = CHIFFRES_DU_FORMULAIRE_SIMPLE
            .iter()
            .map(|c| MontantDuChiffre {
                chiffre: *c,
                amount: Decimal::ZERO,
            })
            .collect();
        f.supplies_per_rate = Vec::new();
        f.supplies_per_activity = Some(
            [
                ("12345", "Conseil d’entreprise", Some(Decimal::new(620, 2))),
                ("20000", "Vente", None),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (n, label, rate))| LigneParActivite {
                chiffre: CHIFFRE_PAR_ACTIVITE,
                activity_id: 1 + i as i64,
                activity_number: n.into(),
                label: label.into(),
                rate,
                own_rate: rate.map(|_| true),
                base: Decimal::ONE_HUNDRED,
                tax: rate,
            })
            .collect(),
        );
        f
    }

    /// Story 86-5b (AC-18, M10, M15) — un seul `match` sur la méthode : titre et
    /// en-têtes de chaque méthode dans les quatre locales, distincts d'une
    /// méthode à l'autre (le taux forfaitaire ne se lit jamais « Taux net ») ;
    /// en méthode simple, le 415 et le 479 sous leurs libellés simples ; les
    /// libellés d'activité au même rang, par la clé de l'écran.
    #[test]
    fn titre_en_tetes_et_credit_d_impot_par_methode() {
        let i18n = bundle();
        for code in LOCALES {
            let locale = Locale::from(code);
            let t = |cle: &str| texte(&i18n, &locale, cle, None);
            let eff = libelles_du_pdf(&i18n, &locale, &formulaire_complet());
            let net = libelles_du_pdf(&i18n, &locale, &formulaire_simple(VatMethod::NetTaxRate));
            let fl = libelles_du_pdf(&i18n, &locale, &formulaire_simple(VatMethod::FlatRate));
            assert_eq!(eff.title, t("vat-form-pdf-title"));
            assert_eq!(net.title, t("vat-form-pdf-title-net-tax-rate"));
            assert_eq!(fl.title, t("vat-form-pdf-title-flat-rate"));
            assert_eq!(
                (eff.column_rate.as_str(), eff.column_base.as_str()),
                (
                    t("vat-form-column-rate").as_str(),
                    t("vat-form-column-base").as_str()
                )
            );
            assert_eq!(net.column_rate, t("vat-form-column-net-rate"));
            assert_eq!(fl.column_rate, t("vat-form-column-flat-rate"));
            assert_eq!(net.column_base, t("vat-form-column-turnover-gross"));
            assert_eq!(fl.column_base, net.column_base);
            for (a, b) in [(&eff, &net), (&eff, &fl), (&net, &fl)] {
                assert_ne!(a.title, b.title, "{code}");
                assert_ne!(a.column_rate, b.column_rate, "{code}");
            }
            assert_ne!(eff.column_base, net.column_base, "{code}");
            for simple in [&net, &fl] {
                assert_eq!(
                    simple.boxes[&CHIFFRE_CORRECTION_PREALABLE],
                    t("vat-form-box-415-simple")
                );
                assert_eq!(
                    simple.boxes[&CHIFFRE_TOTAL_IMPOT_PREALABLE],
                    t("vat-form-box-479-simple")
                );
                // Passes P3 et P4 : la section des corrections a un titre court, sans impôt préalable
                // ni répétition de l'intitulé du 415 TDFN qu'imprime la ligne suivante.
                assert_eq!(
                    simple.corrections_title,
                    t("vat-form-corrections-title-simple")
                );
                assert_ne!(simple.corrections_title, t("vat-form-corrections-title"));
                assert_ne!(simple.corrections_title, t("vat-form-box-415-simple"));
                assert_eq!(simple.activities.len(), 2);
                assert!(simple.activities[0].contains("12345"), "{code}");
                assert!(simple.activities[0].contains("Conseil"), "{code}");
                for l in textes(simple) {
                    assert!(!l.is_empty() && !l.starts_with("vat-form-"), "{code} : {l}");
                    for c in l.chars() {
                        assert!(
                            kesh_report::est_cp1252(c),
                            "{code} : « {l} » U+{:04X}",
                            c as u32
                        );
                    }
                }
            }
            assert_eq!(
                eff.boxes[&CHIFFRE_CORRECTION_PREALABLE],
                t("vat-codes-box-415")
            );
            assert_eq!(
                eff.boxes[&CHIFFRE_TOTAL_IMPOT_PREALABLE],
                t("vat-form-box-479")
            );
            assert!(eff.activities.is_empty());
            assert_eq!(eff.corrections_title, t("vat-form-corrections-title"));
            assert_eq!(eff.rate_language, crate::helpers::langue_taux(locale));
        }
    }
}
