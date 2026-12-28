//! SIX 2.2 validation rules for QR Bill data.
//!
//! Implements IBAN mod-97, QR-IBAN IID range (30000-31999), QRR mod-10
//! recursive checksum (SIX Annex B), and field-length constraints.

use crate::types::{Address, Currency, QrBillData, QrBillError, Reference};
use kesh_core::text::is_invisible;
use rust_decimal::Decimal;
use unicode_normalization::UnicodeNormalization;

pub const NAME_MAX: usize = 70;
pub const ADDR_LINE_MAX: usize = 70;
/// SIX 2.2 §3.3 type S field limits.
pub const STREET_MAX: usize = 70;
pub const BUILDING_MAX: usize = 16;
pub const POSTAL_CODE_MAX: usize = 16;
pub const TOWN_MAX: usize = 35;
pub const USTRD_MAX: usize = 140;
pub const BILLING_MAX: usize = 140;
pub const COUNTRY_LEN: usize = 2;
pub const IBAN_LEN: usize = 21;
pub const QRR_LEN: usize = 27;

/// Maximum amount allowed by SIX (`Amt` field, 12 chars including decimals).
pub fn amount_max() -> Decimal {
    "999999999.99".parse().unwrap()
}

pub fn amount_min() -> Decimal {
    "0.01".parse().unwrap()
}

/// Normalize an IBAN: trim, uppercase, strip every internal whitespace.
pub fn normalize_iban(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_uppercase()
}

/// Validate IBAN according to ISO 13616 (mod-97 = 1) and SIX 2.2 (CH or LI only).
pub fn validate_iban(raw: &str) -> Result<String, QrBillError> {
    let iban = normalize_iban(raw);
    // C-Edge (review pass 1 G2 C) : valider ASCII AVANT toute opération de
    // slicing — sinon un input crafté avec du multi-byte (Cyrillique ou
    // accents Unicode laissés par `to_uppercase()`) atteignant 21 bytes
    // panique sur `&iban[..2]`. On utilise `chars().count()` pour la
    // longueur visible, puis on garantit ASCII pour les slices à suivre.
    if !iban.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(QrBillError::InvalidIban(
            "caractères non alphanumériques".into(),
        ));
    }
    // Le pays se contrôle AVANT la longueur : un IBAN étranger bien formé (`DE…`,
    // 22 caractères ; `FR…`, 27) rend « pays non admis », non « longueur »
    // (#1102). Seulement si les deux premiers caractères sont des lettres : sinon
    // (`12…`), ce n'est pas un pays, la forme est invalide.
    let country = &iban[..iban.len().min(2)];
    if country.len() == 2
        && country.chars().all(|c| c.is_ascii_alphabetic())
        && country != "CH"
        && country != "LI"
    {
        return Err(QrBillError::IbanPaysNonAdmis(country.to_string()));
    }
    if iban.len() != IBAN_LEN {
        return Err(QrBillError::InvalidIban(format!(
            "longueur {} (attendu {})",
            iban.len(),
            IBAN_LEN
        )));
    }
    if !mod97_valid(&iban) {
        return Err(QrBillError::InvalidIban("checksum mod-97".into()));
    }
    Ok(iban)
}

/// Validate a QR-IBAN: same as IBAN + IID (positions 5-8, 0-indexed 4-8) ∈ [30000, 31999].
pub fn validate_qr_iban(raw: &str) -> Result<String, QrBillError> {
    let iban = validate_iban(raw).map_err(|e| match e {
        QrBillError::InvalidIban(msg) => QrBillError::InvalidQrIban(msg),
        // Un QR-IBAN étranger n'existe pas : la phrase du pays désigne le champ
        // IBAN, non celui-ci (atteignable par une donnée ancienne ou posée en SQL).
        QrBillError::IbanPaysNonAdmis(pays) => {
            QrBillError::InvalidQrIban(format!("pays {pays} non supporté (CH/LI uniquement)"))
        }
        other => other,
    })?;
    let iid: u32 = iban[4..9]
        .parse()
        .map_err(|_| QrBillError::InvalidQrIban("IID non numérique".into()))?;
    if !(30000..=31999).contains(&iid) {
        return Err(QrBillError::InvalidQrIban(format!(
            "IID {iid} hors plage QR [30000-31999]"
        )));
    }
    Ok(iban)
}

fn mod97_valid(iban: &str) -> bool {
    // Move first 4 chars to end, convert letters to digits (A=10 ... Z=35), mod 97 == 1.
    let rearranged: String = iban.chars().skip(4).chain(iban.chars().take(4)).collect();
    let mut numeric = String::with_capacity(rearranged.len() * 2);
    for c in rearranged.chars() {
        if c.is_ascii_digit() {
            numeric.push(c);
        } else if c.is_ascii_alphabetic() {
            let n = (c.to_ascii_uppercase() as u8 - b'A' + 10) as u32;
            numeric.push_str(&n.to_string());
        } else {
            return false;
        }
    }
    // Piecewise mod 97.
    let mut rem: u64 = 0;
    for c in numeric.chars() {
        rem = (rem * 10 + c.to_digit(10).unwrap() as u64) % 97;
    }
    rem == 1
}

/// Compute the mod-10 recursive checksum (SIX Annex B) for a 26-digit payload.
///
/// Returns the trailing check digit to append, yielding a 27-digit QRR.
pub fn compute_qrr_checksum(digits26: &str) -> Result<u8, QrBillError> {
    if digits26.len() != 26 || !digits26.chars().all(|c| c.is_ascii_digit()) {
        return Err(QrBillError::InvalidQrr(
            "entrée checksum: attendu 26 chiffres".into(),
        ));
    }
    // Mod-10 recursive lookup table, row-indexed by running carry.
    const TABLE: [[u8; 10]; 10] = [
        [0, 9, 4, 6, 8, 2, 7, 1, 3, 5],
        [9, 4, 6, 8, 2, 7, 1, 3, 5, 0],
        [4, 6, 8, 2, 7, 1, 3, 5, 0, 9],
        [6, 8, 2, 7, 1, 3, 5, 0, 9, 4],
        [8, 2, 7, 1, 3, 5, 0, 9, 4, 6],
        [2, 7, 1, 3, 5, 0, 9, 4, 6, 8],
        [7, 1, 3, 5, 0, 9, 4, 6, 8, 2],
        [1, 3, 5, 0, 9, 4, 6, 8, 2, 7],
        [3, 5, 0, 9, 4, 6, 8, 2, 7, 1],
        [5, 0, 9, 4, 6, 8, 2, 7, 1, 3],
    ];
    let mut carry: usize = 0;
    for c in digits26.chars() {
        let d = c.to_digit(10).unwrap() as usize;
        carry = TABLE[carry][d] as usize;
    }
    Ok(((10 - carry) % 10) as u8)
}

/// Validate a full QRR (27 digits, valid mod-10 recursive checksum).
pub fn validate_qrr(qrr: &str) -> Result<(), QrBillError> {
    if qrr.len() != QRR_LEN || !qrr.chars().all(|c| c.is_ascii_digit()) {
        return Err(QrBillError::InvalidQrr(format!(
            "longueur {} ou caractères non numériques",
            qrr.len()
        )));
    }
    let (body, check) = qrr.split_at(26);
    let expected = compute_qrr_checksum(body)?;
    // C2-Blind (review pass 1 G2 C) : pas de unwrap sur donnée externe.
    // Bien que les checks ASCII en amont rendent le parse infaillible ici,
    // un futur refactor pourrait casser cet invariant. Faille fail-safe.
    let actual = check
        .parse::<u8>()
        .map_err(|_| QrBillError::InvalidQrr("chiffre de contrôle non numérique".into()))?;
    if expected != actual {
        return Err(QrBillError::InvalidQrr(format!(
            "checksum attendu {expected}, obtenu {actual}"
        )));
    }
    Ok(())
}

/// Le **type de pièce** que portent les six premiers chiffres d'une QRR Kesh
/// (Story 72-0, D3).
///
/// Une QRR Kesh s'écrit `{type:6}{société:7}{pièce:13}{contrôle:1}` (27
/// chiffres). Le type `000000` est celui de toutes les QRR imprimées avant la
/// story : elles restent valables et reconnues, à l'octet près. Un autre
/// préfixe ne se lit pas comme une QRR Kesh ([`QrrReading::ValidOther`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeshQrrKind {
    /// Facture client, préfixe `000000` (celui de [`build_qrr`]).
    Invoice,
    /// Relevé de compte client, préfixe `000001` : réservé, construit et lu
    /// mais encore émis par aucun document.
    Statement,
}

impl KeshQrrKind {
    /// Les six premiers chiffres de la QRR.
    fn prefix(self) -> &'static str {
        match self {
            KeshQrrKind::Invoice => "000000",
            KeshQrrKind::Statement => "000001",
        }
    }

    /// Le type d'un préfixe de six chiffres, lu **en entier** ; `None` pour un
    /// préfixe inconnu.
    fn from_prefix(prefix: &str) -> Option<Self> {
        [KeshQrrKind::Invoice, KeshQrrKind::Statement]
            .into_iter()
            .find(|k| k.prefix() == prefix)
    }
}

/// Une QRR Kesh relue par [`read_qrr`] : type de pièce, société, identifiant
/// de la pièce (tous deux non nuls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeshQrr {
    pub kind: KeshQrrKind,
    pub company_id: u64,
    pub document_id: u64,
}

/// Ce que [`read_qrr`] lit dans une valeur (Story 72-0, D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrrReading {
    /// Pas une QRR valide (longueur, chiffres ou contrôle faux, texte libre).
    NotAQrr,
    /// QRR valide ([`validate_qrr`]) qui n'est pas une QRR Kesh lisible : type
    /// inconnu, société ou identifiant nuls (QRR d'un autre créancier, par
    /// exemple).
    ValidOther,
    /// QRR Kesh : type, société, identifiant.
    Kesh(KeshQrr),
}

/// Construit une QRR Kesh typée : `{type:6}{société:7}{pièce:13}` puis le
/// chiffre de contrôle modulo 10 récursif (27 chiffres).
///
/// Refuse un identifiant nul (une QRR tout-zéro est interdite par SIX), une
/// société au-delà de 7 chiffres et une pièce au-delà de 13.
pub fn build_kesh_qrr(
    kind: KeshQrrKind,
    company_id: u64,
    document_id: u64,
) -> Result<String, QrBillError> {
    // C3 (review pass 1 G2 C) : refuser le QRR tout-zéro — SIX exige des
    // chiffres significatifs non-nuls. Les IDs DB démarrent à 1 dans Kesh,
    // mais une seed/test peut passer 0 par erreur.
    if company_id == 0 || document_id == 0 {
        return Err(QrBillError::InvalidQrr(
            "company_id et document_id doivent être > 0 (QRR tout-zéro interdit par SIX)".into(),
        ));
    }
    if company_id > 9_999_999 {
        return Err(QrBillError::InvalidQrr(format!(
            "company_id {company_id} > 9'999'999 (7 chiffres)"
        )));
    }
    if document_id > 9_999_999_999_999 {
        return Err(QrBillError::InvalidQrr(format!(
            "document_id {document_id} > 13 chiffres"
        )));
    }
    let body = format!("{}{:07}{:013}", kind.prefix(), company_id, document_id); // 26 digits
    debug_assert_eq!(body.len(), 26);
    let check = compute_qrr_checksum(&body)?;
    Ok(format!("{}{}", body, check))
}

/// Build the QRR of a customer invoice: the typed QRR of kind
/// [`KeshQrrKind::Invoice`] (prefix `000000`).
///
/// `build_qrr(c, i) == build_kesh_qrr(KeshQrrKind::Invoice, c, i)`, identical to
/// the byte to the QRR printed before Story 72-0: `{000000}{7-digit company_id}
/// {13-digit invoice_id}` + 1 check digit = 27.
pub fn build_qrr(company_id: u64, invoice_id: u64) -> Result<String, QrBillError> {
    build_kesh_qrr(KeshQrrKind::Invoice, company_id, invoice_id)
}

/// Relit une valeur comme une QRR (Story 72-0, D7).
///
/// Les blancs (au sens de [`char::is_whitespace`] : espace, U+00A0,
/// tabulation, saut de ligne) sont retirés **ici, une seule fois** — le
/// bulletin imprime la QRR par groupes de cinq chiffres ; tout autre caractère
/// reste et rend [`QrrReading::NotAQrr`]. Puis [`validate_qrr`] : longueur,
/// chiffres, contrôle. Une QRR valide se lit comme une QRR Kesh si son préfixe,
/// lu en entier, est un [`KeshQrrKind`] connu et si société et pièce sont non
/// nulles ; sinon [`QrrReading::ValidOther`].
pub fn read_qrr(value: &str) -> QrrReading {
    let compact: String = value.chars().filter(|c| !c.is_whitespace()).collect();
    if validate_qrr(&compact).is_err() {
        return QrrReading::NotAQrr;
    }
    // `validate_qrr` garantit 27 chiffres ASCII : les tranches et les
    // conversions ci-dessous ne peuvent échouer.
    let kind = KeshQrrKind::from_prefix(&compact[..6]);
    let company_id = compact[6..13].parse::<u64>().unwrap_or(0);
    let document_id = compact[13..26].parse::<u64>().unwrap_or(0);
    match kind {
        Some(kind) if company_id != 0 && document_id != 0 => QrrReading::Kesh(KeshQrr {
            kind,
            company_id,
            document_id,
        }),
        _ => QrrReading::ValidOther,
    }
}

/// Vérifie qu'une chaîne ne contient que des caractères du jeu de la QR-facture :
/// § 4.1.1 de la directive (`docs/six-references/ig-qr-bill-v2.4-en.pdf`).
///
/// Le jeu admet donc `&`, `<`, `>`, `"`, U+00A0 et U+00AD. Avant la Story 33-12a
/// (#941), Kesh les refusait, au nom d'une « annexe C » qui n'est qu'un glossaire. Le texte
/// se juge accents composés, comme il entre au code (#942).
fn check_charset(field: &'static str, value: &str) -> Result<(), QrBillError> {
    match first_qr_refused_char(value) {
        Some(c) => Err(QrBillError::InvalidCharset {
            field,
            codepoint: c as u32,
        }),
        None => Ok(()),
    }
}

/// Le premier caractère de `value` que la QR-facture n'admet pas : la même règle que
/// [`validate`], pour qu'une saisie puisse être refusée avant d'échouer au PDF. Lu sur le
/// texte aux accents composés (NFC).
pub fn first_qr_refused_char(value: &str) -> Option<char> {
    value.nfc().find(|c| !est_caractere_qr(*c))
}

/// Le premier caractère de `value` que le code ne porterait pas tel quel : refusé
/// ([`first_qr_refused_char`]), ou remplacé par un signe ordinaire, comme un tiret long. Pour un
/// numéro que le client recopie : gardé autrement que dans le code, il ne reconnaîtrait plus le
/// paiement. Lu sur le texte aux accents composés (NFC).
pub fn first_qr_altered_char(value: &str) -> Option<char> {
    value
        .nfc()
        .find(|c| !est_caractere_qr(*c) || crate::texte::signe_du_code(*c) != Some(*c))
}

/// Le § 4.1.1 de la directive, plus neuf additions de Kesh pour le copier-coller
/// (apostrophes, guillemets et tirets d'un traitement de texte, #942), que
/// `crate::texte::texte_code` normalise avant le code. « … » n'en est pas : trois points
/// allongeraient le texte.
///
/// ⚠️ `\n` et `\r` restent hors du jeu : ce sont les séparateurs du code, et les
/// admettre dans un champ décalerait silencieusement tous les suivants.
pub(crate) fn est_caractere_qr(c: char) -> bool {
    matches!(
        c as u32,
        0x0020..=0x007E        // Basic Latin
            | 0x00A0..=0x00FF  // Latin-1 Supplement
            | 0x0100..=0x017F  // Latin Extended-A
            | 0x0218..=0x021B  // Ș ș Ț ț
            | 0x20AC           // €
            // Additions : apostrophes, guillemets, tirets et signe moins.
            | 0x2018 | 0x2019 | 0x201C | 0x201D
            | 0x2010 | 0x2011 | 0x2013 | 0x2014 | 0x2212
    )
}

/// Vrai si un champ obligatoire ne porte rien de visible : `trim` ne voit ni
/// U+00AD ni U+200B, qui s'imprimeraient à vide.
///
/// C'est la règle par laquelle [`validate`] refuse un nom, un NPA, une localité
/// (adresse de type S) ou une ligne 2 (type K) vides (`FieldEmpty`). Elle est
/// publique pour qu'une saisie la reprenne telle quelle : U+00AD appartient au jeu
/// du § 4.1.1 ([`first_qr_refused_char`] ne le refuse pas), si bien qu'un champ fait
/// de lui seul passerait `trim().is_empty()` puis ferait échouer la QR-facture
/// (revue de l'intégration 0.17.5, M-1).
pub fn champ_vide_pour_qr(valeur: &str) -> bool {
    valeur.chars().all(is_invisible)
}

fn check_len(field: &'static str, value: &str, max: usize) -> Result<(), QrBillError> {
    if value.chars().count() > max {
        return Err(QrBillError::FieldTooLong {
            field,
            max,
            got: value.chars().count(),
        });
    }
    Ok(())
}

fn validate_country(code: &str) -> Result<(), QrBillError> {
    if code.chars().count() != COUNTRY_LEN || !code.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(QrBillError::InvalidCountry(code.into()));
    }
    // C4 (review pass 1 G2 C) : valider contre la liste ISO-3166-1 alpha-2.
    // Une simple regex `^[A-Z]{2}$` accepte 'XX', 'ZZ' qui peuvent être
    // rejetés par les systèmes SEPA en aval. Liste statique des 249 codes
    // valides au 2026-04 (mise à jour au gré des changements ISO).
    if !is_iso_3166_alpha2(code) {
        return Err(QrBillError::InvalidCountry(format!(
            "{code} (non ISO-3166-1 alpha-2)"
        )));
    }
    Ok(())
}

/// `true` si `code` est un code pays ISO 3166-1 alpha-2 de la liste statique
/// (249 codes, mise à jour 2026-04), **en majuscules** (`"CH"`, non `"ch"`).
///
/// C'est la liste que la QR-facture exige ([`validate`]) ; depuis la 0.17.4
/// (#817), `kesh-api` la consulte aussi à la saisie d'une adresse, pour refuser
/// « SU » ou « XX » à l'écriture plutôt qu'à la production de la QR-facture.
/// Le code reçu n'est pas normalisé : à l'appelant de le passer rogné et en
/// majuscules.
///
/// Source : https://www.iso.org/obp/ui/#search/code/
pub fn is_iso_3166_alpha2(code: &str) -> bool {
    const ISO_3166_ALPHA2: &[&str] = &[
        "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AX",
        "AZ", "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ",
        "BR", "BS", "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK",
        "CL", "CM", "CN", "CO", "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM",
        "DO", "DZ", "EC", "EE", "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR",
        "GA", "GB", "GD", "GE", "GF", "GG", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS",
        "GT", "GU", "GW", "GY", "HK", "HM", "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IM", "IN",
        "IO", "IQ", "IR", "IS", "IT", "JE", "JM", "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN",
        "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC", "LI", "LK", "LR", "LS", "LT", "LU", "LV",
        "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK", "ML", "MM", "MN", "MO", "MP", "MQ",
        "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA", "NC", "NE", "NF", "NG", "NI",
        "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG", "PH", "PK", "PL", "PM",
        "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW", "SA", "SB", "SC",
        "SD", "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS", "ST", "SV",
        "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO", "TR",
        "TT", "TV", "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI",
        "VN", "VU", "WF", "WS", "YE", "YT", "ZA", "ZM", "ZW",
    ];
    // Pass 2 : assertion debug — détecte un désordre humain qui casserait
    // silencieusement `binary_search` (codes valides rejetés ou inverse).
    debug_assert!(
        ISO_3166_ALPHA2.windows(2).all(|w| w[0] < w[1]),
        "ISO_3166_ALPHA2 doit rester trié pour binary_search"
    );
    ISO_3166_ALPHA2.binary_search(&code).is_ok()
}

fn validate_address(field_prefix: &'static str, addr: &Address) -> Result<(), QrBillError> {
    use crate::types::AddressType;

    if champ_vide_pour_qr(&addr.name) {
        return Err(QrBillError::FieldEmpty(field_prefix_name(field_prefix)));
    }
    check_len(field_prefix_name(field_prefix), &addr.name, NAME_MAX)?;
    check_charset(field_prefix_name(field_prefix), &addr.name)?;

    match addr.address_type {
        AddressType::Structured => {
            // SIX §3.3 type S : postal code (NPA) et localité obligatoires ;
            // rue (element 3) ≤70, n° bâtiment (element 4) ≤16, NPA ≤16,
            // localité ≤35. La rue peut être vide (adresse sans rue nommée),
            // mais NPA + localité sont requis.
            if champ_vide_pour_qr(&addr.postal_code) {
                return Err(QrBillError::FieldEmpty(field_prefix_postal(field_prefix)));
            }
            if champ_vide_pour_qr(&addr.town) {
                return Err(QrBillError::FieldEmpty(field_prefix_town(field_prefix)));
            }
            check_len(field_prefix_line1(field_prefix), &addr.line1, STREET_MAX)?;
            check_len(field_prefix_line2(field_prefix), &addr.line2, BUILDING_MAX)?;
            check_len(
                field_prefix_postal(field_prefix),
                &addr.postal_code,
                POSTAL_CODE_MAX,
            )?;
            check_len(field_prefix_town(field_prefix), &addr.town, TOWN_MAX)?;
            check_charset(field_prefix_line1(field_prefix), &addr.line1)?;
            check_charset(field_prefix_line2(field_prefix), &addr.line2)?;
            check_charset(field_prefix_postal(field_prefix), &addr.postal_code)?;
            check_charset(field_prefix_town(field_prefix), &addr.town)?;
        }
        AddressType::Combined => {
            // SIX §3.3 type K : `line2` doit contenir a minima NPA + localité.
            // Une chaîne vide produirait un payload parseable mais non conforme.
            // PstCd/TwnNm (element 5/6) doivent rester vides en type K.
            if champ_vide_pour_qr(&addr.line2) {
                return Err(QrBillError::FieldEmpty(field_prefix_line2(field_prefix)));
            }
            check_len(field_prefix_line1(field_prefix), &addr.line1, ADDR_LINE_MAX)?;
            check_len(field_prefix_line2(field_prefix), &addr.line2, ADDR_LINE_MAX)?;
            check_len(
                field_prefix_postal(field_prefix),
                &addr.postal_code,
                POSTAL_CODE_MAX,
            )?;
            check_len(field_prefix_town(field_prefix), &addr.town, TOWN_MAX)?;
            check_charset(field_prefix_line1(field_prefix), &addr.line1)?;
            check_charset(field_prefix_line2(field_prefix), &addr.line2)?;
            check_charset(field_prefix_postal(field_prefix), &addr.postal_code)?;
            check_charset(field_prefix_town(field_prefix), &addr.town)?;
        }
    }
    validate_country(&addr.country)?;
    Ok(())
}

fn field_prefix_name(prefix: &'static str) -> &'static str {
    match prefix {
        "creditor" => "creditor.name",
        "debtor" => "debtor.name",
        _ => "address.name",
    }
}
fn field_prefix_line1(prefix: &'static str) -> &'static str {
    match prefix {
        "creditor" => "creditor.line1",
        "debtor" => "debtor.line1",
        _ => "address.line1",
    }
}
fn field_prefix_line2(prefix: &'static str) -> &'static str {
    match prefix {
        "creditor" => "creditor.line2",
        "debtor" => "debtor.line2",
        _ => "address.line2",
    }
}
fn field_prefix_postal(prefix: &'static str) -> &'static str {
    match prefix {
        "creditor" => "creditor.postal_code",
        "debtor" => "debtor.postal_code",
        _ => "address.postal_code",
    }
}
fn field_prefix_town(prefix: &'static str) -> &'static str {
    match prefix {
        "creditor" => "creditor.town",
        "debtor" => "debtor.town",
        _ => "address.town",
    }
}

/// Validate a full `QrBillData` against SIX 2.2 rules.
///
/// Returns `Ok(())` if every field is valid. IBANs are *also* validated for
/// normalization form — callers should use [`normalize_iban`] upstream to avoid
/// surprises.
pub fn validate(data: &QrBillData) -> Result<(), QrBillError> {
    // Auditor pass 1 G2 C : cross-check QR-IBAN ↔ reference type.
    // SIX 2.2 §3.3 : un QR-IBAN (IID 30000-31999) DOIT porter une référence
    // QRR ; un IBAN classique NE PEUT PAS en porter. Sans cette garde, un
    // appelant pourrait passer un QR-IBAN avec Reference::None et produire
    // un payload techniquement valide mais rejeté à la lecture bancaire.
    let normalized = normalize_iban(&data.creditor_iban);
    let is_qr_iban = normalized.len() == IBAN_LEN
        && normalized.is_ascii()
        && normalized[4..9]
            .parse::<u32>()
            .map(|iid| (30000..=31999).contains(&iid))
            .unwrap_or(false);
    match (&data.reference, is_qr_iban) {
        (Reference::Qrr(qrr), true) => {
            validate_qr_iban(&data.creditor_iban)?;
            validate_qrr(qrr)?;
        }
        (Reference::None, false) => {
            validate_iban(&data.creditor_iban)?;
        }
        (Reference::Qrr(_), false) => {
            return Err(QrBillError::InvalidQrIban(
                "référence QRR fournie mais l'IBAN n'est pas un QR-IBAN".into(),
            ));
        }
        (Reference::None, true) => {
            return Err(QrBillError::QrIbanSansReference);
        }
    }

    validate_address("creditor", &data.creditor)?;
    if let Some(debtor) = &data.ultimate_debtor {
        validate_address("debtor", debtor)?;
    }

    // Amount.
    let amount = data
        .amount
        .ok_or_else(|| QrBillError::InvalidAmount("montant requis en v0.1".into()))?;
    if amount < amount_min() || amount > amount_max() {
        return Err(QrBillError::InvalidAmount(format!(
            "{} hors plage [{}, {}]",
            amount,
            amount_min(),
            amount_max()
        )));
    }

    // Currency: validated at the type level.
    let _: Currency = data.currency;

    if let Some(msg) = &data.unstructured_message {
        check_len("unstructured_message", msg, USTRD_MAX)?;
        check_charset("unstructured_message", msg)?;
    }
    if let Some(bi) = &data.billing_information {
        check_len("billing_information", bi, BILLING_MAX)?;
        check_charset("billing_information", bi)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Known-good Swiss IBAN (SIX sample).
    const IBAN_OK: &str = "CH9300762011623852957";
    // QR-IBAN (IID 30000).
    const QR_IBAN_OK: &str = "CH4431999123000889012";

    /// Un signe refusé, ou que le code remplace ou retire ; les lettres accentuées, composées
    /// ou non, restent.
    #[test]
    fn first_qr_altered_char_nomme_le_signe_que_le_code_ne_garde_pas() {
        for c in [
            '\u{2192}', '\u{2026}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2010}',
            '\u{2011}', '\u{2013}', '\u{2014}', '\u{2212}', '\u{00A0}', '\u{00AD}',
        ] {
            assert_eq!(
                first_qr_altered_char(&format!("RE{c}118")),
                Some(c),
                "{c:?}"
            );
        }
        for s in [
            "2026-014",
            "L'été « 3 » 5€",
            "So\u{308}hne",
            "Čolić/Œuvre_2",
        ] {
            assert_eq!(first_qr_altered_char(s), None, "{s}");
        }
    }

    #[test]
    fn iban_valid() {
        assert_eq!(validate_iban(IBAN_OK).unwrap(), IBAN_OK);
    }

    #[test]
    fn iban_with_spaces_is_normalized() {
        let with_sp = "CH93 0076 2011 6238 5295 7";
        assert_eq!(validate_iban(with_sp).unwrap(), IBAN_OK);
    }

    #[test]
    fn iban_wrong_country_rejected() {
        let fr = "FR1420041010050500013M02606";
        // 27 caractères : le pays se contrôle avant la longueur (#1102).
        assert!(matches!(
            validate_iban(fr),
            Err(QrBillError::IbanPaysNonAdmis(p)) if p == "FR"
        ));
    }

    #[test]
    fn iban_etranger_de_22_caracteres_valable_rend_le_pays() {
        // IBAN allemand d'exemple, mod-97 juste : 22 caractères, jamais « longueur ».
        assert!(matches!(
            validate_iban("DE89 3704 0044 0532 0130 00"),
            Err(QrBillError::IbanPaysNonAdmis(p)) if p == "DE"
        ));
        // `validate_qr_iban` range la phrase du pays sous le champ QR-IBAN.
        assert!(matches!(
            validate_qr_iban("DE89370400440532013000"),
            Err(QrBillError::InvalidQrIban(_))
        ));
    }

    #[test]
    fn iban_suisse_de_mauvaise_longueur_garde_invalid_iban() {
        for mauvais in ["CH930076201162385295", "LI2108800000000000000000"] {
            assert!(
                matches!(validate_iban(mauvais), Err(QrBillError::InvalidIban(_))),
                "{mauvais}"
            );
        }
    }

    #[test]
    fn iban_aux_deux_premiers_caracteres_non_alphabetiques_garde_invalid_iban() {
        // 21 caractères, mais « 12 » n'est pas un pays (X2).
        assert!(matches!(
            validate_iban("123456789012345678901"),
            Err(QrBillError::InvalidIban(_))
        ));
    }

    #[test]
    fn iban_bad_checksum_rejected() {
        // Flip last digit.
        let bad = "CH9300762011623852958";
        assert!(matches!(
            validate_iban(bad),
            Err(QrBillError::InvalidIban(_))
        ));
    }

    #[test]
    fn qr_iban_valid() {
        assert!(validate_qr_iban(QR_IBAN_OK).is_ok());
    }

    #[test]
    fn qr_iban_iid_out_of_range_rejected() {
        // Real IBAN with IID outside [30000-31999] → reject.
        assert!(matches!(
            validate_qr_iban(IBAN_OK),
            Err(QrBillError::InvalidQrIban(_))
        ));
    }

    #[test]
    fn qrr_checksum_roundtrip() {
        let body = "21000000000003139471430009"; // SIX sample body (26 digits)
        let check = compute_qrr_checksum(body).unwrap();
        let full = format!("{body}{check}");
        assert!(validate_qrr(&full).is_ok());
    }

    /// C5 (review pass 1 G2 C) : vecteur SIX officiel — verrouille la
    /// table mod-10 contre toute transposition lignes/colonnes silencieuse.
    /// Source : SIX QR Bill 2.2 IG §3.3.2 « Sample QR Reference ».
    /// QRR documenté : `210000000003139471430009017`
    /// → body = `21000000000313947143000901`, check digit = `7`.
    #[test]
    fn qrr_checksum_matches_six_official_sample() {
        let body = "21000000000313947143000901";
        let check = compute_qrr_checksum(body).unwrap();
        assert_eq!(
            check, 7,
            "SIX 2.2 IG §3.3.2 sample : check digit attendu = 7"
        );
        // Validation complète du QRR officiel.
        assert!(validate_qrr("210000000003139471430009017").is_ok());
    }

    #[test]
    fn build_qrr_rejects_zero_ids() {
        // C3 (review pass 1 G2 C) : IDs nuls produiraient un QRR tout-zéro
        // (refusé par les banques) — le rejet doit intervenir au build.
        assert!(matches!(build_qrr(0, 1), Err(QrBillError::InvalidQrr(_))));
        assert!(matches!(build_qrr(1, 0), Err(QrBillError::InvalidQrr(_))));
    }

    #[test]
    fn iban_with_multibyte_input_does_not_panic() {
        // C-Edge (review pass 1 G2 C) : input crafté avec multi-byte ne
        // doit jamais paniquer sur un slice byte-indexé.
        let crafted = "ÀH9300762011623852957"; // 22 bytes (1 multi-byte + 20 ASCII)
        let res = validate_iban(crafted);
        assert!(matches!(res, Err(QrBillError::InvalidIban(_))));
    }

    #[test]
    fn qr_iban_with_none_reference_rejected() {
        // Auditor (review pass 1 G2 C) : QR-IBAN sans QRR = combinaison
        // interdite par SIX §3.3.
        let data = sample_data_with_iban(QR_IBAN_OK, Reference::None);
        assert!(matches!(
            validate(&data),
            Err(QrBillError::QrIbanSansReference)
        ));
    }

    #[test]
    fn classic_iban_with_qrr_reference_rejected() {
        // Auditor (review pass 1 G2 C) : IBAN classique avec QRR = combinaison
        // interdite par SIX §3.3.
        let body = "21000000000313947143000901";
        let check = compute_qrr_checksum(body).unwrap();
        let qrr = format!("{body}{check}");
        let data = sample_data_with_iban(IBAN_OK, Reference::Qrr(qrr));
        assert!(matches!(
            validate(&data),
            Err(QrBillError::InvalidQrIban(_))
        ));
    }

    #[test]
    fn charset_curly_apostrophe_accepted() {
        // C1 (review pass 1 G2 C) : U+2019 (apostrophe macOS/Word) doit
        // passer après l'addition pragmatique au whitelist.
        let addr = Address {
            address_type: crate::types::AddressType::Combined,
            name: "Rue de l\u{2019}H\u{f4}pital".into(),
            line1: "rue".into(),
            line2: "1003 Lausanne".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "CH".into(),
        };
        assert!(validate_address("creditor", &addr).is_ok());
    }

    /// **AC1 et AC2** (Story 33-12a, #941) — balayage U+0000–U+024F et points de
    /// l'euro, contre les plages écrites depuis le § 4.1.1 de la directive, plus la
    /// ponctuation générale : seules les additions de Kesh y passent, normalisées au code.
    #[test]
    fn jeu_du_paragraphe_4_1_1_balaye() {
        let admis = |cp: u32| {
            crate::texte::PLAGES_4_1_1
                .iter()
                .any(|&(bas, haut)| (bas..=haut).contains(&cp))
                || [
                    0x2010, 0x2011, 0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2212,
                ]
                .contains(&cp)
        };
        // U+2000 et U+2001 se composent en U+2002 et U+2003, refusés sous ce nom.
        for cp in (0x0000..=0x024F)
            .chain(0x2002..=0x206F)
            .chain([0x20AB, 0x20AC, 0x20AD, 0x2211, 0x2212, 0x2213])
        {
            let c = char::from_u32(cp).unwrap();
            let verdict = check_charset("champ", &c.to_string());
            assert_eq!(verdict.is_ok(), admis(cp), "U+{cp:04X} : {verdict:?}");
            if let Err(e) = verdict {
                assert!(
                    matches!(e, QrBillError::InvalidCharset { codepoint, .. } if codepoint == cp),
                    "U+{cp:04X} : {e:?}"
                );
            }
        }
    }

    /// **AC1** — les bornes du jeu, écrites une à une, sans passer par les plages.
    #[test]
    fn bornes_du_paragraphe_4_1_1() {
        for (cp, admis) in [
            (0x001F, false),
            (0x0020, true),
            (0x007E, true),
            (0x007F, false),
            (0x009F, false),
            (0x00A0, true),
            (0x00AD, true),
            (0x00D7, true),
            (0x00F7, true),
            (0x00FF, true),
            (0x0100, true),
            (0x017F, true),
            (0x0180, false),
            (0x0217, false),
            (0x0218, true),
            (0x021B, true),
            (0x021C, false),
            (0x20AB, false),
            (0x20AC, true),
            (0x20AD, false),
        ] {
            let c = char::from_u32(cp).unwrap();
            assert_eq!(
                check_charset("champ", &c.to_string()).is_ok(),
                admis,
                "U+{cp:04X}"
            );
        }
    }

    /// **#942** — les signes d'un traitement de texte et un accent décomposé passent ; un
    /// accent seul, que rien ne compose, reste refusé.
    #[test]
    fn typographie_et_accents_decomposes_admis_942() {
        for c in [
            '\u{2018}', '\u{201C}', '\u{201D}', '\u{2013}', '\u{2010}', '\u{2011}', '\u{2212}',
        ] {
            let texte = format!("a{c}b");
            assert!(check_charset("champ", &texte).is_ok(), "{texte:?}");
            assert_eq!(first_qr_refused_char(&texte), None, "{texte:?}");
        }
        assert!(check_charset("champ", "Rene\u{301}").is_ok());
        assert_eq!(first_qr_refused_char("Rene\u{301}"), None);
        assert_eq!(first_qr_refused_char("x\u{301}"), Some('\u{301}'));
    }

    /// **AC2** — reste refusé : les contrôles, dont les séparateurs de lignes du
    /// code, et « … », dont les trois points allongeraient le texte (#942).
    #[test]
    fn refus_maintenus() {
        for c in [
            '\n', '\r', '\t', '\u{7F}', '\u{80}', '\u{9F}', '\u{201A}', '\u{201E}', '\u{2039}',
            '\u{203A}', '\u{2026}', '张',
        ] {
            assert!(
                matches!(
                    check_charset("champ", &format!("a{c}b")),
                    Err(QrBillError::InvalidCharset { .. })
                ),
                "U+{:04X}",
                c as u32
            );
        }
    }

    /// **AC10** — les signes qu'une ancienne lecture excluait sont au § 4.1.1.
    #[test]
    fn signes_html_admis_au_paragraphe_4_1_1() {
        for s in [
            "A<B",
            "A>B",
            "A&B",
            "A\"B",
            "[a]{b}|\\^`~",
            "2\u{D7}3\u{F7}4",
        ] {
            assert!(check_charset("champ", s).is_ok(), "{s}");
        }
    }

    /// Une adresse de type K, à compléter.
    fn adresse_k() -> Address {
        Address {
            address_type: crate::types::AddressType::Combined,
            name: "Max".into(),
            line1: "rue".into(),
            line2: "1003 Lausanne".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "CH".into(),
        }
    }

    /// **AC7** — en type K, `postal_code` et `town` sont contrôlés comme le reste.
    #[test]
    fn type_k_npa_et_localite_controles() {
        for (npa, ville, champ) in [
            ("\u{2192}", "", "creditor.postal_code"),
            ("", "\u{2192}", "creditor.town"),
        ] {
            let addr = Address {
                postal_code: npa.into(),
                town: ville.into(),
                ..adresse_k()
            };
            let err = validate_address("creditor", &addr).unwrap_err();
            assert!(
                matches!(err, QrBillError::InvalidCharset { field, .. } if field == champ),
                "{champ} : {err:?}"
            );
        }
        for (npa, ville, champ) in [
            (
                "1".repeat(POSTAL_CODE_MAX + 1),
                String::new(),
                "creditor.postal_code",
            ),
            (String::new(), "v".repeat(TOWN_MAX + 1), "creditor.town"),
        ] {
            let addr = Address {
                postal_code: npa,
                town: ville,
                ..adresse_k()
            };
            let err = validate_address("creditor", &addr).unwrap_err();
            assert!(
                matches!(err, QrBillError::FieldTooLong { field, .. } if field == champ),
                "{champ} : {err:?}"
            );
        }
    }

    /// **AC8** — les champs obligatoires faits des seuls invisibles sont refusés ;
    /// `is_invisible` voit ce que `trim` ne voit pas (U+00AD, U+200B).
    #[test]
    fn champs_obligatoires_d_invisibles_refuses() {
        let s = || Address {
            address_type: crate::types::AddressType::Structured,
            name: "Max".into(),
            line1: String::new(),
            line2: String::new(),
            postal_code: "1003".into(),
            town: "Lausanne".into(),
            country: "CH".into(),
        };
        for invisibles in ["\u{AD}", " \u{AD}\u{A0}", "\u{200B}"] {
            for (addr, champ) in [
                (
                    Address {
                        name: invisibles.into(),
                        ..s()
                    },
                    "creditor.name",
                ),
                (
                    Address {
                        postal_code: invisibles.into(),
                        ..s()
                    },
                    "creditor.postal_code",
                ),
                (
                    Address {
                        town: invisibles.into(),
                        ..s()
                    },
                    "creditor.town",
                ),
                (
                    Address {
                        line2: invisibles.into(),
                        ..adresse_k()
                    },
                    "creditor.line2",
                ),
            ] {
                let err = validate_address("creditor", &addr).unwrap_err();
                assert!(
                    matches!(err, QrBillError::FieldEmpty(f) if f == champ),
                    "{champ}, {invisibles:?} : {err:?}"
                );
            }
        }
        // Une rue facultative d'invisibles reste admise.
        let rue = Address {
            line1: "\u{A0}\u{AD}".into(),
            ..s()
        };
        assert!(validate_address("creditor", &rue).is_ok());
    }

    fn sample_data_with_iban(iban: &str, reference: Reference) -> QrBillData {
        let mut d = sample_data("100.00".parse().unwrap());
        d.creditor_iban = iban.into();
        d.reference = reference;
        d
    }

    #[test]
    fn qrr_bad_checksum_rejected() {
        let body = "21000000000003139471430009";
        let good = compute_qrr_checksum(body).unwrap();
        let wrong = (good + 1) % 10;
        let bad = format!("{body}{wrong}");
        assert!(matches!(
            validate_qrr(&bad),
            Err(QrBillError::InvalidQrr(_))
        ));
    }

    #[test]
    fn build_qrr_is_deterministic() {
        let a = build_qrr(42, 100).unwrap();
        let b = build_qrr(42, 100).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 27);
        assert!(validate_qrr(&a).is_ok());
    }

    /// Pass 3 (review pass 3 G2 C) : verrouille l'invariant de tri ISO.
    /// `binary_search` se base sur ce tri ; un désordre humain casserait
    /// silencieusement la validation pays en release (où `debug_assert!`
    /// ne fire pas).
    #[test]
    fn iso_3166_list_is_sorted() {
        // Reconstruit la liste depuis is_iso_3166_alpha2 en sondant chaque
        // bigramme connu — méthode robuste : on appelle simplement
        // `is_iso_3166_alpha2("CH")` et on vérifie que l'invariant tient
        // via le `debug_assert!` interne (qui panique en test).
        assert!(is_iso_3166_alpha2("CH"));
        assert!(is_iso_3166_alpha2("LI"));
        assert!(is_iso_3166_alpha2("ZW")); // dernier alphabétiquement
        assert!(is_iso_3166_alpha2("AD")); // premier alphabétiquement
        assert!(!is_iso_3166_alpha2("XX"));
        assert!(!is_iso_3166_alpha2("ZZ"));
    }

    // --- Story 72-0 (#2076) : la QRR typée ---------------------------------
    //
    // Les littéraux sont figés et ont été recalculés indépendamment (modulo 10
    // récursif, implantation à part) : aucune assertion n'est vraie par
    // construction.

    /// La forme imprimée d'une QRR, celle que Kesh imprime (`format_qrr`),
    /// avec `sep` pour séparateur. Jamais réécrite ici.
    fn grouped(qrr: &str, sep: char) -> String {
        crate::pdf::format_qrr(qrr).replace(' ', &sep.to_string())
    }

    #[test]
    fn grouped_test_helper_matches_the_printed_form() {
        assert_eq!(
            grouped("000000000004200000000001008", ' '),
            "00 00000 00004 20000 00000 01008"
        );
    }

    /// AC 1 — identité à l'octet : `build_qrr` est la QRR typée « facture ».
    #[test]
    fn build_qrr_is_unchanged_to_the_byte() {
        assert_eq!(build_qrr(42, 100).unwrap(), "000000000004200000000001008");
        assert_eq!(build_qrr(1, 42).unwrap(), "000000000000100000000000425");
        for (c, i) in [
            (1, 1),
            (1, 42),
            (42, 100),
            (9_999_999, 1),
            (1, 9_999_999_999_999),
            (9_999_999, 9_999_999_999_999),
        ] {
            assert_eq!(
                build_qrr(c, i).unwrap(),
                build_kesh_qrr(KeshQrrKind::Invoice, c, i).unwrap(),
                "build_qrr({c}, {i})"
            );
        }
    }

    /// AC 1 — mêmes refus que `build_qrr`.
    #[test]
    fn build_kesh_qrr_rejects_like_build_qrr() {
        for kind in [KeshQrrKind::Invoice, KeshQrrKind::Statement] {
            assert!(build_kesh_qrr(kind, 0, 1).is_err());
            assert!(build_kesh_qrr(kind, 1, 0).is_err());
            assert!(build_kesh_qrr(kind, 10_000_000, 1).is_err());
            assert!(build_kesh_qrr(kind, 1, 10_000_000_000_000).is_err());
        }
    }

    /// AC 2 — type relevé `000001`.
    #[test]
    fn build_kesh_qrr_statement_has_its_own_prefix() {
        let q = build_kesh_qrr(KeshQrrKind::Statement, 1, 42).unwrap();
        assert_eq!(q, "000001000000100000000000429");
        assert!(validate_qrr(&q).is_ok());
    }

    fn kesh(kind: KeshQrrKind, company_id: u64, document_id: u64) -> QrrReading {
        QrrReading::Kesh(KeshQrr {
            kind,
            company_id,
            document_id,
        })
    }

    /// AC 3 — lecture d'une QRR Kesh, d'un bloc ou à blancs.
    #[test]
    fn read_qrr_reads_a_kesh_qrr_with_or_without_blanks() {
        let q = "000000000004200000000001008";
        let expected = kesh(KeshQrrKind::Invoice, 42, 100);
        assert_eq!(read_qrr(q), expected);
        assert_eq!(read_qrr(&grouped(q, ' ')), expected);
        assert_eq!(read_qrr(&grouped(q, '\u{00A0}')), expected);
        assert_eq!(read_qrr(&grouped(q, '\t')), expected);
        assert_eq!(read_qrr(&format!("  {q}\n")), expected);
        assert_eq!(
            read_qrr("000001000000100000000000429"),
            kesh(KeshQrrKind::Statement, 1, 42)
        );
    }

    /// AC 3 — ce qui n'est pas une QRR valide : le repli s'appliquera.
    #[test]
    fn read_qrr_rejects_what_is_not_a_valid_qrr() {
        for v in [
            "000000000004200000000001009",  // contrôle faux
            "00000000004200000000001008",   // 26 chiffres
            "0000000000004200000000001008", // 28 chiffres
            "000000000004200000000001008X", // un caractère en plus
            "0000000000042-00000000001008", // un tiret en plus
            "",
            "F-2026-011",
            "RF18539007547034",
        ] {
            assert_eq!(read_qrr(v), QrrReading::NotAQrr, "{v:?}");
        }
    }

    /// AC 3 — QRR valide qui n'est pas une QRR Kesh lisible.
    #[test]
    fn read_qrr_reads_other_valid_qrrs_as_valid_other() {
        for v in [
            "000002000000100000000000420", // type inconnu
            "000000000000000000000001008", // société nulle
            "000000000000100000000000002", // identifiant nul
            "210000000003139471430009017", // QRR officielle SIX
            "100000000000100000000000422", // préfixe lu en entier (M11)
            "000002000000000000000000078", // type inconnu, société nulle
        ] {
            assert!(validate_qrr(v).is_ok(), "{v} : contrôle juste attendu");
            assert_eq!(read_qrr(v), QrrReading::ValidOther, "{v}");
        }
    }

    #[test]
    fn build_qrr_overflow_rejected() {
        assert!(matches!(
            build_qrr(10_000_000, 1),
            Err(QrBillError::InvalidQrr(_))
        ));
    }

    #[test]
    fn address_name_too_long_rejected() {
        let addr = Address {
            address_type: crate::types::AddressType::Combined,
            name: "x".repeat(71),
            line1: "rue".into(),
            line2: "1000 Lausanne".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "CH".into(),
        };
        assert!(matches!(
            validate_address("creditor", &addr),
            Err(QrBillError::FieldTooLong { .. })
        ));
    }

    #[test]
    fn country_invalid_rejected() {
        let addr = Address {
            address_type: crate::types::AddressType::Combined,
            name: "Acme".into(),
            line1: "rue".into(),
            line2: "1000 Lausanne".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "che".into(),
        };
        assert!(matches!(
            validate_address("creditor", &addr),
            Err(QrBillError::InvalidCountry(_))
        ));
    }

    #[test]
    fn amount_zero_rejected() {
        let data = sample_data(Decimal::ZERO);
        assert!(matches!(
            validate(&data),
            Err(QrBillError::InvalidAmount(_))
        ));
    }

    #[test]
    fn charset_cjk_rejected() {
        let addr = Address {
            address_type: crate::types::AddressType::Combined,
            name: "张伟".into(),
            line1: "rue".into(),
            line2: "1000 Lausanne".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "CH".into(),
        };
        assert!(matches!(
            validate_address("creditor", &addr),
            Err(QrBillError::InvalidCharset { .. })
        ));
    }

    #[test]
    fn charset_latin_extended_accepted() {
        // `&` y est rétabli : le § 4.1.1 l'admet (Story 33-12a, #941).
        let addr = Address {
            address_type: crate::types::AddressType::Combined,
            name: "Müller & Cie SA".into(),
            line1: "Rue de l'Hôpital 1".into(),
            line2: "1003 Lausanne".into(),
            postal_code: String::new(),
            town: String::new(),
            country: "CH".into(),
        };
        assert!(validate_address("creditor", &addr).is_ok());
    }

    #[test]
    fn amount_over_max_rejected() {
        let data = sample_data("1000000000.00".parse().unwrap());
        assert!(matches!(
            validate(&data),
            Err(QrBillError::InvalidAmount(_))
        ));
    }

    fn sample_data(amount: Decimal) -> QrBillData {
        QrBillData {
            creditor_iban: IBAN_OK.into(),
            creditor: Address {
                address_type: crate::types::AddressType::Combined,
                name: "Robert Schneider SA".into(),
                line1: "Rue du Lac 1268".into(),
                line2: "2501 Biel".into(),
                postal_code: String::new(),
                town: String::new(),
                country: "CH".into(),
            },
            ultimate_debtor: Some(Address {
                address_type: crate::types::AddressType::Combined,
                name: "Pia Rutschmann".into(),
                line1: "Marktgasse 28".into(),
                line2: "9400 Rorschach".into(),
                postal_code: String::new(),
                town: String::new(),
                country: "CH".into(),
            }),
            amount: Some(amount),
            currency: Currency::Chf,
            reference: Reference::None,
            unstructured_message: None,
            billing_information: None,
        }
    }
}
