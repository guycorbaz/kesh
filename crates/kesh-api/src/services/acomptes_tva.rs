//! Les acomptes du décompte annuel — Story 87-5a (Epic 87, conception § 6.3),
//! `GET /api/v1/vat-instalments?year=`, et ce que les écritures des acomptes
//! (`routes/vat_instalments.rs`) et le détail d'un décompte
//! (`depots_tva::detail_de`) en réemploient.
//!
//! **Lecture seule, sans trace** : tous rôles, clés d'API `read` comprises ;
//! jamais au MCP. Règles R1 à R8 (`services/mod.rs`) : première instruction
//! `acces.exiger(EXIGENCE_LIRE_ACOMPTES)`, puis la validation de `year` (R6),
//! puis les lectures ; le patron est celui de l'échéancier (87-4, C-4-16).
//!
//! Ce module **assemble** ; les règles sont ailleurs :
//!
//! - les notices d'une saisie et l'avertissement de révocation :
//!   `kesh_core::accounting::vat_instalments` ;
//! - les acomptes légaux et le statut d'un acompte : `vat_calendar`
//!   (`acomptes_attendus`, `statut_d_acompte`, 87-4) ;
//! - le reste à payer : `paiement_tva::comparaison_de` appelé sur la version
//!   initiale retenue avec le total payé (`montant_de_comparaison`, 104-3) ;
//! - l'impôt de la version : `depots_tva::montant_calcule`.
//!
//! **Les acomptes se lisent sans verrou** (règle (i) du rang 4 bis, doc-comment
//! de `kesh_db::repositories::vat_returns`).

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_calendar;
use kesh_core::accounting::vat_instalments::{
    self, AcompteSaisi, NOTICE_BELOW_MINIMUM, NOTICE_DUE_DATE_UNEXPECTED,
    NOTICE_PAID_AMOUNT_DIFFERS, NOTICE_SEQUENCE_UNEXPECTED, NOTICE_TOO_LOW, NOTICE_YEAR_NOT_YEARLY,
    NoticeAcompte,
};
use kesh_core::accounting::vat_lines::format_vat_rate;
use kesh_core::accounting::vat_payment::montant_en_texte;
use kesh_core::accounting::vat_settings::{Inscription, ReglageAnnee};
use kesh_db::entities::Role;
use kesh_db::entities::vat_instalment::VatInstalmentRecord;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::vat_instalments::{self as depot, TotauxDesAcomptes};
use kesh_db::repositories::{vat_returns, vat_settings};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::errors::AppError;
use crate::services::acces::{ContexteAcces, Exigence};
use crate::services::depots_tva::{self, Notice, notice};
use crate::services::paiement_tva;
use crate::services::parametres::annee_unique;
use crate::services::poignees::Lecture;

/// Lire les acomptes : tous rôles (comme les décomptes déposés) ; jamais servi
/// au MCP (C-5a-12).
pub const EXIGENCE_LIRE_ACOMPTES: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Saisir, modifier, supprimer un acompte : Comptable et Administrateur, comme
/// le dépôt d'un décompte (C-5a-8, C-5a-12) ; jamais servi au MCP.
pub const EXIGENCE_SAISIR_ACOMPTES: Exigence = Exigence {
    role_api: Role::Comptable,
    portee_mcp: None,
};

fn invariant(e: String) -> AppError {
    AppError::Database(DbError::Invariant(e))
}

// ---------------------------------------------------------------------------
// Les formes rendues
// ---------------------------------------------------------------------------

/// Un acompte saisi, tel que l'API le rend (AC-7).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcompteRendu {
    pub id: i64,
    pub year: i16,
    pub sequence: i8,
    pub due_date: NaiveDate,
    pub amount: String,
    pub rf_reference: Option<String>,
    pub note: Option<String>,
    pub payment_entry_id: Option<i64>,
    /// Le montant de l'écriture de paiement, `null` tant que l'acompte n'est
    /// pas payé (revue de code P1, M-1). C'est ce montant que le reste à payer
    /// impute (C-0-26) ; s'il diffère de `amount`,
    /// `VAT_INSTALMENT_PAID_AMOUNT_DIFFERS` le signale, pour information.
    pub paid_amount: Option<String>,
    /// `open`, `paid` ou `overdue` (`nothing_due` jamais : le montant est
    /// positif).
    pub status: &'static str,
    pub interest_from: Option<NaiveDate>,
    pub version: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub notices: Vec<Notice>,
}

/// Le réglage de l'année, en une ligne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReglageServi {
    pub method: &'static str,
    pub periodicity: &'static str,
}

/// Un acompte légal attendu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcompteAttenduServi {
    pub sequence: u32,
    pub due_date: NaiveDate,
    pub share: String,
}

/// Le résumé de l'année (AC-7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeDesAcomptes {
    pub invoiced_total: String,
    pub paid_total: String,
    /// La version initiale retenue ; `null` tant qu'il n'y en a pas.
    pub annual_return_id: Option<i64>,
    /// L'impôt de la version retenue (avant imputation).
    pub annual_tax: Option<String>,
    /// Le reste à payer, signé (négatif : l'AFC rembourse le trop-versé).
    pub remaining_to_pay: Option<String>,
}

/// `GET /api/v1/vat-instalments?year=` (AC-7).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcomptesDeLAnnee {
    pub year: i32,
    /// La date qui juge les statuts (C-5a-15).
    pub today: NaiveDate,
    pub setting: Option<ReglageServi>,
    pub expected: Vec<AcompteAttenduServi>,
    pub instalments: Vec<AcompteRendu>,
    pub summary: ResumeDesAcomptes,
    pub notices: Vec<Notice>,
}

/// Le champ `instalments` du détail d'un décompte (AC-10) : posé pour la seule
/// version initiale retenue.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcomptesDuDecompte {
    pub invoiced_total: String,
    pub paid_total: String,
    pub annual_tax: String,
    pub remaining_to_pay: String,
    pub count: i64,
    pub notices: Vec<Notice>,
}

// ---------------------------------------------------------------------------
// Les notices traduites
// ---------------------------------------------------------------------------

/// Un pourcentage des `params` (chaîne à point, sans zéro final) écrit dans la
/// langue des messages par la **seule** fonction serveur d'écriture d'un taux
/// (C-5a-19) : « 49,99 % » en français.
fn pourcent(texte: &str) -> String {
    texte
        .parse::<Decimal>()
        .map(|v| {
            format_vat_rate(
                &v,
                crate::helpers::langue_taux(crate::errors::locale_des_messages()),
            )
        })
        .unwrap_or_else(|_| texte.to_string())
}

/// Le rapport de la notice de révocation, écrit dans la langue des messages ;
/// un rapport tronqué à zéro (acomptes minuscules) s'écrit « < 0,01 % », jamais
/// « 0 % » à côté d'un acompte saisi (revue de code P1, L-12).
fn ratio_ecrit(texte: &str) -> String {
    match texte.parse::<Decimal>() {
        Ok(v) if v.is_zero() => format!("< {}", pourcent("0.01")),
        _ => pourcent(texte),
    }
}

/// Le message traduit d'une notice d'acompte, sous la clé
/// `depots_tva::cle_de_la_notice` (`vat-return-notice-…`) ; montants par
/// `format_money`, dates par `format_date`, pourcentages par [`pourcent`].
pub fn notice_traduite(n: &NoticeAcompte) -> Notice {
    let p = &n.params;
    let texte = |cle: &str| {
        p[cle]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| p[cle].to_string())
    };
    let montant = |cle: &str| {
        texte(cle)
            .parse::<Decimal>()
            .map(|m| kesh_i18n::format_money(&m))
            .unwrap_or_else(|_| texte(cle))
    };
    let date = |cle: &str| {
        texte(cle)
            .parse::<NaiveDate>()
            .map(|d| kesh_i18n::format_date(&d))
            .unwrap_or_else(|_| texte(cle))
    };
    let (args, defaut): (Vec<(&str, String)>, String) = match n.code {
        NOTICE_YEAR_NOT_YEARLY => (
            vec![("year", texte("year"))],
            format!(
                "L’année {} n’est pas au décompte annuel : l’AFC ne facture des acomptes qu’au décompte annuel (art. 86a LTVA). Kesh enregistre l’acompte tel quel.",
                texte("year")
            ),
        ),
        NOTICE_SEQUENCE_UNEXPECTED => (
            vec![
                ("sequence", texte("sequence")),
                ("expectedCount", texte("expectedCount")),
            ],
            format!(
                "L’acompte n° {} n’est pas prévu : la méthode de l’année en compte {} (art. 86a LTVA). Kesh l’enregistre tel quel.",
                texte("sequence"),
                texte("expectedCount")
            ),
        ),
        NOTICE_DUE_DATE_UNEXPECTED => (
            vec![
                ("dueDate", date("dueDate")),
                ("expectedDueDate", date("expectedDueDate")),
            ],
            format!(
                "L’échéance du {} n’est pas l’échéance légale de cet acompte ({}) : vérifiez la facture de l’AFC. Kesh l’enregistre telle quelle.",
                date("dueDate"),
                date("expectedDueDate")
            ),
        ),
        NOTICE_BELOW_MINIMUM => (
            vec![
                ("amount", montant("amount")),
                ("minimum", montant("minimum")),
            ],
            format!(
                "Le montant de {} CHF est inférieur au minimum d’un acompte ({} CHF) : vérifiez la facture de l’AFC. Kesh l’enregistre tel quel.",
                montant("amount"),
                montant("minimum")
            ),
        ),
        NOTICE_TOO_LOW => (
            vec![
                ("invoicedTotal", montant("invoicedTotal")),
                ("annualTax", montant("annualTax")),
                ("ratio", ratio_ecrit(&texte("ratio"))),
                ("thresholdPercent", pourcent(&texte("thresholdPercent"))),
            ],
            format!(
                "Les acomptes saisis ({} CHF) représentent {} de l’impôt annuel ({} CHF), moins de {} : l’AFC peut révoquer le décompte annuel dès la période suivante (Info TVA 15, ch. 2.1.5).",
                montant("invoicedTotal"),
                ratio_ecrit(&texte("ratio")),
                montant("annualTax"),
                pourcent(&texte("thresholdPercent"))
            ),
        ),
        NOTICE_PAID_AMOUNT_DIFFERS => (
            vec![
                ("amount", montant("amount")),
                ("paidAmount", montant("paidAmount")),
                ("gap", montant("gap")),
            ],
            format!(
                "Le paiement de {} CHF ne correspond pas au montant de l’acompte ({} CHF), un écart de {} CHF : le reste à payer du décompte annuel compte le montant payé. Vérifiez auprès de l’AFC.",
                montant("paidAmount"),
                montant("amount"),
                montant("gap")
            ),
        ),
        autre => (Vec::new(), autre.to_string()),
    };
    notice(n.code, p.clone(), &args, &defaut)
}

// ---------------------------------------------------------------------------
// Les briques partagées
// ---------------------------------------------------------------------------

/// L'acompte d'un enregistrement, pour les notices.
pub fn acompte_saisi(a: &VatInstalmentRecord) -> Result<AcompteSaisi, AppError> {
    Ok(AcompteSaisi {
        year: i32::from(a.year),
        sequence: u32::try_from(a.sequence)
            .map_err(|_| invariant(format!("vat_instalments {} : séquence", a.id)))?,
        due_date: a.due_date,
        amount: a.amount,
    })
}

/// La notice d'écart d'un paiement (revue de code P1, M-1), traduite : `None`
/// si le montant payé égale le montant saisi. Servie au détail d'un acompte
/// payé et aux propositions et acceptations du rapprochement.
pub fn notice_d_ecart_de_paiement(montant: Decimal, paye: Decimal) -> Option<Notice> {
    vat_instalments::notice_d_ecart_de_paiement(montant, paye).map(|n| notice_traduite(&n))
}

/// La forme rendue d'un acompte : statut au jour `aujourd_hui` par
/// `vat_calendar::statut_d_acompte` (aucune seconde règle du retard), notices
/// de la saisie sous le réglage de son année, puis la notice d'écart si
/// `paye` (le montant de l'écriture de paiement) diffère du montant saisi.
pub fn acompte_rendu(
    a: &VatInstalmentRecord,
    reglage: Option<&ReglageAnnee>,
    aujourd_hui: NaiveDate,
    paye: Option<Decimal>,
) -> Result<AcompteRendu, AppError> {
    let s = vat_calendar::statut_d_acompte(
        a.due_date,
        Some((a.payment_entry_id.is_some(), a.amount)),
        aujourd_hui,
    );
    let paye = paye.filter(|_| a.payment_entry_id.is_some());
    let mut notices: Vec<Notice> =
        vat_instalments::notices_d_un_acompte(&acompte_saisi(a)?, reglage)
            .iter()
            .map(notice_traduite)
            .collect();
    notices.extend(paye.and_then(|p| notice_d_ecart_de_paiement(a.amount, p)));
    Ok(AcompteRendu {
        id: a.id,
        year: a.year,
        sequence: a.sequence,
        due_date: a.due_date,
        amount: montant_en_texte(a.amount),
        rf_reference: a.rf_reference.clone(),
        note: a.note.clone(),
        payment_entry_id: a.payment_entry_id,
        paid_amount: paye.map(montant_en_texte),
        status: s.status.as_str(),
        interest_from: s.interest_from,
        version: a.version,
        created_at: a.created_at,
        updated_at: a.updated_at,
        notices,
    })
}

/// Le réglage d'une année et les inscriptions de la société (une année sans
/// réglage se lit : `None`).
async fn reglage_de_l_annee(
    lecture: &Lecture,
    company_id: i64,
    year: i32,
) -> Result<(Option<ReglageAnnee>, Vec<Inscription>), AppError> {
    let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
    let (registrations, annees) = vat_settings::load_for_company_on(&mut conn, company_id).await?;
    let inscriptions = registrations.iter().map(|r| r.inscription()).collect();
    let reglage = match annees.iter().find(|a| i32::from(a.year) == year) {
        Some(a) => Some(
            a.reglage()
                .ok_or_else(|| invariant(format!("vat_years {} : énumération inconnue", a.id)))?,
        ),
        None => None,
    };
    Ok((reglage, inscriptions))
}

/// Le réglage de l'année d'un acompte, pour ses notices (routes d'écriture) —
/// première instruction : l'exigence d'écriture (R2).
pub async fn reglage_pour_la_saisie(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
) -> Result<Option<ReglageAnnee>, AppError> {
    acces.exiger(EXIGENCE_SAISIR_ACOMPTES)?;
    Ok(reglage_de_l_annee(lecture, acces.company_id(), year)
        .await?
        .0)
}

/// Les acomptes imputés sur `v` (AC-10) : `None` hors de la version initiale
/// retenue (`paiement_tva::est_l_initiale_retenue`) ; sinon les totaux de
/// l'année, l'impôt de la version (`montant_calcule` de **son** instantané),
/// le reste à payer (`comparaison_de` avec le total payé) et l'avertissement de
/// révocation (méthode de l'instantané).
pub fn acomptes_du_decompte(
    v: &VatReturnRecord,
    totaux: TotauxDesAcomptes,
) -> Result<Option<AcomptesDuDecompte>, AppError> {
    if !paiement_tva::est_l_initiale_retenue(v)? {
        return Ok(None);
    }
    let impot = depots_tva::montant_calcule(&v.instantane()?);
    let reste = paiement_tva::comparaison_de(v, None, totaux.paid)?.computed_amount_due;
    let notices = vat_instalments::notice_de_revocation(impot, totaux.invoiced, v.method()?)
        .iter()
        .map(notice_traduite)
        .collect();
    Ok(Some(AcomptesDuDecompte {
        invoiced_total: montant_en_texte(totaux.invoiced),
        paid_total: montant_en_texte(totaux.paid),
        annual_tax: montant_en_texte(impot),
        remaining_to_pay: montant_en_texte(reste),
        count: totaux.count,
        notices,
    }))
}

// ---------------------------------------------------------------------------
// La lecture de l'année (AC-7)
// ---------------------------------------------------------------------------

/// Les acomptes d'une année : `paires` sont les paramètres de requête bruts ;
/// `year` y est requis et unique (`400` sinon), jugé **après** l'exigence.
pub async fn acomptes_de_l_annee(
    acces: &ContexteAcces,
    lecture: &Lecture,
    paires: &[(String, String)],
) -> Result<AcomptesDeLAnnee, AppError> {
    acces.exiger(EXIGENCE_LIRE_ACOMPTES)?;
    let year = annee_unique(paires)?;
    let aujourd_hui = lecture.aujourd_hui();
    let company_id = acces.company_id();

    let (reglage, inscriptions) = reglage_de_l_annee(lecture, company_id, year).await?;
    // Les lignes et les montants payés dans **une** transaction de lecture (un
    // instantané) ; les totaux dérivés des lignes lues (revue de code P1, L-8),
    // le total payé aux montants des écritures (C-0-26).
    let (saisis, payes) = {
        let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
        depot::list_by_year_with_paid_on(&mut conn, company_id, year).await?
    };
    let totaux = TotauxDesAcomptes::des_acomptes(&saisis, &payes);
    let versions = vat_returns::list_by_year(lecture.pool(), company_id, year).await?;

    let mut retenue = None;
    for v in &versions {
        if paiement_tva::est_l_initiale_retenue(v)? {
            retenue = Some(v);
            break;
        }
    }
    let (summary, notices) = match retenue {
        None => (
            ResumeDesAcomptes {
                invoiced_total: montant_en_texte(totaux.invoiced),
                paid_total: montant_en_texte(totaux.paid),
                annual_return_id: None,
                annual_tax: None,
                remaining_to_pay: None,
            },
            Vec::new(),
        ),
        Some(v) => {
            let a = acomptes_du_decompte(v, totaux)?
                .ok_or_else(|| invariant(format!("vat_returns {} : version retenue", v.id)))?;
            (
                ResumeDesAcomptes {
                    invoiced_total: a.invoiced_total,
                    paid_total: a.paid_total,
                    annual_return_id: Some(v.id),
                    annual_tax: Some(a.annual_tax),
                    remaining_to_pay: Some(a.remaining_to_pay),
                },
                a.notices,
            )
        }
    };
    let expected = reglage
        .as_ref()
        .map(|r| vat_calendar::acomptes_attendus(r, &inscriptions))
        .unwrap_or_default()
        .into_iter()
        .map(|a| AcompteAttenduServi {
            sequence: a.sequence,
            due_date: a.due_date,
            share: a.share.to_string(),
        })
        .collect();
    let instalments = saisis
        .iter()
        .map(|a| {
            acompte_rendu(
                a,
                reglage.as_ref(),
                aujourd_hui,
                depot::montant_paye(&payes, a.id),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(AcomptesDeLAnnee {
        year,
        today: aujourd_hui,
        setting: reglage.as_ref().map(|r| ReglageServi {
            method: r.method.as_str(),
            periodicity: r.periodicity.as_str(),
        }),
        expected,
        instalments,
        summary,
        notices,
    })
}

/// L'acompte écrit (création, modification), rendu après le commit avec ses
/// notices — première instruction : l'exigence de lecture (R2).
pub async fn acompte_de_l_enregistrement(
    acces: &ContexteAcces,
    lecture: &Lecture,
    a: &VatInstalmentRecord,
) -> Result<AcompteRendu, AppError> {
    acces.exiger(EXIGENCE_LIRE_ACOMPTES)?;
    let (reglage, _) = reglage_de_l_annee(lecture, acces.company_id(), i32::from(a.year)).await?;
    let paye = match a.payment_entry_id {
        None => None,
        Some(_) => {
            let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
            let payes =
                depot::paid_amounts_by_year_on(&mut conn, acces.company_id(), i32::from(a.year))
                    .await?;
            depot::montant_paye(&payes, a.id)
        }
    };
    acompte_rendu(a, reglage.as_ref(), lecture.aujourd_hui(), paye)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// AC-18 : chaque code de notice d'acompte a sa clé dans les quatre
    /// catalogues (sous `cle_de_la_notice`) ; les pourcentages des messages sont
    /// éprouvés par `vat_instalments_e2e.rs` (T-27, quatre locales).
    #[test]
    fn chaque_notice_a_sa_cle_dans_les_quatre_catalogues() {
        let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
        let mut codes: Vec<&str> = vat_instalments::NOTICE_CODES.to_vec();
        codes.push(NOTICE_TOO_LOW);
        codes.push(NOTICE_PAID_AMOUNT_DIFFERS);
        for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
            let texte = std::fs::read_to_string(racine.join(locale).join("messages.ftl"))
                .unwrap_or_else(|e| panic!("{locale} : {e}"));
            for code in &codes {
                let cle = depots_tva::cle_de_la_notice(code);
                assert!(
                    texte.lines().any(|l| l.starts_with(&format!("{cle} ="))),
                    "{locale} : clé {cle} absente"
                );
            }
            for cle in [
                "error-vat-instalment-not-found",
                "error-vat-instalment-paid",
                "error-vat-instalment-sequence-taken",
                "reconciliation-vat-instalment-entry-description",
                "audit-log-entity-vat-instalment",
            ] {
                assert!(
                    texte.lines().any(|l| l.starts_with(&format!("{cle} ="))),
                    "{locale} : clé {cle} absente"
                );
            }
        }
    }

    /// Revue de code P1, L-12 (resserré à la P2, L3) : un rapport tronqué à
    /// zéro s'écrit « < 0,01 % » (langue des messages par défaut, le français :
    /// aucun catalogue chargé dans un test), jamais « 0 % » ; un rapport non
    /// nul passe tel quel par `format_vat_rate`.
    #[test]
    fn l12_ratio_minuscule_ecrit_sous_le_centieme() {
        assert_eq!(ratio_ecrit("0"), "< 0,01 %");
        assert_eq!(ratio_ecrit("40"), "40 %");
        assert_eq!(ratio_ecrit("49.99"), "49,99 %");
    }
}
