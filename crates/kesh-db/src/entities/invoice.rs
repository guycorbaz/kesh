//! Entités `Invoice` et `InvoiceLine` (Story 5.1 — FR31, FR32).
//!
//! Les lignes snapshotent `description`, `unit_price`, `vat_rate` au moment
//! de la création : modifier un produit catalogue ne doit PAS altérer une
//! facture existante. Le catalogue n'est qu'un accélérateur de saisie.
//!
//! `total_amount` est recalculé et persisté par le repository à chaque
//! mutation (source de vérité = lignes).

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::{PriceType, VatRounding};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::LineType;
use super::lease::{LeaseKind, LeaseLineNature};

/// L'origine du PDF d'une facture (Story 115-1, refs #1609), colonne
/// `invoices.pdf_origin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PdfOrigin {
    /// Kesh rend le PDF et le fige.
    #[default]
    Kesh,
    /// La facture a été émise hors de Kesh : son PDF est celui que le client a
    /// reçu, gardé tel quel. Kesh ne rend jamais le sien.
    External,
}

impl PdfOrigin {
    /// Valeur en base et au HTTP.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kesh => "kesh",
            Self::External => "external",
        }
    }
}

/// Lecture de la colonne par `#[sqlx(try_from = "String")]`.
impl TryFrom<String> for PdfOrigin {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.as_str() {
            "kesh" => Ok(Self::Kesh),
            "external" => Ok(Self::External),
            autre => Err(format!("origine de PDF inconnue : {autre}")),
        }
    }
}

/// Facture persistée (entête).
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Invoice {
    pub id: i64,
    pub company_id: i64,
    pub contact_id: i64,
    pub invoice_number: Option<String>,
    pub status: String,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    pub total_amount: Decimal,
    /// Écart d'arrondi à 5 centimes du total TTC, **figé à la validation**
    /// (Story 25-4-c4-a, #494) : positif quand le total monte, négatif quand il
    /// descend, `0` pour un brouillon ou une pièce émise sans arrondi.
    pub rounding_amount: Decimal,
    /// Référence vers l'écriture comptable générée à la validation (Story 5.2).
    /// NULL tant que la facture est en brouillon.
    pub journal_entry_id: Option<i64>,
    /// Date du règlement qui a soldé la facture, **posée à minuit** — la
    /// `settled_on` du règlement, du passage en perte ou du rapprochement
    /// (`invoice_settlements_write.rs`, `routes/reconciliation.rs`) : une date de
    /// pièce, non un instant ; sa `.date()` est la date du règlement, sans
    /// conversion de fuseau. Une facture marquée payée avant l'arrivée des lignes
    /// de règlement (v0.12.0), porte l'heure qu'on lui avait donnée : l'instant UTC
    /// du marquage par l'API sans date, l'heure envoyée par l'API avec une date,
    /// midi (`T12:00:00`) du jour choisi par l'interface.
    /// NULL = non soldée. Ne peut être posée que sur `status = 'validated'`
    /// (CHECK DB).
    pub paid_at: Option<NaiveDateTime>,
    /// Horodate du dernier envoi par e-mail (Story 20-3b1). NULL = jamais
    /// envoyée. Le renvoi écrase la valeur (chaque envoi est audité).
    pub emailed_at: Option<NaiveDateTime>,
    /// Destinataire du dernier envoi (snapshot de `contacts.email` au moment
    /// de l'envoi, Story 20-3b1).
    pub emailed_to: Option<String>,
    /// Projet analytique document-level (Epic 19, Story 19-4). Propagé sur
    /// toutes les lignes de l'écriture de vente à la validation, hérité par
    /// la contre-passation d'avoir. `None` = pas de projet.
    pub project_id: Option<i64>,
    /// Suspension des rappels débiteurs (Story 21-5a). NULL = non suspendue.
    /// Une facture suspendue sort de la liste « à rappeler » mais reste dans la
    /// balance âgée et l'échéancier (invariant anti-dissimulation, item 10 epic-21).
    pub dunning_paused_at: Option<NaiveDateTime>,
    /// Note optionnelle accompagnant la suspension (posée à la pause, remise à
    /// NULL à la reprise).
    pub dunning_paused_note: Option<String>,
    /// Story 25-6-b (#387) — le PDF **figé** : chemin relatif à
    /// `KESH_DOCUMENTS_DIR`, empreinte SHA-256, instant du gel et langue. Les
    /// quatre sont nuls (non figée) ou tous renseignés (CHECK
    /// `chk_invoices_frozen_pdf`). Le gel ne touche pas `version`.
    pub pdf_storage_path: Option<String>,
    pub pdf_sha256: Option<String>,
    pub pdf_frozen_at: Option<NaiveDateTime>,
    pub pdf_language: Option<String>,
    /// Story 115-1 — l'origine du PDF. `External` peut précéder le PDF
    /// lui-même : la colonne dit qui l'émet, non s'il est présent.
    #[sqlx(try_from = "String")]
    #[serde(default)]
    pub pdf_origin: PdfOrigin,
    /// Story 115-3b (#1609) — l'empreinte SHA-256 de la demande normalisée d'une
    /// facture **créée comme émise ailleurs** ; `None` pour une facture de Kesh,
    /// même si elle a reçu son PDF d'origine. Présente, elle s'accompagne des deux
    /// montants (CHECK `chk_invoices_external`). Les quatre champs ne se
    /// corrigent pas et survivent à la dévalidation.
    #[serde(default)]
    pub external_request_sha256: Option<String>,
    /// Total TVA comprise de l'original.
    #[serde(default)]
    pub external_total: Option<Decimal>,
    /// TVA de l'original.
    #[serde(default)]
    pub external_vat_total: Option<Decimal>,
    /// Référence de paiement de l'original, gardée telle quelle.
    #[serde(default)]
    pub external_payment_reference: Option<String>,
    /// Règle d'arrondi de la TVA, **figée sur la pièce** (Story 85-2, C-0-6) :
    /// écrite par l'`INSERT` seulement, jamais par l'`UPDATE` d'un brouillon
    /// (`InvoiceUpdate` n'a pas ce champ, C-2-6). `per_line` pour les pièces
    /// d'avant l'Epic 85.
    #[sqlx(try_from = "String")]
    #[serde(default)]
    pub vat_rounding: VatRounding,
    /// Pays du client ou de consommation (ISO 3166-1 alpha-2), figé à la
    /// validation (85-4a) ; `None` pour un brouillon et les pièces d'avant.
    pub supply_country: Option<String>,
    /// Numéro TVA du client, figé à la validation (85-4a).
    pub customer_vat_number: Option<String>,
    /// Story 85-6b1 — la case « autoliquidation par le preneur » : `None` =
    /// suivre la proposition (brouillon ; facture validée avant la story, lue
    /// décochée) ; sinon le choix du brouillon ou la valeur **figée** à la
    /// validation, gardée à la dévalidation (C-6b-6).
    pub reverse_charge: Option<bool>,
    /// Le bail que facture la pièce (Story 80-5a) ; `None` pour toute autre
    /// facture. Les quatre colonnes sont toutes posées ou toutes nulles
    /// (`chk_invoices_lease_all_or_none`), et ne se posent qu'à la création
    /// (`invoices::create_for_lease`).
    pub lease_id: Option<i64>,
    /// Loyer ou décompte.
    pub lease_kind: Option<LeaseKind>,
    /// Premier jour de la période facturée.
    pub lease_period_start: Option<NaiveDate>,
    /// Dernier jour de la période facturée.
    pub lease_period_end: Option<NaiveDate>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

/// Ligne de facture persistée.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceLine {
    pub id: i64,
    pub invoice_id: i64,
    pub position: i32,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    pub line_total: Decimal,
    /// Compte de produit de la ligne (Story 16-1a, #152 / CR #265).
    ///
    /// `None` sur un **brouillon** signifie « utiliser le compte de produit
    /// par défaut de la société au moment de la validation » (liaison tardive,
    /// décision D2) — on ne fige pas le défaut à la création, sinon le
    /// brouillon suivrait une configuration périmée.
    ///
    /// À la **validation**, `validate_invoice` matérialise le compte effectif
    /// ici : une facture validée par ce binaire ne porte donc plus `None`. Les
    /// factures validées **avant** le déploiement de 16-1a ont été reprises par
    /// le backfill de la Story 16-1a-bis, qui leur a posé le compte que leur
    /// écriture avait réellement crédité. Il ne subsiste `None` que sur les
    /// pièces dont l'écriture a été retouchée à la main — que le backfill
    /// refuse délibérément d'interpréter (D-B2) — et sur les factures
    /// `cancelled`, qu'il exclut (D-B5).
    pub revenue_account_id: Option<i64>,
    /// Type de la ligne (Story 49-1a). Toute ligne d'avant la 0.20.0 est
    /// `priced` ; une ligne `comment` ou `heading` porte des valeurs neutres
    /// (quantité, prix, taux, total à zéro, compte `None`), contrainte en base.
    pub line_type: LineType,
    /// Code TVA copié sur la ligne (Story 85-2) ; `None` sur une ligne non
    /// chiffrée (contrainte `chk_invoice_lines_unpriced_no_vat_code`) et sur
    /// les lignes d'avant l'Epic 85.
    pub vat_code_id: Option<i64>,
    /// Type du prix saisi, hors taxe ou taxe comprise (Story 85-2).
    #[sqlx(try_from = "String")]
    #[serde(default)]
    pub price_type: PriceType,
    /// Nature de la ligne d'une facture de bail (Story 80-5a) ; `None` ailleurs.
    ///
    /// Une nature n'existe que sur une facture liée : seule
    /// `invoices::create_for_lease` en pose, et la modification d'un brouillon lié
    /// les garde. **La base ne le garantit pas** (la règle porte sur deux tables).
    pub lease_nature: Option<LeaseLineNature>,
    pub created_at: NaiveDateTime,
}

/// Données de création d'une ligne (sans `position` ni `line_total` —
/// calculés par le repository).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewInvoiceLine {
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub vat_rate: Decimal,
    /// Compte de produit choisi pour cette ligne. `None` = repli sur le compte
    /// de produit par défaut de la société (Story 16-1a, D1/D2).
    pub revenue_account_id: Option<i64>,
    /// Type de la ligne (Story 49-1a), `priced` par défaut. Une ligne
    /// `comment` ou `heading` doit porter des valeurs neutres : le dépôt la
    /// refuse sinon (`DbError::Invariant`, D10), sans normaliser en silence.
    #[serde(default)]
    pub line_type: LineType,
    /// Code TVA de la ligne (Story 85-2), `None` par défaut. Aucune règle au
    /// dépôt (proposition et contrôles : 85-4a).
    #[serde(default)]
    pub vat_code_id: Option<i64>,
    /// Type du prix saisi (Story 85-2), `net` par défaut.
    #[serde(default)]
    pub price_type: PriceType,
}

/// Ce qu'une facture **émise ailleurs** apporte à sa création (Story 115-3b), à
/// côté de [`NewInvoice`], déjà validé par l'appelant.
#[derive(Debug, Clone)]
pub struct ExternalOriginal {
    /// Le numéro imprimé, bords rognés.
    pub number: String,
    pub total: Decimal,
    pub vat_total: Decimal,
    pub payment_reference: Option<String>,
    /// La règle d'arrondi de l'original ; elle l'emporte sur celle des pièces
    /// neuves.
    pub vat_rounding: VatRounding,
    /// L'empreinte de la demande normalisée, en hexadécimal.
    pub request_sha256: String,
}

/// Données de création d'une facture. Le caller a déjà validé/normalisé.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewInvoice {
    pub company_id: i64,
    pub contact_id: i64,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    /// Projet analytique document-level (Epic 19, Story 19-4). Validé à la
    /// création (projet de la company, non archivé).
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Règle d'arrondi de la TVA, figée à la création (Story 85-2, C-0-6) ;
    /// `per_line` par défaut (la valeur des pièces d'avant l'Epic 85). Aucun
    /// `UPDATE` ne la réécrit (C-2-6).
    ///
    /// ⛔ Story 85-3 (AC-9, C-3-9) : **toute création neuve de production** —
    /// route `POST /api/v1/invoices`, données de démonstration, demain factures
    /// récurrentes et import de ventes par l'API — y passe
    /// `VatRounding::POUR_UNE_PIECE_NEUVE` (site unique du choix, `kesh-core`).
    /// Le défaut ne sert qu'aux fixtures de test qui attendent un total existant ;
    /// un garde (`kesh-db/tests/pied_regle_des_pieces_neuves.rs`) rougit si un
    /// fichier de production construit `NewInvoice` en `PerLine`.
    #[serde(default)]
    pub vat_rounding: VatRounding,
    /// Case « autoliquidation par le preneur » (Story 85-6b1) : `None` = suivre
    /// la proposition, écrit tel quel.
    #[serde(default)]
    pub reverse_charge: Option<bool>,
    pub lines: Vec<NewInvoiceLine>,
}

/// Données de modification d'une facture brouillon.
///
/// `version` est passée séparément au repository (pattern identique à
/// `products::update`). Les lignes remplacent entièrement les anciennes
/// (replace-all — voir Dev Notes).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvoiceUpdate {
    pub contact_id: i64,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub payment_terms: Option<String>,
    /// Projet analytique (Story 19-4). Validé seulement si la valeur change
    /// (grandfathering du tag inchangé — un projet archivé après la pose du
    /// tag ne bloque pas l'édition des autres champs du brouillon).
    #[serde(default)]
    pub project_id: Option<i64>,
    /// Case « autoliquidation par le preneur » (Story 85-6b1) : remplacement
    /// complet, `None` = suivre la proposition (C-6b-7).
    #[serde(default)]
    pub reverse_charge: Option<bool>,
    pub lines: Vec<NewInvoiceLine>,
}
