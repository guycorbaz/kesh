//! Les acomptes du décompte annuel — Story 87-5a (Epic 87, conception § 6.3).
//!
//! Module **pur** : aucune I/O, aucune horloge. Deux familles de règles :
//!
//! - **Les notices d'une saisie** ([`notices_d_un_acompte`]) : l'administration
//!   fiscale peut facturer ce que Kesh ne prévoit pas (principe 5) — une année
//!   non annuelle, une séquence ou une échéance inattendues, un montant sous le
//!   minimum se **signalent**, jamais ne se refusent.
//! - **L'avertissement de révocation** ([`notice_de_revocation`]) : des
//!   acomptes trop réduits au regard de l'impôt annuel (moins de 50 %, 35 % en
//!   TDFN — Info TVA 15, ch. 2.1.5) peuvent faire révoquer le décompte annuel.
//!
//! **Le reste à payer n'a pas de fonction ici** : c'est la branche `Some` de
//! [`crate::accounting::vat_payment::montant_de_comparaison`], seule définition,
//! atteinte par le point d'entrée de l'API (`paiement_tva::comparaison_de`).
//! Les dates et les minimums légaux sont ceux de
//! [`crate::accounting::vat_calendar`] (Story 87-4), jamais redéfinis.

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::accounting::vat_calendar::{echeances_legales, minimum_d_acompte};
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_payment::montant_en_texte;
use crate::accounting::vat_settings::{ReglageAnnee, VatPeriodicity};

/// L'année de l'acompte n'est pas une année au décompte annuel.
pub const NOTICE_YEAR_NOT_YEARLY: &str = "VAT_INSTALMENT_YEAR_NOT_YEARLY";
/// Une séquence au-delà du nombre d'acomptes légaux de la méthode.
pub const NOTICE_SEQUENCE_UNEXPECTED: &str = "VAT_INSTALMENT_SEQUENCE_UNEXPECTED";
/// Une échéance autre que la date légale de la séquence.
pub const NOTICE_DUE_DATE_UNEXPECTED: &str = "VAT_INSTALMENT_DUE_DATE_UNEXPECTED";
/// Un montant sous le minimum légal de la méthode.
pub const NOTICE_BELOW_MINIMUM: &str = "VAT_INSTALMENT_BELOW_MINIMUM";
/// Les acomptes saisis paraissent trop bas au regard de la révocation.
pub const NOTICE_TOO_LOW: &str = "VAT_INSTALMENTS_TOO_LOW";
/// Un acompte payé (ou proposé au paiement) par un virement d'un autre montant
/// que le montant saisi (revue de code P1, M-1).
pub const NOTICE_PAID_AMOUNT_DIFFERS: &str = "VAT_INSTALMENT_PAID_AMOUNT_DIFFERS";

/// Les notices d'une saisie, dans l'ordre où elles s'émettent (AC-4).
pub const NOTICE_CODES: [&str; 4] = [
    NOTICE_YEAR_NOT_YEARLY,
    NOTICE_SEQUENCE_UNEXPECTED,
    NOTICE_DUE_DATE_UNEXPECTED,
    NOTICE_BELOW_MINIMUM,
];

/// Le seuil de révocation, en pourcent de l'impôt annuel, en méthode effective
/// et au taux forfaitaire (Info TVA 15, ch. 2.1.5).
pub const SEUIL_DE_REVOCATION_EFFECTIVE: Decimal = Decimal::from_parts(50, 0, 0, false, 0);
/// Le seuil de révocation, en pourcent de l'impôt annuel, en TDFN.
pub const SEUIL_DE_REVOCATION_TDFN: Decimal = Decimal::from_parts(35, 0, 0, false, 0);

/// Un acompte tel que saisi (ou tel qu'il serait après un `PUT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcompteSaisi {
    pub year: i32,
    pub sequence: u32,
    pub due_date: NaiveDate,
    pub amount: Decimal,
}

/// Une notice d'acompte : son code (statique, le type de `Notice.code` de
/// l'API) et ses paramètres (clés `camelCase`, montants en chaînes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeAcompte {
    pub code: &'static str,
    pub params: serde_json::Value,
}

/// Les notices d'une saisie, dans l'ordre de [`NOTICE_CODES`] ; **jamais un
/// refus**. Sans réglage pour l'année, ou hors périodicité annuelle, seule
/// [`NOTICE_YEAR_NOT_YEARLY`] s'émet : les trois autres n'ont pas de référence
/// légale à comparer. `reglage` est celui de l'année de l'acompte.
pub fn notices_d_un_acompte(
    acompte: &AcompteSaisi,
    reglage: Option<&ReglageAnnee>,
) -> Vec<NoticeAcompte> {
    let Some(r) = reglage.filter(|r| r.periodicity == VatPeriodicity::Yearly) else {
        return vec![NoticeAcompte {
            code: NOTICE_YEAR_NOT_YEARLY,
            params: serde_json::json!({
                "year": acompte.year,
                "periodicity": reglage.map(|r| r.periodicity.as_str()),
            }),
        }];
    };
    let mut out = Vec::new();
    let (dates, _) = echeances_legales(r.method);
    let attendue = dates
        .iter()
        .find(|(sequence, _, _)| *sequence == acompte.sequence);
    match attendue {
        None => out.push(NoticeAcompte {
            code: NOTICE_SEQUENCE_UNEXPECTED,
            params: serde_json::json!({
                "sequence": acompte.sequence,
                "expectedCount": dates.len(),
                "method": r.method.as_str(),
            }),
        }),
        Some(&(_, mois, jour)) => {
            if let Some(legale) = NaiveDate::from_ymd_opt(acompte.year, mois, jour)
                && legale != acompte.due_date
            {
                out.push(NoticeAcompte {
                    code: NOTICE_DUE_DATE_UNEXPECTED,
                    params: serde_json::json!({
                        "dueDate": acompte.due_date,
                        "expectedDueDate": legale,
                    }),
                });
            }
        }
    }
    let minimum = minimum_d_acompte(r.method);
    if acompte.amount < minimum {
        out.push(NoticeAcompte {
            code: NOTICE_BELOW_MINIMUM,
            params: serde_json::json!({
                "amount": montant_en_texte(acompte.amount),
                "minimum": montant_en_texte(minimum),
                "method": r.method.as_str(),
            }),
        });
    }
    out
}

/// Le seuil de révocation d'une méthode, en pourcent.
pub fn seuil_de_revocation(methode: VatMethod) -> Decimal {
    match methode {
        VatMethod::Effective | VatMethod::FlatRate => SEUIL_DE_REVOCATION_EFFECTIVE,
        VatMethod::NetTaxRate => SEUIL_DE_REVOCATION_TDFN,
    }
}

/// Le rapport `acomptes / impôt` en pourcent, **tronqué vers le bas** à deux
/// décimales, sans zéro final (`49.99`, `40`) : jamais `50` à côté d'un
/// avertissement « moins de 50 % ». `impot_annuel` est positif.
pub fn ratio_en_pourcent(acomptes: Decimal, impot_annuel: Decimal) -> Decimal {
    (acomptes * Decimal::ONE_HUNDRED / impot_annuel)
        .round_dp_with_strategy(2, RoundingStrategy::ToNegativeInfinity)
        .normalize()
}

/// L'avertissement de révocation (AC-5) : `VAT_INSTALMENTS_TOO_LOW` quand
/// l'impôt annuel est positif, qu'au moins un acompte est saisi
/// (`acomptes_factures > 0` ; sans acompte, Kesh ne sait pas si l'AFC n'a rien
/// facturé, Q-5a-6) et que la somme des acomptes **saisis** — payés ou non —
/// est **strictement** inférieure au seuil de la méthode. `impot_annuel` et
/// `methode` sont ceux de la version initiale retenue.
pub fn notice_de_revocation(
    impot_annuel: Decimal,
    acomptes_factures: Decimal,
    methode: VatMethod,
) -> Option<NoticeAcompte> {
    if impot_annuel <= Decimal::ZERO || acomptes_factures <= Decimal::ZERO {
        return None;
    }
    let seuil = seuil_de_revocation(methode);
    if acomptes_factures * Decimal::ONE_HUNDRED >= impot_annuel * seuil {
        return None;
    }
    Some(NoticeAcompte {
        code: NOTICE_TOO_LOW,
        params: serde_json::json!({
            "invoicedTotal": montant_en_texte(acomptes_factures),
            "annualTax": montant_en_texte(impot_annuel),
            "ratio": ratio_en_pourcent(acomptes_factures, impot_annuel).to_string(),
            "thresholdPercent": seuil.normalize().to_string(),
        }),
    })
}

/// L'écart entre le montant saisi d'un acompte et le montant du virement qui le
/// paie (revue de code P1, M-1) : `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` dès que
/// les deux diffèrent, **jamais un refus** (principe de l'epic : signaler, ne
/// bloquer que sur certitude — l'AFC impute ce qu'elle reçoit). Notice
/// **purement informative** : le reste à payer compte le **montant payé**
/// (C-0-26). `montant` et `paye` sont positifs.
pub fn notice_d_ecart_de_paiement(montant: Decimal, paye: Decimal) -> Option<NoticeAcompte> {
    if montant.normalize() == paye.normalize() {
        return None;
    }
    Some(NoticeAcompte {
        code: NOTICE_PAID_AMOUNT_DIFFERS,
        params: serde_json::json!({
            "amount": montant_en_texte(montant),
            "paidAmount": montant_en_texte(paye),
            "gap": montant_en_texte(paye - montant),
        }),
    })
}

#[cfg(test)]
#[path = "vat_instalments_tests.rs"]
mod tests;
