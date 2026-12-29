//! Routes CRUD pour les factures brouillon (Story 5.1 — FR31, FR32).
//!
//! - GETs (`list`, `get`) → `authenticated_routes` (tout rôle).
//! - Les lectures de la liste, de la fiche, de l'échéancier et des règlements
//!   passent par `services::factures` (Story 32-4b) ; l'export CSV de
//!   l'échéancier n'en emploie que la validation (`requete_echeances`).
//! - Mutations `create`, `update` → `comptable_routes`.
//! - `delete` (#219, restreint par #440 — **brouillons seulement**) → `admin_routes`.
//!
//! `total_amount` est recalculé par le repository à partir des lignes —
//! le frontend peut l'afficher en temps réel, mais la valeur persistée
//! est celle du backend.
//!
//! **Security Note (Story 6.2):** All handlers scope by `current_user.company_id` from JWT.
//! The company_id in JWT can become stale if a user is reassigned to a different company
//! during an active session. See `middleware/auth.rs` for staleness window (proportional to
//! `KESH_JWT_EXPIRY_MINUTES`, default 15 min).

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use kesh_core::accounting::piece_externe::ComparaisonExterne;
use kesh_core::accounting::pied::{ArrondiPied, Pied, TauxPied};
use kesh_core::accounting::vat_lines::SourceProposition;
use kesh_core::accounting::{PriceType, VatRounding};
use kesh_core::listing::SortDirection;
use kesh_db::entities::invoice::{
    ExternalOriginal, Invoice, InvoiceLine, InvoiceUpdate, NewInvoice, NewInvoiceLine,
};
use kesh_db::entities::{LeaseKind, LeaseLineNature, LineType, PdfOrigin};
use kesh_db::errors::{DbError, RefusDocumentTva, VatRateBasis};
use kesh_db::repositories::sale_documents_vat::{
    self, BrouillonPrepare, ClientDuDocument, LigneDeBrouillon,
};
use kesh_db::repositories::{
    invoices::{
        self, DueDatesSummary, InvoiceListItem, InvoiceSortBy, PausedFilter, PaymentStatusFilter,
    },
    vat_rates,
};
use kesh_i18n::formatting::{format_date, format_money};
use kesh_i18n::{FluentArgs, Locale};

use crate::AppState;
use crate::dates_recues::{borner, borner_opt};
use crate::errors::AppError;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::routes::limits::{
    MAX_DECIMAL_SCALE, check_line_total_max, check_quantity_max, check_quantity_positive,
    check_unit_price_max, check_unit_price_non_negative, line_scale_error, scale_within,
};
use crate::services::acces::ContexteAcces;
use crate::services::factures::{self, DemandeEcheances, DemandeListeFactures, ReglementFacture};
use crate::services::poignees::Lecture;
use crate::util::csv_sanitize;

// ---------------------------------------------------------------------------
// Limites
// ---------------------------------------------------------------------------

const MAX_DESCRIPTION_LEN: usize = 1000;
const MAX_PAYMENT_TERMS_LEN: usize = 255;
/// Cap lignes par facture : anti-DoS (N+1 INSERT dans transaction) + anti-overflow
/// `total_amount` (avec MAX_LINE_TOTAL = 10¹², 200 lignes = 2·10¹⁴ < DECIMAL(19,4) max).
const MAX_LINES: usize = 200;

// ---------------------------------------------------------------------------
// DTOs
// ---------------------------------------------------------------------------

/// `lineType` d'une ligne reçue : `null` et absence valent `priced` ; une valeur
/// inconnue reste une erreur de désérialisation (`422`).
fn line_type_or_default<'de, D>(d: D) -> Result<LineType, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<LineType>::deserialize(d).map(Option::unwrap_or_default)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInvoiceLineRequest {
    /// Type de la ligne (Story 49-1a), `priced` par défaut : un corps de la
    /// 0.19.0, qui ne l'envoie pas, est accepté à l'identique. `comment` est
    /// accepté depuis la Story 49-1c (texte seul, valeurs neutres) ; `heading`
    /// est reconnu mais **refusé** (`400`) tant que la garde
    /// [`LineType::open_to_api`] ne l'ouvre pas (Story 49-3) ; une valeur inconnue est un
    /// rejet de l'extracteur (`422`). Un `null` vaut l'absence, comme pour les
    /// montants et `revenueAccountId` (revue P1, B1/E3/A7) : `#[serde(default)]`
    /// seul ne couvre que la clé absente.
    #[serde(default, deserialize_with = "line_type_or_default")]
    pub line_type: LineType,
    pub description: String,
    /// Quantité, prix unitaire et taux de TVA : **exigés pour une ligne
    /// chiffrée** par [`validate_line`] (`400 VALIDATION_ERROR` nommant la ligne
    /// et le champ), absents ou nuls pour une ligne non chiffrée (Story 49-1a,
    /// D8). `Option` + `#[serde(default)]` pour que l'absence se juge par type,
    /// et non par l'extracteur.
    #[serde(default)]
    pub quantity: Option<Decimal>,
    #[serde(default)]
    pub unit_price: Option<Decimal>,
    #[serde(default)]
    pub vat_rate: Option<Decimal>,
    /// Compte de produit de la ligne (Story 16-1a, #152 / CR #265). Absent ou
    /// `null` = repli sur le compte de produit par défaut de la société.
    ///
    /// **`#[serde(default)]` est obligatoire** : en serde, un `Option<T>` sans
    /// cet attribut reste un champ **requis** dans le JSON. Sans lui,
    /// l'omission de la clé ferait échouer la désérialisation et casserait
    /// toute intégration PAT existante à chaque création de facture — un
    /// défaut invisible à la revue, puisque le code compile. On suit donc le
    /// style de `CreateInvoiceRequest`, et non celui des quatre champs voisins,
    /// tous obligatoires par construction.
    #[serde(default)]
    pub revenue_account_id: Option<i64>,
    /// Story 85-4a (AC-3) — le code TVA **saisi** ; absent ou `null` : le code
    /// proposé est posé s'il s'accorde avec le taux envoyé (AC-4). Refusé sur une
    /// ligne non chiffrée.
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// Story 85-4a (AC-3) — le type du prix ; absent : celui de l'article
    /// (`productId`), sinon `net`. `gross` → `400 PRICE_TYPE_NOT_SERVED` (C-0-7).
    #[serde(default)]
    pub price_type: Option<PriceType>,
    /// Story 85-4a (AC-3, C-4a-15) — l'article dont vient la ligne,
    /// **transitoire, jamais persisté** : rang « article » de la proposition et
    /// type de prix ; il ne fournit pas de compte (C-4a-16).
    #[serde(default)]
    pub product_id: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInvoiceRequest {
    pub contact_id: i64,
    pub date: NaiveDate,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub payment_terms: Option<String>,
    /// Projet analytique document-level (Epic 19, Story 19-4). Optionnel —
    /// validé côté repo (projet de la company, non archivé) : inconnu → 404,
    /// archivé → 409.
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Story 85-6b1 (AC-6) — la case « autoliquidation par le preneur » : `true`,
    /// `false`, ou `null`/absent = suivre la proposition.
    #[serde(default)]
    pub reverse_charge: Option<bool>,
    /// Story 115-3b (#1609) — une facture **émise ailleurs** : son numéro et ses
    /// montants. Gardé brut, pour qu'un champ faux rende `400 VALIDATION_ERROR`
    /// comme les autres ([`super::invoice_external::lire`]), non le `422` de
    /// l'extracteur.
    #[serde(default)]
    pub external: Option<serde_json::Value>,
    pub lines: Vec<CreateInvoiceLineRequest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInvoiceRequest {
    pub contact_id: i64,
    pub date: NaiveDate,
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    #[serde(default)]
    pub payment_terms: Option<String>,
    /// Projet analytique (Story 19-4) — validé seulement si la valeur change
    /// (grandfathering du tag inchangé côté repo).
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Story 85-6b1 (AC-6, C-6b-7, revue de code P1 L-7) — la case, lue par
    /// `present_or_null` comme l'attribut d'un code TVA : **absent** (`None`) = la
    /// valeur enregistrée gardée (un client qui ignore le champ n'efface pas un choix)
    /// ; `null` (`Some(None)`) = retour à « suivre la proposition » ; booléen = choix.
    #[serde(default, deserialize_with = "crate::extractors::present_or_null")]
    pub reverse_charge: Option<Option<bool>>,
    pub lines: Vec<CreateInvoiceLineRequest>,
    pub version: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListInvoicesQuery {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub contact_id: Option<i64>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date_from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date_to: Option<NaiveDate>,
    /// Story 21-6a (D10) — `all` (défaut, no-op) | `paused` | `not-paused`.
    #[serde(default)]
    pub paused: Option<PausedParam>,
    /// Story 99-4 (#1984) — `all` (défaut, aucune facture écartée) | `unpaid` |
    /// `overdue` | `paid`, de même sens que `GET /invoices/due-dates` (l'enum
    /// `PaymentStatusParam` est celui de l'échéancier). Une valeur inconnue est
    /// rejetée par serde → 400. Associé à `status=draft|cancelled`, un paiement
    /// autre que `all` est refusé par le service (400 `VALIDATION_ERROR`).
    #[serde(default)]
    pub payment_status: Option<PaymentStatusParam>,
    #[serde(default)]
    pub sort_by: Option<InvoiceSortBy>,
    #[serde(default)]
    pub sort_direction: Option<SortDirection>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceLineResponse {
    pub id: i64,
    pub invoice_id: i64,
    pub position: i32,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    pub line_total: Decimal,
    /// Compte de produit de la ligne (Story 16-1a). `null` sur un brouillon qui
    /// suit le compte par défaut de la société ; toujours renseigné sur une
    /// facture validée par ce binaire (matérialisation D2), sauf sur une ligne
    /// non chiffrée, qui n'en a jamais.
    pub revenue_account_id: Option<i64>,
    /// Type de la ligne (Story 49-1a) : `priced`, `comment` ou `heading`.
    pub line_type: LineType,
    /// Story 85-4a — le code TVA de la ligne (`null` sans code).
    pub vat_code_id: Option<i64>,
    /// Story 85-4a — le type du prix (`net`).
    pub price_type: PriceType,
    /// Story 80-5a — ce que la ligne facture sur la facture d'un bail ; `null`
    /// ailleurs. En lecture seule : un corps qui le porte est ignoré.
    pub lease_nature: Option<LeaseLineNature>,
    /// Story 85-4a (AC-4) — d'où vient le code (`entered`, `article`, `account`,
    /// `equivalence`), **non persisté** : présent dans la réponse de `POST` et de
    /// `PUT` pour une ligne codée à l'enregistrement, absent ailleurs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_code_source: Option<&'static str>,
    pub created_at: NaiveDateTime,
}

impl From<InvoiceLine> for InvoiceLineResponse {
    fn from(l: InvoiceLine) -> Self {
        Self {
            id: l.id,
            invoice_id: l.invoice_id,
            position: l.position,
            description: l.description,
            quantity: l.quantity,
            unit_price: l.unit_price,
            vat_rate: l.vat_rate,
            line_total: l.line_total,
            revenue_account_id: l.revenue_account_id,
            line_type: l.line_type,
            vat_code_id: l.vat_code_id,
            price_type: l.price_type,
            lease_nature: l.lease_nature,
            vat_code_source: None,
            created_at: l.created_at,
        }
    }
}

/// Une ligne du récapitulatif de TVA par taux (#151). `Decimal` → string JSON
/// (feature serde du workspace), cohérent avec les autres montants.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatBreakdownResponse {
    /// Taux en pourcent (ex. `"8.10"`).
    pub rate_percent: Decimal,
    /// Base HT cumulée des lignes à ce taux.
    pub base_ht: Decimal,
    /// Montant de TVA du taux, selon la règle de la pièce (Story 85-3).
    pub vat_amount: Decimal,
}

impl From<&TauxPied> for VatBreakdownResponse {
    fn from(t: &TauxPied) -> Self {
        Self {
            rate_percent: t.taux,
            base_ht: t.net,
            vat_amount: t.tva,
        }
    }
}

/// Un taux du pied en lecture (`footer.vatByRate[]`, Story 85-3, AC-10).
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FooterRateResponse {
    /// Taux en pourcent (`"8.10"`).
    pub rate: Decimal,
    /// Base hors taxe du taux.
    pub net: Decimal,
    /// TVA du taux, au centime.
    pub vat: Decimal,
    /// `net + vat`.
    pub gross: Decimal,
}

/// Le **pied** d'une facture ou d'un avoir en lecture (`footer`, Story 85-3,
/// AC-10) — noms partagés du fichier d'epic : net, TVA par taux (taux > 0
/// seulement, C-3-8), brut, arrondi aux 5 centimes, total à payer. Calculé par la
/// seule fonction du pied (`kesh_core::accounting::pied`), selon la règle de la
/// pièce ; `vatBreakdown` et `totalTtc` en sont tirés, jamais recalculés.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FooterResponse {
    pub net: Decimal,
    pub vat_by_rate: Vec<FooterRateResponse>,
    pub gross: Decimal,
    /// Arrondi aux 5 centimes : figé pour une pièce émise, **calculé** (aperçu
    /// d'après le réglage courant) pour un brouillon.
    pub rounding: Decimal,
    /// `gross + rounding`.
    pub total: Decimal,
}

impl From<&Pied> for FooterResponse {
    fn from(p: &Pied) -> Self {
        Self {
            net: p.net,
            vat_by_rate: p
                .taux_positifs()
                .map(|t| FooterRateResponse {
                    rate: t.taux,
                    net: t.net,
                    vat: t.tva,
                    gross: t.brut,
                })
                .collect(),
            gross: p.brut,
            rounding: p.arrondi,
            total: p.total,
        }
    }
}

/// L'original d'une facture créée comme émise ailleurs (`external`, Story 115-3b).
/// Les deux écarts valent original moins calcul de Kesh.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalResponse {
    pub total_incl_vat: Decimal,
    pub vat_total: Decimal,
    pub payment_reference: Option<String>,
    pub total_difference: Decimal,
    pub vat_difference: Decimal,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceResponse {
    pub id: i64,
    pub company_id: i64,
    pub contact_id: i64,
    pub invoice_number: Option<String>,
    pub status: String,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    pub total_amount: Decimal,
    /// TTC canonique (#246, Story 21-2a) — le montant réellement dû (QR, PDF,
    /// e-mail l'utilisent). `total_amount` reste le HT comptable (compat).
    /// Story 85-3 : égal à `footer.total` pour une pièce émise ; pour un
    /// brouillon, `footer.gross` (l'aperçu d'arrondi n'y entre pas, C-3-17).
    pub total_ttc: Decimal,
    /// Récapitulatif TVA par taux (#151), pour l'affichage « Sous-total HT →
    /// TVA {taux} % → Total TTC ». Vide si aucune ligne taxée (0 % / hors champ).
    /// Story 85-3 : tiré du pied (`footer.vatByRate`), jamais d'un second calcul.
    pub vat_breakdown: Vec<VatBreakdownResponse>,
    /// Story 85-3 (AC-10) — la règle d'arrondi de la TVA, figée sur la pièce
    /// (`per_line` pour les pièces d'avant l'Epic 85, `per_rate` pour les neuves).
    pub vat_rounding: VatRounding,
    /// Story 85-3 (AC-10) — le pied de la pièce (net, TVA par taux, brut, arrondi,
    /// total), selon sa règle.
    pub footer: FooterResponse,
    /// Story 25-4-c4-b (#494) — l'écart d'arrondi à 5 centimes : **figé** pour une
    /// facture émise (déjà compris dans `total_ttc`) ; pour un **brouillon**, un
    /// **aperçu** d'après le réglage courant (`rounding_is_preview`), que
    /// `total_ttc` n'inclut PAS — seule la fiche l'additionne, en « estimé ».
    pub rounding_amount: Decimal,
    pub rounding_is_preview: bool,
    pub journal_entry_id: Option<i64>,
    pub paid_at: Option<NaiveDateTime>,
    /// Story 20-3b1 — dernier envoi par e-mail (`null` = jamais envoyée) et
    /// destinataire snapshoté. Le renvoi écrase ces valeurs.
    pub emailed_at: Option<NaiveDateTime>,
    pub emailed_to: Option<String>,
    /// Projet analytique document-level (Epic 19). `null` = non taguée.
    pub project_id: Option<i64>,
    /// Story 21-6a (D10) — suspension des rappels. `null` = rappels actifs.
    /// Posé/levé par `PUT /invoices/{id}/dunning-pause|dunning-resume` (21-5a) ;
    /// exposé ici car une facture suspendue sort de la liste à rappeler et
    /// n'était jusqu'alors signalée par aucune surface de lecture.
    pub dunning_paused_at: Option<NaiveDateTime>,
    pub dunning_paused_note: Option<String>,
    /// Story 25-6-b (#387, AC 6) — instant et langue du PDF figé ; `None`
    /// tant que la facture n'a jamais été rendue depuis sa validation. Le
    /// chemin et l'empreinte ne sortent pas : ils ne servent qu'au serveur.
    pub pdf_frozen_at: Option<NaiveDateTime>,
    pub pdf_language: Option<String>,
    /// Story 115-1 (#1609) — `external` : la facture a été émise hors de Kesh et
    /// son PDF est l'original ; `kesh` pour toute autre.
    pub pdf_origin: PdfOrigin,
    /// Story 115-3b (#1609) — l'original d'une facture **créée** comme émise
    /// ailleurs ; absent des autres, même avec un `pdfOrigin` à `external`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external: Option<ExternalResponse>,
    /// Story 115-3b — `true` au `200` de `POST /invoices` : la même demande était
    /// déjà passée, rien n'a été créé. Absent de toute autre réponse.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub already_recorded: Option<bool>,
    /// Story 85-4a (AC-12) — pays et numéro TVA du client, **figés** à la
    /// validation (`null` pour un brouillon, ou si le contact n'en a pas).
    pub supply_country: Option<String>,
    pub customer_vat_number: Option<String>,
    /// Story 85-6b1 (AC-6) — la case « autoliquidation par le preneur » telle
    /// qu'enregistrée : `null` = suivre la proposition (brouillon ; facture validée
    /// avant l'Epic 85, lue décochée), sinon le choix ou la valeur figée.
    pub reverse_charge: Option<bool>,
    /// Story 80-5a — le lien au bail d'une facture préparée par le lot : le bail, le
    /// genre (`rent`, `statement`) et la période facturée. Les quatre, ou aucun.
    pub lease_id: Option<i64>,
    pub lease_kind: Option<LeaseKind>,
    pub lease_period_start: Option<NaiveDate>,
    pub lease_period_end: Option<NaiveDate>,
    /// Story 85-6b1 (AC-6) — la proposition de la case, calculée sur les codes des
    /// lignes et le contact du moment : rendue par `POST`, `PUT` et `GET` d'un
    /// **brouillon** seulement ; **absente** ailleurs (non calculée : l'absence se
    /// lit, un `false` mentirait).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reverse_charge_proposed: Option<bool>,
    /// Story 85-4a (AC-6) — les avertissements non bloquants de l'écriture
    /// (`POST`, `PUT`, validation) ; tableau vide si rien, **absent** du `GET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<serde_json::Value>>,
    /// Story 86-4a (AC-22, C-4-13) — la forme de l'écriture de vente
    /// (`"tdfn"` ou `"separate_vat"`), lue sur l'écriture par la règle de l'avoir
    /// et du solde ; rendue par le `GET` d'une facture émise seulement, **absente**
    /// d'un brouillon et des autres réponses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_form: Option<&'static str>,
    /// Story 86-4a (AC-22) — au moins une ligne de base de l'écriture de vente
    /// porte un code d'activité ; même présence que `sale_form`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_has_activity_code: Option<bool>,
    /// Story 86-4c (AC-20) — l'écriture de vente est TVA comprise (en TDFN, une
    /// base porte un code de vente à catégorie de taux, code d'activité ou non) ;
    /// même présence que `sale_form`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sale_vat_included: Option<bool>,
    /// Story 116-1 (AC-9) — le premier jour où un règlement est admis **avant** la
    /// date de la facture : un mois plus tôt pour un loyer sans TVA, validé et non
    /// soldé ; `null` pour toute autre facture. Calculé par le `GET` seulement,
    /// **absent** des autres réponses (l'absence se lit, un `null` mentirait).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_allowed_from: Option<Option<NaiveDate>>,
    /// P6 (review pass 2) : `is_overdue` calculé backend (source unique de
    /// vérité pour « aujourd'hui » — évite la désync TZ client/serveur).
    /// `true` ssi `status == 'validated' && paid_at IS NULL && due_date < today_utc`.
    pub is_overdue: bool,
    /// Story 24-2 (#371) — total déjà réglé, et ce qui reste dû.
    ///
    /// ⚠️ **`None` veut dire « non calculé ici », jamais « zéro ».** Ces deux
    /// montants exigent une lecture des règlements et de l'avoir ; les routes
    /// qui rendent une facture qu'on vient de créer ou de modifier ne la font
    /// pas, et rendre `0` à leur place affirmerait qu'aucun règlement n'existe
    /// — une affirmation fausse et silencieuse. **L'absence se lit, le zéro
    /// ment.** C'est la même discipline que le résiduel non stocké : ne jamais
    /// produire un chiffre qu'on n'a pas calculé.
    pub amount_settled: Option<Decimal>,
    pub amount_due: Option<Decimal>,
    /// Story 67-1a — les frais de rappel non encaissés (deux décimales, `0.00`
    /// sans rappel), rendus par le **détail** d'une facture seulement : la borne
    /// que l'écran du règlement lit, jamais recalculée côté client. Absent
    /// ailleurs (non calculé, même discipline que `amountDue`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unpaid_reminder_fees: Option<Decimal>,
    /// Story 72-6b (#2083) — rendu par `POST /invoices/{id}/validate` seulement :
    /// `true` si la validation a coché la case « Client » du contact. Absent ailleurs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_marked_client: Option<bool>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub lines: Vec<InvoiceLineResponse>,
    /// Le pied calculé (Story 85-3), gardé pour l'aperçu d'arrondi d'un
    /// brouillon ; jamais sérialisé (sa forme publique est `footer`).
    #[serde(skip)]
    pied: Pied,
    /// Les montants de l'original face au pied (Story 115-3b), pour le même aperçu.
    #[serde(skip)]
    comparaison: Option<ComparaisonExterne>,
}

impl InvoiceResponse {
    /// Renseigne les deux montants de la Story 24-2 : ce qui a été réglé, et ce
    /// qui reste dû.
    ///
    /// ⚠️ **Appelée seulement là où le calcul a réellement lieu.** Ailleurs les
    /// deux champs restent `None` — « non calculé », qui est vrai, plutôt que
    /// `0`, qui serait faux.
    pub(crate) fn with_settlement(mut self, settled: Decimal, due: Decimal) -> Self {
        self.amount_settled = Some(settled);
        self.amount_due = Some(due);
        self
    }

    /// Story 85-4a (AC-4, AC-6) — la réponse d'une **écriture** : les
    /// avertissements (`warnings`, tableau vide si rien) et, par ligne, la
    /// provenance de son code (`vatCodeSource`, non persistée).
    pub(crate) fn with_write_result(
        mut self,
        sources: &[Option<SourceProposition>],
        warnings: Vec<serde_json::Value>,
    ) -> Self {
        for (l, s) in self.lines.iter_mut().zip(sources) {
            l.vat_code_source = s.map(|s| s.as_str());
        }
        self.warnings = Some(warnings);
        self
    }

    /// Story 85-6b1 (AC-6) — la proposition de la case d'un **brouillon**
    /// (`reverseChargeProposed`), seulement là où elle est calculée.
    pub(crate) fn with_reverse_charge_proposed(mut self, proposee: bool) -> Self {
        self.reverse_charge_proposed = Some(proposee);
        self
    }

    /// Story 72-6b — renseigne `contactMarkedClient` (réponse de la validation seule).
    pub(crate) fn with_contact_marked_client(mut self, marked: bool) -> Self {
        self.contact_marked_client = Some(marked);
        self
    }

    /// Story 67-1a — renseigne les frais de rappel non encaissés (détail seul).
    pub(crate) fn with_unpaid_reminder_fees(mut self, fees: Decimal) -> Self {
        self.unpaid_reminder_fees = Some(fees);
        self
    }

    /// Story 25-4-c4-b (#494) — sur un **brouillon**, l'aperçu de l'arrondi à 5
    /// centimes d'après le réglage `round_to_5_centimes` : la règle du serveur
    /// (l'arrondi du pied, `ArrondiPied::Calcule`, Story 85-3), jamais recopiée
    /// dans le frontend. `footer.rounding` et `footer.total` portent l'aperçu ;
    /// `totalTtc` reste le brut (contrat de la 25-4-c4-b, C-3-17). Sans effet sur
    /// une facture émise, dont l'arrondi est figé.
    ///
    /// Story 115-3b : une facture émise ailleurs ne suit pas le réglage. Son total
    /// est celui de l'original tant que l'écart est admis, sinon le brut de Kesh.
    pub(crate) fn with_rounding_preview(mut self, round_to_5_centimes: bool) -> Self {
        if self.status == "draft" {
            let apercu = self.pied.avec_arrondi(match &self.comparaison {
                Some(c) => c.arrondi(),
                None => ArrondiPied::Calcule {
                    actif: round_to_5_centimes,
                },
            });
            self.rounding_amount = apercu.arrondi;
            self.rounding_is_preview = true;
            self.footer = FooterResponse::from(&apercu);
        }
        self
    }
}

/// Applique l'aperçu d'arrondi à une réponse qui rend un **brouillon** — lecture,
/// création, modification, **dévalidation** (Story 25-4-c4-b). Les réglages ne
/// sont lus que pour un brouillon. ⚠️ La dévalidation est le cas qui compte : la
/// fiche affiche sa réponse sans relire la facture.
async fn with_draft_rounding_preview(
    state: &AppState,
    response: InvoiceResponse,
) -> Result<InvoiceResponse, AppError> {
    if response.status != "draft" {
        return Ok(response);
    }
    // Lecture pure (revue de code P1, lentille B) : un `GET` ne doit rien écrire.
    let enabled = kesh_db::repositories::company_invoice_settings::round_to_5_centimes(
        &state.pool,
        response.company_id,
    )
    .await?;
    Ok(response.with_rounding_preview(enabled))
}

/// B3 (review pass 1 G2 B) : règle « en retard » centralisée — une seule
/// définition pour `InvoiceResponse`, `DueDateItemResponse` et le payment
/// status du CSV. Si la sémantique évolue (ex. délai de grâce), un seul
/// site à modifier.
pub fn is_invoice_overdue(
    status: &str,
    paid_at: Option<NaiveDateTime>,
    due_date: Option<NaiveDate>,
    today: NaiveDate,
) -> bool {
    status == "validated" && paid_at.is_none() && due_date.is_some_and(|d| d < today)
}

impl InvoiceResponse {
    /// `pub(crate)` : consommé aussi par `routes::invoice_email` (Story 20-3b1).
    ///
    /// `aujourd_hui` est la date du jour de Zurich, lue par la route sur
    /// l'horloge de l'état (Story 35-5b, #929) : elle décide `is_overdue`.
    pub(crate) fn from_parts(
        invoice: Invoice,
        lines: Vec<InvoiceLine>,
        aujourd_hui: NaiveDate,
    ) -> Result<Self, AppError> {
        let is_overdue = is_invoice_overdue(
            &invoice.status,
            invoice.paid_at,
            invoice.due_date,
            aujourd_hui,
        );
        // Story 85-3 (AC-8, AC-10) : le pied de la pièce, selon SA règle, arrondi
        // figé compris (Story 25-4-c4-a ; 0 pour un brouillon). `totalTtc`
        // (#246) et `vatBreakdown` (#151) en sont tirés.
        let pied = kesh_db::repositories::invoices::pied_de_facture(&invoice, &lines)?;
        let total_ttc = pied.total;
        let comparaison = kesh_db::repositories::invoices::comparaison_externe(&invoice, &lines)?;
        let external = comparaison.as_ref().map(|c| ExternalResponse {
            total_incl_vat: c.total_original,
            vat_total: c.tva_originale,
            payment_reference: invoice.external_payment_reference.clone(),
            total_difference: c.ecart_total(),
            vat_difference: c.ecart_tva(),
        });
        let vat_breakdown = pied
            .taux_positifs()
            .map(VatBreakdownResponse::from)
            .collect();
        Ok(Self {
            vat_rounding: invoice.vat_rounding,
            footer: FooterResponse::from(&pied),
            pied,
            comparaison,
            external,
            already_recorded: None,
            id: invoice.id,
            company_id: invoice.company_id,
            contact_id: invoice.contact_id,
            invoice_number: invoice.invoice_number,
            status: invoice.status,
            date: invoice.date,
            due_date: invoice.due_date,
            payment_terms: invoice.payment_terms,
            total_amount: invoice.total_amount,
            total_ttc,
            vat_breakdown,
            rounding_amount: invoice.rounding_amount,
            rounding_is_preview: false,
            journal_entry_id: invoice.journal_entry_id,
            paid_at: invoice.paid_at,
            emailed_at: invoice.emailed_at,
            emailed_to: invoice.emailed_to,
            project_id: invoice.project_id,
            dunning_paused_at: invoice.dunning_paused_at,
            dunning_paused_note: invoice.dunning_paused_note,
            pdf_frozen_at: invoice.pdf_frozen_at,
            pdf_language: invoice.pdf_language,
            pdf_origin: invoice.pdf_origin,
            supply_country: invoice.supply_country,
            customer_vat_number: invoice.customer_vat_number,
            reverse_charge: invoice.reverse_charge,
            lease_id: invoice.lease_id,
            lease_kind: invoice.lease_kind,
            lease_period_start: invoice.lease_period_start,
            lease_period_end: invoice.lease_period_end,
            reverse_charge_proposed: None,
            warnings: None,
            sale_form: None,
            sale_has_activity_code: None,
            sale_vat_included: None,
            settlement_allowed_from: None,
            is_overdue,
            amount_settled: None,
            amount_due: None,
            unpaid_reminder_fees: None,
            contact_marked_client: None,
            version: invoice.version,
            created_at: invoice.created_at,
            updated_at: invoice.updated_at,
            lines: lines.into_iter().map(InvoiceLineResponse::from).collect(),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceListItemResponse {
    pub id: i64,
    pub company_id: i64,
    pub contact_id: i64,
    pub contact_name: String,
    pub invoice_number: Option<String>,
    pub status: String,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    pub total_amount: Decimal,
    /// TTC canonique (#246, Story 21-2a) — colonne SQL calculée de la liste.
    pub total_ttc: Decimal,
    /// Story 25-4-b1 (#416) — total réglé et **reste dû**, **toujours
    /// calculés** dans une liste (forme jointe) : jamais `null` ici, à la
    /// différence de la fiche où `None` veut dire « non calculé ».
    pub amount_settled: Decimal,
    pub amount_due: Decimal,
    pub paid_at: Option<NaiveDateTime>,
    /// Story 21-6a (D10) — suspension des rappels, alimente le badge
    /// « suspendu » de la liste des factures et le filtre `paused`.
    ///
    /// Note : ce type est aussi celui de l'échéancier via l'alias
    /// `DueDateItemResponse` — les champs y sont donc présents sur le wire.
    /// C'est **voulu** (invariant anti-dissimulation D10 : une facture
    /// suspendue reste visible dans l'échéancier) ; seul l'affichage n'est
    /// pas ajouté à cette page en 21-6a.
    pub dunning_paused_at: Option<NaiveDateTime>,
    pub dunning_paused_note: Option<String>,
    /// Story 116-1 (AC-9) — comme sur la fiche ; toujours calculé dans une liste.
    pub settlement_allowed_from: Option<NaiveDate>,
    /// B22 (review pass 2 G2 B) : exposé sur la liste standard pour cohérence
    /// avec `InvoiceResponse` et `DueDateItemResponse` — le frontend ne doit
    /// jamais recalculer le statut overdue côté client (désync TZ possible).
    pub is_overdue: bool,
    /// Story 115-3b — `true` pour une facture créée comme émise ailleurs, absent
    /// des autres. `pdfOrigin` ne le dirait pas : une facture de Kesh peut avoir
    /// reçu son original.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_as_external: Option<bool>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl InvoiceListItemResponse {
    /// Un élément de liste, « échu » jugé au jour `aujourd_hui` — la date que le
    /// service a employée pour lire la page (Story 35-5b, #929) : une route ne
    /// relit pas l'horloge pour convertir ce qu'un service lui a rendu.
    fn depuis(
        i: InvoiceListItem,
        aujourd_hui: NaiveDate,
        reglables_d_avance: &HashMap<i64, NaiveDate>,
    ) -> Self {
        let is_overdue = is_invoice_overdue(&i.status, i.paid_at, i.due_date, aujourd_hui);
        Self {
            id: i.id,
            company_id: i.company_id,
            contact_id: i.contact_id,
            contact_name: i.contact_name,
            invoice_number: i.invoice_number,
            status: i.status,
            date: i.date,
            due_date: i.due_date,
            payment_terms: i.payment_terms,
            total_amount: i.total_amount,
            total_ttc: i.total_ttc,
            amount_settled: i.amount_settled,
            amount_due: i.amount_due,
            paid_at: i.paid_at,
            dunning_paused_at: i.dunning_paused_at,
            dunning_paused_note: i.dunning_paused_note,
            settlement_allowed_from: reglables_d_avance.get(&i.id).copied(),
            is_overdue,
            created_as_external: i.created_as_external.then_some(true),
            version: i.version,
            created_at: i.created_at,
            updated_at: i.updated_at,
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn normalize_optional(s: Option<String>) -> Option<String> {
    s.and_then(|v| {
        let t: String = v.trim().nfc().collect();
        if t.is_empty() { None } else { Some(t) }
    })
}

/// Story 85-4a (AC-3) — la forme d'une ligne reçue ([`validate_line_shape`]),
/// avec ses champs de codage : le code saisi reste sur la ligne
/// (`vat_code_id`), le type envoyé et l'article transitoire à côté, pour la
/// préparation du brouillon (`sale_documents_vat::preparer_brouillon`). Une
/// ligne non chiffrée qui porte `vatCodeId` ou `productId` est refusée en `400`
/// nommant la ligne (la contrainte de 85-2 la refuserait sinon en 500 SQL).
fn validate_line(
    req: CreateInvoiceLineRequest,
    index: usize,
) -> Result<LigneDeBrouillon, AppError> {
    let line = index + 1;
    let (vat_code_id, price_type, product_id) = (req.vat_code_id, req.price_type, req.product_id);
    if !req.line_type.is_priced() {
        for (present, field) in [
            (vat_code_id.is_some(), "vatCodeId"),
            (product_id.is_some(), "productId"),
        ] {
            if present {
                return Err(
                    DbError::VatDocumentRefused(RefusDocumentTva::UnpricedLineField {
                        line,
                        field,
                    })
                    .into(),
                );
            }
        }
    }
    let mut ligne = validate_line_shape(req, index)?;
    ligne.vat_code_id = vat_code_id;
    Ok(LigneDeBrouillon {
        ligne,
        price_type,
        product_id,
    })
}

fn validate_line_shape(
    req: CreateInvoiceLineRequest,
    index: usize,
) -> Result<NewInvoiceLine, AppError> {
    let description: String = req.description.trim().nfc().collect();
    if description.is_empty() {
        return Err(AppError::Validation(format!(
            "Ligne {} : la description est obligatoire",
            index + 1
        )));
    }
    if description.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(AppError::Validation(format!(
            "Ligne {} : description trop longue (max {MAX_DESCRIPTION_LEN})",
            index + 1
        )));
    }

    if !req.line_type.is_priced() {
        return validate_unpriced_line(req, description, index);
    }

    // Story 49-1a (D8) : les trois montants, optionnels à la désérialisation,
    // sont exigés d'une ligne chiffrée — un champ manquant rend `400` nommant la
    // ligne et le champ, et non plus le `422` de l'extracteur.
    let required = |v: Option<Decimal>, champ: &str| {
        v.ok_or_else(|| {
            AppError::Validation(format!("Ligne {} : {champ} est obligatoire", index + 1))
        })
    };
    let quantity = required(req.quantity, "la quantité")?;
    let unit_price = required(req.unit_price, "le prix unitaire")?;
    let vat_rate = required(req.vat_rate, "le taux de TVA")?;

    // Story 111-1 (#825) : planchers et plafonds sont les fonctions partagées de
    // `limits.rs` (la facture fournisseur les appelle aussi) ; **l'ordre de leurs
    // refus ne change pas** : plancher, échelle, plafond — la quantité, puis le
    // prix, puis le total de ligne.
    check_quantity_positive(index, quantity)?;
    if !scale_within(&quantity, MAX_DECIMAL_SCALE) {
        return Err(line_scale_error(index, "la quantité"));
    }
    check_quantity_max(index, quantity)?;

    check_unit_price_non_negative(index, unit_price)?;
    if !scale_within(&unit_price, MAX_DECIMAL_SCALE) {
        return Err(line_scale_error(index, "le prix unitaire"));
    }
    check_unit_price_max(index, unit_price)?;

    // Anti-overflow : `qty × unit_price` reste sous `MAX_LINE_TOTAL`. Le plafond
    // du nombre de lignes de la facture client (`MAX_LINES`) borne la somme.
    check_line_total_max(index, quantity, unit_price)?;

    Ok(NewInvoiceLine {
        description,
        quantity,
        unit_price,
        vat_rate,
        // Story 16-1a : aucune validation ici — la conformité du compte
        // (société, actif, type `Revenue`, imputable) exige un aller-retour DB
        // et se fait en une seule requête batchée côté repository, dans la
        // transaction. Valider ligne par ligne ici ferait jusqu'à 200 requêtes.
        revenue_account_id: req.revenue_account_id,
        line_type: LineType::Priced,
        // Story 85-4a : code et type posés par `validate_line` et la
        // préparation du brouillon.
        vat_code_id: None,
        price_type: Default::default(),
    })
}

/// Ligne non chiffrée (`comment`, `heading` — Story 49-1a, D8, D9) : la
/// description seule ; quantité, prix et taux **absents ou nuls**, aucun
/// compte. Puis **la garde** : un type que [`LineType::open_to_api`] ne
/// retient pas (`heading` jusqu'à la Story 49-3 ; `comment` est ouvert depuis
/// la Story 49-1c) est refusé, avant toute écriture et avant toute lecture des
/// taux de TVA (`controler_les_taux`, qui suit `validate_lines` et ne reçoit que
/// les taux des lignes chiffrées, [`taux_des_lignes_chiffrees`]).
fn validate_unpriced_line(
    req: CreateInvoiceLineRequest,
    description: String,
    index: usize,
) -> Result<NewInvoiceLine, AppError> {
    let line_type = req.line_type;
    let neutral = |v: Option<Decimal>, champ: &str| match v {
        None => Ok(()),
        Some(d) if d.is_zero() => Ok(()),
        Some(_) => Err(AppError::Validation(format!(
            "Ligne {} : une ligne de type {line_type} ne porte pas {champ}",
            index + 1
        ))),
    };
    neutral(req.quantity, "de quantité")?;
    neutral(req.unit_price, "de prix unitaire")?;
    neutral(req.vat_rate, "de taux de TVA")?;
    if req.revenue_account_id.is_some() {
        return Err(AppError::Validation(format!(
            "Ligne {} : une ligne de type {line_type} ne porte pas de compte de produit",
            index + 1
        )));
    }
    if !line_type.open_to_api() {
        return Err(AppError::Validation(format!(
            "Ligne {} : le type de ligne {line_type} n'est pas encore disponible",
            index + 1
        )));
    }
    Ok(NewInvoiceLine {
        description,
        quantity: Decimal::ZERO,
        unit_price: Decimal::ZERO,
        vat_rate: Decimal::ZERO,
        revenue_account_id: None,
        line_type,
        // Story 85-2 : une ligne non chiffrée ne porte pas de code
        // (`chk_invoice_lines_unpriced_no_vat_code`).
        vat_code_id: None,
        price_type: Default::default(),
    })
}

/// Les taux de TVA à contrôler à la date de la facture ([`controler_les_taux`]) :
/// ceux des **seules lignes chiffrées** (Story 49-1c, D4). Une ligne non chiffrée
/// porte un taux neutre (`0`) qui n'est pas un taux appliqué : le soumettre ferait
/// refuser une facture à commentaire dans une société dont le taux 0 % est
/// désactivé, ou à une date qu'aucun taux ne couvre. Une facture faite de lignes
/// non chiffrées seules rend une liste vide, que le contrôle accepte. Seul point
/// de collecte, pour la création et la modification.
fn taux_des_lignes_chiffrees(lines: &[NewInvoiceLine]) -> Vec<Decimal> {
    lines
        .iter()
        .filter(|l| l.line_type.is_priced())
        .map(|l| l.vat_rate)
        .collect()
}

/// Story tva1-2a (#395, AC-4) — les taux des lignes chiffrées, **à la date
/// reçue** de la facture (un `PUT` qui change la date est jugé à la nouvelle),
/// par le contrôle unique du dépôt : refus `400 VAT_RATE_NOT_VALID_AT_DATE`,
/// `basis = "documentDate"`, avant toute écriture.
pub(super) async fn controler_les_taux(
    state: &AppState,
    company_id: i64,
    date: NaiveDate,
    lines: &[NewInvoiceLine],
) -> Result<(), AppError> {
    vat_rates::ensure_rates_valid(
        &state.pool,
        company_id,
        kesh_core::accounting::juridiction::Juridiction::CH,
        vat_rates::PorteeTaux::ALaDate(date),
        VatRateBasis::DocumentDate,
        &taux_des_lignes_chiffrees(lines),
    )
    .await?;
    Ok(())
}

fn validate_payment_terms(pt: Option<String>) -> Result<Option<String>, AppError> {
    let norm = normalize_optional(pt);
    if let Some(ref s) = norm
        && s.chars().count() > MAX_PAYMENT_TERMS_LEN
    {
        return Err(AppError::Validation(format!(
            "Les conditions de paiement doivent faire au plus {MAX_PAYMENT_TERMS_LEN} caractères"
        )));
    }
    Ok(norm)
}

/// Vérifie le scoping du contact et **retourne l'entité** (Story 21-1) —
/// le contact y est déjà chargé, `create_invoice` lit ses conditions de
/// paiement (#245) sans second fetch.
///
/// Story 80-1a : enveloppe de la garde partagée
/// [`crate::contact_guard::contact_of_company`], qui rend un refus neutre ; la
/// facture le traduit en ses messages et son `VALIDATION_ERROR`, inchangés.
async fn ensure_contact_belongs_to_company(
    state: &AppState,
    contact_id: i64,
    company_id: i64,
) -> Result<kesh_db::entities::contact::Contact, AppError> {
    use crate::contact_guard::{ContactRefusal, contact_of_company};
    match contact_of_company(&state.pool, contact_id, company_id).await? {
        Ok(c) => Ok(c),
        Err(ContactRefusal::Unknown) => Err(AppError::Validation("Contact introuvable".into())),
        Err(ContactRefusal::Archived) => Err(AppError::Validation("Contact archivé".into())),
    }
}

/// Message d'erreur `due_date < date` (#245) — clé FTL ×4 langues.
fn due_date_before_date_error() -> AppError {
    AppError::Validation(crate::errors::t(
        "error-invoice-due-date-before-date",
        "L'échéance ne peut pas être antérieure à la date de la facture",
    ))
}

fn validate_lines(reqs: Vec<CreateInvoiceLineRequest>) -> Result<Vec<LigneDeBrouillon>, AppError> {
    if reqs.is_empty() {
        return Err(AppError::Validation(
            "Une facture doit contenir au moins une ligne".into(),
        ));
    }
    if reqs.len() > MAX_LINES {
        return Err(AppError::Validation(format!(
            "Une facture doit contenir au plus {MAX_LINES} lignes"
        )));
    }
    reqs.into_iter()
        .enumerate()
        .map(|(i, l)| validate_line(l, i))
        .collect()
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

pub async fn list_invoices(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListInvoicesQuery>,
) -> Result<Json<ListResponse<InvoiceListItemResponse>>, AppError> {
    // Story 32-4b — la lecture, sa validation et ses bornes passent par le
    // service (`services::factures::lister`).
    let demande = DemandeListeFactures {
        search: params.search,
        status: params.status,
        contact_id: params.contact_id,
        date_from: params.date_from,
        date_to: params.date_to,
        paused: params.paused.map(PausedFilter::from),
        payment_status: params.payment_status.map(PaymentStatusFilter::from),
        sort_by: params.sort_by,
        sort_direction: params.sort_direction,
        limit: params.limit,
        offset: params.offset,
    };
    let acces = ContexteAcces::depuis_api(&current_user);
    let lecture = state.lecture();
    let liste = factures::lister(&acces, &lecture, demande).await?;
    // Story 35-5b : « échue » au jour que le service a lu, sans relire l'horloge.
    let aujourd_hui = liste.aujourd_hui;
    let result = liste.page;
    let ids: Vec<i64> = result.items.iter().map(|i| i.id).collect();
    let d_avance = factures::reglables_d_avance(&acces, &lecture, &ids).await?;
    Ok(Json(ListResponse {
        items: result
            .items
            .into_iter()
            .map(|i| InvoiceListItemResponse::depuis(i, aujourd_hui, &d_avance))
            .collect(),
        total: result.total,
        limit: result.limit,
        offset: result.offset,
    }))
}

pub async fn get_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<InvoiceResponse>, AppError> {
    Ok(Json(
        lire_la_fiche(&state.lecture(), &current_user, id).await?,
    ))
}

/// La fiche d'une facture, telle que la rendent `GET /invoices/{id}` et le `200`
/// d'un envoi répété (Story 115-3b).
async fn lire_la_fiche(
    lecture: &Lecture,
    current_user: &CurrentUser,
    id: i64,
) -> Result<InvoiceResponse, AppError> {
    // Story 32-4b — la fiche, le réglé, le reste dû et, pour un brouillon, le
    // réglage d'arrondi passent par le service (`services::factures::detail`) ;
    // l'aperçu se compose ici, sans relire le réglage.
    let fiche = factures::detail(&ContexteAcces::depuis_api(current_user), lecture, id).await?;
    // Story 85-6b1 (AC-6) — la proposition de la case d'un brouillon, sur le contact
    // du moment et les codes des lignes ; rien pour une facture émise.
    let proposee = factures::proposition_d_autoliquidation(
        &ContexteAcces::depuis_api(current_user),
        lecture,
        &fiche,
    )
    .await?;
    // Story 86-4a (AC-22) — la forme de l'écriture de vente, facture émise seulement.
    let forme_vente =
        factures::forme_de_la_vente(&ContexteAcces::depuis_api(current_user), lecture, &fiche)
            .await?;
    // Story 116-1 (AC-9) — le premier jour de règlement d'un loyer.
    let d_avance = factures::reglables_d_avance(
        &ContexteAcces::depuis_api(current_user),
        lecture,
        &[fiche.facture.id],
    )
    .await?;
    // Story 35-5b : « échue » au jour que le service a lu (D1).
    let mut response = InvoiceResponse::from_parts(fiche.facture, fiche.lignes, fiche.aujourd_hui)?
        .with_settlement(fiche.montant_regle, fiche.reste_du)
        .with_unpaid_reminder_fees(fiche.frais_non_encaisses);
    response.settlement_allowed_from = Some(d_avance.get(&response.id).copied());
    if let Some(p) = proposee {
        response = response.with_reverse_charge_proposed(p);
    }
    if let Some(forme) = forme_vente {
        response.sale_form = Some(forme.as_str());
        response.sale_has_activity_code = Some(forme.a_un_code_d_activite());
        response.sale_vat_included = Some(forme.a_une_tva_comprise());
    }
    Ok(match fiche.arrondi_5_centimes {
        Some(arrondi) => response.with_rounding_preview(arrondi),
        None => response,
    })
}

/// Le numéro d'une facture émise ailleurs est-il déjà enregistré (Story 115-3b,
/// AC3) ? La même demande rend la facture dans son état du moment, `200` et
/// `alreadyRecorded`, sans rien écrire ; un numéro pris par une autre demande, ou
/// par une facture de Kesh, est refusé. `None` : le numéro est libre.
async fn deja_enregistree(
    state: &AppState,
    current_user: &CurrentUser,
    original: &ExternalOriginal,
) -> Result<Option<(StatusCode, Json<InvoiceResponse>)>, AppError> {
    let Some(facture) =
        invoices::find_by_number(&state.pool, current_user.company_id, &original.number).await?
    else {
        return Ok(None);
    };
    if facture.external_request_sha256.as_deref() != Some(original.request_sha256.as_str()) {
        return Err(AppError::InvoiceExternalNumberTaken {
            invoice_id: facture.id,
        });
    }
    let mut fiche = lire_la_fiche(&state.lecture(), current_user, facture.id).await?;
    fiche.already_recorded = Some(true);
    Ok(Some((StatusCode::OK, Json(fiche))))
}

pub async fn create_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateInvoiceRequest>,
) -> Result<(StatusCode, Json<InvoiceResponse>), AppError> {
    borner(req.date, "date")?;
    borner_opt(req.due_date, "dueDate")?;
    // Story 115-3b : une facture émise ailleurs se cherche par son numéro AVANT
    // tout autre contrôle : un envoi répété rend sa facture même si le client a été
    // archivé depuis, ou si le format de Kesh a changé.
    let original = super::invoice_external::lire(&req)?;
    if let Some(o) = &original {
        if let Some(reponse) = deja_enregistree(&state, &current_user, o).await? {
            return Ok(reponse);
        }
        if let Some(format) = invoices::number_format_reaching(
            &state.pool,
            current_user.company_id,
            &o.number,
            req.date,
        )
        .await?
        {
            return Err(AppError::InvoiceExternalNumberInSequence {
                number: o.number.clone(),
                format,
            });
        }
    }
    let company = get_company_for(&current_user, &state.pool).await?;

    let contact = ensure_contact_belongs_to_company(&state, req.contact_id, company.id).await?;
    let recues = validate_lines(req.lines)?;
    // Story 85-4a (AC-3 à AC-5) : les lignes telles qu'elles seront écrites —
    // code saisi contrôlé, proposition posée si compatible, taux du code.
    let prepare = preparer_les_lignes(
        &state,
        company.id,
        req.date,
        &contact,
        recues,
        req.reverse_charge,
    )
    .await?;
    controler_les_taux(&state, current_user.company_id, req.date, &prepare.lignes).await?;
    let payment_terms = validate_payment_terms(req.payment_terms)?;

    // #245 : défauts depuis les conditions de paiement du contact — les
    // valeurs explicites du client ne sont JAMAIS écrasées.
    // due_date absente : date + délai (jours) du contact, sinon date (défaut
    // historique Review P6). payment_terms absent : libellé auto-généré dans
    // la langue du contact (fallback langue d'instance).
    //
    // Review Pass 1 ECH-2 : le libellé n'est généré que si l'échéance vient
    // AUSSI du délai du contact (due_date absente de la requête) — sinon un
    // client API envoyant une dueDate explicite à 9 jours recevrait un
    // « Payable à 30 jours net » incohérent, imprimé sur le PDF.
    let due_from_contact_days =
        req.due_date.is_none() && contact.default_payment_terms_days.is_some();
    let due_date = match req.due_date {
        Some(d) => d,
        None => match contact.default_payment_terms_days {
            // Review Pass 1 BH-1 : `+ Duration` panique sur overflow chrono
            // (date proche de NaiveDate::MAX acceptée par serde) → checked.
            Some(days) => req
                .date
                .checked_add_signed(chrono::Duration::days(i64::from(days)))
                .ok_or_else(|| {
                    AppError::Validation(
                        "Date de facture trop éloignée pour calculer l'échéance".into(),
                    )
                })?,
            None => req.date,
        },
    };
    // Story 33-4 (AC-13) : `date + délai` peut sortir de la plage que
    // `checked_add_signed` admet encore ; la base écrirait `NULL` sans erreur.
    borner(due_date, "dueDate")?;
    let payment_terms = payment_terms.or_else(|| {
        if !due_from_contact_days {
            return None;
        }
        contact.default_payment_terms_days.map(|days| {
            let language = crate::routes::invoice_email::resolve_language(&contact, &company);
            crate::routes::contacts::payment_terms_label(
                days,
                Locale::from(language.as_str()),
                &state.i18n,
            )
        })
    });

    // #245 : validation sur la valeur FINALE (une échéance calculée est
    // toujours ≥ date car days ≥ 0 — seule une valeur explicite peut échouer).
    if due_date < req.date {
        return Err(due_date_before_date_error());
    }

    let new = NewInvoice {
        company_id: company.id,
        contact_id: req.contact_id,
        date: req.date,
        due_date: Some(due_date),
        payment_terms,
        project_id: req.project_id,
        // Story 85-3 (AC-9) : toute pièce neuve arrondit sa TVA par taux — site
        // unique du choix, la constante de kesh-core (C-3-9).
        vat_rounding: VatRounding::POUR_UNE_PIECE_NEUVE,
        // Story 85-6b1 (AC-6) : le choix de la requête, tel quel.
        reverse_charge: req.reverse_charge,
        lines: prepare.lignes.clone(),
    };

    // Story 48-12a (#975, D3ter, décision de Guy du 2026-11-19) — rejouée sur
    // interblocage : avec un projet, la création tient la sentinelle `companies`
    // et le projet en exclusif avant de demander le contact (clé étrangère de
    // l'`INSERT`) ; la création, la complétion et la modification d'une facture
    // fournisseur tiennent ce contact en exclusif avant de demander `companies`
    // ou le projet. Le cycle reste possible ; il ne rend plus de `500`.
    // `invoices::create` ouvre sa propre transaction et n'écrit rien hors
    // d'elle : un rejeu ne double rien.
    let cree = kesh_db::retry::retry_on_deadlock("invoices::create", || async {
        match &original {
            Some(o) => {
                invoices::create_external(
                    &state.pool,
                    current_user.acteur(),
                    new.clone(),
                    o.clone(),
                    &prepare.avertissements,
                )
                .await
            }
            None => invoices::create_avec_avertissements(
                &state.pool,
                current_user.acteur(),
                new.clone(),
                &prepare.avertissements,
            )
            .await
            .map(|(facture, lignes)| (facture, lignes, prepare.avertissements.clone())),
        }
    })
    .await;
    let (invoice, persisted_lines, avertissements) = match (cree, &original) {
        (Ok(cree), _) => cree,
        // Story 115-3b : un envoi simultané a pris le numéro ; la transaction est
        // annulée, sa facture se lit. Disparue entre-temps : le conflit générique.
        (Err(e), Some(o)) if e.names_unique_key("uq_invoices_number") => {
            return deja_enregistree(&state, &current_user, o)
                .await?
                .ok_or_else(|| e.into());
        }
        (Err(e), _) => return Err(e.into()),
    };
    Ok((
        StatusCode::CREATED,
        Json(
            with_draft_rounding_preview(
                &state,
                InvoiceResponse::from_parts(invoice, persisted_lines, state.horloge.aujourd_hui())?
                    .with_write_result(&prepare.sources, avertissements)
                    .with_reverse_charge_proposed(prepare.reverse_charge_proposee),
            )
            .await?,
        ),
    ))
}

/// Story 85-4a (AC-3 à AC-5, AC-12) — la préparation des lignes d'un brouillon
/// par le dépôt, le client lu sur le contact du moment (rien n'est figé avant la
/// validation).
pub(super) async fn preparer_les_lignes(
    state: &AppState,
    company_id: i64,
    date: NaiveDate,
    contact: &kesh_db::entities::contact::Contact,
    recues: Vec<LigneDeBrouillon>,
    reverse_charge: Option<bool>,
) -> Result<BrouillonPrepare, AppError> {
    Ok(sale_documents_vat::preparer_brouillon(
        &state.pool,
        company_id,
        date,
        &ClientDuDocument {
            pays: contact.address_country.clone(),
            numero_tva: contact.vat_number.clone(),
        },
        recues,
        reverse_charge,
    )
    .await?)
}

pub async fn update_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateInvoiceRequest>,
) -> Result<Json<InvoiceResponse>, AppError> {
    borner(req.date, "date")?;
    borner_opt(req.due_date, "dueDate")?;
    let company = get_company_for(&current_user, &state.pool).await?;

    // #245 : à l'update, AUCUN pré-remplissage depuis le contact (on édite
    // une facture existante) — le retour de l'entité est ignoré.
    // Story 85-4a (AC-12) : le contact sert à l'avertissement pays du brouillon.
    let contact = ensure_contact_belongs_to_company(&state, req.contact_id, company.id).await?;
    let recues = validate_lines(req.lines)?;
    // Story 85-6b1 (C-6b-7, revue de code P1 L-7) : la case **effective** du `PUT` —
    // absente du corps, la valeur enregistrée, lue scopée par société. Sans course :
    // lue à une autre version que `req.version`, le dépôt refuse ce `PUT` (`409`).
    let reverse_charge = match req.reverse_charge {
        Some(choix) => choix,
        None => invoices::find_by_id(&state.pool, company.id, id)
            .await?
            .and_then(|f| f.reverse_charge),
    };
    // Story 85-4a (AC-3 à AC-5, C-4a-21) : les lignes telles qu'elles seront
    // écrites, que le comparateur no-op du dépôt juge (une ligne re-proposée au
    // code déjà enregistré reste un no-op ; code et type portés depuis la
    // requête, jamais remis à zéro).
    let prepare = preparer_les_lignes(
        &state,
        company.id,
        req.date,
        &contact,
        recues,
        reverse_charge,
    )
    .await?;
    // Story tva1-2a (AC-4) : jugé à la date reçue, la nouvelle si elle change ;
    // avant le statut (un `PUT` sur une facture validée à un taux hors de sa
    // date rend ce refus, non `409`).
    controler_les_taux(&state, current_user.company_id, req.date, &prepare.lignes).await?;
    let payment_terms = validate_payment_terms(req.payment_terms)?;

    // Review P6 : défaut due_date = invoice.date si non fournie (Scope §12).
    let due_date = req.due_date.unwrap_or(req.date);

    // #245 : validation `due_date >= date`, mais SEULEMENT si la paire
    // (date, due_date) change par rapport à la facture stockée — une facture
    // legacy avec échéance antérieure à sa date reste éditable sur ses
    // autres champs (fetch scopé uniquement sur le chemin d'échec, rare).
    if due_date < req.date {
        let stored = invoices::find_by_id_with_lines(&state.pool, company.id, id)
            .await?
            .ok_or(AppError::Database(DbError::NotFound))?
            .0;
        let pair_unchanged = stored.date == req.date && stored.due_date == Some(due_date);
        if !pair_unchanged {
            return Err(due_date_before_date_error());
        }
    }

    let changes = InvoiceUpdate {
        contact_id: req.contact_id,
        date: req.date,
        due_date: Some(due_date),
        payment_terms,
        project_id: req.project_id,
        // Story 85-6b1 (C-6b-7) : absent = valeur gardée, `null` = proposition.
        reverse_charge,
        lines: prepare.lignes.clone(),
    };

    // Story 48-12a (#975, D3ter, décision de Guy du 2026-11-19) — rejouée sur
    // interblocage : une modification qui pose un projet non nul neuf prend la
    // sentinelle `companies` et le projet en exclusif, puis, si le contact
    // change, demande ce contact ; une facture fournisseur du même contact le
    // tient en exclusif et demande `companies` ou le projet. `invoices::update`
    // ouvre sa propre transaction : un rejeu ne double rien.
    let (invoice, persisted_lines) = kesh_db::retry::retry_on_deadlock("invoices::update", || {
        invoices::update_avec_avertissements(
            &state.pool,
            company.id,
            id,
            req.version,
            current_user.acteur(),
            changes.clone(),
            &prepare.avertissements,
        )
    })
    .await?;
    Ok(Json(
        with_draft_rounding_preview(
            &state,
            InvoiceResponse::from_parts(invoice, persisted_lines, state.horloge.aujourd_hui())?
                .with_write_result(&prepare.sources, prepare.avertissements)
                .with_reverse_charge_proposed(prepare.reverse_charge_proposee),
        )
        .await?,
    ))
}

pub async fn delete_invoice(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    invoices::delete(&state.pool, company.id, id, current_user.user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Refuse, avant toute écriture, un **brouillon** dont une ligne ne tient pas sur une page
/// de son PDF, si `concerne` le retient : la validation, seule ou en lot (Story
/// 80-5a-bis). Une facture absente ou d'un autre statut passe : la validation la juge.
pub(crate) async fn controler_la_capacite(
    state: &AppState,
    company_id: i64,
    id: i64,
    concerne: impl Fn(&Invoice) -> bool,
) -> Result<(), AppError> {
    if let Some((facture, lignes)) =
        invoices::find_by_id_with_lines(&state.pool, company_id, id).await?
        && facture.status == "draft"
        // Story 115-3b : Kesh ne rend jamais le PDF d'une facture émise ailleurs.
        && facture.external_request_sha256.is_none()
        && concerne(&facture)
    {
        crate::routes::invoice_pdf_service::controler_la_capacite_du_pdf(&lignes)?;
    }
    Ok(())
}

/// `POST /api/v1/invoices/:id/validate` (Story 5.2 — comptable_routes).
///
/// Transition atomique `draft → validated` : attribue un numéro,
/// génère l'écriture comptable, persiste. Renvoie la facture
/// validée (incluant `invoiceNumber`, `journalEntryId`, statut).
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e1, #536) par l'enveloppe
/// `DbError` [`kesh_db::retry::retry_on_deadlock`].
///
/// **Pose du rôle « client »** (Story 72-6b, #2083) : la validation coche la case
/// « Client » du contact qui ne l'avait pas ; la réponse porte `contactMarkedClient`.
///
/// **Capacité du PDF** (Story 49-4a, #1364 ; fix-1374, #1374) : le PDF se rend sur
/// autant de pages qu'il en faut ; un brouillon dont une ligne est plus haute qu'une
/// page entière est refusé **avant** la transaction (`400 INVOICE_LINES_DO_NOT_FIT_PDF`),
/// sans rien écrire — ni statut, ni numéro, ni écriture, ni version, ni compteur. Une
/// pièce absente ou qui n'est pas un brouillon laisse parler `validate_invoice` (404,
/// 409).
///
/// **Statut TVA** (Story 87-8) : corps **facultatif** `{ "acknowledgeVatStatus": bool }`,
/// lu en octets sans regarder le `Content-Type`
/// ([`super::reconciliation::booleen_facultatif_du_corps`]) — absent, la facture se
/// valide avec l'avertissement ; `false`, `409 VAT_STATUS_TO_CONFIRM` ; `true`, validée.
///
/// ⚠️ Course assumée : un `PUT` concurrent du brouillon entre ce contrôle et la
/// transaction peut faire valider une ligne non contrôlée ; le rendu la refuse alors.
pub async fn validate_invoice_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    body: axum::body::Bytes,
) -> Result<Json<InvoiceResponse>, AppError> {
    let accord = super::reconciliation::booleen_facultatif_du_corps(&body, "acknowledgeVatStatus")?;
    let company = get_company_for(&current_user, &state.pool).await?;
    controler_la_capacite(&state, company.id, id, |_| true).await?;
    // Review P3 : utiliser directement le résultat transactionnel au lieu
    // d'un re-fetch post-commit (évite une fenêtre de race + DB roundtrip).
    let validated = kesh_db::retry::retry_on_deadlock("invoices::validate", || {
        invoices::validate_invoice_confirmed(
            &state.pool,
            company.id,
            id,
            current_user.acteur(),
            accord,
        )
    })
    .await?;
    // Story 85-4a (AC-6) : les avertissements de la validation ; aucune
    // provenance de code (la validation n'en pose aucun, C-4a-7).
    // Story 72-6b : `contactMarkedClient` (rôle client ajouté au contact).
    Ok(Json(
        InvoiceResponse::from_parts(
            validated.invoice,
            validated.lines,
            state.horloge.aujourd_hui(),
        )?
        .with_write_result(&[], validated.warnings)
        .with_contact_marked_client(validated.client_role_added),
    ))
}

/// Corps de `POST /api/v1/invoices/{id}/unvalidate` (Story 25-2-b-1, #440).
///
/// ⚠️ La **validation** n'exige aucun corps ; la dévalidation en exige un,
/// parce qu'elle porte le **verrou optimiste** — convention du dépôt, comme
/// `UpdateInvoiceRequest.version` et la contre-passation d'écriture.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnvalidateInvoiceRequest {
    pub version: i32,
}

/// `POST /api/v1/invoices/{id}/unvalidate` — dévalide une facture.
///
/// Elle repasse en **brouillon**, **garde son numéro**, et son écriture
/// comptable est supprimée. Deux sorties ensuite, toutes deux par des chemins
/// existants : l'effacer (brouillon), ou la corriger et la revalider — qui
/// reprendra le même numéro.
///
/// # Rôle et clés API
///
/// Montée dans `comptable_routes` : **Administrateur et Comptable**, arbitrage
/// de Guy du 2026-09-19 — *qui peut valider peut dévalider*. ⚠️ **Les clés API y
/// passent**, comme pour la validation (une clé API peut annuler la validation) :
/// c'est un **élargissement**, jusqu'ici aucune
/// clé ne pouvait détruire l'écriture d'une facture. Une clé `read` reste
/// refusée par le gate de portée, sur la méthode.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe `DbError`
/// [`kesh_db::retry::retry_on_deadlock`].
pub async fn unvalidate_invoice_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(payload): Json<UnvalidateInvoiceRequest>,
) -> Result<Json<InvoiceResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    // ⛔ Le résultat TRANSACTIONNEL, jamais un re-fetch post-commit — même
    // raison qu'à la validation (`validate_invoice_handler`, « Review P3 ») :
    // entre le commit et une seconde lecture, une suppression concurrente du
    // brouillon rendrait un `404` sur une mutation déjà faite et auditée.
    let (invoice, lines) = kesh_db::retry::retry_on_deadlock("invoices::unvalidate", || {
        invoices::unvalidate(
            &state.pool,
            company.id,
            id,
            current_user.acteur(),
            payload.version,
        )
    })
    .await?;
    Ok(Json(
        with_draft_rounding_preview(
            &state,
            InvoiceResponse::from_parts(invoice, lines, state.horloge.aujourd_hui())?,
        )
        .await?,
    ))
}

// ---------------------------------------------------------------------------
// Story 5.4 — Échéancier factures
// ---------------------------------------------------------------------------

const MAX_EXPORT_ROWS: i64 = 10_000;

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PaymentStatusParam {
    All,
    Paid,
    Unpaid,
    Overdue,
}

impl From<PaymentStatusParam> for PaymentStatusFilter {
    fn from(p: PaymentStatusParam) -> Self {
        match p {
            PaymentStatusParam::All => PaymentStatusFilter::All,
            PaymentStatusParam::Paid => PaymentStatusFilter::Paid,
            PaymentStatusParam::Unpaid => PaymentStatusFilter::Unpaid,
            PaymentStatusParam::Overdue => PaymentStatusFilter::Overdue,
        }
    }
}

/// Story 21-6a (D10) — valeur du query param `?paused=` de `GET /invoices`.
///
/// Kebab-case sur le wire (`all` | `paused` | `not-paused`), calqué sur
/// `PaymentStatusParam` : c'est le précédent d'un enum de **filtre**. Une
/// valeur inconnue est rejetée par serde → 400, aucune validation handler.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PausedParam {
    All,
    Paused,
    NotPaused,
}

impl From<PausedParam> for PausedFilter {
    fn from(p: PausedParam) -> Self {
        match p {
            PausedParam::All => PausedFilter::All,
            PausedParam::Paused => PausedFilter::Paused,
            PausedParam::NotPaused => PausedFilter::NotPaused,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDueDatesQuery {
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub contact_id: Option<i64>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date_from: Option<NaiveDate>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub date_to: Option<NaiveDate>,
    #[serde(default, deserialize_with = "crate::dates_recues::date_opt")]
    pub due_before: Option<NaiveDate>,
    #[serde(default)]
    pub payment_status: Option<PaymentStatusParam>,
    #[serde(default)]
    pub sort_by: Option<InvoiceSortBy>,
    #[serde(default)]
    pub sort_direction: Option<SortDirection>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

/// B22 (review pass 2 G2 B) : `is_overdue` est désormais porté par
/// `InvoiceListItemResponse` directement (cohérence avec la liste standard).
/// Le wrapper historique est supprimé pour éviter une collision serde
/// `#[serde(flatten)]` sur la même clé `isOverdue`.
pub type DueDateItemResponse = InvoiceListItemResponse;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DueDatesResponse {
    pub items: Vec<DueDateItemResponse>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
    pub summary: DueDatesSummary,
}

// ⚠️ **`MarkPaidRequest`, `UnmarkPaidRequest` et `validate_version` sont
// supprimés avec leurs routes (Story 24-3, #372).** `validate_version` ne
// servait qu'à ces deux-là. Depuis la Story 34-5 (#951), le règlement exige la
// `version` de la facture (`SettleInvoiceRequest`), comparée sous verrou par le
// repository : un second envoi du même règlement sans relecture est refusé en 409.

/// La demande de l'échéancier, depuis les paramètres de la route — **une**
/// conversion, partagée par la page et par l'export CSV (C-32-4b-4) ; la
/// validation et les constantes de l'échéancier sont celles du service
/// (`services::factures::requete_echeances`).
fn demande_echeances(params: ListDueDatesQuery) -> DemandeEcheances {
    DemandeEcheances {
        search: params.search,
        contact_id: params.contact_id,
        date_from: params.date_from,
        date_to: params.date_to,
        due_before: params.due_before,
        payment_status: params.payment_status.map(Into::into),
        sort_by: params.sort_by,
        sort_direction: params.sort_direction,
        limit: params.limit,
        offset: params.offset,
    }
}

/// `GET /api/v1/invoices/due-dates` — page échéancier.
pub async fn list_due_dates_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListDueDatesQuery>,
) -> Result<Json<DueDatesResponse>, AppError> {
    // Story 32-4b — la validation, la page et le résumé passent par le service
    // (`services::factures::echeances`).
    let acces = ContexteAcces::depuis_api(&current_user);
    let lecture = state.lecture();
    let echeancier = factures::echeances(&acces, &lecture, demande_echeances(params)).await?;
    let ids: Vec<i64> = echeancier.page.items.iter().map(|i| i.id).collect();
    let d_avance = factures::reglables_d_avance(&acces, &lecture, &ids).await?;
    Ok(Json(reponse_echeancier(echeancier, d_avance)))
}

/// La réponse de l'échéancier, de l'[`Echeancier`] et des loyers réglables
/// d'avance (`d_avance`, Story 116-1), sans autre lecture : chaque élément
/// porte son `isOverdue`, jugé au jour que le service a employé pour le filtre
/// « échues » et pour le résumé (`Echeancier::aujourd_hui`, Story 35-5b, #929)
/// — la page, ses drapeaux et le résumé disent le même jour, même à minuit
/// (l'ancienne « race midnight » de la conversion est fermée).
fn reponse_echeancier(
    echeancier: factures::Echeancier,
    d_avance: HashMap<i64, NaiveDate>,
) -> DueDatesResponse {
    let aujourd_hui = echeancier.aujourd_hui;
    let list = echeancier.page;
    let summary = echeancier.resume;
    let items = list
        .items
        .into_iter()
        .map(|i| InvoiceListItemResponse::depuis(i, aujourd_hui, &d_avance))
        .collect();
    DueDatesResponse {
        items,
        total: list.total,
        offset: list.offset,
        limit: list.limit,
        summary,
    }
}

// N2 (review pass 3 B) : `validate_paid_at_bounds` supprimé.
// Domaine métier : `paid_at` = date d'exécution bancaire effective. Elle peut
// légitimement être dans le futur (ordre de virement programmé, décalage
// week-end/jour férié appliqué par la banque). La seule borne reste la borne
// basse `paid_at >= invoice.date - 1j`, validée dans le repository.

/// Corps de `POST /api/v1/invoices/{id}/settlements` — Story 24-3 (#372).
///
/// ⛔ **`version` est exigée** (Story 34-5, #951) : la version de la facture que
/// le client a lue. Elle est comparée sous le verrou de la facture, et tout
/// règlement l'incrémente : un second envoi du même règlement sans relecture —
/// corps renvoyé après une réponse perdue, second onglet, relance d'une
/// intégration — porte l'ancienne et rend `409 OPTIMISTIC_LOCK_CONFLICT` sans
/// rien écrire. Le client relit alors la facture par `GET` avant de relancer ; un
/// envoi à la version relue est un nouveau règlement, accepté. Un corps sans
/// `version` est refusé par l'extracteur (422). Le refus du trop-perçu, calculé
/// sous verrou, reste le garde de la somme de règlements successifs.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettleInvoiceRequest {
    /// `bank_transfer` ou `internal_account`.
    pub settlement_type: String,
    pub bank_account_id: Option<i64>,
    pub account_id: Option<i64>,
    pub amount: Decimal,
    pub settled_on: NaiveDate,
    /// Version de la facture lue par le client (verrou optimiste).
    pub version: i32,
}

impl SettleInvoiceRequest {
    /// ⛔ **DTO plat converti explicitement, et non `#[serde(flatten)]` sur
    /// `SettlementChoice`.** Le patron est celui de `PaySupplierInvoiceRequest`
    /// (`routes/supplier_invoices.rs:181`), et il n'est pas décoratif : un enum
    /// taggé aplati garde le nommage de SES champs, si bien que le payload
    /// mélangerait `settledOn` en camelCase et `account_id` en snake_case. La
    /// première rédaction l'a fait, et le test HTTP a rendu **422**.
    ///
    /// La conversion explicite donne en prime des messages d'erreur qui nomment
    /// le champ manquant, là où serde ne dirait que « variant inconnu ».
    ///
    /// ⚠️ Prend `self` **par valeur** et rend tout d'un coup : un `into_*` qui
    /// emprunte est refusé par `clippy::wrong_self_convention`, et le patron
    /// fournisseur (`PaySupplierInvoiceRequest::into_choice`) prend déjà `self`.
    fn into_parts(
        self,
    ) -> Result<(kesh_db::entities::SettlementChoice, Decimal, NaiveDate), AppError> {
        use kesh_db::entities::SettlementChoice;
        let choice = match self.settlement_type.as_str() {
            "bank_transfer" => {
                let bank_account_id = self.bank_account_id.ok_or_else(|| {
                    AppError::Validation("bankAccountId requis pour un virement".into())
                })?;
                SettlementChoice::BankTransfer { bank_account_id }
            }
            "internal_account" => {
                let account_id = self.account_id.ok_or_else(|| {
                    AppError::Validation("accountId requis pour un compte interne".into())
                })?;
                SettlementChoice::InternalAccount { account_id }
            }
            autre => {
                return Err(AppError::Validation(format!(
                    "settlementType inconnu : « {autre} » (attendu bank_transfer | internal_account)"
                )));
            }
        };
        // Story 25-4-c3-b (AC 3) : un paiement se fait au centime. Sans ce refus,
        // un montant à trois décimales pouvait tomber entre le reste brut et son
        // arrondi. `normalize()` d'abord : « 10.000 » est un montant au centime, et
        // `scale_within` lit l'échelle, pas la valeur. Le montant est rendu TEL
        // QUE REÇU — `normalize()` n'est qu'un contrôle.
        if !scale_within(&self.amount.normalize(), 2) {
            return Err(AppError::Validation(
                "Le montant d'un règlement ne peut avoir plus de 2 décimales.".into(),
            ));
        }
        Ok((choice, self.amount, self.settled_on))
    }
}

/// Réponse : la facture à jour, plus ce que le règlement a produit.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettleInvoiceResponse {
    pub invoice: InvoiceResponse,
    pub journal_entry_id: i64,
    pub amount_due_after: Decimal,
    pub fully_settled: bool,
}

/// `POST /api/v1/invoices/:id/settlements` — enregistre un règlement.
///
/// ⛔ **Remplace `mark-paid` / `unmark-paid`, supprimés.** Depuis la 24-2 un
/// règlement produit son écriture ; un marquage qui n'écrivait rien n'a plus
/// d'usage légitime, et son annulation gratuite non plus.
///
/// ⚠️ **Rejoué sur interblocage** (Story 15-5e1, #491) par l'enveloppe
/// `DbError` [`kesh_db::retry::retry_on_deadlock`].
pub async fn settle_invoice_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<SettleInvoiceRequest>,
) -> Result<Json<SettleInvoiceResponse>, AppError> {
    borner(req.settled_on, "settledOn")?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let version = req.version;
    let (choice, amount, settled_on) = req.into_parts()?;
    // Le rejeu est sûr grâce à la version (Story 34-5) : une tentative annulée
    // laisse la version intacte, et seule une tentative validée l'incrémente.
    let outcome = kesh_db::retry::retry_on_deadlock("invoices::settle", || {
        kesh_db::repositories::invoice_settlements_write::settle_invoice(
            &state.pool,
            current_user.acteur(),
            company.id,
            id,
            choice,
            amount,
            settled_on,
            version,
        )
    })
    .await?;

    // Story 33-6 (#450) — rien ne se relit ici : `outcome` porte ce que la
    // transaction a écrit, et une relecture après le commit annoncerait en échec un
    // règlement réussi. Garde : `invoice_settlement_response_e2e.rs`.
    Ok(Json(SettleInvoiceResponse {
        invoice: InvoiceResponse::from_parts(
            outcome.invoice,
            outcome.lines,
            state.horloge.aujourd_hui(),
        )?
        .with_settlement(outcome.amount_settled, outcome.amount_due_after),
        journal_entry_id: outcome.journal_entry_id,
        amount_due_after: outcome.amount_due_after,
        fully_settled: outcome.fully_settled,
    }))
}

/// Corps de `POST /api/v1/invoices/{id}/write-off` — Story 25-4-d2a (#384).
///
/// ⚠️ **Sans montant** : le serveur solde le reste **exact**. D'où la
/// **`version`**, qui remplace le garde que le montant donne au règlement
/// manuel (le refus du trop-perçu) : un écran périmé, ou une tentative rejouée
/// qui relirait un reste changé, est refusé en 409.
///
/// `nature` est une **chaîne** convertie à la main : une énumération serde
/// rendrait 422 sur une valeur inconnue (cf. `SettleInvoiceRequest::into_parts`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteOffInvoiceRequest {
    /// `discount`, `bank_fees`, `bad_debt` ou `rounding`.
    pub nature: String,
    pub settled_on: NaiveDate,
    pub version: i32,
}

/// Réponse : la facture à jour, l'écriture du solde et le montant soldé.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteOffInvoiceResponse {
    pub invoice: InvoiceResponse,
    pub journal_entry_id: i64,
    pub amount: Decimal,
    /// Story 85-5 (AC-1, AC-7, AC-10 b) — les avertissements du solde
    /// (`VAT_DOCUMENT_NOT_CODED` : repli, ou parts sans TVA), forme `{code,
    /// details}`, tableau vide si rien.
    pub warnings: Vec<serde_json::Value>,
}

/// Une part de la ventilation figée d'un solde (Story 85-5, AC-10 a), relue par
/// `invoice_settlements::parse_write_off_vat` : taux, base, TVA corrigée, et le
/// code de la vente (`null` pour une part ventilée par taux).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatShareResponse {
    pub rate_percent: Decimal,
    pub base_ht: Decimal,
    pub vat_amount: Decimal,
    pub vat_code_id: Option<i64>,
}

/// Les parts d'un solde pour `vatShares` : `[]` pour un règlement ; une
/// ventilation illisible rend `[]` et se journalise (elle ne casse pas la liste).
fn vat_shares_de(settlement_id: i64, value: Option<&serde_json::Value>) -> Vec<VatShareResponse> {
    let Some(value) = value else {
        return Vec::new();
    };
    match kesh_db::repositories::invoice_settlements::parse_write_off_vat(value) {
        Ok(parts) => parts
            .into_iter()
            .map(|p| VatShareResponse {
                rate_percent: p.rate_percent,
                base_ht: p.base_ht,
                vat_amount: p.vat_amount,
                vat_code_id: p.vat_code_id,
            })
            .collect(),
        Err(e) => {
            tracing::error!(settlement_id, "ventilation de solde illisible : {e}");
            Vec::new()
        }
    }
}

/// `POST /api/v1/invoices/:id/write-off` — solde le reste d'une facture
/// validée, imputé au compte de sa nature (Story 25-4-d2a, #384, #490).
///
/// ⚠️ **Rejoué sur interblocage**, comme toute route qui écrit au journal, par
/// l'enveloppe `DbError` [`kesh_db::retry::retry_on_deadlock`]. Le rejeu est
/// sûr grâce à la `version` : une tentative qui trouve un reste changé est
/// refusée en 409.
pub async fn write_off_invoice_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<WriteOffInvoiceRequest>,
) -> Result<Json<WriteOffInvoiceResponse>, AppError> {
    borner(req.settled_on, "settledOn")?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let nature =
        kesh_db::entities::SettlementWriteOffNature::parse(&req.nature).ok_or_else(|| {
            AppError::Validation(format!(
                "nature inconnue : « {} » (attendu discount | bank_fees | bad_debt | rounding)",
                req.nature
            ))
        })?;
    let outcome = kesh_db::retry::retry_on_deadlock("invoices::write_off", || {
        kesh_db::repositories::invoice_settlements_write::write_off_invoice(
            &state.pool,
            current_user.acteur(),
            company.id,
            id,
            nature,
            req.settled_on,
            req.version,
        )
    })
    .await?;

    // Story 33-6 (#450) — cf. `settle_invoice_handler` : aucune relecture.
    Ok(Json(WriteOffInvoiceResponse {
        invoice: InvoiceResponse::from_parts(
            outcome.invoice,
            outcome.lines,
            state.horloge.aujourd_hui(),
        )?
        .with_settlement(outcome.amount_settled, outcome.amount_due),
        journal_entry_id: outcome.journal_entry_id,
        amount: outcome.amount,
        warnings: outcome.warnings,
    }))
}

/// Corps de `POST /api/v1/invoices/{id}/reassign-project` — Story 36-16a (#1167).
///
/// `projectId` est **exigé**, `null` compris (retirer le compte analytique) :
/// un client qui l'oublierait ne doit pas retirer le compte par mégarde.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReassignProjectRequest {
    #[serde(deserialize_with = "Option::deserialize")]
    pub project_id: Option<i64>,
    pub version: i32,
    /// L'accusé de l'avertissement de période close — n'a d'effet que pour un
    /// Administrateur en session.
    #[serde(default)]
    pub acknowledge_closed_periods: bool,
}

/// Réponse : la facture à jour (la même qu'un `GET`, version comprise) et les
/// écritures qui ont changé de compte analytique.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReassignProjectResponse {
    pub invoice: InvoiceResponse,
    pub journal_entry_ids: Vec<i64>,
}

/// `POST /api/v1/invoices/:id/reassign-project` — change le compte analytique
/// d'une facture client, quel que soit son statut, et de toutes ses écritures
/// (Story 36-16a, #1167 ; dépôt `project_reassignment::reassign_invoice`).
///
/// - Comptable et clé `read-write` en période ouverte. Dans un exercice clos ou
///   une période verrouillée : **Administrateur en session seulement**, après
///   l'accusé (`acknowledgeClosedPeriods`) — `403
///   PROJECT_REASSIGNMENT_CLOSED_PERIOD_ADMIN_ONLY` pour tout autre auteur, clé
///   d'un Administrateur comprise, comme la réouverture d'un exercice et la levée
///   du verrou des livres.
/// - ⚠️ **Rejoué sur interblocage**, comme toute route qui écrit au journal :
///   le rejeu est sûr grâce à la `version`, qu'une tentative annulée laisse
///   intacte.
pub async fn reassign_project_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
    Json(req): Json<ReassignProjectRequest>,
) -> Result<Json<ReassignProjectResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let acteur = kesh_db::entities::Acteur::from(&current_user);
    let may_acknowledge =
        current_user.role == kesh_db::entities::Role::Admin && current_user.api_key_id.is_none();
    let done = kesh_db::retry::retry_on_deadlock("invoices::reassign_project", || {
        kesh_db::repositories::project_reassignment::reassign_invoice(
            &state.pool,
            acteur,
            may_acknowledge,
            company.id,
            id,
            req.project_id,
            req.version,
            req.acknowledge_closed_periods,
        )
    })
    .await?;

    // Story 33-6 (#450) — aucune relecture : la facture est lue dans la
    // transaction du geste.
    let invoice = with_draft_rounding_preview(
        &state,
        InvoiceResponse::from_parts(done.invoice, done.lines, state.horloge.aujourd_hui())?
            .with_settlement(done.amount_settled, done.amount_due),
    )
    .await?;
    Ok(Json(ReassignProjectResponse {
        invoice,
        journal_entry_ids: done.journal_entry_ids,
    }))
}

/// Un règlement d'une facture, tel que l'écran le liste (Story 25-3-a-1, #414).
///
/// ⛔ **`cancellable` et ses trois compagnons sont calculés par la fonction même
/// qui refuse l'annulation** (`invoice_settlements_write::settlement_cancel_blocker`) :
/// l'écran masque le bouton **avant** le clic, et n'annonce pas autre chose que
/// ce que l'écriture refuserait — ⚠️ **à une exception près, assumée** : le
/// verrou de période **du jour** n'est pas évalué à la lecture (une borne ne
/// peut pas être future ; seule une borne égale au jour l'atteint), et se
/// refuse au clic en `400 PERIOD_LOCKED`. Cf. `settlement_entry_cancel_blocker`.
///
/// ⚠️ `cancellable` ne tient **pas** compte du rôle : un utilisateur
/// Consultation lit `true` et reçoit 403 au clic. C'est le patron des écrans
/// existants — l'écran masque le bouton par rôle, le serveur refuse de toute
/// façon.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceSettlementResponse {
    pub id: i64,
    pub journal_entry_id: i64,
    pub amount: Decimal,
    pub settled_on: NaiveDate,
    pub settlement_type: String,
    /// Story 25-4-d2a — la nature d'un solde (`discount`, `bank_fees`,
    /// `bad_debt`, `rounding`) ; `null` pour un règlement.
    pub write_off_nature: Option<String>,
    /// Story 111-8 (#1826) — la part de **frais de rappel** encaissée par ce
    /// règlement (échelle 2, `"0.00"` sans frais ni pour un solde). Elle
    /// n'entre pas dans `amount` ; un règlement qui en porte une empêche
    /// d'annuler le rappel (`REMINDER_FEE_COLLECTED`).
    pub fee_amount: Decimal,
    pub cancellable: bool,
    /// Code du motif qui empêche l'annulation (`SettlementCancelBlocker::code`).
    pub cancel_blocked_by: Option<&'static str>,
    /// Le **numéro du compte** archivé, quand c'est le motif — sans lui l'écran
    /// dirait « réactivez-le » sans dire lequel ; ou la **borne** du verrou de
    /// période (`AAAA-MM-JJ`) pour `PERIOD_LOCKED` (Story 63-1, #1752).
    pub cancel_blocked_label: Option<String>,
    /// L'identifiant de la **transaction bancaire** rapprochée, quand c'est le
    /// motif.
    pub cancel_blocked_document_id: Option<i64>,
    /// Story 85-5 (AC-10 a) — la ventilation figée d'un solde (par code depuis
    /// 85-5, par taux avant) ; `[]` pour un règlement.
    pub vat_shares: Vec<VatShareResponse>,
}

/// `GET /api/v1/invoices/:id/settlements` — les règlements d'une facture, du
/// plus ancien au plus récent, avec ce qui empêche de les annuler (Story
/// 25-3-a-1). Tout rôle authentifié.
///
/// ⚠️ **Un calcul de motifs par règlement** : quelques petites requêtes, bornées
/// par le nombre de règlements d'**une** facture. Voulu — une seule fonction
/// pour lire et pour écrire ; une requête « optimisée » dupliquerait la
/// précédence.
pub async fn list_invoice_settlements_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<InvoiceSettlementResponse>>, AppError> {
    // Story 32-4b — la société, la facture (404), puis la liste et les motifs
    // dans une transaction de lecture passent par le service
    // (`services::factures::reglements`) ; la mise en forme reste ici.
    let reglements = factures::reglements(
        &ContexteAcces::depuis_api(&current_user),
        &state.lecture(),
        id,
    )
    .await?;
    let out = reglements
        .into_iter()
        .map(
            |ReglementFacture {
                 reglement: s,
                 motif: hit,
             }| InvoiceSettlementResponse {
                vat_shares: vat_shares_de(s.id, s.write_off_vat.as_ref()),
                id: s.id,
                journal_entry_id: s.journal_entry_id,
                amount: s.amount,
                settled_on: s.settled_on,
                settlement_type: s.settlement_type,
                write_off_nature: s.write_off_nature,
                fee_amount: s.fee_amount,
                cancellable: hit.is_none(),
                cancel_blocked_by: hit.as_ref().map(|h| h.0.code()),
                cancel_blocked_label: hit.as_ref().and_then(|h| h.2.clone()),
                cancel_blocked_document_id: hit.as_ref().and_then(|h| h.1),
            },
        )
        .collect();
    Ok(Json(out))
}

/// Réponse : la facture relue, et l'écriture inverse produite.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelSettlementResponse {
    pub invoice: InvoiceResponse,
    pub reversal_journal_entry_id: i64,
    /// Story 87-6a1 (revue P1, M-3) — les avertissements de l'annulation,
    /// tableau vide si rien : `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` (`details`
    /// : `tax`, `year`, `period`, et `side`, toujours `sale` ici — Story 87-6c)
    /// quand l'annulation remet au différé une TVA qu'une transition reçu → convenu
    /// passée a déjà traitée ; `VAT_TRANSITION_REGULARIZATION_REVERSED`, quand la
    /// régularisation du règlement a été contre-passée avec lui ;
    /// `VAT_TRANSITION_TO_RECONFIRM`, quand la transition de `year` ne corrige pas la
    /// part rouverte. L'annulation n'est jamais refusée pour lui, même si
    /// sa lecture échoue.
    pub warnings: Vec<serde_json::Value>,
}

/// `POST /api/v1/invoices/:id/settlements/:settlement_id/cancel` — annule un
/// règlement par contre-passation (Story 25-3-a-1, #414). Comptable+.
///
/// La contre-passation est datée **du règlement** (ou du solde), dans son
/// exercice (Story 63-1, #1752) ; la ligne de règlement est retirée ; `paid_at`
/// retombe si le résiduel redevient positif. Les refus : 409 avec le code du
/// motif, 400 qui nomme les comptes archivés, ou `400 PERIOD_LOCKED` du socle
/// quand le règlement est sous la borne du verrou.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e1, #463) par l'enveloppe
/// `DbError` [`kesh_db::retry::retry_on_deadlock`].
pub async fn cancel_invoice_settlement_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path((id, settlement_id)): Path<(i64, i64)>,
) -> Result<Json<CancelSettlementResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    // Story 36-4 (#1131) : l'acteur de la requête, clé d'API comprise — tiré
    // une fois, hors de la fermeture de rejeu (`Acteur` est `Copy`).
    let acteur = kesh_db::entities::audit_log::Acteur::from(&current_user);
    let done = kesh_db::retry::retry_on_deadlock("invoices::cancel_settlement", || {
        kesh_db::repositories::invoice_settlements_write::cancel_settlement(
            &state.pool,
            acteur,
            company.id,
            id,
            settlement_id,
        )
    })
    .await?;

    // Story 35-5a0 — la date du jour ne sert plus qu'à l'échéance de la réponse
    // (`from_parts`) : depuis la Story 63-1, ni le bloqueur ni la
    // contre-passation ne la lisent (datés du règlement).
    let aujourd_hui = state.horloge.aujourd_hui();
    // Story 33-6 (#450) — cf. `settle_invoice_handler` : aucune relecture.
    Ok(Json(CancelSettlementResponse {
        invoice: InvoiceResponse::from_parts(done.invoice, done.lines, aujourd_hui)?
            .with_settlement(done.amount_settled, done.amount_due_after),
        reversal_journal_entry_id: done.reversal_journal_entry_id,
        warnings: done
            .transition_notices
            .iter()
            .map(|r| r.avertissement())
            .collect(),
    }))
}

/// Clés FTL des en-têtes CSV (locale = `companies.accounting_language`).
const CSV_HEADER_KEYS: [&str; 8] = [
    "echeancier-csv-header-number",
    "echeancier-csv-header-date",
    "echeancier-csv-header-due-date",
    "echeancier-csv-header-contact",
    "echeancier-csv-header-total",
    "echeancier-csv-header-amount-due",
    "echeancier-csv-header-payment-status",
    "echeancier-csv-header-paid-at",
];

// `csv_sanitize` vit désormais dans `crate::util` (Story 25-1c-a) : l'export du
// journal d'audit en est le deuxième consommateur, et la règle DRY du dépôt
// interdit la recopie. Comportement identique ; ses tests unitaires, qui
// n'existaient pas, ont été écrits à l'extraction (`util.rs`).

const CSV_HEADER_FALLBACKS: [&str; 8] = [
    "Numéro",
    "Date",
    "Date d'échéance",
    "Client",
    "Total",
    "Reste dû",
    "Statut paiement",
    "Date paiement",
];

/// `GET /api/v1/invoices/due-dates/export.csv` — export CSV échéancier.
///
/// Format : UTF-8 + BOM, séparateur `;`, CRLF, montants suisses (1'234.56),
/// dates dd.mm.yyyy. Limite dure 10'000 lignes (sinon 400).
///
/// Ordre : celui de la liste (`sortBy`, `sortDirection`, mêmes valeurs ; par
/// défaut échéance croissante, NULL en dernier, égalités par identifiant
/// décroissant), toutes pages comprises (#1929).
pub async fn export_due_dates_csv_handler(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(mut params): Query<ListDueDatesQuery>,
) -> Result<axum::response::Response, AppError> {
    use axum::http::HeaderValue;
    use axum::http::header;
    use axum::response::IntoResponse;

    let company = get_company_for(&current_user, &state.pool).await?;

    // M4 (review pass 1 G2) : le `limit`/`offset` côté client ne s'appliquent
    // pas à l'export CSV (pas de pagination). On les force à des valeurs
    // validables pour que `requete_echeances` ne rejette pas l'appel
    // avec un 400 sur un paramètre sans effet. La limite réelle est
    // appliquée par `list_for_export(MAX_EXPORT_ROWS + 1)`.
    params.limit = None;
    params.offset = None;
    let query = factures::requete_echeances(demande_echeances(params))?;
    // Story 35-5b (#929) — la date du jour de Zurich, lue UNE fois : le filtre
    // « échues », le statut de chaque ligne et le nom du fichier la partagent.
    let aujourd_hui = state.horloge.aujourd_hui();

    // +1 pour détecter le dépassement de la limite dure.
    // `truncated` (P3 review pass 3 A) capte le cas où le clamp repo 50_000
    // aurait silencieusement rabaissé l'intent — impossible tant que
    // `MAX_EXPORT_ROWS + 1 <= 50_000`, mais on le propage en sécurité.
    let (rows, truncated) = invoices::list_for_export(
        &state.pool,
        current_user.company_id,
        &query,
        aujourd_hui,
        MAX_EXPORT_ROWS + 1,
    )
    .await?;
    if truncated || rows.len() as i64 > MAX_EXPORT_ROWS {
        // H1 (review pass 1 G2) : code client dédié `RESULT_TOO_LARGE`
        // (spec §84 / AC#10), distinct de `VALIDATION_ERROR`.
        let locale = Locale::from(company.accounting_language.as_str());
        let key = "echeancier-export-error-too-large";
        let mut args = FluentArgs::new();
        args.set("limit", MAX_EXPORT_ROWS);
        let msg = state.i18n.format(&locale, key, Some(&args));
        let msg = if msg == key || msg.is_empty() {
            format!("Trop de résultats (> {MAX_EXPORT_ROWS}). Veuillez affiner vos filtres.")
        } else {
            msg
        };
        return Err(AppError::ResultTooLarge(msg));
    }

    let locale = Locale::from(company.accounting_language.as_str());
    let today = aujourd_hui;

    // Build CSV en mémoire (~2 Mo max → pas de streaming nécessaire).
    let mut buf: Vec<u8> = Vec::with_capacity(rows.len().saturating_mul(200) + 4);
    // BOM UTF-8 — garantit qu'Excel Windows interprète correctement les accents.
    buf.extend_from_slice(&[0xEF, 0xBB, 0xBF]);

    {
        let mut wtr = csv::WriterBuilder::new()
            .delimiter(b';')
            .terminator(csv::Terminator::CRLF)
            .from_writer(&mut buf);

        // En-têtes (locale = accounting_language).
        let headers: Vec<String> = CSV_HEADER_KEYS
            .iter()
            .zip(CSV_HEADER_FALLBACKS.iter())
            .map(|(k, fb)| {
                let v = state.i18n.format(&locale, k, None);
                if v.is_empty() || v == *k {
                    fb.to_string()
                } else {
                    v
                }
            })
            .collect();
        wtr.write_record(&headers)
            .map_err(|e| AppError::Internal(format!("csv header: {e}")))?;

        for inv in rows {
            // B3 (review pass 1 G2 B) : utilise le helper centralisé.
            // Story 25-4-b1 (#416) : « partiellement payée » — même règle que la
            // fiche : pas de `paid_at`, mais un règlement.
            let payment_status_key = if inv.paid_at.is_some() {
                "payment-status-paid"
            } else if inv.amount_settled > Decimal::ZERO {
                "payment-status-partial"
            } else if is_invoice_overdue(&inv.status, inv.paid_at, inv.due_date, today) {
                "payment-status-overdue"
            } else {
                "payment-status-unpaid"
            };
            let payment_status = state.i18n.format(&locale, payment_status_key, None);
            let payment_status =
                if payment_status.is_empty() || payment_status == payment_status_key {
                    payment_status_key.to_string()
                } else {
                    payment_status
                };

            wtr.write_record(&[
                csv_sanitize(inv.invoice_number.clone().unwrap_or_default()),
                format_date(&inv.date),
                inv.due_date.as_ref().map(format_date).unwrap_or_default(),
                csv_sanitize(inv.contact_name.clone()),
                // #246 (Story 21-2a) : colonne Total = TTC émis — pas le HT
                // comptable. ⚠️ Ce n'est PAS le montant dû depuis la 24-2 : la
                // colonne suivante le porte (Story 25-4-b1), cohérente avec les
                // KPI du résumé.
                format_money(&inv.total_ttc),
                format_money(&inv.amount_due),
                // B19 (review pass 2 G2 B) : défense en profondeur — la valeur
                // vient d'un fichier FTL contrôlé, mais une compromission
                // (clé locale altérée) ne doit pas ouvrir un vecteur d'injection.
                csv_sanitize(payment_status),
                // `paid_at` porte la date du règlement, posée à minuit
                // (`invoice_settlements_write.rs`, `reconciliation.rs`) : sa date
                // est celle de la pièce, sans conversion (remédiation P1 de la
                // Story 35-5b, E1 : ce n'est pas un instant).
                inv.paid_at
                    .map(|d| format_date(&d.date()))
                    .unwrap_or_default(),
            ])
            .map_err(|e| AppError::Internal(format!("csv row: {e}")))?;
        }

        wtr.flush()
            .map_err(|e| AppError::Internal(format!("csv flush: {e}")))?;
    }

    let filename = format!("echeancier-{}.csv", today.format("%Y-%m-%d"));
    let disposition = format!("attachment; filename=\"{}\"", filename);

    let mut resp = (StatusCode::OK, buf).into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/csv; charset=utf-8"),
    );
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    Ok(resp)
}

// ---------------------------------------------------------------------------
// Tests unitaires
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// Story 35-5b (D1, M7) — la réponse de l'échéancier juge « échue » au jour
    /// de l'[`factures::Echeancier`] (`aujourd_hui`), non à l'heure réelle : un
    /// élément échu le `2026-03-10` est échu dans un échéancier du `2026-03-11`
    /// et ne l'est pas dans un échéancier du `2026-03-10`, quel que soit le jour
    /// où le test tourne.
    #[test]
    fn la_reponse_de_l_echeancier_juge_au_jour_de_l_echeancier() {
        let d = |m, j| NaiveDate::from_ymd_opt(2026, m, j).unwrap();
        let echeancier = |aujourd_hui| factures::Echeancier {
            page: factures::InvoiceListResult {
                items: vec![InvoiceListItem {
                    id: 1,
                    company_id: 1,
                    contact_id: 1,
                    contact_name: "Client".into(),
                    invoice_number: Some("F-1".into()),
                    status: "validated".into(),
                    date: d(3, 1),
                    due_date: Some(d(3, 10)),
                    payment_terms: None,
                    total_amount: dec!(100),
                    total_ttc: dec!(100),
                    amount_settled: dec!(0),
                    amount_due: dec!(100),
                    paid_at: None,
                    dunning_paused_at: None,
                    dunning_paused_note: None,
                    created_as_external: false,
                    version: 1,
                    created_at: d(3, 1).and_hms_opt(8, 0, 0).unwrap(),
                    updated_at: d(3, 1).and_hms_opt(8, 0, 0).unwrap(),
                }],
                total: 1,
                offset: 0,
                limit: 20,
            },
            resume: factures::DueDatesSummary::default(),
            aujourd_hui,
        };
        let echue = |aujourd_hui| {
            reponse_echeancier(echeancier(aujourd_hui), HashMap::new()).items[0].is_overdue
        };
        assert_eq!((echue(d(3, 11)), echue(d(3, 10))), (true, false));
    }

    fn line(desc: &str, qty: Decimal, price: Decimal, vat: Decimal) -> CreateInvoiceLineRequest {
        CreateInvoiceLineRequest {
            line_type: LineType::Priced,
            revenue_account_id: None,
            description: desc.into(),
            quantity: Some(qty),
            unit_price: Some(price),
            vat_rate: Some(vat),
            vat_code_id: None,
            price_type: None,
            product_id: None,
        }
    }

    fn unpriced(t: LineType) -> CreateInvoiceLineRequest {
        CreateInvoiceLineRequest {
            line_type: t,
            revenue_account_id: None,
            description: "Note".into(),
            quantity: None,
            unit_price: None,
            vat_rate: None,
            vat_code_id: None,
            price_type: None,
            product_id: None,
        }
    }

    /// Story 85-4a : la forme d'une ligne (les tests d'avant la story lisent
    /// la `NewInvoiceLine`, sans les champs de codage).
    fn validate_line(
        req: CreateInvoiceLineRequest,
        index: usize,
    ) -> Result<NewInvoiceLine, AppError> {
        super::validate_line(req, index).map(|l| l.ligne)
    }

    fn validate_lines(
        reqs: Vec<CreateInvoiceLineRequest>,
    ) -> Result<Vec<NewInvoiceLine>, AppError> {
        super::validate_lines(reqs).map(|v| v.into_iter().map(|l| l.ligne).collect())
    }

    /// Story 85-4a (AC-3) : une ligne de commentaire qui porte un code ou un
    /// article est refusée en nommant la ligne et le champ.
    #[test]
    fn une_ligne_non_chiffree_ne_porte_ni_code_ni_article() {
        let mut c = unpriced(LineType::Comment);
        c.vat_code_id = Some(7);
        assert!(matches!(
            super::validate_line(c, 1),
            Err(AppError::Database(DbError::VatDocumentRefused(
                RefusDocumentTva::UnpricedLineField {
                    line: 2,
                    field: "vatCodeId"
                }
            )))
        ));
        let mut c = unpriced(LineType::Comment);
        c.product_id = Some(7);
        assert!(matches!(
            super::validate_line(c, 0),
            Err(AppError::Database(DbError::VatDocumentRefused(
                RefusDocumentTva::UnpricedLineField {
                    line: 1,
                    field: "productId"
                }
            )))
        ));
        // Une ligne chiffrée garde son code saisi.
        let mut l = line("A", dec!(1), dec!(10), dec!(8.10));
        l.vat_code_id = Some(9);
        let v = super::validate_line(l, 0).unwrap();
        assert_eq!(v.ligne.vat_code_id, Some(9));
    }

    fn message(e: AppError) -> String {
        match e {
            AppError::Validation(m) => m,
            other => panic!("attendu Validation, reçu {other:?}"),
        }
    }

    /// Story 49-1a (AC11) : un corps de la 0.19.0 — sans `lineType` — se
    /// désérialise en ligne chiffrée et se valide à l'identique.
    #[test]
    fn body_0_19_0_without_line_type_is_priced() {
        let req: CreateInvoiceLineRequest = serde_json::from_value(serde_json::json!({
            "description": "Loyer",
            "quantity": "1",
            "unitPrice": "1200",
            "vatRate": "0.00",
        }))
        .unwrap();
        assert_eq!(req.line_type, LineType::Priced);
        let v = validate_line(req, 0).unwrap();
        assert_eq!(v.line_type, LineType::Priced);
        assert_eq!((v.quantity, v.unit_price), (dec!(1), dec!(1200)));
    }

    /// Revue P1 (B1/E3/A7) : `"lineType": null` vaut l'absence, `priced`.
    #[test]
    fn null_line_type_is_priced() {
        let req: CreateInvoiceLineRequest = serde_json::from_value(serde_json::json!({
            "lineType": null, "description": "Loyer",
            "quantity": "1", "unitPrice": "1200", "vatRate": "0.00",
        }))
        .expect("null vaut l'absence");
        assert_eq!(req.line_type, LineType::Priced);
    }

    /// Story 49-1a (D8) : un `lineType` inconnu est un rejet de
    /// désérialisation (l'extracteur rend `422`).
    #[test]
    fn unknown_line_type_fails_deserialization() {
        for t in ["subtotal", "product", "Priced"] {
            let r: Result<CreateInvoiceLineRequest, _> =
                serde_json::from_value(serde_json::json!({
                    "lineType": t, "description": "X",
                    "quantity": "1", "unitPrice": "1", "vatRate": "0",
                }));
            assert!(r.is_err(), "{t} doit être refusé à la désérialisation");
        }
    }

    /// Story 111-1 (AC5) — l'ordre des refus de la facture client est figé :
    /// pour chaque champ, plancher, échelle, plafond ; la quantité avant le prix ;
    /// le total de ligne en dernier. Une ligne qui cumule des défauts reçoit le
    /// premier de cet ordre (les bornes sont partagées avec la facture
    /// fournisseur, qui les groupe autrement : `to_new_supplier_invoice`).
    #[test]
    fn the_customer_invoice_refusals_keep_their_order() {
        let refus = |q: Decimal, p: Decimal| {
            message(validate_line(line("X", q, p, dec!(0)), 0).unwrap_err())
        };
        // Quantité au-delà du plafond ET prix négatif : la quantité d'abord.
        assert_eq!(
            refus(dec!(2000000), dec!(-1)),
            "Ligne 1 : quantité trop élevée"
        );
        // Plancher de la quantité avant son échelle.
        assert_eq!(
            refus(dec!(-1.00001), dec!(1)),
            "Ligne 1 : la quantité doit être strictement positive"
        );
        // Échelle de la quantité avant son plafond.
        assert_eq!(
            refus(dec!(2000000.00001), dec!(1)),
            "Ligne 1 : la quantité doit avoir au plus 4 décimales"
        );
        // Plancher du prix avant son échelle, échelle avant plafond.
        assert_eq!(
            refus(dec!(1), dec!(-1.00001)),
            "Ligne 1 : le prix unitaire doit être positif ou nul"
        );
        assert_eq!(
            refus(dec!(1), dec!(2000000000.00001)),
            "Ligne 1 : le prix unitaire doit avoir au plus 4 décimales"
        );
        assert_eq!(
            refus(dec!(1), dec!(2000000000)),
            "Ligne 1 : prix unitaire trop élevé"
        );
        // Total de ligne en dernier.
        assert_eq!(
            refus(dec!(1000.01), dec!(1000000000)),
            "Ligne 1 : total de ligne trop élevé"
        );
        // Un prix nul reste accepté, comme les trois valeurs limites.
        assert!(validate_line(line("X", dec!(1), dec!(0), dec!(0)), 0).is_ok());
        assert!(validate_line(line("X", dec!(1000), dec!(1000000000), dec!(0)), 0).is_ok());
    }

    /// Story 49-1a (AC11) : chaque montant manquant d'une ligne chiffrée est
    /// nommé, avec le rang de la ligne.
    #[test]
    fn priced_line_requires_each_amount() {
        let mut q = line("X", dec!(1), dec!(10), dec!(8.10));
        q.quantity = None;
        assert_eq!(
            message(validate_line(q, 2).unwrap_err()),
            "Ligne 3 : la quantité est obligatoire"
        );
        let mut p = line("X", dec!(1), dec!(10), dec!(8.10));
        p.unit_price = None;
        assert_eq!(
            message(validate_line(p, 0).unwrap_err()),
            "Ligne 1 : le prix unitaire est obligatoire"
        );
        let mut v = line("X", dec!(1), dec!(10), dec!(8.10));
        v.vat_rate = None;
        assert_eq!(
            message(validate_line(v, 0).unwrap_err()),
            "Ligne 1 : le taux de TVA est obligatoire"
        );
    }

    /// Story 49-1c (D2, D3) : `comment` est accepté, montants absents ou
    /// explicitement nuls, et rendu avec ses valeurs neutres ; la garde refuse
    /// toujours `heading`, même neutre, avec le rang dans la liste entière.
    #[test]
    fn comment_is_accepted_heading_is_not_yet_open() {
        let mut nuls = unpriced(LineType::Comment);
        nuls.quantity = Some(dec!(0));
        nuls.unit_price = Some(dec!(0));
        nuls.vat_rate = Some(dec!(0.00));
        for req in [unpriced(LineType::Comment), nuls] {
            let v = validate_line(req, 1).expect("comment est ouvert depuis la 49-1c");
            assert_eq!(v.line_type, LineType::Comment);
            assert_eq!(v.description, "Note");
            assert_eq!(
                (v.quantity, v.unit_price, v.vat_rate),
                (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO)
            );
            assert_eq!(v.revenue_account_id, None);
        }

        assert_eq!(
            message(validate_line(unpriced(LineType::Heading), 1).unwrap_err()),
            "Ligne 2 : le type de ligne heading n'est pas encore disponible"
        );
        let mut z = unpriced(LineType::Heading);
        z.quantity = Some(dec!(0));
        z.unit_price = Some(dec!(0));
        z.vat_rate = Some(dec!(0.00));
        assert!(message(validate_line(z, 0).unwrap_err()).contains("pas encore disponible"));
    }

    /// Story 49-1c (D4) : seuls les taux des lignes chiffrées vont à la liste
    /// blanche ; une facture de commentaires seuls n'en soumet aucun.
    #[test]
    fn only_priced_rates_reach_the_whitelist() {
        let lignes = validate_lines(vec![
            line("A", dec!(1), dec!(10), dec!(8.10)),
            unpriced(LineType::Comment),
            line("B", dec!(1), dec!(10), dec!(2.60)),
        ])
        .unwrap();
        assert_eq!(
            taux_des_lignes_chiffrees(&lignes),
            vec![dec!(8.10), dec!(2.60)]
        );
        let commentaires = validate_lines(vec![unpriced(LineType::Comment)]).unwrap();
        assert!(taux_des_lignes_chiffrees(&commentaires).is_empty());
    }

    /// Story 49-1a (AC11) : une ligne non chiffrée qui porte un montant ou un
    /// compte est refusée en nommant le champ, avant la garde.
    #[test]
    fn unpriced_line_rejects_amounts_and_account() {
        type Muter = fn(&mut CreateInvoiceLineRequest);
        let cas: [(Muter, &str); 4] = [
            (|r| r.quantity = Some(dec!(1)), "de quantité"),
            (|r| r.unit_price = Some(dec!(1)), "de prix unitaire"),
            (|r| r.vat_rate = Some(dec!(8.10)), "de taux de TVA"),
            (|r| r.revenue_account_id = Some(7), "de compte de produit"),
        ];
        for (muter, champ) in cas {
            let mut r = unpriced(LineType::Comment);
            muter(&mut r);
            assert_eq!(
                message(validate_line(r, 0).unwrap_err()),
                format!("Ligne 1 : une ligne de type comment ne porte pas {champ}")
            );
        }
        let mut vide = unpriced(LineType::Comment);
        vide.description = "  ".into();
        assert!(message(validate_line(vide, 0).unwrap_err()).contains("description"));
    }

    /// Story 49-1a (AC11) : `validate_lines` rejette un type non ouvert — le
    /// gestionnaire ne collecte donc aucun taux (`controler_les_taux` suit
    /// `validate_lines`), même entre deux lignes chiffrées valides.
    /// Depuis la 49-1c, le seul type non ouvert est `heading`.
    #[test]
    fn validate_lines_rejects_closed_type_before_rates() {
        let lignes = vec![
            line("A", dec!(1), dec!(10), dec!(8.10)),
            unpriced(LineType::Heading),
            line("B", dec!(1), dec!(10), dec!(8.10)),
        ];
        assert!(message(validate_lines(lignes).unwrap_err()).starts_with("Ligne 2 :"));
    }

    #[test]
    fn validate_lines_rejects_empty() {
        let err = validate_lines(vec![]).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_line_rejects_zero_quantity() {
        let err = validate_line(line("X", dec!(0), dec!(10), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_line_rejects_negative_quantity() {
        let err = validate_line(line("X", dec!(-1), dec!(10), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_line_rejects_empty_description() {
        let err = validate_line(line("   ", dec!(1), dec!(10), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_line_rejects_description_too_long() {
        let long = "a".repeat(1001);
        let err = validate_line(line(&long, dec!(1), dec!(10), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    // Story 7.2 : `validate_line` ne valide plus le `vat_rate` (shape-check
    // sync vs VAT-check async DB-driven séparés). Le shape-check passe pour
    // n'importe quel `Decimal` ; le refus d'un taux hors de la date de la
    // facture se fait dans le handler via `controler_les_taux` (Story tva1-2a,
    // couvert par `vat_rate_at_date_e2e.rs`).
    #[test]
    fn validate_line_accepts_any_vat_rate_shape() {
        for d in [dec!(0.00), dec!(2.60), dec!(3.80), dec!(8.10), dec!(7.70)] {
            assert!(
                validate_line(line("X", dec!(1), dec!(10), d), 0).is_ok(),
                "shape-check ne doit pas filtrer le rate ({d}) — délégué à la couche DB"
            );
        }
    }

    #[test]
    fn validate_line_rejects_scale_above_four() {
        let err = validate_line(line("X", dec!(1.12345), dec!(10), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        let err = validate_line(line("X", dec!(1), dec!(10.12345), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_line_rejects_over_caps() {
        let err = validate_line(line("X", dec!(1000001), dec!(10), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        let err =
            validate_line(line("X", dec!(1), dec!(1000000000.0001), dec!(8.10)), 0).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_line_normalizes_description_to_nfc() {
        // "é" NFD → doit devenir NFC.
        let nfd = "Caf\u{0065}\u{0301}";
        let v = validate_line(line(nfd, dec!(1), dec!(10), dec!(8.10)), 0).unwrap();
        assert_eq!(v.description, "Caf\u{00E9}");
    }

    #[test]
    fn validate_payment_terms_trims_and_collapses_empty() {
        assert_eq!(validate_payment_terms(None).unwrap(), None);
        assert_eq!(validate_payment_terms(Some("  ".into())).unwrap(), None);
        assert_eq!(
            validate_payment_terms(Some("  30 j  ".into())).unwrap(),
            Some("30 j".into())
        );
    }

    #[test]
    fn validate_payment_terms_rejects_too_long() {
        let long = "a".repeat(256);
        let err = validate_payment_terms(Some(long)).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    /// **AC6** — les deux formes de payload valent `NULL`.
    ///
    /// Le cas « clé absente » est le plus important : sans `#[serde(default)]`,
    /// serde traite un `Option<T>` comme un champ **requis** et l'omission
    /// ferait échouer la désérialisation — cassant toute intégration PAT
    /// existante, sans que le code cesse pour autant de compiler. Ce test est
    /// donc le seul garde-fou contre le retrait accidentel de l'attribut.
    #[test]
    fn revenue_account_id_absent_and_explicit_null_both_deserialize_to_none() {
        let sans_cle: CreateInvoiceLineRequest = serde_json::from_str(
            r#"{"description":"Conseil","quantity":"1","unitPrice":"100.00","vatRate":"8.10"}"#,
        )
        .expect("la clé revenueAccountId doit être facultative");
        assert_eq!(sans_cle.revenue_account_id, None);

        let null_explicite: CreateInvoiceLineRequest = serde_json::from_str(
            r#"{"description":"Conseil","quantity":"1","unitPrice":"100.00","vatRate":"8.10","revenueAccountId":null}"#,
        )
        .expect("un null explicite doit être accepté");
        assert_eq!(null_explicite.revenue_account_id, None);

        // Témoin : une valeur renseignée est bien lue, et en camelCase.
        let renseigne: CreateInvoiceLineRequest = serde_json::from_str(
            r#"{"description":"Conseil","quantity":"1","unitPrice":"100.00","vatRate":"8.10","revenueAccountId":42}"#,
        )
        .expect("une valeur explicite doit être lue");
        assert_eq!(renseigne.revenue_account_id, Some(42));
    }
}
