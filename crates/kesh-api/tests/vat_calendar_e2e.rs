//! Story 87-4 — l'échéancier de la TVA, **par HTTP** : `GET
//! /api/v1/vat-calendar?year=` (T-21 à T-29 de la fiche).
//!
//! Montage : `common::tva` (codes créés par genre, chiffre et juridiction —
//! aucun nom du jeu suisse), une horloge réglable (le jour de Zurich est celui
//! que juge le serveur). Montants et dates fictifs, recomptés à la main.
//! Pré-requis : MariaDB démarré.

mod common;

use std::sync::Arc;

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::audit_traces::create_key_via_http;
use common::horloge::HorlogeReglable;
use common::tva::*;

struct Montage {
    c: Ctx,
    normal: i64,
}

/// La société, l'horloge arrêtée sur `instant_initial` ; inscrite dès 2020 et
/// ses années réglées si `annees` n'est pas vide.
async fn monter(pool: &MySqlPool, instant_initial: &str, annees: &[Annee]) -> Montage {
    let horloge = HorlogeReglable::arretee_sur(instant(instant_initial));
    let state = etat_avec_horloge(pool, Arc::new(horloge.clone()));
    let c = setup_sur(pool, state).await;
    let cid = c.seeded.company_id;
    if !annees.is_empty() {
        inscrire(pool, cid, d(2020, 1, 1), annees).await;
    }
    common::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    Montage { c, normal }
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

/// Le décompte initial d'une période de `year`, créé puis déposé ; rend
/// `(id, version)`.
async fn deposer(c: &Ctx, year: i32, period: u32) -> (i64, i64) {
    let (id, v) = brouillon(c, year, period).await;
    let (s, b) = post(
        c,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": v, "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}

async fn brouillon(c: &Ctx, year: i32, period: u32) -> (i64, i64) {
    let (s, b) = post(
        c,
        "/api/v1/vat-returns",
        json!({ "year": year, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    (b["id"].as_i64().unwrap(), b["version"].as_i64().unwrap())
}

async fn echeancier(c: &Ctx, year: i32) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-calendar?year={year}")).await;
    assert_eq!(s, 200, "{b}");
    b
}

fn periode(b: &Value, n: u64) -> &Value {
    b["periods"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["number"] == n)
        .unwrap_or_else(|| panic!("période {n} : {b}"))
}

fn codes(b: &Value) -> Vec<String> {
    b["notices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["code"].as_str().unwrap().to_string())
        .collect()
}

async fn un_utilisateur(pool: &MySqlPool, company_id: i64, nom: &str, role: Role) -> i64 {
    users::create(
        pool,
        NewUser {
            username: nom.into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .unwrap()
    .id
}

/// Le paiement d'un décompte marqué rapproché (écriture de fixture en SQL), dans
/// un état que l'Epic 104 peut atteindre (revue de code P2, L-c) : le montant
/// est d'abord confirmé par `PUT …/payment`, puis le paiement posé comme le pose
/// `vat_liabilities::mark_paid_in_tx` (`payment_entry_id`, `version` montée).
async fn marquer_paye(c: &Ctx, id: i64, montant: &str) {
    let (s, d) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{d}");
    let (s, b) = envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-returns/{id}/payment"),
        json!({ "version": d["version"], "amountDue": montant }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, 9001, '2027-05-20', 'Banque', 'Paiement fictif') \
         RETURNING id",
    )
    .bind(c.seeded.company_id)
    .bind(c.seeded.fiscal_year_id)
    .fetch_one(&c.pool)
    .await
    .unwrap();
    sqlx::query("UPDATE vat_returns SET payment_entry_id = ?, version = version + 1 WHERE id = ?")
        .bind(e)
        .bind(id)
        .execute(&c.pool)
        .await
        .unwrap();
}

/// Une écriture de produit de `montant` (compte 3000 au crédit), sans code,
/// posée en SQL dans la société `cid` au jour `date`.
async fn produit_sql(
    pool: &MySqlPool,
    cid: i64,
    fy: i64,
    produit: i64,
    banque: i64,
    date: &str,
    montant: &str,
) {
    let numero: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(entry_number), 0) + 5000 FROM journal_entries WHERE company_id = ?",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let e: i64 = sqlx::query_scalar(
        "INSERT INTO journal_entries (company_id, fiscal_year_id, entry_number, entry_date, \
         journal, description) VALUES (?, ?, ?, ?, 'OD', 'Produit fictif') RETURNING id",
    )
    .bind(cid)
    .bind(fy)
    .bind(numero)
    .bind(date)
    .fetch_one(pool)
    .await
    .unwrap();
    for (rang, compte, debit, credit) in [(1, banque, montant, "0"), (2, produit, "0", montant)] {
        sqlx::query(
            "INSERT INTO journal_entry_lines (entry_id, account_id, line_order, debit, credit) \
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(e)
        .bind(compte)
        .bind(rang)
        .bind(debit)
        .bind(credit)
        .execute(pool)
        .await
        .unwrap();
    }
}

fn annuelle(year: i32, method: VatMethod) -> Annee {
    (
        year,
        method,
        VatPeriodicity::Yearly,
        VatConsideration::Agreed,
    )
}

// ---------------------------------------------------------------------------
// T-21 — la forme ; T-28 — le paiement servi
// ---------------------------------------------------------------------------

/// Année trimestrielle 2027, une vente au T1 (1 000 + 81), le T1 déposé, un
/// brouillon au T2, aujourd'hui le 1.9.2027.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t21_forme_et_t28_paiement(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2027-09-01T08:00:00Z",
        &[effective_trimestrielle(2027)],
    )
    .await;
    saisir(
        &m.c,
        vente(&m.c, "2027-02-01", m.normal, "1000.00", "81.00"),
    )
    .await;
    let (t1, _) = deposer(&m.c, 2027, 1).await;
    let (t2_brouillon, _) = brouillon(&m.c, 2027, 2).await;

    let b = echeancier(&m.c, 2027).await;
    assert_eq!(b["year"], 2027);
    assert_eq!(b["today"], "2027-09-01");
    assert_eq!(
        b["setting"],
        json!({ "method": "effective", "periodicity": "quarterly", "consideration": "agreed" })
    );
    assert_eq!(b["registered"], true);
    assert_eq!(b["instalments"], Value::Null);
    assert_eq!(b["periods"].as_array().unwrap().len(), 4);

    let p1 = periode(&b, 1);
    assert_eq!(p1["filingDue"], "2027-05-30");
    assert_eq!(p1["deadlineStatus"], "filed");
    assert_eq!(p1["filing"]["currentReturnId"], t1);
    assert_eq!(p1["filingInterestFrom"], Value::Null);
    // T-28 : montant calculé (81), non confirmé, échéance passée.
    assert_eq!(p1["paymentDueDate"], "2027-05-30");
    assert_eq!(p1["payment"]["status"], "overdue", "{p1}");
    assert_eq!(p1["payment"]["interestFrom"], "2027-05-31");
    assert_eq!(p1["payment"]["direction"], "payment");
    assert_eq!(p1["payment"]["amountDue"], Value::Null);
    assert_eq!(
        p1["payment"]["comparison"],
        json!({ "basis": "return", "computedAmountDue": "81.00", "periodTotal": null })
    );

    let p2 = periode(&b, 2);
    assert_eq!(p2["filingDue"], "2027-08-29");
    assert_eq!(p2["paymentDueDate"], "2027-08-29");
    assert_eq!(p2["deadlineStatus"], "overdue");
    assert_eq!(p2["filingInterestFrom"], "2027-08-30");
    assert_eq!(p2["filing"]["draftId"], t2_brouillon);
    assert_eq!(p2["payment"], Value::Null);
    for n in [3, 4] {
        let p = periode(&b, n);
        assert_eq!(p["deadlineStatus"], "upcoming", "{p}");
        assert_eq!(p["filingDue"], p["paymentDueDate"]);
        assert_eq!(p["filingInterestFrom"], Value::Null);
    }
    assert!(codes(&b).contains(&"VAT_CALENDAR_DUE_DATE_UNCONFIRMED".to_string()));
    // Les champs de `GET /vat-returns` restent aplatis.
    assert_eq!(p1["calendarFrom"], "2027-01-01");
    assert_eq!(p1["available"], true);
    // Le turnover : les ventes codées.
    assert_eq!(
        b["turnover"],
        json!({ "amount": "1000.00", "basis": "vat_codes", "threshold": "100000.00" })
    );

    // Le même jour, la même version : les trois champs du détail.
    let (s, detail) = get(&m.c, &format!("/api/v1/vat-returns/{t1}")).await;
    assert_eq!(s, 200);
    assert_eq!(detail["paymentStatus"], p1["payment"]["status"]);
    assert_eq!(detail["paymentDueDate"], p1["paymentDueDate"]);
    assert_eq!(detail["interestFrom"], p1["payment"]["interestFrom"]);

    // Payé : `paid`, plus d'intérêt.
    marquer_paye(&m.c, t1, "81.00").await;
    let p1 = periode(&echeancier(&m.c, 2027).await, 1).clone();
    assert_eq!(p1["payment"]["status"], "paid");
    assert_eq!(p1["payment"]["interestFrom"], Value::Null);
}

/// T-28 — montant confirmé à zéro, puis un remboursement ; un rectificatif
/// sans changement : `nothing_due`, comme le détail.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t28_montant_nul_remboursement_et_rectificatif(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2027-09-01T08:00:00Z",
        &[effective_trimestrielle(2027)],
    )
    .await;
    saisir(
        &m.c,
        vente(&m.c, "2027-02-01", m.normal, "1000.00", "81.00"),
    )
    .await;
    let (t1, v1) = deposer(&m.c, 2027, 1).await;

    // Revue de code P1 (L13) : montant confirmé positif, non payé, échéance
    // passée → en retard, intérêt dès le lendemain de l'échéance.
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-returns/{t1}/payment"),
        json!({ "version": v1, "amountDue": "81.00" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let p1 = periode(&echeancier(&m.c, 2027).await, 1).clone();
    assert_eq!(p1["paymentDueDate"], "2027-05-30");
    assert_eq!(p1["payment"]["status"], "overdue");
    assert_eq!(p1["payment"]["interestFrom"], "2027-05-31");
    assert_eq!(p1["payment"]["amountDue"], "81.00");
    assert_eq!(p1["payment"]["direction"], "payment");

    // Montant confirmé à zéro : rien à payer, même échéance passée.
    let version = b["version"].clone();
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-returns/{t1}/payment"),
        json!({ "version": version, "amountDue": "0.00" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let p1 = periode(&echeancier(&m.c, 2027).await, 1).clone();
    assert_eq!(p1["paymentDueDate"], Value::Null);
    assert_eq!(p1["payment"]["status"], "nothing_due");
    assert_eq!(p1["payment"]["interestFrom"], Value::Null);
    assert_eq!(p1["payment"]["amountDue"], "0.00");
    assert_eq!(p1["payment"]["direction"], Value::Null);

    // Un remboursement : confirmé à -50, déposé le 1.9.2027 (jour de
    // l'horloge) → échéance au 60e jour, le 31.10.2027.
    let version = b["version"].clone();
    let (s, b) = envoyer(
        &m.c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-returns/{t1}/payment"),
        json!({ "version": version, "amountDue": "-50.00" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let p1 = periode(&echeancier(&m.c, 2027).await, 1).clone();
    assert_eq!(p1["paymentDueDate"], "2027-10-31");
    assert_eq!(p1["payment"]["status"], "open");
    assert_eq!(p1["payment"]["direction"], "refund");

    // Un rectificatif déposé sans changement de chiffre (T2, total positif),
    // échéance passée.
    saisir(&m.c, vente(&m.c, "2027-05-02", m.normal, "200.00", "16.20")).await;
    let (t2, v2) = deposer(&m.c, 2027, 2).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{t2}/reopen"),
        json!({ "version": v2, "motif": "Vérification" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{t2}/corrections"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let r = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let cal = echeancier(&m.c, 2027).await;
    let p2 = periode(&cal, 2);
    assert_eq!(p2["filing"]["currentReturnId"], r);
    assert_eq!(p2["payment"]["status"], "nothing_due", "{p2}");
    assert_eq!(p2["payment"]["comparison"]["basis"], "delta");
    assert_eq!(p2["payment"]["comparison"]["computedAmountDue"], "0.00");
    assert_eq!(p2["payment"]["comparison"]["periodTotal"], "16.20");
    assert_eq!(p2["payment"]["direction"], Value::Null);
    let (s, detail) = get(&m.c, &format!("/api/v1/vat-returns/{r}")).await;
    assert_eq!(s, 200);
    assert_eq!(detail["paymentStatus"], p2["payment"]["status"]);
    assert_eq!(detail["paymentDueDate"], p2["paymentDueDate"]);
    assert_eq!(detail["interestFrom"], p2["payment"]["interestFrom"]);

    // Revue de code P1 (M5, C-4-26) : un second rectificatif au delta **non
    // nul** (une vente de plus au T2), non confirmé → `direction: null`, comme
    // le panneau Paiement ; statut, échéance et intérêt égaux au détail.
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r}/reopen"),
        json!({ "version": detail["version"], "motif": "Vente oubliée" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    saisir(&m.c, vente(&m.c, "2027-05-03", m.normal, "100.00", "8.10")).await;
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r}/corrections"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let r2 = b["id"].as_i64().unwrap();
    let (s, b) = post(
        &m.c,
        &format!("/api/v1/vat-returns/{r2}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let cal = echeancier(&m.c, 2027).await;
    let p2 = periode(&cal, 2);
    assert_eq!(p2["filing"]["currentReturnId"], r2);
    assert_eq!(p2["payment"]["comparison"]["basis"], "delta");
    assert_eq!(p2["payment"]["comparison"]["computedAmountDue"], "8.10");
    assert_eq!(p2["payment"]["amountDue"], Value::Null);
    assert_eq!(p2["payment"]["direction"], Value::Null, "{p2}");
    assert_eq!(p2["payment"]["status"], "overdue", "{p2}");
    let (s, detail) = get(&m.c, &format!("/api/v1/vat-returns/{r2}")).await;
    assert_eq!(s, 200);
    assert_eq!(detail["paymentStatus"], p2["payment"]["status"]);
    assert_eq!(detail["paymentDueDate"], p2["paymentDueDate"]);
    assert_eq!(detail["interestFrom"], p2["payment"]["interestFrom"]);
}

// ---------------------------------------------------------------------------
// T-22 — multi-société
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t22_deux_societes(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2027-09-01T08:00:00Z",
        &[effective_trimestrielle(2027)],
    )
    .await;
    saisir(
        &m.c,
        vente(&m.c, "2027-02-01", m.normal, "1000.00", "81.00"),
    )
    .await;
    let b_id: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société SA', 'Rue fictive 1', 'Independant', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    inscrire(
        &pool,
        b_id,
        d(2020, 1, 1),
        &[annuelle(2027, VatMethod::Effective)],
    )
    .await;
    let fy: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice', '2020-01-01', '2030-12-31', 'Open') RETURNING id",
    )
    .bind(b_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let produit = compte(&pool, b_id, "3000", "Revenue", "DefaultRevenue").await;
    let banque = compte(&pool, b_id, "1100", "Asset", "Receivable").await;
    produit_sql(&pool, b_id, fy, produit, banque, "2027-04-01", "4200.00").await;
    let autre = un_utilisateur(&pool, b_id, "autre", Role::Admin).await;
    let jwt_b = forge_jwt(autre, "Admin", b_id);

    let a = echeancier(&m.c, 2027).await;
    assert_eq!(a["setting"]["periodicity"], "quarterly");
    assert_eq!(a["turnover"]["amount"], "1000.00");
    assert_eq!(a["turnover"]["basis"], "vat_codes");

    let (s, b) = get_avec(
        &m.c,
        &m.c.base_url,
        &jwt_b,
        "/api/v1/vat-calendar?year=2027",
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["setting"]["periodicity"], "yearly");
    assert_eq!(b["periods"].as_array().unwrap().len(), 1);
    assert_eq!(b["turnover"]["amount"], "4200.00");
    assert_eq!(b["turnover"]["basis"], "revenue_accounts");
    assert_eq!(b["instalments"]["source"], "legal");
    assert_eq!(b["instalments"]["items"].as_array().unwrap().len(), 3);
}

// ---------------------------------------------------------------------------
// T-23 — année non réglée ; T-23b — périodicité supposée
// ---------------------------------------------------------------------------

/// Société non inscrite, année 2032 non réglée (aucun exercice ne la couvre :
/// fin supposée au 31.12), produits de 120 000 : le seuil est atteint.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t23_annee_non_reglee_et_seuil(pool: MySqlPool) {
    let m = monter(&pool, "2033-01-10T08:00:00Z", &[]).await;
    let cid = m.c.seeded.company_id;
    produit_sql(
        &pool,
        cid,
        m.c.seeded.fiscal_year_id,
        m.c.seeded.accounts["3000"],
        m.c.seeded.accounts["1100"],
        "2032-03-01",
        "120000.00",
    )
    .await;
    let b = echeancier(&m.c, 2032).await;
    assert_eq!(b["setting"], Value::Null);
    assert_eq!(b["registered"], false);
    assert_eq!(b["periods"], json!([]));
    // Revue de code P1 (M3) : non inscrite, aucun délai de correction ni
    // périodicité supposée.
    assert_eq!(b["correctionDeadlines"], json!([]), "{b}");
    assert_eq!(b["instalments"], Value::Null);
    assert_eq!(
        b["turnover"],
        json!({ "amount": "120000.00", "basis": "revenue_accounts", "threshold": "100000.00" })
    );
    assert_eq!(
        codes(&b),
        vec!["VAT_CALENDAR_THRESHOLD_REACHED".to_string()]
    );
    let n = &b["notices"][0];
    assert_eq!(n["params"]["basis"], "revenue_accounts");
    assert!(!n["message"].as_str().unwrap().is_empty());
}

/// Revue de code P1 (M1) — inscrite, année 2032 non réglée, aucun exercice ne
/// la couvre (fin supposée au 31.12) : la notice de la périodicité supposée
/// nomme la fin supposée (jamais une place vide) et la périodicité supposée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t23c_periodicite_supposee_sans_exercice(pool: MySqlPool) {
    let m = monter(&pool, "2033-01-10T08:00:00Z", &[]).await;
    inscrire(&pool, m.c.seeded.company_id, d(2020, 1, 1), &[]).await;
    let b = echeancier(&m.c, 2032).await;
    assert_eq!(b["registered"], true);
    let delais = b["correctionDeadlines"].as_array().unwrap();
    assert_eq!(delais.len(), 1, "{b}");
    assert_eq!(delais[0]["assumedFiscalYearEnd"], true);
    assert_eq!(delais[0]["deadlinePeriod"]["periodicityAssumed"], true);
    assert_eq!(
        codes(&b),
        vec![
            "VAT_CALENDAR_YEAR_NOT_SET".to_string(),
            "VAT_CALENDAR_PERIODICITY_ASSUMED".to_string()
        ]
    );
    let n = &b["notices"][1];
    assert_eq!(n["params"]["fiscalYearName"], Value::Null);
    assert_eq!(n["params"]["periodicity"], "quarterly");
    let message = n["message"]
        .as_str()
        .unwrap()
        .replace(['\u{2068}', '\u{2069}'], "");
    assert!(!message.contains("de  "), "{message}");
    assert!(message.contains("31.12"), "{message}");
    assert!(message.contains("Trimestriel"), "{message}");
}

/// Année 2031 non réglée, inscrite ; l'exercice clos au 30.06.2031 (jour de
/// correction le 27.12.2031) : supposée (forcée) ; l'exercice au 31.12.2031,
/// 2032 réglée en mensuel : non supposée, période mensuelle de 2032 (M-13).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t23b_periodicite_supposee_dans_l_annee_seulement(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2032-01-10T08:00:00Z",
        &[(
            2032,
            VatMethod::Effective,
            VatPeriodicity::Monthly,
            VatConsideration::Agreed,
        )],
    )
    .await;
    let cid = m.c.seeded.company_id;
    for (nom, du, au) in [
        ("Exercice 2031 A", "2031-01-01", "2031-06-30"),
        ("Exercice 2031 B", "2031-07-01", "2031-12-31"),
    ] {
        sqlx::query(
            "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
             VALUES (?, ?, ?, ?, 'Open')",
        )
        .bind(cid)
        .bind(nom)
        .bind(du)
        .bind(au)
        .execute(&pool)
        .await
        .unwrap();
    }
    let b = echeancier(&m.c, 2031).await;
    assert_eq!(b["registered"], true);
    assert!(codes(&b).contains(&"VAT_CALENDAR_YEAR_NOT_SET".to_string()));
    let delais = b["correctionDeadlines"].as_array().unwrap();
    let par_nom = |nom: &str| {
        delais
            .iter()
            .find(|x| x["fiscalYearName"] == nom)
            .unwrap_or_else(|| panic!("{nom} : {b}"))
    };
    let a = par_nom("Exercice 2031 A");
    assert_eq!(a["correctionDay"], "2031-12-27");
    assert_eq!(a["deadlinePeriod"]["periodicityAssumed"], true);
    let bb = par_nom("Exercice 2031 B");
    assert_eq!(bb["deadlinePeriod"]["year"], 2032);
    assert_eq!(bb["deadlinePeriod"]["periodicityAssumed"], false);
    assert_eq!(bb["deadlinePeriod"]["period"], 6, "mensuelle : juin 2032");
}

// ---------------------------------------------------------------------------
// T-24 — année annuelle TDFN
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t24_annuelle_tdfn(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2027-09-01T08:00:00Z",
        &[annuelle(2027, VatMethod::NetTaxRate)],
    )
    .await;
    let b = echeancier(&m.c, 2027).await;
    let p = b["periods"].as_array().unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0]["filingDue"], "2028-02-29");
    assert_eq!(p[0]["paymentDueDate"], "2028-02-29");
    assert_eq!(p[0]["deadlineStatus"], "upcoming");
    assert_eq!(
        b["instalments"],
        json!({ "source": "legal", "items": [ { "sequence": 1, "dueDate": "2027-08-30",
            "share": "0.50", "amount": null, "instalmentId": null, "status": "expected",
            "interestFrom": null } ] })
    );
    assert!(!codes(&b).contains(&"VAT_CALENDAR_DUE_DATE_UNCONFIRMED".to_string()));
}

/// M-12 — `not_registered` se juge sur l'inscription (`from: null`), non sur le
/// motif servi : taux forfaitaire semestriel 2027 (la TDFN est servie depuis
/// l'Epic 86), inscrit dès le 1.7.2027 ; le S1 (motif
/// `method_not_served`, aucun jour inscrit) est `not_registered`, le S2 garde
/// son échéance.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t2_non_inscrite_quel_que_soit_le_motif(pool: MySqlPool) {
    let horloge = HorlogeReglable::arretee_sur(instant("2027-09-01T08:00:00Z"));
    let c = setup_sur(&pool, etat_avec_horloge(&pool, Arc::new(horloge))).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2027, 7, 1),
        &[(
            2027,
            VatMethod::FlatRate,
            VatPeriodicity::HalfYearly,
            VatConsideration::Agreed,
        )],
    )
    .await;
    let b = echeancier(&c, 2027).await;
    let s1 = periode(&b, 1);
    assert_eq!(s1["from"], Value::Null);
    assert_eq!(s1["unavailableReason"], "method_not_served", "{s1}");
    assert_eq!(s1["deadlineStatus"], "not_registered");
    let s2 = periode(&b, 2);
    assert_eq!(s2["deadlineStatus"], "upcoming", "{s2}");
    assert_eq!(s2["filingDue"], "2028-02-29");
}

/// Revue de code P3 (LOW-1) — année réglée (trimestrielle), mais l'inscription
/// ne commence qu'en 2028 : aucune période inscrite, donc ni l'avis des 60 jours,
/// ni délai de correction ; les périodes restent listées, `not_registered`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t2c_annee_reglee_sans_periode_inscrite(pool: MySqlPool) {
    let horloge = HorlogeReglable::arretee_sur(instant("2027-09-01T08:00:00Z"));
    let c = setup_sur(&pool, etat_avec_horloge(&pool, Arc::new(horloge))).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2028, 1, 1),
        &[effective_trimestrielle(2027)],
    )
    .await;
    let b = echeancier(&c, 2027).await;
    assert_eq!(b["registered"], false);
    assert_eq!(b["periods"].as_array().unwrap().len(), 4);
    for n in 1..=4 {
        assert_eq!(periode(&b, n)["deadlineStatus"], "not_registered");
    }
    assert!(
        !codes(&b).contains(&"VAT_CALENDAR_DUE_DATE_UNCONFIRMED".to_string()),
        "{b}"
    );
    assert_eq!(b["correctionDeadlines"], json!([]));
}

// ---------------------------------------------------------------------------
// T-25 — paramètres ; T-26 — rôles
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t25_parametres_comme_vat_returns(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2027-09-01T08:00:00Z",
        &[effective_trimestrielle(2027)],
    )
    .await;
    for q in ["", "?year=2027&year=2028", "?year=abc", "?year=99999"] {
        let (s, cal) = get(&m.c, &format!("/api/v1/vat-calendar{q}")).await;
        let (s2, ret) = get(&m.c, &format!("/api/v1/vat-returns{q}")).await;
        assert_eq!((s, s2), (400, 400), "{q} : {cal} / {ret}");
        assert_eq!(code_erreur(&cal), "VALIDATION_ERROR");
        assert_eq!(cal["error"]["message"], ret["error"]["message"], "{q}");
    }
    let (s, b) = get(&m.c, "/api/v1/vat-calendar").await;
    assert_eq!(s, 400);
    assert_eq!(b["error"]["message"], "year : paramètre requis");
    // Un paramètre inconnu est ignoré.
    let (s, _) = get(&m.c, "/api/v1/vat-calendar?year=2027&inconnu=1").await;
    assert_eq!(s, 200);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t26_roles_et_cles(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2027-09-01T08:00:00Z",
        &[effective_trimestrielle(2027)],
    )
    .await;
    let cid = m.c.seeded.company_id;
    let lecteur = un_utilisateur(&pool, cid, "lecteur", Role::Consultation).await;
    let jwt = forge_jwt(lecteur, "Consultation", cid);
    let chemin = "/api/v1/vat-calendar?year=2027";
    let (s, b) = get_avec(&m.c, &m.c.base_url, &jwt, chemin).await;
    assert_eq!(s, 200, "{b}");
    // Revue de code P1 (L15) : le Comptable aussi.
    let comptable = un_utilisateur(&pool, cid, "comptable", Role::Comptable).await;
    let jwt = forge_jwt(comptable, "Comptable", cid);
    let (s, b) = get_avec(&m.c, &m.c.base_url, &jwt, chemin).await;
    assert_eq!(s, 200, "{b}");
    let (_, cle) =
        create_key_via_http(&m.c.client, &m.c.base_url, &m.c.admin, "Lecture", "read").await;
    let (s, b) = get_avec(&m.c, &m.c.base_url, &cle, chemin).await;
    assert_eq!(s, 200, "{b}");
    let s =
        m.c.client
            .get(format!("{}{chemin}", m.c.base_url))
            .send()
            .await
            .unwrap()
            .status()
            .as_u16();
    assert_eq!(s, 401);
    // Lecture sans trace.
    let avant = nombre_de_traces(&pool).await;
    echeancier(&m.c, 2027).await;
    assert_eq!(nombre_de_traces(&pool).await, avant);
}

// ---------------------------------------------------------------------------
// T-29 — notices traduites dans la langue de l'installation
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t29_notices_en_allemand(pool: MySqlPool) {
    /// Revue de code P1 (L10) : la langue globale des erreurs est rétablie même
    /// si une assertion panique.
    struct LangueRetablie;
    impl Drop for LangueRetablie {
        fn drop(&mut self) {
            kesh_api::errors::init_error_i18n(bundle(), test_config().locale);
        }
    }
    let _retablir = LangueRetablie;
    let mut config = test_config();
    config.locale = kesh_i18n::Locale::DeCh;
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = bundle();
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state = kesh_api::AppState::new_for_tests(
        pool.clone(),
        Arc::new(config),
        Arc::new(rate_limiter),
        i18n.clone(),
    );
    let state = common::horloge::avec_horloge(state, instant("2027-09-01T08:00:00Z"));
    let c = setup_sur(&pool, state).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2020, 1, 1),
        &[effective_trimestrielle(2027)],
    )
    .await;
    let b = echeancier(&c, 2027).await;
    let n = b["notices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["code"] == "VAT_CALENDAR_DUE_DATE_UNCONFIRMED")
        .unwrap_or_else(|| panic!("{b}"));
    const CLE: &str = "vat-return-notice-vat-calendar-due-date-unconfirmed";
    let rendu = |l: kesh_i18n::Locale| {
        i18n.format(&l, CLE, None)
            .replace(['\u{2068}', '\u{2069}'], "")
    };
    let de = rendu(kesh_i18n::Locale::DeCh);
    assert_ne!(de, CLE, "de-CH : clé absente");
    assert_ne!(
        de,
        rendu(kesh_i18n::Locale::FrCh),
        "de-CH retombe sur le français"
    );
    assert_eq!(
        n["message"]
            .as_str()
            .unwrap()
            .replace(['\u{2068}', '\u{2069}'], ""),
        de
    );
}
