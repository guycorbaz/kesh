//! Le montage commun des tests par HTTP du décompte de la TVA (Epic 83) : une
//! société seedée, un compte de TVA due (`2200`, `VatPayable`) et un compte
//! d'impôt préalable (`1170`, `VatRecoverable`), un serveur, la session de
//! l'administrateur ; l'inscription et le réglage d'une année ; les codes créés
//! par genre, chiffre, catégorie et juridiction (jamais par un nom du jeu
//! suisse) ; la saisie par l'API et la pose par SQL direct des états que l'API
//! refuse.
//!
//! Extrait de `vat_form_e2e.rs` (Story 83-1b) par la Story 83-3a (AC-12 :
//! « aucun helper recopié »), pour la concordance (`vat_concordance_e2e.rs`) et
//! les stories suivantes. Fixtures fictives.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_core::horloge::Horloge;
use kesh_db::entities::VatRegistrationFields;
use kesh_db::repositories::vat_settings;
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlPool;

pub const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
pub const TEST_ADMIN_PASSWORD: &str = "admin123";

/// Le contexte d'un test.
#[derive(Clone)]
pub struct Ctx {
    pub pool: MySqlPool,
    pub seeded: SeededCompany,
    pub base_url: String,
    pub client: reqwest::Client,
    /// Jeton de session de l'administrateur.
    pub admin: String,
    /// Compte de TVA due (`VatPayable`).
    pub tva_due: i64,
    /// Compte d'impôt préalable (`VatRecoverable`).
    pub impot_prealable: i64,
}

pub fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        TEST_ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
}

pub fn bundle() -> Arc<kesh_i18n::I18nBundle> {
    Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    )
}

/// Un compte d'un rôle donné ; rend son identifiant.
pub async fn compte(pool: &MySqlPool, company_id: i64, numero: &str, typ: &str, role: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type, role) \
         VALUES (?, ?, 'Compte fictif', ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .bind(typ)
    .bind(role)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Lance un serveur sur `state` ; rend son adresse.
pub async fn servir(state: AppState) -> String {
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
    format!("http://{addr}")
}

/// L'état de test à l'horloge de `AppState::new_for_tests`.
fn etat_de_test(pool: &MySqlPool) -> AppState {
    let config = test_config();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = bundle();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n)
}

/// L'état de test, l'horloge arrêtée sur `instant` s'il est donné
/// (`common::horloge::avec_horloge`) ; sinon celle de `new_for_tests`.
pub fn etat(pool: &MySqlPool, instant: Option<DateTime<Utc>>) -> AppState {
    match instant {
        Some(i) => super::horloge::avec_horloge(etat_de_test(pool), i),
        None => etat_de_test(pool),
    }
}

/// L'état de test à l'horloge donnée (Story 84-7, AC-14 : une
/// `common::horloge::HorlogeReglable`).
pub fn etat_avec_horloge(pool: &MySqlPool, horloge: Arc<dyn Horloge>) -> AppState {
    super::horloge::avec_horloge_donnee(etat_de_test(pool), horloge)
}

/// Le montage : société seedée, comptes `2200` (`VatPayable`) et `1170`
/// (`VatRecoverable`), serveur à l'horloge `instant` (ou de test), session de
/// l'administrateur.
pub async fn setup_a(pool: &MySqlPool, instant: Option<DateTime<Utc>>) -> Ctx {
    monter_sur(pool, etat(pool, instant)).await
}

/// [`setup_a`] à l'horloge donnée (Story 84-7, AC-14).
pub async fn setup_avec_horloge(pool: &MySqlPool, horloge: Arc<dyn Horloge>) -> Ctx {
    monter_sur(pool, etat_avec_horloge(pool, horloge)).await
}

/// [`setup_a`] avec un dossier des documents propre au test (Story tva4b-2 :
/// les pièces d'un décompte s'y écrivent), l'horloge arrêtée sur `instant`.
pub async fn setup_avec_documents(
    pool: &MySqlPool,
    instant: DateTime<Utc>,
    documents: &std::path::Path,
) -> Ctx {
    let mut config = test_config();
    config.documents_dir = documents.to_string_lossy().to_string();
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = bundle();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    monter_sur(pool, super::horloge::avec_horloge(state, instant)).await
}

/// [`setup_a`] sur l'état donné (Story tva4b-3 : un dossier des documents
/// propre au test).
pub async fn setup_sur(pool: &MySqlPool, state: AppState) -> Ctx {
    monter_sur(pool, state).await
}

/// Le montage de [`setup_a`] sur l'état donné.
async fn monter_sur(pool: &MySqlPool, state: AppState) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    let tva_due = compte(pool, seeded.company_id, "2200", "Liability", "VatPayable").await;
    let impot_prealable = compte(pool, seeded.company_id, "1170", "Asset", "VatRecoverable").await;
    let base_url = servir(state).await;
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{base_url}/api/v1/auth/login"))
        .json(&json!({ "username": "admin", "password": TEST_ADMIN_PASSWORD }))
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let admin = body["accessToken"].as_str().expect("jeton").to_string();
    Ctx {
        pool: pool.clone(),
        seeded,
        base_url,
        client,
        admin,
        tva_due,
        impot_prealable,
    }
}

/// [`setup_a`] à l'horloge de test.
pub async fn setup(pool: &MySqlPool) -> Ctx {
    setup_a(pool, None).await
}

pub fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

pub fn instant(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

pub fn forge_jwt(user_id: i64, role: &str, company_id: i64) -> String {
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

/// Un code TVA ; rend son identifiant. Valide pour les trois méthodes.
pub async fn code(
    pool: &MySqlPool,
    company_id: i64,
    (code, juridiction): (&str, &str),
    kind: &str,
    form_box: Option<i16>,
    categorie: Option<&str>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, form_box, \
         rate_category, valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, ?, 'Libellé fictif', ?, ?, ?, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(juridiction)
    .bind(code)
    .bind(kind)
    .bind(form_box)
    .bind(categorie)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Donne au code `code` une activité (TDFN, taux forfaitaire), créée pour lui.
pub async fn donner_une_activite(pool: &MySqlPool, company_id: i64, code: i64) {
    sqlx::query(
        "INSERT INTO vat_activities (company_id, activity_number, label) \
         VALUES (?, '12345', 'Activité fictive')",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE vat_codes SET activity_id = (SELECT id FROM vat_activities \
         WHERE company_id = ? AND activity_number = '12345') WHERE id = ?",
    )
    .bind(company_id)
    .bind(code)
    .execute(pool)
    .await
    .unwrap();
}

/// Le réglage d'une année : (année, méthode, périodicité, mode).
pub type Annee = (i32, VatMethod, VatPeriodicity, VatConsideration);

pub fn effective_trimestrielle(year: i32) -> Annee {
    (
        year,
        VatMethod::Effective,
        VatPeriodicity::Quarterly,
        VatConsideration::Agreed,
    )
}

/// Règle une année, déjà réglée ou non, en TDFN, semestrielle, contre-prestations
/// convenues.
pub async fn passer_en_tdfn(pool: &MySqlPool, company_id: i64, year: i32) {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
         VALUES (?, ?, 'net_tax_rate', 'half_yearly', 'agreed') \
         ON DUPLICATE KEY UPDATE method = 'net_tax_rate', periodicity = 'half_yearly', \
         consideration = 'agreed'",
    )
    .bind(company_id)
    .bind(year)
    .execute(pool)
    .await
    .unwrap();
}

/// Les codes à catégorie de taux de la société, valables en méthode effective
/// seulement, comme ceux du jeu suisse ([`code`] les crée pour les trois).
pub async fn codes_imposables_en_effective_seule(pool: &MySqlPool, company_id: i64) {
    sqlx::query(
        "UPDATE vat_codes SET valid_net_tax_rate = FALSE, valid_flat_rate = FALSE \
         WHERE company_id = ? AND rate_category IS NOT NULL",
    )
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Inscrit la société dès `du` et règle les années, par le dépôt.
pub async fn inscrire(pool: &MySqlPool, company_id: i64, du: NaiveDate, annees: &[Annee]) {
    let mut tx = pool.begin().await.unwrap();
    vat_settings::create_registration_in_tx(
        &mut tx,
        company_id,
        &VatRegistrationFields {
            registered_from: du,
            registered_to: None,
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    for (year, method, periodicity, consideration) in annees {
        let recu = *consideration == VatConsideration::Received;
        vat_settings::create_year_in_tx(
            &mut tx,
            company_id,
            &ReglageAnnee {
                year: *year,
                method: *method,
                periodicity: *periodicity,
                consideration: *consideration,
                received_authorized_on: recu.then(|| d(*year - 1, 12, 1)),
                afc_reference: recu.then(|| "Décision fictive".to_string()),
                prices_include_vat: false,
                round_payable_to_5ct: false,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

/// Les taux suisses 2018-2023 de fixture (normal 7,7 %, réduit 2,5 %), jointifs
/// avec ceux du semis (dès 2024).
pub async fn taux_2018_2023(pool: &MySqlPool, company_id: i64) {
    for (cat, taux) in [("normal", "7.70"), ("reduced", "2.50")] {
        sqlx::query(
            "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
             VALUES (?, ?, 'Taux fictif 2018', ?, '2018-01-01', '2024-01-01')",
        )
        .bind(company_id)
        .bind(cat)
        .bind(taux)
        .execute(pool)
        .await
        .unwrap();
    }
}

pub fn vat(code_id: i64, role: &str, group: i64) -> Value {
    json!({ "codeId": code_id, "role": role, "group": group })
}

/// Une vente : débiteur 1100, produit 3000 (base), TVA due (tax).
pub fn vente(c: &Ctx, date: &str, x: i64, base: &str, tva: &str) -> Value {
    let a = &c.seeded.accounts;
    let total = base.parse::<Decimal>().unwrap() + tva.parse::<Decimal>().unwrap();
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("vente {date}"),
        "lines": [
            { "accountId": a["1100"], "debit": total.to_string(), "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": base, "vat": vat(x, "base", 1) },
            { "accountId": c.tva_due, "debit": "0", "credit": tva, "vat": vat(x, "tax", 1) },
        ],
    })
}

/// Une vente sans TVA (exportation : base seule).
pub fn vente_sans_tva(c: &Ctx, date: &str, x: i64, base: &str) -> Value {
    let a = &c.seeded.accounts;
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("vente sans TVA {date}"),
        "lines": [
            { "accountId": a["1100"], "debit": base, "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": base, "vat": vat(x, "base", 1) },
        ],
    })
}

/// Une acquisition de 100 : charge 4000 (base), impôt préalable et TVA due
/// (deux lignes `tax` du même groupe).
pub fn acquisition(c: &Ctx, date: &str, x: i64, tva: &str) -> Value {
    let a = &c.seeded.accounts;
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("acquisition {date}"),
        "lines": [
            { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(x, "base", 1) },
            { "accountId": c.impot_prealable, "debit": tva, "credit": "0", "vat": vat(x, "tax", 1) },
            { "accountId": c.tva_due, "debit": "0", "credit": tva, "vat": vat(x, "tax", 1) },
            { "accountId": a["2000"], "debit": "0", "credit": "100.00" },
        ],
    })
}

/// Saisit une écriture par l'API ; rend son identifiant.
pub async fn saisir(c: &Ctx, corps: Value) -> i64 {
    let resp = c
        .client
        .post(format!("{}/api/v1/journal-entries", c.base_url))
        .bearer_auth(&c.admin)
        .json(&corps)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let body: Value = resp.json().await.unwrap();
    assert_eq!(status, 201, "saisie refusée : {body}");
    body["id"].as_i64().unwrap()
}

/// Une ligne posée par SQL : `(compte, débit, crédit, tva)`, la TVA étant
/// `(code, rôle, groupe)`.
pub type LigneSql<'a> = (i64, &'a str, &'a str, Option<(i64, &'a str, i16)>);

/// Une écriture posée par **SQL direct** (montage que les contrôles de fond
/// refusent : jour non inscrit, rôle de ligne différé…) ; rend les identifiants
/// des lignes.
pub async fn poser_sql(c: &Ctx, date: NaiveDate, lignes: &[LigneSql<'_>]) -> Vec<i64> {
    let numero: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(entry_number), 0) + 1000 FROM journal_entries \
         WHERE company_id = ? AND fiscal_year_id = ?",
    )
    .bind(c.seeded.company_id)
    .bind(c.seeded.fiscal_year_id)
    .fetch_one(&c.pool)
    .await
    .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, 'OD', 'Écriture fictive') RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(c.seeded.fiscal_year_id)
    .bind(numero)
    .bind(date)
    .fetch_one(&c.pool)
    .await
    .unwrap();
    let mut ids = Vec::new();
    for (rang, (compte, debit, credit, tva)) in lignes.iter().enumerate() {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit, \
             vat_code_id, vat_role, vat_group) VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(e)
        .bind(compte)
        .bind(rang as i32 + 1)
        .bind(*debit)
        .bind(*credit)
        .bind(tva.map(|t| t.0))
        .bind(tva.map(|t| t.1))
        .bind(tva.map(|t| t.2))
        .fetch_one(&c.pool)
        .await
        .unwrap();
        ids.push(id);
    }
    ids
}

pub async fn get_avec(c: &Ctx, base_url: &str, bearer: &str, chemin: &str) -> (u16, Value) {
    let resp = c
        .client
        .get(format!("{base_url}{chemin}"))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::String(text)),
    )
}

pub async fn get(c: &Ctx, chemin: &str) -> (u16, Value) {
    get_avec(c, &c.base_url, &c.admin, chemin).await
}

/// Une requête de l'administrateur ; rend `(statut, corps)`.
pub async fn envoyer(
    c: &Ctx,
    methode: reqwest::Method,
    chemin: &str,
    corps: Value,
) -> (u16, Value) {
    let resp = c
        .client
        .request(methode, format!("{}{chemin}", c.base_url))
        .bearer_auth(&c.admin)
        .json(&corps)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    (
        status,
        serde_json::from_str(&text).unwrap_or(Value::String(text)),
    )
}

/// Une écriture de libellé `description` au jour `date`.
pub fn ecriture(date: &str, description: &str, lignes: Value) -> Value {
    json!({ "entryDate": date, "journal": "OD", "description": description, "lines": lignes })
}

/// Une ligne de TVA à base déclarée sur le compte `compte`.
pub fn tva_declaree(compte: i64, x: i64, (debit, credit): (&str, &str), base: &str) -> Value {
    json!({ "accountId": compte, "debit": debit, "credit": credit,
        "vat": { "codeId": x, "role": "tax", "group": 1, "baseAmount": base } })
}

/// Un montant rendu en chaîne, normalisé.
pub fn dec_de(v: &Value) -> Decimal {
    v.as_str()
        .unwrap_or_else(|| panic!("montant attendu en chaîne : {v}"))
        .parse::<Decimal>()
        .unwrap()
        .normalize()
}

pub fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

pub async fn nombre_de_traces(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// La dernière trace : `(action, actor_type, actor_api_key_id, details)`.
pub async fn derniere_trace(pool: &MySqlPool) -> (String, String, Option<i64>, Value) {
    let (action, actor_type, cle, details): (String, String, Option<i64>, Vec<u8>) =
        sqlx::query_as(
            "SELECT action, actor_type, actor_api_key_id, details_json FROM audit_log \
             ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(pool)
        .await
        .unwrap();
    (
        action,
        actor_type,
        cle,
        serde_json::from_slice(&details).unwrap(),
    )
}

/// Story 85-4a — valide une facture **comme avant l'Epic 85** : écriture sans
/// ligne codée, pour les tests qui portent sur une vente non codée (recodage,
/// appariement, concordance, formulaire). L'année de la facture passe le temps de
/// la validation au taux de la dette fiscale nette **et** en contre-prestations
/// reçues (seule année encore non servie depuis la réunion des Epics 86 et 87 :
/// l'ancien générateur), puis reprend sa méthode et son mode. Montage de test
/// seulement ; la réponse porte l'avertissement `VAT_DOCUMENT_NOT_CODED`.
pub async fn valider_sans_codes(
    pool: &MySqlPool,
    company_id: i64,
    invoice_id: i64,
    user_id: i64,
) -> kesh_db::repositories::invoices::ValidatedInvoice {
    let annee: i32 = sqlx::query_scalar("SELECT YEAR(date) FROM invoices WHERE id = ?")
        .bind(invoice_id)
        .fetch_one(pool)
        .await
        .unwrap();
    // La TDFN convenue est servie depuis 86-4a, la méthode effective en reçu
    // depuis 87-1a : il faut les deux réglages à la fois.
    type Reglage = (String, String, Option<NaiveDate>, Option<String>);
    let reglage: Option<Reglage> = sqlx::query_as(
        "SELECT method, consideration, received_authorized_on, afc_reference FROM vat_years \
         WHERE company_id = ? AND year = ?",
    )
    .bind(company_id)
    .bind(annee)
    .fetch_optional(pool)
    .await
    .unwrap();
    let changer = |(methode, mode, le, reference): &Reglage| {
        sqlx::query(
            "UPDATE vat_years SET method = ?, consideration = ?, received_authorized_on = ?, \
             afc_reference = ? WHERE company_id = ? AND year = ?",
        )
        .bind(methode.clone())
        .bind(mode.clone())
        .bind(*le)
        .bind(reference.clone())
        .bind(company_id)
        .bind(annee)
    };
    if reglage.is_some() {
        let recu: Reglage = (
            "net_tax_rate".into(),
            "received".into(),
            Some(d(annee - 1, 12, 1)),
            Some("Décision fictive".into()),
        );
        changer(&recu).execute(pool).await.unwrap();
    }
    let v = kesh_db::repositories::invoices::validate_invoice(
        pool,
        company_id,
        invoice_id,
        kesh_db::entities::Acteur::utilisateur(user_id),
    )
    .await
    .expect("validation sans codes");
    if let Some(r) = &reglage {
        changer(r).execute(pool).await.unwrap();
    }
    v
}
