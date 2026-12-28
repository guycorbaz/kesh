//! Générateur `pain.001.001.09` (CustomerCreditTransferInitiation) — Story 12.3.
//!
//! Variante Swiss Payment Standards (SIX). Génère un ordre de virement groupé :
//! un seul `PmtInf` (même débiteur + même date d'exécution) contenant N
//! `CdtTrfTxInf`. Types de paiement supportés (DC2) :
//! - **Type 1** (IBAN domestique CH/LI) → `RmtInf/Ustrd` (référence libre) ;
//! - **Type 3** (QR-IBAN) → `RmtInf/Strd/CdtrRefInf` avec référence QRR.
//!
//! Pur (zéro I/O) : les coordonnées (IBAN/QR-IBAN/QRR) sont supposées déjà
//! validées par l'appelant (`kesh-db`). Le débiteur s'identifie par l'IID de sa banque
//! (`DbtrAgt/FinInstnId/ClrSysMmbId`, [`debtor_agent_iid`], Story 101-1). Écriture via `quick_xml::Writer`
//! (échappement XML automatique). Ordre des éléments conforme au schéma XSD.

use chrono::{NaiveDate, NaiveDateTime};
use quick_xml::Writer;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use rust_decimal::{Decimal, RoundingStrategy};
use std::io::Cursor;
use thiserror::Error;
use unicode_normalization::UnicodeNormalization;

/// Namespace XSD de `pain.001.001.09` (le suffixe « ch.03 » est une version des
/// guidelines SIX, pas un namespace distinct).
pub const PAIN001_NS: &str = "urn:iso:std:iso:20022:tech:xsd:pain.001.001.09";

/// Devise unique supportée (v0.4).
const CCY: &str = "CHF";

/// Longueurs maximales ISO 20022 (au-delà → erreur, refus XSD).
const MAX_ID: usize = 35; // MsgId, PmtInfId, EndToEndId
const MAX_NAME: usize = 70; // Dbtr/Nm, Cdtr/Nm, InitgPty/Nm
const MAX_USTRD: usize = 140; // RmtInf/Ustrd

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PaymentError {
    #[error("le lot de paiement ne contient aucune transaction")]
    EmptyBatch,
    #[error("champ '{field}' trop long ({len} > {max})")]
    TooLong {
        field: &'static str,
        len: usize,
        max: usize,
    },
    #[error("erreur d'écriture XML : {0}")]
    Xml(String),
    /// Le compte débité n'a pas d'IBAN suisse ou liechtensteinois lisible (Story 101-1).
    #[error("le compte débité n'a pas d'IBAN suisse ou liechtensteinois")]
    DebtorIbanNotSwiss,
    /// Le compte débité est un QR-IBAN : un identifiant de QR-facture, non un compte
    /// que le guide SIX admet comme `DbtrAcct` (« Darf keine QR-IBAN sein »).
    #[error("le compte débité est un QR-IBAN")]
    DebtorIbanIsQrIban,
}

/// Compte créancier : IBAN classique (type 1) ou QR-IBAN (type 3).
#[derive(Debug, Clone)]
pub enum CreditorAccount {
    Iban(String),
    QrIban(String),
}

/// Référence de paiement associée à la transaction.
#[derive(Debug, Clone)]
pub enum PaymentReference {
    /// Référence QR (QRR, 27 chiffres) — émise en `RmtInf/Strd/CdtrRefInf`.
    Qrr(String),
    /// Référence libre — émise en `RmtInf/Ustrd`. Vide → pas de `RmtInf`.
    Unstructured(String),
}

/// Une transaction de crédit (un virement vers un créancier).
#[derive(Debug, Clone)]
pub struct Pain001Tx {
    pub end_to_end_id: String,
    pub amount: Decimal,
    pub creditor_name: String,
    pub creditor_account: CreditorAccount,
    pub reference: PaymentReference,
}

/// Lot pain.001 : en-tête + transactions.
#[derive(Debug, Clone)]
pub struct Pain001Batch {
    pub msg_id: String,
    pub payment_info_id: String,
    pub creation_dt: NaiveDateTime,
    pub initiating_party: String,
    pub debtor_name: String,
    pub debtor_iban: String,
    pub requested_execution_date: NaiveDate,
    pub transactions: Vec<Pain001Tx>,
}

type W = Writer<Cursor<Vec<u8>>>;

fn xml_err(e: impl std::fmt::Display) -> PaymentError {
    PaymentError::Xml(e.to_string())
}

fn check_len(field: &'static str, s: &str, max: usize) -> Result<(), PaymentError> {
    if s.chars().count() > max {
        return Err(PaymentError::TooLong {
            field,
            len: s.chars().count(),
            max,
        });
    }
    Ok(())
}

/// Un texte libre (nom, communication) tel que le fichier l'écrit : le schéma de SIX
/// (`SPSText`) n'admet que le latin de base, Latin-1, le latin étendu A et « €ȘșȚț », et la
/// banque peut rejeter le lot entier pour un autre signe.
///
/// Les signes typographiques deviennent leur signe ordinaire, un blanc hors du jeu une
/// espace, les contrôles et les invisibles disparaissent ; puis les accents se composent
/// (NFC) et les blancs de bord se rognent. Rien n'allonge le texte (en alphabet latin) :
/// « … » donne **un** point. Un caractère sans équivalent (grec, cyrillique, emoji…) reste
/// tel quel, et le fichier n'est alors pas conforme (limite écrite au manuel).
///
/// La QR-facture a sa propre table, `texte_code` (`kesh-qrbill/src/texte.rs`), voisine mais
/// différente (elle refuse « … » et les guillemets bas) ; cette crate n'a aucune dépendance
/// interne.
fn texte_du_fichier(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '\u{2018}'..='\u{201B}' | '\u{2032}' | '\u{2039}' | '\u{203A}' => Some('\''),
            '\u{201C}'..='\u{201F}' | '\u{2033}' => Some('"'),
            '\u{2010}'..='\u{2015}' | '\u{2212}' => Some('-'),
            '\u{2026}' => Some('.'),
            '\u{00A0}' => Some(c),
            c if c.is_whitespace() => Some(' '),
            c if c.is_control() => None,
            '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{17B4}'
            | '\u{17B5}'
            | '\u{180B}'..='\u{180F}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}' => None,
            c => Some(c),
        })
        .nfc()
        .collect::<String>()
        .trim()
        .to_string()
}

/// Le lot dont les quatre textes libres sont ceux du fichier ([`texte_du_fichier`]) :
/// longueurs jugées et texte écrit sont ainsi les mêmes. Identifiants, IBAN et référence
/// QRR ne changent pas.
fn lot_du_fichier(batch: &Pain001Batch) -> Pain001Batch {
    let mut lot = batch.clone();
    lot.initiating_party = texte_du_fichier(&lot.initiating_party);
    lot.debtor_name = texte_du_fichier(&lot.debtor_name);
    for tx in &mut lot.transactions {
        tx.creditor_name = texte_du_fichier(&tx.creditor_name);
        if let PaymentReference::Unstructured(r) = &mut tx.reference {
            *r = texte_du_fichier(r);
        }
    }
    lot
}

/// Un nom trop long pour le fichier : sa longueur **dans le fichier** et la limite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartyNameTooLong {
    pub len: usize,
    pub max: usize,
}

/// Le nom d'un fournisseur ou de la société tient-il dans le fichier (70 caractères) ?
///
/// **La seule règle** (#2297), celle du fichier : le nom se juge tel qu'il s'écrira
/// ([`texte_du_fichier`]), par points de code. `generate_pain001` juge le même texte ;
/// `create_batch` et `download_pain001` de `kesh-db` l'appellent pour nommer le
/// fournisseur au lieu d'échouer.
pub fn check_party_name(nom: &str) -> Result<(), PartyNameTooLong> {
    let len = texte_du_fichier(nom).chars().count();
    if len > MAX_NAME {
        return Err(PartyNameTooLong { len, max: MAX_NAME });
    }
    Ok(())
}

/// Élément feuille `<name>text</name>` (texte échappé automatiquement).
fn leaf(w: &mut W, name: &str, text: &str) -> Result<(), PaymentError> {
    w.write_event(Event::Start(BytesStart::new(name)))
        .map_err(xml_err)?;
    w.write_event(Event::Text(BytesText::new(text)))
        .map_err(xml_err)?;
    w.write_event(Event::End(BytesEnd::new(name)))
        .map_err(xml_err)?;
    Ok(())
}

fn open(w: &mut W, name: &str) -> Result<(), PaymentError> {
    w.write_event(Event::Start(BytesStart::new(name)))
        .map_err(xml_err)
}

fn close(w: &mut W, name: &str) -> Result<(), PaymentError> {
    w.write_event(Event::End(BytesEnd::new(name)))
        .map_err(xml_err)
}

/// Le montant qu'un ordre de paiement porte : arrondi au centime, le demi-centime
/// **loin de zéro** (`10.005` → `10.01`, `10.025` → `10.03`), un résultat nul rendu
/// sans signe (`-0.004` → `0`). C'est la règle de l'écran de Kesh
/// (`kesh_core::types::round_for_display`), réécrite ici parce que `kesh-payment` n'a
/// aucune dépendance interne ; un test de `kesh-db` prouve la parité des deux.
///
/// À ne pas confondre avec `Decimal::round_dp(2)`, qui arrondit **au pair**
/// (`10.005` → `10.00`, #1441).
pub fn instructed_amount(amount: Decimal) -> Decimal {
    let r = amount.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    if r.is_zero() { Decimal::ZERO } else { r }
}

/// Écrit un montant **déjà arrondi** par [`instructed_amount`] : deux décimales, point
/// décimal, sans séparateur de milliers. La précision ne fait que compléter par des
/// zéros (`500.5` → `500.50`) ; sur une valeur brute, elle couperait les chiffres.
fn amt(d: Decimal) -> String {
    format!("{:.2}", d)
}

/// Code du système de clearing suisse (`ClrSysId/Cd`) : le seul que le guide SIX (SPS 2026
/// v2.3, § DbtrAgt, p. 49) admette en Suisse.
const CLEARING_SYSTEM_CODE: &str = "CHBCC";

/// L'identifiant de la banque (IID, numéro de clearing) d'un compte débité : les
/// positions 5 à 9 de son IBAN, zéros de tête conservés (`CH93 0076 2…` → `00762`).
///
/// **La seule règle** : `generate_pain001` (pour écrire `DbtrAgt`) et `create_batch` de
/// `kesh-db` (pour refuser le lot) l'appellent toutes deux ; rien ne la recopie. Elle ne
/// contrôle pas la clé de l'IBAN (l'appelant l'a validé), seulement ce qu'il faut pour
/// lire l'IID sans paniquer : pays `CH` ou `LI`, 21 caractères ASCII, cinq chiffres.
///
/// - `DebtorIbanNotSwiss` : pays autre, IBAN vide, court ou non ASCII ;
/// - `DebtorIbanIsQrIban` : IID de 30000 à 31999 (plage des QR-IID), qui nomme un
///   identifiant de QR-facture et non une banque du clearing. La parité avec
///   `kesh_core::types::QrIban` est prouvée par un test de `kesh-db` (`kesh-payment`
///   n'a aucune dépendance interne).
///
/// Remplace la décision DC3 de la Story 12-3 (`Othr/Id = NOTPROVIDED`, refusé par le XSD).
pub fn debtor_agent_iid(iban: &str) -> Result<&str, PaymentError> {
    if !(iban.starts_with("CH") || iban.starts_with("LI")) || iban.len() != 21 || !iban.is_ascii() {
        return Err(PaymentError::DebtorIbanNotSwiss);
    }
    let iid = iban.get(4..9).ok_or(PaymentError::DebtorIbanNotSwiss)?;
    if !iid.bytes().all(|b| b.is_ascii_digit()) {
        return Err(PaymentError::DebtorIbanNotSwiss);
    }
    // Cinq chiffres ASCII : la conversion ne peut pas échouer.
    let n: u32 = iid.parse().map_err(|_| PaymentError::DebtorIbanNotSwiss)?;
    if (30000..=31999).contains(&n) {
        return Err(PaymentError::DebtorIbanIsQrIban);
    }
    Ok(iid)
}

/// Génère le XML `pain.001.001.09` d'un lot. Le résultat commence par la
/// déclaration `<?xml version="1.0" encoding="UTF-8"?>`. Les noms et la communication
/// s'y écrivent en signes ordinaires, avant le contrôle des longueurs.
pub fn generate_pain001(batch: &Pain001Batch) -> Result<String, PaymentError> {
    let batch = &lot_du_fichier(batch);
    if batch.transactions.is_empty() {
        return Err(PaymentError::EmptyBatch);
    }
    check_len("MsgId", &batch.msg_id, MAX_ID)?;
    check_len("PmtInfId", &batch.payment_info_id, MAX_ID)?;
    check_len("InitgPty", &batch.initiating_party, MAX_NAME)?;
    check_len("Dbtr/Nm", &batch.debtor_name, MAX_NAME)?;
    for tx in &batch.transactions {
        check_len("EndToEndId", &tx.end_to_end_id, MAX_ID)?;
        check_len("Cdtr/Nm", &tx.creditor_name, MAX_NAME)?;
        if let PaymentReference::Unstructured(r) = &tx.reference {
            check_len("RmtInf/Ustrd", r, MAX_USTRD)?;
        }
    }

    // Chaque montant est arrondi une seule fois (#1441) ; c'est cette valeur que
    // `write_tx` écrit et que `CtrlSum` somme (#822) : `Σ InstdAmt = CtrlSum` tient par
    // construction. NbOfTxs + CtrlSum : mêmes valeurs au GrpHdr et au PmtInf (DC5).
    let instructed: Vec<Decimal> = batch
        .transactions
        .iter()
        .map(|t| instructed_amount(t.amount))
        .collect();
    let nb_of_txs = instructed.len();
    let ctrl_sum: Decimal = instructed.iter().sum();
    let nb = nb_of_txs.to_string();
    let cs = amt(ctrl_sum);

    let mut w: W = Writer::new(Cursor::new(Vec::new()));
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))
        .map_err(xml_err)?;

    let mut doc = BytesStart::new("Document");
    doc.push_attribute(("xmlns", PAIN001_NS));
    w.write_event(Event::Start(doc)).map_err(xml_err)?;
    open(&mut w, "CstmrCdtTrfInitn")?;

    // --- GrpHdr (ordre XSD : MsgId, CreDtTm, NbOfTxs, CtrlSum, InitgPty) ---
    open(&mut w, "GrpHdr")?;
    leaf(&mut w, "MsgId", &batch.msg_id)?;
    leaf(
        &mut w,
        "CreDtTm",
        &batch.creation_dt.format("%Y-%m-%dT%H:%M:%S").to_string(),
    )?;
    leaf(&mut w, "NbOfTxs", &nb)?;
    leaf(&mut w, "CtrlSum", &cs)?;
    open(&mut w, "InitgPty")?;
    leaf(&mut w, "Nm", &batch.initiating_party)?;
    close(&mut w, "InitgPty")?;
    close(&mut w, "GrpHdr")?;

    // --- PmtInf (un seul, DC5) ---
    open(&mut w, "PmtInf")?;
    leaf(&mut w, "PmtInfId", &batch.payment_info_id)?;
    leaf(&mut w, "PmtMtd", "TRF")?;
    leaf(&mut w, "NbOfTxs", &nb)?;
    leaf(&mut w, "CtrlSum", &cs)?;
    open(&mut w, "ReqdExctnDt")?;
    leaf(
        &mut w,
        "Dt",
        &batch
            .requested_execution_date
            .format("%Y-%m-%d")
            .to_string(),
    )?;
    close(&mut w, "ReqdExctnDt")?;
    // Dbtr
    open(&mut w, "Dbtr")?;
    leaf(&mut w, "Nm", &batch.debtor_name)?;
    close(&mut w, "Dbtr")?;
    // DbtrAcct/Id/IBAN
    open(&mut w, "DbtrAcct")?;
    open(&mut w, "Id")?;
    leaf(&mut w, "IBAN", &batch.debtor_iban)?;
    close(&mut w, "Id")?;
    close(&mut w, "DbtrAcct")?;
    // DbtrAgt/FinInstnId : l'IID de la banque (Story 101-1, #1843 ; remplace DC3).
    // Le générateur ne refuse jamais (le refus est celui de `create_batch`) : un IBAN
    // que le téléchargement d'un lot déjà créé peut rencontrer (devenu étranger ou à
    // QR-IBAN depuis) garde l'ancienne identification `Othr/Id = NOTPROVIDED`, jamais un
    // IID tiré d'un tel IBAN.
    open(&mut w, "DbtrAgt")?;
    open(&mut w, "FinInstnId")?;
    match debtor_agent_iid(&batch.debtor_iban) {
        Ok(iid) => {
            open(&mut w, "ClrSysMmbId")?;
            open(&mut w, "ClrSysId")?;
            leaf(&mut w, "Cd", CLEARING_SYSTEM_CODE)?;
            close(&mut w, "ClrSysId")?;
            leaf(&mut w, "MmbId", iid)?;
            close(&mut w, "ClrSysMmbId")?;
        }
        Err(_) => {
            open(&mut w, "Othr")?;
            leaf(&mut w, "Id", "NOTPROVIDED")?;
            close(&mut w, "Othr")?;
        }
    }
    close(&mut w, "FinInstnId")?;
    close(&mut w, "DbtrAgt")?;
    leaf(&mut w, "ChrgBr", "SLEV")?;

    for (tx, amount) in batch.transactions.iter().zip(&instructed) {
        write_tx(&mut w, tx, *amount)?;
    }

    close(&mut w, "PmtInf")?;
    close(&mut w, "CstmrCdtTrfInitn")?;
    w.write_event(Event::End(BytesEnd::new("Document")))
        .map_err(xml_err)?;

    let bytes = w.into_inner().into_inner();
    String::from_utf8(bytes).map_err(xml_err)
}

/// Écrit un `CdtTrfTxInf` (ordre XSD : PmtId, Amt, Cdtr, CdtrAcct, RmtInf).
/// `amount` est le montant de `tx` **déjà arrondi** par [`instructed_amount`], celui
/// que `CtrlSum` somme.
fn write_tx(w: &mut W, tx: &Pain001Tx, amount: Decimal) -> Result<(), PaymentError> {
    open(w, "CdtTrfTxInf")?;
    // PmtId/EndToEndId
    open(w, "PmtId")?;
    leaf(w, "EndToEndId", &tx.end_to_end_id)?;
    close(w, "PmtId")?;
    // Amt/InstdAmt Ccy="CHF"
    open(w, "Amt")?;
    let mut instd = BytesStart::new("InstdAmt");
    instd.push_attribute(("Ccy", CCY));
    w.write_event(Event::Start(instd)).map_err(xml_err)?;
    w.write_event(Event::Text(BytesText::new(&amt(amount))))
        .map_err(xml_err)?;
    w.write_event(Event::End(BytesEnd::new("InstdAmt")))
        .map_err(xml_err)?;
    close(w, "Amt")?;
    // Cdtr/Nm
    open(w, "Cdtr")?;
    leaf(w, "Nm", &tx.creditor_name)?;
    close(w, "Cdtr")?;
    // CdtrAcct/Id/IBAN (IBAN ou QR-IBAN, même balise IBAN)
    open(w, "CdtrAcct")?;
    open(w, "Id")?;
    let iban = match &tx.creditor_account {
        CreditorAccount::Iban(s) | CreditorAccount::QrIban(s) => s,
    };
    leaf(w, "IBAN", iban)?;
    close(w, "Id")?;
    close(w, "CdtrAcct")?;
    // RmtInf : Strd/CdtrRefInf (QRR) ou Ustrd (libre non vide)
    match &tx.reference {
        PaymentReference::Qrr(qrr) => {
            open(w, "RmtInf")?;
            open(w, "Strd")?;
            open(w, "CdtrRefInf")?;
            open(w, "Tp")?;
            open(w, "CdOrPrtry")?;
            leaf(w, "Prtry", "QRR")?;
            close(w, "CdOrPrtry")?;
            close(w, "Tp")?;
            leaf(w, "Ref", qrr)?;
            close(w, "CdtrRefInf")?;
            close(w, "Strd")?;
            close(w, "RmtInf")?;
        }
        PaymentReference::Unstructured(r) if !r.trim().is_empty() => {
            open(w, "RmtInf")?;
            leaf(w, "Ustrd", r)?;
            close(w, "RmtInf")?;
        }
        PaymentReference::Unstructured(_) => {} // pas de RmtInf si vide
    }
    close(w, "CdtTrfTxInf")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn sample_batch(txs: Vec<Pain001Tx>) -> Pain001Batch {
        Pain001Batch {
            msg_id: "MSG-001".into(),
            payment_info_id: "PMT-001".into(),
            creation_dt: NaiveDate::from_ymd_opt(2026, 6, 28)
                .unwrap()
                .and_hms_opt(10, 30, 0)
                .unwrap(),
            initiating_party: "Ma PME SA".into(),
            debtor_name: "Ma PME SA".into(),
            debtor_iban: "CH9300762011623852957".into(),
            requested_execution_date: NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
            transactions: txs,
        }
    }

    fn tx_iban() -> Pain001Tx {
        Pain001Tx {
            end_to_end_id: "PAY-00000001-00000042".into(),
            amount: dec!(1081.00),
            creditor_name: "Fournisseur A".into(),
            creditor_account: CreditorAccount::Iban("CH9300762011623852957".into()),
            reference: PaymentReference::Unstructured("Facture 2026-042".into()),
        }
    }

    fn tx_qr() -> Pain001Tx {
        Pain001Tx {
            end_to_end_id: "PAY-00000001-00000043".into(),
            amount: dec!(500.50),
            creditor_name: "Fournisseur B".into(),
            creditor_account: CreditorAccount::QrIban("CH4431999123000889012".into()),
            reference: PaymentReference::Qrr("210000000003139471430009017".into()),
        }
    }

    #[test]
    fn empty_batch_rejected() {
        let b = sample_batch(vec![]);
        assert_eq!(generate_pain001(&b).unwrap_err(), PaymentError::EmptyBatch);
    }

    #[test]
    fn declares_xml_and_namespace() {
        let xml = generate_pain001(&sample_batch(vec![tx_iban()])).unwrap();
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(xml.contains(&format!("xmlns=\"{PAIN001_NS}\"")));
        assert!(xml.contains("<PmtMtd>TRF</PmtMtd>"));
        assert!(xml.contains("<ChrgBr>SLEV</ChrgBr>"));
    }

    // --- Story 101-1 (#1843) : DbtrAgt par l'IID de la banque ---

    #[test]
    fn dbtr_agt_porte_l_iid_de_l_iban() {
        let xml = generate_pain001(&sample_batch(vec![tx_iban()])).unwrap();
        // Les deux valeurs que le XSD ne protège pas (textes libres), chaînes littérales.
        assert!(xml.contains("<Cd>CHBCC</Cd>"));
        assert!(xml.contains("<MmbId>00762</MmbId>"));
        assert!(xml.contains(
            "<DbtrAgt><FinInstnId><ClrSysMmbId><ClrSysId><Cd>CHBCC</Cd></ClrSysId><MmbId>00762</MmbId></ClrSysMmbId></FinInstnId></DbtrAgt>"
        ));
        assert!(!xml.contains("<Othr>"));
    }

    #[test]
    fn iban_li_donne_son_iid() {
        let mut b = sample_batch(vec![tx_iban()]);
        b.debtor_iban = "LI21088100002324013AA".into();
        let xml = generate_pain001(&b).unwrap();
        assert!(xml.contains("<MmbId>08810</MmbId>"));
        assert_eq!(debtor_agent_iid("LI21088100002324013AA"), Ok("08810"));
    }

    #[test]
    fn un_qr_iban_est_refuse() {
        // 29999 et 32000 admis ; 30000 et 31999 refusés (bornes de la plage des QR-IID).
        assert_eq!(debtor_agent_iid("CH0029999000000000000"), Ok("29999"));
        assert_eq!(
            debtor_agent_iid("CH0030000000000000000"),
            Err(PaymentError::DebtorIbanIsQrIban)
        );
        assert_eq!(
            debtor_agent_iid("CH0031999000000000000"),
            Err(PaymentError::DebtorIbanIsQrIban)
        );
        assert_eq!(debtor_agent_iid("CH0032000000000000000"), Ok("32000"));
    }

    #[test]
    fn un_iban_etranger_est_refuse() {
        assert_eq!(
            debtor_agent_iid("DE89370400440532013000"),
            Err(PaymentError::DebtorIbanNotSwiss)
        );
        assert_eq!(
            debtor_agent_iid("FR1420041010050500013M02606"),
            Err(PaymentError::DebtorIbanNotSwiss)
        );
    }

    #[test]
    fn un_iban_vide_ou_trop_court_est_refuse() {
        for iban in [
            "",
            "CH",
            "CH93",
            "CH9300762",
            "CH930076201162385295",
            "LI",
            "é",
        ] {
            assert_eq!(
                debtor_agent_iid(iban),
                Err(PaymentError::DebtorIbanNotSwiss),
                "{iban:?}"
            );
        }
        // non ASCII sur 21 octets, ou positions 5 à 9 non numériques
        assert_eq!(
            debtor_agent_iid("CH93é0762011623852957"),
            Err(PaymentError::DebtorIbanNotSwiss)
        );
        assert_eq!(
            debtor_agent_iid("CH93ABCDE11623852957"),
            Err(PaymentError::DebtorIbanNotSwiss)
        );
    }

    #[test]
    fn un_iban_etranger_garde_l_ancienne_identification() {
        // D3 : le générateur ne refuse pas (téléchargement d'un lot déjà créé).
        for iban in ["DE89370400440532013000", "CH4431999123000889012"] {
            let mut b = sample_batch(vec![tx_iban()]);
            b.debtor_iban = iban.into();
            let xml = generate_pain001(&b).unwrap();
            assert!(xml.contains("<Othr><Id>NOTPROVIDED</Id></Othr>"), "{iban}");
            assert!(!xml.contains("<ClrSysMmbId>"), "{iban}");
        }
    }

    #[test]
    fn aucun_notprovided_dans_le_fichier() {
        // Débiteur CH ordinaire (sample_batch) : plus aucun NOTPROVIDED.
        let xml = generate_pain001(&sample_batch(vec![tx_iban(), tx_qr()])).unwrap();
        assert!(!xml.contains("NOTPROVIDED"));
    }

    #[test]
    fn nb_and_ctrlsum_consistent_grphdr_and_pmtinf() {
        let xml = generate_pain001(&sample_batch(vec![tx_iban(), tx_qr()])).unwrap();
        // 2 transactions, somme 1081.00 + 500.50 = 1581.50, présent 2× (GrpHdr + PmtInf).
        assert_eq!(xml.matches("<NbOfTxs>2</NbOfTxs>").count(), 2);
        assert_eq!(xml.matches("<CtrlSum>1581.50</CtrlSum>").count(), 2);
    }

    #[test]
    fn qr_iban_emits_structured_qrr() {
        let xml = generate_pain001(&sample_batch(vec![tx_qr()])).unwrap();
        assert!(xml.contains("<Strd><CdtrRefInf><Tp><CdOrPrtry><Prtry>QRR</Prtry>"));
        assert!(xml.contains("<Ref>210000000003139471430009017</Ref>"));
        assert!(!xml.contains("<Ustrd>"));
    }

    #[test]
    fn iban_emits_unstructured() {
        let xml = generate_pain001(&sample_batch(vec![tx_iban()])).unwrap();
        assert!(xml.contains("<Ustrd>Facture 2026-042</Ustrd>"));
        assert!(!xml.contains("<Strd>"));
        assert!(xml.contains("<InstdAmt Ccy=\"CHF\">1081.00</InstdAmt>"));
    }

    #[test]
    fn escapes_special_characters() {
        let mut tx = tx_iban();
        tx.creditor_name = "Müller & Co <SA>".into();
        let xml = generate_pain001(&sample_batch(vec![tx])).unwrap();
        assert!(xml.contains("Müller &amp; Co &lt;SA&gt;"));
        assert!(!xml.contains("& Co")); // le & nu ne doit pas subsister
    }

    /// Les textes écrits pour `texte`, posé aux quatre textes libres du lot : `InitgPty`,
    /// `Dbtr`, `Cdtr`, et la communication (`None` sans `RmtInf`).
    fn textes_ecrits(texte: &str) -> (Vec<String>, Option<String>) {
        let mut tx = tx_iban();
        tx.creditor_name = texte.into();
        tx.reference = PaymentReference::Unstructured(texte.into());
        let mut b = sample_batch(vec![tx]);
        b.initiating_party = texte.into();
        b.debtor_name = texte.into();
        let xml = generate_pain001(&b).unwrap();
        let entre = |balise: &str| -> Vec<String> {
            xml.split(&format!("<{balise}>"))
                .skip(1)
                .map(|s| s.split("</").next().unwrap().to_string())
                .collect()
        };
        (entre("Nm"), entre("Ustrd").pop())
    }

    #[test]
    fn signes_typographiques_ecrits_en_signes_ordinaires() {
        for (saisi, ecrit) in [
            ("L\u{2019}Atelier", "L&apos;Atelier"),
            (
                "\u{2018}a\u{201A}\u{201B}\u{2032}\u{2039}b\u{203A}",
                "&apos;a&apos;&apos;&apos;&apos;b&apos;",
            ),
            (
                "\u{201C}a\u{201D}\u{201E}\u{201F}\u{2033}",
                "&quot;a&quot;&quot;&quot;&quot;",
            ),
            (
                "a\u{2010}\u{2011}\u{2012}\u{2013}\u{2014}\u{2015}\u{2212}b",
                "a-------b",
            ),
            ("Cie\u{2026}", "Cie."),
            ("a\tb\nc\u{202F}d\u{2009}e\u{3000}f", "a b c d e f"),
            (
                "a\u{7F}\u{AD}\u{200B}\u{200E}\u{2066}\u{FE0F}\u{FEFF}b",
                "ab",
            ),
            ("Rene\u{301}", "Ren\u{E9}"),
            ("e\u{200D}\u{301}", "\u{E9}"),
            ("\u{AD} x \t", "x"),
            // Ce que le schéma admet, ou que Kesh ne sait pas remplacer, reste.
            ("a\u{A0}b Œ Č ș €", "a\u{A0}b Œ Č ș €"),
            ("Αθήνα ™", "Αθήνα ™"),
        ] {
            let (noms, communication) = textes_ecrits(saisi);
            assert_eq!(noms, [ecrit, ecrit, ecrit], "{saisi:?}");
            assert_eq!(communication.as_deref(), Some(ecrit), "{saisi:?}");
        }
    }

    /// La longueur se juge sur le texte écrit, jamais plus long que le texte enregistré :
    /// 69 lettres et « … » font 70 caractères, un seul point ; un invisible ne compte pas.
    #[test]
    fn la_longueur_se_juge_sur_le_texte_ecrit() {
        let (noms, _) = textes_ecrits(&format!("{}\u{2026}", "x".repeat(69)));
        assert_eq!(noms[0], format!("{}.", "x".repeat(69)));
        let (noms, _) = textes_ecrits(&format!("{}\u{AD}", "x".repeat(70)));
        assert_eq!(noms[0], "x".repeat(70));
    }

    #[test]
    fn une_communication_d_invisibles_n_ecrit_pas_de_rmtinf() {
        let mut tx = tx_iban();
        tx.reference = PaymentReference::Unstructured("\u{AD}\u{200B} ".into());
        let xml = generate_pain001(&sample_batch(vec![tx])).unwrap();
        assert!(!xml.contains("<RmtInf>"), "{xml}");
    }

    #[test]
    fn name_too_long_rejected() {
        let mut b = sample_batch(vec![tx_iban()]);
        b.debtor_name = "X".repeat(71);
        assert!(matches!(
            generate_pain001(&b).unwrap_err(),
            PaymentError::TooLong {
                field: "Dbtr/Nm",
                ..
            }
        ));
    }

    /// #2297 : la règle publique est celle du fichier, sur le texte écrit.
    #[test]
    fn check_party_name_juge_le_texte_du_fichier() {
        for bon in ["x".repeat(70), "é".repeat(70), "e\u{301}".repeat(70)] {
            assert_eq!(check_party_name(&bon), Ok(()), "{bon}");
        }
        // Un invisible et des blancs de bord ne s'écrivent pas : ils ne comptent pas.
        assert_eq!(
            check_party_name(&format!(" \u{200B}{} ", "é".repeat(70))),
            Ok(())
        );
        for trop in ["x".repeat(71), "é".repeat(71)] {
            assert_eq!(
                check_party_name(&trop),
                Err(PartyNameTooLong { len: 71, max: 70 })
            );
        }
    }

    #[test]
    fn empty_unstructured_omits_rmtinf() {
        let mut tx = tx_iban();
        tx.reference = PaymentReference::Unstructured("  ".into());
        let xml = generate_pain001(&sample_batch(vec![tx])).unwrap();
        assert!(!xml.contains("<RmtInf>"));
    }

    // --- Story 75-1 (#1441, #822) : arrondi au centime et `CtrlSum` ---

    /// Les textes de chaque élément `<balise …>texte</balise>` du XML, dans l'ordre.
    /// Balayage de texte, **indépendant** de `generate_pain001` : il relit ce que le
    /// fichier écrit, sans passer par le calcul qui l'a produit.
    fn textes(xml: &str, balise: &str) -> Vec<String> {
        let fermeture = format!("</{balise}>");
        let ouverture = format!("<{balise}");
        let mut morceaux: Vec<&str> = xml.split(fermeture.as_str()).collect();
        morceaux.pop(); // après la dernière fermeture : aucun élément
        morceaux
            .into_iter()
            .map(|m| {
                let reste = &m[m.rfind(ouverture.as_str()).expect("ouverture")..];
                reste[reste.find('>').expect("fin de l'ouverture") + 1..].to_string()
            })
            .collect()
    }

    /// Une transaction IBAN au montant donné, de numéro `n`.
    fn tx_montant(n: usize, amount: Decimal) -> Pain001Tx {
        let mut tx = tx_iban();
        tx.end_to_end_id = format!("PAY-75-1-{n}");
        tx.amount = amount;
        tx
    }

    /// Le XML d'un lot de transactions aux montants donnés.
    fn lot(montants: &[Decimal]) -> String {
        let txs = montants
            .iter()
            .enumerate()
            .map(|(n, a)| tx_montant(n, *a))
            .collect();
        generate_pain001(&sample_batch(txs)).unwrap()
    }

    /// #1441 — chaque montant est arrondi au centime, le demi-centime **loin de zéro**
    /// (la règle de l'écran), jamais au pair ; jamais « -0.00 ». Un lot d'un montant :
    /// le `CtrlSum` porte la même valeur que l'`InstdAmt`.
    #[test]
    fn un_montant_au_demi_centime_est_arrondi_loin_de_zero() {
        let cas = [
            (dec!(10.005), "10.01"),
            (dec!(10.015), "10.02"),
            (dec!(10.025), "10.03"),
            (dec!(0.005), "0.01"),
            (dec!(1081.00), "1081.00"),
            (dec!(500.5), "500.50"),
            (dec!(9.994), "9.99"),
            (dec!(9.995), "10.00"),
            (dec!(0.004), "0.00"),
            (dec!(-0.004), "0.00"),
            (dec!(100.0050), "100.01"),
        ];
        for (montant, attendu) in cas {
            let xml = lot(&[montant]);
            assert_eq!(
                textes(&xml, "InstdAmt"),
                vec![attendu.to_string()],
                "InstdAmt de {montant}"
            );
            assert_eq!(
                textes(&xml, "CtrlSum"),
                vec![attendu.to_string(), attendu.to_string()],
                "CtrlSum d'un lot d'un montant {montant}"
            );
        }
    }

    /// #822 — le `CtrlSum` est la somme des montants **écrits**, non l'arrondi de la
    /// somme des montants bruts : trois `0.0050` font trois `0.01` et `0.03`, au
    /// `GrpHdr` et au `PmtInf`.
    #[test]
    fn le_ctrlsum_somme_les_montants_emis() {
        let xml = lot(&[dec!(0.0050), dec!(0.0050), dec!(0.0050)]);
        assert_eq!(
            textes(&xml, "CtrlSum"),
            vec!["0.03".to_string(), "0.03".to_string()],
            "CtrlSum du GrpHdr et du PmtInf"
        );
        assert_eq!(textes(&xml, "InstdAmt"), vec!["0.01".to_string(); 3]);
    }

    /// #822, AC 4 — relu dans le XML : `Σ InstdAmt = CtrlSum` (deux occurrences) et
    /// `NbOfTxs` = nombre d'`InstdAmt`, sur un lot qui mêle un montant entier, un
    /// demi-centime pair, un demi-centime impair et des demi-centimes à quatre décimales.
    #[test]
    fn somme_des_instdamt_relue_dans_le_xml_egale_ctrlsum() {
        let xml = lot(&[
            dec!(1081.00),
            dec!(10.005),
            dec!(10.015),
            dec!(0.0050),
            dec!(200.0050),
        ]);
        let instd: Vec<Decimal> = textes(&xml, "InstdAmt")
            .iter()
            .map(|t| t.parse().unwrap())
            .collect();
        let somme: Decimal = instd.iter().sum();
        let ctrl: Vec<Decimal> = textes(&xml, "CtrlSum")
            .iter()
            .map(|t| t.parse().unwrap())
            .collect();
        assert_eq!(ctrl.len(), 2, "CtrlSum au GrpHdr et au PmtInf");
        for c in &ctrl {
            assert_eq!(*c, somme, "CtrlSum contre Σ InstdAmt relue");
        }
        assert_eq!(
            textes(&xml, "NbOfTxs"),
            vec![instd.len().to_string(), instd.len().to_string()]
        );
        assert_eq!(textes(&xml, "CtrlSum")[0], "1301.05");
    }

    /// `instructed_amount` rend un zéro **sans signe** (`-0.004` → `0`), que `==` seul
    /// ne distinguerait pas de `-0`.
    #[test]
    fn instructed_amount_rend_un_zero_sans_signe() {
        for x in [dec!(-0.004), dec!(0.004), dec!(-0.0049)] {
            let r = instructed_amount(x);
            assert!(!r.is_sign_negative(), "{x}");
            assert_eq!(r.to_string(), "0", "{x}");
        }
        assert_eq!(instructed_amount(dec!(-10.005)).to_string(), "-10.01");
    }

    /// Le plafond d'un lot : 500 lignes à `0.0050` font 500 `InstdAmt` `0.01` et un
    /// `CtrlSum` de `5.00`.
    #[test]
    fn un_lot_de_500_lignes_au_demi_centime() {
        let xml = lot(&[dec!(0.0050); 500]);
        let instd = textes(&xml, "InstdAmt");
        assert_eq!(instd.len(), 500);
        assert!(instd.iter().all(|t| t == "0.01"));
        assert_eq!(
            textes(&xml, "CtrlSum"),
            vec!["5.00".to_string(), "5.00".to_string()]
        );
    }
}

#[cfg(test)]
mod golden {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn golden_file_matches() {
        let batch = Pain001Batch {
            msg_id: "MSG-2026-0001".into(),
            payment_info_id: "PMT-2026-0001".into(),
            creation_dt: chrono::NaiveDate::from_ymd_opt(2026, 7, 1)
                .unwrap()
                .and_hms_opt(9, 0, 0)
                .unwrap(),
            initiating_party: "Demo PME SA".into(),
            debtor_name: "Demo PME SA".into(),
            debtor_iban: "CH9300762011623852957".into(),
            requested_execution_date: chrono::NaiveDate::from_ymd_opt(2026, 7, 5).unwrap(),
            transactions: vec![
                Pain001Tx {
                    end_to_end_id: "PAY-00000001-00000001".into(),
                    amount: dec!(1081.00),
                    creditor_name: "Fournisseur Alpha".into(),
                    creditor_account: CreditorAccount::Iban("CH5604835012345678009".into()),
                    reference: PaymentReference::Unstructured("Facture A-2026-042".into()),
                },
                Pain001Tx {
                    end_to_end_id: "PAY-00000001-00000002".into(),
                    amount: dec!(540.50),
                    creditor_name: "Fournisseur Beta".into(),
                    creditor_account: CreditorAccount::QrIban("CH4431999123000889012".into()),
                    reference: PaymentReference::Qrr("210000000003139471430009017".into()),
                },
            ],
        };
        let xml = generate_pain001(&batch).unwrap();
        let golden = include_str!("../../tests/fixtures/pain001_sample.xml");
        assert_eq!(xml.trim_end(), golden.trim_end());
    }
}
