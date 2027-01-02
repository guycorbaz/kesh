//! Routes API réconciliation bancaire — Story 8-4 (FR44).
//!
//! - `GET /api/v1/reconciliation/proposals?bankAccountId={id}&limit={n}` —
//!   liste les propositions de matching pour les transactions `pending`
//!   du compte. Read-only, **pas de mutex**. Un crédit reçoit des factures
//!   client, un débit des factures fournisseur (Story 30-1b, #686).
//! - `POST /api/v1/reconciliation/accept` — accepte un batch de
//!   propositions sous mutex. Body : `{ bankAccountId, proposals:
//!   [{ bankTransactionId, invoiceId }] }`. Partial success via
//!   savepoints MariaDB. Émet dual audit (`reconciliation.accepted`
//!   + `invoice.paid`).
//! - `POST /api/v1/reconciliation/reject` — marque les transactions
//!   comme manuellement revues (`auto_match_rejected_at = NOW()`)
//!   sous mutex. Body : `{ bankAccountId, bankTransactionIds }`.
//! - `POST /api/v1/reconciliation/transactions/{id}/unreject` — annule le
//!   rejet d'une transaction (`auto_match_rejected_at = NULL`) sous mutex,
//!   sans corps, `204` ; la transaction redevient proposable (Story 28-5a,
//!   #526 — [`post_unreject_transaction`]).
//!
//! **Lots, Story 27-4 (#634)** : une transaction du lot introuvable
//! (supprimée avec son import, d'un autre compte ou d'une autre société),
//! rapprochée ou rejetée est refusée **par proposition** dans `failed[]`
//! (`200`), jamais en refusant le lot entier — § *Pattern batch* du
//! `CLAUDE.md`. Seuls restent globaux le corps invalide (dont plus de
//! `MAX_IN_CLAUSE_IDS` identifiants), le compte bancaire inconnu ou archivé
//! (`404`) et le verrou non obtenu (`409`).
//!
//! **Sub-router** : monté sous `comptable_routes` (lib.rs:90 pattern
//! 8-1b — RBAC `Comptable` requis).

use axum::Json;
use axum::extract::{Extension, FromRequest, Query, Request, State};
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use kesh_db::entities::LeaseKind;
use kesh_db::entities::audit_log::{Acteur, NewAuditLogEntry};
use kesh_db::entities::bank_account::BankAccountKind;
use kesh_db::entities::bank_transaction::{BankTransaction, BankTransactionStatus};
use kesh_db::entities::contact::Contact;
use kesh_db::entities::invoice::Invoice;
use kesh_db::errors::{ClaimSide, DbError};
use kesh_db::repositories::invoice_settlements::{ClaimSubject, GapAccountRole, PaymentAgainstDue};
use kesh_db::repositories::reconciliation::{
    InvoiceDateAllowance, InvoiceDateRefusal, InvoiceDateWindow, OpenRent,
    SupplierInvoiceInAccountBatch, UnderpaidRents, UnpaidInvoiceCandidate,
    invoice_exigibility_date, payment_date,
};
use kesh_db::repositories::supplier_invoices::{self, SupplierSettlementRefusal};
use kesh_db::repositories::{
    accounts as accounts_repo, audit_log, bank_accounts, company_dunning_settings,
    company_invoice_settings, contacts as contacts_repo, fiscal_years, invoice_reminders,
    invoice_settlements, journal_entries, letterings, projects,
    reconciliation as reconciliation_repo, reconciliation_rules, vat_transfert,
};
use kesh_qrbill::validation::{KeshQrrKind, QrrReading, read_qrr};
use kesh_reconciliation::mutex::with_account_locks_past_commit;
use kesh_reconciliation::{
    KnownContact, MatchScore, PreparedName, ReconciliationError, RentPayer, SplitDetail,
    build_journal_entry_for_counterparty, build_split_journal_entry, carries_kesh_qrr,
    propose_matches, reference_lue, rent_payer, rule_matches, validate_split_balance,
    with_account_lock_past_commit,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

use super::contrepartie_tva::{
    ChoixTva, CompteContrepartie, EchecCodage, UsageCodage, appliquer_codage, audit_tva,
    resoudre_codage_in_tx,
};
use crate::AppState;
use crate::dates_recues::borner_opt;
use crate::errors::AppError;

/// Un compte actif lu pour les candidats de règle : identifiant, numéro, nom,
/// imputable, devise, code TVA par défaut (Story 82-5a).
type CompteInfo = (i64, String, String, bool, Option<String>, Option<i64>);

/// La contrepartie d'une règle lue à l'acceptation : active, imputable, nom,
/// numéro, devise, code TVA par défaut (Story 82-5a).
type CompteContrepartieLu = (bool, bool, String, String, Option<String>, Option<i64>);
use crate::middleware::auth::CurrentUser;

/// Limite de résultats par défaut pour `GET /proposals`. Reflet frontend :
/// `PROPOSALS_DEFAULT_LIMIT` (`frontend/src/lib/features/reconciliation/
/// reconciliation.api.ts`, Story 29-9) — les deux valeurs se changent ensemble.
const DEFAULT_PROPOSALS_LIMIT: i64 = 100;

/// Cap maximum de la query param `limit` (M9 Pass 1 code review —
/// défense anti-DoS contre `?limit=999999`). Reflet frontend :
/// `PROPOSALS_MAX_LIMIT` (`reconciliation.api.ts`, Story 29-9), que l'écran
/// demande au plus. Figé par `get_proposals_limit_is_capped_at_500`.
const MAX_PROPOSALS_LIMIT: i64 = 500;

/// Tolérance du **paiement partiel** (5 centimes) au repo : une facture dont
/// le reste dû dépasse la transaction de 5 centimes au plus est candidate
/// (acceptée en règlement partiel, la facture reste ouverte pour la
/// différence). Réduit le candidate set sans accepter le mismatch (le helper
/// `propose_matches` reste binaire 0/1 sur amount, cf. L17/L21).
///
/// L'autre côté — le reste dû **inférieur** à la transaction — n'est pas une
/// tolérance : c'est la borne du trop-perçu,
/// `invoice_settlements::least_due_without_overpayment` (un demi-centime,
/// Story 29-6, #665), lue par `find_unpaid_invoices_for_window`.
const AMOUNT_TOLERANCE_HUNDREDTHS: i64 = 5;

/// Timeout `GET_LOCK` MariaDB pour les flows accept/reject (5s par
/// défaut, cf. spec §mutex-account + L36).
const LOCK_TIMEOUT_SECS: u32 = 5;

// ============================================================
// Response shapes (camelCase JSON pour le frontend)
// ============================================================

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GetProposalsResponse {
    pub proposals: Vec<ReconciliationProposal>,
    /// Indique si la query SQL a renvoyé `limit + 1` lignes (H6 Pass 1
    /// code review), sans probe count séparé. Depuis la Story 29-9 (#649),
    /// l'écran de réconciliation le lit : un avis sous la liste dit qu'il
    /// reste des transactions plus anciennes, et un bouton redemande la liste
    /// au plafond (`MAX_PROPOSALS_LIMIT`) ; au plafond, l'avis reste, sans
    /// bouton.
    pub has_more: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReconciliationProposal {
    pub bank_transaction_id: i64,
    pub transaction: TransactionSummary,
    pub candidates: Vec<ReconciliationCandidate>,
    /// Story 30-1b (#686, AC-b5) — pourquoi la ligne ne propose **rien**,
    /// quand c'est une décision et non une absence : `null` sinon (champ
    /// additif). Posée, elle va de pair avec `candidates` vide.
    pub notice: Option<ProposalNotice>,
    /// Story 34-4 (#828, AC-1) — ce qui, aux livres, ressemble déjà à la
    /// transaction (champ additif) : `null` quand elle n'a rien à quoi se
    /// rattacher (autre devise que celle du compte du grand livre — Story
    /// 38-11c1 —, montant nul), que le compte bancaire n'a pas de
    /// compte du grand livre ou qu'il est clos (le dialogue de rattachement y
    /// est refusé, revue P1 B1-3). L'écran en tire un avertissement et une
    /// confirmation. Depuis la Story 74-2 (#1596), le serveur refuse d'écrire
    /// la transaction quand `providerPostedCount > 0` (l'écriture d'un
    /// versement de prestataire lui est rattachable). Depuis #2370, il refuse
    /// aussi quand une écriture semblable existe et que la demande ne la nomme
    /// pas dans `acknowledgedEntryIds` ; ce refus-là se confirme.
    pub already_booked: Option<AlreadyBooked>,
    /// Story 116-6 (#223, AC-4) — le geste que la ligne demande avant d'être
    /// acceptée ([`row_review`]) ; `null` si rien ne fait doute. Champ additif.
    pub review: Option<ProposalReview>,
    /// Story 116-2c (#223, AC-7) — le client que désigne plutôt le nom du payeur, quand
    /// `review` vaut `rent_other_customer` ; `null` sinon. Champ additif.
    pub payer_customer_name: Option<String>,
    /// Story 116-2a (#223, AC-3) — trop de loyers sont ouverts pour les comparer
    /// tous à ce paiement (`UNDERPAID_RENTS_LIMIT`), et aucune facture client
    /// désignée par sa référence ou par un nom ferme n'est proposée : le loyer
    /// payé en moins peut manquer à la liste. Aucune règle d'affectation n'est
    /// alors proposée. Champ additif.
    pub rents_truncated: bool,
}

/// Story 34-4 (#828, AC-1, AC-2, AC-8) — les trois nombres du signal « déjà
/// comptabilisée », lus pour toute la page par
/// [`kesh_db::repositories::reconciliation_link::count_already_booked_for_page`] :
/// deux lectures par page, sur les mêmes textes SQL que les requêtes du
/// dialogue *Rattacher à une écriture existante* ; les deux premiers nombres
/// **égalent** les longueurs de ses deux listes (même compte du grand livre,
/// même tolérance ; égalité testée), le troisième compte, **parmi** les
/// écritures candidates (Story 34-11b), celles déjà rapprochées — forcément
/// d'une transaction de sens contraire d'un autre compte bancaire : l'écriture
/// d'un virement. Chacun vaut au plus 50.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlreadyBooked {
    pub settlement_count: usize,
    pub entry_count: usize,
    pub matched_elsewhere_count: usize,
    /// Story 74-2 (#1596, D5) — parmi les précédentes, les écritures de
    /// **versement de prestataire** (rapprochées d'une transaction d'un compte
    /// PayPal, Wise ou Stripe) ; positif si et seulement si `POST
    /// …/manual`, `…/split` et `…/accept` refusent la transaction
    /// (`RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`). Champ additif.
    pub provider_posted_count: usize,
    /// #2370 (D1) — les écritures que comptent les deux premiers nombres, sans
    /// doublon, par identifiant décroissant, 50 au plus : ce qu'une demande
    /// renvoie dans `acknowledgedEntryIds` pour dire qu'elle les a vues.
    /// `POST …/accept`, `…/manual` et `…/split` relisent cette liste au moment
    /// d'écrire. Champ additif.
    pub journal_entry_ids: Vec<i64>,
}

/// L'avis d'une ligne qui ne propose rien ; `code` dit lequel.
#[derive(Debug, Serialize)]
#[serde(
    tag = "code",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ProposalNotice {
    /// Story 30-1b (#686, AC-b5) — une facture fournisseur validée (`open`) au
    /// montant **exact** du débit est engagée dans un lot de paiement en cours
    /// **sur ce compte** ; proposer une autre facture (ou une règle) risquerait de
    /// régler deux fois une même dépense.
    SupplierInvoiceInPaymentBatch {
        supplier_invoice_id: i64,
        /// Le numéro de la facture chez le fournisseur ; nullable (l'écran affiche
        /// alors `#id`).
        supplier_invoice_number: Option<String>,
        /// Story 33-1b (#926) — le numéro interne, que dit l'avis.
        internal_number: Option<String>,
        payment_batch_id: i64,
    },
    /// Story 120-1 (#2092) — la référence QR du crédit désigne une facture client
    /// de la société : aucune règle ne s'applique. Posé seulement s'il ne reste
    /// aucune candidate, qu'une règle ait été écartée ou non.
    InvoiceDesignatedByReference(FactureDesignee),
}

/// La facture que désigne la référence QR d'un crédit ([`facture_designee`],
/// Story 120-1) : les champs de l'avis **et** du refus de la règle.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FactureDesignee {
    pub invoice_id: i64,
    /// `None` pour un brouillon jamais validé (l'écran affiche alors `#id`).
    pub invoice_number: Option<String>,
    pub invoice_state: EtatFactureDesignee,
}

/// L'état de la facture désignée, tel que l'écran le dit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EtatFactureDesignee {
    /// Validée, non soldée.
    Open,
    /// Soldée, par des règlements ou par *Solder le reste*.
    Paid,
    Draft,
    Cancelled,
}

impl From<Invoice> for FactureDesignee {
    fn from(f: Invoice) -> Self {
        let invoice_state = match f.status.as_str() {
            // Une facture annulée peut garder son `paid_at` : l'annulation l'emporte.
            "cancelled" => EtatFactureDesignee::Cancelled,
            "draft" => EtatFactureDesignee::Draft,
            _ if f.paid_at.is_some() => EtatFactureDesignee::Paid,
            _ => EtatFactureDesignee::Open,
        };
        Self {
            invoice_id: f.id,
            invoice_number: f.invoice_number,
            invoice_state,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionSummary {
    pub booking_date: chrono::NaiveDate,
    /// P-M7 Pass 1 code review : exposer `value_date` (Option<NaiveDate>)
    /// pour pré-remplir le champ datepicker du `ManualMatchModal` avec la
    /// date de valeur (si présente) plutôt que le booking_date. Camelcase
    /// JSON : `valueDate`.
    pub value_date: Option<chrono::NaiveDate>,
    pub amount: String,
    pub currency: String,
    pub counterparty_name: Option<String>,
    /// Story 116-5 (#223) — la communication du virement, texte brut du relevé ;
    /// vide s'il n'en donne pas. Champ additif.
    pub details: String,
}

/// Story 8-5b §api-response-shapes Pass 1 P-H6 — discriminator candidate
/// type. `Invoice` héritée 8-4 ; `Rule` nouveau 8-5b ; `SupplierInvoice`
/// (sérialisé `supplier_invoice`), Story 30-1b (#686) : une facture
/// fournisseur, proposée pour un **débit** seulement. `VatLiability`
/// (sérialisé `vat_liability`), Story tva4b-4 : une dette (débit) ou une
/// créance (crédit) envers l'administration fiscale — un décompte de TVA
/// déposé au montant confirmé (objet `vatLiability`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateType {
    Invoice,
    Rule,
    SupplierInvoice,
    VatLiability,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReconciliationCandidate {
    /// Story 8-5b — discriminator. Les fields ci-dessous sont Some/None
    /// selon ce type.
    pub candidate_type: CandidateType,
    // ----- Invoice candidate fields -----
    /// La facture **client** ; `None` pour une facture fournisseur et une règle.
    pub invoice_id: Option<i64>,
    /// Story 30-1b — la facture **fournisseur** ; `None` sinon. Pour une
    /// facture fournisseur, les champs `invoice_*` qui suivent portent son
    /// numéro (`supplier_invoice_number`), son TTC au centime, sa date ;
    /// `invoice_total_ttc` est `None` (le règlement fournisseur est binaire).
    pub supplier_invoice_id: Option<i64>,
    /// Story 30-1b (C-30-1-15) — le nom du client ou du fournisseur de la
    /// facture, rempli pour les **deux** sortes de factures ; `None` pour une
    /// règle, ou si le contact est introuvable.
    pub contact_name: Option<String>,
    pub invoice_number: Option<String>,
    /// Story 33-1b (#926) — le numéro interne d'une facture fournisseur ; `None` pour une
    /// facture cliente et une règle.
    pub internal_number: Option<String>,
    /// Montant à régler de la facture : son **reste dû** (#420, Story 25-4-c),
    /// le montant comparé à la transaction — le TTC tant que rien n'est réglé.
    pub invoice_amount: Option<String>,
    /// TTC de la facture, **seulement** si elle est déjà réglée en partie
    /// (reste dû ≠ TTC) — pour la mention « reste dû sur <TTC> » qui la fait
    /// reconnaître (Story 25-4-c, Q3). `None` sinon : rien à ajouter.
    pub invoice_total_ttc: Option<String>,
    pub invoice_date: Option<chrono::NaiveDate>,
    /// Story 101-9c (#2050, Q-l) — les frais de rappel **non encaissés** de la
    /// facture client, au centime (`"0.00"` sans frais) ; `None` (`null`) pour
    /// une facture fournisseur et une règle. Ajout au contrat, facultatif pour
    /// le client : l'écran y reconnaît un paiement « reste dû + frais exacts ».
    pub unpaid_reminder_fees: Option<String>,
    /// Story 116-6 (#223) — l'échéance de la facture client ; `None` si elle n'en
    /// a pas, et pour tout autre genre. Champ additif, comme les trois suivants.
    pub due_date: Option<chrono::NaiveDate>,
    /// Story 116-6 — le client de la facture ; `None` hors facture client.
    pub contact_id: Option<i64>,
    /// Story 116-6 — le numéro de client et la localité, qui départagent deux
    /// clients de même nom ; `None` s'ils manquent, et hors facture client.
    pub client_number: Option<String>,
    pub contact_city: Option<String>,
    /// Story 116-2b (#223, AC-2) — le bail d'une facture de bail ; `None` sinon.
    /// Champ additif.
    pub lease_id: Option<i64>,
    /// Story 116-2a (#223, AC-5) — le genre d'une facture de bail (`rent`,
    /// `statement`) et la période qu'elle facture ; `None` hors bail. Champs
    /// additifs, comme le suivant.
    pub lease_kind: Option<LeaseKind>,
    pub lease_period_start: Option<chrono::NaiveDate>,
    pub lease_period_end: Option<chrono::NaiveDate>,
    /// Story 116-2a (AC-10) — pour un **loyer**, le nombre de loyers du même bail
    /// dont une différence a été abandonnée sur les douze derniers mois ; `None`
    /// sinon. Un rappel : il ne bloque rien.
    pub lease_abandoned_count: Option<i64>,
    /// Story 116-2b (#223, AC-5) — pour un **loyer**, tous les loyers ouverts du même
    /// locataire, lui compris, tous baux confondus, du plus tôt exigible au plus tard ;
    /// vide sinon. Il ne dépend ni du montant payé ni du plafond des candidates. Champ
    /// additif.
    pub open_rents: Vec<OpenRentView>,
    /// Story 116-2b (AC-9) — le paiement arrive plus de trente jours après la date
    /// d'ancrage de la facture : pour un loyer seulement, les autres ne sont pas
    /// proposées. Lu par [`row_review`], jamais rendu.
    #[serde(skip)]
    pub past_payment_window: bool,
    /// Story 116-2c (#223, AC-1) — qui paie, d'après le nom du payeur : jugé pour la
    /// **première** candidate seulement, si elle est un loyer au montant exact que ni la
    /// référence QR ni le numéro complet ne désigne ; [`RentPayer::Unknown`] sinon. Lu
    /// par [`row_review`], jamais rendu.
    #[serde(skip)]
    pub rent_payer: RentPayer,
    // ----- Rule candidate fields (Story 8-5b) -----
    pub rule_id: Option<i64>,
    pub rule_label: Option<String>,
    /// Pass 1 code review LOW AA5 fix : match_type exposed for audit
    /// replay + frontend display (§api-response-shapes spec).
    pub rule_match_type: Option<String>,
    pub counterparty_account_id: Option<i64>,
    /// Display name `"{number} {name}"` du compte de contrepartie résolu
    /// via accounts_info (1 query batch, cf. §rule-application R5/Q5).
    pub counterparty_account_name: Option<String>,
    pub score: MatchScore,
    /// Story 82-5a (AC-7) — le code TVA que l'acceptation donnerait à la ligne
    /// de contrepartie d'un candidat de **règle** ; omis pour une facture, et
    /// quand aucun code n'est proposé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat: Option<kesh_reconciliation::provider_review::VatProposalView>,
    /// Story tva4b-4 (AC-5) — la cible d'une candidate `vat_liability` (champ
    /// additif, omis pour les autres types).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_liability: Option<super::reconciliation_vat::VatLiabilityCandidate>,
}

/// Un loyer ouvert, dans `openRents` (Story 116-2b, AC-5).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenRentView {
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub lease_id: i64,
    /// L'objet loué et son immeuble.
    pub unit_label: String,
    pub building_name: String,
    pub period_start: chrono::NaiveDate,
    pub period_end: chrono::NaiveDate,
    /// Le reste dû au centime, frais de rappel non compris.
    pub amount_due: String,
    pub due_date: Option<chrono::NaiveDate>,
}

impl From<&OpenRent> for OpenRentView {
    fn from(r: &OpenRent) -> Self {
        Self {
            invoice_id: r.invoice_id,
            invoice_number: r.invoice_number.clone(),
            lease_id: r.lease_id,
            unit_label: r.unit_label.clone(),
            building_name: r.building_name.clone(),
            period_start: r.period_start,
            period_end: r.period_end,
            amount_due: super::reconciliation_group::fixed(
                invoice_settlements::amount_due_to_centime(r.amount_due),
                2,
            ),
            due_date: r.due_date,
        }
    }
}

/// Story 29-3 (#527) — le **rang** d'une candidate dans la priorité écrite
/// de [`order_candidates`] : 0 passe devant 1, qui passe devant 2.
///
/// | rang | candidate |
/// |---|---|
/// | 0 | facture qui porte un **signal d'identité** : montant égal au centime, référence liée à la facture (sa référence QR, ou son numéro — Story 72-0), ou contrepartie liée au nom de son client — quel que soit son score total |
/// | 1 | la règle d'affectation (une au plus) |
/// | 2 | facture **sans aucun signal** |
///
/// **Pourquoi le signal, et non le score.** Une règle ne sait rien des
/// factures ouvertes : l'accepter pour le paiement d'un client identifié
/// porte ce paiement en **produit** — produit compté deux fois, facture
/// restée due, rappel envoyé à un client qui a payé, et rien ne le signale.
/// C'est le faux rattachement **muet** (`CLAUDE.md`, *Un appariement
/// automatique propose, il ne crée jamais*). Le tri brut par score est écarté :
/// le `1.0` de la règle est une **convention**, pas une mesure, et le comparer
/// aux scores des factures ferait passer la règle devant toute facture faible
/// — c'est-à-dire devant des paiements de clients identifiés.
///
/// Le rang 0 se lit sur les **sous-scores**, jamais sur un seuil du total :
/// `matching.rs` n'y pose que les littéraux `1.0`, `0.5` et `0.0`, comparables
/// exactement.
///
/// ⚠️ **Le rang 2 est inatteignable aujourd'hui** : les trois sous-scores sont
/// positifs ou nuls, et `propose_matches` écarte une facture de total nul —
/// toute facture candidate porte donc un signal. Il existe pour qu'une source
/// future de factures (un choix manuel, #666 ; un score de montant à gradient,
/// la décision L17 de `matching.rs`) ne puisse pas placer **en silence** une
/// facture sans indice devant une règle.
///
/// Le `match` est **exhaustif, sans bras `_`** : un variant ajouté à
/// [`CandidateType`] ne compile pas sans être classé ici.
///
/// Story 30-1b (#686, AC-b5) : une facture **fournisseur** suit la même règle
/// qu'une facture client — elle ne côtoie jamais une facture client (un débit
/// ne reçoit que des factures fournisseur, un crédit que des factures client).
///
/// Story tva4b-4 (AC-6) : une candidate `vat_liability` se classe comme une
/// facture — rang 0 dès qu'elle porte un indice (montant égal ou référence),
/// ce qui est toujours le cas d'une candidate proposée.
fn candidate_rank(c: &ReconciliationCandidate) -> u8 {
    match c.candidate_type {
        CandidateType::Invoice => invoice_rank(&c.score),
        CandidateType::SupplierInvoice => invoice_rank(&c.score),
        CandidateType::VatLiability => invoice_rank(&c.score),
        CandidateType::Rule => 1,
    }
}

/// Le rang d'une facture (client ou fournisseur) : 0 si elle porte un signal
/// d'identité, 2 sinon — cf. [`candidate_rank`].
fn invoice_rank(s: &MatchScore) -> u8 {
    if s.amount_score == 1.0 || bears_identity_hint(s) {
        0
    } else {
        2
    }
}

/// Une facture porte-t-elle un **indice** d'identité hors du montant — une
/// référence liée à la facture — sa référence QR, la référence de l'original si elle
/// a été émise ailleurs (Story 115-5), ou son numéro (Story 72-0,
/// `kesh_reconciliation::matching`) — (ou, pour un fournisseur, à sa référence de
/// paiement), une contrepartie liée au nom de son contact ? Lu sur les
/// **sous-scores**, jamais sur le total : une facture au montant exact a un
/// total ≥ 0,5 sans aucun indice (Story 30-1b, AC-b5, P3 R11).
fn bears_identity_hint(s: &MatchScore) -> bool {
    s.reference_score > 0.0 || s.contact_score > 0.0
}

/// Story 29-3 (#527) — ordonne les candidates d'une proposition selon la
/// priorité écrite de [`candidate_rank`] : une facture qui porte un signal
/// d'identité passe **toujours** devant la règle d'affectation.
///
/// L'écran affiche et accepte `candidates[0]` (une seule candidate visible
/// par ligne, KF-026 #76), sauf si l'utilisateur en choisit une autre dans la
/// liste de la ligne ([`row_review`], Stories 116-6 et 116-2b) : cet ordre est
/// ce qu'il accepte d'un clic, et la page le dit au-dessus de la liste.
///
/// Le tri est **stable** (`sort_by_key`, jamais `sort_unstable_by_key`) : à
/// rang égal, l'ordre reçu de `propose_matches` est conservé — score
/// décroissant, puis, à score égal, l'ordre d'imputation (art. 87 CO : la
/// facture échue la première d'abord ; Story 29-5, #668), que ce tri garde
/// tel quel. La fonction ne suppose **rien** de l'ordre d'entrée.
///
/// ⚠️ Sur les entrées que produit `get_proposals` sans candidate
/// `vat_liability`, elle ne change rien : la règle y est ajoutée en dernier, et
/// chaque facture qui la côtoie est de rang 0 (les candidates `vat_liability`,
/// ajoutées après la règle depuis la Story tva4b-4, sont placées par elle). Son effet ne s'observe qu'aux tests de `candidate_order_tests` et
/// aux mutations du critère de rang. C'est voulu : l'ordre devient **écrit**,
/// au lieu d'être l'effet de bord de la place d'un `push`.
///
/// Les deux angles morts que la Story 29-3 écrivait ici sont résolus : une
/// facture que le paiement dépasse de 1 à 5 centimes n'est plus candidate
/// (Story 29-6, #665 — la proposition ne charge que ce que `classify_payment`
/// admet) ; à score égal, la facture échue la première passe en tête, et non
/// plus celle de plus petit identifiant (C-29-3-12 ; Story 29-5, #668).
///
/// Story tva4b-4 (AC-6) : le tri est désormais par **(rang, score total
/// décroissant)**, toujours **stable** (`sort_by`) : sur les listes d'avant la
/// story — factures déjà triées par score décroissant, règle en dernier —,
/// l'ordre est inchangé au bit près ; une candidate `vat_liability` à 1,00
/// passe devant une facture fournisseur au seul montant (0,50), une
/// `vat_liability` au seul montant (0,40) derrière.
fn order_candidates(candidates: &mut [ReconciliationCandidate]) {
    candidates.sort_by(|a, b| {
        candidate_rank(a).cmp(&candidate_rank(b)).then_with(|| {
            b.score
                .total
                .partial_cmp(&a.score.total)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
}

// ============================================================
// Story 116-6 (#223) — la ligne en attente d'un geste
// ============================================================

/// Le geste que demande une ligne avant son acceptation (Story 116-6, AC-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewKind {
    /// Choisir une facture parmi les candidates.
    Choose,
    /// Confirmer la première candidate.
    Confirm,
}

/// Pourquoi la ligne demande ce geste.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewReason {
    /// Le nom du payeur correspond à plusieurs clients.
    SeveralCustomers,
    /// Le nom du payeur ne correspond pas exactement à celui du client.
    DoubtfulName,
    /// Un loyer n'est pas la seule facture que le paiement peut désigner (Story 116-2b).
    RentUncertain,
    /// Un loyer dû depuis plus de trente jours, que ni numéro ni nom ne désigne (Story
    /// 116-2b).
    OldRentUnknownPayer,
    /// Le nom du payeur désigne plutôt un client étranger au bail (Story 116-2c).
    RentOtherCustomer,
}

/// `{ kind, reason }` : ce que l'utilisateur doit dire avant d'accepter la ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalReview {
    pub kind: ReviewKind,
    pub reason: ReviewReason,
}

/// **La seule définition** du geste que demande une ligne (Story 116-6, AC-4 ; Story
/// 116-2b, AC-1 et AC-9), lue sur ses candidates dans l'ordre servi. Rien, si la
/// première n'est pas une facture client. Dans cet ordre :
///
/// - `choose` / `several_customers` : elle est reconnue par son nom, ferme ou douteux, et
///   une facture d'un **autre client**, reconnu lui aussi, est candidate — homonymes, ou
///   noms contenus l'un dans l'autre. Le montant n'entre pas en compte, même exact pour
///   une seule des deux ;
/// - `choose` / `rent_uncertain` : un loyer est disputé ([`rent_is_disputed`]) ;
/// - `confirm` / `rent_other_customer` : elle est un loyer, et le nom du payeur désigne
///   plutôt un client étranger au bail ([`kesh_reconciliation::rent_payer`], Story 116-2c).
///   S'il désigne quelqu'un au bail, locataire ou non, rien : les deux gestes suivants,
///   qui demandent eux aussi qui paie, ne se posent pas ;
/// - `confirm` / `doubtful_name` : son nom est douteux ;
/// - `confirm` / `old_rent_unknown_payer` : elle est un loyer dû depuis plus de trente
///   jours, et rien ne dit qui paie. Sinon un crédit inconnu du même montant solderait
///   d'un clic l'arriéré d'un locataire.
///
/// La référence QR ou le numéro complet de la première lève les quatre gestes qui tiennent
/// au nom : le paiement dit alors quelle dette il règle.
///
/// L'acceptation n'exige pas de preuve du geste : elle exécute la facture
/// nommée (AC-9 de la 116-6).
fn row_review(candidates: &[ReconciliationCandidate]) -> Option<ProposalReview> {
    let first = candidates.first()?;
    if first.candidate_type != CandidateType::Invoice {
        return None;
    }
    let designated = first.score.reference_score == 1.0;
    let named = first.score.contact_score > 0.0;
    let (kind, reason) = if !designated
        && named
        && candidates.iter().any(|c| {
            c.candidate_type == CandidateType::Invoice
                && c.contact_id != first.contact_id
                && c.score.contact_score > 0.0
        }) {
        (ReviewKind::Choose, ReviewReason::SeveralCustomers)
    } else if rent_is_disputed(first, candidates) {
        (ReviewKind::Choose, ReviewReason::RentUncertain)
    } else if designated || first.rent_payer == RentPayer::OnLease {
        return None;
    } else if matches!(first.rent_payer, RentPayer::OtherCustomer(_)) {
        (ReviewKind::Confirm, ReviewReason::RentOtherCustomer)
    } else if named {
        if first.score.contact_score == 1.0 {
            return None;
        }
        (ReviewKind::Confirm, ReviewReason::DoubtfulName)
    } else if is_rent(first) && first.past_payment_window {
        (ReviewKind::Confirm, ReviewReason::OldRentUnknownPayer)
    } else {
        return None;
    };
    Some(ProposalReview { kind, reason })
}

/// Story 116-2c (#223, AC-7) — le client étranger au bail que nomme la raison
/// `rent_other_customer` ; `None` pour toute autre.
fn payer_customer_name(
    review: Option<ProposalReview>,
    candidates: &[ReconciliationCandidate],
) -> Option<String> {
    match &candidates.first()?.rent_payer {
        RentPayer::OtherCustomer(name) if review?.reason == ReviewReason::RentOtherCustomer => {
            Some(name.clone())
        }
        _ => None,
    }
}

/// Story 116-2c (#223, AC-5) — les noms auxquels se compare celui du payeur d'un loyer,
/// lus et préparés une fois par page.
#[derive(Default)]
struct RentPayerNames {
    /// Les clients de la société, les locataires de la page et les personnes de leurs baux.
    contacts: BTreeMap<i64, KnownContact>,
    /// Par bail, les personnes qui y sont notées.
    parties: HashMap<i64, Vec<i64>>,
}

impl RentPayerNames {
    /// Rien n'est lu si `lease_ids`, les baux des loyers de la page, est vide.
    async fn load(
        conn: &mut sqlx::MySqlConnection,
        company_id: i64,
        lease_ids: &[i64],
        tenant_ids: &[i64],
        contacts_map: &HashMap<i64, Contact>,
    ) -> Result<Self, DbError> {
        if lease_ids.is_empty() {
            return Ok(Self::default());
        }
        let mut contacts: BTreeMap<i64, KnownContact> =
            reconciliation_repo::find_customer_names(conn, company_id)
                .await?
                .into_iter()
                .map(|(id, name)| (id, KnownContact::new(name, true)))
                .collect();
        let mut parties: HashMap<i64, Vec<i64>> = HashMap::new();
        for (lease, people) in
            reconciliation_repo::find_lease_party_names(conn, company_id, lease_ids).await?
        {
            for (id, name) in people {
                contacts
                    .entry(id)
                    .or_insert_with(|| KnownContact::new(name, false));
                parties.entry(lease).or_default().push(id);
            }
        }
        for tenant in tenant_ids.iter().filter_map(|id| contacts_map.get(id)) {
            contacts
                .entry(tenant.id)
                .or_insert_with(|| KnownContact::new(tenant.name.clone(), false));
        }
        Ok(Self { contacts, parties })
    }

    /// Qui paie la facture `first`, au nom de payeur `payer` ? Jugé seulement pour un
    /// **loyer** au montant exact que ni la référence QR ni le numéro complet ne désigne
    /// (AC-1).
    fn payer_of(&self, first: &ReconciliationCandidate, payer: Option<&str>) -> RentPayer {
        let judged =
            is_rent(first) && first.score.amount_score == 1.0 && first.score.reference_score != 1.0;
        let Some(tenant) = first.contact_id.filter(|_| judged) else {
            return RentPayer::Unknown;
        };
        let parties = first.lease_id.and_then(|lease| self.parties.get(&lease));
        rent_payer(
            &PreparedName::of(payer.unwrap_or("")),
            tenant,
            parties.map_or(&[], Vec::as_slice),
            &self.contacts,
        )
    }
}

/// Une facture de loyer ?
fn is_rent(c: &ReconciliationCandidate) -> bool {
    c.lease_kind == Some(LeaseKind::Rent)
}

/// Ce que le paiement dit d'une facture client, comparable : l'indice — référence QR ou
/// numéro complet, nom ferme, nom douteux, rien —, puis, à indice égal, le montant exact.
/// Un **fragment** de numéro (référence `0.5`) ne compte pas : deux factures de la même
/// année le partagent.
fn designation_rank(s: &MatchScore) -> (u8, bool) {
    let hint = if s.reference_score == 1.0 {
        3
    } else if s.contact_score == 1.0 {
        2
    } else if s.contact_score > 0.0 {
        1
    } else {
        0
    };
    (hint, s.amount_score == 1.0)
}

/// Story 116-2b (#223, AC-1) — un **loyer** est-il disputé ? La première facture n'est pas
/// la seule au meilleur [rang](designation_rank) — une autre l'égale ou la dépasse, l'ordre
/// servi pesant autrement les indices —, et elle ou l'une des meilleures est un loyer.
///
/// Une exception : la première est au meilleur rang, et toutes celles de ce rang sont des
/// loyers du même bail et du même client. Le mois proposé est alors celui de l'ordre
/// d'imputation (art. 87 CO), que la ligne affiche. Entre factures ordinaires, cet ordre
/// reste seul juge.
fn rent_is_disputed(
    first: &ReconciliationCandidate,
    candidates: &[ReconciliationCandidate],
) -> bool {
    let invoices = || {
        candidates
            .iter()
            .filter(|c| c.candidate_type == CandidateType::Invoice)
    };
    let Some(best_rank) = invoices().map(|c| designation_rank(&c.score)).max() else {
        return false;
    };
    let best: Vec<_> = invoices()
        .filter(|c| designation_rank(&c.score) == best_rank)
        .collect();
    let first_is_best = designation_rank(&first.score) == best_rank;
    if (first_is_best && best.len() == 1) || !(is_rent(first) || best.iter().any(|c| is_rent(c))) {
        return false;
    }
    let same_lease = first_is_best
        && best.iter().all(|c| {
            is_rent(c) && c.lease_id == first.lease_id && c.contact_id == first.contact_id
        });
    !same_lease
}

// ============================================================
// Story 30-1b (#686) — les documents d'une transaction, et le masquage de la
// règle d'affectation, partagés par la proposition et l'acceptation
// ============================================================

/// Ce que `get_proposals` a chargé pour une transaction (Story 30-1b, AC-b4).
enum TxDocuments {
    /// Transaction non CHF, ou de montant nul : aucune facture.
    Nothing,
    /// Un **crédit** : les factures client candidates, et celles que le
    /// paiement dépasse de quelques centimes (Story 29-6, jamais proposées).
    Client {
        candidates: Vec<UnpaidInvoiceCandidate>,
        /// Story 116-2a — les loyers que le paiement laisse en partie dus :
        /// proposés si l'identité les désigne ([`designates_rent`]).
        underpaid_rents: UnderpaidRents,
        slightly_overpaid: Vec<UnpaidInvoiceCandidate>,
        /// Story 120-1 — la facture que désigne la référence QR, candidate ou non.
        designee: Option<FactureDesignee>,
    },
    /// Un **débit** : les factures fournisseur candidates, celles qui masquent
    /// la règle, et la facture du lot en cours sur le compte (AC-b3).
    Supplier {
        candidates: Vec<kesh_db::entities::SupplierInvoice>,
        masking: Vec<kesh_db::entities::SupplierInvoice>,
        account_batch: Option<SupplierInvoiceInAccountBatch>,
    },
}

/// Le montant à régler d'une facture **client**, celui que la note de montant compare au
/// paiement `paid` : le **reste dû** (#420) **au centime** (#476). Une seule définition
/// pour la proposition et l'acceptation (Story 116-2b, AC-10).
///
/// Story 67-1a (D6) : quand le paiement `paid` est **exactement** `reste dû + frais`
/// (à l'arrondi au centime près, frais de rappel non annulés > 0), le montant à
/// régler est ce total — le score de montant vaut alors 1, comme pour un reste dû
/// exact. Un montant intermédiaire garde le reste dû seul : il ne score pas.
fn amount_to_settle(due: Decimal, fees: Decimal, paid: Decimal) -> Decimal {
    let due = invoice_settlements::amount_due_to_centime(due);
    let with_fees = due + fees;
    if fees > Decimal::ZERO && paid.abs() == with_fees {
        with_fees
    } else {
        due
    }
}

/// Les triplets `(facture, contact, montant à régler)` de `propose_matches`
/// pour des factures **client** ([`amount_to_settle`]).
fn client_triples(
    invoices: &[UnpaidInvoiceCandidate],
    contacts: &HashMap<i64, kesh_db::entities::Contact>,
    paid: Decimal,
) -> Vec<(Invoice, Option<kesh_db::entities::Contact>, Decimal)> {
    invoices
        .iter()
        .map(|c| {
            (
                c.invoice.clone(),
                contacts.get(&c.invoice.contact_id).cloned(),
                amount_to_settle(c.amount_due, c.dunning_fees, paid),
            )
        })
        .collect()
}

/// Story 116-2a (#223, AC-2) — ces sous-scores **désignent**-ils un loyer payé en
/// moins ? Son montant ne dit rien : il faut la référence QR ou le numéro complet
/// (`1.0`), ou le nom du payeur, ferme ou douteux. La note de référence `0.5`
/// (quatre caractères communs en tête) ne suffit pas : deux factures de la même
/// année les partagent. Et le nom ne suffit plus si `names_a_document` : la référence QR
/// que porte le paiement, de Kesh ou d'une facture émise ailleurs que Kesh connaît
/// ([`facture_designee`]), désigne alors un autre document (art. 86 CO).
fn designates_rent(s: &MatchScore, names_a_document: bool) -> bool {
    s.reference_score == 1.0 || (s.contact_score > 0.0 && !names_a_document)
}

/// Story 116-2a (AC-3) — l'identité est-elle **ferme** : référence complète, ou nom
/// ferme ? Une lecture coupée se tait alors, la facture payée étant reconnue.
fn firmly_identified(s: &MatchScore) -> bool {
    s.reference_score == 1.0 || s.contact_score == 1.0
}

/// Story 116-2a (AC-10) — le `leaseAbandonedCount` d'une candidate, partagé par les
/// deux routes : celui de son bail pour un loyer, `0` sans abandon ; `None` pour
/// un décompte de charges et hors bail.
pub(super) fn lease_abandoned_count(
    lease_kind: Option<LeaseKind>,
    lease_id: Option<i64>,
    by_lease: &HashMap<i64, i64>,
) -> Option<i64> {
    match (lease_kind, lease_id) {
        (Some(LeaseKind::Rent), Some(id)) => Some(by_lease.get(&id).copied().unwrap_or(0)),
        _ => None,
    }
}

/// Les triplets de `propose_matches` pour des factures **fournisseur**
/// (Story 30-1b) : le montant est le **TTC** — le règlement est binaire
/// (C-30-1-5) ; un TTC à plus de deux décimales n'égale jamais un relevé
/// (angle mort L2, #687 — depuis la v0.17.0, le cas d'une facture enregistrée
/// avant : la création refuse une ligne sous le centime).
fn supplier_triples(
    invoices: &[kesh_db::entities::SupplierInvoice],
    contacts: &HashMap<i64, kesh_db::entities::Contact>,
) -> Vec<(
    kesh_db::entities::SupplierInvoice,
    Option<kesh_db::entities::Contact>,
    Decimal,
)> {
    invoices
        .iter()
        .map(|s| {
            (
                s.clone(),
                contacts.get(&s.contact_id).cloned(),
                s.total_amount,
            )
        })
        .collect()
}

/// Une facture candidate atteint-elle le seuil (0,5) qui écarte la règle
/// d'affectation (AC #114 de la Story 8-5b) ?
fn has_strong_invoice_match(matches: &[kesh_reconciliation::MatchProposal]) -> bool {
    const INVOICE_OVERRIDE_THRESHOLD: f64 = 0.5;
    matches
        .iter()
        .any(|mp| mp.score.total >= INVOICE_OVERRIDE_THRESHOLD)
}

/// Ce qui **défend une règle d'affectation** contre son acceptation (Story
/// 30-1b, #686, AC-b17) : la raison de `RECONCILIATION_RULE_MASKED`.
#[derive(Debug, Clone, PartialEq)]
enum RuleMask {
    /// Débit — une facture fournisseur validée au montant exact est engagée
    /// dans un lot `generated` du compte (raison `payment_batch`).
    PaymentBatch {
        supplier_invoice_id: i64,
        payment_batch_id: i64,
    },
    /// Débit — une facture fournisseur **candidate** (raison
    /// `invoice_candidate`).
    InvoiceCandidate { supplier_invoice_id: i64 },
    /// Crédit — une facture client que le paiement dépasse de 1 à 5 centimes,
    /// et qui porte un indice (raison `invoice_slightly_overpaid`, Story 29-6).
    InvoiceSlightlyOverpaid { invoice_id: i64 },
    /// Crédit — la référence QR du paiement désigne une facture de la société,
    /// candidate ou non, quel que soit son état (raison
    /// `invoice_designated_by_reference`, Story 120-1, #2092).
    InvoiceDesignated(FactureDesignee),
}

/// **Le** critère, partagé par la proposition (`get_proposals`) et
/// l'acceptation d'une règle (`accept_one_rule`), des quatre cas où une
/// facture défend la règle (Story 30-1b, AC-b17, DRY). Pure : l'appelant
/// fournit ce qu'il a lu — la facture du lot du compte, les notes des
/// candidates fournisseur, les notes des factures client que le paiement
/// dépasse de quelques centimes (non vide ⇔ indice : leur score de montant
/// est nul, AC-b17), la facture que désigne la référence QR
/// ([`facture_designee`], Story 120-1). Celle-ci est jugée **en dernier** : les
/// raisons plus anciennes gardent leur priorité.
///
/// ⚠️ **Inventaire clos de ce que l'acceptation ne rejoue pas** (P5, F6),
/// propre à la proposition : côté client, le masquage par une facture
/// **candidate** (`has_strong_invoice_match`) — comportement d'avant la
/// story, gardé pour ne rien retirer à un client existant, sauf si la
/// référence QR la désigne : ce cas est rejoué (Story 120-1) ; côté
/// fournisseur, la facture presque au montant portant un indice, la facture
/// exacte hors fenêtre portant un indice, la facture exacte dans un lot d'un
/// **autre** compte portant un indice, et la liste masquante pleine. De même,
/// côté client, le **loyer payé en moins** (Story 116-2a, AC-3) : ni celui qui
/// passe devant la règle, ni la lecture coupée (`rentsTruncated`) ne font
/// refuser une règle — un virement du locataire peut n'avoir rien à voir avec
/// son loyer, et l'utilisateur l'a choisie ; sauf, ici encore, si la référence QR
/// désigne ce loyer. Hors la facture désignée par la référence QR, ni l'une ni
/// l'autre ne lit les factures **payées** (L1, #671).
fn rule_mask_for(
    account_batch: Option<&SupplierInvoiceInAccountBatch>,
    supplier_matches: &[kesh_reconciliation::MatchProposal],
    overpaid_matches: &[kesh_reconciliation::MatchProposal],
    designee: Option<&FactureDesignee>,
) -> Option<RuleMask> {
    if let Some(held) = account_batch {
        return Some(RuleMask::PaymentBatch {
            supplier_invoice_id: held.supplier_invoice_id,
            payment_batch_id: held.payment_batch_id,
        });
    }
    if has_strong_invoice_match(supplier_matches) {
        return Some(RuleMask::InvoiceCandidate {
            supplier_invoice_id: supplier_matches[0].document_id,
        });
    }
    overpaid_matches
        .first()
        .map(|mp| RuleMask::InvoiceSlightlyOverpaid {
            invoice_id: mp.document_id,
        })
        .or_else(|| designee.cloned().map(RuleMask::InvoiceDesignated))
}

/// La facture client que désigne la **référence QR** d'un crédit (Story 120-1,
/// #2092), candidate ou non, quel que soit son état : une seule lecture pour la
/// proposition (`get_proposals`) et l'acceptation d'une règle ([`load_rule_mask`]).
/// L'appelant écarte les cartes de crédit, où aucune facture client ne se règle.
///
/// `None` pour un débit (sa référence est celle du fournisseur), un montant nul,
/// une devise, ou une valeur lue ([`reference_lue`]) qui n'est pas une QRR valide :
/// aucune requête n'est alors faite. Sinon, dans l'ordre de la notation :
/// 1. une facture émise hors de Kesh dont l'original porte cette QRR ;
/// 2. la facture dont la QRR de Kesh, de type facture et de **cette** société,
///    porte l'identifiant. Pour une autre société, `None` : Kesh n'en dit rien.
async fn facture_designee(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bt: &BankTransaction,
) -> Result<Option<FactureDesignee>, DbError> {
    if bt.currency != "CHF" || bt.amount <= Decimal::ZERO {
        return Ok(None);
    }
    let valeur = reference_lue(bt);
    let lecture = read_qrr(valeur);
    if lecture == QrrReading::NotAQrr {
        return Ok(None);
    }
    let qrr: String = valeur.chars().filter(|c| !c.is_whitespace()).collect();
    let externe =
        reconciliation_repo::find_invoice_by_external_qrr(&mut *conn, company_id, &qrr).await?;
    if let Some(facture) = externe {
        return Ok(Some(facture.into()));
    }
    let QrrReading::Kesh(q) = lecture else {
        return Ok(None);
    };
    if q.kind != KeshQrrKind::Invoice || i64::try_from(q.company_id) != Ok(company_id) {
        return Ok(None);
    }
    let Ok(id) = i64::try_from(q.document_id) else {
        return Ok(None);
    };
    let facture =
        reconciliation_repo::find_invoice_by_id_for_company(&mut *conn, company_id, id).await?;
    Ok(facture.map(FactureDesignee::from))
}

/// Le refus `RECONCILIATION_RULE_MASKED` d'une règle défendue (AC-b17).
fn rule_masked_failed_proposal(bank_transaction_id: i64, mask: &RuleMask) -> FailedProposal {
    let details = match mask {
        RuleMask::PaymentBatch {
            supplier_invoice_id,
            payment_batch_id,
        } => serde_json::json!({
            "reason": "payment_batch",
            "supplierInvoiceId": supplier_invoice_id,
            "paymentBatchId": payment_batch_id,
        }),
        RuleMask::InvoiceCandidate {
            supplier_invoice_id,
        } => serde_json::json!({
            "reason": "invoice_candidate",
            "supplierInvoiceId": supplier_invoice_id,
        }),
        RuleMask::InvoiceSlightlyOverpaid { invoice_id } => serde_json::json!({
            "reason": "invoice_slightly_overpaid",
            "invoiceId": invoice_id,
        }),
        RuleMask::InvoiceDesignated(facture) => serde_json::json!({
            "reason": "invoice_designated_by_reference",
            "invoiceId": facture.invoice_id,
            "invoiceNumber": facture.invoice_number,
            "invoiceState": facture.invoice_state,
        }),
    };
    FailedProposal {
        bank_transaction_id,
        error_code: "RECONCILIATION_RULE_MASKED".to_string(),
        details: Some(details),
    }
}

/// Le **rejeu du masquage** à l'acceptation d'une règle (Story 30-1b, #686,
/// AC-b17) : relit, **en lectures ordinaires**, par les mêmes fonctions de
/// dépôt que `get_proposals`, ce que [`rule_mask_for`] juge — pour un débit,
/// la facture du lot du compte et les candidates fournisseur de la fenêtre
/// (notées avec la même carte de contacts, `find_contacts_by_ids_chunked`) ;
/// pour un crédit, les factures client que le paiement dépasse de 1 à 5
/// centimes et celle que désigne sa référence QR (Story 120-1), **sauf sur une
/// carte de crédit** (aucune facture client ne s'y
/// règle, Story 111-9). Un lot ou une facture commis après la naissance de la vue de la
/// transaction du lot ne sont pas vus : même tolérance que la proposition.
async fn load_rule_mask(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    bt: &BankTransaction,
) -> Result<Option<RuleMask>, DbError> {
    if bt.currency != "CHF" || bt.amount.is_zero() {
        return Ok(None);
    }
    if bt.amount < Decimal::ZERO {
        let amount = bt.amount.abs();
        let account_batch = reconciliation_repo::find_open_supplier_invoice_in_account_batch(
            &mut **tx,
            company_id,
            bank_account_id,
            amount,
        )
        .await?;
        if account_batch.is_some() {
            return Ok(rule_mask_for(account_batch.as_ref(), &[], &[], None));
        }
        let candidates = reconciliation_repo::find_open_supplier_invoices_for_window(
            &mut **tx,
            company_id,
            InvoiceDateWindow::for_supplier_transaction(bt),
            amount,
        )
        .await?;
        let ids: Vec<i64> = candidates.iter().map(|s| s.contact_id).collect();
        let contacts =
            reconciliation_repo::find_contacts_by_ids_chunked(tx, company_id, &ids).await?;
        let matches = propose_matches(bt, &supplier_triples(&candidates, &contacts));
        return Ok(rule_mask_for(None, &matches, &[], None));
    }
    // Story 111-9 (#1033, revue P1 R1) — une carte de crédit ne règle aucune
    // facture client : une facture légèrement trop payée n'y défend pas la
    // règle (le geste que le refus conseille, régler la facture, y est
    // impossible). Même décision que `get_proposals`, qui ne les lit pas.
    let compte = bank_accounts::find_by_id_in_tx(tx, company_id, bank_account_id).await?;
    if compte.account_kind == BankAccountKind::CreditCard {
        return Ok(None);
    }
    let overpaid = reconciliation_repo::find_invoices_slightly_overpaid_for_window(
        &mut **tx,
        company_id,
        InvoiceDateWindow::for_transaction(bt),
        bt.amount,
        Decimal::new(AMOUNT_TOLERANCE_HUNDREDTHS, 2),
    )
    .await?;
    let ids: Vec<i64> = overpaid.iter().map(|c| c.invoice.contact_id).collect();
    let contacts = reconciliation_repo::find_contacts_by_ids_chunked(tx, company_id, &ids).await?;
    let matches = propose_matches(bt, &client_triples(&overpaid, &contacts, bt.amount));
    let designee = facture_designee(tx, company_id, bt).await?;
    Ok(rule_mask_for(None, &[], &matches, designee.as_ref()))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptResponse {
    pub accepted: Vec<AcceptedProposal>,
    pub failed: Vec<FailedProposal>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptedProposal {
    pub bank_transaction_id: i64,
    /// La facture client réglée ; `0` (sentinelle) pour `split`, `rule`,
    /// `supplier_invoice` et `vat_liability` (Story tva4b-4).
    pub invoice_id: i64,
    /// Story 30-1b (#686, AC-b6) — la facture fournisseur réglée ; `null`
    /// hors du type `supplier_invoice` (champ additif).
    pub supplier_invoice_id: Option<i64>,
    pub journal_entry_id: i64,
    pub score: MatchScore,
    /// Story 43-2 (#823) — les champs d'un **règlement groupé**
    /// (`difference`, `roundingDifference`, `gap`, `differenceAccountId`,
    /// `settledInvoices`), aplatis ; absents pour les autres types (additif).
    #[serde(flatten)]
    pub group: Option<super::reconciliation_group::GroupAcceptedFields>,
    /// Story 82-5a (AC-8) — les avertissements de TVA de l'écriture d'une
    /// règle à ligne codée (forme JSON de la saisie), omis vides.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<serde_json::Value>,
    /// Story tva4b-4 (AC-9) — le paiement d'une dette de TVA accepté : `{
    /// target, direction, amountGap, referenceMatched }` ; omis pour les autres
    /// types (champ additif).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_liability: Option<super::reconciliation_vat::AcceptedVatLiability>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedProposal {
    pub bank_transaction_id: i64,
    pub error_code: String,
    pub details: Option<serde_json::Value>,
}

/// Le `details.message` **fixe** d'un `DATABASE_ERROR` de `failed[]` (Story
/// 108-1, #936) : rien d'interne, la cause est au journal du serveur.
pub(crate) const DATABASE_ERROR_MESSAGE: &str =
    "erreur de base de données, détail au journal du serveur";

/// Story 108-1 (#936), étendu par la Story 80-5a — **le seul** constructeur du
/// `(code, details)` d'un `DATABASE_ERROR` de `failed[]` : lots de rapprochement
/// (unitaire, TVA, groupé, prestataires), par [`database_error_failed_proposal`], et
/// lot des factures de loyer. `sujet` nomme l'identifiant `id`, écrit `sujet=id` au
/// journal ; le texte de l'erreur — SQLx, contrainte, table, valeurs —
/// va au journal (`tracing::error!`, avec l'identifiant et le `context`,
/// qui nomme le geste et l'étape), **jamais** à la réponse, dont
/// `details.message` est [`DATABASE_ERROR_MESSAGE`]. La garde
/// `tests/database_error_garde.rs` exige que le littéral du code n'apparaisse
/// qu'ici. `#[track_caller]` : le journal nomme aussi le **site** (fichier et
/// ligne) de la ligne qui appelle ce constructeur ; si cette ligne est dans une
/// fonction qui porte elle aussi `#[track_caller]`, le site remonte à la ligne
/// qui appelle cette fonction. Quand l'appel est dans une fermeture ou dans un
/// classement d'erreurs sans `#[track_caller]`, `site` désigne cette ligne
/// intérieure, non l'étape de l'appelant ; le contexte du journal
/// (« création de l'écriture ou validation du projet analytique ») nomme alors
/// les deux étapes possibles.
#[track_caller]
pub(super) fn database_error_de_lot(
    sujet: &'static str,
    id: i64,
    context: &str,
    err: &dyn std::fmt::Display,
) -> (&'static str, serde_json::Value) {
    let site = std::panic::Location::caller();
    tracing::error!(
        element = %format_args!("{sujet}={id}"),
        context,
        site = %site,
        error = %err,
        "lot : erreur de base, élément écarté"
    );
    (
        "DATABASE_ERROR",
        serde_json::json!({ "message": DATABASE_ERROR_MESSAGE }),
    )
}

/// Le `failed[]` d'une transaction bancaire dont le rapprochement a rencontré une
/// erreur de base ([`database_error_de_lot`]).
#[track_caller]
pub(super) fn database_error_failed_proposal(
    bank_transaction_id: i64,
    context: &str,
    err: &dyn std::fmt::Display,
) -> FailedProposal {
    let (code, details) =
        database_error_de_lot("bank_transaction_id", bank_transaction_id, context, err);
    FailedProposal {
        bank_transaction_id,
        error_code: code.to_string(),
        details: Some(details),
    }
}

/// Story 19-5 — mappe une [`DbError`] issue de la **validation du projet
/// analytique** (`validate_taggable_in_tx`, ou `create_in_tx` per-ligne pour le
/// split) en [`FailedProposal`] avec un `error_code` canonique, plutôt qu'un
/// `DATABASE_ERROR` opaque. Respecte le pattern batch (erreur per-proposition,
/// jamais d'`AppError` globale).
///
/// `project_id` (si connu du caller) est joint dans `details` (`{ "projectId":
/// <id> }`, AC11). Pour le split, le projet fautif exact n'est pas isolable →
/// `None`.
///
/// **Attention** : n'appeler ce mapper QUE sur un chemin où un `DbError::NotFound`
/// / `IllegalStateTransition("...projet...")` provient réellement de la
/// validation projet — sinon un `NotFound` non-projet (ex. fiscal_year absent)
/// serait mal étiqueté. Le chemin `create_in_tx` d'`accept_one_rule` (projet
/// déjà validé en amont) utilise donc le mapping générique, pas ce mapper.
/// Story 24-4c (#380) — le refus de verrou de période, sous la forme que le
/// § *Pattern batch* du `CLAUDE.md` impose : un **code canonique**, jamais un
/// repli générique.
///
/// ⛔ **Un seul constructeur pour les DEUX sites.** `project_error_to_failed_proposal`
/// et le mappage en ligne d'`accept_one_rule` en avaient chacun une copie ; deux
/// copies du même mappage divergent, et une seule des deux était testée.
///
/// ⚠️ `projectId` est **omis** quand il n'y a pas de projet, jamais publié à
/// `null` — c'est la convention de tous les autres codes du batch, et le chemin
/// `split` appelle précisément avec `None`.
pub(super) fn period_locked_failed_proposal(
    bank_transaction_id: i64,
    project_id: Option<i64>,
    locked_through: chrono::NaiveDate,
    attempted: chrono::NaiveDate,
) -> FailedProposal {
    let mut obj = serde_json::Map::new();
    obj.insert(
        "lockedThrough".to_string(),
        serde_json::json!(locked_through.to_string()),
    );
    obj.insert(
        "attempted".to_string(),
        serde_json::json!(attempted.to_string()),
    );
    if let Some(pid) = project_id {
        obj.insert("projectId".to_string(), serde_json::json!(pid));
    }
    FailedProposal {
        bank_transaction_id,
        error_code: "PERIOD_LOCKED".to_string(),
        details: Some(serde_json::Value::Object(obj)),
    }
}

/// Story 88-1b (AC-9) — le refus « compte gelé » dans une acceptation par lot,
/// symétrique de [`period_locked_failed_proposal`] : un **code canonique**
/// (`ACCOUNT_FROZEN`) et les `details` de la réponse HTTP
/// (`crate::errors::account_frozen_details` : `accountId`, `accountNumber`,
/// `level`, `frozenThrough`, `attempted`) — jamais un repli `DATABASE_ERROR`,
/// jamais une erreur HTTP de la requête (§ *Pattern batch* du `CLAUDE.md`).
/// Un seul constructeur pour les voies du lot, le moteur des prestataires et le
/// refus de groupe.
pub(super) fn account_frozen_failed_proposal(
    bank_transaction_id: i64,
    account_id: i64,
    account_number: &str,
    level: kesh_core::accounting::freezes::FreezeLevel,
    frozen_through: chrono::NaiveDate,
    attempted: chrono::NaiveDate,
) -> FailedProposal {
    FailedProposal {
        bank_transaction_id,
        error_code: "ACCOUNT_FROZEN".to_string(),
        details: Some(crate::errors::account_frozen_details(
            account_id,
            account_number,
            level,
            frozen_through,
            attempted,
        )),
    }
}

/// Story 84-2 (AC-8) — les refus d'un décompte de TVA déposé dans une
/// acceptation par lot, symétriques d'[`account_frozen_failed_proposal`] :
/// `VAT_PERIOD_FILED` (une acceptation datée d'une période déposée : le cas
/// réel) et `VAT_RETURN_FROZEN` (défensif : une écriture neuve n'est comptée
/// par rien), avec les `details` de la réponse HTTP
/// (`crate::errors::vat_freeze_details`) — jamais un repli `DATABASE_ERROR`,
/// jamais une erreur HTTP de la requête. `None` pour toute autre erreur. Un
/// seul constructeur pour les voies du lot, le moteur des prestataires et le
/// refus de groupe.
pub(super) fn vat_freeze_failed_proposal(
    bank_transaction_id: i64,
    err: &DbError,
) -> Option<FailedProposal> {
    let code = match err {
        DbError::VatReturnFrozen { .. } => "VAT_RETURN_FROZEN",
        DbError::VatPeriodFiled { .. } => "VAT_PERIOD_FILED",
        _ => return None,
    };
    Some(FailedProposal {
        bank_transaction_id,
        error_code: code.to_string(),
        details: crate::errors::vat_freeze_details(err),
    })
}

/// Un refus de fond d'une écriture codée ([`DbError::VatLineRefused`]) dans une
/// acceptation par lot : le code et les `details` de la réponse HTTP
/// ([`crate::errors::vat_line_db_refusal`], une seule table), jamais un repli
/// `DATABASE_ERROR`. `None` pour toute autre erreur. Un seul constructeur pour
/// les voies du lot (facture, facture fournisseur, règle, groupe).
pub(super) fn vat_line_failed_proposal(
    bank_transaction_id: i64,
    err: &DbError,
) -> Option<FailedProposal> {
    let (_, code, _, details) = crate::errors::vat_line_db_refusal(err)?;
    Some(FailedProposal {
        bank_transaction_id,
        error_code: code.to_string(),
        details: Some(details),
    })
}

/// Story 15-12b (#543, AC 11) — le refus « exercice postérieur clos » dans une
/// acceptation par lot : le filet de `journal_entries::create_in_tx_inner`
/// refuse toute écriture dans un exercice dont un exercice postérieur est clos
/// (état hérité), et le § *Pattern batch* du `CLAUDE.md` exige un **code
/// canonique** dans `failed[]`, jamais un repli `DATABASE_ERROR`.
///
/// ⛔ **Un seul constructeur pour les DEUX sites** (patron de
/// [`period_locked_failed_proposal`]) : le bras de
/// [`project_error_to_failed_proposal`] (voies « facture » et « ventilé ») et
/// la branche en ligne d'`accept_one_rule` (voie « règle »). Le code est un
/// **littéral**, visible au `grep` du décompte des codes de
/// `failed-proposal-label.ts`.
///
/// `details` : `{ fiscalYearId, fiscalYearName }` — l'exercice postérieur clos
/// le plus proche —, plus `projectId` quand il est connu ; **omis** quand il
/// vaut `None` (voie « règle » et « ventilé »), jamais publié à `null`.
pub(super) fn later_fiscal_year_closed_failed_proposal(
    bank_transaction_id: i64,
    project_id: Option<i64>,
    fiscal_year_id: i64,
    fiscal_year_name: &str,
) -> FailedProposal {
    let mut obj = serde_json::Map::new();
    obj.insert(
        "fiscalYearId".to_string(),
        serde_json::json!(fiscal_year_id),
    );
    obj.insert(
        "fiscalYearName".to_string(),
        serde_json::json!(fiscal_year_name),
    );
    if let Some(pid) = project_id {
        obj.insert("projectId".to_string(), serde_json::json!(pid));
    }
    FailedProposal {
        bank_transaction_id,
        error_code: "LATER_FISCAL_YEAR_CLOSED".to_string(),
        details: Some(serde_json::Value::Object(obj)),
    }
}

/// Story 15-5b (AC3, AC4, #427) — le refus d'un compte de contrepartie **non
/// imputable** dans une acceptation par lot, sous la forme du § *Pattern batch*
/// du `CLAUDE.md` : `failed[]` avec `errorCode = "ACCOUNT_NOT_POSTABLE"` et
/// `details = { "rejected": [{ "accountId", "accountNumber" }] }`.
///
/// Le code et le détail sont ceux du HTTP 400 de la variante
/// [`DbError::AccountsNotPostable`] : le code est lu par
/// [`DbError::error_code`], le détail par
/// [`kesh_db::errors::NonPostableAccounts::details`] — seul constructeur du JSON
/// `rejected` (choix C29) ; la liste est triée et dédoublonnée.
///
/// **Précondition** : `accounts` non vide, et chaque compte est de la société
/// et actif (le manquant est rendu avant, en `ACCOUNT_NOT_FOUND`).
pub(super) fn non_postable_failed_proposal(
    bank_transaction_id: i64,
    accounts: Vec<kesh_db::errors::NonPostableAccount>,
) -> FailedProposal {
    let list = kesh_db::errors::NonPostableAccounts::new(accounts);
    let details = list.details();
    FailedProposal {
        bank_transaction_id,
        error_code: DbError::AccountsNotPostable(list).error_code().to_string(),
        details: Some(details),
    }
}

/// Story 15-6d (#524, choix C-15-6-9, C-15-6-23, C-15-6-28) — la contrepartie
/// d'un rapprochement est-elle **le compte comptable du compte bancaire** ?
/// Une écriture `D banque / C banque` s'équilibre et rien, au grand livre, ne
/// la refuse : seule cette comparaison d'identifiants la ferme.
///
/// La comparaison est celle du helper commun de la 15-6b
/// ([`invoice_settlements::ensure_not_claim_account`], pure) — sa
/// **construction** de refus (variante nommée d'un compte de créance) n'est pas
/// empruntée : le refus reste celui du flux ventilé, construit par
/// [`counterparty_is_bank_ledger_failed_proposal`] (lot) et
/// [`counterparty_is_bank_ledger_error`] (routes directes).
///
/// **Place sur les quatre chemins** (même réponse pour un même défaut) :
/// **après** le contrôle du compte de banque actif (archivé →
/// `BANK_ACCOUNT_NOT_CONFIGURED`), **avant** la validation de la contrepartie
/// (`ACCOUNT_NOT_FOUND`, puis `ACCOUNT_NOT_POSTABLE`) — si bien qu'un compte de
/// banque devenu non imputable pris pour contrepartie rend ce refus, et non
/// `ACCOUNT_NOT_POSTABLE`, qui inviterait à agir sur la mauvaise chose.
///
/// La valeur comparée est celle qui construit l'écriture : aucun verrou n'est
/// nécessaire pour que l'égalité soit sûre.
fn is_bank_ledger(counterparty_account_id: i64, bank_ledger_account_id: i64) -> bool {
    invoice_settlements::ensure_not_claim_account(counterparty_account_id, bank_ledger_account_id)
        .is_err()
}

/// Story 15-6d (AC3) — le refus **par lot** d'une contrepartie égale au compte
/// de banque, pour `accept_one_split` et `accept_one_rule` : `failed[]` avec
/// `errorCode = "VALIDATION_ERROR"` et `details = { "reason":
/// "counterparty_equals_bank_ledger" }` — la forme du flux ventilé existant,
/// que la règle reprend (cf. [`is_bank_ledger`] pour la place).
pub(super) fn counterparty_is_bank_ledger_failed_proposal(
    bank_transaction_id: i64,
) -> FailedProposal {
    FailedProposal {
        bank_transaction_id,
        error_code: "VALIDATION_ERROR".to_string(),
        details: Some(serde_json::json!({ "reason": "counterparty_equals_bank_ledger" })),
    }
}

/// Story 15-6d (AC3) — le refus **direct** d'une contrepartie égale au compte
/// de banque, pour `post_split` et `post_manual` : 400 `VALIDATION_ERROR`, dont
/// le texte nomme le champ en cause (`splits[{idx}].counterpartyAccountId` ou
/// `counterpartyAccountId`). ⚠️ Limite héritée de `post_split` : le message est
/// en français en dur, non traduit ; le code est le champ stable.
fn counterparty_is_bank_ledger_error(field: &str) -> AppError {
    AppError::Validation(format!("{field} ne peut pas être le compte ledger banque"))
}

/// Story 37-3a (AC-5) — les refus du contrôle central des lignes en devise dans
/// une acceptation par lot, sous la forme du § *Pattern batch* du `CLAUDE.md` :
/// le **code canonique** et les `details` du refus HTTP
/// ([`crate::errors::fx_db_refusal`], une seule table), jamais un repli
/// `DATABASE_ERROR`. Couvre `ACCOUNT_REQUIRES_CURRENCY`,
/// `FX_MULTIPLE_CURRENCIES` et `MULTI_CURRENCY_DISABLED` (`details.fiscalYearId`)
/// — les seuls qu'un rapprochement, qui n'écrit qu'en CHF, puisse rencontrer —
/// et, par prudence, les autres refus du contrôle central.
///
/// ⛔ **Un seul constructeur pour les quatre sites** (patron de
/// [`period_locked_failed_proposal`]) : `project_error_to_failed_proposal`,
/// `supplier_payment_error_to_failed_proposal`, `accept_one_rule` et le
/// règlement groupé (`reconciliation_group::group_error_to_failed_proposal`). `None` pour toute autre variante.
pub(super) fn fx_failed_proposal(
    bank_transaction_id: i64,
    err: &DbError,
) -> Option<FailedProposal> {
    let (error_code, details) = match err {
        // Même forme de `details` que la réponse HTTP (`errors.rs`) : la clé
        // `fiscalYearId` n'est posée que pour un exercice (revue de code P1).
        DbError::MultiCurrencyDisabled { fiscal_year_id } => (
            err.error_code(),
            match fiscal_year_id {
                Some(id) => serde_json::json!({ "fiscalYearId": id }),
                None => serde_json::json!({}),
            },
        ),
        DbError::RateUnavailable { currency, month } => (
            err.error_code(),
            serde_json::json!({ "currency": currency, "month": month.format("%Y-%m-01").to_string() }),
        ),
        other => {
            let (_, code, _, details) = crate::errors::fx_db_refusal(other)?;
            (code, details)
        }
    };
    Some(FailedProposal {
        bank_transaction_id,
        error_code: error_code.to_string(),
        details: Some(details),
    })
}

pub(super) fn project_error_to_failed_proposal(
    bank_transaction_id: i64,
    project_id: Option<i64>,
    err: DbError,
) -> FailedProposal {
    if let Some(fp) = fx_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    // Story 84-2 (AC-8) — un décompte de TVA déposé : refus MÉTIER, symétrique
    // du gel de compte.
    if let Some(fp) = vat_freeze_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    // Un refus de fond d'une écriture codée (rangs de l'Epic 81) — le transfert
    // d'une pièce en attente dans une année en TDFN —, jamais `DATABASE_ERROR`.
    if let Some(fp) = vat_line_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    let details = |extra: Option<&str>| {
        let mut obj = serde_json::Map::new();
        if let Some(pid) = project_id {
            obj.insert("projectId".to_string(), serde_json::json!(pid));
        }
        if let Some(msg) = extra {
            obj.insert("message".to_string(), serde_json::json!(msg));
        }
        if obj.is_empty() {
            None
        } else {
            Some(serde_json::Value::Object(obj))
        }
    };
    match &err {
        DbError::IllegalStateTransition(msg) if msg.contains("projet") => FailedProposal {
            bank_transaction_id,
            error_code: "PROJECT_ARCHIVED".to_string(),
            details: details(Some(msg)),
        },
        DbError::NotFound => FailedProposal {
            bank_transaction_id,
            error_code: "PROJECT_NOT_FOUND".to_string(),
            details: details(None),
        },
        // ⛔ Story 24-4c (#380) — le verrou de période. SANS ce bras, un
        // rapprochement antidaté tomberait dans le `_` ci-dessous et serait
        // rapporté au client comme `DATABASE_ERROR` : une panne de base là où
        // il s'agit d'un refus MÉTIER parfaitement légitime.
        //
        // ⚠️ C'est le § *Pattern batch* du `CLAUDE.md` qui l'exige — « error_code :
        // constante canonique », jamais un repli générique — et il déclare les
        // trois `accept_one_*` inviolables sur ce point.
        DbError::PeriodLocked {
            locked_through,
            attempted,
        } => period_locked_failed_proposal(
            bank_transaction_id,
            project_id,
            *locked_through,
            *attempted,
        ),
        // Story 15-12b (#543, AC 11) — le filet sous un bilan clos : un refus
        // MÉTIER (état hérité des exercices), jamais `DATABASE_ERROR`.
        DbError::LaterFiscalYearClosed {
            fiscal_year_id,
            fiscal_year_name,
        } => later_fiscal_year_closed_failed_proposal(
            bank_transaction_id,
            project_id,
            *fiscal_year_id,
            fiscal_year_name,
        ),
        // Story 88-1b (AC-9) — un compte gelé à la date de l'écriture : un
        // refus MÉTIER, symétrique du verrou de période.
        DbError::AccountFrozen {
            account_id,
            account_number,
            level,
            frozen_through,
            attempted,
        } => account_frozen_failed_proposal(
            bank_transaction_id,
            *account_id,
            account_number,
            *level,
            *frozen_through,
            *attempted,
        ),
        _ => database_error_failed_proposal(
            bank_transaction_id,
            "rapprochement : création de l'écriture ou validation du projet analytique",
            &err,
        ),
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectResponse {
    pub rejected: Vec<RejectedProposal>,
    pub failed: Vec<FailedProposal>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectedProposal {
    pub bank_transaction_id: i64,
    pub rejected_at: chrono::DateTime<chrono::Utc>,
}

// ============================================================
// Request shapes
// ============================================================

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetProposalsQuery {
    pub bank_account_id: i64,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptBody {
    pub bank_account_id: i64,
    pub proposals: Vec<AcceptProposal>,
}

/// Une proposition d'`…/accept` : son contenu propre à chaque type, et
/// l'enveloppe commune aux sept (#2370, D2).
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AcceptProposal {
    /// Les écritures semblables que l'utilisateur a vues et confirmées
    /// (`alreadyBooked.journalEntryIds`, ou la liste du refus). Absent, `null`
    /// ou vide : rien n'a été vu.
    #[serde(default)]
    pub acknowledged_entry_ids: Option<Vec<i64>>,
    #[serde(flatten)]
    pub input: AcceptProposalInput,
}

impl AcceptProposal {
    fn bank_transaction_id(&self) -> i64 {
        self.input.bank_transaction_id()
    }

    /// Les écritures que la proposition dit avoir vues ; aucune par défaut.
    fn acknowledged(&self) -> &[i64] {
        self.acknowledged_entry_ids.as_deref().unwrap_or_default()
    }
}

/// Story 8-5a-bis Q2 breaking — enum tagged Serde sur le champ `type`.
///
/// - `type: "invoice"` (8-4 héritée) : matching tx ↔ facture validée.
/// - `type: "split"` (8-5a-bis) : équivalent batch de `/split` standalone
///   (éclate tx en N+1 lignes JE). Path-dep `bank_account.journal_account_id`
///   résolu serveur-side inside `accept_one_split` (H1 Pass 4).
/// - `type: "manual"` (réservé v0.2 — Manual standalone via `/manual`).
/// - `type: "rule"` (réservé 8-5b).
///
/// Pas de `derive(Copy)` (F11'' Pass 3) car `Vec<SplitProposalLine>` +
/// `Decimal` ne sont pas `Copy`. Les call-sites internes utilisent
/// `clone()` quand nécessaire.
#[derive(Debug, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum AcceptProposalInput {
    #[serde(rename = "invoice", rename_all = "camelCase")]
    Invoice {
        bank_transaction_id: i64,
        invoice_id: i64,
    },
    #[serde(rename = "split", rename_all = "camelCase")]
    Split {
        bank_transaction_id: i64,
        splits: Vec<SplitProposalLine>,
        /// M6''' Pass 3 Opus — `value_date` optional cohérent avec `/split`
        /// standalone. Si absent → handler default = 3 couches
        /// `body.value_date.or(tx.value_date).unwrap_or(tx.booking_date)`.
        ///
        /// Story 33-4 — hors de la plage de la base, refusée par
        /// `accept_one_split` pour cette seule proposition (*Pattern batch*).
        #[serde(default)]
        value_date: Option<NaiveDate>,
    },
    /// Story 8-5b FR47 — application d'une `reconciliation_rule` pour
    /// créer un journal_entry sans facture pré-existante. Le serveur
    /// résout serveur-side : (a) ledger banque via
    /// `bank_account.journal_account_id`, (b) re-validation match au
    /// step 7 anti-race, (c) optimistic version check `AND version = ?`
    /// au step 13 (Pass 1 code review HIGH EC1 fix — pas de `SELECT FOR
    /// UPDATE` sur bank_transactions ; le serialization repose
    /// exclusivement sur l'advisory lock du compte, `with_counterparty_locks`).
    /// Pas de body `value_date` v0.1
    /// (Pass 3 R3 — l'utilisateur fait confiance à `tx.value_date`).
    #[serde(rename = "rule", rename_all = "camelCase")]
    Rule {
        bank_transaction_id: i64,
        rule_id: i64,
        counterparty_account_id: i64,
        /// Story 82-5a (AC-5) — le choix du code TVA de la ligne de
        /// contrepartie, à trois états : absent = la proposition du serveur,
        /// `null` = sans code, nombre = ce code.
        #[serde(default, deserialize_with = "crate::helpers::double_option")]
        vat_code_id: Option<Option<i64>>,
    },
    /// Story 30-1b (#686, AC-b6) — le règlement d'une facture fournisseur
    /// **validée** (`open`) par un **débit** : `accept_one_supplier_invoice`.
    #[serde(rename = "supplier_invoice", rename_all = "camelCase")]
    SupplierInvoice {
        bank_transaction_id: i64,
        supplier_invoice_id: i64,
    },
    /// Story 43-2 (#823) — **une** transaction au crédit règle **plusieurs**
    /// factures clients (1 à 50 ; une seule sans `differenceAccountId` seulement si
    /// ses frais de rappel couvrent l'écart, Story 101-9b ; l'écart ne corrige pas la
    /// TVA), de tiers quelconques :
    /// `reconciliation_group::accept_one_invoice_group`, par
    /// `grouped_settlements::settle_invoices_in_tx` (Story 43-1a).
    /// `differenceAccountId` : le compte de l'écart au centime `e`, choisi par
    /// l'utilisateur, obligatoire dès que `e ≠ 0`, ignoré sinon.
    #[serde(rename = "invoice_group", rename_all = "camelCase")]
    InvoiceGroup {
        bank_transaction_id: i64,
        invoice_ids: Vec<i64>,
        #[serde(default)]
        difference_account_id: Option<i64>,
    },
    /// Story 43-2 (#823, D4 ; sort avec la 43-1b) — **une** transaction au
    /// débit règle **plusieurs** factures fournisseur `open` (1 à 50 ; une seule
    /// avec `differenceAccountId` pour un écart, Story 101-9b) :
    /// `reconciliation_group::accept_one_supplier_invoice_group`, par
    /// `grouped_settlements::pay_supplier_invoices_in_tx` (Story 43-1b).
    #[serde(rename = "supplier_invoice_group", rename_all = "camelCase")]
    SupplierInvoiceGroup {
        bank_transaction_id: i64,
        supplier_invoice_ids: Vec<i64>,
        #[serde(default)]
        difference_account_id: Option<i64>,
    },
    /// Story tva4b-4 (AC-7) — le paiement (débit) ou le remboursement (crédit)
    /// d'une dette de TVA : `target` = `{ kind: "vat_return", id }` (AC-2 ;
    /// l'Epic 87 ajoute `vat_instalment`). Une valeur de `kind` inconnue est
    /// un corps invalide (`400`, message de l'extracteur) :
    /// `reconciliation_vat::accept_one_vat_liability`.
    #[serde(rename = "vat_liability", rename_all = "camelCase")]
    VatLiability {
        bank_transaction_id: i64,
        target: super::reconciliation_vat::VatLiabilityTargetInput,
    },
}

impl AcceptProposalInput {
    /// Helper d'extraction du `bank_transaction_id` indépendamment du
    /// variant — utilisé par le pré-flight `post_accept` (validation
    /// surface + batch ownership) avant le dispatch dans `accept_one`.
    fn bank_transaction_id(&self) -> i64 {
        match self {
            AcceptProposalInput::Invoice {
                bank_transaction_id,
                ..
            }
            | AcceptProposalInput::Split {
                bank_transaction_id,
                ..
            }
            | AcceptProposalInput::Rule {
                bank_transaction_id,
                ..
            }
            | AcceptProposalInput::SupplierInvoice {
                bank_transaction_id,
                ..
            }
            | AcceptProposalInput::InvoiceGroup {
                bank_transaction_id,
                ..
            }
            | AcceptProposalInput::SupplierInvoiceGroup {
                bank_transaction_id,
                ..
            }
            | AcceptProposalInput::VatLiability {
                bank_transaction_id,
                ..
            } => *bank_transaction_id,
        }
    }

    /// Les comptes du plan des contreparties que la proposition **nomme** et que
    /// l'écriture touchera (#2378) : [`with_counterparty_locks`] verrouille les
    /// comptes bancaires qu'ils lient.
    ///
    /// Les cinq autres types n'en nomment aucun qui puisse être l'autre côté
    /// d'un virement : le règlement d'une facture n'a jamais d'autre côté
    /// (`reconciliation_link::other_side_predicate`), et la dette de TVA se
    /// solde sur un compte que le serveur choisit. Sans `_` : un type de plus
    /// devra se prononcer.
    fn counterparty_ledgers(&self) -> Vec<i64> {
        match self {
            AcceptProposalInput::Rule {
                counterparty_account_id,
                ..
            } => vec![*counterparty_account_id],
            AcceptProposalInput::Split { splits, .. } => {
                splits.iter().map(|s| s.counterparty_account_id).collect()
            }
            AcceptProposalInput::Invoice { .. }
            | AcceptProposalInput::SupplierInvoice { .. }
            | AcceptProposalInput::InvoiceGroup { .. }
            | AcceptProposalInput::SupplierInvoiceGroup { .. }
            | AcceptProposalInput::VatLiability { .. } => Vec::new(),
        }
    }
}

/// Les valeurs admises pour `type` dans `POST /reconciliation/accept`, telles
/// que le message de l'extracteur les nomme (Story 43-2 : six avec le type
/// fournisseur groupé, D4 ; Story tva4b-4 : sept avec `vat_liability`).
pub(crate) const ACCEPT_PROPOSAL_TYPES: &str = "[\"invoice\", \"split\", \"rule\", \"supplier_invoice\", \"invoice_group\", \"supplier_invoice_group\", \"vat_liability\"]";

/// Story 8-5a-bis — ligne de split dans le body `/accept type='split'`
/// (équivalent du `SplitLineInput` côté `/split` standalone).
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SplitProposalLine {
    pub counterparty_account_id: i64,
    pub amount: Decimal,
    pub description: String,
    /// Projet analytique de cette ligne de ventilation (Story 19-5) —
    /// optionnel. Validé per-ligne par `create_in_tx`.
    #[serde(default)]
    pub project_id: Option<i64>,
}

/// Extracteur custom pour `AcceptBody` — convertit les rejets serde en
/// `AppError::Validation` (400 `VALIDATION_ERROR`) au lieu du 422 Axum
/// natif.
///
/// **F9 Pass 1** : sans cet extracteur, un body absent du champ `type`
/// retourne 422 (Axum default sur `serde(tag)` désérialisation échouée).
/// AC #100 exige 400 explicite. Pattern repris de
/// `routes::bank_accounts::PatchJournalLinkBodyExtractor`.
pub struct AcceptBodyExtractor(pub AcceptBody);

impl<S> FromRequest<S> for AcceptBodyExtractor
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<AcceptBody>::from_request(req, state).await {
            Ok(Json(body)) => Ok(Self(body)),
            Err(rej) => Err(crate::extractors::rejet_json(&rej, "reconciliation::AcceptBodyExtractor", || {
                format!(
                    "corps JSON invalide : champ mal formé, ou champ `type` manquant — valeurs acceptées pour `type` : {ACCEPT_PROPOSAL_TYPES}"
                )
            })
            .into_response()),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectBody {
    pub bank_account_id: i64,
    pub bank_transaction_ids: Vec<i64>,
}

// ============================================================
// GET /proposals
// ============================================================

/// Handler `GET /api/v1/reconciliation/proposals?bankAccountId={id}&limit={n}`.
/// Read-only — pas de mutex acquis (cf. spec MP5-3 Pass 5).
///
/// Architecture 4-pass (cf. T5.2 step 3) :
/// 1. Load all pending transactions (1 query).
/// 2. Pour chaque tx : load candidates (1 query par tx = N queries).
/// 3. Collect distinct contact_ids → batch-load contacts (1 query).
/// 4. Score per-tx in-memory.
pub async fn get_proposals(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Query(query): Query<GetProposalsQuery>,
) -> Result<Json<GetProposalsResponse>, AppError> {
    if query.bank_account_id <= 0 {
        return Err(AppError::Validation(
            "bankAccountId doit être strictement positif".into(),
        ));
    }
    // M9 Pass 1 — cap limit à `MAX_PROPOSALS_LIMIT` pour éviter DoS via
    // `?limit=999999`.
    let limit = query
        .limit
        .filter(|&l| l > 0)
        .map(|l| l.min(MAX_PROPOSALS_LIMIT))
        .unwrap_or(DEFAULT_PROPOSALS_LIMIT);

    // Pré-flight HP3-4 — bank_account ownership check + archived guard
    // (Story v014-1, FINDING-6 Pass 3 Opus — anti-énumération KF-002).
    let ba_check = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        query.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;
    if ba_check.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 74-1 (#1468, D3) — un compte de prestataire ne se rapproche que par
    // la revue de son prestataire : `409 BANK_ACCOUNT_IS_PROVIDER`, après
    // « archivé ». Une liste vide tairait la cause.
    super::bank_imports::refuse_provider_account(&ba_check)?;

    // Pass 1 : load all pending transactions (1 query).
    // H6 Pass 1 — fetch `limit + 1` pour détecter la présence de plus
    // de résultats (pagination indicator `has_more`). On truncate à
    // `limit` avant le scoring pour ne pas exposer la sentinelle.
    let mut transactions = reconciliation_repo::find_pending_transactions_for_account(
        &state.pool,
        current_user.company_id,
        query.bank_account_id,
        limit + 1,
    )
    .await?;
    let has_more = transactions.len() as i64 > limit;
    if has_more {
        transactions.truncate(limit as usize);
    }

    // Story tva4b-4 (AC-3) — les cibles payables de la société (décomptes de
    // TVA déposés au montant confirmé, non payés), lues UNE fois par requête,
    // et seulement si la page porte une transaction.
    let vat_payables = if transactions.is_empty() {
        Vec::new()
    } else {
        let mut conn = state
            .pool
            .acquire()
            .await
            .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
        kesh_db::repositories::vat_liabilities::find_payable(&mut conn, current_user.company_id)
            .await?
    };

    // Pass 3.5 avancée (Story 29-6, #665, revue P1) : les règles actives sont
    // lues avant le Pass 2, qui ne cherche les factures trop-perçues que s'il
    // existe une règle à garder.
    let active_rules =
        reconciliation_rules::find_active_for_company(&state.pool, current_user.company_id).await?;

    // Pass 2 : per tx, load candidates + accumulate distinct contact_ids.
    // Un crédit lit les factures client et celles que le paiement dépasse de
    // quelques centimes (jamais proposées ; lues pour garder la règle,
    // Pass 4) ; un débit, les factures fournisseur (Story 30-1b).
    let mut tx_candidates: Vec<(BankTransaction, TxDocuments)> =
        Vec::with_capacity(transactions.len());
    let mut distinct_contact_ids: std::collections::HashSet<i64> = std::collections::HashSet::new();
    let underpayment_tolerance = Decimal::new(AMOUNT_TOLERANCE_HUNDREDTHS, 2);
    // Story 34-4 (#828, AC-1, AC-3, AC-8) — pour chaque transaction de la page,
    // ce qui ressemble déjà à elle aux livres : deux lectures ordinaires **par
    // page** (et non trois par transaction, AC-8), qui rendent les nombres
    // mêmes des fonctions du dialogue de rattachement, avec ses paramètres
    // (compte du grand livre lu ci-dessus, `link_amount_tolerance`). Sans compte
    // du grand livre, compte bancaire clos (le dialogue y est refusé en 409,
    // `link_preflight` ; revue P1 B1-3), ou pour une transaction non
    // rattachable : absente de la table, d'où `null`. Une erreur de lecture fait
    // échouer la route.
    let ledger_for_signal = ba_check
        .journal_account_id
        .filter(|_| !ba_check.is_closed());
    // Story 38-11c1 (AC-1) — la devise de ce compte du grand livre, lue sur le
    // pool à côté de `ba_check` (qui ne porte que `journal_account_id`), comme
    // au pré-vol du dialogue : la page compte ses mouvements dans cette devise.
    let ledger_for_signal = match ledger_for_signal {
        Some(ledger) => Some((
            ledger,
            kesh_db::repositories::reconciliation_link::bank_ledger_currency(
                &state.pool,
                current_user.company_id,
                ledger,
            )
            .await?,
        )),
        None => None,
    };
    let mut already_booked_by_tx: HashMap<i64, AlreadyBooked> = match ledger_for_signal {
        Some((ledger, ledger_currency)) => {
            let mut conn = state
                .pool
                .acquire()
                .await
                .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
            kesh_db::repositories::reconciliation_link::count_already_booked_for_page(
                &mut conn,
                current_user.company_id,
                query.bank_account_id,
                ledger,
                &ledger_currency,
                &transactions,
                link_amount_tolerance(),
            )
            .await?
            .into_iter()
            .map(|(id, c)| {
                (
                    id,
                    AlreadyBooked {
                        settlement_count: c.settlement_count,
                        entry_count: c.entry_count,
                        matched_elsewhere_count: c.matched_elsewhere_count,
                        provider_posted_count: c.provider_posted_count,
                        journal_entry_ids: c.journal_entry_ids,
                    },
                )
            })
            .collect()
        }
        None => HashMap::new(),
    };
    // Story 111-9 (#1033) — une carte de crédit ne propose aucune facture
    // client (l'acceptation la refuserait, `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD`) :
    // liste vide, sans erreur.
    let carte = ba_check.account_kind == BankAccountKind::CreditCard;
    // Story 116-2a (AC-1) — une vérification par page : sans loyer ouvert, ou
    // sans crédit à rapprocher, les crédits ne lisent rien de plus.
    let search_rents = !carte
        && transactions
            .iter()
            .any(|t| t.currency == "CHF" && t.amount > Decimal::ZERO)
        && reconciliation_repo::has_open_rent(&state.pool, current_user.company_id).await?;
    // Story 120-1 (#2092) — la facture que désigne la référence QR de chaque crédit,
    // candidate ou non : elle écarte la règle. Lue ici, sur une seule connexion rendue
    // avant le Pass 2, car la notation (Pass 4) est synchrone ; même sans règle active,
    // car l'avis se pose aussi. Aucune requête pour un crédit sans QRR. Jamais sur une
    // carte de crédit, comme à l'acceptation (`load_rule_mask`).
    let mut designees: HashMap<i64, FactureDesignee> = HashMap::new();
    if !carte && !transactions.is_empty() {
        let mut conn = state
            .pool
            .acquire()
            .await
            .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
        for tx in &transactions {
            if let Some(f) = facture_designee(&mut conn, current_user.company_id, tx).await? {
                designees.insert(tx.id, f);
            }
        }
    }
    for tx in transactions {
        // A6-2 Pass 6 — currency tx-side guard (mono-CHF v0.1, cf. L38).
        // Skip transactions non-CHF. Défense en profondeur : depuis la
        // Story 27-2, aucun import n'enregistre de transaction non CHF
        // (CAMT et CSV à colonne Devise refusés, CSV sans colonne en CHF).
        if tx.currency != "CHF" {
            tx_candidates.push((tx, TxDocuments::Nothing));
            continue;
        }
        // Un montant nul ne reçoit aucune facture, ni client ni fournisseur
        // (Story 30-1b, AC-b4) ; la règle reste calculée pour lui (P-H7).
        if tx.amount.is_zero() {
            tx_candidates.push((tx, TxDocuments::Nothing));
            continue;
        }
        // Story 30-1b (#686, AC-b4) — un DÉBIT reçoit les factures
        // fournisseur, jamais une facture client (#482). Trois lectures
        // ordinaires (AC-b3) : les candidates de la fenêtre fournisseur, les
        // factures qui masquent la règle, la facture du lot en cours sur ce
        // compte.
        if tx.amount < Decimal::ZERO {
            let amount = tx.amount.abs();
            let candidates = reconciliation_repo::find_open_supplier_invoices_for_window(
                &state.pool,
                current_user.company_id,
                InvoiceDateWindow::for_supplier_transaction(&tx),
                amount,
            )
            .await?;
            let masking = reconciliation_repo::find_supplier_invoices_masking(
                &state.pool,
                current_user.company_id,
                amount,
            )
            .await?;
            let account_batch = reconciliation_repo::find_open_supplier_invoice_in_account_batch(
                &state.pool,
                current_user.company_id,
                query.bank_account_id,
                amount,
            )
            .await?;
            // Les contacts des candidates ET des masquantes : l'indice
            // « fournisseur » d'une facture masquante se lit sur eux (P5, F5).
            for si in candidates.iter().chain(&masking) {
                if si.contact_id > 0 {
                    distinct_contact_ids.insert(si.contact_id);
                }
            }
            tx_candidates.push((
                tx,
                TxDocuments::Supplier {
                    candidates,
                    masking,
                    account_batch,
                },
            ));
            continue;
        }
        // Un CRÉDIT garde exactement le chemin d'avant la Story 30-1b : les
        // factures client ; il ne reçoit jamais de facture fournisseur.
        // Story 28-7 (#548) — la fenêtre de dates de l'acceptation, sur la
        // même date (valeur, à défaut comptabilisation) : une facture
        // proposée est une facture que `accept_one_invoice` admet. Story 29-2
        // (#529) : sa borne basse porte sur la date d'ancrage (date, échéance,
        // jour de Zurich du dernier rappel non annulé, Story 36-10) — même règle
        // des deux côtés, en deux écritures (prédicat SQL ici, Rust à
        // l'acceptation) tenues d'accord par le test
        // `proposal_and_acceptance_agree_on_the_zurich_day_of_the_last_reminder`.
        let candidates = if carte {
            Vec::new()
        } else {
            reconciliation_repo::find_unpaid_invoices_for_window(
                &state.pool,
                current_user.company_id,
                InvoiceDateWindow::for_transaction(&tx),
                tx.amount,
                underpayment_tolerance,
            )
            .await?
        };
        // Story 116-2a (#223, AC-1) — les loyers que ce paiement laisse en partie
        // dus, au-delà de la tolérance ci-dessus.
        let underpaid_rents = if search_rents {
            reconciliation_repo::find_underpaid_rents_for_window(
                &state.pool,
                current_user.company_id,
                InvoiceDateWindow::for_transaction(&tx),
                tx.amount,
                underpayment_tolerance,
            )
            .await?
        } else {
            UnderpaidRents {
                rents: Vec::new(),
                truncated: false,
            }
        };
        // Story 29-6 (#665, revue de code P1, E1) — les factures que la borne
        // basse vient d'écarter (le paiement les dépasse de 1 à 5 centimes).
        // Avant la story, elles étaient candidates et, portant un indice,
        // passaient devant la règle d'affectation ; sans elles, la règle
        // deviendrait la proposition, et *Accepter* porterait en produit le
        // paiement d'un client identifié, la facture restant due. Lues
        // seulement si une règle existe : sans règle, il n'y a rien à garder.
        let slightly_overpaid = if carte || active_rules.is_empty() {
            Vec::new()
        } else {
            reconciliation_repo::find_invoices_slightly_overpaid_for_window(
                &state.pool,
                current_user.company_id,
                InvoiceDateWindow::for_transaction(&tx),
                tx.amount,
                // La tolérance d'avant la story valait des deux côtés : les
                // factures qu'elle admettait au-dessous sont celles-ci.
                underpayment_tolerance,
            )
            .await?
        };
        for cand in candidates
            .iter()
            .chain(&underpaid_rents.rents)
            .chain(&slightly_overpaid)
        {
            // M1 Pass 1 — guard `contact_id > 0` : l'entité Invoice
            // expose `contact_id: i64` (pas `Option<i64>`) avec sentinel
            // 0 = pas de contact lié. Insérer 0 dans le set provoquerait
            // un SELECT inutile sur contact_id=0 (jamais existant).
            if cand.invoice.contact_id > 0 {
                distinct_contact_ids.insert(cand.invoice.contact_id);
            }
        }
        let designee = designees.remove(&tx.id);
        tx_candidates.push((
            tx,
            TxDocuments::Client {
                candidates,
                underpaid_rents,
                slightly_overpaid,
                designee,
            },
        ));
    }

    // Pass 3 : batch-load contacts — clients et fournisseurs en un même lot,
    // découpé par tranches de `MAX_IN_CLAUSE_IDS` (Story 30-1b, P5 R1-7 : 500
    // débits peuvent porter plus de 500 contacts).
    let ids_vec: Vec<i64> = distinct_contact_ids.into_iter().collect();
    // Story 116-2a (AC-10) — le rappel des abandons, une lecture pour les baux de
    // tous les loyers de la page (aucune sans loyer). Story 116-2b (AC-5) : de même
    // pour les loyers ouverts de leurs locataires.
    let (lease_ids, tenant_ids): (Vec<i64>, Vec<i64>) = tx_candidates
        .iter()
        .flat_map(|(_, documents)| match documents {
            TxDocuments::Client {
                candidates,
                underpaid_rents,
                ..
            } => [candidates.as_slice(), underpaid_rents.rents.as_slice()],
            TxDocuments::Nothing | TxDocuments::Supplier { .. } => [&[][..], &[][..]],
        })
        .flatten()
        .filter(|c| c.invoice.lease_kind == Some(LeaseKind::Rent))
        .filter_map(|c| Some((c.invoice.lease_id?, c.invoice.contact_id)))
        .unzip();
    // Story 116-2c (AC-5) : et pour les noms auxquels se compare celui du payeur d'un loyer.
    let (contacts_map, payer_names, abandoned_by_lease, open_rents) = {
        let mut conn = state
            .pool
            .acquire()
            .await
            .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
        let contacts_map = reconciliation_repo::find_contacts_by_ids_chunked(
            &mut conn,
            current_user.company_id,
            &ids_vec,
        )
        .await?;
        let payer_names = RentPayerNames::load(
            &mut conn,
            current_user.company_id,
            &lease_ids,
            &tenant_ids,
            &contacts_map,
        )
        .await?;
        (
            contacts_map,
            payer_names,
            reconciliation_repo::count_abandoned_rents_by_lease(
                &mut conn,
                current_user.company_id,
                &lease_ids,
                state.horloge.aujourd_hui(),
            )
            .await?,
            reconciliation_repo::find_open_rents_by_contact(
                &mut conn,
                current_user.company_id,
                &tenant_ids,
            )
            .await?
            .into_iter()
            .map(|(contact, rents)| (contact, rents.iter().map(OpenRentView::from).collect()))
            .collect::<HashMap<i64, Vec<OpenRentView>>>(),
        )
    };

    // Pass 3.5 (Story 8-5b §rule-application) — accounts_info pour appliquer
    // rule fallback dans Pass 4 (closure sync) ; les règles actives sont lues
    // avant le Pass 2 (Story 29-6).
    // Story 82-5a (AC-2, AC-7) : le code TVA par défaut, lu ici avec le reste
    // (aucune seconde lecture du compte pour la proposition de TVA).
    let accounts_info_rows: Vec<CompteInfo> = sqlx::query_as(
        "SELECT id, number, name, postable, currency, default_vat_code_id FROM accounts WHERE company_id = ? AND active = TRUE",
    )
    .bind(current_user.company_id)
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    // Story 15-5b (AC5, #427) — l'ensemble passé à `first_matching_rule` ne
    // retient que les comptes **actifs ET imputables** : une règle dont le
    // compte est devenu non imputable (scindé en sous-comptes, compte de
    // résultat ou de clôture) n'est plus proposée, et la règle suivante qui
    // correspond l'est à sa place. Son acceptation serait de toute façon
    // refusée (`accept_one_rule`, étape 5). `accounts_info`, qui sert à
    // l'affichage, garde tous les comptes actifs. Le paramètre de
    // `kesh_reconciliation` s'appelle encore `active_account_ids` (crate hors
    // périmètre) : ce qu'il reçoit ici est plus étroit que son nom.
    //
    // Story 15-6d (AC2 bis, #524) : le compte de la banque (s'il est configuré)
    // en est **retiré** — une règle dont la contrepartie est ce compte n'est
    // plus proposée (l'acceptation la refuserait toujours, `accept_one_rule`
    // étape 4 bis) et ne masque plus une règle suivante valable. L'ensemble
    // contient donc les comptes **actifs, imputables, hors compte de la
    // banque**, et **sans devise** (ce rapprochement écrit en CHF : une règle
    // vers un compte en devise y serait refusée à l'acceptation,
    // `ACCOUNT_IN_FOREIGN_CURRENCY`, et masquerait la règle valable
    // suivante) ; le doc-comment de `first_matching_rule` (« non archivé »)
    // reste tel quel, le site d'appel fait foi.
    let bank_ledger_account_id = ba_check.journal_account_id;
    let active_account_ids: std::collections::HashSet<i64> = accounts_info_rows
        .iter()
        .filter(|(id, _, _, postable, currency, _)| {
            *postable && Some(*id) != bank_ledger_account_id && currency.is_none()
        })
        .map(|(id, _, _, _, _, _)| *id)
        .collect();
    let defauts_tva: HashMap<i64, Option<i64>> = accounts_info_rows
        .iter()
        .map(|(id, _, _, _, _, defaut)| (*id, *defaut))
        .collect();
    let accounts_info: HashMap<i64, (String, String)> = accounts_info_rows
        .into_iter()
        .map(|(id, number, name, _, _, _)| (id, (number, name)))
        .collect();
    // Story 82-5a (AC-7) — la date et le montant de chaque transaction, pour
    // le code TVA des candidats de règle (rempli après coup).
    let montants: HashMap<i64, (NaiveDate, Decimal)> = tx_candidates
        .iter()
        .map(|(t, _)| {
            (
                t.id,
                (t.value_date.unwrap_or(t.booking_date), t.amount.abs()),
            )
        })
        .collect();

    // Pass 4 : score per-tx + rule fallback + build response.
    // AC #114 (Pass 2 Q8) : une facture candidate de score ≥ 0.5 écarte la
    // règle, qui n'est pas même calculée. En dessous, la règle qui correspond
    // rejoint la liste, et `order_candidates` (Story 29-3, #527) fixe la
    // priorité : une facture qui porte un signal d'identité passe devant elle.
    // ⚠️ L'écran affiche et accepte `candidates[0]`, ou la facture client que
    // l'utilisateur choisit : la règle, elle, ne se voit qu'en tête.
    // Story 29-6 (#665, revue P1) : une facture que le paiement dépasse de
    // quelques centimes écarte aussi la règle si elle porte un indice, comme
    // sa présence parmi les candidates le faisait avant la story.
    //
    // Story 30-1b (#686, AC-b5) — pour un DÉBIT : une facture fournisseur du
    // lot en cours sur ce compte efface la ligne (`notice`) ; sinon les
    // candidates fournisseur, puis la règle, que masque aussi une facture
    // fournisseur non candidate portant un indice (`find_supplier_invoices_masking`).
    // ⛔ Rien ne lit ici les factures déjà payées : l'angle mort L1 (#671).
    let contact_name_of = |contact_id: i64| contacts_map.get(&contact_id).map(|c| c.name.clone());
    let proposals: Vec<ReconciliationProposal> = tx_candidates
        .into_iter()
        .map(|(tx, documents)| {
            let mut candidates: Vec<ReconciliationCandidate> = Vec::new();
            let mut notice: Option<ProposalNotice> = None;
            // La règle est-elle défendue par une facture ? (les critères
            // partagés avec l'acceptation d'une règle passent par
            // `rule_mask_for`, AC-b17 ; les autres sont propres à la proposition).
            let mut rule_masked = false;
            let mut rents_truncated = false;
            // Story 120-1 — la facture que désigne la référence QR (un crédit).
            let mut facture_de_la_reference: Option<FactureDesignee> = None;
            match documents {
                TxDocuments::Nothing => {}
                TxDocuments::Supplier {
                    candidates: supplier_invoices,
                    masking,
                    account_batch,
                } => {
                    if let Some(held) = account_batch {
                        // AC-b5, première ligne : ni candidate, ni règle — la
                        // sûreté prime sur la commodité. La raison est dite.
                        notice = Some(ProposalNotice::SupplierInvoiceInPaymentBatch {
                            supplier_invoice_id: held.supplier_invoice_id,
                            supplier_invoice_number: held.supplier_invoice_number,
                            internal_number: held.internal_number,
                            payment_batch_id: held.payment_batch_id,
                        });
                    } else {
                        let matches = propose_matches(
                            &tx,
                            &supplier_triples(&supplier_invoices, &contacts_map),
                        );
                        rule_masked = rule_mask_for(None, &matches, &[], None).is_some();
                        // Les masquantes non candidates : la liste pleine
                        // masque par prudence ; sinon, un indice (référence
                        // ou fournisseur) suffit — jamais le montant seul.
                        let candidate_ids: std::collections::HashSet<i64> =
                            supplier_invoices.iter().map(|s| s.id).collect();
                        let rest: Vec<kesh_db::entities::SupplierInvoice> = masking
                            .iter()
                            .filter(|s| !candidate_ids.contains(&s.id))
                            .cloned()
                            .collect();
                        let masking_full =
                            masking.len() as i64 >= reconciliation_repo::SUPPLIER_MASKING_LIMIT;
                        rule_masked = rule_masked
                            || masking_full
                            || propose_matches(&tx, &supplier_triples(&rest, &contacts_map))
                                .iter()
                                .any(|mp| bears_identity_hint(&mp.score));
                        candidates = matches
                            .into_iter()
                            .filter_map(|mp| {
                                let si =
                                    supplier_invoices.iter().find(|s| s.id == mp.document_id)?;
                                Some(ReconciliationCandidate {
                                    candidate_type: CandidateType::SupplierInvoice,
                                    invoice_id: None,
                                    supplier_invoice_id: Some(si.id),
                                    contact_name: contact_name_of(si.contact_id),
                                    invoice_number: si.supplier_invoice_number.clone(),
                                    internal_number: si.internal_number.clone(),
                                    // Le TTC au centime : le règlement
                                    // fournisseur est binaire, pas de reste dû.
                                    invoice_amount: Some(
                                        invoice_settlements::amount_due_to_centime(si.total_amount)
                                            .normalize()
                                            .to_string(),
                                    ),
                                    invoice_total_ttc: None,
                                    invoice_date: Some(si.invoice_date),
                                    unpaid_reminder_fees: None,
                                    due_date: None,
                                    contact_id: None,
                                    client_number: None,
                                    contact_city: None,
                                    lease_id: None,
                                    lease_kind: None,
                                    lease_period_start: None,
                                    lease_period_end: None,
                                    lease_abandoned_count: None,
                                    open_rents: Vec::new(),
                                    past_payment_window: false,
                                    rent_payer: RentPayer::Unknown,
                                    rule_id: None,
                                    rule_label: None,
                                    rule_match_type: None,
                                    counterparty_account_id: None,
                                    counterparty_account_name: None,
                                    score: mp.score,
                                    vat: None,
                                    vat_liability: None,
                                })
                            })
                            .collect();
                    }
                }
                TxDocuments::Client {
                    candidates: mut candidate_invoices,
                    underpaid_rents,
                    slightly_overpaid,
                    designee,
                } => {
                    // Story 116-2a (AC-3) — les deux lectures dans **un seul**
                    // appel : un même ordre (score, puis imputation) pour un loyer
                    // payé en moins et un montant exact. Le loyer que rien ne
                    // désigne en est retiré ensuite (AC-2).
                    let underpaid_ids: std::collections::HashSet<i64> =
                        underpaid_rents.rents.iter().map(|c| c.invoice.id).collect();
                    candidate_invoices.extend(underpaid_rents.rents);
                    let mut match_proposals = propose_matches(
                        &tx,
                        &client_triples(&candidate_invoices, &contacts_map, tx.amount),
                    );
                    // La référence QR dit déjà ce que le débiteur paie : une QRR de Kesh, ou
                    // celle de l'original d'une facture émise ailleurs (Story 120-1).
                    let names_a_document = carries_kesh_qrr(&tx) || designee.is_some();
                    let window = InvoiceDateWindow::for_transaction(&tx);
                    match_proposals.retain(|mp| {
                        !underpaid_ids.contains(&mp.document_id)
                            || designates_rent(&mp.score, names_a_document)
                    });
                    rents_truncated = underpaid_rents.truncated
                        && !match_proposals
                            .iter()
                            .any(|mp| firmly_identified(&mp.score));
                    // AC #114 : une facture client de score ≥ 0,5 écarte la règle.
                    // Story 29-6 (#665, revue de code P1, E1) — une facture que le
                    // paiement dépasse de 1 à 5 centimes n'est plus candidate ; si
                    // elle porte un indice (`propose_matches` ne retient que les
                    // factures de score non nul), elle garde la règle comme elle le
                    // faisait avant la story : la ligne reste « Aucune
                    // correspondance », rien n'est passé en produit. Les deux
                    // critères passent par `rule_mask_for` (Story 30-1b) ; seul le
                    // second est rejoué à l'acceptation d'une règle (AC-b17).
                    // Story 120-1 (#2092) — la facture que désigne la référence QR,
                    // candidate ou non, écarte la règle, et elle seule : les autres
                    // candidates restent. Rejoué aussi à l'acceptation.
                    let overpaid_matches = propose_matches(
                        &tx,
                        &client_triples(&slightly_overpaid, &contacts_map, tx.amount),
                    );
                    // Story 116-2a (AC-3) : une lecture coupée la retient aussi,
                    // comme la liste masquante pleine d'un débit.
                    rule_masked = rents_truncated
                        || has_strong_invoice_match(&match_proposals)
                        || rule_mask_for(None, &[], &overpaid_matches, designee.as_ref()).is_some();
                    facture_de_la_reference = designee;

                    candidates = match_proposals
                        .into_iter()
                        .filter_map(|mp| {
                            let cand = candidate_invoices
                                .iter()
                                .find(|c| c.invoice.id == mp.document_id)?;
                            let inv = &cand.invoice;
                            let contact = contacts_map.get(&inv.contact_id);
                            Some(ReconciliationCandidate {
                                candidate_type: CandidateType::Invoice,
                                invoice_id: Some(inv.id),
                                supplier_invoice_id: None,
                                contact_name: contact_name_of(inv.contact_id),
                                invoice_number: inv.invoice_number.clone(),
                                internal_number: None,
                                // #420 (25-4-c) : montant affiché dans l'UI candidats
                                // = reste dû, la grandeur comparée à la tx (après le
                                // HT, #246, puis le TTC, qui affichait 1 000 pour un
                                // solde de 600). Le TTC ne suit que si les deux diffèrent.
                                // #476 (25-4-c3-b) : l'un et l'autre AU CENTIME, comparés
                                // comme affichés — « 10.005 » ne se lit sur aucun relevé.
                                invoice_amount: Some(
                                    invoice_settlements::amount_due_to_centime(cand.amount_due)
                                        .normalize()
                                        .to_string(),
                                ),
                                invoice_total_ttc: {
                                    let due =
                                        invoice_settlements::amount_due_to_centime(cand.amount_due);
                                    let ttc =
                                        invoice_settlements::amount_due_to_centime(cand.total_ttc);
                                    (due != ttc).then(|| ttc.normalize().to_string())
                                },
                                invoice_date: Some(inv.date),
                                // Story 101-9c (#2050, Q-l) : les frais de rappel non
                                // encaissés, au centime ("0.00" sans frais), pour que
                                // l'écran reconnaisse « reste dû + frais exacts ».
                                unpaid_reminder_fees: Some(super::reconciliation_group::fixed(
                                    cand.dunning_fees,
                                    2,
                                )),
                                due_date: inv.due_date,
                                contact_id: Some(inv.contact_id),
                                client_number: contact.and_then(|c| c.client_number.clone()),
                                contact_city: contact.and_then(|c| c.address_city.clone()),
                                lease_id: inv.lease_id,
                                lease_kind: inv.lease_kind,
                                lease_period_start: inv.lease_period_start,
                                lease_period_end: inv.lease_period_end,
                                lease_abandoned_count: lease_abandoned_count(
                                    inv.lease_kind,
                                    inv.lease_id,
                                    &abandoned_by_lease,
                                ),
                                open_rents: match inv.lease_kind {
                                    Some(LeaseKind::Rent) => {
                                        open_rents.get(&inv.contact_id).cloned().unwrap_or_default()
                                    }
                                    _ => Vec::new(),
                                },
                                past_payment_window: window.payment_is_too_late(cand.anchor_date()),
                                // Posé après le tri, sur la première seulement.
                                rent_payer: RentPayer::Unknown,
                                rule_id: None,
                                rule_label: None,
                                rule_match_type: None,
                                counterparty_account_id: None,
                                counterparty_account_name: None,
                                score: mp.score,
                                vat: None,
                                vat_liability: None,
                            })
                        })
                        .collect();
                }
            }

            // Story 8-5b rule fallback. Currency CHF only (Pass 3 R1
            // currency filter cohérent L38) — déjà filtré au Pass 2 via
            // `candidate_invoices.is_empty()` quand tx.currency != "CHF",
            // mais rules NE PAS hériter du sign filter 8-4 invoice (P-H7).
            // Story 30-1b : jamais sur une ligne qui porte une `notice`.
            if notice.is_none()
                && !rule_masked
                && tx.currency == "CHF"
                && let Some(rule) = kesh_reconciliation::first_matching_rule(
                    &active_rules,
                    &tx,
                    &active_account_ids,
                )
            {
                let counterparty_display = accounts_info
                    .get(&rule.counterparty_account_id)
                    .map(|(num, name)| format!("{num} {name}"))
                    .unwrap_or_else(|| format!("compte #{}", rule.counterparty_account_id));
                candidates.push(ReconciliationCandidate {
                    candidate_type: CandidateType::Rule,
                    invoice_id: None,
                    supplier_invoice_id: None,
                    contact_name: None,
                    invoice_number: None,
                    internal_number: None,
                    invoice_amount: None,
                    invoice_total_ttc: None,
                    invoice_date: None,
                    unpaid_reminder_fees: None,
                    due_date: None,
                    contact_id: None,
                    client_number: None,
                    contact_city: None,
                    lease_id: None,
                    lease_kind: None,
                    lease_period_start: None,
                    lease_period_end: None,
                    lease_abandoned_count: None,
                    open_rents: Vec::new(),
                    past_payment_window: false,
                    rent_payer: RentPayer::Unknown,
                    rule_id: Some(rule.id),
                    rule_label: Some(rule.label.clone()),
                    rule_match_type: Some(rule.match_type.as_str().to_string()),
                    counterparty_account_id: Some(rule.counterparty_account_id),
                    counterparty_account_name: Some(counterparty_display),
                    score: MatchScore {
                        total: 1.0,
                        amount_score: 0.0,
                        reference_score: 0.0,
                        contact_score: 0.0,
                    },
                    // Rempli après coup, dans une transaction de lecture
                    // (Story 82-5a, AC-7).
                    vat: None,
                    vat_liability: None,
                });
            }

            // Story tva4b-4 (AC-5) — les candidates `vat_liability`, notées
            // contre les cibles lues une fois pour la page ; aucune pour une
            // transaction non CHF ou de montant nul, ni sur une ligne qui porte
            // une `notice` (qui va de pair avec `candidates` vide, C-4-20).
            // Aucun masquage neuf de la règle (C-4-5) : la candidate passe
            // devant elle par son rang.
            if notice.is_none() && tx.currency == "CHF" && !tx.amount.is_zero() {
                candidates.extend(super::reconciliation_vat::vat_liability_candidates(
                    &tx,
                    &vat_payables,
                ));
            }

            // Story 120-1 (#2092, D4) — l'avis de la facture désignée, une fois toutes
            // les candidates connues et seulement s'il n'en reste aucune : une `notice`
            // va toujours de pair avec `candidates` vide.
            if candidates.is_empty() && notice.is_none() {
                notice = facture_de_la_reference.map(ProposalNotice::InvoiceDesignatedByReference);
            }

            // Story 29-3 (#527) — la priorité écrite, DERNIER geste sur
            // `candidates` : l'écran affiche et accepte `candidates[0]`, sauf choix
            // d'une autre facture par l'utilisateur.
            order_candidates(&mut candidates);

            // Story 116-2c (#223, AC-1) — qui paie : une fois la première connue, et
            // pour elle seule.
            if let Some(first) = candidates.first_mut() {
                first.rent_payer = payer_names.payer_of(first, tx.counterparty_name.as_deref());
            }
            let review = row_review(&candidates);

            ReconciliationProposal {
                bank_transaction_id: tx.id,
                transaction: TransactionSummary {
                    booking_date: tx.booking_date,
                    value_date: tx.value_date,
                    amount: tx.amount.normalize().to_string(),
                    currency: tx.currency.clone(),
                    counterparty_name: tx.counterparty_name.clone(),
                    details: tx.details.clone(),
                },
                payer_customer_name: payer_customer_name(review, &candidates),
                review,
                candidates,
                notice,
                already_booked: already_booked_by_tx.remove(&tx.id),
                rents_truncated,
            }
        })
        .collect();
    let mut proposals = proposals;
    remplir_vat_candidats(
        &state.pool,
        current_user.company_id,
        &mut proposals,
        &defauts_tva,
        &montants,
    )
    .await?;

    Ok(Json(GetProposalsResponse {
        proposals,
        has_more,
    }))
}

/// Story 82-5a (AC-7) — le code TVA de chaque candidat de **règle**, dans une
/// transaction de lecture ouverte **seulement** s'il y a un tel candidat dont
/// le compte porte un défaut (sinon : aucune lecture, aucune transaction).
/// Montant : `|montant|` de la transaction, toujours en CHF ; date : la date de
/// valeur, à défaut de comptabilisation (celle de l'écriture) ; jamais en
/// devise (ce rapprochement n'écrit qu'en CHF).
async fn remplir_vat_candidats(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    proposals: &mut [ReconciliationProposal],
    defauts: &HashMap<i64, Option<i64>>,
    montants: &HashMap<i64, (NaiveDate, Decimal)>,
) -> Result<(), AppError> {
    let a_remplir = proposals.iter().any(|p| {
        p.candidates.iter().any(|c| {
            c.candidate_type == CandidateType::Rule
                && c.counterparty_account_id
                    .and_then(|id| defauts.get(&id).copied().flatten())
                    .is_some()
        })
    });
    if !a_remplir {
        return Ok(());
    }
    let mut tx = pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let mut memo = super::contrepartie_tva::MemoRevue::default();
    let mut resultat = Ok(());
    'propositions: for p in proposals.iter_mut() {
        let Some((date, montant)) = montants.get(&p.bank_transaction_id).copied() else {
            continue;
        };
        for c in p
            .candidates
            .iter_mut()
            .filter(|c| c.candidate_type == CandidateType::Rule)
        {
            let Some(compte) = c.counterparty_account_id else {
                continue;
            };
            let Some(defaut) = defauts.get(&compte).copied().flatten() else {
                continue;
            };
            let lu = super::contrepartie_tva::CompteContrepartie {
                id: compte,
                default_vat_code_id: Some(defaut),
            };
            match memo.codage(&mut tx, company_id, lu, date).await {
                Ok(Some(codage)) => {
                    c.vat = super::contrepartie_tva::vue_de_revue(
                        &codage,
                        &super::contrepartie_tva::juger_codage(&codage, montant, false),
                    );
                }
                Ok(None) => {}
                Err(e) => {
                    resultat = Err(e);
                    break 'propositions;
                }
            }
        }
    }
    // Lecture seule : rien à conclure.
    let _ = tx.rollback().await;
    resultat
}

// ============================================================
// Story 27-4 — classification d'une transaction d'un lot
// ============================================================

/// Classe une transaction d'un lot de réconciliation (`accept` ou `reject`)
/// à partir de la ligne lue pour `(company_id, bank_account_id, id)`, ou de
/// son absence — Story 27-4, AC1 (#634). Fonction **pure**, partagée par les
/// pré-vols des deux lots et par la reprise sous verrou du rejet.
///
/// Rend `None` si la transaction est **éligible**, sinon le refus à placer
/// dans `failed[]`. L'ordre des bras est la **priorité** :
///
/// | ligne lue | refus |
/// |---|---|
/// | absente — supprimée, d'une autre société, d'un autre compte | `BANK_TRANSACTION_NOT_FOUND` |
/// | rapprochée au sens d'[`is_reconciled`] | `RECONCILIATION_ALREADY_RECONCILED` |
/// | non rapprochée, `auto_match_rejected_at` non nul | `RECONCILIATION_ALREADY_REJECTED` |
/// | sinon | éligible |
///
/// - ⛔ **Anti-énumération** : les trois causes d'absence rendent le même
///   code, sans `details`, et l'appelant les obtient par la même requête
///   scopée société **et** compte.
/// - ⛔ **Une seule définition de « rapprochée »** : la fonction appelle
///   [`is_reconciled`] de la Story 27-1 et n'écrit aucun second test de
///   statut ; un statut ajouté plus tard (≠ `pending`) est refusé — la
///   classification échoue fermée.
/// - Chaque code est écrit **au site de construction**
///   (`error_code: "…".to_string()`), forme que recompte le doc-comment de
///   `failed-proposal-label.ts`.
///
/// [`is_reconciled`]: kesh_db::repositories::bank_imports::is_reconciled
fn classify_batch_transaction(id: i64, row: Option<&BankTransaction>) -> Option<FailedProposal> {
    use kesh_db::repositories::bank_imports::is_reconciled;
    match row {
        None => Some(FailedProposal {
            bank_transaction_id: id,
            error_code: "BANK_TRANSACTION_NOT_FOUND".to_string(),
            details: None,
        }),
        Some(t) if is_reconciled(t.status.as_str(), t.matched_entry_id) => Some(FailedProposal {
            bank_transaction_id: id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: None,
        }),
        Some(t) if t.auto_match_rejected_at.is_some() => Some(FailedProposal {
            bank_transaction_id: id,
            error_code: "RECONCILIATION_ALREADY_REJECTED".to_string(),
            details: None,
        }),
        Some(_) => None,
    }
}

/// Refuse en `400` un lot de plus de [`MAX_IN_CLAUSE_IDS`] identifiants,
/// **avant** toute lecture (Story 27-4, AC5) — la borne est celle du dépôt,
/// qui rendait sinon une erreur de protocole sortie en `500`.
///
/// [`MAX_IN_CLAUSE_IDS`]: reconciliation_repo::MAX_IN_CLAUSE_IDS
fn check_batch_size(len: usize) -> Result<(), AppError> {
    if len > reconciliation_repo::MAX_IN_CLAUSE_IDS {
        return Err(AppError::Validation(format!(
            "un lot ne peut pas dépasser {} transactions",
            reconciliation_repo::MAX_IN_CLAUSE_IDS
        )));
    }
    Ok(())
}

/// Réunit les refus du pré-vol et ceux du traitement sous verrou dans
/// l'ordre de `ids` (Story 27-4, AC2 et AC4) : l'ordre des propositions
/// reçues pour `accept`, l'ordre croissant pour `reject`. Les doublons étant
/// refusés en `400` avant, chaque identifiant n'a qu'une source.
fn merge_failed_in_order(
    ids: &[i64],
    mut preflight: HashMap<i64, FailedProposal>,
    locked: Vec<FailedProposal>,
) -> Vec<FailedProposal> {
    for f in locked {
        preflight.insert(f.bank_transaction_id, f);
    }
    ids.iter().filter_map(|id| preflight.remove(id)).collect()
}

// ============================================================
// POST /accept
// ============================================================

/// Handler `POST /api/v1/reconciliation/accept`. Prend ses verrous nommés —
/// celui du compte, et ceux des comptes bancaires des contreparties (#2378) —
/// **une** fois pour tout le batch (H5 Pass 1 patch), itère per-proposal avec
/// savepoints MariaDB pour partial success.
///
/// **Story 27-4 (#634)** : le pré-vol (étape 0ter) **classe** chaque
/// transaction du lot (`classify_batch_transaction`) au lieu de refuser le
/// lot entier en `400` ; seules les propositions éligibles passent sous
/// verrou, et `failed[]` réunit les deux sources **dans l'ordre des
/// propositions reçues**. Un lot sans proposition éligible répond `200`
/// sans transaction ni verrou.
pub async fn post_accept(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    AcceptBodyExtractor(body): AcceptBodyExtractor,
) -> Result<Json<AcceptResponse>, AppError> {
    // Step 0 — validation body (Q2 breaking : enum tagged, dispatch sur variant).
    if body.proposals.is_empty() {
        return Err(AppError::Validation("proposals vide".into()));
    }
    check_batch_size(body.proposals.len())?;
    if body.bank_account_id <= 0 {
        return Err(AppError::Validation(
            "bankAccountId doit être strictement positif".into(),
        ));
    }
    let mut seen_tx_ids = std::collections::HashSet::new();
    for p in &body.proposals {
        let bt_id = p.bank_transaction_id();
        if !seen_tx_ids.insert(bt_id) {
            return Err(AppError::Validation(format!(
                "bankTransactionId dupliqué dans le batch : {bt_id}"
            )));
        }
        if bt_id <= 0 {
            return Err(AppError::Validation(
                "bankTransactionId doit être strictement positif".into(),
            ));
        }
        // #2370 (D2) — ce que la demande dit avoir vu, quel que soit le type.
        preflight_acknowledged(p.acknowledged_entry_ids.as_deref())?;
        match &p.input {
            AcceptProposalInput::Invoice { invoice_id, .. } => {
                if *invoice_id <= 0 {
                    return Err(AppError::Validation(
                        "invoiceId doit être strictement positif (type='invoice')".into(),
                    ));
                }
            }
            AcceptProposalInput::SupplierInvoice {
                supplier_invoice_id,
                ..
            } => {
                if *supplier_invoice_id <= 0 {
                    return Err(AppError::Validation(
                        "supplierInvoiceId doit être strictement positif (type='supplier_invoice')"
                            .into(),
                    ));
                }
            }
            // Story tva4b-4 (AC-7) — comme `invoiceId`.
            AcceptProposalInput::VatLiability { target, .. } => {
                if target.id <= 0 {
                    return Err(AppError::Validation(
                        "target.id doit être strictement positif (type='vat_liability')".into(),
                    ));
                }
            }
            // Story 43-2 (M7) — identifiants seulement : le nombre et les
            // doublons se refusent par proposition, dans le dépôt
            // (`RECONCILIATION_GROUP_INVALID`), jamais ici.
            AcceptProposalInput::InvoiceGroup {
                invoice_ids,
                difference_account_id,
                ..
            } => {
                super::reconciliation_group::preflight_group(
                    invoice_ids,
                    *difference_account_id,
                    "invoiceIds",
                    "invoice_group",
                )?;
            }
            AcceptProposalInput::SupplierInvoiceGroup {
                supplier_invoice_ids,
                difference_account_id,
                ..
            } => {
                super::reconciliation_group::preflight_group(
                    supplier_invoice_ids,
                    *difference_account_id,
                    "supplierInvoiceIds",
                    "supplier_invoice_group",
                )?;
            }
            AcceptProposalInput::Rule {
                rule_id,
                counterparty_account_id,
                vat_code_id,
                ..
            } => {
                // Story 82-5a (AC-5) — un `vatCodeId` non positif : corps invalide.
                super::contrepartie_tva::vat_code_id_positif(*vat_code_id, "rule")
                    .map_err(AppError::Validation)?;
                // Story 8-5b — pré-validation surface du variant Rule.
                if *rule_id <= 0 {
                    return Err(AppError::Validation(
                        "ruleId doit être strictement positif (type='rule')".into(),
                    ));
                }
                if *counterparty_account_id <= 0 {
                    return Err(AppError::Validation(
                        "counterpartyAccountId doit être strictement positif (type='rule')".into(),
                    ));
                }
            }
            AcceptProposalInput::Split { splits, .. } => {
                // Story 8-5a-bis — pré-validation surface des splits inline
                // (cohérent §validation-handler-side-split steps 1, 1bis, 2).
                if splits.len() < MIN_SPLIT_LINES {
                    return Err(AppError::Validation(format!(
                        "splits doit contenir au moins {MIN_SPLIT_LINES} lignes — utilisez /accept type='invoice' ou /manual"
                    )));
                }
                if splits.len() > MAX_SPLIT_LINES {
                    return Err(AppError::Validation(format!(
                        "splits ne peut pas dépasser {MAX_SPLIT_LINES} lignes"
                    )));
                }
                for (idx, s) in splits.iter().enumerate() {
                    if s.description.chars().count() > MAX_MANUAL_DESCRIPTION_LEN {
                        return Err(AppError::Validation(format!(
                            "splits[{idx}].description trop longue (max {MAX_MANUAL_DESCRIPTION_LEN} caractères)"
                        )));
                    }
                    if s.amount <= Decimal::ZERO {
                        return Err(AppError::Validation(format!(
                            "splits[{idx}].amount doit être strictement positif (> 0)"
                        )));
                    }
                    // P1 (ECH-01) — voir commentaire post_split step 2.
                    if s.amount.scale() > 2 {
                        return Err(AppError::Validation(format!(
                            "splits[{idx}].amount précision invalide (max 2 décimales pour CHF)"
                        )));
                    }
                    if s.counterparty_account_id <= 0 {
                        return Err(AppError::Validation(format!(
                            "splits[{idx}].counterpartyAccountId doit être strictement positif"
                        )));
                    }
                }
            }
        }
    }

    // Step 0bis — bank_account ownership pré-flight (HP3-4) + archived guard
    // (Story v014-1, FINDING-6 Pass 3 Opus — anti-énumération KF-002).
    let ba_check = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;
    if ba_check.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, R1) — compte clos : chaque proposition en `failed[]`,
    // `200`, sans lire les transactions ni prendre de verrou (§ Pattern batch).
    if ba_check.is_closed() {
        let ids: Vec<i64> = body
            .proposals
            .iter()
            .map(|p| p.bank_transaction_id())
            .collect();
        return Ok(Json(AcceptResponse {
            accepted: Vec::new(),
            failed: closed_account_failed(&ids, ba_check.id),
        }));
    }
    // Story 74-1 (#1468, D2) — compte de prestataire : chaque proposition en
    // `failed[]` `BANK_ACCOUNT_IS_PROVIDER`, `200`, sans lire les transactions
    // ni prendre de verrou ; après « archivé » et « clos ». Le rejugement sous
    // verrou suit en fin de lot (`accept_once`).
    if ba_check.provider_settings.is_provider() {
        let ids: Vec<i64> = body
            .proposals
            .iter()
            .map(|p| p.bank_transaction_id())
            .collect();
        return Ok(Json(AcceptResponse {
            accepted: Vec::new(),
            failed: provider_account_failed(&ids, ba_check.id),
        }));
    }

    // Step 0ter — pré-vol par lot, hors transaction et hors verrou (MP3-3 ;
    // Story 27-4, AC2). Lecture SANS filtre de statut, puis classification de
    // chaque transaction : les refus vont dans `failed[]`, par proposition ;
    // seules les éligibles passent sous verrou.
    let tx_ids: Vec<i64> = body
        .proposals
        .iter()
        .map(|p| p.bank_transaction_id())
        .collect();
    let tx_map = reconciliation_repo::find_by_ids_for_account(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
        &tx_ids,
    )
    .await?;
    let mut preflight_failed: HashMap<i64, FailedProposal> = HashMap::new();
    let mut eligible: Vec<AcceptProposal> = Vec::with_capacity(body.proposals.len());
    for p in &body.proposals {
        let id = p.bank_transaction_id();
        match classify_batch_transaction(id, tx_map.get(&id)) {
            Some(refusal) => {
                preflight_failed.insert(id, refusal);
            }
            None => eligible.push(p.clone()),
        }
    }
    // C2 Pass 1 — `tx_map` (instantané du pré-vol) n'est pas passé dans le
    // verrou : `accept_one` recharge la transaction sous verrou (TOCTOU).
    drop(tx_map);

    // Story 27-4, AC3 — rien d'éligible : ni transaction, ni verrou.
    if eligible.is_empty() {
        return Ok(Json(AcceptResponse {
            accepted: Vec::new(),
            failed: merge_failed_in_order(&tx_ids, preflight_failed, Vec::new()),
        }));
    }
    // AC2 — `batch_size` de la trace `reconciliation.accepted` = taille du
    // lot REÇU, pas du sous-lot éligible.
    let batch_size = body.proposals.len() as i64;

    // Step 1 — une seule prise de verrous pour tout le batch (H5), le compte et
    // les comptes bancaires des contreparties (#2378), dans une tentative que
    // `retry_with` rejoue en entier sur interblocage (Story 25-4-c2, #480).
    //
    // ⛔ **Rejeu au plus dehors** — transaction neuve, verrous des comptes repris —,
    // patron de `post_cancel_reconciliation`. Deux causes, deux formes :
    // - un 1213 qui remonte **directement** par un `?` (`SAVEPOINT`, `RELEASE`)
    //   arrive en `AppError::Database(DbError::Sqlx(_))`, que `is_app_deadlock`
    //   reconnaît ;
    // - un 1213 levé **dans** une proposition y est absorbé en `FailedProposal` ;
    //   InnoDB a pourtant annulé toute la transaction, et c'est le
    //   `ROLLBACK TO SAVEPOINT` suivant qui échoue (1305) — `accept_batch` le
    //   remonte en `ReconciliationError::TransactionAborted`, rendu ici en
    //   `AppError::ReconciliationTransactionAborted`.
    // ⚠️ Prédicat LOCAL à cette route : `is_app_deadlock` reste 1213 seul, un
    // 1305 ailleurs dans le crate n'a pas ce sens. C'est pourquoi cette route
    // garde `retry_with` au lieu de l'enveloppe `retry_app_on_deadlock` — seule
    // exception, tenue par le registre (`RETRY_WITH_AUTORISE`).
    use kesh_db::retry::{DEFAULT_MAX_DEADLOCK_ATTEMPTS, retry_with};
    let company_id = current_user.company_id;
    let acteur = current_user.acteur();
    let bank_account_id = body.bank_account_id;
    // Story 43-2 — la date du jour, lue une fois avant les rejeux (patron du
    // dé-rapprochement), pour le règlement groupé.
    let aujourd_hui = state.horloge.aujourd_hui();
    // Story tva4b-4 (C-4-7) — la langue comptable, lue une fois par requête et
    // seulement si le lot porte une proposition `vat_liability`.
    let libelles_tva = if eligible
        .iter()
        .any(|p| matches!(p.input, AcceptProposalInput::VatLiability { .. }))
    {
        let company = crate::helpers::get_company_for(&current_user, &state.pool).await?;
        Some(super::reconciliation_vat::LibellesTva {
            i18n: state.i18n.clone(),
            locale: kesh_i18n::Locale::from(company.accounting_language.as_str()),
        })
    } else {
        None
    };
    let locked = retry_with(
        "reconciliation::accept",
        DEFAULT_MAX_DEADLOCK_ATTEMPTS,
        |err: &AppError| {
            crate::retry::is_app_deadlock(err)
                || matches!(err, AppError::ReconciliationTransactionAborted)
        },
        || {
            let pool = state.pool.clone();
            let proposals = eligible.clone();
            let libelles = libelles_tva.clone();
            async move {
                accept_once(
                    &pool,
                    company_id,
                    bank_account_id,
                    acteur,
                    proposals,
                    batch_size,
                    aujourd_hui,
                    libelles,
                )
                .await
            }
        },
    )
    .await?;
    Ok(Json(AcceptResponse {
        accepted: locked.accepted,
        failed: merge_failed_in_order(&tx_ids, preflight_failed, locked.failed),
    }))
}

/// Prend les verrous nommés du compte de la transaction `bank_account_id`
/// **et** de tous les comptes bancaires liés aux comptes du plan
/// `counterparty_ledgers` (clos et archivés compris), puis joue `f` dans une
/// transaction, conclue avant que les verrous soient rendus
/// ([`with_account_locks_past_commit`]) — #2378.
///
/// Deux gestes qui passent les deux côtés d'un même virement écrivent chacun
/// sur le compte de l'autre : ce verrou commun les met en file, et le second
/// voit l'écriture du premier quand il la cherche
/// (`reconciliation_link::refuse_if_possibly_booked`).
///
/// Les liens sont lus sur `conn`, **avant** les verrous et hors transaction ;
/// ils ne sont pas relus dessous (fiche `fix-2378-virement-deux-cotes.md`, D3 et
/// angle mort 1). À appeler **dans** la tentative : un rejeu relit les liens.
async fn with_counterparty_locks<F, T>(
    conn: &mut sqlx::MySqlConnection,
    company_id: i64,
    bank_account_id: i64,
    mut counterparty_ledgers: Vec<i64>,
    f: F,
) -> Result<T, ReconciliationError>
where
    F: AsyncFnOnce(&mut sqlx::Transaction<'_, sqlx::MySql>) -> Result<T, ReconciliationError>,
{
    counterparty_ledgers.sort_unstable();
    counterparty_ledgers.dedup();
    let mut accounts = kesh_db::repositories::provider_review::bank_accounts_on_ledgers(
        &mut *conn,
        company_id,
        &counterparty_ledgers,
    )
    .await?;
    accounts.push(bank_account_id);
    let done = with_account_locks_past_commit(
        conn,
        company_id,
        &accounts,
        LOCK_TIMEOUT_SECS,
        async move |tx| f(tx).await.map(Some),
    )
    .await?;
    // `f` réussie rend toujours `Some` : `None` ne vient que d'un défaut d'ici.
    done.ok_or_else(|| {
        ReconciliationError::Database(sqlx::Error::Protocol(
            "geste réussi sans résultat sous les verrous des comptes".to_string(),
        ))
    })
}

/// Une tentative de `POST /accept` : transaction neuve, verrous du compte
/// bancaire et de ceux des contreparties ([`with_counterparty_locks`]), lot,
/// commit (Story 25-4-c2 — extraite de `post_accept` pour que
/// `retry_with` puisse la rejouer en entier).
#[allow(clippy::too_many_arguments)]
async fn accept_once(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    proposals: Vec<AcceptProposal>,
    batch_size: i64,
    aujourd_hui: NaiveDate,
    libelles_tva: Option<super::reconciliation_vat::LibellesTva>,
) -> Result<AcceptResponse, AppError> {
    // Story 74-1 (#1468, D2) — les identifiants du sous-lot éligible, pris
    // avant que `proposals` soit déplacée dans la fermeture : un refus du
    // rejugement les rend tous en `failed[]`.
    let eligible_ids: Vec<i64> = proposals
        .iter()
        .map(AcceptProposal::bank_transaction_id)
        .collect();
    let counterparty_ledgers: Vec<i64> = proposals
        .iter()
        .flat_map(|p| p.input.counterparty_ledgers())
        .collect();
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;

    let lock_result = with_counterparty_locks(
        &mut conn,
        company_id,
        bank_account_id,
        counterparty_ledgers,
        async move |tx_inner| {
            let response = accept_batch(
                tx_inner,
                company_id,
                bank_account_id,
                acteur,
                &proposals,
                batch_size,
                aujourd_hui,
                libelles_tva.as_ref(),
            )
            .await?;
            // Story 74-1 (#1468, D1) — rejugement du compte sous verrou
            // partagé, dernière acquisition de verrou de la transaction, une
            // fois pour tout le lot : un compte converti en compte de
            // prestataire pendant le lot (#1476) défait tout ce qu'il a écrit.
            bank_accounts::recheck_not_provider_locked_in_tx(tx_inner, company_id, bank_account_id)
                .await?;
            Ok(response)
        },
    )
    .await;

    match lock_result {
        Ok(response) => Ok(response),
        // Story 25-4-c2 — la transaction du lot a été annulée sous lui par
        // InnoDB (interblocage) : rejouable, cf. `post_accept`.
        Err(ReconciliationError::TransactionAborted { source }) => {
            tracing::warn!(error = %source, "reconciliation accept: transaction aborted underneath (deadlock), retrying");
            Err(AppError::ReconciliationTransactionAborted)
        }
        Err(ReconciliationError::AccountLocked {
            bank_account_id,
            timeout_secs,
        }) => Err(AppError::ReconciliationAccountLocked {
            bank_account_id,
            timeout_secs,
        }),
        Err(ReconciliationError::LockReleaseFailed {
            bank_account_id, ..
        }) => {
            // Inatteignable : un verrou non rendu ne change pas l'issue d'une
            // transaction déjà conclue (`with_account_locks_past_commit`).
            Err(AppError::ReconciliationLockReleaseFailed { bank_account_id })
        }
        Err(ReconciliationError::Database(e)) => Err(AppError::Database(DbError::Sqlx(e))),
        // Story 74-1 (#1468, D2) — le rejugement de fin de lot a vu un compte
        // de prestataire : la transaction est défaite (rien de ce que le lot a
        // écrit ne reste), et chaque proposition du sous-lot éligible sort en
        // `failed[]`, `200` (§ *Pattern batch*), réunie par l'appelant aux
        // refus du pré-vol.
        Err(ReconciliationError::Db(DbError::BankAccountIsProvider { bank_account_id })) => {
            Ok(AcceptResponse {
                accepted: Vec::new(),
                failed: provider_account_failed(&eligible_ids, bank_account_id),
            })
        }
        // Story 8-5a-base T2.3 — variant `Db(DbError)`. Émis par le
        // rejugement de fin de lot (Story 74-1) et, depuis la Story 74-2, par
        // la lecture du lot d'`accept_batch` (transactions relues, table des
        // versements déjà comptabilisés) : un interblocage (`1213`, en
        // `DbError::Sqlx`, rejoué par `post_accept` via `is_app_deadlock`) ou
        // le bras défensif `NotFound` (compte disparu, cas structurel rendu en
        // erreur globale, non par proposition).
        Err(ReconciliationError::Db(db_err)) => Err(AppError::Database(db_err)),
        // Idem : `accept_batch` n'émet pas `FiscalYearClosed`. Branche
        // exhaustive uniquement.
        Err(ReconciliationError::FiscalYearClosed { entry_date }) => {
            Err(AppError::ReconciliationFiscalYearClosed { entry_date })
        }
        // Story 8-5a-bis — `SplitImbalance` peut être émis par
        // `accept_one_split` (cf. T3 H1 Pass 4). Mapping → 400 cohérent
        // avec `/split` standalone.
        Err(ReconciliationError::SplitImbalance {
            expected,
            actual,
            difference,
        }) => Err(AppError::ReconciliationSplitImbalance {
            expected,
            actual,
            difference,
        }),
        // Story 8-5b — variants Rule ajoutés à `ReconciliationError`
        // pour les handlers `post_create_rule`/`post_update_rule` +
        // `accept_one_rule` step 2. Ce flow (`accept_batch`) ne les émet
        // pas : les conflits Rule sont gérés en handlers CRUD séparés ou
        // en `FailedProposal` per-proposal (cf. §accept-with-rule-flow).
        // Branche exhaustive uniquement.
        Err(
            ReconciliationError::RuleNotFound { .. }
            | ReconciliationError::RuleNoLongerMatches { .. }
            | ReconciliationError::RuleMismatch { .. }
            | ReconciliationError::RuleDuplicate { .. },
        ) => {
            // Pass 1 code review HIGH BH1 fix : defensive 500 au lieu
            // de unreachable!() qui crash le task Tokio.
            tracing::error!(
                "Story 8-5b Rule variant propagated to accept_batch — \
                 defensive 500 fallback (should not reach: Rule conflicts \
                 handled in CRUD handlers or per-proposal FailedProposal)"
            );
            Err(AppError::Internal(
                "internal: unexpected Rule variant in accept_batch".into(),
            ))
        }
    }
}

/// Helper interne — itère les proposals dans des savepoints MariaDB
/// pour partial success.
///
/// **C2 Pass 1 code review** : signature simplifiée — ne reçoit plus
/// `_pool` ni `tx_map`. `accept_one` recharge la `BankTransaction`
/// inside lock via `find_pending_by_id_for_account` (TOCTOU fix),
/// et reçoit `bank_account_id` pour scope le SELECT.
///
/// **Story 27-4** : `proposals` n'est plus le lot reçu mais son sous-lot
/// **éligible** (le pré-vol de `post_accept` a déjà refusé les autres) ;
/// `batch_size` est donc passé explicitement — la taille du lot **reçu**,
/// que porte la trace `reconciliation.accepted` (AC2).
#[allow(clippy::too_many_arguments)]
async fn accept_batch(
    tx_outer: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    proposals: &[AcceptProposal],
    batch_size: i64,
    aujourd_hui: NaiveDate,
    libelles_tva: Option<&super::reconciliation_vat::LibellesTva>,
) -> Result<AcceptResponse, ReconciliationError> {
    let mut accepted: Vec<AcceptedProposal> = Vec::new();
    let mut failed: Vec<FailedProposal> = Vec::new();

    // Story tva4b-4 (revue de code P1) — un lot qui porte une proposition
    // `vat_liability` prend la **sentinelle de la société en tête**, avant
    // toute proposition : sans elle, une proposition acceptée avant (règle,
    // facture, éclatement…) tiendrait déjà l'exercice (`create_in_tx`) quand
    // la proposition `vat_liability` demande la sentinelle
    // (`lock_payable_in_tx`) — l'ordre inverse de tout geste de décompte
    // (sentinelle → exercice), donc un interblocage contre un dépôt, une
    // comptabilisation ou une autre acceptation (test `t31c_…`). Prix : le lot
    // tient la sentinelle jusqu'à son commit.
    if proposals
        .iter()
        .any(|p| matches!(p.input, AcceptProposalInput::VatLiability { .. }))
    {
        bank_accounts::acquire_company_sentinel_lock(tx_outer, company_id).await?;
    }

    // Story 74-2 (#1596, D3) — les réceptions de versements de prestataire
    // déjà comptabilisées, lues **une fois pour le lot**, sous le verrou du
    // compte, avant la boucle : transactions relues (sans filtre de statut,
    // filtrées `pending` ici — une transaction rapprochée entre le pré-vol et
    // le verrou garde son refus habituel), puis une lecture par page. Une
    // erreur de lecture ne dépend d'aucune proposition : erreur de lot.
    let ids: Vec<i64> = proposals
        .iter()
        .map(AcceptProposal::bank_transaction_id)
        .collect();
    let relues = reconciliation_repo::find_by_ids_for_account(
        &mut **tx_outer,
        company_id,
        bank_account_id,
        &ids,
    )
    .await?;
    let pending: Vec<BankTransaction> = relues
        .into_values()
        .filter(|t| t.status == BankTransactionStatus::Pending)
        .collect();
    let posted_by_provider =
        kesh_db::repositories::reconciliation_link::find_posted_by_provider_for_lot(
            tx_outer,
            company_id,
            bank_account_id,
            &pending,
        )
        .await?;
    // #2370 (D3) — les écritures semblables du moment, la règle même du signal
    // `alreadyBooked`, relue **une fois pour le lot** sous le verrou du compte,
    // sur les mêmes transactions : une écriture née du lot est rapprochée d'une
    // transaction de ce compte, elle ne ressemble plus à aucune autre.
    let similar = kesh_db::repositories::reconciliation_link::similar_entries_for_lot(
        tx_outer,
        company_id,
        bank_account_id,
        &pending,
        link_amount_tolerance(),
    )
    .await?;

    for proposal in proposals {
        let savepoint = format!("sp_{}", proposal.bank_transaction_id());
        sqlx::query(sqlx::AssertSqlSafe(format!("SAVEPOINT {savepoint}")))
            .execute(&mut **tx_outer)
            .await?;

        // Story 74-2 (#1596, D3) — avant l'aiguillage, pour les sept genres
        // (`vat_liability` compris depuis la Story tva4b-4) :
        // une réception déjà comptabilisée par l'écriture d'un versement de
        // prestataire n'est pas écrite une seconde fois. Ce refus ne se confirme
        // pas : il prime sur celui de #2370, une écriture semblable que la
        // proposition ne dit pas avoir vue.
        let tx_id = proposal.bank_transaction_id();
        let unseen = similar.get(&tx_id).filter(|entries| {
            kesh_db::repositories::reconciliation_link::has_unseen_entry(
                entries,
                proposal.acknowledged(),
            )
        });
        let outcome = match (posted_by_provider.get(&tx_id), unseen) {
            (Some(&entry_id), _) => Err(posted_by_provider_refusal(tx_id, entry_id)),
            (None, Some(entries)) => Err(possibly_booked_refusal(tx_id, entries)),
            (None, None) => {
                accept_one(
                    tx_outer,
                    company_id,
                    bank_account_id,
                    acteur,
                    &proposal.input,
                    batch_size,
                    aujourd_hui,
                    libelles_tva,
                )
                .await?
            }
        };
        match outcome {
            Ok(entry) => {
                // Même lecture que la branche d'échec : un point de sauvegarde
                // disparu signale une transaction annulée sous le lot.
                if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(format!(
                    "RELEASE SAVEPOINT {savepoint}"
                )))
                .execute(&mut **tx_outer)
                .await
                {
                    if is_savepoint_lost(&e) {
                        return Err(ReconciliationError::TransactionAborted { source: e });
                    }
                    return Err(ReconciliationError::Database(e));
                }
                accepted.push(entry);
            }
            Err(failure) => {
                // Story 25-4-c2 (#480) — un 1213 absorbé dans la proposition a
                // annulé TOUTE la transaction : le point de sauvegarde n'existe
                // plus (1305). Le signaler comme tel, pour que la route rejoue
                // le lot au lieu de rendre un 500 opaque.
                if let Err(e) = sqlx::query(sqlx::AssertSqlSafe(format!(
                    "ROLLBACK TO SAVEPOINT {savepoint}"
                )))
                .execute(&mut **tx_outer)
                .await
                {
                    if is_savepoint_lost(&e) {
                        return Err(ReconciliationError::TransactionAborted { source: e });
                    }
                    return Err(ReconciliationError::Database(e));
                }
                failed.push(failure);
            }
        }
    }

    Ok(AcceptResponse { accepted, failed })
}

/// `TransactionAborted` n'est posée que par `accept_batch` : ailleurs, elle
/// signale un défaut, rendu en `500` (Story 25-4-c2 — bras défensif partagé par
/// `post_reject`, `post_manual` et `post_split`).
fn transaction_aborted_outside_accept(source: &sqlx::Error) -> AppError {
    tracing::error!(error = %source, "unexpected TransactionAborted outside accept_batch");
    AppError::ReconciliationTransactionAborted
}

/// Code MariaDB `ER_SP_DOES_NOT_EXIST` — ici, un point de sauvegarde disparu
/// avec la transaction qu'InnoDB a annulée.
const MARIADB_SAVEPOINT_DOES_NOT_EXIST: u16 = 1305;

/// Le point de sauvegarde du lot a-t-il disparu ? Lu sur le **code** MySQL,
/// jamais sur le texte du message (Story 25-4-c2).
fn is_savepoint_lost(err: &sqlx::Error) -> bool {
    err.as_database_error()
        .and_then(|db| db.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
        .is_some_and(|my| my.number() == MARIADB_SAVEPOINT_DOES_NOT_EXIST)
}

/// Helper interne — dispatch sur le variant `AcceptProposalInput` Q2.
///
/// Story 8-5a-bis F3''' Pass 3 Opus + H1 Pass 4 : pattern match top-level
/// pour briser les 29 accès directs `proposal.bank_transaction_id` /
/// `.invoice_id` (qui cassent avec l'enum tagged).
///
/// Story tva4b-4 (revue de code P1, L4) — l'`Err` extérieur est une erreur
/// **de lot** (§ *Pattern batch* : bug structurel, jamais une erreur par
/// proposition) ; l'`Err` intérieur, le refus de la proposition. Seul cas
/// aujourd'hui : une proposition `vat_liability` sans la langue comptable, que
/// `post_accept` lit dès que le lot en porte une — un défaut de câblage, rendu
/// en `500`.
#[allow(clippy::too_many_arguments)]
async fn accept_one(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    proposal: &AcceptProposalInput,
    batch_size: i64,
    aujourd_hui: NaiveDate,
    libelles_tva: Option<&super::reconciliation_vat::LibellesTva>,
) -> Result<Result<AcceptedProposal, FailedProposal>, ReconciliationError> {
    Ok(match proposal {
        AcceptProposalInput::Invoice {
            bank_transaction_id,
            invoice_id,
        } => {
            accept_one_invoice(
                tx,
                company_id,
                bank_account_id,
                acteur,
                *bank_transaction_id,
                *invoice_id,
                batch_size,
            )
            .await
        }
        AcceptProposalInput::Split {
            bank_transaction_id,
            splits,
            value_date,
        } => {
            accept_one_split(
                tx,
                company_id,
                bank_account_id,
                acteur,
                *bank_transaction_id,
                splits,
                *value_date,
            )
            .await
        }
        AcceptProposalInput::Rule {
            bank_transaction_id,
            rule_id,
            counterparty_account_id,
            vat_code_id,
        } => {
            accept_one_rule(
                tx,
                company_id,
                bank_account_id,
                acteur,
                *bank_transaction_id,
                *rule_id,
                *counterparty_account_id,
                ChoixTva::du_corps(*vat_code_id),
            )
            .await
        }
        AcceptProposalInput::SupplierInvoice {
            bank_transaction_id,
            supplier_invoice_id,
        } => {
            accept_one_supplier_invoice(
                tx,
                company_id,
                bank_account_id,
                acteur,
                *bank_transaction_id,
                *supplier_invoice_id,
                batch_size,
            )
            .await
        }
        AcceptProposalInput::InvoiceGroup {
            bank_transaction_id,
            invoice_ids,
            difference_account_id,
        } => {
            super::reconciliation_group::accept_one_invoice_group(
                tx,
                super::reconciliation_group::GroupGesture {
                    company_id,
                    bank_account_id,
                    bank_transaction_id: *bank_transaction_id,
                    difference_account_id: *difference_account_id,
                    batch_size,
                    acteur,
                    aujourd_hui,
                },
                invoice_ids,
            )
            .await
        }
        AcceptProposalInput::SupplierInvoiceGroup {
            bank_transaction_id,
            supplier_invoice_ids,
            difference_account_id,
        } => {
            super::reconciliation_group::accept_one_supplier_invoice_group(
                tx,
                super::reconciliation_group::GroupGesture {
                    company_id,
                    bank_account_id,
                    bank_transaction_id: *bank_transaction_id,
                    difference_account_id: *difference_account_id,
                    batch_size,
                    acteur,
                    aujourd_hui,
                },
                supplier_invoice_ids,
            )
            .await
        }
        AcceptProposalInput::VatLiability {
            bank_transaction_id,
            target,
        } => {
            let Some(libelles) = libelles_tva else {
                tracing::error!("vat_liability : langue comptable non lue pour le lot");
                return Err(ReconciliationError::Db(DbError::Invariant(
                    "vat_liability : langue comptable non lue pour le lot".into(),
                )));
            };
            super::reconciliation_vat::accept_one_vat_liability(
                tx,
                super::reconciliation_vat::VatPaymentGesture {
                    company_id,
                    bank_account_id,
                    bank_transaction_id: *bank_transaction_id,
                    target: target.target(),
                    batch_size,
                    acteur,
                },
                libelles,
            )
            .await
        }
    })
}

/// Convertit le refus « compte = créance » (Story 15-6b, #474) en
/// `FailedProposal` — **une seule** fonction pour l'étape (b bis) et (c-bis),
/// `details` par le helper commun `claim_account_refusal_details`.
/// `bank_account_id` n'est fourni que pour le rôle `counterparty`. Toute autre
/// erreur — celle de la lecture du numéro — est un `DATABASE_ERROR`, comme aux
/// étapes voisines (pattern batch : jamais d'`AppError` global).
fn claim_account_failed_proposal(
    bank_transaction_id: i64,
    err: DbError,
    bank_account_id: Option<i64>,
) -> FailedProposal {
    match &err {
        DbError::SettlementCounterpartyIsClaimAccount {
            account_id,
            account_number,
            claim,
            role,
            ..
        } => FailedProposal {
            bank_transaction_id,
            error_code: err.error_code().to_string(),
            details: Some(invoice_settlements::claim_account_refusal_details(
                *account_id,
                account_number.as_deref(),
                *claim,
                *role,
                bank_account_id,
            )),
        },
        other => database_error_failed_proposal(
            bank_transaction_id,
            "rapprochement : contrôle du compte de créance",
            &other,
        ),
    }
}

/// Story 87-2a (AC-12) — les refus du **transfert** d'un règlement en
/// contre-prestations reçues, en `FailedProposal` (jamais une erreur de la
/// requête, § Pattern batch) : différé incohérent
/// (`VAT_DEFERRED_BALANCE_INCONSISTENT`, mêmes `details` que la réponse HTTP) ;
/// compte de TVA absent ou retypé ([`vat_transfer_account_failed_proposal`]) ;
/// compte de TVA égal à la créance ([`claim_account_failed_proposal`], `role:
/// vat_payable`) ; Story 87-7c — la date d'avant la transition de la facture
/// (`VAT_TRANSITION_POSTED_FOR_PIECE`), et l'exercice que la même garde refuse
/// (`FISCAL_YEAR_INVALID`, à `value_date`) ; toute autre erreur →
/// `DATABASE_ERROR`.
pub(super) fn vat_transfer_failed_proposal(
    bank_transaction_id: i64,
    value_date: NaiveDate,
    err: DbError,
) -> FailedProposal {
    match err {
        DbError::VatTransitionPostedForPiece {
            ref geste,
            piece,
            ref journal_entry_ids,
        } => FailedProposal {
            bank_transaction_id,
            error_code: err.error_code().to_string(),
            details: Some(crate::errors::vat_transition_posted_details(
                piece,
                journal_entry_ids,
                geste.avant(),
            )),
        },
        DbError::FiscalYearInvalid => FailedProposal {
            bank_transaction_id,
            error_code: "FISCAL_YEAR_INVALID".to_string(),
            details: Some(serde_json::json!({ "valueDate": value_date })),
        },
        DbError::VatDeferredBalanceInconsistent {
            piece,
            vat_code_id,
            ref vat_code,
            tax_remaining,
            base_remaining,
            reason,
        } => FailedProposal {
            bank_transaction_id,
            error_code: err.error_code().to_string(),
            details: Some(crate::errors::vat_deferred_balance_details(
                piece.details_key(),
                piece.id(),
                vat_code_id,
                vat_code,
                tax_remaining,
                base_remaining,
                reason,
            )),
        },
        DbError::ConfigurationRequired(_) | DbError::DesignatedAccountsWrongType(_) => {
            vat_transfer_account_failed_proposal(bank_transaction_id, err)
        }
        e @ DbError::SettlementCounterpartyIsClaimAccount { .. } => {
            claim_account_failed_proposal(bank_transaction_id, e, None)
        }
        // Story 108-1 (#936) : le texte de l'erreur va au journal, jamais à la
        // réponse (reprise de la 0.28.0).
        other => database_error_failed_proposal(
            bank_transaction_id,
            "transfert de la TVA différée",
            &other,
        ),
    }
}

/// Story 87-2a (AC-12, C-2a-13) — **la** forme des refus du compte de TVA d'un
/// transfert dans un `failed[]`, partagée avec le rapprochement fournisseur
/// (87-2b) : `ConfigurationRequired` → `CONFIGURATION_REQUIRED`,
/// `details { role: "VatPayable" | "VatRecoverable", context: "vat_transfer" }`
/// (le rôle déduit du réglage de l'erreur ; sans `reason` : l'accesseur ne
/// distingue pas un réglage vide d'un compte archivé ou non imputable) ;
/// `DesignatedAccountsWrongType` → `DESIGNATED_ACCOUNT_WRONG_TYPE`,
/// `details { rejected: [ … ] }` (`WrongTypeDesignatedAccounts::details`,
/// `expectedRole` / `actualRole` pour un refus de rôle). Toute autre erreur →
/// `DATABASE_ERROR`.
pub(super) fn vat_transfer_account_failed_proposal(
    bank_transaction_id: i64,
    err: DbError,
) -> FailedProposal {
    match &err {
        DbError::ConfigurationRequired(setting) => FailedProposal {
            bank_transaction_id,
            error_code: "CONFIGURATION_REQUIRED".to_string(),
            details: Some(serde_json::json!({
                "role": kesh_db::repositories::grouped_settlements::vat_role_of_setting(setting),
                "context": "vat_transfer",
            })),
        },
        DbError::DesignatedAccountsWrongType(comptes) => FailedProposal {
            bank_transaction_id,
            error_code: err.error_code().to_string(),
            details: Some(comptes.details()),
        },
        // Story 108-1 (#936) : le texte de l'erreur va au journal, jamais à la
        // réponse (reprise de la 0.28.0).
        other => {
            database_error_failed_proposal(bank_transaction_id, "compte de TVA du transfert", other)
        }
    }
}

/// Convertit une erreur de la **synchronisation du lettrage**
/// (`letterings::sync_invoice_in_tx`, Story 15-1a2-i, P4) en `FailedProposal`
/// — jamais en `AppError` global (pattern batch). Même rôle que
/// [`claim_account_failed_proposal`].
///
/// - Défaut structurel → `INTERNAL_ERROR`, précédé d'un `tracing::error!`,
///   comme l'étape (e) d'`accept_one_invoice` : `Invariant`, et tout refus de
///   lettrage que la synchronisation exclut par construction — dont les refus
///   propres au mode `Manual` (périodes, ligne de pièce, groupe `document`),
///   que le mode `System` n'évalue pas (revue P1, B-3). ⛔
///   `LETTERING_CONCURRENT_CHANGE` en fait partie (C-15-1a2-14) : l'`UPDATE` de
///   la primitive vise des lignes tenues `FOR UPDATE` par la même transaction,
///   le compte est égal par construction — le code n'entre pas dans `failed[]`.
/// - Toute autre erreur (`Sqlx`, interblocage…) → `DATABASE_ERROR`
///   ([`database_error_failed_proposal`] : `details.message` fixe, le texte
///   au journal), comme les étapes voisines ; un interblocage est
///   ensuite rejoué par `accept_batch` (`retry_with`).
pub(super) fn lettering_error_to_failed_proposal(
    bank_transaction_id: i64,
    err: DbError,
) -> FailedProposal {
    classify_db_error_to_failed_proposal(
        bank_transaction_id,
        err,
        "encaissement : lettrage de la facture impossible",
    )
}

/// Le classement de [`lettering_error_to_failed_proposal`], avec le
/// **contexte** du journal d'erreur (`tracing::error!`) fourni par l'appelant :
/// le règlement groupé (Story 43-2, revue P2, P2-6) y nomme son geste, au lieu
/// de « encaissement : lettrage de la facture impossible ».
pub(super) fn classify_db_error_to_failed_proposal(
    bank_transaction_id: i64,
    err: DbError,
    context: &str,
) -> FailedProposal {
    match err {
        DbError::Invariant(_)
        | DbError::LetteringConcurrentChange
        | DbError::LetteringLineAlreadyLettered { .. }
        | DbError::LetteringUnbalanced { .. }
        | DbError::LetteringAccountNotLetterable
        | DbError::LetteringAccountsDiffer
        | DbError::LetteringTooFewLines
        | DbError::LetteringTooManyLines { .. }
        | DbError::LetteringAllLinesInClosedPeriods
        | DbError::LetteringLineOwnedByDocument { .. }
        | DbError::LetteringIsDocument
        | DbError::NotFound => {
            tracing::error!("{context} : {err}");
            FailedProposal {
                bank_transaction_id,
                error_code: "INTERNAL_ERROR".to_string(),
                details: None,
            }
        }
        other => database_error_failed_proposal(bank_transaction_id, context, &other),
    }
}

/// Story 28-6 (#482, AC1) — un règlement de facture client exige un
/// **encaissement** : refuse une transaction de débit ou de montant nul.
///
/// Fonction pure, appelée par [`accept_one_invoice`] sur la transaction
/// **rechargée sous le verrou du compte**. C'est la même règle que le filtre
/// de [`get_proposals`] (`tx.amount <= Decimal::ZERO` → aucune facture
/// proposée), écrite une seconde fois parce que `POST /accept` est appelable
/// directement — par une clé d'API comme par un appel forgé — avec un couple
/// `(bankTransactionId, invoiceId)` arbitraire. Sans elle, un débit dont la
/// référence et la contrepartie ressemblaient à la facture (cas exécuté au
/// rouge de la story) passait la garde de score, et seule une contrainte de la
/// base (`chk_jel_*`) arrêtait l'écriture : le refus arrivait en
/// `DATABASE_ERROR`, qui invite au rejeu.
///
/// Rend `None` pour un montant strictement positif ; sinon le refus
/// `RECONCILIATION_TRANSACTION_NOT_CREDIT`, avec `details.reason` =
/// `debit_transaction` (montant négatif) ou `zero_amount_transaction`, et
/// `details.transactionAmount` sous la forme du champ homonyme de
/// `RECONCILIATION_OVERPAYMENT`.
///
/// ⚠️ La garde **compare** au zéro, elle ne teste pas le signe : un zéro
/// négatif (`-0.00`, porté par un `Decimal` mais jamais rendu par la colonne
/// `DECIMAL(18,2)`) est un montant nul, et `is_sign_negative()` le classerait
/// en débit (C-28-6-12, C-28-6-15).
///
/// Depuis la Story 30-1b, enveloppe d'une ligne de [`refuse_wrong_direction`]
/// (sens `Credit`) : code, raisons et `details` strictement inchangés.
fn refuse_non_credit_settlement(
    bank_transaction_id: i64,
    amount: Decimal,
) -> Option<FailedProposal> {
    refuse_wrong_direction(bank_transaction_id, amount, SettlementDirection::Credit)
}

/// Le sens qu'un règlement attend de la transaction bancaire (Story 30-1b,
/// #686, AC-b7) : un **crédit** pour une facture client (un encaissement), un
/// **débit** pour une facture fournisseur (un décaissement).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettlementDirection {
    Credit,
    Debit,
}

/// **Une seule** garde de sens pour les deux sortes de factures (Story 30-1b,
/// #686, AC-b7, DRY) : rend `None` si le montant est du sens attendu, sinon le
/// refus — `RECONCILIATION_TRANSACTION_NOT_CREDIT` (client : raisons
/// `debit_transaction`, `zero_amount_transaction`) ou
/// `RECONCILIATION_TRANSACTION_NOT_DEBIT` (fournisseur : raisons
/// `credit_transaction`, `zero_amount_transaction`), avec
/// `details.transactionAmount` tel quel.
///
/// ⚠️ Comparaison **au zéro**, jamais par `is_sign_negative()` : un zéro
/// négatif (`-0.00`) est un montant nul (C-28-6-12).
///
/// Chaque code est écrit **au site de construction** (`error_code: "…"`),
/// forme que recompte le doc-comment de `failed-proposal-label.ts`.
pub(super) fn refuse_wrong_direction(
    bank_transaction_id: i64,
    amount: Decimal,
    expected: SettlementDirection,
) -> Option<FailedProposal> {
    let details = |opposite_reason: &str| {
        let reason = if amount.is_zero() {
            "zero_amount_transaction"
        } else {
            opposite_reason
        };
        Some(serde_json::json!({
            "reason": reason,
            "transactionAmount": amount,
        }))
    };
    match expected {
        SettlementDirection::Credit if amount > Decimal::ZERO => None,
        SettlementDirection::Credit => Some(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_TRANSACTION_NOT_CREDIT".to_string(),
            details: details("debit_transaction"),
        }),
        SettlementDirection::Debit if amount < Decimal::ZERO => None,
        SettlementDirection::Debit => Some(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_TRANSACTION_NOT_DEBIT".to_string(),
            details: details("credit_transaction"),
        }),
    }
}

/// La traduction **commune** d'un refus de la fenêtre de dates en
/// `FailedProposal` (Story 30-1b, #686, AC-b2, DRY) — pour une facture client
/// (`accept_one_invoice`) comme pour une facture fournisseur
/// (`accept_one_supplier_invoice`) : `RECONCILIATION_INVOICE_NOT_ELIGIBLE`,
/// `details.reason` = `payment_date_before_invoice_date` (avec
/// `tolerance_days`, champ ajouté par la 30-1b : 1 client, 7 fournisseur ; 1
/// aussi pour un loyer, qui admet un mois, Story 116-1) ou
/// `payment_date_outside_window` (avec `window_days` : 30 client, 365
/// fournisseur ; jamais pour un loyer, Story 116-2b). Les nombres de jours sont lus sur la fenêtre elle-même.
fn date_refusal_failed_proposal(
    bank_transaction_id: i64,
    refusal: InvoiceDateRefusal,
    window: InvoiceDateWindow,
) -> FailedProposal {
    let details = match refusal {
        InvoiceDateRefusal::PaymentBeforeInvoice => {
            payment_before_invoice_details(window.tolerance_days)
        }
        InvoiceDateRefusal::PaymentTooLate => serde_json::json!({
            "reason": "payment_date_outside_window",
            "window_days": window.window_days,
        }),
    };
    FailedProposal {
        bank_transaction_id,
        error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
        details: Some(details),
    }
}

/// Les `details` du refus `payment_date_before_invoice_date` — une seule
/// forme pour l'unitaire ([`date_refusal_failed_proposal`]) et le règlement
/// groupé (Story 43-2, qui y ajoute la pièce).
pub(super) fn payment_before_invoice_details(tolerance_days: i64) -> serde_json::Value {
    serde_json::json!({
        "reason": "payment_date_before_invoice_date",
        "tolerance_days": tolerance_days,
    })
}

/// Helper interne — traite UNE proposal `type='invoice'` dans son savepoint.
///
/// **C2 Pass 1 code review (TOCTOU fix)** : la BankTransaction est
/// rechargée INSIDE le lock via `find_pending_by_id_for_account`. Le
/// snapshot `tx_map` du pré-flight 0ter (hors-lock) est ignoré ici
/// pour fermer la fenêtre TOCTOU. `bank_account_id` est nécessaire
/// pour scope le SELECT (l'invariant batch « tous les tx du même
/// bank_account_id » a été validé au pré-flight 0ter).
///
/// **Sens de la transaction** (Story 28-6, #482) : aussitôt le statut
/// `pending` vérifié (étape 4bis), une transaction de débit ou de montant nul
/// est refusée en `RECONCILIATION_TRANSACTION_NOT_CREDIT`
/// ([`refuse_non_credit_settlement`]) — **avant** la lecture de la facture,
/// parce que le refus ne dépend que de la transaction : un débit proposé
/// contre une facture inexistante rend ce code, non `INVOICE_NOT_FOUND`.
///
/// **Postabilité — pas de garde ici, et c'est voulu** (Story 15-5b, AC6) :
/// aucun compte de cette écriture ne vient du client. Le compte bancaire est
/// un compte de configuration (D-A0, toléré devenu non imputable) ; la créance
/// est lue **sur l'écriture de vente** de la facture
/// (`invoice_settlements::sale_receivable_account`, Story 15-6a) ; le compte d'arrondi vient
/// des réglages, déjà gardé `postable = TRUE` par
/// `company_invoice_settings::rounding_account_for_write`. Les deux autres
/// flux d'acceptation (`split`, `rule`) et les rapprochements manuel et ventilé
/// gardent, eux, le compte de contrepartie venu du client.
///
/// ⚠️ **Mais ne pas venir du client ne veut pas dire ne pas pouvoir être la
/// créance** (Story 15-6b, #474, amendement du classement ci-dessus) : le compte
/// de banque vient de la **configuration** du compte bancaire, et rien n'y
/// interdit le 1100 ; le compte d'arrondi vient des réglages, et la créance
/// retypée en charge passe son contrôle de type. L'un et l'autre écriraient
/// `D 1100 / C 1100`. Ils sont donc **comparés à la créance** — le compte de
/// banque aussitôt la créance lue (étape b bis, avant le trop-perçu), le compte
/// d'arrondi aussitôt lu (c-bis) — et le refus est une proposition de
/// `failed[]` (`SETTLEMENT_COUNTERPARTY_IS_CLAIM_ACCOUNT`), jamais une erreur
/// globale.
#[allow(clippy::too_many_arguments)]
async fn accept_one_invoice(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    bank_transaction_id: i64,
    invoice_id: i64,
    batch_size: i64,
) -> Result<AcceptedProposal, FailedProposal> {
    // Le `context` du journal d'une panne de base (Story 108-1) ; l'étape est
    // donnée par l'emplacement de l'appel (`#[track_caller]`).
    const CONTEXTE: &str = "accept_one_invoice";
    // Step 2 — recharger BankTransaction INSIDE le lock (C2 Pass 1
    // TOCTOU fix). Le snapshot `tx_map` pré-lock peut être caduc si un
    // autre flow a updated la transaction entre le pré-flight 0ter et
    // l'acquisition du lock.
    let bank_transaction = match reconciliation_repo::find_pending_by_id_for_account(
        &mut **tx,
        company_id,
        bank_account_id,
        bank_transaction_id,
    )
    .await
    {
        Ok(Some(t)) => t,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_TRANSACTION_NOT_FOUND".to_string(),
                details: None,
            });
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };

    // Step 4 — status pending (post-rechargement inside lock).
    if bank_transaction.status != BankTransactionStatus::Pending {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: None,
        });
    }

    // Step 4bis — Story 28-6 (#482) : un débit ou un montant nul ne règle
    // jamais une facture client. Sur la transaction rechargée sous le verrou
    // du compte, avant la lecture de la facture : le refus ne dépend que de
    // la transaction.
    if let Some(refusal) =
        refuse_non_credit_settlement(bank_transaction_id, bank_transaction.amount)
    {
        return Err(refusal);
    }

    // Step 5 — load Invoice via reconciliation_repo helper.
    let invoice = match reconciliation_repo::find_invoice_by_id_for_company(
        &mut **tx, company_id, invoice_id,
    )
    .await
    {
        Ok(Some(inv)) => inv,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "INVOICE_NOT_FOUND".to_string(),
                details: Some(serde_json::json!({ "invoiceId": invoice_id })),
            });
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };

    // Step 5bis — load Contact si invoice.contact_id valid (MP6-1 Pass 6).
    // Lecture partagée avec l'acceptation fournisseur (`contact_for_score`).
    let contact =
        contact_for_score(tx, company_id, invoice.contact_id, bank_transaction_id).await?;

    // Step 6 — éligibilité invoice (HP3-3 Pass 3 + HP4-2 Pass 4 enum 4 reasons).
    if invoice.status != "validated" {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({ "reason": "invoice_not_validated" })),
        });
    }
    if invoice.paid_at.is_some() {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({ "reason": "invoice_already_paid" })),
        });
    }
    if invoice.journal_entry_id.is_none() {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({ "reason": "invoice_journal_entry_not_set" })),
        });
    }
    // Date du règlement écrit : date de valeur, à défaut de comptabilisation.
    let paid_at_candidate = payment_date(&bank_transaction);
    // Story 29-2 (#529) — la date d'ancrage de la facture (la plus tardive
    // de sa date, de son échéance et du jour de Zurich de son dernier rappel
    // non annulé, Story 36-10), selon la même règle que la proposition, en
    // seconde écriture (Rust) tenue d'accord avec son prédicat SQL par le test
    // `proposal_and_acceptance_agree_on_the_zurich_day_of_the_last_reminder`.
    // `SELECT` ordinaire, sans
    // verrou, après la lecture ordinaire de la facture (étape 5) : la vue de
    // la transaction est déjà née. Course admise : un rappel annulé ou envoyé
    // entre l'affichage des propositions et l'acceptation déplace l'ancre ;
    // l'acceptation tranche sur ce qu'elle lit, comme pour une facture
    // redatée (Story 28-7).
    let anchor_date =
        match reconciliation_repo::invoice_payment_anchor_date(&mut **tx, company_id, invoice.id)
            .await
        {
            Ok(Some(a)) => a,
            Ok(None) => {
                return Err(FailedProposal {
                    bank_transaction_id,
                    error_code: "INVOICE_NOT_FOUND".to_string(),
                    details: Some(serde_json::json!({ "invoiceId": invoice_id })),
                });
            }
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };
    // Story 28-7 (#548), Story 29-2 (#529) — la fenêtre de dates que la
    // proposition a déjà appliquée (`get_proposals`) : le paiement au plus un
    // jour avant la date de la facture (un mois pour un loyer sans TVA), au plus 30 jours après sa date
    // d'ancrage (sans limite pour un loyer). Codes, raisons et `details` inchangés (contrat d'API) ; le
    // refus n'est plus atteint qu'à une facture redatée, ou dont un rappel a
    // été annulé, entre la proposition et l'acceptation, ou par un appel
    // d'API direct.
    // Story 30-1b : la traduction du refus est commune aux deux sortes de
    // factures ; `details` gagne seulement `tolerance_days` (additif).
    // Story 116-1 (#223) : un loyer sans TVA s'encaisse jusqu'à un mois avant la
    // date de sa facture ; `tolerance_days` garde la valeur commune. La permission
    // n'est lue que si la borne ordinaire est dépassée. Story 116-2b : un loyer n'a
    // pas de limite d'ancienneté, comme à la proposition.
    let window = InvoiceDateWindow::for_transaction(&bank_transaction);
    let allowance = InvoiceDateAllowance {
        rent_advance: invoice.date > window.latest_invoice_date
            && reconciliation_repo::rent_advance_allowed(&mut **tx, company_id, invoice_id)
                .await
                .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?,
        no_age_limit: invoice.lease_kind == Some(LeaseKind::Rent),
    };
    if let Err(refusal) = window.check(invoice.date, anchor_date, allowance) {
        return Err(date_refusal_failed_proposal(
            bank_transaction_id,
            refusal,
            window,
        ));
    }
    let sale_entry_id = invoice.journal_entry_id.unwrap();

    // Step 7 — re-calculer score serveur-side (M7 Pass 1).
    // #420 (25-4-c) : re-score sur le RESTE DÛ, la grandeur du filtre de
    // `find_unpaid_invoices_for_window` — forme scalaire (UNE facture), dans
    // la transaction ; les deux formes sont tenues d'accord par le test de
    // parité (`invoice_amount_due_parity.rs`).
    let invoice_amount_due = invoice_settlements::amount_due(&mut **tx, invoice.id)
        .await
        .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    // Story 67-1a (D6, H2) : les frais de rappel NON ENCAISSÉS, lus sur le même
    // instantané que le reste dû — sans verrou des rappels (il inverserait l'ordre
    // facture puis rappels) : la barrière est l'`UPDATE … AND version = ?` plus bas,
    // car tout geste qui baisse ces frais (annulation d'un rappel à frais,
    // réémission à frais réduits) monte `invoices.version`. L'acceptation
    // automatique n'admet que `R` (ou le partiel) et `R + frais` EXACT ; un montant
    // entre les deux relève du règlement manuel (D4) et va dans `failed[]`.
    // Story 116-2b (AC-10) : lus dès la note, que la proposition calcule avec eux.
    let dunning_fees = invoice_reminders::unpaid_fees(&mut **tx, company_id, invoice_id)
        .await
        .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    let candidates_for_score: Vec<(
        Invoice,
        Option<kesh_db::entities::Contact>,
        rust_decimal::Decimal,
    )> = vec![(
        invoice.clone(),
        contact.clone(),
        // Au centime, frais exacts compris, comme le triplet des propositions.
        amount_to_settle(invoice_amount_due, dunning_fees, bank_transaction.amount),
    )];
    let proposals_score = propose_matches(&bank_transaction, &candidates_for_score);
    let score = proposals_score
        .first()
        .map(|p| p.score)
        .unwrap_or(MatchScore {
            total: 0.0,
            amount_score: 0.0,
            reference_score: 0.0,
            contact_score: 0.0,
        });

    // Step 7bis — P3-H4 Pass 3 : min-score guard.
    // Refuse les couples (tx, invoice) avec score total <= 0.0 —
    // protection server-side contre les bypass UI où un Comptable
    // forgerait un POST `{bankTransactionId, invoiceId}` arbitraire.
    // Le score est calculé serveur-side, pas trusté du client. v0.1
    // pas d'override manuel ; story 8-5 ajoutera la création manuelle
    // FR45 avec override explicite.
    if score.total <= 0.0 {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_SCORE_TOO_LOW".to_string(),
            details: Some(serde_json::json!({
                "reason": "score_zero_no_match",
                "score": score,
            })),
        });
    }

    // Step 8 — UPDATE bank_transactions + invoices inline.
    // M2 Pass 1 — `NaiveDate::and_hms_opt` est deprecated ; utiliser
    // `and_time(NaiveTime::from_hms_opt(0,0,0))` pour produire le
    // `NaiveDateTime` minuit (l'unwrap est safe : 00:00:00 est constant).
    let paid_at_dt = paid_at_candidate
        .and_time(chrono::NaiveTime::from_hms_opt(0, 0, 0).expect("midnight is constant valid"));
    let invoice_version_pre = invoice.version;

    // =====================================================================
    // Step 7ter — L'ÉCRITURE D'ENCAISSEMENT (Story 24-2, #371).
    //
    // ⚠️ Avant cette story, la transaction bancaire était rapprochée de
    // l'écriture de VENTE et aucune écriture de règlement n'était passée : le
    // compte débiteurs accumulait des débits jamais crédités, la banque était
    // sous-évaluée du même montant, et le bilan restait équilibré — donc muet.
    //
    // Le gabarit est `supplier_invoices::pay_in_tx`, symétrique et éprouvé.
    // =====================================================================

    // (a) Compte de banque au grand livre — inline, comme le chemin `split`
    //     (les helpers `bank_accounts::*` prennent un `&MySqlPool`, pas un
    //     Executor générique).
    let bank_ledger_row: Option<(Option<i64>, BankAccountKind)> = sqlx::query_as(
        "SELECT journal_account_id, account_kind FROM bank_accounts \
         WHERE company_id = ? AND id = ? LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    let bank_ledger_account_id = match bank_ledger_row {
        Some((Some(id), BankAccountKind::Bank)) => id,
        // Story 111-9 (#1033) — un client ne paie pas sur la carte du titulaire :
        // même règle et même code que le dialogue de règlement
        // (`invoice_settlements_write`). Après « non configuré », qui garde son rang.
        Some((Some(_), BankAccountKind::CreditCard)) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "SETTLEMENT_ACCOUNT_IS_CREDIT_CARD".to_string(),
                details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
            });
        }
        Some((None, _)) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
                details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
            });
        }
        None => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_FOUND".to_string(),
                details: None,
            });
        }
    };

    // (b) ⛔ Le compte de créance se lit SUR L'ÉCRITURE DE VENTE, jamais sur les
    //     réglages. C'est ce qui garantit que le compte se solde exactement,
    //     quoi qu'il soit arrivé à la configuration entre l'émission de la
    //     facture et son encaissement. Miroir strict de l'étape (2) de
    //     `pay_in_tx`, qui lit la ligne de CRÉDIT de l'écriture d'achat.
    //
    //     Lecteur partagé avec le règlement, le solde du reste et l'avoir
    //     (Story 15-6a) : la règle et l'ordre des lignes (créance PREMIÈRE ligne
    //     au débit, arrondi négatif après elle) sont à son doc-comment.
    let receivable_row =
        invoice_settlements::sale_receivable_account(tx, company_id, sale_entry_id)
            .await
            .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    let receivable_account_id = match receivable_row {
        Some(id) => id,
        None => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "INVOICE_SALE_ENTRY_MALFORMED".to_string(),
                details: Some(serde_json::json!({
                    "reason": "no_debit_line_on_sale_entry",
                    "saleEntryId": sale_entry_id,
                })),
            });
        }
    };

    // (b bis) ⛔ Story 15-6b (#474) — le compte de banque n'est pas la créance.
    //         Après tous les refus antérieurs (score, compte bancaire sans
    //         journal, écriture de vente malformée), avant le trop-perçu.
    invoice_settlements::refuse_if_claim_account(
        tx,
        company_id,
        bank_ledger_account_id,
        receivable_account_id,
        ClaimSubject::Counterparty(ClaimSide::Receivable),
    )
    .await
    .map_err(|e| claim_account_failed_proposal(bank_transaction_id, e, Some(bank_account_id)))?;

    // (c) ⛔ Le trop-perçu est REFUSÉ, il ne s'écrit pas. Sans ce garde, le
    //     compte de créance passerait CRÉDITEUR — un solde contre nature que le
    //     grand livre signalerait, mais après coup.
    //
    //     #476 (25-4-c3-b) : à DOUBLE BORNE, par la classification partagée avec
    //     le règlement manuel. Une transaction égale au reste arrondi au centime
    //     solde la facture : le règlement s'enregistre au reste BRUT et l'écart
    //     passe sur le compte de différences d'arrondi.
    //
    //     #665 (Story 29-6) : la proposition n'offre plus ce que ce garde
    //     refuse (`least_due_without_overpayment`) ; il ne se rencontre plus
    //     que par un appel direct, ou une facture modifiée entre les deux.
    let due_before = invoice_settlements::amount_due(&mut **tx, invoice_id)
        .await
        .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    let classification =
        invoice_settlements::classify_payment(bank_transaction.amount, due_before, dunning_fees);
    let (settled_amount, fee_part) = match classification {
        PaymentAgainstDue::Overpayment => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "RECONCILIATION_OVERPAYMENT".to_string(),
                details: Some(serde_json::json!({
                    "amountDue": due_before,
                    "transactionAmount": bank_transaction.amount,
                })),
            });
        }
        PaymentAgainstDue::Ordinary => (bank_transaction.amount, Decimal::ZERO),
        PaymentAgainstDue::SettlesWithRounding { raw_due } => (raw_due, Decimal::ZERO),
        PaymentAgainstDue::SettlesWithFees { settled, fee } => {
            if fee != dunning_fees {
                return Err(FailedProposal {
                    bank_transaction_id,
                    error_code: "RECONCILIATION_FEE_AMOUNT_NOT_EXACT".to_string(),
                    details: Some(serde_json::json!({
                        "amountDue": due_before,
                        "dunningFees": dunning_fees,
                        "transactionAmount": bank_transaction.amount,
                    })),
                });
            }
            (settled, fee)
        }
    };
    // (c-ter) Le compte de produit des frais, relu au moment d'écrire (D2, M4) —
    //         refus per-proposal, pattern batch.
    let fee_line = if fee_part > Decimal::ZERO {
        match company_dunning_settings::fee_income_account_for_write(tx, company_id).await {
            Ok(id) => {
                invoice_settlements::refuse_if_claim_account(
                    tx,
                    company_id,
                    id,
                    receivable_account_id,
                    ClaimSubject::Designated(GapAccountRole::DunningFeeIncome),
                )
                .await
                .map_err(|e| claim_account_failed_proposal(bank_transaction_id, e, None))?;
                Some(invoice_settlements::FeeLine {
                    account_id: id,
                    amount: fee_part,
                })
            }
            Err(DbError::DunningFeeAccountNotConfigured) => {
                return Err(FailedProposal {
                    bank_transaction_id,
                    error_code: "DUNNING_FEE_ACCOUNT_NOT_CONFIGURED".to_string(),
                    details: Some(serde_json::json!({
                        "amountDue": due_before,
                        "dunningFees": dunning_fees,
                        "transactionAmount": bank_transaction.amount,
                    })),
                });
            }
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        }
    } else {
        None
    };
    // (c-bis) Le compte d'arrondi, exigé SEULEMENT s'il y a un écart, et vérifié
    //         au moment d'écrire (AC 4) — refus per-proposal, pattern batch.
    let rounding_account_id = if settled_amount + fee_part != bank_transaction.amount {
        match company_invoice_settings::rounding_account_for_write(
            tx,
            company_id,
            kesh_db::errors::RoundingContext::Payment,
        )
        .await
        {
            // Story 15-6b (AC3 bis) — le compte d'arrondi n'est pas la créance :
            // `details` sans `bankAccountId`, qui n'a pas de sens ici.
            Ok(id) => {
                invoice_settlements::refuse_if_claim_account(
                    tx,
                    company_id,
                    id,
                    receivable_account_id,
                    ClaimSubject::Designated(GapAccountRole::Rounding),
                )
                .await
                .map_err(|e| claim_account_failed_proposal(bank_transaction_id, e, None))?;
                Some(id)
            }
            Err(DbError::RoundingAccountNotConfigured { .. }) => {
                return Err(FailedProposal {
                    bank_transaction_id,
                    error_code: "ROUNDING_ACCOUNT_NOT_CONFIGURED".to_string(),
                    details: Some(serde_json::json!({
                        "amountDue": due_before,
                        "transactionAmount": bank_transaction.amount,
                    })),
                });
            }
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        }
    } else {
        None
    };

    // (c-quater) Story 87-2a (AC-11 S3) — le transfert de la TVA différée d'une
    //     facture écrite en contre-prestations reçues, au prorata du montant
    //     RÉGLÉ sur le reste dû lu en (c), par l'orchestration de `kesh-db` (seule
    //     voie vers l'accesseur du compte de TVA, C-2a-13). Après tous les refus
    //     existants, avant l'exercice (AC-12) ; chaque refus est per-proposal
    //     (§ Pattern batch). Une facture en convenu ne lit rien de plus (AC-7).
    let transfert = vat_transfert::transfert_du_reglement_in_tx(
        tx,
        company_id,
        vat_transfert::PieceRef::Invoice(invoice_id),
        paid_at_candidate,
        settled_amount,
        due_before,
        kesh_core::accounting::vat_transfert::Issue::Encaissee,
        receivable_account_id,
        1,
        &mut vat_transfert::ComptesTva::default(),
    )
    .await
    .map_err(|e| vat_transfer_failed_proposal(bank_transaction_id, paid_at_candidate, e))?;

    // (d) Exercice OUVERT couvrant la date de valeur. Jamais d'écriture dans un
    //     exercice clos — c'est le verrou de bouclement, pas une commodité.
    let fiscal_year =
        match fiscal_years::find_open_covering_date(tx, company_id, paid_at_candidate).await {
            Ok(Some(fy)) => fy,
            Ok(None) => {
                return Err(FailedProposal {
                    bank_transaction_id,
                    error_code: "FISCAL_YEAR_INVALID".to_string(),
                    details: Some(serde_json::json!({ "valueDate": paid_at_candidate })),
                });
            }
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };

    // (e) `D banque / C créance`, du MONTANT DE LA TRANSACTION — jamais du total
    //     de la facture. L'écriture existe pour que le compte bancaire de Kesh
    //     égale le relevé. #476 : la créance est créditée du montant RÉGLÉ, et
    //     l'écart éventuel passe en troisième ligne.
    let lines = match invoice_settlements::settlement_journal_lines(
        bank_ledger_account_id,
        receivable_account_id,
        bank_transaction.amount,
        settled_amount,
        rounding_account_id,
        fee_line,
    ) {
        // Story 87-2a (AC-9) : les lignes de transfert À LA FIN.
        Ok(mut lines) => {
            lines.extend(transfert.lignes.iter().cloned());
            lines
        }
        // Seule erreur possible : un écart sans compte d'arrondi — impossible
        // tant que (c-bis) exige le compte dès que réglé ≠ payé. Si un refactor
        // défaisait ce couplage, c'est un BUG STRUCTUREL : tracé, et rendu sous
        // un code qui ne se confond pas avec une panne de base (revue P1, C).
        Err(e) => {
            tracing::error!("encaissement : lignes d'écriture impossibles à construire : {e}");
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "INTERNAL_ERROR".to_string(),
                details: None,
            });
        }
    };
    let label = invoice
        .invoice_number
        .clone()
        .unwrap_or_else(|| invoice.id.to_string());
    let contact_name = contact.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    let new_je = kesh_db::entities::NewJournalEntry {
        company_id,
        entry_date: paid_at_candidate,
        journal: kesh_db::entities::Journal::Banque,
        description: format!("Encaissement facture {label} - {contact_name}"),
        // Le règlement hérite du projet de la facture (cohérence analytique,
        // patron `pay_in_tx`).
        project_id: invoice.project_id,
        lines,
    };
    // Flux automatique (réconciliation) : garde de postabilité désactivée
    // (Story 14-3b, D-A0) — cohérent `pay_in_tx` et chemin `split`.
    let settlement_je = match journal_entries::create_in_tx(
        tx,
        fiscal_year.id,
        // Story 35-8a2 (#431) : l'écriture porte la clé du rapprochement.
        acteur,
        new_je,
        false,
    )
    .await
    {
        Ok(j) => j,
        Err(e) => {
            return Err(project_error_to_failed_proposal(
                bank_transaction_id,
                invoice.project_id,
                e,
            ));
        }
    };
    let journal_entry_id = settlement_je.entry.id;

    // (f) La liaison facture ↔ écriture. Une écriture d'encaissement unitaire
    //     règle UNE facture ; depuis la Story 43-1a, l'unicité en base est
    //     `(journal_entry_id, invoice_id)` — une écriture groupée en règle
    //     plusieurs, chacune par sa ligne (`journal_entry_line_id`).
    if let Err(e) = invoice_settlements::create_in_tx(
        tx,
        kesh_db::entities::NewInvoiceSettlement {
            company_id,
            invoice_id,
            journal_entry_id,
            // Règlement unitaire : toute la créance de l'écriture (Story 43-1a).
            journal_entry_line_id: None,
            // #476 : le reste BRUT quand la transaction solde avec un écart.
            amount: settled_amount,
            fee_amount: fee_part,
            settled_on: paid_at_candidate,
            // La réconciliation bancaire est, par définition, un virement — et
            // le compte est celui de l'import, pas un choix de l'utilisateur
            // (Story 24-3).
            kind: kesh_db::entities::SettlementKind::Choice(
                kesh_db::entities::SettlementChoice::BankTransfer { bank_account_id },
            ),
        },
    )
    .await
    {
        return Err(database_error_failed_proposal(
            bank_transaction_id,
            CONTEXTE,
            &e,
        ));
    }

    // (g) ⛔ `paid_at` est la PROJECTION d'un solde tombé à zéro, pas un drapeau
    //     posé par le premier virement. Une facture partiellement réglée garde
    //     `paid_at` à NULL — et reste donc relançable et rapprochable pour le
    //     solde, sans qu'aucun des cinq sites qui lisent `paid_at IS NULL` ait à
    //     changer.
    let due_after = invoice_settlements::amount_due(&mut **tx, invoice_id)
        .await
        .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    let fully_settled = due_after <= Decimal::ZERO;

    // C1 Pass 1 — UPDATE avec guard `status='pending'` (defense-in-depth
    // contre une race entre step 4 et step 8 : le check status au step 4
    // est lu inside lock mais l'UPDATE reste séparé) + check
    // `rows_affected() == 1` pour détecter le no-op silencieux.
    //
    // P3-H1 Pass 3 — symétrie optimistic lock avec UPDATE invoices :
    // ajoute `AND version = ?` pour défense-in-depth contre futures
    // mutations `bank_transactions` hors flow réconciliation (Story 8-5
    // manual matching, retroactive parser updates). `bank_tx_version_pre`
    // est la version courante DB au moment du recharge inside lock par
    // `find_pending_by_id_for_account` (C2 Pass 1 TOCTOU fix).
    let bank_tx_version_pre = bank_transaction.version;
    let bank_tx_update = sqlx::query(
        "UPDATE bank_transactions \
         SET matched_entry_id = ?, status = 'reconciled', updated_at = NOW(3), version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = 'pending' AND version = ?",
    )
    .bind(journal_entry_id)
    .bind(bank_transaction_id)
    .bind(company_id)
    .bind(bank_tx_version_pre)
    .execute(&mut **tx)
    .await
    .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;

    if bank_tx_update.rows_affected() != 1 {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: Some(serde_json::json!({ "reason": "race_during_update" })),
        });
    }

    // ⛔ `paid_at` seulement si le solde est tombé à zéro (Story 24-2). Un
    // encaissement partiel bump la version et `updated_at` — la facture a bien
    // changé d'état — mais laisse `paid_at` à NULL.
    //
    // ⛔ **Ce `version = ?` est le verrou qui interdit de régler deux fois**
    // (Story 25-4-c2, #480). Le reste dû (`due_before`, garde (c)) est lu sur
    // l'**instantané** de la transaction, fixé dès sa première lecture : un
    // écrit validé depuis est invisible. Cet `UPDATE`, lui, lit la version
    // **courante** : il ne touche aucune ligne si la facture a changé depuis
    // l'instantané, et la proposition est refusée sans rien écrire. Cela ne
    // vaut que par l'invariant : **tout écrit qui change le reste dû incrémente
    // `version`** — l'acceptation (ici), le règlement manuel
    // (`invoice_settlements_write::settle_invoice`, partiel compris), l'annulation
    // d'un règlement (`cancel_settlement_in_tx`), l'émission d'un avoir
    // (`credit_notes::create_credit_note`), la dévalidation (`invoices::unvalidate`).
    //
    // ⛔ **Pas de `FOR UPDATE` sur la facture en amont** : il lirait `version` à
    // jour — ce contrôle passerait toujours — alors que le reste dû resterait lu
    // sur l'instantané. Il désarmerait le verrou au lieu de le renforcer.
    //
    // ⚠️ MariaDB 10.11, `innodb_snapshot_isolation = OFF`. À partir de la 11.6,
    // la valeur par défaut passe à `ON` : un `UPDATE` sur une ligne modifiée
    // depuis l'instantané échoue alors en 1020 (*Record has changed since last
    // read*) au lieu de lire la version courante. Le refus reste juste, mais il
    // sortirait en `DATABASE_ERROR` et non en `race_during_update`.
    let paid_at_to_set: Option<chrono::NaiveDateTime> = if fully_settled {
        Some(paid_at_dt)
    } else {
        None
    };
    let invoice_update = sqlx::query(
        "UPDATE invoices \
         SET paid_at = ?, version = version + 1, updated_at = NOW(3) \
         WHERE id = ? AND company_id = ? AND version = ? AND status = 'validated'",
    )
    .bind(paid_at_to_set)
    .bind(invoice_id)
    .bind(company_id)
    .bind(invoice_version_pre)
    .execute(&mut **tx)
    .await
    .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;

    if invoice_update.rows_affected() != 1 {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({ "reason": "race_during_update" })),
        });
    }

    // (g bis) Le lettrage de la pièce (Story 15-1a2-i, P4) — APRÈS (g) : la
    //     ligne `invoices` est désormais tenue par l'`UPDATE`, et une
    //     modification concurrente a déjà été refusée en `race_during_update`
    //     sans qu'aucune marque soit posée. ⛔ Pas dans `create_in_tx` : appelé
    //     avant (g), il prendrait les lignes avant la facture (C-15-1a2-6).
    //     Exercice tenu : celui de (d). Acteur : la clé d'API, s'il y en a une.
    //     Toute erreur est per-proposal.
    letterings::sync_invoice_in_tx(tx, company_id, invoice_id, fiscal_year.id, acteur)
        .await
        .map_err(|e| lettering_error_to_failed_proposal(bank_transaction_id, e))?;

    // Step 9 — audit log reconciliation.accepted.
    let mut details_accepted = serde_json::json!({
        "bank_transaction_id": bank_transaction_id,
        "invoice_id": invoice_id,
        "score": score,
        "batch_size": batch_size,
        // Story 24-2 : l'écriture d'ENCAISSEMENT, plus celle de vente.
        "journal_entry_id": journal_entry_id,
        "sale_journal_entry_id": sale_entry_id,
        // #476 : réglé ≠ payé quand la transaction solde avec un écart d'arrondi.
        "settled_amount": settled_amount,
        "paid_amount": bank_transaction.amount,
        // Story 67-1a (M-P2-4) : la part des frais de rappel à part, jamais
        // confondue avec l'arrondi.
        "dunning_fee_amount": fee_part,
        "rounding_difference": bank_transaction.amount - settled_amount - fee_part,
        "amount_due_after": due_after,
        "fully_settled": fully_settled,
    });
    // Story 87-2a (AC-13) : `vat_transfer`, seulement quand un transfert est écrit.
    vat_transfert::avec_transfert(&mut details_accepted, &transfert);
    let entry_accepted = audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "reconciliation.accepted",
            "bank_transaction",
            bank_transaction_id,
            Some(details_accepted),
        ),
    )
    .await
    .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;

    // Step 10 — dual audit log (HP3-3 Pass 3 + MP4-4 Pass 4).
    //
    // ⚠️ Story 24-2 : l'action dépend désormais de l'effet réel. Un encaissement
    // partiel n'est PAS `invoice.paid` — écrire « payée » sur une facture qui ne
    // l'est pas remettrait un mensonge dans la piste d'audit, à l'endroit précis
    // où elle doit faire foi.
    let action = if fully_settled {
        "invoice.paid"
    } else {
        "invoice.partially_settled"
    };
    let mut details_paid = serde_json::json!({
        "paid_at": paid_at_to_set.map(|d| d.and_utc()),
        "paid_by_user_id": acteur.user_id,
        "paid_via": "reconciliation",
        "reconciliation_audit_id": entry_accepted.id,
        "settlement_journal_entry_id": journal_entry_id,
        // #476 : réglé ≠ payé quand la transaction solde avec un écart d'arrondi.
        "settled_amount": settled_amount,
        "paid_amount": bank_transaction.amount,
        "dunning_fee_amount": fee_part,
        "rounding_difference": bank_transaction.amount - settled_amount - fee_part,
        "amount_due_after": due_after,
        "before": { "paid_at": null, "version": invoice_version_pre },
        "after": {
            "paid_at": paid_at_to_set.map(|d| d.and_utc()),
            "version": invoice_version_pre + 1
        },
    });
    vat_transfert::avec_transfert(&mut details_paid, &transfert);
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(acteur, action, "invoice", invoice_id, Some(details_paid)),
    )
    .await
    .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;

    Ok(AcceptedProposal {
        bank_transaction_id,
        invoice_id,
        supplier_invoice_id: None,
        journal_entry_id,
        score,
        group: None,
        warnings: Vec::new(),
        vat_liability: None,
    })
}

// ============================================================
// Story 30-1b (#686) — accepter une facture fournisseur
// ============================================================

/// Un refus de [`supplier_invoices::lock_for_bank_settlement_in_tx`] (étape 3
/// d'[`accept_one_supplier_invoice`]) en `FailedProposal` (AC-b6).
fn supplier_settlement_refusal_failed_proposal(
    bank_transaction_id: i64,
    bank_account_id: i64,
    supplier_invoice_id: i64,
    refusal: SupplierSettlementRefusal,
) -> FailedProposal {
    // Chaque code au site de construction (`error_code: "…"`), pour le
    // décompte de `failed-proposal-label.ts`.
    match refusal {
        // Indiscernable d'une facture d'une autre société (KF-002).
        SupplierSettlementRefusal::NotFound => FailedProposal {
            bank_transaction_id,
            error_code: "SUPPLIER_INVOICE_NOT_FOUND".to_string(),
            details: Some(serde_json::json!({ "supplierInvoiceId": supplier_invoice_id })),
        },
        SupplierSettlementRefusal::NotOpen { .. } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({ "reason": "supplier_invoice_not_open" })),
        },
        SupplierSettlementRefusal::BankAccountNotFound => FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_NOT_FOUND".to_string(),
            details: None,
        },
        SupplierSettlementRefusal::BankAccountClosed => FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_CLOSED".to_string(),
            details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        },
        SupplierSettlementRefusal::BankAccountNotConfigured => FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
            details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        },
        SupplierSettlementRefusal::InGeneratedBatch { payment_batch_id } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({
                "reason": "supplier_invoice_in_payment_batch",
                "paymentBatchId": payment_batch_id,
            })),
        },
        SupplierSettlementRefusal::HeldByPaymentBatch {
            supplier_invoice_id: held,
            payment_batch_id,
        } => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_SUPPLIER_PAYMENT_HOLD".to_string(),
            details: Some(serde_json::json!({
                "reason": "other_invoice_in_payment_batch",
                "supplierInvoiceId": held,
                "paymentBatchId": payment_batch_id,
            })),
        },
    }
}

/// Une erreur du règlement (`pay_in_tx_as`, étape 6 d'[`accept_one_supplier_invoice`],
/// ou une erreur de base de l'étape 3) en `FailedProposal` — **jamais** une
/// erreur globale (§ *Pattern batch*). Inventaire clos (AC-b6, refait au
/// développement et recopié au Dev Agent Record) : les variantes **nommées**,
/// puis un bras final `DATABASE_ERROR`.
///
/// ⛔ `NotFound` et `IllegalStateTransition` sont **inatteignables** à
/// l'étape 6 — facture et compte sont lus et verrouillés à l'étape 3,
/// l'exercice trouvé sous verrou avant l'écriture, et le règlement ne valide
/// aucun projet : des invariants rompus, classés `INTERNAL_ERROR`, et non par
/// `project_error_to_failed_proposal`, qui les rendrait `PROJECT_*` à tort.
fn supplier_payment_error_to_failed_proposal(
    bank_transaction_id: i64,
    bank_account_id: i64,
    project_id: Option<i64>,
    value_date: NaiveDate,
    err: DbError,
) -> FailedProposal {
    let internal = |err: &DbError| {
        tracing::error!("règlement fournisseur par la réconciliation : invariant rompu : {err}");
        FailedProposal {
            bank_transaction_id,
            error_code: "INTERNAL_ERROR".to_string(),
            details: None,
        }
    };
    // Story 37-3a (AC-5) — refus du contrôle central des lignes en devise.
    if let Some(fp) = fx_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    // Story 84-2 (AC-8) — un décompte de TVA déposé, même constructeur que
    // les autres voies.
    if let Some(fp) = vat_freeze_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    // Un refus de fond d'une écriture codée (rangs de l'Epic 81) — le transfert
    // d'une pièce en attente dans une année en TDFN —, jamais `DATABASE_ERROR`.
    if let Some(fp) = vat_line_failed_proposal(bank_transaction_id, &err) {
        return fp;
    }
    match &err {
        // Story 87-2b (AC-7, AC-10) — `bankAccountId` pour la contrepartie seule :
        // un compte de TVA désigné (`vat_recoverable`, `vat_payable`) égal au
        // compte créanciers ne vient pas du compte bancaire.
        DbError::SettlementCounterpartyIsClaimAccount { role, .. } => {
            let bank = (*role == kesh_db::errors::SettlementAccountRole::Counterparty)
                .then_some(bank_account_id);
            claim_account_failed_proposal(bank_transaction_id, err, bank)
        }
        // Story 87-2b (AC-10) — les refus du transfert de l'impôt préalable
        // différé, par les fonctions partagées de 87-2a : différé incohérent, et
        // compte de TVA retypé ; sans bras, ils tomberaient en `DATABASE_ERROR`.
        DbError::VatDeferredBalanceInconsistent { .. }
        // Story 87-7c (AC-2) — la date d'avant la transition de la facture.
        | DbError::VatTransitionPostedForPiece { .. } => {
            vat_transfer_failed_proposal(bank_transaction_id, value_date, err)
        }
        DbError::DesignatedAccountsWrongType(_) => {
            vat_transfer_account_failed_proposal(bank_transaction_id, err)
        }
        // Story 87-2b (AC-10, M8) — un compte de TVA du transfert non désigné
        // n'est pas un compte bancaire non configuré.
        DbError::ConfigurationRequired(setting)
            if setting.as_str() == "default_vat_recoverable_account_id"
                || setting.as_str() == "default_vat_payable_account_id" =>
        {
            vat_transfer_account_failed_proposal(bank_transaction_id, err)
        }
        DbError::InactiveOrInvalidAccounts => FailedProposal {
            bank_transaction_id,
            error_code: err.error_code().to_string(),
            details: None,
        },
        DbError::FiscalYearInvalid | DbError::FiscalYearClosed | DbError::DateOutsideFiscalYear => {
            FailedProposal {
                bank_transaction_id,
                error_code: "FISCAL_YEAR_INVALID".to_string(),
                details: Some(serde_json::json!({ "valueDate": value_date })),
            }
        }
        DbError::PeriodLocked {
            locked_through,
            attempted,
        } => period_locked_failed_proposal(
            bank_transaction_id,
            project_id,
            *locked_through,
            *attempted,
        ),
        DbError::LaterFiscalYearClosed {
            fiscal_year_id,
            fiscal_year_name,
        } => later_fiscal_year_closed_failed_proposal(
            bank_transaction_id,
            project_id,
            *fiscal_year_id,
            fiscal_year_name,
        ),
        // Story 88-1b (AC-9) — un compte gelé à la date du paiement.
        DbError::AccountFrozen {
            account_id,
            account_number,
            level,
            frozen_through,
            attempted,
        } => account_frozen_failed_proposal(
            bank_transaction_id,
            *account_id,
            account_number,
            *level,
            *frozen_through,
            *attempted,
        ),
        // Story 38-11b (revue P1, M2) — le solde d'un prestataire ne paie pas
        // de facture fournisseur : le refus sort nommé, non en
        // `DATABASE_ERROR`. Story 74-1 (#1468, D2) : bras **défensif et
        // redondant** — le pré-vol de `post_accept` refuse le compte d'abord, et
        // un refus de `pay_in_tx_as` sous verrou ne peut venir que d'un
        // `provider` commité depuis, que le rejugement de fin de lot
        // (`accept_once`) voit aussi : il défait le lot et remplace `failed[]`
        // en entier. Gardé pour qu'un déplacement futur du rejugement ne rende
        // pas ce refus en `DATABASE_ERROR`.
        DbError::BankAccountIsProvider { .. } => {
            provider_account_refusal(bank_transaction_id, bank_account_id)
        }
        // Défensifs : l'étape 3 tient le compte en exclusif et l'a refusé
        // avant, s'il était clos ou sans compte au grand livre.
        DbError::BankAccountClosed { .. } => FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_CLOSED".to_string(),
            details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        },
        DbError::ConfigurationRequired(_) => FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
            details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        },
        DbError::OptimisticLockConflict => FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_INVOICE_NOT_ELIGIBLE".to_string(),
            details: Some(serde_json::json!({ "reason": "race_during_update" })),
        },
        DbError::NotFound
        | DbError::IllegalStateTransition(_)
        | DbError::Invariant(_)
        | DbError::LetteringConcurrentChange
        | DbError::LetteringLineAlreadyLettered { .. }
        | DbError::LetteringUnbalanced { .. }
        | DbError::LetteringAccountNotLetterable
        | DbError::LetteringAccountsDiffer
        | DbError::LetteringTooFewLines
        | DbError::LetteringTooManyLines { .. }
        | DbError::LetteringAllLinesInClosedPeriods
        | DbError::LetteringLineOwnedByDocument { .. }
        | DbError::LetteringIsDocument => internal(&err),
        other => database_error_failed_proposal(
            bank_transaction_id,
            "accept_one_supplier_invoice : règlement de la facture fournisseur",
            other,
        ),
    }
}

/// Le contact d'une facture — client ou fournisseur —, lu pour le seul calcul du
/// score de l'acceptation (`accept_one_invoice`, `accept_one_supplier_invoice`).
///
/// `contact_id <= 0` : aucun contact lié (sentinelle 0, M1 Pass 1), aucune
/// lecture. Une erreur de base n'est **plus avalée** (revue de code P1 de la
/// 30-1b, B1 — elle rendait un score de contact nul, que la garde de score
/// minimal du chemin client pouvait changer en refus `score_zero_no_match`
/// trompeur) : elle rend `DATABASE_ERROR` par proposition, comme toute autre
/// lecture de l'acceptation ; un interblocage y est repris par le rejeu du lot
/// (le point de sauvegarde perdu rend `TransactionAborted`).
async fn contact_for_score(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    contact_id: i64,
    bank_transaction_id: i64,
) -> Result<Option<kesh_db::entities::Contact>, FailedProposal> {
    const CONTEXTE: &str = "accept_one_invoice : contact du score";
    if contact_id <= 0 {
        return Ok(None);
    }
    contacts_repo::find_by_id_in_company(&mut **tx, contact_id, company_id)
        .await
        .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))
}

/// Story 30-1b (#686, AC-b6) — traite UNE proposition `type='supplier_invoice'`
/// dans son `SAVEPOINT` : le **débit** `bank_transaction_id` règle la facture
/// fournisseur **validée** (`open`) `supplier_invoice_id`.
///
/// Le règlement a **une** définition, celle de la fiche et des lots
/// ([`supplier_invoices::pay_in_tx_as`], appelé, jamais réécrit — C-30-1-10) ;
/// ce que la réconciliation ajoute, dans cet ordre :
///
/// 1. la transaction rechargée (lecture ordinaire : **naissance de la vue**),
///    `pending` ;
/// 2. le **sens** : un crédit ou un montant nul est refusé
///    (`RECONCILIATION_TRANSACTION_NOT_DEBIT`), avant toute lecture de la
///    facture ([`refuse_wrong_direction`]) ;
/// 3. les **verrous et l'éligibilité**, en `kesh-db` :
///    [`supplier_invoices::lock_for_bank_settlement_in_tx`] — facture, compte,
///    lot verrouillant, garde (d) du lot du compte ;
/// 4. la **fenêtre** fournisseur sur la facture verrouillée (`F ≤ D + 7`,
///    exigibilité `≥ D − 365`, [`date_refusal_failed_proposal`]) ;
/// 5. le **montant** : `|tx| = TTC` exactement, sinon
///    `RECONCILIATION_AMOUNT_MISMATCH` ; le score est recalculé pour la trace
///    et la réponse — ≥ 0,5 puisque l'égalité vient d'être vérifiée ; aucune
///    garde de score (C-30-1-16) ;
/// 6. le **règlement** (`pay_in_tx_as`, virement depuis le compte de
///    l'import, daté de la date de paiement, acteur et clé d'API compris) ;
/// 7. le **lien** de la transaction (`… AND status = 'pending' AND version = ?`) ;
/// 8. l'audit `reconciliation.accepted` (`NewAuditLogEntry::par`, par l'acteur).
///
/// ⛔ Aucune garde « dépense déjà réglée par un autre chemin » : l'angle mort
/// L1 (#671).
#[allow(clippy::too_many_arguments)]
async fn accept_one_supplier_invoice(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    actor: letterings::Actor,
    bank_transaction_id: i64,
    supplier_invoice_id: i64,
    batch_size: i64,
) -> Result<AcceptedProposal, FailedProposal> {
    let database_error = |e: &dyn std::fmt::Display| {
        database_error_failed_proposal(bank_transaction_id, "accept_one_supplier_invoice", e)
    };

    // (1) La transaction, rechargée sous le verrou du compte.
    let bank_transaction = match reconciliation_repo::find_pending_by_id_for_account(
        &mut **tx,
        company_id,
        bank_account_id,
        bank_transaction_id,
    )
    .await
    {
        Ok(Some(t)) => t,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_TRANSACTION_NOT_FOUND".to_string(),
                details: None,
            });
        }
        Err(e) => return Err(database_error(&e)),
    };
    if bank_transaction.status != BankTransactionStatus::Pending {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: None,
        });
    }

    // (2) Le sens : un débit, jamais un crédit ni un montant nul (#482).
    if let Some(refusal) = refuse_wrong_direction(
        bank_transaction_id,
        bank_transaction.amount,
        SettlementDirection::Debit,
    ) {
        return Err(refusal);
    }
    let amount = bank_transaction.amount.abs();
    let value_date = payment_date(&bank_transaction);

    // (3) Verrous et éligibilité.
    let invoice = match supplier_invoices::lock_for_bank_settlement_in_tx(
        tx,
        company_id,
        supplier_invoice_id,
        bank_account_id,
        amount,
    )
    .await
    {
        Ok(Ok(locked)) => locked.invoice,
        Ok(Err(refusal)) => {
            return Err(supplier_settlement_refusal_failed_proposal(
                bank_transaction_id,
                bank_account_id,
                supplier_invoice_id,
                refusal,
            ));
        }
        Err(e) => {
            return Err(supplier_payment_error_to_failed_proposal(
                bank_transaction_id,
                bank_account_id,
                None,
                value_date,
                e,
            ));
        }
    };

    // (4) La fenêtre fournisseur, sur la facture verrouillée.
    let window = InvoiceDateWindow::for_supplier_transaction(&bank_transaction);
    if let Err(refusal) = window.check(
        invoice.invoice_date,
        invoice_exigibility_date(&invoice),
        InvoiceDateAllowance::default(),
    ) {
        return Err(date_refusal_failed_proposal(
            bank_transaction_id,
            refusal,
            window,
        ));
    }

    // (5) Le montant : le règlement est binaire, du TTC entier (C-30-1-5).
    if amount != invoice.total_amount {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_AMOUNT_MISMATCH".to_string(),
            details: Some(serde_json::json!({
                "amountDue": invoice.total_amount,
                "transactionAmount": bank_transaction.amount,
            })),
        });
    }
    let contact =
        contact_for_score(tx, company_id, invoice.contact_id, bank_transaction_id).await?;
    let score = propose_matches(
        &bank_transaction,
        &[(invoice.clone(), contact, invoice.total_amount)],
    )
    .first()
    .map(|p| p.score)
    .unwrap_or(MatchScore {
        total: 0.0,
        amount_score: 0.0,
        reference_score: 0.0,
        contact_score: 0.0,
    });

    // (6) Le règlement — le geste de la fiche, appelé.
    let paid = match supplier_invoices::pay_in_tx_as(
        tx,
        company_id,
        invoice.id,
        kesh_db::entities::SettlementChoice::BankTransfer { bank_account_id },
        value_date,
        actor,
    )
    .await
    {
        Ok(p) => p.invoice,
        Err(e) => {
            return Err(supplier_payment_error_to_failed_proposal(
                bank_transaction_id,
                bank_account_id,
                invoice.project_id,
                value_date,
                e,
            ));
        }
    };
    let Some(journal_entry_id) = paid.settlement_journal_entry_id else {
        tracing::error!(
            "règlement fournisseur sans écriture de règlement : {}",
            paid.id
        );
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "INTERNAL_ERROR".to_string(),
            details: None,
        });
    };

    // (7) Le lien de la transaction.
    let linked = sqlx::query(
        "UPDATE bank_transactions \
         SET matched_entry_id = ?, status = 'reconciled', updated_at = NOW(3), version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = 'pending' AND version = ?",
    )
    .bind(journal_entry_id)
    .bind(bank_transaction_id)
    .bind(company_id)
    .bind(bank_transaction.version)
    .execute(&mut **tx)
    .await
    .map_err(|e| database_error(&e))?;
    if linked.rows_affected() != 1 {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: Some(serde_json::json!({ "reason": "race_during_update" })),
        });
    }

    // (8) L'audit du rapprochement ; `supplier_invoice.paid` est écrit par
    //     `pay_in_tx_as`.
    audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            actor,
            "reconciliation.accepted",
            "bank_transaction",
            bank_transaction_id,
            Some(serde_json::json!({
                "type": "supplier_invoice",
                "bank_transaction_id": bank_transaction_id,
                "supplier_invoice_id": invoice.id,
                "score": score,
                "batch_size": batch_size,
                "journal_entry_id": journal_entry_id,
                "purchase_journal_entry_id": invoice.purchase_journal_entry_id,
                "paid_amount": amount,
                "transaction_amount": bank_transaction.amount,
            })),
        ),
    )
    .await
    .map_err(|e| database_error(&e))?;

    Ok(AcceptedProposal {
        bank_transaction_id,
        invoice_id: 0,
        supplier_invoice_id: Some(invoice.id),
        journal_entry_id,
        score,
        group: None,
        warnings: Vec::new(),
        vat_liability: None,
    })
}

/// Helper interne Story 8-5a-bis — traite UNE proposal `type='split'`
/// dans son savepoint. Pattern per-proposal `FailedProposal` (cohérent
/// pattern 8-4 `accept_one_invoice`).
///
/// **H1 Pass 4 — Résolution `journal_account_id` inside lock** :
/// le lookup `bank_accounts::find_by_id_for_company` est fait inside la
/// closure (SELECT non-mutant, OK dans le lock advisory). Si NULL →
/// `FailedProposal { error_code: "BANK_ACCOUNT_NOT_CONFIGURED" }`
/// per-proposal (PAS un `AppError` global qui casserait le batch).
///
/// **Validations répliquées (M2 Pass 4)** : les validations pré-flight
/// surface (1bis, 2, 6bis, 7) sont garanties handler-side (`post_accept`
/// step 0) mais répliquées defense-in-depth ici en `FailedProposal`.
#[allow(clippy::too_many_arguments)]
async fn accept_one_split(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    bank_transaction_id: i64,
    splits: &[SplitProposalLine],
    value_date: Option<NaiveDate>,
) -> Result<AcceptedProposal, FailedProposal> {
    // Le `context` du journal d'une panne de base (Story 108-1).
    const CONTEXTE: &str = "accept_one_split";
    // Step a — re-validation defense-in-depth (1bis, 2).
    if splits.len() < MIN_SPLIT_LINES || splits.len() > MAX_SPLIT_LINES {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "VALIDATION_ERROR".to_string(),
            details: Some(serde_json::json!({ "reason": "splits_count_out_of_range" })),
        });
    }
    for s in splits {
        if s.description.chars().count() > MAX_MANUAL_DESCRIPTION_LEN {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "VALIDATION_ERROR".to_string(),
                details: Some(serde_json::json!({ "reason": "split_description_too_long" })),
            });
        }
        if s.amount <= Decimal::ZERO {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "VALIDATION_ERROR".to_string(),
                details: Some(serde_json::json!({ "reason": "split_amount_not_positive" })),
            });
        }
        // P1 (ECH-01) defense-in-depth — surface check existe déjà dans
        // `post_accept` step 0, on réplique ici pour éviter 500 DATABASE_ERROR
        // si bypass surface (clients API directs).
        if s.amount.scale() > 2 {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "VALIDATION_ERROR".to_string(),
                details: Some(serde_json::json!({ "reason": "split_amount_scale_too_high" })),
            });
        }
    }

    // Step b — bank_account.journal_account_id lookup inside lock (H1 Pass 4).
    // SELECT inline (les helpers `bank_accounts::find_by_id_for_company` et
    // `accounts::find_by_id_in_company` prennent un `&MySqlPool` pas un
    // Executor générique — kesh-db extension hors scope 8-5a-bis).
    let journal_account_row: Option<(Option<i64>,)> = match sqlx::query_as(
        "SELECT journal_account_id FROM bank_accounts WHERE company_id = ? AND id = ? LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .fetch_optional(&mut **tx)
    .await
    {
        Ok(r) => r,
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };
    let bank_ledger_account_id = match journal_account_row {
        Some((Some(id),)) => id,
        Some((None,)) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
                details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
            });
        }
        None => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_FOUND".to_string(),
                details: None,
            });
        }
    };

    // Step c — vérifier que le ledger banque est actif.
    let ledger_active: Option<(bool,)> =
        match sqlx::query_as("SELECT active FROM accounts WHERE id = ? AND company_id = ? LIMIT 1")
            .bind(bank_ledger_account_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
        {
            Ok(r) => r,
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };
    match ledger_active {
        Some((true,)) => {}
        _ => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
                details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
            });
        }
    }

    // P2 (ECH-02) defense-in-depth — counterparty != bank_ledger inside lock.
    // Story 15-6d (AC3) : refus et comparaison partagés avec `accept_one_rule`
    // (même place : après la « Step c », avant la « Step d ») et, pour la
    // comparaison, avec `post_split` et `post_manual` — cf. `is_bank_ledger`.
    for s in splits {
        if is_bank_ledger(s.counterparty_account_id, bank_ledger_account_id) {
            return Err(counterparty_is_bank_ledger_failed_proposal(
                bank_transaction_id,
            ));
        }
    }

    // Step d — batch validation des counterparty accounts (itération séquentielle).
    //
    // Story 15-5b (AC3, #427) : un compte de contrepartie **non imputable**
    // (regroupement, résultat, clôture) est refusé en `ACCOUNT_NOT_POSTABLE`.
    // Les manquants (inconnu, autre société, archivé) restent prioritaires en
    // `ACCOUNT_NOT_FOUND` (anti-énumération KF-002) : la variante ne nomme
    // qu'un compte de la société, actif. Pas d'exemption — le compte vient de
    // la proposition, pas d'un réglage en place.
    let mut missing: std::collections::BTreeSet<i64> = std::collections::BTreeSet::new();
    let mut not_postable: Vec<kesh_db::errors::NonPostableAccount> = Vec::new();
    for s in splits {
        let row: Option<(bool, bool, String)> = match sqlx::query_as(
            "SELECT active, postable, number FROM accounts WHERE id = ? AND company_id = ? LIMIT 1",
        )
        .bind(s.counterparty_account_id)
        .bind(company_id)
        .fetch_optional(&mut **tx)
        .await
        {
            Ok(r) => r,
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };
        match row {
            Some((true, true, _)) => {}
            Some((true, false, number)) => {
                not_postable.push(kesh_db::errors::NonPostableAccount {
                    account_id: s.counterparty_account_id,
                    account_number: number,
                });
            }
            _ => {
                missing.insert(s.counterparty_account_id);
            }
        }
    }
    if !missing.is_empty() {
        let ids: Vec<i64> = missing.into_iter().collect();
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "ACCOUNT_NOT_FOUND".to_string(),
            details: Some(serde_json::json!({ "missingAccountIds": ids })),
        });
    }
    if !not_postable.is_empty() {
        return Err(non_postable_failed_proposal(
            bank_transaction_id,
            not_postable,
        ));
    }

    // Step e — re-fetch tx INSIDE lock (TOCTOU).
    let bt = match reconciliation_repo::find_strictly_pending_by_id_for_account(
        &mut **tx,
        company_id,
        bank_account_id,
        bank_transaction_id,
    )
    .await
    {
        Ok(Some(t)) => t,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "RECONCILIATION_TRANSACTION_NOT_PENDING".to_string(),
                details: None,
            });
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };

    // Step f — defense-in-depth tx.amount != 0 (6bis).
    if bt.amount.is_zero() {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "VALIDATION_ERROR".to_string(),
            details: Some(serde_json::json!({ "reason": "zero_amount_transaction" })),
        });
    }

    // Step g — validate_split_balance.
    let amounts: Vec<Decimal> = splits.iter().map(|s| s.amount).collect();
    if let Err(imb) = validate_split_balance(bt.amount, &amounts) {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_SPLIT_IMBALANCE".to_string(),
            details: Some(serde_json::json!({
                "expected": imb.expected.to_string(),
                "actual": imb.actual.to_string(),
                "difference": imb.difference.to_string(),
            })),
        });
    }

    // Step h — résoudre entry_date 3 couches (F4''' Pass 3).
    let entry_date = value_date.or(bt.value_date).unwrap_or(bt.booking_date);

    // Story 33-4 (#606) — une année que la base ne sait pas tenir ne dépend que
    // de cette proposition : refusée seule, et avant toute liaison de la date
    // (`-0001` ou `+70000` n'y sortiraient qu'en `DATABASE_ERROR`).
    if !kesh_core::dates::annee_stockable(entry_date) {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "VALIDATION_ERROR".to_string(),
            details: Some(serde_json::json!({
                "reason": "value_date_out_of_range",
                "valueDate": entry_date.to_string(),
            })),
        });
    }

    // Step i — fiscal year.
    let fiscal_year = match fiscal_years::find_open_covering_date(tx, company_id, entry_date).await
    {
        Ok(Some(fy)) => fy,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "RECONCILIATION_FISCAL_YEAR_CLOSED".to_string(),
                details: Some(serde_json::json!({ "entryDate": entry_date.to_string() })),
            });
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };

    // Step j — build_split_journal_entry + create_in_tx.
    // Story 19-5 : chaque ligne de ventilation porte son projet analytique
    // (multi-usage). La validation projet (existant/company/non archivé) est
    // faite per-ligne par create_in_tx (étape 0) — mappée en FailedProposal
    // ci-dessous plutôt qu'en DATABASE_ERROR opaque.
    // ⚠️ Ordre des verrous : l'exercice est DÉJÀ verrouillé (Step i) ; l'étape
    // 0 de `create_in_tx` prend ensuite la sentinelle et les projets des
    // lignes — l'ordre INVERSE de `journal_entries::create`. Un cycle peut se
    // former : `post_accept` est rejouée, comme l'autre côté du cycle ; l'ordre
    // n'en réduit que la fréquence (Pattern 5, « Global Lock Order »).
    let split_details: Vec<SplitDetail> = splits
        .iter()
        .map(|s| SplitDetail {
            account_id: s.counterparty_account_id,
            amount: s.amount,
            description: s.description.clone(),
            project_id: s.project_id,
        })
        .collect();
    let je_description = format!("Éclatement transaction agrégée ({} lignes)", splits.len());
    let new_je = build_split_journal_entry(
        &bt,
        bank_ledger_account_id,
        &split_details,
        je_description,
        entry_date,
    );
    // Flux automatique (réconciliation) : garde de postabilité désactivée (14-3b, D-A0).
    let je = match journal_entries::create_in_tx(
        tx,
        fiscal_year.id,
        // Story 35-8a2 (#431) : l'écriture porte la clé du rapprochement.
        acteur,
        new_je,
        false,
    )
    .await
    {
        Ok(j) => j,
        Err(e) => {
            // Split : la validation projet per-ligne se fait DANS create_in_tx,
            // donc un NotFound/IllegalStateTransition("...projet...") est bien un
            // projet fautif (id exact non isolable → None).
            return Err(project_error_to_failed_proposal(
                bank_transaction_id,
                None,
                e,
            ));
        }
    };
    let journal_entry_id = je.entry.id;

    // Step k — UPDATE bank_transactions optimistic lock + reset auto_match_rejected_at.
    let bank_tx_version_pre = bt.version;
    let bank_tx_update = sqlx::query(
        "UPDATE bank_transactions \
         SET matched_entry_id = ?, status = 'reconciled', \
             auto_match_rejected_at = NULL, updated_at = NOW(3), \
             version = version + 1 \
         WHERE id = ? AND company_id = ? AND status = 'pending' \
           AND version = ?",
    )
    .bind(journal_entry_id)
    .bind(bank_transaction_id)
    .bind(company_id)
    .bind(bank_tx_version_pre)
    .execute(&mut **tx)
    .await
    .map_err(|e| database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e))?;
    if bank_tx_update.rows_affected() != 1 {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: Some(serde_json::json!({ "reason": "race_during_update" })),
        });
    }

    // Step l — audit log reconciliation.split_applied.
    let was_previously_rejected = bt.auto_match_rejected_at.is_some();
    // P5 (Pass 1) — normaliser scale 2 décimales cohérent /split standalone.
    // `Decimal::rescale(2)` force scale 2 dans la sortie.
    let splits_for_audit: Vec<serde_json::Value> = splits
        .iter()
        .map(|s| {
            let mut amount = s.amount;
            amount.rescale(2);
            serde_json::json!({
                "counterparty_account_id": s.counterparty_account_id,
                "amount": amount.to_string(),
                "description": s.description,
            })
        })
        .collect();
    let details = serde_json::json!({
        "bank_transaction_id": bank_transaction_id,
        "splits": splits_for_audit,
        "total_amount": bt.amount.abs().to_string(),
        "journal_entry_id": journal_entry_id,
        "value_date": entry_date.to_string(),
        "was_previously_rejected": was_previously_rejected,
    });
    if let Err(e) = audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "reconciliation.split_applied",
            "bank_transaction",
            bank_transaction_id,
            Some(details),
        ),
    )
    .await
    {
        return Err(database_error_failed_proposal(
            bank_transaction_id,
            CONTEXTE,
            &e,
        ));
    }

    Ok(AcceptedProposal {
        bank_transaction_id,
        // Pour un split, pas d'invoice ciblée — sentinel 0 (la structure
        // est commune avec invoice flow).
        invoice_id: 0,
        supplier_invoice_id: None,
        journal_entry_id,
        score: MatchScore {
            total: 0.0,
            amount_score: 0.0,
            reference_score: 0.0,
            contact_score: 0.0,
        },
        group: None,
        warnings: Vec::new(),
        vat_liability: None,
    })
}

// ============================================================
// Story 8-5b — accept_one_rule (FR47)
// ============================================================

/// Story tva4b-4 (C-4-8) — le refus d'un `journal_entries::create_in_tx` de
/// l'écriture banque ↔ contrepartie d'`accept_one_rule` (step 12), extrait sans
/// changer un code ni un `details`, et partagé avec le paiement d'une dette de
/// TVA : les refus métier gardent leur code canonique, le reste est un
/// `DATABASE_ERROR` (pattern batch : jamais d'`AppError` global).
pub(super) fn counterparty_entry_refusal(bank_transaction_id: i64, e: &DbError) -> FailedProposal {
    // ⛔ Story 24-4c (#380) : le verrou de période fait EXCEPTION au
    // repli générique — c'est un refus métier, pas une panne de base.
    if let DbError::PeriodLocked {
        locked_through,
        attempted,
    } = e
    {
        return period_locked_failed_proposal(
            bank_transaction_id,
            None,
            *locked_through,
            *attempted,
        );
    }
    // ⛔ Story 15-12b (#543, AC 11) : le filet sous un bilan clos, même
    // exception, même constructeur que les deux autres voies. `None`
    // pour `projectId`, comme le `PeriodLocked` ci-dessus : les deux
    // refus de cette branche publient les mêmes `details`.
    if let DbError::LaterFiscalYearClosed {
        fiscal_year_id,
        fiscal_year_name,
    } = e
    {
        return later_fiscal_year_closed_failed_proposal(
            bank_transaction_id,
            None,
            *fiscal_year_id,
            fiscal_year_name,
        );
    }
    // Story 88-1b (AC-9) : un compte gelé, même constructeur que les
    // autres voies.
    if let DbError::AccountFrozen {
        account_id,
        account_number,
        level,
        frozen_through,
        attempted,
    } = e
    {
        return account_frozen_failed_proposal(
            bank_transaction_id,
            *account_id,
            account_number,
            *level,
            *frozen_through,
            *attempted,
        );
    }
    // Story 84-2 (AC-8) : un décompte de TVA déposé, même
    // constructeur que les autres voies.
    if let Some(fp) = vat_freeze_failed_proposal(bank_transaction_id, e) {
        return fp;
    }
    // Story 37-3a (AC-5) : les refus du contrôle central des lignes en
    // devise, même constructeur que les trois autres voies.
    if let Some(fp) = fx_failed_proposal(bank_transaction_id, e) {
        return fp;
    }
    // Story 82-5a (AC-6) : un refus de fond d'une écriture codée
    // (81-4b), par la table unique de la réponse HTTP.
    if let Some(fp) = vat_line_failed_proposal(bank_transaction_id, e) {
        return fp;
    }
    database_error_failed_proposal(
        bank_transaction_id,
        "rapprochement : écriture banque ↔ contrepartie",
        e,
    )
}

/// Story tva4b-4 (C-4-8) — les étapes 1 et 1 bis d'`accept_one_rule`,
/// extraites sans changer un code ni un `details` : le compte du grand livre
/// de la banque (`bank_accounts.journal_account_id`) — `DATABASE_ERROR`,
/// `BANK_ACCOUNT_NOT_CONFIGURED`, `BANK_ACCOUNT_NOT_FOUND` —, puis **actif**
/// (`BANK_ACCOUNT_NOT_CONFIGURED`). Partagée par la règle d'affectation et le
/// paiement d'une dette de TVA (`reconciliation_vat`).
pub(super) async fn active_bank_ledger_for_proposal(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    bank_transaction_id: i64,
) -> Result<i64, FailedProposal> {
    // Le `context` du journal d'une panne de base (Story 108-1).
    const CONTEXTE: &str = "rapprochement : compte du grand livre de la banque";
    // Step 1 — bank_account.journal_account_id lookup (inline, transaction-bound).
    let journal_account_row: Option<(Option<i64>,)> = match sqlx::query_as(
        "SELECT journal_account_id FROM bank_accounts WHERE company_id = ? AND id = ? LIMIT 1",
    )
    .bind(company_id)
    .bind(bank_account_id)
    .fetch_optional(&mut **tx)
    .await
    {
        Ok(r) => r,
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };
    let bank_ledger_account_id = match journal_account_row {
        Some((Some(id),)) => id,
        Some((None,)) => {
            // Step 3 (Pass 4 ECH4-1) — per-proposal FailedProposal (PAS 412 global).
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
                details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
            });
        }
        None => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "BANK_ACCOUNT_NOT_FOUND".to_string(),
                details: None,
            });
        }
    };

    // Step 1 bis — Story 15-6d (AC2, choix C-15-6-28) : le compte de banque est
    // ACTIF — la « Step c » d'`accept_one_split`. Sans elle, un compte de banque
    // archivé rendait ici `DATABASE_ERROR` (garde `active` de l'écriture) ou
    // `ACCOUNT_NOT_FOUND` (règle sur ce compte), quand les trois autres chemins
    // rendent `BANK_ACCOUNT_NOT_CONFIGURED`.
    let ledger_active: Option<(bool,)> =
        match sqlx::query_as("SELECT active FROM accounts WHERE id = ? AND company_id = ? LIMIT 1")
            .bind(bank_ledger_account_id)
            .bind(company_id)
            .fetch_optional(&mut **tx)
            .await
        {
            Ok(r) => r,
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };
    if !matches!(ledger_active, Some((true,))) {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_NOT_CONFIGURED".to_string(),
            details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        });
    }
    Ok(bank_ledger_account_id)
}

/// Story 8-5b — traite UNE proposal `type='rule'` dans son savepoint.
///
/// Pattern strict `accept_one_split` (cf. spec ECH4-1 Pass 4) :
/// retourne `Result<AcceptedProposal, FailedProposal>` pour TOUTES les
/// erreurs per-proposal. Aucune escalade en `AppError` global — le
/// batch handler accumule les `FailedProposal` et retourne 200 OK avec
/// `failed[]` non vide.
///
/// 16 steps documentés §accept-with-rule-flow. Décisions Pass 1-4 :
/// - Step 0 : currency CHF defense-in-depth (Pass 3 R1).
/// - Step 4 : counterparty mismatch RULE_MISMATCH per-proposal (AC #120).
///
/// **Ordre des refus** (Story 15-6d, #524) : étape 1, compte bancaire
/// (`DATABASE_ERROR`, `BANK_ACCOUNT_NOT_CONFIGURED`, `BANK_ACCOUNT_NOT_FOUND`)
/// → 1 bis, compte de banque **actif** (`DATABASE_ERROR`,
/// `BANK_ACCOUNT_NOT_CONFIGURED`) → 2 (`RECONCILIATION_RULE_NOT_FOUND`) → 4
/// (`RECONCILIATION_RULE_MISMATCH`) → 4 bis, contrepartie = compte de banque
/// (`VALIDATION_ERROR` / `counterparty_equals_bank_ledger`, forme et place
/// d'`accept_one_split` — cf. [`is_bank_ledger`]) → 5 (`ACCOUNT_NOT_FOUND`,
/// `ACCOUNT_NOT_POSTABLE`) → 6 et la suite.
/// - Step 7 : re-validation `rule_matches` anti-race (AC #119).
/// - Step 11 : description handler-side `"Règle '{label}' — {counterparty}"`
///   tronquée 200 chars UTF-8-safe (Pass 2 Q9).
/// - Step 12 : `manual::build_journal_entry_for_counterparty` réutilisé
///   (signature stable 8-5a-base).
#[allow(clippy::too_many_arguments)]
async fn accept_one_rule(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    bank_transaction_id: i64,
    rule_id: i64,
    counterparty_account_id: i64,
    choix: ChoixTva,
) -> Result<AcceptedProposal, FailedProposal> {
    // Le `context` du journal d'une panne de base (Story 108-1).
    const CONTEXTE: &str = "accept_one_rule";
    // Steps 1 et 1 bis — le compte du grand livre de la banque, actif (aide
    // partagée avec le paiement de TVA, Story tva4b-4, C-4-8).
    let bank_ledger_account_id =
        active_bank_ledger_for_proposal(tx, company_id, bank_account_id, bank_transaction_id)
            .await?;

    // Step 2 — SELECT rule (transaction-bound). RuleNotFound si None ou inactive.
    let rule =
        match reconciliation_rules::find_by_id_for_company(&mut **tx, company_id, rule_id).await {
            Ok(Some(r)) if r.active => r,
            Ok(_) => {
                return Err(FailedProposal {
                    bank_transaction_id,
                    error_code: "RECONCILIATION_RULE_NOT_FOUND".to_string(),
                    details: Some(serde_json::json!({ "ruleId": rule_id })),
                });
            }
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };

    // Step 4 — counterparty mismatch check (AC #120).
    if rule.counterparty_account_id != counterparty_account_id {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_RULE_MISMATCH".to_string(),
            details: Some(serde_json::json!({
                "ruleId": rule_id,
                "expectedAccount": rule.counterparty_account_id,
                "actualAccount": counterparty_account_id,
            })),
        });
    }

    // Step 4 bis — Story 15-6d (AC2, #524) : la contrepartie de la règle n'est
    // pas le compte de la banque — même refus et même place que dans
    // `accept_one_split` (après le compte de banque actif, avant la validation
    // de la contrepartie, donc avant `ACCOUNT_NOT_POSTABLE`). `get_proposals` ne
    // propose plus une telle règle (AC2 bis) : cette garde est le filet d'un
    // client d'API ou d'une règle modifiée entre la proposition et
    // l'acceptation.
    if is_bank_ledger(counterparty_account_id, bank_ledger_account_id) {
        return Err(counterparty_is_bank_ledger_failed_proposal(
            bank_transaction_id,
        ));
    }

    // Step 5 — counterparty account actif ET imputable (SELECT inline).
    //
    // Story 15-5b (AC4, #427) : un compte **non imputable** est refusé en
    // `ACCOUNT_NOT_POSTABLE`, **sans exemption** (choix C4) — une règle dont le
    // compte a été scindé en sous-comptes est périmée ; `get_proposals` ne la
    // propose déjà plus (AC5), cette garde couvre la proposition rejouée par un
    // client. Archivé / inconnu → `ACCOUNT_NOT_FOUND`, prioritaire (KF-002).
    // Story 82-5a (AC-2) : le code TVA par défaut, lu avec le reste.
    let counterparty_row: Option<CompteContrepartieLu> = match sqlx::query_as(
        "SELECT active, postable, name, number, currency, default_vat_code_id FROM accounts WHERE id = ? AND company_id = ? LIMIT 1",
    )
    .bind(counterparty_account_id)
    .bind(company_id)
    .fetch_optional(&mut **tx)
    .await
    {
        Ok(r) => r,
        Err(e) => {
            return Err(database_error_failed_proposal(bank_transaction_id, CONTEXTE, &e));
        }
    };
    let (counterparty_name, default_vat_code_id) = match counterparty_row {
        // Une règle peut désigner un compte en devise (décision du responsable de l'epic du
        // 2026-11-21, 38-11c2 : elle sert les prestataires) ; ce rapprochement
        // bancaire écrit en CHF et le refuse, plutôt que de laisser le
        // contrôle central de l'écriture le faire.
        Some((true, _, _, _, Some(currency), _)) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "ACCOUNT_IN_FOREIGN_CURRENCY".to_string(),
                details: Some(serde_json::json!({
                    "accountId": counterparty_account_id,
                    "currency": currency,
                })),
            });
        }
        Some((true, true, name, _, None, defaut)) => (name, defaut),
        Some((true, false, _, number, None, _)) => {
            return Err(non_postable_failed_proposal(
                bank_transaction_id,
                vec![kesh_db::errors::NonPostableAccount {
                    account_id: counterparty_account_id,
                    account_number: number,
                }],
            ));
        }
        _ => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "ACCOUNT_NOT_FOUND".to_string(),
                details: Some(serde_json::json!({
                    "missingAccountIds": [counterparty_account_id],
                })),
            });
        }
    };

    // Step 6 — refetch tx INSIDE lock (TOCTOU, pattern accept_one_split).
    let bt = match reconciliation_repo::find_strictly_pending_by_id_for_account(
        &mut **tx,
        company_id,
        bank_account_id,
        bank_transaction_id,
    )
    .await
    {
        Ok(Some(t)) => t,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "RECONCILIATION_TRANSACTION_NOT_PENDING".to_string(),
                details: None,
            });
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };

    // Step 0/6.5 — currency filter CHF (Pass 3 R1 — defense-in-depth, le
    // get_proposals filter aussi côté upstream).
    if bt.currency != "CHF" {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_CURRENCY_MISMATCH".to_string(),
            details: Some(serde_json::json!({
                "transactionCurrency": bt.currency,
                "expected": "CHF",
            })),
        });
    }

    // Step 7 — re-validation rule_matches anti-race (AC #119).
    if !rule_matches(&rule, &bt) {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_RULE_NO_LONGER_MATCHES".to_string(),
            details: Some(serde_json::json!({ "ruleId": rule_id })),
        });
    }

    // Step 7 bis — Story 30-1b (#686, AC-b17) : le rejeu du masquage. La
    // proposition n'offre pas la règle quand une facture la défend ; un appel
    // d'API direct, ou un écran chargé avant la saisie de la facture dans un
    // autre onglet, l'accepterait et compterait la charge (ou le produit)
    // deux fois. Lectures ordinaires, mêmes fonctions que `get_proposals`
    // (`load_rule_mask`, `rule_mask_for`), avant toute écriture. Quatre cas
    // seulement : `payment_batch`, `invoice_candidate` (débit),
    // `invoice_slightly_overpaid`, `invoice_designated_by_reference` (crédit ;
    // la seconde, Story 120-1). Le geste attendu est de traiter la
    // facture (l'accepter, ou rattacher la transaction à son règlement) ;
    // `POST /reconciliation/manual` ou l'éclatement ne conviennent qu'à une
    // transaction qui ne règle aucune facture saisie. ⚠️ Changement de contrat
    // des deux côtés : une acceptation autrefois réussie est refusée.
    match load_rule_mask(tx, company_id, bank_account_id, &bt).await {
        Ok(None) => {}
        Ok(Some(mask)) => {
            return Err(rule_masked_failed_proposal(bank_transaction_id, &mask));
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    }

    // Step 8 — tx.amount != 0 (helper panic guard 8-5a-base).
    if bt.amount.is_zero() {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "VALIDATION_ERROR".to_string(),
            details: Some(serde_json::json!({ "reason": "zero_amount_transaction" })),
        });
    }

    // Step 9 — entry_date = tx.value_date.unwrap_or(tx.booking_date) (Pass 1 P-H1).
    let entry_date = bt.value_date.unwrap_or(bt.booking_date);

    // Step 10 — fiscal_year covering.
    let fiscal_year = match fiscal_years::find_open_covering_date(tx, company_id, entry_date).await
    {
        Ok(Some(fy)) => fy,
        Ok(None) => {
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "RECONCILIATION_FISCAL_YEAR_CLOSED".to_string(),
                details: Some(serde_json::json!({ "entryDate": entry_date.to_string() })),
            });
        }
        Err(e) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                CONTEXTE,
                &e,
            ));
        }
    };

    // Step 11 — description handler-side (Pass 2 Q9), UTF-8-safe truncate
    // (`ENTRY_DESCRIPTION_MAX_CHARS`, 200).
    let raw_description = format!("Règle '{}' — {}", rule.label, counterparty_name);
    let description: String = raw_description
        .chars()
        .take(kesh_reconciliation::provider_review::ENTRY_DESCRIPTION_MAX_CHARS)
        .collect();

    // Step 11bis (Story 19-5) — résout le projet analytique par défaut de la
    // règle et le RE-VALIDE ici (le projet a pu être archivé depuis la
    // création de la règle ; toute nouvelle écriture au grand livre doit être
    // sur projet actif, DC3). Le repo ne valide pas `new.project_id`
    // document-level (19-2 DC2) → validation explicite avant create_in_tx.
    // Projet archivé/absent → FailedProposal per-proposition (PROJECT_ARCHIVED
    // / PROJECT_NOT_FOUND), jamais d'AppError globale.
    // ⚠️ Ordre des verrous : l'exercice est DÉJÀ verrouillé (Step 10) ;
    // `validate_taggable_in_tx` prend ensuite la sentinelle `companies` puis le
    // projet — l'ordre INVERSE de `journal_entries::create` et de
    // `create_opening_entry`. Un cycle peut se former : `post_accept` est
    // rejouée (son `retry_with`, 1213 et 1305), comme l'autre côté du cycle ;
    // l'ordre n'en réduit que la fréquence (Pattern 5, « Global Lock Order »).
    let default_project_id = rule.default_project_id;
    if let Some(pid) = default_project_id
        && let Err(e) = projects::validate_taggable_in_tx(tx, company_id, &[pid]).await
    {
        // Erreur issue exclusivement de la validation projet → mapping
        // canonique avec projectId dans details (AC11).
        return Err(project_error_to_failed_proposal(
            bank_transaction_id,
            Some(pid),
            e,
        ));
    }

    // Step 11ter (Story 82-5a, AC-2) — le codage TVA de la contrepartie, lu
    // dans la transaction ; sans défaut et sans code choisi, rien n'est lu.
    let refus_tva = |code: &str, details: serde_json::Value| FailedProposal {
        bank_transaction_id,
        error_code: code.to_string(),
        details: Some(details),
    };
    let mut codage = match resoudre_codage_in_tx(
        tx,
        company_id,
        CompteContrepartie {
            id: counterparty_account_id,
            default_vat_code_id,
        },
        entry_date,
        choix,
        UsageCodage::Ecriture,
    )
    .await
    {
        Ok(c) => c,
        Err(EchecCodage::Refus(r)) => return Err(refus_tva(r.code, r.details)),
        // Un interblocage est rejoué par `accept_batch` (`retry_with`).
        Err(EchecCodage::Erreur(AppError::Database(e))) => {
            return Err(database_error_failed_proposal(
                bank_transaction_id,
                "accept_one_rule : codage TVA de la contrepartie",
                &e,
            ));
        }
        Err(EchecCodage::Erreur(autre)) => {
            tracing::error!(?autre, "règle bancaire : codage TVA impossible");
            return Err(FailedProposal {
                bank_transaction_id,
                error_code: "INTERNAL_ERROR".to_string(),
                details: None,
            });
        }
    };

    // Step 12 — build_journal_entry_for_counterparty + create_in_tx.
    let mut new_je = build_journal_entry_for_counterparty(
        &bt,
        bank_ledger_account_id,
        counterparty_account_id,
        description,
        entry_date,
        default_project_id,
    );
    // Story 82-5a (AC-3) — la contrepartie est la deuxième ligne, groupe 1.
    if let Err(r) = appliquer_codage(&mut new_je.lines, 1, &mut codage, 1) {
        return Err(refus_tva(r.code, r.details));
    }
    // Flux automatique (réconciliation) : garde de postabilité désactivée (14-3b, D-A0).
    let je = match journal_entries::create_in_tx(
        tx,
        fiscal_year.id,
        // Story 35-8a2 (#431) : l'écriture porte la clé du rapprochement.
        acteur,
        new_je,
        false,
    )
    .await
    {
        Ok(j) => j,
        // Le projet par défaut (document-level) a déjà été validé au step
        // 11bis ; un NotFound ici provient d'une autre cause (jamais projet,
        // les lignes portent project_id=None) → mapping générique pour ne
        // pas mal étiqueter en PROJECT_NOT_FOUND (Pass 1 LOW BH/ECH).
        // Story tva4b-4 (C-4-8) : le mappage, extrait, est partagé avec le
        // paiement d'une dette de TVA.
        Err(e) => return Err(counterparty_entry_refusal(bank_transaction_id, &e)),
    };
    let journal_entry_id = je.entry.id;
    codage.avertissements = je
        .vat_warnings
        .iter()
        .map(kesh_db::repositories::vat_lines::avertissement_json)
        .collect();

    // Step 13 — UPDATE bank_transactions optimistic lock (pattern accept_one_split).
    // Story 38-11c2 (AC-8) : l'`UPDATE` vit dans le dépôt
    // (`reconciliation::mark_reconciled_in_tx`), partagé avec le moteur des
    // prestataires ; refus inchangés. Une erreur de base passe par
    // `database_error_failed_proposal` (Story 108-1 : texte au journal,
    // `details.message` fixe).
    let updated = reconciliation_repo::mark_reconciled_in_tx(
        tx,
        company_id,
        bank_transaction_id,
        journal_entry_id,
        bt.version,
    )
    .await
    .map_err(|e| {
        database_error_failed_proposal(
            bank_transaction_id,
            "accept_one_rule : rapprochement de la transaction (étape 13)",
            &e,
        )
    })?;
    if !updated {
        return Err(FailedProposal {
            bank_transaction_id,
            error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
            details: Some(serde_json::json!({ "reason": "race_during_update" })),
        });
    }

    // Step 14 — increment_applied_count_in_tx (atomique avec version+1
    // dans le SET — pas de WHERE version=? per Pass 1 ECH-10). Pass 1
    // code review HIGH AA1 fix : version doit être bumped pour cohérence
    // optimistic lock côté PATCH suivant.
    let applied_count_after =
        match reconciliation_rules::increment_applied_count_in_tx(tx, company_id, rule_id).await {
            Ok(count) => count,
            Err(e) => {
                return Err(database_error_failed_proposal(
                    bank_transaction_id,
                    CONTEXTE,
                    &e,
                ));
            }
        };

    // Step 15 — audit reconciliation_rule.applied (action distincte Q4b).
    let was_previously_rejected = bt.auto_match_rejected_at.is_some();
    // Pass 3 R4 — `value_date` brut nullable (peut être null), `entry_date`
    // résolu non-null (distinct du value_date) pour traçabilité.
    // Pass 1 code review HIGH AA2 fix : `applied_count_after` requis par spec.
    let mut rule_applied_details = serde_json::json!({
        "rule_id": rule_id,
        "rule_label": rule.label,
        "match_type": rule.match_type.as_str(),
        "match_value": rule.match_value,
        "bank_transaction_id": bank_transaction_id,
        "counterparty_account_id": counterparty_account_id,
        "journal_entry_id": journal_entry_id,
        "applied_count_after": applied_count_after,
        "value_date": bt.value_date.map(|d| d.to_string()),
        "entry_date": entry_date.to_string(),
        "was_previously_rejected": was_previously_rejected,
    });
    // Story 82-5a (AC-8) — l'objet `vat` à la racine, seulement s'il y a lieu.
    if let Some(vat) = audit_tva(&codage) {
        rule_applied_details["vat"] = vat;
    }
    if let Err(e) = audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "reconciliation_rule.applied",
            "reconciliation_rules",
            rule_id,
            Some(rule_applied_details),
        ),
    )
    .await
    {
        return Err(database_error_failed_proposal(
            bank_transaction_id,
            CONTEXTE,
            &e,
        ));
    }

    // Step 16 — audit reconciliation.accepted avec details.type='rule' (extension Pass 1 P-M).
    let mut amount_audit = bt.amount;
    amount_audit.rescale(2);
    // Pass 1 code review HIGH AA3 fix : `match_type` requis par spec step 15.
    let accepted_details = serde_json::json!({
        "type": "rule",
        "bank_transaction_id": bank_transaction_id,
        "rule_id": rule_id,
        "match_type": rule.match_type.as_str(),
        "counterparty_account_id": counterparty_account_id,
        "journal_entry_id": journal_entry_id,
        "amount": amount_audit.to_string(),
        "value_date": bt.value_date.map(|d| d.to_string()),
        "entry_date": entry_date.to_string(),
        "was_previously_rejected": was_previously_rejected,
    });
    if let Err(e) = audit_log::insert_in_tx(
        tx,
        NewAuditLogEntry::par(
            acteur,
            "reconciliation.accepted",
            "bank_transaction",
            bank_transaction_id,
            Some(accepted_details),
        ),
    )
    .await
    {
        return Err(database_error_failed_proposal(
            bank_transaction_id,
            CONTEXTE,
            &e,
        ));
    }

    Ok(AcceptedProposal {
        bank_transaction_id,
        // Sentinel invoice_id=0 (dette transverse 8-5a-bis BH-H1 v0.2).
        invoice_id: 0,
        supplier_invoice_id: None,
        journal_entry_id,
        // Pass 1 code review LOW EC9 fix : score.total = 1.0 cohérent
        // avec celui exposé par get_proposals pour candidate type=rule
        // (`total: 1.0` au lieu de `0.0` qui pouvait être interprété
        // comme "no match" par un consumer).
        score: MatchScore {
            total: 1.0,
            amount_score: 0.0,
            reference_score: 0.0,
            contact_score: 0.0,
        },
        group: None,
        warnings: std::mem::take(&mut codage.avertissements),
        vat_liability: None,
    })
}

// ============================================================
// POST /reject
// ============================================================

/// Handler `POST /api/v1/reconciliation/reject`. Marque les
/// transactions comme manuellement revues (`auto_match_rejected_at`),
/// sous mutex partagé avec accept (M2 Pass 1).
///
/// **Story 27-4 (#634)** : le pré-vol **classe** chaque transaction
/// (`classify_batch_transaction`) au lieu de refuser le lot entier en
/// `400` ; seuls les identifiants éligibles passent sous verrou, triés par
/// identifiant croissant ; `failed[]` réunit les deux sources, **trié en
/// entier**. Un lot sans transaction éligible répond `200` sans transaction
/// ni verrou.
pub async fn post_reject(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(body): Json<RejectBody>,
) -> Result<Json<RejectResponse>, AppError> {
    if body.bank_transaction_ids.is_empty() {
        return Err(AppError::Validation("bankTransactionIds vide".into()));
    }
    check_batch_size(body.bank_transaction_ids.len())?;
    if body.bank_account_id <= 0 {
        return Err(AppError::Validation(
            "bankAccountId doit être strictement positif".into(),
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for &id in &body.bank_transaction_ids {
        if !seen.insert(id) {
            return Err(AppError::Validation(format!(
                "bankTransactionId dupliqué : {id}"
            )));
        }
        if id <= 0 {
            return Err(AppError::Validation(
                "bankTransactionIds doivent être strictement positifs".into(),
            ));
        }
    }

    // Pré-flight ownership + archived guard (Story v014-1, FINDING-6 Pass 3 Opus).
    let ba_check = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;
    if ba_check.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, R2) — compte clos : chaque transaction en `failed[]`
    // (triées, comme le reste de la réponse), `200`, sans verrou.
    if ba_check.is_closed() {
        let mut ids = body.bank_transaction_ids.clone();
        ids.sort_unstable();
        return Ok(Json(RejectResponse {
            rejected: Vec::new(),
            failed: closed_account_failed(&ids, ba_check.id),
        }));
    }

    // Story 27-1 (AC4-bis, #632) — verrouiller par identifiant CROISSANT, comme
    // la suppression d'un import (`bank_imports::delete_unreconciled_in_tx`) :
    // un lot `[7, 3]` contre une suppression qui tient 3 et attend 7 formerait
    // un cycle, et cette route n'est pas rejouée (une 1213 rendrait 500). Les
    // doublons sont refusés plus haut : le tri ne change pas l'ensemble traité.
    // Effets : `rejected[]`, `failed[]` et la trace sortent triés.
    let mut sorted_ids = body.bank_transaction_ids.clone();
    sorted_ids.sort_unstable();

    // Story 27-4 (AC4) — pré-vol hors transaction et hors verrou, sans filtre
    // de statut : chaque identifiant est classé, les refus vont dans
    // `failed[]`, seuls les éligibles passent sous verrou.
    let tx_map = reconciliation_repo::find_by_ids_for_account(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
        &sorted_ids,
    )
    .await?;
    let mut preflight_failed: HashMap<i64, FailedProposal> = HashMap::new();
    let mut ids: Vec<i64> = Vec::with_capacity(sorted_ids.len());
    for &id in &sorted_ids {
        match classify_batch_transaction(id, tx_map.get(&id)) {
            Some(refusal) => {
                preflight_failed.insert(id, refusal);
            }
            None => ids.push(id),
        }
    }
    drop(tx_map);

    // Story 27-4, AC3 — rien d'éligible : ni transaction, ni verrou.
    if ids.is_empty() {
        return Ok(Json(RejectResponse {
            rejected: Vec::new(),
            failed: merge_failed_in_order(&sorted_ids, preflight_failed, Vec::new()),
        }));
    }

    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let bank_account_id = body.bank_account_id;
    let acteur = current_user.acteur();
    let company_id = current_user.company_id;

    let lock_result = with_account_lock_past_commit(
        &mut conn,
        company_id,
        bank_account_id,
        LOCK_TIMEOUT_SECS,
        async move |tx_inner| {
            reject_batch(tx_inner, company_id, bank_account_id, acteur, &ids).await
        },
    )
    .await;

    match lock_result {
        Ok(response) => Ok(Json(RejectResponse {
            rejected: response.rejected,
            failed: merge_failed_in_order(&sorted_ids, preflight_failed, response.failed),
        })),
        Err(ReconciliationError::AccountLocked {
            bank_account_id,
            timeout_secs,
        }) => Err(AppError::ReconciliationAccountLocked {
            bank_account_id,
            timeout_secs,
        }),
        Err(ReconciliationError::LockReleaseFailed {
            bank_account_id, ..
        }) => {
            // Inatteignable, comme à l'acceptation : le verrou est rendu après la
            // fin de la transaction.
            Err(AppError::ReconciliationLockReleaseFailed { bank_account_id })
        }
        Err(ReconciliationError::Database(e)) => Err(AppError::Database(DbError::Sqlx(e))),
        // Story 8-5a-base T2.3 — branches exhaustives sur les nouveaux
        // variants `Db(DbError)` + `FiscalYearClosed { entry_date }`.
        // Unreachable en pratique pour `reject_batch` (qui n'émet PAS
        // ces variants — pattern `.map_err` manuel conservé) mais
        // requises pour l'exhaustivité du match.
        Err(ReconciliationError::Db(db_err)) => Err(AppError::Database(db_err)),
        Err(ReconciliationError::FiscalYearClosed { entry_date }) => {
            Err(AppError::ReconciliationFiscalYearClosed { entry_date })
        }
        // Story 8-5a-bis — branche exhaustive uniquement (reject_batch
        // n'émet pas SplitImbalance). Unreachable en pratique.
        Err(ReconciliationError::TransactionAborted { source }) => {
            Err(transaction_aborted_outside_accept(&source))
        }
        Err(ReconciliationError::SplitImbalance {
            expected,
            actual,
            difference,
        }) => Err(AppError::ReconciliationSplitImbalance {
            expected,
            actual,
            difference,
        }),
        // Story 8-5b — branche exhaustive (reject_batch ne touche pas
        // aux rules). Unreachable en pratique.
        Err(
            ReconciliationError::RuleNotFound { .. }
            | ReconciliationError::RuleNoLongerMatches { .. }
            | ReconciliationError::RuleMismatch { .. }
            | ReconciliationError::RuleDuplicate { .. },
        ) => {
            tracing::error!("Story 8-5b Rule variant propagated to reject_batch — defensive 500");
            Err(AppError::Internal(
                "internal: unexpected Rule variant in reject_batch".into(),
            ))
        }
    }
}

/// Rejette, sous le verrou du compte, les identifiants **éligibles** au
/// pré-vol (triés par identifiant croissant, Story 27-1 AC4-bis).
///
/// **Story 27-4 (AC4)** : l'`UPDATE` ne touche la ligne que si elle est
/// encore du compte, `pending`, sans lien et non rejetée. S'il ne touche
/// rien, la ligne est **relue par une lecture verrouillante**
/// ([`reconciliation_repo::find_by_id_for_account_for_update`] — lecture
/// courante, jamais la vue cohérente du lot, qui pourrait dater d'avant une
/// suppression) et **reclassée** par `classify_batch_transaction`. Une
/// relecture éligible n'est pas atteignable (l'`UPDATE` à 0 ligne et la
/// relecture lisent la même version validée sous le même verrou) : repli
/// défensif tracé, `race_during_update`.
async fn reject_batch(
    tx_outer: &mut sqlx::Transaction<'_, sqlx::MySql>,
    company_id: i64,
    bank_account_id: i64,
    acteur: Acteur,
    ids: &[i64],
) -> Result<RejectResponse, ReconciliationError> {
    let mut rejected: Vec<RejectedProposal> = Vec::new();
    let mut failed: Vec<FailedProposal> = Vec::new();

    for &id in ids {
        // MP4-5 Pass 4 — rows_affected check. Story 27-4 (AC4) : gardes
        // `bank_account_id` (une restauration concurrente réinsère les mêmes
        // identifiants, C-27-4-27), `matched_entry_id IS NULL` (« rapprochée »
        // au sens d'`is_reconciled`, C-27-4-30) et `auto_match_rejected_at IS
        // NULL` (un rejet concurrent ne ré-horodate pas la ligne, C-27-4-16).
        let result = sqlx::query(
            "UPDATE bank_transactions \
             SET auto_match_rejected_at = NOW(3), updated_at = NOW(3), version = version + 1 \
             WHERE id = ? AND company_id = ? AND bank_account_id = ? AND status = 'pending' \
               AND matched_entry_id IS NULL AND auto_match_rejected_at IS NULL",
        )
        .bind(id)
        .bind(company_id)
        .bind(bank_account_id)
        .execute(&mut **tx_outer)
        .await?;

        if result.rows_affected() != 1 {
            let current = reconciliation_repo::find_by_id_for_account_for_update(
                &mut **tx_outer,
                company_id,
                bank_account_id,
                id,
            )
            .await
            .map_err(ReconciliationError::Db)?;
            match classify_batch_transaction(id, current.as_ref()) {
                Some(refusal) => failed.push(refusal),
                None => {
                    tracing::warn!(
                        bank_transaction_id = id,
                        "reconciliation reject: UPDATE touched no row but the locking re-read \
                         finds the transaction eligible — defensive refusal"
                    );
                    failed.push(FailedProposal {
                        bank_transaction_id: id,
                        error_code: "RECONCILIATION_ALREADY_RECONCILED".to_string(),
                        details: Some(serde_json::json!({ "reason": "race_during_update" })),
                    });
                }
            }
            continue;
        }

        // M4 Pass 1 — récupérer `auto_match_rejected_at` depuis la DB
        // (NOW(3) appliqué côté serveur) au lieu de `chrono::Utc::now()`
        // côté app : évite le clock skew entre l'horloge applicative et
        // celle de MariaDB. SELECT séparé après UPDATE car MariaDB
        // RETURNING n'est pas systématiquement supporté sur le sub-set
        // de versions ciblé (10.5+ requis pour RETURNING avec UPDATE).
        //
        // P3-C1 Pass 3 — `auto_match_rejected_at` colonne `DATETIME(3)`
        // (sans TZ DB-side, cf. migration `20260507100001_reconciliation_8_4.sql:15`)
        // — sqlx-mysql décode en `NaiveDateTime`. Le type `DateTime<Utc>`
        // est réservé aux colonnes `TIMESTAMP`. La sérialisation JSON
        // applique `.and_utc()` car MariaDB stocke en UTC (convention
        // projet) — `.and_utc()` ré-attache juste le marqueur Utc à la
        // valeur naïve, pas de conversion timezone applicative.
        let rejected_at_naive: chrono::NaiveDateTime = sqlx::query_scalar(
            "SELECT auto_match_rejected_at FROM bank_transactions \
             WHERE id = ? AND company_id = ?",
        )
        .bind(id)
        .bind(company_id)
        .fetch_one(&mut **tx_outer)
        .await?;

        rejected.push(RejectedProposal {
            bank_transaction_id: id,
            rejected_at: rejected_at_naive.and_utc(),
        });
    }

    // Audit log unique pour le batch (HP3-2 Pass 3 — entity_id = plus petit
    // identifiant rejeté, le lot étant trié — Story 27-1, AC4-bis).
    if !rejected.is_empty() {
        let success_ids: Vec<i64> = rejected.iter().map(|r| r.bank_transaction_id).collect();
        let details = serde_json::json!({
            "bank_transaction_ids": success_ids,
            "count": success_ids.len(),
        });
        audit_log::insert_in_tx(
            tx_outer,
            NewAuditLogEntry::par(
                acteur,
                "reconciliation.rejected",
                "bank_transaction",
                rejected[0].bank_transaction_id,
                Some(details),
            ),
        )
        .await
        // C3 Pass 1 — toute `DbError` non-Sqlx (e.g. `NotFound`,
        // `OptimisticLockConflict`, `UniqueConstraintViolation`) est
        // wrapped dans `sqlx::Error::Protocol` pour préserver la
        // sémantique `Database` côté handler (mappée 500). Le fake
        // `AccountLocked{0,0}` précédent était mappé 409 par erreur,
        // induisant un retry-after côté client sans cause valide.
        .map_err(|e| match e {
            DbError::Sqlx(sqlx_err) => ReconciliationError::Database(sqlx_err),
            other => ReconciliationError::Database(sqlx::Error::Protocol(format!(
                "audit_log insert_in_tx failed (non-Sqlx DbError): {other:?}"
            ))),
        })?;
    }

    Ok(RejectResponse { rejected, failed })
}

// ============================================================
// Story 8-5a-base — POST /reconciliation/manual (FR45)
// ============================================================

/// Cap maximum pour le field `description` du body POST /manual
/// (8-5a-base). Distinct de `MAX_DESCRIPTION_LEN = 500` de
/// `routes/journal_entries.rs` — business rule modal manual
/// (libellé court UX, F4 Pass 4 Sonnet).
const MAX_MANUAL_DESCRIPTION_LEN: usize = 200;

/// Libellé d'une écriture manuelle dont ni la saisie ni la transaction du
/// relevé ne fournissent de texte (110-6, #935). Donnée de la société, comme
/// les libellés « Règle '…' » et « Encaissement facture … » : non traduit.
const DEFAULT_MANUAL_DESCRIPTION: &str = "Rapprochement manuel";

/// La description saisie, **normalisée** : blancs de tête et de fin retirés,
/// `None` si rien ne reste (champ omis, `null`, vide ou fait de blancs).
/// Règle unique, appelée au pré-vol (plafond) et dans la tentative (libellé).
fn description_saisie(body: &ManualMatchBody) -> Option<&str> {
    body.description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
}

/// Libellé par défaut d'une écriture manuelle sans description : le texte de
/// la transaction du relevé (`details`), borné comme le libellé d'une écriture
/// de prestataire (`stripe::entry_label`), à défaut « Rapprochement manuel ».
fn libelle_par_defaut(details: &str) -> String {
    let texte = details.trim();
    if texte.is_empty() {
        return DEFAULT_MANUAL_DESCRIPTION.to_string();
    }
    // `trim_end` : une coupe qui tombe sur un blanc ne laisse pas de blanc final.
    kesh_reconciliation::stripe::bounded_label(
        texte,
        kesh_reconciliation::provider_review::ENTRY_DESCRIPTION_MAX_CHARS,
    )
    .trim_end()
    .to_string()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualMatchBody {
    pub bank_account_id: i64,
    pub bank_transaction_id: i64,
    pub counterparty_account_id: i64,
    pub description: Option<String>,
    pub value_date: Option<NaiveDate>,
    /// Projet analytique document-level (Story 19-5) — optionnel. Recopié sur
    /// les 2 lignes de l'écriture. Validé handler-side avant `create_in_tx`.
    #[serde(default)]
    pub project_id: Option<i64>,
    /// #2370 (D2) — les écritures semblables que l'utilisateur a vues
    /// (`alreadyBooked.journalEntryIds`, ou `details.journalEntryIds` du refus).
    #[serde(default)]
    pub acknowledged_entry_ids: Option<Vec<i64>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualMatchResponse {
    pub bank_transaction_id: i64,
    pub journal_entry_id: i64,
}

/// Handler `POST /api/v1/reconciliation/manual` (Story 8-5a-base FR45).
///
/// Crée à la volée une `journal_entry` à 2 lignes (banque + contrepartie)
/// pour réconcilier une `bank_transaction` `pending` sans facture
/// pré-existante. Le compte ledger banque est résolu **serveur-side**
/// via `bank_account.journal_account_id` (foundation 8-5a-zero) — pas
/// de body field `bankLedgerAccountId`.
///
/// Lève L19/L20 héritées 8-4 (matching journal_entries non-invoice +
/// création écriture sans facture). L23 partiellement levée (manual
/// reset `auto_match_rejected_at = NULL`).
///
/// Sub-router `comptable_routes` → RBAC Comptable+ enforcé.
///
/// **Ordre de validation** (cf. spec §validation-handler-side) :
/// 1. `bankAccountId` ownership multi-tenant → 404 BANK_ACCOUNT_NOT_FOUND.
///    1bis. compte clos → 409 BANK_ACCOUNT_CLOSED (Story 28-4a), puis compte de
///    prestataire → 409 BANK_ACCOUNT_IS_PROVIDER (Story 74-1, #1468 ; rejugé
///    sous verrou dans [`post_manual_once`]).
/// 2. `bank_account.journal_account_id` configuré → 412 BANK_ACCOUNT_NOT_CONFIGURED.
///    2bis. compte de banque actif → 412 BANK_ACCOUNT_NOT_CONFIGURED.
///    2ter. `counterpartyAccountId` = compte de banque → 400 VALIDATION_ERROR
///    (Story 15-6d, #524) — même refus et même place que `post_split` et que
///    le lot (`accept_one_split`, `accept_one_rule`) : cf. [`is_bank_ledger`].
/// 3. `counterpartyAccountId` ownership + active → 404 ACCOUNT_NOT_FOUND.
///    3bis. compte de contrepartie non imputable → 400 ACCOUNT_NOT_POSTABLE
///    (Story 15-5b, #427) — après le 404, prioritaire (anti-énumération).
/// 4. `find_strictly_pending_by_id_for_account` → 404 RECONCILIATION_TRANSACTION_NOT_PENDING.
///    4bis. `tx.amount != 0` → 400 VALIDATION_ERROR (zero_amount_transaction, F7''' Pass 3).
/// 5. (inside lock 5-9) : re-fetch tx (TOCTOU), puis versement de prestataire
///    déjà comptabilisé → 409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER (Story
///    74-2), puis écriture semblable non nommée par `acknowledgedEntryIds` → 409
///    RECONCILIATION_POSSIBLY_ALREADY_BOOKED (#2370), puis fiscal_year +
///    create_in_tx + UPDATE bank_transactions optimistic lock + audit log.
///
/// `acknowledgedEntryIds` hors bornes ([`preflight_acknowledged`]) : 400
/// VALIDATION_ERROR, avec les contrôles de surface du corps, avant l'étape 1.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe
/// [`crate::retry::retry_app_on_deadlock`], opération `reconciliation::manual` ;
/// la transaction vit dans [`post_manual_once`].
pub async fn post_manual(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(body): Json<ManualMatchBody>,
) -> Result<Json<ManualMatchResponse>, AppError> {
    // Step 0 — validation body de surface.
    borner_opt(body.value_date, "valueDate")?;
    if body.bank_account_id <= 0 {
        return Err(AppError::Validation(
            "bankAccountId doit être strictement positif".into(),
        ));
    }
    if body.bank_transaction_id <= 0 {
        return Err(AppError::Validation(
            "bankTransactionId doit être strictement positif".into(),
        ));
    }
    if body.counterparty_account_id <= 0 {
        return Err(AppError::Validation(
            "counterpartyAccountId doit être strictement positif".into(),
        ));
    }
    if let Some(d) = description_saisie(&body)
        && d.chars().count() > MAX_MANUAL_DESCRIPTION_LEN
    {
        return Err(AppError::Validation(format!(
            "description trop longue (max {MAX_MANUAL_DESCRIPTION_LEN} caractères)"
        )));
    }
    preflight_acknowledged(body.acknowledged_entry_ids.as_deref())?;

    // Step 1 — bank_account ownership pré-flight (KF-002 multi-tenant)
    // + archived guard (Story v014-1, FINDING-6 Pass 3 Opus).
    // F1''' Pass 3 Opus : `AppError::BankAccountNotFound` est unit-struct
    // (pas `{ bank_account_id }`) — code HTTP réel
    // `BANK_IMPORT_BANK_ACCOUNT_NOT_FOUND` v0.1, dette héritée 8-1b.
    let bank_account = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;
    if bank_account.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, R3) — compte clos : `409 BANK_ACCOUNT_CLOSED`.
    if bank_account.is_closed() {
        return Err(AppError::BankAccountClosed {
            bank_account_id: bank_account.id,
        });
    }
    // Story 74-1 (#1468, D7) — compte de prestataire : `409
    // BANK_ACCOUNT_IS_PROVIDER`, après « archivé » et « clos » ; rejugé sous
    // verrou dans la tentative (`post_manual_once`).
    super::bank_imports::refuse_provider_account(&bank_account)?;

    // Step 2 — bank_account.journal_account_id configuré (foundation 8-5a-zero).
    // → 412 BANK_ACCOUNT_NOT_CONFIGURED si NULL.
    let bank_ledger_account_id =
        bank_account
            .journal_account_id
            .ok_or(AppError::BankAccountNotConfigured {
                bank_account_id: body.bank_account_id,
            })?;

    // Step 2 bis — P-H5 Pass 1 code review : vérifier que le compte ledger
    // banque résolu est ACTIF. Race fenêtre : un Admin peut archiver le
    // compte 1020 entre le PATCH /bank-accounts/{id} (8-5a-zero) et
    // l'appel manual. Sans ce check, `journal_entries::create_in_tx`
    // step 7 retourne 400 INACTIVE_OR_INVALID_ACCOUNTS (générique). On
    // remonte 412 BANK_ACCOUNT_NOT_CONFIGURED qui pointe vers la racine
    // (le compte lié n'est plus exploitable, reconfigurer dans
    // /bank-accounts) — UX cohérente avec step 2.
    let bank_ledger_account = accounts_repo::find_by_id_in_company(
        &state.pool,
        bank_ledger_account_id,
        current_user.company_id,
    )
    .await?;
    match bank_ledger_account {
        Some(a) if a.active => {}
        _ => {
            return Err(AppError::BankAccountNotConfigured {
                bank_account_id: body.bank_account_id,
            });
        }
    }

    // Step 2 ter — Story 15-6d (AC1, #524) : la contrepartie ne peut pas être
    // le compte de la banque (l'écriture `D banque / C banque` serait nulle).
    // Même refus et même place que le flux ventilé (`post_split`, choix
    // C-15-6-23) : après le contrôle du compte de banque actif, avant le 404 et
    // `ACCOUNT_NOT_POSTABLE` de la contrepartie, et avant l'état de la
    // transaction (le défaut de la requête prime).
    if is_bank_ledger(body.counterparty_account_id, bank_ledger_account_id) {
        return Err(counterparty_is_bank_ledger_error("counterpartyAccountId"));
    }

    // Step 3 — counterpartyAccountId ownership + active check.
    // anti-énumération KF-002 : 404 même si cross-tenant ou archivé.
    let counterparty = accounts_repo::find_by_id_in_company(
        &state.pool,
        body.counterparty_account_id,
        current_user.company_id,
    )
    .await?;
    let counterparty = match counterparty {
        Some(a) if a.active => a,
        _ => {
            return Err(AppError::AccountNotFound {
                account_id: body.counterparty_account_id,
                missing_account_ids: None,
            });
        }
    };
    // Step 3 bis — Story 15-5b (AC1, #427) : un compte de contrepartie **non
    // imputable** (regroupement, résultat, clôture) est refusé en 400
    // `ACCOUNT_NOT_POSTABLE`, après le 404 ci-dessus (prioritaire) et avant
    // toute écriture. Le compte bancaire, compte de configuration, n'est pas
    // concerné (D-A0) : `create_in_tx` reçoit toujours `enforce_postable =
    // false`, la garde porte sur le seul compte venu du client.
    if !counterparty.postable {
        return Err(AppError::Database(DbError::accounts_not_postable([
            kesh_db::errors::NonPostableAccount {
                account_id: counterparty.id,
                account_number: counterparty.number.clone(),
            },
        ])));
    }

    // Step 4 — find_strictly_pending : 404 si introuvable / cross-tenant /
    // cross-account / déjà reconciled (4 cas en un seul code).
    let bank_transaction = reconciliation_repo::find_strictly_pending_by_id_for_account(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
        body.bank_transaction_id,
    )
    .await?
    .ok_or(AppError::ReconciliationTransactionNotPending {
        bank_transaction_id: body.bank_transaction_id,
    })?;

    // Step 4bis — F7''' Pass 3 Opus : pré-validation `tx.amount != 0`.
    // Évite que `build_journal_entry_for_counterparty` produise 2 lignes
    // 0/0 sémantiquement vides (cf. L48). Marqueur "zero_amount_transaction"
    // dans `error.message` (F5'''' Pass 6 — shape réelle `AppError::Validation`).
    if bank_transaction.amount.is_zero() {
        return Err(AppError::Validation("zero_amount_transaction".to_string()));
    }

    // Revue P1 de la 15-5e2 (L-1/B-2) : ce que l'audit écrit
    // (`was_previously_rejected`, montant) n'est plus capturé ici mais relu
    // DANS la tentative, sur la transaction bancaire re-lue à l'étape 5 — une
    // valeur lue avant la première tentative pouvait être périmée à la
    // suivante. `bank_transaction` ne sert qu'aux pré-contrôles.
    drop(bank_transaction);

    // `counterparty` (Account complet) consommé jusque ici par les checks
    // step 3 (active=true). Drop explicite pour signaler la fin d'usage.
    drop(counterparty);

    // Step 5+ — tout le reste dans UNE tentative (`post_manual_once`), que
    // l'enveloppe `AppError` rejoue en entier sur interblocage (Story 15-5e2) :
    // transaction neuve, verrous des comptes repris. Les contrôles 0 à 4bis
    // ci-dessus lisent hors transaction et restent hors de la fermeture ; ceux
    // qui lisent ce que la transaction verrouille (re-fetch, exercice, projet)
    // sont dans la tentative, dans leur ordre.
    crate::retry::retry_app_on_deadlock("reconciliation::manual", || {
        post_manual_once(&state.pool, &body, &current_user, bank_ledger_account_id)
    })
    .await
    .map(Json)
}

/// Une tentative de `POST /reconciliation/manual` (Story 15-5e2) : transaction
/// neuve, verrous nommés du compte bancaire et de ceux de la contrepartie
/// ([`with_counterparty_locks`]), étapes 5 à 9 (re-fetch de la
/// transaction bancaire, exercice, projet, écriture, `UPDATE`, audit), commit.
///
/// ⛔ Un 1213 levé sous le verrou nommé remonte en
/// `ReconciliationError::Db(DbError::Sqlx(_))`, rendu par le `match` en
/// `AppError::Database(DbError::Sqlx(_))` **après** `rollback` — `with_counterparty_locks`
/// a déjà relâché les verrous nommés — : c'est la forme que reconnaît le prédicat
/// de [`crate::retry::retry_app_on_deadlock`]. Le corps est reçu **par
/// référence** ; ce que la tentative consomme (le libellé) est cloné en elle,
/// et ce que l'audit écrit (`was_previously_rejected`, montant) est lu sur la
/// transaction bancaire re-lue à l'étape 5, jamais avant la tentative.
async fn post_manual_once(
    pool: &sqlx::MySqlPool,
    body: &ManualMatchBody,
    current_user: &CurrentUser,
    bank_ledger_account_id: i64,
) -> Result<ManualMatchResponse, AppError> {
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let bank_account_id = body.bank_account_id;
    let bank_transaction_id = body.bank_transaction_id;
    let counterparty_account_id = body.counterparty_account_id;
    let acteur = current_user.acteur();
    let company_id = current_user.company_id;

    // Étapes 5 à 9 dans `with_counterparty_locks` (atomicité §validation-handler-side
    // step 9 : l'audit ne sort PAS de la closure — F2'''' Pass 6 Opus).
    let lock_result: Result<i64, ReconciliationError> = with_counterparty_locks(
        &mut conn,
        company_id,
        bank_account_id,
        vec![counterparty_account_id],
        async move |tx_inner| {
            // Step 5 — re-fetch tx INSIDE le lock (TOCTOU defense
            // pattern 8-4 — un autre flow concurrent peut avoir mis à
            // jour la tx entre le pré-flight step 4 et l'acquisition
            // du lock).
            let tx = reconciliation_repo::find_strictly_pending_by_id_for_account(
                &mut **tx_inner,
                company_id,
                bank_account_id,
                bank_transaction_id,
            )
            .await?
            .ok_or_else(|| {
                // Race avec un autre flow : la tx a été reconciled
                // entre step 4 et step 5. On émet un DbError typé
                // wrappé en variant `Db` pour préserver la fidélité
                // jusqu'au mapping HTTP. `OptimisticLockConflict`
                // (mappé 409) reflète bien la sémantique de race.
                ReconciliationError::Db(DbError::OptimisticLockConflict)
            })?;
            let bank_tx_version_pre = tx.version;
            let booking_date = tx.booking_date;
            let entry_date = body.value_date.or(tx.value_date).unwrap_or(booking_date);
            // Libellé écrit (110-6, #935) : la saisie normalisée, à défaut le
            // texte de la transaction relue. **Une seule variable** : elle va
            // à l'écriture (étape 7) et à l'audit (étape 9).
            let description = description_saisie(body)
                .map(str::to_string)
                .unwrap_or_else(|| libelle_par_defaut(&tx.details));
            // Valeurs de l'audit (étape 9), lues dans la tentative (revue P1
            // de la 15-5e2, L-1/B-2).
            let was_previously_rejected = tx.auto_match_rejected_at.is_some();
            let bank_transaction_amount = tx.amount;

            // Story 74-2 (#1596, D3) — la réception d'un versement de
            // prestataire déjà comptabilisée n'est pas écrite une seconde fois :
            // `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`, sous le verrou du
            // compte, après la relecture, avant toute écriture.
            kesh_db::repositories::reconciliation_link::refuse_if_posted_by_provider(
                tx_inner,
                company_id,
                bank_ledger_account_id,
                &tx,
            )
            .await?;
            // #2370 (D3) — une écriture semblable que la demande ne nomme pas :
            // `409 RECONCILIATION_POSSIBLY_ALREADY_BOOKED`, qui se confirme.
            kesh_db::repositories::reconciliation_link::refuse_if_possibly_booked(
                tx_inner,
                company_id,
                bank_ledger_account_id,
                &tx,
                body.acknowledged_entry_ids.as_deref().unwrap_or_default(),
                link_amount_tolerance(),
            )
            .await?;

            // Step 6 — find_open_covering_date avec FOR UPDATE row lock
            // intra-tx (advisory lock orthogonal). Si None (NoFiscalYear
            // OR Closed unifiés v0.1, cf. L46), traduire en
            // `ReconciliationError::FiscalYearClosed { entry_date }` —
            // F3''' Pass 3 Opus : sans cette traduction, le `Ok(None)`
            // ne propagerait pas en erreur.
            let fiscal_year =
                fiscal_years::find_open_covering_date(tx_inner, company_id, entry_date)
                    .await
                    .map_err(ReconciliationError::Db)?
                    .ok_or(ReconciliationError::FiscalYearClosed { entry_date })?;

            // Step 6bis (Story 19-5) — valide le projet analytique document-level
            // AVANT create_in_tx (le repo ne valide pas `new.project_id`, 19-2
            // DC2). Projet inconnu → 404, archivé → 409 (mapping DbError).
            // ⚠️ Ordre des verrous : l'exercice est DÉJÀ verrouillé (étape 6) ;
            // `validate_taggable_in_tx` prend ensuite la sentinelle `companies`
            // puis les projets — l'ordre INVERSE de `journal_entries::create`
            // (étape 0 puis étape 1) et de `create_opening_entry`. Un cycle peut
            // donc se former ; la route est rejouée (enveloppe `AppError`, Story
            // 15-5e2), et l'ordre ne fait qu'en réduire la fréquence (Pattern 5,
            // « Global Lock Order »).
            if let Some(pid) = body.project_id {
                projects::validate_taggable_in_tx(tx_inner, company_id, &[pid])
                    .await
                    .map_err(ReconciliationError::Db)?;
            }

            // Step 7 — build_journal_entry_for_counterparty (helper
            // 8-5a-base T2) puis create_in_tx atomique.
            let new_je = build_journal_entry_for_counterparty(
                &tx,
                bank_ledger_account_id,
                counterparty_account_id,
                description.clone(),
                entry_date,
                body.project_id,
            );
            let je =
                // Flux automatique (réconciliation) : garde postabilité off (14-3b, D-A0).
                journal_entries::create_in_tx(
                    tx_inner,
                    fiscal_year.id,
                    // Story 35-8a2 (#431) : l'écriture porte la clé du rapprochement.
                    acteur,
                    new_je,
                    false,
                )
                .await?;
            let journal_entry_id = je.entry.id;

            // Step 8 — UPDATE bank_transactions optimistic lock + status
            // guard + multi-tenant defense (F3'''' Pass 6 Opus complète
            // cohérent pattern 8-4 ligne 691).
            let update_result = sqlx::query(
                "UPDATE bank_transactions \
                 SET status = 'reconciled', matched_entry_id = ?, \
                     auto_match_rejected_at = NULL, updated_at = NOW(3), \
                     version = version + 1 \
                 WHERE id = ? AND company_id = ? AND status = 'pending' \
                   AND version = ?",
            )
            .bind(journal_entry_id)
            .bind(bank_transaction_id)
            .bind(company_id)
            .bind(bank_tx_version_pre)
            .execute(&mut **tx_inner)
            .await
            // P-M5 Pass 1 code review : cohérence avec le reste de la
            // closure qui wrap les erreurs sqlx via `Db(DbError::Sqlx(_))`
            // (variant `From<DbError>` pour `?`). Si step 8 est extrait en
            // helper kesh-db retournant `DbError`, le `?` continuera à
            // fonctionner. Le variant `Database(sqlx::Error)` reste pour
            // compat 8-4 mais n'est plus émis par 8-5a-base.
            .map_err(|e| ReconciliationError::Db(DbError::Sqlx(e)))?;

            if update_result.rows_affected() != 1 {
                // Race version OR status `pending → reconciled` par
                // un autre flow concurrent. Mapper en
                // `OptimisticLockConflict` → 409.
                return Err(ReconciliationError::Db(DbError::OptimisticLockConflict));
            }

            // Story 74-1 (#1468, D1) — rejugement du compte sous verrou partagé,
            // dernière acquisition de verrou (après l'`UPDATE`, avant l'audit) :
            // un compte converti en compte de prestataire depuis le pré-vol
            // (#1476) rend `409 BANK_ACCOUNT_IS_PROVIDER`, tout est défait.
            bank_accounts::recheck_not_provider_locked_in_tx(tx_inner, company_id, bank_account_id)
                .await?;

            // Step 9 — audit log `reconciliation.manual_matched` snake_case
            // top-level (Q4a action distincte cohérent F4'' Pass 3).
            let details = serde_json::json!({
                "bank_transaction_id": bank_transaction_id,
                "counterparty_account_id": counterparty_account_id,
                "journal_entry_id": journal_entry_id,
                "amount": bank_transaction_amount.to_string(),
                "description": description,
                "value_date": entry_date.to_string(),
                "was_previously_rejected": was_previously_rejected,
            });
            audit_log::insert_in_tx(
                tx_inner,
                NewAuditLogEntry::par(
                    acteur,
                    "reconciliation.manual_matched",
                    "bank_transaction",
                    bank_transaction_id,
                    Some(details),
                ),
            )
            .await?;

            Ok(journal_entry_id)
        },
    )
    .await;

    // F1'''' Pass 6 Opus — match exhaustif, factorisé avec `post_split_once`
    // (revue P1 de la 15-5e2, B-3) dans [`conclude_locked_attempt`].
    let journal_entry_id = conclude_locked_attempt(lock_result, "post_manual")?;
    Ok(ManualMatchResponse {
        bank_transaction_id,
        journal_entry_id,
    })
}

// ============================================================
// Story 8-5a-bis — POST /reconciliation/split (FR48)
// ============================================================

/// Bornes split (§split-flow Min/max splits) :
/// - `< 2` → 400 Validation (utiliser /manual pour 1 ligne).
/// - `> 50` → 400 Validation (cap raisonnable v0.1).
const MIN_SPLIT_LINES: usize = 2;
const MAX_SPLIT_LINES: usize = 50;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitLineInput {
    pub counterparty_account_id: i64,
    pub amount: Decimal,
    pub description: String,
    /// Projet analytique de cette ligne de ventilation (Story 19-5) —
    /// optionnel. Validé per-ligne par `create_in_tx`.
    #[serde(default)]
    pub project_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitBody {
    pub bank_account_id: i64,
    pub bank_transaction_id: i64,
    pub splits: Vec<SplitLineInput>,
    pub value_date: Option<NaiveDate>,
    /// #2370 (D2) — comme [`ManualMatchBody::acknowledged_entry_ids`].
    #[serde(default)]
    pub acknowledged_entry_ids: Option<Vec<i64>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitResponse {
    pub bank_transaction_id: i64,
    pub journal_entry_id: i64,
}

/// Handler `POST /api/v1/reconciliation/split` (Story 8-5a-bis FR48).
///
/// Éclate une `bank_transaction` `pending` agrégée en N+1 lignes de
/// `journal_entry` (1 ligne banque agrégée + N lignes contreparties).
/// Le compte ledger banque est résolu **serveur-side** via
/// `bank_account.journal_account_id` (foundation 8-5a-zero) — pas de
/// body field `bankLedgerAccountId`.
///
/// Sub-router `comptable_routes` → RBAC Comptable+ enforcé.
///
/// **Ordre de validation** (cf. spec §validation-handler-side-split) :
/// step 1 `splits.len()` ∈ [2, 50] → 400 Validation ;
/// step 1bis `splits[i].description` ≤ 200 chars (M4''') → 400 Validation ;
/// step 2 `splits[i].amount > 0` strict (C1''') → 400 Validation ;
/// step 3 `bankAccountId` ownership multi-tenant → 404 BANK_ACCOUNT_NOT_FOUND ;
/// step 3bis compte clos → 409 BANK_ACCOUNT_CLOSED (Story 28-4a), puis compte
///   de prestataire → 409 BANK_ACCOUNT_IS_PROVIDER (Story 74-1, #1468 ; rejugé
///   sous verrou dans [`post_split_once`]) ;
/// step 4 `bank_account.journal_account_id` configuré → 412 BANK_ACCOUNT_NOT_CONFIGURED ;
/// step 4bis compte de banque actif → 412 BANK_ACCOUNT_NOT_CONFIGURED ;
/// garde « contrepartie = compte de banque » → 400 VALIDATION_ERROR (même refus
///   que `post_manual`, Story 15-6d — cf. [`is_bank_ledger`]) ;
/// step 5 batch ownership/active des `counterpartyAccountId` → 404 ACCOUNT_NOT_FOUND ;
/// step 5bis comptes de contrepartie non imputables → 400 ACCOUNT_NOT_POSTABLE,
///   tous nommés (Story 15-5b, #427) — après le 404, prioritaire ;
/// step 6 `find_strictly_pending_by_id_for_account` → 404 RECONCILIATION_TRANSACTION_NOT_PENDING ;
/// step 6bis `tx.amount != 0` (M2''') → 400 VALIDATION_ERROR ;
/// step 7 `validate_split_balance` → 400 RECONCILIATION_SPLIT_IMBALANCE ;
/// steps 8-13 inside lock : re-fetch tx ; versement de prestataire déjà
///   comptabilisé → 409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER (Story 74-2) ;
///   écriture semblable non nommée par `acknowledgedEntryIds` → 409
///   RECONCILIATION_POSSIBLY_ALREADY_BOOKED (#2370) ; fiscal_year + create_in_tx
///   + UPDATE optimistic + audit.
///
/// `acknowledgedEntryIds` hors bornes ([`preflight_acknowledged`]) : 400
/// VALIDATION_ERROR, avec les contrôles de surface du corps, avant l'étape 1.
///
/// ⚠️ **Rejouée sur interblocage** (Story 15-5e2) par l'enveloppe
/// [`crate::retry::retry_app_on_deadlock`], opération `reconciliation::split` ;
/// la transaction vit dans [`post_split_once`].
pub async fn post_split(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    Json(body): Json<SplitBody>,
) -> Result<Json<SplitResponse>, AppError> {
    // Step 0 — validation surface body.
    borner_opt(body.value_date, "valueDate")?;
    if body.bank_account_id <= 0 {
        return Err(AppError::Validation(
            "bankAccountId doit être strictement positif".into(),
        ));
    }
    if body.bank_transaction_id <= 0 {
        return Err(AppError::Validation(
            "bankTransactionId doit être strictement positif".into(),
        ));
    }
    preflight_acknowledged(body.acknowledged_entry_ids.as_deref())?;

    // Step 1 — splits.len() ∈ [2, 50].
    if body.splits.len() < MIN_SPLIT_LINES {
        return Err(AppError::Validation(format!(
            "splits doit contenir au moins {MIN_SPLIT_LINES} lignes — utilisez /manual pour 1 ligne"
        )));
    }
    if body.splits.len() > MAX_SPLIT_LINES {
        return Err(AppError::Validation(format!(
            "splits ne peut pas dépasser {MAX_SPLIT_LINES} lignes"
        )));
    }

    // Step 1bis — longueur description ≤ 200 chars (M4''' Pass 3 Opus,
    // defense-in-depth backend — frontend cap aussi).
    for (idx, s) in body.splits.iter().enumerate() {
        if s.description.chars().count() > MAX_MANUAL_DESCRIPTION_LEN {
            return Err(AppError::Validation(format!(
                "splits[{idx}].description trop longue (max {MAX_MANUAL_DESCRIPTION_LEN} caractères)"
            )));
        }

        // Step 2 — splits[i].amount > 0 strict (C1''' Pass 3 Opus).
        // Rejet montants 0 et négatifs pour empêcher lignes JE 0/0 vides.
        if s.amount <= Decimal::ZERO {
            return Err(AppError::Validation(format!(
                "splits[{idx}].amount doit être strictement positif (> 0)"
            )));
        }
        // Code-review P1 (ECH-01 Pass 1 Sonnet) — `bank_transactions.amount`
        // est DECIMAL(18,2) (centimes CHF) ; les `journal_entry_lines.debit/credit`
        // sont DECIMAL(19,4). Sans cette validation, un split avec scale > 2
        // (ex. "3.33333") passerait `validate_split_balance` (qui compare la
        // valeur mathématique) mais échouerait à l'INSERT avec strict mode
        // MariaDB → HTTP 500 au lieu de 400. Cap à 2 décimales (centimes).
        if s.amount.scale() > 2 {
            return Err(AppError::Validation(format!(
                "splits[{idx}].amount précision invalide (max 2 décimales pour CHF)"
            )));
        }
        if s.counterparty_account_id <= 0 {
            return Err(AppError::Validation(format!(
                "splits[{idx}].counterpartyAccountId doit être strictement positif"
            )));
        }
    }

    // Step 3 — bank_account ownership pré-flight (KF-002 multi-tenant)
    // + archived guard (Story v014-1, FINDING-6 Pass 3 Opus).
    let bank_account = bank_accounts::find_by_id_for_company(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
    )
    .await?
    .ok_or(AppError::BankAccountNotFound)?;
    if bank_account.archived {
        return Err(AppError::BankAccountNotFound);
    }
    // Story 28-4a (#642, R4) — compte clos : `409 BANK_ACCOUNT_CLOSED`.
    if bank_account.is_closed() {
        return Err(AppError::BankAccountClosed {
            bank_account_id: bank_account.id,
        });
    }
    // Story 74-1 (#1468, D7) — compte de prestataire : `409
    // BANK_ACCOUNT_IS_PROVIDER`, après « archivé » et « clos » ; rejugé sous
    // verrou dans la tentative (`post_split_once`).
    super::bank_imports::refuse_provider_account(&bank_account)?;

    // Step 4 — bank_account.journal_account_id configuré (foundation 8-5a-zero).
    let bank_ledger_account_id =
        bank_account
            .journal_account_id
            .ok_or(AppError::BankAccountNotConfigured {
                bank_account_id: body.bank_account_id,
            })?;

    // Step 4bis — ledger banque actif (P-H5 Pass 1 manual pattern réutilisé).
    let bank_ledger_account = accounts_repo::find_by_id_in_company(
        &state.pool,
        bank_ledger_account_id,
        current_user.company_id,
    )
    .await?;
    match bank_ledger_account {
        Some(a) if a.active => {}
        _ => {
            return Err(AppError::BankAccountNotConfigured {
                bank_account_id: body.bank_account_id,
            });
        }
    }

    // P2 (ECH-02 Pass 1 Sonnet) — interdire counterparty == bank_ledger_account_id.
    // Sinon le JE résultant aurait des lignes débit + crédit sur le même compte
    // (self-referential balance-sheet no-op) sans signification comptable. Le
    // frontend écarte le compte de la banque par son identifiant (Story 34-3 :
    // tout compte imputable est proposé, de toute classe, sauf celui-là), donc en
    // UX normal pas de collision possible — mais un client API direct
    // pourrait bypass. Defense-in-depth backend.
    //
    // Story 15-6d (AC3) : refus et comparaison partagés avec `post_manual`
    // (même place : après la « Step 4bis », avant la « Step 5 »).
    for (idx, s) in body.splits.iter().enumerate() {
        if is_bank_ledger(s.counterparty_account_id, bank_ledger_account_id) {
            return Err(counterparty_is_bank_ledger_error(&format!(
                "splits[{idx}].counterpartyAccountId"
            )));
        }
    }

    // Step 5 — batch validation accounts via itération séquentielle (cap 50,
    // cf. §validation-handler-side-split step 5 + L3 Pass 1 source tree).
    // Collecte les IDs manquants triés et distincts pour body 404 batch.
    //
    // Story 15-5b (AC2, #427) : les comptes **non imputables** sont collectés
    // à part et refusés en un seul 400 `ACCOUNT_NOT_POSTABLE` nommant tous
    // ceux de la requête — **après** les manquants, qui restent prioritaires
    // en 404 (anti-énumération KF-002).
    let mut missing: std::collections::BTreeSet<i64> = std::collections::BTreeSet::new();
    let mut not_postable: Vec<kesh_db::errors::NonPostableAccount> = Vec::new();
    for s in &body.splits {
        match accounts_repo::find_by_id_in_company(
            &state.pool,
            s.counterparty_account_id,
            current_user.company_id,
        )
        .await?
        {
            Some(a) if a.active && a.postable => {}
            Some(a) if a.active => {
                not_postable.push(kesh_db::errors::NonPostableAccount {
                    account_id: a.id,
                    account_number: a.number,
                });
            }
            _ => {
                missing.insert(s.counterparty_account_id);
            }
        }
    }
    if !missing.is_empty() {
        let ids: Vec<i64> = missing.into_iter().collect();
        let first = ids[0];
        return Err(AppError::AccountNotFound {
            account_id: first,
            missing_account_ids: Some(ids),
        });
    }
    if !not_postable.is_empty() {
        return Err(AppError::Database(DbError::accounts_not_postable(
            not_postable,
        )));
    }

    // Step 6 — find_strictly_pending.
    let bank_transaction = reconciliation_repo::find_strictly_pending_by_id_for_account(
        &state.pool,
        current_user.company_id,
        body.bank_account_id,
        body.bank_transaction_id,
    )
    .await?
    .ok_or(AppError::ReconciliationTransactionNotPending {
        bank_transaction_id: body.bank_transaction_id,
    })?;

    // Step 6bis — pré-validation `tx.amount != 0` (M2''' Pass 3 Opus).
    if bank_transaction.amount.is_zero() {
        return Err(AppError::Validation("zero_amount_transaction".to_string()));
    }

    // Step 7 — validate_split_balance Decimal exact (F7 Pass 1 .collect::<Vec<_>>()).
    let amounts: Vec<Decimal> = body.splits.iter().map(|s| s.amount).collect();
    if let Err(imbalance) = validate_split_balance(bank_transaction.amount, &amounts) {
        return Err(AppError::ReconciliationSplitImbalance {
            expected: imbalance.expected,
            actual: imbalance.actual,
            difference: imbalance.difference,
        });
    }

    // Revue P1 de la 15-5e2 (L-1/B-2) : ce que l'audit écrit est relu DANS la
    // tentative, sur la transaction bancaire re-lue à l'étape 8. Le montant
    // d'une transaction importée ne change pas : l'équilibre contrôlé à
    // l'étape 7 sur la pré-lecture reste valable sous verrou.
    drop(bank_transaction);

    // Steps 8-13 dans UNE tentative (`post_split_once`), que l'enveloppe
    // `AppError` rejoue en entier sur interblocage (Story 15-5e2) : transaction
    // neuve, verrous des comptes repris. Les contrôles 0 à 7 ci-dessus lisent hors
    // transaction et restent hors de la fermeture.
    crate::retry::retry_app_on_deadlock("reconciliation::split", || {
        post_split_once(&state.pool, &body, &current_user, bank_ledger_account_id)
    })
    .await
    .map(Json)
}

/// Une tentative de `POST /reconciliation/split` (Story 15-5e2) : transaction
/// neuve, verrous nommés du compte bancaire et de ceux des contreparties
/// ([`with_counterparty_locks`]), étapes 8 à 13 (re-fetch, exercice,
/// écriture, `UPDATE`, audit), commit.
///
/// ⛔ Même chemin d'erreur que [`post_manual_once`] : un 1213 levé sous le
/// verrou nommé est rendu par le `match` en `AppError::Database(DbError::Sqlx(_))`
/// après `rollback`, la forme que reconnaît le prédicat de
/// [`crate::retry::retry_app_on_deadlock`]. Le corps est reçu **par
/// référence** ; ce que la tentative consomme (lignes, détails d'audit,
/// libellé) est reconstruit en elle, et `was_previously_rejected` comme le
/// montant de l'audit sont lus sur la transaction bancaire re-lue à l'étape 8.
async fn post_split_once(
    pool: &sqlx::MySqlPool,
    body: &SplitBody,
    current_user: &CurrentUser,
    bank_ledger_account_id: i64,
) -> Result<SplitResponse, AppError> {
    let splits_for_lock: Vec<SplitDetail> = body
        .splits
        .iter()
        .map(|s| SplitDetail {
            account_id: s.counterparty_account_id,
            amount: s.amount,
            description: s.description.clone(),
            // Story 19-5 — projet par ligne de ventilation (validé per-ligne
            // par create_in_tx).
            project_id: s.project_id,
        })
        .collect();
    // P5 (Pass 1 LOW merged BH-M4/ECH-07/AA-F3) — normaliser scale 2 décimales
    // pour cohérence avec total_amount + spec §audit-log-shape (`"5000.00"`).
    // `Decimal::rescale(2)` force la scale 2 dans le résultat (round_dp(2)
    // ne padd pas les zéros trailing si scale d'entrée < 2).
    let splits_for_audit: Vec<serde_json::Value> = body
        .splits
        .iter()
        .map(|s| {
            let mut amount = s.amount;
            amount.rescale(2);
            serde_json::json!({
                "counterparty_account_id": s.counterparty_account_id,
                "amount": amount.to_string(),
                "description": s.description,
            })
        })
        .collect();
    let je_description = format!(
        "Éclatement transaction agrégée ({} lignes)",
        body.splits.len()
    );

    // Steps 8-13 inside `with_counterparty_locks`.
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let bank_account_id = body.bank_account_id;
    let bank_transaction_id = body.bank_transaction_id;
    let body_value_date = body.value_date;
    let acteur = current_user.acteur();
    let company_id = current_user.company_id;

    let lock_result: Result<i64, ReconciliationError> = with_counterparty_locks(
        &mut conn,
        company_id,
        bank_account_id,
        splits_for_lock.iter().map(|s| s.account_id).collect(),
        async move |tx_inner| {
            // Step 8 — re-fetch tx INSIDE le lock (TOCTOU).
            let tx = reconciliation_repo::find_strictly_pending_by_id_for_account(
                &mut **tx_inner,
                company_id,
                bank_account_id,
                bank_transaction_id,
            )
            .await?
            .ok_or_else(|| ReconciliationError::Db(DbError::OptimisticLockConflict))?;
            let bank_tx_version_pre = tx.version;
            let booking_date = tx.booking_date;
            let entry_date = body_value_date.or(tx.value_date).unwrap_or(booking_date);
            // Valeurs de l'audit (étape 13), lues dans la tentative (revue P1
            // de la 15-5e2, L-1/B-2).
            let was_previously_rejected = tx.auto_match_rejected_at.is_some();
            let bank_transaction_amount = tx.amount;

            // Story 74-2 (#1596, D3) — même garde que l'écriture manuelle.
            kesh_db::repositories::reconciliation_link::refuse_if_posted_by_provider(
                tx_inner,
                company_id,
                bank_ledger_account_id,
                &tx,
            )
            .await?;
            // #2370 (D3) — même garde que l'écriture manuelle.
            kesh_db::repositories::reconciliation_link::refuse_if_possibly_booked(
                tx_inner,
                company_id,
                bank_ledger_account_id,
                &tx,
                body.acknowledged_entry_ids.as_deref().unwrap_or_default(),
                link_amount_tolerance(),
            )
            .await?;

            // Step 9 — find_open_covering_date.
            let fiscal_year =
                fiscal_years::find_open_covering_date(tx_inner, company_id, entry_date)
                    .await
                    .map_err(ReconciliationError::Db)?
                    .ok_or(ReconciliationError::FiscalYearClosed { entry_date })?;

            // Step 10 — build_split_journal_entry (N+1 lignes).
            let new_je = build_split_journal_entry(
                &tx,
                bank_ledger_account_id,
                &splits_for_lock,
                je_description.clone(),
                entry_date,
            );

            // Step 11 — create_in_tx atomique.
            // ⚠️ Ordre des verrous : l'exercice est DÉJÀ verrouillé (étape 9) ;
            // l'étape 0 de `create_in_tx` prend ensuite la sentinelle et les
            // projets des lignes — l'ordre INVERSE de `journal_entries::create`.
            // Un cycle peut se former ; la route est rejouée (enveloppe
            // `AppError`, Story 15-5e2), l'ordre n'en réduit que la fréquence.
            let je =
                // Flux automatique (réconciliation) : garde postabilité off (14-3b, D-A0).
                journal_entries::create_in_tx(
                    tx_inner,
                    fiscal_year.id,
                    // Story 35-8a2 (#431) : l'écriture porte la clé du rapprochement.
                    acteur,
                    new_je,
                    false,
                )
                .await?;
            let journal_entry_id = je.entry.id;

            // Step 12 — UPDATE bank_transactions optimistic lock + status guard
            // + reset auto_match_rejected_at = NULL (M3 Pass 2).
            let update_result = sqlx::query(
                "UPDATE bank_transactions \
                 SET status = 'reconciled', matched_entry_id = ?, \
                     auto_match_rejected_at = NULL, updated_at = NOW(3), \
                     version = version + 1 \
                 WHERE id = ? AND company_id = ? AND status = 'pending' \
                   AND version = ?",
            )
            .bind(journal_entry_id)
            .bind(bank_transaction_id)
            .bind(company_id)
            .bind(bank_tx_version_pre)
            .execute(&mut **tx_inner)
            .await
            .map_err(|e| ReconciliationError::Db(DbError::Sqlx(e)))?;

            if update_result.rows_affected() != 1 {
                return Err(ReconciliationError::Db(DbError::OptimisticLockConflict));
            }

            // Story 74-1 (#1468, D1) — rejugement du compte sous verrou partagé,
            // dernière acquisition de verrou (après l'`UPDATE`, avant l'audit),
            // comme `post_manual_once`.
            bank_accounts::recheck_not_provider_locked_in_tx(tx_inner, company_id, bank_account_id)
                .await?;

            // Step 13 — audit log `reconciliation.split_applied` snake_case
            // top-level (cohérent F4'' Pass 3 + Q4a action distincte).
            let details = serde_json::json!({
                "bank_transaction_id": bank_transaction_id,
                "splits": splits_for_audit,
                "total_amount": bank_transaction_amount.abs().to_string(),
                "journal_entry_id": journal_entry_id,
                "value_date": entry_date.to_string(),
                "was_previously_rejected": was_previously_rejected,
            });
            audit_log::insert_in_tx(
                tx_inner,
                NewAuditLogEntry::par(
                    acteur,
                    "reconciliation.split_applied",
                    "bank_transaction",
                    bank_transaction_id,
                    Some(details),
                ),
            )
            .await?;

            Ok(journal_entry_id)
        },
    )
    .await;

    let journal_entry_id = conclude_locked_attempt(lock_result, "post_split")?;
    Ok(SplitResponse {
        bank_transaction_id,
        journal_entry_id,
    })
}

/// Convertit l'issue d'une tentative de `post_manual`, de `post_split` (revue
/// P1 de la Story 15-5e2, B-3 : le `match` était recopié dans les deux), de
/// `post_unreject_transaction` (Story 28-5a) ou d'un rattachement en réponse ou
/// en [`AppError`]. La transaction est déjà conclue : commit si la fermeture de
/// `with_account_lock_past_commit` a réussi, annulation sinon, puis verrou
/// rendu. `flow` nomme la route dans le 500 défensif des variants `Rule*`. Pour
/// un refus de l'annulation de rejet, la fermeture n'a rien écrit : le commit
/// vaut une annulation.
///
/// ⛔ Un 1213 sort de la branche `Db` en `AppError::Database(DbError::Sqlx(_))`
/// **intact** : c'est la forme que reconnaît le prédicat de
/// [`crate::retry::retry_app_on_deadlock`]. Le `match` est exhaustif (F1''''
/// Pass 6 Opus) : le compilateur force la complétude à tout variant ajouté.
fn conclude_locked_attempt<T>(
    lock_result: Result<T, ReconciliationError>,
    flow: &'static str,
) -> Result<T, AppError> {
    match lock_result {
        Ok(value) => Ok(value),
        Err(ReconciliationError::AccountLocked {
            bank_account_id,
            timeout_secs,
        }) => Err(AppError::ReconciliationAccountLocked {
            bank_account_id,
            timeout_secs,
        }),
        Err(ReconciliationError::LockReleaseFailed {
            bank_account_id, ..
        }) => {
            // Inatteignable, comme à l'acceptation : le verrou est rendu après la
            // fin de la transaction.
            Err(AppError::ReconciliationLockReleaseFailed { bank_account_id })
        }
        Err(ReconciliationError::FiscalYearClosed { entry_date }) => {
            Err(AppError::ReconciliationFiscalYearClosed { entry_date })
        }
        Err(ReconciliationError::Db(db_err)) => Err(AppError::Database(db_err)),
        Err(ReconciliationError::Database(e)) => Err(AppError::Database(DbError::Sqlx(e))),
        // Story 8-5a-bis — ni `post_manual`, ni `post_split`, ni
        // `post_unreject_transaction` (Story 28-5a) n'ouvrent de savepoint :
        // branche exhaustive, inatteignable en pratique.
        Err(ReconciliationError::TransactionAborted { source }) => {
            Err(transaction_aborted_outside_accept(&source))
        }
        Err(ReconciliationError::SplitImbalance {
            expected,
            actual,
            difference,
        }) => Err(AppError::ReconciliationSplitImbalance {
            expected,
            actual,
            difference,
        }),
        // Story 8-5b — branche exhaustive (`post_manual`, `post_split` et
        // `post_unreject_transaction` ne touchent pas aux règles).
        // Inatteignable en pratique.
        Err(
            ReconciliationError::RuleNotFound { .. }
            | ReconciliationError::RuleNoLongerMatches { .. }
            | ReconciliationError::RuleMismatch { .. }
            | ReconciliationError::RuleDuplicate { .. },
        ) => {
            tracing::error!("Story 8-5b Rule variant propagated to {flow} — defensive 500");
            Err(AppError::Internal(format!(
                "internal: unexpected Rule variant in {flow}"
            )))
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Story 25-3-b (#418) — annuler un rapprochement
// ─────────────────────────────────────────────────────────────────────────────

/// Une transaction bancaire et ce qui décide de l'annulation de son
/// rapprochement — lus dans un seul instantané
/// ([`kesh_db::repositories::reconciliation_cancel::get_view`]).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReconciliationTransactionResponse {
    #[serde(flatten)]
    pub transaction: crate::routes::bank_imports::TransactionResponse,
    /// `invoice_settlement`, `supplier_settlement` (Story 30-1a),
    /// `grouped_settlement`, `entry` ou `vat_liability` (Story tva4b-4) ;
    /// `None` si la transaction n'est pas rapprochée.
    pub kind: Option<&'static str>,
    /// La facture **client** réglée — nulle pour un règlement fournisseur.
    pub invoice_id: Option<i64>,
    pub invoice_number: Option<String>,
    /// La facture **fournisseur** réglée, pour `supplier_settlement` seulement
    /// (Story 30-1a, AC-a5 : champs ajoutés, contrat additif).
    pub supplier_invoice_id: Option<i64>,
    /// Le numéro (celui du fournisseur, libre et nullable) de cette facture.
    pub supplier_invoice_number: Option<String>,
    /// Story 33-1b (#926) — son numéro interne, que dit la confirmation.
    pub internal_number: Option<String>,
    pub cancellable: bool,
    /// Story 34-11b (#972, AC-4b) — l'écriture est aussi rapprochée de
    /// l'**autre côté** d'un virement : l'annulation ne retirera que le lien.
    pub unlink_only: bool,
    /// Code du premier motif qui refuse l'annulation.
    pub cancel_blocked_by: Option<&'static str>,
    /// Le numéro du compte archivé (rang 4), ou la borne du verrou de période
    /// (`AAAA-MM-JJ`, motif `PERIOD_LOCKED`, Story 53-6a).
    pub cancel_blocked_label: Option<String>,
    /// L'**autre** transaction qui pointe la même écriture (rang 3).
    pub cancel_blocked_document_id: Option<i64>,
    /// Story 53-6a (#1674, D4) — la date dont la contre-passation serait datée :
    /// celle de l'écriture du rapprochement. `null` pour une transaction non
    /// rapprochée ou un retrait seul (champ additif).
    pub reversal_date: Option<chrono::NaiveDate>,
    /// Story 53-6a (D4) — l'exercice de cette écriture, où la contre-passation
    /// serait passée ; `null` comme `reversalDate`.
    pub reversal_fiscal_year_name: Option<String>,
    /// Story 43-2 (#823) — les factures d'un **règlement groupé**, par
    /// identifiant croissant, montant brut ; vide hors groupe (champ additif).
    pub grouped_invoices: Vec<super::reconciliation_group::GroupedInvoiceResponse>,
    /// Story 43-2 — l'écart au centime `e` d'un groupe, signé, recalculé sur
    /// les montants du règlement ; `null` hors groupe.
    pub gap: Option<String>,
    /// Story 43-2 — le compte de l'écart d'un groupe ; `null` sans écart ou
    /// hors groupe.
    pub difference_account: Option<super::reconciliation_group::AccountRef>,
    /// Story 43-2 — la facture du groupe qui porte le premier motif d'un refus
    /// d'annulation ; `null` sinon.
    pub cancel_blocked_invoice: Option<super::reconciliation_group::GroupedPieceResponse>,
    /// Story tva4b-4 (AC-15) — pour le genre `vat_liability`, la cible payée :
    /// `{ target, direction, vatReturn }` ; `null` sinon (champ additif).
    pub vat_liability: Option<super::reconciliation_vat::VatLiabilityView>,
}

/// `GET /api/v1/reconciliation/transactions/{id}` — la transaction et ce qui
/// empêche d'annuler son rapprochement (Comptable+, Story 25-3-b).
///
/// ⚠️ **Une route, et non des champs du détail d'import** : un import porte des
/// centaines de transactions, et la précédence coûte quelques requêtes par
/// transaction — elle se calcule au clic, pour une seule.
pub async fn get_reconciliation_transaction(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<Json<ReconciliationTransactionResponse>, AppError> {
    // Story 53-6a (D6) : aucune date du jour — la contre-passation serait datée
    // de l'écriture du rapprochement.
    let view = kesh_db::repositories::reconciliation_cancel::get_view(
        &state.pool,
        current_user.company_id,
        id,
    )
    .await?
    .ok_or(AppError::Database(DbError::NotFound))?;
    use kesh_db::repositories::reconciliation_cancel::ReconciliationKind;
    let (invoice_id, supplier_invoice_id) = match view.kind {
        Some(ReconciliationKind::InvoiceSettlement { invoice_id, .. }) => (Some(invoice_id), None),
        Some(ReconciliationKind::SupplierSettlement {
            supplier_invoice_id,
        }) => (None, Some(supplier_invoice_id)),
        // Story 43-2 : un groupe n'a pas de facture unique ; sa liste est
        // `groupedInvoices`.
        Some(ReconciliationKind::GroupedSettlement { .. })
        | Some(ReconciliationKind::Entry)
        | Some(ReconciliationKind::VatLiability { .. })
        | None => (None, None),
    };
    // Story tva4b-4 (AC-15) — la cible d'un paiement de TVA rapproché.
    let vat_liability = super::reconciliation_vat::view_of(
        view.kind,
        view.vat_liability_facts.as_ref(),
        view.bank_transaction.amount,
    );
    let group =
        super::reconciliation_group::group_view_fields(&state.pool, current_user.company_id, &view)
            .await?;
    let hit = view.cancel_blocker;
    Ok(Json(ReconciliationTransactionResponse {
        transaction: view.bank_transaction.into(),
        kind: view.kind.map(ReconciliationKind::code),
        invoice_id,
        invoice_number: view.invoice_number,
        supplier_invoice_id,
        supplier_invoice_number: view.supplier_invoice_number,
        internal_number: view.internal_number,
        cancellable: hit.is_none(),
        unlink_only: view.unlink_only,
        cancel_blocked_by: hit.as_ref().map(|h| h.0.code()),
        cancel_blocked_label: hit.as_ref().and_then(|h| h.2.clone()),
        cancel_blocked_document_id: hit.as_ref().and_then(|h| h.1),
        reversal_date: view.reversal_date,
        reversal_fiscal_year_name: view.reversal_fiscal_year_name,
        grouped_invoices: group.grouped_invoices,
        gap: group.gap,
        difference_account: group.difference_account,
        cancel_blocked_invoice: group.cancel_blocked_invoice,
        vat_liability,
    }))
}

/// Réponse de l'annulation d'un rapprochement.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelReconciliationResponse {
    /// La transaction relue, revenue « à rapprocher ».
    pub bank_transaction: crate::routes::bank_imports::TransactionResponse,
    /// L'écriture inverse, datée de l'écriture du rapprochement, dans son
    /// exercice (Story 53-6a, #1674) — `null` quand seul le lien a été retiré
    /// (Story 34-11b, #972 : l'autre côté d'un virement reste rapproché de
    /// l'écriture).
    pub reversal_journal_entry_id: Option<i64>,
    /// La facture dont le règlement a été retiré, pour un règlement client.
    pub invoice_id: Option<i64>,
    /// La facture fournisseur dont le paiement a été retiré, pour un
    /// règlement fournisseur (Story 30-1a, AC-a5 : champ ajouté).
    pub supplier_invoice_id: Option<i64>,
    /// Story 43-2 (#823) — le genre du rapprochement défait
    /// (`invoice_settlement`, `supplier_settlement`, `grouped_settlement`,
    /// `entry`, `vat_liability` — Story tva4b-4), pour tous les rapprochements
    /// (champ additif).
    pub kind: &'static str,
    /// Story 43-2 — les factures d'un règlement groupé défait ; vide hors
    /// groupe (champ additif).
    pub cancelled_invoices: Vec<super::reconciliation_group::GroupedPieceResponse>,
    /// Story tva4b-4 (AC-15) — pour le genre `vat_liability`, la cible dont le
    /// paiement a été retiré ; `null` sinon (champ additif).
    pub vat_liability: Option<super::reconciliation_vat::VatLiabilityView>,
    /// Story 87-6c — les avertissements de l'annulation du règlement, tableau vide
    /// si rien : `VAT_DEFERRED_RESTORED_AFTER_TRANSITION` (`details` : `tax`,
    /// `year`, `period`, `side` = `sale` | `purchase`), une entrée par côté ; pour
    /// un groupe, le total de son écriture ; `VAT_TRANSITION_REGULARIZATION_REVERSED`
    /// et `VAT_TRANSITION_TO_RECONFIRM` (cf. `CancelSettlementResponse`). Le dé-rapprochement n'est jamais refusé
    /// pour lui (champ additif).
    pub warnings: Vec<serde_json::Value>,
}

/// Corps **facultatif** de `POST …/cancel` (Story 34-11b, revue P1 E1-1) : un
/// seul champ, `expectUnlinkOnly` — la décision que l'écran a montrée
/// (`unlinkOnly` de la vue) ; si elle ne vaut plus au geste,
/// `409 RECONCILIATION_CANCEL_CHANGED`, rien d'écrit ; absent, aucun contrôle.
///
/// Lit `expectUnlinkOnly` du corps **brut** de `POST …/cancel` (Story 34-11b,
/// revue P2 B2-1 : un extracteur `Json` refusait un corps vide accompagné d'un
/// `Content-Type: application/json` en `400`, et tout autre type en `415`,
/// là où la route acceptait n'importe quel corps avant la 0.17.6).
///
/// Choix C-e34b-13, sans regarder le `Content-Type` :
/// - corps vide (ou d'espaces), `null`, `{}`, objet sans le champ, ou corps
///   **qui n'est pas du JSON** (formulaire vide, texte) → `None`, aucun
///   contrôle : le comportement d'avant ;
/// - objet JSON portant `expectUnlinkOnly` booléen → `Some` ; `null` → `None` ;
/// - objet JSON portant `expectUnlinkOnly` d'un autre type → `400` : le client
///   a voulu déclarer une attente, l'ignorer en silence la rendrait muette.
pub fn parse_cancel_expectation(body: &[u8]) -> Result<Option<bool>, AppError> {
    booleen_facultatif_du_corps(body, "expectUnlinkOnly")
}

/// La règle de lecture ci-dessus pour un champ booléen `champ`, mise en commun
/// avec `POST /journal-entries/{id}/reverse` (Story 87-7a, AC-6).
pub(crate) fn booleen_facultatif_du_corps(
    body: &[u8],
    champ: &str,
) -> Result<Option<bool>, AppError> {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) else {
        return Ok(None);
    };
    match value.get(champ) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(AppError::Validation(format!(
            "{champ} doit être un booléen (true ou false), ou absent."
        ))),
    }
}

/// `POST /api/v1/reconciliation/transactions/{id}/cancel` — annule un
/// rapprochement par contre-passation (Comptable+, clés API d'écriture
/// admises, Story 25-3-b, #418).
///
/// ⛔ **Rejeu sur interblocage, au plus dehors.** Une acceptation de
/// proposition verrouille l'exercice du jour avant la facture ; ce geste, la
/// facture avant l'exercice du jour : sur deux comptes bancaires, ils peuvent
/// s'interbloquer (1213). L'enveloppe `AppError`
/// [`crate::retry::retry_app_on_deadlock`] rejoue alors **toute** l'opération —
/// transaction neuve, verrou de compte repris —, patron de
/// `onboarding::finalize` (KF-002-H-002, #43). ⚠️ Le prédicat porte sur
/// `AppError` : le mapping ci-dessous **préserve** `DbError::Sqlx`, sans quoi
/// le rejeu serait muet.
pub async fn post_cancel_reconciliation(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    body: axum::body::Bytes,
) -> Result<Json<CancelReconciliationResponse>, AppError> {
    let company_id = current_user.company_id;
    // Story 36-4 (#1131) : l'acteur de la requête, clé d'API comprise, passé
    // entier au dépôt (C-36-4-1).
    let acteur = current_user.acteur();
    // Revue P2 (B2-1) : corps brut, jamais refusé pour sa forme ou son type.
    let expect_unlink_only = parse_cancel_expectation(&body)?;
    // Story 53-6a (#1674, D6) : le geste ne lit plus la date du jour — la
    // contre-passation est datée de l'écriture du rapprochement.
    crate::retry::retry_app_on_deadlock("reconciliation::cancel", || {
        cancel_reconciliation_once(&state.pool, company_id, id, acteur, expect_unlink_only)
    })
    .await
    .map(Json)
}

/// Une tentative : transaction neuve, verrou du compte bancaire, geste, commit.
async fn cancel_reconciliation_once(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_transaction_id: i64,
    acteur: Acteur,
    expect_unlink_only: Option<bool>,
) -> Result<CancelReconciliationResponse, AppError> {
    let bank_account_id =
        bank_account_of_transaction(pool, company_id, bank_transaction_id).await?;
    // Story tva4b-4 (revue de code P2, M1) : l'écriture liée et la cible de
    // TVA qu'elle paie, lues hors de la transaction, AVANT de l'ouvrir (aucune
    // seconde connexion tenue pendant elle) — elles ne décident que de la
    // sentinelle, revue sous verrou par le geste. Rejouées à chaque tentative.
    let lu = kesh_db::repositories::reconciliation_cancel::read_payment_outside_tx(
        pool,
        company_id,
        bank_transaction_id,
    )
    .await
    .map_err(AppError::Database)?;

    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let result = with_account_lock_past_commit(
        &mut conn,
        company_id,
        bank_account_id,
        LOCK_TIMEOUT_SECS,
        async move |tx_inner| {
            Ok(kesh_db::repositories::reconciliation_cancel::cancel_in_tx(
                tx_inner,
                company_id,
                bank_transaction_id,
                acteur,
                expect_unlink_only,
                lu,
            )
            .await?)
        },
    )
    .await;
    match result {
        Ok(done) => {
            let vat_liability = super::reconciliation_vat::view_of(
                Some(done.kind),
                done.vat_liability_facts.as_ref(),
                done.bank_transaction.amount,
            );
            Ok(CancelReconciliationResponse {
                vat_liability,
                warnings: done
                    .transition_notices
                    .iter()
                    .map(|r| r.avertissement())
                    .collect(),
                bank_transaction: done.bank_transaction.into(),
                reversal_journal_entry_id: done.reversal_journal_entry_id,
                invoice_id: done.invoice_id,
                supplier_invoice_id: done.supplier_invoice_id,
                kind: done.kind.code(),
                cancelled_invoices: done
                    .grouped_invoices
                    .into_iter()
                    .map(super::reconciliation_group::GroupedPieceResponse::from_view)
                    .collect(),
            })
        }
        Err(e) => {
            Err(match e {
                ReconciliationError::AccountLocked {
                    bank_account_id,
                    timeout_secs,
                } => AppError::ReconciliationAccountLocked {
                    bank_account_id,
                    timeout_secs,
                },
                // Inatteignable, comme à l'acceptation : le verrou est rendu après la
                // fin de la transaction.
                ReconciliationError::LockReleaseFailed {
                    bank_account_id, ..
                } => AppError::ReconciliationLockReleaseFailed { bank_account_id },
                // ⛔ Les deux formes d'erreur de base PRÉSERVENT `DbError::Sqlx` :
                // c'est ce que lit le prédicat du rejeu.
                ReconciliationError::Db(db) => AppError::Database(db),
                ReconciliationError::Database(e) => AppError::Database(DbError::Sqlx(e)),
                // Story 25-4-c2 — posée par `accept_batch` seulement ; défensif ici.
                ReconciliationError::TransactionAborted { .. } => {
                    AppError::ReconciliationTransactionAborted
                }
                other => {
                    tracing::error!(error = %other, "variante inattendue au dé-rapprochement");
                    AppError::Internal("internal: unexpected reconciliation error".into())
                }
            })
        }
    }
}

/// Le compte bancaire d'une transaction, pour nommer le verrou — lu hors
/// verrou, scopé par société : il ne change jamais pour une transaction.
/// Absente (ou d'une autre société) → `404 NOT_FOUND`. Partagée par
/// `…/cancel` et `…/unreject` (Story 28-5a, C-28-5-18).
///
/// Lecture non verrouillante en autocommit : elle ne demande aucun verrou et
/// ne peut être victime d'aucun interblocage.
pub(super) async fn bank_account_of_transaction(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_transaction_id: i64,
) -> Result<i64, AppError> {
    sqlx::query_scalar(
        "SELECT bank_account_id FROM bank_transactions WHERE id = ? AND company_id = ?",
    )
    .bind(bank_transaction_id)
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::Database(DbError::Sqlx(e)))?
    .ok_or(AppError::Database(DbError::NotFound))
}

// ─────────────────────────────────────────────────────────────────────────────
// Story 28-5 (#526) — annuler un rejet
// ─────────────────────────────────────────────────────────────────────────────

/// Ce que décide, pour une annulation de rejet, la ligne lue sous verrou
/// ([`classify_unreject`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnrejectOutcome {
    /// Rejetée et non rapprochée : le rejet est annulé (`204`).
    Unrejected,
    /// Introuvable — d'une autre société, ou supprimée avec son import pendant
    /// l'attente du verrou : `404 NOT_FOUND`.
    NotFound,
    /// Non rejetée (jamais, ou plus), ou rapprochée :
    /// `409 RECONCILIATION_TRANSACTION_NOT_REJECTED`.
    NotRejected,
}

/// Classe une annulation de rejet à partir de la ligne lue **sous verrou**,
/// par une lecture verrouillante, ou de son absence — Story 28-5a, AC3
/// (#526). Fonction **pure** ; l'ordre des bras est la priorité :
///
/// | ligne lue | issue |
/// |---|---|
/// | absente | `NotFound` |
/// | rapprochée au sens d'[`is_reconciled`], marquée ou non | `NotRejected` |
/// | non rapprochée, `auto_match_rejected_at` nul | `NotRejected` |
/// | sinon — rejetée | `Unrejected` |
///
/// ⛔ **Une seule définition de « rapprochée »** : la fonction appelle
/// [`is_reconciled`] (Story 27-1) et n'écrit aucun second test de statut. Une
/// transaction rapprochée **et** marquée — état qu'aucun chemin réel ne
/// produit — est refusée, marqueur intact.
///
/// [`is_reconciled`]: kesh_db::repositories::bank_imports::is_reconciled
fn classify_unreject(row: Option<&BankTransaction>) -> UnrejectOutcome {
    use kesh_db::repositories::bank_imports::is_reconciled;
    match row {
        None => UnrejectOutcome::NotFound,
        Some(t) if is_reconciled(t.status.as_str(), t.matched_entry_id) => {
            UnrejectOutcome::NotRejected
        }
        Some(t) if t.auto_match_rejected_at.is_none() => UnrejectOutcome::NotRejected,
        Some(_) => UnrejectOutcome::Unrejected,
    }
}

/// `POST /api/v1/reconciliation/transactions/{id}/unreject` — annule le rejet
/// d'une transaction bancaire (Comptable+, clés API d'écriture admises, Story
/// 28-5a, #526). Sans corps ; `204`.
///
/// Le marqueur `auto_match_rejected_at` repasse à `NULL` (`version + 1`) : la
/// transaction **redevient proposable** (`GET /reconciliation/proposals`, dans
/// la limite de `limit`). Statut et lien inchangés ; aucune écriture, aucun
/// règlement. Trace `reconciliation.unrejected`, `details.previouslyRejectedAt`
/// = le marqueur lu sous verrou, même chaîne que le champ
/// `autoMatchRejectedAt` de la transaction exposée.
///
/// Refus, sans rien écrire ni tracer : `404 NOT_FOUND` (introuvable, autre
/// société, supprimée pendant l'attente du verrou) ;
/// `409 RECONCILIATION_TRANSACTION_NOT_REJECTED` (non rejetée, ou rapprochée) ;
/// `409 RECONCILIATION_ACCOUNT_LOCKED` ; `409 OPTIMISTIC_LOCK_CONFLICT`,
/// défensif et inatteignable.
///
/// **Pas de rejeu sur interblocage** (`SansEcritureAuJournal`, comme
/// `post_reject`) : la transaction verrouille **une** ligne de
/// `bank_transactions` puis insère une ligne d'audit. Seul cycle connu : la
/// remise à zéro d'onboarding (`kesh_seed::reset_demo`), qui prend `audit_log`
/// par une lecture verrouillante puis supprime `bank_transactions` — l'ordre
/// inverse. Victime, l'annulation rend `500`, sans rien de partiel ; c'est le
/// cas même de `post_reject` (C-28-5-30, point (iv) d'`audit_route_registry.rs`).
pub async fn post_unreject_transaction(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<axum::http::StatusCode, AppError> {
    unreject_once(
        &state.pool,
        current_user.company_id,
        id,
        current_user.acteur(),
    )
    .await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

/// La transaction de l'annulation : verrou du compte, lecture verrouillante,
/// classement et — rejetée — remise à `NULL` du marqueur et trace, puis
/// conclusion par [`conclude_locked_attempt`].
async fn unreject_once(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_transaction_id: i64,
    acteur: Acteur,
) -> Result<(), AppError> {
    let bank_account_id =
        bank_account_of_transaction(pool, company_id, bank_transaction_id).await?;
    // Story 28-4a (#642, R8) — compte clos : refus précoce, AVANT la
    // classification « pas rejetée » (sur un compte clos, c'est la clôture qui
    // répond). Lecture neuve, sur le pool, hors transaction : sans effet sur
    // les verrous ni sur la vue de la transaction qui suit.
    ensure_bank_account_open(pool, company_id, bank_account_id).await?;
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let lock_result: Result<UnrejectOutcome, ReconciliationError> = with_account_lock_past_commit(
        &mut conn,
        company_id,
        bank_account_id,
        LOCK_TIMEOUT_SECS,
        async move |tx_inner| {
            // Lecture COURANTE et verrouillante : une `SELECT` ordinaire lirait
            // la vue cohérente ; celle-ci attend une suppression d'import en
            // cours, puis la voit (`404`, B10).
            let row = reconciliation_repo::find_by_id_for_account_for_update(
                &mut **tx_inner,
                company_id,
                bank_account_id,
                bank_transaction_id,
            )
            .await
            .map_err(ReconciliationError::Db)?;
            // Story 28-4a (#642, W30) — garde non verrouillante APRÈS le
            // verrou de la ligne (le dernier du chemin, qui n'a aucune lecture
            // ordinaire hors l'audit), avant la classification et l'écriture ;
            // règle de placement de `bank_accounts::ensure_open_in_tx`.
            bank_accounts::ensure_open_in_tx(tx_inner, company_id, bank_account_id)
                .await
                .map_err(ReconciliationError::Db)?;
            let outcome = classify_unreject(row.as_ref());
            if outcome != UnrejectOutcome::Unrejected {
                return Ok(outcome);
            }
            // `DATETIME(3)` décodé en `NaiveDateTime` : `.and_utc()` comme
            // `reject_batch` et le champ `autoMatchRejectedAt` (même chaîne).
            let previously_rejected_at = row
                .and_then(|t| t.auto_match_rejected_at)
                .map(|d| d.and_utc());

            let result = sqlx::query(
                "UPDATE bank_transactions \
                 SET auto_match_rejected_at = NULL, updated_at = NOW(3), \
                     version = version + 1 \
                 WHERE id = ? AND company_id = ? AND bank_account_id = ?",
            )
            .bind(bank_transaction_id)
            .bind(company_id)
            .bind(bank_account_id)
            .execute(&mut **tx_inner)
            .await
            .map_err(|e| ReconciliationError::Db(DbError::Sqlx(e)))?;
            if result.rows_affected() != 1 {
                // Inatteignable : la ligne est verrouillée par la lecture
                // ci-dessus (C-28-5-19) — jamais un `204` muet.
                return Err(ReconciliationError::Db(DbError::OptimisticLockConflict));
            }

            audit_log::insert_in_tx(
                tx_inner,
                NewAuditLogEntry::par(
                    acteur,
                    "reconciliation.unrejected",
                    "bank_transaction",
                    bank_transaction_id,
                    Some(serde_json::json!({
                        "previouslyRejectedAt": previously_rejected_at,
                    })),
                ),
            )
            .await?;
            Ok(UnrejectOutcome::Unrejected)
        },
    )
    .await;

    match conclude_locked_attempt(lock_result, "post_unreject")? {
        UnrejectOutcome::Unrejected => Ok(()),
        UnrejectOutcome::NotFound => Err(AppError::Database(DbError::NotFound)),
        UnrejectOutcome::NotRejected => Err(AppError::ReconciliationTransactionNotRejected {
            bank_transaction_id,
        }),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Story 29-8 (#670) — rattacher une transaction au règlement saisi depuis la
// fiche de la facture
// ─────────────────────────────────────────────────────────────────────────────

/// La tolérance d'écart du rattachement, liée en `Decimal` — **la** constante
/// de la réconciliation ([`AMOUNT_TOLERANCE_HUNDREDTHS`]), construite en un
/// seul endroit pour les deux handlers (C-29-8-22). Aucune copie dans
/// `kesh-db`, qui la reçoit en paramètre.
fn link_amount_tolerance() -> Decimal {
    Decimal::new(AMOUNT_TOLERANCE_HUNDREDTHS, 2)
}

/// Ce que rend [`link_preflight`] : le compte du grand livre lié, sa devise,
/// et si le compte bancaire est le solde d'un **prestataire** (Story 74-1,
/// #1468, D6 — le pré-vol rend le fait, l'appelant décide).
#[derive(Debug, Clone)]
pub(super) struct LinkPreflight {
    /// Le compte du grand livre lié au compte bancaire.
    pub(super) ledger_account_id: i64,
    /// Sa devise (`"CHF"` pour un compte sans devise).
    pub(super) currency: String,
    /// `provider` posé sur le compte bancaire (PayPal, Stripe, Wise).
    pub(super) is_provider: bool,
    /// Story 111-9 (#1033) — le compte bancaire est une carte de crédit : aucune
    /// facture client ne lui est proposée.
    pub(super) is_credit_card: bool,
}

impl LinkPreflight {
    /// `409 BANK_ACCOUNT_IS_PROVIDER` si le compte est un compte de prestataire
    /// — le refus de `POST …/link` et de `GET …/group-candidates`.
    pub(super) fn refuse_provider(&self, bank_account_id: i64) -> Result<(), AppError> {
        if self.is_provider {
            return Err(AppError::Database(DbError::BankAccountIsProvider {
                bank_account_id,
            }));
        }
        Ok(())
    }
}

/// Le pré-vol commun au `GET` des candidats et au `POST` du rattachement
/// (C-29-8-27), sur le pool, hors transaction, **dans cet ordre** : compte
/// bancaire archivé → `AppError::BankAccountNotFound` (la réponse de
/// `post_manual`, C-29-8-20) ; clos → `409 BANK_ACCOUNT_CLOSED` ; sans compte
/// du grand livre lié → `412 BANK_ACCOUNT_NOT_CONFIGURED`. Rend le compte du
/// grand livre lié.
///
/// Story 74-1 (#1468, D6) : rend aussi `is_provider`, **sans le juger** — ses
/// cinq appelants décident : `POST …/link` et `GET …/group-candidates`
/// refusent (`409`), `GET …/link-candidates` rend une liste vide, `GET
/// …/entry-candidates` et `POST …/link-entry` l'ignorent (le remède du
/// manuel : passer l'écriture à la main, puis y rattacher la transaction).
///
/// Les deux routes l'appellent **avant** toute lecture de statut de la
/// transaction : la liste n'offre jamais ce que le `POST` refuserait, et ne
/// tait pas la cause sous une liste vide. Un compte du grand livre **inactif**
/// n'est pas refusé, à la différence de `post_manual` : le rattachement
/// n'écrit aucune ligne.
///
/// Story 38-11c1 (AC-1) : rend le couple (compte du grand livre, **sa
/// devise**) — `"CHF"` pour un compte sans devise
/// ([`kesh_db::repositories::reconciliation_link::bank_ledger_currency`],
/// lecture sur le pool, sûre hors verrou). Seul le rattachement à une écriture
/// la lit ; les routes des règlements (29-8) et des règlements groupés
/// l'ignorent et restent CHF.
pub(super) async fn link_preflight(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_id: i64,
) -> Result<LinkPreflight, AppError> {
    let account = bank_accounts::find_by_id_for_company(pool, company_id, bank_account_id)
        .await?
        .ok_or(AppError::BankAccountNotFound)?;
    if account.archived {
        return Err(AppError::BankAccountNotFound);
    }
    if account.is_closed() {
        return Err(AppError::BankAccountClosed { bank_account_id });
    }
    let ledger = account
        .journal_account_id
        .ok_or(AppError::BankAccountNotConfigured { bank_account_id })?;
    let currency =
        kesh_db::repositories::reconciliation_link::bank_ledger_currency(pool, company_id, ledger)
            .await?;
    Ok(LinkPreflight {
        ledger_account_id: ledger,
        currency,
        is_provider: account.provider_settings.is_provider(),
        is_credit_card: account.account_kind == BankAccountKind::CreditCard,
    })
}

/// Un règlement rattachable, tel que l'API le rend.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkCandidateResponse {
    pub settlement_id: i64,
    pub invoice_id: i64,
    pub invoice_number: Option<String>,
    pub contact_name: String,
    pub settled_on: NaiveDate,
    /// `M`, à deux décimales.
    pub amount: String,
    /// `transaction − M`, à deux décimales.
    pub gap: String,
    pub days_apart: i64,
    pub journal_entry_id: i64,
}

/// Réponse de `GET …/link-candidates`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkCandidatesResponse {
    pub bank_transaction_id: i64,
    pub candidates: Vec<LinkCandidateResponse>,
    /// #2370 (D5) — la liste d'`alreadyBooked.journalEntryIds` pour cette
    /// transaction, relue maintenant : règlements **et** écritures semblables,
    /// par identifiant décroissant, 50 au plus. L'écran la compare à ce qu'il a
    /// montré avant de régler une facture hors d'`…/accept` (perte, reste gardé
    /// dû). Vide sur un compte de prestataire ; calculée pour un débit comme
    /// pour un crédit, où `candidates` est vide. Champ additif.
    pub similar_entry_ids: Vec<i64>,
}

/// `GET /api/v1/reconciliation/transactions/{id}/link-candidates` — les
/// règlements clients par virement déjà saisis auxquels la transaction se
/// rattache (Comptable+, Story 29-8, #670). Lecture.
///
/// Ordre des refus, **identique à celui du `POST`** : `404 NOT_FOUND`
/// (inexistante ou d'une autre société) → pré-vol ([`link_preflight`] :
/// archivé, clos, non lié) → compte de prestataire (Story 74-1, #1468, D4 :
/// `200` et une liste vide, là où le `POST` rend `409`) → `404
/// RECONCILIATION_TRANSACTION_NOT_PENDING` (rapprochée). Une transaction de débit, nulle ou hors CHF rend `200` et une
/// liste vide. La règle et le tri sont ceux de
/// [`kesh_db::repositories::reconciliation_link`] ; rien n'est présélectionné.
pub async fn get_link_candidates(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<Json<LinkCandidatesResponse>, AppError> {
    let company_id = current_user.company_id;
    let bank_account_id = bank_account_of_transaction(&state.pool, company_id, id).await?;
    let preflight = link_preflight(&state.pool, company_id, bank_account_id).await?;
    // Story 74-1 (#1468, D4) — compte de prestataire : liste vide, sans lire la
    // transaction (rang : après le pré-vol, avant « déjà rapprochée »). Aucun
    // règlement n'y est rattachable (`POST …/link` le refuse) ; la fenêtre de
    // rattachement de la page du prestataire appelle cette route en
    // `Promise.all` avec `…/entry-candidates`, qu'un `409` casserait.
    if preflight.is_provider {
        return Ok(Json(LinkCandidatesResponse {
            bank_transaction_id: id,
            candidates: Vec::new(),
            similar_entry_ids: Vec::new(),
        }));
    }
    let bank_ledger_account_id = preflight.ledger_account_id;
    let t = reconciliation_repo::find_pending_by_id_for_account(
        &state.pool,
        company_id,
        bank_account_id,
        id,
    )
    .await?
    .ok_or(AppError::Database(DbError::NotFound))?;
    if kesh_db::repositories::bank_imports::is_reconciled(t.status.as_str(), t.matched_entry_id) {
        return Err(AppError::ReconciliationTransactionNotPending {
            bank_transaction_id: id,
        });
    }
    let candidates = kesh_db::repositories::reconciliation_link::find_link_candidates(
        &state.pool,
        company_id,
        &t,
        bank_ledger_account_id,
        link_amount_tolerance(),
    )
    .await?
    .into_iter()
    .map(|c| LinkCandidateResponse {
        settlement_id: c.settlement_id,
        invoice_id: c.invoice_id,
        invoice_number: c.invoice_number,
        contact_name: c.contact_name,
        settled_on: c.settled_on,
        amount: c.amount.to_string(),
        gap: c.gap.to_string(),
        days_apart: c.days_apart,
        journal_entry_id: c.journal_entry_id,
    })
    .collect();
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let similar_entry_ids = kesh_db::repositories::reconciliation_link::similar_entries(
        &mut conn,
        company_id,
        bank_ledger_account_id,
        &t,
        link_amount_tolerance(),
    )
    .await?;
    Ok(Json(LinkCandidatesResponse {
        bank_transaction_id: id,
        candidates,
        similar_entry_ids,
    }))
}

/// Corps de `POST …/link`. `settlementId` absent se lit `None` et rend
/// `400 VALIDATION_ERROR`, comme une valeur `≤ 0`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkBody {
    #[serde(default)]
    pub settlement_id: Option<i64>,
}

/// Réponse de `POST …/link`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkResponse {
    pub bank_transaction_id: i64,
    pub journal_entry_id: i64,
    pub invoice_id: i64,
    pub settlement_id: i64,
}

/// `POST /api/v1/reconciliation/transactions/{id}/link` — rattache la
/// transaction au règlement `settlementId` (Comptable+, clés API d'écriture
/// admises, Story 29-8, #670). La transaction passe `reconciled`, pointant
/// l'écriture du règlement ; **aucune** écriture, aucun règlement, aucun
/// lettrage ; trace `reconciliation.linked`.
///
/// Ordre des refus, chacun sans rien écrire (le `403` du rôle et de la clé
/// `read` vient avant, au middleware) : `400 VALIDATION_ERROR` →
/// `404 NOT_FOUND` (transaction) → pré-vol ([`link_preflight`]) → `409
/// BANK_ACCOUNT_IS_PROVIDER` (compte de prestataire, Story 74-1, #1468) → `409
/// RECONCILIATION_ACCOUNT_LOCKED` (verrou nommé du compte) → sous ce verrou,
/// dans [`kesh_db::repositories::reconciliation_link::link_in_tx`] : `404
/// NOT_FOUND` (transaction disparue), `404
/// RECONCILIATION_TRANSACTION_NOT_PENDING`, `409
/// RECONCILIATION_SETTLEMENT_NOT_LINKABLE` (condition 1, avant toute lecture
/// du règlement), `404 NOT_FOUND` (règlement absent ou d'une autre société),
/// `409 BANK_ACCOUNT_CLOSED` (garde dans la transaction), `409
/// RECONCILIATION_SETTLEMENT_NOT_LINKABLE` (conditions 2 à 4), `409
/// OPTIMISTIC_LOCK_CONFLICT` (défensif) → après un rattachement réussi, le
/// rejugement du compte sous verrou partagé
/// (`bank_accounts::recheck_not_provider_locked_in_tx`, dans [`link_once`]) :
/// `409 BANK_ACCOUNT_IS_PROVIDER` si le compte a été converti entre-temps
/// (#1476), tout défait. C'est l'ordre de la table de `docs/api-external.md`.
///
/// ⚠️ **Rejouée sur interblocage** (opération `reconciliation::link`, comme
/// `post_manual`) bien qu'elle n'écrive rien au journal : classée
/// `Traced, SansEcritureAuJournal` au registre `audit_route_registry.rs`,
/// point (vi).
pub async fn post_link_transaction(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Json(body): Json<LinkBody>,
) -> Result<Json<LinkResponse>, AppError> {
    let settlement_id = match body.settlement_id {
        Some(s) if s > 0 => s,
        _ => {
            return Err(AppError::Validation(
                "settlementId doit être strictement positif".into(),
            ));
        }
    };
    let company_id = current_user.company_id;
    let bank_account_id = bank_account_of_transaction(&state.pool, company_id, id).await?;
    let preflight = link_preflight(&state.pool, company_id, bank_account_id).await?;
    // Story 74-1 (#1468, D7) — compte de prestataire : `409
    // BANK_ACCOUNT_IS_PROVIDER` ; rejugé sous verrou dans `link_once`.
    preflight.refuse_provider(bank_account_id)?;
    let bank_ledger_account_id = preflight.ledger_account_id;
    let req = kesh_db::repositories::reconciliation_link::LinkRequest {
        company_id,
        bank_account_id,
        bank_transaction_id: id,
        settlement_id,
        bank_ledger_account_id,
        amount_tolerance: link_amount_tolerance(),
        user_id: current_user.user_id,
        actor_api_key_id: current_user.api_key_id,
    };
    crate::retry::retry_app_on_deadlock("reconciliation::link", || link_once(&state.pool, req))
        .await
        .map(Json)
}

/// Une tentative d'un geste de rattachement (Story 29-8, Story v017-3a) :
/// transaction neuve, verrous nommés des comptes `bank_account_ids` (triés et
/// dédoublonnés à la prise, rendus après le commit), le geste `f`, conclusion
/// par [`conclude_locked_attempt`] (un refus ne rend rien de partiel : rien n'a été
/// écrit avant lui). Factorisée pour [`link_once`] et [`link_entry_once`], qui
/// ne diffèrent que par le geste appelé et la réponse (DRY, fiche v017-3a,
/// AC-6).
async fn locked_link_attempt<T, F>(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_ids: &[i64],
    flow: &'static str,
    f: F,
) -> Result<T, AppError>
where
    F: AsyncFnOnce(&mut sqlx::Transaction<'_, sqlx::MySql>) -> Result<T, ReconciliationError>,
{
    let mut conn = pool
        .acquire()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let lock_result = with_account_locks_past_commit(
        &mut conn,
        company_id,
        bank_account_ids,
        LOCK_TIMEOUT_SECS,
        async move |tx| f(tx).await.map(Some),
    )
    .await;
    // `f` réussie rend toujours `Some` : `None` ne vient que d'un défaut d'ici.
    conclude_locked_attempt(lock_result, flow)?.ok_or_else(|| {
        AppError::Internal(format!("{flow} : geste réussi sans résultat sous verrou"))
    })
}

/// Le refus d'un rattachement, en erreur de l'API : `NotFound` et `NotPending`
/// communs aux deux gestes, `NotLinkable` propre à chacun (`not_linkable`).
fn link_refusal_error(
    refusal: kesh_db::repositories::reconciliation_link::LinkRefusal,
    bank_transaction_id: i64,
    not_linkable: AppError,
) -> AppError {
    use kesh_db::repositories::reconciliation_link::LinkRefusal;
    match refusal {
        LinkRefusal::NotFound => AppError::Database(DbError::NotFound),
        LinkRefusal::NotPending => AppError::ReconciliationTransactionNotPending {
            bank_transaction_id,
        },
        LinkRefusal::NotLinkable => not_linkable,
    }
}

/// Une tentative du rattachement à un règlement, par [`locked_link_attempt`]
/// et [`kesh_db::repositories::reconciliation_link::link_in_tx`].
async fn link_once(
    pool: &sqlx::MySqlPool,
    req: kesh_db::repositories::reconciliation_link::LinkRequest,
) -> Result<LinkResponse, AppError> {
    use kesh_db::repositories::reconciliation_link::link_in_tx;
    let outcome = locked_link_attempt(
        pool,
        req.company_id,
        &[req.bank_account_id],
        "post_link",
        async move |tx_inner| {
            let outcome = link_in_tx(tx_inner, req)
                .await
                .map_err(ReconciliationError::Db)?;
            // Story 74-1 (#1468, D1) — après un rattachement **réussi**, le
            // compte rejugé sous verrou partagé (dernière acquisition ; la
            // trace d'audit, écrite dans `link_in_tx`, la précède — `audit_log`
            // ne tient aucun verrou sur le compte). Un refus de `link_in_tx`
            // n'a rien écrit : pas de rejugement.
            if outcome.is_ok() {
                bank_accounts::recheck_not_provider_locked_in_tx(
                    tx_inner,
                    req.company_id,
                    req.bank_account_id,
                )
                .await?;
            }
            Ok(outcome)
        },
    )
    .await?;
    match outcome {
        Ok(linked) => Ok(LinkResponse {
            bank_transaction_id: req.bank_transaction_id,
            journal_entry_id: linked.journal_entry_id,
            invoice_id: linked.invoice_id,
            settlement_id: linked.settlement_id,
        }),
        Err(refusal) => Err(link_refusal_error(
            refusal,
            req.bank_transaction_id,
            AppError::ReconciliationSettlementNotLinkable {
                bank_transaction_id: req.bank_transaction_id,
                settlement_id: req.settlement_id,
            },
        )),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Story v017-3a (#671) — rattacher une transaction à une écriture déjà passée
// ─────────────────────────────────────────────────────────────────────────────

/// Une écriture rattachable, telle que l'API la rend.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryCandidateResponse {
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub fiscal_year_id: i64,
    pub entry_date: NaiveDate,
    /// Le code du journal (`Achats`, `Ventes`, `Banque`, `Caisse`, `OD`).
    pub journal: &'static str,
    pub description: String,
    /// `M`, signé, à deux décimales (égal au montant de la transaction).
    pub amount: String,
    pub days_apart: i64,
    /// Le code du premier motif qui, **au moment de la lecture**, empêcherait
    /// d'annuler ce rattachement — ceux de `SettlementCancelBlocker::code()`
    /// —, ou `null`. Un instantané (angle mort L9 de la fiche) : calculé par
    /// **la** fonction de blocage de l'annulation
    /// (`reconciliation_cancel::entry_cancel_outlook`), sans seconde
    /// précédence. Les trois codes fournisseur de tête ne sortent pas pour une
    /// candidate (le classement exige une facture `paid`, qu'aucun lot
    /// `generated` ne contient).
    pub cancel_blocked_by: Option<&'static str>,
    /// Le numéro du compte archivé (rang 4), comme
    /// `GET /reconciliation/transactions/{id}`.
    pub cancel_blocked_label: Option<String>,
    /// Story 34-11b (#972, AC-4b) — l'écriture d'un virement déjà rapprochée
    /// de l'**autre côté** : annuler ce rattachement ne retirerait que son
    /// lien (`cancel_blocked_by` vaut alors `None`).
    pub unlink_only: bool,
}

/// Réponse de `GET …/entry-candidates`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryCandidatesResponse {
    pub bank_transaction_id: i64,
    pub candidates: Vec<EntryCandidateResponse>,
}

/// `GET /api/v1/reconciliation/transactions/{id}/entry-candidates` — les
/// écritures déjà passées auxquelles la transaction se rattache (Comptable+,
/// Story v017-3a, #671). Lecture.
///
/// Ordre des refus, **identique à celui du `POST`** et à la 29-8 : `404
/// NOT_FOUND` (inexistante ou d'une autre société) → pré-vol
/// ([`link_preflight`], réutilisé : archivé, clos, non lié) → `404
/// RECONCILIATION_TRANSACTION_NOT_PENDING`. Une transaction nulle, ou d'une
/// autre devise que celle du compte du grand livre (`CHF` pour un compte sans
/// devise ; Story 38-11c1 : une transaction en devise sur un compte de sa
/// devise se rattache), rend `200` et une liste vide. La règle et le tri sont ceux de
/// [`kesh_db::repositories::reconciliation_link::find_entry_candidates`] ;
/// rien n'est présélectionné, rien n'est écrit.
///
/// La liste et les motifs d'annulation sont lus dans **une** transaction de
/// lecture (un instantané), sans verrou.
///
/// ⚠️ **Coût** : le motif coûte, par candidate, de huit à douze requêtes (le
/// classement, l'exercice, le lettrage figé, `reversal_blockers`, l'exercice
/// du jour) — de l'ordre de 500 pour 50 candidates. Mesuré au développement
/// (fiche v017-3a, AC-5, Dev Agent Record) ; l'exercice du jour, identique
/// pour toutes, serait factorisable.
pub async fn get_entry_candidates(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<Json<EntryCandidatesResponse>, AppError> {
    let company_id = current_user.company_id;
    let bank_account_id = bank_account_of_transaction(&state.pool, company_id, id).await?;
    // Story 74-1 (#1468, D6) — `is_provider` ignoré : le remède reste ouvert.
    let LinkPreflight {
        ledger_account_id: bank_ledger_account_id,
        currency: bank_ledger_currency,
        ..
    } = link_preflight(&state.pool, company_id, bank_account_id).await?;
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    let t = reconciliation_repo::find_pending_by_id_for_account(
        &mut *tx,
        company_id,
        bank_account_id,
        id,
    )
    .await?
    .ok_or(AppError::Database(DbError::NotFound))?;
    if kesh_db::repositories::bank_imports::is_reconciled(t.status.as_str(), t.matched_entry_id) {
        return Err(AppError::ReconciliationTransactionNotPending {
            bank_transaction_id: id,
        });
    }
    let found = kesh_db::repositories::reconciliation_link::find_entry_candidates(
        &mut *tx,
        company_id,
        &t,
        bank_ledger_account_id,
        &bank_ledger_currency,
    )
    .await?;
    let mut candidates = Vec::with_capacity(found.len());
    // Story 53-6a (D6) : aucune date du jour — l'annulation d'un rapprochement
    // se date de l'écriture.
    for c in found {
        // Story 34-11b (C-e341-35) : la transaction prospective `t` est la
        // transaction concernée — la décision « autre côté » la lit.
        // Revue P1 (B1-4) : une seule lecture de l'autre côté, d'où sortent le
        // motif et le retrait seul.
        let outlook = kesh_db::repositories::reconciliation_cancel::entry_cancel_outlook(
            &mut tx,
            company_id,
            c.journal_entry_id,
            &t,
        )
        .await?;
        let (hit, unlink_only) = (outlook.blocker, outlook.unlink_only);
        candidates.push(EntryCandidateResponse {
            journal_entry_id: c.journal_entry_id,
            entry_number: c.entry_number,
            fiscal_year_id: c.fiscal_year_id,
            entry_date: c.entry_date,
            journal: c.journal.as_str(),
            description: c.description,
            amount: c.amount.to_string(),
            days_apart: c.days_apart,
            cancel_blocked_by: hit.as_ref().map(|h| h.0.code()),
            cancel_blocked_label: hit.and_then(|h| h.2),
            unlink_only,
        });
    }
    tx.commit()
        .await
        .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
    Ok(Json(EntryCandidatesResponse {
        bank_transaction_id: id,
        candidates,
    }))
}

/// Corps de `POST …/link-entry`. `journalEntryId` absent se lit `None` et rend
/// `400 VALIDATION_ERROR`, comme une valeur `≤ 0`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkEntryBody {
    #[serde(default)]
    pub journal_entry_id: Option<i64>,
}

/// Réponse de `POST …/link-entry`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkEntryResponse {
    pub bank_transaction_id: i64,
    pub journal_entry_id: i64,
}

/// `POST /api/v1/reconciliation/transactions/{id}/link-entry` — rattache la
/// transaction à l'écriture `journalEntryId` (Comptable+, clés API d'écriture
/// admises, Story v017-3a, #671). La transaction passe `reconciled`, pointant
/// l'écriture ; **aucune** écriture, aucun règlement, aucun lettrage ; trace
/// `reconciliation.entry_linked`.
///
/// Ordre des refus, chacun sans rien écrire (le `403` du rôle et de la clé
/// `read` vient avant, au middleware) : `400 VALIDATION_ERROR` →
/// `404 NOT_FOUND` (transaction) → pré-vol ([`link_preflight`]) → `409
/// RECONCILIATION_ACCOUNT_LOCKED` (verrous nommés du compte de la transaction
/// et des comptes bancaires de l'écriture, [`link_entry_once`]) → sous ces
/// verrous, dans
/// [`kesh_db::repositories::reconciliation_link::link_entry_in_tx`] : `404
/// NOT_FOUND` (transaction disparue), `404
/// RECONCILIATION_TRANSACTION_NOT_PENDING`, `409
/// RECONCILIATION_ENTRY_NOT_LINKABLE` (condition 1, avant toute lecture de
/// l'écriture), `404 NOT_FOUND` (écriture absente ou d'une autre société),
/// `409 BANK_ACCOUNT_CLOSED`, `409 RECONCILIATION_ENTRY_NOT_LINKABLE`
/// (conditions 2 à 6) → après un rattachement réussi, `409
/// OPTIMISTIC_LOCK_CONFLICT` (un compte bancaire non verrouillé touche
/// désormais l'écriture), tout défait.
///
/// ⚠️ **Rejouée sur interblocage** (opération `reconciliation::link_entry`)
/// bien qu'elle n'écrive rien au journal : classée `Traced,
/// SansEcritureAuJournal` au registre `audit_route_registry.rs`, point (vi).
pub async fn post_link_entry(
    State(state): State<AppState>,
    Extension(current_user): Extension<CurrentUser>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Json(body): Json<LinkEntryBody>,
) -> Result<Json<LinkEntryResponse>, AppError> {
    let journal_entry_id = match body.journal_entry_id {
        Some(e) if e > 0 => e,
        _ => {
            return Err(AppError::Validation(
                "journalEntryId doit être strictement positif".into(),
            ));
        }
    };
    let company_id = current_user.company_id;
    let bank_account_id = bank_account_of_transaction(&state.pool, company_id, id).await?;
    // Story 74-1 (#1468, D6) — `is_provider` ignoré : le remède reste ouvert.
    let LinkPreflight {
        ledger_account_id: bank_ledger_account_id,
        currency: bank_ledger_currency,
        ..
    } = link_preflight(&state.pool, company_id, bank_account_id).await?;
    let req = kesh_db::repositories::reconciliation_link::LinkEntryRequest {
        company_id,
        bank_account_id,
        bank_transaction_id: id,
        journal_entry_id,
        bank_ledger_account_id,
        bank_ledger_currency: &bank_ledger_currency,
        user_id: current_user.user_id,
        actor_api_key_id: current_user.api_key_id,
    };
    crate::retry::retry_app_on_deadlock("reconciliation::link_entry", || {
        link_entry_once(&state.pool, req)
    })
    .await
    .map(Json)
}

/// Une tentative du rattachement à une écriture, par [`locked_link_attempt`]
/// et [`kesh_db::repositories::reconciliation_link::link_entry_in_tx`].
///
/// **Verrous nommés** : le compte de la transaction **et** tout compte bancaire
/// lié à une ligne de l'écriture (`bank_accounts_of_entry`, relue à chaque
/// tentative). Sans l'autre côté, la réconciliation de la banque passait la
/// réception d'un versement que l'on était en train de rattacher : sa garde ne
/// lit que des rapprochements commités.
///
/// **Relecture** : après un rattachement réussi, un compte bancaire de
/// l'écriture qui n'est pas verrouillé (écriture modifiée, ou compte relié
/// depuis la première lecture) défait tout — `409 OPTIMISTIC_LOCK_CONFLICT`.
/// ⛔ Jamais avant `link_entry_in_tx` : une lecture ordinaire placée avant le
/// verrou de l'écriture rouvre le double rattachement. Angle mort : un compte
/// relié après la naissance de la vue n'est pas vu.
async fn link_entry_once(
    pool: &sqlx::MySqlPool,
    req: kesh_db::repositories::reconciliation_link::LinkEntryRequest<'_>,
) -> Result<LinkEntryResponse, AppError> {
    use kesh_db::repositories::reconciliation_link::{bank_accounts_of_entry, link_entry_in_tx};
    let mut lock_ids = {
        let mut conn = pool
            .acquire()
            .await
            .map_err(|e| AppError::Database(DbError::Sqlx(e)))?;
        bank_accounts_of_entry(&mut conn, req.company_id, req.journal_entry_id).await?
    };
    lock_ids.push(req.bank_account_id);
    let locked = lock_ids.as_slice();
    let outcome = locked_link_attempt(
        pool,
        req.company_id,
        locked,
        "post_link_entry",
        async move |tx_inner| {
            let outcome = link_entry_in_tx(tx_inner, req)
                .await
                .map_err(ReconciliationError::Db)?;
            if outcome.is_ok() {
                let now = bank_accounts_of_entry(tx_inner, req.company_id, req.journal_entry_id)
                    .await
                    .map_err(ReconciliationError::Db)?;
                if now.iter().any(|id| !locked.contains(id)) {
                    return Err(ReconciliationError::Db(DbError::OptimisticLockConflict));
                }
            }
            Ok(outcome)
        },
    )
    .await?;
    match outcome {
        Ok(linked) => Ok(LinkEntryResponse {
            bank_transaction_id: req.bank_transaction_id,
            journal_entry_id: linked.journal_entry_id,
        }),
        Err(refusal) => Err(link_refusal_error(
            refusal,
            req.bank_transaction_id,
            AppError::ReconciliationEntryNotLinkable {
                bank_transaction_id: req.bank_transaction_id,
                journal_entry_id: req.journal_entry_id,
            },
        )),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Story 28-4a (#642) — compte bancaire clos : pré-vols
// ─────────────────────────────────────────────────────────────────────────────

/// Le `failed[]` d'un lot (acceptation R1, rejet R2) visant un compte **clos** :
/// une [`FailedProposal`] par transaction, code `BANK_ACCOUNT_CLOSED`,
/// `details.bankAccountId` — `200`, jamais d'`AppError` globale (§ *Pattern
/// batch* du `CLAUDE.md`). Les acceptations n'ont aucune garde propre
/// (`accept_one_*`, C-28-4-14) : sur un compte clos que la fenêtre de la
/// v0.13.3 (#651, fermée en v0.13.4) aurait laissé avec une transaction en
/// attente, c'est ce pré-vol, lecture fraîche en autocommit, qui les arrête.
pub(super) fn closed_account_failed(
    bank_transaction_ids: &[i64],
    bank_account_id: i64,
) -> Vec<FailedProposal> {
    bank_transaction_ids
        .iter()
        .map(|&bank_transaction_id| FailedProposal {
            bank_transaction_id,
            error_code: "BANK_ACCOUNT_CLOSED".to_string(),
            details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
        })
        .collect()
}

/// Story 74-1 (#1468, D2) — le `failed[]` d'un lot d'acceptation visant un
/// compte de **prestataire** (PayPal, Stripe, Wise) : une [`FailedProposal`]
/// par transaction, code `BANK_ACCOUNT_IS_PROVIDER`, `details.bankAccountId` —
/// `200`, jamais d'`AppError` globale (§ *Pattern batch* du `CLAUDE.md`). Sert
/// le pré-vol de `post_accept`, le rejugement de fin de lot d'`accept_once`
/// (le compte converti pendant le lot, #1476) et le bras défensif du mapper
/// d'un refus de `pay_in_tx_as` (par [`provider_account_refusal`]).
pub(super) fn provider_account_failed(
    bank_transaction_ids: &[i64],
    bank_account_id: i64,
) -> Vec<FailedProposal> {
    bank_transaction_ids
        .iter()
        .map(|&bank_transaction_id| provider_account_refusal(bank_transaction_id, bank_account_id))
        .collect()
}

/// Le refus d'**une** proposition sur un compte de prestataire — seul site du
/// littéral `BANK_ACCOUNT_IS_PROVIDER` dans ce module (AC11), écrit sous la
/// forme `error_code: "…"` que lit la recette du relevé des codes
/// (`failed-proposal-label.test.ts`).
fn provider_account_refusal(bank_transaction_id: i64, bank_account_id: i64) -> FailedProposal {
    FailedProposal {
        bank_transaction_id,
        error_code: "BANK_ACCOUNT_IS_PROVIDER".to_string(),
        details: Some(serde_json::json!({ "bankAccountId": bank_account_id })),
    }
}

/// Story 74-2 (#1596, D3) — le refus d'**une** proposition d'un lot dont la
/// transaction est la réception d'un versement de prestataire déjà
/// comptabilisée : `details.journalEntryId`, l'écriture du versement à
/// laquelle la rattacher. Seul site du littéral dans ce module, écrit sous la
/// forme `error_code: "…"` que lit la recette du relevé des codes
/// (`failed-proposal-label.test.ts`).
fn posted_by_provider_refusal(bank_transaction_id: i64, journal_entry_id: i64) -> FailedProposal {
    FailedProposal {
        bank_transaction_id,
        error_code: "RECONCILIATION_ALREADY_POSTED_BY_PROVIDER".to_string(),
        details: Some(serde_json::json!({ "journalEntryId": journal_entry_id })),
    }
}

/// #2370 (D3) — le refus d'**une** proposition d'un lot : une écriture qui
/// ressemble à sa transaction existe, et la proposition ne la nomme pas dans
/// `acknowledgedEntryIds`. `details.journalEntryIds` : toutes les écritures
/// semblables du moment, à renvoyer dans ce champ pour confirmer. Seul site du
/// littéral dans ce module, sous la forme `error_code: "…"` que lit la recette
/// du relevé des codes (`failed-proposal-label.test.ts`).
fn possibly_booked_refusal(bank_transaction_id: i64, journal_entry_ids: &[i64]) -> FailedProposal {
    FailedProposal {
        bank_transaction_id,
        error_code: "RECONCILIATION_POSSIBLY_ALREADY_BOOKED".to_string(),
        details: Some(serde_json::json!({ "journalEntryIds": journal_entry_ids })),
    }
}

/// #2370 (D2) — les bornes d'`acknowledgedEntryIds`, jugées au pré-vol des trois
/// routes : 50 identifiants au plus (le serveur n'en rend jamais davantage),
/// tous strictement positifs ; `400 VALIDATION_ERROR` sinon. Absent, `null` ou
/// vide : rien n'a été vu.
fn preflight_acknowledged(ids: Option<&[i64]>) -> Result<(), AppError> {
    const MAX: usize = kesh_db::repositories::reconciliation_link::SIMILAR_ENTRIES_LIMIT;
    let ids = ids.unwrap_or_default();
    if ids.len() > MAX {
        return Err(AppError::Validation(format!(
            "acknowledgedEntryIds ne peut pas dépasser {MAX} identifiants"
        )));
    }
    if ids.iter().any(|id| *id <= 0) {
        return Err(AppError::Validation(
            "acknowledgedEntryIds : chaque identifiant doit être strictement positif".into(),
        ));
    }
    Ok(())
}

/// Pré-vol R8 de l'annulation de rejet : `409 BANK_ACCOUNT_CLOSED` si le compte
/// de la transaction est clos. Lecture non verrouillante sur le pool, hors
/// transaction. Un compte absent (inatteignable : la transaction vient d'être
/// lue) laisse la suite décider.
async fn ensure_bank_account_open(
    pool: &sqlx::MySqlPool,
    company_id: i64,
    bank_account_id: i64,
) -> Result<(), AppError> {
    match bank_accounts::find_by_id_for_company(pool, company_id, bank_account_id).await? {
        Some(account) if account.is_closed() => {
            Err(AppError::BankAccountClosed { bank_account_id })
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod period_lock_tests {
    use super::*;

    /// Story 24-4c (#380) — ⛔ **un rapprochement antidaté est un refus MÉTIER,
    /// jamais une panne de base.**
    ///
    /// Sans le bras dédié, `DbError::PeriodLocked` tombait dans le repli `_` et
    /// sortait en `DATABASE_ERROR` : le client d'un `accept_batch` aurait lu une
    /// erreur d'infrastructure là où il fallait lui dire que la période est
    /// verrouillée et jusqu'à quand.
    ///
    /// ⚠️ C'est le § *Pattern batch* du `CLAUDE.md` qui l'exige — « error_code :
    /// constante canonique », jamais un repli générique — et il déclare les
    /// trois `accept_one_*` **inviolables** sur ce point. Relevé en passe 1 de
    /// revue de code, la spec ayant demandé le test sans qu'il soit écrit.
    #[test]
    fn period_locked_is_reported_as_a_business_refusal_not_a_database_error() {
        let locked_through = chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
        let attempted = chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap();

        let failed = project_error_to_failed_proposal(
            42,
            Some(7),
            DbError::PeriodLocked {
                locked_through,
                attempted,
            },
        );

        assert_eq!(failed.bank_transaction_id, 42);
        assert_eq!(
            failed.error_code, "PERIOD_LOCKED",
            "un repli en DATABASE_ERROR rapporterait une panne là où il y a un refus métier"
        );

        // ⛔ Les DEUX dates voyagent dans `details` : un refus qui ne dit pas
        // jusqu'où les livres sont fermés n'est pas utilisable par le client.
        let details = failed.details.expect("details attendus");
        assert_eq!(details["lockedThrough"], "2026-03-31");
        assert_eq!(details["attempted"], "2026-01-15");
        assert_eq!(
            details["projectId"], 7,
            "le contexte projet reste porté, comme pour les autres codes"
        );
    }

    /// Story 88-1b (AC-9) — un compte gelé est un refus MÉTIER par
    /// proposition, jamais `DATABASE_ERROR` : le code canonique et les
    /// `details` de la réponse HTTP (sans `projectId`).
    #[test]
    fn account_frozen_is_reported_as_a_business_refusal() {
        let failed = project_error_to_failed_proposal(
            42,
            Some(7),
            DbError::AccountFrozen {
                account_id: 3,
                account_number: "1020".into(),
                level: kesh_core::accounting::freezes::FreezeLevel::Amounts,
                frozen_through: chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
                attempted: chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
            },
        );
        assert_eq!(failed.bank_transaction_id, 42);
        assert_eq!(failed.error_code, "ACCOUNT_FROZEN");
        assert_eq!(
            failed.details.expect("details attendus"),
            serde_json::json!({
                "accountId": 3,
                "accountNumber": "1020",
                "level": "amounts",
                "frozenThrough": "2026-03-31",
                "attempted": "2026-01-15",
            })
        );
    }

    /// Story 84-2 (AC-8) — les deux gels d'un décompte de TVA déposé, refus
    /// métiers du lot : leur code et les `details` de la réponse HTTP.
    #[test]
    fn vat_freezes_are_reported_as_business_refusals() {
        let d = |m, j| chrono::NaiveDate::from_ymd_opt(2026, m, j).unwrap();
        let failed = project_error_to_failed_proposal(
            42,
            Some(7),
            DbError::VatPeriodFiled {
                vat_return_id: 5,
                period_start: d(1, 1),
                period_end: d(3, 31),
                attempted: d(2, 15),
            },
        );
        assert_eq!(failed.bank_transaction_id, 42);
        assert_eq!(failed.error_code, "VAT_PERIOD_FILED");
        assert_eq!(
            failed.details.expect("details attendus"),
            serde_json::json!({
                "vatReturnId": 5,
                "periodStart": "2026-01-01",
                "periodEnd": "2026-03-31",
                "attempted": "2026-02-15",
            })
        );
        let failed = project_error_to_failed_proposal(
            43,
            None,
            DbError::VatReturnFrozen {
                vat_return_id: 5,
                period_start: d(1, 1),
                period_end: d(3, 31),
            },
        );
        assert_eq!(failed.error_code, "VAT_RETURN_FROZEN");
        assert_eq!(
            failed.details.expect("details attendus"),
            serde_json::json!({
                "vatReturnId": 5,
                "periodStart": "2026-01-01",
                "periodEnd": "2026-03-31",
            })
        );
        assert!(
            vat_freeze_failed_proposal(1, &DbError::NotFound).is_none(),
            "une autre erreur n'est pas un gel de TVA"
        );
    }

    /// Le refus d'une pièce en attente réglée dans une année en TDFN garde son code
    /// et sa raison dans les quatre voies du lot, jamais `DATABASE_ERROR`.
    #[test]
    fn une_piece_en_attente_refusee_garde_son_code_dans_les_quatre_voies() {
        use kesh_core::accounting::vat_lines::{CodeRefusTva, RefusTva};
        for code in [
            CodeRefusTva::NotValidForMethod,
            CodeRefusTva::TaxLineNotAllowed,
        ] {
            let e = || {
                DbError::VatLineRefused(RefusTva {
                    code,
                    ligne: 3,
                    groupe: None,
                    motif_non_assujetti: None,
                    motif_activite: None,
                    activite: None,
                    piece_en_attente: true,
                })
            };
            let le = NaiveDate::from_ymd_opt(2028, 2, 10).unwrap();
            for f in [
                project_error_to_failed_proposal(7, Some(3), e()),
                supplier_payment_error_to_failed_proposal(7, 2, Some(3), le, e()),
                counterparty_entry_refusal(7, &e()),
                crate::routes::reconciliation_group::group_error_to_failed_proposal(7, e()),
            ] {
                assert_eq!(f.error_code, code.as_str());
                assert_eq!(
                    f.details,
                    Some(serde_json::json!({ "line": 3, "reason": "deferred_document" }))
                );
            }
        }
    }

    /// ⛔ **Sans projet, la clé est OMISE — jamais publiée à `null`.** C'est la
    /// convention de tous les autres codes du batch, et le chemin `split`
    /// appelle précisément avec `None` : le seul code à publier une clé nulle
    /// serait celui-ci. *Relevé en passe 2 de revue, le bras neuf ayant codé
    /// `projectId` en dur au lieu de passer par la closure existante.*
    #[test]
    fn period_locked_omits_the_project_key_when_there_is_no_project() {
        let failed = project_error_to_failed_proposal(
            9,
            None,
            DbError::PeriodLocked {
                locked_through: chrono::NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
                attempted: chrono::NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
            },
        );
        let details = failed.details.expect("details attendus");
        assert!(
            details.get("projectId").is_none(),
            "la clé doit être ABSENTE, pas nulle : {details}"
        );
        assert_eq!(details["lockedThrough"], "2026-03-31");
    }

    /// Story 15-12b (#543, AC 11 ; revue de code P1, A-2) — la branche
    /// `projectId` du constructeur `later_fiscal_year_closed_failed_proposal`,
    /// par le bras du mapper : **avec** un projet, la clé est portée ; **sans**,
    /// elle est omise. Les trois tests du lot (`reconciliation_e2e.rs`,
    /// `reconciliation_rules_e2e.rs`) n'exercent que des voies sans projet :
    /// retirer l'insertion de `projectId` les laissait verts.
    #[test]
    fn later_fiscal_year_closed_carries_the_project_only_when_known() {
        let refus = || DbError::LaterFiscalYearClosed {
            fiscal_year_id: 12,
            fiscal_year_name: "Exercice 2027".to_string(),
        };

        let avec = project_error_to_failed_proposal(42, Some(7), refus());
        assert_eq!(avec.bank_transaction_id, 42);
        assert_eq!(avec.error_code, "LATER_FISCAL_YEAR_CLOSED");
        assert_eq!(
            avec.details.expect("details attendus"),
            serde_json::json!({
                "fiscalYearId": 12,
                "fiscalYearName": "Exercice 2027",
                "projectId": 7
            })
        );

        let sans = project_error_to_failed_proposal(9, None, refus());
        let details = sans.details.expect("details attendus");
        assert!(
            details.get("projectId").is_none(),
            "la clé doit être ABSENTE, pas nulle : {details}"
        );
        assert_eq!(
            details,
            serde_json::json!({ "fiscalYearId": 12, "fiscalYearName": "Exercice 2027" })
        );
    }

    /// Verrouille les deux mappages voisins, `PROJECT_NOT_FOUND` et
    /// `PROJECT_ARCHIVED`.
    ///
    /// ⚠️ **Ce test ne garde PAS l'ordre du `match`**, contrairement à ce que sa
    /// première rédaction affirmait : un bras à variante concrète
    /// (`DbError::PeriodLocked { .. }`) ne peut capturer ni `NotFound` ni
    /// `IllegalStateTransition`, quelle que soit sa position. *Vérifié par
    /// mutation en passe 2 de revue — le test principal rougit sans le bras,
    /// celui-ci passe inchangé.* Une justification fausse est ce qui fait qu'on
    /// cesse d'entretenir un test : elle est corrigée plutôt que le test retiré,
    /// car les deux mappages qu'il épingle valent d'être tenus.
    #[test]
    fn other_errors_keep_their_mapping() {
        let f = project_error_to_failed_proposal(1, None, DbError::NotFound);
        assert_eq!(f.error_code, "PROJECT_NOT_FOUND");

        let f = project_error_to_failed_proposal(
            1,
            None,
            DbError::IllegalStateTransition("le projet analytique est archivé".into()),
        );
        assert_eq!(f.error_code, "PROJECT_ARCHIVED");
    }

    /// Story 15-1a2-i (AC15 d) — une erreur de la synchronisation du lettrage
    /// est TOUJOURS per-proposal : défaut structurel → `INTERNAL_ERROR` sans
    /// détails, `LETTERING_CONCURRENT_CHANGE` compris (C-15-1a2-14 : il n'entre
    /// pas dans `failed[]`) ; toute autre erreur → `DATABASE_ERROR`, au
    /// `details.message` fixe, sans le texte de l'erreur (Story 108-1, #936).
    #[test]
    fn lettering_errors_map_to_failed_proposals() {
        let structurels = [
            DbError::Invariant("x".into()),
            DbError::LetteringConcurrentChange,
            DbError::LetteringLineAlreadyLettered { code: "A".into() },
            DbError::LetteringUnbalanced {
                difference: Decimal::ONE,
            },
            DbError::LetteringAccountNotLetterable,
            DbError::LetteringAccountsDiffer,
            DbError::LetteringTooFewLines,
            DbError::LetteringTooManyLines { max: 200 },
            DbError::LetteringAllLinesInClosedPeriods,
            DbError::LetteringIsDocument,
            DbError::LetteringLineOwnedByDocument {
                blocker: kesh_db::errors::ReversalBlocker::OwnedByInvoice,
                document_id: Some(1),
                document_label: None,
            },
            DbError::NotFound,
        ];
        for err in structurels {
            let nom = format!("{err:?}");
            let f = lettering_error_to_failed_proposal(7, err);
            assert_eq!(f.bank_transaction_id, 7, "{nom}");
            assert_eq!(f.error_code, "INTERNAL_ERROR", "{nom}");
            assert!(f.details.is_none(), "{nom}");
        }
        let f = lettering_error_to_failed_proposal(
            7,
            DbError::Sqlx(sqlx::Error::Protocol("panne".into())),
        );
        assert_eq!(f.error_code, "DATABASE_ERROR");
        assert_eq!(
            f.details,
            Some(serde_json::json!({
                "message": "erreur de base de données, détail au journal du serveur"
            })),
        );
    }
}

#[cfg(test)]
mod batch_classification_tests {
    //! Story 27-4, AC1 (#634) — la classification d'une transaction d'un lot.
    //! Codes écrits **en dur**, jamais relus d'une constante de production.
    use super::*;

    /// Partagée avec `unreject_classification_tests` (Story 28-5a).
    pub(super) fn tx(
        status: BankTransactionStatus,
        matched_entry_id: Option<i64>,
        rejected: bool,
    ) -> BankTransaction {
        let day = NaiveDate::from_ymd_opt(2026, 5, 15).unwrap();
        let at = day.and_hms_opt(12, 0, 0).unwrap();
        BankTransaction {
            id: 7,
            company_id: 1,
            import_id: 1,
            bank_account_id: 1,
            booking_date: day,
            value_date: Some(day),
            amount: Decimal::new(1000, 2),
            currency: "CHF".into(),
            reference: None,
            details: String::new(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: None,
            status,
            matched_entry_id,
            auto_match_rejected_at: rejected.then_some(at),
            version: 1,
            created_at: at,
            updated_at: at,
            counterparty_email: None,
            provider_type: None,
        }
    }

    fn code(row: Option<&BankTransaction>) -> Option<(String, Option<serde_json::Value>)> {
        classify_batch_transaction(7, row).map(|f| {
            assert_eq!(f.bank_transaction_id, 7);
            (f.error_code, f.details)
        })
    }

    #[test]
    fn absent_row_is_not_found_without_details() {
        assert_eq!(
            code(None),
            Some(("BANK_TRANSACTION_NOT_FOUND".to_string(), None))
        );
    }

    #[test]
    fn reconciled_row_is_already_reconciled() {
        let t = tx(BankTransactionStatus::Reconciled, Some(3), false);
        assert_eq!(
            code(Some(&t)),
            Some(("RECONCILIATION_ALREADY_RECONCILED".to_string(), None))
        );
    }

    #[test]
    fn rejected_pending_row_is_already_rejected() {
        let t = tx(BankTransactionStatus::Pending, None, true);
        assert_eq!(
            code(Some(&t)),
            Some(("RECONCILIATION_ALREADY_REJECTED".to_string(), None))
        );
    }

    #[test]
    fn pending_unrejected_row_is_eligible() {
        let t = tx(BankTransactionStatus::Pending, None, false);
        assert_eq!(code(Some(&t)), None);
    }

    /// Priorité : rapprochée **et** rejetée → rapprochée (tue M5).
    #[test]
    fn reconciled_and_rejected_row_is_already_reconciled() {
        let t = tx(BankTransactionStatus::Reconciled, Some(3), true);
        assert_eq!(
            code(Some(&t)),
            Some(("RECONCILIATION_ALREADY_RECONCILED".to_string(), None))
        );
    }

    /// `pending` avec `matched_entry_id` : rapprochée au sens
    /// d'`is_reconciled` (tue M16 — classification sur `status` seul). État
    /// qu'aucun chemin vivant ne produit, que la suppression d'import refuse
    /// aussi.
    #[test]
    fn pending_row_with_matched_entry_is_already_reconciled() {
        let t = tx(BankTransactionStatus::Pending, Some(3), false);
        assert_eq!(
            code(Some(&t)),
            Some(("RECONCILIATION_ALREADY_RECONCILED".to_string(), None))
        );
    }

    /// `reconciled` sans lien : rapprochée aussi (`status <> 'pending'`).
    #[test]
    fn reconciled_row_without_link_is_already_reconciled() {
        let t = tx(BankTransactionStatus::Reconciled, None, false);
        assert_eq!(
            code(Some(&t)),
            Some(("RECONCILIATION_ALREADY_RECONCILED".to_string(), None))
        );
    }

    /// AC5 — la borne de taille de lot : 500 passent, 501 sont refusés.
    #[test]
    fn batch_size_cap_is_500() {
        assert!(check_batch_size(500).is_ok());
        assert!(matches!(
            check_batch_size(501),
            Err(AppError::Validation(_))
        ));
    }

    /// AC2/AC4 — la fusion suit l'ordre donné, quelle que soit la source.
    #[test]
    fn merge_follows_the_given_order() {
        let f = |id: i64| FailedProposal {
            bank_transaction_id: id,
            // `String::from` : hors du décompte `error_code: "…"` de l'AC7.
            error_code: String::from("TEST"),
            details: None,
        };
        let mut pre = HashMap::new();
        pre.insert(9, f(9));
        pre.insert(1, f(1));
        let merged = merge_failed_in_order(&[9, 5, 1, 3], pre, vec![f(5)]);
        let ids: Vec<i64> = merged.iter().map(|x| x.bank_transaction_id).collect();
        assert_eq!(ids, vec![9, 5, 1]);
    }
}

#[cfg(test)]
mod unreject_classification_tests {
    //! Story 28-5a (#526), B8 — le classement d'une annulation de rejet.
    use super::batch_classification_tests::tx;
    use super::*;

    #[test]
    fn absent_row_is_not_found() {
        assert_eq!(classify_unreject(None), UnrejectOutcome::NotFound);
    }

    #[test]
    fn reconciled_row_is_not_rejected_even_if_marked() {
        let t = tx(BankTransactionStatus::Reconciled, Some(3), true);
        assert_eq!(classify_unreject(Some(&t)), UnrejectOutcome::NotRejected);
    }

    #[test]
    fn unmarked_row_is_not_rejected() {
        let t = tx(BankTransactionStatus::Pending, None, false);
        assert_eq!(classify_unreject(Some(&t)), UnrejectOutcome::NotRejected);
    }

    /// `pending` **avec** lien, marquée : rapprochée au sens d'`is_reconciled`
    /// (tue M18 — bras « rapprochée » sur le statut seul). État qu'aucun chemin
    /// vivant ne produit (revue de code P1, E-1).
    #[test]
    fn pending_row_with_matched_entry_is_not_rejected_even_if_marked() {
        let t = tx(BankTransactionStatus::Pending, Some(3), true);
        assert_eq!(classify_unreject(Some(&t)), UnrejectOutcome::NotRejected);
    }

    /// `reconciled` **sans** lien, marquée : rapprochée aussi
    /// (`status <> 'pending'` ; tue M19 — bras « rapprochée » sur le lien seul).
    #[test]
    fn reconciled_row_without_link_is_not_rejected_even_if_marked() {
        let t = tx(BankTransactionStatus::Reconciled, None, true);
        assert_eq!(classify_unreject(Some(&t)), UnrejectOutcome::NotRejected);
    }

    #[test]
    fn rejected_row_is_unrejected() {
        let t = tx(BankTransactionStatus::Pending, None, true);
        assert_eq!(classify_unreject(Some(&t)), UnrejectOutcome::Unrejected);
    }
}

#[cfg(test)]
mod non_credit_settlement_tests {
    //! Story 28-6 (#482, AC3) — la garde de sens d'`accept_one_invoice`.
    //! Codes et raisons écrits en dur, jamais relus de la production.
    use super::*;
    use rust_decimal_macros::dec;

    /// Le refus attendu, champ par champ.
    fn assert_refused(amount: Decimal, reason: &str) {
        let refusal = refuse_non_credit_settlement(42, amount)
            .unwrap_or_else(|| panic!("{amount} devait être refusé"));
        assert_eq!(
            refusal.bank_transaction_id, 42,
            "identifiant reporté tel quel"
        );
        assert_eq!(refusal.error_code, "RECONCILIATION_TRANSACTION_NOT_CREDIT");
        assert_eq!(
            refusal.details,
            Some(serde_json::json!({ "reason": reason, "transactionAmount": amount })),
        );
    }

    #[test]
    fn a_debit_is_refused() {
        assert_refused(dec!(-100.00), "debit_transaction");
    }

    #[test]
    fn the_smallest_debit_is_refused() {
        assert_refused(dec!(-0.01), "debit_transaction");
    }

    #[test]
    fn a_zero_amount_is_refused() {
        assert_refused(dec!(0.00), "zero_amount_transaction");
    }

    /// Défense en profondeur (C-28-6-12) : la base ne rend jamais `-0.00`,
    /// mais la fonction ne doit pas le classer en débit.
    #[test]
    fn a_negative_zero_is_a_zero_amount_not_a_debit() {
        // ⚠️ `dec!(-0.00)` ne donne PAS un zéro négatif : le macro le
        // normalise, et la précondition ci-dessous l'a montré au premier run
        // (C-28-6-15). Le bit de signe se pose donc explicitement.
        let mut negative_zero = Decimal::new(0, 2);
        negative_zero.set_sign_negative(true);
        // Précondition : sans elle, ce cas serait un doublon de 0.00 et
        // passerait à vide.
        assert!(negative_zero.is_sign_negative(), "montage : zéro négatif");
        assert!(negative_zero.is_zero());
        assert_refused(negative_zero, "zero_amount_transaction");
    }

    #[test]
    fn the_smallest_credit_is_not_refused() {
        assert!(refuse_non_credit_settlement(42, dec!(0.01)).is_none());
    }

    #[test]
    fn an_ordinary_credit_is_not_refused() {
        assert!(refuse_non_credit_settlement(7, dec!(100.00)).is_none());
    }

    #[test]
    fn the_transaction_id_is_carried_as_given() {
        let refusal = refuse_non_credit_settlement(987_654, dec!(-1.00)).unwrap();
        assert_eq!(refusal.bank_transaction_id, 987_654);
    }
}

/// Story 29-3 (#527) — l'ordre des candidates d'une proposition.
///
/// Les entrées et les sorties sont écrites en dur, jamais relues de la
/// production. Plusieurs entrées (règle en tête, facture sans signal) ne
/// sortent pas de `get_proposals` : elles éprouvent la règle de
/// [`order_candidates`], qui ne suppose rien de l'ordre reçu.
#[cfg(test)]
mod candidate_order_tests {
    use super::*;

    /// Facture d'identifiant `id`, sous-scores montant, référence, contact ;
    /// total = la somme pondérée de `matching.rs`.
    fn f(id: i64, amount: f64, reference: f64, contact: f64) -> ReconciliationCandidate {
        ReconciliationCandidate {
            candidate_type: CandidateType::Invoice,
            invoice_id: Some(id),
            supplier_invoice_id: None,
            contact_name: None,
            invoice_number: Some(format!("F-{id}")),
            internal_number: None,
            invoice_amount: Some("100".to_string()),
            invoice_total_ttc: None,
            invoice_date: None,
            unpaid_reminder_fees: None,
            due_date: None,
            contact_id: None,
            client_number: None,
            contact_city: None,
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
            lease_abandoned_count: None,
            open_rents: Vec::new(),
            past_payment_window: false,
            rent_payer: RentPayer::Unknown,
            rule_id: None,
            rule_label: None,
            rule_match_type: None,
            counterparty_account_id: None,
            counterparty_account_name: None,
            score: MatchScore {
                total: 0.50 * amount + 0.40 * reference + 0.10 * contact,
                amount_score: amount,
                reference_score: reference,
                contact_score: contact,
            },
            vat: None,
            vat_liability: None,
        }
    }

    /// La règle d'affectation, au score conventionnel de 1,0.
    fn r() -> ReconciliationCandidate {
        ReconciliationCandidate {
            candidate_type: CandidateType::Rule,
            invoice_id: None,
            supplier_invoice_id: None,
            contact_name: None,
            invoice_number: None,
            internal_number: None,
            invoice_amount: None,
            invoice_total_ttc: None,
            invoice_date: None,
            unpaid_reminder_fees: None,
            due_date: None,
            contact_id: None,
            client_number: None,
            contact_city: None,
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
            lease_abandoned_count: None,
            open_rents: Vec::new(),
            past_payment_window: false,
            rent_payer: RentPayer::Unknown,
            rule_id: Some(7),
            rule_label: Some("Règle".to_string()),
            rule_match_type: Some("counterparty_contains".to_string()),
            counterparty_account_id: Some(3000),
            counterparty_account_name: Some("3000 Ventes".to_string()),
            score: MatchScore {
                total: 1.0,
                amount_score: 0.0,
                reference_score: 0.0,
                contact_score: 0.0,
            },
            vat: None,
            vat_liability: None,
        }
    }

    /// Identifiant lisible : `Some(id)` d'une facture, `None` de la règle.
    fn ids(candidates: &[ReconciliationCandidate]) -> Vec<Option<i64>> {
        candidates.iter().map(|c| c.invoice_id).collect()
    }

    fn ordered(mut candidates: Vec<ReconciliationCandidate>) -> Vec<Option<i64>> {
        order_candidates(&mut candidates);
        ids(&candidates)
    }

    const R: Option<i64> = None;

    #[test]
    fn cas_1_the_production_order_is_kept() {
        assert_eq!(ordered(vec![f(1, 0.0, 0.0, 1.0), r()]), vec![Some(1), R]);
    }

    #[test]
    fn cas_2_a_rule_ahead_goes_behind_an_identified_invoice() {
        assert_eq!(ordered(vec![r(), f(1, 0.0, 0.0, 1.0)]), vec![Some(1), R]);
    }

    #[test]
    fn cas_3_input_order_is_kept_within_rank_0() {
        assert_eq!(
            ordered(vec![r(), f(1, 0.0, 1.0, 0.0), f(2, 0.0, 0.5, 0.0)]),
            vec![Some(1), Some(2), R]
        );
    }

    #[test]
    fn cas_4_an_ordered_list_is_unchanged() {
        assert_eq!(
            ordered(vec![f(1, 0.0, 0.5, 1.0), f(2, 0.0, 0.5, 0.0), r()]),
            vec![Some(1), Some(2), R]
        );
    }

    #[test]
    fn cas_5_an_invoice_without_signal_goes_behind_the_rule() {
        assert_eq!(ordered(vec![f(1, 0.0, 0.0, 0.0), r()]), vec![R, Some(1)]);
    }

    #[test]
    fn cas_6_the_three_ranks() {
        assert_eq!(
            ordered(vec![r(), f(3, 0.0, 0.0, 1.0), f(4, 0.0, 0.0, 0.0)]),
            vec![Some(3), R, Some(4)]
        );
    }

    #[test]
    fn cas_7_invoices_alone_with_exact_amount_are_unchanged() {
        assert_eq!(
            ordered(vec![f(2, 1.0, 1.0, 0.0), f(1, 1.0, 0.0, 0.0)]),
            vec![Some(2), Some(1)]
        );
    }

    #[test]
    fn cas_8_equal_scores_within_rank_0_are_not_reordered() {
        assert_eq!(
            ordered(vec![f(5, 0.0, 0.0, 1.0), f(3, 0.0, 0.0, 1.0)]),
            vec![Some(5), Some(3)]
        );
    }

    #[test]
    fn cas_9_a_lone_rule_and_an_empty_list() {
        assert_eq!(ordered(vec![r()]), vec![R]);
        assert_eq!(ordered(vec![]), Vec::<Option<i64>>::new());
    }

    #[test]
    fn cas_10_candidate_rank_directly() {
        assert_eq!(candidate_rank(&f(1, 1.0, 0.0, 0.0)), 0);
        assert_eq!(candidate_rank(&f(1, 0.0, 1.0, 0.0)), 0);
        assert_eq!(candidate_rank(&f(1, 0.0, 0.5, 0.0)), 0);
        assert_eq!(candidate_rank(&f(1, 0.0, 0.0, 1.0)), 0);
        assert_eq!(candidate_rank(&f(1, 0.0, 0.0, 0.0)), 2);
        assert_eq!(candidate_rank(&r()), 1);
    }

    /// M6 : 51 éléments — le plafond de 50 factures du dépôt (`LIMIT 50`)
    /// plus la règle — pour qu'un tri instable ait de quoi se trahir.
    #[test]
    fn cas_11_stability_at_a_realistic_size() {
        let mut input = vec![r()];
        input.extend((1..=49).rev().map(|id| f(id, 0.0, 0.0, 1.0)));
        input.push(f(50, 0.0, 0.0, 0.0));

        let mut expected: Vec<Option<i64>> = (1..=49).rev().map(Some).collect();
        expected.push(R);
        expected.push(Some(50));

        assert_eq!(ordered(input), expected);
    }

    /// Une facture fournisseur d'identifiant `id` : `invoice_id` reste nul,
    /// l'identifiant lisible des tests est porté par `supplier_invoice_id`.
    fn s(id: i64, amount: f64, reference: f64, contact: f64) -> ReconciliationCandidate {
        let mut c = f(id, amount, reference, contact);
        c.candidate_type = CandidateType::SupplierInvoice;
        c.invoice_id = None;
        c.supplier_invoice_id = Some(id);
        c
    }

    /// T-b14 (Story 30-1b, AC-b5) — une facture **fournisseur** suit la
    /// priorité écrite d'une facture client : à signal, devant la règle
    /// (M-b11) ; sans signal, derrière.
    #[test]
    fn t_b14_a_supplier_invoice_with_a_signal_goes_before_the_rule() {
        let order = |input: Vec<ReconciliationCandidate>| {
            let mut v = input;
            order_candidates(&mut v);
            v.iter()
                .map(|c| c.supplier_invoice_id.or(c.invoice_id))
                .collect::<Vec<_>>()
        };
        assert_eq!(order(vec![r(), s(9, 1.0, 0.0, 0.0)]), vec![Some(9), R]);
        assert_eq!(order(vec![r(), s(9, 0.0, 0.0, 1.0)]), vec![Some(9), R]);
        assert_eq!(order(vec![s(9, 0.0, 0.0, 0.0), r()]), vec![R, Some(9)]);
        assert_eq!(candidate_rank(&s(9, 1.0, 1.0, 0.0)), 0);
        assert_eq!(candidate_rank(&s(9, 0.0, 0.0, 0.0)), 2);
    }

    /// Une candidate `vat_liability` (Story tva4b-4) : poids 0,40 montant,
    /// 0,60 référence ; identifiée par `rule_id` dans ces seuls tests.
    fn v(id: i64, amount: f64, reference: f64) -> ReconciliationCandidate {
        let mut c = f(id, amount, reference, 0.0);
        c.candidate_type = CandidateType::VatLiability;
        c.invoice_id = None;
        c.invoice_number = None;
        c.rule_id = Some(id);
        c.score.total = 0.40 * amount + 0.60 * reference;
        c
    }

    /// Libellé lisible : `F<id>`, `S<id>`, `V<id>`, `R`.
    fn labels(candidates: &[ReconciliationCandidate]) -> Vec<String> {
        candidates
            .iter()
            .map(|c| match c.candidate_type {
                CandidateType::Invoice => format!("F{}", c.invoice_id.unwrap()),
                CandidateType::SupplierInvoice => format!("S{}", c.supplier_invoice_id.unwrap()),
                CandidateType::VatLiability => format!("V{}", c.rule_id.unwrap()),
                CandidateType::Rule => "R".to_string(),
            })
            .collect()
    }

    /// T-11 (Story tva4b-4, AC-6) — l'ordre par (rang, score décroissant) :
    /// les listes d'avant la story sont inchangées (les cas 1 à 11 et T-b14
    /// ci-dessus, tous verts), une `vat_liability` à 1,00 passe devant une
    /// facture fournisseur au seul montant, une `vat_liability` au seul
    /// montant derrière ; la règle reste derrière toute `vat_liability`.
    #[test]
    fn t11_vat_liability_ordering() {
        let order = |input: Vec<ReconciliationCandidate>| {
            let mut c = input;
            order_candidates(&mut c);
            labels(&c)
        };
        // Liste de production d'avant la story : inchangée.
        assert_eq!(
            order(vec![s(1, 1.0, 1.0, 0.0), s(2, 1.0, 0.0, 0.0), r()]),
            vec!["S1", "S2", "R"]
        );
        assert_eq!(
            order(vec![s(2, 1.0, 0.0, 0.0), r(), v(5, 1.0, 1.0)]),
            vec!["V5", "S2", "R"]
        );
        assert_eq!(
            order(vec![s(2, 1.0, 0.0, 0.0), r(), v(5, 1.0, 0.0)]),
            vec!["S2", "V5", "R"]
        );
        assert_eq!(order(vec![r(), v(6, 0.0, 1.0)]), vec!["V6", "R"]);
        assert_eq!(candidate_rank(&v(6, 1.0, 0.0)), 0);
        assert_eq!(candidate_rank(&v(6, 0.0, 1.0)), 0);
    }
}

/// Story 30-1b (#686, AC-b7) — T-b21 : la garde de sens côté **fournisseur**
/// (`refuse_wrong_direction`, sens `Debit`). Codes et raisons en dur.
#[cfg(test)]
mod debit_settlement_tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn refused(amount: Decimal) -> Option<FailedProposal> {
        refuse_wrong_direction(42, amount, SettlementDirection::Debit)
    }

    fn assert_refused(amount: Decimal, reason: &str) {
        let refusal = refused(amount).unwrap_or_else(|| panic!("{amount} devait être refusé"));
        assert_eq!(refusal.bank_transaction_id, 42);
        assert_eq!(refusal.error_code, "RECONCILIATION_TRANSACTION_NOT_DEBIT");
        assert_eq!(
            refusal.details,
            Some(serde_json::json!({ "reason": reason, "transactionAmount": amount })),
        );
    }

    #[test]
    fn a_credit_is_refused() {
        assert_refused(dec!(100.00), "credit_transaction");
        assert_refused(dec!(0.01), "credit_transaction");
    }

    #[test]
    fn a_zero_amount_is_refused() {
        assert_refused(dec!(0.00), "zero_amount_transaction");
    }

    /// `-0.00` est un montant nul, pas un débit (M-b13 : `is_sign_negative()`).
    #[test]
    fn a_negative_zero_is_a_zero_amount_not_a_debit() {
        let mut negative_zero = Decimal::new(0, 2);
        negative_zero.set_sign_negative(true);
        assert!(negative_zero.is_sign_negative(), "montage : zéro négatif");
        assert_refused(negative_zero, "zero_amount_transaction");
    }

    #[test]
    fn a_debit_is_not_refused() {
        assert!(refused(dec!(-0.01)).is_none());
        assert!(refused(dec!(-1500.00)).is_none());
    }
}

/// Revue de code P1 de la 37-3a — `fx_failed_proposal` rend la **même forme**
/// de `details` que la réponse HTTP (`errors.rs`) pour `MULTI_CURRENCY_DISABLED`.
#[cfg(test)]
mod fx_failed_proposal_tests {
    use super::*;

    #[test]
    fn multi_currency_disabled_details_match_the_http_response() {
        let avec = fx_failed_proposal(
            7,
            &DbError::MultiCurrencyDisabled {
                fiscal_year_id: Some(3),
            },
        )
        .expect("refus FX");
        assert_eq!(avec.error_code, "MULTI_CURRENCY_DISABLED");
        assert_eq!(avec.details, Some(serde_json::json!({ "fiscalYearId": 3 })));
        let sans = fx_failed_proposal(
            7,
            &DbError::MultiCurrencyDisabled {
                fiscal_year_id: None,
            },
        )
        .expect("refus FX");
        assert_eq!(sans.details, Some(serde_json::json!({})));
    }
}

/// Story 108-1 (#936, AC1, AC6) — une panne de base d'une proposition ne
/// recopie jamais son texte dans `failed[]` : `DATABASE_ERROR`, un
/// `details.message` **fixe**, le détail au journal. Le texte attendu est
/// écrit **en dur** ici, jamais relu de la constante de production (sinon les
/// deux côtés sortiraient de la même source).
#[cfg(test)]
pub(crate) mod database_error_tests {
    use super::*;

    /// La chaîne témoin glissée dans chaque erreur interne.
    pub(crate) const TEMOIN: &str = "secret-interne-xyz";

    /// Les deux formes d'erreur interne d'AC1 : une erreur SQLx et une
    /// contrainte violée, chacune portant le témoin.
    pub(crate) fn erreurs_internes() -> Vec<DbError> {
        vec![
            DbError::Sqlx(sqlx::Error::Protocol(TEMOIN.into())),
            DbError::UniqueConstraintViolation(format!("uq_bank_tx ({TEMOIN})")),
        ]
    }

    /// AC1 : code `DATABASE_ERROR`, `details` égal au littéral fixe et à lui
    /// seul, témoin absent du JSON sérialisé.
    pub(crate) fn assert_panne_sans_fuite(f: &FailedProposal, bank_transaction_id: i64) {
        assert_eq!(f.bank_transaction_id, bank_transaction_id);
        assert_eq!(f.error_code, "DATABASE_ERROR");
        assert_eq!(
            f.details,
            Some(serde_json::json!({
                "message": "erreur de base de données, détail au journal du serveur"
            })),
        );
        let json = serde_json::to_string(f).expect("sérialisable");
        assert!(!json.contains(TEMOIN), "fuite : {json}");
    }

    #[test]
    fn le_constructeur_rend_un_message_fixe() {
        for err in erreurs_internes() {
            let f = database_error_failed_proposal(7, "test : constructeur", &err);
            assert_panne_sans_fuite(&f, 7);
        }
    }

    #[test]
    fn project_error_to_failed_proposal_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let f = project_error_to_failed_proposal(7, Some(3), err);
            assert_panne_sans_fuite(&f, 7);
        }
    }

    /// Story 87-2a × 108-1 (reprise de la 0.28.0) : une panne de base pendant le
    /// transfert de la TVA différée ne recopie pas le texte de l'erreur.
    #[test]
    fn vat_transfer_failed_proposal_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let jour = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
            let f = vat_transfer_failed_proposal(7, jour, err);
            assert_panne_sans_fuite(&f, 7);
        }
    }

    /// Story 87-2a × 108-1 (reprise de la 0.28.0) : idem pour le compte de TVA
    /// du transfert.
    #[test]
    fn vat_transfer_account_failed_proposal_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let f = vat_transfer_account_failed_proposal(7, err);
            assert_panne_sans_fuite(&f, 7);
        }
    }

    #[test]
    fn classify_db_error_to_failed_proposal_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let f = lettering_error_to_failed_proposal(7, err);
            assert_panne_sans_fuite(&f, 7);
        }
        for err in erreurs_internes() {
            let f = classify_db_error_to_failed_proposal(7, err, "test : groupe");
            assert_panne_sans_fuite(&f, 7);
        }
    }

    #[test]
    fn claim_account_failed_proposal_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let f = claim_account_failed_proposal(7, err, Some(2));
            assert_panne_sans_fuite(&f, 7);
        }
    }

    #[test]
    fn supplier_payment_error_to_failed_proposal_ne_recopie_pas_l_erreur() {
        let date = NaiveDate::from_ymd_opt(2026, 3, 1).unwrap();
        for err in erreurs_internes() {
            let f = supplier_payment_error_to_failed_proposal(7, 2, Some(3), date, err);
            assert_panne_sans_fuite(&f, 7);
        }
    }

    #[test]
    fn counterparty_entry_refusal_ne_recopie_pas_l_erreur() {
        for err in erreurs_internes() {
            let f = counterparty_entry_refusal(7, &err);
            assert_panne_sans_fuite(&f, 7);
        }
    }

    /// AC6 — les refus métier gardent leurs `details` contextuels.
    #[test]
    fn les_refus_metier_gardent_leurs_details() {
        let f = project_error_to_failed_proposal(
            7,
            Some(3),
            DbError::IllegalStateTransition("le projet analytique est archivé".into()),
        );
        assert_eq!(f.error_code, "PROJECT_ARCHIVED");
        assert_eq!(
            f.details,
            Some(serde_json::json!({
                "projectId": 3,
                "message": "le projet analytique est archivé"
            })),
        );
        let f = project_error_to_failed_proposal(
            7,
            None,
            DbError::AccountFrozen {
                account_id: 11,
                account_number: "1020".into(),
                level: kesh_core::accounting::freezes::FreezeLevel::Full,
                frozen_through: NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
                attempted: NaiveDate::from_ymd_opt(2025, 6, 30).unwrap(),
            },
        );
        assert_eq!(f.error_code, "ACCOUNT_FROZEN");
        assert_eq!(
            f.details,
            Some(serde_json::json!({
                "accountId": 11,
                "accountNumber": "1020",
                "level": "full",
                "frozenThrough": "2025-12-31",
                "attempted": "2025-06-30",
            })),
        );
    }
}

#[cfg(test)]
mod libelle_manuel_tests {
    //! Story 110-6 (#935) — libellé par défaut d'une écriture manuelle.
    use super::*;

    fn corps(description: Option<&str>) -> ManualMatchBody {
        ManualMatchBody {
            bank_account_id: 1,
            bank_transaction_id: 1,
            counterparty_account_id: 1,
            description: description.map(str::to_string),
            value_date: None,
            project_id: None,
            acknowledged_entry_ids: None,
        }
    }

    #[test]
    fn la_saisie_est_normalisee_par_trim() {
        assert_eq!(description_saisie(&corps(None)), None);
        assert_eq!(description_saisie(&corps(Some(""))), None);
        assert_eq!(description_saisie(&corps(Some("   \n"))), None);
        assert_eq!(description_saisie(&corps(Some(&" ".repeat(201)))), None);
        assert_eq!(description_saisie(&corps(Some("  Loyer  "))), Some("Loyer"));
    }

    #[test]
    fn le_defaut_est_le_texte_du_releve() {
        assert_eq!(libelle_par_defaut("  Frais de tenue  "), "Frais de tenue");
        assert_eq!(libelle_par_defaut("L1\nL2"), "L1\nL2");
    }

    #[test]
    fn sans_texte_le_defaut_est_la_constante() {
        assert_eq!(libelle_par_defaut(""), "Rapprochement manuel");
        assert_eq!(libelle_par_defaut(" \n\t "), "Rapprochement manuel");
    }

    #[test]
    fn le_defaut_est_borne_en_caracteres() {
        let long = "é".repeat(600);
        let l = libelle_par_defaut(&long);
        assert_eq!(l.chars().count(), 200);
        assert!(l.chars().all(|c| c == 'é'));
        assert_eq!(libelle_par_defaut(&"a".repeat(200)).chars().count(), 200);
        // Une coupe qui tombe sur un blanc ne laisse pas de blanc final.
        let l = libelle_par_defaut(&format!("{} {}", "a".repeat(199), "b".repeat(50)));
        assert_eq!(l, "a".repeat(199));
    }
}

/// Story 116-6 (#223, AC-4) — la règle de la ligne en attente d'un geste.
#[cfg(test)]
mod row_review_tests {
    use super::*;

    /// Une facture du client `contact`, aux sous-scores montant, référence, nom.
    fn f(contact: i64, amount: f64, reference: f64, name: f64) -> ReconciliationCandidate {
        ReconciliationCandidate {
            candidate_type: CandidateType::Invoice,
            invoice_id: Some(contact * 10),
            supplier_invoice_id: None,
            contact_name: None,
            invoice_number: None,
            internal_number: None,
            invoice_amount: Some("100".to_string()),
            invoice_total_ttc: None,
            invoice_date: None,
            unpaid_reminder_fees: None,
            due_date: None,
            contact_id: Some(contact),
            client_number: None,
            contact_city: None,
            lease_id: None,
            lease_kind: None,
            lease_period_start: None,
            lease_period_end: None,
            lease_abandoned_count: None,
            open_rents: Vec::new(),
            past_payment_window: false,
            rent_payer: RentPayer::Unknown,
            rule_id: None,
            rule_label: None,
            rule_match_type: None,
            counterparty_account_id: None,
            counterparty_account_name: None,
            score: MatchScore {
                total: 0.50 * amount + 0.40 * reference + 0.10 * name,
                amount_score: amount,
                reference_score: reference,
                contact_score: name,
            },
            vat: None,
            vat_liability: None,
        }
    }

    const CONFIRM: Option<ProposalReview> = Some(ProposalReview {
        kind: ReviewKind::Confirm,
        reason: ReviewReason::DoubtfulName,
    });
    const CHOOSE: Option<ProposalReview> = Some(ProposalReview {
        kind: ReviewKind::Choose,
        reason: ReviewReason::SeveralCustomers,
    });

    #[test]
    fn nom_douteux_a_confirmer() {
        assert_eq!(row_review(&[f(1, 1.0, 0.0, 0.5)]), CONFIRM);
        assert_eq!(row_review(&[f(1, 0.0, 0.0, 0.5)]), CONFIRM);
        // Un fragment de numéro ne désigne pas la facture : le doute reste.
        assert_eq!(row_review(&[f(1, 1.0, 0.5, 0.5)]), CONFIRM);
        assert_eq!(
            serde_json::to_value(CONFIRM).unwrap(),
            serde_json::json!({ "kind": "confirm", "reason": "doubtful_name" })
        );
    }

    #[test]
    fn nom_ferme_rien() {
        assert_eq!(row_review(&[f(1, 1.0, 0.0, 1.0)]), None);
        assert_eq!(row_review(&[f(1, 1.0, 0.0, 0.0)]), None);
        assert_eq!(row_review(&[]), None);
    }

    #[test]
    fn numero_ou_qrr_leve_le_doute() {
        assert_eq!(row_review(&[f(1, 1.0, 1.0, 0.5)]), None);
        assert_eq!(
            row_review(&[f(1, 1.0, 1.0, 1.0), f(2, 1.0, 0.0, 1.0)]),
            None
        );
    }

    #[test]
    fn homonymes_choix() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 0.5), f(2, 1.0, 0.0, 0.5)]),
            CHOOSE
        );
        assert_eq!(
            serde_json::to_value(CHOOSE).unwrap(),
            serde_json::json!({ "kind": "choose", "reason": "several_customers" })
        );
    }

    #[test]
    fn homonymes_fermes_choix() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 1.0), f(2, 1.0, 0.0, 1.0)]),
            CHOOSE
        );
    }

    /// « Martin » et « Martin Dupont » : ferme pour l'un, douteux pour l'autre,
    /// dans les deux ordres.
    #[test]
    fn nom_contenu_dans_un_autre_choix() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 1.0), f(2, 1.0, 0.0, 0.5)]),
            CHOOSE
        );
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 0.5), f(2, 0.0, 0.0, 1.0)]),
            CHOOSE
        );
    }

    #[test]
    fn autre_client_non_reconnu_rien() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 1.0), f(2, 1.0, 0.0, 0.0)]),
            None
        );
        // La première n'est pas reconnue par son nom : comme aujourd'hui.
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 0.0), f(2, 0.0, 0.0, 1.0)]),
            None
        );
    }

    #[test]
    fn meme_contact_deux_factures_rien() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 1.0), f(1, 1.0, 0.0, 1.0)]),
            None
        );
    }

    #[test]
    fn homonyme_d_un_autre_montant_choix() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 1.0), f(2, 0.0, 0.0, 1.0)]),
            CHOOSE
        );
    }

    /// Hors facture client en tête : une facture fournisseur ne demande rien.
    #[test]
    fn hors_facture_client_rien() {
        let mut supplier = f(1, 1.0, 0.0, 0.5);
        supplier.candidate_type = CandidateType::SupplierInvoice;
        assert_eq!(row_review(&[supplier, f(2, 1.0, 0.0, 1.0)]), None);
    }

    // ----- Story 116-2b (#223) — les loyers ambigus -----

    const UNCERTAIN: Option<ProposalReview> = Some(ProposalReview {
        kind: ReviewKind::Choose,
        reason: ReviewReason::RentUncertain,
    });
    const OLD_RENT: Option<ProposalReview> = Some(ProposalReview {
        kind: ReviewKind::Confirm,
        reason: ReviewReason::OldRentUnknownPayer,
    });

    /// Un loyer du bail `lease` et du client `contact`.
    fn l(
        contact: i64,
        lease: i64,
        amount: f64,
        reference: f64,
        name: f64,
    ) -> ReconciliationCandidate {
        ReconciliationCandidate {
            lease_id: Some(lease),
            lease_kind: Some(LeaseKind::Rent),
            ..f(contact, amount, reference, name)
        }
    }

    #[test]
    fn mois_ordinaire_dix_loyers_egaux_rien() {
        let mut lignes = vec![l(1, 1, 1.0, 0.0, 1.0)];
        lignes.extend((2..12).map(|i| l(i, i, 1.0, 0.0, 0.0)));
        assert_eq!(row_review(&lignes), None);
    }

    #[test]
    fn loyer_partiel_et_place_de_parc_exacte_rien() {
        assert_eq!(
            row_review(&[l(1, 2, 1.0, 0.0, 1.0), l(1, 1, 0.0, 0.0, 1.0)]),
            None
        );
    }

    #[test]
    fn loyers_du_meme_bail_pas_de_choix() {
        for name in [1.0, 0.0] {
            let loyer = || l(1, 1, 1.0, 0.0, name);
            assert_eq!(row_review(&[loyer(), loyer(), loyer(), loyer()]), None);
        }
        // Au nom douteux : le client se confirme, le mois ne se choisit pas.
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 0.5), l(1, 1, 1.0, 0.0, 0.5)]),
            CONFIRM
        );
    }

    #[test]
    fn locataire_reconnu_loyer_et_autre_facture_choix() {
        let (loyer, autre) = (|| l(1, 1, 1.0, 0.0, 1.0), || f(1, 1.0, 0.0, 1.0));
        assert_eq!(row_review(&[loyer(), autre()]), UNCERTAIN);
        assert_eq!(row_review(&[autre(), loyer()]), UNCERTAIN);
        assert_eq!(
            serde_json::to_value(UNCERTAIN).unwrap(),
            serde_json::json!({ "kind": "choose", "reason": "rent_uncertain" })
        );
    }

    /// Le loyer porte un fragment de numéro, une facture ordinaire le nom ferme.
    #[test]
    fn nom_ferme_derriere_un_fragment_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.5, 0.0), f(2, 1.0, 0.0, 1.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn nom_ferme_a_trois_centimes_derriere_un_exact_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 0.0), l(2, 2, 0.0, 0.0, 1.0)]),
            UNCERTAIN
        );
    }

    /// Même bail : l'exception ne vaut que si la première est au meilleur rang.
    #[test]
    fn mois_designe_par_son_numero_derriere_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 1.0), l(1, 1, 0.0, 1.0, 1.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn payeur_inconnu_deux_baux_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 0.0), l(2, 2, 1.0, 0.0, 0.0)]),
            UNCERTAIN
        );
        // Deux baux du même locataire.
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 1.0), l(1, 2, 1.0, 0.0, 1.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn un_loyer_et_une_facture_ordinaire_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 0.0), f(2, 1.0, 0.0, 0.0)]),
            UNCERTAIN
        );
        assert_eq!(
            row_review(&[f(2, 1.0, 0.0, 0.0), l(1, 1, 1.0, 0.0, 0.0)]),
            UNCERTAIN
        );
        // Un décompte de charges du même bail n'est pas un loyer.
        let mut decompte = l(1, 1, 1.0, 0.0, 0.0);
        decompte.lease_kind = Some(LeaseKind::Statement);
        assert_eq!(row_review(&[l(1, 1, 1.0, 0.0, 0.0), decompte]), UNCERTAIN);
    }

    #[test]
    fn meme_bail_et_une_facture_ordinaire_choix() {
        assert_eq!(
            row_review(&[
                l(1, 1, 1.0, 0.0, 0.0),
                l(1, 1, 1.0, 0.0, 0.0),
                f(2, 1.0, 0.0, 0.0)
            ]),
            UNCERTAIN
        );
    }

    #[test]
    fn nom_douteux_parmi_dix_loyers_confirmation() {
        let mut lignes = vec![l(1, 1, 1.0, 0.0, 0.5)];
        lignes.extend((2..12).map(|i| l(i, i, 1.0, 0.0, 0.0)));
        assert_eq!(row_review(&lignes), CONFIRM);
    }

    /// Le choix passe avant la confirmation.
    #[test]
    fn nom_douteux_et_numero_d_une_autre_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 0.5), l(2, 2, 0.0, 1.0, 0.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn plusieurs_clients_passe_avant_la_regle_des_loyers() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 1.0), l(2, 2, 1.0, 0.0, 1.0)]),
            CHOOSE
        );
    }

    #[test]
    fn meme_bail_autre_client_choix() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.0, 0.0), l(2, 1, 1.0, 0.0, 0.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn meme_bail_fragment_propose_le_mois_designe() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.5, 1.0), l(1, 1, 1.0, 0.0, 1.0)]),
            None
        );
    }

    #[test]
    fn loyer_partiel_reconnu_derriere_un_montant_exact_choix() {
        assert_eq!(
            row_review(&[f(2, 1.0, 0.0, 0.0), l(1, 1, 0.0, 0.0, 1.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn numero_complet_exact_rien() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 1.0, 0.0), l(2, 2, 1.0, 0.0, 1.0)]),
            None
        );
    }

    #[test]
    fn loyer_du_mois_payeur_inconnu_seul_rien() {
        assert_eq!(row_review(&[l(1, 1, 1.0, 0.0, 0.0)]), None);
    }

    /// Les 30 et 31 jours, et les rappels, se jugent sur la base :
    /// `avril_non_valide_mars_seul_candidat`.
    #[test]
    fn vieux_loyer_payeur_inconnu_confirmation() {
        let vieux = |reference, name| ReconciliationCandidate {
            past_payment_window: true,
            ..l(1, 1, 1.0, reference, name)
        };
        assert_eq!(row_review(&[vieux(0.0, 0.0)]), OLD_RENT);
        assert_eq!(row_review(&[vieux(0.5, 0.0)]), OLD_RENT, "fragment");
        assert_eq!(row_review(&[vieux(1.0, 0.0)]), None, "numéro complet");
        assert_eq!(row_review(&[vieux(0.0, 1.0)]), None, "nom ferme");
        assert_eq!(row_review(&[vieux(0.0, 0.5)]), CONFIRM, "nom douteux");
        assert_eq!(
            row_review(&[vieux(0.0, 0.0), l(1, 1, 1.0, 0.0, 0.0)]),
            OLD_RENT,
            "même bail"
        );
        assert_eq!(
            row_review(&[vieux(0.0, 0.0), l(2, 2, 1.0, 0.0, 0.0)]),
            UNCERTAIN,
            "le choix d'abord"
        );
        assert_eq!(
            serde_json::to_value(OLD_RENT).unwrap(),
            serde_json::json!({ "kind": "confirm", "reason": "old_rent_unknown_payer" })
        );
    }

    /// Un début commun à deux numéros ne distingue pas deux loyers.
    #[test]
    fn prefixe_commun_n_est_pas_un_indice() {
        assert_eq!(
            row_review(&[l(1, 1, 1.0, 0.5, 0.0), l(2, 2, 1.0, 0.0, 0.0)]),
            UNCERTAIN
        );
    }

    #[test]
    fn factures_ordinaires_seules_pas_de_choix() {
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 0.0), f(2, 1.0, 0.0, 0.0)]),
            None
        );
        // Un loyer hors du meilleur rang ne dispute rien.
        assert_eq!(
            row_review(&[f(1, 1.0, 0.0, 1.0), l(2, 2, 1.0, 0.0, 0.0)]),
            None
        );
    }

    // ----- Story 116-2c (#223) — qui paie le loyer -----

    const OTHER_CUSTOMER: Option<ProposalReview> = Some(ProposalReview {
        kind: ReviewKind::Confirm,
        reason: ReviewReason::RentOtherCustomer,
    });

    /// Le loyer, au verdict `payer`.
    fn paye(payer: RentPayer, loyer: ReconciliationCandidate) -> ReconciliationCandidate {
        ReconciliationCandidate {
            rent_payer: payer,
            ..loyer
        }
    }

    fn rossi() -> RentPayer {
        RentPayer::OtherCustomer("Marc Rossi".to_string())
    }

    #[test]
    fn loyer_paye_par_un_autre_client_confirmation() {
        // Le nom du locataire, même reconnu, ne l'emporte plus : le verdict a comparé.
        for name in [0.0, 1.0] {
            let loyer = || l(1, 1, 1.0, 0.0, name);
            assert_eq!(row_review(&[paye(rossi(), loyer())]), OTHER_CUSTOMER);
            assert_eq!(
                row_review(&[paye(rossi(), loyer()), loyer()]),
                OTHER_CUSTOMER,
                "deux mois du même bail"
            );
        }
        assert_eq!(
            serde_json::to_value(OTHER_CUSTOMER).unwrap(),
            serde_json::json!({ "kind": "confirm", "reason": "rent_other_customer" })
        );
    }

    #[test]
    fn autre_client_et_numero_complet_rien() {
        assert_eq!(row_review(&[paye(rossi(), l(1, 1, 1.0, 1.0, 0.0))]), None);
    }

    #[test]
    fn autre_client_et_vieux_loyer_raison_neuve() {
        let vieux = ReconciliationCandidate {
            past_payment_window: true,
            ..l(1, 1, 1.0, 0.0, 0.0)
        };
        assert_eq!(row_review(&[paye(rossi(), vieux)]), OTHER_CUSTOMER);
    }

    #[test]
    fn autre_client_et_loyer_dispute_choix() {
        assert_eq!(
            row_review(&[
                paye(rossi(), l(1, 1, 1.0, 0.0, 0.0)),
                l(2, 2, 1.0, 0.0, 0.0)
            ]),
            UNCERTAIN
        );
    }

    /// D2, O4 — ni le vieux loyer, ni le nom douteux du locataire.
    #[test]
    fn personne_du_bail_pas_de_confirmation_du_payeur() {
        for (past_payment_window, name) in [(false, 0.0), (true, 0.0), (false, 0.5), (true, 0.5)] {
            let loyer = ReconciliationCandidate {
                past_payment_window,
                ..l(1, 1, 1.0, 0.0, name)
            };
            assert_eq!(
                row_review(&[paye(RentPayer::OnLease, loyer)]),
                None,
                "vieux {past_payment_window}, nom {name}"
            );
        }
    }

    /// D3 — le choix entre loyers à égalité reste.
    #[test]
    fn personne_du_bail_et_loyer_dispute_choix() {
        assert_eq!(
            row_review(&[
                paye(RentPayer::OnLease, l(1, 1, 1.0, 0.0, 0.0)),
                l(2, 2, 1.0, 0.0, 0.0)
            ]),
            UNCERTAIN
        );
    }

    /// AC-10 — le montant à régler, une seule définition.
    #[test]
    fn montant_a_regler_avec_ou_sans_frais() {
        let d = |n: i64| Decimal::from(n);
        assert_eq!(amount_to_settle(d(100), d(20), d(120)), d(120));
        assert_eq!(amount_to_settle(d(100), d(20), d(-120)), d(120));
        assert_eq!(amount_to_settle(d(100), d(20), d(110)), d(100));
        assert_eq!(amount_to_settle(d(100), d(20), d(100)), d(100));
        assert_eq!(amount_to_settle(d(100), d(0), d(100)), d(100));
    }
}

#[cfg(test)]
mod rule_mask_tests {
    //! Story 120-1 (#2092) — la facture désignée par la référence QR : la priorité
    //! des raisons, l'état, et le JSON des deux avis. Codes et clés écrits en dur.
    use super::*;

    fn designee() -> FactureDesignee {
        FactureDesignee {
            invoice_id: 7,
            invoice_number: Some("F-7".into()),
            invoice_state: EtatFactureDesignee::Open,
        }
    }

    fn note(document_id: i64) -> kesh_reconciliation::MatchProposal {
        kesh_reconciliation::MatchProposal {
            bank_transaction_id: 9,
            document_id,
            score: MatchScore {
                total: 0.5,
                amount_score: 1.0,
                reference_score: 0.0,
                contact_score: 0.0,
            },
        }
    }

    #[test]
    fn the_designated_invoice_is_judged_last() {
        let d = designee();
        assert_eq!(rule_mask_for(None, &[], &[], None), None);
        assert_eq!(
            rule_mask_for(None, &[], &[], Some(&d)),
            Some(RuleMask::InvoiceDesignated(d.clone()))
        );
        assert_eq!(
            rule_mask_for(None, &[], &[note(3)], Some(&d)),
            Some(RuleMask::InvoiceSlightlyOverpaid { invoice_id: 3 })
        );
        assert_eq!(
            rule_mask_for(None, &[note(4)], &[], Some(&d)),
            Some(RuleMask::InvoiceCandidate {
                supplier_invoice_id: 4
            })
        );
    }

    #[test]
    fn the_refusal_names_the_designated_invoice() {
        let f = rule_masked_failed_proposal(9, &RuleMask::InvoiceDesignated(designee()));
        assert_eq!(f.bank_transaction_id, 9);
        assert_eq!(f.error_code, "RECONCILIATION_RULE_MASKED");
        assert_eq!(
            f.details,
            Some(serde_json::json!({
                "reason": "invoice_designated_by_reference",
                "invoiceId": 7,
                "invoiceNumber": "F-7",
                "invoiceState": "open",
            }))
        );
    }

    /// AC-6 — le texte JSON de l'avis du lot est celui d'avant la story, ordre des
    /// champs compris ; AC-5 — celui de l'avis neuf.
    #[test]
    fn the_json_of_both_notices_is_fixed() {
        let lot = ProposalNotice::SupplierInvoiceInPaymentBatch {
            supplier_invoice_id: 5,
            supplier_invoice_number: None,
            internal_number: Some("FF-5".into()),
            payment_batch_id: 12,
        };
        assert_eq!(
            serde_json::to_string(&lot).unwrap(),
            r#"{"code":"supplier_invoice_in_payment_batch","supplierInvoiceId":5,"supplierInvoiceNumber":null,"internalNumber":"FF-5","paymentBatchId":12}"#
        );
        for (etat, nom) in [
            (EtatFactureDesignee::Open, "open"),
            (EtatFactureDesignee::Paid, "paid"),
            (EtatFactureDesignee::Draft, "draft"),
            (EtatFactureDesignee::Cancelled, "cancelled"),
        ] {
            let avis = ProposalNotice::InvoiceDesignatedByReference(FactureDesignee {
                invoice_id: 7,
                invoice_number: None,
                invoice_state: etat,
            });
            assert_eq!(
                serde_json::to_value(&avis).unwrap(),
                serde_json::json!({
                    "code": "invoice_designated_by_reference",
                    "invoiceId": 7,
                    "invoiceNumber": null,
                    "invoiceState": nom,
                })
            );
        }
    }
}

#[cfg(test)]
mod accept_proposal_tests {
    //! #2370, D2 — l'enveloppe commune (`acknowledgedEntryIds`) ne change rien
    //! à la lecture des sept types.
    use super::*;
    use serde_json::{Value, json};

    /// #2378 — les contreparties que verrouille chaque type : celle d'une règle,
    /// **toutes** les lignes d'un éclatement, rien pour les cinq autres
    /// (`differenceAccountId` d'un groupe compris).
    #[test]
    fn contreparties_de_chaque_type() {
        for p in propositions() {
            let attendu: Vec<i64> = match p["type"].as_str().unwrap() {
                "split" => vec![3, 4],
                "rule" => vec![3],
                _ => vec![],
            };
            let lue: AcceptProposal = lire(&p).unwrap();
            assert_eq!(lue.input.counterparty_ledgers(), attendu, "{p}");
        }
    }

    /// Une proposition de chaque type, champs facultatifs compris.
    fn propositions() -> Vec<Value> {
        vec![
            json!({ "type": "invoice", "bankTransactionId": 1, "invoiceId": 2 }),
            json!({ "type": "split", "bankTransactionId": 1, "valueDate": "2026-06-18",
                    "splits": [
                        { "counterpartyAccountId": 3, "amount": "20.05", "description": "A" },
                        { "counterpartyAccountId": 4, "amount": "30.10", "description": "B",
                          "projectId": 5 } ] }),
            json!({ "type": "rule", "bankTransactionId": 1, "ruleId": 2,
                    "counterpartyAccountId": 3 }),
            json!({ "type": "rule", "bankTransactionId": 1, "ruleId": 2,
                    "counterpartyAccountId": 3, "vatCodeId": null }),
            json!({ "type": "rule", "bankTransactionId": 1, "ruleId": 2,
                    "counterpartyAccountId": 3, "vatCodeId": 9 }),
            json!({ "type": "supplier_invoice", "bankTransactionId": 1, "supplierInvoiceId": 2 }),
            json!({ "type": "invoice_group", "bankTransactionId": 1, "invoiceIds": [2, 3],
                    "differenceAccountId": 4 }),
            json!({ "type": "supplier_invoice_group", "bankTransactionId": 1,
                    "supplierInvoiceIds": [2, 3] }),
            json!({ "type": "vat_liability", "bankTransactionId": 1,
                    "target": { "kind": "vat_return", "id": 2 } }),
        ]
    }

    /// Relue par le chemin de l'extracteur (des octets, non une `Value`).
    fn lire<T: serde::de::DeserializeOwned>(v: &Value) -> Result<T, serde_json::Error> {
        serde_json::from_slice(&serde_json::to_vec(v).unwrap())
    }

    #[test]
    fn les_sept_types_se_lisent_comme_avant() {
        let mut types = std::collections::BTreeSet::new();
        for p in propositions() {
            types.insert(p["type"].as_str().unwrap().to_string());
            let avant: AcceptProposalInput = lire(&p).expect("sans l'enveloppe");
            for (champ, attendu) in [
                (None, None),
                (Some(Value::Null), None),
                (Some(json!([])), Some(vec![])),
                (Some(json!([12, 11])), Some(vec![12, 11])),
            ] {
                let mut corps = p.clone();
                if let Some(c) = champ {
                    corps["acknowledgedEntryIds"] = c;
                }
                let lue: AcceptProposal = lire(&corps).unwrap_or_else(|e| panic!("{corps} : {e}"));
                assert_eq!(format!("{:?}", lue.input), format!("{avant:?}"), "{corps}");
                assert_eq!(lue.acknowledged_entry_ids, attendu, "{corps}");
                assert_eq!(lue.bank_transaction_id(), 1);
            }
        }
        assert_eq!(types.len(), 7, "{types:?}");
    }

    #[test]
    fn un_corps_refuse_avant_l_est_toujours() {
        for corps in [
            json!({ "bankTransactionId": 1, "invoiceId": 2 }),
            json!({ "type": "inconnu", "bankTransactionId": 1 }),
            json!({ "type": "invoice", "bankTransactionId": 1 }),
            json!({ "type": "invoice", "bankTransactionId": "un", "invoiceId": 2 }),
            json!({ "type": "vat_liability", "bankTransactionId": 1,
                    "target": { "kind": "autre", "id": 2 } }),
            // Un montant en nombre JSON : `rust_decimal` n'en lit que le texte.
            json!({ "type": "split", "bankTransactionId": 1,
                    "splits": [{ "counterpartyAccountId": 3, "amount": 20.05,
                                 "description": "A" }] }),
        ] {
            assert!(lire::<AcceptProposalInput>(&corps).is_err(), "{corps}");
            assert!(lire::<AcceptProposal>(&corps).is_err(), "{corps}");
        }
        let p = json!({ "type": "invoice", "bankTransactionId": 1, "invoiceId": 2,
                        "acknowledgedEntryIds": ["un"] });
        assert!(lire::<AcceptProposal>(&p).is_err());
    }
}
