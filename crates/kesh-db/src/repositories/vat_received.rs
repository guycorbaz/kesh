//! Story 87-1a — le mode « contre-prestations reçues » à la validation des pièces
//! (pendant `kesh-db` de `kesh_core::accounting::vat_received`).
//!
//! Une facture client et une facture fournisseur datées d'une année en reçu
//! (méthode effective) s'écrivent d'abord comme en convenu (génération codée de
//! l'Epic 85), puis **un seul point** — [`appliquer_mode_recu_aux_lignes`] — passe
//! leurs lignes codées suisses en rôles différés et leur TVA sur le compte différé
//! (conception § 1.5 ; C-1a-2, C-1a-13). [`appliquer_mode_recu`] n'en est que
//! l'enveloppe des deux générateurs qui rendent `GeneratedLines`. L'avoir n'y
//! passe plus (Story 87-3a, revues P2 et P5) : il contre-passe la vente sur ses
//! comptes et avec ses rôles, quelle que soit sa date.
//!
//! Le compte différé d'un rôle se choisit parmi les comptes **de la société**,
//! actifs, imputables, en CHF, qui portent le rôle (registre C-0-3) : un seul, sinon
//! [`DbError::VatDeferredAccountMissing`] ou [`DbError::VatDeferredAccountAmbiguous`].
//! Aucune lecture par numéro de compte.
//!
//! Le statut TVA de la date de la pièce est **reçu en paramètre**, jamais relu ici
//! (C-1a-17).

use std::collections::{BTreeSet, HashMap};

use kesh_core::accounting::juridiction::Juridiction;
use kesh_core::accounting::vat_received::{
    LigneADifferer, RefusCompteDiffere, choisir_compte_differe, differer, est_recu,
};
use kesh_core::accounting::vat_settings::StatutTva;
use kesh_core::chart_of_accounts::AccountRole;
use sqlx::{MySql, MySqlConnection, Transaction};

use super::company_invoice_settings::{DesignatedRole, GeneratedLines};
use crate::entities::NewJournalEntryLine;
use crate::errors::{DbError, map_db_error};
use crate::repositories::journal_entries::Lecture;

/// La requête des candidats des rôles différés — **une seule chaîne** pour la
/// lecture verrouillante de la validation et la lecture simple de l'écran (DRY,
/// AC-3) : comptes de la société, de l'un des rôles demandés, actifs, imputables,
/// en CHF, triés par identifiant **sur l'ensemble des rôles** (revue de code P1,
/// L2 : une facture fournisseur à acquisition verrouille ses deux rôles en une
/// requête, dans l'ordre unique des identifiants, comme
/// `lock_designated_accounts_in_tx`).
const CANDIDATS_SQL: &str = "SELECT id, role FROM accounts \
     WHERE company_id = ? AND role IN ({roles}) AND active = TRUE AND postable = TRUE \
     AND currency IS NULL ORDER BY id";

/// Les candidats des `roles` (non vides), `(identifiant, rôle)` triés par
/// identifiant.
async fn lire_candidats(
    conn: &mut MySqlConnection,
    company_id: i64,
    roles: &[AccountRole],
    lecture: Lecture,
) -> Result<Vec<(i64, String)>, DbError> {
    // `role IN ()` serait une erreur de syntaxe : les appelants passent un rôle
    // au moins (revue de code P2, L2).
    debug_assert!(!roles.is_empty(), "lire_candidats : aucun rôle demandé");
    let places = vec!["?"; roles.len()].join(", ");
    let base = CANDIDATS_SQL.replace("{roles}", &places);
    let sql = match lecture {
        // `LOCK IN SHARE MODE` : `FOR SHARE` est refusé par MariaDB 10.11.
        Lecture::Verrouillante => format!("{base} LOCK IN SHARE MODE"),
        Lecture::Conseil => base,
    };
    let mut q =
        sqlx::query_as::<_, (i64, String)>(sqlx::AssertSqlSafe(sql.as_str())).bind(company_id);
    for r in roles {
        q = q.bind(r.as_str());
    }
    q.fetch_all(&mut *conn).await.map_err(map_db_error)
}

/// Les identifiants du rôle `role` parmi des candidats lus (ordre gardé).
fn du_role_lu(lus: &[(i64, String)], role: AccountRole) -> Vec<i64> {
    lus.iter()
        .filter(|(_, r)| r == role.as_str())
        .map(|(id, _)| *id)
        .collect()
}

/// Les comptes candidats d'**un** rôle différé `role` (AC-3), lus **en verrou
/// partagé** dans la transaction de l'appelant : la lecture d'un seul rôle, testée
/// contre la lecture de l'écran ([`deferred_account_candidates`]). La validation,
/// elle, lit ses rôles par [`CandidatsDifferes::lire_in_tx`], en une requête
/// (revue de code P2, L1).
pub async fn deferred_account_candidates_in_tx(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    role: AccountRole,
) -> Result<Vec<i64>, DbError> {
    let lus = lire_candidats(tx, company_id, &[role], Lecture::Verrouillante).await?;
    Ok(du_role_lu(&lus, role))
}

/// Les mêmes candidats, **sans verrou** : la lecture de l'écran
/// (`GET /api/v1/vat-settings`, `deferredAccounts`, AC-11).
pub async fn deferred_account_candidates(
    conn: &mut MySqlConnection,
    company_id: i64,
    role: AccountRole,
) -> Result<Vec<i64>, DbError> {
    let lus = lire_candidats(conn, company_id, &[role], Lecture::Conseil).await?;
    Ok(du_role_lu(&lus, role))
}

/// Les candidats lus à l'étape « (2 différé) », un champ par rôle différé :
/// `Some(candidats)` si le rôle a été lu, `None` sinon (AC-3). Ce qui est lu
/// dépend de ce que la pièce peut écrire : TVA due pour une facture client ;
/// impôt préalable pour une facture fournisseur, plus la TVA due si elle
/// porte une acquisition (art. 45 LTVA).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CandidatsDifferes {
    /// Candidats du rôle `VatPayableDeferred`.
    pub tva_due: Option<Vec<i64>>,
    /// Candidats du rôle `VatRecoverableDeferred`.
    pub impot_prealable: Option<Vec<i64>>,
}

impl CandidatsDifferes {
    /// Aucun rôle lu : la pièce n'est pas en reçu.
    pub const AUCUN: CandidatsDifferes = CandidatsDifferes {
        tva_due: None,
        impot_prealable: None,
    };

    /// L'étape « (2 différé) » : lit en verrou partagé les candidats des rôles
    /// demandés, **seulement si** `est_recu(statut)` (sinon rien n'est lu). Elle
    /// ne refuse rien : le choix et ses refus viennent à
    /// [`appliquer_mode_recu_aux_lignes`].
    pub async fn lire_in_tx(
        tx: &mut Transaction<'_, MySql>,
        company_id: i64,
        statut: &StatutTva,
        tva_due: bool,
        impot_prealable: bool,
    ) -> Result<Self, DbError> {
        if !est_recu(statut) {
            return Ok(Self::AUCUN);
        }
        let mut roles = Vec::new();
        if tva_due {
            roles.push(AccountRole::VatPayableDeferred);
        }
        if impot_prealable {
            roles.push(AccountRole::VatRecoverableDeferred);
        }
        if roles.is_empty() {
            return Ok(Self::AUCUN);
        }
        // Une requête, un ordre de verrou unique par identifiant (revue P1, L2).
        let lus = lire_candidats(tx, company_id, &roles, Lecture::Verrouillante).await?;
        Ok(Self {
            tva_due: tva_due.then(|| du_role_lu(&lus, AccountRole::VatPayableDeferred)),
            impot_prealable: impot_prealable
                .then(|| du_role_lu(&lus, AccountRole::VatRecoverableDeferred)),
        })
    }

    fn du_role(&self, role: AccountRole) -> Option<&Vec<i64>> {
        match role {
            AccountRole::VatPayableDeferred => self.tva_due.as_ref(),
            AccountRole::VatRecoverableDeferred => self.impot_prealable.as_ref(),
            _ => None,
        }
    }
}

/// Le refus du choix, en erreur du dépôt.
fn refus_du_choix(r: RefusCompteDiffere) -> DbError {
    match r {
        RefusCompteDiffere::Manquant { role } => DbError::VatDeferredAccountMissing { role },
        RefusCompteDiffere::Ambigu { role, comptes } => DbError::VatDeferredAccountAmbiguous {
            role,
            account_ids: comptes,
        },
    }
}

/// **La** règle du mode reçu sur des lignes d'écriture (AC-4, C-1a-13) : si
/// `est_recu(statut)` est faux — convenu, date non assujettie, année en TDFN ou
/// en taux forfaitaire —, ne fait **rien** et ne lit rien. Sinon :
///
/// 1. lit la juridiction des codes des lignes (`vat_lines::code_lu_de_la_societe`,
///    portée par société) et le rôle des comptes des lignes de TVA
///    (`accounts::roles_types_by_ids`, lecture verrouillante sous le verrou
///    partagé que l'appelant tient déjà sur ces comptes) ;
/// 2. applique `kesh_core::accounting::vat_received::differer` ;
/// 3. choisit, pour chaque rôle de compte différé demandé, le compte parmi
///    `candidats` ([`choisir_compte_differe`]) — refus
///    [`DbError::VatDeferredAccountMissing`] ou
///    [`DbError::VatDeferredAccountAmbiguous`], rien n'étant écrit ; un rôle
///    demandé que l'étape « (2 différé) » n'a pas lu est un défaut de
///    construction ([`DbError::Invariant`]) ;
/// 4. remplace le rôle des lignes codées suisses et le compte de leurs lignes de
///    TVA. Montants, côtés, codes, groupes, bases déclarées et ordre ne changent
///    pas.
///
/// Rend les rôles de compte **ordinaires** dont une ligne de TVA a quitté le
/// compte (`VatPayable`, `VatRecoverable`) et qui ne portent plus aucune ligne :
/// l'enveloppe [`appliquer_mode_recu`] les retire des rôles désignés écrits.
pub async fn appliquer_mode_recu_aux_lignes(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    statut: &StatutTva,
    lignes: &mut [NewJournalEntryLine],
    candidats: &CandidatsDifferes,
) -> Result<Vec<AccountRole>, DbError> {
    if !est_recu(statut) {
        return Ok(Vec::new());
    }
    // (1) Juridiction des codes, rôle des comptes des lignes de TVA.
    let mut juridictions: HashMap<i64, Option<Juridiction>> = HashMap::new();
    for l in lignes.iter() {
        if let Some(v) = &l.vat
            && !juridictions.contains_key(&v.code_id)
        {
            let lu = super::vat_lines::code_lu_de_la_societe(tx, company_id, v.code_id).await?;
            juridictions.insert(v.code_id, lu.map(|c| c.jurisdiction));
        }
    }
    let mut comptes_tva: Vec<i64> = lignes
        .iter()
        .filter(|l| l.vat.as_ref().is_some_and(|v| v.role.is_tax()))
        .map(|l| l.account_id)
        .collect();
    comptes_tva.sort_unstable();
    comptes_tva.dedup();
    let roles: HashMap<i64, Option<AccountRole>> =
        super::accounts::roles_types_by_ids(tx, company_id, &comptes_tva, Lecture::Verrouillante)
            .await?
            .into_iter()
            .map(|(id, role, _)| (id, role.and_then(|r| r.parse::<AccountRole>().ok())))
            .collect();
    // (2) La transformation pure.
    let entree: Vec<LigneADifferer> = lignes
        .iter()
        .map(|l| LigneADifferer {
            vat: l.vat.clone(),
            juridiction_du_code: l
                .vat
                .as_ref()
                .and_then(|v| juridictions.get(&v.code_id).copied().flatten()),
            role_du_compte: roles.get(&l.account_id).copied().flatten(),
        })
        .collect();
    let transformation = differer(&entree);
    // (3) Le choix du compte de chaque rôle différé demandé, une fois par rôle.
    let mut choisis: HashMap<AccountRole, i64> = HashMap::new();
    for t in &transformation {
        let Some(role) = t.compte_differe else {
            continue;
        };
        if choisis.contains_key(&role) {
            continue;
        }
        let lus = candidats.du_role(role).ok_or_else(|| {
            DbError::Invariant(format!(
                "mode reçu : le rôle {} n'a pas été lu à l'étape (2 différé)",
                role.as_str()
            ))
        })?;
        let compte = choisir_compte_differe(role, lus).map_err(refus_du_choix)?;
        choisis.insert(role, compte);
    }
    // (4) Rôles et comptes.
    let mut quittes: BTreeSet<&'static str> = BTreeSet::new();
    for (l, t) in lignes.iter_mut().zip(&transformation) {
        if let (Some(v), Some(role)) = (l.vat.as_mut(), t.role) {
            v.role = role;
        }
        if let Some(role) = t.compte_differe {
            if let Some(ordinaire) = roles.get(&l.account_id).copied().flatten() {
                quittes.insert(ordinaire.as_str());
            }
            l.account_id = choisis[&role];
        }
    }
    // Les rôles ordinaires quittés qui ne portent plus aucune ligne de TVA.
    let restants: BTreeSet<&'static str> = lignes
        .iter()
        .filter(|l| l.vat.as_ref().is_some_and(|v| v.role.is_tax()))
        .filter_map(|l| roles.get(&l.account_id).copied().flatten())
        .map(|r| r.as_str())
        .collect();
    Ok(AccountRole::ALL
        .into_iter()
        .filter(|r| quittes.contains(r.as_str()) && !restants.contains(r.as_str()))
        .collect())
}

/// L'enveloppe de [`appliquer_mode_recu_aux_lignes`] pour les deux générateurs
/// qui rendent `GeneratedLines` (facture client, facture fournisseur) : applique
/// la règle puis **retire de `generated.roles`** les rôles désignés de TVA
/// (`VatPayable`, `VatRecoverable`) qui ne sont plus écrits — la garde
/// `check_written` ne juge que ce qui est écrit (C-1a-6). Hors reçu, ne fait rien
/// et laisse `generated.roles` intact.
pub(in crate::repositories) async fn appliquer_mode_recu(
    tx: &mut Transaction<'_, MySql>,
    company_id: i64,
    statut: &StatutTva,
    generated: &mut GeneratedLines,
    candidats: &CandidatsDifferes,
) -> Result<(), DbError> {
    let quittes =
        appliquer_mode_recu_aux_lignes(tx, company_id, statut, &mut generated.lines, candidats)
            .await?;
    for r in quittes {
        match r {
            AccountRole::VatPayable => {
                generated.roles.remove(&DesignatedRole::VatPayable);
            }
            AccountRole::VatRecoverable => {
                generated.roles.remove(&DesignatedRole::VatRecoverable);
            }
            _ => {}
        }
    }
    Ok(())
}
