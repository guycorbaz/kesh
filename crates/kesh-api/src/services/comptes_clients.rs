//! Le service du compte d'un client (Story 72-1, #2083) — lu par
//! `GET /api/v1/contacts/{id}/account`.
//!
//! Ce qu'un client doit en tout (le **solde**, ventilé par tranche
//! d'ancienneté), ce qui est en retard, ses factures ouvertes et leur état de
//! paiement, les frais de rappel non encaissés et le montant à réclamer, puis la
//! chronologie de ses pièces avec un solde courant.
//!
//! - **Une seule source du solde (D1)** : la ligne du contact dans la balance
//!   âgée (`kesh_report::aged_receivables::generate_for_contact`) ; aucun `SUM`
//!   d'ici ne recalcule une tranche ni un total.
//! - **Le jour du compte (D5)** : celui de Zurich, lu **ici**, une fois, sur
//!   l'horloge de la `Lecture` — jamais un paramètre : un compte antidaté serait
//!   faux (les règlements ne sont pas filtrés par date).
//! - **Lecture sans trace (R5, D12)** : une fiche qui s'ouvre d'un clic, comme
//!   `carnet::detail` ou `rapports::resume_compte` ; jamais servie au MCP
//!   (`portee_mcp: None`) — l'ouvrir est une décision à part.
//! - **Ordre (Dev Notes)** : `exiger`, validation de la demande, contact lu et
//!   scopé (`404` sinon), date du jour, **puis** les lectures du compte.
//! - **« Échue » (L-1)** : `is_invoice_overdue` de `routes::invoices`, la seule
//!   définition Rust ; importée d'ici sans la déplacer (exception assumée de la
//!   fiche : #1984 modifie ce fichier).

use chrono::NaiveDate;
use kesh_core::listing::SortDirection;
use kesh_db::entities::Role;
use kesh_db::errors::DbError;
use kesh_db::repositories::contacts;
use kesh_db::repositories::customer_accounts::{
    self, ChronologyKind, ChronologyLine, OpenInvoiceRow,
};
use kesh_report::{AgedBucket, generate_aged_receivables_for_contact};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::errors::AppError;
use crate::routes::invoices::is_invoice_overdue;
use crate::services::acces::{ContexteAcces, Exigence};
use crate::services::poignees::Lecture;

/// Taille de page par défaut de la chronologie.
pub const LIMITE_DEFAUT: i64 = 50;
/// Plafond de la taille de page de la chronologie.
pub const LIMITE_MAX: i64 = 200;

/// Exigence de [`compte`] : tous rôles (`authenticated_routes`, clés `read`
/// comprises, comme la balance âgée) ; **jamais servie au MCP** (D12 : ouvrir le
/// compte nominatif d'un client au serveur MCP est une décision à part).
pub const EXIGENCE_COMPTE_CLIENT: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// La demande de [`compte`] : les paramètres de la requête.
#[derive(Debug, Clone, Default)]
pub struct DemandeCompteClient {
    /// Taille de page de la chronologie ; absente → [`LIMITE_DEFAUT`], ramenée
    /// entre 1 et [`LIMITE_MAX`].
    pub limit: Option<i64>,
    /// Décalage ; absent → 0, ramené à 0 s'il est négatif.
    pub offset: Option<i64>,
    /// `asc` ou `desc` (par défaut) ; toute autre valeur → `400`.
    pub order: Option<String>,
}

/// Le compte d'un client (réponse de la route, camelCase).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompteClient {
    /// Le jour du compte (Zurich).
    pub as_of: NaiveDate,
    pub contact: ContactDuCompte,
    /// La ligne du contact dans la balance âgée (six montants, D1).
    pub balance: AgedBucket,
    /// `total − notDue` : tout ce qui est échu.
    pub overdue_total: Decimal,
    /// Σ des frais non encaissés des factures de la liste (hors des livres).
    pub unpaid_fees: Decimal,
    /// `balance.total + unpaidFees`.
    pub total_to_claim: Decimal,
    /// Les factures ouvertes, dans l'ordre d'imputation, non paginées.
    pub open_invoices: Vec<FactureOuverte>,
    pub chronology: PageChronologie,
}

/// Le contact, tel qu'en base (`isClient` fidèle, D11).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactDuCompte {
    pub id: i64,
    pub name: String,
    pub client_number: Option<String>,
    pub is_client: bool,
    pub is_supplier: bool,
    pub active: bool,
}

/// L'état de paiement d'une facture ouverte (D6), dérivé au serveur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StatutFacture {
    /// Aucun règlement, non échue.
    Unpaid,
    /// Aucun règlement, échue.
    Overdue,
    /// Réglée en partie, non échue.
    Partial,
    /// Réglée en partie et échue.
    PartialOverdue,
    /// Reste dû rendu nul, frais de rappel dus (payée, ou ouverte à reste dû nul).
    FeesDue,
}

/// Une facture de la liste du compte.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FactureOuverte {
    pub invoice_id: i64,
    pub number: Option<String>,
    pub date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    /// TTC.
    pub total: Decimal,
    pub settled: Decimal,
    /// Reste dû rendu : le reste dû calculé, ou zéro pour une facture payée.
    pub amount_due: Decimal,
    pub unpaid_fees: Decimal,
    pub status: StatutFacture,
    /// `asOf − échéance`, pour `overdue` et `partialOverdue` seulement.
    pub days_overdue: Option<i64>,
}

/// Le sens de la chronologie, tel que servi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sens {
    Asc,
    Desc,
}

/// Une page de la chronologie.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageChronologie {
    /// Nombre de lignes de la chronologie entière, avant pagination.
    pub total: usize,
    pub limit: i64,
    pub offset: i64,
    pub order: Sens,
    pub items: Vec<LigneChronologie>,
}

/// La nature d'une pièce, telle que servie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum NaturePiece {
    Invoice,
    CreditNote,
    Settlement,
    WriteOff,
    Reminder,
}

/// Une ligne de la chronologie.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneChronologie {
    pub kind: NaturePiece,
    pub date: NaiveDate,
    pub document_id: i64,
    pub invoice_id: i64,
    pub number: Option<String>,
    pub invoice_number: Option<String>,
    pub amount: Option<Decimal>,
    pub fee_amount: Option<Decimal>,
    pub level_number: Option<i16>,
    pub write_off_nature: Option<String>,
    pub running_balance: Decimal,
}

/// Le compte du contact `contact_id` de la société du contexte.
///
/// `exiger` d'abord ; puis la demande (`order` illisible → `400`) ; puis le
/// contact, **avant toute autre lecture** : absent ou d'une autre société →
/// `AppError::Database(DbError::NotFound)` (`404`, sans fuite d'existence) ; un
/// contact qui n'est pas (ou plus) client, ou archivé, se lit (D11). Puis le jour
/// de Zurich, puis le solde (balance âgée), la liste et la chronologie.
pub async fn compte(
    acces: &ContexteAcces,
    lecture: &Lecture,
    contact_id: i64,
    demande: DemandeCompteClient,
) -> Result<CompteClient, AppError> {
    acces.exiger(EXIGENCE_COMPTE_CLIENT)?;
    let sens = match demande.order.as_deref() {
        None | Some("desc") => Sens::Desc,
        Some("asc") => Sens::Asc,
        Some(_) => {
            return Err(AppError::Validation(
                "order doit valoir « asc » ou « desc »".into(),
            ));
        }
    };
    let limit = demande.limit.unwrap_or(LIMITE_DEFAUT).clamp(1, LIMITE_MAX);
    let offset = demande.offset.unwrap_or(0).max(0);

    let company_id = acces.company_id();
    let contact = contacts::find_by_id_in_company(lecture.pool(), contact_id, company_id)
        .await?
        .ok_or(AppError::Database(DbError::NotFound))?;
    let as_of = lecture.aujourd_hui();

    let solde =
        generate_aged_receivables_for_contact(lecture.pool(), company_id, contact_id, as_of)
            .await?;
    let lues = customer_accounts::open_invoices(lecture.pool(), company_id, contact_id).await?;
    let pieces = customer_accounts::chronology_rows(lecture.pool(), company_id, contact_id).await?;

    let open_invoices: Vec<FactureOuverte> = lues
        .into_iter()
        .map(|f| facture_ouverte(f, as_of))
        .collect();
    let unpaid_fees = a_l_echelle(open_invoices.iter().map(|f| f.unpaid_fees).sum(), 2);
    let balance = AgedBucket {
        not_due: a_l_echelle(solde.not_due, 4),
        days_1_to_30: a_l_echelle(solde.days_1_to_30, 4),
        days_31_to_60: a_l_echelle(solde.days_31_to_60, 4),
        days_61_to_90: a_l_echelle(solde.days_61_to_90, 4),
        days_over_90: a_l_echelle(solde.days_over_90, 4),
        total: a_l_echelle(solde.total, 4),
    };
    let overdue_total = a_l_echelle(balance.total - balance.not_due, 4);
    let total_to_claim = a_l_echelle(balance.total + unpaid_fees, 4);

    let ordre = match sens {
        Sens::Asc => SortDirection::Asc,
        Sens::Desc => SortDirection::Desc,
    };
    let lignes = customer_accounts::build_chronology(pieces, ordre);
    let total = lignes.len();
    let items = lignes
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .map(ligne_chronologie)
        .collect();

    Ok(CompteClient {
        as_of,
        contact: ContactDuCompte {
            id: contact.id,
            name: contact.name,
            client_number: contact.client_number,
            is_client: contact.is_client,
            is_supplier: contact.is_supplier,
            active: contact.active,
        },
        balance,
        overdue_total,
        unpaid_fees,
        total_to_claim,
        open_invoices,
        chronology: PageChronologie {
            total,
            limit,
            offset,
            order: sens,
            items,
        },
    })
}

/// Le statut, le reste dû rendu et les jours de retard d'une facture (D4, D6).
///
/// Une facture **payée** (`paid_at` posé) n'est à la liste que par ses frais :
/// reste dû rendu à zéro, statut `feesDue`, quel que soit son reste dû calculé
/// (la balance âgée l'ignore). Sinon, le statut se lit sur le reste dû rendu :
/// nul → `feesDue` ; réglée en partie (règlements > 0) → `partial` ou
/// `partialOverdue` ; sinon `unpaid` ou `overdue`. « Échue » =
/// [`is_invoice_overdue`] ; les jours de retard ne valent que pour `overdue` et
/// `partialOverdue`.
fn facture_ouverte(f: OpenInvoiceRow, as_of: NaiveDate) -> FactureOuverte {
    let amount_due = if f.paid_at.is_some() {
        Decimal::ZERO
    } else {
        f.amount_due
    };
    let echue = is_invoice_overdue(&f.status, f.paid_at, f.due_date, as_of);
    let status = if amount_due.is_zero() {
        StatutFacture::FeesDue
    } else if f.settled > Decimal::ZERO {
        if echue {
            StatutFacture::PartialOverdue
        } else {
            StatutFacture::Partial
        }
    } else if echue {
        StatutFacture::Overdue
    } else {
        StatutFacture::Unpaid
    };
    let days_overdue = match status {
        StatutFacture::Overdue | StatutFacture::PartialOverdue => {
            f.due_date.map(|d| (as_of - d).num_days())
        }
        _ => None,
    };
    FactureOuverte {
        invoice_id: f.invoice_id,
        number: f.invoice_number,
        date: f.date,
        due_date: f.due_date,
        total: a_l_echelle(f.total_ttc, 4),
        settled: a_l_echelle(f.settled, 4),
        amount_due: a_l_echelle(amount_due, 4),
        unpaid_fees: a_l_echelle(f.unpaid_fees, 2),
        status,
        days_overdue,
    }
}

fn ligne_chronologie(l: ChronologyLine) -> LigneChronologie {
    let r = l.row;
    LigneChronologie {
        kind: match r.kind {
            ChronologyKind::Invoice => NaturePiece::Invoice,
            ChronologyKind::CreditNote => NaturePiece::CreditNote,
            ChronologyKind::Settlement => NaturePiece::Settlement,
            ChronologyKind::WriteOff => NaturePiece::WriteOff,
            ChronologyKind::Reminder => NaturePiece::Reminder,
        },
        date: r.date,
        document_id: r.document_id,
        invoice_id: r.invoice_id,
        number: r.number,
        invoice_number: r.invoice_number,
        amount: r.amount.map(|a| a_l_echelle(a, 4)),
        fee_amount: r.fee_amount.map(|f| a_l_echelle(f, 2)),
        level_number: r.level_number,
        write_off_nature: r.write_off_nature,
        running_balance: a_l_echelle(l.running_balance, 4),
    }
}

/// Un montant porté **au moins** à `echelle` décimales, pour le texte servi
/// (`"0.0000"`, `"0.00"`, D14) ; jamais réduit : aucune décimale n'est perdue,
/// aucun montant n'est arrondi.
fn a_l_echelle(mut d: Decimal, echelle: u32) -> Decimal {
    if d.scale() < echelle {
        d.rescale(echelle);
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn a_l_echelle_n_arrondit_jamais() {
        assert_eq!(a_l_echelle(Decimal::ZERO, 4).to_string(), "0.0000");
        assert_eq!(a_l_echelle(dec!(20), 2).to_string(), "20.00");
        assert_eq!(a_l_echelle(dec!(10.00505), 4).to_string(), "10.00505");
    }
}
