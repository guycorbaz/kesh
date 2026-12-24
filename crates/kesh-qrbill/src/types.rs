//! Public types for the `kesh-qrbill` crate.
//!
//! All types are self-contained — no dependency on other `kesh-*` crates (DD-14).
//! Callers convert their domain entities into these types at the boundary.

use chrono::NaiveDate;
pub use kesh_core::accounting::mentions_tva::MentionTva;
pub use kesh_core::accounting::pied::Pied;
pub use kesh_core::accounting::vat_lines::LangueTaux;
use rust_decimal::Decimal;
use std::collections::HashMap;
use thiserror::Error;

/// QR Bill payload + PDF input — the full data required to emit a Swiss QR Bill.
#[derive(Debug, Clone)]
pub struct QrBillData {
    /// IBAN or QR-IBAN, 21 characters, without spaces. Country code must be CH or LI.
    pub creditor_iban: String,
    /// Creditor address block (SIX type K).
    pub creditor: Address,
    /// Ultimate debtor address block (always `Some` in v0.1 — no "au porteur" support).
    pub ultimate_debtor: Option<Address>,
    /// Amount to be paid. `None` = open amount (not supported in v0.1 — always `Some`).
    pub amount: Option<Decimal>,
    /// Currency — `CHF` or `EUR`.
    pub currency: Currency,
    /// Reference type + value. QRR (27 digits) for QR-IBAN, None otherwise in v0.1.
    pub reference: Reference,
    /// Free-form message to the debtor, ≤140 chars.
    pub unstructured_message: Option<String>,
    /// Structured billing information, ≤140 chars — left `None` in v0.1.
    pub billing_information: Option<String>,
}

/// SIX QR Bill address block. Supports both type **K** (Combined, deprecated by
/// SIX 21.11.2025) and type **S** (Structured, now mandatory for generation).
///
/// The 4 free-text data elements map to SIX payload positions per `address_type`:
///
/// | field         | type S (Structured)   | type K (Combined)       |
/// |---------------|-----------------------|-------------------------|
/// | `line1`       | street name (≤70)     | address line 1 (≤70)    |
/// | `line2`       | building number (≤16) | address line 2 (≤70)    |
/// | `postal_code` | postal code / NPA(≤16)| *empty*                 |
/// | `town`        | town / locality (≤35) | *empty*                 |
#[derive(Debug, Clone)]
pub struct Address {
    pub address_type: AddressType,
    /// Name, ≤70 chars.
    pub name: String,
    /// SIX element 3 — street name (type S) or free-form line 1 (type K).
    pub line1: String,
    /// SIX element 4 — building number (type S, ≤16) or free-form line 2 (type K).
    pub line2: String,
    /// SIX element 5 — postal code (type S only; empty for type K).
    pub postal_code: String,
    /// SIX element 6 — town / locality (type S only; empty for type K).
    pub town: String,
    /// SIX element 7 — ISO-3166-1 alpha-2 country code (e.g. "CH", "LI").
    pub country: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressType {
    /// Combined — 2 free-form address lines (deprecated by SIX 21.11.2025).
    Combined,
    /// Structured — separate street / building / postal / town fields.
    /// Mandatory format for QR-bill generation since SIX 21.11.2025.
    Structured,
}

impl AddressType {
    pub fn code(self) -> &'static str {
        match self {
            AddressType::Combined => "K",
            AddressType::Structured => "S",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Chf,
    Eur,
}

impl Currency {
    pub fn code(self) -> &'static str {
        match self {
            Currency::Chf => "CHF",
            Currency::Eur => "EUR",
        }
    }
}

/// Reference type — SIX 2.2 §3. SCOR not supported in v0.1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// QR-Reference (27 digits, mod-10 recursive checksum).
    Qrr(String),
    /// No reference — `Tp = NON`, `Ref` empty.
    None,
}

impl Reference {
    pub fn tp_code(&self) -> &'static str {
        match self {
            Reference::Qrr(_) => "QRR",
            Reference::None => "NON",
        }
    }

    pub fn ref_value(&self) -> &str {
        match self {
            Reference::Qrr(s) => s.as_str(),
            Reference::None => "",
        }
    }
}

/// Invoice part of the PDF (top section, above the QR Bill).
#[derive(Debug, Clone)]
pub struct InvoicePdfData {
    pub invoice_number: String,
    pub invoice_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    pub creditor_name: String,
    pub creditor_address_lines: Vec<String>,
    /// Formatted IDE number, e.g. "CHE-123.456.789".
    pub creditor_ide: Option<String>,
    /// Coordonnées de contact de l'émetteur (Story 16-3a, #151), rendues sous
    /// l'IDE. `None` ⇒ la ligne n'est pas dessinée et le curseur ne descend
    /// pas — même patron conditionnel que `creditor_ide`.
    pub creditor_phone: Option<String>,
    pub creditor_email: Option<String>,
    pub creditor_website: Option<String>,
    pub debtor_name: String,
    pub debtor_address_lines: Vec<String>,
    /// Numéro de client du destinataire (Story 16-3b, #151), rendu dans le bloc
    /// métadonnées de DROITE, entre le n° de facture et la date. `None` ⇒ la
    /// ligne n'est pas dessinée et le curseur ne descend pas — même patron
    /// conditionnel qu'`origin_reference`.
    ///
    /// ⚠️ Résolu depuis le CONTACT à la génération (D5), jamais dénormalisé sur
    /// la facture : un changement doit se refléter sur les PDF régénérés.
    pub debtor_client_number: Option<String>,
    pub lines: Vec<InvoiceLinePdf>,
    /// Story 85-6 (AC-1) — **le pied** du document (`kesh_core::accounting::pied`,
    /// Story 85-3), construit **une fois** par l'appelant selon la règle de la
    /// pièce, arrondi figé : net, TVA par taux avec sa base, brut. Le rendu le
    /// lit sans rien recalculer ni agréger ; seuls ses taux strictement positifs
    /// s'impriment ([`Pied::taux_positifs`]). Ses codes (`par_code`) disent si la
    /// pièce est codée (format du pied, AC-5).
    pub pied: Pied,
    /// Story 85-6 (AC-7 à AC-9) — les mentions de TVA, **déjà résolues** par
    /// l'appelant (`kesh_core::accounting::mentions_tva::mentions_du_document` :
    /// statut à la date du document, codes des lignes, pays et numéro figés),
    /// ordonnées, autoliquidation comprise. Vide : aucune mention.
    pub mentions: Vec<MentionTva>,
    /// Story 85-6 (AC-11) — le numéro TVA de la société, **déjà mis en forme**
    /// avec le suffixe de la langue (`CHE-123.456.789 TVA`), `Some` seulement à
    /// une date assujettie. Remplace la ligne *IDE* si l'émetteur en a une, va
    /// sinon dans le bloc de droite.
    pub creditor_vat_number: Option<String>,
    /// Story 85-6 (AC-10) — le numéro TVA figé du client, **déjà mis en forme**
    /// (numéro suisse : `CHE-…` et suffixe ; autre : tel qu'il est stocké).
    pub debtor_vat_number: Option<String>,
    /// Story 85-6 (AC-10) — le pays figé du client (code ISO), imprimé dans le
    /// bloc de droite s'il est connu et hors du territoire suisse.
    pub supply_country: Option<String>,
    // Story 85-6 (C-6-16) : l'arrondi aux 5 centimes et le total ne sont plus des champs
    // à part — ils se lisent sur le pied (`pied.arrondi`, figé à la validation ; non nul,
    // il fait apparaître le pied même sans TVA ; `pied.total`, arrondi compris).
    pub currency: Currency,
    /// Référence à la facture d'origine, affichée uniquement sur les avoirs
    /// (Story 12.1). `None` pour une facture normale (pas de régression).
    pub origin_reference: Option<String>,
    /// Story 25-4-b2 (#416) — `Some` fait du document un **rappel** : titre
    /// « Rappel », et sous le total, ce qui est déjà réglé, le reste à payer et
    /// les frais de rappel. `None` pour une facture ou un avoir (pas de
    /// régression). Même patron conditionnel qu'`origin_reference`.
    pub reminder: Option<ReminderPdf>,
    /// Story fix-2218 — la colonne TVA s'imprime-t-elle ? **Déjà résolu** par
    /// l'appelant (`kesh_core::accounting::mentions_tva::colonne_tva_imprimee` :
    /// société hors inscription à la date qui fait foi et aucun taux positif →
    /// `false`). À `false`, ni l'en-tête `invoice-pdf-vat` ni le taux des lignes
    /// ne se dessinent, sur toutes les pages ; aucune autre colonne ne bouge et
    /// la pagination ne change pas. Champ **obligatoire**, sans défaut : un site
    /// oublié ne compile pas.
    pub colonne_tva: bool,
}

/// Les montants d'un rappel (Story 25-4-b2, #416), **déjà calculés et arrondis**
/// par l'appelant — le crate reste présentationnel.
///
/// La QR du rappel porte `amount_due + fees` (Story 67-1a, D10) : les frais non
/// encaissés s'encaissent avec le reste dû, l'excédent allant au produit des frais.
/// C'est à l'appelant de passer ce montant dans `QrBillData::amount`.
#[derive(Debug, Clone)]
pub struct ReminderPdf {
    /// Total des règlements enregistrés. Nul ⇒ les lignes « déjà réglé » et
    /// « reste à payer » ne s'affichent pas : le total **est** le reste.
    pub amount_settled: Decimal,
    /// Reste dû, arrondi au centime.
    pub amount_due: Decimal,
    /// Frais de rappel non encaissés, compris dans la QR. Nuls ⇒ ni ligne de
    /// frais, ni mention.
    pub fees: Decimal,
}

/// Le type d'une ligne du PDF (Story 49-1b, #1242) : ce que le tableau des lignes en dessine.
///
/// Propre à `kesh-qrbill`, qui ne dépend pas de `kesh-db` (DD-14) : l'appelant traduit son
/// propre type de ligne vers celui-ci, par un `match` exhaustif.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinePdfKind {
    /// Ligne chiffrée : description (entière, coupée à 87 mm sur plusieurs rangées si besoin),
    /// quantité, prix unitaire, taux de TVA et total, dans leurs colonnes, sur la première
    /// rangée.
    Priced,
    /// Commentaire : le texte seul, sur toute la largeur du tableau, coupé en lignes aux
    /// frontières de mots, sans rien tronquer ni aucune colonne chiffrée.
    Comment,
    /// Titre de section : rendu **exactement comme un commentaire** en 0.20.0 ; sa mise en
    /// évidence est l'objet de la Story 49-3.
    Heading,
}

#[derive(Debug, Clone)]
pub struct InvoiceLinePdf {
    /// Le type de la ligne (Story 49-1b) : il décide de son dessin. Obligatoire, sans
    /// défaut — un champ oublié ne doit pas passer en silence pour une ligne chiffrée.
    pub kind: LinePdfKind,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    /// VAT rate in percent (e.g. 7.70 for 7.7%).
    pub vat_rate: Decimal,
    pub line_total: Decimal,
}

/// Injected translations — the crate has no direct dependency on `kesh-i18n`.
///
/// The API caller fills this HashMap with already-translated strings keyed by
/// stable identifiers (see [`I18N_KEYS`] below). Missing keys fall back to their
/// English default (best-effort, tests should never hit fallback).
///
/// Story 85-6 (AC-13) — porte aussi la **langue des taux** ([`LangueTaux`]),
/// remplie par l'appelant depuis sa `Locale` (`kesh-api`, `langue_taux`) : tout
/// taux du PDF s'écrit par `format_vat_rate` dans cette langue. Par défaut
/// l'anglais, langue des replis de [`DEFAULT_EN`].
#[derive(Debug, Clone)]
pub struct QrBillI18n {
    pub entries: HashMap<&'static str, String>,
    pub langue_taux: LangueTaux,
}

impl Default for QrBillI18n {
    fn default() -> Self {
        Self::new(HashMap::new())
    }
}

impl QrBillI18n {
    /// Des libellés, taux écrits en anglais (la langue des replis).
    pub fn new(entries: HashMap<&'static str, String>) -> Self {
        Self {
            entries,
            langue_taux: LangueTaux::En,
        }
    }

    /// Le même jeu de libellés, taux écrits dans `langue` (Story 85-6).
    pub fn avec_langue_taux(mut self, langue: LangueTaux) -> Self {
        self.langue_taux = langue;
        self
    }

    /// Les libellés du PDF tirés du texte d'un `messages.ftl` de `kesh-i18n` : chaque ligne
    /// `clé = valeur` dont la clé est dans [`I18N_KEYS`] ; les valeurs de ces clés tiennent
    /// sur une ligne. Réservé aux tests et à l'exemple de capture (Story 36-12a, revue P1,
    /// B-3) : la production passe par `kesh-i18n`.
    #[doc(hidden)]
    pub fn depuis_ftl(ftl: &str) -> Self {
        let mut entries = HashMap::new();
        for ligne in ftl.lines() {
            if let Some((cle, valeur)) = ligne.split_once(" = ")
                && let Some(cle) = I18N_KEYS.iter().find(|k| **k == cle.trim())
            {
                entries.insert(*cle, valeur.trim().to_string());
            }
        }
        Self::new(entries)
    }

    pub fn get(&self, key: &'static str) -> &str {
        if let Some(v) = self.entries.get(key) {
            return v.as_str();
        }
        match I18N_KEYS.iter().position(|k| *k == key) {
            Some(idx) => DEFAULT_EN[idx],
            None => {
                // M1-Blind (review pass 1 G2 C) : pas d'IO stderr depuis une lib
                // publiable. `debug_assert!` panique en debug ; en release on
                // retourne silencieusement la clé (le caller reverra le raw key
                // dans le PDF, ce qui rend le bug visible sans polluer stderr).
                debug_assert!(false, "QrBillI18n::get called with unknown key: {key}");
                key
            }
        }
    }
}

/// Stable i18n keys used by the generator. Keep in sync with `DEFAULT_EN`.
pub const I18N_KEYS: &[&str] = &[
    "invoice-pdf-title",
    "invoice-pdf-date",
    "invoice-pdf-due-date",
    "invoice-pdf-number",
    "invoice-pdf-ide",
    "invoice-pdf-recipient",
    "invoice-pdf-description",
    "invoice-pdf-quantity",
    "invoice-pdf-unit-price",
    "invoice-pdf-vat",
    "invoice-pdf-line-total",
    "invoice-pdf-total",
    "invoice-pdf-total-ttc",
    "invoice-pdf-payment-terms",
    "invoice-pdf-qr-section-payment",
    "invoice-pdf-qr-section-receipt",
    "invoice-pdf-qr-account",
    "invoice-pdf-qr-reference",
    "invoice-pdf-qr-additional-info",
    "invoice-pdf-qr-payable-by",
    "invoice-pdf-qr-currency",
    "invoice-pdf-qr-amount",
    "invoice-pdf-qr-acceptance-point",
    "invoice-pdf-qr-separate-before-paying",
    // Story 12.1 — référence à la facture d'origine (avoirs uniquement).
    "invoice-pdf-origin-reference",
    // Story 16-3a (#151) — coordonnées de contact de l'émetteur.
    //
    // ⚠️ Toute clé ajoutée ici DOIT l'être à la MÊME POSITION dans `DEFAULT_EN` :
    // `get()` résout son repli par `DEFAULT_EN[idx]`. L'appariement positionnel
    // est à la charge du mainteneur — l'assertion de compilation plus bas
    // n'attrape QUE les longueurs divergentes, pas un décalage à longueurs
    // égales (cf. son doc-comment).
    "invoice-pdf-phone",
    "invoice-pdf-email",
    "invoice-pdf-website",
    // Story 16-3b (#151) — numéro de client du destinataire. Ajoutée EN FIN,
    // seul filet contre le décalage d'appariement (cf. le doc-comment de
    // l'assertion ci-dessous).
    "invoice-pdf-client-number",
    // Story 25-4-b2 (#416) — le rappel. Ajoutées EN FIN, mêmes positions que
    // dans `DEFAULT_EN`.
    "invoice-pdf-reminder-title",
    "invoice-pdf-settled",
    "invoice-pdf-amount-due",
    "invoice-pdf-reminder-fees",
    "invoice-pdf-reminder-fees-note",
    // Story 25-4-c4-b (#494) — la ligne d'arrondi à 5 centimes. EN FIN.
    "invoice-pdf-rounding",
    // Story 85-6 — le pied, les numéros TVA, le pays et les mentions. Insérées
    // AVANT `invoice-pdf-specimen`, qui reste la dernière (tests/specimen.rs),
    // aux MÊMES POSITIONS que dans `DEFAULT_EN`.
    "invoice-pdf-net",
    "invoice-pdf-gross",
    "invoice-pdf-vat-on",
    "invoice-pdf-company-vat-number",
    "invoice-pdf-customer-vat-number",
    "invoice-pdf-country",
    "invoice-pdf-mention-exempt",
    "invoice-pdf-mention-abroad",
    "invoice-pdf-mention-reverse-charge",
    "invoice-pdf-mention-reporting-procedure",
    "invoice-pdf-mention-excluded",
    // Story 66-1a (#1771) — le filigrane du spécimen de l'e-mail d'essai. EN FIN.
    "invoice-pdf-specimen",
    // fix-1374 (#1374, D7, D8) — numéro de page et report du sous-total. EN FIN.
    "invoice-pdf-page",
    "invoice-pdf-carried-forward",
    "invoice-pdf-brought-forward",
];

/// ⚠️ Invariant tenu **à la compilation** : `I18N_KEYS` et `DEFAULT_EN` ont
/// exactement la même longueur. `get()` résout son repli par `DEFAULT_EN[idx]`
/// **sans borne-check** — une longueur divergente ferait paniquer le rendu, en
/// debug comme en release. Le commentaire l'annonçait sans le tenir ; cette
/// assertion échoue désormais au `cargo build`, pas au premier PDF.
/// *(Revue de code, passe 3.)*
///
/// ⚠️ Ce qu'elle ne tient PAS : l'**appariement** clé ↔ traduction. Insérer une
/// clé au milieu de l'une et ailleurs dans l'autre laisse les longueurs égales,
/// passe `cargo build`, et décale silencieusement le repli de toutes les
/// entrées suivantes. Aucune vérification statique ne peut apparier une clé à
/// sa traduction ; l'ordre reste à la charge du mainteneur, et le seul filet
/// est d'ajouter toute nouvelle clé **en fin** des deux tableaux. Aggravé par
/// les fixtures à `HashMap` vide, qui traversent toutes `DEFAULT_EN`.
/// *(Revue de code, passe 6 — le doc-comment prêtait à l'assertion une garantie
/// de position qu'elle n'a jamais eue.)*
const _: () = assert!(
    I18N_KEYS.len() == DEFAULT_EN.len(),
    "I18N_KEYS et DEFAULT_EN doivent avoir la même longueur"
);

/// English fallback for each key (same ordering as `I18N_KEYS`).
const DEFAULT_EN: &[&str] = &[
    "Invoice",
    "Date",
    "Due date",
    "Invoice number",
    "VAT ID",
    "Recipient",
    "Description",
    "Qty",
    "Unit price",
    "VAT",
    "Total",
    "Total",
    "Total (incl. VAT)",
    "Payment terms",
    "Payment part",
    "Receipt",
    "Account / Payable to",
    "Reference",
    "Additional information",
    "Payable by",
    "Currency",
    "Amount",
    "Acceptance point",
    "Separate before paying in",
    "Original invoice",
    // Story 16-3a (#151) — MÊME ORDRE que les trois dernières de `I18N_KEYS`.
    "Phone",
    "Email",
    "Web",
    // Story 16-3b (#151) — MÊME POSITION que la dernière de `I18N_KEYS`.
    "Client no.",
    // Story 25-4-b2 (#416) — MÊMES POSITIONS que les cinq dernières de `I18N_KEYS`.
    "Reminder",
    "Already paid",
    "Amount due",
    "Reminder fees",
    // ⚠️ Story 67-1a (D10) : depuis la v0.24.0, la QR d'un rappel COMPREND les frais
    // non encaissés, et les quatre catalogues de `kesh-i18n` le disent. Ce repli
    // anglais, que la production ne lit pas (elle passe toujours le catalogue),
    // garde l'ancienne phrase : le scénario S5 de `tests/rendu_avant_apres.rs` est
    // une référence gelée qui la contient ; la changer demande une nouvelle capture.
    "Reminder fees are not included in the payment slip.",
    "Rounding",
    // Story 85-6 — MÊMES POSITIONS que les onze clés de `I18N_KEYS`.
    "Net",
    "Gross",
    "on",
    "VAT No.",
    "Customer VAT No.",
    "Country",
    "Supply exempt from Swiss VAT (art. 23 or 107 VAT Act)",
    "Supply made abroad, not subject to Swiss VAT",
    "Reverse charge",
    "Transfer under the notification procedure (art. 38 VAT Act)",
    "Supply excluded from the scope of VAT (art. 21 VAT Act)",
    // Story 66-1a (#1771) — MÊME POSITION que la dernière de `I18N_KEYS`.
    "SPECIMEN",
    // fix-1374 (#1374) — MÊMES POSITIONS que les trois dernières de `I18N_KEYS`.
    "Page",
    "Carried forward",
    "Brought forward",
];

#[derive(Debug, Error)]
pub enum QrBillError {
    #[error("IBAN invalide: {0}")]
    InvalidIban(String),
    #[error("QR-IBAN invalide: {0}")]
    InvalidQrIban(String),
    /// IBAN **bien formé** d'un pays que la QR-facture n'admet pas (seuls CH et LI
    /// le sont, SIX 2.2). Porte le code pays. Distinct de [`Self::InvalidIban`] :
    /// l'IBAN n'est pas « invalide », il n'est pas admis ici (#1102).
    #[error("IBAN d'un pays non admis: {0} (CH/LI uniquement)")]
    IbanPaysNonAdmis(String),
    /// QR-IBAN (IID 30000-31999) fourni sans référence QRR : combinaison interdite
    /// par SIX 2.2 §3.3. Distinct de [`Self::InvalidIban`] (#1102).
    #[error("QR-IBAN fourni sans référence QRR — combinaison interdite SIX §3.3")]
    QrIbanSansReference,
    #[error("Référence QRR invalide: {0}")]
    InvalidQrr(String),
    #[error("Champ {field} trop long (max {max}, got {got})")]
    FieldTooLong {
        field: &'static str,
        max: usize,
        got: usize,
    },
    #[error("Champ {0} vide (requis)")]
    FieldEmpty(&'static str),
    #[error("Montant invalide: {0}")]
    InvalidAmount(String),
    #[error("Devise invalide: {0}")]
    InvalidCurrency(String),
    #[error("Code pays invalide: {0} (attendu ISO-3166-1 alpha-2)")]
    InvalidCountry(String),
    #[error(
        "Champ {field} contient un caractère non autorisé par la directive QR-facture (§ 4.1.1): U+{codepoint:04X}"
    )]
    InvalidCharset { field: &'static str, codepoint: u32 },
    #[error("Erreur génération PDF: {0}")]
    PdfGeneration(String),

    /// fix-1374 (#1374, D9, D10) — le seul refus de la pagination : la ligne de rang
    /// `ligne` (depuis 1) imprime `besoin` lignes, une page de suite vide n'en offre que
    /// `place`. Le document se rend sinon sur autant de pages qu'il en faut. Distinct de
    /// `PdfGeneration` : le handler HTTP le mappe en **400** actionnable, non en 500.
    #[error("la ligne {ligne} imprime {besoin} lignes, une page en offre {place}")]
    LigneHorsPage {
        ligne: usize,
        besoin: usize,
        place: usize,
    },

    /// Le bloc d'en-tête (émetteur + destinataire) déborde sur le tableau des
    /// lignes (Story 16-3a, #151). Le `f32` = ordonnée atteinte, en mm.
    ///
    /// ⚠️ Garde **symétrique** de la garde du bas de page : le tableau démarre à une
    /// ordonnée **constante** que rien ne repousse, si bien qu'un en-tête trop haut le
    /// chevauchait **en silence**.
    #[error("l'en-tête déborde sur le tableau des lignes (y = {0} mm)")]
    HeaderOverflow(f32),
    /// Payload SPC malformé (en-tête absent, type de référence inconnu, structure invalide).
    /// Mappé `INVALID_SPC_PAYLOAD` par la couche d'import (Story 12-5).
    #[error("Payload SPC invalide: {0}")]
    InvalidPayload(String),
}
