//! Story 12.1 — endpoints avoirs (notes de crédit).
//!
//! - `GET    /api/v1/credit-notes`        liste paginée (tout rôle)
//! - `POST   /api/v1/credit-notes`        create+issue (Comptable+, RBAC au routing)
//! - `GET    /api/v1/credit-notes/{id}`   détail + lignes (tout rôle)
//! - `GET    /api/v1/credit-notes/{id}/pdf` PDF « Avoir » sans QR Bill (tout rôle)

use axum::Extension;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::mentions_tva::{colonne_tva_imprimee, hors_inscription};
use kesh_core::accounting::pied::Pied;
use kesh_core::accounting::{PriceType, VatRounding};
use kesh_db::entities::{CreditNote, CreditNoteLine, CreditNoteListItem, LineType};
use kesh_db::errors::DbError;
use kesh_db::repositories::{contacts, credit_notes, vat_settings};
use kesh_qrbill::{Currency, InvoiceLinePdf, InvoicePdfData};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::dates_recues::borner;
use crate::errors::AppError;
use crate::helpers::get_company_for;
use crate::middleware::auth::CurrentUser;
use crate::routes::ListResponse;
use crate::routes::invoice_pdf_service::{
    CauseRefusPdf, TvaDuDocument, build_i18n, codes_de_mention, entete_de_la_societe, ligne_pdf,
    map_qrbill_error, numero_tva_imprime, refus, sanitize_filename, split_lines,
};
use crate::routes::invoices::FooterResponse;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditNoteLineResponse {
    pub position: i32,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    pub line_total: Decimal,
    /// Compte de produit débité par cette ligne d'avoir — **lorsqu'il est
    /// renseigné** (Story 16-1a). Symétrique de
    /// `InvoiceLineResponse.revenue_account_id`.
    ///
    /// Recopié tel quel depuis la ligne de facture au moment de l'émission. Il
    /// vaut donc `null` quand la ligne de facture d'origine est elle-même
    /// `null`. Depuis la Story 16-1a-bis, le parc validé avant 16-1a a été
    /// **backfillé** : le cas résiduel se limite aux pièces dont l'écriture
    /// comptable a été retouchée à la main, que le backfill refuse
    /// délibérément de reprendre faute de pouvoir identifier le compte sans
    /// ambiguïté (décision D-B2). Un avoir émis **avant** ce backfill conserve
    /// par ailleurs le compte que son écriture avait réellement débité, qui
    /// peut légitimement différer de celui de sa facture (D-B7).
    ///
    /// ⚠️ `null` ne signifie **pas** « aucune imputation » : l'écriture débite
    /// alors le compte de produit **par défaut de la société tel qu'il est au
    /// moment de l'avoir** (`credit_notes::generate_credit_note_journal_lines`,
    /// `unwrap_or(default_revenue_account_id)`), lequel peut différer du compte
    /// réellement crédité par la facture. Un client qui contrôle la
    /// contre-passation compte par compte doit traiter ce cas explicitement —
    /// cf. le test `null_line_credit_note_falls_back_to_current_default_known_limitation`
    /// et l'avertissement correspondant du CHANGELOG.
    pub revenue_account_id: Option<i64>,
    /// Type de la ligne, recopié de la ligne de facture (Story 49-1a).
    pub line_type: LineType,
    /// Story 85-5 (AC-10 c) — le code TVA recopié de la ligne de facture (85-2),
    /// `null` sans code. Lecture seule. Ce sont les codes du **document** :
    /// l'écriture de l'avoir porte ceux de la vente (miroir), ou aucun au repli.
    pub vat_code_id: Option<i64>,
    /// Story 85-5 (AC-10 c) — le type du prix recopié (`net`).
    pub price_type: PriceType,
}

impl From<CreditNoteLine> for CreditNoteLineResponse {
    fn from(l: CreditNoteLine) -> Self {
        Self {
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
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditNoteResponse {
    pub id: i64,
    pub contact_id: i64,
    pub invoice_id: i64,
    pub credit_note_number: Option<String>,
    pub status: String,
    pub date: NaiveDate,
    /// HT (Σ des lignes).
    pub total_amount: Decimal,
    /// Total TVA comprise, arrondi recopié de la facture compris (Story 90-1,
    /// #1874) — celui du PDF et de la liste, par [`credit_note_pied`] ; égal à
    /// `footer.total` (Story 85-3).
    pub total_ttc: Decimal,
    /// Story 85-3 (AC-10, AC-13) — la règle d'arrondi de la TVA de l'avoir,
    /// recopiée de sa facture.
    pub vat_rounding: VatRounding,
    /// Story 85-3 (AC-10) — le pied de l'avoir, selon sa règle, arrondi recopié.
    pub footer: FooterResponse,
    pub journal_entry_id: Option<i64>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub lines: Vec<CreditNoteLineResponse>,
    /// Story 85-5 (AC-1, AC-10 b) — les avertissements de la création
    /// (`VAT_DOCUMENT_NOT_CODED` d'un repli, forme `{code, details}`), tableau
    /// vide si rien ; présent dans la seule réponse de `POST`, absent du `GET`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<serde_json::Value>>,
}

/// Le pied d'un avoir (Story 85-3) : lignes selon la règle de l'avoir (celle de sa
/// facture) + arrondi recopié de la facture (Story 25-4-c4-a). **Helper unique** du
/// détail, de la réponse du `POST` et du PDF (Story 90-1, #1874) : les trois
/// montrent le même montant. La liste le calcule en SQL (`credit_notes::list`),
/// tenue d'accord par `kesh-db/tests/invoice_amount_due_parity.rs`.
fn credit_note_pied(cn: &CreditNote, lines: &[CreditNoteLine]) -> Result<Pied, AppError> {
    Ok(kesh_db::repositories::invoices::pied_d_avoir(cn, lines)?)
}

impl CreditNoteResponse {
    fn from_parts(cn: CreditNote, lines: Vec<CreditNoteLine>) -> Result<Self, AppError> {
        let pied = credit_note_pied(&cn, &lines)?;
        let total_ttc = pied.total;
        Ok(Self {
            vat_rounding: cn.vat_rounding,
            footer: FooterResponse::from(&pied),
            id: cn.id,
            contact_id: cn.contact_id,
            invoice_id: cn.invoice_id,
            credit_note_number: cn.credit_note_number,
            status: cn.status,
            date: cn.date,
            total_amount: cn.total_amount,
            total_ttc,
            journal_entry_id: cn.journal_entry_id,
            version: cn.version,
            created_at: cn.created_at,
            lines: lines.into_iter().map(Into::into).collect(),
            warnings: None,
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditNoteListItemResponse {
    pub id: i64,
    pub contact_id: i64,
    pub invoice_id: i64,
    pub credit_note_number: Option<String>,
    pub status: String,
    pub date: NaiveDate,
    /// HT (Σ des lignes), inchangé.
    pub total_amount: Decimal,
    /// Total TVA comprise, arrondi recopié compris (Story 90-1, #1874) : la
    /// colonne « Total TTC » de la liste.
    pub total_ttc: Decimal,
}

impl From<CreditNoteListItem> for CreditNoteListItemResponse {
    fn from(item: CreditNoteListItem) -> Self {
        let cn = item.credit_note;
        Self {
            id: cn.id,
            contact_id: cn.contact_id,
            invoice_id: cn.invoice_id,
            credit_note_number: cn.credit_note_number,
            status: cn.status,
            date: cn.date,
            total_amount: cn.total_amount,
            total_ttc: item.total_ttc,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCreditNoteRequest {
    pub invoice_id: i64,
    pub date: NaiveDate,
}

#[derive(Deserialize)]
pub struct ListCreditNotesQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// `GET /api/v1/credit-notes` — liste paginée (les plus récents d'abord).
pub async fn list_credit_notes(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(params): Query<ListCreditNotesQuery>,
) -> Result<Json<ListResponse<CreditNoteListItemResponse>>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let limit = params.limit.unwrap_or(50).clamp(1, 200);
    let offset = params.offset.unwrap_or(0).max(0);
    let (items, total) = credit_notes::list(&state.pool, company.id, limit, offset).await?;
    Ok(Json(ListResponse {
        items: items.into_iter().map(Into::into).collect(),
        total,
        offset,
        limit,
    }))
}

/// `GET /api/v1/credit-notes/{id}` — détail + lignes.
pub async fn get_credit_note(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Json<CreditNoteResponse>, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let (cn, lines) = credit_notes::get(&state.pool, company.id, id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    Ok(Json(CreditNoteResponse::from_parts(cn, lines)?))
}

/// `POST /api/v1/credit-notes` — crée et émet un avoir (Comptable+, RBAC routing).
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2, #536) par l'enveloppe
/// `DbError` [`kesh_db::retry::retry_on_deadlock`] ; le `NewCreditNote` est
/// construit dans la fermeture, à chaque tentative.
pub async fn create_credit_note(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(req): Json<CreateCreditNoteRequest>,
) -> Result<(StatusCode, Json<CreditNoteResponse>), AppError> {
    borner(req.date, "date")?;
    let company = get_company_for(&current_user, &state.pool).await?;
    let issued = kesh_db::retry::retry_on_deadlock("credit_notes::create", || {
        credit_notes::create_credit_note(
            &state.pool,
            kesh_db::entities::NewCreditNote {
                company_id: company.id,
                invoice_id: req.invoice_id,
                date: req.date,
            },
            current_user.acteur(),
        )
    })
    .await?;
    let mut response = CreditNoteResponse::from_parts(issued.credit_note, issued.lines)?;
    response.warnings = Some(issued.warnings);
    Ok((StatusCode::CREATED, Json(response)))
}

/// Construit les données PDF d'un **avoir** — extraite du handler (Story 16-3a,
/// #151) pour être **testable sans base de données**, sur le patron de
/// `build_qrbill_inputs` côté facture.
///
/// ⚠️ Cette extraction n'est pas cosmétique : facture et avoir partagent la
/// **même** fonction de rendu (`dessiner_pages`), si bien que la seule
/// divergence possible entre les deux documents est **ici**, au site de
/// construction. Un test posé dans `kesh-qrbill` ne pourrait donc pas voir un
/// champ oublié côté avoir — il resterait vert. C'est le seul niveau où la
/// couverture de l'avoir est réelle.
///
/// Story 85-6 — `pied` : le pied de l'avoir (règle de sa facture, arrondi recopié) ; `tva` :
/// la TVA du document, lue à la date de l'avoir (C-6-13) avec le pays et le numéro TVA de
/// la **facture d'origine** (AC-9, AC-10) ; `suffixe_tva` : le suffixe des numéros suisses
/// dans la langue du rendu. Story fix-2218 — `colonne_tva` : la colonne TVA, déjà
/// résolue par la route au statut de la **date de la facture créditée**.
#[allow(clippy::too_many_arguments)]
fn build_credit_note_pdf_data(
    cn: &CreditNote,
    pdf_lines: Vec<InvoiceLinePdf>,
    contact: &kesh_db::entities::Contact,
    company: &kesh_db::entities::Company,
    pied: Pied,
    tva: &TvaDuDocument,
    suffixe_tva: &str,
    origin_reference: Option<String>,
    colonne_tva: bool,
) -> InvoicePdfData {
    // Story 66-1a (F6) — l'en-tête de l'AVOIR vient de la même fonction que celui de la
    // facture et du spécimen : plus aucune copie des six champs.
    let entete = entete_de_la_societe(company, tva.numero_societe.as_deref());
    let creditor_vat_number = entete
        .vat_number
        .as_deref()
        .map(|n| numero_tva_imprime(n, suffixe_tva));
    InvoicePdfData {
        invoice_number: cn
            .credit_note_number
            .clone()
            .unwrap_or_else(|| format!("#{}", cn.id)),
        invoice_date: cn.date,
        due_date: None,
        payment_terms: None,
        creditor_name: entete.name,
        creditor_address_lines: entete.address_lines,
        creditor_ide: entete.ide,
        creditor_phone: entete.phone,
        creditor_email: entete.email,
        creditor_website: entete.website,
        debtor_name: contact.name.clone(),
        debtor_address_lines: split_lines(contact.address.as_deref().unwrap_or("")),
        // Story 16-3b (#151) — résolu depuis le CONTACT destinataire (D5), au
        // même titre que le nom et l'adresse : pas de copie dénormalisée sur
        // `invoices`, un changement doit se refléter sur les PDF régénérés.
        //
        // ⚠️ C'EST LE SITE QUE LA MUTATION D'AC7 DOIT TUER. `dessiner_pages`
        // est partagée par la facture et l'avoir : un test posé dans `pdf.rs` ne
        // peut STRUCTURELLEMENT pas discriminer les deux et resterait vert si
        // l'un des deux sites oubliait de renseigner le champ.
        debtor_client_number: contact.client_number.clone(),
        lines: pdf_lines,
        pied,
        mentions: tva.mentions.clone(),
        creditor_vat_number,
        debtor_vat_number: tva.numero_client_imprime(suffixe_tva),
        supply_country: tva.pays.clone(),
        currency: Currency::Chf,
        origin_reference,
        // Un avoir n'est jamais un rappel (Story 25-4-b2).
        reminder: None,
        colonne_tva,
    }
}

/// Ce que le PDF d'un avoir lit de sa facture d'origine : numéro, pays et numéro TVA du
/// client figés, case d'autoliquidation (Story 85-6, 85-6b1) et date (story fix-2218 : elle
/// fait foi pour la colonne TVA).
type LectureDeLaFactureCreditee = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<bool>,
    Option<NaiveDate>,
);

/// `GET /api/v1/credit-notes/{id}/pdf` — PDF « Avoir » (sans QR Bill).
pub async fn get_credit_note_pdf(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let company = get_company_for(&current_user, &state.pool).await?;
    let (cn, lines) = credit_notes::get(&state.pool, company.id, id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    // fix-1374 (#1374) : un avoir se rend sur autant de pages qu'il en faut, sans
    // section de paiement ; seule une ligne plus haute qu'une page entière est
    // refusée, en 400 `INVOICE_TOO_MANY_LINES_FOR_PDF` (phrase neutre).

    let contact = contacts::find_by_id(&state.pool, cn.contact_id)
        .await?
        // Story 35-2a (D8) — la clé de l'avoir, et non celle de la facture.
        .ok_or_else(|| refus(CauseRefusPdf::ContactAbsentAvoir))?;

    // Numéro de la facture d'origine (pour la référence affichée) ; Story 85-6 (AC-9,
    // AC-10) : son pays et son numéro TVA figés, que l'avoir reprend (il n'en porte pas).
    // Story 85-6b1 (AC-9, C-6b-5) : et sa case d'autoliquidation, figée (une facture
    // créditée ne se dévalide plus) ; `NULL` d'avant la story : décochée.
    // Story fix-2218 : et sa date, qui fait foi pour la colonne TVA de l'avoir.
    let facture_creditee: LectureDeLaFactureCreditee = sqlx::query_as(
        "SELECT invoice_number, supply_country, customer_vat_number, reverse_charge, date \
         FROM invoices WHERE id = ? AND company_id = ?",
    )
    .bind(cn.invoice_id)
    .bind(company.id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| AppError::Database(kesh_db::errors::map_db_error(e)))?
    .unwrap_or_default();
    let (origin_number, supply_country, customer_vat_number, case_autoliquidation, date_facture) =
        facture_creditee;

    let pdf_lines: Vec<InvoiceLinePdf> = lines
        .iter()
        .map(|l| {
            ligne_pdf(
                &l.description,
                l.line_type,
                l.quantity,
                l.unit_price,
                l.vat_rate,
                l.line_total,
            )
        })
        .collect();

    // TTC = HT + TVA (cohérent avec la contre-passation) — helper canonique
    // #246 (Story 21-2a), même arithmétique que le débit créance.
    // Story 25-4-c4-a : arrondi figé recopié de la facture compris. Story 90-1 :
    // le même helper que le détail et le `POST`.
    // Story 85-3 : le pied de l'avoir, selon sa règle (celle de sa facture) — montants
    // positifs, la contre-passation gère le signe ; le PDF « Avoir » présente les montants
    // crédités. Story 85-6 : construit une fois, le rendu le lit tel quel.
    let pied = credit_note_pied(&cn, &lines)?;
    // Story 85-6 (AC-8, C-6-13) — la TVA de l'avoir, lue à SA date ; ses codes sont ceux
    // recopiés de la facture (85-2), le pays et le numéro ceux de la facture d'origine.
    let codes =
        codes_de_mention(&state.pool, company.id, lines.iter().map(|l| l.vat_code_id)).await?;
    let tva = TvaDuDocument::lire(
        &state.pool,
        company.id,
        cn.date,
        &codes,
        supply_country,
        customer_vat_number,
        case_autoliquidation == Some(true),
    )
    .await?;

    // Story fix-2218 — la colonne TVA de l'avoir se lit au statut de la date de la
    // **facture créditée** (règle 2), non à celle de l'avoir (ses mentions restent lues à
    // sa propre date, ci-dessus). La facture d'origine introuvable est exclue par la clé
    // étrangère : le repli explicite sur la date de l'avoir ne sert qu'à ce cas impossible
    // (jamais le 1970-01-01 d'un `unwrap_or_default`, qui vaudrait « hors inscription »).
    let date_qui_fait_foi = date_facture.unwrap_or(cn.date);
    let statut_facture =
        vat_settings::status_at(&state.pool, company.id, date_qui_fait_foi).await?;
    let colonne_tva = colonne_tva_imprimee(
        hors_inscription(&statut_facture),
        lines.iter().map(|l| l.vat_rate),
    );

    // i18n facture + surcharge titre/numéro « Avoir » (clés credit-note-pdf-*). La langue
    // reste celle de l'installation (C-6-7, défaut existant tracé hors de la 85-6).
    let mut i18n = build_i18n(&state.i18n, state.config.locale);
    let pdf_data = build_credit_note_pdf_data(
        &cn,
        pdf_lines,
        &contact,
        &company,
        pied,
        &tva,
        i18n.get("invoice-pdf-vat"),
        origin_number,
        colonne_tva,
    );
    i18n.entries.insert(
        "invoice-pdf-title",
        state
            .i18n
            .format(&state.config.locale, "credit-note-pdf-title", None),
    );
    i18n.entries.insert(
        "invoice-pdf-number",
        state
            .i18n
            .format(&state.config.locale, "credit-note-pdf-number", None),
    );

    let pdf_bytes =
        kesh_qrbill::generate_credit_note_pdf(&pdf_data, &i18n).map_err(map_qrbill_error)?;

    let filename = sanitize_filename(cn.credit_note_number.as_deref().unwrap_or("avoir"));
    let disposition = format!("inline; filename=\"avoir-{filename}.pdf\"");

    let mut resp = (StatusCode::OK, pdf_bytes).into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition).unwrap_or_else(|_| HeaderValue::from_static("inline")),
    );
    Ok(resp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn company_with_contact_details() -> kesh_db::entities::Company {
        kesh_db::entities::Company {
            id: 1,
            name: "Démo SA".into(),
            first_name: None,
            last_name: None,
            address: "Rue du Lac 1\n1000 Lausanne".into(),
            address_street: "Rue du Lac".into(),
            address_building: "1".into(),
            address_postal_code: "1000".into(),
            address_city: "Lausanne".into(),
            address_country: "CH".into(),
            ide_number: Some("CHE-123.456.789".into()),
            org_type: kesh_db::entities::OrgType::Pme,
            accounting_language: kesh_db::entities::Language::Fr,
            instance_language: kesh_db::entities::Language::Fr,
            email: Some("contact@demo.ch".into()),
            phone: Some("+41 21 123 45 67".into()),
            website: Some("https://demo.ch".into()),
            is_stub: false,
            books_locked_through: None,
            multi_currency_enabled: false,
            fx_gain_account_id: None,
            fx_loss_account_id: None,
            fx_transit_account_id: None,
            version: 1,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
        }
    }

    fn contact() -> kesh_db::entities::Contact {
        kesh_db::entities::Contact {
            id: 1,
            company_id: 1,
            contact_type: kesh_db::entities::ContactType::Entreprise,
            name: "Client SA".into(),
            first_name: None,
            last_name: None,
            is_client: true,
            is_supplier: false,
            address: Some("Marktgasse 28\n9400 Rorschach".into()),
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            vat_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Default::default(),
            active: true,
            version: 1,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
        }
    }

    fn credit_note() -> CreditNote {
        CreditNote {
            id: 1,
            company_id: 1,
            contact_id: 1,
            invoice_id: 1,
            credit_note_number: Some("A-2026-0001".into()),
            status: "issued".into(),
            date: chrono::NaiveDate::from_ymd_opt(2026, 8, 6).unwrap(),
            total_amount: dec!(100.00),
            rounding_amount: rust_decimal::Decimal::ZERO,
            journal_entry_id: None,
            vat_rounding: Default::default(),
            version: 1,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
        }
    }

    /// **AC5** — l'AVOIR porte les coordonnées de l'émetteur, comme la facture.
    ///
    /// ⚠️ **Ce test ne peut PAS vivre dans `kesh-qrbill`**, et c'est tout son
    /// intérêt : facture et avoir partagent la **même** fonction de rendu
    /// (`dessiner_pages`, un seul appel par générateur). La seule
    /// divergence possible entre les deux documents est donc **au site de
    /// construction** — ici. Un test de rendu resterait vert alors que l'avoir
    /// sortirait sans coordonnées, ce que D3 qualifie de « piège qui coûterait
    /// le plus cher ».
    ///
    /// ⚠️ Et il ne part **pas** d'une fixture de facture par `..base` : le
    /// champ serait hérité et le test passerait **sans exercer aucun code
    /// d'avoir**. La `Company` est construite entière, exprès.
    /// Story 25-4-c4-b — le PDF de l'avoir porte l'arrondi RECOPIÉ de sa facture
    /// (revue de code P1, lentille C : l'AC 6 le promettait sans test).
    #[test]
    fn credit_note_pdf_carries_its_rounding() {
        let cn = kesh_db::entities::CreditNote {
            rounding_amount: dec!(-0.02),
            ..credit_note()
        };
        let data = build_credit_note_pdf_data(
            &cn,
            vec![],
            &contact(),
            &company_with_contact_details(),
            credit_note_pied(&cn, &[]).unwrap(),
            &TvaDuDocument::default(),
            "TVA",
            None,
            true,
        );
        assert_eq!(data.pied.arrondi, dec!(-0.02));
    }

    /// Le pied d'un avoir sans ligne (les tests de l'en-tête n'en lisent pas les montants).
    fn pied_vide(cn: &CreditNote) -> Pied {
        credit_note_pied(cn, &[]).unwrap()
    }

    /// **Story 85-6 (AC-9, AC-10, AC-11)** — l'AVOIR porte les mentions, le numéro TVA de la
    /// société mis en forme, et le pays et le numéro du client que lui passe sa route (ceux
    /// de la facture d'origine) — au site de construction de l'avoir, que le rendu partagé
    /// ne peut pas discriminer de celui de la facture.
    #[test]
    fn credit_note_pdf_carries_the_vat_of_the_document() {
        let tva = TvaDuDocument {
            mentions: vec![
                kesh_core::accounting::mentions_tva::MentionTva::ALetranger,
                kesh_core::accounting::mentions_tva::MentionTva::Exclue,
            ],
            numero_societe: Some("CHE109322551".into()),
            numero_client: Some("FR12345678901".into()),
            pays: Some("FR".into()),
            hors_inscription: false,
        };
        let data = build_credit_note_pdf_data(
            &credit_note(),
            vec![],
            &contact(),
            &company_with_contact_details(),
            pied_vide(&credit_note()),
            &tva,
            "IVA",
            Some("F-2026-0001".into()),
            true,
        );
        assert_eq!(data.mentions, tva.mentions);
        assert_eq!(
            data.creditor_vat_number.as_deref(),
            Some("CHE-109.322.551 IVA")
        );
        assert_eq!(data.debtor_vat_number.as_deref(), Some("FR12345678901"));
        assert_eq!(data.supply_country.as_deref(), Some("FR"));
    }

    #[test]
    fn credit_note_pdf_carries_the_issuer_contact_details() {
        let company = company_with_contact_details();
        let data = build_credit_note_pdf_data(
            &credit_note(),
            vec![],
            &contact(),
            &company,
            pied_vide(&credit_note()),
            &TvaDuDocument::default(),
            "TVA",
            None,
            true,
        );

        // Story 66-1a (F6, M3-P3) — les six champs d'en-tête, contre des LITTÉRAUX de la
        // fixture (jamais contre `entete_de_la_societe`, qui serait l'autre côté du même
        // extracteur).
        assert_eq!(data.creditor_name, "Démo SA");
        assert_eq!(
            data.creditor_address_lines,
            vec!["Rue du Lac 1".to_string(), "1000 Lausanne".to_string()]
        );
        assert_eq!(data.creditor_ide.as_deref(), Some("CHE-123.456.789"));
        assert_eq!(
            data.creditor_phone.as_deref(),
            Some("+41 21 123 45 67"),
            "l'avoir doit porter le téléphone de l'émetteur"
        );
        assert_eq!(
            data.creditor_email.as_deref(),
            Some("contact@demo.ch"),
            "l'avoir doit porter l'e-mail de l'émetteur"
        );
        assert_eq!(
            data.creditor_website.as_deref(),
            Some("https://demo.ch"),
            "l'avoir doit porter le site web de l'émetteur"
        );
    }

    /// **AC7** (Story 16-3b, #151) — l'AVOIR porte le numéro de client du
    /// destinataire, comme la facture.
    ///
    /// Même raison d'être que le test ci-dessus, et même précaution : le
    /// `Contact` est construit **entier** par le helper, jamais hérité d'une
    /// fixture de facture par `..base` — c'est précisément ce qui avait rendu
    /// muet le test d'AC5 de la Story 16-3a. La mutation à tuer est « ne pas
    /// renseigner `debtor_client_number` au site de construction de l'avoir » ;
    /// aucun test posé dans `pdf.rs` ne peut la voir, `dessiner_pages`
    /// étant partagée par les deux documents.
    #[test]
    fn credit_note_pdf_carries_the_debtor_client_number() {
        let mut c = contact();
        c.client_number = Some("CLI-2026-00042".into());

        let data = build_credit_note_pdf_data(
            &credit_note(),
            vec![],
            &c,
            &company_with_contact_details(),
            pied_vide(&credit_note()),
            &TvaDuDocument::default(),
            "TVA",
            None,
            true,
        );

        assert_eq!(
            data.debtor_client_number.as_deref(),
            Some("CLI-2026-00042"),
            "l'avoir doit porter le numéro de client du destinataire"
        );
    }

    /// Symétrique du précédent : un contact sans numéro ne fabrique aucune
    /// valeur. Sans ce cas, un `Some(String::new())` ou un défaut quelconque
    /// passerait le test ci-dessus et dessinerait une ligne vide sur le PDF.
    #[test]
    fn credit_note_pdf_leaves_client_number_absent_when_the_contact_has_none() {
        let data = build_credit_note_pdf_data(
            &credit_note(),
            vec![],
            &contact(),
            &company_with_contact_details(),
            pied_vide(&credit_note()),
            &TvaDuDocument::default(),
            "TVA",
            None,
            true,
        );
        assert_eq!(data.debtor_client_number, None);
    }
}
