//! Story 87-3a — la **transition convenu ↔ reçu** (art. 106 OTVA) : la vue de
//! l'AC-6 (`GET /api/v1/vat-transitions/{year}`), calculée par **un** site
//! ([`calculer`]) que la confirmation (`POST`, `routes::vat_mode_transitions`)
//! rejoue sous verrou ; l'empreinte (SHA-256 de la forme canonique du cœur,
//! AC-4) est calculée ici, une seule fois pour les deux routes.
//!
//! Le calcul est celui de `kesh_core::accounting::vat_mode_transition` ; les
//! lectures sont celles de `kesh_db::repositories::vat_mode_transitions`.

use std::collections::BTreeSet;

use chrono::{NaiveDate, NaiveDateTime};
use kesh_core::accounting::vat_mode_transition::COMPTE_NON_RESOLU;
use kesh_core::accounting::vat_mode_transition::{
    ComptesCibles, MotifIgnore, NonApplicable, PieceIgnoree, Proposition, SensTransition,
    comptes_requis, forme_canonique, proposer,
};
use kesh_core::accounting::vat_settings::StatutTva;
use kesh_core::accounting::vat_transfert::Cote;
use kesh_db::repositories::vat_mode_transitions::{
    self as depot, PartSignalee, PieceSignalee, TransitionPassee, lignes_de_la_correction,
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
use kesh_db::entities::Role;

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
    let sens = kesh_core::accounting::vat_mode_transition::sens_de_la_transition(
        year,
        r_p.as_ref(),
        r_n.as_ref(),
    );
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
    };
    let Ok(sens) = calcul.sens else {
        return Ok(calcul);
    };
    if calcul.posted.is_some() {
        return Ok(calcul);
    }
    let pieces = depot::pieces_ouvertes_in(conn, company_id, year - 1, false).await?;
    // Les montants ne dépendent d'aucun compte cible (C-3a-16) : une première
    // proposition dit lesquels sont exigés, la seconde les porte.
    let requis = comptes_requis(sens, &proposer(sens, &pieces, ComptesCibles::default()));
    let (comptes, blockers_comptes) =
        depot::comptes_cibles_conseil(conn, company_id, requis).await?;
    let proposition = proposer(sens, &pieces, comptes);
    let mut blockers = Vec::new();
    if pas_encore {
        blockers.push(BLOCKER_PAS_ENCORE);
    }
    blockers.extend(blockers_comptes);
    if !proposition.est_vide() {
        if !depot::exercice_ouvert_conseil(conn, company_id, entry_date).await? {
            blockers.push(BLOCKER_EXERCICE);
        }
        if depot::periode_deposee_conseil(conn, company_id, year).await? {
            blockers.push(BLOCKER_PERIODE_DEPOSEE);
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
    pub due: Decimal,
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
    /// Story 87-6a1 (AC-10) — la TVA en cause d'une pièce `redeferral_required`,
    /// au reste dû actuel, par (côté, code) ; présent pour ce seul motif.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_reverse: Option<Vec<PartSignalee>>,
}

impl IgnoreeVue {
    /// La vue d'une pièce ignorée par le cœur.
    pub fn de(i: &PieceIgnoree) -> Self {
        Self {
            kind: i.piece.genre.as_str(),
            id: i.piece.id,
            label: i.label.clone(),
            reason: i.motif.as_str(),
            to_reverse: (i.motif == MotifIgnore::ReDiffererRequis)
                .then(|| i.a_reprendre.iter().map(PartSignalee::de).collect()),
        }
    }

    /// L'entrée de `details.ignored[]` de l'audit `vat_transition.posted` :
    /// `kind`, `id`, `reason`, et pour une pièce signalée `label` et `toReverse`
    /// (Story 87-6a1, AC-10 : le signalement figé à la confirmation).
    pub fn pour_l_audit(&self) -> serde_json::Value {
        let mut e = serde_json::json!({
            "kind": self.kind,
            "id": self.id,
            "reason": self.reason,
        });
        if let Some(t) = &self.to_reverse {
            e["label"] = serde_json::json!(self.label);
            e["toReverse"] = serde_json::json!(t);
        }
        e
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
    pub totals: TotauxVue,
}

/// Une écriture d'une transition passée.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcriturePasseeVue {
    pub journal_entry_id: i64,
    pub entry_number: i64,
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
    /// Story 87-6a1 (AC-10) — les pièces signalées `redeferral_required` à la
    /// confirmation, relues de son audit (même forme qu'une entrée
    /// d'`ignored[]`) ; les montants sont ceux du jour de la confirmation.
    pub redeferrals: Vec<PieceSignalee>,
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
}

/// Un montant signé à deux décimales (chaîne du contrat, `totals` et audit).
pub fn deux(x: Decimal) -> String {
    let mut y = x.round_dp(2);
    y.rescale(2);
    y.to_string()
}

/// Les totaux d'une proposition (AC-6) : par côté du lot, impôt de chaque part
/// imposée, signé par le sens.
pub fn totaux(sens: SensTransition, p: &Proposition) -> (Decimal, Decimal) {
    let signe = match sens {
        SensTransition::RecuVersConvenu => Decimal::ONE,
        SensTransition::ConvenuVersRecu => -Decimal::ONE,
    };
    let (mut du, mut prealable) = (Decimal::ZERO, Decimal::ZERO);
    for lot in p.pieces.iter().flat_map(|c| &c.lots) {
        let s: Decimal = lot.parts_imposees.iter().map(|x| x.impot).sum();
        match lot.cote {
            Cote::Vente => du += signe * s,
            Cote::Achat => prealable += signe * s,
        }
    }
    (du, prealable)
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
                    piece_kind: pt.genre.as_str(),
                    piece_id: pt.id,
                    piece_label: libelles.get(&pt).cloned(),
                }
            })
            .collect(),
        redeferrals: t.redeferrals.clone(),
    });
    let (direction, reason) = match c.sens {
        Ok(s) => (Some(s.as_str()), None),
        Err(na) => (None, Some(na.reason(c.year))),
    };
    let proposal = match (&c.sens, &c.proposition, &c.fingerprint, &c.posted) {
        (Ok(sens), Some(p), Some(f), None) => {
            let mut lignes = Vec::with_capacity(p.pieces.len());
            let mut comptes: BTreeSet<i64> = BTreeSet::new();
            for piece in &p.pieces {
                let l = lignes_de_la_correction(*sens, piece, &c.comptes)?;
                comptes.extend(
                    l.iter()
                        .map(|x| x.account_id)
                        .filter(|id| *id != COMPTE_NON_RESOLU),
                );
                lignes.push(l);
            }
            let numeros = depot::numeros_des_comptes(conn, company_id, &comptes).await?;
            let pieces = p
                .pieces
                .iter()
                .zip(lignes)
                .map(|(piece, l)| PieceVue {
                    kind: piece.piece.genre.as_str(),
                    id: piece.piece.id,
                    label: piece.label.clone(),
                    due: piece.du,
                    lines: l
                        .into_iter()
                        .map(|x| {
                            let resolu =
                                (x.account_id != COMPTE_NON_RESOLU).then_some(x.account_id);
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
                        .collect(),
                })
                .collect();
            let (du, prealable) = totaux(*sens, p);
            Some(PropositionVue {
                fingerprint: f.clone(),
                pieces,
                ignored: p.ignorees.iter().map(IgnoreeVue::de).collect(),
                totals: TotauxVue {
                    tax_due: deux(du),
                    input_tax: deux(prealable),
                },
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
