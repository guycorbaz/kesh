//! Story 20.3a — service de génération du PDF QR-facture, factorisé depuis
//! le handler HTTP `get_invoice_pdf` (Story 5.3) pour être réutilisable par
//! l'envoi de facture par e-mail (Story 20-3b, PDF en pièce jointe).
//!
//! Charge la facture validée (scopée à la company), les lignes, le contact,
//! le compte bancaire primary, puis délègue à `kesh-qrbill` pour produire le
//! PDF. La `locale` est un paramètre : la langue des documents du débiteur,
//! celle du contact ou, à défaut, `instance_language`. Le PDF de la facture,
//! téléchargé comme envoyé, passe par `issued_invoice_pdf` (`client_language`),
//! qui le fige ; les rappels, par `invoice_email` (`resolve_language`).
//!
//! Héberge aussi les helpers PDF partagés avec `credit_notes.rs`
//! (`build_i18n`, `map_qrbill_error`, `sanitize_filename`, `split_lines`,
//! `reponse_pdf`) —
//! couplage route→service plutôt que route→route. Le PDF se rend sur autant de
//! pages qu'il en faut (fix-1374, #1374) : aucun pré-filtre sur le nombre de lignes.

use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use kesh_core::accounting::mentions_tva::{CodeDeMention, MentionTva, mentions_du_document};
use kesh_core::accounting::vat_settings::StatutTva;
use kesh_core::types::CheNumber;
use kesh_db::entities::{
    BankAccount, Company, Invoice, InvoiceLine, LeaseKind, LineType, VatCode, contact::Contact,
};
use kesh_db::errors::DbError;
use kesh_db::repositories::{
    bank_accounts, contacts, invoice_reminders, invoice_settlements, invoices, vat_codes,
    vat_settings,
};
use kesh_i18n::Locale;
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, QrBillData,
    QrBillError, QrBillI18n, Reference, ReminderPdf,
    validation::{build_qrr, normalize_iban},
};
use rust_decimal::Decimal;
use std::collections::{BTreeSet, HashMap};

use crate::errors::AppError;

use super::tx::begin_sur;

/// Story 49-1b (#1242, D10) — **le seul** constructeur d'une ligne du PDF, pour la facture,
/// le rappel et l'avoir : il porte le seul `match` du type de ligne de la base vers celui de
/// `kesh-qrbill`, **exhaustif et sans joker** — un type de ligne neuf ne compile plus tant
/// que son rendu n'est pas décidé. Les montants sont recopiés tels quels : une ligne non
/// chiffrée porte zéro (contrainte `chk_*_unpriced_neutral`, 49-1a), le rendu ne les dessine
/// pas.
pub(crate) fn ligne_pdf(
    description: &str,
    line_type: LineType,
    quantity: Decimal,
    unit_price: Decimal,
    vat_rate: Decimal,
    line_total: Decimal,
) -> InvoiceLinePdf {
    let kind = match line_type {
        LineType::Priced => LinePdfKind::Priced,
        LineType::Comment => LinePdfKind::Comment,
        LineType::Heading => LinePdfKind::Heading,
    };
    InvoiceLinePdf {
        kind,
        description: description.to_string(),
        quantity,
        unit_price,
        vat_rate,
        line_total,
    }
}

/// Story 85-6 (AC-10, AC-11) — un numéro TVA tel qu'il s'imprime : un numéro suisse (stocké
/// normalisé, `CHE` + 9 chiffres) par `CheNumber::formatted`, suivi du suffixe de la langue du
/// document (`suffixe` : la clé `invoice-pdf-vat`, *TVA*, *MWST*, *IVA*, *VAT*) ; tout autre
/// numéro tel qu'il est stocké.
pub(crate) fn numero_tva_imprime(numero: &str, suffixe: &str) -> String {
    match CheNumber::new(numero) {
        Ok(che) => format!("{} {suffixe}", che.formatted()),
        Err(_) => numero.trim().to_string(),
    }
}

/// Story 85-6 (AC-7) — un code TVA tel que les mentions le lisent : **son genre et son
/// chiffre**, jamais son nom. Story 85-6b1 (AC-1) : par la seule conversion
/// `VatCode → CodeLu` (`vat_lines::code_lu`), puis `CodeDeMention::from` — l'attribut
/// d'autoliquidation compris. `None` pour une base incohérente (genre inconnu,
/// juridiction mal formée, chiffre hors bornes : la mention est omise plutôt que le PDF
/// refusé).
pub(crate) fn code_de_mention(code: &VatCode) -> Option<CodeDeMention> {
    kesh_db::repositories::vat_lines::code_lu(code)
        .ok()
        .map(|l| CodeDeMention::from(&l))
}

/// Story 85-6 (AC-7) — les codes des lignes d'un document, lus en une requête, scopés à la
/// société (`vat_codes::find_by_ids_for_company`), sans doublon.
pub(crate) async fn codes_de_mention(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    code_ids: impl IntoIterator<Item = Option<i64>>,
) -> Result<Vec<CodeDeMention>, AppError> {
    let ids: Vec<i64> = code_ids
        .into_iter()
        .flatten()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let codes = vat_codes::find_by_ids_for_company(pool, company_id, &ids).await?;
    Ok(codes
        .iter()
        .filter_map(|c| {
            let lu = code_de_mention(c);
            if lu.is_none() {
                tracing::warn!("vat_codes {} : code incohérent, aucune mention", c.id);
            }
            lu
        })
        .collect())
}

/// Story 85-6 — ce qu'un document imprimé dit de la TVA, résolu **une fois** à sa date :
/// les mentions (AC-7 à AC-9), le numéro de l'inscription de la société (AC-11, stocké
/// normalisé, seulement à une date assujettie), le numéro TVA et le pays figés du client
/// (AC-10).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TvaDuDocument {
    pub mentions: Vec<MentionTva>,
    pub numero_societe: Option<String>,
    pub numero_client: Option<String>,
    pub pays: Option<String>,
}

impl TvaDuDocument {
    /// Lit le statut TVA de la société à `date` par le seul lecteur existant
    /// (`vat_settings::status_and_number_at`, filtre suisse, AC-8), puis résout les
    /// mentions des `codes` (non assujetti : aucune, ni numéro de la société) et, Story
    /// 85-6b1 (AC-10), l'autoliquidation si la case figée `autoliquidation` est cochée,
    /// quel que soit l'assujettissement (C-6b-2).
    pub(crate) async fn lire(
        pool: &sqlx::MySqlPool,
        company_id: i64,
        date: NaiveDate,
        codes: &[CodeDeMention],
        pays: Option<String>,
        numero_client: Option<String>,
        autoliquidation: bool,
    ) -> Result<Self, AppError> {
        let (statut, numero_societe) =
            vat_settings::status_and_number_at(pool, company_id, date).await?;
        let assujetti = matches!(statut, StatutTva::Assujetti { .. });
        Ok(Self {
            mentions: mentions_du_document(codes, assujetti, autoliquidation),
            numero_societe,
            numero_client,
            pays,
        })
    }

    /// Le numéro TVA du client mis en forme pour le PDF, dans la langue de `suffixe` (celui
    /// de la société passe par l'en-tête, [`entete_de_la_societe`]).
    pub(crate) fn numero_client_imprime(&self, suffixe: &str) -> Option<String> {
        self.numero_client
            .as_deref()
            .map(|n| numero_tva_imprime(n, suffixe))
    }
}

/// Les lignes du PDF d'une facture, par [`ligne_pdf`] — pour le rendu et pour le contrôle
/// de la validation (une seule construction).
fn lignes_pdf(lines: &[InvoiceLine]) -> Vec<InvoiceLinePdf> {
    lines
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
        .collect()
}

/// Story 49-4a (#1364, D1), réduite par fix-1374 (#1374, D10) — chaque ligne d'un
/// **brouillon** tient-elle sur une page de son PDF ? Appelé par la validation, **avant**
/// toute écriture : la facture se rend sur autant de pages qu'il en faut, et le seul refus
/// restant — une ligne plus haute qu'une page entière, un commentaire fait surtout de lignes
/// vides ou une désignation — se lit quand le brouillon se corrige encore. Le contrôle est celui de
/// `kesh-qrbill` ([`kesh_qrbill::controler_les_lignes`], le plan même du rendu) ; il ne
/// dépend ni du récapitulatif, ni de l'arrondi, ni du rappel.
///
/// # Errors
///
/// [`AppError::InvoiceLinesDoNotFitPdf`], avec le rang de la ligne, le début de son texte
/// ([`extrait_de_ligne`]), ses lignes imprimées et celles d'une page.
pub(crate) fn controler_la_capacite_du_pdf(lines: &[InvoiceLine]) -> Result<(), AppError> {
    kesh_qrbill::controler_les_lignes(&lignes_pdf(lines)).map_err(|hors| {
        AppError::InvoiceLinesDoNotFitPdf {
            ligne: hors.ligne,
            extrait: lines
                .get(hors.ligne - 1)
                .map(|l| extrait_de_ligne(&l.description))
                .unwrap_or_default(),
            besoin: hors.besoin,
            place: hors.place,
        }
    })
}

/// Le nombre de caractères au plus de l'extrait d'une ligne refusée (fix-1374, D11).
const EXTRAIT_MAX_CARACTERES: usize = 30;

/// Le début du texte d'une ligne, pour le message de validation (fix-1374, D11) : sa
/// **première ligne**, coupée à la largeur du commentaire
/// ([`kesh_qrbill::premiere_ligne_imprimee`] : sauts de ligne, caractères sans largeur, tiret
/// conditionnel), rognée, 30 caractères au plus.
pub(crate) fn extrait_de_ligne(description: &str) -> String {
    kesh_qrbill::premiere_ligne_imprimee(description)
        .map(|l| l.trim().chars().take(EXTRAIT_MAX_CARACTERES).collect())
        .unwrap_or_default()
}

/// PDF de facture généré, prêt à être servi (handler HTTP) ou attaché
/// (e-mail Story 20-3b).
pub struct RenderedInvoicePdf {
    /// Contenu binaire du PDF.
    pub bytes: Vec<u8>,
    /// Nom de fichier déjà sanitizé, sans extension ni chemin — ex. "F-2026-0042"
    /// (le caller ajoute le préfixe/extension de son Content-Disposition ou
    /// de son attachment). Dérivé de `invoice.invoice_number` via
    /// `sanitize_filename`.
    pub filename_base: String,
    /// Story 25-6-b (#387) — la `version` de la facture **lue pour ce rendu**.
    /// Le gel la pose en garde : une facture qui a changé pendant le rendu
    /// n'est jamais figée sur des données périmées.
    pub invoice_version: i32,
}

/// Le document à produire (Story 25-4-b2, #416) : la facture, ou un **rappel**
/// pour le montant restant. Un paramètre qui dit ce qu'il porte, plutôt qu'un
/// booléen : `render_document(…, PdfDocument::Invoice)` se relit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PdfDocument {
    /// La facture : titre « Facture », QR au TTC — inchangée (téléchargement,
    /// envoi et renvoi de facture).
    Invoice,
    /// Un rappel : titre « Rappel », bloc réglé / reste / frais, QR au **reste
    /// dû**. Les montants sont **déjà calculés** par [`reminder_amounts`] — la
    /// construction des entrées QR reste testable sans base.
    Reminder(ReminderAmounts),
}

/// Les montants d'un rappel, calculés **une fois** et partagés par le texte
/// (`{totalDue}`), le PDF et la QR (Story 25-4-b2, AC 7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReminderAmounts {
    /// Total des règlements enregistrés.
    pub amount_settled: Decimal,
    /// Reste dû **arrondi au centime** (`MidpointAwayFromZero`), strictement
    /// positif — le montant de la QR.
    pub amount_due: Decimal,
    /// Les frais **non encaissés** après l'envoi (Story 67-1a, D10, D28) : ceux du
    /// dernier rappel non annulé de chaque autre niveau, plus ceux de ce rappel (qui
    /// devient le dernier de son niveau), moins la part déjà encaissée. La QR porte
    /// `amount_due + fees` : un virement de ce montant est proposé et encaissé.
    pub fees: Decimal,
    /// Le niveau du rappel (message libre de la QR, D17).
    pub level_number: i16,
}

/// Arrondit un reste dû brut au centime et refuse ce qui ne se réclame pas
/// (Story 25-4-b2, AC 7 et 9). Le refus porte sur la valeur **arrondie** : un
/// reste de 0.004 est refusé ici, au lieu d'atteindre une QR invalide et de
/// ressortir en `INVOICE_NOT_PDF_READY`.
pub fn reminder_amount_due(raw: Decimal) -> Result<Decimal, AppError> {
    // Story 25-4-c3-b (AC 1) : la définition unique du reste dû au centime.
    let due = kesh_db::repositories::invoice_settlements::amount_due_to_centime(raw);
    if due <= Decimal::ZERO {
        return Err(AppError::ReminderNothingDue);
    }
    Ok(due)
}

/// Calcule les montants d'un rappel de niveau `level_number` (Story 25-4-b2).
///
/// Le reste dû vient d'`invoice_settlements::amount_due` (forme scalaire : une
/// facture à la fois) — jamais réécrit. ⚠️ `amount_due` et `amount_settled` ne
/// prennent pas de `company_id` : l'appelant DOIT avoir chargé la facture par
/// `find_by_id_with_lines(pool, company.id, …)`, qui porte le scoping.
///
/// ⛔ Les trois lectures se font dans UNE transaction (revue de code 25-4-b2, P1) :
/// sous REPEATABLE READ, elles voient le même instantané. Lues séparément, un
/// règlement inséré entre deux d'entre elles rendait « déjà réglé » et « reste à
/// payer » incohérents entre eux, et la QR pouvait réclamer un reste d'avant le
/// paiement.
pub async fn reminder_amounts(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    invoice_id: i64,
    level_number: i16,
    level_fee: Decimal,
) -> Result<ReminderAmounts, AppError> {
    let mut tx = begin_sur(pool).await?;
    let raw_due = invoice_settlements::amount_due(&mut *tx, invoice_id).await?;
    let amount_settled = invoice_settlements::amount_settled(&mut *tx, invoice_id).await?;
    // Story 67-1a (D10, D28) : la fonction commune des frais non encaissés, telle
    // qu'elle sera après l'enregistrement de ce rappel — la QR émise vaut alors
    // `A + unpaid_fees` lu ensuite, réémission à frais réduits comprise.
    let fees = invoice_reminders::unpaid_fees_if_sent(
        &mut *tx,
        company_id,
        invoice_id,
        level_number,
        level_fee,
    )
    .await?;
    // Lecture seule : rien à valider, la transaction ne sert qu'à l'instantané.
    tx.rollback()
        .await
        .map_err(|e| AppError::Internal(format!("rollback tx: {e}")))?;
    let amount_due = reminder_amount_due(raw_due)?;
    Ok(ReminderAmounts {
        amount_settled,
        amount_due,
        fees,
        level_number,
    })
}

/// Génère le PDF QR-facture d'une facture **validée** — la facture ou un
/// rappel (Story 25-4-b2) —, scopée à `company` (anti-IDOR).
///
/// Contrat d'autorisation : `company` DOIT provenir d'une source déjà
/// autorisée pour l'utilisateur courant (typiquement `get_company_for`) —
/// le service ne re-vérifie pas ce droit. Le scoping de la facture est
/// garanti par `find_by_id_with_lines(pool, company.id, …)`.
///
/// Séquence : chargement facture + lignes, validations (statut, nombre de
/// lignes, contact, compte bancaire primary), mapping `kesh-qrbill`,
/// génération. Le titre du rappel est résolu dans `locale` — celle du contact
/// pour un envoi —, pas dans celle de l'installation.
///
/// ⛔ **Story 25-6-b (#387) : la facture ne se rend plus directement.** Son
/// PDF passe par `issued_invoice_pdf::get_or_freeze`, qui le fige au premier
/// rendu et le relit ensuite ; appeler ici avec [`PdfDocument::Invoice`]
/// produirait un document qui n'est pas celui émis. L'ancienne fonction
/// `render` a été retirée pour cette raison. Les rappels, eux, restent
/// régénérés (#502).
pub async fn render_document(
    pool: &sqlx::MySqlPool,
    i18n: &kesh_i18n::I18nBundle,
    locale: Locale,
    company: &Company,
    invoice_id: i64,
    document: PdfDocument,
) -> Result<RenderedInvoicePdf, AppError> {
    // Chargement facture + lignes (scopé company).
    let (invoice, lines) = invoices::find_by_id_with_lines(pool, company.id, invoice_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;

    if invoice.status != "validated" {
        return Err(AppError::InvoiceNotValidated);
    }

    // Contact (débiteur).
    let contact = contacts::find_by_id(pool, invoice.contact_id)
        .await?
        .ok_or_else(|| refus(CauseRefusPdf::ContactAbsent))?;

    // Primary bank account.
    let primary_bank = bank_accounts::find_primary(pool, company.id)
        .await?
        .ok_or_else(|| refus(CauseRefusPdf::CompteAbsent))?;

    // Construction des structures kesh-qrbill.
    // Pays ISO-3166-1 alpha-2 depuis companies.country / contacts.country
    // (ajoutés en v0.1 via migration 20260418000001, DEFAULT 'CH').
    let creditor_country = fetch_country(pool, "companies", company.id).await?;
    let debtor_country = fetch_country(pool, "contacts", contact.id).await?;

    // Story 31-5 (#504) — le préfixe de la communication de la QR, dans la
    // langue du document (`locale`, celle du reste du PDF). Clé sans variable :
    // aucune marque d'isolation Fluent n'entre dans la QR.
    // Story 67-1a (D17) : un rappel porte « Rappel N de la facture », suivi du
    // numéro ; les marques d'isolation de Fluent autour de N sont retirées (elles
    // entreraient dans la QR).
    let qr_message_prefix = qr_message_prefix_for(i18n, &locale, &document);
    let periode = periode_du_message_qr(i18n, &locale, &document, &invoice);
    // Story 85-6 (AC-7 à AC-11) — la TVA du document, à la date de la facture : mentions,
    // numéro de l'inscription, pays et numéro TVA figés du client. Le rappel reprend ceux
    // de sa facture (AC-6) : même date, mêmes codes, même construction.
    let codes = codes_de_mention(pool, company.id, lines.iter().map(|l| l.vat_code_id)).await?;
    let tva = TvaDuDocument::lire(
        pool,
        company.id,
        invoice.date,
        &codes,
        invoice.supply_country.clone(),
        invoice.customer_vat_number.clone(),
        // Story 85-6b1 (AC-10) : la case figée de la facture (`NULL` d'avant la
        // story : décochée).
        invoice.reverse_charge == Some(true),
    )
    .await?;
    let qr_i18n = build_i18n(i18n, locale);
    let (qr_data, pdf_data) = build_qrbill_inputs(
        &invoice,
        &lines,
        &contact,
        company,
        &primary_bank,
        &creditor_country,
        &debtor_country,
        document,
        MessageQr {
            prefixe: &qr_message_prefix,
            periode: periode.as_deref(),
        },
        &tva,
        qr_i18n.get("invoice-pdf-vat"),
    )?;

    // Génération.
    let bytes = kesh_qrbill::generate_qr_bill_pdf(&qr_data, &pdf_data, &qr_i18n)
        .map_err(map_qrbill_error)?;

    let filename_base = sanitize_filename(invoice.invoice_number.as_deref().unwrap_or("facture"));

    Ok(RenderedInvoicePdf {
        bytes,
        filename_base,
        invoice_version: invoice.version,
    })
}

/// Le préfixe du message libre de la QR, dans la langue du document : « Facture »
/// pour la facture (Story 31-5, #504), « Rappel N de la facture » pour un rappel
/// (Story 67-1a, D17). Les marques d'isolation que Fluent pose autour de N sont
/// retirées : elles entreraient dans la QR.
fn qr_message_prefix_for(
    i18n: &kesh_i18n::I18nBundle,
    locale: &Locale,
    document: &PdfDocument,
) -> String {
    match document {
        PdfDocument::Invoice => i18n.format(locale, "invoice-qr-message-prefix", None),
        PdfDocument::Reminder(a) => {
            let mut args = kesh_i18n::FluentArgs::new();
            args.set("level", a.level_number);
            i18n.format(locale, "reminder-qr-message-prefix", Some(&args))
                .replace(['\u{2068}', '\u{2069}'], "")
        }
    }
}

/// La période d'une facture **de loyer**, pour le message libre de sa QR (Story
/// 80-5a-bis) : « loyer du 01.02.2027 au 28.02.2027 », dans la langue du document, sans
/// les marques d'isolation de Fluent. `None` pour un rappel, une facture ordinaire et une
/// facture de décompte.
fn periode_du_message_qr(
    i18n: &kesh_i18n::I18nBundle,
    locale: &Locale,
    document: &PdfDocument,
    invoice: &Invoice,
) -> Option<String> {
    let (PdfDocument::Invoice, Some(LeaseKind::Rent), Some(debut), Some(fin)) = (
        document,
        invoice.lease_kind,
        invoice.lease_period_start,
        invoice.lease_period_end,
    ) else {
        return None;
    };
    let mut args = kesh_i18n::FluentArgs::new();
    args.set("start", debut.format("%d.%m.%Y").to_string());
    args.set("end", fin.format("%d.%m.%Y").to_string());
    Some(
        i18n.format(locale, "lease-qr-period-rent", Some(&args))
            .replace(['\u{2068}', '\u{2069}'], ""),
    )
}

/// Ce que porte le message libre de la QR autour du numéro.
#[derive(Clone, Copy)]
struct MessageQr<'a> {
    /// « Facture », « Rappel 2 de la facture » ([`qr_message_prefix_for`]).
    prefixe: &'a str,
    /// La période d'un loyer ([`periode_du_message_qr`]).
    periode: Option<&'a str>,
}

/// Longueur maximale du message libre d'une QR-facture (SIX 2.2, `USTRD_MAX`).
const QR_MESSAGE_MAX_CHARS: usize = 140;

/// Le message libre de la QR : « `<préfixe> <numéro>` », borné à 140 caractères
/// **sans jamais couper le numéro** (Story 67-1a, D17) : c'est le préfixe qui se
/// raccourcit — le rapprochement cherche dans la communication le numéro
/// **complet** (`kesh_reconciliation::matching::cites_number`, Story 116-5), pour
/// qui paie sans référence QR. Un numéro qui
/// dépasserait seul la borne est gardé en entier jusqu'à elle.
///
/// La période d'un loyer suit le numéro, « `<préfixe> <numéro>, <période>` », **entière ou
/// pas du tout** : au-delà de la borne, elle tombe d'abord (Story 80-5a-bis).
fn qr_unstructured_message(message: MessageQr<'_>, number: &str) -> String {
    let MessageQr {
        prefixe: prefix,
        periode,
    } = message;
    if let Some(periode) = periode {
        let entier = format!("{prefix} {number}, {periode}");
        if entier.chars().count() <= QR_MESSAGE_MAX_CHARS {
            return entier;
        }
    }
    let number_len = number.chars().count();
    if number_len >= QR_MESSAGE_MAX_CHARS {
        return number.chars().take(QR_MESSAGE_MAX_CHARS).collect();
    }
    let room = QR_MESSAGE_MAX_CHARS - number_len - 1;
    let head: String = prefix.chars().take(room).collect();
    format!("{} {number}", head.trim_end())
}

/// Convertit les entités DB en `QrBillData` + `InvoicePdfData`.
///
/// `message_qr` : ce qui entoure le numéro dans la communication de la QR, résolu par
/// l'appelant dans la langue du document (clé `invoice-qr-message-prefix`, Story 31-5,
/// #504 ; période d'un loyer). `tva` : la TVA du document
/// (Story 85-6), `suffixe_tva` : le suffixe des numéros TVA suisses dans la langue du
/// document (clé `invoice-pdf-vat`).
#[allow(clippy::too_many_arguments)]
fn build_qrbill_inputs(
    invoice: &Invoice,
    lines: &[InvoiceLine],
    contact: &Contact,
    company: &Company,
    primary_bank: &BankAccount,
    creditor_country: &str,
    debtor_country: &str,
    document: PdfDocument,
    message_qr: MessageQr<'_>,
    tva: &TvaDuDocument,
    suffixe_tva: &str,
) -> Result<(QrBillData, InvoicePdfData), AppError> {
    // Story 66-1a (F6) — le créancier et l'en-tête de la société, partagés avec le
    // spécimen de l'e-mail d'essai (et, pour l'en-tête, avec l'avoir).
    let creditor = adresse_qr_du_creancier(company, creditor_country)?;
    let entete = entete_de_la_societe(company, tva.numero_societe.as_deref());

    // Adresse débiteur — STRUCTURÉE type S (#213). Requise et complète (NPA + localité).
    let Some(a) = contact.structured_address() else {
        return Err(refus(CauseRefusPdf::AdresseClientRequise));
    };
    adresse_complete(Partie::Client, &a.postal_code, &a.city)?;
    let debtor = Address {
        address_type: AddressType::Structured,
        name: contact.name.clone(),
        line1: a.street.clone(),
        line2: a.building.clone(),
        postal_code: a.postal_code.clone(),
        town: a.city.clone(),
        country: if a.country.trim().is_empty() {
            debtor_country.to_string()
        } else {
            a.country.clone()
        },
    };
    pays_iso(Partie::Client, &debtor.country)?;

    // IBAN / QR-IBAN + référence.
    let (iban, reference) = match primary_bank.qr_iban.as_deref() {
        Some(qr) if !qr.trim().is_empty() => {
            // Story 35-2a (D5) — une QRR qui ne se construit pas est une panne
            // interne, que l'utilisateur ne corrige pas : le message le dit, le
            // détail va au journal.
            let qrr = build_qrr(company.id as u64, invoice.id as u64).map_err(|e| {
                tracing::warn!("build_qrr failed: {e}");
                refus(CauseRefusPdf::PanneInterne)
            })?;
            (normalize_iban(qr), Reference::Qrr(qrr))
        }
        _ => {
            // Story 34-11a1 (#972, AC-3) — un principal sans IBAN est exclu par
            // le schéma (`chk_bank_accounts_card_shape` : une carte n'est jamais
            // principale ; `chk_bank_accounts_bank_has_iban`). Si le schéma
            // venait à le permettre, erreur interne, jamais de panique.
            let iban = primary_bank.iban.as_deref().ok_or_else(|| {
                AppError::Internal(format!(
                    "compte bancaire principal {} sans IBAN : QR-facture impossible",
                    primary_bank.id
                ))
            })?;
            (normalize_iban(iban), Reference::None)
        }
    };

    // #246 (Story 21-2a) : le montant réclamé par le QR et affiché sous
    // « Total TTC » est le TTC canonique (helper kesh-core, même arithmétique
    // que le débit créance) — `total_amount` est le HT comptable et ne doit
    // JAMAIS être présenté comme montant dû.
    //
    // Story 25-4-c4-a (#494) : arrondi à 5 centimes figé à la validation compris.
    // Story 85-3 (AC-8) : le total du PIED, selon la règle de la pièce — le même
    // que l'écran, l'e-mail, le reste dû et l'écriture.
    let pied = kesh_db::repositories::invoices::pied_de_facture(invoice, lines)?;
    let total_ttc = pied.total;

    // Story 25-4-b2 (#416, AC 7) : la QR d'un rappel porte les montants du texte et
    // du bloc imprimé. ⛔ La référence ci-dessous ne dépend PAS du document : c'est
    // ce que lit le rapprochement. Le message dépend du document (Story 67-1a, D17 :
    // « Rappel N de la facture X ») et de la LANGUE (Story 31-5, #504) ; le
    // rapprochement y cherche le numéro complet, non le préfixe (Story 116-5).
    // Story 67-1a (D10) : la QR d'un rappel porte le reste dû PLUS les frais non
    // encaissés — le paiement exact `R + frais` est proposé et encaissé (l'excédent
    // au produit des frais). Même référence que la facture ; le message, lui, dit
    // « Rappel N de la facture X » (D17).
    let (qr_amount, reminder) = match document {
        PdfDocument::Invoice => (total_ttc, None),
        PdfDocument::Reminder(a) => {
            // Défense : `reminder_amounts` ne produit jamais un reste ≤ 0.
            let due = reminder_amount_due(a.amount_due)?;
            (
                due + a.fees,
                Some(ReminderPdf {
                    amount_settled: a.amount_settled,
                    amount_due: due,
                    fees: a.fees,
                }),
            )
        }
    };

    let qr_data = QrBillData {
        creditor_iban: iban,
        creditor: creditor.clone(),
        ultimate_debtor: Some(debtor.clone()),
        amount: Some(qr_amount),
        currency: Currency::Chf,
        reference,
        unstructured_message: invoice
            .invoice_number
            .as_ref()
            .map(|n| qr_unstructured_message(message_qr, n)),
        billing_information: None,
    };

    let invoice_lines_pdf: Vec<InvoiceLinePdf> = lignes_pdf(lines);
    let creditor_vat_number = entete
        .vat_number
        .as_deref()
        .map(|n| numero_tva_imprime(n, suffixe_tva));
    let debtor_vat_number = tva.numero_client_imprime(suffixe_tva);

    let pdf_data = InvoicePdfData {
        invoice_number: invoice
            .invoice_number
            .clone()
            .unwrap_or_else(|| format!("#{}", invoice.id)),
        invoice_date: invoice.date,
        due_date: invoice.due_date,
        payment_terms: invoice.payment_terms.clone(),
        // Story 66-1a (F6) — les six champs d'en-tête viennent de la seule
        // `entete_de_la_societe`, partagée par la facture, l'avoir et le spécimen :
        // un site ne peut plus en oublier un (garde statique
        // `entete_lue_dans_la_seule_fonction_partagee`).
        creditor_name: entete.name,
        creditor_address_lines: entete.address_lines,
        creditor_ide: entete.ide,
        creditor_phone: entete.phone,
        creditor_email: entete.email,
        creditor_website: entete.website,
        debtor_name: contact.name.clone(),
        debtor_address_lines: split_lines(contact.address.as_deref().unwrap_or_default()),
        // Story 16-3b (#151) — résolu depuis le CONTACT destinataire (D5), au
        // même titre que le nom et l'adresse : pas de copie dénormalisée sur
        // `invoices`, un changement doit se refléter sur les PDF régénérés.
        //
        // ⚠️ C'EST LE SITE QUE LA MUTATION D'AC7 DOIT TUER. `dessiner_pages`
        // est partagée par la facture et l'avoir : un test posé dans `pdf.rs` ne
        // peut STRUCTURELLEMENT pas discriminer les deux et resterait vert si
        // l'un des deux sites oubliait de renseigner le champ.
        debtor_client_number: contact.client_number.clone(),
        lines: invoice_lines_pdf,
        // Story 85-6 (AC-1) — le pied, construit une fois (règle de la pièce, arrondi figé :
        // un rappel montre aussi le sien) ; le rendu le lit sans rien recalculer.
        pied,
        mentions: tva.mentions.clone(),
        creditor_vat_number,
        debtor_vat_number,
        supply_country: tva.pays.clone(),
        currency: Currency::Chf,
        origin_reference: None,
        reminder,
    };

    Ok((qr_data, pdf_data))
}

/// Story 66-1a (#1771, F6) — l'en-tête d'un document de la société : les six champs que
/// `InvoicePdfData` porte pour l'émetteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EnteteSociete {
    pub name: String,
    pub address_lines: Vec<String>,
    pub ide: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    /// Story 85-6 (AC-11) — le numéro TVA de l'inscription qui couvre la date du document,
    /// stocké normalisé (`CHE` + 9 chiffres), `None` à une date non assujettie.
    pub vat_number: Option<String>,
}

/// Story 66-1a (#1771, F6) — **la seule** lecture des six champs d'en-tête de la société,
/// **sans contrôle** : appelée par la facture ([`build_qrbill_inputs`]), l'avoir
/// (`credit_notes::build_credit_note_pdf_data`) et le spécimen de l'e-mail d'essai. Une
/// garde statique (`entete_lue_dans_la_seule_fonction_partagee`) exige que ces champs ne
/// se lisent nulle part ailleurs dans ces trois modules. Pure et sans date : le numéro de
/// l'inscription (`numero_tva`, Story 85-6) est lu **une fois** par l'appelant, à la date du
/// document ([`TvaDuDocument::lire`]).
pub(crate) fn entete_de_la_societe(company: &Company, numero_tva: Option<&str>) -> EnteteSociete {
    EnteteSociete {
        name: company.name.clone(),
        address_lines: split_lines(&company.address),
        ide: company.ide_number.clone(),
        phone: company.phone.clone(),
        email: company.email.clone(),
        website: company.website.clone(),
        vat_number: numero_tva.map(str::to_string),
    }
}

/// Story 66-1a (#1771, F6) — l'adresse du créancier de la QR-facture : la société, en
/// adresse **structurée** (type S, #213), son pays (`address_country`, sinon
/// `creditor_country`, lu par l'appelant), contrôles compris — NPA et localité
/// (`adresse_complete`, Story 35-2a : « vide » au sens de la QR-facture, le refus nomme le
/// premier champ vide) et pays ISO (`pays_iso`). Appelée par la facture et par le spécimen
/// de l'e-mail d'essai (un avoir n'a pas de QR) : une société incomplète est refusée par
/// l'essai comme elle le serait par une facture.
pub(crate) fn adresse_qr_du_creancier(
    company: &Company,
    creditor_country: &str,
) -> Result<Address, AppError> {
    let ca = company.structured_address();
    adresse_complete(Partie::Entreprise, &ca.postal_code, &ca.city)?;
    let creditor = Address {
        address_type: AddressType::Structured,
        name: company.name.clone(),
        line1: ca.street.clone(),
        line2: ca.building.clone(),
        postal_code: ca.postal_code.clone(),
        town: ca.city.clone(),
        country: if ca.country.trim().is_empty() {
            creditor_country.to_string()
        } else {
            ca.country.clone()
        },
    };
    pays_iso(Partie::Entreprise, &creditor.country)?;
    Ok(creditor)
}

/// Returns every non-empty line of a multi-line address (for display in the
/// invoice top section, derived `address` column).
pub(crate) fn split_lines(raw: &str) -> Vec<String> {
    raw.split('\n')
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

/// Build a `QrBillI18n` by querying the shared Fluent bundle for every key.
pub(crate) fn build_i18n(bundle: &kesh_i18n::I18nBundle, locale: Locale) -> QrBillI18n {
    let mut entries: HashMap<&'static str, String> = HashMap::new();
    for key in kesh_qrbill::types::I18N_KEYS {
        let value = bundle.format(&locale, key, None);
        entries.insert(key, value);
    }
    // Story 85-6 (AC-13) — les taux du PDF s'écrivent dans la langue du document.
    QrBillI18n::new(entries).avec_langue_taux(crate::helpers::langue_taux(locale))
}

/// Maps `QrBillError` to `AppError`. Business errors (invalid IBAN, field too
/// long, amount out of range) map to `InvoiceNotPdfReady` (400); PDF-rendering
/// errors map to `PdfGenerationFailed` (500, detail logged only).
///
/// Story 35-2a (#955, D5) — un refus de la QR-facture devient une **cause** de
/// l'ensemble clos [`CauseRefusPdf`], dont [`refus`] fait un message localisé qui
/// nomme le champ et le caractère ; le texte de `kesh-qrbill` (français en dur,
/// noms techniques) ne va plus qu'au journal.
pub(crate) fn map_qrbill_error(err: QrBillError) -> AppError {
    use CauseRefusPdf as C;
    let cause = match &err {
        QrBillError::InvalidIban(_) => C::IbanInvalide,
        QrBillError::InvalidQrIban(_) => C::QrIbanInvalide,
        QrBillError::IbanPaysNonAdmis(pays) => C::IbanEtranger { pays: pays.clone() },
        QrBillError::QrIbanSansReference => C::IbanEstUnQrIban,
        // La QRR est calculée par Kesh, le payload SPC n'est lu qu'à l'import :
        // l'utilisateur ne corrige ni l'une ni l'autre.
        QrBillError::InvalidQrr(_) | QrBillError::InvalidPayload(_) => C::PanneInterne,
        QrBillError::FieldTooLong { field, max, got } => C::ChampTropLong {
            champ: field,
            max: *max,
            got: *got,
        },
        QrBillError::FieldEmpty(field) => C::ChampVide { champ: field },
        QrBillError::InvalidAmount(_) => C::MontantInvalide,
        QrBillError::InvalidCurrency(_) => C::DeviseInvalide,
        // Défensif : `build_qrbill_inputs` contrôle le pays de chaque partie avant
        // (D7). `validate_country` suffixe le code d'une glose technique, retirée.
        QrBillError::InvalidCountry(c) => C::PaysInvalide {
            code: c
                .split(" (")
                .next()
                .unwrap_or_default()
                .escape_debug()
                .to_string(),
        },
        QrBillError::InvalidCharset { field, codepoint } => C::CaractereRefuse {
            champ: field,
            codepoint: *codepoint,
        },
        QrBillError::PdfGeneration(msg) => return AppError::PdfGenerationFailed(msg.clone()),
        // fix-1374 (D10, D11) : le seul refus de la pagination — une ligne plus haute
        // qu'une page — remonte un 400 actionnable, avec son diagnostic en `details`.
        QrBillError::LigneHorsPage {
            ligne,
            besoin,
            place,
        } => {
            return AppError::InvoiceTooManyLinesForPdf {
                ligne: *ligne,
                besoin: *besoin,
                place: *place,
            };
        }
        // Story 16-3a (#151) — en-tête débordant sur le tableau. Actionnable par
        // l'utilisateur, donc 400 et non 500 — même raisonnement que LigneHorsPage.
        //
        // ⚠️ Variante DÉDIÉE et non `Validation` : l'écran de facture résout le
        // message par une liste blanche de codes, où `VALIDATION_ERROR` ne figure
        // pas — le message y serait remplacé par un générique. (Passe 3 de revue.)
        //
        // ⚠️ L'ordonnée atteinte est la SEULE donnée de diagnostic du refus, et
        // `AppError::InvoicePdfHeaderOverflow` ne porte aucune charge — à la
        // différence du jumeau `LigneHorsPage`, qui conserve son compte. Sans
        // cette trace, un exploitant ne sait ni de combien le document dépassait,
        // ni si la cause est l'émetteur ou le destinataire, alors que le message
        // rendu énumère les deux hypothèses. On journalise donc `y` ici plutôt
        // que de la faire porter à l'`AppError` : la charge n'a aucun usage côté
        // client, le message affiché étant traduit et volontairement non
        // technique. *(Passe 6 de revue.)*
        QrBillError::HeaderOverflow(y) => {
            tracing::warn!(
                reached_y_mm = y,
                "en-tête de document débordant sur le tableau des lignes — PDF refusé en 400"
            );
            return AppError::InvoicePdfHeaderOverflow;
        }
    };
    tracing::warn!(detail = %err, "QR-facture refusée — PDF refusé en 400");
    refus(cause)
}

/// La partie d'une adresse de la QR-facture (D11 : « entreprise », le terme du
/// bloc `invoice-pdf-error-*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Partie {
    /// Le créancier : l'entreprise qui facture.
    Entreprise,
    /// Le débiteur : le client.
    Client,
}

/// Story 35-2a (#955, #964, D5) — la cause d'un refus `INVOICE_NOT_PDF_READY`,
/// sur un **ensemble clos** : les refus de `kesh-qrbill` et ceux que Kesh pose
/// avant lui. Un champ se nomme par son nom technique `kesh-qrbill`
/// (`debtor.town`) ; [`refus_pdf`] en fait des mots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CauseRefusPdf {
    /// Un caractère hors du jeu de la directive SIX (§ 4.1.1).
    CaractereRefuse { champ: &'static str, codepoint: u32 },
    /// Un champ obligatoire vide (par la règle `champ_vide_pour_qr`).
    ChampVide { champ: &'static str },
    /// Un champ plus long que la QR-facture ne l'admet.
    ChampTropLong {
        champ: &'static str,
        max: usize,
        got: usize,
    },
    /// L'IBAN du compte principal.
    IbanInvalide,
    /// Le QR-IBAN du compte principal.
    QrIbanInvalide,
    /// L'IBAN du compte principal, bien formé, est d'un pays que la QR-facture
    /// n'admet pas (seuls CH et LI le sont) ; porte le code pays (#1102).
    IbanEtranger { pays: String },
    /// Un QR-IBAN saisi au champ IBAN du compte principal, donc sans référence
    /// QRR : la colonne QR-IBAN du compte est vide (#1102).
    IbanEstUnQrIban,
    /// QRR, payload : une panne interne, que l'utilisateur ne corrige pas.
    PanneInterne,
    /// Le montant, hors des bornes de la QR-facture.
    MontantInvalide,
    /// La devise.
    DeviseInvalide,
    /// Un code pays refusé par `kesh-qrbill`, sans partie (bras défensif).
    PaysInvalide { code: String },
    /// Le code pays d'une partie, hors de la liste ISO (D7), tel que stocké.
    PaysDeLaPartie { partie: Partie, code: String },
    /// Le contact de la facture introuvable.
    ContactAbsent,
    /// Le contact de l'avoir introuvable (D8).
    ContactAbsentAvoir,
    /// Un client sans aucune adresse.
    AdresseClientRequise,
    /// Aucun compte bancaire principal.
    CompteAbsent,
}

/// Ce que [`refus_pdf`] rend : la clé du catalogue, ses arguments (déjà formatés
/// en chaînes : Fluent formaterait un nombre selon la locale) et le repli
/// fr-CH, égal au catalogue (garde G9 de `textes_coherents.rs`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RefusPdf {
    pub cle: &'static str,
    pub args: Vec<(&'static str, String)>,
    pub repli: String,
}

/// Story 35-2a (D3) — la fonction **pure** du refus : la clé, les arguments et le
/// repli d'une cause. Elle ne résout rien (aucun état global) ; c'est le seul
/// endroit où le caractère est échappé (D4 : `escape_debug`, puis `U+XXXX`).
///
/// Une clé par champ et par raison, sans sélecteur Fluent : G9 compare un
/// littéral par clé. Un nom de champ inconnu (`address.*`,
/// `billing_information`, un nom futur) prend le repli de sa raison.
pub(crate) fn refus_pdf(cause: &CauseRefusPdf) -> RefusPdf {
    use CauseRefusPdf as C;
    let sans_argument = |cle: &'static str, repli: &str| RefusPdf {
        cle,
        args: Vec::new(),
        repli: repli.to_string(),
    };
    match cause {
        C::CaractereRefuse { champ, codepoint } => {
            let car = char::from_u32(*codepoint)
                .unwrap_or(char::REPLACEMENT_CHARACTER)
                .escape_debug()
                .to_string();
            let point = format!("U+{codepoint:04X}");
            let (cle, repli) = match *champ {
                "creditor.name" => (
                    "invoice-pdf-error-charset-company-name",
                    format!(
                        "Le nom de l'entreprise contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez-le dans Paramètres → Organisation."
                    ),
                ),
                "creditor.line1" => (
                    "invoice-pdf-error-charset-company-street",
                    format!(
                        "La rue de l'entreprise contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez-la dans Paramètres → Organisation."
                    ),
                ),
                "creditor.line2" => (
                    "invoice-pdf-error-charset-company-building",
                    format!(
                        "Le numéro de bâtiment de l'entreprise contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez-le dans Paramètres → Organisation."
                    ),
                ),
                "creditor.postal_code" => (
                    "invoice-pdf-error-charset-company-postal-code",
                    format!(
                        "Le NPA de l'entreprise contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez-le dans Paramètres → Organisation."
                    ),
                ),
                "creditor.town" => (
                    "invoice-pdf-error-charset-company-city",
                    format!(
                        "La localité de l'entreprise contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez-la dans Paramètres → Organisation."
                    ),
                ),
                "debtor.name" => (
                    "invoice-pdf-error-charset-client-name",
                    format!(
                        "Le nom du client contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez la fiche du client dans le carnet d'adresses."
                    ),
                ),
                "debtor.line1" => (
                    "invoice-pdf-error-charset-client-street",
                    format!(
                        "La rue du client contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez la fiche du client dans le carnet d'adresses."
                    ),
                ),
                "debtor.line2" => (
                    "invoice-pdf-error-charset-client-building",
                    format!(
                        "Le numéro de bâtiment du client contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez la fiche du client dans le carnet d'adresses."
                    ),
                ),
                "debtor.postal_code" => (
                    "invoice-pdf-error-charset-client-postal-code",
                    format!(
                        "Le NPA du client contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez la fiche du client dans le carnet d'adresses."
                    ),
                ),
                "debtor.town" => (
                    "invoice-pdf-error-charset-client-city",
                    format!(
                        "La localité du client contient un caractère refusé par la QR-facture : « {car} » ({point}). Corrigez la fiche du client dans le carnet d'adresses."
                    ),
                ),
                // D9 — la communication porte le numéro de facture.
                "unstructured_message" => (
                    "invoice-pdf-error-charset-invoice-number",
                    format!(
                        "Le numéro de facture contient un caractère refusé par la QR-facture : « {car} » ({point}). Le numéro d'une facture validée ne se corrige pas : vérifiez le format de numérotation dans Administration → Facturation."
                    ),
                ),
                _ => (
                    "invoice-pdf-error-charset-other",
                    format!(
                        "Un champ de la QR-facture contient un caractère refusé : « {car} » ({point}). Vérifiez les fiches du client et de l'entreprise."
                    ),
                ),
            };
            RefusPdf {
                cle,
                args: vec![("car", car), ("point", point)],
                repli,
            }
        }
        C::ChampVide { champ } => match *champ {
            "creditor.name" => sans_argument(
                "invoice-pdf-error-empty-company-name",
                "Le nom de l'entreprise est vide. Complétez-le dans Paramètres → Organisation.",
            ),
            "creditor.postal_code" => sans_argument(
                "invoice-pdf-error-empty-company-postal-code",
                "Adresse de l'entreprise incomplète : le NPA est vide. Complétez-la dans Paramètres → Organisation (NPA et localité sont exigés par la QR-facture).",
            ),
            "creditor.town" => sans_argument(
                "invoice-pdf-error-empty-company-city",
                "Adresse de l'entreprise incomplète : la localité est vide. Complétez-la dans Paramètres → Organisation (NPA et localité sont exigés par la QR-facture).",
            ),
            "debtor.name" => sans_argument(
                "invoice-pdf-error-empty-client-name",
                "Le nom du client est vide. Complétez la fiche du client dans le carnet d'adresses.",
            ),
            "debtor.postal_code" => sans_argument(
                "invoice-pdf-error-empty-client-postal-code",
                "Adresse du client incomplète : le NPA est vide. Complétez la fiche du client dans le carnet d'adresses (NPA et localité sont exigés par la QR-facture).",
            ),
            "debtor.town" => sans_argument(
                "invoice-pdf-error-empty-client-city",
                "Adresse du client incomplète : la localité est vide. Complétez la fiche du client dans le carnet d'adresses (NPA et localité sont exigés par la QR-facture).",
            ),
            _ => sans_argument(
                "invoice-pdf-error-empty-other",
                "Un champ obligatoire de la QR-facture est vide. Vérifiez les fiches du client et de l'entreprise.",
            ),
        },
        C::ChampTropLong { champ, max, got } => {
            let (max, got) = (max.to_string(), got.to_string());
            let (cle, repli) = match *champ {
                "creditor.name" => (
                    "invoice-pdf-error-too-long-company-name",
                    format!(
                        "Le nom de l'entreprise dépasse {max} caractères ({got}). Raccourcissez-le dans Paramètres → Organisation."
                    ),
                ),
                "creditor.line1" => (
                    "invoice-pdf-error-too-long-company-street",
                    format!(
                        "La rue de l'entreprise dépasse {max} caractères ({got}). Raccourcissez-la dans Paramètres → Organisation."
                    ),
                ),
                "creditor.line2" => (
                    "invoice-pdf-error-too-long-company-building",
                    format!(
                        "Le numéro de bâtiment de l'entreprise dépasse {max} caractères ({got}). Raccourcissez-le dans Paramètres → Organisation."
                    ),
                ),
                "creditor.postal_code" => (
                    "invoice-pdf-error-too-long-company-postal-code",
                    format!(
                        "Le NPA de l'entreprise dépasse {max} caractères ({got}). Raccourcissez-le dans Paramètres → Organisation."
                    ),
                ),
                "creditor.town" => (
                    "invoice-pdf-error-too-long-company-city",
                    format!(
                        "La localité de l'entreprise dépasse {max} caractères ({got}). Raccourcissez-la dans Paramètres → Organisation."
                    ),
                ),
                "debtor.name" => (
                    "invoice-pdf-error-too-long-client-name",
                    format!(
                        "Le nom du client dépasse {max} caractères ({got}). Raccourcissez-le dans la fiche du client, au carnet d'adresses."
                    ),
                ),
                "debtor.line1" => (
                    "invoice-pdf-error-too-long-client-street",
                    format!(
                        "La rue du client dépasse {max} caractères ({got}). Raccourcissez-la dans la fiche du client, au carnet d'adresses."
                    ),
                ),
                "debtor.line2" => (
                    "invoice-pdf-error-too-long-client-building",
                    format!(
                        "Le numéro de bâtiment du client dépasse {max} caractères ({got}). Raccourcissez-le dans la fiche du client, au carnet d'adresses."
                    ),
                ),
                "debtor.postal_code" => (
                    "invoice-pdf-error-too-long-client-postal-code",
                    format!(
                        "Le NPA du client dépasse {max} caractères ({got}). Raccourcissez-le dans la fiche du client, au carnet d'adresses."
                    ),
                ),
                "debtor.town" => (
                    "invoice-pdf-error-too-long-client-city",
                    format!(
                        "La localité du client dépasse {max} caractères ({got}). Raccourcissez-la dans la fiche du client, au carnet d'adresses."
                    ),
                ),
                _ => (
                    "invoice-pdf-error-too-long-other",
                    format!(
                        "Un champ de la QR-facture dépasse {max} caractères ({got}). Vérifiez les fiches du client et de l'entreprise."
                    ),
                ),
            };
            RefusPdf {
                cle,
                args: vec![("max", max), ("got", got)],
                repli,
            }
        }
        C::IbanInvalide => sans_argument(
            "invoice-pdf-error-iban-invalid",
            "L'IBAN du compte bancaire principal n'est pas valable pour la QR-facture. Corrigez-le dans Administration → Comptes bancaires.",
        ),
        C::QrIbanInvalide => sans_argument(
            "invoice-pdf-error-qr-iban-invalid",
            "Le QR-IBAN du compte bancaire principal n'est pas valable pour la QR-facture. Corrigez-le dans Administration → Comptes bancaires.",
        ),
        C::IbanEtranger { pays } => RefusPdf {
            cle: "invoice-pdf-error-iban-foreign",
            args: vec![("pays", pays.clone())],
            repli: format!(
                "L'IBAN du compte bancaire principal est un IBAN étranger (« {pays} ») : la QR-facture n'admet que la Suisse (CH) et le Liechtenstein (LI). Corrigez-le dans Administration → Comptes bancaires."
            ),
        },
        C::IbanEstUnQrIban => sans_argument(
            "invoice-pdf-error-iban-is-qr-iban",
            "L'IBAN du compte bancaire principal est un QR-IBAN : saisissez-le dans le champ QR-IBAN du compte, non dans le champ IBAN (Administration → Comptes bancaires).",
        ),
        C::PanneInterne => sans_argument(
            "invoice-pdf-error-internal",
            "La QR-facture n'a pas pu être construite (erreur interne, non corrigeable depuis l'écran). Contactez l'administrateur.",
        ),
        C::MontantInvalide => sans_argument(
            "invoice-pdf-error-amount-invalid",
            "Le montant à payer est hors des bornes admises par la QR-facture (de 0.01 à 999’999’999.99).",
        ),
        C::DeviseInvalide => sans_argument(
            "invoice-pdf-error-currency-invalid",
            "La devise n'est pas admise par la QR-facture (CHF ou EUR).",
        ),
        C::PaysInvalide { code } => RefusPdf {
            cle: "invoice-pdf-error-country-invalid",
            args: vec![("code", code.clone())],
            repli: format!("Le code pays « {code} » n'est pas un code ISO valide."),
        },
        C::PaysDeLaPartie {
            partie: Partie::Entreprise,
            code,
        } => RefusPdf {
            cle: "invoice-pdf-error-country-invalid-company",
            args: vec![("code", code.clone())],
            repli: format!(
                "Le pays de l'entreprise (« {code} ») n'est pas un code ISO valide. Corrigez-le dans Paramètres → Organisation."
            ),
        },
        C::PaysDeLaPartie {
            partie: Partie::Client,
            code,
        } => RefusPdf {
            cle: "invoice-pdf-error-country-invalid-client",
            args: vec![("code", code.clone())],
            repli: format!(
                "Le pays du client (« {code} ») n'est pas un code ISO valide. Corrigez la fiche du client dans le carnet d'adresses."
            ),
        },
        C::ContactAbsent => sans_argument(
            "invoice-pdf-error-contact-missing",
            "Le contact lié à la facture est introuvable.",
        ),
        C::ContactAbsentAvoir => sans_argument(
            "credit-note-pdf-error-contact-missing",
            "Le contact lié à l'avoir est introuvable.",
        ),
        C::AdresseClientRequise => sans_argument(
            "invoice-pdf-error-client-address-required",
            "L'adresse du client est obligatoire pour la génération du PDF.",
        ),
        C::CompteAbsent => sans_argument(
            "invoice-pdf-error-no-primary-bank",
            "Aucun compte bancaire principal n'est configuré pour cette entreprise.",
        ),
    }
}

/// Story 35-2a (D3) — **la** construction du refus `INVOICE_NOT_PDF_READY` : la
/// cause passe par [`refus_pdf`], puis est résolue dans la langue de
/// l'installation (`t_args`, qui retire les marques d'isolation ; `t` pour une clé
/// sans argument). Toute construction de production passe par ici (garde AC14 de
/// `textes_coherents.rs`).
pub(crate) fn refus(cause: CauseRefusPdf) -> AppError {
    let RefusPdf { cle, args, repli } = refus_pdf(&cause);
    let message = if args.is_empty() {
        crate::errors::t(cle, &repli)
    } else {
        let mut fluent = kesh_i18n::FluentArgs::new();
        for (nom, valeur) in args {
            fluent.set(nom, valeur);
        }
        crate::errors::t_args(cle, &repli, &fluent)
    };
    AppError::InvoiceNotPdfReady(message)
}

/// D6 (#964) — NPA et localité d'une partie, jugés par la règle de la
/// QR-facture ; le premier vide est nommé, par la même phrase que si
/// `kesh-qrbill` l'avait refusé.
pub(crate) fn adresse_complete(partie: Partie, npa: &str, localite: &str) -> Result<(), AppError> {
    let (champ_npa, champ_localite) = match partie {
        Partie::Entreprise => ("creditor.postal_code", "creditor.town"),
        Partie::Client => ("debtor.postal_code", "debtor.town"),
    };
    if kesh_qrbill::champ_vide_pour_qr(npa) {
        return Err(refus(CauseRefusPdf::ChampVide { champ: champ_npa }));
    }
    if kesh_qrbill::champ_vide_pour_qr(localite) {
        return Err(refus(CauseRefusPdf::ChampVide {
            champ: champ_localite,
        }));
    }
    Ok(())
}

/// D7 — le pays d'une partie, sur la liste ISO que la QR-facture exige ; le code
/// est montré tel que stocké (une valeur en minuscules posée en SQL reste
/// refusée, comme par `kesh-qrbill`).
fn pays_iso(partie: Partie, code: &str) -> Result<(), AppError> {
    if kesh_qrbill::is_iso_3166_alpha2(code) {
        return Ok(());
    }
    Err(refus(CauseRefusPdf::PaysDeLaPartie {
        partie,
        code: code.escape_debug().to_string(),
    }))
}

/// La réponse qui sert un PDF, affiché dans le navigateur sous le nom `nom` : celle d'une
/// facture, d'un avoir et des loyers d'un mois.
/// `nosniff` (Story 41-1) interdit au navigateur de lui deviner un autre type.
pub(crate) fn reponse_pdf(octets: Vec<u8>, nom: &str) -> Response {
    let disposition = format!("inline; filename=\"{nom}\"");
    let mut resp = (StatusCode::OK, octets).into_response();
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    resp.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition).unwrap_or_else(|_| HeaderValue::from_static("inline")),
    );
    resp.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    resp
}

pub(crate) fn sanitize_filename(raw: &str) -> String {
    // B20 (review pass 2 G2 B) : cap à 64 caractères pour borner la taille
    // du header `Content-Disposition` (un `invoice_number` arbitrairement
    // long polluerait la réponse HTTP).
    raw.chars()
        .take(64)
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Lit la colonne `country` (CHAR(2)) de `companies` ou `contacts`.
/// `table` doit être un littéral validé en call-site pour éviter toute
/// injection SQL — seuls "companies" et "contacts" sont acceptés.
pub(crate) async fn fetch_country(
    pool: &sqlx::MySqlPool,
    table: &'static str,
    id: i64,
) -> Result<String, AppError> {
    let sql = match table {
        "companies" => "SELECT country FROM companies WHERE id = ?",
        "contacts" => "SELECT country FROM contacts WHERE id = ?",
        _ => {
            return Err(AppError::Internal(format!(
                "fetch_country: table `{table}` non autorisée"
            )));
        }
    };
    let row: Option<(String,)> = sqlx::query_as(sql)
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| AppError::Internal(format!("fetch_country({table}): {e}")))?;
    row.map(|(c,)| c)
        .ok_or_else(|| AppError::Database(DbError::NotFound))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    /// **T11 (Story 49-1b, AC8, D10)** — `ligne_pdf` recopie tous les champs d'une ligne
    /// chiffrée, et traduit chacun des trois types de ligne vers son rendu. Le `match` est
    /// exhaustif et sans joker : le compilateur refuse un type neuf non traduit.
    #[test]
    fn le_match_de_type_est_exhaustif_et_neutre_pour_priced() {
        let l = ligne_pdf(
            "Conseil",
            LineType::Priced,
            dec!(3),
            dec!(120.50),
            dec!(8.10),
            dec!(361.50),
        );
        assert_eq!(l.kind, LinePdfKind::Priced);
        assert_eq!(
            (
                l.description.as_str(),
                l.quantity,
                l.unit_price,
                l.vat_rate,
                l.line_total
            ),
            ("Conseil", dec!(3), dec!(120.50), dec!(8.10), dec!(361.50))
        );
        for (line_type, attendu) in [
            (LineType::Priced, LinePdfKind::Priced),
            (LineType::Comment, LinePdfKind::Comment),
            (LineType::Heading, LinePdfKind::Heading),
        ] {
            let l = ligne_pdf("x", line_type, dec!(0), dec!(0), dec!(0), dec!(0));
            assert_eq!(l.kind, attendu, "{line_type:?}");
        }
    }

    #[test]
    fn sanitize_filename_replaces_non_alphanumeric() {
        assert_eq!(sanitize_filename("F-2026-0042"), "F-2026-0042");
        assert_eq!(sanitize_filename("../../etc/passwd"), ".._.._etc_passwd");
        assert_eq!(sanitize_filename("F 2026 #42"), "F_2026__42");
    }

    /// Story 66-1a (F6, M3-P3, (1)) — `entete_de_la_societe` recopie les six champs,
    /// valeur par valeur ; une société sans coordonnées n'en invente aucune.
    #[test]
    fn l_entete_de_la_societe_porte_ses_six_champs() {
        assert_eq!(
            entete_de_la_societe(&company_with_contact_details(), Some("CHE109322551")),
            EnteteSociete {
                name: "Démo SA".into(),
                address_lines: vec!["Rue du Lac 1".into(), "1000 Lausanne".into()],
                ide: Some("CHE-123.456.789".into()),
                phone: Some("+41 21 123 45 67".into()),
                email: Some("contact@demo.ch".into()),
                website: Some("https://demo.ch".into()),
                vat_number: Some("CHE109322551".into()),
            }
        );
        let nue = kesh_db::entities::Company {
            ide_number: None,
            phone: None,
            email: None,
            website: None,
            ..company_with_contact_details()
        };
        let e = entete_de_la_societe(&nue, None);
        assert_eq!(
            (e.ide, e.phone, e.email, e.website, e.vat_number),
            (None, None, None, None, None)
        );
    }

    /// Story 85-6 (AC-10, AC-11) — un numéro suisse s'imprime mis en forme, suffixe de la
    /// langue compris ; un autre numéro tel qu'il est stocké.
    #[test]
    fn un_numero_tva_s_imprime_mis_en_forme() {
        assert_eq!(
            numero_tva_imprime("CHE109322551", "TVA"),
            "CHE-109.322.551 TVA"
        );
        assert_eq!(
            numero_tva_imprime("CHE109322551", "MWST"),
            "CHE-109.322.551 MWST"
        );
        assert_eq!(numero_tva_imprime("DE123456789", "TVA"), "DE123456789");
        assert_eq!(
            numero_tva_imprime("ABCDEFGHIJ1234567890", "IVA"),
            "ABCDEFGHIJ1234567890"
        );
    }

    /// Un code de vente fictif : nom, genre, chiffre.
    fn code_fictif(nom: &str, genre: &str, chiffre: Option<i16>) -> VatCode {
        VatCode {
            id: 1,
            company_id: 1,
            code: nom.into(),
            label: "Libellé fictif".into(),
            kind: genre.into(),
            form_box: chiffre,
            rate_category: None,
            valid_effective: true,
            valid_net_tax_rate: true,
            valid_flat_rate: true,
            deductible_pct: Decimal::ONE_HUNDRED,
            active: true,
            version: 1,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
            jurisdiction: "CH".into(),
            reverse_charge: false,
            activity_id: None,
        }
    }

    /// **AC-7, M1** — la mention se lit par le genre et le chiffre, jamais par le nom :
    /// renommer un code ne change pas sa mention, et un code au nom d'exportation sans le
    /// chiffre 220 n'en appelle aucune.
    #[test]
    fn la_mention_se_lit_par_le_chiffre_et_non_par_le_nom() {
        let mention = |c: &VatCode| {
            mentions_du_document(&[code_de_mention(c).expect("genre connu")], true, false)
        };
        let exportation = code_fictif("EXPORT", "sale", Some(220));
        let renomme = code_fictif("ZZZ-RENOMME", "sale", Some(220));
        assert_eq!(mention(&exportation), vec![MentionTva::Exoneree]);
        assert_eq!(mention(&renomme), vec![MentionTva::Exoneree]);
        assert!(mention(&code_fictif("EXPORT", "sale", None)).is_empty());
        assert!(mention(&code_fictif("EXPORT", "outside", Some(900))).is_empty());
        assert_eq!(
            code_de_mention(&code_fictif("X", "inconnu", Some(220))),
            None
        );
        // Story 85-6b1 (AC-1) : une juridiction mal formée ou un chiffre hors bornes,
        // que `code_lu` refuse, omettent aussi la mention.
        let mut juridiction = code_fictif("X", "sale", Some(220));
        juridiction.jurisdiction = "c".into();
        assert_eq!(code_de_mention(&juridiction), None);
        assert_eq!(code_de_mention(&code_fictif("X", "sale", Some(-1))), None);
        // L'attribut passe par la conversion unique.
        let mut dedie = code_fictif("PSETRUE", "sale", Some(221));
        dedie.reverse_charge = true;
        assert!(
            code_de_mention(&dedie)
                .expect("code cohérent")
                .autoliquidation
        );
    }

    /// Le code de production d'une source, sans son module `#[cfg(test)]` (qui lit ces
    /// champs dans ses assertions).
    fn production(source: &'static str) -> &'static str {
        match source.find("\n#[cfg(test)]\nmod tests") {
            Some(i) => &source[..i],
            None => source,
        }
    }

    /// Story 66-1a (F6, M3-P3, (3)) — **garde statique d'inventaire**, par la source des
    /// valeurs : dans la facture, l'avoir et l'e-mail d'essai, les champs d'en-tête de la
    /// société ne se lisent que dans le corps de `entete_de_la_societe`. Un site qui
    /// garderait (ou reprendrait) sa copie des six champs rougit ici.
    ///
    /// - Exception nommée : `company.email` en `Reply-To` du courriel d'essai.
    /// - Angle mort assumé (L8-P5) : `company.name` a d'autres usages légitimes (l'adresse
    ///   de la QR) ; on exige à la place que le littéral exact `creditor_name: company.name`
    ///   n'apparaisse plus hors de la fonction partagée.
    /// - Hors de l'inventaire : `routes/companies.rs`, qui lit `company.phone` pour sa
    ///   propre réponse.
    #[test]
    fn entete_lue_dans_la_seule_fonction_partagee() {
        let sources = [
            (
                "invoice_pdf_service.rs",
                production(include_str!("invoice_pdf_service.rs")),
            ),
            (
                "credit_notes.rs",
                production(include_str!("credit_notes.rs")),
            ),
            ("email_test.rs", production(include_str!("email_test.rs"))),
            (
                "email_test/specimen.rs",
                production(include_str!("email_test/specimen.rs")),
            ),
        ];
        let debut = "pub(crate) fn entete_de_la_societe(";
        for (nom, source) in sources {
            // Le corps de la fonction partagée, retiré de la source qui la porte.
            let hors = match source.find(debut) {
                Some(i) => {
                    let fin = i + source[i..].find("\n}\n").expect("fin de la fonction") + 3;
                    format!("{}{}", &source[..i], &source[fin..])
                }
                None => source.to_string(),
            };
            for jeton in [
                "company.phone",
                "company.website",
                "company.ide_number",
                "split_lines(&company.address)",
                "creditor_name: company.name",
            ] {
                assert!(
                    !hors.contains(jeton),
                    "{nom} lit « {jeton} » hors de entete_de_la_societe"
                );
            }
            let emails: Vec<&str> = hors
                .lines()
                .filter(|l| l.contains("company.email"))
                .collect();
            assert!(
                emails.iter().all(|l| l.contains("reply_to")),
                "{nom} lit « company.email » hors de entete_de_la_societe et du Reply-To : {emails:?}"
            );
        }
        // Sonde positive : la fonction partagée lit bien ces champs.
        let p = production(include_str!("invoice_pdf_service.rs"));
        let i = p.find(debut).unwrap();
        let corps = &p[i..i + p[i..].find("\n}\n").unwrap()];
        for jeton in [
            "company.phone",
            "company.website",
            "company.ide_number",
            "company.email",
        ] {
            assert!(
                corps.contains(jeton),
                "sonde : {jeton} dans la fonction partagée"
            );
        }
    }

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
            manages_leases: false,
            version: 1,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
        }
    }

    /// Contact avec adresse **structurée** — `build_qrbill_inputs` refuse le
    /// débiteur dont le NPA ou la localité manquent (conformité SIX type S).
    fn contact_with_structured_address() -> kesh_db::entities::Contact {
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
            address_street: Some("Marktgasse".into()),
            address_building: Some("28".into()),
            address_postal_code: Some("9400".into()),
            address_city: Some("Rorschach".into()),
            address_country: Some("CH".into()),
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

    fn invoice() -> kesh_db::entities::Invoice {
        kesh_db::entities::Invoice {
            id: 1,
            company_id: 1,
            contact_id: 1,
            invoice_number: Some("F-2026-0001".into()),
            status: "validated".into(),
            date: chrono::NaiveDate::from_ymd_opt(2026, 8, 8).unwrap(),
            due_date: None,
            payment_terms: None,
            total_amount: dec!(100.00),
            rounding_amount: dec!(0),
            journal_entry_id: None,
            paid_at: None,
            emailed_at: None,
            emailed_to: None,
            project_id: None,
            dunning_paused_at: None,
            dunning_paused_note: None,
            pdf_storage_path: None,
            pdf_sha256: None,
            pdf_frozen_at: None,
            pdf_language: None,
            pdf_origin: Default::default(),
            external_request_sha256: None,
            external_total: None,
            external_vat_total: None,
            external_payment_reference: None,
            vat_rounding: Default::default(),
            supply_country: None,
            customer_vat_number: None,
            reverse_charge: None,
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
            version: 1,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
        }
    }

    /// Le message libre d'un document sans période.
    fn sans_periode(prefixe: &str) -> MessageQr<'_> {
        MessageQr {
            prefixe,
            periode: None,
        }
    }

    /// Une facture de loyer, février 2027.
    fn loyer() -> kesh_db::entities::Invoice {
        kesh_db::entities::Invoice {
            invoice_number: Some("F-2027-0001".into()),
            lease_id: Some(1),
            lease_kind: Some(LeaseKind::Rent),
            lease_period_start: chrono::NaiveDate::from_ymd_opt(2027, 2, 1),
            lease_period_end: chrono::NaiveDate::from_ymd_opt(2027, 2, 28),
            ..invoice()
        }
    }

    /// `qr_iban: None` → branche IBAN simple, sans génération de QRR.
    fn primary_bank() -> kesh_db::entities::BankAccount {
        kesh_db::entities::BankAccount {
            id: 1,
            company_id: 1,
            bank_name: "Banque Démo".into(),
            description: None,
            iban: Some("CH9300762011623852957".into()),
            qr_iban: None,
            account_kind: kesh_db::entities::BankAccountKind::Bank,
            card_last4: None,
            is_primary: true,
            journal_account_id: None,
            version: 1,
            archived: false,
            closed_on: None,
            created_at: chrono::NaiveDateTime::default(),
            updated_at: chrono::NaiveDateTime::default(),
            provider_settings: Default::default(),
        }
    }

    /// Story 16-3a (#151) — **le pendant FACTURE** de
    /// `credit_note_pdf_carries_the_issuer_contact_details`.
    ///
    /// ⚠️ Ce test comble le trou relevé en passe 6 de `bmad-code-review` :
    /// `InvoicePdfData` est construit à **deux** endroits, et seul celui de
    /// l'avoir était vérifié. Écrire `creditor_phone: None` au site facture ne
    /// faisait **rougir aucun test** — le struct literal restant complet, le
    /// compilateur se tait ; les tests de `kesh-qrbill` posent leurs propres
    /// valeurs sans jamais voir `Company` ; et `invoice_pdf_e2e.rs` ne contrôle
    /// que le statut, le type MIME, l'en-tête `%PDF-1.` et la taille. Toutes les
    /// factures seraient sorties sans coordonnées pendant que les avoirs en
    /// portaient — la dissymétrie exacte que la story nomme « le piège qui
    /// coûterait le plus cher », et le document principal était le côté nu.
    /// Story 25-4-c4-b — la facture ET le rappel portent l'arrondi figé de la
    /// facture (revue de code P1, lentille C : l'AC 6 le promettait sans test).
    #[test]
    fn invoice_and_reminder_pdf_carry_the_frozen_rounding() {
        let inv = kesh_db::entities::Invoice {
            rounding_amount: dec!(0.01),
            ..invoice()
        };
        for doc in [
            PdfDocument::Invoice,
            PdfDocument::Reminder(ReminderAmounts {
                amount_settled: dec!(0),
                amount_due: dec!(100.00),
                fees: dec!(0),
                level_number: 1,
            }),
        ] {
            let (_qr, data) = build_qrbill_inputs(
                &inv,
                &[],
                &contact_with_structured_address(),
                &company_with_contact_details(),
                &primary_bank(),
                "CH",
                "CH",
                doc,
                sans_periode("Facture"),
                &TvaDuDocument::default(),
                "TVA",
            )
            .expect("montage exploitable");
            assert_eq!(data.pied.arrondi, dec!(0.01));
        }
    }

    #[test]
    fn invoice_pdf_carries_the_issuer_contact_details() {
        let company = company_with_contact_details();
        let (_qr, data) = build_qrbill_inputs(
            &invoice(),
            &[],
            &contact_with_structured_address(),
            &company,
            &primary_bank(),
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Facture"),
            &TvaDuDocument::default(),
            "TVA",
        )
        .expect("le montage doit produire un PDF exploitable");

        // Story 66-1a (F6, M3-P3) — les six champs d'en-tête, contre des LITTÉRAUX de la
        // fixture (jamais contre `entete_de_la_societe`, l'autre côté du même extracteur).
        assert_eq!(data.creditor_name, "Démo SA");
        assert_eq!(
            data.creditor_address_lines,
            vec!["Rue du Lac 1".to_string(), "1000 Lausanne".to_string()]
        );
        assert_eq!(data.creditor_ide.as_deref(), Some("CHE-123.456.789"));
        assert_eq!(
            data.creditor_phone.as_deref(),
            Some("+41 21 123 45 67"),
            "la facture doit porter le téléphone de l'émetteur"
        );
        assert_eq!(
            data.creditor_email.as_deref(),
            Some("contact@demo.ch"),
            "la facture doit porter l'e-mail de l'émetteur"
        );
        assert_eq!(
            data.creditor_website.as_deref(),
            Some("https://demo.ch"),
            "la facture doit porter le site web de l'émetteur"
        );
    }

    /// Le pendant négatif : une société sans coordonnées n'en invente aucune.
    /// Sans lui, remplacer les trois champs par une constante non vide
    /// passerait le test précédent.
    #[test]
    fn invoice_pdf_omits_contact_details_the_company_does_not_have() {
        let company = kesh_db::entities::Company {
            email: None,
            phone: None,
            website: None,
            ..company_with_contact_details()
        };
        let (_qr, data) = build_qrbill_inputs(
            &invoice(),
            &[],
            &contact_with_structured_address(),
            &company,
            &primary_bank(),
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Facture"),
            &TvaDuDocument::default(),
            "TVA",
        )
        .expect("le montage doit produire un PDF exploitable");

        assert!(data.creditor_phone.is_none(), "aucun téléphone à inventer");
        assert!(data.creditor_email.is_none(), "aucun e-mail à inventer");
        assert!(data.creditor_website.is_none(), "aucun site web à inventer");
    }

    /// **AC6 / D5** (Story 16-3b, #151) — la FACTURE porte le numéro de client
    /// du destinataire, résolu depuis le contact.
    ///
    /// Pendant exact du test d'AC7 posé dans `credit_notes.rs` : les deux sites
    /// de construction d'`InvoicePdfData` doivent être couverts séparément, un
    /// test de rendu ne pouvant pas les discriminer.
    #[test]
    fn invoice_pdf_carries_the_debtor_client_number() {
        let mut contact = contact_with_structured_address();
        contact.client_number = Some("CLI-2026-00042".into());

        let (_qr, data) = build_qrbill_inputs(
            &invoice(),
            &[],
            &contact,
            &company_with_contact_details(),
            &primary_bank(),
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Facture"),
            &TvaDuDocument::default(),
            "TVA",
        )
        .expect("le montage doit produire un PDF exploitable");

        assert_eq!(
            data.debtor_client_number.as_deref(),
            Some("CLI-2026-00042"),
            "la facture doit porter le numéro de client du destinataire"
        );
    }

    /// Le pendant négatif : un contact sans numéro n'en fait pas apparaître un.
    #[test]
    fn invoice_pdf_omits_the_client_number_the_contact_does_not_have() {
        let (_qr, data) = build_qrbill_inputs(
            &invoice(),
            &[],
            &contact_with_structured_address(),
            &company_with_contact_details(),
            &primary_bank(),
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Facture"),
            &TvaDuDocument::default(),
            "TVA",
        )
        .expect("le montage doit produire un PDF exploitable");

        assert!(data.debtor_client_number.is_none());
    }

    /// Story 85-6 (AC-1, AC-10, AC-11) — la facture porte le pied, les mentions, les numéros
    /// TVA mis en forme dans la langue du suffixe, et le pays figé ; sans TVA du document,
    /// rien de tout cela.
    #[test]
    fn invoice_pdf_carries_the_vat_of_the_document() {
        let tva = TvaDuDocument {
            mentions: vec![MentionTva::ALetranger, MentionTva::Exclue],
            numero_societe: Some("CHE109322551".into()),
            numero_client: Some("DE123456789".into()),
            pays: Some("DE".into()),
        };
        let (_qr, data) = build_qrbill_inputs(
            &invoice(),
            &lines_1081(),
            &contact_with_structured_address(),
            &company_with_contact_details(),
            &primary_bank(),
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Rechnung"),
            &tva,
            "MWST",
        )
        .expect("montage exploitable");
        assert_eq!(data.mentions, tva.mentions);
        assert_eq!(
            data.creditor_vat_number.as_deref(),
            Some("CHE-109.322.551 MWST")
        );
        assert_eq!(data.debtor_vat_number.as_deref(), Some("DE123456789"));
        assert_eq!(data.supply_country.as_deref(), Some("DE"));
        assert_eq!(data.pied.net, dec!(1000.00));
        assert_eq!(data.pied.total, dec!(1081.00));
        let (_qr, nu) = inputs(&primary_bank(), PdfDocument::Invoice);
        assert!(nu.mentions.is_empty());
        assert_eq!(
            (
                nu.creditor_vat_number,
                nu.debtor_vat_number,
                nu.supply_country
            ),
            (None, None, None)
        );
    }

    // ─── Story 25-4-b2 (#416) — le PDF de rappel ──────────────────────────

    /// Une ligne à TVA non nulle : 1 000.— HT à 8,1 % = 1 081.— TTC.
    fn lines_1081() -> Vec<kesh_db::entities::InvoiceLine> {
        vec![kesh_db::entities::InvoiceLine {
            id: 1,
            invoice_id: 1,
            position: 1,
            description: "Prestation".into(),
            quantity: dec!(1),
            unit_price: dec!(1000.00),
            vat_rate: dec!(8.10),
            line_total: dec!(1000.00),
            revenue_account_id: None,
            line_type: kesh_db::entities::LineType::Priced,
            vat_code_id: None,
            price_type: Default::default(),
            lease_nature: None,
            created_at: chrono::NaiveDateTime::default(),
        }]
    }

    fn qr_bank() -> kesh_db::entities::BankAccount {
        kesh_db::entities::BankAccount {
            qr_iban: Some("CH4431999123000889012".into()),
            ..primary_bank()
        }
    }

    fn inputs(
        bank: &kesh_db::entities::BankAccount,
        document: PdfDocument,
    ) -> (QrBillData, InvoicePdfData) {
        build_qrbill_inputs(
            &invoice(),
            &lines_1081(),
            &contact_with_structured_address(),
            &company_with_contact_details(),
            bank,
            "CH",
            "CH",
            document,
            sans_periode("Facture"),
            &TvaDuDocument::default(),
            "TVA",
        )
        .expect("montage exploitable")
    }

    /// Story 34-11a1 (#972, AC-3) — un principal sans IBAN (inatteignable : le
    /// schéma l'exclut) rend une erreur interne, jamais une panique.
    #[test]
    fn principal_sans_iban_rend_une_erreur_interne() {
        let bank = kesh_db::entities::BankAccount {
            iban: None,
            ..primary_bank()
        };
        let res = build_qrbill_inputs(
            &invoice(),
            &lines_1081(),
            &contact_with_structured_address(),
            &company_with_contact_details(),
            &bank,
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Facture"),
            &TvaDuDocument::default(),
            "TVA",
        );
        let err = res.err();
        assert!(matches!(err, Some(AppError::Internal(_))), "{err:?}");
    }

    /// Story 31-5 (#504, AC9 a) — la communication de la QR porte le préfixe
    /// reçu, résolu par l'appelant dans la langue du document : `Rechnung` pour
    /// un document allemand, jamais `Facture` écrit en dur.
    #[test]
    fn qr_message_uses_the_document_language_prefix() {
        let (qr, _data) = build_qrbill_inputs(
            &invoice(),
            &lines_1081(),
            &contact_with_structured_address(),
            &company_with_contact_details(),
            &primary_bank(),
            "CH",
            "CH",
            PdfDocument::Invoice,
            sans_periode("Rechnung"),
            &TvaDuDocument::default(),
            "MWST",
        )
        .expect("montage exploitable");
        assert_eq!(
            qr.unstructured_message.as_deref(),
            Some("Rechnung F-2026-0001")
        );
    }

    /// AC 7 (25-4-b2), Story 67-1a (AC 10, 11 ; D10, D17) — la QR du rappel d'une
    /// facture réglée en partie porte le RESTE DÛ PLUS LES FRAIS NON ENCAISSÉS ;
    /// la référence (QRR ou aucune) est celle de la facture, à l'identique — c'est
    /// ce que lit le rapprochement ; le message, lui, dit « Rappel N de la facture
    /// X », non plus « Facture X ». Sans référence QR, le rapprochement y cherche
    /// le numéro complet, d'une lettre et de six caractères au moins (Story 116-5) :
    /// « Rappel 1 de la facture 12 » ne désigne ni la 1 ni la 12.
    #[test]
    fn reminder_qr_carries_the_amount_due_and_keeps_the_reference() {
        let amounts = ReminderAmounts {
            amount_settled: dec!(900.00),
            amount_due: dec!(181.00),
            fees: dec!(20.00),
            level_number: 2,
        };
        for bank in [primary_bank(), qr_bank()] {
            let (facture_qr, facture_pdf) = inputs(&bank, PdfDocument::Invoice);
            let (rappel_qr, rappel_pdf) = build_qrbill_inputs(
                &invoice(),
                &lines_1081(),
                &contact_with_structured_address(),
                &company_with_contact_details(),
                &bank,
                "CH",
                "CH",
                PdfDocument::Reminder(amounts),
                sans_periode("Rappel 2 de la facture"),
                &TvaDuDocument::default(),
                "TVA",
            )
            .expect("montage exploitable");

            assert_eq!(
                facture_qr.amount,
                Some(dec!(1081.00)),
                "la facture reste au TTC"
            );
            assert_eq!(
                rappel_qr.amount,
                Some(dec!(201.00)),
                "le rappel au reste plus les frais non encaissés"
            );
            assert_eq!(
                rappel_qr.reference, facture_qr.reference,
                "référence identique"
            );
            assert_eq!(
                rappel_qr.unstructured_message.as_deref(),
                Some("Rappel 2 de la facture F-2026-0001"),
                "message du rappel"
            );
            assert_ne!(
                rappel_qr.unstructured_message, facture_qr.unstructured_message,
                "message différent de celui de la facture"
            );
            assert!(
                facture_pdf.reminder.is_none(),
                "la facture n'est pas un rappel"
            );
            let r = rappel_pdf.reminder.expect("le rappel porte son bloc");
            assert_eq!(r.amount_due, dec!(181.00), "même valeur que la QR");
            assert_eq!(r.amount_settled, dec!(900.00));
            assert_eq!(r.fees, dec!(20.00));
            assert_eq!(
                rappel_pdf.pied.total,
                dec!(1081.00),
                "le total imprimé reste le TTC"
            );
        }
        // Anti-vacuité : la branche QR-IBAN porte bien une QRR.
        assert!(matches!(
            inputs(&qr_bank(), PdfDocument::Invoice).0.reference,
            Reference::Qrr(_)
        ));
    }

    /// AC 7 et 9 — un seul arrondi, au centime, loin de zéro ; le refus porte sur
    /// la valeur ARRONDIE.
    #[test]
    fn reminder_amount_due_rounds_once_and_refuses_nothing_due() {
        assert_eq!(reminder_amount_due(dec!(181.0000)).unwrap(), dec!(181.00));
        assert_eq!(reminder_amount_due(dec!(10.0050)).unwrap(), dec!(10.01));
        for rien in [dec!(0), dec!(0.0040), dec!(-40.00)] {
            assert!(
                matches!(reminder_amount_due(rien), Err(AppError::ReminderNothingDue)),
                "{rien} ne se réclame pas"
            );
        }
        // Défense : des montants de rappel à reste nul ne passent pas non plus
        // au montage des entrées QR.
        let nul = ReminderAmounts {
            amount_settled: dec!(1081.00),
            amount_due: dec!(0.00),
            fees: dec!(0),
            level_number: 1,
        };
        assert!(matches!(
            build_qrbill_inputs(
                &invoice(),
                &lines_1081(),
                &contact_with_structured_address(),
                &company_with_contact_details(),
                &primary_bank(),
                "CH",
                "CH",
                PdfDocument::Reminder(nul),
                sans_periode("Facture"),
                &TvaDuDocument::default(),
                "TVA",
            ),
            Err(AppError::ReminderNothingDue)
        ));
    }

    /// AC 8 — ⚠️ la mention des frais court sur toute la largeur utile ; les
    /// gardes du PDF ne surveillent que l'ordonnée. Sa traduction, dans les 4
    /// locales réelles, tient dans `REMINDER_NOTE_MAX_CHARS` — l'allemand est le
    /// plus long.
    #[test]
    fn reminder_fees_note_fits_its_width_in_all_four_locales() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        for locale in [Locale::FrCh, Locale::DeCh, Locale::ItCh, Locale::EnCh] {
            let note = build_i18n(&bundle, locale)
                .get("invoice-pdf-reminder-fees-note")
                .to_string();
            assert!(
                note.chars().count() <= kesh_qrbill::REMINDER_NOTE_MAX_CHARS,
                "{locale:?} : « {note} » dépasse {} caractères",
                kesh_qrbill::REMINDER_NOTE_MAX_CHARS
            );
            // Revue de code 25-4-b2, P1 — les libellés COURTS, dans leur colonne de
            // 50 mm : la troncature au dessin est une défense, pas une mise en page.
            for key in [
                "invoice-pdf-settled",
                "invoice-pdf-amount-due",
                "invoice-pdf-reminder-fees",
            ] {
                let label = build_i18n(&bundle, locale).get(key).to_string();
                assert!(
                    label.chars().count() <= kesh_qrbill::REMINDER_LABEL_MAX_CHARS,
                    "{locale:?} : « {label} » dépasse {} caractères",
                    kesh_qrbill::REMINDER_LABEL_MAX_CHARS
                );
            }
        }
    }

    // ─── Story 35-2a (#955, #964) — le refus du PDF nomme le champ ─────────

    /// Table écrite à part de la fonction pure (V5-2) : nom de champ `kesh-qrbill`
    /// → (suffixe de la clé, mot fr-CH de la partie, mot fr-CH du champ).
    const CHAMPS: [(&str, &str, &str, &str); 11] = [
        ("creditor.name", "company-name", "entreprise", "nom"),
        ("creditor.line1", "company-street", "entreprise", "rue"),
        ("creditor.line2", "company-building", "entreprise", "numéro"),
        (
            "creditor.postal_code",
            "company-postal-code",
            "entreprise",
            "NPA",
        ),
        ("creditor.town", "company-city", "entreprise", "localité"),
        ("debtor.name", "client-name", "client", "nom"),
        ("debtor.line1", "client-street", "client", "rue"),
        ("debtor.line2", "client-building", "client", "numéro"),
        ("debtor.postal_code", "client-postal-code", "client", "NPA"),
        ("debtor.town", "client-city", "client", "localité"),
        (
            "unstructured_message",
            "invoice-number",
            "facture",
            "numéro de facture",
        ),
    ];

    /// Le mot de la partie hors fr-CH (AC2 c).
    fn partie_hors_fr(locale: Locale, partie: &str) -> &'static str {
        match (locale, partie) {
            (Locale::DeCh, "entreprise") => "Unternehmen",
            (Locale::DeCh, "client") => "Kunde",
            (Locale::DeCh, _) => "Rechnung",
            (Locale::ItCh, "entreprise") => "azienda",
            (Locale::ItCh, "client") => "cliente",
            (Locale::ItCh, _) => "fattura",
            (Locale::EnCh, "entreprise") => "company",
            (Locale::EnCh, "client") => "client",
            (Locale::EnCh, _) => "invoice",
            (Locale::FrCh, _) => unreachable!("fr-CH se contrôle par la table"),
        }
    }

    /// Revue de code P1 (B2) — pour une clé « adresse incomplète », la proposition
    /// qui nomme le champ vide et celle qui nommerait l'autre, en minuscules, par
    /// locale ; `None` pour toute autre clé.
    fn proposition_du_champ_vide(
        cle: &str,
        locale: Locale,
    ) -> Option<(&'static str, &'static str)> {
        let (npa, localite) = match locale {
            Locale::FrCh => ("le npa est vide", "la localité est vide"),
            Locale::DeCh => ("die plz ist leer", "der ort ist leer"),
            Locale::ItCh => ("il npa è vuoto", "la località è vuota"),
            Locale::EnCh => ("the postcode is empty", "the town is empty"),
        };
        if cle.starts_with("invoice-pdf-error-empty-") && cle.ends_with("-postal-code") {
            Some((npa, localite))
        } else if cle.starts_with("invoice-pdf-error-empty-") && cle.ends_with("-city") {
            Some((localite, npa))
        } else {
            None
        }
    }

    /// Les cas de l'ensemble clos (D5) : la cause, la clé attendue, les noms des
    /// arguments attendus et, pour une clé par champ, (partie, mot) en fr-CH.
    #[allow(clippy::type_complexity)]
    fn cas_du_refus() -> Vec<(
        CauseRefusPdf,
        String,
        Vec<&'static str>,
        Option<(&'static str, &'static str)>,
    )> {
        use CauseRefusPdf as C;
        let mut cas = Vec::new();
        for (champ, suffixe, partie, mot) in CHAMPS {
            cas.push((
                C::CaractereRefuse {
                    champ,
                    codepoint: 0x2013,
                },
                format!("invoice-pdf-error-charset-{suffixe}"),
                vec!["car", "point"],
                Some((partie, mot)),
            ));
            if matches!(mot, "nom" | "NPA" | "localité") {
                cas.push((
                    C::ChampVide { champ },
                    format!("invoice-pdf-error-empty-{suffixe}"),
                    vec![],
                    Some((partie, mot)),
                ));
            }
            if champ != "unstructured_message" {
                cas.push((
                    C::ChampTropLong {
                        champ,
                        max: 70,
                        got: 71,
                    },
                    format!("invoice-pdf-error-too-long-{suffixe}"),
                    vec!["max", "got"],
                    Some((partie, mot)),
                ));
            }
        }
        // Les replis par raison : `billing_information` (toujours `None` dans
        // Kesh), un nom `address.*` des bras par défaut de `kesh-qrbill`.
        for champ in ["billing_information", "address.name"] {
            cas.push((
                C::CaractereRefuse {
                    champ,
                    codepoint: 0x2013,
                },
                "invoice-pdf-error-charset-other".into(),
                vec!["car", "point"],
                None,
            ));
            cas.push((
                C::ChampVide { champ },
                "invoice-pdf-error-empty-other".into(),
                vec![],
                None,
            ));
            cas.push((
                C::ChampTropLong {
                    champ,
                    max: 140,
                    got: 141,
                },
                "invoice-pdf-error-too-long-other".into(),
                vec!["max", "got"],
                None,
            ));
        }
        let pays = || "SU".to_string();
        for (cause, cle, args) in [
            (C::IbanInvalide, "invoice-pdf-error-iban-invalid", vec![]),
            (
                C::QrIbanInvalide,
                "invoice-pdf-error-qr-iban-invalid",
                vec![],
            ),
            (
                C::IbanEtranger { pays: "DE".into() },
                "invoice-pdf-error-iban-foreign",
                vec!["pays"],
            ),
            (
                C::IbanEstUnQrIban,
                "invoice-pdf-error-iban-is-qr-iban",
                vec![],
            ),
            (C::PanneInterne, "invoice-pdf-error-internal", vec![]),
            (
                C::MontantInvalide,
                "invoice-pdf-error-amount-invalid",
                vec![],
            ),
            (
                C::DeviseInvalide,
                "invoice-pdf-error-currency-invalid",
                vec![],
            ),
            (
                C::PaysInvalide { code: pays() },
                "invoice-pdf-error-country-invalid",
                vec!["code"],
            ),
            (
                C::PaysDeLaPartie {
                    partie: Partie::Entreprise,
                    code: pays(),
                },
                "invoice-pdf-error-country-invalid-company",
                vec!["code"],
            ),
            (
                C::PaysDeLaPartie {
                    partie: Partie::Client,
                    code: pays(),
                },
                "invoice-pdf-error-country-invalid-client",
                vec!["code"],
            ),
            (
                C::ContactAbsent,
                "invoice-pdf-error-contact-missing",
                vec![],
            ),
            (
                C::ContactAbsentAvoir,
                "credit-note-pdf-error-contact-missing",
                vec![],
            ),
            (
                C::AdresseClientRequise,
                "invoice-pdf-error-client-address-required",
                vec![],
            ),
            (C::CompteAbsent, "invoice-pdf-error-no-primary-bank", vec![]),
        ] {
            cas.push((cause, cle.to_string(), args, None));
        }
        cas
    }

    /// #1104 — la borne haute du montant s'écrit au format suisse (apostrophe des
    /// milliers) dans les quatre langues et dans le repli. Un **fragment** seulement :
    /// G9 compte les littéraux de la phrase entière dans ce fichier.
    #[test]
    fn la_borne_du_montant_est_au_format_suisse() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        let r = refus_pdf(&CauseRefusPdf::MontantInvalide);
        assert!(r.repli.contains("999’999’999.99"), "repli : {}", r.repli);
        for locale in [Locale::FrCh, Locale::DeCh, Locale::ItCh, Locale::EnCh] {
            let texte = bundle.format(&locale, r.cle, None);
            assert!(texte.contains("999’999’999.99"), "{locale:?} : {texte}");
            assert!(!texte.contains("999 999"), "{locale:?} : {texte}");
        }
    }

    /// **AC2** (D3, D4, D5, AC8) — la table complète du refus, par la fonction pure
    /// et un catalogue chargé **localement** (jamais l'état global d'`errors`) :
    /// (a) la clé, les arguments et le repli ; (b) le rendu des quatre locales, qui
    /// n'est ni la clé, ni (hors fr-CH) la valeur fr-CH, et ne porte ni variable, ni
    /// nom technique ; (c) le rendu fr-CH de chaque clé par champ nomme la partie et
    /// le champ, et les autres langues au moins la partie. Le repli se compare au
    /// rendu fr-CH, jamais à un littéral (G9 compte les littéraux du fichier).
    #[test]
    fn le_refus_du_pdf_nomme_le_champ_dans_les_quatre_langues() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        let sans_marques = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let cas = cas_du_refus();
        let mut cles = std::collections::BTreeSet::new();
        let mut par_champ = 0;
        for (cause, cle_attendue, args_attendus, mots) in &cas {
            let r = refus_pdf(cause);
            assert_eq!(r.cle, cle_attendue, "{cause:?}");
            let noms: Vec<&str> = r.args.iter().map(|(n, _)| *n).collect();
            assert_eq!(&noms, args_attendus, "{cause:?}");
            cles.insert(r.cle);
            let mut fluent = kesh_i18n::FluentArgs::new();
            for (nom, valeur) in &r.args {
                fluent.set(*nom, valeur.clone());
            }
            let fluent = (!r.args.is_empty()).then_some(fluent);
            let rendu = |l: Locale| bundle.format(&l, r.cle, fluent.as_ref());
            let fr = rendu(Locale::FrCh);
            assert_eq!(r.repli, sans_marques(fr.clone()), "repli de {}", r.cle);
            for locale in [Locale::FrCh, Locale::DeCh, Locale::ItCh, Locale::EnCh] {
                let texte = rendu(locale);
                assert_ne!(texte, r.cle, "{locale:?} : {} absente", r.cle);
                if locale != Locale::FrCh {
                    assert_ne!(texte, fr, "{locale:?} : {} retombe sur le français", r.cle);
                }
                for interdit in [
                    "{",
                    "$",
                    "Champ",
                    "creditor.",
                    "debtor.",
                    "address.",
                    "unstructured_message",
                    "billing_information",
                ] {
                    assert!(
                        !texte.contains(interdit),
                        "{locale:?} : « {interdit} » dans {} : {texte}",
                        r.cle
                    );
                }
                if let Some((partie, mot)) = mots {
                    if locale == Locale::FrCh {
                        assert!(
                            texte.contains(partie) && texte.contains(mot),
                            "{}: {texte}",
                            r.cle
                        );
                    } else {
                        // En minuscules : la phrase peut commencer par la partie
                        // (« Company address incomplete »).
                        let p = partie_hors_fr(locale, partie).to_lowercase();
                        assert!(
                            texte.to_lowercase().contains(&p),
                            "{locale:?} : {} sans « {p} » : {texte}",
                            r.cle
                        );
                    }
                }
                // Revue de code P1 (B2/E1) — une adresse incomplète nomme LE champ
                // vide : la parenthèse « NPA et localité » porte les deux mots, si
                // bien que seule la proposition « le NPA est vide » / « la localité
                // est vide » distingue les deux phrases.
                if let Some((vide, autre)) = proposition_du_champ_vide(r.cle, locale) {
                    let bas = texte.to_lowercase();
                    assert!(
                        bas.contains(vide) && !bas.contains(autre),
                        "{locale:?} : {} doit dire « {vide} », non « {autre} » : {texte}",
                        r.cle
                    );
                }
                // Story v0190-nom-societe (#1097, D6) — le nom de l'entreprise se
                // corrige dans Paramètres → Organisation : chaque phrase y renvoie,
                // comme celles de l'adresse. (Jusqu'à la 0.18.0, la garde exigeait
                // le contraire : le nom ne s'y éditait pas.)
                if r.cle.ends_with("-company-name") {
                    assert!(
                        texte.contains("Organi"),
                        "{locale:?} : {} ne renvoie pas à l'écran où le nom se corrige : {texte}",
                        r.cle
                    );
                }
            }
            if mots.is_some() {
                par_champ += 1;
            }
        }
        // AC8 : 27 clés par champ, 3 replis par raison, 11 causes sans champ (dont
        // les deux refus d'IBAN de la 71-3), 3 reprises.
        assert_eq!(par_champ, 27);
        assert_eq!(cles.len(), 44, "{cles:?}");
    }

    /// D4 — le caractère s'écrit par `escape_debug` (un saut de ligne en `\n`, deux
    /// caractères) suivi de son point de code, en chaîne déjà formatée.
    #[test]
    fn le_caractere_refuse_est_echappe_et_suivi_de_son_point_de_code() {
        let r = refus_pdf(&CauseRefusPdf::CaractereRefuse {
            champ: "debtor.line2",
            codepoint: 0x0A,
        });
        assert_eq!(
            r.args,
            vec![("car", "\\n".to_string()), ("point", "U+000A".to_string())]
        );
        let r = refus_pdf(&CauseRefusPdf::CaractereRefuse {
            champ: "debtor.town",
            codepoint: 0x2013,
        });
        assert_eq!(r.args[0], ("car", "\u{2013}".to_string()));
        assert_eq!(r.args[1], ("point", "U+2013".to_string()));
    }

    /// #1100 — `adresse_complete` nomme le champ de la partie demandée : l'entreprise
    /// (`creditor.*`) ou le client (`debtor.*`), NPA d'abord puis localité ; une adresse
    /// complète passe.
    #[test]
    fn adresse_complete_nomme_le_champ_de_la_partie() {
        use CauseRefusPdf as C;
        let message = |r: Result<(), AppError>| match r {
            Err(AppError::InvoiceNotPdfReady(m)) => m,
            autre => panic!("refus attendu : {autre:?}"),
        };
        let attendu = |champ: &'static str| match refus(C::ChampVide { champ }) {
            AppError::InvoiceNotPdfReady(m) => m,
            autre => panic!("{autre:?}"),
        };
        for (partie, npa, ville) in [
            (Partie::Entreprise, "creditor.postal_code", "creditor.town"),
            (Partie::Client, "debtor.postal_code", "debtor.town"),
        ] {
            assert_eq!(
                message(adresse_complete(partie, " ", "Lausanne")),
                attendu(npa)
            );
            assert_eq!(
                message(adresse_complete(partie, "1003", "")),
                attendu(ville)
            );
            assert!(adresse_complete(partie, "1003", "Lausanne").is_ok());
        }
    }

    /// D5 — chaque variante de `QrBillError` qui refuse en 400 passe par la cause
    /// attendue ; les trois autres gardent leur variante propre.
    #[test]
    fn map_qrbill_error_rend_la_cause_de_chaque_variante() {
        use CauseRefusPdf as C;
        let message = |e: QrBillError| match map_qrbill_error(e) {
            AppError::InvoiceNotPdfReady(m) => m,
            autre => panic!("{autre:?}"),
        };
        // Sans catalogue chargé, `refus` rend le repli : la cause se lit à son repli.
        let repli = |c: C| refus_pdf(&c).repli;
        for (erreur, cause) in [
            (QrBillError::InvalidIban("x".into()), C::IbanInvalide),
            (QrBillError::InvalidQrIban("x".into()), C::QrIbanInvalide),
            (
                QrBillError::IbanPaysNonAdmis("DE".into()),
                C::IbanEtranger { pays: "DE".into() },
            ),
            (QrBillError::QrIbanSansReference, C::IbanEstUnQrIban),
            (QrBillError::InvalidQrr("x".into()), C::PanneInterne),
            (QrBillError::InvalidPayload("x".into()), C::PanneInterne),
            (QrBillError::InvalidAmount("x".into()), C::MontantInvalide),
            (QrBillError::InvalidCurrency("x".into()), C::DeviseInvalide),
            (
                QrBillError::InvalidCountry("SU (non ISO-3166-1 alpha-2)".into()),
                C::PaysInvalide { code: "SU".into() },
            ),
            (
                QrBillError::FieldEmpty("debtor.town"),
                C::ChampVide {
                    champ: "debtor.town",
                },
            ),
            (
                QrBillError::FieldTooLong {
                    field: "debtor.name",
                    max: 70,
                    got: 71,
                },
                C::ChampTropLong {
                    champ: "debtor.name",
                    max: 70,
                    got: 71,
                },
            ),
            (
                QrBillError::InvalidCharset {
                    field: "creditor.line1",
                    codepoint: 0x2013,
                },
                C::CaractereRefuse {
                    champ: "creditor.line1",
                    codepoint: 0x2013,
                },
            ),
        ] {
            assert_eq!(message(erreur), repli(cause));
        }
        assert!(matches!(
            map_qrbill_error(QrBillError::LigneHorsPage {
                ligne: 2,
                besoin: 45,
                place: 44
            }),
            AppError::InvoiceTooManyLinesForPdf {
                ligne: 2,
                besoin: 45,
                place: 44
            }
        ));
        assert!(matches!(
            map_qrbill_error(QrBillError::HeaderOverflow(1.0)),
            AppError::InvoicePdfHeaderOverflow
        ));
        assert!(matches!(
            map_qrbill_error(QrBillError::PdfGeneration("x".into())),
            AppError::PdfGenerationFailed(_)
        ));
    }

    /// fix-1374 (D11) — l'extrait d'une ligne refusée : première ligne non vide, rognée, 30
    /// caractères au plus, sauts de ligne du PDF compris.
    #[test]
    fn extrait_de_ligne_prend_la_premiere_ligne_non_vide() {
        assert_eq!(extrait_de_ligne("Bonjour\nla suite"), "Bonjour");
        assert_eq!(
            extrait_de_ligne("\n\n  \r\n  Conditions  \nx"),
            "Conditions"
        );
        assert_eq!(extrait_de_ligne("\u{2028}Texte\u{2029}y"), "Texte");
        assert_eq!(
            extrait_de_ligne("Un texte de plus de trente caractères au total"),
            "Un texte de plus de trente car"
        );
        assert_eq!(extrait_de_ligne("\n\n\n"), "");
        // Une première ligne faite de caractères invisibles est vide au PDF : l'extrait
        // prend la suivante, comme le dessin (revue P1, L2).
        assert_eq!(extrait_de_ligne("\u{200B}\nSuite"), "Suite");
        assert_eq!(extrait_de_ligne("\u{200B}"), "");
    }

    /// Story 32-1a (#716, B3 = E3) — la clé du préfixe de la communication de la
    /// QR est exigée des quatre catalogues réels. Le chargeur rend la clé brute si
    /// elle manque partout, et se replie sur le français si elle manque à une seule
    /// langue : les deux cas laisseraient une QR lisible mais fausse. Aucun repli
    /// Rust n'existe (C-32-1-3) : c'est ce test qui tient la clé.
    #[test]
    fn s671_reminder_qr_message_names_the_level_in_all_four_locales() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        let rappel = PdfDocument::Reminder(ReminderAmounts {
            amount_settled: dec!(0),
            amount_due: dec!(100.00),
            fees: dec!(20.00),
            level_number: 3,
        });
        let attendus = [
            (Locale::FrCh, "Rappel 3 de la facture"),
            (Locale::DeCh, "Mahnung 3 zur Rechnung"),
            (Locale::ItCh, "Sollecito 3 della fattura"),
            (Locale::EnCh, "Reminder 3 for invoice"),
        ];
        for (locale, attendu) in attendus {
            let prefixe = qr_message_prefix_for(&bundle, &locale, &rappel);
            assert_eq!(prefixe, attendu, "{locale:?}");
            assert!(
                !prefixe.contains(['\u{2068}', '\u{2069}']),
                "aucune marque d'isolation dans la QR"
            );
        }
        assert_eq!(
            qr_message_prefix_for(&bundle, &Locale::FrCh, &PdfDocument::Invoice),
            "Facture"
        );
    }

    /// Story 67-1a (D17) — 140 caractères au plus, sans jamais couper le numéro :
    /// c'est le préfixe qui se raccourcit.
    #[test]
    fn s671_the_qr_message_never_cuts_the_number() {
        let numero = "N".repeat(130);
        let msg = qr_unstructured_message(sans_periode("Rappel 3 de la facture"), &numero);
        // « Rappel 3 » (la coupe tombe sur l'espace, retiré) + espace + numéro.
        assert_eq!(msg, format!("Rappel 3 {numero}"));
        assert!(msg.chars().count() <= 140);
        assert_eq!(
            qr_unstructured_message(sans_periode("Rappel 3 de la facture"), "F-1"),
            "Rappel 3 de la facture F-1"
        );
        let enorme = "9".repeat(150);
        assert_eq!(
            qr_unstructured_message(sans_periode("Rappel"), &enorme)
                .chars()
                .count(),
            140
        );
    }

    /// Story 80-5a-bis (AC-4) — la période d'un loyer suit le numéro, dans la langue du
    /// document, ASCII seulement : la QR n'admet pas les marques d'isolation des dates.
    /// La plus longue des quatre langues tient, avec le plus long numéro admis (64).
    #[test]
    fn qr_d_un_loyer_porte_sa_periode_dans_les_quatre_langues() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        let attendus = [
            (
                Locale::FrCh,
                "Facture F-2027-0001, loyer du 01.02.2027 au 28.02.2027",
            ),
            (
                Locale::DeCh,
                "Rechnung F-2027-0001, Mietzins vom 01.02.2027 bis 28.02.2027",
            ),
            (
                Locale::ItCh,
                "Fattura F-2027-0001, pigione dal 01.02.2027 al 28.02.2027",
            ),
            (
                Locale::EnCh,
                "Invoice F-2027-0001, rent from 01.02.2027 to 28.02.2027",
            ),
        ];
        for (locale, attendu) in attendus {
            let document = PdfDocument::Invoice;
            let prefixe = qr_message_prefix_for(&bundle, &locale, &document);
            let periode = periode_du_message_qr(&bundle, &locale, &document, &loyer());
            let message = MessageQr {
                prefixe: &prefixe,
                periode: periode.as_deref(),
            };
            let court = qr_unstructured_message(message, "F-2027-0001");
            assert_eq!(court, attendu);
            assert!(court.is_ascii(), "{court:?}");
            // Story 116-5 — le rapprochement y retrouve le numéro, la période à sa suite.
            assert!(
                kesh_reconciliation::matching::cites_number(&court, "F-2027-0001"),
                "{court}"
            );
            let numero = "F".repeat(64);
            let long = qr_unstructured_message(message, &numero);
            assert!(long.is_ascii() && long.chars().count() <= 140, "{long:?}");
            assert!(long.ends_with(periode.as_deref().unwrap()), "{long}");
            assert!(long.contains(&numero), "{long}");
        }
    }

    /// Au-delà de 140 caractères, la période tombe, puis le préfixe se raccourcit ; le
    /// numéro reste entier.
    #[test]
    fn qr_la_periode_tombe_avant_le_numero() {
        let periode = "loyer du 01.02.2027 au 28.02.2027";
        let message = MessageQr {
            prefixe: "Facture",
            periode: Some(periode),
        };
        // 7 + 1 + numéro + 2 + 33 : juste 140, puis un de trop.
        let juste = "N".repeat(97);
        assert_eq!(
            qr_unstructured_message(message, &juste),
            format!("Facture {juste}, {periode}")
        );
        let trop = "N".repeat(98);
        assert_eq!(
            qr_unstructured_message(message, &trop),
            format!("Facture {trop}")
        );
        let enorme = "N".repeat(136);
        assert_eq!(
            qr_unstructured_message(message, &enorme),
            format!("Fac {enorme}")
        );
    }

    /// Un rappel, une facture ordinaire et une facture de décompte n'ont pas de période.
    #[test]
    fn qr_sans_periode_hors_d_un_loyer() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        let periode = |document: PdfDocument, facture: &kesh_db::entities::Invoice| {
            periode_du_message_qr(&bundle, &Locale::FrCh, &document, facture)
        };
        let rappel = PdfDocument::Reminder(ReminderAmounts {
            amount_settled: dec!(0),
            amount_due: dec!(100.00),
            fees: dec!(0),
            level_number: 1,
        });
        let decompte = kesh_db::entities::Invoice {
            lease_kind: Some(LeaseKind::Statement),
            ..loyer()
        };
        assert_eq!(periode(rappel, &loyer()), None);
        assert_eq!(periode(PdfDocument::Invoice, &invoice()), None);
        assert_eq!(periode(PdfDocument::Invoice, &decompte), None);
        assert!(periode(PdfDocument::Invoice, &loyer()).is_some());
    }

    #[test]
    fn qr_message_prefix_is_translated_in_all_four_locales() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let bundle = kesh_i18n::I18nBundle::load(&dir).unwrap();
        let cle = "invoice-qr-message-prefix";
        let fr = bundle.format(&Locale::FrCh, cle, None);
        for locale in [Locale::FrCh, Locale::DeCh, Locale::ItCh, Locale::EnCh] {
            let prefixe = bundle.format(&locale, cle, None);
            assert!(
                !prefixe.trim().is_empty() && prefixe != cle,
                "{locale:?} : le préfixe de la QR est absent du catalogue (rendu « {prefixe} »)"
            );
            if locale != Locale::FrCh {
                assert_ne!(
                    prefixe, fr,
                    "{locale:?} : le préfixe de la QR retombe sur le français (« {fr} »)"
                );
            }
        }
    }

    /// **#1103 (D3, AC5)** — le code pays refusé se lit échappé, dans le refus de
    /// `pays_iso` ; un code ordinaire se lit comme avant.
    #[test]
    fn le_code_pays_refuse_est_echappe() {
        let message = |code: &str| match pays_iso(Partie::Client, code) {
            Err(AppError::InvoiceNotPdfReady(m)) => m,
            autre => panic!("{autre:?}"),
        };
        let m = message("C\u{200B}");
        assert!(m.contains("C\\u{200b}"), "{m}");
        assert!(!m.contains('\u{200B}'), "{m}");
        assert!(message("SU").contains("« SU »"));
        // Le bras défensif de `map_qrbill_error` (code taillé d'une glose).
        let AppError::InvoiceNotPdfReady(m) =
            map_qrbill_error(QrBillError::InvalidCountry("C\u{200B} (non ISO)".into()))
        else {
            panic!("refus attendu")
        };
        assert!(m.contains("C\\u{200b}") && !m.contains('\u{200B}'), "{m}");
    }

    /// Champs que `refus_pdf` rend volontairement par le repli `-other`, avec la
    /// raison : `billing_information` est toujours `None` dans Kesh ; la
    /// communication est tronquée à 140 caractères par `build_qrbill_inputs`, son
    /// refus « trop long » est inatteignable (son refus de caractère, lui, a sa clé).
    /// Toute autre entrée serait un défaut de la table de `refus_pdf`.
    const CHAMPS_AU_REPLI_VOULU: &[(&str, Repli, &str)] = &[
        ("billing_information", Repli::Toujours, "jamais renseigné"),
        (
            "unstructured_message",
            Repli::TropLongSeulement,
            "trop long : tronqué avant",
        ),
    ];

    /// Quels refus d'un champ retombent volontairement sur le repli `-other`.
    #[derive(Clone, Copy)]
    enum Repli {
        /// Tous les refus du champ.
        Toujours,
        /// Seul le refus « trop long ».
        TropLongSeulement,
    }

    fn donnees_qr_valides() -> kesh_qrbill::QrBillData {
        use kesh_qrbill::{Address, AddressType, Currency, QrBillData, Reference};
        let adresse = |t| Address {
            address_type: t,
            name: "Robert Schneider SA".into(),
            line1: "Rue du Lac".into(),
            line2: "1268".into(),
            postal_code: "2501".into(),
            town: "Biel".into(),
            country: "CH".into(),
        };
        QrBillData {
            creditor_iban: "CH9300762011623852957".into(),
            creditor: adresse(AddressType::Structured),
            ultimate_debtor: Some(adresse(AddressType::Structured)),
            amount: Some(dec!(100.00)),
            currency: Currency::Chf,
            reference: Reference::None,
            unstructured_message: Some("Facture test".into()),
            billing_information: None,
        }
    }

    fn adresse_de(d: &mut kesh_qrbill::QrBillData, creancier: bool) -> &mut kesh_qrbill::Address {
        if creancier {
            &mut d.creditor
        } else {
            d.ultimate_debtor.as_mut().unwrap()
        }
    }

    /// **#1101 (D7, AC7)** — chaque champ que `kesh_qrbill::validate` refuse (vide,
    /// trop long, caractère refusé) passe par `map_qrbill_error` et obtient une clé
    /// propre, jamais le repli `-other` : renommer un champ dans `validation.rs`
    /// fait rougir ce test. La liste des champs se tire de ce que `validate` rend.
    #[test]
    fn chaque_champ_refuse_par_validate_a_sa_cle_propre() {
        use kesh_qrbill::QrBillData;
        type Muteur = Box<dyn Fn(&mut QrBillData, String)>;
        let mut muteurs: Vec<(&str, Muteur)> = Vec::new();
        for partie in ["creditor", "debtor"] {
            let creancier = partie == "creditor";
            muteurs.push((
                "name",
                Box::new(move |d, v| adresse_de(d, creancier).name = v),
            ));
            muteurs.push((
                "line1",
                Box::new(move |d, v| adresse_de(d, creancier).line1 = v),
            ));
            muteurs.push((
                "line2",
                Box::new(move |d, v| adresse_de(d, creancier).line2 = v),
            ));
            muteurs.push((
                "postal",
                Box::new(move |d, v| adresse_de(d, creancier).postal_code = v),
            ));
            muteurs.push((
                "town",
                Box::new(move |d, v| adresse_de(d, creancier).town = v),
            ));
        }
        muteurs.push(("message", Box::new(|d, v| d.unstructured_message = Some(v))));
        let message = |e: QrBillError| match map_qrbill_error(e) {
            AppError::InvoiceNotPdfReady(m) => m,
            autre => panic!("{autre:?}"),
        };
        let mut champs = std::collections::BTreeSet::new();
        for (_, muter) in &muteurs {
            for valeur in [String::new(), "x".repeat(300), "a\u{2192}b".to_string()] {
                let mut d = donnees_qr_valides();
                muter(&mut d, valeur.clone());
                let Err(erreur) = kesh_qrbill::validate(&d) else {
                    continue; // valeur admise pour ce champ (message vide, par exemple)
                };
                let (champ, autre) = match &erreur {
                    QrBillError::FieldEmpty(f) => {
                        (*f, QrBillError::FieldEmpty("billing_information"))
                    }
                    QrBillError::FieldTooLong { field, max, got } => (
                        *field,
                        QrBillError::FieldTooLong {
                            field: "billing_information",
                            max: *max,
                            got: *got,
                        },
                    ),
                    QrBillError::InvalidCharset { field, codepoint } => (
                        *field,
                        QrBillError::InvalidCharset {
                            field: "billing_information",
                            codepoint: *codepoint,
                        },
                    ),
                    autre => panic!("refus inattendu : {autre:?}"),
                };
                champs.insert(champ);
                let trop_long = matches!(erreur, QrBillError::FieldTooLong { .. });
                if CHAMPS_AU_REPLI_VOULU.iter().any(|(c, repli, _)| {
                    *c == champ && (trop_long || matches!(repli, Repli::Toujours))
                }) {
                    continue;
                }
                assert_ne!(
                    message(erreur),
                    message(autre),
                    "le champ « {champ} » retombe sur le repli `-other`"
                );
            }
        }
        // Le jeu rendu par `validate` : créancier, débiteur et message.
        assert!(champs.len() >= 11, "champs vus : {champs:?}");
    }
}
