//! Story 87-3a — la **transition convenu ↔ reçu** (art. 106 OTVA) : la vue de
//! l'AC-6 (`GET /api/v1/vat-transitions/{year}`), calculée par **un** site
//! ([`calculer`]) que la confirmation (`POST`, `routes::vat_mode_transitions`)
//! rejoue sous verrou ; l'empreinte (SHA-256 de la forme canonique du cœur,
//! AC-4) est calculée ici, une seule fois pour les deux routes.
//!
//! Le calcul est celui de `kesh_core::accounting::vat_mode_transition` ; les
//! lectures sont celles de `kesh_db::repositories::vat_mode_transitions`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_mode_transition::COMPTE_NON_RESOLU;
use kesh_core::accounting::vat_mode_transition::{
    ComptesCibles, LotDeParts, NonApplicable, PieceIgnoree, PieceOuverte, PieceTransition,
    Proposition, SensTransition, comptes_requis, forme_canonique, proposer, sens_de_la_transition,
};
use kesh_core::accounting::vat_settings::{ReglageAnnee, StatutTva};
use kesh_core::accounting::vat_transfert::Cote;
use kesh_db::repositories::vat_mode_transitions::{
    self as depot, TransitionPassee, lignes_de_la_correction, lignes_de_la_regularisation,
    piece_transition,
};
use kesh_db::repositories::vat_settings;
use kesh_db::snapshot::ReadSnapshot;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::MySqlConnection;

use crate::errors::AppError;
use crate::exports::metadata::sha256_hex;
use crate::services::acces::{ContexteAcces, Exigence};
use crate::services::poignees::Lecture;
use kesh_db::entities::{NewJournalEntryLine, Role};

/// Lire la transition : tout rôle, clés d'API comprises ; jamais servi au MCP
/// (AC-18).
pub const EXIGENCE_LIRE_TRANSITION: Exigence = Exigence {
    role_api: Role::Consultation,
    portee_mcp: None,
};

/// Confirmer la transition : Comptable et Administrateur, clé `read-write`
/// (AC-7, AC-18) ; jamais servi au MCP.
pub const EXIGENCE_CONFIRMER_TRANSITION: Exigence = Exigence {
    role_api: Role::Comptable,
    portee_mcp: None,
};

/// Le blocker de date (C-3a-12).
pub const BLOCKER_PAS_ENCORE: &str = "year_not_started";
/// Aucun exercice ouvert au 1.1.N.
pub const BLOCKER_EXERCICE: &str = "fiscal_year_unavailable";
/// La période du 1.1.N est déposée.
pub const BLOCKER_PERIODE_DEPOSEE: &str = "period_filed";
/// La période d'une régularisation est déposée.
pub const BLOCKER_REGULARISATION_DEPOSEE: &str = "regularization_period_filed";
/// Aucun exercice ouvert à la date d'une régularisation.
pub const BLOCKER_REGULARISATION_EXERCICE: &str = "regularization_fiscal_year_unavailable";
/// La transition d'une année antérieure reste à confirmer.
pub const BLOCKER_ANTERIEURE: &str = "earlier_transition_pending";
/// La transition d'une année postérieure est déjà passée.
pub const BLOCKER_POSTERIEURE: &str = "later_transition_posted";
/// Aucune inscription au 1.1.N.
pub const BLOCKER_NON_INSCRITE: &str = "not_registered_at_date";

/// Le résultat du calcul commun à la lecture et à la confirmation.
#[derive(Debug, Clone)]
pub struct Calcul {
    pub year: i32,
    pub entry_date: NaiveDate,
    pub sens: Result<SensTransition, NonApplicable>,
    pub posted: Option<TransitionPassee>,
    /// La proposition, quand `sens` est servi et qu'aucune transition n'est
    /// active.
    pub proposition: Option<Proposition>,
    pub comptes: ComptesCibles,
    pub blockers: Vec<&'static str>,
    pub fingerprint: Option<String>,
    pub non_inscrite: bool,
    pub pas_encore: bool,
    /// L'année à traiter d'abord ([`ordre_des_annees`]).
    pub hors_ordre: Option<HorsOrdre>,
    /// Les années antérieures dont la transition n'est pas passée, sans effet sur
    /// celle-ci.
    pub en_attente: Vec<i32>,
    /// Les dates de régularisation sans exercice ouvert.
    pub sans_exercice: Vec<NaiveDate>,
    /// Les périodes déposées où une régularisation serait datée.
    pub periodes_deposees: Vec<(NaiveDate, NaiveDate)>,
}

/// Le 1er janvier de `n`.
pub fn premier_janvier(n: i32) -> Result<NaiveDate, AppError> {
    NaiveDate::from_ymd_opt(n, 1, 1)
        .ok_or_else(|| AppError::Internal(format!("année {n} hors calendrier")))
}

/// L'empreinte d'une proposition (AC-4) : SHA-256 hexadécimal de la forme
/// canonique.
pub fn empreinte(
    sens: SensTransition,
    date: NaiveDate,
    proposition: &Proposition,
    comptes: &ComptesCibles,
) -> String {
    sha256_hex(forme_canonique(sens, date, proposition, comptes).as_bytes())
}

/// Le calcul (AC-6), sur la connexion de l'appelant — un instantané de lecture
/// pour la `GET`, la transaction de la confirmation pour la `POST` (qui a pris
/// ses verrous **avant**, AC-7 étapes 1 à 3, si bien que toutes les lectures
/// d'ici voient l'état d'après l'attente).
pub async fn calculer(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
    aujourd_hui: NaiveDate,
) -> Result<Calcul, AppError> {
    let entry_date = premier_janvier(year)?;
    let (_, annees) = vat_settings::load_for_company_on(conn, company_id).await?;
    let reglage = |y: i32| {
        annees
            .iter()
            .find(|a| i32::from(a.year) == y)
            .and_then(|a| a.reglage())
    };
    let (r_n, r_p) = (reglage(year), reglage(year - 1));
    let sens = sens_de_la_transition(year, r_p.as_ref(), r_n.as_ref());
    let posted = depot::transition_active_in(conn, company_id, year).await?;
    let non_inscrite = matches!(
        vat_settings::status_at_on(conn, company_id, entry_date).await?,
        StatutTva::NonAssujetti { .. }
    );
    let pas_encore = aujourd_hui < entry_date;
    let mut calcul = Calcul {
        year,
        entry_date,
        sens,
        posted,
        proposition: None,
        comptes: ComptesCibles::default(),
        blockers: Vec::new(),
        fingerprint: None,
        non_inscrite,
        pas_encore,
        hors_ordre: None,
        en_attente: Vec::new(),
        sans_exercice: Vec::new(),
        periodes_deposees: Vec::new(),
    };
    let Ok(sens) = calcul.sens else {
        return Ok(calcul);
    };
    if calcul.posted.is_some() {
        return Ok(calcul);
    }
    let Some(r_n) = r_n else {
        return Ok(calcul);
    };
    let Proposee {
        proposition,
        comptes,
        blockers: blockers_comptes,
        ouvertes,
    } = proposition_in(conn, company_id, sens, &r_n).await?;
    let mut toutes: Vec<i32> = annees.iter().map(|a| i32::from(a.year)).collect();
    toutes.sort_unstable();
    let ordre = ordre_des_annees(
        conn,
        company_id,
        year,
        &toutes,
        &reglage,
        &proposition,
        &ouvertes,
    )
    .await?;
    calcul.hors_ordre = ordre.bloquant;
    calcul.en_attente = ordre.sans_effet;
    let mut blockers = Vec::new();
    if pas_encore {
        blockers.push(BLOCKER_PAS_ENCORE);
    }
    if let Some(h) = &calcul.hors_ordre {
        blockers.push(h.raison);
    }
    blockers.extend(blockers_comptes);
    if !proposition.est_vide() {
        if !depot::exercice_ouvert_conseil(conn, company_id, entry_date).await? {
            blockers.push(BLOCKER_EXERCICE);
        }
        let mut dates = proposition.dates_des_regularisations();
        for date in &dates {
            if !depot::exercice_ouvert_conseil(conn, company_id, *date).await? {
                calcul.sans_exercice.push(*date);
            }
        }
        if !calcul.sans_exercice.is_empty() {
            blockers.push(BLOCKER_REGULARISATION_EXERCICE);
        }
        dates.insert(entry_date);
        let deposees = depot::periodes_deposees_conseil(conn, company_id, &dates).await?;
        for (du, au) in deposees {
            if (du..=au).contains(&entry_date) {
                blockers.push(BLOCKER_PERIODE_DEPOSEE);
            } else {
                calcul.periodes_deposees.push((du, au));
            }
        }
        if !calcul.periodes_deposees.is_empty() {
            blockers.push(BLOCKER_REGULARISATION_DEPOSEE);
        }
    }
    if non_inscrite {
        blockers.push(BLOCKER_NON_INSCRITE);
    }
    calcul.fingerprint = Some(empreinte(sens, entry_date, &proposition, &comptes));
    calcul.comptes = comptes;
    calcul.blockers = blockers;
    calcul.proposition = Some(proposition);
    Ok(calcul)
}

/// Les pièces ouvertes à la fin de la première période de décompte de l'année
/// réglée par `r_n` (mois, trimestre, semestre ou année entière).
async fn pieces_de_l_annee_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    r_n: &ReglageAnnee,
) -> Result<Vec<PieceOuverte>, AppError> {
    let premiere = kesh_core::accounting::vat_form::periode(r_n.year, r_n.periodicity, 1)
        .ok_or_else(|| AppError::Internal(format!("année {} hors calendrier", r_n.year)))?;
    Ok(depot::pieces_ouvertes_in(conn, company_id, r_n.year - 1, premiere.au).await?)
}

/// Ce que [`proposition_in`] rend.
struct Proposee {
    proposition: Proposition,
    comptes: ComptesCibles,
    blockers: Vec<&'static str>,
    ouvertes: BTreeSet<PieceTransition>,
}

/// La proposition de l'année réglée par `r_n`, ses comptes cibles et leurs blockers.
/// Une pièce dont un geste tombe un jour où aucune TVA ne s'écrit ligne à ligne
/// (année en taux net ou forfaitaire, hors inscription) est écartée avec son motif ;
/// les autres se proposent.
async fn proposition_in(
    conn: &mut MySqlConnection,
    company_id: i64,
    sens: SensTransition,
    r_n: &ReglageAnnee,
) -> Result<Proposee, AppError> {
    let pieces = pieces_de_l_annee_in(conn, company_id, r_n).await?;
    // Les montants et les dates ne dépendent d'aucun compte cible (C-3a-16) : une
    // première proposition dit lesquels sont exigés, la seconde les porte.
    let sans_comptes = proposer(sens, &pieces, ComptesCibles::default());
    let mut refusees = BTreeSet::new();
    for date in sans_comptes.dates_des_regularisations() {
        if !vat_settings::tva_par_ecriture_on(conn, company_id, date).await? {
            refusees.insert(date);
        }
    }
    let requis = comptes_requis(sens, &sans_comptes.ecarter(sens, &refusees));
    let (comptes, blockers) = depot::comptes_cibles_conseil(conn, company_id, requis).await?;
    Ok(Proposee {
        proposition: proposer(sens, &pieces, comptes).ecarter(sens, &refusees),
        comptes,
        blockers,
        ouvertes: pieces.iter().map(|p| p.piece).collect(),
    })
}

/// Au plus tant de pièces nommées dans une phrase ; la réponse les porte toutes.
const PIECES_NOMMEES: usize = 10;

/// Les libellés des pièces pour une phrase, bornés : « F-1, F-2 (+3) ».
pub fn noms_des_pieces(pieces: &[PieceNommee]) -> String {
    let noms: Vec<&str> = pieces
        .iter()
        .take(PIECES_NOMMEES)
        .map(|p| p.label.as_str())
        .collect();
    let noms = noms.join(", ");
    match pieces.len().saturating_sub(PIECES_NOMMEES) {
        0 => noms,
        reste => format!("{noms} (+{reste})"),
    }
}

/// Une transition d'une autre année à traiter avant celle-ci.
#[derive(Debug, Clone)]
pub struct HorsOrdre {
    /// [`BLOCKER_ANTERIEURE`] ou [`BLOCKER_POSTERIEURE`].
    pub raison: &'static str,
    pub annee: i32,
    /// Les pièces que les deux transitions concernent.
    pub pieces: Vec<PieceNommee>,
}

/// Ce que [`ordre_des_annees`] rend.
#[derive(Debug, Clone, Default)]
struct OrdreDesAnnees {
    bloquant: Option<HorsOrdre>,
    sans_effet: Vec<i32>,
}

/// L'ordre des années ne compte que pour une pièce que **les deux** transitions
/// concernent : corrigée par la plus ancienne, encore ouverte à la fin de la première
/// période de la plus récente (`ouvertes` pour celle de `year`), dont le calcul lit
/// alors ce que l'autre a écrit. Rend la première année antérieure non passée dans ce
/// cas, sinon la dernière année postérieure passée ; et les années antérieures non
/// passées qu'aucune pièce ne relie à celle-ci.
async fn ordre_des_annees(
    conn: &mut MySqlConnection,
    company_id: i64,
    year: i32,
    annees: &[i32],
    reglage: &(dyn Fn(i32) -> Option<ReglageAnnee> + Send + Sync),
    proposition: &Proposition,
    ouvertes: &BTreeSet<PieceTransition>,
) -> Result<OrdreDesAnnees, AppError> {
    let mut ordre = OrdreDesAnnees::default();
    let communes = |p: &Proposition, autres: &BTreeSet<PieceTransition>| -> Vec<PieceNommee> {
        p.pieces
            .iter()
            .filter(|c| autres.contains(&c.piece))
            .map(|c| PieceNommee {
                kind: c.piece.genre.as_str(),
                id: c.piece.id,
                label: c.label.clone(),
            })
            .collect()
    };
    for &y in annees.iter().filter(|y| **y < year) {
        let (p, n) = (reglage(y - 1), reglage(y));
        let (Ok(sens), Some(n)) = (sens_de_la_transition(y, p.as_ref(), n.as_ref()), n) else {
            continue;
        };
        // Une année où la société n'est pas inscrite ne se confirme pas : elle ne
        // retient pas les suivantes.
        let statut = vat_settings::status_at_on(conn, company_id, premier_janvier(y)?).await?;
        if matches!(statut, StatutTva::NonAssujetti { .. })
            || depot::transition_active_in(conn, company_id, y)
                .await?
                .is_some()
        {
            continue;
        }
        let anterieure = proposition_in(conn, company_id, sens, &n)
            .await?
            .proposition;
        if anterieure.est_vide() {
            continue;
        }
        let pieces = communes(&anterieure, ouvertes);
        if pieces.is_empty() {
            ordre.sans_effet.push(y);
        } else if ordre.bloquant.is_none() {
            ordre.bloquant = Some(HorsOrdre {
                raison: BLOCKER_ANTERIEURE,
                annee: y,
                pieces,
            });
        }
    }
    if ordre.bloquant.is_some() || proposition.est_vide() {
        return Ok(ordre);
    }
    for &y in annees.iter().rev().take_while(|y| **y > year) {
        let Some(passee) = depot::transition_active_in(conn, company_id, y).await? else {
            continue;
        };
        let mut concernees: BTreeSet<PieceTransition> = passee
            .entries
            .iter()
            .map(|e| piece_transition(e.piece))
            .collect();
        if let Some(n) = reglage(y) {
            concernees.extend(
                pieces_de_l_annee_in(conn, company_id, &n)
                    .await?
                    .iter()
                    .map(|p| p.piece),
            );
        }
        let pieces = communes(proposition, &concernees);
        if !pieces.is_empty() {
            ordre.bloquant = Some(HorsOrdre {
                raison: BLOCKER_POSTERIEURE,
                annee: y,
                pieces,
            });
            break;
        }
    }
    Ok(ordre)
}

// ---------------------------------------------------------------------------
// La vue (AC-6)
// ---------------------------------------------------------------------------

/// Les attributs TVA d'une ligne de l'aperçu.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VatDeLigne {
    pub code_id: i64,
    pub role: &'static str,
    pub group: i16,
    pub base_amount: Option<Decimal>,
}

/// Une ligne de l'aperçu ; compte cible non résolu → `accountId` et
/// `accountNumber` à `null` (C-3a-16).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LigneVue {
    pub account_id: Option<i64>,
    pub account_number: Option<String>,
    pub debit: Decimal,
    pub credit: Decimal,
    pub vat: Option<VatDeLigne>,
}

/// Une pièce corrigée.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceVue {
    pub kind: &'static str,
    pub id: i64,
    pub label: String,
    /// Le reste dû à la fin de la première période de l'année.
    pub due: Decimal,
    pub lines: Vec<LigneVue>,
    /// Les régularisations des règlements, soldes et avoirs postérieurs.
    pub regularizations: Vec<RegularisationVue>,
}

/// La régularisation d'un règlement, d'un solde ou d'un avoir postérieur à la
/// première période de l'année, écrite à sa date.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegularisationVue {
    pub entry_date: NaiveDate,
    /// L'écriture régularisée, et son numéro.
    pub settlement_journal_entry_id: i64,
    pub settlement_entry_number: Option<i64>,
    pub lines: Vec<LigneVue>,
}

/// Une pièce ignorée.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoreeVue {
    pub kind: &'static str,
    pub id: i64,
    pub label: String,
    pub reason: &'static str,
    /// La TVA due et l'impôt préalable à faire vérifier, à deux décimales, positifs ;
    /// `null` pour un motif qui n'en laisse pas ([`PieceIgnoree::impots`]).
    pub tax_due: Option<String>,
    pub input_tax: Option<String>,
}

impl IgnoreeVue {
    /// La vue d'une pièce ignorée par le cœur.
    pub fn de(i: &PieceIgnoree) -> Self {
        Self {
            kind: i.piece.genre.as_str(),
            id: i.piece.id,
            label: i.label.clone(),
            reason: i.motif.as_str(),
            tax_due: i.impots.map(|(due, _)| deux(due)),
            input_tax: i.impots.map(|(_, prealable)| deux(prealable)),
        }
    }

    /// L'entrée de `details.ignored[]` de l'audit `vat_transition.posted` :
    /// `kind`, `id`, `reason`.
    pub fn pour_l_audit(&self) -> serde_json::Value {
        serde_json::json!({
            "kind": self.kind,
            "id": self.id,
            "reason": self.reason,
        })
    }
}

/// Les totaux signés (positifs pour reçu → convenu, négatifs pour convenu →
/// reçu), chaînes à deux décimales.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotauxVue {
    pub tax_due: String,
    pub input_tax: String,
}

/// La proposition servie.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PropositionVue {
    pub fingerprint: String,
    pub pieces: Vec<PieceVue>,
    pub ignored: Vec<IgnoreeVue>,
    /// Les totaux des écritures du 1er janvier.
    pub totals: TotauxVue,
    /// Ceux des régularisations ; absent sans régularisation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regularization_totals: Option<TotauxVue>,
}

/// Une écriture d'une transition passée.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcriturePasseeVue {
    pub journal_entry_id: i64,
    pub entry_number: i64,
    pub entry_date: NaiveDate,
    pub piece_kind: &'static str,
    pub piece_id: i64,
    /// Story 87-3b (revue P1, M-1) — le numéro de la pièce (facture client, ou
    /// libellé court d'une facture fournisseur) ; absent si elle n'en a pas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub piece_label: Option<String>,
}

/// La transition passée.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PasseeVue {
    pub posted_at: NaiveDateTime,
    pub posted_by: String,
    pub entries: Vec<EcriturePasseeVue>,
}

/// La vue de l'AC-6.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VueTransition {
    pub year: i32,
    pub direction: Option<&'static str>,
    pub reason: Option<&'static str>,
    pub entry_date: NaiveDate,
    pub posted: Option<PasseeVue>,
    pub proposal: Option<PropositionVue>,
    pub blockers: Vec<&'static str>,
    /// L'année à traiter d'abord (`earlier_transition_pending`,
    /// `later_transition_posted`).
    pub blocking_year: Option<i32>,
    /// Les pièces que les deux transitions concernent.
    pub blocking_pieces: Vec<PieceNommee>,
    /// Les années antérieures dont la transition n'est pas passée, sans effet sur
    /// celle-ci (information).
    pub pending_years: Vec<i32>,
    /// Les dates de `regularization_fiscal_year_unavailable`.
    pub missing_fiscal_year_dates: Vec<NaiveDate>,
    /// Les périodes déposées de `regularization_period_filed`.
    pub filed_periods: Vec<PeriodeVue>,
}

/// Une pièce nommée.
#[derive(Debug, Clone, Serialize)]
pub struct PieceNommee {
    pub kind: &'static str,
    pub id: i64,
    pub label: String,
}

/// Une période de décompte.
#[derive(Debug, Clone, Serialize)]
pub struct PeriodeVue {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

/// Un montant signé à deux décimales (chaîne du contrat, `totals` et audit).
pub fn deux(x: Decimal) -> String {
    let mut y = x.round_dp(2);
    y.rescale(2);
    y.to_string()
}

/// Les totaux des écritures du 1er janvier (AC-6) : par côté du lot, impôt de chaque
/// part imposée, signé par le sens.
pub fn totaux(sens: SensTransition, p: &Proposition) -> TotauxVue {
    totaux_des_lots(sens, p.pieces.iter().flat_map(|c| &c.lots), Decimal::ONE)
}

/// Les totaux des régularisations, de signe contraire ; `None` s'il n'y en a pas.
pub fn totaux_des_regularisations(sens: SensTransition, p: &Proposition) -> Option<TotauxVue> {
    let regularisations = || p.pieces.iter().flat_map(|c| &c.regularisations);
    regularisations().next()?;
    Some(totaux_des_lots(
        sens,
        regularisations().flat_map(|r| &r.lots),
        Decimal::NEGATIVE_ONE,
    ))
}

fn totaux_des_lots<'a>(
    sens: SensTransition,
    lots: impl Iterator<Item = &'a LotDeParts>,
    facteur: Decimal,
) -> TotauxVue {
    let signe = match sens {
        SensTransition::RecuVersConvenu => facteur,
        SensTransition::ConvenuVersRecu => -facteur,
    };
    let (mut du, mut prealable) = (Decimal::ZERO, Decimal::ZERO);
    for lot in lots {
        let s: Decimal = lot.parts_imposees.iter().map(|x| x.impot).sum();
        match lot.cote {
            Cote::Vente => du += signe * s,
            Cote::Achat => prealable += signe * s,
        }
    }
    TotauxVue {
        tax_due: deux(du),
        input_tax: deux(prealable),
    }
}

/// Les lignes de l'aperçu, avec le numéro de leur compte.
fn lignes_vues(lignes: Vec<NewJournalEntryLine>, numeros: &BTreeMap<i64, String>) -> Vec<LigneVue> {
    lignes
        .into_iter()
        .map(|x| {
            let resolu = (x.account_id != COMPTE_NON_RESOLU).then_some(x.account_id);
            LigneVue {
                account_id: resolu,
                account_number: resolu.and_then(|id| numeros.get(&id).cloned()),
                debit: x.debit,
                credit: x.credit,
                vat: x.vat.map(|v| VatDeLigne {
                    code_id: v.code_id,
                    role: v.role.as_str(),
                    group: v.group,
                    base_amount: v.base_amount,
                }),
            }
        })
        .collect()
}

/// La vue du calcul (AC-6), sur la connexion de l'appelant (numéros des comptes).
pub async fn vue(
    conn: &mut MySqlConnection,
    company_id: i64,
    c: &Calcul,
) -> Result<VueTransition, AppError> {
    // Story 87-3b (revue P1, M-1) — les numéros des pièces, en une lecture par lots.
    let libelles = match &c.posted {
        Some(t) => {
            let pieces: Vec<_> = t
                .entries
                .iter()
                .map(|e| piece_transition(e.piece))
                .collect();
            depot::libelles_des_pieces_in(conn, company_id, &pieces).await?
        }
        None => Default::default(),
    };
    let posted = c.posted.as_ref().map(|t| PasseeVue {
        posted_at: t.posted_at,
        posted_by: t.posted_by.clone(),
        entries: t
            .entries
            .iter()
            .map(|e| {
                let pt = piece_transition(e.piece);
                EcriturePasseeVue {
                    journal_entry_id: e.journal_entry_id,
                    entry_number: e.entry_number,
                    entry_date: e.entry_date,
                    piece_kind: pt.genre.as_str(),
                    piece_id: pt.id,
                    piece_label: libelles.get(&pt).cloned(),
                }
            })
            .collect(),
    });
    let (direction, reason) = match c.sens {
        Ok(s) => (Some(s.as_str()), None),
        Err(na) => (None, Some(na.reason(c.year))),
    };
    let proposal = match (&c.sens, &c.proposition, &c.fingerprint, &c.posted) {
        (Ok(sens), Some(p), Some(f), None) => {
            // Une régularisation passe par les mêmes comptes que sa correction.
            let mut lignes = Vec::with_capacity(p.pieces.len());
            let mut comptes: BTreeSet<i64> = BTreeSet::new();
            let mut gestes: Vec<i64> = Vec::new();
            for piece in &p.pieces {
                let l = lignes_de_la_correction(*sens, piece, &c.comptes)?;
                comptes.extend(
                    l.iter()
                        .map(|x| x.account_id)
                        .filter(|id| *id != COMPTE_NON_RESOLU),
                );
                gestes.extend(piece.regularisations.iter().map(|r| r.ecriture));
                lignes.push(l);
            }
            let numeros = depot::numeros_des_comptes(conn, company_id, &comptes).await?;
            let ecritures = depot::numeros_des_ecritures_in(conn, company_id, &gestes).await?;
            let mut pieces = Vec::with_capacity(p.pieces.len());
            for (piece, l) in p.pieces.iter().zip(lignes) {
                let mut regularizations = Vec::with_capacity(piece.regularisations.len());
                for r in &piece.regularisations {
                    let l = lignes_de_la_regularisation(*sens, r, &c.comptes)?;
                    regularizations.push(RegularisationVue {
                        entry_date: r.date,
                        settlement_journal_entry_id: r.ecriture,
                        settlement_entry_number: ecritures.get(&r.ecriture).map(|(n, _)| *n),
                        lines: lignes_vues(l, &numeros),
                    });
                }
                pieces.push(PieceVue {
                    kind: piece.piece.genre.as_str(),
                    id: piece.piece.id,
                    label: piece.label.clone(),
                    due: piece.du,
                    lines: lignes_vues(l, &numeros),
                    regularizations,
                });
            }
            Some(PropositionVue {
                fingerprint: f.clone(),
                pieces,
                ignored: p.ignorees.iter().map(IgnoreeVue::de).collect(),
                totals: totaux(*sens, p),
                regularization_totals: totaux_des_regularisations(*sens, p),
            })
        }
        _ => None,
    };
    Ok(VueTransition {
        year: c.year,
        direction,
        reason,
        entry_date: c.entry_date,
        posted,
        blocking_year: c.hors_ordre.as_ref().map(|h| h.annee),
        blocking_pieces: c
            .hors_ordre
            .as_ref()
            .map(|h| h.pieces.clone())
            .unwrap_or_default(),
        pending_years: c.en_attente.clone(),
        missing_fiscal_year_dates: c.sans_exercice.clone(),
        filed_periods: c
            .periodes_deposees
            .iter()
            .map(|(du, au)| PeriodeVue { from: *du, to: *au })
            .collect(),
        blockers: if proposal.is_some() {
            c.blockers.clone()
        } else {
            Vec::new()
        },
        proposal,
    })
}

/// `GET /api/v1/vat-transitions/{year}` (AC-6) : aucune écriture, aucune trace ;
/// un seul instantané de lecture.
pub async fn transition_de_l_annee(
    acces: &ContexteAcces,
    lecture: &Lecture,
    year: i32,
) -> Result<VueTransition, AppError> {
    acces.exiger(EXIGENCE_LIRE_TRANSITION)?;
    let company_id = acces.company_id();
    let mut instantane = ReadSnapshot::begin(lecture.pool()).await?;
    let c = calculer(instantane.conn(), company_id, year, lecture.aujourd_hui()).await?;
    let v = vue(instantane.conn(), company_id, &c).await?;
    instantane.finish().await?;
    Ok(v)
}
