//! Story 100-1, AC-4 — parité de l'ordre d'arbre du plan imprimé avec l'écran.
//!
//! La fixture `fixtures/plan-parite.json` porte l'entrée et la suite attendue
//! `(numéro, niveau)` **écrite à la main** ; le test Vitest de `buildAccountTree`
//! (`frontend/src/lib/features/accounts/account-options.test.ts`) lit la même.
//! Chaque côté se compare à la suite écrite à la main, jamais à l'autre.

use chrono::NaiveDateTime;
use kesh_db::entities::{Account, AccountType};
use kesh_report::ordonner_plan;
use serde_json::Value;

fn comptes_de_la_fixture() -> (Vec<Account>, Vec<(String, u32)>) {
    let brut: Value = serde_json::from_str(include_str!("fixtures/plan-parite.json")).unwrap();
    let t = NaiveDateTime::default();
    let comptes = brut["comptes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| Account {
            id: c["id"].as_i64().unwrap(),
            company_id: 1,
            number: c["number"].as_str().unwrap().into(),
            name: c["name"].as_str().unwrap().into(),
            account_type: match c["accountType"].as_str().unwrap() {
                "Asset" => AccountType::Asset,
                "Liability" => AccountType::Liability,
                "Revenue" => AccountType::Revenue,
                _ => AccountType::Expense,
            },
            parent_id: c["parentId"].as_i64(),
            active: c["active"].as_bool().unwrap(),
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
        })
        .collect();
    let attendu = brut["attendu"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p[0].as_str().unwrap().to_string(),
                p[1].as_u64().unwrap() as u32,
            )
        })
        .collect();
    (comptes, attendu)
}

#[test]
fn l_ordre_d_arbre_est_la_suite_ecrite_a_la_main() {
    let (comptes, attendu) = comptes_de_la_fixture();
    let obtenu: Vec<(String, u32)> = ordonner_plan(&comptes)
        .into_iter()
        .map(|l| (l.numero, l.niveau))
        .collect();
    assert_eq!(obtenu, attendu);
}
