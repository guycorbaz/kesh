//! Story 86-9 (revue P1 du point bloquant, H1, M1, L1) — **chaque geste conseillé
//! aboutit** : une écriture que la méthode de l'année ne compte pas, le geste
//! (`remedy`) que le formulaire en donne, puis le formulaire aux montants chiffrés à
//! la main, puis le dépôt. Codes du **jeu suisse** installé par la route (`IPM`,
//! `TVA`, `APSETRM`, `REDDED`…), aux méthodes réelles — jamais un code de fixture
//! valide pour les trois méthodes, qui masquait les gestes refusés. Une ligne sans
//! geste (contre-passation, facture envoyée, exercice clos, toute correction) se
//! confirme au dépôt et au fichier XML : refus qui la liste et chiffre ce qui manque au
//! chiffre d'affaires, puis accusé tracé et gardé. Une facture réglée dont le règlement
//! s'annule garde un chemin, mené ici jusqu'au dépôt (revue Pt2p2, M3). Fixtures fictives.
//! Pré-requis : MariaDB démarré.

mod common;

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_db::entities::bank_import::{BankImportSourceFormat, NewBankImport};
use kesh_db::entities::bank_transaction::NewBankTransaction;
use kesh_db::repositories::bank_imports;
use kesh_report::texte_pdf;
use reqwest::Method;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::horloge::HorlogeReglable;
use common::tdfn::*;
use common::tva::*;
use common::xml_tva::uid_valide;

/// Le premier semestre 2026 est terminé.
const APRES: &str = "2026-07-15T10:00:00Z";
const NON_SERVIE: &str = "VAT_FORM_LINE_NOT_SERVED_BY_METHOD";

struct M {
    c: Ctx,
    /// Le code d'activité, taux net 6,2 % en 2026.
    act: i64,
    activite: i64,
    contact: i64,
    horloge: HorlogeReglable,
}

/// L'identifiant d'un code du jeu suisse installé.
async fn code_suisse(m: &M, code: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM vat_codes WHERE company_id = ? AND code = ?")
        .bind(m.c.seeded.company_id)
        .bind(code)
        .fetch_one(&m.c.pool)
        .await
        .unwrap_or_else(|e| panic!("code {code} du jeu suisse : {e}"))
}

/// 2025 effective trimestrielle, 2026 en TDFN semestrielle ; jeu suisse installé
/// par la route ; une activité à 6,2 %, son code ; une vente d'activité de
/// 1000.00 le 10.02.2026 : **62.00 dus avant tout geste**. Comptes désignés.
async fn monter(pool: &MySqlPool) -> M {
    let horloge = HorlogeReglable::arretee_sur(instant(APRES));
    let c = setup_avec_horloge(pool, std::sync::Arc::new(horloge.clone())).await;
    let cid = c.seeded.company_id;
    kesh_db::test_fixtures::disable_rounding_to_5_centimes(pool, cid)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_recoverable_account_id = ?, \
         default_vat_payable_account_id = ?, default_payable_account_id = ? WHERE company_id = ?",
    )
    .bind(c.impot_prealable)
    .bind(c.tva_due)
    .bind(c.seeded.accounts["2000"])
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    inscrire(
        pool,
        cid,
        d(2020, 1, 1),
        &[effective_trimestrielle(2025), tdfn_semestrielle(2026)],
    )
    .await;
    uid_valide(pool, cid).await;
    let (s, r) = envoyer(&c, Method::POST, "/api/v1/vat-codes/swiss-set", json!({})).await;
    assert!(s == 200 || s == 201, "{r}");
    let activite = activite(&c, "10001", "Conseil").await;
    taux_net(&c, activite, 2026, "net_tax_rate", "6.2").await;
    let act = code_d_activite(&c, "ACT1", activite).await;
    vente_d_activite(&c, (2026, 2, 10), act, "1000.00").await;
    let contact: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Tiers fictif SA', TRUE, TRUE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(pool)
    .await
    .unwrap();
    M {
        c,
        act,
        activite,
        contact,
        horloge,
    }
}

/// Change la méthode de 2026 **après** la saisie, comme un réglage corrigé.
async fn passer_en(m: &M, methode: VatMethod) {
    let periodicite = match methode {
        VatMethod::Effective => "quarterly",
        _ => "half_yearly",
    };
    sqlx::query(
        "UPDATE vat_years SET method = ?, periodicity = ? WHERE company_id = ? AND year = 2026",
    )
    .bind(methode.as_str())
    .bind(periodicite)
    .bind(m.c.seeded.company_id)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

async fn formulaire(m: &M) -> Value {
    let (s, f) = get(&m.c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f}");
    f
}

/// Les avertissements « ligne non comptée », tous attendus au même geste.
fn non_servies(f: &Value, remede: &str) -> Vec<Value> {
    let v: Vec<Value> = f["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["code"] == NON_SERVIE)
        .cloned()
        .collect();
    assert!(!v.is_empty(), "aucune ligne non comptée : {f}");
    for w in &v {
        assert_eq!(w["remedy"], remede, "{w}");
        assert_eq!(w["blocking"], remede != "none", "{w}");
        assert_eq!(
            w["confirmationRequired"].as_bool().unwrap_or(false),
            remede == "none",
            "{w}"
        );
        assert!(w["entryId"].is_i64() && w["entryNumber"].is_i64(), "{w}");
    }
    v
}

fn raisons(v: &[Value]) -> Vec<&str> {
    v.iter().map(|w| w["reason"].as_str().unwrap()).collect()
}

/// Avec un geste à faire, la période ne se dépose pas : le brouillon est refusé.
async fn brouillon_refuse(m: &M) {
    let (s, b) = creer_brouillon(&m.c, 2026, 1).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "VAT_XML_FORM_NOT_FILEABLE"),
        "{b}"
    );
}

/// Après le geste : aucun avertissement, le montant attendu, et le **dépôt** sans
/// aucun accusé.
async fn se_depose(m: &M, du: Decimal, cas: &str) {
    let f = formulaire(m).await;
    assert_eq!(f["warnings"], json!([]), "{cas} : {f}");
    assert_eq!(dec_de(&f["totals"]["payableRounded"]), du, "{cas} : {f}");
    let (s, b) = creer_brouillon(&m.c, 2026, 1).await;
    assert_eq!(s, 201, "{cas} : {b}");
    let (s, r) = deposer_brouillon(
        &m.c,
        b["id"].as_i64().unwrap(),
        b["version"].as_i64().unwrap(),
        false,
    )
    .await;
    assert_eq!(s, 200, "{cas} : {r}");
    assert_eq!(r["vatReturn"]["status"], "filed", "{cas} : {r}");
    assert_eq!(dec_de(&r["vatReturn"]["computedAmountDue"]), du, "{cas}");
}

/// `PUT` d'une écriture : ses lignes remplacées.
async fn modifier(m: &M, id: i64, date: &str, lignes: Value) {
    let (s, e) = get(&m.c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{e}");
    assert_eq!(e["modifiable"], true, "« Modifier » est offert : {e}");
    let mut corps = ecriture(date, "écriture corrigée", lignes);
    corps["version"] = e["version"].clone();
    let (s, b) = envoyer(
        &m.c,
        Method::PUT,
        &format!("/api/v1/journal-entries/{id}"),
        corps,
    )
    .await;
    assert_eq!(s, 200, "le geste conseillé est refusé : {b}");
}

/// `{ compte, débit, crédit }` sans code, ou codée en rôle `role`.
fn l(compte: i64, debit: &str, credit: &str, tva: Option<(i64, &str)>) -> Value {
    let mut v = json!({ "accountId": compte, "debit": debit, "credit": credit });
    if let Some((x, role)) = tva {
        v["vat"] = vat(x, role, 1);
    }
    v
}

// ---------------------------------------------------------------------------
// Écritures saisies : « Modifier »
// ---------------------------------------------------------------------------

/// `input_tax_line` — un achat au code `IPM`, saisi en méthode effective, dans une
/// année passée en TDFN : la charge au brut, au code `SANSIP` ou sans code. Le décompte
/// reste celui des ventes : 62.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_achat_ipm_se_corrige_au_brut_et_se_depose(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (ipm, sansip) = (
        code_suisse(&m, "IPM").await,
        code_suisse(&m, "SANSIP").await,
    );
    let a = m.c.seeded.accounts.clone();
    passer_en(&m, VatMethod::Effective).await;
    let mut ids = Vec::new();
    for jour in ["2026-03-10", "2026-03-11"] {
        let lignes = json!([
            l(a["4000"], "100.00", "0", Some((ipm, "base"))),
            l(m.c.impot_prealable, "8.10", "0", Some((ipm, "tax"))),
            l(a["2000"], "0", "108.10", None),
        ]);
        ids.push(saisir(&m.c, ecriture(jour, "achat", lignes)).await);
    }
    passer_en(&m, VatMethod::NetTaxRate).await;
    let v = non_servies(&formulaire(&m).await, "edit_entry");
    assert_eq!(raisons(&v), ["input_tax_line", "input_tax_line"]);
    assert_eq!(v[0]["origin"], "entry");
    assert_eq!(v[0]["entryId"], ids[0]);
    assert_eq!(dec_de(&v[0]["amount"]), dec!(8.10));
    brouillon_refuse(&m).await;
    for (id, jour, code) in [
        (ids[0], "2026-03-10", Some((sansip, "base"))),
        (ids[1], "2026-03-11", None),
    ] {
        let lignes = json!([
            l(a["4000"], "108.10", "0", code),
            l(a["2000"], "0", "108.10", None),
        ]);
        modifier(&m, id, jour, lignes).await;
    }
    se_depose(&m, dec!(62), "achat IPM").await;
}

/// `input_tax_line` — une acquisition `APSETRM` à deux lignes de TVA : la base seule
/// garde son code, et l'impôt sur les acquisitions reste dû : 62.00 + 8.10 = 70.10.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_acquisition_garde_sa_base_et_se_depose(pool: MySqlPool) {
    let m = monter(&pool).await;
    let x = code_suisse(&m, "APSETRM").await;
    let a = m.c.seeded.accounts.clone();
    passer_en(&m, VatMethod::Effective).await;
    let id = saisir(&m.c, acquisition(&m.c, "2026-03-10", x, "8.10")).await;
    passer_en(&m, VatMethod::NetTaxRate).await;
    let v = non_servies(&formulaire(&m).await, "edit_entry");
    assert_eq!(raisons(&v), ["input_tax_line", "input_tax_line"]);
    brouillon_refuse(&m).await;
    let lignes = json!([
        l(a["4000"], "100.00", "0", Some((x, "base"))),
        l(a["2000"], "0", "100.00", None),
    ]);
    modifier(&m, id, "2026-03-10", lignes).await;
    let f = formulaire(&m).await;
    assert_eq!(dec_de(&f["totals"]["acquisitionTax"]), dec!(8.10), "{f}");
    se_depose(&m, dec!(70.10), "acquisition APSETRM").await;
}

/// `sale_without_activity` et `sale_tax_line` — une vente `TVA`, une vente `OPTION`,
/// une diminution `DIMCP` : au brut, au code de l'activité. 1081.00 de plus :
/// 2081.00 × 6,2 % = 129.02 ; 108.10 de moins : 891.90 × 6,2 % = 55.30.
async fn vente_ressaisie(pool: &MySqlPool, nom: &str, variante: &str, du: Decimal) {
    let m = monter(pool).await;
    let x = code_suisse(&m, nom).await;
    let a = m.c.seeded.accounts.clone();
    let diminution = nom == "DIMCP";
    let (base, tva, brut) = if diminution {
        ("100.00", "8.10", "108.10")
    } else {
        ("1000.00", "81.00", "1081.00")
    };
    // Le sens : une vente au crédit, une diminution au débit.
    let sens = |compte: i64, montant: &'static str, code: Option<(i64, &'static str)>| {
        if diminution {
            l(compte, montant, "0", code)
        } else {
            l(compte, "0", montant, code)
        }
    };
    let debiteur = if diminution {
        l(a["1100"], "0", brut, None)
    } else {
        l(a["1100"], brut, "0", None)
    };
    passer_en(&m, VatMethod::Effective).await;
    let lignes = json!([
        debiteur,
        sens(a["3000"], base, Some((x, "base"))),
        sens(m.c.tva_due, tva, Some((x, "tax"))),
    ]);
    let id = saisir(&m.c, ecriture("2026-03-10", nom, lignes)).await;
    passer_en(&m, VatMethod::NetTaxRate).await;
    let v = non_servies(&formulaire(&m).await, "edit_entry");
    assert_eq!(raisons(&v), ["sale_without_activity", "sale_tax_line"]);
    assert_eq!(v[0]["variant"], variante, "{nom}");
    assert_eq!(v[1]["origin"], "entry", "{nom}");
    brouillon_refuse(&m).await;
    let lignes = json!([debiteur, sens(a["3000"], brut, Some((m.act, "base")))]);
    modifier(&m, id, "2026-03-10", lignes).await;
    se_depose(&m, du, nom).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_vente_tva_se_ressaisit_au_code_de_son_activite(pool: MySqlPool) {
    vente_ressaisie(&pool, "TVA", "taxable", dec!(129.02)).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_vente_a_option_se_ressaisit_au_code_de_son_activite(pool: MySqlPool) {
    vente_ressaisie(&pool, "OPTION", "option", dec!(129.02)).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_diminution_se_ressaisit_au_code_de_son_activite(pool: MySqlPool) {
    vente_ressaisie(&pool, "DIMCP", "reduction", dec!(55.30)).await;
}

/// `activity_code_not_valid_for_method` (L1) — un code d'activité du seul taux
/// forfaitaire dans une année TDFN : au code de l'activité. 1081.00 de plus : 129.02.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_d_activite_du_forfait_se_corrige(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = m.c.seeded.accounts.clone();
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/vat-codes",
        json!({ "code": "FORF", "label": "Ventes au forfait", "kind": "sale",
                "rateCategory": "normal", "methods": ["flat_rate"], "activityId": m.activite }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let forfait = b["id"].as_i64().unwrap();
    passer_en(&m, VatMethod::FlatRate).await;
    let id = saisir(&m.c, vente_sans_tva(&m.c, "2026-03-10", forfait, "1081.00")).await;
    passer_en(&m, VatMethod::NetTaxRate).await;
    let v = non_servies(&formulaire(&m).await, "edit_entry");
    assert_eq!(raisons(&v), ["activity_code_not_valid_for_method"]);
    brouillon_refuse(&m).await;
    let lignes = json!([
        l(a["1100"], "1081.00", "0", None),
        l(a["3000"], "0", "1081.00", Some((m.act, "base"))),
    ]);
    modifier(&m, id, "2026-03-10", lignes).await;
    se_depose(&m, dec!(129.02), "code du forfait").await;
}

/// `activity_code_in_effective` (L1) — des ventes d'activité dans une année passée en
/// méthode effective : la base hors taxe au code `TVA`, avec sa ligne de TVA.
/// 1081.00 TVA comprise = 1000.00 + 81.00 : 81.00 dus.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_vente_d_activite_se_ressaisit_en_effective(pool: MySqlPool) {
    let m = monter(&pool).await;
    let tva = code_suisse(&m, "TVA").await;
    let a = m.c.seeded.accounts.clone();
    // La vente du montage (1000.00) n'est pas de ce cas.
    sqlx::query("DELETE FROM journal_entries WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let id = saisir(&m.c, vente_sans_tva(&m.c, "2026-03-10", m.act, "1081.00")).await;
    passer_en(&m, VatMethod::Effective).await;
    let v = non_servies(&formulaire(&m).await, "edit_entry");
    assert_eq!(raisons(&v), ["activity_code_in_effective"]);
    brouillon_refuse(&m).await;
    let lignes = json!([
        l(a["1100"], "1081.00", "0", None),
        l(a["3000"], "0", "1000.00", Some((tva, "base"))),
        l(m.c.tva_due, "0", "81.00", Some((tva, "tax"))),
    ]);
    modifier(&m, id, "2026-03-10", lignes).await;
    se_depose(&m, dec!(81), "vente d'activité en effective").await;
}

// ---------------------------------------------------------------------------
// Écritures d'une pièce : repasser en brouillon, corriger, revalider
// ---------------------------------------------------------------------------

/// Une facture client validée en méthode effective au code `TVA` ; rend son `id`.
async fn facture_effective(m: &M) -> i64 {
    let tva = code_suisse(m, "TVA").await;
    passer_en(m, VatMethod::Effective).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/invoices",
        json!({ "contactId": m.contact, "date": "2026-03-10",
            "lines": [{ "description": "Prestation fictive", "quantity": "1",
                "unitPrice": "1000.00", "vatRate": "8.1", "vatCodeId": tva }] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{v}");
    passer_en(m, VatMethod::NetTaxRate).await;
    id
}

/// Dévalide la facture, donne à sa ligne le code de l'activité, la revalide.
async fn corriger_la_facture(m: &M, id: i64) {
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let (s, f) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": f["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{f}");
    let (s, f) = envoyer(
        &m.c,
        Method::PUT,
        &format!("/api/v1/invoices/{id}"),
        json!({ "contactId": m.contact, "date": "2026-03-10", "version": f["version"],
            "lines": [{ "description": "Prestation fictive", "quantity": "1",
                "unitPrice": "1000.00", "vatRate": "8.1", "vatCodeId": m.act }] }),
    )
    .await;
    assert_eq!(s, 200, "{f}");
    let (s, f) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/validate"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{f}");
}

/// Une facture client : dévalider, changer le code, revalider. Kesh récrit une
/// écriture TVA comprise, sans ligne non comptée : 2081.00 × 6,2 % = 129.02.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_client_se_devalide_se_corrige_et_se_depose(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_effective(&m).await;
    let v = non_servies(&formulaire(&m).await, "unvalidate_invoice");
    assert_eq!(raisons(&v), ["sale_without_activity", "sale_tax_line"]);
    brouillon_refuse(&m).await;
    corriger_la_facture(&m, id).await;
    se_depose(&m, dec!(129.02), "facture client").await;
}

/// Une facture fournisseur au code `IPM` : repasser en brouillon, code `SANSIP` au
/// brut, revalider. Le décompte reste celui des ventes : 62.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_fournisseur_repasse_en_brouillon_et_se_depose(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (ipm, sansip) = (
        code_suisse(&m, "IPM").await,
        code_suisse(&m, "SANSIP").await,
    );
    let charge = m.c.seeded.accounts["4000"];
    passer_en(&m, VatMethod::Effective).await;
    let piece = |prix: &str, taux: &str, code: i64| {
        json!({ "contactId": m.contact, "supplierInvoiceNumber": "N1",
            "invoiceDate": "2026-03-10", "dueDate": null, "lines": [
                { "description": "Fourniture", "quantity": "1", "unitPrice": prix,
                  "vatRate": taux, "expenseAccountId": charge, "vatCodeId": code }] })
    };
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/supplier-invoices",
        piece("100.00", "8.1", ipm),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let chemin = format!("/api/v1/supplier-invoices/{}", b["id"]);
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/validate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    passer_en(&m, VatMethod::NetTaxRate).await;
    let v = non_servies(&formulaire(&m).await, "unvalidate_supplier_invoice");
    assert_eq!(raisons(&v), ["input_tax_line"]);
    brouillon_refuse(&m).await;
    let (_, b) = get(&m.c, &chemin).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/unvalidate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let mut corps = piece("108.10", "0", sansip);
    corps["version"] = b["version"].clone();
    let (s, b) = envoyer(&m.c, Method::PUT, &chemin, corps).await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/validate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    se_depose(&m, dec!(62), "facture fournisseur").await;
}

// ---------------------------------------------------------------------------
// Aucun geste : la confirmation au dépôt
// ---------------------------------------------------------------------------

/// Le dépôt d'une période dont des lignes ne se comptent pas : le brouillon se crée,
/// le dépôt sans confirmation est refusé et les liste (rien n'est écrit), le dépôt
/// confirmé passe, l'audit et le décompte déposé le gardent. Rend la trace.
///
/// `omis` : ce qui manque au chiffre d'affaires déclaré et ce dont il n'est pas réduit,
/// que le refus, le décompte déposé, le PDF et la trace disent ; le fichier XML de la
/// période exige la même confirmation.
async fn se_confirme(
    m: &M,
    du: Decimal,
    attendues: usize,
    omis: (Decimal, Decimal),
    phrases: &[&str],
) -> Value {
    non_servies(&formulaire(m).await, "none");
    le_xml_se_confirme(m, attendues, omis).await;
    le_pdf_montre(m, attendues, phrases).await;
    let (s, b) = creer_brouillon(&m.c, 2026, 1).await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let chemin = format!("/api/v1/vat-returns/{id}/file");
    for corps in [
        json!({ "version": b["version"] }),
        json!({ "version": b["version"], "acknowledgeLinesNotCounted": false }),
        // L'accusé du brouillon périmé ne vaut pas celui-ci.
        json!({ "version": b["version"], "acknowledgeStale": true }),
    ] {
        let (s, e) = envoyer(&m.c, Method::POST, &chemin, corps).await;
        assert_eq!(
            (s, code_erreur(&e)),
            (409, "VAT_RETURN_LINES_NOT_COUNTED"),
            "{e}"
        );
        let lignes = e["error"]["details"]["lines"].as_array().unwrap();
        assert_eq!(lignes.len(), attendues, "{e}");
        for l in lignes {
            assert_eq!(l["remedy"], "none", "{l}");
            assert!(l["entryNumber"].is_i64() && !l["amount"].is_null(), "{l}");
            assert!(l["reason"].is_string(), "{l}");
        }
        let message = e["error"]["message"].as_str().unwrap();
        assert!(message.contains(&attendues.to_string()), "{message}");
        omission_du_refus(&e, omis);
    }
    let (_, relu) = get(&m.c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(relu["status"], "draft", "rien d'écrit : {relu}");
    let (s, r) = envoyer(
        &m.c,
        Method::POST,
        &chemin,
        json!({ "version": b["version"], "acknowledgeLinesNotCounted": true }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    assert_eq!(dec_de(&r["vatReturn"]["computedAmountDue"]), du, "{r}");
    let (_, depose) = get(&m.c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(depose["status"], "filed", "{depose}");
    let gardees = depose["linesNotCounted"]
        .as_array()
        .unwrap_or_else(|| panic!("lignes non comptées du décompte déposé : {depose}"));
    assert_eq!(gardees.len(), attendues, "{depose}");
    assert!(
        gardees.iter().all(|w| w["confirmationRequired"] == true),
        "{depose}"
    );
    let totaux = &depose["linesNotCountedTotals"];
    if omis == (dec!(0), dec!(0)) {
        assert!(totaux.is_null(), "{depose}");
    } else {
        assert_eq!(dec_de(&totaux["turnoverTooLow"]), omis.0, "{depose}");
        assert_eq!(dec_de(&totaux["turnoverNotReduced"]), omis.1, "{depose}");
    }
    let raw: Vec<u8> = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_return.filed' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    let trace: Value = serde_json::from_slice(&raw).unwrap();
    la_trace_porte(&trace, attendues, omis);
    trace
}

fn omission_du_refus(e: &Value, omis: (Decimal, Decimal)) {
    let d = &e["error"]["details"];
    assert_eq!(dec_de(&d["turnoverTooLow"]), omis.0, "{e}");
    assert_eq!(dec_de(&d["turnoverNotReduced"]), omis.1, "{e}");
}

fn la_trace_porte(trace: &Value, attendues: usize, omis: (Decimal, Decimal)) {
    assert_eq!(trace["lines_not_counted_acknowledged"], true, "{trace}");
    assert_eq!(dec_de(&trace["turnover_too_low"]), omis.0, "{trace}");
    assert_eq!(dec_de(&trace["turnover_not_reduced"]), omis.1, "{trace}");
    let lignes = trace["lines_not_counted"].as_array().unwrap();
    assert_eq!(lignes.len(), attendues, "{trace}");
}

/// Un export de la période : `(statut, octets)`.
async fn octets(m: &M, chemin: &str) -> (u16, Vec<u8>) {
    let r =
        m.c.client
            .get(format!(
                "{}/api/v1/vat-periods/2026/1/{chemin}",
                m.c.base_url
            ))
            .bearer_auth(&m.c.admin)
            .send()
            .await
            .unwrap();
    (r.status().as_u16(), r.bytes().await.unwrap().to_vec())
}

/// Le fichier XML de la période : refusé sans la confirmation, sans trace ; servi et
/// tracé avec elle ; une valeur illisible n'est pas une confirmation.
async fn le_xml_se_confirme(m: &M, attendues: usize, omis: (Decimal, Decimal)) {
    let exports = "SELECT COUNT(*) FROM audit_log WHERE action = 'report.exported'";
    let avant: i64 = sqlx::query_scalar(exports)
        .fetch_one(&m.c.pool)
        .await
        .unwrap();
    for (chemin, statut, code) in [
        ("xml", 409, "VAT_RETURN_LINES_NOT_COUNTED"),
        (
            "xml?acknowledgeLinesNotCounted=false",
            409,
            "VAT_RETURN_LINES_NOT_COUNTED",
        ),
        (
            "xml?acknowledgeLinesNotCounted=oui",
            400,
            "VALIDATION_ERROR",
        ),
    ] {
        let (s, corps) = octets(m, chemin).await;
        let e: Value = serde_json::from_slice(&corps).unwrap();
        assert_eq!((s, code_erreur(&e)), (statut, code), "{chemin} : {e}");
        if statut == 409 {
            let lignes = e["error"]["details"]["lines"].as_array().unwrap();
            assert_eq!(lignes.len(), attendues, "{e}");
            omission_du_refus(&e, omis);
        }
    }
    let apres: i64 = sqlx::query_scalar(exports)
        .fetch_one(&m.c.pool)
        .await
        .unwrap();
    assert_eq!(apres, avant, "un refus n'est pas un export");
    let (s, corps) = octets(m, "xml?acknowledgeLinesNotCounted=true").await;
    assert_eq!(s, 200, "{}", String::from_utf8_lossy(&corps));
    assert!(corps.starts_with(b"<?xml"));
    let (action, _, _, trace) = derniere_trace(&m.c.pool).await;
    assert_eq!(
        (action.as_str(), &trace["format"]),
        ("report.exported", &json!("xml"))
    );
    la_trace_porte(&trace, attendues, omis);
}

/// Le PDF de la période montre la section des lignes non comptées et ces phrases.
async fn le_pdf_montre(m: &M, attendues: usize, phrases: &[&str]) {
    let (s, corps) = octets(m, "form/export?format=pdf").await;
    assert_eq!(s, 200);
    let texte = texte_pdf::lignes(&corps).join(" ");
    let texte = texte.split_whitespace().collect::<Vec<_>>().join(" ");
    // L'extraction lit l'apostrophe de WinAnsi (0x92) en Latin-1.
    let texte = texte.replace(['’', '\u{92}'], "'");
    let section = texte
        .split("Lignes que Kesh ne compte pas")
        .nth(1)
        .unwrap_or_else(|| panic!("section absente : {texte}"));
    let section = section.split("I. ").next().unwrap();
    assert_eq!(section.matches("Écriture ").count(), attendues, "{section}");
    for p in phrases {
        assert!(section.contains(p), "« {p} » absente : {section}");
    }
}

/// Une contre-passation, datée d'une année TDFN, d'un achat `IPM` d'une année effective :
/// aucun geste (`line-attributes` refuse l'écriture, dont la base garde un code de la
/// seule méthode effective) ; la période se dépose, confirmée, sur ses ventes : 62.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_contre_passation_d_un_achat_ipm_se_confirme_au_depot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let ipm = code_suisse(&m, "IPM").await;
    let a = m.c.seeded.accounts.clone();
    m.horloge.regler(instant("2026-03-15T10:00:00Z"));
    let lignes = json!([
        l(a["4000"], "100.00", "0", Some((ipm, "base"))),
        l(m.c.impot_prealable, "8.10", "0", Some((ipm, "tax"))),
        l(a["2000"], "0", "108.10", None),
    ]);
    let origine = saisir(&m.c, ecriture("2025-05-02", "achat 2025", lignes)).await;
    let (s, inverse) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/journal-entries/{origine}/reverse"),
        json!({}),
    )
    .await;
    assert_eq!(s, 201, "{inverse}");
    m.horloge.regler(instant(APRES));
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["input_tax_line"]);
    assert_eq!(v[0]["origin"], "reversal");
    assert_eq!(v[0]["entryId"], inverse["id"]);
    // Le geste d'autrefois, sur le code réel : refusé.
    let taxe = inverse["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["vat"]["role"] == "tax")
        .unwrap();
    let id = inverse["id"].as_i64().unwrap();
    let (_, e) = get(&m.c, &format!("/api/v1/journal-entries/{id}")).await;
    let (s, e) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        json!({ "version": e["version"], "lines": [{ "lineId": taxe["id"], "vat": null }] }),
    )
    .await;
    assert_eq!(s, 400, "{e}");
    // La concordance continue de montrer le montant, resté au compte d'impôt préalable.
    let (s, k) = get(&m.c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(s, 200, "{k}");
    assert_eq!(dec_de(&k["ledger"]["inputTax"]), dec!(-8.10), "{k}");
    let ecarts = k["discrepancies"].as_array().unwrap();
    assert_eq!(ecarts.len(), 1, "{k}");
    assert_eq!(v[0]["obstacles"], json!(["entry_fixed"]), "{v:?}");
    let trace = se_confirme(
        &m,
        dec!(62),
        1,
        (dec!(0), dec!(0)),
        &["Cette ligne d'impôt préalable vient de la contre-passation d'un achat"],
    )
    .await;
    let l = &trace["lines_not_counted"][0];
    assert_eq!(l["entry_id"], id, "{trace}");
    assert_eq!(
        l["amount"].as_str().unwrap().parse::<Decimal>().unwrap(),
        dec!(8.10)
    );
    assert_eq!(l["reason"], "input_tax_line", "{trace}");
    assert_eq!(l["origin"], "reversal", "{trace}");
}

/// Une facture envoyée au client ne se dévalide pas : aucun geste conseillé, ses deux
/// lignes se confirment ; une facture qui se dévalide garde le refus (cf. plus haut).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_envoyee_se_confirme_au_depot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_effective(&m).await;
    sqlx::query(
        "UPDATE invoices SET emailed_at = NOW(), emailed_to = 'x@example.invalid' WHERE id = ?",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let (s, e) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/unvalidate"),
        json!({ "version": f["version"] }),
    )
    .await;
    assert_eq!(s, 409, "elle ne se dévalide pas : {e}");
    let v = non_servies(&formulaire(&m).await, "none");
    for w in &v {
        assert_eq!(w["obstacles"], json!(["invoice_emailed"]), "{w}");
    }
    let ecarts: Vec<_> = v.iter().map(|w| dec_de(&w["turnoverGap"])).collect();
    assert_eq!(ecarts, [dec!(1000), dec!(81)]);
    se_confirme(
        &m,
        dec!(62),
        2,
        (dec!(1081), dec!(0)),
        &[
            "Sans elle, le chiffre d'affaires déclaré sera trop bas de 1'000.00 CHF.",
            "Sans elle, le chiffre d'affaires déclaré sera trop bas de 81.00 CHF.",
            "Sans ces lignes, le chiffre d'affaires déclaré sera trop bas de 1'081.00 CHF, TVA comprise.",
        ],
    )
    .await;
}

/// Une correction de l'impôt préalable (`REDDED`, 420) n'a pas de geste, même sur une
/// écriture modifiable (revue Pt2p2, M1) : aucun chiffre n'est conseillé, elle se
/// confirme ; le décompte reste celui des ventes, 62.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_correction_se_confirme_sans_chiffre_conseille(pool: MySqlPool) {
    let m = monter(&pool).await;
    let redded = code_suisse(&m, "REDDED").await;
    let a = m.c.seeded.accounts.clone();
    passer_en(&m, VatMethod::Effective).await;
    let lignes = json!([
        l(a["4000"], "30.00", "0", None),
        tva_declaree(m.c.impot_prealable, redded, ("0", "30.00"), "370.37"),
    ]);
    let id = saisir(&m.c, ecriture("2026-03-10", "subvention", lignes)).await;
    passer_en(&m, VatMethod::NetTaxRate).await;
    let (_, e) = get(&m.c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(e["modifiable"], true, "{e}");
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["correction_not_counted"]);
    assert!(
        v[0].get("obstacles").is_none() && v[0].get("turnoverGap").is_none(),
        "{v:?}"
    );
    se_confirme(
        &m,
        dec!(62),
        1,
        (dec!(0), dec!(0)),
        &["Kesh ne compte pas cette correction de l'impôt préalable"],
    )
    .await;
}

/// La facture est réglée : rien ne la dévalide en l'état.
async fn reglee_se_confirmerait(m: &M) {
    let v = non_servies(&formulaire(m).await, "none");
    assert_eq!(raisons(&v), ["sale_without_activity", "sale_tax_line"]);
    for w in &v {
        assert_eq!(w["obstacles"], json!(["invoice_settled"]), "{w}");
    }
}

/// Le chemin d'une facture réglée à la main (revue Pt2p2, M3), que le message donne :
/// annuler le règlement, dévalider, corriger, revalider, régler de nouveau ; la période se
/// dépose au bon montant, 2081.00 × 6,2 % = 129.02.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_reglee_se_corrige_apres_l_annulation_de_son_reglement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_effective(&m).await;
    let chemin = format!("/api/v1/invoices/{id}");
    regler_a_la_main(&m, id).await;
    reglee_se_confirmerait(&m).await;
    let (_, f) = get(&m.c, &chemin).await;
    let (s, e) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/unvalidate"),
        json!({ "version": f["version"] }),
    )
    .await;
    assert_eq!(s, 409, "{e}");
    let reglement: i64 =
        sqlx::query_scalar("SELECT id FROM invoice_settlements WHERE invoice_id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let (s, r) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/settlements/{reglement}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    non_servies(&formulaire(&m).await, "unvalidate_invoice");
    corriger_la_facture(&m, id).await;
    regler_a_la_main(&m, id).await;
    se_depose(&m, dec!(129.02), "facture réglée à la main").await;
}

async fn regler_a_la_main(m: &M, id: i64) {
    regler_une_part(m, id, "1081.00").await;
}

async fn regler_une_part(m: &M, id: i64, montant: &str) {
    let chemin = format!("/api/v1/invoices/{id}");
    let (_, f) = get(&m.c, &chemin).await;
    let (s, r) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": "2026-04-02", "version": f["version"] }),
    )
    .await;
    assert!(s == 200 || s == 201, "{r}");
}

/// Revue Pt2p3 (L3) — une facture réglée en deux fois n'est pas le cas que les tests
/// mènent jusqu'au dépôt : l'empêchement est autre, et le message ne donne aucun chemin.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_reglee_en_deux_fois_n_a_pas_de_chemin(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_effective(&m).await;
    regler_une_part(&m, id, "500.00").await;
    regler_une_part(&m, id, "581.00").await;
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["sale_without_activity", "sale_tax_line"]);
    for w in &v {
        assert_eq!(w["obstacles"], json!(["invoice_settled_jointly"]), "{w}");
    }
    se_confirme(
        &m,
        dec!(62),
        2,
        (dec!(1081), dec!(0)),
        &["Sans ces lignes, le chiffre d'affaires déclaré sera trop bas de 1'081.00 CHF, TVA comprise."],
    )
    .await;
}

/// Le même chemin d'une facture réglée par un rapprochement bancaire : annuler le
/// rapprochement, corriger, rapprocher de nouveau : 129.02.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_rapprochee_se_corrige_apres_l_annulation_du_rapprochement(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_effective(&m).await;
    let (compte, transaction) = encaissement(&m).await;
    let rapprocher = || async {
        let (s, r) = envoyer(
            &m.c,
            Method::POST,
            "/api/v1/reconciliation/accept",
            json!({ "bankAccountId": compte, "proposals": [
                { "type": "invoice", "bankTransactionId": transaction, "invoiceId": id }] }),
        )
        .await;
        assert_eq!((s, &r["failed"]), (200, &json!([])), "{r}");
    };
    rapprocher().await;
    reglee_se_confirmerait(&m).await;
    let (s, r) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/reconciliation/transactions/{transaction}/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    non_servies(&formulaire(&m).await, "unvalidate_invoice");
    corriger_la_facture(&m, id).await;
    rapprocher().await;
    se_depose(&m, dec!(129.02), "facture rapprochée").await;
}

/// Revue Pt2p4 (L1) — deux factures réglées par **un** rapprochement groupé : chaque
/// règlement porte sa ligne (`journal_entry_line_id`) et l'écriture en règle une autre.
/// L'empêchement est `invoice_settled_jointly`, sans chemin ; les quatre lignes se
/// confirment, 2'162.00 omis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_factures_rapprochees_ensemble_n_ont_pas_de_chemin(pool: MySqlPool) {
    let m = monter(&pool).await;
    let a = facture_effective(&m).await;
    let b = facture_effective(&m).await;
    let (compte, transaction) = encaissement_de(&m, dec!(2162.00)).await;
    let (s, r) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": compte, "proposals": [
            { "type": "invoice_group", "bankTransactionId": transaction, "invoiceIds": [a, b] }] }),
    )
    .await;
    assert_eq!((s, &r["failed"]), (200, &json!([])), "{r}");
    let groupes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM invoice_settlements \
          WHERE invoice_id IN (?, ?) AND journal_entry_line_id IS NOT NULL",
    )
    .bind(a)
    .bind(b)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(groupes, 2, "un règlement groupé par facture");
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(v.len(), 4, "{v:?}");
    for w in &v {
        assert_eq!(w["obstacles"], json!(["invoice_settled_jointly"]), "{w}");
    }
    se_confirme(
        &m,
        dec!(62),
        4,
        (dec!(2162), dec!(0)),
        &["Sans ces lignes, le chiffre d'affaires déclaré sera trop bas de 2'162.00 CHF, TVA comprise."],
    )
    .await;
}

/// Un compte bancaire lié au compte 1000 et un encaissement de 1081.00 à rapprocher.
async fn encaissement(m: &M) -> (i64, i64) {
    encaissement_de(m, dec!(1081.00)).await
}

/// Un compte bancaire lié au compte 1000 et un encaissement de `montant` à rapprocher.
async fn encaissement_de(m: &M, montant: Decimal) -> (i64, i64) {
    let cid = m.c.seeded.company_id;
    let compte: i64 = sqlx::query_scalar(
        "INSERT INTO bank_accounts (company_id, bank_name, iban, is_primary, journal_account_id) \
         VALUES (?, 'Banque fictive', 'CH9300762011623852957', TRUE, ?) RETURNING id",
    )
    .bind(cid)
    .bind(m.c.seeded.accounts["1000"])
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    let mut tx = m.c.pool.begin().await.unwrap();
    let jour = d(2026, 4, 2);
    let (_, inserees) = bank_imports::create_with_transactions(
        &mut tx,
        NewBankImport {
            company_id: cid,
            bank_account_id: compte,
            filename: "releve.xml".into(),
            file_hash: "0".repeat(64),
            source_format: BankImportSourceFormat::Camt053V04,
            statement_id: Some("STMT-1".into()),
            period_from: jour,
            period_to: jour,
            opening_balance: None,
            closing_balance: None,
            transaction_count: 1,
            imported_by_user_id: m.c.seeded.admin_user_id,
        },
        vec![NewBankTransaction {
            company_id: cid,
            bank_account_id: compte,
            booking_date: jour,
            value_date: Some(jour),
            amount: montant,
            currency: "CHF".into(),
            reference: Some("REF-1".into()),
            details: "Encaissement fictif".into(),
            end_to_end_id: None,
            transaction_id: None,
            counterparty_iban: None,
            counterparty_name: None,
            counterparty_email: None,
            provider_type: None,
        }],
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    (compte, inserees[0].id)
}

/// Un verrou de période retient le geste sans le supprimer (revue Pt2p2, M3) : il est
/// nommé, la modification est refusée ; le verrou reculé, elle passe et la période se
/// dépose : 129.02.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_verrou_de_periode_est_nomme_a_cote_du_geste(pool: MySqlPool) {
    let m = monter(&pool).await;
    let tva = code_suisse(&m, "TVA").await;
    let a = m.c.seeded.accounts.clone();
    passer_en(&m, VatMethod::Effective).await;
    let id = saisir(&m.c, vente(&m.c, "2026-03-10", tva, "1000.00", "81.00")).await;
    passer_en(&m, VatMethod::NetTaxRate).await;
    let verrouiller = |jour: Option<chrono::NaiveDate>| {
        sqlx::query("UPDATE companies SET books_locked_through = ? WHERE id = ?")
            .bind(jour)
            .bind(m.c.seeded.company_id)
            .execute(&pool)
    };
    verrouiller(Some(d(2026, 3, 31))).await.unwrap();
    for w in non_servies(&formulaire(&m).await, "edit_entry") {
        assert_eq!(w["obstacles"], json!(["period_locked"]), "{w}");
    }
    let lignes = json!([
        l(a["1100"], "1081.00", "0", None),
        l(a["3000"], "0", "1081.00", Some((m.act, "base"))),
    ]);
    let chemin = format!("/api/v1/journal-entries/{id}");
    let (_, e) = get(&m.c, &chemin).await;
    let mut corps = ecriture("2026-03-10", "écriture corrigée", lignes.clone());
    corps["version"] = e["version"].clone();
    let (s, e) = envoyer(&m.c, Method::PUT, &chemin, corps).await;
    assert!((400..500).contains(&s), "{s} : {e}");
    assert_eq!(code_erreur(&e), "PERIOD_LOCKED", "{e}");
    verrouiller(None).await.unwrap();
    modifier(&m, id, "2026-03-10", lignes).await;
    se_depose(&m, dec!(129.02), "période déverrouillée").await;
}

/// Un exercice clos ne se modifie plus : la vente se confirme au lieu d'enfermer le
/// décompte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_exercice_clos_se_confirme_au_depot(pool: MySqlPool) {
    let m = monter(&pool).await;
    let tva = code_suisse(&m, "TVA").await;
    passer_en(&m, VatMethod::Effective).await;
    saisir(&m.c, vente(&m.c, "2026-03-10", tva, "1000.00", "81.00")).await;
    passer_en(&m, VatMethod::NetTaxRate).await;
    non_servies(&formulaire(&m).await, "edit_entry");
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(m.c.seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    for w in non_servies(&formulaire(&m).await, "none") {
        assert_eq!(w["obstacles"], json!(["fiscal_year_closed"]), "{w}");
    }
    se_confirme(&m, dec!(62), 2, (dec!(1081), dec!(0)), &["1'081.00 CHF"]).await;
}

/// Sans ligne non comptée, la confirmation n'est ni demandée ni tracée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_decompte_propre_ne_trace_aucune_confirmation(pool: MySqlPool) {
    let m = monter(&pool).await;
    se_depose(&m, dec!(62), "sans ligne non comptée").await;
    let (action, _, _, details) = derniere_trace(&pool).await;
    assert_eq!(action, "vat_return.filed");
    assert!(details.get("lines_not_counted").is_none(), "{details}");
    assert!(
        details.get("lines_not_counted_acknowledged").is_none(),
        "{details}"
    );
}

/// Revue Pt2p4 (L2) — en méthode **effective**, une vente restée au code de l'activité
/// (l'année a changé de méthode après la saisie), dans un exercice clos : le refus, le
/// décompte déposé, la trace et le PDF chiffrent 1'000.00 omis, et le PDF dit les ventes
/// TVA comprise, à la ligne comme au total.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn en_effective_le_total_omis_dit_des_ventes_tva_comprise(pool: MySqlPool) {
    let m = monter(&pool).await;
    passer_en(&m, VatMethod::Effective).await;
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(m.c.seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["activity_code_in_effective"]);
    assert_eq!(dec_de(&v[0]["turnoverGap"]), dec!(1000), "{v:?}");
    se_confirme(
        &m,
        dec!(0),
        1,
        (dec!(1000), dec!(0)),
        &[
            "Sans elle, il manquera au chiffre d'affaires déclaré cette vente de 1'000.00 CHF, TVA comprise.",
            "Sans ces lignes, il manquera au chiffre d'affaires déclaré des ventes de 1'000.00 CHF au total, TVA comprise.",
        ],
    )
    .await;
}

/// Revue Pt2p4 — une facture fournisseur `IPM` d'une année passée ensuite en TDFN, puis
/// annulée : la contre-passation est datée de l'achat (Story 63-1), les deux lignes
/// d'impôt préalable se compensent. Toutes deux portent `supplier_invoice_cancelled`,
/// aucune ne chiffre de montant omis ; la période se dépose, confirmée, sur ses ventes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_fournisseur_annulee_se_compense(pool: MySqlPool) {
    let m = monter(&pool).await;
    annuler_un_achat(&m).await;
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["input_tax_line", "input_tax_line"], "{v:?}");
    for w in &v {
        let o = w["obstacles"].as_array().unwrap();
        assert!(o.contains(&json!("supplier_invoice_cancelled")), "{w}");
        assert!(w.get("turnoverGap").is_none(), "{w}");
    }
    se_confirme(
        &m,
        dec!(62),
        2,
        (dec!(0), dec!(0)),
        &["Cette ligne d'impôt préalable"],
    )
    .await;
}

/// Revue Pt2p5 (M1) — la contre-passation recodée seule (ses codes TVA retirés) n'est
/// plus le miroir de l'achat : la ligne d'impôt préalable de l'achat garde l'ancien
/// message (écriture figée, vérification), sans `supplier_invoice_cancelled`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_annulation_recodee_d_un_seul_cote_ne_se_compense_plus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let inverse = annuler_un_achat(&m).await;
    let chemin = format!("/api/v1/journal-entries/{inverse}");
    let (_, e) = get(&m.c, &chemin).await;
    let lignes: Vec<Value> = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| !l["vat"].is_null())
        .map(|l| json!({ "lineId": l["id"], "vat": null }))
        .collect();
    assert_eq!(lignes.len(), 2, "{e}");
    let (s, r) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("{chemin}/line-attributes"),
        json!({ "version": e["version"], "lines": lignes }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["input_tax_line"], "{v:?}");
    assert_eq!(v[0]["obstacles"], json!(["entry_fixed"]), "{v:?}");
}

/// Revue Pt2p6 (L2) — le cas nocif : la base de la seule contre-passation recodée vers
/// l'acquisition `APSETRM`, que la TDFN compte. Le décompte porte alors un impôt sur les
/// acquisitions d'une facture annulée ; la ligne d'impôt préalable de l'achat ne dit pas
/// « rien à corriger » (`entry_fixed` seul), et aucune ligne ne porte
/// `supplier_invoice_cancelled`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_annulation_recodee_vers_un_code_compte_ne_se_compense_plus(pool: MySqlPool) {
    let m = monter(&pool).await;
    let apsetrm = code_suisse(&m, "APSETRM").await;
    let inverse = annuler_un_achat(&m).await;
    let chemin = format!("/api/v1/journal-entries/{inverse}");
    let (_, e) = get(&m.c, &chemin).await;
    let lignes: Vec<Value> = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| !l["vat"].is_null())
        .map(|l| {
            if l["vat"]["role"] == "base" {
                json!({ "lineId": l["id"], "vat": vat(apsetrm, "base", 1) })
            } else {
                json!({ "lineId": l["id"], "vat": null })
            }
        })
        .collect();
    assert_eq!(lignes.len(), 2, "{e}");
    let (s, r) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("{chemin}/line-attributes"),
        json!({ "version": e["version"], "lines": lignes }),
    )
    .await;
    assert_eq!(s, 200, "{r}");
    let f = formulaire(&m).await;
    assert!(
        !dec_de(&f["totals"]["acquisitionTax"]).is_zero(),
        "la contre-passation recodée est comptée : {f}"
    );
    let v = non_servies(&f, "none");
    assert_eq!(raisons(&v), ["input_tax_line"], "{v:?}");
    assert_eq!(v[0]["obstacles"], json!(["entry_fixed"]), "{v:?}");
}

/// Revue Pt2p5 (L1) — une contre-passation d'une autre date que l'achat (annulation
/// d'avant la Story 63-1, posée par SQL) : aucune des deux lignes ne porte
/// `supplier_invoice_cancelled`, l'ancien message reste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_annulation_d_une_autre_date_garde_l_ancien_message(pool: MySqlPool) {
    let m = monter(&pool).await;
    let inverse = annuler_un_achat(&m).await;
    sqlx::query("UPDATE journal_entries SET entry_date = '2026-04-20' WHERE id = ?")
        .bind(inverse)
        .execute(&pool)
        .await
        .unwrap();
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["input_tax_line", "input_tax_line"], "{v:?}");
    for w in &v {
        let o = w["obstacles"].as_array().unwrap();
        assert!(o.contains(&json!("entry_fixed")), "{w}");
        assert!(!o.contains(&json!("supplier_invoice_cancelled")), "{w}");
    }
}

/// Revue Pt2p5 (L2) — un groupe d'**une seule** facture, admis pour son écart
/// (1081.00 dus, 1080.00 reçus, l'écart au compte 4000) : le règlement porte sa ligne,
/// l'empêchement est `invoice_settled_jointly`, sans chemin.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_facture_seule_rapprochee_avec_un_ecart_n_a_pas_de_chemin(pool: MySqlPool) {
    let m = monter(&pool).await;
    let id = facture_effective(&m).await;
    let (compte, transaction) = encaissement_de(&m, dec!(1080.00)).await;
    let (s, r) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/reconciliation/accept",
        json!({ "bankAccountId": compte, "proposals": [
            { "type": "invoice_group", "bankTransactionId": transaction, "invoiceIds": [id],
              "differenceAccountId": m.c.seeded.accounts["4000"] }] }),
    )
    .await;
    assert_eq!((s, &r["failed"]), (200, &json!([])), "{r}");
    let lignes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM invoice_settlements \
          WHERE invoice_id = ? AND journal_entry_line_id IS NOT NULL",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(lignes, 1, "un règlement groupé d'une seule facture");
    let v = non_servies(&formulaire(&m).await, "none");
    assert_eq!(raisons(&v), ["sale_without_activity", "sale_tax_line"]);
    for w in &v {
        assert_eq!(w["obstacles"], json!(["invoice_settled_jointly"]), "{w}");
    }
}

/// Une facture fournisseur `IPM` validée en méthode effective le 10.03.2026, l'année
/// passée ensuite en TDFN, puis annulée ; rend l'`id` de la contre-passation.
async fn annuler_un_achat(m: &M) -> i64 {
    let ipm = code_suisse(m, "IPM").await;
    let charge = m.c.seeded.accounts["4000"];
    passer_en(m, VatMethod::Effective).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/supplier-invoices",
        json!({ "contactId": m.contact, "supplierInvoiceNumber": "N2",
            "invoiceDate": "2026-03-10", "dueDate": null, "lines": [
                { "description": "Fourniture", "quantity": "1", "unitPrice": "100.00",
                  "vatRate": "8.1", "expenseAccountId": charge, "vatCodeId": ipm }] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let chemin = format!("/api/v1/supplier-invoices/{}", b["id"]);
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("{chemin}/validate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    passer_en(m, VatMethod::NetTaxRate).await;
    let (s, b) = envoyer(&m.c, Method::POST, &format!("{chemin}/cancel"), json!({})).await;
    assert_eq!(s, 200, "{b}");
    sqlx::query_scalar(
        "SELECT r.id FROM journal_entries r \
           JOIN supplier_invoices s ON s.purchase_journal_entry_id = r.reverses_entry_id \
          WHERE s.id = ?",
    )
    .bind(b["id"].as_i64().unwrap())
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}
