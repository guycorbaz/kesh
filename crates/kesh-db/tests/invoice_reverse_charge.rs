//! Story 85-6b1 (AC-3, AC-4, AC-6, AC-7, AC-17) — la case « autoliquidation par le
//! preneur » et l'attribut des codes, **par les dépôts** :
//!
//! - colonnes et défauts (`vat_codes.reverse_charge` à `FALSE`, `invoices.reverse_charge`
//!   à `NULL`) ; aller-retour `create` / `update` de la case et de l'attribut ;
//! - comparateur no-op : changer **seulement** la case est une modification ;
//! - instantanés d'audit (`reverseCharge` de la facture, `reverse_charge` du code n'est
//!   écrit que par l'API) ;
//! - la proposition (`case_autoliquidation`) ne lit que les codes de la société : un
//!   identifiant d'une autre société est ignoré ;
//! - la validation fige la case dans le même `UPDATE` ; la dévalidation la garde ;
//! - l'installation du jeu suisse pose l'attribut du seul code dédié.
//!
//! Fixtures fictives.

use chrono::NaiveDate;
use kesh_core::accounting::{PriceType, VatRounding};
use kesh_db::entities::{Acteur, InvoiceUpdate, LineType, NewInvoice, NewInvoiceLine};
use kesh_db::repositories::sale_documents_vat::{
    ClientDuDocument, LigneDuDocument, case_autoliquidation,
};
use kesh_db::repositories::{invoices, vat_codes};
use kesh_db::test_fixtures::seed_accounting_company;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// Un code de vente au chiffre 221, à l'attribut `attribut`.
async fn code_221(pool: &MySqlPool, company_id: i64, nom: &str, attribut: bool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         reverse_charge) VALUES (?, ?, 'Libellé', 'sale', 221, TRUE, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .bind(attribut)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn contact(pool: &MySqlPool, company_id: i64, pays: &str, numero: Option<&str>) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier, \
         address_country, vat_number) VALUES (?, 'Entreprise', 'Client fictif', TRUE, FALSE, \
         ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(pays)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn ligne(code: Option<i64>) -> NewInvoiceLine {
    NewInvoiceLine {
        description: "Licence".into(),
        quantity: dec!(1),
        unit_price: dec!(500),
        vat_rate: Decimal::ZERO,
        revenue_account_id: None,
        line_type: LineType::Priced,
        vat_code_id: code,
        price_type: PriceType::Net,
    }
}

async fn audit(pool: &MySqlPool, action: &str, entity_id: i64) -> serde_json::Value {
    sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = ? AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .bind(entity_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// AC-3, AC-4 — défauts, aller-retour, no-op, instantané.
#[sqlx::test(migrations = "./test-schema")]
async fn case_ecrite_par_create_et_update_et_comparee_par_le_no_op(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Défaut de l'attribut : FALSE.
    let sans: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective) \
         VALUES (?, 'EX', 'Libellé', 'sale', 220, TRUE) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let dedie = code_221(&pool, s.company_id, "UE", true).await;
    let lus = vat_codes::find_by_ids_for_company(&pool, s.company_id, &[sans, dedie])
        .await
        .unwrap();
    assert_eq!(
        lus.iter().map(|c| c.reverse_charge).collect::<Vec<_>>(),
        vec![false, true]
    );

    let client = contact(&pool, s.company_id, "DE", Some("DE123456789")).await;
    let nouvelle = |rc| NewInvoice {
        company_id: s.company_id,
        contact_id: client,
        date: d(2026, 6, 15),
        due_date: None,
        payment_terms: None,
        project_id: None,
        vat_rounding: VatRounding::PerRate,
        reverse_charge: rc,
        lines: vec![ligne(Some(dedie))],
    };
    let (inv, _) = invoices::create(&pool, Acteur::utilisateur(s.admin_user_id), nouvelle(None))
        .await
        .unwrap();
    assert_eq!(inv.reverse_charge, None, "défaut : suivre la proposition");
    assert!(audit(&pool, "invoice.created", inv.id).await["reverseCharge"].is_null());
    let (cochee, _) = invoices::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        nouvelle(Some(true)),
    )
    .await
    .unwrap();
    assert_eq!(cochee.reverse_charge, Some(true));
    assert_eq!(
        audit(&pool, "invoice.created", cochee.id).await["reverseCharge"],
        true
    );

    let changes = |rc| InvoiceUpdate {
        contact_id: client,
        date: inv.date,
        due_date: inv.due_date,
        payment_terms: inv.payment_terms.clone(),
        project_id: None,
        reverse_charge: rc,
        lines: vec![ligne(Some(dedie))],
    };
    // Même contenu : no-op, version inchangée.
    let (meme, _) = invoices::update(
        &pool,
        s.company_id,
        inv.id,
        inv.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(None),
    )
    .await
    .unwrap();
    assert_eq!(meme.version, inv.version);
    // La case seule : modification (mutation : comparateur sans la case).
    let (apres, _) = invoices::update(
        &pool,
        s.company_id,
        inv.id,
        inv.version,
        Acteur::utilisateur(s.admin_user_id),
        changes(Some(false)),
    )
    .await
    .unwrap();
    assert_eq!(apres.reverse_charge, Some(false));
    assert_eq!(apres.version, inv.version + 1);
    let maj = audit(&pool, "invoice.updated", inv.id).await;
    assert!(maj["before"]["reverseCharge"].is_null(), "{maj}");
    assert_eq!(maj["after"]["reverseCharge"], false, "{maj}");
}

/// AC-6, AC-17 (multi-société) — la proposition ne lit que les codes de la société : le
/// code dédié d'une autre société, posé par son identifiant, est ignoré.
#[sqlx::test(migrations = "./test-schema")]
async fn la_proposition_ignore_un_code_d_une_autre_societe(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let autre_societe = kesh_db::test_fixtures::seed_stub_company_only(&pool)
        .await
        .unwrap();
    let etranger = code_221(&pool, autre_societe, "UE", true).await;
    let propre = code_221(&pool, s.company_id, "UE", true).await;
    let client = ClientDuDocument {
        pays: Some("DE".into()),
        numero_tva: Some("DE123456789".into()),
    };
    let lignes = |code| {
        vec![LigneDuDocument {
            position: 1,
            chiffree: true,
            taux: Decimal::ZERO,
            code: Some(code),
        }]
    };
    let case = case_autoliquidation(&pool, s.company_id, &client, &lignes(etranger), None)
        .await
        .unwrap();
    assert!(!case.proposee, "code d'une autre société : jamais lu");
    assert!(case.avertissements.is_empty());
    let case = case_autoliquidation(&pool, s.company_id, &client, &lignes(propre), None)
        .await
        .unwrap();
    assert!(case.proposee && case.effective);
    let case = case_autoliquidation(&pool, s.company_id, &client, &lignes(propre), Some(false))
        .await
        .unwrap();
    assert!(case.proposee && !case.effective);
    assert_eq!(
        case.avertissements,
        vec![serde_json::json!({
            "code": "REVERSE_CHARGE_CODE_UNCHECKED",
            "details": { "lines": [1] }
        })]
    );
}

/// Revue de code P1 (L-4) — un code incohérent en base (juridiction mal formée, que
/// les contraintes refusent d'ordinaire : posée ici contraintes suspendues) ne fait pas
/// échouer la proposition d'un brouillon : il est ignoré, comme pour la mention du PDF.
#[sqlx::test(migrations = "./test-schema")]
async fn un_code_incoherent_n_empeche_pas_la_proposition(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let dedie = code_221(&pool, s.company_id, "UE", true).await;
    let mut cnx = pool.acquire().await.unwrap();
    sqlx::query("SET SESSION check_constraint_checks = 0")
        .execute(&mut *cnx)
        .await
        .unwrap();
    sqlx::query("UPDATE vat_codes SET jurisdiction = 'c' WHERE id = ?")
        .bind(dedie)
        .execute(&mut *cnx)
        .await
        .unwrap();
    sqlx::query("SET SESSION check_constraint_checks = 1")
        .execute(&mut *cnx)
        .await
        .unwrap();
    drop(cnx);
    let client = contact(&pool, s.company_id, "DE", Some("DE123456789")).await;
    let (inv, lignes) = invoices::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            company_id: s.company_id,
            contact_id: client,
            date: d(2026, 6, 15),
            due_date: None,
            payment_terms: None,
            project_id: None,
            vat_rounding: VatRounding::PerRate,
            reverse_charge: None,
            lines: vec![ligne(Some(dedie))],
        },
    )
    .await
    .unwrap();
    let proposee = kesh_db::repositories::sale_documents_vat::proposition_d_un_brouillon(
        &pool,
        s.company_id,
        inv.contact_id,
        &lignes,
        inv.reverse_charge,
    )
    .await
    .expect("un code illisible ne fait pas échouer la lecture d'un brouillon");
    assert!(!proposee, "le code illisible ne propose rien");
}

/// AC-2 — l'installation du jeu suisse pose l'attribut du seul code dédié (vente, 221,
/// sans catégorie), reconnu par ses attributs.
#[sqlx::test(migrations = "./test-schema")]
async fn le_jeu_suisse_pose_l_attribut_du_seul_code_dedie(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    vat_codes::install_swiss_set_in_tx(&mut tx, s.company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let codes = vat_codes::list_by_company(&pool, s.company_id, false)
        .await
        .unwrap();
    let avec: Vec<_> = codes.iter().filter(|c| c.reverse_charge).collect();
    assert_eq!(avec.len(), 1);
    assert_eq!(
        (
            avec[0].kind.as_str(),
            avec[0].form_box,
            avec[0].rate_category.as_deref()
        ),
        ("sale", Some(221), None)
    );

    // Revue de code P1 (L-6) — une société qui porte les trente codes d'avant (le code
    // dédié retiré) relance l'installation : seul le code dédié arrive, avec l'attribut.
    let dedie = avec[0].code.clone();
    sqlx::query("DELETE FROM vat_codes WHERE company_id = ? AND reverse_charge = TRUE")
        .bind(s.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = pool.begin().await.unwrap();
    let r = vat_codes::install_swiss_set_in_tx(&mut tx, s.company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(r.codes_installed, vec![dedie.clone()]);
    assert_eq!(r.codes_skipped.len(), 30);
    let codes = vat_codes::list_by_company(&pool, s.company_id, false)
        .await
        .unwrap();
    let relu = codes
        .iter()
        .find(|c| c.code == dedie)
        .expect("code dédié installé");
    assert!(relu.reverse_charge, "installé avec l'attribut");
    assert_eq!(codes.iter().filter(|c| c.reverse_charge).count(), 1);
}
