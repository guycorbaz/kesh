//! Montage TVA partagé par les tests de la Story 82-5a (codage de la ligne de
//! contrepartie à l'acceptation des propositions de rapprochement).
//!
//! Les codes du jeu suisse sont retrouvés **par genre, catégorie et
//! méthodes**, jamais par leur nom (robustesse au renommage des codes) ; ceux
//! qu'il faut à part sont créés ici. Fixtures fictives.

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::VatRegistrationFields;
use kesh_db::repositories::{vat_codes, vat_settings};
use rust_decimal::Decimal;
use sqlx::MySqlPool;

/// Les comptes de TVA désignés d'une société de test.
#[derive(Debug, Clone, Copy)]
pub struct ComptesTva {
    /// TVA due (rôle `VatPayable`).
    pub due: i64,
    /// Impôt préalable (rôle `VatRecoverable`).
    pub prealable: i64,
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Installe le jeu suisse (taux 2018-2023, 7,7 % en catégorie `normal`),
/// rattache le taux normal 8,1 du semis (dès 2024) à la catégorie `normal`, crée
/// les deux comptes de TVA et les désigne aux réglages de facturation.
pub async fn installer(pool: &MySqlPool, company_id: i64) -> ComptesTva {
    let mut tx = pool.begin().await.unwrap();
    vat_codes::install_swiss_set_in_tx(&mut tx, company_id)
        .await
        .expect("jeu suisse");
    tx.commit().await.unwrap();
    sqlx::query(
        "UPDATE vat_rates SET category = 'normal' \
         WHERE company_id = ? AND label = 'product-vat-normal'",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    let compte = |numero: &'static str, typ: &'static str, role: &'static str| async move {
        sqlx::query_scalar::<_, i64>(
            "INSERT INTO accounts (company_id, number, name, account_type, role) \
             VALUES (?, ?, 'Compte de TVA', ?, ?) RETURNING id",
        )
        .bind(company_id)
        .bind(numero)
        .bind(typ)
        .bind(role)
        .fetch_one(pool)
        .await
        .unwrap()
    };
    let prealable = compte("1171", "Asset", "VatRecoverable").await;
    let due = compte("2201", "Liability", "VatPayable").await;
    designer(pool, company_id, Some(due), Some(prealable)).await;
    ComptesTva { due, prealable }
}

/// Désigne (ou efface) les comptes de TVA aux réglages de facturation.
pub async fn designer(pool: &MySqlPool, company_id: i64, due: Option<i64>, prealable: Option<i64>) {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ? WHERE company_id = ?",
    )
    .bind(due)
    .bind(prealable)
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Inscrit la société dès `depuis`, sans fin, et règle les années données à la
/// méthode donnée (mode convenu, prix hors TVA).
pub async fn assujettir(
    pool: &MySqlPool,
    company_id: i64,
    depuis: i32,
    annees: &[(i32, VatMethod)],
) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: d(depuis, 1, 1),
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    for (year, method) in annees {
        let effective = *method == VatMethod::Effective;
        vat_settings::create_year_in_tx(
            &mut tx,
            company_id,
            &ReglageAnnee {
                year: *year,
                method: *method,
                periodicity: if effective {
                    VatPeriodicity::Quarterly
                } else {
                    VatPeriodicity::HalfYearly
                },
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

/// Un code du jeu suisse, retrouvé par son genre, sa catégorie de taux et ses
/// méthodes de validité (jamais par son nom).
pub async fn code_du_jeu(
    pool: &MySqlPool,
    company_id: i64,
    kind: &str,
    categorie: Option<&str>,
    effective: bool,
    tdfn: bool,
) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = ? \
         AND rate_category <=> ? AND valid_effective = ? AND valid_net_tax_rate = ? \
         ORDER BY id LIMIT 1",
    )
    .bind(company_id)
    .bind(kind)
    .bind(categorie)
    .bind(effective)
    .bind(tdfn)
    .fetch_optional(pool)
    .await
    .unwrap()
    .unwrap_or_else(|| panic!("aucun code {kind} {categorie:?} {effective} {tdfn} dans le jeu"))
}

/// Story 85-8a2 — le code d'achat **sans impôt préalable** du jeu suisse, retrouvé par ses
/// attributs (genre `purchase`, suisse, ni catégorie de taux ni chiffre du formulaire :
/// `est_sans_impot_prealable`), jamais par son nom.
pub async fn code_sans_impot_prealable(pool: &MySqlPool, company_id: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = 'purchase' \
         AND rate_category IS NULL AND form_box IS NULL AND jurisdiction = 'CH' \
         ORDER BY id LIMIT 1",
    )
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .unwrap()
    .expect("le jeu porte un code d'achat sans impôt préalable")
}

/// Un code créé ici (méthode effective seule) : genre, catégorie, part
/// déductible, actif.
pub async fn code_propre(
    pool: &MySqlPool,
    company_id: i64,
    code: &str,
    kind: &str,
    categorie: Option<&str>,
    deductible: &str,
    active: bool,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct, active) \
         VALUES (?, ?, 'Libellé', ?, ?, TRUE, FALSE, FALSE, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .bind(kind)
    .bind(categorie)
    .bind(deductible)
    .bind(active)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Story 86-4c (AC-17) — une vente au taux normal, sans chiffre, valide en TDFN.
/// Story 86-3 (AC-3b) : un **code d'activité** (TDFN et taux forfaitaire), seule
/// vente imposable que la proposition offre en TDFN. Le jeu suisse n'en porte pas
/// (son code à option ne vaut qu'en méthode effective). Le nom est d'avant 86-3.
#[allow(dead_code)]
pub async fn code_vente_trois_methodes(pool: &MySqlPool, company_id: i64) -> i64 {
    // Story 86-3 (AC-3b) : en TDFN, une vente imposable n'est proposée que si elle porte
    // une activité ; le code porte donc une activité (et, code d'activité, exclut
    // l'effective : TDFN et taux forfaitaire seulement).
    let activite: i64 = sqlx::query_scalar(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Conseil') RETURNING id",
    )
    .bind(company_id)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, 'VTDFN', 'Libellé', 'sale', 'normal', FALSE, TRUE, TRUE, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(activite)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Pose (ou retire) le code TVA par défaut d'un compte.
pub async fn defaut_du_compte(pool: &MySqlPool, compte: i64, code: Option<i64>) {
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(code)
        .bind(compte)
        .execute(pool)
        .await
        .unwrap();
}

/// Une ligne lue : compte, débit, crédit, code, rôle, groupe.
pub type LigneCodee = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
);

/// Les lignes d'une écriture, dans leur ordre, avec leurs attributs TVA.
pub async fn lignes_codees(pool: &MySqlPool, ecriture: i64) -> Vec<LigneCodee> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, vat_code_id, vat_role, vat_group \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order, id",
    )
    .bind(ecriture)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Les détails JSON de la dernière trace `action` d'audit.
pub async fn derniere_trace(pool: &MySqlPool, action: &str) -> serde_json::Value {
    let details: Option<serde_json::Value> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .fetch_one(pool)
    .await
    .unwrap();
    details.unwrap_or(serde_json::Value::Null)
}
