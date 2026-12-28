//! Story 86-5a2 — les dépôts d'une année **TDFN** et le taux net changé après
//! un dépôt, par HTTP :
//!
//! - AC-1, AC-2 : la concordance annuelle TDFN (activités, 415, activité sans
//!   taux, brouillon refusé) ;
//! - AC-3, AC-4, AC-6 : dépôt, réouverture, rectificatif, delta et XML de type 2 ;
//! - AC-5 : le gel des écritures (84-2) traversé tel quel ;
//! - AC-7 : le brouillon périmé par activité ;
//! - AC-11 : l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`, jamais un refus.
//!
//! Montage `common::tdfn` (C-5a-24) : activités, codes d'activité et taux nets
//! par les routes de 86-1b, ventes d'activité par SQL direct ; décompte déposé
//! par les routes des dépôts. Fixtures fictives (numéros d'activité et taux
//! synthétiques, UID fictif valide). Tous les tests de la story sont réunis ici
//! (C-5a2-7).

mod common;

use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::tdfn::*;
use common::tva::*;
use common::xml_tva::uid_valide;

/// L'instant des tests : l'année 2026 est terminée, ses deux semestres se
/// déposent.
const INSTANT: &str = "2027-03-15T10:00:00Z";

/// Une société inscrite dès 2020, 2026 en TDFN semestrielle ; l'activité
/// `10001` (6,2 % en 2026) et son code.
async fn monter(pool: &MySqlPool) -> (Ctx, i64, i64) {
    let c = setup_a(pool, Some(instant(INSTANT))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[tdfn_semestrielle(2026)]).await;
    uid_valide(pool, cid).await;
    let a = activite(&c, "10001", "Conseil").await;
    taux_net(&c, a, 2026, "net_tax_rate", "6.2").await;
    let x = code_d_activite(&c, "ACT1", a).await;
    (c, a, x)
}

/// Une correction de l'impôt préalable de `montant` au 415, posée par SQL
/// direct au jour donné (charge au débit, fournisseur au crédit).
async fn correction_415(c: &Ctx, (annee, mois, jour): (i32, u32, u32), montant: &str) {
    let cid = c.seeded.company_id;
    let x = code(
        &c.pool,
        cid,
        ("COR", "CH"),
        "correction",
        Some(415),
        Some("normal"),
    )
    .await;
    let a = &c.seeded.accounts;
    poser_sql(
        c,
        d(annee, mois, jour),
        &[
            (a["4000"], montant, "0", Some((x, "base", 1))),
            (a["2000"], "0", montant, None),
        ],
    )
    .await;
}

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, corps).await
}

/// Le taux net `(id, version)` d'une activité pour une année.
async fn version_du_taux(c: &Ctx, a: i64, annee: i32) -> i64 {
    let (s, b) = get(c, &format!("/api/v1/vat-activities/{a}/net-rates")).await;
    assert_eq!(s, 200, "{b}");
    b.as_array()
        .unwrap()
        .iter()
        .find(|r| r["year"] == annee)
        .unwrap_or_else(|| panic!("taux {annee} : {b}"))["version"]
        .as_i64()
        .unwrap()
}

/// `PUT …/net-rates/{annee}` avec la version courante ; rend `(statut, corps)`.
async fn remplacer_taux(c: &Ctx, a: i64, annee: i32, corps: Value) -> (u16, Value) {
    let mut corps = corps;
    corps["version"] = json!(version_du_taux(c, a, annee).await);
    envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-activities/{a}/net-rates/{annee}"),
        corps,
    )
    .await
}

/// `DELETE …/net-rates/{annee}` avec la version courante.
async fn supprimer_taux(c: &Ctx, a: i64, annee: i32) -> (u16, Value) {
    let version = version_du_taux(c, a, annee).await;
    envoyer(
        c,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-activities/{a}/net-rates/{annee}"),
        json!({ "version": version }),
    )
    .await
}

/// Les codes des avertissements d'une réponse `PUT`.
fn codes(b: &Value) -> Vec<String> {
    b["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["code"].as_str().unwrap().to_string())
        .collect()
}

/// Le dernier `details` d'audit de l'action donnée.
async fn trace(pool: &MySqlPool, action: &str) -> Value {
    let (d,): (Vec<u8>,) = sqlx::query_as(
        "SELECT details_json FROM audit_log WHERE action = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(action)
    .fetch_one(pool)
    .await
    .unwrap();
    serde_json::from_slice(&d).unwrap()
}

/// L'élément de `suppliesPerActivity` d'une activité (et d'un taux).
fn de_l_activite(v: &Value, a: i64) -> Vec<&Value> {
    v.as_array()
        .unwrap_or_else(|| panic!("liste attendue : {v}"))
        .iter()
        .filter(|x| x["activityId"] == a)
        .collect()
}

// ---------------------------------------------------------------------------
// AC-3, AC-4, AC-6 — dépôt, réouverture, rectificatif d'une période TDFN
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deposer_rouvrir_rectifier_une_periode_tdfn(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let (id, version) = deposer_periode(&c, 2026, 1).await;
    let (s, v1) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{v1}");
    assert_eq!(v1["method"], "net_tax_rate");
    assert_eq!(v1["status"], "filed");
    let act = de_l_activite(&v1["suppliesPerActivity"], a);
    assert_eq!(act.len(), 1, "{v1}");
    assert_eq!(act[0]["box"], 323);
    assert_eq!(dec_de(&act[0]["base"]), dec!(1000));
    assert_eq!(dec_de(&act[0]["tax"]), dec!(62));
    assert!(v1["delta"].is_null());
    // Réouverture, puis une vente corrigée dans la période.
    let (s, b) = post(
        &c,
        &format!("/api/v1/vat-returns/{id}/reopen"),
        json!({ "version": version, "motif": "Vente oubliée" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    vente_d_activite(&c, (2026, 4, 2), x, "500.00").await;
    let rouverte = b["vatReturn"]["version"]
        .as_i64()
        .or_else(|| b["version"].as_i64())
        .unwrap();
    let (s, b) = post(
        &c,
        &format!("/api/v1/vat-returns/{id}/corrections"),
        json!({ "version": rouverte }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id2 = b["id"].as_i64().unwrap();
    let (s, b) = deposer_brouillon(&c, id2, b["version"].as_i64().unwrap(), true).await;
    assert_eq!(s, 200, "{b}");
    let (_, v2) = get(&c, &format!("/api/v1/vat-returns/{id2}")).await;
    assert_eq!(v2["kind"], "correction");
    assert_eq!(v2["method"], "net_tax_rate");
    // Le delta du rectificatif : l'activité et le 200 (AC-3, AC-6).
    let delta = &v2["delta"];
    let da = de_l_activite(&delta["suppliesPerActivity"], a);
    assert_eq!(da.len(), 1, "{delta}");
    assert_eq!(dec_de(&da[0]["deltaBase"]), dec!(500));
    assert_eq!(dec_de(&da[0]["deltaTax"]), dec!(31));
    assert_eq!(da[0]["label"], "Conseil");
    let chiffres: Vec<u64> = delta["figures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["box"].as_u64().unwrap())
        .collect();
    for b in [400, 405, 410, 420] {
        assert!(!chiffres.contains(&b), "chiffre {b} : {delta}");
    }
    let c200 = delta["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["box"] == 200)
        .unwrap();
    assert_eq!(dec_de(&c200["delta"]), dec!(500));
    // Le XML du rectificatif : type 2, méthode simple.
    let (s, corps) = get(&c, &format!("/api/v1/vat-returns/{id2}/xml")).await;
    assert_eq!(s, 200, "{corps}");
    let texte = corps.as_str().unwrap_or_default().to_string();
    assert!(texte.contains("typeOfSubmission>2<"), "{texte}");
    assert!(texte.contains("simpleTaxRateMethod"), "{texte}");
}

// ---------------------------------------------------------------------------
// AC-1 — la concordance annuelle d'une année TDFN
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_concordance_annuelle_tdfn_porte_le_delta_d_une_activite(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    vente_d_activite(&c, (2026, 9, 10), x, "500.00").await;
    deposer_periode(&c, 2026, 1).await;
    deposer_periode(&c, 2026, 2).await;
    // Sans différence : la liste des activités est présente, vide.
    let (s, b) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2026").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["method"], "net_tax_rate");
    assert!(
        b["suppliesPerActivity"]
            .as_array()
            .unwrap()
            .iter()
            .all(|x| dec_de(&x["deltaBase"]).is_zero()),
        "{b}"
    );
    // Une correction datée dans le premier semestre, et un 415.
    vente_d_activite(&c, (2026, 5, 2), x, "100.00").await;
    correction_415(&c, (2026, 5, 3), "12.30").await;
    let (s, b) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2026").await;
    assert_eq!(s, 200, "{b}");
    let act = de_l_activite(&b["suppliesPerActivity"], a);
    assert_eq!(act.len(), 1, "{b}");
    assert_eq!(act[0]["box"], 323);
    assert_eq!(act[0]["activityNumber"], "10001");
    assert_eq!(dec_de(&act[0]["rate"]), dec!(6.2));
    assert_eq!(dec_de(&act[0]["filedBase"]), dec!(1500));
    assert_eq!(dec_de(&act[0]["ledgerBase"]), dec!(1600));
    assert_eq!(dec_de(&act[0]["deltaBase"]), dec!(100));
    assert_eq!(dec_de(&act[0]["deltaTax"]), dec!(6.2));
    let t = &b["totals"];
    assert_eq!(dec_de(&t["taxDue"]["delta"]), dec!(6.2));
    assert_eq!(dec_de(&t["inputTax"]["delta"]), dec!(-12.30));
    assert_eq!(dec_de(&t["payable"]["delta"]), dec!(18.50));
    assert_eq!(b["ready"], true, "{b}");
    // Le brouillon de la concordance : son instantané (le delta) porte les mêmes
    // totaux, et son XML est de type 3 en méthode simple.
    let (s, br) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2026, "period": 0, "kind": "annual" }),
    )
    .await;
    assert_eq!(s, 201, "{br}");
    let ida = br["id"].as_i64().unwrap();
    let (_, det) = get(&c, &format!("/api/v1/vat-returns/{ida}")).await;
    assert_eq!(dec_de(&det["totals"]["taxDue"]), dec!(6.2), "{det}");
    assert_eq!(dec_de(&det["totals"]["inputTax"]), dec!(-12.30));
    assert_eq!(dec_de(&det["totals"]["payable"]), dec!(18.50));
    let dact = de_l_activite(&det["suppliesPerActivity"], a);
    assert_eq!(dact.len(), 1, "{det}");
    assert_eq!(dec_de(&dact[0]["base"]), dec!(100));
    let (s, corps) = get(&c, &format!("/api/v1/vat-returns/{ida}/xml")).await;
    assert_eq!(s, 200, "{corps}");
    let texte = corps.as_str().unwrap_or_default().to_string();
    assert!(texte.contains("typeOfSubmission>3<"), "{texte}");
    assert!(texte.contains("simpleTaxRateMethod"), "{texte}");
}

/// AC-1, C-5a2-2 — en méthode effective, la concordance annuelle n'a pas de
/// `suppliesPerActivity`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_concordance_annuelle_effective_n_a_pas_d_activites(pool: MySqlPool) {
    let c = setup_a(&pool, Some(instant(INSTANT))).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2020, 1, 1),
        &[effective_trimestrielle(2026)],
    )
    .await;
    let (s, b) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2026").await;
    assert_eq!(s, 200, "{b}");
    assert!(b.get("suppliesPerActivity").is_none(), "{b}");
}

// ---------------------------------------------------------------------------
// AC-2 — une activité sans taux net
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_activite_sans_taux_a_la_concordance_annuelle_et_au_brouillon(pool: MySqlPool) {
    let (c, _, _) = monter(&pool).await;
    let sans = activite(&c, "10002", "Commerce").await;
    let y = code_d_activite(&c, "ACT2", sans).await;
    vente_d_activite(&c, (2026, 3, 10), y, "500.00").await;
    let (s, b) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2026").await;
    assert_eq!(s, 200, "jamais 500 : {b}");
    let l = de_l_activite(&b["suppliesPerActivity"], sans);
    assert_eq!(l.len(), 1, "{b}");
    for champ in ["rate", "filedTax", "ledgerTax", "deltaTax"] {
        assert!(l[0][champ].is_null(), "{champ} : {b}");
    }
    assert!(l[0].get("ownRate").is_none() && l[0].get("tax").is_none());
    assert_eq!(dec_de(&l[0]["ledgerBase"]), dec!(500));
    // `blocking` reste la liste close de l'Epic 84 : la période sans dépôt.
    let blocages: Vec<&str> = b["blocking"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["code"].as_str().unwrap())
        .collect();
    assert!(blocages.contains(&"period_not_filed"), "{b}");
    assert!(
        blocages.iter().all(|c| !c.starts_with("VAT_")),
        "aucun avertissement du formulaire : {b}"
    );
    assert_eq!(b["ready"], false);
    assert_eq!(b["provisional"], true);
    // Le brouillon de la période est refusé (XML d'essai).
    let (s, b) = creer_brouillon(&c, 2026, 1).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_XML_FORM_NOT_FILEABLE"),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// AC-5 — le gel des écritures (84-2), traversé tel quel
// ---------------------------------------------------------------------------

/// Le taux légal normal suisse : `(id, version, libellé)`.
async fn taux_legal_normal(c: &Ctx) -> (i64, i32, String) {
    sqlx::query_as(
        "SELECT id, version, label FROM vat_rates WHERE company_id = ? AND category = 'normal' \
         AND jurisdiction = 'CH' AND valid_from <= '2026-02-10' \
         AND (valid_to IS NULL OR valid_to > '2026-02-10')",
    )
    .bind(c.seeded.company_id)
    .fetch_one(&c.pool)
    .await
    .unwrap()
}

/// `PUT /vat-rates/{id}` qui borne le taux normal avant le 10.02.2026.
async fn borner_le_taux_legal(c: &Ctx) -> (u16, Value) {
    let (id, version, label) = taux_legal_normal(c).await;
    envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-rates/{id}"),
        json!({ "label": label, "validTo": "2026-02-01", "active": true, "version": version }),
    )
    .await
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_gel_des_ecritures_d_une_periode_tdfn_deposee(pool: MySqlPool) {
    let (c, _, x) = monter(&pool).await;
    let lignes = vente_d_activite(&c, (2026, 2, 10), x, "1000.00").await;
    deposer_periode(&c, 2026, 1).await;
    let (entree, version): (i64, i32) = sqlx::query_as(
        "SELECT e.id, e.version FROM journal_entries e JOIN journal_entry_lines l \
         ON l.entry_id = e.id WHERE l.id = ?",
    )
    .bind(lignes[1])
    .fetch_one(&pool)
    .await
    .unwrap();
    let a = &c.seeded.accounts;
    let corps = json!({
        "entryDate": "2026-02-10",
        "journal": "OD",
        "description": "vente corrigée",
        "version": version,
        "lines": [
            { "accountId": a["1100"], "debit": "1100.00", "credit": "0" },
            { "accountId": a["3000"], "debit": "0", "credit": "1100.00", "vat": vat(x, "base", 1) },
        ],
    });
    let (s, b) = envoyer(
        &c,
        reqwest::Method::PUT,
        &format!("/api/v1/journal-entries/{entree}"),
        corps,
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_FROZEN"), "{b}");
    // Un taux légal n'est plus figé par une ligne d'activité comptée (C-5a-13).
    let (s, b) = borner_le_taux_legal(&c).await;
    assert_ne!(code_erreur(&b), "VAT_RATE_FROZEN", "{b}");
    assert_eq!(s, 200, "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_acquisition_tdfn_comptee_fige_toujours_le_taux_legal(pool: MySqlPool) {
    let (c, _, _) = monter(&pool).await;
    let cid = c.seeded.company_id;
    let aq = code(
        &pool,
        cid,
        ("AQN", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    let a = &c.seeded.accounts;
    poser_sql(
        &c,
        d(2026, 2, 10),
        &[
            (a["4000"], "100.00", "0", Some((aq, "base", 1))),
            (a["2000"], "0", "100.00", None),
        ],
    )
    .await;
    deposer_periode(&c, 2026, 1).await;
    let (s, b) = borner_le_taux_legal(&c).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RATE_FROZEN"), "{b}");
}

// ---------------------------------------------------------------------------
// AC-7 — le brouillon périmé d'un décompte TDFN
// ---------------------------------------------------------------------------

/// Les écarts `rates[]` de `list: "suppliesPerActivity"` d'un refus périmé.
fn ecarts_d_activite(b: &Value) -> Vec<Value> {
    b["error"]["details"]["rates"]
        .as_array()
        .unwrap_or_else(|| panic!("{b}"))
        .iter()
        .filter(|r| r["list"] == "suppliesPerActivity")
        .cloned()
        .collect()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_brouillon_perime_d_un_decompte_tdfn(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let (s, br) = creer_brouillon(&c, 2026, 1).await;
    assert_eq!(s, 201, "{br}");
    let (id, version) = (br["id"].as_i64().unwrap(), br["version"].as_i64().unwrap());
    // Une vente d'activité ajoutée dans la période.
    vente_d_activite(&c, (2026, 4, 2), x, "200.00").await;
    let (s, b) = deposer_brouillon(&c, id, version, false).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_RETURN_STALE"), "{b}");
    let e = ecarts_d_activite(&b);
    assert_eq!(e.len(), 1, "{b}");
    assert_eq!(e[0]["activityId"], a);
    assert_eq!(e[0]["activityNumber"], "10001");
    assert_eq!(e[0]["label"], "Conseil");
    assert!(e[0].get("category").is_none(), "{b}");
    assert_eq!(dec_de(&e[0]["snapshotBase"]), dec!(1000));
    assert_eq!(dec_de(&e[0]["ledgerBase"]), dec!(1200));
    assert_eq!(dec_de(&e[0]["snapshotTax"]), dec!(62));
    assert_eq!(dec_de(&e[0]["ledgerTax"]), dec!(74.4));
    // Le taux net changé avant le dépôt : un élément par taux.
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.5" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert!(codes(&b).is_empty(), "aucun décompte déposé : {b}");
    let (_, b) = deposer_brouillon(&c, id, version, false).await;
    let e = ecarts_d_activite(&b);
    assert_eq!(e.len(), 2, "{b}");
    let taux: Vec<_> = e.iter().map(|x| dec_de(&x["rate"])).collect();
    assert_eq!(taux, vec![dec!(6.5), dec!(6.2)]);
    // Le taux net supprimé avant le dépôt : l'ancien taux et le taux `null`.
    let (s, b) = supprimer_taux(&c, a, 2026).await;
    assert_eq!(s, 204, "{b}");
    let (_, b) = deposer_brouillon(&c, id, version, false).await;
    let e = ecarts_d_activite(&b);
    assert_eq!(e.len(), 2, "{b}");
    let ancien = e.iter().find(|x| !x["rate"].is_null()).unwrap();
    assert_eq!(dec_de(&ancien["rate"]), dec!(6.2));
    assert_eq!(dec_de(&ancien["ledgerBase"]), dec!(0));
    assert!(!ancien["snapshotTax"].is_null() && !ancien["ledgerTax"].is_null());
    let sans = e.iter().find(|x| x["rate"].is_null()).unwrap();
    assert_eq!(dec_de(&sans["snapshotBase"]), dec!(0));
    assert_eq!(dec_de(&sans["ledgerBase"]), dec!(1200));
    assert!(
        sans["snapshotTax"].is_null() && sans["ledgerTax"].is_null(),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// AC-11 — le taux net changé après un dépôt : un avertissement, jamais un refus
// ---------------------------------------------------------------------------

/// Le détail d'un décompte, en texte (comparaison à l'octet).
async fn detail(c: &Ctx, id: i64) -> String {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b.to_string()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_taux_net_change_apres_un_depot_avertit_sans_refuser(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let (id, _) = deposer_periode(&c, 2026, 1).await;
    let avant = detail(&c, id).await;
    let attendu = json!({
        "year": 2026, "vatReturnId": id, "periodStart": "2026-01-01", "periodEnd": "2026-06-30",
    });
    // Le taux changé : `200`, écrit, l'avertissement ; le décompte intact.
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.5" }),
    )
    .await;
    assert_eq!(s, 200, "jamais 409 : {b}");
    assert_eq!(codes(&b), vec!["VAT_NET_RATE_CHANGED_AFTER_FILING"]);
    assert_eq!(b["warnings"][0]["params"], attendu);
    assert_eq!(b["netRate"]["rate"], "6.50");
    let (_, taux) = get(&c, &format!("/api/v1/vat-activities/{a}/net-rates")).await;
    assert_eq!(taux[0]["rate"], "6.50", "{taux}");
    assert_eq!(
        detail(&c, id).await,
        avant,
        "le décompte déposé ne change pas"
    );
    let t = trace(&pool, "vat_net_rate.set").await;
    assert_eq!(
        t["warnings"][0]["code"],
        "VAT_NET_RATE_CHANGED_AFTER_FILING"
    );
    assert_eq!(t["warnings"][0]["params"], attendu);
    // La méthode changée : après le désaccord de méthode.
    let (s, b) = remplacer_taux(&c, a, 2026, json!({ "method": "flat_rate", "rate": "6.5" })).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        codes(&b),
        vec![
            "VAT_NET_RATE_METHOD_MISMATCH",
            "VAT_NET_RATE_CHANGED_AFTER_FILING"
        ]
    );
    // La suppression : `204`, l'avertissement à l'audit seul.
    let (s, b) = supprimer_taux(&c, a, 2026).await;
    assert_eq!(s, 204, "{b}");
    let t = trace(&pool, "vat_net_rate.deleted").await;
    assert_eq!(
        t["warnings"][0]["code"],
        "VAT_NET_RATE_CHANGED_AFTER_FILING"
    );
    assert_eq!(t["warnings"][0]["params"], attendu);
    let (_, taux) = get(&c, &format!("/api/v1/vat-activities/{a}/net-rates")).await;
    assert!(taux.as_array().unwrap().is_empty(), "{taux}");
    // La recréation du taux **déposé** (6,2) : `201`, sans avertissement — Story
    // 86-9 (R-16a) : l'avertissement se juge contre le taux déposé, non contre la
    // valeur précédente (ici absente).
    let (s, b) = envoyer(
        &c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-activities/{a}/net-rates/2026"),
        json!({ "method": "net_tax_rate", "rate": "6.2" }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert!(codes(&b).is_empty(), "taux déposé recréé : {b}");
    assert_eq!(
        detail(&c, id).await,
        avant,
        "le décompte déposé ne change pas"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aucun_avertissement_sans_changement_ni_decompte_depose(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    // Un brouillon seul : rien.
    let (s, br) = creer_brouillon(&c, 2026, 1).await;
    assert_eq!(s, 201, "{br}");
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.3" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert!(codes(&b).is_empty(), "brouillon : {b}");
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.2" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (id, version) = (br["id"].as_i64().unwrap(), br["version"].as_i64().unwrap());
    let (s, b) = deposer_brouillon(&c, id, version, true).await;
    assert_eq!(s, 200, "{b}");
    let version = b["vatReturn"]["version"].as_i64().unwrap();
    // Déposé : `own_rate`, `granted_on`, `afc_reference` seuls, ou le même taux
    // écrit autrement, n'avertissent pas.
    for corps in [
        json!({ "method": "net_tax_rate", "rate": "6.20" }),
        json!({ "method": "net_tax_rate", "rate": "6.2", "ownRate": false }),
        json!({ "method": "net_tax_rate", "rate": "6.2", "grantedOn": "2025-11-01" }),
        json!({ "method": "net_tax_rate", "rate": "6.2", "afcReference": "Décision fictive" }),
    ] {
        let (s, b) = remplacer_taux(&c, a, 2026, corps.clone()).await;
        assert_eq!(s, 200, "{corps} {b}");
        assert!(codes(&b).is_empty(), "{corps} {b}");
    }
    // Une autre année : rien.
    let (s, b) = envoyer(
        &c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-activities/{a}/net-rates/2025"),
        json!({ "method": "net_tax_rate", "rate": "6.2" }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    assert!(codes(&b).is_empty(), "autre année : {b}");
    // Rouvert : rien.
    let (s, b) = post(
        &c,
        &format!("/api/v1/vat-returns/{id}/reopen"),
        json!({ "version": version, "motif": "Vente à retirer" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.4" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert!(codes(&b).is_empty(), "rouvert : {b}");
    // Remplacé par un rectificatif qui ne compte plus l'activité : rien.
    sqlx::query(
        "DELETE l FROM journal_entry_lines l JOIN journal_entries e ON e.id = l.entry_id \
         WHERE e.company_id = ? AND l.vat_code_id = ?",
    )
    .bind(c.seeded.company_id)
    .bind(x)
    .execute(&pool)
    .await
    .unwrap();
    let (_, det) = get(&c, &format!("/api/v1/vat-returns/{id}")).await;
    let (s, b) = post(
        &c,
        &format!("/api/v1/vat-returns/{id}/corrections"),
        json!({ "version": det["version"] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id2 = b["id"].as_i64().unwrap();
    let (s, b) = deposer_brouillon(&c, id2, b["version"].as_i64().unwrap(), true).await;
    assert_eq!(s, 200, "{b}");
    let (_, v2) = get(&c, &format!("/api/v1/vat-returns/{id2}")).await;
    assert!(
        de_l_activite(&v2["suppliesPerActivity"], a).is_empty(),
        "{v2}"
    );
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.1" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert!(codes(&b).is_empty(), "remplacé : {b}");
}

/// Revue de code P1 (T1-L3) — le taux net changé après les dépôts de l'année :
/// l'avertissement renvoie à la concordance annuelle, qui porte l'écart (deux
/// lignes de l'activité, l'ancien taux et le nouveau), se prépare et rend son
/// XML de type 3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_concordance_annuelle_reprend_un_taux_net_change_apres_les_depots(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    vente_d_activite(&c, (2026, 9, 10), x, "500.00").await;
    deposer_periode(&c, 2026, 1).await;
    deposer_periode(&c, 2026, 2).await;
    let (s, b) = remplacer_taux(
        &c,
        a,
        2026,
        json!({ "method": "net_tax_rate", "rate": "6.5" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(codes(&b), vec!["VAT_NET_RATE_CHANGED_AFTER_FILING"]);
    let (s, b) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2026").await;
    assert_eq!(s, 200, "{b}");
    let act = de_l_activite(&b["suppliesPerActivity"], a);
    assert_eq!(act.len(), 2, "{b}");
    assert_eq!(dec_de(&act[0]["rate"]), dec!(6.5));
    assert_eq!(dec_de(&act[0]["deltaBase"]), dec!(1500));
    assert_eq!(dec_de(&act[0]["deltaTax"]), dec!(97.5));
    assert_eq!(dec_de(&act[1]["rate"]), dec!(6.2));
    assert_eq!(dec_de(&act[1]["deltaBase"]), dec!(-1500));
    assert_eq!(dec_de(&act[1]["deltaTax"]), dec!(-93));
    assert_eq!(dec_de(&b["totals"]["taxDue"]["delta"]), dec!(4.5));
    assert_eq!(b["ready"], true, "{b}");
    let (s, br) = post(
        &c,
        "/api/v1/vat-returns",
        json!({ "year": 2026, "period": 0, "kind": "annual" }),
    )
    .await;
    assert_eq!(s, 201, "{br}");
    let ida = br["id"].as_i64().unwrap();
    let (s, corps) = get(&c, &format!("/api/v1/vat-returns/{ida}/xml")).await;
    assert_eq!(s, 200, "{corps}");
    let texte = corps.as_str().unwrap_or_default().to_string();
    assert!(texte.contains("typeOfSubmission>3<"), "{texte}");
    assert!(texte.contains("simpleTaxRateMethod"), "{texte}");
}

// ---------------------------------------------------------------------------
// Story 86-5b (passe P6, L2) — l'écriture manuelle prescrite d'un décompte TDFN
// ---------------------------------------------------------------------------

/// Le solde d'un compte, débit moins crédit, toutes écritures.
async fn solde(c: &Ctx, compte: i64) -> rust_decimal::Decimal {
    sqlx::query_scalar(
        "SELECT CAST(COALESCE(SUM(debit - credit), 0) AS DECIMAL(19,4)) FROM journal_entry_lines \
         WHERE account_id = ?",
    )
    .bind(compte)
    .fetch_one(&c.pool)
    .await
    .unwrap()
}

/// Story 86-5b (passe P6, L2 ; cas calculé de la revue P6) — Kesh ne comptabilise pas un décompte
/// TDFN ; l'écriture que l'écran prescrit (impôt des ventes au débit des produits, impôt sur les
/// acquisitions au débit de la charge de l'achat, le tout au crédit du compte au rôle « Décompte
/// TVA »), puis le paiement (les comptes de l'écriture banque ↔ compte de décompte du rapprochement,
/// `reconciliation_vat.rs`, passée ici comme écriture), laissent les comptes de TVA due, d'impôt
/// préalable et de décompte à zéro, et les deux concordances sans écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ecriture_manuelle_prescrite_d_un_decompte_tdfn(pool: MySqlPool) {
    let (c, _, x) = monter(&pool).await;
    let cid = c.seeded.company_id;
    let a = &c.seeded.accounts;
    let decompte = compte(&pool, cid, "2201", "Liability", "VatSettlement").await;
    // Ventes de 10'810.00 TVA comprise à 6,2 % ; acquisition de base 1'000.00, impôt légal 81.00.
    vente_d_activite(&c, (2026, 3, 10), x, "10810.00").await;
    let aq = code(
        &pool,
        cid,
        ("AQN", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    poser_sql(
        &c,
        d(2026, 4, 10),
        &[
            (a["4000"], "1000.00", "0", Some((aq, "base", 1))),
            (a["1100"], "0", "1000.00", None),
        ],
    )
    .await;
    let (s, f) = get(&c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f}");
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(751.22), "{f}");
    assert_eq!(
        dec_de(&f["suppliesPerActivity"][0]["tax"]),
        dec!(670.22),
        "{f}"
    );
    deposer_periode(&c, 2026, 1).await;
    deposer_periode(&c, 2026, 2).await;

    // L'écriture prescrite, datée de la fin de la période, puis le paiement.
    saisir(
        &c,
        ecriture(
            "2026-06-30",
            "Décompte TVA S1 2026 (TDFN)",
            json!([
                { "accountId": a["3000"], "debit": "670.22", "credit": "0" },
                { "accountId": a["4000"], "debit": "81.00", "credit": "0" },
                { "accountId": decompte, "debit": "0", "credit": "751.22" },
            ]),
        ),
    )
    .await;
    saisir(
        &c,
        ecriture(
            "2026-07-10",
            "Paiement TVA S1 2026",
            json!([
                { "accountId": decompte, "debit": "751.22", "credit": "0" },
                { "accountId": a["1100"], "debit": "0", "credit": "751.22" },
            ]),
        ),
    )
    .await;

    // Bilan : TVA due, impôt préalable et décompte à zéro ; banque payée.
    assert_eq!(solde(&c, c.tva_due).await, dec!(0));
    assert_eq!(solde(&c, c.impot_prealable).await, dec!(0));
    assert_eq!(solde(&c, decompte).await, dec!(0));
    assert_eq!(solde(&c, a["1100"]).await, dec!(9058.78));
    // Résultat : produits nets de l'impôt des ventes, charge de l'achat avec son impôt.
    assert_eq!(solde(&c, a["3000"]).await, dec!(-10139.78));
    assert_eq!(solde(&c, a["4000"]).await, dec!(1081.00));

    // Concordance de la période : sans écart.
    let (s, v) = get(&c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["status"], "balanced", "{v}");
    assert!(v["discrepancies"].as_array().unwrap().is_empty(), "{v}");
    // Concordance annuelle : aucune différence avec les décomptes déposés.
    let (s, b) = get(&c, "/api/v1/vat-returns/annual-reconciliation?year=2026").await;
    assert_eq!(s, 200, "{b}");
    for total in ["taxDue", "inputTax", "payable"] {
        assert!(
            dec_de(&b["totals"][total]["delta"]).is_zero(),
            "{total} : {b}"
        );
    }
    assert!(
        b["suppliesPerActivity"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| dec_de(&l["deltaBase"]).is_zero()),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// Story 86-9 (R-12 et R-20) — l'activité d'une ligne d'exportation ne change
// rien à ce qui se déclare
// ---------------------------------------------------------------------------

/// Ce que l'on déclare pour le premier semestre 2026 : le formulaire, la
/// concordance de la période et le fichier XML, tels que leurs routes les
/// rendent (`200` exigé).
async fn ce_qui_se_declare(c: &Ctx) -> (Value, Value, Value) {
    let mut sortie = Vec::new();
    for chemin in ["form", "concordance", "xml"] {
        let (s, b) = get(c, &format!("/api/v1/vat-periods/2026/1/{chemin}")).await;
        assert_eq!(s, 200, "{chemin} : {b}");
        sortie.push(b);
    }
    let xml = sortie.pop().unwrap();
    let concordance = sortie.pop().unwrap();
    (sortie.pop().unwrap(), concordance, xml)
}

/// Le chiffre `b` des `figures` d'un formulaire ou d'un delta (`champ` :
/// `amount` ou `delta`), zéro s'il est absent.
fn chiffre_de(v: &Value, b: u64, champ: &str) -> rust_decimal::Decimal {
    v["figures"]
        .as_array()
        .unwrap_or_else(|| panic!("figures attendues : {v}"))
        .iter()
        .find(|f| f["box"] == b)
        .map(|f| dec_de(&f[champ]))
        .unwrap_or_default()
}

/// Story 86-9 (R-12, revue d'intégration de 86-3b LOW-1 ; R-20, revue
/// d'intégration de 86-5a2 LOW-3) — une exportation (chiffre 220) rattachée à
/// une activité par *Attributs de ligne* (86-3b) ne compte qu'aux parts des
/// activités : le formulaire, la concordance de la période et le fichier XML
/// sont **identiques** avec et sans l'activité, l'exportation au 200 et au 220,
/// jamais au 323 ; et le rectificatif d'une période déposée avec l'activité,
/// rouverte puis l'activité retirée, n'a **aucun** delta. Attendus à la main :
/// vente d'activité 1000.00 à 6,2 % (323 : base 1000.00, impôt 62.00),
/// exportation 300.00 ; 200 = 1300.00, 220 = 300.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_exportation_rattachee_ne_change_ni_le_formulaire_ni_le_xml_ni_le_delta(
    pool: MySqlPool,
) {
    let (c, a, x) = monter(&pool).await;
    let cid = c.seeded.company_id;
    let exo = code(&pool, cid, ("EXO", "CH"), "sale", Some(220), None).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let comptes = &c.seeded.accounts;
    let (s, r) = post(
        &c,
        "/api/v1/journal-entries",
        json!({
            "entryDate": "2026-03-12",
            "journal": "OD",
            "description": "exportation fictive",
            "lines": [
                { "accountId": comptes["1100"], "debit": "300.00", "credit": "0" },
                { "accountId": comptes["3000"], "debit": "0", "credit": "300.00",
                  "vat": vat(exo, "base", 1) },
            ],
        }),
    )
    .await;
    assert_eq!(s, 201, "{r}");
    let id = r["id"].as_i64().unwrap();
    let ligne = r["lines"][1]["id"].as_i64().unwrap();
    let chemin = format!("/api/v1/journal-entries/{id}/line-attributes");
    let rattacher = |version: i64, activite: Option<i64>| {
        let mut v = vat(exo, "base", 1);
        if let Some(a) = activite {
            v["activityId"] = json!(a);
        }
        json!({ "version": version, "lines": [ { "lineId": ligne, "vat": v } ] })
    };

    let (formulaire, concordance, xml) = ce_qui_se_declare(&c).await;
    assert_eq!(
        chiffre_de(&formulaire, 200, "amount"),
        dec!(1300),
        "{formulaire}"
    );
    assert_eq!(
        chiffre_de(&formulaire, 220, "amount"),
        dec!(300),
        "{formulaire}"
    );
    let act = de_l_activite(&formulaire["suppliesPerActivity"], a);
    assert_eq!(act.len(), 1, "{formulaire}");
    assert_eq!(dec_de(&act[0]["base"]), dec!(1000));
    assert_eq!(dec_de(&act[0]["tax"]), dec!(62));

    // L'exportation rattachée à l'activité : rien ne change.
    let (s, rr) = envoyer(
        &c,
        reqwest::Method::PATCH,
        &chemin,
        rattacher(r["version"].as_i64().unwrap(), Some(a)),
    )
    .await;
    assert_eq!(s, 200, "{rr}");
    assert_eq!(rr["lines"][1]["vat"]["activityId"], a, "{rr}");
    let (f2, c2, x2) = ce_qui_se_declare(&c).await;
    assert_eq!(f2, formulaire, "formulaire");
    assert_eq!(c2, concordance, "concordance");
    assert_eq!(x2, xml, "fichier XML");

    // Déposé avec l'activité, rouvert, l'activité retirée : le rectificatif
    // n'a aucun delta (chiffres, activités, totaux).
    let (idr, version) = deposer_periode(&c, 2026, 1).await;
    let (s, b) = post(
        &c,
        &format!("/api/v1/vat-returns/{idr}/reopen"),
        json!({ "version": version, "motif": "Contrôle de l'activité" }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let rouverte = b["vatReturn"]["version"]
        .as_i64()
        .or_else(|| b["version"].as_i64())
        .unwrap();
    let (s, rr) = envoyer(
        &c,
        reqwest::Method::PATCH,
        &chemin,
        rattacher(rr["version"].as_i64().unwrap(), None),
    )
    .await;
    assert_eq!(s, 200, "{rr}");
    assert!(rr["lines"][1]["vat"]["activityId"].is_null(), "{rr}");
    let (f3, c3, x3) = ce_qui_se_declare(&c).await;
    assert_eq!(f3, formulaire, "formulaire, activité retirée");
    assert_eq!(c3, concordance, "concordance, activité retirée");
    assert_eq!(x3, xml, "fichier XML, activité retirée");
    let (s, b) = post(
        &c,
        &format!("/api/v1/vat-returns/{idr}/corrections"),
        json!({ "version": rouverte }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let (s, v2) = get(&c, &format!("/api/v1/vat-returns/{}", b["id"])).await;
    assert_eq!(s, 200, "{v2}");
    let delta = &v2["delta"];
    for f in delta["figures"]
        .as_array()
        .unwrap_or_else(|| panic!("{v2}"))
    {
        assert!(
            dec_de(&f["delta"]).is_zero(),
            "chiffre {} : {delta}",
            f["box"]
        );
    }
    assert_eq!(chiffre_de(delta, 323, "delta"), dec!(0), "{delta}");
    for x in delta["suppliesPerActivity"]
        .as_array()
        .unwrap_or(&Vec::new())
    {
        assert!(
            dec_de(&x["deltaBase"]).is_zero() && dec_de(&x["deltaTax"]).is_zero(),
            "{delta}"
        );
    }
    // Les totaux du delta (revue P1 de 86-9, L4) : tous nuls, et présents.
    for total in ["taxDue", "inputTax", "payable"] {
        let t = &delta["totals"][total];
        assert!(!t["delta"].is_null(), "total {total} absent : {delta}");
        assert!(dec_de(&t["delta"]).is_zero(), "total {total} : {delta}");
    }
}
