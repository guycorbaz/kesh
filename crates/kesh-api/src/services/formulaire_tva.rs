//! Le formulaire de décompte de la TVA (méthode effective, et TDFN depuis la
//! Story 86-5a1) et la liste des
//! périodes d'une année — Story 83-1b (TVA-3 de la conception, ligne 3.1).
//!
//! Des **lectures sans trace qui rendent directement** (règle R5, patron de
//! `rapports::synthese_accueil`) : la concordance (83-3a) et l'export XML
//! (83-5b) les appellent telles quelles ; la version tracée est
//! [`rapports::formulaire_tva_rapport`](crate::services::rapports::formulaire_tva_rapport).
//!
//! **Un seul calcul** : les périodes, les bornes assujetties, le caractère
//! provisoire, les motifs d'indisponibilité et le formulaire sont les fonctions
//! pures de `kesh_core::accounting::vat_form` (Story 83-1a) ; ce module lit et
//! assemble, il ne calcule aucun chiffre et ne réécrit aucun contrôle. Le seul
//! refus jugé ici est `year_not_set`, qui précède l'existence d'un réglage, et
//! la forme du numéro de période.
//!
//! **Un seul instantané pour le formulaire** (`periodes_de_l_annee_tva`, qui ne
//! lit que le réglage et les inscriptions, n'en ouvre pas) : le réglage, les inscriptions, les lignes, les codes
//! et les taux se lisent sur la connexion d'un instantané de lecture cohérent
//! ([`ReadSnapshot`]) pris une fois au pool de la `Lecture`, si bien qu'une
//! écriture concurrente ne glisse pas entre le réglage et les lignes
//! ([`formulaire_tva_et_entree_sur`] reçoit une connexion : 83-3a y passe celle
//! de son propre instantané). La date du jour est celle de l'horloge de la
//! `Lecture` (jour de Zurich), jamais l'heure système.

use chrono::{Datelike, NaiveDate};
use kesh_core::accounting::vat_form::{
    EntreeFormulaire, FormulaireTva, MotifFormulaireIndisponible, PeriodeCalendaire,
    bornes_assujetties, calculer_formulaire, est_provisoire, motif_d_indisponibilite, periode,
    periodes_de_l_annee, suivre_les_gestes,
};
use kesh_core::accounting::vat_settings::{Inscription, ReglageAnnee, inscription_a_la_date};
use kesh_db::entities::VatRegistration;
use kesh_db::errors::{DbError, map_db_error};
use kesh_db::repositories::vat_form::PieceSansCode;
use kesh_db::repositories::{journal_entries, vat_form, vat_mode_transitions, vat_settings};
use kesh_db::snapshot::ReadSnapshot;
use serde::Serialize;
use sqlx::MySqlConnection;

use crate::errors::AppError;
use crate::services::acces::ContexteAcces;
use crate::services::poignees::Lecture;
use crate::services::rapports::EXIGENCES_FORMULAIRE_TVA;

/// Le réglage de l'année et les inscriptions suisses, lus sur la connexion ;
/// `409 year_not_set` si l'année n'a pas de ligne `vat_years`. La concordance
/// annuelle (84-5) l'appelle aussi.
pub(crate) async fn reglage_et_inscriptions(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
    period: Option<&str>,
) -> Result<(ReglageAnnee, Vec<Inscription>), AppError> {
    let (registrations, years) = vat_settings::load_for_company_on(conn, company_id).await?;
    let annee = years
        .iter()
        .find(|y| i32::from(y.year) == year)
        .ok_or_else(|| AppError::VatFormUnavailable {
            reason: MotifFormulaireIndisponible::YearNotSet,
            year,
            period: period.map(str::to_string),
            method: None,
        })?;
    let reglage = annee.reglage().ok_or_else(|| {
        AppError::Database(DbError::Invariant(format!(
            "vat_years {} : énumération inconnue",
            annee.id
        )))
    })?;
    let inscriptions = registrations.iter().map(|r| r.inscription()).collect();
    Ok((reglage, inscriptions))
}

/// Le refus `409` d'un motif rendu par `motif_d_indisponibilite` (83-1a) ;
/// `details.method` pour `method_not_served`.
pub(crate) fn refus_du_motif(
    motif: MotifFormulaireIndisponible,
    reglage: &ReglageAnnee,
    period: Option<&str>,
) -> AppError {
    AppError::VatFormUnavailable {
        reason: motif,
        year: reglage.year,
        period: period.map(str::to_string),
        method: (motif == MotifFormulaireIndisponible::MethodNotServed)
            .then(|| reglage.method.as_str()),
    }
}

/// Le numéro d'une période tel qu'écrit dans le chemin : des chiffres ASCII
/// seulement (ni signe ni blanc ; `01` vaut 1), dans `1..=n` pour la
/// périodicité de l'année ; sinon `404 VAT_PERIOD_NOT_FOUND`.
fn periode_du_chemin(reglage: &ReglageAnnee, brut: &str) -> Result<PeriodeCalendaire, AppError> {
    let trouvee = (!brut.is_empty() && brut.bytes().all(|b| b.is_ascii_digit()))
        .then(|| brut.parse::<u32>().ok())
        .flatten()
        .and_then(|n| periode(reglage.year, reglage.periodicity, n));
    trouvee.ok_or_else(|| AppError::VatPeriodNotFound {
        year: reglage.year,
        period: brut.to_string(),
        periodicity: reglage.periodicity.as_str(),
        count: periodes_de_l_annee(reglage.year, reglage.periodicity).len() as u32,
    })
}

/// Le formulaire de décompte d'une période **et son entrée**, lus sur la
/// connexion donnée (celle d'un instantané de lecture, pour la concordance).
///
/// Ordre des contrôles (AC-2) : `year_not_set`, puis le numéro de période
/// (`404`), puis méthode, mode et couverture, **par la fonction pure**
/// `motif_d_indisponibilite` ; puis la lecture des lignes de la période
/// calendaire, de leurs codes, des taux à la date, de l'historique des taux, et
/// le calcul. Exige `EXIGENCES_FORMULAIRE_TVA.affichage` avant toute lecture.
pub async fn formulaire_tva_et_entree_sur(
    conn: &mut MySqlConnection,
    acces: &ContexteAcces,
    aujourd_hui: NaiveDate,
    year: i32,
    period: &str,
) -> Result<(EntreeFormulaire, FormulaireTva), AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let company_id = acces.company_id();
    let (reglage, inscriptions) =
        reglage_et_inscriptions(conn, company_id, year, Some(period)).await?;
    let periode = periode_du_chemin(&reglage, period)?;
    if let Some(motif) = motif_d_indisponibilite(&reglage, &periode, &inscriptions) {
        return Err(refus_du_motif(motif, &reglage, Some(period)));
    }
    let entree = entree_de_la_periode_sur(
        conn,
        company_id,
        aujourd_hui,
        reglage,
        periode,
        inscriptions,
    )
    .await?;
    let formulaire = formulaire_qualifie(conn, company_id, &entree).await?;
    Ok((entree, formulaire))
}

/// Le calcul du formulaire, puis le geste permis sur l'écriture de chaque ligne
/// que la méthode de l'année ne compte pas (Story 86-9, revue P1 du point
/// bloquant) : la **seule** voie des services vers `calculer_formulaire`, pour que le
/// formulaire, le brouillon, le recalcul du dépôt et la concordance disent le même
/// geste.
pub(crate) async fn formulaire_qualifie(
    conn: &mut MySqlConnection,
    company_id: i64,
    entree: &EntreeFormulaire,
) -> Result<FormulaireTva, AppError> {
    let mut formulaire = calculer_formulaire(entree);
    let ecritures = formulaire.ecritures_non_servies();
    if !ecritures.is_empty() {
        let remedes =
            journal_entries::remedes_des_lignes_non_servies(conn, company_id, &ecritures).await?;
        formulaire.qualifier_les_lignes_non_servies(&remedes);
    }
    Ok(formulaire)
}

/// L'entrée du calcul d'une période calendaire quelconque, lue sur la connexion
/// (Story 84-5, D-8) : les lignes codées de la période, leurs codes, les taux à
/// la date et l'historique des taux. Partagée par le formulaire d'une période
/// ([`formulaire_tva_et_entree_sur`]) et la concordance annuelle (période
/// `numero = 0`, l'année entière) : aucune règle, aucun refus.
pub(crate) async fn entree_de_la_periode_sur(
    conn: &mut MySqlConnection,
    company_id: i64,
    aujourd_hui: NaiveDate,
    reglage: ReglageAnnee,
    periode: PeriodeCalendaire,
    inscriptions: Vec<Inscription>,
) -> Result<EntreeFormulaire, AppError> {
    let mut lignes =
        vat_form::lignes_codees_suisses(&mut *conn, company_id, periode.du, periode.au).await?;
    suivre_les_gestes(
        &mut lignes,
        &vat_mode_transitions::familles_des_gestes_in(conn, company_id).await?,
    );
    let codes = vat_form::codes_des_lignes(&mut *conn, company_id, &lignes).await?;
    let taux = vat_form::taux_des_lignes(conn, company_id, &lignes, &codes).await?;
    let historique_des_taux = vat_form::historique_des_taux(&mut *conn, company_id).await?;
    // Story 86-5a1 (AC-25) : les activités et les taux nets des années de la
    // période, lus quelle que soit la méthode. Aujourd'hui une seule année : le
    // formulaire et la concordance annuelle portent sur une période de l'année
    // civile. La plage couvre une période à cheval qu'aucun appelant ne produit
    // encore (angle mort assumé, C-5a1-2).
    let (activites, taux_nets) = vat_form::activites_et_taux_nets(
        &mut *conn,
        company_id,
        periode.du.year()..=periode.au.year(),
    )
    .await?;
    Ok(EntreeFormulaire {
        reglage,
        periode,
        inscriptions,
        lignes,
        codes,
        taux,
        historique_des_taux,
        aujourd_hui,
        activites,
        taux_nets,
    })
}

/// Le formulaire de décompte d'une période et son entrée (AC-6, D-1b-1) : la
/// seule fonction qui lit, sur un instantané de lecture pris une fois au pool de
/// la `Lecture`, au jour de son horloge. `year` est contrôlée par le handler
/// (`annee_du_chemin`, `400`) ; `period` est le segment brut du chemin.
pub async fn formulaire_tva_et_entree(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
) -> Result<(EntreeFormulaire, FormulaireTva), AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let mut instantane = ReadSnapshot::begin(lecture.pool()).await?;
    let lu = formulaire_tva_et_entree_sur(
        instantane.conn(),
        acces,
        lecture.aujourd_hui(),
        year,
        period,
    )
    .await?;
    instantane.finish().await?;
    Ok(lu)
}

/// [`formulaire_tva_et_entree`], l'entrée jetée.
pub async fn formulaire_tva(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
) -> Result<FormulaireTva, AppError> {
    formulaire_tva_et_entree(acces, lecture, year, period)
        .await
        .map(|(_, formulaire)| formulaire)
}

/// Les pièces dont l'écriture ne porte aucun code TVA et qui manquent au formulaire
/// d'une période ([`vat_form::pieces_sans_code`]), sur ses bornes calendaires :
/// un **avis** à côté du formulaire, qui n'entre ni dans le calcul, ni dans le
/// brouillon, ni dans l'export, et ne bloque rien. Mêmes refus que le formulaire
/// pour l'année et le numéro de période.
pub async fn pieces_sans_code_de_la_periode(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
    period: &str,
) -> Result<Vec<PieceSansCode>, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
    let (reglage, _) =
        reglage_et_inscriptions(&mut conn, acces.company_id(), year, Some(period)).await?;
    let periode = periode_du_chemin(&reglage, period)?;
    Ok(vat_form::pieces_sans_code(&mut *conn, acces.company_id(), periode.du, periode.au).await?)
}

/// Le corps de `GET /vat-periods/{year}/{period}/form` : le formulaire tel que
/// calculé, et l'avis des pièces sans code TVA, **omis quand il n'y en a pas** —
/// la réponse est alors celle du formulaire seul.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormulaireAffiche {
    #[serde(flatten)]
    pub form: FormulaireTva,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub uncoded_documents: Vec<PieceSansCode>,
}

/// Une période de la liste (AC-3) : bornes calendaires, bornes assujetties
/// (`null` si aucun jour n'est couvert), caractère provisoire, disponibilité du
/// formulaire et, sinon, son motif — celui que rendrait la route du formulaire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodeDeLaListe {
    pub number: u32,
    pub calendar_from: NaiveDate,
    pub calendar_till: NaiveDate,
    pub from: Option<NaiveDate>,
    pub till: Option<NaiveDate>,
    pub provisional: bool,
    pub available: bool,
    pub unavailable_reason: Option<MotifFormulaireIndisponible>,
}

/// La liste des périodes d'une année réglée (AC-3), `GET /vat-periods/{year}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodesDeLAnnee {
    pub year: i32,
    pub method: &'static str,
    pub periodicity: &'static str,
    pub consideration: &'static str,
    #[serde(rename = "roundPayableTo5ct")]
    pub round_payable_to_5ct: bool,
    pub periods: Vec<PeriodeDeLaListe>,
}

/// La liste des périodes d'une année (AC-3) : pour une année réglée (sinon `409
/// year_not_set`, `period: null`), chaque période de sa périodicité, calculée
/// par les seules fonctions pures de 83-1a ; le motif d'une période est celui
/// de `motif_d_indisponibilite`, que la route du formulaire appelle aussi.
/// Lecture sans trace (comme `GET /vat-settings`).
pub async fn periodes_de_l_annee_tva(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
) -> Result<PeriodesDeLAnnee, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let mut conn = lecture.pool().acquire().await.map_err(map_db_error)?;
    let (reglage, inscriptions) =
        reglage_et_inscriptions(&mut conn, acces.company_id(), year, None).await?;
    let aujourd_hui = lecture.aujourd_hui();
    let periods = periodes_de_l_annee(reglage.year, reglage.periodicity)
        .into_iter()
        .map(|p| {
            let bornes = bornes_assujetties(&p, &inscriptions);
            let motif = motif_d_indisponibilite(&reglage, &p, &inscriptions);
            let fin = bornes.map_or(p.au, |(_, au)| au);
            PeriodeDeLaListe {
                number: p.numero,
                calendar_from: p.du,
                calendar_till: p.au,
                from: bornes.map(|(du, _)| du),
                till: bornes.map(|(_, au)| au),
                provisional: est_provisoire(fin, aujourd_hui),
                available: motif.is_none(),
                unavailable_reason: motif,
            }
        })
        .collect();
    Ok(PeriodesDeLAnnee {
        year: reglage.year,
        method: reglage.method.as_str(),
        periodicity: reglage.periodicity.as_str(),
        consideration: reglage.consideration.as_str(),
        round_payable_to_5ct: reglage.round_payable_to_5ct,
        periods,
    })
}

// ---------------------------------------------------------------------------
// Story 83-2a — ce que l'export (et le XML de 83-5b) lit à côté du formulaire
// ---------------------------------------------------------------------------

/// Les inscriptions **suisses** de la société (`CH`, régime `domestic` : le
/// filtre de `vat_settings::load_for_company`), lues sans trace (C-2-19).
/// Exige `EXIGENCES_FORMULAIRE_TVA.affichage`. L'export du PDF y choisit le
/// numéro TVA ; le XML de 83-5b, l'UID.
pub async fn inscriptions_suisses(
    acces: &ContexteAcces,
    lecture: &Lecture,
) -> Result<Vec<VatRegistration>, AppError> {
    acces.exiger(EXIGENCES_FORMULAIRE_TVA.affichage)?;
    let (registrations, _) =
        vat_settings::load_for_company(lecture.pool(), acces.company_id()).await?;
    Ok(registrations)
}

/// Le numéro TVA de l'inscription qui couvre `date`, ou `None`. La couverture
/// se juge par `inscription_a_la_date` (83-1a) appliquée aux vues
/// `VatRegistration::inscription()` — aucune seconde écriture du prédicat ;
/// deux inscriptions ne se chevauchent pas (`VAT_REGISTRATION_OVERLAP`), une
/// seule couvre une date.
pub fn numero_tva_a_la_date(registrations: &[VatRegistration], date: NaiveDate) -> Option<&str> {
    let vues: Vec<Inscription> = registrations.iter().map(|r| r.inscription()).collect();
    let couvrante = inscription_a_la_date(&vues, date)?;
    let rang = vues.iter().position(|v| std::ptr::eq(v, couvrante))?;
    Some(registrations[rang].vat_number.as_str())
}

/// La clé du **titre** d'un code d'avertissement du formulaire (C-2-21) :
/// `vat-form-warning-<suffixe>`, le suffixe étant le code sans son préfixe
/// `VAT_FORM_` ou, à défaut, `VAT_`, en minuscules, `_` → `-`
/// (`VAT_FORM_BOX_UNRESOLVED` → `vat-form-warning-box-unresolved`,
/// `VAT_RATE_MISSING_AT_DATE` → `vat-form-warning-rate-missing-at-date`).
/// **Seule** écriture de la règle : le PDF, la garde G33 et le XML de 83-5b
/// l'appellent.
pub fn cle_du_titre_d_avertissement(code: &str) -> String {
    let suffixe = code
        .strip_prefix("VAT_FORM_")
        .or_else(|| code.strip_prefix("VAT_"))
        .unwrap_or(code);
    format!(
        "vat-form-warning-{}",
        suffixe.to_lowercase().replace('_', "-")
    )
}

#[cfg(test)]
mod tests_83_2a {
    use chrono::NaiveDateTime;
    use kesh_core::accounting::vat_form::CodeAvertissementFormulaire;

    use super::*;

    fn inscription(id: i64, du: NaiveDate, au: Option<NaiveDate>, numero: &str) -> VatRegistration {
        VatRegistration {
            id,
            company_id: 1,
            registered_from: du,
            registered_to: au,
            vat_number: numero.into(),
            version: 1,
            created_at: NaiveDateTime::default(),
            updated_at: NaiveDateTime::default(),
            jurisdiction: "CH".into(),
            scheme: "domestic".into(),
        }
    }

    fn d(y: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, j).unwrap()
    }

    #[test]
    fn le_numero_de_l_inscription_qui_couvre_la_date() {
        let regs = vec![
            inscription(1, d(2020, 1, 1), Some(d(2023, 12, 31)), "CHE111111111"),
            inscription(2, d(2024, 3, 1), None, "CHE222222222"),
        ];
        assert_eq!(
            numero_tva_a_la_date(&regs, d(2023, 12, 31)),
            Some("CHE111111111")
        );
        assert_eq!(
            numero_tva_a_la_date(&regs, d(2025, 6, 30)),
            Some("CHE222222222")
        );
        assert_eq!(
            numero_tva_a_la_date(&regs, d(2024, 2, 1)),
            None,
            "non couverte"
        );
        assert_eq!(numero_tva_a_la_date(&[], d(2024, 2, 1)), None);
    }

    #[test]
    fn la_cle_du_titre_de_chaque_code() {
        assert_eq!(
            cle_du_titre_d_avertissement("VAT_FORM_BOX_UNRESOLVED"),
            "vat-form-warning-box-unresolved"
        );
        assert_eq!(
            cle_du_titre_d_avertissement("VAT_RATE_MISSING_AT_DATE"),
            "vat-form-warning-rate-missing-at-date"
        );
        let cles: std::collections::BTreeSet<String> = CodeAvertissementFormulaire::ALL
            .iter()
            .map(|c| cle_du_titre_d_avertissement(c.as_str()))
            .collect();
        assert_eq!(
            cles.len(),
            CodeAvertissementFormulaire::ALL.len(),
            "clés distinctes"
        );
        for cle in &cles {
            assert!(
                cle.starts_with("vat-form-warning-")
                    && cle.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{cle}"
            );
        }
    }
}
