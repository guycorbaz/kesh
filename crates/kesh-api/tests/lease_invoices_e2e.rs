//! Story 80-5a (#223) — `POST /api/v1/leases/invoices/prepare`, à travers la
//! frontière HTTP : chaque rang de l'ordre des contrôles (AC-10), les trois listes de
//! la réponse, le brouillon écrit, les avertissements, les champs verrouillés, les
//! droits, l'isolation par société et la relance.
//!
//! Story 80-5a-bis, à la fin du fichier : l'état du mois (`GET /api/v1/leases/invoices`)
//! et la validation en lot (`POST /api/v1/leases/invoices/validate`).
//!
//! L'horloge est arrêtée au 24 décembre 2026 : le dernier mois admis est janvier 2027.

mod common;

use chrono::NaiveDate;
use common::tva::{Ctx, code_erreur, d, envoyer, get, inscrire, instant, setup_a};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_core::leases::ChargesRegime;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::bank_account::NewBankAccount;
use kesh_db::entities::lease::{LeaseFields, LeaseWithAmounts, NewLease, NewLeaseAmount};
use kesh_db::repositories::{bank_accounts, leases};
use reqwest::Method;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const PREPARER: &str = "/api/v1/leases/invoices/prepare";
const VALIDER: &str = "/api/v1/leases/invoices/validate";

/// Le montage : une société, son serveur au 24 décembre 2026, un immeuble, le compte
/// des loyers et un locataire à l'adresse complète.
struct M {
    c: Ctx,
    contact: i64,
    loyers: i64,
    immeuble: i64,
}

async fn inserer(pool: &MySqlPool, sql: &str) -> i64 {
    sqlx::query(sql)
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("{sql} : {e}"))
        .last_insert_id() as i64
}

async fn sql(pool: &MySqlPool, sql: &str) {
    inserer(pool, sql).await;
}

async fn locataire(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    inserer(
        pool,
        &format!(
            "INSERT INTO contacts (company_id, contact_type, name, is_client, address_street, \
             address_building, address_postal_code, address_city, address_country) \
             VALUES ({company_id}, 'Personne', '{nom}', TRUE, 'Marktgasse', '28', '9400', \
             'Rorschach', 'CH')"
        ),
    )
    .await
}

async fn monter(pool: &MySqlPool) -> M {
    let c = setup_a(pool, Some(instant("2026-12-24T10:00:00Z"))).await;
    let id = c.seeded.company_id;
    let contact = locataire(pool, id, "Jean Exemple").await;
    let loyers = inserer(
        pool,
        &format!(
            "INSERT INTO accounts (company_id, number, name, account_type) \
             VALUES ({id}, '3400', 'Loyers', 'Revenue')"
        ),
    )
    .await;
    let immeuble = inserer(
        pool,
        &format!("INSERT INTO buildings (company_id, name) VALUES ({id}, 'Lac 4')"),
    )
    .await;
    M {
        c,
        contact,
        loyers,
        immeuble,
    }
}

/// Un bail mensuel aux charges comprises, 1500 francs, dès le `debut`.
fn champs(m: &M, debut: NaiveDate) -> LeaseFields {
    LeaseFields {
        start_date: debut,
        fixed_term: false,
        end_date: None,
        due_terms: None,
        notice_months: None,
        termination_terms: None,
        reference_rate: None,
        cpi_at_signature: None,
        last_adjustment_date: None,
        deposit_held: false,
        deposit_amount: None,
        deposit_bank: None,
        deposit_date: None,
        remark: None,
        billing_months: 1,
        billing_anchor_month: 1,
        standing_order: false,
        rent_account_id: m.loyers,
        vat_code_id: None,
        amounts: vec![NewLeaseAmount {
            valid_from: debut,
            rent_amount: dec!(1500.00),
            charges_regime: ChargesRegime::Included,
            charges_amount: None,
        }],
    }
}

/// Crée un bail au locataire `contact`, sur un objet neuf au nom `objet`.
async fn bail_de(m: &M, contact: i64, objet: &str, fields: LeaseFields) -> LeaseWithAmounts {
    let unit_id = inserer(
        &m.c.pool,
        &format!(
            "INSERT INTO building_units (building_id, label) VALUES ({}, '{objet}')",
            m.immeuble
        ),
    )
    .await;
    let new = NewLease {
        company_id: m.c.seeded.company_id,
        contact_id: contact,
        unit_id,
        fields,
    };
    leases::create(
        &m.c.pool,
        Acteur::utilisateur(m.c.seeded.admin_user_id),
        new,
    )
    .await
    .unwrap()
}

async fn bail(m: &M, objet: &str, fields: LeaseFields) -> i64 {
    bail_de(m, m.contact, objet, fields).await.lease.id
}

/// Le bail ordinaire des tests : mensuel, dès le 1er janvier 2026.
async fn bail_mensuel(m: &M) -> i64 {
    bail(m, "Appartement 1", champs(m, d(2026, 1, 1))).await
}

async fn preparer(m: &M, mois: &str) -> Value {
    let (st, b) = envoyer(&m.c, Method::POST, PREPARER, json!({ "month": mois })).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// Le seul brouillon créé, sans refus.
fn accepte(b: &Value) -> &Value {
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(b["accepted"].as_array().unwrap().len(), 1, "{b}");
    &b["accepted"][0]
}

/// Le seul refus, sans brouillon : son code et ses détails.
fn refuse<'a>(b: &'a Value, bail: i64, code: &str) -> &'a Value {
    assert_eq!(b["accepted"], json!([]), "{b}");
    assert_eq!(b["failed"].as_array().unwrap().len(), 1, "{b}");
    let f = &b["failed"][0];
    assert_eq!(
        (&f["leaseId"], &f["errorCode"]),
        (&json!(bail), &json!(code)),
        "{b}"
    );
    f
}

async fn nombre_de_factures(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM invoices")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn facture(m: &M, id: &Value) -> Value {
    let (st, b) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// L'inscription dès 2020 et le réglage de `annee`, dans la méthode donnée.
async fn inscrite(m: &M, annee: i32, methode: VatMethod) {
    inscrire(
        &m.c.pool,
        m.c.seeded.company_id,
        d(2020, 1, 1),
        &[(
            annee,
            methode,
            if methode == VatMethod::Effective {
                VatPeriodicity::Quarterly
            } else {
                VatPeriodicity::HalfYearly
            },
            VatConsideration::Agreed,
        )],
    )
    .await;
}

/// Un code de vente au taux normal, au chiffre donné.
async fn code_de_vente(m: &M, chiffre: Option<i16>) -> i64 {
    common::tva::code(
        &m.c.pool,
        m.c.seeded.company_id,
        ("LOYER", "CH"),
        "sale",
        chiffre,
        Some("normal"),
    )
    .await
}

async fn bail_code(m: &M, code: i64, mois: i8) -> i64 {
    let mut f = champs(m, d(2026, 1, 1));
    f.vat_code_id = Some(code);
    f.billing_months = mois;
    bail(m, "Local", f).await
}

// ---------------------------------------------------------------------------
// Le brouillon et la réponse
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_d_un_mois(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut f = champs(&m, d(2026, 1, 1));
    f.standing_order = true;
    let id = bail(&m, "Appartement 1", f).await;
    let b = preparer(&m, "2027-01").await;
    let a = accepte(&b);
    let facture_id = a["invoiceId"].clone();
    assert_eq!(
        b,
        json!({
            "month": "2027-01",
            "accepted": [{
                "leaseId": id, "invoiceId": facture_id,
                "periodStart": "2027-01-01", "periodEnd": "2027-01-31",
                "totalNet": "1500.0000", "standingOrder": true, "warnings": [],
            }],
            "failed": [], "notDue": [],
        })
    );
    let f = facture(&m, &facture_id).await;
    for (cle, attendu) in [
        ("contactId", json!(m.contact)),
        ("status", json!("draft")),
        ("date", json!("2027-01-01")),
        ("dueDate", json!("2027-01-01")),
        ("paymentTerms", Value::Null),
        ("projectId", Value::Null),
        ("reverseCharge", Value::Null),
        ("vatRounding", json!("per_rate")),
        ("leaseId", json!(id)),
        ("leaseKind", json!("rent")),
        ("leasePeriodStart", json!("2027-01-01")),
        ("leasePeriodEnd", json!("2027-01-31")),
    ] {
        assert_eq!(f[cle], attendu, "{cle}");
    }
    assert_eq!(f["lines"].as_array().unwrap().len(), 1);
    let l = &f["lines"][0];
    assert_eq!(
        l["description"],
        "Loyer du 01.01.2027 au 31.01.2027 — Lac 4, Appartement 1"
    );
    for (cle, attendu) in [
        ("revenueAccountId", json!(m.loyers)),
        ("lineType", json!("priced")),
        ("vatCodeId", Value::Null),
        ("priceType", json!("net")),
        ("leaseNature", json!("rent")),
    ] {
        assert_eq!(l[cle], attendu, "{cle}");
    }
    assert_eq!(common::tva::dec_de(&l["quantity"]), dec!(1));
    assert_eq!(common::tva::dec_de(&l["vatRate"]), Decimal::ZERO);
    let (action, _, _, details) = common::tva::derniere_trace(&pool).await;
    assert_eq!(action, "invoice.created");
    assert_eq!(details["leaseId"], json!(id));
}

/// Le trimestre civil : rien en février ni en mars, trois lignes en janvier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trimestre_facture_au_mois_ou_sa_periode_commence(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut f = champs(&m, d(2026, 1, 1));
    f.billing_months = 3;
    f.amounts.push(NewLeaseAmount {
        valid_from: d(2026, 8, 1),
        rent_amount: dec!(1600.00),
        charges_regime: ChargesRegime::Included,
        charges_amount: None,
    });
    let id = bail(&m, "Appartement 1", f.clone()).await;
    // Un bail trimestriel qui finit avant sa prochaine période.
    f.end_date = Some(d(2026, 9, 15));
    let fini = bail(&m, "Appartement 2", f).await;

    let b = preparer(&m, "2026-08").await;
    assert_eq!((&b["accepted"], &b["failed"]), (&json!([]), &json!([])));
    assert_eq!(
        b["notDue"],
        json!([
            { "leaseId": id, "nextPeriodStart": "2026-10-01" },
            { "leaseId": fini, "nextPeriodStart": null },
        ])
    );
    let b = preparer(&m, "2026-07").await;
    assert_eq!(b["accepted"].as_array().unwrap().len(), 2, "{b}");
    let a = &b["accepted"][0];
    assert_eq!(
        (&a["periodStart"], &a["periodEnd"], &a["totalNet"]),
        (
            &json!("2026-07-01"),
            &json!("2026-09-30"),
            &json!("4700.0000")
        )
    );
    let f = facture(&m, &a["invoiceId"]).await;
    let mois: Vec<_> = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["description"].as_str().unwrap()[..32].to_string())
        .collect();
    assert_eq!(
        mois,
        [
            "Loyer du 01.07.2026 au 31.07.202",
            "Loyer du 01.08.2026 au 31.08.202",
            "Loyer du 01.09.2026 au 30.09.202"
        ]
    );
}

/// La désignation est dans la langue du document, sans marque d'isolation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn designation_dans_les_quatre_langues(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (langue, attendu) in [
        ("FR", "Loyer du 01.01.2027 au 31.01.2027 — Lac 4, Objet FR"),
        (
            "DE",
            "Mietzins vom 01.01.2027 bis 31.01.2027 — Lac 4, Objet DE",
        ),
        (
            "IT",
            "Pigione dal 01.01.2027 al 31.01.2027 — Lac 4, Objet IT",
        ),
        ("EN", "Rent from 01.01.2027 to 31.01.2027 — Lac 4, Objet EN"),
    ] {
        let contact = locataire(&pool, m.c.seeded.company_id, langue).await;
        sql(
            &pool,
            &format!("UPDATE contacts SET language = '{langue}' WHERE id = {contact}"),
        )
        .await;
        let objet = format!("Objet {langue}");
        let id = bail_de(&m, contact, &objet, champs(&m, d(2027, 1, 1)))
            .await
            .lease
            .id;
        let b = preparer(&m, "2027-01").await;
        assert_eq!(accepte_de(&b, id)["leaseId"], json!(id));
        let ecrit: String = sqlx::query_scalar(
            "SELECT l.description FROM invoice_lines l JOIN invoices i ON i.id = l.invoice_id \
             WHERE i.lease_id = ?",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(ecrit, attendu);
    }
}

/// Le brouillon du bail `id` dans un compte rendu qui peut porter d'autres refus.
fn accepte_de(b: &Value, id: i64) -> &Value {
    b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["leaseId"] == json!(id))
        .unwrap_or_else(|| panic!("bail {id} : {b}"))
}

// ---------------------------------------------------------------------------
// Le mois
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mois_illisible_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    for corps in [
        json!({}),
        json!({ "month": 202701 }),
        json!({ "month": "01.2027" }),
        json!({ "month": "2027-13" }),
    ] {
        let (st, b) = envoyer(&m.c, Method::POST, PREPARER, corps.clone()).await;
        assert_eq!((st, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{corps}");
    }
}

/// M8 — le mois suivant est admis, celui d'après non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn mois_apres_le_suivant_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    for mois in ["2027-02", "0999-12"] {
        let (st, b) = envoyer(&m.c, Method::POST, PREPARER, json!({ "month": mois })).await;
        assert_eq!((st, code_erreur(&b)), (400, "LEASE_MONTH_NOT_ALLOWED"));
        assert_eq!(
            b["error"]["details"],
            json!({ "month": mois, "lastMonth": "2027-01" })
        );
        let message = b["error"]["message"].as_str().unwrap();
        assert!(message.ends_with("admis est 01.2027."), "{message}");
    }
    assert_eq!(nombre_de_factures(&pool).await, 0);
    accepte(&preparer(&m, "2027-01").await);
}

// ---------------------------------------------------------------------------
// Les rangs de l'ordre des contrôles
// ---------------------------------------------------------------------------

/// Rang 1 — relancer un mois ne refait rien et nomme la facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn relance_ne_double_rien(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let premiere = preparer(&m, "2026-12").await;
    let facture_id = accepte(&premiere)["invoiceId"].clone();
    let b = preparer(&m, "2026-12").await;
    let f = refuse(&b, id, "LEASE_PERIOD_ALREADY_INVOICED");
    assert_eq!(f["message"], Value::Null);
    assert_eq!(
        f["details"],
        json!({ "invoiceId": facture_id, "status": "draft", "invoiceNumber": null })
    );
    assert_eq!(nombre_de_factures(&pool).await, 1);
    // Un bail ajouté depuis est complété par la relance.
    let neuf = bail(&m, "Appartement 2", champs(&m, d(2026, 12, 1))).await;
    let b = preparer(&m, "2026-12").await;
    assert_eq!(accepte_de(&b, neuf)["leaseId"], json!(neuf));
    assert_eq!(b["failed"].as_array().unwrap().len(), 1);
}

/// Rang 2 — décembre facturé, puis une période de novembre à janvier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn periode_qui_en_touche_une_autre_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let b = preparer(&m, "2026-12").await;
    let facture_id = accepte(&b)["invoiceId"].clone();
    sql(
        &pool,
        &format!("UPDATE leases SET billing_months = 3, billing_anchor_month = 11 WHERE id = {id}"),
    )
    .await;
    let b = preparer(&m, "2026-11").await;
    assert_eq!(
        refuse(&b, id, "LEASE_PERIOD_OVERLAP")["details"],
        json!({ "invoiceId": facture_id, "periodStart": "2026-12-01", "periodEnd": "2026-12-31" })
    );
}

/// Rang 3, M7 — et le refus porte le message du serveur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn locataire_archive_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    sql(
        &pool,
        &format!(
            "UPDATE contacts SET active = FALSE WHERE id = {}",
            m.contact
        ),
    )
    .await;
    let b = preparer(&m, "2027-01").await;
    let f = refuse(&b, id, "LEASE_TENANT_ARCHIVED");
    assert!(f["message"].as_str().unwrap().contains("contact archivé"));
}

/// Rang 4 — un forfait, que l'API refuse encore, posé en base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regime_non_servi_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    sql(
        &pool,
        "UPDATE lease_amounts SET charges_regime = 'flat', charges_amount = 100",
    )
    .await;
    let b = preparer(&m, "2027-01").await;
    let f = refuse(&b, id, "LEASE_CHARGES_REGIME_NOT_AVAILABLE");
    assert_eq!(f["details"]["regime"], "flat");
}

/// Rang 5, M10 — l'année non réglée refuse tout bail, même sans code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn annee_non_reglee_sans_code_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let id = bail_mensuel(&m).await;
    let b = preparer(&m, "2027-01").await;
    let f = refuse(&b, id, "LEASE_VAT_YEAR_NOT_SET");
    assert_eq!(f["details"], json!({ "year": 2027 }));
    assert_eq!(f["message"], Value::Null);
    accepte(&preparer(&m, "2026-12").await);
}

/// Rang 6, M11 — le trimestre d'un bail codé ; réduit à un mois par sa fin, il passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trimestre_avec_code_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let code = code_de_vente(&m, None).await;
    let id = bail_code(&m, code, 3).await;
    let b = preparer(&m, "2026-10").await;
    let f = refuse(&b, id, "LEASE_VAT_MULTI_MONTH_UNSUPPORTED");
    assert_eq!(f["details"], json!({ "vatCodeId": code, "months": 3 }));
    sql(
        &pool,
        &format!("UPDATE leases SET end_date = '2026-10-31' WHERE id = {id}"),
    )
    .await;
    let b = preparer(&m, "2026-10").await;
    let f = facture(&m, &accepte(&b)["invoiceId"]).await;
    assert_eq!(f["lines"][0]["vatCodeId"], json!(code));
    assert_eq!(common::tva::dec_de(&f["lines"][0]["vatRate"]), dec!(8.1));
}

/// Rang 8, M9 — l'option (chiffre 205) en taux de la dette fiscale nette.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn option_en_tdfn_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::NetTaxRate).await;
    let code = code_de_vente(&m, Some(205)).await;
    let id = bail_code(&m, code, 1).await;
    let b = preparer(&m, "2026-12").await;
    let f = refuse(&b, id, "VAT_CODE_NOT_VALID_FOR_METHOD");
    assert_eq!(f["details"]["vatCodeId"], json!(code));
    assert_eq!(f["details"]["reason"], "option_not_allowed");
    assert!(f["message"].as_str().unwrap().contains("méthode"));
}

/// Rang 8 — un code désactivé depuis, et un code imposable sans inscription.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_inutilisable_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let code = code_de_vente(&m, None).await;
    let id = bail_code(&m, code, 1).await;
    let b = preparer(&m, "2026-12").await;
    let f = refuse(&b, id, "VAT_CODE_NOT_REGISTERED");
    assert_eq!(f["details"]["reason"], "not_registered");
    sql(
        &pool,
        &format!("UPDATE vat_codes SET active = FALSE WHERE id = {code}"),
    )
    .await;
    let b = preparer(&m, "2026-12").await;
    let f = refuse(&b, id, "VAT_CODE_INACTIVE");
    assert_eq!(f["details"]["vatCodeId"], json!(code));
}

/// Rang 9 — aucun taux de la catégorie à la date de la facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn categorie_sans_taux_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let code = code_de_vente(&m, None).await;
    let id = bail_code(&m, code, 1).await;
    sql(
        &pool,
        "UPDATE vat_rates SET valid_to = '2026-12-01' WHERE category = 'normal'",
    )
    .await;
    let b = preparer(&m, "2026-12").await;
    let f = refuse(&b, id, "VAT_RATE_MISSING_AT_DATE");
    assert_eq!(
        f["details"],
        json!({ "vatCodeId": code, "category": "normal" })
    );
    accepte(&preparer(&m, "2026-11").await);
}

/// Rang 10 — la pré-passe des lignes codées : un compte de TVA pour compte du loyer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_sur_un_compte_de_tva_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let code = code_de_vente(&m, None).await;
    let id = bail_code(&m, code, 1).await;
    sql(
        &pool,
        &format!(
            "UPDATE leases SET rent_account_id = {} WHERE id = {id}",
            m.c.tva_due
        ),
    )
    .await;
    let b = preparer(&m, "2026-12").await;
    refuse(&b, id, "VAT_BASE_LINE_ON_VAT_ACCOUNT");
}

/// Rang 10 — un bail sans code suppose un taux de 0 % actif à la date.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn taux_zero_inactif_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    sql(&pool, "UPDATE vat_rates SET active = FALSE WHERE rate = 0").await;
    let b = preparer(&m, "2026-12").await;
    refuse(&b, id, "VAT_RATE_NOT_VALID_AT_DATE");
}

/// Le compte du loyer, archivé depuis : le bail est écarté, le compte nommé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_du_loyer_archive_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    sql(
        &pool,
        &format!("UPDATE accounts SET active = FALSE WHERE id = {}", m.loyers),
    )
    .await;
    let b = preparer(&m, "2026-12").await;
    let f = refuse(&b, id, "INVOICE_LINE_REVENUE_ACCOUNT_INVALID");
    assert_eq!(
        f["details"]["rejected"],
        json!([{
            "lineNumber": 1, "accountId": m.loyers, "accountNumber": "3400",
            "reason": "INACTIVE",
        }])
    );
    assert!(f["message"].as_str().unwrap().contains("3400"), "{f}");
    assert_eq!(nombre_de_factures(&pool).await, 0);
}

/// Rang 11 — une panne propre à un bail n'écarte que lui, sans rien d'interne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn panne_d_un_bail_n_arrete_pas_le_lot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let malade = bail_mensuel(&m).await;
    let sain = bail(&m, "Appartement 2", champs(&m, d(2026, 1, 1))).await;
    common::panne_de_base::poser(&pool, "INSERT", "invoices", "lease_id", &malade.to_string())
        .await;
    let b = preparer(&m, "2026-12").await;
    common::panne_de_base::retirer(&pool).await;
    assert!(
        !b.to_string().contains(common::panne_de_base::TEMOIN),
        "{b}"
    );
    assert_eq!(accepte_de(&b, sain)["leaseId"], json!(sain));
    assert_eq!(
        b["failed"],
        json!([{
            "leaseId": malade, "errorCode": "DATABASE_ERROR", "message": null,
            "details": { "message": common::panne_de_base::MESSAGE_FIXE },
        }])
    );
    accepte_de(&preparer(&m, "2026-12").await, malade);
}

// ---------------------------------------------------------------------------
// Les baux pris
// ---------------------------------------------------------------------------

/// M14 — un bail archivé n'est dans aucune des trois listes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_archive_absent_du_lot(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    let mut f = champs(&m, d(2026, 1, 1));
    f.billing_months = 3;
    f.billing_anchor_month = 2;
    bail(&m, "Appartement 2", f).await;
    sql(&pool, "UPDATE leases SET active = FALSE").await;
    let b = preparer(&m, "2026-12").await;
    assert_eq!(
        b,
        json!({ "month": "2026-12", "accepted": [], "failed": [], "notDue": [] })
    );
}

/// M21 — l'objet archivé seul, puis l'immeuble seul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn objet_archive_bail_encore_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    sql(&pool, "UPDATE building_units SET active = FALSE").await;
    accepte(&preparer(&m, "2026-12").await);
    sql(&pool, "UPDATE building_units SET active = TRUE").await;
    sql(&pool, "UPDATE buildings SET active = FALSE").await;
    accepte(&preparer(&m, "2027-01").await);
}

/// Le jeton d'un comptable d'une autre société.
async fn autre_societe(pool: &MySqlPool) -> String {
    let autre = inserer(
        pool,
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR')",
    )
    .await;
    let comptable = inserer(
        pool,
        &format!(
            "INSERT INTO users (username, password_hash, role, active, company_id) \
             VALUES ('autre', '{}', 'Comptable', TRUE, {autre})",
            kesh_db::test_fixtures::ADMIN_PASSWORD_HASH
        ),
    )
    .await;
    common::tva::forge_jwt(comptable, "Comptable", autre)
}

/// M13 — les baux d'une autre société n'apparaissent dans aucune liste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn prepare_ne_voit_pas_l_autre_societe(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    let mut c = m.c;
    c.admin = autre_societe(&pool).await;
    for mois in ["2026-12", "2027-01"] {
        let (st, b) = envoyer(&c, Method::POST, PREPARER, json!({ "month": mois })).await;
        assert_eq!(st, 200, "{b}");
        assert_eq!(
            b,
            json!({ "month": mois, "accepted": [], "failed": [], "notDue": [] })
        );
    }
}

// ---------------------------------------------------------------------------
// Les avertissements
// ---------------------------------------------------------------------------

/// L'adresse manquante avertit ; complétée ensuite, elle s'imprime sans relancer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn adresse_corrigee_apres_la_preparation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let banque = NewBankAccount {
        company_id: m.c.seeded.company_id,
        bank_name: "Banque Exemple".into(),
        iban: "CH9300762011623852957".into(),
        qr_iban: Some("CH4431999123000889012".into()),
        is_primary: true,
    };
    bank_accounts::upsert_primary(&pool, banque).await.unwrap();
    bail_mensuel(&m).await;
    sql(
        &pool,
        &format!(
            "UPDATE contacts SET address_city = '' WHERE id = {}",
            m.contact
        ),
    )
    .await;
    let b = preparer(&m, "2026-12").await;
    let a = accepte(&b);
    assert_eq!(
        a["warnings"],
        json!([{
            "code": "LEASE_TENANT_ADDRESS_INCOMPLETE",
            "details": { "contactId": m.contact },
        }])
    );
    let id = a["invoiceId"].clone();
    let valider = format!("/api/v1/invoices/{id}/validate");
    let (st, b) = envoyer(&m.c, Method::POST, &valider, json!({})).await;
    assert_eq!(st, 200, "{b}");
    let pdf = || async {
        let r =
            m.c.client
                .get(format!("{}/api/v1/invoices/{id}/pdf", m.c.base_url))
                .bearer_auth(&m.c.admin)
                .send()
                .await
                .unwrap();
        (r.status().as_u16(), r.bytes().await.unwrap())
    };
    let (st, octets) = pdf().await;
    let corps = String::from_utf8_lossy(&octets).to_string();
    assert_eq!(st, 400, "{corps}");
    assert!(corps.contains("INVOICE_NOT_PDF_READY"), "{corps}");
    sql(
        &pool,
        &format!(
            "UPDATE contacts SET address_city = 'Wil' WHERE id = {}",
            m.contact
        ),
    )
    .await;
    let (st, octets) = pdf().await;
    assert_eq!(st, 200);
    let texte: String = kesh_qrbill::empreinte::textes(&octets)
        .into_iter()
        .map(|(_, _, t)| t + "\n")
        .collect();
    assert!(texte.contains("9400 Wil"), "{texte}");
}

/// Une facture faite à la main, à une ligne : `(date, échéance, contact, compte)`.
async fn facture_a_la_main(
    m: &M,
    (date, echeance): (&str, Option<&str>),
    contact: i64,
    compte: Option<i64>,
) -> i64 {
    let c = m.c.seeded.company_id;
    let echeance = echeance.map_or("NULL".into(), |e| format!("'{e}'"));
    let id = inserer(
        &m.c.pool,
        &format!(
            "INSERT INTO invoices (company_id, contact_id, date, due_date) \
             VALUES ({c}, {contact}, '{date}', {echeance})"
        ),
    )
    .await;
    ligne_a_la_main(m, id, 0, "priced", compte).await;
    id
}

async fn ligne_a_la_main(m: &M, facture: i64, position: i32, genre: &str, compte: Option<i64>) {
    let compte = compte.map_or("NULL".into(), |c| c.to_string());
    let quantite = i32::from(genre == "priced");
    sql(
        &m.c.pool,
        &format!(
            "INSERT INTO invoice_lines (invoice_id, position, description, quantity, unit_price, \
             vat_rate, line_total, revenue_account_id, line_type) \
             VALUES ({facture}, {position}, 'x', {quantite}, 0, 0, 0, {compte}, '{genre}')"
        ),
    )
    .await;
}

fn autre_facture(ids: &[i64]) -> Value {
    json!([{
        "code": "LEASE_OTHER_INVOICE_IN_PERIOD",
        "details": { "invoiceIds": ids },
    }])
}

/// D16, M17 — datée du dernier jour, sans échéance ; et ses trois négatifs.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_a_la_main_dans_la_periode_avertit(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    let voisin = locataire(&pool, m.c.seeded.company_id, "Voisin").await;
    let ventes = m.c.seeded.accounts["3000"];
    let loyers = Some(m.loyers);
    // Négatifs : autre compte, autre contact, hors de la période des deux côtés.
    facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(ventes)).await;
    facture_a_la_main(&m, ("2026-12-10", None), voisin, loyers).await;
    facture_a_la_main(&m, ("2026-11-30", Some("2026-11-30")), m.contact, loyers).await;
    facture_a_la_main(&m, ("2027-01-01", Some("2027-01-01")), m.contact, loyers).await;
    let annulee = facture_a_la_main(&m, ("2026-12-10", None), m.contact, loyers).await;
    sql(
        &pool,
        &format!("UPDATE invoices SET status = 'cancelled' WHERE id = {annulee}"),
    )
    .await;
    let reconnue = facture_a_la_main(&m, ("2026-12-31", None), m.contact, loyers).await;
    let b = preparer(&m, "2026-12").await;
    assert_eq!(accepte(&b)["warnings"], autre_facture(&[reconnue]));
}

/// M23 — facturée en novembre, payable le 1er décembre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn echeance_dans_la_periode_avertit(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    let id = facture_a_la_main(
        &m,
        ("2026-11-20", Some("2026-12-01")),
        m.contact,
        Some(m.loyers),
    )
    .await;
    let b = preparer(&m, "2026-12").await;
    assert_eq!(accepte(&b)["warnings"], autre_facture(&[id]));
}

async fn compte_par_defaut(m: &M, compte: Option<i64>) {
    let compte = compte.map_or("NULL".into(), |c| c.to_string());
    sql(
        &m.c.pool,
        &format!("UPDATE company_invoice_settings SET default_revenue_account_id = {compte}"),
    )
    .await;
}

/// M22 — une ligne sans compte suit le compte de produit par défaut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_sans_compte_suit_le_defaut(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    let mut ids = Vec::new();
    for date in ["2026-10-05", "2026-11-05", "2026-12-05"] {
        ids.push(facture_a_la_main(&m, (date, None), m.contact, None).await);
    }
    // Le défaut du montage est un autre compte.
    assert_eq!(
        accepte(&preparer(&m, "2026-10").await)["warnings"],
        json!([])
    );
    compte_par_defaut(&m, None).await;
    assert_eq!(
        accepte(&preparer(&m, "2026-11").await)["warnings"],
        json!([])
    );
    compte_par_defaut(&m, Some(m.loyers)).await;
    assert_eq!(
        accepte(&preparer(&m, "2026-12").await)["warnings"],
        autre_facture(&ids[2..])
    );
}

/// Un commentaire, au compte toujours nul, ne suit pas le défaut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ligne_de_texte_sans_compte_ignoree(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    compte_par_defaut(&m, Some(m.loyers)).await;
    let ventes = m.c.seeded.accounts["3000"];
    let id = facture_a_la_main(&m, ("2026-12-05", None), m.contact, Some(ventes)).await;
    ligne_a_la_main(&m, id, 1, "comment", None).await;
    let b = preparer(&m, "2026-12").await;
    assert_eq!(accepte(&b)["warnings"], json!([]));
}

// ---------------------------------------------------------------------------
// Modifier le brouillon
// ---------------------------------------------------------------------------

/// Le corps d'un `PUT` qui reprend la facture telle qu'elle est.
fn corps_put(f: &Value) -> Value {
    let lignes: Vec<Value> = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            json!({
                "description": l["description"], "quantity": l["quantity"],
                "unitPrice": l["unitPrice"], "vatRate": l["vatRate"],
                "revenueAccountId": l["revenueAccountId"], "lineType": l["lineType"],
                "vatCodeId": l["vatCodeId"], "priceType": l["priceType"],
            })
        })
        .collect();
    json!({
        "contactId": f["contactId"], "date": f["date"], "dueDate": f["dueDate"],
        "paymentTerms": f["paymentTerms"], "projectId": f["projectId"],
        "version": f["version"], "lines": lignes,
    })
}

async fn modifier(m: &M, id: &Value, corps: Value) -> (u16, Value) {
    envoyer(&m.c, Method::PUT, &format!("/api/v1/invoices/{id}"), corps).await
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn date_d_un_brouillon_lie_verrouillee(pool: MySqlPool) {
    let m = monter(&pool).await;
    bail_mensuel(&m).await;
    let b = preparer(&m, "2026-12").await;
    let id = accepte(&b)["invoiceId"].clone();
    let base = corps_put(&facture(&m, &id).await);
    for (chemin, valeur, details) in [
        (
            "/date",
            json!("2026-12-02"),
            json!({ "field": "date", "line": null }),
        ),
        (
            "/lines/0/quantity",
            json!("2"),
            json!({ "field": "quantity", "line": 1 }),
        ),
    ] {
        let mut corps = base.clone();
        corps["dueDate"] = json!("2026-12-01");
        *corps.pointer_mut(chemin).unwrap() = valeur;
        if chemin == "/date" {
            corps["dueDate"] = json!("2026-12-02");
        }
        let (st, b) = modifier(&m, &id, corps).await;
        assert_eq!((st, code_erreur(&b)), (409, "LEASE_INVOICE_FIELD_LOCKED"));
        assert_eq!(b["error"]["details"], details);
        let message = b["error"]["message"].as_str().unwrap();
        assert!(message.contains("seuls le montant et la désignation"));
    }
    let mut corps = base;
    corps["lines"][0]["unitPrice"] = json!("1200");
    corps["lines"][0]["description"] = json!("Loyer réduit");
    // Ignorée en entrée : la nature ne vient que du dépôt.
    corps["lines"][0]["leaseNature"] = json!("advance");
    let (st, b) = modifier(&m, &id, corps).await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(b["lines"][0]["description"], "Loyer réduit");
    assert_eq!(b["lines"][0]["leaseNature"], "rent");
    assert_eq!(b["leaseKind"], "rent");
}

/// D15 — une ligne sans code en reçoit un, au taux du code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_pose_sur_une_ligne_sans_code(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    bail_mensuel(&m).await;
    let b = preparer(&m, "2026-12").await;
    let id = accepte(&b)["invoiceId"].clone();
    let code = code_de_vente(&m, None).await;
    let mut corps = corps_put(&facture(&m, &id).await);
    corps["lines"][0]["vatCodeId"] = json!(code);
    let (st, b) = modifier(&m, &id, corps).await;
    assert_eq!(st, 200, "{b}");
    assert_eq!(b["lines"][0]["vatCodeId"], json!(code));
    assert_eq!(common::tva::dec_de(&b["lines"][0]["vatRate"]), dec!(8.1));
    // Le code posé ne se change plus.
    let mut corps = corps_put(&b);
    corps["lines"][0]["vatCodeId"] = Value::Null;
    corps["lines"][0]["vatRate"] = json!("0");
    let (st, b) = modifier(&m, &id, corps).await;
    assert_eq!(st, 409, "{b}");
    assert_eq!(
        b["error"]["details"],
        json!({ "field": "vatCodeId", "line": 1 })
    );
}

/// AC-7 — le lien et la nature ne se posent pas par la route des factures.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lien_ignore_en_entree(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let (st, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/invoices",
        json!({
            "contactId": m.contact, "date": "2026-12-01",
            "leaseId": id, "leaseKind": "rent",
            "leasePeriodStart": "2026-12-01", "leasePeriodEnd": "2026-12-31",
            "lines": [{
                "description": "x", "quantity": "1", "unitPrice": "10", "vatRate": "0",
                "leaseNature": "rent",
            }],
        }),
    )
    .await;
    assert_eq!(st, 201, "{b}");
    assert_eq!(b["leaseId"], Value::Null);
    assert_eq!(b["lines"][0]["leaseNature"], Value::Null);
    accepte(&preparer(&m, "2026-12").await);
}

// ---------------------------------------------------------------------------
// Le bail archivé, les droits, le parallélisme
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_archive_et_facture_nomme_dans_le_refus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let b = preparer(&m, "2026-12").await;
    let facture_id = accepte(&b)["invoiceId"].clone();
    let archiver = format!("/api/v1/leases/{id}/archive");
    let (st, b) = envoyer(&m.c, Method::PUT, &archiver, json!({ "version": 1 })).await;
    assert_eq!(st, 200, "{b}");
    let suivant = json!({
        "contactId": m.contact, "unitId": b["unit"]["id"], "startDate": "2027-01-01",
        "rentAccountId": m.loyers,
        "amounts": [{ "validFrom": "2027-01-01", "rentAmount": "1500" }],
    });
    let creer = || envoyer(&m.c, Method::POST, "/api/v1/leases", suivant.clone());
    let (st, b) = creer().await;
    assert_eq!((st, code_erreur(&b)), (409, "LEASE_UNIT_OVERLAP"), "{b}");
    assert_eq!(
        b["error"]["details"],
        json!({
            "leaseId": id, "tenantName": "Jean Exemple", "startDate": "2026-01-01",
            "endDate": null, "archived": true, "invoiceId": facture_id,
        })
    );
    let message = b["error"]["message"].as_str().unwrap();
    assert!(
        message.starts_with("Le bail archivé de Jean Exemple, entré le 01.01.2026,"),
        "{message}"
    );
    // La voie du bail juste d'abord ; effacer ou annuler, seulement ensuite.
    let juste = message.find("réactivez-le, posez sa date de fin");
    let erreur = message.find("Si la facture est une erreur");
    assert!(juste.is_some() && juste < erreur, "{message}");
    // Le geste conseillé libère l'objet : réactiver, poser la fin, archiver.
    let fiche = format!("/api/v1/leases/{id}");
    for (chemin, corps) in [
        (format!("{fiche}/reactivate"), json!({ "version": 2 })),
        (
            fiche,
            json!({
                "version": 3, "startDate": "2026-01-01", "endDate": "2026-12-31",
                "rentAccountId": m.loyers,
                "amounts": [{ "validFrom": "2026-01-01", "rentAmount": "1500" }],
            }),
        ),
        (archiver, json!({ "version": 4 })),
    ] {
        let (st, b) = envoyer(&m.c, Method::PUT, &chemin, corps).await;
        assert_eq!(st, 200, "{chemin} : {b}");
    }
    let (st, b) = creer().await;
    assert_eq!(st, 201, "{b}");
}

/// `(nom, jeton, écrit)` : deux rôles et deux clés d'API de la société.
async fn jetons(m: &M) -> Vec<(&'static str, String, bool)> {
    let mut jetons = Vec::new();
    for (role, ecrit) in [("Consultation", false), ("Comptable", true)] {
        let id = inserer(
            &m.c.pool,
            &format!(
                "INSERT INTO users (username, password_hash, role, active, company_id) \
                 VALUES ('{role}', '{}', '{role}', TRUE, {})",
                kesh_db::test_fixtures::ADMIN_PASSWORD_HASH,
                m.c.seeded.company_id
            ),
        )
        .await;
        let jeton = common::tva::forge_jwt(id, role, m.c.seeded.company_id);
        jetons.push((role, jeton, ecrit));
    }
    for (nom, droit, ecrit) in [("lecture", "read", false), ("ecriture", "read-write", true)] {
        let (_, cle) = common::audit_traces::create_key_via_http(
            &m.c.client,
            &m.c.base_url,
            &m.c.admin,
            nom,
            droit,
        )
        .await;
        jetons.push((nom, cle, ecrit));
    }
    jetons
}

/// Comptable et clé d'écriture préparent ; Consultation et clé de lecture, non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_cles(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    bail_mensuel(&m).await;
    let jetons = jetons(&m).await;
    for (mois, (nom, jeton, ecrit)) in ["2026-09", "2026-10", "2026-11", "2026-12"]
        .into_iter()
        .zip(jetons)
    {
        m.c.admin = jeton;
        let (st, b) = envoyer(&m.c, Method::POST, PREPARER, json!({ "month": mois })).await;
        assert_eq!(st, if ecrit { 200 } else { 403 }, "{nom} : {b}");
        if ecrit {
            accepte(&b);
        }
    }
    let (_, acteur, cle, _) = common::tva::derniere_trace(&pool).await;
    assert_eq!((acteur.as_str(), cle.is_some()), ("api_key", true));
    assert_eq!(nombre_de_factures(&pool).await, 2);
}

/// Deux lots en même temps : une facture par bail.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_lots_en_parallele(pool: MySqlPool) {
    let m = monter(&pool).await;
    for i in 0..4 {
        bail(&m, &format!("Appartement {i}"), champs(&m, d(2026, 1, 1))).await;
    }
    let (a, b) = tokio::join!(preparer(&m, "2026-12"), preparer(&m, "2026-12"));
    let n = |v: &Value, liste: &str| v[liste].as_array().unwrap().len();
    assert_eq!(n(&a, "accepted") + n(&b, "accepted"), 4, "{a}\n{b}");
    assert_eq!(n(&a, "failed") + n(&b, "failed"), 4, "{a}\n{b}");
    for f in a["failed"]
        .as_array()
        .unwrap()
        .iter()
        .chain(b["failed"].as_array().unwrap())
    {
        assert_eq!(f["errorCode"], "LEASE_PERIOD_ALREADY_INVOICED", "{f}");
    }
    assert_eq!(nombre_de_factures(&pool).await, 4);
}

// ---------------------------------------------------------------------------
// Story 80-5a-bis — l'état du mois
// ---------------------------------------------------------------------------

async fn etat(m: &M, mois: &str) -> Value {
    let (st, b) = get(&m.c, &format!("/api/v1/leases/invoices?month={mois}")).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// Les baux de l'état, dans son ordre.
async fn baux_de(m: &M, mois: &str) -> Vec<i64> {
    etat(m, mois).await["leases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["leaseId"].as_i64().unwrap())
        .collect()
}

/// La ligne du bail `id` dans l'état du mois.
async fn ligne_de(m: &M, mois: &str, id: i64) -> Value {
    let b = etat(m, mois).await;
    b["leases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["leaseId"] == json!(id))
        .unwrap_or_else(|| panic!("bail {id} : {b}"))
        .clone()
}

/// Prépare le mois et rend la facture créée pour le bail `id`.
async fn facture_preparee(m: &M, mois: &str, id: i64) -> i64 {
    accepte_de(&preparer(m, mois).await, id)["invoiceId"]
        .as_i64()
        .unwrap()
}

/// Un trimestre civil, au loyer changé au deuxième mois de celui d'octobre.
fn trimestre(m: &M) -> LeaseFields {
    let mut f = champs(m, d(2026, 1, 1));
    f.billing_months = 3;
    f.amounts.push(NewLeaseAmount {
        valid_from: d(2026, 11, 1),
        rent_amount: dec!(1600.00),
        charges_regime: ChargesRegime::Included,
        charges_amount: None,
    });
    f
}

async fn valider_seule(m: &M, facture: i64) -> Value {
    let chemin = format!("/api/v1/invoices/{facture}/validate");
    let (st, b) = envoyer(&m.c, Method::POST, &chemin, json!({})).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// Annule par un avoir une facture validée.
async fn annuler_par_avoir(m: &M, facture: i64, date: &str) {
    let corps = json!({ "invoiceId": facture, "date": date });
    let (st, b) = envoyer(&m.c, Method::POST, "/api/v1/credit-notes", corps).await;
    assert_eq!(st, 201, "{b}");
}

async fn archiver(m: &M, bail: i64) {
    sql(
        &m.c.pool,
        &format!("UPDATE leases SET active = FALSE WHERE id = {bail}"),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn etat_du_mois_complet(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut f = champs(&m, d(2026, 1, 1));
    f.standing_order = true;
    let id = bail(&m, "Appartement 1", f).await;
    let avant = json!({
        "month": "2026-12", "vatYearNotSet": false,
        "leases": [{
            "leaseId": id, "unitLabel": "Appartement 1", "buildingName": "Lac 4",
            "contact": { "id": m.contact, "name": "Jean Exemple" },
            "due": true, "periodStart": "2026-12-01", "periodEnd": "2026-12-31",
            "nextPeriodStart": "2027-01-01", "netAmount": "1500.0000", "standingOrder": true,
            "archived": false, "tenantAddressIncomplete": false, "invoice": null,
            "otherInvoices": [], "vatCodeIssue": null,
        }],
    });
    assert_eq!(etat(&m, "2026-12").await, avant);
    let facture = facture_preparee(&m, "2026-12", id).await;
    let mut apres = avant;
    apres["leases"][0]["netAmount"] = Value::Null;
    apres["leases"][0]["invoice"] = json!({
        "id": facture, "version": 1, "status": "draft", "invoiceNumber": null,
        "periodStart": "2026-12-01", "periodEnd": "2026-12-31", "totalNet": "1500.0000",
    });
    assert_eq!(etat(&m, "2026-12").await, apres);
    // Une année TVA couverte par une inscription, mais non réglée.
    inscrite(&m, 2026, VatMethod::Effective).await;
    assert_eq!(etat(&m, "2026-12").await["vatYearNotSet"], json!(false));
    assert_eq!(etat(&m, "2027-01").await["vatYearNotSet"], json!(true));
}

/// Les bornes sont celles de la préparation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn etat_aux_bornes_de_la_preparation(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (requete, code) in [
        ("", "VALIDATION_ERROR"),
        ("?month=12.2026", "VALIDATION_ERROR"),
        ("?month=2027-02", "LEASE_MONTH_NOT_ALLOWED"),
        ("?month=0999-12", "LEASE_MONTH_NOT_ALLOWED"),
    ] {
        let (st, b) = get(&m.c, &format!("/api/v1/leases/invoices{requete}")).await;
        assert_eq!((st, code_erreur(&b)), (400, code), "{requete} : {b}");
    }
    assert_eq!(etat(&m, "2027-01").await["leases"], json!([]));
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn etat_par_bail_croissant(pool: MySqlPool) {
    let m = monter(&pool).await;
    let voisin = locataire(&pool, m.c.seeded.company_id, "Albert Exemple").await;
    let un = bail(&m, "Z", champs(&m, d(2026, 1, 1))).await;
    let deux = bail_de(&m, voisin, "A", champs(&m, d(2026, 1, 1)))
        .await
        .lease
        .id;
    let trois = bail(&m, "M", trimestre(&m)).await;
    assert_eq!(baux_de(&m, "2026-12").await, [un, deux, trois]);
}

/// M17 — `due` dit que la période commence ce mois-là, facturée ou non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn due_reste_vrai_une_fois_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    assert_eq!(ligne_de(&m, "2026-12", id).await["due"], true);
    let f = facture_preparee(&m, "2026-12", id).await;
    assert_eq!(ligne_de(&m, "2026-12", id).await["due"], true);
    valider_seule(&m, f).await;
    assert_eq!(ligne_de(&m, "2026-12", id).await["due"], true);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trimestre_non_facture_visible_les_mois_suivants(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail(&m, "Appartement 1", trimestre(&m)).await;
    for (mois, due) in [("2026-10", true), ("2026-11", false), ("2026-12", false)] {
        let l = ligne_de(&m, mois, id).await;
        assert_eq!(
            (&l["due"], &l["periodStart"], &l["periodEnd"]),
            (&json!(due), &json!("2026-10-01"), &json!("2026-12-31")),
            "{mois}"
        );
        assert_eq!(l["nextPeriodStart"], "2027-01-01", "{mois}");
        assert_eq!(l["invoice"], Value::Null);
        assert_eq!(l["netAmount"].is_null(), !due, "{mois}");
    }
    let f = facture_preparee(&m, "2026-10", id).await;
    for mois in ["2026-10", "2026-11", "2026-12"] {
        assert_eq!(ligne_de(&m, mois, id).await["invoice"]["id"], json!(f));
    }
}

/// M5 — l'autre société ne voit ni le bail en vigueur ni le bail archivé et facturé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn etat_ne_montre_pas_l_autre_societe(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let archive = bail_mensuel(&m).await;
    facture_preparee(&m, "2026-12", archive).await;
    archiver(&m, archive).await;
    let actif = bail(&m, "Appartement 2", champs(&m, d(2026, 1, 1))).await;
    assert_eq!(baux_de(&m, "2026-12").await, [archive, actif]);
    m.c.admin = autre_societe(&pool).await;
    assert_eq!(
        etat(&m, "2026-12").await,
        json!({ "month": "2026-12", "vatYearNotSet": false, "leases": [] })
    );
}

/// M6 — archivé, visible tant qu'une facture non annulée couvre le mois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_archive_et_facture_visible_dans_l_etat(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    assert_eq!(ligne_de(&m, "2026-12", id).await["archived"], false);
    let f = facture_preparee(&m, "2026-12", id).await;
    archiver(&m, id).await;
    let l = ligne_de(&m, "2026-12", id).await;
    assert_eq!(l["archived"], true);
    assert_eq!(l["nextPeriodStart"], Value::Null);
    assert_eq!(l["invoice"]["id"], json!(f));
    // Sans facture ce mois-là, puis avec une facture annulée : absent.
    assert_eq!(baux_de(&m, "2026-11").await, [] as [i64; 0]);
    valider_seule(&m, f).await;
    assert_eq!(baux_de(&m, "2026-12").await, [id]);
    annuler_par_avoir(&m, f, "2026-12-01").await;
    assert_eq!(baux_de(&m, "2026-12").await, [] as [i64; 0]);
}

/// M7 — un bail dont la fin est ramenée avant une période facturée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_hors_de_ses_dates_mais_facture_visible_dans_l_etat(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    sql(
        &pool,
        &format!("UPDATE leases SET end_date = '2026-10-31' WHERE id = {id}"),
    )
    .await;
    let l = ligne_de(&m, "2026-12", id).await;
    for (cle, attendu) in [
        ("due", json!(false)),
        ("periodStart", Value::Null),
        ("periodEnd", Value::Null),
        ("nextPeriodStart", Value::Null),
        ("netAmount", Value::Null),
        ("archived", json!(false)),
    ] {
        assert_eq!(l[cle], attendu, "{cle}");
    }
    assert_eq!(l["invoice"]["id"], json!(f));
    assert_eq!(baux_de(&m, "2026-11").await, [] as [i64; 0]);
}

/// M8 — l'objet archivé, puis l'immeuble.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn objet_archive_bail_visible_dans_l_etat(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    sql(&pool, "UPDATE building_units SET active = FALSE").await;
    assert_eq!(baux_de(&m, "2026-12").await, [id]);
    sql(&pool, "UPDATE building_units SET active = TRUE").await;
    sql(&pool, "UPDATE buildings SET active = FALSE").await;
    assert_eq!(baux_de(&m, "2026-12").await, [id]);
}

/// Jugé à la date de la période, et seulement si rien n'est facturé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_tva_juge_seulement_sans_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let code = code_de_vente(&m, None).await;
    let id = bail_code(&m, code, 1).await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["vatCodeIssue"],
        Value::Null
    );
    // 2027 n'est pas réglée ; 2026 l'est : la date jugée est celle de la période.
    assert_eq!(
        ligne_de(&m, "2027-01", id).await["vatCodeIssue"],
        "year_not_set"
    );
    facture_preparee(&m, "2026-12", id).await;
    sql(
        &pool,
        &format!("UPDATE vat_codes SET active = FALSE WHERE id = {code}"),
    )
    .await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["vatCodeIssue"],
        Value::Null
    );
    assert_eq!(
        ligne_de(&m, "2026-11", id).await["vatCodeIssue"],
        "inactive"
    );
}

/// D5, M10, M15 — annoncé = préparé = inscrit : un bail mensuel, un bail à 8,1 %, un
/// trimestre dont le loyer change au deuxième mois.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn montant_annonce_egal_au_brouillon_prepare(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let code = code_de_vente(&m, None).await;
    let baux = [
        (bail_mensuel(&m).await, dec!(1500)),
        (bail_code(&m, code, 1).await, dec!(1500)),
        (bail(&m, "Appartement 3", trimestre(&m)).await, dec!(4700)),
    ];
    let mut annonces = Vec::new();
    for (id, _) in baux {
        annonces.push(ligne_de(&m, "2026-10", id).await);
    }
    let b = preparer(&m, "2026-10").await;
    assert_eq!(b["failed"], json!([]), "{b}");
    for ((id, attendu), annonce) in baux.into_iter().zip(annonces) {
        let apres = ligne_de(&m, "2026-10", id).await;
        for (ou, montant) in [
            ("annoncé", &annonce["netAmount"]),
            ("préparé", &accepte_de(&b, id)["totalNet"]),
            ("inscrit", &apres["invoice"]["totalNet"]),
        ] {
            assert_eq!(common::tva::dec_de(montant), attendu, "bail {id}, {ou}");
        }
    }
}

/// M11 — hors du mois où commence la période, déjà facturée, ou régime non servi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn montant_nul_si_rien_a_preparer(pool: MySqlPool) {
    let m = monter(&pool).await;
    let t = bail(&m, "Appartement 1", trimestre(&m)).await;
    let id = bail(&m, "Appartement 2", champs(&m, d(2026, 1, 1))).await;
    assert_eq!(ligne_de(&m, "2026-11", t).await["netAmount"], Value::Null);
    facture_preparee(&m, "2026-12", id).await;
    assert_eq!(ligne_de(&m, "2026-12", id).await["netAmount"], Value::Null);
    sql(
        &pool,
        "UPDATE lease_amounts SET charges_regime = 'flat', charges_amount = 100",
    )
    .await;
    let l = ligne_de(&m, "2026-11", id).await;
    assert_eq!((&l["due"], &l["netAmount"]), (&json!(true), &Value::Null));
}

/// Un bail que la préparation refusera reste à facturer : son montant se lit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn montant_porte_malgre_un_refus_a_venir(pool: MySqlPool) {
    let m = monter(&pool).await;
    inscrite(&m, 2026, VatMethod::Effective).await;
    let code = code_de_vente(&m, None).await;
    let codee = bail_code(&m, code, 1).await;
    let parti = locataire(&pool, m.c.seeded.company_id, "Parti").await;
    let archive = bail_de(&m, parti, "Studio", champs(&m, d(2026, 1, 1)))
        .await
        .lease
        .id;
    for requete in [
        format!("UPDATE vat_codes SET active = FALSE WHERE id = {code}"),
        format!("UPDATE contacts SET active = FALSE WHERE id = {parti}"),
    ] {
        sql(&pool, &requete).await;
    }
    for id in [codee, archive] {
        let l = ligne_de(&m, "2026-12", id).await;
        assert_eq!(common::tva::dec_de(&l["netAmount"]), dec!(1500), "{l}");
    }
    let b = preparer(&m, "2026-12").await;
    assert_eq!(b["failed"].as_array().unwrap().len(), 2, "{b}");
}

/// M12 — le montant inscrit est celui de la facture, jamais recalculé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn total_net_suit_le_brouillon_modifie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    changer_le_prix(&m, f, "1200").await;
    let l = ligne_de(&m, "2026-12", id).await;
    assert_eq!(common::tva::dec_de(&l["invoice"]["totalNet"]), dec!(1200));
    assert_eq!(l["invoice"]["version"], json!(2));
}

/// Change le prix de la première ligne du brouillon.
async fn changer_le_prix(m: &M, f: i64, prix: &str) {
    let mut corps = corps_put(&facture(m, &json!(f)).await);
    corps["lines"][0]["unitPrice"] = json!(prix);
    let (st, b) = modifier(m, &json!(f), corps).await;
    assert_eq!(st, 200, "{b}");
}

async fn ville(m: &M, ville: &str) {
    sql(
        &m.c.pool,
        &format!(
            "UPDATE contacts SET address_city = '{ville}' WHERE id = {}",
            m.contact
        ),
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn adresse_incomplete_signalee_puis_levee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    ville(&m, "").await;
    let incomplete =
        || async { ligne_de(&m, "2026-12", id).await["tenantAddressIncomplete"].clone() };
    assert_eq!(incomplete().await, true);
    let f = facture_preparee(&m, "2026-12", id).await;
    assert_eq!(incomplete().await, true);
    valider_seule(&m, f).await;
    assert_eq!(incomplete().await, true);
    ville(&m, "Wil").await;
    assert_eq!(incomplete().await, false);
}

/// M13 — un PDF figé s'imprime tel qu'émis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn adresse_incomplete_tue_si_le_pdf_est_fige(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    valider_seule(&m, f).await;
    ville(&m, "").await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["tenantAddressIncomplete"],
        true
    );
    sql(
        &pool,
        &format!(
            "UPDATE invoices SET pdf_storage_path = 'invoices/x.pdf', pdf_sha256 = REPEAT('a', 64), \
             pdf_frozen_at = '2026-12-24 10:00:00', pdf_language = 'FR' WHERE id = {f}"
        ),
    )
    .await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["tenantAddressIncomplete"],
        false
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn adresse_incomplete_tue_si_la_facture_est_annulee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    valider_seule(&m, f).await;
    annuler_par_avoir(&m, f, "2026-12-01").await;
    ville(&m, "").await;
    let l = ligne_de(&m, "2026-12", id).await;
    assert_eq!(l["tenantAddressIncomplete"], false);
    // L'annulée reste la facture du mois ; elle ne se refait pas.
    assert_eq!(l["invoice"]["status"], "cancelled");
    assert_eq!(l["netAmount"], Value::Null);
}

// ---------------------------------------------------------------------------
// L'autre facture (D7)
// ---------------------------------------------------------------------------

/// M19 — les mêmes factures que l'avertissement de la préparation, avec leur numéro et
/// leur statut, à préparer puis en brouillon ; plus rien une fois validé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autre_facture_signalee_a_preparer_puis_en_brouillon(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let a = facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(m.loyers)).await;
    let v = facture_a_la_main(&m, ("2026-12-12", None), m.contact, Some(m.loyers)).await;
    sql(
        &pool,
        &format!(
            "UPDATE invoice_lines SET unit_price = 1500, line_total = 1500 WHERE invoice_id = {v}"
        ),
    )
    .await;
    let numero = valider_seule(&m, v).await["invoiceNumber"].clone();
    assert!(numero.is_string());
    let attendu = json!([
        { "id": a, "invoiceNumber": null, "status": "draft" },
        { "id": v, "invoiceNumber": numero, "status": "validated" },
    ]);
    assert_eq!(ligne_de(&m, "2026-12", id).await["otherInvoices"], attendu);
    let b = preparer(&m, "2026-12").await;
    assert_eq!(accepte(&b)["warnings"], autre_facture(&[a, v]));
    assert_eq!(ligne_de(&m, "2026-12", id).await["otherInvoices"], attendu);
    valider_seule(&m, accepte(&b)["invoiceId"].as_i64().unwrap()).await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );
}

/// M22 — l'autre facture supprimée, ou annulée par un avoir : l'avertissement tombe, et
/// le lot valide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avertissement_leve_quand_l_autre_facture_disparait(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let main = facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(m.loyers)).await;
    let loyer = facture_preparee(&m, "2026-12", id).await;
    assert_ne!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );
    let (st, b) = envoyer(
        &m.c,
        Method::DELETE,
        &format!("/api/v1/invoices/{main}"),
        json!({}),
    )
    .await;
    assert_eq!(st, 204, "{b}");
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );

    let v = facture_a_la_main(&m, ("2026-12-12", None), m.contact, Some(m.loyers)).await;
    sql(
        &pool,
        &format!(
            "UPDATE invoice_lines SET unit_price = 1500, line_total = 1500 WHERE invoice_id = {v}"
        ),
    )
    .await;
    valider_seule(&m, v).await;
    laisse_de_cote(&valider(&m, &[(loyer, 1)]).await, loyer, &[v]);
    annuler_par_avoir(&m, v, "2026-12-12").await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );
    let b = valider(&m, &[(loyer, 1)]).await;
    assert_eq!(validees(&b), [loyer]);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autre_facture_non_reconnue(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let voisin = locataire(&pool, m.c.seeded.company_id, "Voisin").await;
    let ventes = m.c.seeded.accounts["3000"];
    let loyers = Some(m.loyers);
    facture_a_la_main(&m, ("2026-12-10", None), voisin, loyers).await;
    facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(ventes)).await;
    facture_a_la_main(&m, ("2026-11-20", Some("2026-11-30")), m.contact, loyers).await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );
    let f = facture_preparee(&m, "2026-12", id).await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );
    assert_eq!(validees(&valider(&m, &[(f, 1)]).await), [f]);
}

/// M23 — le brouillon se juge sur le compte de ses lignes, non sur celui du bail.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_du_bail_change_avertissement_garde(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let main = facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(m.loyers)).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    sql(
        &pool,
        &format!(
            "UPDATE leases SET rent_account_id = {} WHERE id = {id}",
            m.c.seeded.accounts["3000"]
        ),
    )
    .await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"][0]["id"],
        json!(main)
    );
    laisse_de_cote(&valider(&m, &[(f, 1)]).await, f, &[main]);
}

/// Un trimestre manqué, vu en février : rien à préparer ce mois, donc rien à signaler.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trimestre_manque_sans_autre_facture(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail(&m, "Appartement 1", trimestre(&m)).await;
    facture_a_la_main(&m, ("2026-02-10", None), m.contact, Some(m.loyers)).await;
    let l = ligne_de(&m, "2026-02", id).await;
    assert_eq!(
        (&l["due"], &l["otherInvoices"]),
        (&json!(false), &json!([]))
    );
    assert_ne!(
        ligne_de(&m, "2026-01", id).await["otherInvoices"],
        json!([])
    );
}

// ---------------------------------------------------------------------------
// La validation en lot
// ---------------------------------------------------------------------------

async fn envoyer_le_lot(m: &M, lot: &[(i64, i64)]) -> (u16, Value) {
    let lot: Vec<Value> = lot
        .iter()
        .map(|(id, version)| json!({ "invoiceId": id, "version": version }))
        .collect();
    envoyer(&m.c, Method::POST, VALIDER, json!({ "invoices": lot })).await
}

async fn valider(m: &M, lot: &[(i64, i64)]) -> Value {
    let (st, b) = envoyer_le_lot(m, lot).await;
    assert_eq!(st, 200, "{b}");
    b
}

/// Les factures validées par le lot, dans son ordre.
fn validees(b: &Value) -> Vec<i64> {
    b["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["invoiceId"].as_i64().unwrap())
        .collect()
}

/// Le refus de la facture `id`.
fn echec_de(b: &Value, id: i64) -> &Value {
    b["failed"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["invoiceId"] == json!(id))
        .unwrap_or_else(|| panic!("facture {id} : {b}"))
}

/// Exige que le lot laisse de côté la facture `id`, à cause des factures `autres`.
#[track_caller]
fn laisse_de_cote(b: &Value, id: i64, autres: &[i64]) {
    assert_eq!(
        echec_de(b, id),
        &json!({
            "invoiceId": id, "errorCode": "LEASE_INVOICE_SET_ASIDE", "message": null,
            "details": { "invoiceIds": autres },
        })
    );
}

/// Une facture restée brouillon, sans numéro ni écriture.
async fn reste_brouillon(m: &M, id: i64) {
    let f: (String, Option<String>, Option<i64>) = sqlx::query_as(
        "SELECT status, invoice_number, journal_entry_id FROM invoices WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    assert_eq!(f, ("draft".into(), None, None), "facture {id}");
}

async fn nombre_d_ecritures(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// M3, M16 — chaque refus a son code et son message ; les autres se valident.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn validation_melant_succes_et_refus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let mut f = Vec::new();
    for mois in ["2026-09", "2026-10", "2026-11", "2026-12"] {
        f.push(facture_preparee(&m, mois, id).await);
    }
    // Septembre n'a pas d'exercice, octobre est verrouillé, novembre est à zéro.
    sql(&pool, "UPDATE fiscal_years SET start_date = '2026-10-01'").await;
    sql(
        &pool,
        "UPDATE companies SET books_locked_through = '2026-10-31'",
    )
    .await;
    changer_le_prix(&m, f[2], "0").await;
    sql(&pool, "UPDATE contacts SET is_client = FALSE").await;
    let b = valider(&m, &[(f[0], 1), (f[1], 1), (f[2], 2), (f[3], 1)]).await;
    let numero = facture(&m, &json!(f[3])).await["invoiceNumber"].clone();
    assert!(numero.is_string(), "{numero}");
    assert_eq!(
        b["accepted"],
        json!([{
            "invoiceId": f[3], "invoiceNumber": numero, "contactMarkedClient": true,
            "warnings": [],
        }])
    );
    assert_eq!(b["failed"].as_array().unwrap().len(), 3, "{b}");
    for (facture, code) in [
        (f[0], "FISCAL_YEAR_INVALID"),
        (f[1], "PERIOD_LOCKED"),
        (f[2], "INVALID_INPUT"),
    ] {
        let echec = echec_de(&b, facture);
        assert_eq!(echec["errorCode"], code, "{echec}");
        assert!(
            echec["message"].as_str().is_some_and(|m| !m.is_empty()),
            "{echec}"
        );
        reste_brouillon(&m, facture).await;
    }
    assert_eq!(nombre_d_ecritures(&pool).await, 1);
    let (action, ..) = common::tva::derniere_trace(&pool).await;
    assert_eq!(action, "invoice.validated");
}

/// M25 — une désignation plus haute qu'une page du PDF : refusée avant toute écriture ;
/// les autres se valident, et la première prend le premier numéro. Le genre et la
/// version l'emportent (M27, M28).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ligne_plus_haute_qu_une_page_refusee_au_lot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let mut f = Vec::new();
    for mois in ["2026-10", "2026-11", "2026-12"] {
        f.push(facture_preparee(&m, mois, id).await);
    }
    let ordinaire = facture_a_la_main(&m, ("2026-09-10", None), m.contact, None).await;
    for id in [f[0], ordinaire] {
        let mut corps = corps_put(&facture(&m, &json!(id)).await);
        corps["lines"][0]["description"] = json!(format!("Loyer{}fin", "\n".repeat(60)));
        let (st, b) = modifier(&m, &json!(id), corps).await;
        assert_eq!(st, 200, "{b}");
    }
    let b = valider(&m, &[(f[0], 1), (ordinaire, 2)]).await;
    for (id, code) in [
        (f[0], "OPTIMISTIC_LOCK_CONFLICT"),
        (ordinaire, "LEASE_INVOICE_NOT_FROM_LEASE"),
    ] {
        assert_eq!(echec_de(&b, id)["errorCode"], code, "{b}");
    }
    let b = valider(&m, &[(f[0], 2), (f[1], 1), (f[2], 1)]).await;
    assert_eq!(validees(&b), [f[1], f[2]], "{b}");
    let numero = b["accepted"][0]["invoiceNumber"].as_str().unwrap();
    assert!(numero.ends_with("-0001"), "{numero}");
    let echec = echec_de(&b, f[0]);
    assert_eq!(echec["errorCode"], "INVOICE_LINES_DO_NOT_FIT_PDF", "{b}");
    assert!(echec["message"].as_str().is_some_and(|m| !m.is_empty()));
    let details = &echec["details"];
    assert_eq!(details["line"], 1, "{b}");
    assert!(
        details["rowsNeeded"].as_u64() > details["rowsAvailable"].as_u64(),
        "{b}"
    );
    reste_brouillon(&m, f[0]).await;
    assert_eq!(facture(&m, &json!(f[0])).await["version"], 2);
    assert_eq!(nombre_d_ecritures(&pool).await, 2);
}

/// D6, M14 — changé après la lecture de l'état : refusé, seul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_change_depuis_l_affichage_refuse(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let autre = bail(&m, "Appartement 2", champs(&m, d(2026, 1, 1))).await;
    preparer(&m, "2026-12").await;
    let mut vues = Vec::new();
    for bail in [id, autre] {
        let i = ligne_de(&m, "2026-12", bail).await["invoice"].clone();
        vues.push((i["id"].as_i64().unwrap(), i["version"].as_i64().unwrap()));
    }
    changer_le_prix(&m, vues[0].0, "15000").await;
    let b = valider(&m, &vues).await;
    assert_eq!(validees(&b), [vues[1].0]);
    let echec = echec_de(&b, vues[0].0);
    assert_eq!(echec["errorCode"], "OPTIMISTIC_LOCK_CONFLICT", "{b}");
    assert!(echec["message"].is_string());
    reste_brouillon(&m, vues[0].0).await;
    assert_eq!(nombre_d_ecritures(&pool).await, 1);
}

/// Une facture validée deux fois : une écriture, un numéro, et un refus de statut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn lot_relance_ou_double_une_seule_validation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    let lot = [(f, 1)];
    let (a, b) = tokio::join!(valider(&m, &lot), valider(&m, &lot));
    assert_eq!(validees(&a).len() + validees(&b).len(), 1, "{a}\n{b}");
    // Relancé, à l'ancienne version puis à la nouvelle : le statut d'abord.
    for version in [1, 2] {
        let b = valider(&m, &[(f, version)]).await;
        assert_eq!(
            echec_de(&b, f)["errorCode"],
            "ILLEGAL_STATE_TRANSITION",
            "{b}"
        );
    }
    assert_eq!(nombre_d_ecritures(&pool).await, 1);
}

/// M18 — la version se lit sous le verrou : une transaction tient la facture et la
/// change ; le lot attend, puis voit la version neuve.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn version_jugee_sous_le_verrou(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("UPDATE invoices SET version = version + 1 WHERE id = ?")
        .bind(f)
        .execute(&mut *tx)
        .await
        .unwrap();
    let lot = [(f, 1)];
    let mut appel = Box::pin(valider(&m, &lot));
    let attente = tokio::time::timeout(std::time::Duration::from_secs(2), &mut appel).await;
    assert!(attente.is_err(), "le lot doit attendre : {attente:?}");
    tx.commit().await.unwrap();
    let b = appel.await;
    assert_eq!(echec_de(&b, f)["errorCode"], "OPTIMISTIC_LOCK_CONFLICT");
    reste_brouillon(&m, f).await;
}

/// M2 — une facture ordinaire, puis une facture de décompte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_ordinaire_refusee_au_lot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let loyer = facture_preparee(&m, "2026-12", id).await;
    let ordinaire = facture_a_la_main(&m, ("2026-10-10", None), m.contact, Some(m.loyers)).await;
    let decompte = facture_preparee(&m, "2026-11", id).await;
    sql(
        &pool,
        &format!("UPDATE invoices SET lease_kind = 'statement' WHERE id = {decompte}"),
    )
    .await;
    let b = valider(&m, &[(loyer, 1), (ordinaire, 1), (decompte, 1)]).await;
    assert_eq!(validees(&b), [loyer]);
    for f in [ordinaire, decompte] {
        assert_eq!(
            echec_de(&b, f),
            &json!({
                "invoiceId": f, "errorCode": "LEASE_INVOICE_NOT_FROM_LEASE",
                "message": null, "details": null,
            })
        );
        reste_brouillon(&m, f).await;
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_d_une_autre_societe_introuvable(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    m.c.admin = autre_societe(&pool).await;
    let b = valider(&m, &[(f, 1), (999_999, 1)]).await;
    assert_eq!(validees(&b), [] as [i64; 0]);
    for id in [f, 999_999] {
        assert_eq!(
            echec_de(&b, id),
            &json!({
                "invoiceId": id, "errorCode": "INVOICE_NOT_FOUND",
                "message": null, "details": null,
            })
        );
    }
    reste_brouillon(&m, f).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn validation_en_lot_liste_vide_ou_trop_longue_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    let trop: Vec<(i64, i64)> = (0..501).map(|i| (f + i, 1)).collect();
    for lot in [&trop[..0], &trop[..]] {
        let (st, b) = envoyer_le_lot(&m, lot).await;
        assert_eq!((st, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    }
    reste_brouillon(&m, f).await;
    let b = valider(&m, &trop[..500]).await;
    assert_eq!(validees(&b), [f]);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn meme_facture_sous_deux_versions_refusee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    let (st, b) = envoyer_le_lot(&m, &[(f, 1), (f, 2)]).await;
    assert_eq!((st, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    reste_brouillon(&m, f).await;
}

/// Deux lignes identiques n'en font qu'une ; les numéros suivent les identifiants.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn validation_en_lot_doublons_fusionnes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let un = facture_preparee(&m, "2026-11", id).await;
    let deux = facture_preparee(&m, "2026-12", id).await;
    let b = valider(&m, &[(deux, 1), (un, 1), (deux, 1)]).await;
    assert_eq!(b["failed"], json!([]), "{b}");
    assert_eq!(validees(&b), [un, deux]);
    let numero = |i: usize| {
        b["accepted"][i]["invoiceNumber"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert!(numero(0) < numero(1), "{b}");
}

/// D7, M20 — le brouillon signalé reste de côté ; les autres se valident.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_signale_laisse_de_cote(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let novembre = facture_preparee(&m, "2026-11", id).await;
    let main = facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(m.loyers)).await;
    let decembre = facture_preparee(&m, "2026-12", id).await;
    let b = valider(&m, &[(novembre, 1), (decembre, 1)]).await;
    assert_eq!(validees(&b), [novembre]);
    laisse_de_cote(&b, decembre, &[main]);
    reste_brouillon(&m, decembre).await;
}

/// Une facture faite à la main entre la lecture de l'état et la validation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autre_facture_nee_apres_l_affichage_vue(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    assert_eq!(
        ligne_de(&m, "2026-12", id).await["otherInvoices"],
        json!([])
    );
    let main = facture_a_la_main(&m, ("2026-12-24", None), m.contact, Some(m.loyers)).await;
    laisse_de_cote(&valider(&m, &[(f, 1)]).await, f, &[main]);
    reste_brouillon(&m, f).await;
}

/// M21 — la validation d'une facture depuis sa fiche ne change pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn brouillon_signale_se_valide_depuis_sa_fiche(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(m.loyers)).await;
    let f = facture_preparee(&m, "2026-12", id).await;
    assert_eq!(valider_seule(&m, f).await["status"], "validated");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn client_de_deux_baux_les_deux_brouillons_laisses(pool: MySqlPool) {
    let m = monter(&pool).await;
    let un = bail_mensuel(&m).await;
    let deux = bail(&m, "Garage", champs(&m, d(2026, 1, 1))).await;
    let main = facture_a_la_main(&m, ("2026-12-10", None), m.contact, Some(m.loyers)).await;
    let b = preparer(&m, "2026-12").await;
    let ids = [un, deux].map(|id| accepte_de(&b, id)["invoiceId"].as_i64().unwrap());
    let b = valider(&m, &ids.map(|id| (id, 1))).await;
    for id in ids {
        laisse_de_cote(&b, id, &[main]);
        valider_seule(&m, id).await;
    }
}

/// Rang 11 — une panne propre à une facture n'écarte qu'elle, sans rien d'interne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn panne_d_une_facture_n_arrete_pas_la_validation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let malade = facture_preparee(&m, "2026-11", id).await;
    let saine = facture_preparee(&m, "2026-12", id).await;
    common::panne_de_base::poser(&pool, "UPDATE", "invoices", "id", &malade.to_string()).await;
    let b = valider(&m, &[(malade, 1), (saine, 1)]).await;
    common::panne_de_base::retirer(&pool).await;
    assert_eq!(validees(&b), [saine]);
    assert_eq!(
        echec_de(&b, malade),
        &json!({
            "invoiceId": malade, "errorCode": "DATABASE_ERROR", "message": null,
            "details": { "message": common::panne_de_base::MESSAGE_FIXE },
        })
    );
    reste_brouillon(&m, malade).await;
}

/// Tout rôle et toute clé lisent l'état ; Comptable et clé d'écriture valident.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_cles_de_l_etat_et_du_lot(pool: MySqlPool) {
    let mut m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    let mut factures = Vec::new();
    for mois in ["2026-09", "2026-10", "2026-11", "2026-12"] {
        factures.push(facture_preparee(&m, mois, id).await);
    }
    for (f, (nom, jeton, ecrit)) in factures.into_iter().zip(jetons(&m).await) {
        m.c.admin = jeton;
        assert_eq!(baux_de(&m, "2026-12").await, [id], "{nom}");
        let (st, b) = envoyer_le_lot(&m, &[(f, 1)]).await;
        if ecrit {
            assert_eq!((st, validees(&b)), (200, vec![f]), "{nom} : {b}");
        } else {
            assert_eq!(st, 403, "{nom} : {b}");
            reste_brouillon(&m, f).await;
        }
    }
    let (action, acteur, cle, _) = common::tva::derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), acteur.as_str(), cle.is_some()),
        ("invoice.validated", "api_key", true)
    );
}

/// AC-3 — le refus de périodicité, à travers la route de la fiche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn periodicite_hors_limite_refusee_par_la_route(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = bail_mensuel(&m).await;
    facture_preparee(&m, "2026-11", id).await;
    let corps = |mois: i64| {
        json!({
            "version": 1, "startDate": "2026-01-01", "rentAccountId": m.loyers,
            "billingMonths": mois, "billingAnchorMonth": 1,
            "amounts": [{ "validFrom": "2026-01-01", "rentAmount": "1500" }],
        })
    };
    let fiche = format!("/api/v1/leases/{id}");
    let (st, b) = envoyer(&m.c, Method::PUT, &fiche, corps(3)).await;
    assert_eq!(
        (st, code_erreur(&b)),
        (409, "LEASE_PERIODICITY_NOT_AT_BOUNDARY"),
        "{b}"
    );
    assert_eq!(
        b["error"]["details"],
        json!({ "invoicedThrough": "2026-11-30" })
    );
    let message = b["error"]["message"].as_str().unwrap();
    assert!(message.contains("30.11.2026"), "{message}");
    facture_preparee(&m, "2026-12", id).await;
    let (st, b) = envoyer(&m.c, Method::PUT, &fiche, corps(3)).await;
    assert_eq!(st, 200, "{b}");
}

/// AC-4 — le PDF d'un loyer porte la période entière dans la communication de la QR,
/// après le numéro ; celui d'une facture ordinaire n'a que le numéro.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn qr_d_un_loyer_porte_sa_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    kesh_db::repositories::bank_accounts::upsert_primary(
        &pool,
        kesh_db::entities::NewBankAccount {
            company_id: m.c.seeded.company_id,
            bank_name: "Banque Exemple".into(),
            iban: "CH9300762011623852957".into(),
            qr_iban: None,
            is_primary: true,
        },
    )
    .await
    .unwrap();
    let id = bail(&m, "Appartement 1", trimestre(&m)).await;
    let loyer = facture_preparee(&m, "2026-10", id).await;
    let ordinaire = facture_a_la_main(&m, ("2026-09-10", None), m.contact, None).await;
    changer_le_prix(&m, ordinaire, "100").await;
    for (f, periode) in [
        (loyer, ", loyer du 01.10.2026 au 31.12.2026"),
        (ordinaire, ""),
    ] {
        let numero = valider_seule(&m, f).await["invoiceNumber"].clone();
        let r =
            m.c.client
                .get(format!("{}/api/v1/invoices/{f}/pdf", m.c.base_url))
                .bearer_auth(&m.c.admin)
                .send()
                .await
                .unwrap();
        assert_eq!(r.status(), 200);
        let pdf = r.bytes().await.unwrap();
        let textes: Vec<String> = kesh_qrbill::empreinte::textes_par_page(&pdf)
            .into_iter()
            .flatten()
            .map(|(_, _, t)| t)
            .collect();
        // La communication se coupe à la largeur de la section : comparée sans blancs.
        let imprime = textes.concat().replace(' ', "");
        let attendu = format!("Facture {}{periode}", numero.as_str().unwrap()).replace(' ', "");
        assert!(imprime.contains(&attendu), "{attendu} : {textes:?}");
        assert_eq!(
            imprime.contains("loyerdu"),
            !periode.is_empty(),
            "{textes:?}"
        );
    }
}
