//! L'objet `external` de `POST /api/v1/invoices` (Story 115-3b, Epic 115, refs
//! #1609) : une facture **émise ailleurs**, avec son numéro et ses montants.
//!
//! Deux choses vivent ici, sans accès à la base : les règles de forme des champs,
//! et l'**empreinte** de la demande normalisée, qui reconnaît un envoi répété.
//!
//! ⚠️ [`Demande`] est un contrat **gardé en base** : son texte JSON donne
//! l'empreinte de chaque facture déjà créée. Un champ ajouté à l'API s'y ajoute en
//! `Option`, omis quand il est absent ; aucun champ ne change de nom, d'ordre ni de
//! valeur par défaut. Le test `l_empreinte_d_une_demande_ne_change_pas` le tient.

use chrono::NaiveDate;
use kesh_core::accounting::VatRounding;
use kesh_core::text::is_hidden_in_line;
use kesh_db::entities::invoice::ExternalOriginal;
use kesh_i18n::FluentArgs;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

use super::invoices::{CreateInvoiceLineRequest, CreateInvoiceRequest};
use super::limits::scale_within;
use crate::errors::{AppError, t, t_args};

/// La longueur de `invoices.invoice_number`.
const NUMERO_MAX: usize = 64;
/// La longueur de `invoices.external_payment_reference`.
const REFERENCE_MAX: usize = 140;
/// Le plus grand montant que gardent les colonnes `DECIMAL(19,4)`, au centime.
const MONTANT_MAX: Decimal = Decimal::from_parts(1569325055, 23283064, 0, false, 2);

/// L'objet reçu. Un champ inconnu est refusé : `paymentRef` écrit pour
/// `paymentReference` ne se perd pas en silence.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExternalRequest {
    number: String,
    total_incl_vat: Decimal,
    vat_total: Decimal,
    #[serde(default)]
    payment_reference: Option<String>,
    #[serde(default)]
    vat_rounding: Option<VatRounding>,
}

/// La demande telle que l'appelant l'a faite, nettoyée : textes rognés, nombres
/// sans zéros de fin, champ absent ou `null` omis. Rien de ce que Kesh propose.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Demande<'a> {
    contact_id: i64,
    date: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    due_date: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    payment_terms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reverse_charge: Option<bool>,
    external: DemandeExterne<'a>,
    lines: Vec<DemandeLigne>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DemandeExterne<'a> {
    number: &'a str,
    total_incl_vat: String,
    vat_total: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    payment_reference: Option<&'a str>,
    vat_rounding: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DemandeLigne {
    line_type: &'static str,
    description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    quantity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit_price: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    vat_rate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    revenue_account_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    vat_code_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    price_type: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    product_id: Option<i64>,
}

/// Un texte nettoyé : bords rognés, forme NFC.
fn propre(s: &str) -> String {
    s.trim().nfc().collect()
}

/// Un texte facultatif nettoyé ; vide, il est absent.
fn propre_opt(s: Option<&str>) -> Option<String> {
    s.map(propre).filter(|t| !t.is_empty())
}

/// Un nombre sans zéros de fin : `10.0` et `10.00` sont la même demande.
fn nombre(d: Decimal) -> String {
    d.normalize().to_string()
}

impl From<&CreateInvoiceLineRequest> for DemandeLigne {
    fn from(l: &CreateInvoiceLineRequest) -> Self {
        Self {
            line_type: l.line_type.as_str(),
            description: propre(&l.description),
            quantity: l.quantity.map(nombre),
            unit_price: l.unit_price.map(nombre),
            vat_rate: l.vat_rate.map(nombre),
            revenue_account_id: l.revenue_account_id,
            vat_code_id: l.vat_code_id,
            price_type: l.price_type.map(|p| p.as_str()),
            product_id: l.product_id,
        }
    }
}

/// L'original que porte la demande : `None` sans `external`.
///
/// # Errors
/// [`AppError::InvoiceExternalNumberInvalid`] (`400`) : le numéro hors de sa règle.
/// [`AppError::Validation`] (`400`) : un autre champ hors de la sienne, un champ
/// manquant ou inconnu.
pub(super) fn lire(req: &CreateInvoiceRequest) -> Result<Option<ExternalOriginal>, AppError> {
    let Some(recu) = &req.external else {
        return Ok(None);
    };
    let e = ExternalRequest::deserialize(recu).map_err(|e| {
        let detail = e.to_string();
        let mut args = FluentArgs::new();
        args.set("detail", detail.clone());
        AppError::Validation(t_args(
            "error-invoice-external-form",
            &format!("L’objet « external » est mal formé : {detail}."),
            &args,
        ))
    })?;
    let number = propre(&e.number);
    if number.is_empty()
        || number.chars().count() > NUMERO_MAX
        // La base tient `F-1` suivi d'un caractère caché, ou écrit `F-１`, pour
        // `F-1` : Kesh ne pourrait plus attribuer ce numéro.
        || number
            .chars()
            .any(|c| is_hidden_in_line(c) || (c.is_numeric() && !c.is_ascii_digit()))
    {
        return Err(AppError::InvoiceExternalNumberInvalid(t(
            "error-invoice-external-number",
            "Le « Numéro de la facture » d’une facture émise ailleurs compte de 1 à 64 caractères, sans caractère de contrôle ni caractère invisible ; ses chiffres s’écrivent de 0 à 9.",
        )));
    }
    // Un rappel de la facture porte son numéro dans une QR-facture de Kesh. Le numéro
    // d'une facture validée ne se corrige plus : le signe se refuse ici. Un signe que le code
    // remplace, comme un tiret long, se refuse aussi : gardé tel quel, le numéro ne
    // reconnaîtrait plus le paiement, et `2026–014` passerait pour une autre facture que `2026-014`.
    if let Some(c) = kesh_qrbill::first_qr_altered_char(&number) {
        let (signe, point) = (
            c.escape_debug().to_string(),
            format!("U+{:04X}", u32::from(c)),
        );
        let mut args = FluentArgs::new();
        args.set("char", signe.clone());
        args.set("point", point.clone());
        return Err(AppError::InvoiceExternalNumberInvalid(t_args(
            "error-invoice-external-number-sign",
            &format!(
                "Le « Numéro de la facture » contient un signe que la QR-facture ne porte pas tel quel : « {signe} » ({point}). Remplacez-le ; à la place d’un tiret long, écrivez un trait d’union ordinaire (-)."
            ),
            &args,
        )));
    }
    if e.vat_total < Decimal::ZERO
        || e.total_incl_vat > MONTANT_MAX
        || !scale_within(&e.total_incl_vat.normalize(), 2)
        || !scale_within(&e.vat_total.normalize(), 2)
        || e.vat_total > e.total_incl_vat
    {
        return Err(AppError::Validation(t(
            "error-invoice-external-amounts",
            "« Total TVA comprise » et « TVA totale » d’une facture émise ailleurs sont positifs ou nuls, au centime ; la TVA ne dépasse pas le total.",
        )));
    }
    let payment_reference = propre_opt(e.payment_reference.as_deref());
    if payment_reference
        .as_ref()
        .is_some_and(|r| r.chars().count() > REFERENCE_MAX || r.chars().any(is_hidden_in_line))
    {
        return Err(AppError::Validation(t(
            "error-invoice-external-reference",
            "La « Référence de paiement » d’une facture émise ailleurs compte au plus 140 caractères, sans caractère de contrôle ni caractère invisible.",
        )));
    }
    // ⚠️ `PerRate` écrit ici, et non la constante des pièces neuves : la changer
    // ferait passer chaque envoi répété pour une autre demande.
    let vat_rounding = e.vat_rounding.unwrap_or(VatRounding::PerRate);
    let demande = Demande {
        contact_id: req.contact_id,
        date: req.date,
        due_date: req.due_date,
        payment_terms: propre_opt(req.payment_terms.as_deref()),
        project_id: req.project_id,
        reverse_charge: req.reverse_charge,
        external: DemandeExterne {
            number: &number,
            total_incl_vat: nombre(e.total_incl_vat),
            vat_total: nombre(e.vat_total),
            payment_reference: payment_reference.as_deref(),
            vat_rounding: vat_rounding.as_str(),
        },
        lines: req.lines.iter().map(DemandeLigne::from).collect(),
    };
    let texte = serde_json::to_vec(&demande)
        .map_err(|e| AppError::Internal(format!("demande normalisée : {e}")))?;
    let request_sha256 = format!("{:x}", Sha256::digest(texte));
    Ok(Some(ExternalOriginal {
        number,
        total: e.total_incl_vat,
        vat_total: e.vat_total,
        payment_reference,
        vat_rounding,
        request_sha256,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use serde_json::json;

    fn empreinte(v: serde_json::Value) -> String {
        let req: CreateInvoiceRequest = serde_json::from_value(v).unwrap();
        lire(&req).unwrap().unwrap().request_sha256
    }

    /// Story 115-3b (AC4) — une empreinte écrite en dur : un champ ajouté sans être
    /// omis, renommé ou déplacé ferait passer tout envoi répété pour une autre
    /// demande. ⚠️ Ce test ne se met pas à jour : c'est la forme qui se corrige.
    #[test]
    fn l_empreinte_d_une_demande_ne_change_pas() {
        let e = empreinte(json!({
            "contactId": 7,
            "date": "2026-02-10",
            "external": { "number": " EXT-1 ", "totalInclVat": "108.10", "vatTotal": "8.100" },
            "lines": [{ "description": "Conseil", "quantity": "1.0", "unitPrice": "100.00", "vatRate": "8.10" }],
        }));
        let texte = "{\"contactId\":7,\"date\":\"2026-02-10\",\"external\":{\"number\":\"EXT-1\",\
                     \"totalInclVat\":\"108.1\",\"vatTotal\":\"8.1\",\"vatRounding\":\"per_rate\"},\
                     \"lines\":[{\"lineType\":\"priced\",\"description\":\"Conseil\",\"quantity\":\"1\",\
                     \"unitPrice\":\"100\",\"vatRate\":\"8.1\"}]}";
        assert_eq!(e, format!("{:x}", Sha256::digest(texte)));
        assert_eq!(
            e,
            "4ef8c77647f11714b18e170cd3c28d275f8a7f01c87ef79c6c125a6bff7f64da"
        );
    }

    fn lire_le_numero(numero: &str) -> Result<String, AppError> {
        let req: CreateInvoiceRequest = serde_json::from_value(json!({
            "contactId": 7,
            "date": "2026-02-10",
            "external": { "number": numero, "totalInclVat": "108.10", "vatTotal": "8.10" },
            "lines": [{ "description": "Conseil", "quantity": "1", "unitPrice": "100.00", "vatRate": "8.10" }],
        }))
        .unwrap();
        lire(&req).map(|e| e.unwrap().number)
    }

    /// Un rappel de la facture porte son numéro dans une QR-facture de Kesh : un signe
    /// qu'elle refuse bloquerait chaque rappel, une fois la facture validée.
    #[test]
    fn un_signe_refuse_par_la_qr_facture_est_nomme() {
        for (numero, signe) in [
            ("2026\u{2013}014", "« \u{2013} » (U+2013)"),
            ("L\u{2019}118", "« \u{2019} » (U+2019)"),
            ("2026\u{2192}014", "« \u{2192} » (U+2192)"),
            ("RE\u{2026}118", "« \u{2026} » (U+2026)"),
            ("\u{2116} 2503417", "« \u{2116} » (U+2116)"),
        ] {
            match lire_le_numero(numero) {
                Err(AppError::InvoiceExternalNumberInvalid(m)) => {
                    assert!(m.contains(signe), "{m}")
                }
                autre => panic!("{numero} : {autre:?}"),
            }
        }
        for numero in [
            "2026-014",
            "RE-20250304002-Muster-Söhne-Lampe",
            "RE-20250304002-Muster-So\u{308}hne-Lampe",
            "Œuvre/2026_118",
        ] {
            assert_eq!(lire_le_numero(numero).unwrap(), propre(numero));
        }
    }

    #[test]
    fn le_montant_maximal_tient_dans_la_colonne() {
        assert_eq!(MONTANT_MAX, dec!(999999999999999.99));
    }
}
