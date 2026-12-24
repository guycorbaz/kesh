//! Story 66-1a (#1771, F6, D4, D8) — les données de la QR-facture **spécimen** jointe à
//! l'e-mail d'essai : construites **en mémoire**, sans pool ni `Company`.
//!
//! - **Le créancier est la société** (D8) : son en-tête (`EnteteSociete`) et son adresse de
//!   QR (`Address`) sont reçus, lus et contrôlés par le handler comme pour une facture.
//! - **Tout le reste est fictif et constant** : débiteur « Client Exemple Sàrl », deux lignes
//!   chiffrées à 8.1 %, le **QR-IBAN et la référence QRR d'exemple de SIX** — jamais l'IBAN
//!   ni le QR-IBAN de la société (`bank_accounts` n'est jamais lu).
//! - Les totaux sortent du pied, `kesh_core::accounting::pied` (sans arrondi aux 5 centimes,
//!   `rounding_amount = 0`), porté tel quel par le PDF (Story 85-6), les lignes de
//!   [`ligne_pdf`] : aucun calcul recopié. `{amount}` du courriel, le total imprimé et le montant de la QR sortent du
//!   **même** calcul ([`Specimen::total_ttc`]).

use chrono::NaiveDate;
use kesh_core::accounting::VatRounding;
use kesh_core::accounting::pied::{ArrondiPied, LignePied, pied};
use kesh_db::entities::LineType;
use kesh_qrbill::{Address, AddressType, Currency, InvoicePdfData, QrBillData, Reference};
use rust_decimal::Decimal;

use crate::routes::invoice_pdf_service::{EnteteSociete, ligne_pdf, numero_tva_imprime};

/// QR-IBAN d'exemple des documents de SIX (QR-facture 2.2) — aussi lu par le décodage
/// synthétique des tests (`qr_decode_synthetique.rs`).
pub(crate) const QR_IBAN_EXEMPLE: &str = "CH4431999123000889012";
/// Référence QRR d'exemple des documents de SIX, appariée au QR-IBAN d'exemple.
pub(crate) const REFERENCE_QRR_EXEMPLE: &str = "210000000003139471430009017";
/// Le nom de la pièce jointe de l'essai (ASCII, fixe).
pub const NOM_DE_LA_PIECE_JOINTE: &str = "kesh-specimen.pdf";
/// Longueur maximale du message non structuré de la QR (SIX 2.2, `USTRD`).
const USTRD_MAX: usize = 140;
/// Taux de TVA des lignes fictives : 8.10 %.
const TAUX: Decimal = Decimal::from_parts(810, 0, 0, false, 2);

/// Les libellés localisés du spécimen, résolus par le handler dans la langue de l'essai.
#[derive(Debug, Clone)]
pub(crate) struct TextesDuSpecimen {
    /// Le numéro du document (`email-test-specimen-number`).
    pub numero: String,
    /// La mention « ne pas payer » du message de la QR (`email-test-specimen-do-not-pay`).
    pub ne_pas_payer: String,
    /// Les libellés des deux lignes (`email-test-specimen-line-1`, `…-line-2`).
    pub ligne_1: String,
    /// Story 85-6 (AC-11) — le suffixe des numéros TVA suisses dans la langue de l'essai
    /// (clé `invoice-pdf-vat`), pour le N° TVA de la société.
    pub suffixe_tva: String,
    pub ligne_2: String,
}

/// Les données du spécimen, prêtes pour `kesh_qrbill::generate_specimen_qr_bill_pdf`.
#[derive(Debug, Clone)]
pub(crate) struct Specimen {
    pub qr: QrBillData,
    pub pdf: InvoicePdfData,
    /// Le total TTC, celui de la QR, du PDF et de `{amount}`.
    pub total_ttc: Decimal,
}

/// Le nom du débiteur fictif (aussi `{contactName}` du courriel).
pub(crate) const NOM_DU_DEBITEUR: &str = "Client Exemple Sàrl";

fn debiteur() -> Address {
    Address {
        address_type: AddressType::Structured,
        name: NOM_DU_DEBITEUR.to_string(),
        line1: "Chemin du Spécimen".to_string(),
        line2: "2".to_string(),
        postal_code: "2000".to_string(),
        town: "Neuchâtel".to_string(),
        country: "CH".to_string(),
    }
}

/// Construit le spécimen : l'en-tête et le créancier de la société, des constantes, les
/// libellés reçus ; `date` est la date du jour de Zurich, `echeance` celle de `{dueDate}`.
pub(crate) fn construire(
    entete: EnteteSociete,
    creancier: Address,
    textes: &TextesDuSpecimen,
    date: NaiveDate,
    echeance: NaiveDate,
) -> Specimen {
    // (description, quantité, prix unitaire)
    let lignes_fictives = [
        (
            textes.ligne_1.as_str(),
            Decimal::new(2, 0),
            Decimal::new(12000, 2),
        ),
        (
            textes.ligne_2.as_str(),
            Decimal::new(1, 0),
            Decimal::new(8550, 2),
        ),
    ];
    let lignes: Vec<_> = lignes_fictives
        .iter()
        .map(|(description, quantite, prix)| {
            ligne_pdf(
                description,
                LineType::Priced,
                *quantite,
                *prix,
                TAUX,
                (*quantite * *prix).round_dp(2),
            )
        })
        .collect();
    // Sans arrondi aux 5 centimes (L4-P8) : un seul calcul pour le courriel, le PDF et la QR.
    // Story 85-3 : le pied d'une pièce neuve (`POUR_UNE_PIECE_NEUVE`).
    let lignes_pied: Vec<LignePied> = lignes
        .iter()
        .map(|l| LignePied::net(l.line_total, l.vat_rate))
        .collect();
    // Lignes hors taxe seules, de montants positifs : ni branche TTC, ni répartition
    // incohérente (AC-4) — le pied ne peut pas refuser.
    let pied = pied(
        &lignes_pied,
        VatRounding::POUR_UNE_PIECE_NEUVE,
        ArrondiPied::Fige(Decimal::ZERO),
    )
    .expect("pied d'un spécimen hors taxe");
    let total_ttc = pied.total;
    let message = format!("{} - {}", textes.numero, textes.ne_pas_payer)
        .chars()
        .take(USTRD_MAX)
        .collect::<String>();
    let debiteur = debiteur();
    let qr = QrBillData {
        creditor_iban: QR_IBAN_EXEMPLE.to_string(),
        creditor: creancier,
        ultimate_debtor: Some(debiteur.clone()),
        amount: Some(total_ttc),
        currency: Currency::Chf,
        reference: Reference::Qrr(REFERENCE_QRR_EXEMPLE.to_string()),
        unstructured_message: Some(message),
        billing_information: None,
    };
    let pdf = InvoicePdfData {
        invoice_number: textes.numero.clone(),
        invoice_date: date,
        due_date: Some(echeance),
        payment_terms: None,
        creditor_name: entete.name,
        creditor_address_lines: entete.address_lines,
        creditor_ide: entete.ide,
        creditor_phone: entete.phone,
        creditor_email: entete.email,
        creditor_website: entete.website,
        debtor_name: debiteur.name.clone(),
        debtor_address_lines: vec![
            format!("{} {}", debiteur.line1, debiteur.line2),
            format!("{} {}", debiteur.postal_code, debiteur.town),
        ],
        debtor_client_number: None,
        lines: lignes.clone(),
        // Story 85-6 — le pied du spécimen (sans arrondi) ; ses lignes fictives n'ont pas de
        // code, donc aucune mention ; le N° TVA de la société s'il est assujetti à la date.
        pied,
        mentions: Vec::new(),
        creditor_vat_number: entete
            .vat_number
            .as_deref()
            .map(|n| numero_tva_imprime(n, &textes.suffixe_tva)),
        debtor_vat_number: None,
        supply_country: None,
        currency: Currency::Chf,
        origin_reference: None,
        reminder: None,
        // Story fix-2218 — ses lignes fictives sont à 8,1 % (`TAUX`) : la règle
        // (`colonne_tva_imprimee`) garderait la colonne quel que soit le statut ; aucune
        // lecture de statut de plus.
        colonne_tva: true,
    };
    Specimen { qr, pdf, total_ttc }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn entete() -> EnteteSociete {
        EnteteSociete {
            name: "Démo SA".into(),
            address_lines: vec!["Rue du Lac 1".into(), "1000 Lausanne".into()],
            ide: Some("CHE-123.456.789".into()),
            phone: None,
            email: None,
            website: None,
            vat_number: None,
        }
    }

    fn creancier() -> Address {
        Address {
            address_type: AddressType::Structured,
            name: "Démo SA".into(),
            line1: "Rue du Lac".into(),
            line2: "1".into(),
            postal_code: "1000".into(),
            town: "Lausanne".into(),
            country: "CH".into(),
        }
    }

    fn textes() -> TextesDuSpecimen {
        TextesDuSpecimen {
            numero: "Spécimen".into(),
            ne_pas_payer: "ne pas payer".into(),
            ligne_1: "Prestation d'exemple".into(),
            ligne_2: "Fourniture d'exemple".into(),
            suffixe_tva: "TVA".into(),
        }
    }

    #[test]
    fn le_total_de_la_qr_est_celui_du_pdf_sans_arrondi_aux_5_centimes() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let s = construire(entete(), creancier(), &textes(), d, d);
        // 240.00 + 85.50 = 325.50 HT ; TVA 8.1 % par ligne : 19.44 + 6.93 = 26.37.
        assert_eq!(s.pdf.pied.net, dec!(325.50));
        assert_eq!(s.total_ttc, dec!(351.87));
        assert_eq!(s.qr.amount, Some(s.total_ttc));
        assert_eq!(s.pdf.pied.total, s.total_ttc);
        assert_eq!(s.pdf.pied.arrondi, Decimal::ZERO);
        // Story 85-6 : sans code, aucune mention ; sans inscription, aucun N° TVA.
        assert!(s.pdf.mentions.is_empty());
        assert_eq!(s.pdf.creditor_vat_number, None);
    }

    /// Story 85-6 (AC-11) — le spécimen d'une société assujettie à sa date porte son N° TVA
    /// mis en forme, suffixe de la langue de l'essai compris.
    #[test]
    fn le_specimen_porte_le_numero_tva_de_la_societe() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let entete = EnteteSociete {
            vat_number: Some("CHE109322551".into()),
            ..entete()
        };
        let s = construire(entete, creancier(), &textes(), d, d);
        assert_eq!(
            s.pdf.creditor_vat_number.as_deref(),
            Some("CHE-109.322.551 TVA")
        );
    }

    #[test]
    fn la_qr_porte_les_exemples_de_six_et_la_mention_ne_pas_payer() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let s = construire(entete(), creancier(), &textes(), d, d);
        assert_eq!(s.qr.creditor_iban, QR_IBAN_EXEMPLE);
        assert_eq!(
            s.qr.reference,
            Reference::Qrr(REFERENCE_QRR_EXEMPLE.to_string())
        );
        assert_eq!(
            s.qr.unstructured_message.as_deref(),
            Some("Spécimen - ne pas payer")
        );
        // Les données passent les contrôles SIX (charset compris).
        kesh_qrbill::validate(&s.qr).expect("spécimen valide");
    }

    /// AC7 (d) — la charge utile SPC du spécimen porte le QR-IBAN et la référence QRR
    /// d'exemple de SIX, et le message « spécimen / ne pas payer ».
    #[test]
    fn la_charge_utile_spc_porte_les_exemples_et_le_message() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
        let s = construire(entete(), creancier(), &textes(), d, d);
        let charge = kesh_qrbill::build_payload(&s.qr).expect("charge utile");
        assert!(charge.starts_with("SPC"), "{charge}");
        for attendu in [
            QR_IBAN_EXEMPLE,
            REFERENCE_QRR_EXEMPLE,
            "Spécimen - ne pas payer",
            "351.87",
        ] {
            assert!(charge.contains(attendu), "« {attendu} » absent : {charge}");
        }
    }
}
