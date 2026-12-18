//! Le plan comptable imprimable (Story 100-1, #2056) — l'ordre d'arbre.
//!
//! Le plan s'imprime dans l'ordre et les groupes de l'écran : les « classes » et
//! les « groupes » sont des **comptes** (`parent_id`), non des lignes à part ;
//! l'écran (`buildAccountTree`, `account-options.ts`) met la liste de l'API, déjà
//! triée par numéro, en **ordre d'arbre**. [`ordonner_plan`] fait de même, côté
//! Rust, et c'est ce que lisent le PDF (`pdf::plan`) et le CSV
//! ([`crate::csv::render_plan_comptable_csv`]).

use std::collections::HashMap;

use kesh_db::entities::{Account, AccountType};

use crate::groupes::ArbreComptes;

/// Une ligne du plan imprimé, dans l'ordre d'arbre.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LignePlan {
    /// Profondeur dans l'arbre : `0` pour une racine.
    pub niveau: u32,
    /// Numéro du compte.
    pub numero: String,
    /// Nom du compte, tel que saisi.
    pub nom: String,
    /// Type du compte.
    pub account_type: AccountType,
    /// Le compte est archivé.
    pub archive: bool,
    /// Le compte a des sous-comptes **dans la liste imprimée** (ligne en gras).
    pub a_des_sous_comptes: bool,
}

/// Met les comptes en **ordre d'arbre** : parcours en profondeur depuis les
/// racines, chaque compte suivi de ses sous-comptes, les frères dans l'ordre reçu
/// (celui de la base, par numéro : aucun nouveau tri).
///
/// Le parent d'un compte est résolu par [`ArbreComptes::parent`] (aucun second
/// résolveur). Une **racine** est un compte sans parent, ou dont le parent n'est
/// pas dans la liste (parent archivé et exclu) ; un cycle de parents (SQL
/// seulement) est coupé par l'arbre, le compte devient racine **à sa place
/// d'ordre de numéro** — l'écran, lui, le range à la fin (angle mort assumé de la
/// fiche 100-1). Aucune boucle, aucune panique.
pub fn ordonner_plan(comptes: &[Account]) -> Vec<LignePlan> {
    let arbre = ArbreComptes::depuis(comptes);
    let mut enfants: HashMap<Option<i64>, Vec<&Account>> = HashMap::new();
    for c in comptes {
        enfants.entry(arbre.parent(c.id)).or_default().push(c);
    }
    let mut sortie = Vec::with_capacity(comptes.len());
    // Pile (compte, niveau) : parcours en profondeur sans récursion, les frères
    // empilés à l'envers pour sortir dans l'ordre reçu.
    let mut pile: Vec<(&Account, u32)> = enfants
        .get(&None)
        .map(|racines| racines.iter().rev().map(|c| (*c, 0)).collect())
        .unwrap_or_default();
    while let Some((c, niveau)) = pile.pop() {
        let fils = enfants.get(&Some(c.id));
        sortie.push(LignePlan {
            niveau,
            numero: c.number.clone(),
            nom: c.name.clone(),
            account_type: c.account_type,
            archive: !c.active,
            a_des_sous_comptes: fils.is_some_and(|f| !f.is_empty()),
        });
        if let Some(fils) = fils {
            pile.extend(fils.iter().rev().map(|f| (*f, niveau + 1)));
        }
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    fn compte(id: i64, numero: &str, parent: Option<i64>, actif: bool) -> Account {
        let t = NaiveDateTime::default();
        Account {
            id,
            company_id: 1,
            number: numero.into(),
            name: format!("Compte {numero}"),
            account_type: AccountType::Asset,
            parent_id: parent,
            active: actif,
            role: None,
            postable: true,
            currency: None,
            fx_gain_account_id: None,
            fx_loss_account_id: None,
            mirror_account_id: None,
            default_vat_code_id: None,
            frozen_full_through: None,
            frozen_amounts_through: None,
            version: 1,
            created_at: t,
            updated_at: t,
        }
    }

    fn suite(l: &[LignePlan]) -> Vec<(String, u32)> {
        l.iter().map(|x| (x.numero.clone(), x.niveau)).collect()
    }

    fn attendu(v: &[(&str, u32)]) -> Vec<(String, u32)> {
        v.iter().map(|(n, l)| (n.to_string(), *l)).collect()
    }

    #[test]
    fn plan_vide() {
        assert!(ordonner_plan(&[]).is_empty());
    }

    #[test]
    fn plan_pme_en_ordre_d_arbre() {
        // Classe 1 > groupe 10 > comptes 1000, 1010 ; classe 2 > 2000.
        let c = vec![
            compte(1, "1", None, true),
            compte(2, "10", Some(1), true),
            compte(3, "1000", Some(2), true),
            compte(4, "1010", Some(2), true),
            compte(5, "2", None, true),
            compte(6, "2000", Some(5), true),
        ];
        let l = ordonner_plan(&c);
        assert_eq!(
            suite(&l),
            attendu(&[
                ("1", 0),
                ("10", 1),
                ("1000", 2),
                ("1010", 2),
                ("2", 0),
                ("2000", 1)
            ])
        );
        assert!(l[0].a_des_sous_comptes && l[1].a_des_sous_comptes);
        assert!(!l[2].a_des_sous_comptes && !l[3].a_des_sous_comptes);
    }

    #[test]
    fn compte_range_sous_un_groupe_hors_de_sa_tranche() {
        // 1100 est rangé sous le groupe 29 : il sort sous 29, non sous 1000.
        let c = vec![
            compte(1, "1000", None, true),
            compte(2, "1100", Some(3), true),
            compte(3, "29", None, true),
        ];
        assert_eq!(
            suite(&ordonner_plan(&c)),
            attendu(&[("1000", 0), ("29", 0), ("1100", 1)])
        );
    }

    #[test]
    fn parent_absent_de_la_liste_devient_racine() {
        // Le parent 99 (archivé et exclu) n'est pas dans la liste.
        let c = vec![
            compte(1, "1000", Some(99), true),
            compte(2, "1010", None, true),
        ];
        assert_eq!(
            suite(&ordonner_plan(&c)),
            attendu(&[("1000", 0), ("1010", 0)])
        );
    }

    #[test]
    fn freres_dans_l_ordre_recu() {
        // L'ordre reçu fait foi : aucun re-tri par nom ni par numéro.
        let c = vec![
            compte(1, "1", None, true),
            compte(2, "12", Some(1), true),
            compte(3, "11", Some(1), true),
        ];
        assert_eq!(
            suite(&ordonner_plan(&c)),
            attendu(&[("1", 0), ("12", 1), ("11", 1)])
        );
    }

    #[test]
    fn parent_de_lui_meme_et_cycle_sans_boucle_ni_panique() {
        let c = vec![
            compte(1, "100", Some(1), true),
            compte(2, "200", Some(3), true),
            compte(3, "300", Some(2), true),
        ];
        let l = ordonner_plan(&c);
        assert_eq!(l.len(), 3, "aucun compte ne disparaît");
        assert!(l.iter().any(|x| x.numero == "100" && x.niveau == 0));
    }

    #[test]
    fn archive_et_sous_comptes() {
        let c = vec![compte(1, "1", None, true), compte(2, "10", Some(1), false)];
        let l = ordonner_plan(&c);
        assert!(!l[0].archive && l[1].archive);
        assert!(l[0].a_des_sous_comptes);
    }
}
