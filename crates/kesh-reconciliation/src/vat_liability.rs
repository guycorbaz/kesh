//! La note **pure** des propositions de paiement d'une dette (ou d'une
//! créance) de TVA — Story tva4b-4 (Epic TVA-4b, #397, AC-4).
//!
//! Un débit qui paie l'administration fiscale, ou un crédit qui rembourse un
//! décompte, est **proposé** au rapprochement avec la cible qu'il vise (un
//! décompte déposé, au montant confirmé ; l'Epic 87 y ajoute l'acompte). Kesh
//! propose, l'utilisateur confirme : rien n'est rapproché d'office (`CLAUDE.md`,
//! « Un appariement automatique propose, il ne crée jamais »).
//!
//! La note, zéro I/O :
//!
//! 1. **Sens** (certitude) : un dû (`amount_due > 0`) ne se note que contre un
//!    débit, un remboursement (`amount_due < 0`) que contre un crédit ; un
//!    montant nul ne reçoit rien. Comparaison **au zéro**, jamais
//!    `is_sign_negative` (C-28-6-12 : `-0.00` est nul).
//! 2. **Référence** ([`REFERENCE_WEIGHT`], binaire) : la référence RF stockée
//!    est cherchée dans `reference`, `end_to_end_id`, `transaction_id` et
//!    `details` par [`CreditorReference::trouver_dans`] (Story tva4b-3 : **la**
//!    règle de recherche d'une référence RF dans un texte — bornes de mot,
//!    groupes de quatre, ISO 11649 —, réemployée, non recopiée) ; 1 si l'une des
//!    références trouvées, normalisée, **égale** la référence stockée. Jamais de
//!    demi-score ni de préfixe ; sans référence stockée, 0 (C-4-14).
//! 3. **Montant** ([`AMOUNT_WEIGHT`], binaire) : 1 si `|montant|` égale
//!    `|amount_due|` (`Decimal::normalize`) ; sinon 0 et l'écart signé
//!    `|montant| − |amount_due|`.
//! 4. **Total** = 0,60 × référence + 0,40 × montant ; le contact vaut toujours 0
//!    (l'administration n'est pas un contact, C-4-2). Un total nul n'est pas
//!    proposé.
//! 5. **Tri** : total décroissant, puis [`PayableVatLiability::cle_de_tri`]
//!    croissante (le plus ancien d'abord, ordre total, C-4-6).

use std::collections::BTreeSet;

use kesh_core::types::CreditorReference;
use kesh_db::entities::bank_transaction::BankTransaction;
use kesh_db::repositories::vat_liabilities::{PayableVatLiability, VatLiabilityTarget};
use rust_decimal::Decimal;

use crate::matching::MatchScore;

/// Le poids de la référence RF (C-4-2) : elle désigne la cible bien mieux que
/// le montant.
pub const REFERENCE_WEIGHT: f64 = 0.60;

/// Le poids du montant (C-4-2) : un montant seul pèse moins qu'une référence
/// seule.
pub const AMOUNT_WEIGHT: f64 = 0.40;

/// Une proposition de paiement d'une cible de TVA par une transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct VatLiabilityProposal {
    pub bank_transaction_id: i64,
    pub target: VatLiabilityTarget,
    pub score: MatchScore,
    /// `|montant| − |amount_due|`, signé (positif si la transaction dépasse le
    /// montant confirmé) ; `None` si le montant égale.
    pub amount_gap: Option<Decimal>,
    pub reference_matched: bool,
}

/// Le sens de la transaction convient-il à la cible ? (certitude : un dû
/// contre un débit, un remboursement contre un crédit ; jamais un montant nul).
fn sens_conforme(tx_amount: Decimal, amount_due: Decimal) -> bool {
    if tx_amount.is_zero() || amount_due.is_zero() {
        return false;
    }
    (amount_due > Decimal::ZERO && tx_amount < Decimal::ZERO)
        || (amount_due < Decimal::ZERO && tx_amount > Decimal::ZERO)
}

/// Les références RF trouvées, normalisées, dans les quatre champs de la
/// transaction — extraites **une fois par transaction** (revue de code P1,
/// L8), puis comparées à chaque cible.
fn references_trouvees(tx: &BankTransaction) -> BTreeSet<String> {
    [
        tx.reference.as_deref(),
        tx.end_to_end_id.as_deref(),
        tx.transaction_id.as_deref(),
        Some(tx.details.as_str()),
    ]
    .into_iter()
    .flatten()
    .flat_map(CreditorReference::trouver_dans)
    .map(|r| r.as_str().to_string())
    .collect()
}

/// Note une transaction contre les cibles payables (AC-4) ; rend les
/// propositions de total non nul, triées. Zéro I/O.
pub fn propose_vat_liabilities(
    tx: &BankTransaction,
    targets: &[PayableVatLiability],
) -> Vec<VatLiabilityProposal> {
    // La référence stockée figure-t-elle, normalisée, parmi les références
    // trouvées ? Sans référence stockée, 0 (C-4-14).
    let trouvees = references_trouvees(tx);
    let mut out: Vec<(&PayableVatLiability, VatLiabilityProposal)> = targets
        .iter()
        .filter(|t| sens_conforme(tx.amount, t.amount_due))
        .filter_map(|t| {
            let reference_matched = t
                .rf_reference
                .as_deref()
                .is_some_and(|stockee| trouvees.contains(stockee));
            let paye = tx.amount.abs();
            let du = t.amount_due.abs();
            let montant_egal = paye.normalize() == du.normalize();
            let reference_score = if reference_matched { 1.0 } else { 0.0 };
            let amount_score = if montant_egal { 1.0 } else { 0.0 };
            let total = REFERENCE_WEIGHT * reference_score + AMOUNT_WEIGHT * amount_score;
            if total <= 0.0 {
                return None;
            }
            Some((
                t,
                VatLiabilityProposal {
                    bank_transaction_id: tx.id,
                    target: t.target,
                    score: MatchScore {
                        total,
                        amount_score,
                        reference_score,
                        contact_score: 0.0,
                    },
                    amount_gap: (!montant_egal).then(|| paye - du),
                    reference_matched,
                },
            ))
        })
        .collect();
    out.sort_by(|(ta, a), (tb, b)| {
        b.score
            .total
            .partial_cmp(&a.score.total)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| ta.cle_de_tri().cmp(&tb.cle_de_tri()))
    });
    out.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use kesh_core::accounting::vat_returns::{VatReturnKind, VatReturnStatus};
    use kesh_core::accounting::vat_settings::VatPeriodicity;
    use kesh_db::entities::bank_transaction::BankTransactionStatus;
    use kesh_db::repositories::vat_liabilities::PayableFacts;
    use rust_decimal_macros::dec;

    const RF: &str = "RF18539007547034";

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    fn tx(amount: Decimal, reference: Option<&str>, details: &str) -> BankTransaction {
        BankTransaction {
            id: 7,
            company_id: 1,
            import_id: 1,
            bank_account_id: 1,
            booking_date: d(2026, 1, 20),
            value_date: None,
            amount,
            currency: "CHF".into(),
            reference: reference.map(str::to_string),
            details: details.into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: Some("Administration".into()),
            provider_type: None,
            counterparty_email: None,
            status: BankTransactionStatus::Pending,
            matched_entry_id: None,
            auto_match_rejected_at: None,
            version: 1,
            created_at: d(2026, 1, 20).and_hms_opt(0, 0, 0).unwrap(),
            updated_at: d(2026, 1, 20).and_hms_opt(0, 0, 0).unwrap(),
        }
    }

    fn cible(
        id: i64,
        rf: Option<&str>,
        du: Decimal,
        fin: NaiveDate,
        revision: i32,
    ) -> PayableVatLiability {
        PayableVatLiability {
            target: VatLiabilityTarget::Return { vat_return_id: id },
            rf_reference: rf.map(str::to_string),
            amount_due: du,
            facts: PayableFacts::Return {
                year: 2025,
                period: 4,
                periodicity: VatPeriodicity::Quarterly,
                kind: VatReturnKind::Initial,
                revision,
                period_start: d(2025, 10, 1),
                period_end: fin,
                status: VatReturnStatus::Filed,
                settlement_pending: false,
            },
        }
    }

    fn une(t: &BankTransaction, c: &PayableVatLiability) -> Option<VatLiabilityProposal> {
        let mut p = propose_vat_liabilities(t, std::slice::from_ref(c));
        assert!(p.len() <= 1);
        p.pop()
    }

    /// T-1 — référence espacée, minuscules mêlées, et montant égaux : 1,00.
    #[test]
    fn t1_reference_et_montant() {
        let c = cible(1, Some(RF), dec!(1234.55), d(2025, 12, 31), 1);
        let p = une(&tx(dec!(-1234.55), Some("rf18 5390 0754 7034"), ""), &c).unwrap();
        assert!((p.score.total - 1.0).abs() < 1e-9);
        assert!(p.reference_matched);
        assert_eq!(p.amount_gap, None);
        assert_eq!(p.target, VatLiabilityTarget::Return { vat_return_id: 1 });
    }

    /// T-2 — référence seule, montant différent : 0,60 et l'écart.
    #[test]
    fn t2_reference_seule() {
        let c = cible(1, Some(RF), dec!(1234.55), d(2025, 12, 31), 1);
        let p = une(&tx(dec!(-1235.10), Some(RF), ""), &c).unwrap();
        assert!((p.score.total - 0.60).abs() < 1e-9);
        assert_eq!(p.amount_gap, Some(dec!(0.55)));
        assert!(p.reference_matched);
    }

    /// T-3 — montant seul : 0,40.
    #[test]
    fn t3_montant_seul() {
        let c = cible(1, Some(RF), dec!(1234.55), d(2025, 12, 31), 1);
        let p = une(&tx(dec!(-1234.55), None, ""), &c).unwrap();
        assert!((p.score.total - 0.40).abs() < 1e-9);
        assert!(!p.reference_matched);
        assert_eq!(p.amount_gap, None);
    }

    /// T-4 — le sens : un remboursement contre un crédit seulement ; un dû
    /// contre un débit seulement ; un montant nul, jamais.
    #[test]
    fn t4_sens() {
        let remb = cible(1, Some(RF), dec!(-300.00), d(2025, 12, 31), 1);
        assert!(une(&tx(dec!(-300.00), Some(RF), ""), &remb).is_none());
        let p = une(&tx(dec!(300.00), Some(RF), ""), &remb).unwrap();
        assert!((p.score.total - 1.0).abs() < 1e-9);
        let du = cible(2, Some(RF), dec!(300.00), d(2025, 12, 31), 1);
        assert!(une(&tx(dec!(300.00), Some(RF), ""), &du).is_none());
        assert!(une(&tx(dec!(0.00), Some(RF), ""), &du).is_none());
        assert!(une(&tx(dec!(-0.00), Some(RF), ""), &du).is_none());
        assert!(une(&tx(dec!(-0.00), Some(RF), ""), &remb).is_none());
    }

    /// T-5 — la référence dans le texte libre, en groupes de quatre ; collée à
    /// une suite plus longue, jamais ; une référence courte valide (`RF741`).
    #[test]
    fn t5_reference_dans_le_texte() {
        let c = cible(1, Some(RF), dec!(999.00), d(2025, 12, 31), 1);
        for texte in [
            "Paiement TVA RF18539007547034 T3",
            "Paiement TVA RF18 5390 0754 7034 T3",
        ] {
            let p = une(&tx(dec!(-1.00), None, texte), &c).unwrap();
            assert!(p.reference_matched, "{texte}");
        }
        for texte in ["XRF18539007547034", "RF185390075470345"] {
            assert!(une(&tx(dec!(-1.00), None, texte), &c).is_none(), "{texte}");
        }
        let courte = cible(2, Some("RF741"), dec!(999.00), d(2025, 12, 31), 1);
        assert!(
            une(&tx(dec!(-1.00), Some("RF741"), ""), &courte)
                .unwrap()
                .reference_matched
        );
        assert!(une(&tx(dec!(-1.00), None, "XRF741"), &courte).is_none());
    }

    /// T-6 — un préfixe commun ne compte pas ; sans référence stockée, la note
    /// de référence vaut 0 quel que soit le texte.
    #[test]
    fn t6_prefixe_et_reference_absente() {
        let c = cible(1, Some(RF), dec!(999.00), d(2025, 12, 31), 1);
        assert!(une(&tx(dec!(-1.00), Some("RF185390075470"), ""), &c).is_none());
        let sans = cible(2, None, dec!(-50.00), d(2025, 12, 31), 1);
        let p = une(&tx(dec!(50.00), Some(RF), RF), &sans).unwrap();
        assert!(!p.reference_matched);
        assert!(p.score.total <= 0.40 + 1e-9);
    }

    /// T-7 — le tri : total décroissant, puis la clé de départage.
    #[test]
    fn t7_tri() {
        let a = cible(30, None, dec!(100.00), d(2025, 12, 31), 1);
        let b = cible(20, None, dec!(100.00), d(2025, 9, 30), 2);
        let c = cible(10, None, dec!(100.00), d(2025, 9, 30), 2);
        let e = cible(5, None, dec!(100.00), d(2025, 9, 30), 1);
        assert_eq!(a.cle_de_tri(), (d(2025, 12, 31), 1, 30));
        let p = propose_vat_liabilities(&tx(dec!(-100.00), None, ""), &[a, b, c, e]);
        let ids: Vec<i64> = p
            .iter()
            .map(|x| match x.target {
                VatLiabilityTarget::Return { vat_return_id } => vat_return_id,
                VatLiabilityTarget::Instalment { vat_instalment_id } => -vat_instalment_id,
            })
            .collect();
        assert_eq!(ids, vec![5, 10, 20, 30]);
        // Story 87-5a : un acompte se départage à son échéance, révision 0.
        let acompte = PayableVatLiability {
            target: VatLiabilityTarget::Instalment {
                vat_instalment_id: 7,
            },
            rf_reference: None,
            amount_due: dec!(100.00),
            facts: PayableFacts::Instalment {
                year: 2025,
                sequence: 3,
                due_date: d(2025, 11, 30),
            },
        };
        assert_eq!(acompte.cle_de_tri(), (d(2025, 11, 30), 0, 7));
        let a = cible(30, None, dec!(100.00), d(2025, 12, 31), 1);
        let p = propose_vat_liabilities(&tx(dec!(-100.00), None, ""), &[a, acompte]);
        assert_eq!(
            p[0].target,
            VatLiabilityTarget::Instalment {
                vat_instalment_id: 7
            }
        );
        let ref_seule = cible(1, Some(RF), dec!(999.00), d(2026, 3, 31), 1);
        let montant_seul = cible(2, None, dec!(100.00), d(2025, 3, 31), 1);
        let p =
            propose_vat_liabilities(&tx(dec!(-100.00), Some(RF), ""), &[montant_seul, ref_seule]);
        assert!((p[0].score.total - 0.60).abs() < 1e-9);
        assert!((p[1].score.total - 0.40).abs() < 1e-9);
    }

    /// T-8 — le contact vaut toujours 0, le total jamais plus de 1.
    #[test]
    fn t8_contact_et_borne() {
        let c = cible(1, Some(RF), dec!(1.00), d(2025, 12, 31), 1);
        let p = une(&tx(dec!(-1.00), Some(RF), RF), &c).unwrap();
        assert_eq!(p.score.contact_score, 0.0);
        assert!(p.score.total <= 1.0 + 1e-9);
    }
}
