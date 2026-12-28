//! Story 72-1 (#2083) — `GET /api/v1/contacts/{id}/account` : le compte d'un
//! client, à la frontière HTTP.
//!
//! Le solde est la ligne de la balance âgée (D1) ; la liste des factures ouvertes,
//! la chronologie et l'échéancier sont confrontés à des **totaux écrits à la main**
//! et à des extracteurs distincts (AC 3, 4, 19). Horloge de l'état arrêtée sur le
//! 2026-12-13 à midi (heure de Zurich), sauf l'AC 16 qui joue la nuit. Montants
//! et noms inventés. Chaque test nomme la mutation qu'il attrape.
//!
//! Pré-requis : MariaDB démarré (`sqlx::test` crée une base éphémère par test).
#![allow(clippy::too_many_arguments)]

mod common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
use kesh_db::entities::{
    ApiKeyScope, NewApiKey, NewCreditNote, NewInvoice, NewInvoiceLine, NewUser, Role,
    SettlementChoice, SettlementWriteOffNature,
};
use kesh_db::repositories::{
    api_keys, contacts, credit_notes, grouped_settlements, invoice_settlements_write, invoices,
    users,
};
use kesh_db::test_fixtures::{SeededCompany, designate_rounding_account, seed_accounting_company};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

/// Midi à Zurich le 2026-12-13 (heure d'hiver, UTC+1).
const MIDI: &str = "2026-12-13T11:00:00Z";

fn aujourd_hui() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 13).unwrap()
}

/// Le jour `aujourd'hui + n`.
fn t(n: i64) -> NaiveDate {
    aujourd_hui() + Duration::days(n)
}

fn jour(a: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(a, m, j).unwrap()
}

fn instant(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn naif(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
}

// ============================================================
// Serveur
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    /// `GET` brut : statut et corps (JSON, ou `Null`).
    async fn get(&self, token: Option<&str>, chemin: &str) -> (u16, Value) {
        let mut r = self.client.get(format!("{}{chemin}", self.base_url));
        if let Some(tok) = token {
            r = r.bearer_auth(tok);
        }
        let resp = r.send().await.unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    /// Le compte du contact, `200` exigé. `requete` : la chaîne de requête, sans `?`.
    async fn compte(&self, token: &str, contact: i64, requete: &str) -> Value {
        let chemin = if requete.is_empty() {
            format!("/api/v1/contacts/{contact}/account")
        } else {
            format!("/api/v1/contacts/{contact}/account?{requete}")
        };
        let (s, b) = self.get(Some(token), &chemin).await;
        assert_eq!(s, 200, "compte du contact {contact} ({requete}) : {b}");
        b
    }
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

/// Un serveur dont l'horloge est arrêtée sur `maintenant`.
async fn spawn_app(pool: MySqlPool, maintenant: DateTime<Utc>) -> TestApp {
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = Arc::new(
        kesh_i18n::I18nBundle::load(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state = common::horloge::avec_horloge(
        AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n),
        maintenant,
    );
    let app = build_router(state, "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

fn forge_jwt(user_id: i64, role: &str, company_id: i64) -> String {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        company_id,
        iat: now,
        exp: now + 3600,
    };
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

fn admin_jwt(s: &SeededCompany) -> String {
    forge_jwt(s.admin_user_id, "Admin", s.company_id)
}

// ============================================================
// Lecture de la réponse
// ============================================================

/// Le texte d'un champ (les montants sont des chaînes).
fn txt(v: &Value) -> &str {
    v.as_str()
        .unwrap_or_else(|| panic!("chaîne attendue, reçu {v}"))
}

fn dec_of(v: &Value) -> Decimal {
    txt(v)
        .parse()
        .unwrap_or_else(|e| panic!("{v} n'est pas un décimal : {e}"))
}

fn items(b: &Value) -> &Vec<Value> {
    b["chronology"]["items"].as_array().expect("items")
}

fn ouvertes(b: &Value) -> &Vec<Value> {
    b["openInvoices"].as_array().expect("openInvoices")
}

fn ouverte(b: &Value, invoice: i64) -> &Value {
    ouvertes(b)
        .iter()
        .find(|f| f["invoiceId"] == invoice)
        .unwrap_or_else(|| panic!("facture {invoice} absente de la liste : {b}"))
}

/// La clé d'une ligne de chronologie : nature, pièce, solde courant.
fn cle(l: &Value) -> (String, i64, String) {
    (
        txt(&l["kind"]).to_string(),
        l["documentId"].as_i64().unwrap(),
        txt(&l["runningBalance"]).to_string(),
    )
}

// ============================================================
// Montage
// ============================================================

/// La société du seed, ses trois natures de solde sur la charge `4000` et un
/// compte d'arrondi (l'arrondi à 5 centimes est actif par défaut).
async fn societe(pool: &MySqlPool) -> SeededCompany {
    let s = seed_accounting_company(pool).await.expect("seed");
    natures_et_arrondi(pool, &s).await;
    s
}

async fn natures_et_arrondi(pool: &MySqlPool, s: &SeededCompany) {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_discount_account_id = ?, \
         default_bank_fees_account_id = ?, default_bad_debt_account_id = ? WHERE company_id = ?",
    )
    .bind(s.accounts["4000"])
    .bind(s.accounts["4000"])
    .bind(s.accounts["4000"])
    .bind(s.company_id)
    .execute(pool)
    .await
    .expect("comptes de nature");
    designate_rounding_account(pool, s.company_id)
        .await
        .expect("compte d'arrondi");
}

/// Une seconde société, montée comme celle du seed (utilisateur `admin_b`).
async fn societe_b(pool: &MySqlPool) -> SeededCompany {
    let company_id = sqlx::query(
        "INSERT INTO companies (name, address, address_street, address_building, \
             address_postal_code, address_city, address_country, org_type, \
             accounting_language, instance_language) \
         VALUES ('Société B', 'Rue B 2\n1200 Genève', 'Rue B', '2', '1200', 'Genève', 'CH', \
             'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let user_id = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin_b', 'empreinte-factice-jamais-lue', 'Admin', TRUE, ?)",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let fiscal_year_id = sqlx::query(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice B', '2020-01-01', '2030-12-31', 'Open')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut accounts = HashMap::new();
    for (code, name, ty) in [
        ("1000", "Caisse B", "Asset"),
        ("1100", "Débiteurs B", "Asset"),
        ("2000", "Capital B", "Liability"),
        ("3000", "Ventes B", "Revenue"),
        ("4000", "Charges B", "Expense"),
    ] {
        let id = sqlx::query(
            "INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)",
        )
        .bind(company_id)
        .bind(code)
        .bind(name)
        .bind(ty)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
        accounts.insert(code, id);
    }
    sqlx::query(
        "INSERT INTO company_invoice_settings (company_id, default_receivable_account_id, \
         default_revenue_account_id, default_vat_payable_account_id, \
         default_vat_recoverable_account_id, default_sales_journal) \
         VALUES (?, ?, ?, ?, ?, 'Ventes')",
    )
    .bind(company_id)
    .bind(accounts["1100"])
    .bind(accounts["3000"])
    .bind(accounts["2000"])
    .bind(accounts["1000"])
    .execute(pool)
    .await
    .unwrap();
    // Les taux suisses : une facture refuse un taux absent à sa date (#395).
    kesh_db::repositories::vat_rates::seed_default_swiss_rates(pool, company_id)
        .await
        .unwrap();
    SeededCompany {
        company_id,
        fiscal_year_id,
        admin_user_id: user_id,
        changeme_user_id: user_id,
        accounts,
    }
}

async fn contact(pool: &MySqlPool, s: &SeededCompany, nom: &str, client: bool) -> i64 {
    contacts::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewContact {
            company_id: s.company_id,
            contact_type: ContactType::Entreprise,
            name: nom.into(),
            first_name: None,
            last_name: None,
            is_client: client,
            is_supplier: false,
            address: None,
            address_street: None,
            address_building: None,
            address_postal_code: None,
            address_city: None,
            address_country: None,
            email: None,
            phone: None,
            ide_number: None,
            client_number: None,
            default_payment_terms: None,
            default_payment_terms_days: None,
            language: None,
            salutation: Salutation::Neutre,
            vat_number: None,
        },
    )
    .await
    .expect("contact")
    .id
}

async fn brouillon(
    pool: &MySqlPool,
    s: &SeededCompany,
    contact: i64,
    date: NaiveDate,
    due: Option<NaiveDate>,
    montant: Decimal,
) -> i64 {
    invoices::create(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        NewInvoice {
            company_id: s.company_id,
            contact_id: contact,
            date,
            due_date: due,
            payment_terms: None,
            project_id: None,
            vat_rounding: Default::default(),
            reverse_charge: None,
            lines: vec![NewInvoiceLine {
                price_type: Default::default(),
                vat_code_id: None,
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation".into(),
                quantity: dec!(1),
                unit_price: montant,
                vat_rate: Decimal::ZERO,
            }],
        },
    )
    .await
    .expect("facture")
    .0
    .id
}

/// Une facture d'une ligne au taux zéro, validée.
async fn facture(
    pool: &MySqlPool,
    s: &SeededCompany,
    contact: i64,
    date: NaiveDate,
    due: Option<NaiveDate>,
    montant: Decimal,
) -> i64 {
    let id = brouillon(pool, s, contact, date, due, montant).await;
    invoices::validate_invoice(pool, s.company_id, id, Acteur::utilisateur(s.admin_user_id))
        .await
        .expect("validation");
    id
}

async fn version(pool: &MySqlPool, inv: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn regler(pool: &MySqlPool, s: &SeededCompany, inv: i64, montant: Decimal, le: NaiveDate) {
    let v = version(pool, inv).await;
    invoice_settlements_write::settle_invoice(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        s.company_id,
        inv,
        SettlementChoice::InternalAccount {
            account_id: s.accounts["1000"],
        },
        montant,
        le,
        v,
    )
    .await
    .expect("règlement");
}

async fn solder(
    pool: &MySqlPool,
    s: &SeededCompany,
    inv: i64,
    nature: SettlementWriteOffNature,
    le: NaiveDate,
) {
    let v = version(pool, inv).await;
    invoice_settlements_write::write_off_invoice(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        s.company_id,
        inv,
        nature,
        le,
        v,
    )
    .await
    .expect("solde d'un reste");
}

async fn avoir(pool: &MySqlPool, s: &SeededCompany, inv: i64, le: NaiveDate) -> (i64, String) {
    let a = credit_notes::create_credit_note(
        pool,
        NewCreditNote {
            company_id: s.company_id,
            invoice_id: inv,
            date: le,
        },
        Acteur::utilisateur(s.admin_user_id),
    )
    .await
    .expect("avoir");
    (
        a.credit_note.id,
        a.credit_note.credit_note_number.expect("numéro d'avoir"),
    )
}

/// Un rappel posé en SQL ; `envoye` : instant UTC naïf, tel que stocké.
async fn rappel(
    pool: &MySqlPool,
    s: &SeededCompany,
    inv: i64,
    niveau: i16,
    frais: Decimal,
    envoye: &str,
) -> i64 {
    sqlx::query(
        "INSERT INTO invoice_reminders (company_id, invoice_id, level_number, fee_amount, \
         sent_at, channel, subject, body) VALUES (?, ?, ?, ?, ?, 'manual', 'Rappel', 'Corps')",
    )
    .bind(s.company_id)
    .bind(inv)
    .bind(niveau)
    .bind(frais)
    .bind(naif(envoye))
    .execute(pool)
    .await
    .expect("rappel")
    .last_insert_id() as i64
}

async fn annuler_rappel(pool: &MySqlPool, id: i64) {
    sqlx::query("UPDATE invoice_reminders SET cancelled_at = '2026-06-01 10:00:00' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .unwrap();
}

/// Une facture « payée » d'avant la 0.12.1 : `paid_at` posé sans règlement.
async fn marquer_payee(pool: &MySqlPool, inv: i64) {
    sqlx::query("UPDATE invoices SET paid_at = '2026-11-01 12:00:00' WHERE id = ?")
        .bind(inv)
        .execute(pool)
        .await
        .unwrap();
}

/// Une facture sans lignes (donnée héritée) : TTC nul.
async fn sans_lignes(pool: &MySqlPool, inv: i64) {
    sqlx::query("DELETE FROM invoice_lines WHERE invoice_id = ?")
        .bind(inv)
        .execute(pool)
        .await
        .unwrap();
}

async fn numero(pool: &MySqlPool, inv: i64) -> String {
    sqlx::query_scalar("SELECT invoice_number FROM invoices WHERE id = ?")
        .bind(inv)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn audit_count(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

// ============================================================
// Le montage des AC 2, 3, 4 et 19
// ============================================================

struct Montage3 {
    s: SeededCompany,
    client: i64,
    heritee: Option<i64>,
    avoir_facture: i64,
    avoir_id: i64,
    /// Les factures attendues dans la liste, avec leur reste dû et leur statut.
    attendues: Vec<(i64, &'static str, &'static str)>,
}

/// Le montage de l'AC 3 : brouillon, annulée par avoir (arrondi non nul), payée à
/// reste dû nul, payée héritée à reste dû non nul (si `avec_heritee`), facture
/// d'une autre société et d'un autre contact, suspendue, sans lignes, reste dû
/// négatif hérité, les cinq tranches, échéance du jour, payées en partie (non
/// échue, échue), sans échéance.
///
/// **Totaux écrits à la main** : non échu 300 + 40 + 300 + 70 − 20 = 690 ;
/// 1-30 : 100 ; 31-60 : 120 ; 61-90 : 80 + 50 = 130 ; 90+ : 60 ; total 1100 ;
/// en retard 410. La payée héritée (100, échue depuis 40 jours) n'y entre pas.
async fn monter_ac3(pool: &MySqlPool, avec_heritee: bool) -> Montage3 {
    let s = societe(pool).await;
    let c = contact(pool, &s, "Dupont SA", true).await;
    let autre = contact(pool, &s, "Autre SA", true).await;

    brouillon(pool, &s, c, t(-5), Some(t(25)), dec!(777)).await;
    // 33.33 → arrondi à 33.35 : l'avoir recopie l'arrondi.
    let annulee = facture(pool, &s, c, t(-60), Some(t(-30)), dec!(33.33)).await;
    let (avoir_id, _) = avoir(pool, &s, annulee, t(-50)).await;
    let payee = facture(pool, &s, c, t(-40), Some(t(-10)), dec!(200)).await;
    regler(pool, &s, payee, dec!(200), t(-20)).await;
    let heritee = if avec_heritee {
        let h = facture(pool, &s, c, t(-70), Some(t(-40)), dec!(100)).await;
        marquer_payee(pool, h).await;
        Some(h)
    } else {
        None
    };
    let b = societe_b(pool).await;
    let cb = contact(pool, &b, "Dupont SA", true).await;
    facture(pool, &b, cb, t(-10), Some(t(-5)), dec!(4444)).await;
    facture(pool, &s, autre, t(-10), Some(t(5)), dec!(999)).await;
    let suspendue = facture(pool, &s, c, t(-75), Some(t(-45)), dec!(120)).await;
    let v = version(pool, suspendue).await;
    invoices::set_dunning_pause(
        pool,
        Acteur::utilisateur(s.admin_user_id),
        suspendue,
        s.company_id,
        v,
        true,
        Some("litige".into()),
    )
    .await
    .expect("pause");
    let vide = facture(pool, &s, c, t(-20), Some(t(-10)), dec!(10)).await;
    sans_lignes(pool, vide).await;
    let negative = facture(pool, &s, c, t(-5), Some(t(15)), dec!(50)).await;
    regler(pool, &s, negative, dec!(30), t(-2)).await;
    sqlx::query("UPDATE invoice_settlements SET amount = 70 WHERE invoice_id = ?")
        .bind(negative)
        .execute(pool)
        .await
        .unwrap();
    let non_echue = facture(pool, &s, c, t(-20), Some(t(10)), dec!(300)).await;
    let j10 = facture(pool, &s, c, t(-40), Some(t(-10)), dec!(100)).await;
    let j75 = facture(pool, &s, c, t(-105), Some(t(-75)), dec!(80)).await;
    let j120 = facture(pool, &s, c, t(-150), Some(t(-120)), dec!(60)).await;
    let du_jour = facture(pool, &s, c, t(-30), Some(t(0)), dec!(40)).await;
    let partielle = facture(pool, &s, c, t(-10), Some(t(20)), dec!(500)).await;
    regler(pool, &s, partielle, dec!(200), t(-5)).await;
    let partielle_echue = facture(pool, &s, c, t(-103), Some(t(-73)), dec!(250)).await;
    regler(pool, &s, partielle_echue, dec!(200), t(-90)).await;
    let sans_echeance = facture(pool, &s, c, t(-5), None, dec!(70)).await;

    Montage3 {
        s,
        client: c,
        heritee,
        avoir_facture: annulee,
        avoir_id,
        attendues: vec![
            (suspendue, "120.0000", "overdue"),
            (negative, "-20.0000", "partial"),
            (non_echue, "300.0000", "unpaid"),
            (j10, "100.0000", "overdue"),
            (j75, "80.0000", "overdue"),
            (j120, "60.0000", "overdue"),
            (du_jour, "40.0000", "unpaid"),
            (partielle, "300.0000", "partial"),
            (partielle_echue, "50.0000", "partialOverdue"),
            (sans_echeance, "70.0000", "unpaid"),
        ],
    }
}

/// AC 2, 3, 19 et l'écart de l'AC 4 — la liste explique le solde, contre des
/// valeurs écrites à la main ; la route rend, au texte, la ligne de la balance
/// âgée (plomberie) ; l'échéancier du contact (extracteur distinct) concorde ; la
/// payée héritée est absente de la liste et du solde, et le dernier solde courant
/// s'en écarte exactement de son reste dû. *Mutations M1, M2, M3, M16.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac3_la_liste_explique_le_solde(pool: MySqlPool) {
    let m = monter_ac3(&pool, true).await;
    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&m.s);
    let b = app.compte(&jwt, m.client, "limit=200").await;

    // AC 3 — les totaux écrits à la main.
    assert_eq!(b["asOf"], "2026-12-13");
    let bal = &b["balance"];
    assert_eq!(txt(&bal["notDue"]), "690.0000", "{b}");
    assert_eq!(txt(&bal["days1To30"]), "100.0000");
    assert_eq!(
        txt(&bal["days31To60"]),
        "120.0000",
        "la payée héritée n'y entre pas"
    );
    assert_eq!(txt(&bal["days61To90"]), "130.0000");
    assert_eq!(txt(&bal["daysOver90"]), "60.0000");
    assert_eq!(txt(&bal["total"]), "1100.0000");
    assert_eq!(txt(&b["overdueTotal"]), "410.0000");

    // La liste : exactement les dix factures attendues, chacune à son reste dû
    // et à son statut ; Σ amountDue = total, Σ des en retard = overdueTotal.
    let liste = ouvertes(&b);
    assert_eq!(liste.len(), m.attendues.len(), "{b}");
    for (id, du, statut) in &m.attendues {
        let f = ouverte(&b, *id);
        assert_eq!(txt(&f["amountDue"]), *du, "facture {id}");
        assert_eq!(f["status"], *statut, "facture {id}");
    }
    let somme = |filtre: &dyn Fn(&str) -> bool| -> Decimal {
        liste
            .iter()
            .filter(|f| filtre(f["status"].as_str().unwrap()))
            .map(|f| dec_of(&f["amountDue"]))
            .sum()
    };
    assert_eq!(somme(&|_| true), dec_of(&bal["total"]));
    assert_eq!(
        somme(&|s| s == "overdue" || s == "partialOverdue"),
        dec_of(&b["overdueTotal"])
    );
    assert_eq!(
        somme(&|s| s != "overdue" && s != "partialOverdue"),
        dec_of(&bal["notDue"])
    );
    let heritee = m.heritee.unwrap();
    assert!(
        liste.iter().all(|f| f["invoiceId"] != heritee),
        "la payée héritée est absente"
    );

    // AC 2 — plomberie : la même ligne, au texte, que la balance âgée.
    let (s, aged) = app
        .get(Some(&jwt), "/api/v1/reports/aged-receivables")
        .await;
    assert_eq!(s, 200, "{aged}");
    let ligne = aged["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["contactId"] == m.client)
        .expect("ligne du client à la balance âgée");
    for champ in [
        "notDue",
        "days1To30",
        "days31To60",
        "days61To90",
        "daysOver90",
        "total",
    ] {
        assert_eq!(bal[champ], ligne[champ], "champ {champ}");
    }

    // AC 19 — l'échéancier du contact (extracteur distinct) concorde, au texte.
    let (s, ech) = app
        .get(
            Some(&jwt),
            &format!("/api/v1/invoices/due-dates?contactId={}", m.client),
        )
        .await;
    assert_eq!(s, 200, "{ech}");
    assert_eq!(ech["summary"]["unpaidTotal"], bal["total"], "{ech}");
    assert_eq!(ech["summary"]["overdueTotal"], b["overdueTotal"], "{ech}");

    // AC 4 (écart documenté) — avec la payée héritée, le dernier solde courant
    // s'écarte du solde exactement de son reste dû (100).
    let plus_recent = &items(&b)[0];
    assert_eq!(
        txt(&plus_recent["runningBalance"]),
        "1200.0000",
        "{plus_recent}"
    );
}

/// AC 4 — sans la payée héritée, la chronologie aboutit au solde ; le sens `asc`
/// rend la séquence exactement inverse (mêmes soldes par pièce) ; la première
/// ligne d'une page 2 porte le solde qu'elle a sur la chronologie entière ; la
/// facture annulée par un avoir, à arrondi non nul, contribue `+33.35` puis
/// `−33.35`. *Mutations M4, M5.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac4_la_chronologie_aboutit_au_solde(pool: MySqlPool) {
    let m = monter_ac3(&pool, false).await;
    let arrondi: Decimal = sqlx::query_scalar("SELECT rounding_amount FROM invoices WHERE id = ?")
        .bind(m.avoir_facture)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(arrondi, dec!(0.02), "montage : arrondi non nul");
    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&m.s);

    let desc = app.compte(&jwt, m.client, "limit=200").await;
    assert_eq!(desc["chronology"]["order"], "desc");
    let d = items(&desc);
    assert_eq!(
        desc["chronology"]["total"].as_u64().unwrap() as usize,
        d.len()
    );
    assert_eq!(
        txt(&d[0]["runningBalance"]),
        "1100.0000",
        "le plus récent = le solde"
    );
    assert_eq!(d[0]["runningBalance"], desc["balance"]["total"]);

    let asc = app.compte(&jwt, m.client, "limit=200&order=asc").await;
    let mut inverse: Vec<_> = items(&asc).iter().map(cle).collect();
    inverse.reverse();
    assert_eq!(
        inverse,
        d.iter().map(cle).collect::<Vec<_>>(),
        "asc = desc retourné"
    );

    let page2 = app.compte(&jwt, m.client, "limit=5&offset=5").await;
    assert_eq!(
        cle(&items(&page2)[0]),
        cle(&d[5]),
        "page 2 : solde de la chronologie entière"
    );
    assert_eq!(page2["chronology"]["offset"], 5);

    let cn = d
        .iter()
        .find(|l| l["kind"] == "creditNote")
        .expect("ligne d'avoir");
    assert_eq!(cn["documentId"], m.avoir_id);
    assert_eq!(txt(&cn["amount"]), "-33.3500");
    let inv = d
        .iter()
        .find(|l| l["kind"] == "invoice" && l["documentId"] == m.avoir_facture)
        .expect("facture annulée");
    assert_eq!(txt(&inv["amount"]), "33.3500", "arrondi compris");
}

/// AC 5 — natures et signes, à la route : règlement partiel puis solde, solde
/// d'un reste `discount` et `bank_fees` (snake_case), avoir (numéro de l'avoir,
/// net nul), deux rappels dont un annulé, un brouillon ; un **règlement groupé
/// avec écart** : chaque règlement porte le reste dû entier de sa facture, l'écart
/// n'y figure pas (Q4) ; un rappel envoyé à 23 h 30 UTC est daté du jour suisse
/// suivant **et** rangé après le règlement de ce jour. *Mutations M6, M7, M17b.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac5_natures_signes_et_reglement_groupe(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let f1 = facture(
        &pool,
        &s,
        c,
        jour(2026, 3, 1),
        Some(jour(2026, 3, 31)),
        dec!(300),
    )
    .await;
    regler(&pool, &s, f1, dec!(100), jour(2026, 3, 5)).await;
    regler(&pool, &s, f1, dec!(200), jour(2026, 3, 10)).await;
    let f2 = facture(
        &pool,
        &s,
        c,
        jour(2026, 3, 2),
        Some(jour(2026, 4, 1)),
        dec!(200),
    )
    .await;
    regler(&pool, &s, f2, dec!(150), jour(2026, 3, 6)).await;
    solder(
        &pool,
        &s,
        f2,
        SettlementWriteOffNature::Discount,
        jour(2026, 3, 7),
    )
    .await;
    let f3 = facture(
        &pool,
        &s,
        c,
        jour(2026, 3, 3),
        Some(jour(2026, 4, 2)),
        dec!(100),
    )
    .await;
    regler(&pool, &s, f3, dec!(90), jour(2026, 3, 8)).await;
    solder(
        &pool,
        &s,
        f3,
        SettlementWriteOffNature::BankFees,
        jour(2026, 3, 9),
    )
    .await;
    let f4 = facture(
        &pool,
        &s,
        c,
        jour(2026, 3, 4),
        Some(jour(2026, 4, 3)),
        dec!(80),
    )
    .await;
    let (avoir_id, avoir_no) = avoir(&pool, &s, f4, jour(2026, 3, 12)).await;
    let f5 = facture(
        &pool,
        &s,
        c,
        jour(2026, 3, 5),
        Some(jour(2026, 4, 4)),
        dec!(120),
    )
    .await;
    // 2026-11-20 23:30 UTC = 2026-11-21 00:30 à Zurich (heure d'hiver).
    let r1 = rappel(&pool, &s, f5, 1, dec!(10), "2026-11-20 23:30:00").await;
    let r2 = rappel(&pool, &s, f5, 2, dec!(20), "2026-11-25 10:00:00").await;
    annuler_rappel(&pool, r2).await;
    regler(&pool, &s, f5, dec!(20), jour(2026, 11, 21)).await;
    brouillon(&pool, &s, c, jour(2026, 3, 6), None, dec!(777)).await;

    // Règlement groupé : 150 + 250 réglées par un virement de 398, l'écart de
    // −2.00 au compte 4000.
    let f6 = facture(
        &pool,
        &s,
        c,
        jour(2026, 10, 1),
        Some(jour(2026, 10, 31)),
        dec!(150),
    )
    .await;
    let f7 = facture(
        &pool,
        &s,
        c,
        jour(2026, 10, 1),
        Some(jour(2026, 10, 31)),
        dec!(250),
    )
    .await;
    let ledger = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, '1020', 'Banque groupée', 'Asset')",
    )
    .bind(s.company_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let bank = sqlx::query(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, journal_account_id) \
         VALUES (?, 'Banque test', 'CH9300762011623852957', ?)",
    )
    .bind(s.company_id)
    .bind(ledger)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let import = sqlx::query(
        "INSERT INTO bank_imports (company_id, bank_account_id, filename, file_hash, \
         source_format, period_from, period_to, imported_by_user_id) \
         VALUES (?, ?, 'test.xml', SHA2(UUID(), 256), 'camt053', '2026-10-05', '2026-10-05', ?)",
    )
    .bind(s.company_id)
    .bind(bank)
    .bind(s.admin_user_id)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let bt = sqlx::query(
        "INSERT INTO bank_transactions (company_id, import_id, bank_account_id, booking_date, \
         amount, currency, details) VALUES (?, ?, ?, '2026-10-05', 398, 'CHF', 'virement groupé')",
    )
    .bind(s.company_id)
    .bind(import)
    .bind(bank)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let mut tx = pool.begin().await.unwrap();
    let groupe = grouped_settlements::settle_invoices_in_tx(
        &mut tx,
        s.company_id,
        bank,
        bt,
        &[f6, f7],
        Some(s.accounts["4000"]),
        1,
        Acteur::utilisateur(s.admin_user_id),
        aujourd_hui(),
    )
    .await
    .expect("aucune erreur de base");
    assert!(
        groupe.is_ok(),
        "règlement groupé refusé : {:?}",
        groupe.err()
    );
    tx.commit().await.unwrap();

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let b = app.compte(&admin_jwt(&s), c, "limit=200&order=asc").await;
    let l = items(&b);
    let de = |kind: &str| -> Vec<&Value> { l.iter().filter(|x| x["kind"] == kind).collect() };

    // Factures : +TTC, l'annulée par avoir comprise, sans le brouillon.
    let inv = de("invoice");
    assert_eq!(inv.len(), 7, "{b}");
    assert!(inv.iter().all(|x| dec_of(&x["amount"]) > Decimal::ZERO));
    assert!(inv.iter().all(|x| x["number"] == x["invoiceNumber"]));

    // Règlements : −amount ; ceux du groupe portent le reste dû entier.
    let reg = de("settlement");
    let montant_de = |inv_id: i64| -> Vec<String> {
        reg.iter()
            .filter(|x| x["invoiceId"] == inv_id)
            .map(|x| txt(&x["amount"]).to_string())
            .collect()
    };
    assert_eq!(montant_de(f1), ["-100.0000", "-200.0000"]);
    assert_eq!(
        montant_de(f6),
        ["-150.0000"],
        "reste dû entier, non la part virée"
    );
    assert_eq!(montant_de(f7), ["-250.0000"]);
    assert!(reg.iter().all(|x| x["writeOffNature"].is_null()));

    // Soldes d'un reste : nature stockée, snake_case.
    let wo = de("writeOff");
    assert_eq!(wo.len(), 2);
    let natures: Vec<(&Value, &Value)> = wo
        .iter()
        .map(|x| (&x["invoiceId"], &x["writeOffNature"]))
        .collect();
    assert!(
        natures.contains(&(&Value::from(f2), &Value::from("discount"))),
        "{natures:?}"
    );
    assert!(
        natures.contains(&(&Value::from(f3), &Value::from("bank_fees"))),
        "{natures:?}"
    );
    assert!(wo.iter().all(|x| dec_of(&x["amount"]) < Decimal::ZERO));

    // Avoir : son numéro, la facture touchée, −TTC.
    let cn = de("creditNote");
    assert_eq!(cn.len(), 1);
    assert_eq!(cn[0]["documentId"], avoir_id);
    assert_eq!(cn[0]["number"], avoir_no.as_str());
    assert_eq!(cn[0]["invoiceNumber"], numero(&pool, f4).await.as_str());
    assert_eq!(txt(&cn[0]["amount"]), "-80.0000");

    // Rappel : un seul (l'annulé absent), sans montant, frais et niveau, daté du
    // jour suisse, rangé après le règlement de ce jour, sans effet sur le solde.
    let rap = de("reminder");
    assert_eq!(rap.len(), 1);
    assert_eq!(rap[0]["documentId"], r1);
    assert!(rap[0]["amount"].is_null());
    assert_eq!(rap[0]["feeAmount"], "10.00");
    assert_eq!(rap[0]["levelNumber"], 1);
    assert_eq!(rap[0]["date"], "2026-11-21", "jour suisse de 23 h 30 UTC");
    let i_rap = l.iter().position(|x| x["kind"] == "reminder").unwrap();
    let i_reg = l
        .iter()
        .position(|x| x["kind"] == "settlement" && x["date"] == "2026-11-21")
        .expect("règlement du 21 novembre");
    assert!(
        i_reg < i_rap,
        "le règlement du même jour suisse passe avant le rappel"
    );
    assert_eq!(l[i_rap]["runningBalance"], l[i_rap - 1]["runningBalance"]);
    assert_eq!(l[i_rap - 1]["documentId"], l[i_reg]["documentId"]);

    // Le solde courant aboutit au solde : seul F5 reste dû (100).
    assert_eq!(txt(&b["balance"]["total"]), "100.0000");
    assert_eq!(l.last().unwrap()["runningBalance"], b["balance"]["total"]);
}

/// AC 6 — à la route : facture, avoir et règlement du même jour rangés
/// `invoice`, `creditNote`, `settlement` ; aucun solde courant négatif dû à
/// l'ordre ; un règlement daté de la veille de sa facture passe avant elle, avec
/// un solde courant négatif. *Mutation M13.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac6_ordre_a_date_egale_par_la_route(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let x = t(-30);
    let a = facture(&pool, &s, c, x, Some(x + Duration::days(30)), dec!(100)).await;
    avoir(&pool, &s, a, x).await;
    let b = facture(&pool, &s, c, x, Some(x + Duration::days(30)), dec!(50)).await;
    regler(&pool, &s, b, dec!(50), x).await;
    let cc = facture(&pool, &s, c, x + Duration::days(5), None, dec!(80)).await;
    regler(&pool, &s, cc, dec!(80), x + Duration::days(5)).await;
    sqlx::query("UPDATE invoice_settlements SET settled_on = ? WHERE invoice_id = ?")
        .bind(x + Duration::days(4))
        .bind(cc)
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let r = app.compte(&admin_jwt(&s), c, "order=asc").await;
    let l = items(&r);
    let ordre: Vec<(String, String)> = l
        .iter()
        .map(|x| {
            (
                txt(&x["kind"]).to_string(),
                txt(&x["runningBalance"]).to_string(),
            )
        })
        .collect();
    let attendu: Vec<(String, String)> = [
        ("invoice", "100.0000"),
        ("invoice", "150.0000"),
        ("creditNote", "50.0000"),
        ("settlement", "0.0000"),
        ("settlement", "-80.0000"),
        ("invoice", "0.0000"),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    assert_eq!(ordre, attendu, "{r}");
}

/// AC 7 — les statuts et les jours de retard, dérivés au serveur.
/// *Mutations M3, M8, M19, M20.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac7_statuts_et_jours_de_retard(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let unpaid = facture(&pool, &s, c, t(-10), Some(t(1)), dec!(100)).await;
    let overdue = facture(&pool, &s, c, t(-31), Some(t(-1)), dec!(110)).await;
    let partial = facture(&pool, &s, c, t(-10), Some(t(1)), dec!(120)).await;
    regler(&pool, &s, partial, dec!(20), t(-2)).await;
    let partial_overdue = facture(&pool, &s, c, t(-103), Some(t(-73)), dec!(130)).await;
    regler(&pool, &s, partial_overdue, dec!(30), t(-60)).await;
    let fees_paid = facture(&pool, &s, c, t(-50), Some(t(-20)), dec!(140)).await;
    rappel(&pool, &s, fees_paid, 1, dec!(5), "2026-11-25 09:00:00").await;
    rappel(&pool, &s, fees_paid, 2, dec!(10), "2026-12-05 09:00:00").await;
    regler(&pool, &s, fees_paid, dec!(140), t(-3)).await;
    let legacy = facture(&pool, &s, c, t(-70), Some(t(-40)), dec!(100)).await;
    rappel(&pool, &s, legacy, 1, dec!(10), "2026-11-15 09:00:00").await;
    marquer_payee(&pool, legacy).await;
    let today = facture(&pool, &s, c, t(-30), Some(t(0)), dec!(150)).await;
    let no_due = facture(&pool, &s, c, t(-30), None, dec!(160)).await;
    let zero_fees = facture(&pool, &s, c, t(-40), Some(t(-10)), dec!(10)).await;
    sans_lignes(&pool, zero_fees).await;
    rappel(&pool, &s, zero_fees, 1, dec!(5), "2026-12-01 09:00:00").await;

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let b = app.compte(&admin_jwt(&s), c, "").await;
    let cas: [(i64, &str, &str, Value); 9] = [
        (unpaid, "unpaid", "100.0000", Value::Null),
        (overdue, "overdue", "110.0000", Value::from(1)),
        (partial, "partial", "100.0000", Value::Null),
        (
            partial_overdue,
            "partialOverdue",
            "100.0000",
            Value::from(73),
        ),
        (fees_paid, "feesDue", "0.0000", Value::Null),
        (legacy, "feesDue", "0.0000", Value::Null),
        (today, "unpaid", "150.0000", Value::Null),
        (no_due, "unpaid", "160.0000", Value::Null),
        (zero_fees, "feesDue", "0.0000", Value::Null),
    ];
    assert_eq!(ouvertes(&b).len(), cas.len(), "{b}");
    for (id, statut, du, jours) in cas {
        let f = ouverte(&b, id);
        assert_eq!(f["status"], statut, "facture {id} : {f}");
        assert_eq!(txt(&f["amountDue"]), du, "facture {id} : {f}");
        assert_eq!(f["daysOverdue"], jours, "facture {id} : {f}");
    }
    assert_eq!(txt(&ouverte(&b, legacy)["unpaidFees"]), "10.00");
    assert_eq!(txt(&ouverte(&b, fees_paid)["unpaidFees"]), "15.00");
}

/// AC 8 — les frais de rappel, contre le littéral `"20.00"`, confrontés à la
/// fiche de facture (forme scalaire, extracteur distinct) ; `unpaidFees` = Σ,
/// `totalToClaim` = solde + frais ; le solde n'inclut jamais les frais.
/// *Mutations M9, M10.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac8_frais_de_rappel(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let f = facture(
        &pool,
        &s,
        c,
        jour(2026, 3, 1),
        Some(jour(2026, 3, 31)),
        dec!(500),
    )
    .await;
    rappel(&pool, &s, f, 1, dec!(10.00), "2026-04-10 09:00:00").await;
    rappel(&pool, &s, f, 2, dec!(20.00), "2026-04-20 09:00:00").await;
    rappel(&pool, &s, f, 2, dec!(15.00), "2026-04-21 09:00:00").await;
    let r3 = rappel(&pool, &s, f, 3, dec!(30.00), "2026-04-30 09:00:00").await;
    annuler_rappel(&pool, r3).await;
    regler(&pool, &s, f, dec!(100), jour(2026, 5, 2)).await;
    sqlx::query("UPDATE invoice_settlements SET fee_amount = 5.00 WHERE invoice_id = ?")
        .bind(f)
        .execute(&pool)
        .await
        .unwrap();

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&s);
    let b = app.compte(&jwt, c, "").await;
    assert_eq!(
        txt(&ouverte(&b, f)["unpaidFees"]),
        "20.00",
        "10.00 + 15.00 − 5.00"
    );
    let (st, fiche) = app.get(Some(&jwt), &format!("/api/v1/invoices/{f}")).await;
    assert_eq!(st, 200, "{fiche}");
    assert_eq!(
        fiche["unpaidReminderFees"],
        ouverte(&b, f)["unpaidFees"],
        "{fiche}"
    );
    assert_eq!(txt(&b["unpaidFees"]), "20.00");
    assert_eq!(
        txt(&b["balance"]["total"]),
        "400.0000",
        "les frais hors du solde"
    );
    assert_eq!(txt(&b["totalToClaim"]), "420.0000");
    let reg: Vec<&Value> = items(&b)
        .iter()
        .filter(|x| x["kind"] == "settlement")
        .collect();
    assert_eq!(
        reg[0]["feeAmount"], "5.00",
        "part de frais encaissée par ce règlement"
    );

    // Un rappel de plus : les frais montent, le solde ne bouge pas.
    rappel(&pool, &s, f, 4, dec!(7.00), "2026-06-10 09:00:00").await;
    let b2 = app.compte(&jwt, c, "").await;
    assert_eq!(txt(&b2["unpaidFees"]), "27.00");
    assert_eq!(b2["balance"]["total"], b["balance"]["total"]);
    assert_eq!(txt(&b2["totalToClaim"]), "427.0000");
}

/// AC 9 — une facture payée dont des frais restent dus figure à la liste
/// (`feesDue`, `amountDue = "0.0000"`) ; payée à frais encaissés, ou sans rappel :
/// absente ; le solde n'en change pas. *Mutation M11.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac9_payee_avec_frais_dus(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let dus = facture(&pool, &s, c, t(-60), Some(t(-30)), dec!(100)).await;
    rappel(&pool, &s, dus, 1, dec!(10), "2026-11-20 09:00:00").await;
    regler(&pool, &s, dus, dec!(100), t(-5)).await;
    let encaisses = facture(&pool, &s, c, t(-60), Some(t(-30)), dec!(200)).await;
    rappel(&pool, &s, encaisses, 1, dec!(10), "2026-11-20 09:00:00").await;
    regler(&pool, &s, encaisses, dec!(200), t(-5)).await;
    sqlx::query("UPDATE invoice_settlements SET fee_amount = 10.00 WHERE invoice_id = ?")
        .bind(encaisses)
        .execute(&pool)
        .await
        .unwrap();
    let sans = facture(&pool, &s, c, t(-60), Some(t(-30)), dec!(300)).await;
    regler(&pool, &s, sans, dec!(300), t(-5)).await;

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let b = app.compte(&admin_jwt(&s), c, "").await;
    let liste = ouvertes(&b);
    assert_eq!(liste.len(), 1, "{b}");
    assert_eq!(liste[0]["invoiceId"], dus);
    assert_eq!(liste[0]["status"], "feesDue");
    assert_eq!(txt(&liste[0]["amountDue"]), "0.0000");
    assert_eq!(txt(&b["balance"]["total"]), "0.0000");
    assert_eq!(txt(&b["unpaidFees"]), "10.00");
    assert_eq!(txt(&b["totalToClaim"]), "10.0000");
}

/// AC 10 — la pagination de la chronologie (120 pièces) et la liste entière
/// (60 factures ouvertes). *Mutation M14.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac10_pagination(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    for i in 0..60 {
        let f = facture(&pool, &s, c, t(-100 + i), Some(t(-70 + i)), dec!(10)).await;
        rappel(&pool, &s, f, 1, dec!(1), "2026-12-01 09:00:00").await;
    }
    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&s);

    let b = app.compte(&jwt, c, "").await;
    let ch = &b["chronology"];
    assert_eq!(ch["total"], 120);
    assert_eq!(ch["limit"], 50);
    assert_eq!(ch["offset"], 0);
    assert_eq!(ch["order"], "desc");
    assert_eq!(items(&b).len(), 50);
    assert_eq!(ouvertes(&b).len(), 60, "la liste n'est pas paginée");

    let b = app.compte(&jwt, c, "limit=0").await;
    assert_eq!(b["chronology"]["limit"], 1);
    assert_eq!(items(&b).len(), 1);
    let b = app.compte(&jwt, c, "limit=500").await;
    assert_eq!(b["chronology"]["limit"], 200, "ramené à 200");
    assert_eq!(items(&b).len(), 120);
    let b = app.compte(&jwt, c, "offset=-3").await;
    assert_eq!(b["chronology"]["offset"], 0);
    let b = app.compte(&jwt, c, "offset=500").await;
    assert_eq!(items(&b).len(), 0);
    assert_eq!(b["chronology"]["total"], 120);

    let (st, err) = app
        .get(
            Some(&jwt),
            &format!("/api/v1/contacts/{c}/account?order=zzz"),
        )
        .await;
    assert_eq!(st, 400, "{err}");
    assert_eq!(err["error"]["code"], "VALIDATION_ERROR", "{err}");
}

/// AC 11 — contact absent ou d'une autre société : `404`, même corps ; non client,
/// archivé : `200` ; client sans facture : compte à zéro, à l'échelle fixée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac11_contact_404_et_200(pool: MySqlPool) {
    let s = societe(&pool).await;
    let b = societe_b(&pool).await;
    let de_b = contact(&pool, &b, "Dupont SA", true).await;
    let non_client = contact(&pool, &s, "Fournisseur SA", false).await;
    facture(&pool, &s, non_client, t(-10), Some(t(5)), dec!(90)).await;
    // Depuis la 72-6b, valider une facture pose le rôle client (#2083) : un « non client »
    // porteur de factures vient des données d'avant cette règle (base ancienne, ou sauvegarde
    // ancienne restaurée). On le reconstitue ainsi, pour garder le cas de l'AC 11.
    sqlx::query("UPDATE contacts SET is_client = FALSE WHERE id = ?")
        .bind(non_client)
        .execute(&pool)
        .await
        .unwrap();
    let archive = contact(&pool, &s, "Ancien SA", true).await;
    facture(&pool, &s, archive, t(-10), Some(t(5)), dec!(45)).await;
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    let vide = contact(&pool, &s, "Nouveau SA", true).await;

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&s);
    let (st, absent) = app
        .get(Some(&jwt), "/api/v1/contacts/999999999/account")
        .await;
    assert_eq!(st, 404);
    assert_eq!(absent["error"]["code"], "NOT_FOUND", "{absent}");
    let (st, autre) = app
        .get(Some(&jwt), &format!("/api/v1/contacts/{de_b}/account"))
        .await;
    assert_eq!(st, 404, "contact d'une autre société");
    assert_eq!(autre, absent, "même corps : aucune fuite d'existence");

    let nc = app.compte(&jwt, non_client, "").await;
    assert_eq!(nc["contact"]["isClient"], false);
    assert_eq!(nc["contact"]["name"], "Fournisseur SA");
    assert_eq!(txt(&nc["balance"]["total"]), "90.0000");
    assert_eq!(ouvertes(&nc).len(), 1);

    let ar = app.compte(&jwt, archive, "").await;
    assert_eq!(ar["contact"]["active"], false);
    assert_eq!(txt(&ar["balance"]["total"]), "45.0000");

    let z = app.compte(&jwt, vide, "").await;
    assert_eq!(z["contact"]["id"], vide);
    assert_eq!(z["contact"]["isClient"], true);
    assert_eq!(z["contact"]["isSupplier"], false);
    assert!(z["contact"]["clientNumber"].is_null());
    for champ in [
        "notDue",
        "days1To30",
        "days31To60",
        "days61To90",
        "daysOver90",
        "total",
    ] {
        assert_eq!(txt(&z["balance"][champ]), "0.0000", "champ {champ}");
    }
    assert_eq!(txt(&z["overdueTotal"]), "0.0000");
    assert_eq!(txt(&z["totalToClaim"]), "0.0000");
    assert_eq!(txt(&z["unpaidFees"]), "0.00");
    assert!(ouvertes(&z).is_empty());
    assert!(items(&z).is_empty());
    assert_eq!(z["chronology"]["total"], 0);
}

/// AC 12 — deux sociétés, deux clients de même nom, identifiants de factures
/// imbriqués : le compte de l'un ne lit rien de l'autre, frais compris ; le
/// jeton de A et un contact de B : `404`. *Mutation M12.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac12_isolement_de_societe(pool: MySqlPool) {
    let a = societe(&pool).await;
    let b = societe_b(&pool).await;
    let ca = contact(&pool, &a, "Martin SA", true).await;
    let cb = contact(&pool, &b, "Martin SA", true).await;
    let a1 = facture(&pool, &a, ca, t(-40), Some(t(-10)), dec!(100)).await;
    let b1 = facture(&pool, &b, cb, t(-40), Some(t(-10)), dec!(1000)).await;
    let a2 = facture(&pool, &a, ca, t(-30), Some(t(5)), dec!(200)).await;
    let b2 = facture(&pool, &b, cb, t(-30), Some(t(5)), dec!(2000)).await;
    assert!(a1 < b1 && b1 < a2 && a2 < b2, "identifiants imbriqués");
    rappel(&pool, &b, b1, 1, dec!(50), "2026-12-01 09:00:00").await;
    regler(&pool, &b, b2, dec!(500), t(-3)).await;

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&a);
    let r = app.compte(&jwt, ca, "").await;
    let ids: Vec<i64> = ouvertes(&r)
        .iter()
        .map(|f| f["invoiceId"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![a1, a2]);
    assert!(
        items(&r)
            .iter()
            .all(|l| l["invoiceId"] == a1 || l["invoiceId"] == a2)
    );
    assert_eq!(
        items(&r).len(),
        2,
        "deux factures, ni rappel ni règlement de B"
    );
    assert_eq!(txt(&r["unpaidFees"]), "0.00");
    assert_eq!(txt(&r["balance"]["total"]), "300.0000");

    let (st, _) = app
        .get(Some(&jwt), &format!("/api/v1/contacts/{cb}/account"))
        .await;
    assert_eq!(st, 404, "IDOR : le jeton de A et le contact de B");
}

/// AC 13 et 14 — tous les rôles et les clés `read` lisent ; la clé d'une autre
/// société reçoit `404` ; sans jeton, `401` ; aucune trace d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac13_droits_et_aucune_trace(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    facture(&pool, &s, c, t(-10), Some(t(5)), dec!(90)).await;
    let mut ids = Vec::new();
    for (nom, role) in [
        ("lecteur", Role::Consultation),
        ("comptable", Role::Comptable),
    ] {
        ids.push(
            users::create(
                &pool,
                NewUser {
                    username: nom.into(),
                    password_hash: "empreinte-factice-jamais-lue".into(),
                    role,
                    active: true,
                    company_id: s.company_id,
                    email: None,
                },
            )
            .await
            .unwrap()
            .id,
        );
    }
    let cle = |company_id: i64, user_id: i64| {
        let pool = pool.clone();
        async move {
            let (token, key_hash) = kesh_api::auth::api_key::generate_pat();
            let mut tx = pool.begin().await.unwrap();
            api_keys::create_in_tx(
                &mut tx,
                NewApiKey {
                    company_id,
                    created_by_user_id: user_id,
                    name: "lecture".into(),
                    key_hash,
                    scope: ApiKeyScope::Read,
                    expires_at: None,
                },
            )
            .await
            .unwrap();
            tx.commit().await.unwrap();
            token
        }
    };
    let cle_a = cle(s.company_id, s.admin_user_id).await;
    let b = societe_b(&pool).await;
    let cle_b = cle(b.company_id, b.admin_user_id).await;

    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let chemin = format!("/api/v1/contacts/{c}/account");
    let (st, _) = app.get(None, &chemin).await;
    assert_eq!(st, 401);

    let avant = audit_count(&pool).await;
    for jeton in [
        forge_jwt(ids[0], "Consultation", s.company_id),
        forge_jwt(ids[1], "Comptable", s.company_id),
        admin_jwt(&s),
        cle_a,
    ] {
        let r = app.compte(&jeton, c, "").await;
        assert_eq!(txt(&r["balance"]["total"]), "90.0000");
    }
    assert_eq!(audit_count(&pool).await, avant, "aucune trace d'audit");
    let (st, _) = app.get(Some(&cle_b), &chemin).await;
    assert_eq!(st, 404, "clé read d'une autre société");
}

/// AC 15 — un arrondi à 5 centimes figure dans le TTC et le reste dû ; le TTC
/// de la route est celui de la fiche de facture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac15_arrondi_et_montants(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let f = facture(&pool, &s, c, t(-10), Some(t(5)), dec!(33.33)).await;
    let app = spawn_app(pool.clone(), instant(MIDI)).await;
    let jwt = admin_jwt(&s);
    let b = app.compte(&jwt, c, "").await;
    let l = ouverte(&b, f);
    assert_eq!(txt(&l["total"]), "33.3500");
    assert_eq!(txt(&l["amountDue"]), "33.3500");
    assert_eq!(txt(&l["settled"]), "0.0000");
    assert_eq!(txt(&l["unpaidFees"]), "0.00");
    let (st, fiche) = app.get(Some(&jwt), &format!("/api/v1/invoices/{f}")).await;
    assert_eq!(st, 200);
    assert_eq!(dec_of(&fiche["totalTtc"]), dec_of(&l["total"]), "{fiche}");
}

/// AC 16 — la date du compte est le jour de Zurich : 23 h 30 UTC le jour de
/// l'échéance `E` est déjà `E + 1` (échue d'un jour) ; 22 h 30 UTC, en hiver,
/// est encore `E` (échéance du jour, non échue). *Mutation M17a.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ac16_date_du_jour_de_zurich(pool: MySqlPool) {
    let s = societe(&pool).await;
    let c = contact(&pool, &s, "Dupont SA", true).await;
    let e = jour(2026, 12, 10);
    let f = facture(&pool, &s, c, e - Duration::days(30), Some(e), dec!(60)).await;
    let jwt = admin_jwt(&s);

    let nuit = spawn_app(pool.clone(), instant("2026-12-10T23:30:00Z")).await;
    let b = nuit.compte(&jwt, c, "").await;
    assert_eq!(b["asOf"], "2026-12-11");
    assert_eq!(ouverte(&b, f)["status"], "overdue");
    assert_eq!(ouverte(&b, f)["daysOverdue"], 1);

    let soir = spawn_app(pool.clone(), instant("2026-12-10T22:30:00Z")).await;
    let b = soir.compte(&jwt, c, "").await;
    assert_eq!(b["asOf"], "2026-12-10");
    assert_eq!(ouverte(&b, f)["status"], "unpaid");
    assert!(ouverte(&b, f)["daysOverdue"].is_null());
}
