//! Les pièces écrites **sans code TVA** avant la 0.32.0 (`uncodedDocuments` de
//! `GET /vat-periods/{year}/{period}/form`), par HTTP : la liste, ce qu'elle
//! laisse de côté, et les deux écritures de régularisation du manuel
//! d'administration (« Passer à la 0.32.0 »), éprouvées contre la même pièce
//! codée : méthode effective en contre-prestations reçues, TDFN en
//! contre-prestations convenues.
//!
//! Une pièce sans code se monte en validant dans une année réglée le temps du
//! geste en TDFN **et** en contre-prestations reçues, seule année que Kesh ne
//! sert pas (`common::tva::valider_sans_codes`). Fixtures fictives. Pré-requis :
//! MariaDB démarré.

mod common;

use std::collections::BTreeMap;

use common::tdfn::*;
use common::tva::*;
use common::xml_tva::uid_valide;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::repositories::vat_form::pieces_sans_code;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

struct M {
    c: Ctx,
    client: i64,
    fournisseur: i64,
}

/// La société, ses comptes désignés et différés, son UID, l'arrondi désactivé.
async fn monter(
    pool: &MySqlPool,
    instant_du_jour: &str,
    annees: &[Annee],
    inscrite: (i32, u32),
) -> M {
    let c = setup_a(pool, Some(instant(instant_du_jour))).await;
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
    compte(pool, cid, "2202", "Liability", "VatPayableDeferred").await;
    compte(pool, cid, "1172", "Asset", "VatRecoverableDeferred").await;
    inscrire(pool, cid, d(inscrite.0, inscrite.1, 1), annees).await;
    uid_valide(pool, cid).await;
    let client = contact(pool, cid, "Client fictif SA", true).await;
    let fournisseur = contact(pool, cid, "Fournisseur fictif SA", false).await;
    M {
        c,
        client,
        fournisseur,
    }
}

/// Une année en méthode effective, contre-prestations reçues, trimestrielle.
fn recue(annee: i32) -> Annee {
    (
        annee,
        VatMethod::Effective,
        VatPeriodicity::Quarterly,
        VatConsideration::Received,
    )
}

async fn contact(pool: &MySqlPool, cid: i64, nom: &str, client: bool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', ?, ?, ?) RETURNING id",
    )
    .bind(cid)
    .bind(nom)
    .bind(client)
    .bind(!client)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn post(m: &M, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(&m.c, reqwest::Method::POST, chemin, corps).await
}

/// Un brouillon de facture d'une ligne ; rend son identifiant.
async fn brouillon(m: &M, date: &str, prix: &str, taux: &str, code: i64) -> i64 {
    let (s, b) = post(
        m,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "lines": [{
            "description": "Prestation fictive", "quantity": "1", "unitPrice": prix,
            "vatRate": taux, "vatCodeId": code }] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

/// Une facture validée comme en 0.30.0, sans code TVA à son écriture ; rend
/// `(facture, écriture)`.
async fn facture_sans_code(m: &M, date: &str, prix: &str, taux: &str, code: i64) -> (i64, i64) {
    let id = brouillon(m, date, prix, taux, code).await;
    let v = valider_sans_codes(
        &m.c.pool,
        m.c.seeded.company_id,
        id,
        m.c.seeded.admin_user_id,
    )
    .await;
    let entry = v.invoice.journal_entry_id.unwrap();
    assert_eq!(
        lignes_codees(m, entry).await,
        0,
        "l'écriture n'a pas de code"
    );
    (id, entry)
}

async fn facture_codee(m: &M, date: &str, prix: &str, taux: &str, code: i64) -> (i64, i64) {
    let id = brouillon(m, date, prix, taux, code).await;
    let (s, v) = post(m, &format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{v}");
    (id, v["journalEntryId"].as_i64().unwrap())
}

async fn lignes_codees(m: &M, entry: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entry_lines WHERE entry_id = ? AND vat_code_id IS NOT NULL",
    )
    .bind(entry)
    .fetch_one(&m.c.pool)
    .await
    .unwrap()
}

/// Une facture fournisseur validée comme en 0.30.0 (même procédé) ; rend
/// `(facture, écriture)`.
async fn achat_sans_code(m: &M, date: &str, ligne: Value) -> (i64, i64) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(1);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let mut ligne = ligne;
    ligne["description"] = json!("Fourniture fictive");
    ligne["quantity"] = json!("1");
    ligne["expenseAccountId"] = json!(m.c.seeded.accounts["4000"]);
    let (s, b) = post(
        m,
        "/api/v1/supplier-invoices",
        json!({ "contactId": m.fournisseur, "supplierInvoiceNumber": format!("R{n}"),
            "invoiceDate": date, "dueDate": null, "lines": [ligne] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let annee: i32 = date[..4].parse().unwrap();
    let cid = m.c.seeded.company_id;
    let (methode, mode): (String, String) = sqlx::query_as(
        "SELECT method, consideration FROM vat_years WHERE company_id = ? AND year = ?",
    )
    .bind(cid)
    .bind(annee)
    .fetch_one(&m.c.pool)
    .await
    .unwrap();
    regler_annee(m, annee, "net_tax_rate", "received").await;
    let (s, v) = post(
        m,
        &format!("/api/v1/supplier-invoices/{id}/validate"),
        json!({ "version": b["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{v}");
    regler_annee(m, annee, &methode, &mode).await;
    let entry = v["purchaseJournalEntryId"].as_i64().unwrap();
    assert_eq!(
        lignes_codees(m, entry).await,
        0,
        "l'écriture n'a pas de code"
    );
    (id, entry)
}

async fn regler_annee(m: &M, annee: i32, methode: &str, mode: &str) {
    sqlx::query(
        "UPDATE vat_years SET method = ?, consideration = ? WHERE company_id = ? AND year = ?",
    )
    .bind(methode)
    .bind(mode)
    .bind(m.c.seeded.company_id)
    .bind(annee)
    .execute(&m.c.pool)
    .await
    .unwrap();
}

async fn regler(m: &M, id: i64, montant: &str, le: &str) {
    let (s, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    assert_eq!(s, 200, "{f}");
    let (s, r) = post(
        m,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.c.seeded.accounts["1000"],
            "amount": montant, "settledOn": le, "version": f["version"] }),
    )
    .await;
    assert!(s == 200 || s == 201, "règlement : {r}");
}

async fn payer(m: &M, id: i64, le: &str) {
    let (s, b) = post(
        m,
        &format!("/api/v1/supplier-invoices/{id}/pay"),
        json!({ "settlementType": "internal_account",
            "accountId": m.c.seeded.accounts["1000"], "paymentDate": le }),
    )
    .await;
    assert_eq!(s, 200, "paiement : {b}");
}

async fn formulaire(m: &M, annee: i32, periode: u32) -> Value {
    let (s, f) = get(&m.c, &format!("/api/v1/vat-periods/{annee}/{periode}/form")).await;
    assert_eq!(s, 200, "{f}");
    f
}

/// Les pièces listées : `(genre, identifiant, jour compté)`.
fn listees(f: &Value) -> Vec<(String, i64, String)> {
    f["uncodedDocuments"]
        .as_array()
        .map(|v| {
            v.iter()
                .map(|p| {
                    (
                        p["kind"].as_str().unwrap().to_string(),
                        p["id"].as_i64().unwrap(),
                        p["countedOn"].as_str().unwrap().to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn du(f: &Value) -> Decimal {
    dec_de(&f["totals"]["taxDue"])
}

/// Le mouvement net (débit moins crédit) par compte des écritures données.
async fn mouvements(m: &M, ecritures: &[i64]) -> BTreeMap<i64, Decimal> {
    let mut total = BTreeMap::new();
    for e in ecritures {
        let lignes: Vec<(i64, Decimal)> = sqlx::query_as(
            "SELECT account_id, debit - credit FROM journal_entry_lines WHERE entry_id = ?",
        )
        .bind(e)
        .fetch_all(&m.c.pool)
        .await
        .unwrap();
        for (compte, net) in lignes {
            *total.entry(compte).or_insert(Decimal::ZERO) += net;
        }
    }
    total.retain(|_, net| !net.is_zero());
    total
}

/// Contre-prestations reçues : le produit et la TVA repris sans code et remis avec
/// leur code, à la date du paiement, pour la part encaissée.
async fn regulariser_en_recu(m: &M, le: &str, base: &str, tva: &str, code: i64) -> i64 {
    let (produit, due) = (m.c.seeded.accounts["3000"], m.c.tva_due);
    saisir(
        &m.c,
        ecriture(
            le,
            "Régularisation TVA",
            json!([
                { "accountId": produit, "debit": base, "credit": "0" },
                { "accountId": due, "debit": tva, "credit": "0" },
                { "accountId": produit, "debit": "0", "credit": base, "vat": vat(code, "base", 1) },
                { "accountId": due, "debit": "0", "credit": tva, "vat": vat(code, "tax", 1) },
            ]),
        ),
    )
    .await
}

/// En reçu : la facture se liste à chaque période où elle est encaissée ; l'écriture
/// de régularisation, au prorata, y fait compter ce qu'un règlement partiel d'une
/// facture codée y compte, sans effet au grand livre. La facture fournisseur, la TVA
/// d'importation, l'exonérée, et le brouillon du décompte que rien ne bloque.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn recu_listees_au_paiement_et_regularisees_au_prorata(pool: MySqlPool) {
    let m = monter(&pool, "2027-10-15T10:00:00Z", &[recue(2027)], (2024, 1)).await;
    let cid = m.c.seeded.company_id;
    let normal = code(&pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await;
    let export = code(&pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    let achat = code(
        &pool,
        cid,
        ("AN", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;

    let (id, entry) = facture_sans_code(&m, "2027-02-10", "1000.00", "8.10", normal).await;
    let (exoneree, _) = facture_sans_code(&m, "2027-02-11", "300.00", "0.00", export).await;
    let f = formulaire(&m, 2027, 1).await;
    assert!(f.get("uncodedDocuments").is_none(), "non encaissée : {f}");

    regler(&m, id, "540.50", "2027-04-15").await;
    regler(&m, exoneree, "300.00", "2027-04-16").await;
    regler(&m, id, "540.50", "2027-07-10").await;
    let t2 = formulaire(&m, 2027, 2).await;
    assert_eq!(du(&t2), dec!(0));
    assert_eq!(
        t2["uncodedDocuments"],
        json!([{ "kind": "invoice", "id": id, "number": t2["uncodedDocuments"][0]["number"],
            "contactName": "Client fictif SA", "documentDate": "2027-02-10",
            "entryId": entry, "countedOn": "2027-04-15" }])
    );
    assert!(t2["uncodedDocuments"][0]["number"].is_string());
    let t3 = formulaire(&m, 2027, 3).await;
    assert_eq!(listees(&t3), [("invoice".into(), id, "2027-07-10".into())]);

    // Une autre société ne lit rien.
    assert!(
        pieces_sans_code(&pool, cid + 1, d(2027, 1, 1), d(2027, 12, 31))
            .await
            .unwrap()
            .is_empty()
    );

    // La régularisation, puis la même vente codée et encaissée aux mêmes dates : le
    // décompte la compte autant, période par période.
    let r2 = regulariser_en_recu(&m, "2027-04-15", "500.00", "40.50", normal).await;
    let r3 = regulariser_en_recu(&m, "2027-07-10", "500.00", "40.50", normal).await;
    assert!(
        mouvements(&m, &[r2, r3]).await.is_empty(),
        "neutre au grand livre"
    );
    let t2 = formulaire(&m, 2027, 2).await;
    assert_eq!(du(&t2), dec!(40.5));
    assert_eq!(du(&formulaire(&m, 2027, 3).await), dec!(40.5));
    assert_eq!(listees(&t2).len(), 1, "rien ne relie l'écriture à la pièce");
    let (temoin, _) = facture_codee(&m, "2027-02-10", "1000.00", "8.10", normal).await;
    regler(&m, temoin, "540.50", "2027-04-15").await;
    regler(&m, temoin, "540.50", "2027-07-10").await;
    let t2 = formulaire(&m, 2027, 2).await;
    assert_eq!(du(&t2), dec!(81));
    assert_eq!(du(&formulaire(&m, 2027, 3).await), dec!(81));
    assert_eq!(listees(&t2).len(), 1, "la facture codée n'est pas listée");

    // Les achats : au paiement ; une TVA d'importation, à la date de la facture.
    let (a, _) = achat_sans_code(
        &m,
        "2027-03-01",
        json!({ "unitPrice": "200", "vatRate": "8.10", "vatCodeId": achat }),
    )
    .await;
    let (importation, _) = achat_sans_code(
        &m,
        "2027-03-02",
        json!({ "unitPrice": "40", "vatRate": "0", "vatCodeId": achat,
            "declaredBaseAmount": "500.00" }),
    )
    .await;
    payer(&m, a, "2027-05-05").await;
    payer(&m, importation, "2027-05-06").await;
    assert_eq!(
        listees(&formulaire(&m, 2027, 1).await),
        [("supplierInvoice".into(), importation, "2027-03-02".into())]
    );
    assert_eq!(
        listees(&formulaire(&m, 2027, 2).await),
        [
            ("invoice".into(), id, "2027-04-15".into()),
            ("supplierInvoice".into(), a, "2027-05-05".into()),
        ]
    );

    // L'achat ordinaire se corrige à l'inverse, à la date de son paiement.
    let avant = dec_de(&formulaire(&m, 2027, 2).await["totals"]["inputTax"]);
    let (charge, prealable) = (m.c.seeded.accounts["4000"], m.c.impot_prealable);
    let r = saisir(
        &m.c,
        ecriture(
            "2027-05-05",
            "Régularisation TVA",
            json!([
                { "accountId": charge, "debit": "0", "credit": "200.00" },
                { "accountId": prealable, "debit": "0", "credit": "16.20" },
                { "accountId": charge, "debit": "200.00", "credit": "0", "vat": vat(achat, "base", 1) },
                { "accountId": prealable, "debit": "16.20", "credit": "0", "vat": vat(achat, "tax", 1) },
            ]),
        ),
    )
    .await;
    assert!(mouvements(&m, &[r]).await.is_empty());
    let apres = dec_de(&formulaire(&m, 2027, 2).await["totals"]["inputTax"]);
    assert_eq!(apres - avant, dec!(16.2));

    // Une acquisition réglée : paiement annulé, repassée en brouillon, revalidée et
    // repayée à la même date, elle porte son code, compte et quitte la liste.
    let acq = code(
        &pool,
        cid,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;
    let (q, _) = achat_sans_code(
        &m,
        "2027-04-02",
        json!({ "unitPrice": "100", "vatRate": "0", "vatCodeId": acq }),
    )
    .await;
    payer(&m, q, "2027-06-05").await;
    let avant = formulaire(&m, 2027, 2).await;
    assert!(
        listees(&avant)
            .iter()
            .any(|p| p.0 == "supplierInvoice" && p.1 == q)
    );
    let (s, b) = post(
        &m,
        &format!("/api/v1/supplier-invoices/{q}/settlement/cancel"),
        json!({}),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    for geste in ["unvalidate", "validate"] {
        let (_, f) = get(&m.c, &format!("/api/v1/supplier-invoices/{q}")).await;
        let version = f.get("version").unwrap_or(&f["invoice"]["version"]);
        let (s, b) = post(
            &m,
            &format!("/api/v1/supplier-invoices/{q}/{geste}"),
            json!({ "version": version }),
        )
        .await;
        assert_eq!(s, 200, "{geste} : {b}");
    }
    payer(&m, q, "2027-06-05").await;
    let apres = formulaire(&m, 2027, 2).await;
    assert!(
        !listees(&apres)
            .iter()
            .any(|p| p.0 == "supplierInvoice" && p.1 == q)
    );
    assert_eq!(
        du(&apres) - du(&avant),
        dec!(8.1),
        "l'impôt sur les acquisitions"
    );

    // L'avis ne bloque ni le brouillon ni le dépôt.
    let (_, version) = deposer_periode(&m.c, 2027, 2).await;
    assert!(version > 0);
}

/// En TDFN convenue : la vente se liste à sa date, encaissée ou non ;
/// l'écriture de régularisation porte le montant TVA comprise au code
/// d'activité : le décompte compte 5,1 % de 1081.00, et les deux écritures
/// réunies donnent les comptes d'une vente codée. Revalidée avec son code, la
/// facture quitte la liste ; l'achat ordinaire, la facture créditée et celle d'avant
/// l'inscription n'y sont pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tdfn_listees_a_leur_date_et_regularisees_tva_comprise(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2026-08-15T10:00:00Z",
        &[tdfn_semestrielle(2026)],
        (2026, 1),
    )
    .await;
    let cid = m.c.seeded.company_id;
    let activite = activite(&m.c, "10001", "Conseil").await;
    taux_net(&m.c, activite, 2026, "net_tax_rate", "5.1").await;
    let x = code_d_activite(&m.c, "ACT1", activite).await;
    let achat = code(
        &pool,
        cid,
        ("AN", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let acq = code(
        &pool,
        cid,
        ("Q1", "CH"),
        "acquisition",
        Some(400),
        Some("normal"),
    )
    .await;

    // La facture d'avant l'inscription : Kesh refuse d'en valider une dont le code est
    // imposable ; l'inscription est donc reculée au 1er février après sa validation.
    facture_sans_code(&m, "2026-01-15", "1000.00", "8.10", x).await;
    sqlx::query("UPDATE vat_registrations SET registered_from = ? WHERE company_id = ?")
        .bind(d(2026, 2, 1))
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let (id, entry) = facture_sans_code(&m, "2026-03-10", "1000.00", "8.10", x).await;
    let (creditee, _) = facture_sans_code(&m, "2026-03-11", "100.00", "8.10", x).await;
    let (s, b) = post(
        &m,
        "/api/v1/credit-notes",
        json!({ "invoiceId": creditee, "date": "2026-03-12" }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let (ordinaire, _) = achat_sans_code(
        &m,
        "2026-03-13",
        json!({ "unitPrice": "200", "vatRate": "8.10", "vatCodeId": achat }),
    )
    .await;
    let (acquisition, _) = achat_sans_code(
        &m,
        "2026-03-14",
        json!({ "unitPrice": "200", "vatRate": "0", "vatCodeId": acq }),
    )
    .await;
    let s1 = formulaire(&m, 2026, 1).await;
    assert_eq!(
        listees(&s1),
        [
            ("invoice".into(), id, "2026-03-10".into()),
            ("supplierInvoice".into(), acquisition, "2026-03-14".into()),
        ],
        "sans l'achat ordinaire {ordinaire}"
    );
    assert_eq!(du(&s1), dec!(0));

    let (produit, due) = (m.c.seeded.accounts["3000"], m.c.tva_due);
    let r = saisir(
        &m.c,
        ecriture(
            "2026-03-10",
            "Régularisation TVA",
            json!([
                { "accountId": produit, "debit": "1000.00", "credit": "0" },
                { "accountId": due, "debit": "81.00", "credit": "0" },
                { "accountId": produit, "debit": "0", "credit": "1081.00", "vat": vat(x, "base", 1) },
            ]),
        ),
    )
    .await;
    assert_eq!(
        mouvements(&m, &[r]).await,
        BTreeMap::from([(produit, dec!(-81)), (due, dec!(81))]),
        "81.00 passent de la TVA due au produit"
    );
    assert_eq!(du(&formulaire(&m, 2026, 1).await).round_dp(2), dec!(55.13));

    let (temoin, codee) = facture_codee(&m, "2026-03-10", "1000.00", "8.10", x).await;
    assert_eq!(
        mouvements(&m, &[entry, r]).await,
        mouvements(&m, &[codee]).await,
        "les comptes d'une vente codée"
    );
    let s1 = formulaire(&m, 2026, 1).await;
    assert_eq!(du(&s1).round_dp(2), dec!(110.26));
    assert!(
        listees(&s1)
            .iter()
            .all(|p| p.1 != temoin || p.0 != "invoice")
    );

    // Un avoir après la régularisation : sans l'écriture inverse, 1081.00 resteraient
    // comptés ; avec elle, le décompte et les comptes reviennent à la seule vente codée.
    let (s, b) = post(
        &m,
        "/api/v1/credit-notes",
        json!({ "invoiceId": id, "date": "2026-03-20" }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let avoir = b["journalEntryId"].as_i64().unwrap();
    assert_eq!(du(&formulaire(&m, 2026, 1).await).round_dp(2), dec!(110.26));
    let inverse = saisir(
        &m.c,
        ecriture(
            "2026-03-20",
            "Correction annulée",
            json!([
                { "accountId": produit, "debit": "0", "credit": "1000.00" },
                { "accountId": due, "debit": "0", "credit": "81.00" },
                { "accountId": produit, "debit": "1081.00", "credit": "0", "vat": vat(x, "base", 1) },
            ]),
        ),
    )
    .await;
    assert_eq!(du(&formulaire(&m, 2026, 1).await).round_dp(2), dec!(55.13));
    assert!(mouvements(&m, &[entry, r, avoir, inverse]).await.is_empty());

    // Créditée à la période suivante, la vente manque à la première, non à la seconde.
    let (tardive, _) = facture_sans_code(&m, "2026-05-02", "100.00", "8.10", x).await;
    let (s, b) = post(
        &m,
        "/api/v1/credit-notes",
        json!({ "invoiceId": tardive, "date": "2026-07-10" }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let s1 = listees(&formulaire(&m, 2026, 1).await);
    assert!(
        s1.contains(&("invoice".into(), tardive, "2026-05-02".into())),
        "{s1:?}"
    );
    assert!(listees(&formulaire(&m, 2026, 2).await).is_empty());

    // Dévalidée puis revalidée, la facture porte son code et quitte la liste.
    let (autre, _) = facture_sans_code(&m, "2026-04-01", "500.00", "8.10", x).await;
    assert_eq!(listees(&formulaire(&m, 2026, 1).await).len(), 3);
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{autre}")).await;
    let (s, b) = post(
        &m,
        &format!("/api/v1/invoices/{autre}/unvalidate"),
        json!({ "version": f["version"] }),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = post(&m, &format!("/api/v1/invoices/{autre}/validate"), json!({})).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(listees(&formulaire(&m, 2026, 1).await).len(), 2);
}

/// La facture en contre-prestations reçues encore ouverte au changement : vers les
/// contre-prestations convenues, l'écriture se date du 1er janvier et compte une
/// fois, le paiement rien ; vers la TDFN, elle se date du dernier jour de la
/// dernière année effective, la ligne de TVA étant refusée au paiement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ouverte_au_changement_de_mode_ou_de_methode(pool: MySqlPool) {
    let m = monter(
        &pool,
        "2028-07-15T10:00:00Z",
        &[recue(2027), effective_trimestrielle(2028)],
        (2024, 1),
    )
    .await;
    let cid = m.c.seeded.company_id;
    let normal = code(&pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await;
    let (id, _) = facture_sans_code(&m, "2027-11-10", "1000.00", "8.10", normal).await;
    regulariser_en_recu(&m, "2028-01-01", "1000.00", "81.00", normal).await;
    regler(&m, id, "1081.00", "2028-05-10").await;
    assert_eq!(du(&formulaire(&m, 2027, 4).await), dec!(0));
    assert_eq!(du(&formulaire(&m, 2028, 1).await), dec!(81));
    assert_eq!(du(&formulaire(&m, 2028, 2).await), dec!(0));

    // La même société, 2028 réglée en TDFN.
    passer_en_tdfn(&pool, cid, 2028).await;
    let (autre, _) = facture_sans_code(&m, "2027-11-11", "1000.00", "8.10", normal).await;
    let (produit, due) = (m.c.seeded.accounts["3000"], m.c.tva_due);
    let (s, b) = post(
        &m,
        "/api/v1/journal-entries",
        ecriture(
            "2028-05-11",
            "Régularisation TVA",
            json!([
                { "accountId": produit, "debit": "1000.00", "credit": "0" },
                { "accountId": due, "debit": "81.00", "credit": "0" },
                { "accountId": produit, "debit": "0", "credit": "1000.00", "vat": vat(normal, "base", 1) },
                { "accountId": due, "debit": "0", "credit": "81.00", "vat": vat(normal, "tax", 1) },
            ]),
        ),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_TAX_LINE_NOT_ALLOWED"),
        "{b}"
    );
    regulariser_en_recu(&m, "2027-12-31", "1000.00", "81.00", normal).await;
    regler(&m, autre, "1081.00", "2028-05-11").await;
    assert_eq!(du(&formulaire(&m, 2027, 4).await), dec!(81));
}
