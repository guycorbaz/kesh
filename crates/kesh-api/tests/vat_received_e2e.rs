//! Story 87-1a — la validation en rôles différés d'une année en contre-prestations
//! reçues, **par HTTP** (tests prescrits T-d1 à T-d14, T-a1 à T-a5) : facture
//! client, avoir et facture fournisseur écrivent base et TVA en `base_deferred` /
//! `tax_deferred`, la TVA sur l'unique compte différé ; refus
//! `VAT_DEFERRED_ACCOUNT_MISSING` / `…_AMBIGUOUS` sans rien consommer ; le
//! convenu inchangé ; l'avoir sur les comptes de la vente, sans transition
//! (Story 87-3a, H-1 : même mode, mode changé, repli) ; le gel ; la
//! contre-passation et la dévalidation ; le formulaire et la
//! concordance inchangés ; l'ordre des refus ; l'audit ; `deferredAccounts`.
//!
//! Années : 2026 en convenu, 2027 en reçu (méthode effective) ; 2028 réglée au
//! besoin du test, ou laissée sans réglage (date non assujettie). Codes créés par
//! genre, chiffre et catégorie (jamais par un nom du jeu suisse). Fixtures
//! fictives. Pré-requis : MariaDB démarré.

mod common;

use std::collections::HashMap;

use chrono::NaiveDateTime;
use common::tva::*;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use kesh_core::accounting::vat_returns::{
    EnteteFige, InstantaneDecompte, VatReturnKind, instantane_du_formulaire,
};
use kesh_core::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use kesh_db::repositories::vat_returns as vr;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

struct Codes {
    normal: i64,
    reduit: i64,
    export: i64,
    achat: i64,
    achat_50: i64,
    acq: i64,
}

struct M {
    c: Ctx,
    codes: Codes,
    client: i64,
    fournisseur: i64,
    charge: i64,
}

fn recue(year: i32) -> Annee {
    (
        year,
        VatMethod::Effective,
        VatPeriodicity::Quarterly,
        VatConsideration::Received,
    )
}

/// Inscrite dès 2024 ; 2026 en convenu, 2027 en reçu ; TVA due `2200`, impôt
/// préalable `1170`, créanciers `2000` désignés ; arrondi désactivé.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup(pool).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_vat_recoverable_account_id = ?, default_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(c.impot_prealable)
    .bind(c.seeded.accounts["2000"])
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    inscrire(
        pool,
        cid,
        d(2024, 1, 1),
        &[effective_trimestrielle(2026), recue(2027)],
    )
    .await;
    let codes = Codes {
        normal: code(pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await,
        reduit: code(pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await,
        export: code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await,
        achat: code(
            pool,
            cid,
            ("AN", "CH"),
            "purchase",
            Some(400),
            Some("normal"),
        )
        .await,
        achat_50: code(
            pool,
            cid,
            ("A50", "CH"),
            "purchase",
            Some(400),
            Some("normal"),
        )
        .await,
        acq: code(
            pool,
            cid,
            ("Q1", "CH"),
            "acquisition",
            Some(400),
            Some("normal"),
        )
        .await,
    };
    sqlx::query("UPDATE vat_codes SET deductible_pct = 50 WHERE id = ?")
        .bind(codes.achat_50)
        .execute(pool)
        .await
        .unwrap();
    let client: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, FALSE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let fournisseur: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Fournisseur fictif SA', FALSE, TRUE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    let charge = c.seeded.accounts["4000"];
    M {
        c,
        codes,
        client,
        fournisseur,
        charge,
    }
}

/// Un compte différé de la société (`VatPayableDeferred` au passif,
/// `VatRecoverableDeferred` à l'actif).
async fn differe(m: &M, numero: &str, role: &str) -> i64 {
    let typ = if role == "VatPayableDeferred" {
        "Liability"
    } else {
        "Asset"
    };
    compte(&m.c.pool, m.c.seeded.company_id, numero, typ, role).await
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

async fn sql(m: &M, requete: &str, id: i64) {
    sqlx::query(sqlx::AssertSqlSafe(requete))
        .bind(id)
        .execute(&m.c.pool)
        .await
        .unwrap();
}

async fn reglage_tva_due(m: &M, compte: Option<i64>) {
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(compte)
    .bind(m.c.seeded.company_id)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

async fn regler_annee(m: &M, year: i32, methode: VatMethod, mode: VatConsideration) {
    sqlx::query(
        "INSERT INTO vat_years (company_id, year, method, periodicity, consideration, \
         received_authorized_on, afc_reference) VALUES (?, ?, ?, 'quarterly', ?, ?, ?) \
         ON DUPLICATE KEY UPDATE method = VALUES(method), \
         consideration = VALUES(consideration), \
         received_authorized_on = VALUES(received_authorized_on), \
         afc_reference = VALUES(afc_reference)",
    )
    .bind(m.c.seeded.company_id)
    .bind(year)
    .bind(methode.as_str())
    .bind(mode.as_str())
    .bind((mode == VatConsideration::Received).then(|| d(year - 1, 12, 1)))
    .bind((mode == VatConsideration::Received).then_some("Décision fictive"))
    .execute(&m.c.pool)
    .await
    .unwrap();
}

fn ligne(code: i64, prix: &str, taux: &str) -> Value {
    json!({ "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "vatCodeId": code })
}

/// Un brouillon de facture ; rend son identifiant.
async fn brouillon(m: &M, date: &str, lignes: Vec<Value>) -> i64 {
    let (s, b) = post(
        &m.c,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

async fn valider(m: &M, id: i64) -> (u16, Value) {
    post(&m.c, &format!("/api/v1/invoices/{id}/validate"), json!({})).await
}

/// Une facture créée et validée ; rend `(id, réponse)`.
async fn facture(m: &M, date: &str, lignes: Vec<Value>) -> (i64, Value) {
    let id = brouillon(m, date, lignes).await;
    let (s, v) = valider(m, id).await;
    assert_eq!(s, 200, "{v}");
    (id, v)
}

async fn avoir(m: &M, id: i64, date: &str) -> (u16, Value) {
    post(
        &m.c,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": date }),
    )
    .await
}

/// Une pièce fournisseur, numérotée d'office.
fn piece(m: &M, date: &str, lignes: Vec<Value>) -> Value {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    json!({ "contactId": m.fournisseur, "supplierInvoiceNumber": format!("R{n}"),
        "invoiceDate": date, "dueDate": null, "lines": lignes })
}

fn achat(m: &M, prix: &str, taux: &str, code: i64) -> Value {
    json!({ "description": "Fourniture", "quantity": "1", "unitPrice": prix,
        "vatRate": taux, "expenseAccountId": m.charge, "vatCodeId": code })
}

async fn achat_valide(m: &M, corps: Value) -> (u16, Value) {
    let (s, b) = post(&m.c, "/api/v1/supplier-invoices", corps).await;
    assert_eq!(s, 201, "{b}");
    post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}/validate", b["id"]),
        json!({ "version": b["version"] }),
    )
    .await
}

/// Une ligne d'écriture : `(compte, débit, crédit, code, rôle, groupe, base déclarée)`.
type Ligne = (
    i64,
    Decimal,
    Decimal,
    Option<i64>,
    Option<String>,
    Option<i16>,
    Option<Decimal>,
);

async fn lignes(pool: &MySqlPool, entry_id: i64) -> Vec<Ligne> {
    sqlx::query_as(
        "SELECT account_id, debit, credit, vat_code_id, vat_role, vat_group, vat_base_amount \
         FROM journal_entry_lines WHERE entry_id = ? ORDER BY line_order",
    )
    .bind(entry_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

fn role(l: &Ligne) -> Option<&str> {
    l.4.as_deref()
}

fn je(v: &Value) -> i64 {
    v["journalEntryId"].as_i64().unwrap()
}

async fn trace(pool: &MySqlPool, action: &str, entity_id: i64) -> Value {
    let raw: Vec<u8> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = ? AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .bind(entity_id)
    .fetch_one(pool)
    .await
    .unwrap();
    serde_json::from_slice(&raw).unwrap()
}

/// Les compteurs de numéros de la société (factures, avoirs, écritures) et le
/// nombre d'écritures.
async fn compteurs(m: &M) -> (i64, i64, i64, i64) {
    let cid = m.c.seeded.company_id;
    let somme = |table: &'static str| {
        let pool = m.c.pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
                "SELECT CAST(COALESCE(SUM(next_number), 0) AS SIGNED) FROM {table} \
                 WHERE company_id = ?"
            )))
            .bind(cid)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    let ecritures: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries WHERE company_id = ?")
            .bind(cid)
            .fetch_one(&m.c.pool)
            .await
            .unwrap();
    (
        somme("invoice_number_sequences").await,
        somme("credit_note_number_sequences").await,
        somme("journal_entry_number_sequences").await,
        ecritures,
    )
}

/// Le solde d'un compte (débit − crédit) sur tout le grand livre.
async fn solde(m: &M, compte: i64) -> Decimal {
    sqlx::query_scalar(
        "SELECT COALESCE(SUM(debit - credit), 0) FROM journal_entry_lines WHERE account_id = ?",
    )
    .bind(compte)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

fn refus(s: u16, v: &Value) -> (u16, &str) {
    (s, code_erreur(v))
}

// ---------------------------------------------------------------------------
// Facture client (AC-5, AC-10)
// ---------------------------------------------------------------------------

/// T-d1, T-d13 — année en reçu, deux codes imposables et une exportation : bases
/// `base_deferred` codées, une ligne `tax_deferred` par code sur l'unique compte
/// différé, créance première au débit, arrondi dernière ligne ; mêmes montants
/// qu'en convenu ; l'audit porte l'instantané de `journal_entry.created`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d1_la_facture_recue_s_ecrit_en_roles_differes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let arrondi = kesh_db::test_fixtures::designate_rounding_account(&pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET round_to_5_centimes = TRUE WHERE company_id = ?",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    let lignes_facture = || {
        vec![
            ligne(m.codes.normal, "101", "8.1"),
            ligne(m.codes.reduit, "50", "2.6"),
            ligne(m.codes.export, "30", "0"),
        ]
    };
    let (id, v) = facture(&m, "2027-03-10", lignes_facture()).await;
    let l = lignes(&pool, je(&v)).await;
    // Créance première au débit, arrondi dernière ligne.
    assert_eq!(l[0].0, m.c.seeded.accounts["1100"]);
    assert!(l[0].1 > Decimal::ZERO && l[0].3.is_none(), "{l:?}");
    assert_eq!(l.last().unwrap().0, arrondi, "{l:?}");
    // Bases différées, codées ; TVA différée sur l'unique compte différé.
    let bases: Vec<&Ligne> = l
        .iter()
        .filter(|x| role(x) == Some("base_deferred"))
        .collect();
    assert_eq!(bases.len(), 3, "{l:?}");
    assert!(bases.iter().all(|b| b.3.is_some() && b.5.is_some()));
    let tva: Vec<&Ligne> = l
        .iter()
        .filter(|x| role(x) == Some("tax_deferred"))
        .collect();
    assert_eq!(tva.len(), 2, "{l:?}");
    assert!(tva.iter().all(|t| t.0 == dif), "{l:?}");
    assert!(
        l.iter()
            .all(|x| role(x) != Some("tax") && role(x) != Some("base"))
    );
    assert!(
        !l.iter().any(|x| x.0 == m.c.tva_due),
        "aucune ligne sur la TVA due"
    );
    // Mêmes montants qu'en convenu.
    let (_, v26) = facture(&m, "2026-03-10", lignes_facture()).await;
    let l26 = lignes(&pool, je(&v26)).await;
    let montants = |x: &[Ligne]| x.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>();
    assert_eq!(montants(&l), montants(&l26));
    assert!(
        l26.iter()
            .any(|x| role(x) == Some("tax") && x.0 == m.c.tva_due)
    );
    // T-d13 — l'audit `invoice.validated`.
    let audit = trace(&pool, "invoice.validated", id).await;
    let e = &audit["journalEntry"];
    let lignes_audit = e["lines"].as_array().unwrap();
    assert!(
        lignes_audit[0].get("vat").is_none(),
        "créance sans `vat` : {e}"
    );
    assert!(
        lignes_audit
            .iter()
            .any(|x| x["vat"]["role"] == "tax_deferred" && x["vat"]["codeId"].is_i64()),
        "{e}"
    );
    assert!(
        lignes_audit
            .iter()
            .any(|x| x["vat"]["role"] == "base_deferred" && x["vat"]["group"].is_i64())
    );
    let mut cree = trace(&pool, "journal_entry.created", je(&v)).await;
    cree.as_object_mut().unwrap().remove("vatWarnings");
    assert_eq!(e, &cree, "même instantané que journal_entry.created");
    // Convenu : les clés d'avant gardées, plus `version`.
    let a26 = trace(&pool, "invoice.validated", v26["id"].as_i64().unwrap()).await;
    for cle in [
        "id",
        "entryNumber",
        "journal",
        "entryDate",
        "description",
        "version",
    ] {
        assert!(a26["journalEntry"].get(cle).is_some(), "{cle} : {a26}");
    }
    for cle in ["accountId", "lineOrder", "debit", "credit"] {
        assert!(a26["journalEntry"]["lines"][0].get(cle).is_some(), "{cle}");
    }
}

/// T-d2 — la frontière C-0-6 : réglée 2026 en convenu, 2027 en reçu ; la facture
/// du 31.12.2026 est ordinaire, celle du 01.01.2027 différée, validées le même jour.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d2_le_mode_se_lit_a_la_date_de_la_piece(pool: MySqlPool) {
    let m = monter(&pool).await;
    differe(&m, "2201", "VatPayableDeferred").await;
    let (_, a) = facture(&m, "2026-12-31", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (_, b) = facture(&m, "2027-01-01", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let la = lignes(&pool, je(&a)).await;
    let lb = lignes(&pool, je(&b)).await;
    assert!(la.iter().any(|x| role(x) == Some("tax")), "{la:?}");
    assert!(lb.iter().any(|x| role(x) == Some("tax_deferred")), "{lb:?}");
}

/// T-d3, T-a1 — aucun compte différé → 400 `VAT_DEFERRED_ACCOUNT_MISSING`, rien
/// consommé ; deux → `…_AMBIGUOUS`, identifiants triés.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d3_aucun_ou_deux_comptes_differes_refusent_sans_rien_consommer(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = brouillon(&m, "2027-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let avant = compteurs(&m).await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_MISSING"), "{v}");
    assert_eq!(v["error"]["details"]["accountRole"], "VatPayableDeferred");
    let msg = v["error"]["message"].as_str().unwrap();
    assert!(msg.contains("TVA due sur créances ouvertes"), "{msg}");
    assert_eq!(compteurs(&m).await, avant, "aucun numéro consommé");
    let numero: Option<String> =
        sqlx::query_scalar("SELECT invoice_number FROM invoices WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(numero, None);
    let b = differe(&m, "2209", "VatPayableDeferred").await;
    let a = differe(&m, "2201", "VatPayableDeferred").await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_AMBIGUOUS"), "{v}");
    let mut tries = vec![a, b];
    tries.sort_unstable();
    assert_eq!(v["error"]["details"]["accountIds"], json!(tries));
    assert_eq!(compteurs(&m).await, avant);
}

/// T-d4 — un compte archivé, non imputable, en devise ou d'une autre société
/// n'est pas candidat ; un valide plus un archivé → le valide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d4_les_non_candidats(pool: MySqlPool) {
    let m = monter(&pool).await;
    let archive = differe(&m, "2201", "VatPayableDeferred").await;
    sql(
        &m,
        "UPDATE accounts SET active = FALSE WHERE id = ?",
        archive,
    )
    .await;
    let id = brouillon(&m, "2027-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_MISSING"), "{v}");
    let valide = differe(&m, "2202", "VatPayableDeferred").await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    assert!(lignes(&pool, je(&v)).await.iter().any(|x| x.0 == valide));
}

/// T-d5 — une facture toute exonérée d'une année en reçu, sans compte différé :
/// validée, bases `base_deferred`, aucun refus (M7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d5_sans_tva_aucun_compte_differe_n_est_exige(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (_, v) = facture(&m, "2027-03-10", vec![ligne(m.codes.export, "100", "0")]).await;
    let l = lignes(&pool, je(&v)).await;
    assert_eq!(role(&l[1]), Some("base_deferred"), "{l:?}");
    assert_eq!(l.len(), 2);
}

/// T-d6 — convenu et date non assujettie inchangés, même avec deux comptes
/// différés qui refuseraient en reçu (M8).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d6_hors_recu_rien_de_differe_n_est_lu(pool: MySqlPool) {
    let m = monter(&pool).await;
    differe(&m, "2201", "VatPayableDeferred").await;
    differe(&m, "2202", "VatPayableDeferred").await;
    let (_, v) = facture(&m, "2026-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let l = lignes(&pool, je(&v)).await;
    assert!(l.iter().all(|x| role(x) != Some("tax_deferred")), "{l:?}");
    assert!(
        l.iter()
            .any(|x| role(x) == Some("tax") && x.0 == m.c.tva_due)
    );
    // Date non assujettie (2028 sans réglage) : sans code, écriture d'avant.
    let id = brouillon(
        &m,
        "2028-03-10",
        vec![
            json!({ "description": "Prestation fictive", "quantity": "1",
            "unitPrice": "100", "vatRate": "8.1" }),
        ],
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    assert!(lignes(&pool, je(&v)).await.iter().all(|x| x.3.is_none()));
}

/// T-d10 — le gel : une facture d'une année en reçu datée d'une période déposée
/// → `409 VAT_PERIOD_FILED` (une ligne différée est une ligne codée).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d10_une_periode_deposee_gele_la_validation_differee(pool: MySqlPool) {
    let m = monter(&pool).await;
    differe(&m, "2201", "VatPayableDeferred").await;
    let id = brouillon(&m, "2027-02-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    deposer_t1(&m, 2027).await;
    // ⚠️ Vérifie le refus d'aujourd'hui de la règle COMMUNE des écritures codées
    // (aucune garde propre au reçu) : ce test changera quand le refus d'une
    // période déposée deviendra un avertissement (consigne du décideur TVA).
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (409, "VAT_PERIOD_FILED"), "{v}");
}

fn instantane_t1(year: i32) -> InstantaneDecompte {
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(year, 1, 1),
            au: d(year, 3, 31),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2024, 1, 1),
            au: None,
        }],
        lignes: Vec::new(),
        codes: HashMap::new(),
        taux: HashMap::new(),
        historique_des_taux: Vec::new(),
        aujourd_hui: d(year + 1, 1, 1),
        activites: HashMap::new(),
        taux_nets: HashMap::new(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0
}

/// Le premier trimestre de `year` déposé (aucune ligne comptée : le gel suffit).
async fn deposer_t1(m: &M, year: i32) {
    let s = &m.c.seeded;
    let instant: NaiveDateTime = d(year + 1, 1, 10).and_hms_opt(10, 0, 0).unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let r = vr::create_draft_in_tx(
        &mut tx,
        s.company_id,
        s.admin_user_id,
        instant,
        VatReturnKind::Initial,
        None,
        &instantane_t1(year),
        &[],
    )
    .await
    .unwrap();
    vr::lock_for_filing_in_tx(&mut tx, s.company_id, r.id, r.version)
        .await
        .unwrap();
    vr::mark_filed_in_tx(&mut tx, s.company_id, r.id, s.admin_user_id, instant, None)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

/// T-d14 — l'ordre des refus en reçu, facture client et fournisseur ; la TDFN et
/// le forfait en reçu ne lisent rien de différé (M17, M11, M12, M18, M9).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d14_l_ordre_des_refus_en_recu(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lignes_ = || vec![ligne(m.codes.normal, "100", "8.1")];
    // Sans compte de TVA due aux réglages ni compte différé : le générateur d'abord.
    reglage_tva_due(&m, None).await;
    let id = brouillon(&m, "2027-03-10", lignes_()).await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "CONFIGURATION_REQUIRED"), "{v}");
    // Avec le réglage, sans compte différé : le compte différé.
    reglage_tva_due(&m, Some(m.c.tva_due)).await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_MISSING"), "{v}");
    // Compte de TVA due sans le rôle `VatPayable` : (2 sexies), avant tout.
    reglage_tva_due(&m, Some(m.c.seeded.accounts["2000"])).await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "DESIGNATED_ACCOUNT_WRONG_TYPE"), "{v}");
    reglage_tva_due(&m, Some(m.c.tva_due)).await;
    // Sans exercice : l'exercice avant le compte différé.
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(m.c.seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, v) = valider(&m, id).await;
    assert_eq!(refus(s, &v), (400, "FISCAL_YEAR_INVALID"), "{v}");
    sqlx::query("UPDATE fiscal_years SET status = 'Open' WHERE id = ?")
        .bind(m.c.seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    // Une ligne chiffrée sans code : `VAT_CODE_REQUIRED`, comme en convenu.
    let sans = brouillon(
        &m,
        "2027-03-10",
        vec![
            json!({ "description": "Prestation fictive", "quantity": "1",
            "unitPrice": "100", "vatRate": "8.1" }),
        ],
    )
    .await;
    let (s, v) = valider(&m, sans).await;
    assert_eq!(refus(s, &v), (400, "VAT_CODE_REQUIRED"), "{v}");
    // Compte de TVA due non imputable, en reçu : validée (il n'est plus écrit, M9).
    differe(&m, "2201", "VatPayableDeferred").await;
    sql(
        &m,
        "UPDATE accounts SET postable = FALSE WHERE id = ?",
        m.c.tva_due,
    )
    .await;
    let (s, v) = valider(&m, id).await;
    assert_eq!(s, 200, "{v}");
    assert!(
        !v["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w["details"]["reason"] == "received"),
        "{v}"
    );
    // TDFN et forfait en reçu : sans code, aucun compte différé lu — deux comptes
    // différés (qui refuseraient en ambiguïté) et un compte de TVA due non
    // imputable (que `check_written` refuse) → `ACCOUNT_NOT_POSTABLE`.
    differe(&m, "2202", "VatPayableDeferred").await;
    // Raison `received` pour les deux (Epic 86 : la méthode n'est plus une raison).
    for methode in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        regler_annee(&m, 2027, methode, VatConsideration::Received).await;
        let id = brouillon(&m, "2027-03-10", lignes_()).await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(
            refus(s, &v),
            (400, "ACCOUNT_NOT_POSTABLE"),
            "{methode:?} : {v}"
        );
        sql(
            &m,
            "UPDATE accounts SET postable = TRUE WHERE id = ?",
            m.c.tva_due,
        )
        .await;
        let (s, v) = valider(&m, id).await;
        assert_eq!(s, 200, "{methode:?} : {v}");
        assert_eq!(
            v["warnings"][0]["details"]["reason"], "received",
            "{methode:?} : {v}"
        );
        assert!(lignes(&pool, je(&v)).await.iter().all(|x| x.3.is_none()));
        // Fournisseur : écriture sans code, aucun compte différé lu.
        let (s, v) = achat_valide(
            &m,
            piece(
                &m,
                "2027-03-10",
                vec![achat(&m, "100", "8.1", m.codes.achat)],
            ),
        )
        .await;
        assert_eq!(s, 200, "{methode:?} : {v}");
        sql(
            &m,
            "UPDATE accounts SET postable = FALSE WHERE id = ?",
            m.c.tva_due,
        )
        .await;
    }
    sql(
        &m,
        "UPDATE accounts SET postable = TRUE WHERE id = ?",
        m.c.tva_due,
    )
    .await;
    regler_annee(&m, 2027, VatMethod::Effective, VatConsideration::Received).await;
    // Fournisseur : sans compte d'impôt préalable aux réglages.
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = NULL \
         WHERE company_id = ?",
    )
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let corps = || {
        piece(
            &m,
            "2027-03-10",
            vec![achat(&m, "100", "8.1", m.codes.achat)],
        )
    };
    let (s, v) = achat_valide(&m, corps()).await;
    assert_eq!(refus(s, &v), (400, "CONFIGURATION_REQUIRED"), "{v}");
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.c.seeded.accounts["1000"])
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    // Compte d'impôt préalable sans son rôle : (2 quater), avant le compte différé.
    let (s, v) = achat_valide(&m, corps()).await;
    assert_eq!(refus(s, &v), (400, "SUPPLIER_VAT_ACCOUNT_INVALID"), "{v}");
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ? \
         WHERE company_id = ?",
    )
    .bind(m.c.impot_prealable)
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    // Avec le réglage, sans compte d'impôt préalable différé.
    let (s, v) = achat_valide(&m, corps()).await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_MISSING"), "{v}");
    assert_eq!(
        v["error"]["details"]["accountRole"],
        "VatRecoverableDeferred"
    );
    // Une ligne sans code : `VAT_CODE_REQUIRED`.
    let mut sans = achat(&m, "100", "8.1", m.codes.achat);
    sans.as_object_mut().unwrap().remove("vatCodeId");
    let (s, v) = achat_valide(&m, piece(&m, "2027-03-10", vec![sans])).await;
    assert_eq!(refus(s, &v), (400, "VAT_CODE_REQUIRED"), "{v}");
}

// ---------------------------------------------------------------------------
// Facture fournisseur (AC-6)
// ---------------------------------------------------------------------------

/// T-d9, T-d13 ter, T-a1 — année en reçu : bases `base_deferred` au débit de la
/// charge, `tax_deferred` sur l'impôt préalable différé ; part non déductible sur
/// la charge ; acquisition (dette et déduction différées) ; TVA d'importation à
/// base déclarée ; ambiguïté côté impôt préalable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d9_la_facture_fournisseur_recue(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ip = differe(&m, "1171", "VatRecoverableDeferred").await;
    // Acquisition sans compte de TVA due différée : refusée.
    let (s, v) = achat_valide(
        &m,
        piece(&m, "2027-03-10", vec![achat(&m, "1000", "0", m.codes.acq)]),
    )
    .await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_MISSING"), "{v}");
    assert_eq!(v["error"]["details"]["accountRole"], "VatPayableDeferred");
    let due = differe(&m, "2201", "VatPayableDeferred").await;
    let mut importation = achat(&m, "40", "0", m.codes.achat);
    importation["declaredBaseAmount"] = json!("500.00");
    let (s, v) = achat_valide(
        &m,
        piece(
            &m,
            "2027-03-10",
            vec![
                achat(&m, "100", "8.1", m.codes.achat),
                achat(&m, "100", "8.1", m.codes.achat_50),
                achat(&m, "1000", "0", m.codes.acq),
                importation,
            ],
        ),
    )
    .await;
    assert_eq!(s, 200, "{v}");
    let ecriture = v["purchaseJournalEntryId"].as_i64().unwrap();
    let l = lignes(&pool, ecriture).await;
    assert!(
        l.iter().all(|x| x.3.is_none()
            || role(x) == Some("base_deferred")
            || role(x) == Some("tax_deferred")
            || (role(x) == Some("tax") && x.6.is_some())),
        "{l:?}"
    );
    assert!(
        l.iter()
            .all(|x| x.0 != m.c.tva_due && (x.0 != m.c.impot_prealable || x.6.is_some())),
        "{l:?}"
    );
    // Impôt préalable au débit du compte différé ; dette d'acquisition au crédit
    // du compte de TVA due différée.
    assert!(
        l.iter()
            .any(|x| x.0 == ip && x.1 > Decimal::ZERO && role(x) == Some("tax_deferred"))
    );
    assert!(
        l.iter()
            .any(|x| x.0 == due && x.2 > Decimal::ZERO && role(x) == Some("tax_deferred"))
    );
    // La TVA d'importation (base déclarée) n'est jamais différée (C-0-23) : `tax`
    // sur le compte d'impôt préalable des réglages, base déclarée gardée.
    assert!(
        l.iter().any(|x| x.0 == m.c.impot_prealable
            && role(x) == Some("tax")
            && x.6 == Some(dec!(500))),
        "{l:?}"
    );
    assert!(
        l.iter()
            .all(|x| !(role(x) == Some("tax_deferred") && x.6.is_some())),
        "{l:?}"
    );

    // La part non déductible reste sur la charge (sans code ou en base différée).
    assert!(
        l.iter()
            .filter(|x| x.0 == m.charge)
            .all(|x| x.3.is_none() || role(x) == Some("base_deferred")),
        "{l:?}"
    );
    // T-d13 ter — l'audit.
    let audit = trace(
        &pool,
        "supplier_invoice.validated",
        v["id"].as_i64().unwrap(),
    )
    .await;
    assert_eq!(audit["journalEntryId"], json!(ecriture));
    assert!(
        audit["journalEntry"]["lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["vat"]["role"] == "tax_deferred" && x["accountId"] == json!(ip)),
        "{audit}"
    );
    // Deux comptes d'impôt préalable différé : ambiguïté.
    let ip2 = differe(&m, "1172", "VatRecoverableDeferred").await;
    let (s, v) = achat_valide(
        &m,
        piece(
            &m,
            "2027-03-11",
            vec![achat(&m, "100", "8.1", m.codes.achat)],
        ),
    )
    .await;
    assert_eq!(refus(s, &v), (400, "VAT_DEFERRED_ACCOUNT_AMBIGUOUS"), "{v}");
    assert_eq!(v["error"]["details"]["accountIds"], json!([ip, ip2]));
}

/// T-d11 — la contre-passation recopie les rôles et comptes différés d'origine
/// sans contrôle (un compte différé ajouté depuis ne refuse rien) ; la
/// dévalidation supprime les deux écritures.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d11_annulation_et_devalidation(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ip = differe(&m, "1171", "VatRecoverableDeferred").await;
    let (s, v) = achat_valide(
        &m,
        piece(
            &m,
            "2027-03-10",
            vec![achat(&m, "100", "8.1", m.codes.achat)],
        ),
    )
    .await;
    assert_eq!(s, 200, "{v}");
    let origine = v["purchaseJournalEntryId"].as_i64().unwrap();
    differe(&m, "1172", "VatRecoverableDeferred").await;
    let (s, c) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}/cancel", v["id"]),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{c}");
    let inverse: i64 =
        sqlx::query_scalar("SELECT id FROM journal_entries WHERE reverses_entry_id = ?")
            .bind(origine)
            .fetch_one(&pool)
            .await
            .unwrap();
    let li = lignes(&pool, inverse).await;
    assert!(
        li.iter()
            .any(|x| x.0 == ip && x.2 > Decimal::ZERO && role(x) == Some("tax_deferred")),
        "{li:?}"
    );
    assert_eq!(solde(&m, ip).await, Decimal::ZERO);
    // Dévalidation : les deux écritures supprimées.
    let (s, u) = post(
        &m.c,
        &format!("/api/v1/supplier-invoices/{}/unvalidate", v["id"]),
        json!({ "version": c["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{u}");
    let restantes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE vat_role IN ('base_deferred', \
         'tax_deferred')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(restantes, 0);
}

/// T-d12 — une écriture différée (posée par SQL, datée d'une période d'une
/// année en convenu) ne change ni le formulaire ni la concordance.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d12_formulaire_et_concordance_inchanges(pool: MySqlPool) {
    let m = monter(&pool).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    facture(&m, "2026-02-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (s, f_avant) = get(&m.c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f_avant}");
    let (s, c_avant) = get(&m.c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(s, 200, "{c_avant}");
    let a = &m.c.seeded.accounts;
    poser_sql(
        &m.c,
        d(2026, 2, 11),
        &[
            (a["1100"], "108.10", "0", None),
            (
                a["3000"],
                "0",
                "100",
                Some((m.codes.normal, "base_deferred", 1)),
            ),
            (dif, "0", "8.10", Some((m.codes.normal, "tax_deferred", 1))),
        ],
    )
    .await;
    let (_, f_apres) = get(&m.c, "/api/v1/vat-periods/2026/1/form").await;
    let (_, c_apres) = get(&m.c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(f_avant["figures"], f_apres["figures"]);
    for cle in ["ledger", "form", "difference", "discrepancies"] {
        assert_eq!(c_avant[cle], c_apres[cle], "{cle} : {c_apres}");
    }
}

// ---------------------------------------------------------------------------
// L'avoir (AC-7)
// ---------------------------------------------------------------------------

/// T-d7, T-d13 bis, T-a1 — même mode : le miroir contre-passe sur le compte
/// différé de la vente, même après que le rôle a été déplacé et multiplié ; le
/// différé de la pièce revient à zéro ; compte relu archivé → `ACCOUNT_ARCHIVED`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d7_l_avoir_du_meme_mode(pool: MySqlPool) {
    let m = monter(&pool).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    let (id, v) = facture(&m, "2027-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let vente = lignes(&pool, je(&v)).await;
    // Le rôle porté depuis par deux autres comptes : aucun refus d'ambiguïté,
    // aucun choix — le miroir garde le compte de la vente.
    differe(&m, "2202", "VatPayableDeferred").await;
    differe(&m, "2203", "VatPayableDeferred").await;
    let (s, cn) = avoir(&m, id, "2027-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "Coder, sans avertissement");
    let l = lignes(&pool, je(&cn)).await;
    let attendu: Vec<Ligne> = vente
        .iter()
        .map(|(a, d, k, c, r, g, b)| (*a, *k, *d, *c, r.clone(), *g, *b))
        .collect();
    assert_eq!(l, attendu, "miroir ligne par ligne");
    assert_eq!(solde(&m, dif).await, Decimal::ZERO);
    let audit = trace(&pool, "credit_note.created", cn["id"].as_i64().unwrap()).await;
    assert_eq!(audit["journalEntryId"], json!(je(&cn)));
    let roles_audit: Vec<&str> = audit["journalEntry"]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|x| x["vat"]["role"].as_str())
        .collect();
    assert!(roles_audit.contains(&"tax_deferred") && roles_audit.contains(&"base_deferred"));
}

/// T-d7 (suite) — le rôle **retiré** du compte de la vente depuis : la ligne
/// `tax_deferred` sur un compte sans rôle est refusée au rang 6 par l'étape 4 de
/// la décision (85-5), qui replie, signalé (`code_unusable`), sur le même compte ;
/// le différé de la pièce revient à zéro (écart à la lettre de T-d7, Change Log).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d7_le_role_retire_replie_sur_le_compte_de_la_vente(pool: MySqlPool) {
    let m = monter(&pool).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    sql(&m, "UPDATE accounts SET role = NULL WHERE id = ?", dif).await;
    differe(&m, "2202", "VatPayableDeferred").await;
    let (s, cn) = avoir(&m, id, "2027-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason": "code_unusable",
            "refusal": "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT" } }])
    );
    assert_eq!(solde(&m, dif).await, Decimal::ZERO);
}

/// T-d7 (suite) — le compte de TVA relu sur la vente, archivé depuis, refuse
/// l'avoir (`ACCOUNT_ARCHIVED`, compte nommé), avant l'exercice.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d7_le_compte_differe_archive_refuse_l_avoir(pool: MySqlPool) {
    let m = monter(&pool).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    let (id, _) = facture(&m, "2027-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    sql(&m, "UPDATE accounts SET active = FALSE WHERE id = ?", dif).await;
    let (s, cn) = avoir(&m, id, "2027-04-20").await;
    assert_eq!(refus(s, &cn), (400, "ACCOUNT_ARCHIVED"), "{cn}");
}

/// T-d7 bis — le repli d'une vente différée s'écrit sur le compte différé de la
/// vente (même mode, date non assujettie, TDFN, avoir en convenu : C-0-21) ;
/// une vente non codée replie sur son compte ordinaire sans lire
/// de compte différé (M16, M19).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d7_bis_les_replis(pool: MySqlPool) {
    let m = monter(&pool).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    // Code désactivé depuis une vente 2027, avoir 2027 : repli signalé.
    let (a, _) = facture(&m, "2027-03-10", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    let (b, _) = facture(&m, "2027-03-11", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    let (c, _) = facture(&m, "2027-03-12", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    let (e, _) = facture(&m, "2027-03-13", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    sql(
        &m,
        "UPDATE vat_codes SET active = FALSE WHERE id = ?",
        m.codes.reduit,
    )
    .await;
    let (s, cn) = avoir(&m, a, "2027-04-20").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "code_unusable",
        "{cn}"
    );
    let l = lignes(&pool, je(&cn)).await;
    assert!(l.iter().all(|x| x.3.is_none()), "{l:?}");
    assert!(l.iter().any(|x| x.0 == dif && x.1 == dec!(2.60)), "{l:?}");
    // Date non assujettie (2028 sans réglage), réglage de TVA due vidé : repli
    // sans avertissement, même compte, aucun refus.
    reglage_tva_due(&m, None).await;
    let (s, cn) = avoir(&m, b, "2028-02-10").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]));
    assert!(
        lignes(&pool, je(&cn))
            .await
            .iter()
            .any(|x| x.0 == dif && x.1 == dec!(2.60))
    );
    // 2028 en TDFN, reçue : repli signalé (raison `received`), même compte.
    regler_annee(&m, 2028, VatMethod::NetTaxRate, VatConsideration::Received).await;
    let (s, cn) = avoir(&m, c, "2028-02-10").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"][0]["details"]["reason"], "received", "{cn}");
    assert!(
        lignes(&pool, je(&cn))
            .await
            .iter()
            .any(|x| x.0 == dif && x.1 == dec!(2.60))
    );
    // 2028 en convenu, code désactivé : la vente reçue se contre-passe en rôles
    // différés (C-0-21, C-1a-20), le repli aussi, sur le compte différé de la vente.
    reglage_tva_due(&m, Some(m.c.tva_due)).await;
    regler_annee(&m, 2028, VatMethod::Effective, VatConsideration::Agreed).await;
    let (s, cn) = avoir(&m, e, "2028-02-10").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "code_unusable",
        "{cn}"
    );
    let l = lignes(&pool, je(&cn)).await;
    assert!(l.iter().any(|x| x.0 == dif && x.1 == dec!(2.60)), "{l:?}");
    assert!(l.iter().all(|x| x.0 != m.c.tva_due), "{l:?}");
}

/// Ventes 2027 écrites en reçu, gestes datés d'une année **en TDFN convenue**
/// (servie depuis l'Epic 86) : la vente différée est « à TVA séparée », l'avoir
/// se replie (`sale_method_differs`) sur le compte différé de la vente, sans
/// code ; l'encaissement est refusé, aucune ligne de TVA n'étant admise en TDFN
/// (limite du manuel) ; la vente différée sans TVA (exportation) se
/// contre-passe codée, en base différée — rien n'entre au décompte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_vente_differee_face_a_une_annee_en_tdfn(pool: MySqlPool) {
    let m = monter(&pool).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    let (a, _) = facture(&m, "2027-03-10", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    let (b, v) = facture(&m, "2027-03-11", vec![ligne(m.codes.reduit, "100", "2.6")]).await;
    let (x, _) = facture(&m, "2027-03-12", vec![ligne(m.codes.export, "100", "0")]).await;
    regler_annee(&m, 2028, VatMethod::NetTaxRate, VatConsideration::Agreed).await;

    let (s, cn) = avoir(&m, a, "2028-02-10").await;
    assert_eq!(s, 201, "{cn}");
    let w = &cn["warnings"][0]["details"];
    assert_eq!(w["reason"], "sale_method_differs", "{cn}");
    assert_eq!(w["documentMethod"], "net_tax_rate", "{cn}");
    assert_eq!(w["saleForm"], "separate_vat", "{cn}");
    let l = lignes(&pool, je(&cn)).await;
    assert!(l.iter().any(|x| x.0 == dif && x.1 == dec!(2.60)), "{l:?}");
    assert!(l.iter().all(|x| x.3.is_none()), "{l:?}");

    let avant = compteurs(&m).await;
    let (s, r) = post(
        &m.c,
        &format!("/api/v1/invoices/{b}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": "102.60", "settledOn": "2028-02-10", "version": v["version"] }),
    )
    .await;
    assert_eq!(refus(s, &r), (400, "VAT_TAX_LINE_NOT_ALLOWED"), "{r}");
    assert_eq!(compteurs(&m).await, avant, "rien d'écrit");

    let (s, cn) = avoir(&m, x, "2028-02-11").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "{cn}");
    let l = lignes(&pool, je(&cn)).await;
    let codees: Vec<_> = l.iter().filter(|x| x.3.is_some()).collect();
    assert_eq!(codees.len(), 1, "{l:?}");
    assert_eq!(role(codees[0]), Some("base_deferred"), "{l:?}");
    assert_eq!(codees[0].1, dec!(100), "{l:?}");
}

/// T-d7 bis (fin) — vente non codée, avoir d'une année en reçu, aucun compte
/// différé dans la société : repli `origin_not_coded` sur le compte ordinaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d7_bis_la_vente_non_codee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = brouillon(&m, "2026-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    valider_sans_codes(&pool, m.c.seeded.company_id, id, m.c.seeded.admin_user_id).await;
    let (s, cn) = avoir(&m, id, "2027-02-10").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(
        cn["warnings"][0]["details"]["reason"], "origin_not_coded",
        "{cn}"
    );
    assert!(
        lignes(&pool, je(&cn))
            .await
            .iter()
            .any(|x| x.0 == m.c.tva_due && x.1 == dec!(8.10))
    );
}

/// T-d8 — vente 2027 écrite en reçu, avoir daté de 2028 en convenu, vente non
/// transitionnée (décision du décideur TVA C-0-21, choix C-1a-20 ; revue de code P2, M1) : le miroir contre-passe en rôles
/// différés sur les comptes de la vente — le compte différé de la pièce revient à
/// zéro, le formulaire de la période de l'avoir est inchangé, aucun compte des
/// réglages n'est lu (réglage vidé : aucun refus). Vente 2026 en convenu, avoir
/// 2027 en reçu sans transition → TVA due, rôles ordinaires (Story 87-3a, revue
/// P2, H-1 ; avant elle : TVA différée). M5, M21.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_d8_l_avoir_a_mode_change(pool: MySqlPool) {
    let m = monter(&pool).await;
    regler_annee(&m, 2028, VatMethod::Effective, VatConsideration::Agreed).await;
    let dif = differe(&m, "2201", "VatPayableDeferred").await;
    let mut ventes = Vec::new();
    for j in 1..=3 {
        let (id, _) = facture(
            &m,
            &format!("2027-03-{j:02}"),
            vec![ligne(m.codes.normal, "100", "8.1")],
        )
        .await;
        ventes.push(id);
    }
    let (s, f_avant) = get(&m.c, "/api/v1/vat-periods/2028/1/form").await;
    assert_eq!(s, 200, "{f_avant}");
    // Le compte de TVA due des réglages vidé : il n'est plus lu.
    reglage_tva_due(&m, None).await;
    let (s, cn) = avoir(&m, ventes[0], "2028-02-10").await;
    assert_eq!(s, 201, "{cn}");
    assert_eq!(cn["warnings"], json!([]), "Coder, sans avertissement");
    let l = lignes(&pool, je(&cn)).await;
    assert!(
        l.iter()
            .any(|x| x.0 == dif && x.1 == dec!(8.10) && role(x) == Some("tax_deferred")),
        "{l:?}"
    );
    assert!(l.iter().any(|x| role(x) == Some("base_deferred")), "{l:?}");
    assert!(l.iter().all(|x| x.0 != m.c.tva_due), "{l:?}");
    assert_eq!(
        solde(&m, dif).await,
        dec!(-16.20),
        "les deux autres ventes restent ouvertes"
    );
    let (_, f_apres) = get(&m.c, "/api/v1/vat-periods/2028/1/form").await;
    assert_eq!(
        f_avant["figures"], f_apres["figures"],
        "formulaire inchangé"
    );
    reglage_tva_due(&m, Some(m.c.tva_due)).await;
    // Le miroir différé est une écriture codée : période 2028 déposée. ⚠️ Refus
    // d'aujourd'hui de la règle commune (décision de 85-5) : cette étape changera
    // quand le refus d'une période déposée deviendra un avertissement (consigne
    // du décideur TVA).
    deposer_t1(&m, 2028).await;
    let (s, cn) = avoir(&m, ventes[1], "2028-02-10").await;
    assert_eq!(refus(s, &cn), (409, "VAT_PERIOD_FILED"), "{cn}");
    // Convenu → reçu : vente 2026, avoir 2027, **sans transition** (Story 87-3a,
    // H-1) : la TVA de la vente est sur la TVA due, l'avoir l'y corrige — rôles
    // ordinaires, aucun compte différé lu (même sans compte différé actif).
    sql(&m, "UPDATE accounts SET active = FALSE WHERE id = ?", dif).await;
    let (v26, _) = facture(&m, "2026-03-10", vec![ligne(m.codes.normal, "100", "8.1")]).await;
    let (s, cn) = avoir(&m, v26, "2027-02-10").await;
    assert_eq!(s, 201, "{cn}");
    let l = lignes(&pool, je(&cn)).await;
    assert!(
        l.iter()
            .any(|x| x.0 == m.c.tva_due && x.1 == dec!(8.10) && role(x) == Some("tax")),
        "{l:?}"
    );
    assert!(l.iter().all(|x| x.0 != dif), "{l:?}");
    assert!(
        l.iter()
            .all(|x| !role(x).is_some_and(|r| r.ends_with("_deferred"))),
        "{l:?}"
    );
}

// ---------------------------------------------------------------------------
// Lecture pour l'écran, refus de la saisie, formulaire (AC-11, AC-13, T-a5)
// ---------------------------------------------------------------------------

/// T-a2 — `deferredAccounts` : `missing`, `ok`, `ambiguous`, portée par société.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_a2_deferred_accounts(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lire = || async {
        let (s, g) = get(&m.c, "/api/v1/vat-settings").await;
        assert_eq!(s, 200, "{g}");
        g["deferredAccounts"].clone()
    };
    assert_eq!(
        lire().await,
        json!({ "payable": { "status": "missing", "accountIds": [] },
            "recoverable": { "status": "missing", "accountIds": [] } })
    );
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, \
         instance_language) VALUES ('Autre société fictive', 'Rue 1', 'Independant', 'FR', \
         'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    compte(&pool, autre, "2201", "Liability", "VatPayableDeferred").await;
    let p = differe(&m, "2201", "VatPayableDeferred").await;
    let r1 = differe(&m, "1171", "VatRecoverableDeferred").await;
    let r2 = differe(&m, "1172", "VatRecoverableDeferred").await;
    assert_eq!(
        lire().await,
        json!({ "payable": { "status": "ok", "accountIds": [p] },
            "recoverable": { "status": "ambiguous", "accountIds": [r1, r2] } })
    );
}

/// T-a3 — `VAT_ROLE_DEFERRED_NOT_SUPPORTED` toujours rendu par la saisie, message
/// neuf.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_a3_la_saisie_refuse_toujours_les_roles_differes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = &m.c.seeded.accounts;
    let (s, v) = post(
        &m.c,
        "/api/v1/journal-entries",
        json!({ "entryDate": "2027-03-10", "journal": "OD", "description": "Saisie fictive",
            "lines": [
                { "accountId": a["1100"], "debit": "100", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100",
                  "vat": { "codeId": m.codes.export, "role": "base_deferred", "group": 1 } },
            ] }),
    )
    .await;
    assert_eq!(
        refus(s, &v),
        (400, "VAT_ROLE_DEFERRED_NOT_SUPPORTED"),
        "{v}"
    );
    let msg = v["error"]["message"].as_str().unwrap();
    assert!(msg.contains("écrits par Kesh seul"), "{msg}");
    assert!(!msg.contains("pas encore"), "{msg}");
}

/// T-a5 — Story 87-3a (AC-19) : le formulaire d'une année en reçu, méthode
/// effective, est servi (la levée de `ConsiderationNotServed`, mutation M9).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t_a5_le_formulaire_d_une_annee_recue_est_servi(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (s, f) = get(&m.c, "/api/v1/vat-periods/2027/1/form").await;
    assert_eq!(s, 200, "{f}");
}
