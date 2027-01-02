//! Story 85-2 (AC-8, AC-9, AC-11) — les colonnes des documents codés lues et
//! écrites par les dépôts, **sans règle** :
//!
//! - aller-retour de chaque dépôt (créer, lire, mettre à jour) — articles,
//!   contacts, factures et lignes, avoirs et lignes, factures fournisseur et
//!   lignes, réglages de facturation (M2 : une liste de colonnes oubliée rougit
//!   ici, à l'exécution) ;
//! - « qui écrit quoi » (C-2-6) : l'`UPDATE` d'un brouillon de facture ne
//!   réécrit pas `vat_rounding` (M3) ; l'`UPDATE` d'un brouillon fournisseur
//!   réécrit `prices_include_vat` ;
//! - copie d'identité à la création d'un avoir (code, type, règle d'arrondi) ;
//! - les instantanés d'audit portent les colonnes neuves ;
//! - `PUT` des réglages qui ne change que `default_product_price_type` ou que
//!   `price_display` : écrit, version incrémentée, audit (M5).
//!
//! Fixtures fictives.

#[path = "support/fournisseur_rapproche.rs"]
mod fournisseur_rapproche;

use chrono::NaiveDate;
use fournisseur_rapproche::IBAN_CREANCIER;
use kesh_core::accounting::{PriceDisplay, PriceType, VatRounding};
use kesh_db::entities::contact::{ContactType, ContactUpdate, NewContact, Salutation};
use kesh_db::entities::product::{NewProduct, ProductUpdate};
use kesh_db::entities::{
    Acteur, CompanyInvoiceSettings, CompanyInvoiceSettingsUpdate, InvoiceUpdate, LineType,
    NewCreditNote, NewInvoice, NewInvoiceLine, NewSupplierInvoice, NewSupplierInvoiceLine,
};
use kesh_db::repositories::{
    company_invoice_settings, contacts, credit_notes, invoices, products, supplier_invoices,
};
use kesh_db::test_fixtures::{SeededCompany, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::MySqlPool;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// Code TVA minimal de la société ; rend son identifiant.
async fn code_tva(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, ?, 'Libellé', 'sale', 'normal', TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Les détails JSON de la dernière entrée d'audit d'une action pour une entité.
async fn audit(pool: &MySqlPool, action: &str, entity_id: i64) -> serde_json::Value {
    sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = ? AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .bind(entity_id)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|e| panic!("audit {action} : {e}"))
}

/// Le nombre d'entrées d'audit d'une action pour une entité.
async fn audits(pool: &MySqlPool, action: &str, entity_id: i64) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = ? AND entity_id = ?")
        .bind(action)
        .bind(entity_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn new_contact(seeded: &SeededCompany, nom: &str, vat_number: Option<&str>) -> NewContact {
    NewContact {
        company_id: seeded.company_id,
        contact_type: ContactType::Entreprise,
        name: nom.into(),
        first_name: None,
        last_name: None,
        is_client: true,
        is_supplier: false,
        address: Some("Rue 1\n1000 Lausanne".into()),
        address_street: None,
        address_building: None,
        address_postal_code: None,
        address_city: None,
        address_country: None,
        email: None,
        phone: None,
        ide_number: None,
        vat_number: vat_number.map(str::to_string),
        client_number: None,
        default_payment_terms: Some("30".into()),
        default_payment_terms_days: None,
        language: None,
        salutation: Salutation::Neutre,
    }
}

fn ligne(prix: Decimal, code: Option<i64>, price_type: PriceType) -> NewInvoiceLine {
    NewInvoiceLine {
        description: "Conseil".into(),
        quantity: dec!(1),
        unit_price: prix,
        vat_rate: dec!(8.10),
        revenue_account_id: None,
        line_type: LineType::Priced,
        vat_code_id: code,
        price_type,
    }
}

fn commentaire() -> NewInvoiceLine {
    NewInvoiceLine {
        description: "Merci".into(),
        quantity: Decimal::ZERO,
        unit_price: Decimal::ZERO,
        vat_rate: Decimal::ZERO,
        revenue_account_id: None,
        line_type: LineType::Comment,
        vat_code_id: None,
        price_type: PriceType::Net,
    }
}

/// Articles : aller-retour des deux colonnes, mise à jour d'un seul champ neuf
/// (écrite, version + 1), instantanés d'audit.
#[sqlx::test(migrations = "./test-schema")]
async fn articles_aller_retour(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let code = code_tva(&pool, s.company_id, "V81").await;
    let p = products::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        NewProduct {
            company_id: s.company_id,
            name: "Conseil".into(),
            description: None,
            unit_price: dec!(150),
            vat_rate: dec!(8.10),
            default_revenue_account_id: None,
            product_type: "other".into(),
            vat_code_id: Some(code),
            price_type: PriceType::Gross,
        },
        d(2026, 12, 24),
    )
    .await
    .unwrap();
    assert_eq!(p.vat_code_id, Some(code));
    assert_eq!(p.price_type, PriceType::Gross);
    let relu = products::find_by_id(&pool, s.company_id, p.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (relu.vat_code_id, relu.price_type),
        (Some(code), PriceType::Gross)
    );
    let cree = audit(&pool, "product.created", p.id).await;
    assert_eq!(cree["vatCodeId"], code);
    assert_eq!(cree["priceType"], "gross");

    let maj = |vat_code_id: Option<i64>, price_type: PriceType| ProductUpdate {
        name: p.name.clone(),
        description: p.description.clone(),
        unit_price: p.unit_price,
        vat_rate: p.vat_rate,
        product_type: None,
        default_revenue_account_id: p.default_revenue_account_id,
        vat_code_id,
        price_type,
    };
    // Seul le type change : écrit, version + 1.
    let apres = products::update(
        &pool,
        s.company_id,
        p.id,
        p.version,
        Acteur::utilisateur(s.admin_user_id),
        maj(Some(code), PriceType::Net),
        d(2026, 12, 24),
        true,
    )
    .await
    .unwrap();
    assert_eq!(apres.version, p.version + 1);
    assert_eq!(apres.price_type, PriceType::Net);
    // Seul le code change : écrit, version + 1.
    let apres2 = products::update(
        &pool,
        s.company_id,
        p.id,
        apres.version,
        Acteur::utilisateur(s.admin_user_id),
        maj(None, PriceType::Net),
        d(2026, 12, 24),
        true,
    )
    .await
    .unwrap();
    assert_eq!(apres2.version, apres.version + 1);
    assert_eq!(apres2.vat_code_id, None);
    let details = audit(&pool, "product.updated", p.id).await;
    assert_eq!(details["before"]["vatCodeId"], code);
    assert!(details["after"]["vatCodeId"].is_null());
    assert_eq!(details["after"]["priceType"], "net");
}

/// Contacts : aller-retour de `vat_number`, mise à jour du seul numéro
/// (écrite, version + 1), instantanés d'audit.
#[sqlx::test(migrations = "./test-schema")]
async fn contacts_aller_retour(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let c = contacts::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        new_contact(&s, "Client UE", Some("DE123456789")),
    )
    .await
    .unwrap();
    assert_eq!(c.vat_number.as_deref(), Some("DE123456789"));
    let relu = contacts::find_by_id(&pool, c.id).await.unwrap().unwrap();
    assert_eq!(relu.vat_number.as_deref(), Some("DE123456789"));
    assert_eq!(
        audit(&pool, "contact.created", c.id).await["vatNumber"],
        "DE123456789"
    );

    let n = new_contact(&s, "Client UE", None);
    let maj = ContactUpdate {
        contact_type: n.contact_type,
        name: c.name.clone(),
        first_name: c.first_name.clone(),
        last_name: c.last_name.clone(),
        is_client: c.is_client,
        is_supplier: c.is_supplier,
        address: c.address.clone(),
        address_street: c.address_street.clone(),
        address_building: c.address_building.clone(),
        address_postal_code: c.address_postal_code.clone(),
        address_city: c.address_city.clone(),
        address_country: c.address_country.clone(),
        email: c.email.clone(),
        phone: c.phone.clone(),
        ide_number: c.ide_number.clone(),
        vat_number: Some("FR12345678901".into()),
        client_number: c.client_number.clone(),
        default_payment_terms: c.default_payment_terms.clone(),
        default_payment_terms_days: c.default_payment_terms_days,
        language: c.language,
        salutation: c.salutation,
    };
    let apres = contacts::update(
        &pool,
        c.id,
        c.version,
        Acteur::utilisateur(s.admin_user_id),
        maj,
    )
    .await
    .unwrap();
    assert_eq!(apres.version, c.version + 1, "numéro seul changé : écrit");
    assert_eq!(apres.vat_number.as_deref(), Some("FR12345678901"));
    let details = audit(&pool, "contact.updated", c.id).await;
    assert_eq!(details["before"]["vatNumber"], "DE123456789");
    assert_eq!(details["after"]["vatNumber"], "FR12345678901");
}

/// Factures, avoirs : aller-retour des colonnes de l'en-tête et des lignes ;
/// l'`UPDATE` d'un brouillon garde `vat_rounding` (M3, C-2-6) et réécrit les
/// lignes avec leur code et leur type ; `supply_country` et
/// `customer_vat_number` restent NULL à la création ; l'avoir recopie le code,
/// le type et la règle d'arrondi de la facture ; instantanés d'audit.
#[sqlx::test(migrations = "./test-schema")]
async fn factures_et_avoirs_aller_retour_et_qui_ecrit_quoi(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    // Story 85-4a (AC-7) : la validation contrôle le code en toute année ; la
    // société n'est pas inscrite, un code imposable y serait refusé
    // (`VAT_CODE_NOT_REGISTERED`) — un code hors champ, admis hors
    // assujettissement, garde l'aller-retour de 85-2.
    let code: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective) \
         VALUES (?, 'HC81', 'Libellé', 'outside', 900, TRUE) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let contact = contacts::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        new_contact(&s, "Client", None),
    )
    .await
    .unwrap()
    .id;
    let lignes = vec![
        ligne(dec!(100), Some(code), PriceType::Gross),
        commentaire(),
        ligne(dec!(50), None, PriceType::Net),
    ];
    let (inv, lines) = invoices::create(
        &pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            company_id: s.company_id,
            contact_id: contact,
            date: d(2026, 6, 15),
            due_date: None,
            payment_terms: None,
            project_id: None,
            vat_rounding: VatRounding::PerRate,
            reverse_charge: None,
            lines: lignes.clone(),
        },
    )
    .await
    .unwrap();
    assert_eq!(inv.vat_rounding, VatRounding::PerRate);
    assert_eq!(inv.supply_country, None, "posé par la validation (85-4a)");
    assert_eq!(inv.customer_vat_number, None);
    assert_eq!(
        lines
            .iter()
            .map(|l| (l.vat_code_id, l.price_type))
            .collect::<Vec<_>>(),
        vec![
            (Some(code), PriceType::Gross),
            (None, PriceType::Net),
            (None, PriceType::Net)
        ]
    );
    let (relue, relues) = invoices::find_by_id_with_lines(&pool, s.company_id, inv.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(relue.vat_rounding, VatRounding::PerRate);
    assert_eq!(relues[0].vat_code_id, Some(code));
    assert_eq!(relues[0].price_type, PriceType::Gross);
    let cree = audit(&pool, "invoice.created", inv.id).await;
    assert_eq!(cree["vatRounding"], "per_rate");
    assert!(cree["supplyCountry"].is_null());
    assert!(cree["customerVatNumber"].is_null());
    assert_eq!(cree["lines"][0]["vatCodeId"], code);
    assert_eq!(cree["lines"][0]["priceType"], "gross");

    let update = |lines: Vec<NewInvoiceLine>| InvoiceUpdate {
        contact_id: contact,
        date: inv.date,
        due_date: inv.due_date,
        payment_terms: inv.payment_terms.clone(),
        project_id: None,
        reverse_charge: None,
        lines,
    };
    // Même contenu : no-op.
    let (meme, _) = invoices::update(
        &pool,
        s.company_id,
        inv.id,
        inv.version,
        Acteur::utilisateur(s.admin_user_id),
        update(lignes.clone()),
    )
    .await
    .unwrap();
    assert_eq!(meme.version, inv.version, "contenu identique : no-op");
    // Seul le type d'une ligne change : modification ; la règle d'arrondi du
    // brouillon reste `per_rate` (aucun UPDATE ne la réécrit).
    let mut retypees = lignes.clone();
    retypees[2].price_type = PriceType::Gross;
    let (apres, apres_lignes) = invoices::update(
        &pool,
        s.company_id,
        inv.id,
        inv.version,
        Acteur::utilisateur(s.admin_user_id),
        update(retypees.clone()),
    )
    .await
    .unwrap();
    assert_eq!(apres.version, inv.version + 1, "type seul changé : écrit");
    assert_eq!(apres_lignes[2].price_type, PriceType::Gross);
    assert_eq!(
        apres.vat_rounding,
        VatRounding::PerRate,
        "un PUT de brouillon per_rate garde per_rate"
    );
    // Seul le code d'une ligne change : modification.
    let mut recodees = retypees.clone();
    recodees[2].vat_code_id = Some(code);
    let (apres2, apres2_lignes) = invoices::update(
        &pool,
        s.company_id,
        inv.id,
        apres.version,
        Acteur::utilisateur(s.admin_user_id),
        update(recodees.clone()),
    )
    .await
    .unwrap();
    assert_eq!(
        apres2.version,
        apres.version + 1,
        "code seul changé : écrit"
    );
    assert_eq!(apres2_lignes[2].vat_code_id, Some(code));
    let details = audit(&pool, "invoice.updated", inv.id).await;
    assert!(details["before"]["lines"][2]["vatCodeId"].is_null());
    assert_eq!(details["after"]["lines"][2]["vatCodeId"], code);
    assert_eq!(details["after"]["vatRounding"], "per_rate");

    // Story 85-3 (AC-5) : une ligne `gross` n'a pas de pied tant que la story 8.3
    // de l'Epic 88 n'est pas livrée — la validation la refuse sans rien écrire
    // (aucune route n'écrit encore `gross` ; le refus nommé viendra avec le champ
    // `priceType`, story 85-4a).
    let refus = invoices::validate_invoice(
        &pool,
        s.company_id,
        inv.id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap_err();
    assert!(
        format!("{refus:?}").contains("8.3"),
        "ligne TTC non servie : {refus:?}"
    );
    // Les lignes repassent hors taxe pour la suite (validation, avoir) ; la copie
    // du type `gross` sur l'avoir se testera avec la story 8.3.
    let nettes: Vec<NewInvoiceLine> = recodees
        .iter()
        .cloned()
        .map(|mut l| {
            l.price_type = PriceType::Net;
            l
        })
        .collect();
    invoices::update(
        &pool,
        s.company_id,
        inv.id,
        apres2.version,
        Acteur::utilisateur(s.admin_user_id),
        update(nettes),
    )
    .await
    .unwrap();

    // Validation puis avoir : copie d'identité.
    invoices::validate_invoice(
        &pool,
        s.company_id,
        inv.id,
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    let (validee, _) = invoices::find_by_id_with_lines(&pool, s.company_id, inv.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        validee.vat_rounding,
        VatRounding::PerRate,
        "la validation ne touche pas la règle"
    );
    let avoir = credit_notes::create_credit_note(
        &pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: inv.id,
            date: d(2026, 7, 1),
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    assert_eq!(avoir.credit_note.vat_rounding, VatRounding::PerRate);
    assert_eq!(
        avoir
            .lines
            .iter()
            .map(|l| (l.line_type, l.vat_code_id, l.price_type))
            .collect::<Vec<_>>(),
        vec![
            (LineType::Priced, Some(code), PriceType::Net),
            (LineType::Comment, None, PriceType::Net),
            (LineType::Priced, Some(code), PriceType::Net),
        ]
    );
    let relu = credit_notes::get(&pool, s.company_id, avoir.credit_note.id)
        .await
        .unwrap()
        .expect("avoir relu");
    assert_eq!(relu.0.vat_rounding, VatRounding::PerRate);
    assert_eq!(relu.1[0].vat_code_id, Some(code));
    let cn = audit(&pool, "credit_note.created", avoir.credit_note.id).await;
    assert_eq!(cn["creditNote"]["vatRounding"], "per_rate");
    assert_eq!(cn["creditNote"]["lines"][0]["vatCodeId"], code);
    assert_eq!(cn["creditNote"]["lines"][0]["priceType"], "net");
    // L'export de souveraineté lit les mêmes colonnes.
    let toutes = credit_notes::list_all_lines_by_company(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(toutes[0].vat_code_id, Some(code));
    let entetes = credit_notes::list_all_by_company(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(entetes[0].vat_rounding, VatRounding::PerRate);
    let factures = invoices::list_all_lines_by_company(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(factures[0].price_type, PriceType::Net);
}

/// Factures fournisseur : aller-retour de `prices_include_vat` et des trois
/// colonnes de ligne ; l'`UPDATE` du brouillon réécrit la convention (C-2-6) ;
/// la ligne de TVA seule (base déclarée) se pose sans contrainte assouplie ;
/// instantanés d'audit.
#[sqlx::test(migrations = "./test-schema")]
async fn factures_fournisseur_aller_retour(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let f = fournisseur_rapproche::preparer(&pool, &s).await;
    let code = sqlx::query_scalar::<_, i64>(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'I81', 'Libellé', 'purchase', 'normal', TRUE) RETURNING id",
    )
    .bind(s.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let nouvelle = |ttc: bool| NewSupplierInvoice {
        company_id: s.company_id,
        contact_id: f.supplier_id,
        supplier_invoice_number: Some("R-85".into()),
        invoice_date: d(2026, 6, 15),
        due_date: None,
        creditor_iban: Some(IBAN_CREANCIER.into()),
        creditor_qr_iban: None,
        payment_reference: None,
        expected_payment_amount: None,
        project_id: None,
        prices_include_vat: ttc,
        lines: vec![
            NewSupplierInvoiceLine {
                description: "Fournitures".into(),
                quantity: dec!(1),
                unit_price: dec!(100),
                vat_rate: dec!(8.10),
                expense_account_id: s.accounts["4000"],
                vat_code_id: Some(code),
                vat_amount: Some(dec!(8.10)),
                declared_base_amount: None,
            },
            // Ligne de TVA seule (C-2-4) : quantité 1, prix = total = TVA,
            // taux 0, base déclarée — sans `vatAmount` depuis la Story 85-7a
            // (AC-5 : la ligne *est* la TVA ; une TVA saisie > 0 y est refusée).
            NewSupplierInvoiceLine {
                description: "TVA d'importation".into(),
                quantity: dec!(1),
                unit_price: dec!(40.50),
                vat_rate: dec!(0),
                expense_account_id: s.accounts["4000"],
                vat_code_id: Some(code),
                vat_amount: None,
                declared_base_amount: Some(dec!(500)),
            },
        ],
    };
    let cree = supplier_invoices::create_draft(
        &pool,
        nouvelle(true),
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    assert!(cree.invoice.prices_include_vat);
    assert_eq!(cree.lines[0].vat_code_id, Some(code));
    assert_eq!(cree.lines[0].vat_amount, Some(dec!(8.1)));
    assert_eq!(cree.lines[0].declared_base_amount, None);
    assert_eq!(cree.lines[1].declared_base_amount, Some(dec!(500)));
    let (relu, relues) = supplier_invoices::get(&pool, s.company_id, cree.invoice.id)
        .await
        .unwrap()
        .expect("facture relue");
    assert!(relu.prices_include_vat);
    assert_eq!(relues[1].vat_amount, None);
    assert_eq!(relues[1].line_total, dec!(40.5));
    let details = audit(&pool, "supplier_invoice.created", cree.invoice.id).await;
    assert_eq!(details["supplierInvoice"]["pricesIncludeVat"], true);
    assert_eq!(details["supplierInvoice"]["lines"][0]["vatCodeId"], code);
    assert_eq!(
        details["supplierInvoice"]["lines"][1]["declaredBaseAmount"],
        "500.0000"
    );

    // Le brouillon se modifie : la convention est réécrite.
    let apres = supplier_invoices::update_draft(
        &pool,
        s.company_id,
        cree.invoice.id,
        cree.invoice.version,
        nouvelle(false),
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .unwrap();
    assert!(
        !apres.invoice.prices_include_vat,
        "modifiable sur le brouillon"
    );
    assert_eq!(apres.lines[1].declared_base_amount, Some(dec!(500)));
    let details = audit(&pool, "supplier_invoice.updated", cree.invoice.id).await;
    assert_eq!(details["before"]["pricesIncludeVat"], true);
    assert_eq!(details["after"]["pricesIncludeVat"], false);
    // L'export de souveraineté lit les mêmes colonnes.
    let tetes = supplier_invoices::list_all_by_company(&pool, s.company_id)
        .await
        .unwrap();
    assert!(!tetes[0].prices_include_vat);
    let toutes = supplier_invoices::list_all_lines_by_company(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(toutes[1].declared_base_amount, Some(dec!(500)));
}

/// Le corps d'un `PUT` des réglages qui renvoie l'état tel qu'il est.
fn tel_quel(c: &CompanyInvoiceSettings) -> CompanyInvoiceSettingsUpdate {
    CompanyInvoiceSettingsUpdate {
        invoice_number_format: c.invoice_number_format.clone(),
        difference_rounding_threshold: c.difference_rounding_threshold,
        default_receivable_account_id: c.default_receivable_account_id,
        default_revenue_account_id: c.default_revenue_account_id,
        default_vat_payable_account_id: c.default_vat_payable_account_id,
        default_vat_recoverable_account_id: c.default_vat_recoverable_account_id,
        default_vat_decompte_account_id: c.default_vat_decompte_account_id,
        default_sales_journal: c.default_sales_journal,
        journal_entry_description_template: c.journal_entry_description_template.clone(),
        credit_note_number_format: c.credit_note_number_format.clone(),
        supplier_internal_number_format: c.supplier_internal_number_format.clone(),
        default_payable_account_id: c.default_payable_account_id,
        default_rounding_account_id: c.default_rounding_account_id,
        round_to_5_centimes: c.round_to_5_centimes,
        minimum_invoice_amount: c.minimum_invoice_amount,
        default_discount_account_id: c.default_discount_account_id,
        default_bank_fees_account_id: c.default_bank_fees_account_id,
        default_bad_debt_account_id: c.default_bad_debt_account_id,
        group_settlement_max_difference: c.group_settlement_max_difference,
        default_product_price_type: c.default_product_price_type,
        price_display: c.price_display,
    }
}

/// Réglages : un `PUT` identique est un no-op ; un `PUT` qui ne change que
/// `default_product_price_type`, puis que `price_display`, écrit, incrémente la
/// version et laisse une entrée d'audit (M5, `is_no_op_change`).
#[sqlx::test(migrations = "./test-schema")]
async fn reglages_put_d_un_seul_champ_neuf(pool: MySqlPool) {
    let s = seed_accounting_company(&pool).await.unwrap();
    let avant = company_invoice_settings::get_or_create_default(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(avant.default_product_price_type, PriceType::Net);
    assert_eq!(avant.price_display, PriceDisplay::Net);
    let audits_avant = audits(&pool, "company_invoice_settings.updated", s.company_id).await;

    let meme = company_invoice_settings::update(
        &pool,
        s.company_id,
        avant.version,
        s.admin_user_id,
        tel_quel(&avant),
    )
    .await
    .unwrap();
    assert_eq!(meme.version, avant.version, "identique : no-op");

    let mut seul_type = tel_quel(&avant);
    seul_type.default_product_price_type = PriceType::Gross;
    let apres = company_invoice_settings::update(
        &pool,
        s.company_id,
        avant.version,
        s.admin_user_id,
        seul_type,
    )
    .await
    .unwrap();
    assert_eq!(apres.version, avant.version + 1, "type seul : écrit");
    assert_eq!(apres.default_product_price_type, PriceType::Gross);
    assert_eq!(
        audits(&pool, "company_invoice_settings.updated", s.company_id).await,
        audits_avant + 1
    );
    let details = audit(&pool, "company_invoice_settings.updated", s.company_id).await;
    assert_eq!(details["before"]["defaultProductPriceType"], "net");
    assert_eq!(details["after"]["defaultProductPriceType"], "gross");

    let mut seul_affichage = tel_quel(&apres);
    seul_affichage.price_display = PriceDisplay::Gross;
    let apres2 = company_invoice_settings::update(
        &pool,
        s.company_id,
        apres.version,
        s.admin_user_id,
        seul_affichage,
    )
    .await
    .unwrap();
    assert_eq!(apres2.version, apres.version + 1, "affichage seul : écrit");
    assert_eq!(apres2.price_display, PriceDisplay::Gross);
    let details = audit(&pool, "company_invoice_settings.updated", s.company_id).await;
    assert_eq!(details["before"]["priceDisplay"], "net");
    assert_eq!(details["after"]["priceDisplay"], "gross");
    let relu = company_invoice_settings::get_or_create_default(&pool, s.company_id)
        .await
        .unwrap();
    assert_eq!(
        (relu.default_product_price_type, relu.price_display),
        (PriceType::Gross, PriceDisplay::Gross)
    );
}
