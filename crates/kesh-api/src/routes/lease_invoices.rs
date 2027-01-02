//! Le lot des factures de loyer (Stories 80-5a et 80-5a-bis, #223).
//!
//! Trois routes : l'état du mois, la préparation des brouillons, leur validation.
//!
//! `GET /api/v1/leases/invoices?month=` : où en sont les loyers d'un mois, montants
//! compris ([`list_month_invoices`]). Tout rôle ; n'écrit rien.
//!
//! `POST /api/v1/leases/invoices/prepare` : pour un mois donné, le brouillon de la
//! facture de chaque bail dont une période commence ce mois-là. Comptable et
//! Administrateur (une clé d'API d'écriture agit comme un comptable).
//!
//! Lot « par proposition » : un refus propre à un bail va dans `failed[]` et la
//! requête rend `200` ; seules restent globales les erreurs de toute la requête (corps
//! illisible, mois non admis, droits, base injoignable). Chaque bail a sa transaction,
//! rejouée sur interblocage : une panne au milieu du lot laisse les brouillons déjà
//! faits, et relancer le mois le complète sans doublon.
//!
//! `POST /api/v1/leases/invoices/validate` : valide les brouillons que l'utilisateur a
//! vus, à la version affichée ([`validate_rent_invoices`]). Mêmes droits, même lot.
//!
//! Le PDF réuni du mois est à [`super::lease_invoices_pdf`].

use std::collections::{BTreeMap, HashMap, HashSet};

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::{Extension, Json};
use chrono::{Datelike, Months, NaiveDate};
use kesh_core::accounting::vat_lines::{self, CodeLu, RefusDeCodeDeVente, RefusTva};
use kesh_core::accounting::vat_settings::{MotifNonAssujetti, StatutTva};
use kesh_core::accounting::{PriceType, VatRounding};
use kesh_core::dates::ANNEE_MIN;
use kesh_core::exchange_rates::first_of_month;
use kesh_core::leases::{self as rules, LigneDeLoyer};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::{MySql, Transaction};

use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::company::Company;
use kesh_db::entities::contact::Contact;
use kesh_db::entities::lease::LeaseWithAmounts;
use kesh_db::entities::{
    Invoice, LeaseKind, LeaseLineNature, LineType, NewInvoice, NewInvoiceLine,
};
use kesh_db::errors::{DbError, FactureDeLoyer, RefusDePeriode, map_db_error};
use kesh_db::repositories::invoices::{self, LienDeBail, RefusDuLotDeLoyers};
use kesh_db::repositories::lease_invoices::{self, AutreFacture, PeriodeDuLocataire, Verrou};
use kesh_db::repositories::sale_documents_vat::LigneDeBrouillon;
use kesh_db::repositories::vat_lines::LigneDePrePasse;
use kesh_db::repositories::{contacts, leases, vat_lines as codes_tva, vat_settings};
use kesh_db::retry::retry_on_deadlock;
use kesh_i18n::{FluentArgs, I18nBundle, Locale};

use crate::AppState;
use crate::errors::{AppError, LeaseError, LeaseVatCodeRefusal, corps_d_erreur};
use crate::extractors::impl_validation_extractor;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::invoice_email::resolve_language;
use crate::routes::invoice_pdf_service::{Partie, adresse_complete};
use crate::routes::invoices::{controler_la_capacite, controler_les_taux, preparer_les_lignes};
use crate::routes::issued_invoice_pdf::is_frozen;
use crate::routes::leases::{LeaseContact, amount_entry, check_tenant, vat_code_issues_at};
use crate::routes::reconciliation::database_error_de_lot;
use crate::routes::vat::requete;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// Corps de `POST /leases/invoices/prepare`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareRequest {
    /// Le mois à préparer, `AAAA-MM`.
    pub month: String,
}

impl_validation_extractor!(PrepareBody, PrepareRequest, "month");

/// Le compte rendu du lot ; chaque liste par identifiant de bail croissant.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareResponse {
    /// Le mois préparé, `AAAA-MM`.
    pub month: String,
    /// Les brouillons créés.
    pub accepted: Vec<AcceptedLease>,
    /// Les baux dont la facture n'a pas été préparée.
    pub failed: Vec<FailedLease>,
    /// Les baux en vigueur ce mois-là dont aucune période n'y commence.
    pub not_due: Vec<NotDueLease>,
}

/// Un brouillon créé.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedLease {
    pub lease_id: i64,
    pub invoice_id: i64,
    /// Premier jour de la période facturée.
    pub period_start: NaiveDate,
    /// Son dernier jour.
    pub period_end: NaiveDate,
    /// Total hors taxe.
    pub total_net: Decimal,
    /// Le locataire paie par ordre permanent (`standingOrder` de la fiche).
    pub standing_order: bool,
    /// Ce qu'il faut regarder ; n'empêche pas la préparation.
    pub warnings: Vec<Value>,
}

/// Un bail refusé.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedLease {
    pub lease_id: i64,
    pub error_code: String,
    /// Le message du serveur ; `null` pour les refus propres au lot
    /// ([`RefusDuLot`]) et pour une erreur de base, que l'écran traduit du code.
    pub message: Option<String>,
    pub details: Option<Value>,
}

/// Un bail en vigueur dont aucune période ne commence ce mois-là.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotDueLease {
    pub lease_id: i64,
    /// Premier jour de sa prochaine période ; `null` s'il n'y en a plus.
    pub next_period_start: Option<NaiveDate>,
}

/// Paramètres de `GET /leases/invoices`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthQuery {
    /// Le mois à lire, `AAAA-MM`.
    pub month: String,
}

/// Où en sont les loyers d'un mois.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaseInvoicesMonth {
    /// Le mois lu, `AAAA-MM`.
    pub month: String,
    /// Une inscription à la TVA couvre le 1er du mois, mais son année n'est pas réglée :
    /// la préparation refusera chaque bail.
    pub vat_year_not_set: bool,
    /// Par identifiant de bail croissant, l'ordre de la préparation.
    pub leases: Vec<MonthLease>,
}

/// Un bail dans l'état du mois.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthLease {
    pub lease_id: i64,
    pub unit_label: String,
    pub building_name: String,
    pub contact: LeaseContact,
    /// Une période du bail commence ce mois-là, **facturée ou non**.
    pub due: bool,
    /// Premier jour de la période du bail qui contient le mois ; `null` hors de ses dates.
    pub period_start: Option<NaiveDate>,
    /// Son dernier jour.
    pub period_end: Option<NaiveDate>,
    /// Premier jour de la première période qui commence après ce mois ; `null` s'il n'y en
    /// a plus, ou si le bail est archivé.
    pub next_period_start: Option<NaiveDate>,
    /// Ce que la préparation de ce mois facturerait, hors taxe ; `null` si rien n'est à
    /// préparer, ou si le régime des charges n'est pas servi.
    pub net_amount: Option<Decimal>,
    pub standing_order: bool,
    pub archived: bool,
    /// L'adresse du locataire ne suffit pas au PDF, qui reste à émettre.
    pub tenant_address_incomplete: bool,
    /// La facture de loyer qui couvre le mois, quel que soit son statut.
    pub invoice: Option<MonthInvoice>,
    /// Les factures faites à la main qui semblent payer la même période, tant que ce loyer
    /// est à préparer ou en brouillon.
    pub other_invoices: Vec<OtherInvoice>,
    /// Le défaut du code TVA du bail à la date de la période (`vatCodeIssue` de la fiche),
    /// seulement si rien n'est facturé.
    pub vat_code_issue: Option<&'static str>,
}

/// La facture de loyer d'un bail, telle qu'elle est.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthInvoice {
    pub id: i64,
    /// À renvoyer telle quelle à la validation en lot.
    pub version: i32,
    pub status: String,
    pub invoice_number: Option<String>,
    pub period_start: Option<NaiveDate>,
    pub period_end: Option<NaiveDate>,
    /// Total hors taxe inscrit sur la facture, prix modifiés compris.
    pub total_net: Decimal,
}

impl From<Invoice> for MonthInvoice {
    fn from(f: Invoice) -> Self {
        Self {
            id: f.id,
            version: f.version,
            status: f.status,
            invoice_number: f.invoice_number,
            period_start: f.lease_period_start,
            period_end: f.lease_period_end,
            total_net: f.total_amount,
        }
    }
}

/// Une facture sans bail qui semble payer la même période.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtherInvoice {
    pub id: i64,
    pub invoice_number: Option<String>,
    /// `draft` ou `validated`.
    pub status: String,
}

impl From<AutreFacture> for OtherInvoice {
    fn from(f: AutreFacture) -> Self {
        Self {
            id: f.id,
            invoice_number: f.invoice_number,
            status: f.status,
        }
    }
}

/// Le nombre de factures d'une validation en lot, au plus.
const VALIDATION_MAX: usize = 500;

/// Corps de `POST /leases/invoices/validate`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateRequest {
    /// Une à [`VALIDATION_MAX`] factures.
    pub invoices: Vec<SeenInvoice>,
}

/// Une facture à valider, telle que l'utilisateur l'a vue.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeenInvoice {
    pub invoice_id: i64,
    /// La `version` affichée ; la facture changée depuis est refusée.
    pub version: i32,
}

impl_validation_extractor!(ValidateBody, ValidateRequest, "invoices");

/// Le compte rendu de la validation ; chaque liste par identifiant croissant.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateResponse {
    pub accepted: Vec<ValidatedRent>,
    pub failed: Vec<FailedInvoice>,
}

/// Une facture validée.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidatedRent {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    /// La case « Client » du contact vient d'être cochée.
    pub contact_marked_client: bool,
    /// Les avertissements de la validation.
    pub warnings: Vec<Value>,
}

/// Une facture restée telle quelle.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedInvoice {
    pub invoice_id: i64,
    pub error_code: String,
    /// Comme [`FailedLease::message`].
    pub message: Option<String>,
    pub details: Option<Value>,
}

// ---------------------------------------------------------------------------
// Refus
// ---------------------------------------------------------------------------

/// Les refus qui n'existent que dans `failed[]`.
#[derive(Debug, Clone, PartialEq)]
enum RefusDuLot {
    /// La période a déjà une facture de loyer, ou en touche une autre.
    Periode(RefusDePeriode),
    /// Une inscription à la TVA couvre la date, son année n'est pas réglée.
    AnneeNonReglee { year: i32 },
    /// Une facture de plusieurs mois d'un bail qui porte un code TVA.
    PlusieursMoisAvecCode { vat_code_id: i64, months: usize },
    /// Le code du bail n'a pas de taux actif à la date de la facture.
    TauxAbsent { vat_code_id: i64, category: String },
    /// La facture à valider n'existe pas dans la société.
    FactureIntrouvable,
    /// La facture à valider n'est pas un loyer, ou semble en doubler une autre.
    Validation(RefusDuLotDeLoyers),
}

/// **La** traduction d'un refus du lot en `(code, details)` : `match` exhaustif, codes
/// constants, sans message (l'écran traduit le code).
fn code_et_details(refus: &RefusDuLot) -> (&'static str, Option<Value>) {
    match refus {
        RefusDuLot::Periode(RefusDePeriode::DejaFacturee(facture)) => (
            "LEASE_PERIOD_ALREADY_INVOICED",
            facture.as_ref().map(|f| {
                json!({
                    "invoiceId": f.invoice_id,
                    "status": f.status,
                    "invoiceNumber": f.invoice_number,
                })
            }),
        ),
        RefusDuLot::Periode(RefusDePeriode::Chevauche(f)) => (
            "LEASE_PERIOD_OVERLAP",
            Some(json!({
                "invoiceId": f.invoice_id,
                "periodStart": f.period_start,
                "periodEnd": f.period_end,
            })),
        ),
        RefusDuLot::AnneeNonReglee { year } => {
            ("LEASE_VAT_YEAR_NOT_SET", Some(json!({ "year": year })))
        }
        RefusDuLot::PlusieursMoisAvecCode {
            vat_code_id,
            months,
        } => (
            "LEASE_VAT_MULTI_MONTH_UNSUPPORTED",
            Some(json!({ "vatCodeId": vat_code_id, "months": months })),
        ),
        RefusDuLot::TauxAbsent {
            vat_code_id,
            category,
        } => (
            "VAT_RATE_MISSING_AT_DATE",
            Some(json!({ "vatCodeId": vat_code_id, "category": category })),
        ),
        RefusDuLot::FactureIntrouvable => ("INVOICE_NOT_FOUND", None),
        RefusDuLot::Validation(RefusDuLotDeLoyers::PasUnLoyer) => {
            ("LEASE_INVOICE_NOT_FROM_LEASE", None)
        }
        RefusDuLot::Validation(RefusDuLotDeLoyers::AutresFactures(ids)) => (
            "LEASE_INVOICE_SET_ASIDE",
            Some(json!({ "invoiceIds": ids })),
        ),
    }
}

/// Pourquoi la facture d'un bail n'a pas été préparée, ou validée.
#[derive(Debug)]
enum Echec {
    /// Un refus propre au lot.
    Refus(RefusDuLot),
    /// Une erreur que l'API connaît déjà, ou une erreur de base ; `complement`
    /// s'ajoute à ses détails quand le refus tient au code TVA du bail.
    Erreur {
        erreur: AppError,
        complement: Map<String, Value>,
    },
}

impl From<RefusDuLot> for Echec {
    fn from(refus: RefusDuLot) -> Self {
        Self::Refus(refus)
    }
}

impl From<AppError> for Echec {
    fn from(erreur: AppError) -> Self {
        Self::Erreur {
            erreur,
            complement: Map::new(),
        }
    }
}

impl From<DbError> for Echec {
    fn from(e: DbError) -> Self {
        AppError::from(e).into()
    }
}

/// Le code, le message et les détails d'un échec dans `failed[]`.
type Refuse = (String, Option<String>, Option<Value>);

/// L'échec de l'élément `id` du lot, un `sujet` (`lease_id`, `invoice_id`), ou l'erreur
/// **globale** : la base injoignable et toute autre erreur du serveur arrêtent le lot ;
/// une erreur de base propre à l'élément, interblocage qui survit aux rejeux compris,
/// n'écarte que lui.
async fn refuse(sujet: &'static str, id: i64, echec: Echec) -> Result<Refuse, AppError> {
    Ok(match echec {
        Echec::Refus(refus) => {
            let (code, details) = code_et_details(&refus);
            (code.to_string(), None, details)
        }
        Echec::Erreur {
            erreur: AppError::Database(e @ (DbError::Sqlx(_) | DbError::Invariant(_))),
            ..
        } => {
            let (code, details) = database_error_de_lot(sujet, id, "facture de loyer", &e);
            (code.to_string(), None, Some(details))
        }
        Echec::Erreur {
            erreur: erreur @ AppError::Database(DbError::ConnectionUnavailable(_)),
            ..
        } => return Err(erreur),
        Echec::Erreur { erreur, complement } => {
            let corps = corps_d_erreur(erreur).await;
            if corps.status.is_server_error() {
                return Err(AppError::Internal(format!(
                    "facture de loyer, {sujet}={id} : {}",
                    corps.code
                )));
            }
            let mut details = corps.details;
            if let Value::Object(d) = &mut details {
                d.extend(complement);
            }
            (
                corps.code,
                Some(corps.message),
                Some(details).filter(|d| !d.is_null()),
            )
        }
    })
}

/// Le `failed[]` d'un bail ([`refuse`]).
async fn failed_de(lease_id: i64, echec: Echec) -> Result<FailedLease, AppError> {
    let (error_code, message, details) = refuse("lease_id", lease_id, echec).await?;
    Ok(FailedLease {
        lease_id,
        error_code,
        message,
        details,
    })
}

// ---------------------------------------------------------------------------
// Le mois
// ---------------------------------------------------------------------------

/// `AAAA-MM`, tel que l'API l'écrit.
pub(super) fn mois_json(mois: NaiveDate) -> String {
    mois.format("%Y-%m").to_string()
}

/// Le dernier jour du mois qui commence le `mois`.
fn dernier_jour(mois: NaiveDate) -> NaiveDate {
    mois + Months::new(1) - chrono::Duration::days(1)
}

/// L'inscription à la TVA couvre la date, mais son année n'est pas réglée.
fn annee_non_reglee(statut: &StatutTva) -> bool {
    matches!(
        statut,
        StatutTva::NonAssujetti {
            motif: MotifNonAssujetti::AnneeNonReglee
        }
    )
}

/// Le premier jour du mois `AAAA-MM`, ou le refus : illisible (`VALIDATION_ERROR`),
/// avant l'an 1000 ou après le mois qui suit `aujourd_hui` (`LEASE_MONTH_NOT_ALLOWED`).
pub(super) fn mois_demande(brut: &str, aujourd_hui: NaiveDate) -> Result<NaiveDate, AppError> {
    let forme = brut.len() == 7
        && brut.bytes().enumerate().all(|(i, b)| {
            if i == 4 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    let month = forme
        .then(|| NaiveDate::parse_from_str(&format!("{brut}-01"), "%Y-%m-%d").ok())
        .flatten()
        .ok_or_else(|| AppError::Validation("month doit être un mois, écrit AAAA-MM".into()))?;
    let last_month = first_of_month(aujourd_hui) + Months::new(1);
    if month.year() < ANNEE_MIN || month > last_month {
        return Err(AppError::Lease(LeaseError::MonthNotAllowed {
            month,
            last_month,
        }));
    }
    Ok(month)
}

// ---------------------------------------------------------------------------
// Lectures groupées
// ---------------------------------------------------------------------------

/// La période d'un loyer à préparer, telle que la cherche
/// [`lease_invoices::autres_factures`] : celle du bail, au compte du loyer de la fiche.
fn periode_a_preparer(
    bail: &LeaseWithAmounts,
    (debut, fin): (NaiveDate, NaiveDate),
) -> PeriodeDuLocataire {
    PeriodeDuLocataire {
        contact_id: bail.lease.contact_id,
        debut,
        fin,
        comptes: vec![bail.lease.rent_account_id],
    }
}

/// Un bail à facturer pour le mois, avec ce que les lectures groupées en savent.
struct BailDuMois {
    bail: LeaseWithAmounts,
    /// Premier et dernier jour de la période ; le premier est la date de la facture.
    periode: (NaiveDate, NaiveDate),
    /// Le refus de sa période, vu avant son verrou.
    refus: Option<RefusDePeriode>,
    /// Les factures faites à la main qui semblent payer la même période.
    autres: Vec<i64>,
}

/// Ce que le lot lit une fois, avant d'écrire.
struct Lecture {
    a_facturer: Vec<BailDuMois>,
    not_due: Vec<NotDueLease>,
    /// Le statut TVA au 1er du mois, date de toutes les factures du lot.
    statut: StatutTva,
    /// Les codes TVA portés par les baux à facturer, et si chacun a une activité.
    codes: HashMap<i64, (CodeLu, bool)>,
}

/// Lit les baux du mois et tout ce qui se juge en commun, en une transaction de
/// lecture, jamais validée.
async fn lire(state: &AppState, company_id: i64, mois: NaiveDate) -> Result<Lecture, AppError> {
    let mut tx = state.pool.begin().await.map_err(map_db_error)?;
    let dernier = dernier_jour(mois);
    let mut retenus = Vec::new();
    let mut not_due = Vec::new();
    for bail in leases::list_in_force(&mut tx, company_id, mois, dernier).await? {
        let calendrier = bail.lease.calendrier();
        match rules::periode_du_bail(&calendrier, mois) {
            Some(periode) if periode.0 == mois => retenus.push((bail, periode)),
            Some(_) => not_due.push(NotDueLease {
                lease_id: bail.lease.id,
                next_period_start: rules::prochain_loyer_facturable(&calendrier, mois),
            }),
            None => {}
        }
    }
    let statut = vat_settings::status_at_on(&mut tx, company_id, mois).await?;
    let mut codes = HashMap::new();
    for (bail, _) in &retenus {
        if let Some(id) = bail.lease.vat_code_id
            && !codes.contains_key(&id)
            && let Some((lu, activite, _)) =
                codes_tva::code_lu_avec_activite_de_la_societe(&mut tx, company_id, id).await?
        {
            codes.insert(id, (lu, activite));
        }
    }
    let ids: Vec<i64> = retenus.iter().map(|(b, _)| b.lease.id).collect();
    let fin = retenus.iter().map(|(_, p)| p.1).max().unwrap_or(dernier);
    let factures: Vec<FactureDeLoyer> =
        lease_invoices::factures_de_loyer(&mut tx, company_id, &ids, (mois, fin), Verrou::Aucun)
            .await?;
    let periodes: Vec<PeriodeDuLocataire> = retenus
        .iter()
        .map(|(b, periode)| periode_a_preparer(b, *periode))
        .collect();
    let autres = lease_invoices::autres_factures(&mut tx, company_id, &periodes).await?;
    let _ = tx.rollback().await;
    let a_facturer = retenus
        .into_iter()
        .zip(autres)
        .map(|((bail, periode), autres)| BailDuMois {
            refus: lease_invoices::refus_de_periode(&factures, bail.lease.id, periode),
            bail,
            periode,
            autres: autres.into_iter().map(|f| f.id).collect(),
        })
        .collect();
    Ok(Lecture {
        a_facturer,
        not_due,
        statut,
        codes,
    })
}

// ---------------------------------------------------------------------------
// Un bail
// ---------------------------------------------------------------------------

/// La désignation d'une ligne de loyer, dans la langue du document : le mois de la
/// ligne et l'objet loué, « immeuble, objet ». Les marques d'isolation de Fluent sont
/// retirées : ce texte se stocke et s'imprime.
fn designation(
    i18n: &I18nBundle,
    locale: &Locale,
    ligne: &LigneDeLoyer,
    bail: &LeaseWithAmounts,
) -> String {
    let mut args = FluentArgs::new();
    args.set("start", ligne.debut.format("%d.%m.%Y").to_string());
    args.set("end", ligne.fin.format("%d.%m.%Y").to_string());
    args.set(
        "unit",
        format!("{}, {}", bail.building_name, bail.unit_label),
    );
    i18n.format(locale, "lease-invoice-line-rent", Some(&args))
        .replace(['\u{2068}', '\u{2069}'], "")
}

/// Le loyer de chaque mois de la période, aux montants de la fiche.
fn loyers_de(
    bail: &LeaseWithAmounts,
    periode: (NaiveDate, NaiveDate),
) -> Result<Vec<LigneDeLoyer>, AppError> {
    let montants = bail
        .amounts
        .iter()
        .map(amount_entry)
        .collect::<Result<Vec<_>, _>>()?;
    rules::lignes_de_la_periode(&montants, bail.lease.start_date, periode)
        .map_err(|e| AppError::Lease(LeaseError::Rule(e)))
}

/// Les lignes du brouillon, une par mois, au taux `taux` : **seule écriture** de ce que
/// facture un loyer, pour la préparation et pour le montant que l'état du mois annonce.
fn lignes_du_brouillon(
    state: &AppState,
    company: &Company,
    contact: &Contact,
    bail: &LeaseWithAmounts,
    loyers: &[LigneDeLoyer],
    taux: Decimal,
) -> Vec<NewInvoiceLine> {
    let locale = Locale::from(resolve_language(contact, company).as_str());
    loyers
        .iter()
        .map(|l| NewInvoiceLine {
            description: designation(&state.i18n, &locale, l, bail),
            quantity: Decimal::ONE,
            unit_price: l.loyer,
            vat_rate: taux,
            revenue_account_id: Some(bail.lease.rent_account_id),
            line_type: LineType::Priced,
            vat_code_id: bail.lease.vat_code_id,
            price_type: PriceType::Net,
        })
        .collect()
}

/// L'adresse du locataire suffit à une facture : la règle du PDF
/// ([`adresse_complete`]), non une seconde.
fn adresse_suffisante(contact: &Contact) -> bool {
    contact
        .structured_address()
        .is_some_and(|a| adresse_complete(Partie::Client, &a.postal_code, &a.city).is_ok())
}

/// Le taux du code du bail à la date de la facture, après les contrôles de fond : code
/// de la société, utilisable à cette date ([`vat_lines::premier_refus_de_fond`]), taux
/// actif, puis la pré-passe des lignes de la facture.
async fn taux_du_bail(
    state: &AppState,
    company_id: i64,
    du_mois: &BailDuMois,
    lignes: &[LigneDeLoyer],
    vat_code_id: i64,
    lecture: &Lecture,
) -> Result<Decimal, Echec> {
    let Some((code, activite)) = lecture.codes.get(&vat_code_id) else {
        return Err(AppError::Lease(LeaseError::VatCode {
            refusal: LeaseVatCodeRefusal::NotFound,
            vat_code_id,
        })
        .into());
    };
    let date = du_mois.periode.0;
    if let Some(refus) = vat_lines::premier_refus_de_fond(code, *activite, &lecture.statut) {
        let mut complement = Map::from_iter([("vatCodeId".to_string(), vat_code_id.into())]);
        if let RefusDeCodeDeVente::HorsMethode(raison) = refus
            && let Some(reason) = raison.reason()
        {
            complement.insert("reason".into(), reason.into());
        }
        return Err(Echec::Erreur {
            erreur: AppError::Database(DbError::VatLineRefused(RefusTva {
                code: refus.code(),
                ligne: 1,
                groupe: None,
                motif_non_assujetti: refus.motif_non_assujetti(),
                motif_activite: None,
                activite: None,
                piece_en_attente: false,
            })),
            complement,
        });
    }
    let mut tx = state.pool.begin().await.map_err(map_db_error)?;
    let taux = codes_tva::taux_du_code(&mut *tx, company_id, code, date).await?;
    let Some(taux) = taux.taux() else {
        return Err(RefusDuLot::TauxAbsent {
            vat_code_id,
            category: code.rate_category.clone().unwrap_or_default(),
        }
        .into());
    };
    let positions: Vec<LigneDePrePasse> = lignes
        .iter()
        .enumerate()
        .map(|(i, l)| LigneDePrePasse {
            rang: i + 1,
            debit: Decimal::ZERO,
            credit: l.loyer,
            compte: du_mois.bail.lease.rent_account_id,
            code: vat_code_id,
        })
        .collect();
    codes_tva::pre_passe_par_positions(&mut tx, company_id, date, &positions).await?;
    let _ = tx.rollback().await;
    Ok(taux)
}

/// Prépare et crée la facture d'un bail. L'ordre des contrôles est celui de la fiche
/// de la story (AC-10) : le premier refus l'emporte.
async fn preparer(
    state: &AppState,
    company: &Company,
    acteur: Acteur,
    lecture: &Lecture,
    du_mois: &BailDuMois,
) -> Result<AcceptedLease, Echec> {
    let bail = &du_mois.bail.lease;
    let (debut, fin) = du_mois.periode;
    if let Some(refus) = &du_mois.refus {
        return Err(RefusDuLot::Periode(refus.clone()).into());
    }
    let contact = check_tenant(state, company.id, bail.contact_id).await?;
    let loyers = loyers_de(&du_mois.bail, du_mois.periode)?;
    if annee_non_reglee(&lecture.statut) {
        return Err(RefusDuLot::AnneeNonReglee { year: debut.year() }.into());
    }
    let taux = match bail.vat_code_id {
        None => Decimal::ZERO,
        Some(vat_code_id) => {
            let code = lecture.codes.get(&vat_code_id).map(|(code, _)| code);
            if !rules::facture_de_plusieurs_mois_admise(code, loyers.len()) {
                return Err(RefusDuLot::PlusieursMoisAvecCode {
                    vat_code_id,
                    months: loyers.len(),
                }
                .into());
            }
            taux_du_bail(state, company.id, du_mois, &loyers, vat_code_id, lecture).await?
        }
    };

    let lignes = lignes_du_brouillon(state, company, &contact, &du_mois.bail, &loyers, taux)
        .into_iter()
        .map(|ligne| LigneDeBrouillon {
            ligne,
            price_type: Some(PriceType::Net),
            product_id: None,
        })
        .collect();
    let prepare = preparer_les_lignes(state, company.id, debut, &contact, lignes, None).await?;
    controler_les_taux(state, company.id, debut, &prepare.lignes).await?;

    let new = NewInvoice {
        company_id: company.id,
        contact_id: bail.contact_id,
        date: debut,
        due_date: Some(debut),
        payment_terms: None,
        project_id: None,
        vat_rounding: VatRounding::POUR_UNE_PIECE_NEUVE,
        reverse_charge: None,
        lines: prepare.lignes,
    };
    let lien = LienDeBail {
        lease_id: bail.id,
        lease_version: bail.version,
        kind: LeaseKind::Rent,
        period_start: debut,
        period_end: fin,
        natures: vec![Some(LeaseLineNature::Rent); new.lines.len()],
    };
    let (facture, _) = retry_on_deadlock("lease_invoices::create", || {
        invoices::create_for_lease(
            &state.pool,
            acteur,
            new.clone(),
            lien.clone(),
            &prepare.avertissements,
        )
    })
    .await?
    .map_err(RefusDuLot::Periode)?;

    let mut warnings = prepare.avertissements;
    if !adresse_suffisante(&contact) {
        warnings.push(json!({
            "code": "LEASE_TENANT_ADDRESS_INCOMPLETE",
            "details": { "contactId": contact.id },
        }));
    }
    if !du_mois.autres.is_empty() {
        warnings.push(json!({
            "code": "LEASE_OTHER_INVOICE_IN_PERIOD",
            "details": { "invoiceIds": du_mois.autres },
        }));
    }
    Ok(AcceptedLease {
        lease_id: bail.id,
        invoice_id: facture.id,
        period_start: debut,
        period_end: fin,
        total_net: facture.total_amount,
        standing_order: bail.standing_order,
        warnings,
    })
}

// ---------------------------------------------------------------------------
// L'état du mois
// ---------------------------------------------------------------------------

/// Un bail du mois, avec ce que l'état en juge avant de l'écrire.
struct BailDeLEtat {
    bail: LeaseWithAmounts,
    /// La période du bail qui contient le mois, `None` hors de ses dates.
    periode: Option<(NaiveDate, NaiveDate)>,
    /// La facture de loyer qui couvre le mois.
    facture: Option<Invoice>,
    autres: Vec<AutreFacture>,
}

impl BailDeLEtat {
    /// La période commence le `mois`, facturée ou non.
    fn du(&self, mois: NaiveDate) -> bool {
        self.periode.is_some_and(|(debut, _)| debut == mois)
    }

    /// La période que la préparation du `mois` facturerait.
    fn a_preparer(&self, mois: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
        self.periode
            .filter(|_| self.facture.is_none() && self.du(mois))
    }

    /// Le brouillon du loyer, s'il est fait et n'est pas encore validé.
    fn brouillon(&self) -> Option<&Invoice> {
        self.facture.as_ref().filter(|f| f.status == "draft")
    }
}

/// Les baux du `mois` ([`leases::list_for_month`]) et leurs factures de loyer qui couvrent
/// ce mois, **quel que soit leur statut** : la lecture commune de l'état du mois et de son PDF.
pub(super) async fn baux_et_loyers(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    mois: NaiveDate,
) -> Result<(Vec<LeaseWithAmounts>, Vec<Invoice>), AppError> {
    let dernier = dernier_jour(mois);
    let baux = leases::list_for_month(tx, company_id, mois, dernier).await?;
    let ids: Vec<i64> = baux.iter().map(|b| b.lease.id).collect();
    let factures = lease_invoices::loyers_couvrant(tx, company_id, &ids, (mois, dernier)).await?;
    Ok((baux, factures))
}

/// Les baux de l'état du `mois`, chacun avec sa facture et les autres factures de sa
/// période, le statut TVA au 1er du mois et les locataires. En une transaction de
/// lecture, jamais validée.
async fn lire_l_etat(
    state: &AppState,
    company_id: i64,
    mois: NaiveDate,
) -> Result<(Vec<BailDeLEtat>, StatutTva, HashMap<i64, Contact>), AppError> {
    let mut tx = state.pool.begin().await.map_err(map_db_error)?;
    let (baux, factures) = baux_et_loyers(&mut tx, company_id, mois).await?;
    let statut = vat_settings::status_at_on(&mut tx, company_id, mois).await?;
    let mut factures: HashMap<i64, Invoice> = factures
        .into_iter()
        .filter_map(|f| f.lease_id.map(|bail| (bail, f)))
        .collect();
    let mut etat: Vec<BailDeLEtat> = baux
        .into_iter()
        .map(|bail| BailDeLEtat {
            periode: rules::periode_du_bail(&bail.lease.calendrier(), mois),
            facture: factures.remove(&bail.lease.id),
            bail,
            autres: Vec::new(),
        })
        .collect();

    // Les autres factures : une seule recherche, à préparer puis en brouillon ; `rangs`
    // garde le bail de chaque période cherchée.
    let mut rangs = Vec::new();
    let mut periodes = Vec::new();
    let mut brouillons = Vec::new();
    for (rang, b) in etat.iter().enumerate() {
        if let Some(periode) = b.a_preparer(mois) {
            rangs.push(rang);
            periodes.push(periode_a_preparer(&b.bail, periode));
        }
    }
    for (rang, b) in etat.iter().enumerate() {
        if let Some(brouillon) = b.brouillon() {
            rangs.push(rang);
            brouillons.push(brouillon);
        }
    }
    periodes.extend(lease_invoices::periodes_des_brouillons(&mut tx, &brouillons).await?);
    let autres = lease_invoices::autres_factures(&mut tx, company_id, &periodes).await?;
    for (rang, autres) in rangs.into_iter().zip(autres) {
        etat[rang].autres = autres;
    }

    let locataires: HashSet<i64> = etat.iter().map(|b| b.bail.lease.contact_id).collect();
    let locataires: Vec<i64> = locataires.into_iter().collect();
    let locataires = contacts::list_by_ids(&mut *tx, company_id, &locataires)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let _ = tx.rollback().await;
    Ok((etat, statut, locataires))
}

/// Le net que la préparation facturerait pour `periode` ; `None` si la fiche ne se
/// facture pas (régime de charges non servi, aucun loyer en vigueur).
fn net_a_preparer(
    state: &AppState,
    company: &Company,
    contact: &Contact,
    bail: &LeaseWithAmounts,
    periode: (NaiveDate, NaiveDate),
) -> Result<Option<Decimal>, AppError> {
    match loyers_de(bail, periode) {
        // Le taux ne change pas le net : la TVA se juge à la préparation.
        Ok(loyers) => {
            let mut net = invoices::compute_total(&lignes_du_brouillon(
                state,
                company,
                contact,
                bail,
                &loyers,
                Decimal::ZERO,
            ));
            // L'écriture d'un montant lu en base (`DECIMAL(19,4)`), comme `totalNet`.
            net.rescale(4);
            Ok(Some(net))
        }
        Err(AppError::Lease(LeaseError::Rule(_))) => Ok(None),
        Err(e) => Err(e),
    }
}

/// `GET /api/v1/leases/invoices?month=` — où en sont les loyers du mois.
///
/// Y figurent les baux non archivés en vigueur ce mois-là, et tout bail, archivé ou non,
/// dont une facture de loyer non annulée couvre le mois. L'état ne simule que le montant à
/// facturer : un locataire archivé ou un taux manquant ne se voit qu'au compte rendu de la
/// préparation.
pub async fn list_month_invoices(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    query: Result<Query<MonthQuery>, QueryRejection>,
) -> Result<Json<LeaseInvoicesMonth>, AppError> {
    let mois = mois_demande(&requete(query)?.month, state.horloge.aujourd_hui())?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let (etat, statut, locataires) = lire_l_etat(&state, company.id, mois).await?;
    let fiches: Vec<&LeaseWithAmounts> = etat.iter().map(|b| &b.bail).collect();
    let jours: Vec<Option<NaiveDate>> = etat
        .iter()
        .map(|b| b.periode.filter(|_| b.facture.is_none()).map(|(d, _)| d))
        .collect();
    let defauts = vat_code_issues_at(&state, company.id, &fiches, &jours).await?;
    let mut leases = Vec::with_capacity(etat.len());
    for (b, vat_code_issue) in etat.into_iter().zip(defauts) {
        let fiche = &b.bail.lease;
        let contact = locataires.get(&fiche.contact_id).ok_or_else(|| {
            AppError::Internal(format!("locataire du bail {} introuvable", fiche.id))
        })?;
        let net_amount = match b.a_preparer(mois) {
            Some(periode) => net_a_preparer(&state, &company, contact, &b.bail, periode)?,
            None => None,
        };
        let a_imprimer = b
            .facture
            .as_ref()
            .is_none_or(|f| f.status != "cancelled" && !is_frozen(f));
        leases.push(MonthLease {
            lease_id: fiche.id,
            due: b.du(mois),
            period_start: b.periode.map(|p| p.0),
            period_end: b.periode.map(|p| p.1),
            next_period_start: fiche
                .active
                .then(|| {
                    rules::prochain_loyer_facturable(&fiche.calendrier(), mois + Months::new(1))
                })
                .flatten(),
            net_amount,
            standing_order: fiche.standing_order,
            archived: !fiche.active,
            tenant_address_incomplete: a_imprimer && !adresse_suffisante(contact),
            contact: LeaseContact {
                id: fiche.contact_id,
                name: b.bail.contact_name,
            },
            unit_label: b.bail.unit_label,
            building_name: b.bail.building_name,
            invoice: b.facture.map(MonthInvoice::from),
            other_invoices: b.autres.into_iter().map(OtherInvoice::from).collect(),
            vat_code_issue,
        });
    }
    Ok(Json(LeaseInvoicesMonth {
        month: mois_json(mois),
        vat_year_not_set: annee_non_reglee(&statut),
        leases,
    }))
}

// ---------------------------------------------------------------------------
// La validation
// ---------------------------------------------------------------------------

/// Les factures à valider, par identifiant croissant, qui est l'ordre des numéros ; deux
/// lignes identiques n'en font qu'une, la même facture sous deux versions est un refus de
/// toute la requête : nul ne sait laquelle a été vue.
fn factures_demandees(req: &ValidateRequest) -> Result<BTreeMap<i64, i32>, AppError> {
    if !(1..=VALIDATION_MAX).contains(&req.invoices.len()) {
        return Err(AppError::Validation(format!(
            "invoices doit porter 1 à {VALIDATION_MAX} factures"
        )));
    }
    let mut demandees = BTreeMap::new();
    for f in &req.invoices {
        if demandees
            .insert(f.invoice_id, f.version)
            .is_some_and(|v| v != f.version)
        {
            return Err(AppError::Validation(format!(
                "invoices porte la facture {} sous deux versions",
                f.invoice_id
            )));
        }
    }
    Ok(demandees)
}

/// `POST /api/v1/leases/invoices/validate` — valide des factures de loyer.
///
/// Chacune dans sa transaction, par identifiant croissant ; une facture changée depuis
/// l'affichage, ou qui semble doubler une facture faite à la main, est dans `failed`, et
/// les autres se valident. Une panne au milieu du lot laisse les factures déjà validées :
/// relancé, le lot les refuse par leur statut.
pub async fn validate_rent_invoices(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    ValidateBody(req): ValidateBody,
) -> Result<Json<ValidateResponse>, AppError> {
    let demandees = factures_demandees(&req)?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let mut accepted = Vec::new();
    let mut failed = Vec::new();
    for (invoice_id, version) in demandees {
        // Le chemin de la validation d'une facture seule, à la version vue.
        let resultat: Result<_, Echec> = async {
            controler_la_capacite(&state, company.id, invoice_id, |f| {
                f.lease_kind == Some(LeaseKind::Rent) && f.version == version
            })
            .await?;
            let validee = retry_on_deadlock("lease_invoices::validate", || {
                invoices::validate_rent_invoice(
                    &state.pool,
                    company.id,
                    invoice_id,
                    version,
                    acteur,
                )
            })
            .await
            .map_err(|e| match e {
                // La facture : les clés étrangères retiennent son contact.
                DbError::NotFound => Echec::from(RefusDuLot::FactureIntrouvable),
                e => e.into(),
            })?;
            Ok(validee.map_err(RefusDuLot::Validation)?)
        }
        .await;
        match resultat {
            Ok(validee) => accepted.push(ValidatedRent {
                invoice_id,
                invoice_number: validee.invoice.invoice_number,
                contact_marked_client: validee.client_role_added,
                warnings: validee.warnings,
            }),
            Err(echec) => {
                let (error_code, message, details) =
                    refuse("invoice_id", invoice_id, echec).await?;
                failed.push(FailedInvoice {
                    invoice_id,
                    error_code,
                    message,
                    details,
                });
            }
        }
    }
    Ok(Json(ValidateResponse { accepted, failed }))
}

// ---------------------------------------------------------------------------
// La préparation
// ---------------------------------------------------------------------------

/// `POST /api/v1/leases/invoices/prepare` — prépare les factures de loyer du mois.
///
/// Prend les baux non archivés en vigueur au moins un jour du mois, même si leur objet
/// ou leur immeuble est archivé, et facture ceux dont une période commence ce mois-là ;
/// les autres sont dans `notDue`. Relancer le même mois ne refait rien : un bail déjà
/// facturé est dans `failed`.
pub async fn prepare_rent_invoices(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    PrepareBody(req): PrepareBody,
) -> Result<Json<PrepareResponse>, AppError> {
    let mois = mois_demande(&req.month, state.horloge.aujourd_hui())?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = Acteur::from(&current_user);
    let lecture = lire(&state, company.id, mois).await?;
    let mut accepted = Vec::new();
    let mut failed = Vec::new();
    for du_mois in &lecture.a_facturer {
        match preparer(&state, &company, acteur, &lecture, du_mois).await {
            Ok(a) => accepted.push(a),
            Err(echec) => failed.push(failed_de(du_mois.bail.lease.id, echec).await?),
        }
    }
    Ok(Json(PrepareResponse {
        month: mois_json(mois),
        accepted,
        failed,
        not_due: lecture.not_due,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    #[test]
    fn mois_illisibles_refuses() {
        for brut in [
            "",
            "2027",
            "2027-1",
            "2027-13",
            "2027-00",
            "2027/01",
            "+027-01",
            "2027-01-01",
            "20270-1",
            "é027-1",
        ] {
            let r = mois_demande(brut, d(2027, 1, 15));
            assert!(matches!(r, Err(AppError::Validation(_))), "{brut} : {r:?}");
        }
    }

    #[test]
    fn bornes_du_mois() {
        let jour = d(2026, 12, 31);
        for (brut, attendu) in [
            ("1000-01", d(1000, 1, 1)),
            ("2026-12", d(2026, 12, 1)),
            ("2027-01", d(2027, 1, 1)),
        ] {
            assert_eq!(mois_demande(brut, jour).unwrap(), attendu);
        }
        for brut in ["0999-12", "2027-02"] {
            match mois_demande(brut, jour) {
                Err(AppError::Lease(LeaseError::MonthNotAllowed { last_month, .. })) => {
                    assert_eq!(last_month, d(2027, 1, 1));
                }
                autre => panic!("{brut} : {autre:?}"),
            }
        }
    }

    /// La base injoignable arrête le lot ; une erreur de base propre au bail, non.
    #[tokio::test]
    async fn erreurs_de_base_du_lot() {
        let e = Echec::from(DbError::ConnectionUnavailable("x".into()));
        assert!(matches!(
            failed_de(1, e).await,
            Err(AppError::Database(DbError::ConnectionUnavailable(_)))
        ));
        let e = Echec::from(AppError::Internal("x".into()));
        assert!(matches!(failed_de(1, e).await, Err(AppError::Internal(_))));
        for e in [
            DbError::Invariant("table secrète".into()),
            DbError::Sqlx(sqlx::Error::RowNotFound),
        ] {
            let f = failed_de(7, e.into()).await.unwrap();
            assert_eq!((f.lease_id, f.error_code.as_str()), (7, "DATABASE_ERROR"));
            assert!(!f.details.unwrap().to_string().contains("secrète"));
        }
        let f = failed_de(7, DbError::OptimisticLockConflict.into())
            .await
            .unwrap();
        assert_eq!(f.error_code, "OPTIMISTIC_LOCK_CONFLICT");
        assert!(f.message.is_some_and(|m| !m.is_empty()));
    }
}
