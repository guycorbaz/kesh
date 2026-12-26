//! L'échéancier de la TVA — Story 87-4 (Epic 87, conception § 3.3),
//! `GET /api/v1/vat-calendar?year=`.
//!
//! **Lecture seule, sans trace** (comme `GET /vat-returns?year=`) : aucune
//! écriture, aucune entrée d'audit. Tout rôle, clés d'API `read` comprises ;
//! jamais au MCP (C-4-10). Règles R1 à R8 (`services/mod.rs`) : première
//! instruction `acces.exiger(EXIGENCE_LIRE_ECHEANCIER)`, puis la validation de
//! `year` (R6), puis les lectures.
//!
//! Ce service **assemble** ; il ne calcule rien qui existe ailleurs :
//!
//! 1. les périodes et leur statut de dépôt : `depots_tva::depots_de_l_annee` ;
//! 2. le réglage et les inscriptions : `vat_settings::load_for_company_on` (une
//!    année sans réglage se lit, sans `409`) ;
//! 3. les délais de correction : `concordance_annuelle::delais_de_l_annee_sur`,
//!    la périodicité supposée marquée par
//!    [`vat_calendar::delais_de_l_echeancier`] ;
//! 4. le chiffre d'affaires approché : `vat_form::lignes_codees_des_roles`
//!    (`Base`, `BaseDeferred`), `codes_des_lignes`,
//!    `account_balances::revenue_movement`, puis
//!    [`vat_calendar::choisir_le_chiffre`] ;
//! 5. le paiement de la version courante d'une période :
//!    `paiement_tva::paiement_de_la_version` (celle du détail, C-0-12, C-4-22) ;
//! 6. l'assemblage par les fonctions pures de `vat_calendar`.
//!
//! **Angle mort écrit (revue de code P1, L9)** : les périodes et leur statut de
//! dépôt se lisent sur la connexion de `depots_de_l_annee`, les versions sur une
//! seconde, sans instantané commun ; un décompte déposé **entre** les deux
//! lectures peut donner, le temps d'une lecture, une période dont `filing` et
//! `payment` ne disent pas la même version. Aucune erreur n'en naît (une version
//! courante ne se supprime jamais) ; la lecture suivante est juste.

use chrono::NaiveDate;
use kesh_core::accounting::vat_annual::DelaiDeCorrection;
use kesh_core::accounting::vat_calendar::{
    self, AcompteSaisiLu, EtatDeDepot, FaitsDeLEcheancier, NoticeEcheancier, StatutDeDepot,
};
use kesh_core::accounting::vat_form::PeriodeCalendaire;
use kesh_core::accounting::vat_lines::VatLineRole;
use kesh_core::accounting::vat_payment::montant_en_texte;
use kesh_core::accounting::vat_returns::VatReturnKind;
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, SEUIL_LIBERATION, VatPeriodicity,
};
use kesh_db::entities::Role;
use kesh_db::entities::vat_instalment::VatInstalmentRecord;
use kesh_db::entities::vat_return::VatReturnRecord;
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::{
    account_balances, vat_form, vat_instalments, vat_returns, vat_settings,
};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::errors::AppError;
use crate::services::acces::{ContexteAcces, Exigence};
use crate::services::concordance_annuelle::delais_de_l_annee_sur;
use crate::services::depots_tva::{self, Notice, PeriodeEtDepot, notice};
use crate::services::paiement_tva::{self, ComparaisonRendue};
use crate::services::parametres::annee_unique;
use crate::services::poignees::Lecture;

/// Lire l'échéancier : tous rôles (comme les décomptes déposés) ; jamais servi
/// au MCP (C-4-10).
pub const EXIGENCE_LIRE_ECHEANCIER: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Le réglage de l'année, en une ligne.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReglageServi {
    pub method: &'static str,
    pub periodicity: &'static str,
    pub consideration: &'static str,
}

/// Le paiement d'une période : celui du détail de sa version courante
/// (`paymentStatus` ↔ `status`, `interestFrom` ↔ `interestFrom`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaiementServi {
    /// `open`, `paid`, `overdue`, `nothing_due`.
    pub status: &'static str,
    /// `payment`, `refund`, ou `null` (montant nul ou inconnu, rectificatif
    /// non confirmé : C-4-26).
    pub direction: Option<&'static str>,
    /// Le montant confirmé, `null` tant qu'il ne l'est pas.
    pub amount_due: Option<String>,
    /// Le montant de comparaison de l'Epic 104, `null` sans version remplacée.
    pub comparison: Option<ComparaisonRendue>,
    pub interest_from: Option<NaiveDate>,
}

/// Une période de l'échéancier : celle de `GET /vat-returns` (champs aplatis,
/// `filing` tel quel), augmentée de ses échéances et statuts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeDeLEcheancier {
    #[serde(flatten)]
    pub periode: PeriodeEtDepot,
    pub filing_due: NaiveDate,
    pub payment_due_date: Option<NaiveDate>,
    pub deadline_status: &'static str,
    pub filing_interest_from: Option<NaiveDate>,
    pub payment: Option<PaiementServi>,
}

/// Un acompte de l'échéancier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcompteServi {
    pub sequence: u32,
    pub due_date: NaiveDate,
    /// La part de l'impôt d'un acompte légal ; `null` pour un acompte saisi
    /// (Story 87-5a).
    pub share: Option<String>,
    /// Le montant d'un acompte saisi (87-5a) ; `null` pour un acompte légal.
    pub amount: Option<String>,
    /// L'acompte saisi (87-5a) ; `null` pour un acompte légal.
    pub instalment_id: Option<i64>,
    pub status: &'static str,
    pub interest_from: Option<NaiveDate>,
}

/// Les acomptes de l'année : `legal` (87-4) ou `recorded` (87-5a).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AcomptesServis {
    pub source: &'static str,
    pub items: Vec<AcompteServi>,
}

/// Le chiffre d'affaires approché, sa base et le seuil de libération.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChiffreServi {
    pub amount: String,
    pub basis: &'static str,
    pub threshold: String,
}

/// `GET /api/v1/vat-calendar?year=` (AC-10).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Echeancier {
    pub year: i32,
    pub today: NaiveDate,
    pub setting: Option<ReglageServi>,
    pub registered: bool,
    pub periods: Vec<PeriodeDeLEcheancier>,
    pub correction_deadlines: Vec<DelaiDeCorrection>,
    pub instalments: Option<AcomptesServis>,
    pub turnover: Option<ChiffreServi>,
    pub notices: Vec<Notice>,
}

fn invariant(e: String) -> AppError {
    AppError::Database(DbError::Invariant(e))
}

/// L'échéancier d'une année : `paires` sont les paramètres de requête bruts ;
/// `year` y est requis et unique (`400` sinon), jugé **après** l'exigence.
pub async fn echeancier(
    acces: &ContexteAcces,
    lecture: &Lecture,
    paires: &[(String, String)],
) -> Result<Echeancier, AppError> {
    acces.exiger(EXIGENCE_LIRE_ECHEANCIER)?;
    let year = annee_unique(paires)?;
    let aujourd_hui = lecture.aujourd_hui();
    let company_id = acces.company_id();

    // 1. Les périodes et leur statut de dépôt (sa propre connexion).
    let depots = depots_tva::depots_de_l_annee(acces, lecture, year, None).await?;

    let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
    // 2. Le réglage et les inscriptions.
    let (registrations, annees) = vat_settings::load_for_company_on(&mut conn, company_id).await?;
    let inscriptions: Vec<Inscription> = registrations.iter().map(|r| r.inscription()).collect();
    let reglage: Option<ReglageAnnee> = match annees.iter().find(|a| i32::from(a.year) == year) {
        Some(a) => Some(
            a.reglage()
                .ok_or_else(|| invariant(format!("vat_years {} : énumération inconnue", a.id)))?,
        ),
        None => None,
    };
    let periodicite = reglage
        .as_ref()
        .map_or(VatPeriodicity::Quarterly, |r| r.periodicity);
    let inscrit = vat_calendar::annee_inscrite(&inscriptions, year);

    // 3. Les délais de correction (périodicité supposée sans réglage).
    let delais = vat_calendar::delais_de_l_echeancier(
        delais_de_l_annee_sur(&mut conn, company_id, year, periodicite, aujourd_hui).await?,
        year,
        reglage.is_some(),
        inscrit,
    );

    // 4. Le chiffre d'affaires approché : toujours les deux lectures.
    let (du, au) = bornes_de_l_annee(year)?;
    let lignes = vat_form::lignes_codees_des_roles(
        &mut *conn,
        company_id,
        du,
        au,
        [VatLineRole::Base, VatLineRole::BaseDeferred],
    )
    .await?;
    let codes = vat_form::codes_des_lignes(&mut *conn, company_id, &lignes).await?;
    let mouvement = account_balances::revenue_movement(&mut conn, company_id, du, au).await?;
    let chiffre = vat_calendar::choisir_le_chiffre(
        vat_calendar::chiffre_d_affaires_par_codes(&lignes, &codes),
        vat_calendar::a_des_ventes_codees(&lignes, &codes),
        mouvement,
    );

    // 5. Les versions de l'année, pour le paiement de la version courante, et
    //    les acomptes saisis (Story 87-5a), lus une fois pour l'année, sans
    //    verrou : leur total payé s'impute sur la version initiale retenue.
    let versions = vat_returns::list_by_year_on(&mut conn, company_id, year).await?;
    // Les acomptes et leurs montants payés d'un même instantané ; le total payé
    // en dérive (revue de code P1, L-8), aux montants des écritures (C-0-26).
    let (saisis, payes) =
        vat_instalments::list_by_year_with_paid_on(&mut conn, company_id, year).await?;
    let acomptes_payes = vat_instalments::TotauxDesAcomptes::des_acomptes(&saisis, &payes).paid;
    drop(conn);

    // 6. L'assemblage.
    let mut periods = Vec::with_capacity(depots.periods.len());
    for p in depots.periods {
        periods.push(periode_de_l_echeancier(
            p,
            periodicite,
            &versions,
            acomptes_payes,
            aujourd_hui,
        )?);
    }
    let instalments = acomptes_servis(reglage.as_ref(), &inscriptions, &saisis, aujourd_hui)?;
    let notices = vat_calendar::notices(&FaitsDeLEcheancier {
        year,
        aujourd_hui,
        inscrit,
        reglage_present: reglage.is_some(),
        chiffre,
        mouvement_des_produits: mouvement,
        delais: &delais,
        periodicite_supposee: periodicite,
        // Revue de code P3 (LOW-1) : l'avis des 60 jours ne vaut que si une
        // période listée est inscrite (une échéance y court).
        periodes_infra_annuelles: periods.iter().any(|p| p.periode.periode.from.is_some())
            && vat_calendar::est_infra_annuelle(periodicite),
    });
    Ok(Echeancier {
        year,
        today: aujourd_hui,
        setting: reglage.as_ref().map(|r| ReglageServi {
            method: r.method.as_str(),
            periodicity: r.periodicity.as_str(),
            consideration: r.consideration.as_str(),
        }),
        registered: inscrit,
        periods,
        correction_deadlines: delais,
        instalments,
        turnover: chiffre.map(|c| ChiffreServi {
            amount: montant_en_texte(c.amount),
            basis: c.basis.as_str(),
            threshold: montant_en_texte(SEUIL_LIBERATION),
        }),
        notices: notices.iter().map(notice_traduite).collect(),
    })
}

/// Le 1er janvier et le 31 décembre de `year` (déjà bornée de 1000 à 9999).
fn bornes_de_l_annee(year: i32) -> Result<(NaiveDate, NaiveDate), AppError> {
    match (
        NaiveDate::from_ymd_opt(year, 1, 1),
        NaiveDate::from_ymd_opt(year, 12, 31),
    ) {
        (Some(du), Some(au)) => Ok((du, au)),
        _ => Err(invariant(format!("année {year} hors calendrier"))),
    }
}

/// Une période de `GET /vat-returns` augmentée de ses échéances (AC-2), de son
/// statut d'échéance (AC-3) et du paiement de sa version courante (AC-4).
fn periode_de_l_echeancier(
    p: PeriodeEtDepot,
    periodicite: VatPeriodicity,
    versions: &[VatReturnRecord],
    acomptes_payes: Decimal,
    aujourd_hui: NaiveDate,
) -> Result<PeriodeDeLEcheancier, AppError> {
    let calendaire = PeriodeCalendaire {
        numero: p.periode.number,
        du: p.periode.calendar_from,
        au: p.periode.calendar_till,
    };
    let echeances = vat_calendar::echeances_de_la_periode(&calendaire, periodicite);
    let depot = StatutDeDepot {
        status: EtatDeDepot::depuis(p.filing.status)
            .ok_or_else(|| invariant(format!("statut de dépôt « {} »", p.filing.status)))?,
        draft_id: p.filing.draft_id,
    };
    let statut = vat_calendar::statut_d_echeance(
        &depot,
        p.periode.from.is_some(),
        p.periode.till.unwrap_or(p.periode.calendar_till),
        echeances.filing_due,
        aujourd_hui,
    );
    let filing_interest_from =
        vat_calendar::interet_de_remise_depuis(statut, echeances.filing_due, aujourd_hui);
    let (payment_due_date, payment) = match p.filing.current_return_id {
        None => (Some(echeances.payment_due), None),
        Some(id) => {
            let v = versions
                .iter()
                .find(|v| v.id == id)
                .ok_or_else(|| invariant(format!("vat_returns {id} : version courante absente")))?;
            let remplacee = v
                .supersedes_id
                .and_then(|sid| versions.iter().find(|w| w.id == sid));
            match paiement_tva::paiement_de_la_version(v, remplacee, acomptes_payes, aujourd_hui)? {
                None => (None, None),
                Some(pv) => {
                    let non_confirme_rectificatif =
                        v.kind()? == VatReturnKind::Correction && v.amount_due.is_none();
                    let direction = pv
                        .montant
                        .filter(|_| !non_confirme_rectificatif)
                        .and_then(vat_calendar::sens_du_montant)
                        .map(|d| d.as_str());
                    (
                        pv.echeance,
                        Some(PaiementServi {
                            status: pv.statut.as_str(),
                            direction,
                            amount_due: v.amount_due.map(montant_en_texte),
                            comparison: pv
                                .comparaison
                                .as_ref()
                                .map(paiement_tva::comparaison_rendue),
                            interest_from: pv.interest_from,
                        }),
                    )
                }
            }
        }
    };
    Ok(PeriodeDeLEcheancier {
        periode: p,
        filing_due: echeances.filing_due,
        payment_due_date,
        deadline_status: statut.as_str(),
        filing_interest_from,
        payment,
    })
}

/// Les acomptes de l'année (Story 87-5a, AC-15) : les acomptes saisis
/// (`source: "recorded"`) dès qu'il y en a un, quelle que soit la périodicité ;
/// sinon les acomptes légaux d'une année annuelle (`source: "legal"`) ; `None`
/// s'il n'y a ni l'un ni l'autre — par [`vat_calendar::acomptes_de_l_echeancier`].
fn acomptes_servis(
    reglage: Option<&ReglageAnnee>,
    inscriptions: &[Inscription],
    saisis: &[VatInstalmentRecord],
    aujourd_hui: NaiveDate,
) -> Result<Option<AcomptesServis>, AppError> {
    let attendus = reglage
        .map(|r| vat_calendar::acomptes_attendus(r, inscriptions))
        .unwrap_or_default();
    let lus = saisis
        .iter()
        .map(|a| {
            Ok(AcompteSaisiLu {
                id: a.id,
                sequence: u32::try_from(a.sequence)
                    .map_err(|_| invariant(format!("vat_instalments {} : séquence", a.id)))?,
                due_date: a.due_date,
                amount: a.amount,
                rapproche: a.payment_entry_id.is_some(),
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    Ok(
        vat_calendar::acomptes_de_l_echeancier(&attendus, &lus, aujourd_hui).map(
            |(source, items)| AcomptesServis {
                source: source.as_str(),
                items: items
                    .into_iter()
                    .map(|a| AcompteServi {
                        sequence: a.sequence,
                        due_date: a.due_date,
                        share: a.share.map(|s| s.to_string()),
                        amount: a.amount.map(montant_en_texte),
                        instalment_id: a.instalment_id,
                        status: a.statut.status.as_str(),
                        interest_from: a.statut.interest_from,
                    })
                    .collect(),
            },
        ),
    )
}

/// Le libellé d'une base du chiffre d'affaires, dans la langue de
/// l'installation.
fn base_lisible(basis: &str) -> String {
    match basis {
        "vat_codes" => crate::errors::t(
            "vat-calendar-turnover-basis-vat-codes",
            "d’après les ventes codées",
        ),
        _ => crate::errors::t(
            "vat-calendar-turnover-basis-revenue-accounts",
            "d’après les comptes de produits",
        ),
    }
}

/// Le libellé d'une périodicité, dans la langue de l'installation (les clés des
/// réglages TVA) ; une valeur inconnue, brute.
fn periodicite_lisible(p: &str) -> String {
    match p {
        "monthly" => crate::errors::t("vat-settings-periodicity-monthly", "Mensuel"),
        "quarterly" => crate::errors::t("vat-settings-periodicity-quarterly", "Trimestriel"),
        "half_yearly" => crate::errors::t("vat-settings-periodicity-half-yearly", "Semestriel"),
        "yearly" => crate::errors::t("vat-settings-periodicity-yearly", "Annuel"),
        autre => autre.to_string(),
    }
}

/// Le message traduit d'une notice de l'échéancier (la fabrique de clés de
/// 84-4a : `vat-return-notice-vat-calendar-…`), dans la langue de
/// l'installation.
fn notice_traduite(n: &NoticeEcheancier) -> Notice {
    let texte = |cle: &str| n.params[cle].as_str().unwrap_or_default().to_string();
    let montant = |cle: &str| {
        texte(cle)
            .parse::<Decimal>()
            .map(|m| kesh_i18n::format_money(&m))
            .unwrap_or_default()
    };
    let year = n.params["year"].to_string();
    let (args, defaut): (Vec<(&str, String)>, String) = match n.code {
        vat_calendar::NOTICE_THRESHOLD_REACHED => (
            vec![
                ("year", year.clone()),
                ("turnover", montant("turnover")),
                ("threshold", montant("threshold")),
                ("basis", base_lisible(&texte("basis"))),
            ],
            format!(
                "Le chiffre d’affaires {year} ({}, {}) atteint le seuil de libération de {} CHF (art. 10 et 14 al. 3 LTVA) : l’assujettissement s’annonce à l’AFC dans les 30 jours (art. 66 LTVA). Kesh signale, il ne décide pas.",
                montant("turnover"),
                base_lisible(&texte("basis")),
                montant("threshold")
            ),
        ),
        vat_calendar::NOTICE_BELOW_THRESHOLD => (
            vec![
                ("year", year.clone()),
                ("turnover", montant("turnover")),
                ("threshold", montant("threshold")),
                ("basis", base_lisible(&texte("basis"))),
            ],
            format!(
                "Le chiffre d’affaires {year} ({}, {}) est resté sous le seuil de libération de {} CHF : si vous souhaitez être libéré, annoncez-le à l’AFC (art. 14 al. 5 LTVA). Kesh signale, il ne décide pas.",
                montant("turnover"),
                base_lisible(&texte("basis")),
                montant("threshold")
            ),
        ),
        vat_calendar::NOTICE_YEAR_NOT_SET => (
            vec![("year", year.clone())],
            format!(
                "L’année {year} n’est pas réglée dans Paramètres → TVA : ses périodes et leurs échéances ne sont pas connues."
            ),
        ),
        vat_calendar::NOTICE_PERIODICITY_ASSUMED => {
            // Revue de code P1 (M1) : sans exercice, le libellé de la fin
            // supposée ; (M2) la périodicité réellement supposée, nommée.
            let exercice = match n.params["fiscalYearName"].as_str() {
                Some(nom) if !nom.trim().is_empty() => nom.to_string(),
                _ => crate::errors::t(
                    "vat-calendar-fiscal-year-assumed-ref",
                    "l’exercice supposé clos au 31.12",
                ),
            };
            let periodicite = periodicite_lisible(&texte("periodicity"));
            (
                vec![
                    ("year", year.clone()),
                    ("fiscalYearName", exercice.clone()),
                    ("periodicity", periodicite.clone()),
                ],
                format!(
                    "La périodicité de {year} n’est pas réglée : la période de dépôt des corrections de {exercice} est calculée sur une périodicité supposée : {periodicite}."
                ),
            )
        }
        vat_calendar::NOTICE_DUE_DATE_UNCONFIRMED => (
            Vec::new(),
            "Les échéances sont calculées à 60 jours après la fin de la période (art. 71 et 86 LTVA) ; l’usage d’une date arrondie par l’AFC reste à confirmer.".to_string(),
        ),
        _ => (
            Vec::new(),
            "Kesh signale un point à vérifier sur l’échéancier.".to_string(),
        ),
    };
    notice(n.code, n.params.clone(), &args, &defaut)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// AC-17 — chaque code de la liste close a sa clé
    /// `vat-return-notice-vat-calendar-*` dans les quatre catalogues, et sa
    /// phrase propre.
    #[test]
    fn chaque_notice_a_sa_cle_dans_les_quatre_catalogues() {
        let catalogues = [
            include_str!("../../../kesh-i18n/locales/fr-CH/messages.ftl"),
            include_str!("../../../kesh-i18n/locales/de-CH/messages.ftl"),
            include_str!("../../../kesh-i18n/locales/it-CH/messages.ftl"),
            include_str!("../../../kesh-i18n/locales/en-CH/messages.ftl"),
        ];
        for code in vat_calendar::NOTICE_CODES {
            let cle = depots_tva::cle_de_la_notice(code);
            assert!(cle.starts_with("vat-return-notice-vat-calendar-"), "{cle}");
            for (i, c) in catalogues.iter().enumerate() {
                assert!(
                    c.lines().any(|l| l.starts_with(&format!("{cle} = "))),
                    "{cle} absente du catalogue {i}"
                );
            }
        }
        let phrases: std::collections::BTreeSet<String> = vat_calendar::NOTICE_CODES
            .iter()
            .map(|c| {
                notice_traduite(&NoticeEcheancier {
                    code: c,
                    params: serde_json::json!({ "year": 2027, "turnover": "1.00",
                        "threshold": "100000.00", "basis": "vat_codes", "fiscalYearName": "X" }),
                })
                .message
            })
            .collect();
        assert_eq!(phrases.len(), vat_calendar::NOTICE_CODES.len());
    }

    /// Revue de code P1 (M1, M2) — sans exercice, la notice nomme la fin
    /// supposée (jamais une place vide) ; la périodicité nommée est celle servie.
    #[test]
    fn periodicite_supposee_sans_exercice_et_periodicite_nommee() {
        let m = notice_traduite(&NoticeEcheancier {
            code: vat_calendar::NOTICE_PERIODICITY_ASSUMED,
            params: serde_json::json!({ "year": 2028, "fiscalYearName": null,
                "periodicity": "monthly" }),
        })
        .message
        .replace(['\u{2068}', '\u{2069}'], "");
        assert!(!m.contains("de  "), "{m}");
        assert!(m.contains("31.12"), "{m}");
        assert!(m.contains("Mensuel"), "{m}");
        assert!(!m.contains("trimestrielle"), "{m}");
    }
}
