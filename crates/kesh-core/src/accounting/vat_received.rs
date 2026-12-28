//! Story 87-1a — le mode « contre-prestations reçues » (art. 39 al. 2 LTVA) à la
//! validation des pièces, en logique pure.
//!
//! Conception de la TVA opposable, § 1.5 : à la validation d'une pièce datée d'une
//! année réglée en reçu, la base et la TVA s'écrivent en **rôles différés**
//! (`base_deferred`, `tax_deferred`), la TVA sur le **compte différé** (rôle
//! `VatPayableDeferred` ou `VatRecoverableDeferred`). Le formulaire ne compte
//! jamais un rôle différé ; c'est le règlement (87-2a, 87-2b, module distinct
//! `vat_transfert`) qui fait naître la TVA, au prorata, dans la période du
//! paiement.
//!
//! Ce module porte :
//! - la garde [`est_recu`] — **une seule règle** pour la transformation, la
//!   lecture des comptes différés et le mode d'un avoir ;
//! - les correspondances de rôles ([`role_differe`], [`role_ordinaire`]) et de
//!   rôles de compte ([`role_de_compte_differe`], [`role_de_compte_ordinaire`]) ;
//! - le choix du compte différé ([`choisir_compte_differe`], registre C-0-3 :
//!   un seul candidat, sinon refus `Manquant` ou `Ambigu`) ;
//! - la transformation ligne par ligne ([`differer`]).
//!
//! Le mode se lit **à la date de la pièce** (C-0-6) : l'appelant passe le statut
//! qu'il a lu à cette date, jamais relu ici (C-1a-17).

use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_lines::{LineVat, ServiceDocumentsCodes, VatLineRole};
use crate::accounting::vat_settings::{StatutTva, VatConsideration};
use crate::chart_of_accounts::AccountRole;
use rust_decimal::Decimal;

/// `true` si une pièce dont la date a le statut `statut` s'écrit en rôles
/// différés : année **servie** en documents codés
/// ([`crate::accounting::vat_lines::service_documents_codes`] rend `Servi` — la
/// méthode effective, jugée dans ce seul prédicat) **et** réglée en
/// contre-prestations reçues.
///
/// Faux pour une date non assujettie, et pour une année en TDFN ou en taux
/// forfaitaire, reçue ou non (la méthode décide d'abord : servie TVA comprise en
/// convenu, non servie en reçu). Invariant, vrai par construction :
/// `est_recu(s)` implique `service_documents_codes(s) == Servi`.
///
/// Conception § 1.5 ; registre C-0-6 (mode lu à la date de la pièce).
pub fn est_recu(statut: &StatutTva) -> bool {
    match crate::accounting::vat_lines::service_documents_codes(statut) {
        ServiceDocumentsCodes::Servi => matches!(
            statut,
            StatutTva::Assujetti { reglage, .. }
                if reglage.consideration == VatConsideration::Received
        ),
        ServiceDocumentsCodes::ServiParTdfn
        | ServiceDocumentsCodes::NonAssujetti
        | ServiceDocumentsCodes::NonServi(_) => false,
    }
}

/// Le rôle différé d'un rôle de ligne : `Base → BaseDeferred`,
/// `Tax → TaxDeferred` ; un rôle déjà différé est rendu tel quel
/// (conception § 1.5).
pub fn role_differe(r: VatLineRole) -> VatLineRole {
    match r {
        VatLineRole::Base | VatLineRole::BaseDeferred => VatLineRole::BaseDeferred,
        VatLineRole::Tax | VatLineRole::TaxDeferred => VatLineRole::TaxDeferred,
    }
}

/// L'inverse de [`role_differe`] : `BaseDeferred → Base`, `TaxDeferred → Tax` ;
/// un rôle ordinaire est rendu tel quel. Sans appelant de production depuis la
/// décision C-0-21 (l'avoir d'une vente reçue non transitionnée garde ses rôles
/// différés) ; la Story 87-3a ne l'emploie pas non plus : l'avoir d'une pièce
/// dont une transition convenu ↔ reçu est vivante reste refusé (contre-passer
/// d'abord la transition). **Gardée** pour la règle de l'avoir sous transition
/// vivante, reportée à la story 87-7.
pub fn role_ordinaire(r: VatLineRole) -> VatLineRole {
    match r {
        VatLineRole::Base | VatLineRole::BaseDeferred => VatLineRole::Base,
        VatLineRole::Tax | VatLineRole::TaxDeferred => VatLineRole::Tax,
    }
}

/// Le rôle du compte différé qui reçoit la TVA d'une ligne écrite, en convenu,
/// sur un compte de rôle `r` : `VatPayable → VatPayableDeferred`,
/// `VatRecoverable → VatRecoverableDeferred` ; tout autre rôle, la TVA
/// étrangère comprise, → `None` (C-1a-3, C-1a-4).
pub fn role_de_compte_differe(r: AccountRole) -> Option<AccountRole> {
    match r {
        AccountRole::VatPayable => Some(AccountRole::VatPayableDeferred),
        AccountRole::VatRecoverable => Some(AccountRole::VatRecoverableDeferred),
        _ => None,
    }
}

/// L'inverse de [`role_de_compte_differe`] : `VatPayableDeferred → VatPayable`,
/// `VatRecoverableDeferred → VatRecoverable` ; tout autre rôle → `None`.
pub fn role_de_compte_ordinaire(r: AccountRole) -> Option<AccountRole> {
    match r {
        AccountRole::VatPayableDeferred => Some(AccountRole::VatPayable),
        AccountRole::VatRecoverableDeferred => Some(AccountRole::VatRecoverable),
        _ => None,
    }
}

/// Le refus du choix d'un compte différé (registre C-0-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusCompteDiffere {
    /// Aucun compte actif, imputable, en CHF ne porte le rôle.
    Manquant {
        /// Le rôle de compte différé demandé.
        role: AccountRole,
    },
    /// Plusieurs comptes le portent.
    Ambigu {
        /// Le rôle de compte différé demandé.
        role: AccountRole,
        /// Leurs identifiants, triés croissants, dédoublonnés.
        comptes: Vec<i64>,
    },
}

/// Le compte différé de rôle `role` parmi `candidats` (les comptes de la société,
/// actifs, imputables, en CHF, qui portent le rôle) : un seul → lui ; aucun →
/// [`RefusCompteDiffere::Manquant`] ; plusieurs → [`RefusCompteDiffere::Ambigu`]
/// (identifiants triés croissants, dédoublonnés). Registre C-0-3 : Kesh ne
/// choisit jamais entre deux comptes.
pub fn choisir_compte_differe(
    role: AccountRole,
    candidats: &[i64],
) -> Result<i64, RefusCompteDiffere> {
    let mut comptes = candidats.to_vec();
    comptes.sort_unstable();
    comptes.dedup();
    match comptes.as_slice() {
        [] => Err(RefusCompteDiffere::Manquant { role }),
        [seul] => Ok(*seul),
        _ => Err(RefusCompteDiffere::Ambigu { role, comptes }),
    }
}

/// Une ligne d'écriture vue par [`differer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LigneADifferer {
    /// Les attributs TVA de la ligne (`None` : ligne sans TVA).
    pub vat: Option<LineVat>,
    /// La juridiction du code de la ligne (`None` sans code, ou code inconnu).
    pub juridiction_du_code: Option<Juridiction>,
    /// Le rôle du compte de la ligne (`None` : compte sans rôle).
    pub role_du_compte: Option<AccountRole>,
}

/// La transformation d'une ligne par [`differer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Differe {
    /// Le rôle de ligne à écrire (`None` : la ligne n'a pas de TVA).
    pub role: Option<VatLineRole>,
    /// Le rôle du compte différé qui doit remplacer le compte de la ligne, pour
    /// une ligne de TVA seulement ; `None` : le compte ne change pas.
    pub compte_differe: Option<AccountRole>,
}

/// Une ligne de **TVA d'importation** : une ligne de TVA (`is_tax()`) à base
/// déclarée — la TVA seule de 85-7a. Elle n'est jamais différée et se déduit dans
/// la période de la décision de taxation, quel que soit le mode (registre
/// C-0-23). Le seul prédicat : [`differer`] et la transition convenu ↔ reçu
/// (Story 87-3a, revue P7, M-1) le partagent.
pub fn est_tva_d_importation(role: VatLineRole, base_declaree: Option<Decimal>) -> bool {
    role.is_tax() && base_declaree.is_some()
}

/// La transformation de chaque ligne d'une écriture d'une année en reçu
/// (conception § 1.5, C-1a-2, C-1a-3, C-1a-4), dans l'ordre :
///
/// - une ligne sans TVA, ou d'un code **non suisse** (ou de juridiction
///   inconnue), reste telle quelle ;
/// - une ligne de TVA à **base déclarée** — toute ligne de TVA seule de 85-7a,
///   forme de la TVA d'importation, admise sous tout code `purchase` suisse —
///   reste telle quelle : la TVA d'importation n'est jamais différée, elle se
///   déduit dans la période de la décision de taxation, quel que soit le mode
///   (décision du décideur TVA, registre C-0-23). Angle mort assumé : une TVA
///   seule saisie pour un autre motif resterait elle aussi ordinaire ;
/// - une ligne codée d'un code `CH` prend [`role_differe`] ;
/// - une ligne de TVA (`is_tax()`) d'un code `CH` sur un compte `VatPayable` ou
///   `VatRecoverable` demande en plus le compte différé
///   [`role_de_compte_differe`] du rôle de son compte.
///
/// Le code, le groupe, la base déclarée, les montants, le côté et l'ordre des
/// lignes ne changent pas : l'appelant n'applique que le rôle et le compte.
pub fn differer(lignes: &[LigneADifferer]) -> Vec<Differe> {
    lignes
        .iter()
        .map(|l| {
            let Some(v) = l.vat.as_ref() else {
                return Differe {
                    role: None,
                    compte_differe: None,
                };
            };
            let importation = est_tva_d_importation(v.role, v.base_amount);
            if importation || !l.juridiction_du_code.is_some_and(|j| j.est_suisse()) {
                return Differe {
                    role: Some(v.role),
                    compte_differe: None,
                };
            }
            let compte_differe = if v.role.is_tax() {
                l.role_du_compte.and_then(role_de_compte_differe)
            } else {
                None
            };
            Differe {
                role: Some(role_differe(v.role)),
                compte_differe,
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "vat_received_tests.rs"]
mod tests;
