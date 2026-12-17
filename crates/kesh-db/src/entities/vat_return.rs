//! Entités des décomptes de TVA déposés (Story 84-1) : `VatReturnRecord`,
//! `VatReturnLineRecord`, `VatReturnDocumentRecord`.
//!
//! Suffixe `Record` (C-1-7) : `kesh_vat::model::VatReturn` existe déjà, et les
//! routes importent les deux. Les énumérations sont lues en `String` pour
//! qu'une valeur inconnue ne casse jamais le décodage ; les accesseurs rendent
//! les types de `kesh_core::accounting::vat_returns`, ou
//! [`DbError::Invariant`] sur une valeur inconnue (la base n'admet que les
//! listes closes). `figures` est lu en texte (`CAST(figures AS CHAR) AS
//! figures_json` : MariaDB sert `JSON` comme du texte) et désérialisé par
//! [`VatReturnRecord::instantane`]. La colonne générée `current_slot` n'est pas
//! lue. **Pas de `Serialize`** : les routes projettent leurs propres vues.

use std::str::FromStr;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_returns::{
    InstantaneDecompte, LigneInstantanee, VatReturnKind, VatReturnStatus,
};
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use rust_decimal::Decimal;

use crate::errors::DbError;

/// Lit une énumération persistée, ou [`DbError::Invariant`].
fn lire<T: FromStr>(table: &str, id: i64, colonne: &str, valeur: &str) -> Result<T, DbError> {
    valeur
        .parse()
        .map_err(|_| DbError::Invariant(format!("{table} {id} : {colonne} inconnu « {valeur} »")))
}

/// Un décompte de TVA (une version d'une période), scopé `company_id`.
///
/// Un décompte déposé ne se réécrit jamais : seules les transitions de statut
/// (avec les colonnes de réouverture et `version`) et, hors de l'Epic 84,
/// `rf_reference`, `amount_due` (tva4b-3 : `set_payment_in_tx`), `settlement_entry_id` (tva4b-1 :
/// `mark_settled_in_tx`, `clear_settlement_in_tx`) et `payment_entry_id`
/// (tva4b-4) changent après le dépôt (inventaire clos du doc-comment de
/// `repositories::vat_returns`).
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatReturnRecord {
    pub id: i64,
    pub company_id: i64,
    pub year: i16,
    /// Numéro de la période dans l'année ; `0` = concordance annuelle.
    pub period: i16,
    /// Bornes calendaires de la période (C-1-6).
    pub period_start: NaiveDate,
    pub period_end: NaiveDate,
    pub kind: String,
    /// Numéro de version du décompte de la période (C-0-4).
    pub revision: i32,
    pub status: String,
    pub method: String,
    pub periodicity: String,
    pub consideration: String,
    /// L'instantané, en texte JSON (`CAST(figures AS CHAR)`).
    pub figures_json: String,
    pub rounding_5ct: bool,
    pub xml_sha256: Option<String>,
    /// La référence de paiement RF confirmée par l'utilisateur (ISO 11649,
    /// forme normalisée), posée par `set_payment_in_tx` (Story tva4b-3) ;
    /// `None` avant la confirmation, et pour un remboursement sans référence.
    pub rf_reference: Option<String>,
    /// Le montant confirmé par l'utilisateur (`set_payment_in_tx`, Story
    /// tva4b-3) : positif dû à l'AFC, négatif remboursé ; `None` avant la
    /// confirmation (C-0-9 de l'Epic 84 : jamais posé au dépôt).
    pub amount_due: Option<Decimal>,
    pub filed_at: Option<NaiveDateTime>,
    pub filed_by: Option<i64>,
    pub supersedes_id: Option<i64>,
    /// L'écriture de décompte **encore passée** (Story tva4b-1) : posée par
    /// `mark_settled_in_tx`, remise à `None` par `clear_settlement_in_tx` à
    /// l'annulation (contre-passation). Une écriture appartient à un seul
    /// décompte (`uq_vat_returns_settlement_entry`).
    pub settlement_entry_id: Option<i64>,
    /// L'écriture de paiement rapprochée, écrite par tva4b-4 ; `None` sinon
    /// (Story tva4b-1, migration `20261215000001`).
    pub payment_entry_id: Option<i64>,
    pub reopened_at: Option<NaiveDateTime>,
    pub reopened_by: Option<i64>,
    pub reopen_reason: Option<String>,
    /// Verrou optimiste.
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub created_by: i64,
    pub updated_at: NaiveDateTime,
}

impl VatReturnRecord {
    /// Le genre.
    pub fn kind(&self) -> Result<VatReturnKind, DbError> {
        lire("vat_returns", self.id, "kind", &self.kind)
    }

    /// Le statut.
    pub fn status(&self) -> Result<VatReturnStatus, DbError> {
        lire("vat_returns", self.id, "status", &self.status)
    }

    /// La méthode.
    pub fn method(&self) -> Result<VatMethod, DbError> {
        lire("vat_returns", self.id, "method", &self.method)
    }

    /// La périodicité.
    pub fn periodicity(&self) -> Result<VatPeriodicity, DbError> {
        lire("vat_returns", self.id, "periodicity", &self.periodicity)
    }

    /// Le mode des contre-prestations.
    pub fn consideration(&self) -> Result<VatConsideration, DbError> {
        lire("vat_returns", self.id, "consideration", &self.consideration)
    }

    /// Story tva4b-6 (revue de code P2, M1, Q-0-5) — **cette version** attend-elle
    /// sa comptabilisation, et le geste *Comptabiliser* lui est-il ouvert ? Vrai
    /// seulement pour une version **déposée** (`filed` : ni rouverte, ni
    /// remplacée), de méthode **servie** par l'écriture de décompte (effective ;
    /// TDFN et forfait refusés `VAT_SETTLEMENT_METHOD_NOT_SERVED` jusqu'à
    /// l'Epic 86) et sans écriture de décompte non annulée
    /// (`settlement_entry_id` nul). Seule règle de l'avertissement des deux
    /// écrans (proposition de paiement et panneau du décompte) : les conditions
    /// de `controler_l_etat` du service de comptabilisation, sans ses refus.
    /// Une énumération inconnue est un [`DbError::Invariant`].
    pub fn settlement_pending(&self) -> Result<bool, DbError> {
        Ok(self.settlement_entry_id.is_none()
            && self.status()? == VatReturnStatus::Filed
            && self.method()? == VatMethod::Effective)
    }

    /// L'instantané relu : un format ou une énumération inconnus sont un
    /// [`DbError::Invariant`], jamais un défaut.
    pub fn instantane(&self) -> Result<InstantaneDecompte, DbError> {
        InstantaneDecompte::depuis_json(&self.figures_json)
            .map_err(|e| DbError::Invariant(format!("vat_returns {} : {e}", self.id)))
    }
}

/// Une ligne comptée d'un décompte, **par valeur** (sans clé étrangère vers
/// les écritures, les comptes ni les codes, C-1-2).
///
/// `journal_entry_line_id` est **informatif** : il peut désigner une ligne
/// remplacée par un `PUT` d'attributs permis ou réécrite après une
/// réouverture ; le gel (84-2) lit `journal_entry_id`.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatReturnLineRecord {
    pub id: i64,
    pub vat_return_id: i64,
    pub company_id: i64,
    pub journal_entry_id: i64,
    pub journal_entry_line_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub account_id: i64,
    pub account_number: String,
    pub vat_code_id: i64,
    pub vat_code: String,
    pub rate_category: Option<String>,
    pub vat_role: String,
    pub line_amount: Decimal,
    pub form_box: Option<i16>,
    pub rate: Option<Decimal>,
    pub amount: Decimal,
    pub base_amount: Decimal,
}

impl VatReturnLineRecord {
    /// La ligne d'instantané (comparaison du brouillon périmé, 84-3a).
    pub fn ligne(&self) -> Result<LigneInstantanee, DbError> {
        let vat_role: VatLineRole = lire("vat_return_lines", self.id, "vat_role", &self.vat_role)?;
        let form_box = self
            .form_box
            .map(|b| {
                u16::try_from(b).map_err(|_| {
                    DbError::Invariant(format!("vat_return_lines {} : form_box {b}", self.id))
                })
            })
            .transpose()?;
        Ok(LigneInstantanee {
            journal_entry_id: self.journal_entry_id,
            journal_entry_line_id: self.journal_entry_line_id,
            entry_number: self.entry_number,
            entry_date: self.entry_date,
            account_id: self.account_id,
            account_number: self.account_number.clone(),
            vat_code_id: self.vat_code_id,
            vat_code: self.vat_code.clone(),
            rate_category: self.rate_category.clone(),
            vat_role,
            line_amount: self.line_amount,
            form_box,
            rate: self.rate,
            amount: self.amount,
            base_amount: self.base_amount,
        })
    }
}

/// Une comptabilisation annulée (Story tva4b-1, C-0-11) : l'écriture de
/// décompte contre-passée et sa contre-passation, l'instant (horloge de
/// l'application) et l'auteur. Insertion seule ; jamais mise à jour ni
/// supprimée.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatReturnSettlementCancellationRecord {
    pub id: i64,
    pub company_id: i64,
    pub vat_return_id: i64,
    pub journal_entry_id: i64,
    pub reversal_entry_id: i64,
    pub cancelled_at: NaiveDateTime,
    pub cancelled_by: i64,
}

/// Une pièce du dépôt (écrite par 84-6a ; aucune suppression, art. 70 LTVA).
/// `storage_path` suit la forme `<sha256>.<ext>`, relative au dossier des
/// documents.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct VatReturnDocumentRecord {
    pub id: i64,
    pub vat_return_id: i64,
    pub company_id: i64,
    /// `xml_sent`, `portal_pdf`, `other`.
    pub kind: String,
    pub storage_path: String,
    pub original_filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub uploaded_at: NaiveDateTime,
    pub uploaded_by: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une version déposée, effective, non comptabilisée ; les champs que la
    /// règle ne lit pas portent des valeurs fictives.
    fn version_deposee() -> VatReturnRecord {
        let jour = NaiveDate::from_ymd_opt(2025, 10, 1).unwrap();
        let instant = jour.and_hms_opt(0, 0, 0).unwrap();
        VatReturnRecord {
            id: 1,
            company_id: 1,
            year: 2025,
            period: 4,
            period_start: jour,
            period_end: NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
            kind: "initial".into(),
            revision: 1,
            status: "filed".into(),
            method: "effective".into(),
            periodicity: "quarterly".into(),
            consideration: "agreed".into(),
            figures_json: "{}".into(),
            rounding_5ct: false,
            xml_sha256: None,
            rf_reference: None,
            amount_due: None,
            filed_at: Some(instant),
            filed_by: Some(1),
            supersedes_id: None,
            settlement_entry_id: None,
            payment_entry_id: None,
            reopened_at: None,
            reopened_by: None,
            reopen_reason: None,
            version: 1,
            created_at: instant,
            created_by: 1,
            updated_at: instant,
        }
    }

    /// Story tva4b-6 (revue de code P2, M1) — l'avertissement n'a de sens que
    /// pour une version déposée, de méthode servie, sans écriture de décompte.
    #[test]
    fn settlement_pending_seulement_quand_le_geste_est_ouvert() {
        assert!(version_deposee().settlement_pending().unwrap());
        for statut in ["draft", "reopened", "superseded"] {
            let v = VatReturnRecord {
                status: statut.into(),
                ..version_deposee()
            };
            assert!(!v.settlement_pending().unwrap(), "{statut}");
        }
        for methode in ["net_tax_rate", "flat_rate"] {
            let v = VatReturnRecord {
                method: methode.into(),
                ..version_deposee()
            };
            assert!(!v.settlement_pending().unwrap(), "{methode}");
        }
        let comptabilise = VatReturnRecord {
            settlement_entry_id: Some(7),
            ..version_deposee()
        };
        assert!(!comptabilise.settlement_pending().unwrap());
        let inconnu = VatReturnRecord {
            status: "inconnu".into(),
            ..version_deposee()
        };
        assert!(inconnu.settlement_pending().is_err());
    }
}
