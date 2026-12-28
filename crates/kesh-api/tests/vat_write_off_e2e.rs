//! Correctif #2167 (et #2165, #2168) — l'escompte et la perte d'une facture dont
//! l'écriture de vente a été **recodée** entrent au décompte de TVA de la période
//! du solde, sans recodage ; leur annulation les en retire. **Par HTTP**.
//!
//! La vente est créée et validée par la route des factures, puis recodée par la
//! route du geste « attributs de ligne » (`PATCH /journal-entries/{id}/
//! line-attributes`), comme le ferait l'utilisateur ; le formulaire et la
//! concordance se lisent par leurs routes. Montage `common::tva` et
//! `common::decompte_tva` : société assujettie en méthode effective
//! trimestrielle (2025), codes créés par genre, chiffre, catégorie et
//! juridiction — aucun nom du jeu suisse. Les attendus sont calculés **à la
//! main** (commentaire à chaque cas), jamais relus du code. Fixtures fictives.
//!
//! - T1 à T3 : escompte et perte codés (lignes, formulaire, concordance), puis
//!   l'annulation qui ramène le formulaire à son état d'avant le solde ;
//! - T4 : annulation refusée quand la période du solde a été déposée depuis ;
//! - T5 : frais bancaires et reste d'arrondi, jamais codés ;
//! - T6 à T9 : les replis (vente non recodée, recodage partiel, code
//!   désactivé, période déposée avant le solde, code d'achat) ;
//! - T10 : une seule part, codée au code **de son taux** ;
//! - U6 (#2168, AC-14, AC-16) : la contre-passation d'une diminution seule
//!   dans sa période, au formulaire (235 à zéro, excédent au 200) et au fichier
//!   XML.

mod common;

use kesh_core::accounting::vat_chiffres::version_a_la_date;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::repositories::journal_entries;
use kesh_db::test_fixtures::{designate_rounding_account, disable_rounding_to_5_centimes};
use reqwest::Method;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::decompte_tva::{INSTANT, deposer_initial};
use common::tva::*;
use common::xml_tva::{chemin_xml, requete, uid_valide, valeur};

// ---------------------------------------------------------------------------
// Montage
// ---------------------------------------------------------------------------

/// Le montage d'un test.
struct M {
    c: Ctx,
    /// Code de vente suisse au taux normal.
    normal: i64,
    /// Code de vente suisse au taux réduit.
    reduit: i64,
    /// Code de vente suisse non imposable, chiffre 220.
    exonere: i64,
    /// Code d'achat (impôt préalable), chiffre 400.
    achat: i64,
    /// Produit au taux réduit.
    produit_reduit: i64,
    /// Produit à 0 %.
    produit_exonere: i64,
    /// Client des factures.
    client: i64,
}

impl M {
    fn compte(&self, numero: &str) -> i64 {
        self.c.seeded.accounts[numero]
    }
}

/// Société assujettie dès 2020, 2025 en effective trimestrielle, identifiant
/// valide (dépôt), horloge au 15 mars 2026 (l'année 2025 se dépose) ; TVA due
/// désignée sur le compte de rôle `VatPayable` ; escompte, perte et frais
/// bancaires sur la charge `4000`, compte d'arrondi désigné, arrondi à 5
/// centimes désactivé.
async fn monter(pool: &MySqlPool) -> M {
    let c = setup_a(pool, Some(instant(INSTANT))).await;
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(pool, cid, ("VR", "CH"), "sale", None, Some("reduced")).await;
    let exonere = code(pool, cid, ("EX", "CH"), "sale", Some(220), None).await;
    let achat = code(
        pool,
        cid,
        ("ACH", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let produit_reduit = nouveau_compte(pool, cid, "3200").await;
    let produit_exonere = nouveau_compte(pool, cid, "3400").await;
    let charge = c.seeded.accounts["4000"];
    sqlx::query(
        "UPDATE company_invoice_settings SET default_vat_payable_account_id = ?, \
         default_discount_account_id = ?, default_bad_debt_account_id = ?, \
         default_bank_fees_account_id = ? WHERE company_id = ?",
    )
    .bind(c.tva_due)
    .bind(charge)
    .bind(charge)
    .bind(charge)
    .bind(cid)
    .execute(pool)
    .await
    .unwrap();
    designate_rounding_account(pool, cid).await.unwrap();
    disable_rounding_to_5_centimes(pool, cid).await.unwrap();
    let (s, contact) = envoyer(
        &c,
        Method::POST,
        "/api/v1/contacts",
        json!({ "contactType": "Entreprise", "name": "Client fictif SA", "isClient": true }),
    )
    .await;
    assert_eq!(s, 201, "contact : {contact}");
    M {
        normal,
        reduit,
        exonere,
        achat,
        produit_reduit,
        produit_exonere,
        client: contact["id"].as_i64().unwrap(),
        c,
    }
}

/// Un compte de produit, sans rôle.
async fn nouveau_compte(pool: &MySqlPool, company_id: i64, numero: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO accounts (company_id, number, name, account_type) \
         VALUES (?, ?, 'Produit fictif', 'Revenue') RETURNING id",
    )
    .bind(company_id)
    .bind(numero)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une ligne de facture : (prix unitaire, taux, compte de produit).
type LigneFacture<'a> = (&'a str, &'a str, i64);

/// Crée et valide une facture au jour `date` ; rend `(facture, écriture de vente)`.
async fn facture(m: &M, date: &str, lignes: &[LigneFacture<'_>]) -> (i64, i64) {
    let lignes: Vec<Value> = lignes
        .iter()
        .map(|(prix, taux, compte)| {
            json!({ "description": "Prestation fictive", "quantity": "1",
                "unitPrice": prix, "vatRate": taux, "revenueAccountId": compte })
        })
        .collect();
    let (s, f) = envoyer(
        &m.c,
        Method::POST,
        "/api/v1/invoices",
        json!({ "contactId": m.client, "date": date, "paymentTerms": null, "lines": lignes }),
    )
    .await;
    assert_eq!(s, 201, "facture : {f}");
    let id = f["id"].as_i64().unwrap();
    // Reprise de la 0.28.0 dans la branche des documents codés : une facture non
    // codée (d'avant l'Epic 85) ne se valide plus dans une année servie
    // (`VAT_CODE_REQUIRED`) ; elle se valide sans codes, comme dans les autres
    // tests de recodage (Story 85-4a), puis l'écriture de vente est recodée.
    valider_sans_codes(
        &m.c.pool,
        m.c.seeded.company_id,
        id,
        m.c.seeded.admin_user_id,
    )
    .await;
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    (id, f["journalEntryId"].as_i64().unwrap())
}

/// Une écriture lue par sa route.
async fn ecriture_lue(c: &Ctx, id: i64) -> Value {
    let (s, e) = get(c, &format!("/api/v1/journal-entries/{id}")).await;
    assert_eq!(s, 200, "{e}");
    e
}

/// L'identifiant de la ligne de `e` sur `compte`, au crédit `credit`.
fn ligne_au_credit(e: &Value, compte: i64, credit: &str) -> i64 {
    let credit: Decimal = credit.parse().unwrap();
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["accountId"] == json!(compte) && dec_de(&l["credit"]) == credit.normalize())
        .unwrap_or_else(|| panic!("ligne {compte} au crédit {credit} absente : {e}"))["id"]
        .as_i64()
        .unwrap()
}

/// Recode l'écriture `id` par le geste « attributs de ligne » : chaque
/// `(compte, crédit, attributs)` désigne une ligne et ses attributs.
async fn recoder(c: &Ctx, id: i64, lignes: &[(i64, &str, Value)]) {
    let e = ecriture_lue(c, id).await;
    let corps: Vec<Value> = lignes
        .iter()
        .map(|(compte, credit, vat)| {
            json!({ "lineId": ligne_au_credit(&e, *compte, credit), "vat": vat })
        })
        .collect();
    let (s, b) = envoyer(
        c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        json!({ "version": e["version"], "lines": corps }),
    )
    .await;
    assert_eq!(s, 200, "recodage : {b}");
}

/// Règle `montant` de la facture par la caisse, au jour `date`.
async fn regler(m: &M, id: i64, montant: &str, date: &str) {
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    let (s, b) = envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": m.compte("1000"),
            "amount": montant, "settledOn": date, "version": f["version"] }),
    )
    .await;
    assert_eq!(s, 200, "règlement : {b}");
}

/// Solde le reste de la facture (`nature`, au jour `date`) ; rend `(statut, corps)`.
async fn solder(m: &M, id: i64, nature: &str, date: &str) -> (u16, Value) {
    let (_, f) = get(&m.c, &format!("/api/v1/invoices/{id}")).await;
    envoyer(
        &m.c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/write-off"),
        json!({ "nature": nature, "settledOn": date, "version": f["version"] }),
    )
    .await
}

/// Solde le reste (`200` exigé) ; rend l'écriture du solde, lue par sa route.
async fn solder_ok(m: &M, id: i64, nature: &str, date: &str) -> Value {
    let (s, b) = solder(m, id, nature, date).await;
    assert_eq!(s, 200, "solde : {b}");
    ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await
}

/// Le dernier règlement de la facture (le solde).
async fn dernier_reglement(c: &Ctx, id: i64) -> i64 {
    let (s, l) = get(c, &format!("/api/v1/invoices/{id}/settlements")).await;
    assert_eq!(s, 200, "{l}");
    l.as_array().unwrap().last().unwrap()["id"]
        .as_i64()
        .unwrap()
}

/// Annule le règlement `sid` de la facture ; rend `(statut, corps)`.
async fn annuler(c: &Ctx, id: i64, sid: i64) -> (u16, Value) {
    envoyer(
        c,
        Method::POST,
        &format!("/api/v1/invoices/{id}/settlements/{sid}/cancel"),
        json!({}),
    )
    .await
}

/// Les lignes d'une écriture : `(compte, débit, crédit, attributs TVA)`, les
/// attributs étant `(code, rôle, groupe, base déclarée)`.
type LigneLue = (
    i64,
    Decimal,
    Decimal,
    Option<(i64, String, i64, Option<Decimal>)>,
);

fn lignes_de(e: &Value) -> Vec<LigneLue> {
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let vat = l.get("vat").filter(|v| !v.is_null()).map(|v| {
                (
                    v["codeId"].as_i64().unwrap(),
                    v["role"].as_str().unwrap().to_string(),
                    v["group"].as_i64().unwrap(),
                    v.get("baseAmount").filter(|b| !b.is_null()).map(dec_de),
                )
            });
            (
                l["accountId"].as_i64().unwrap(),
                dec_de(&l["debit"]),
                dec_de(&l["credit"]),
                vat,
            )
        })
        .collect()
}

/// Une ligne attendue sans code.
fn sans_code(compte: i64, debit: Decimal, credit: Decimal) -> LigneLue {
    (compte, debit.normalize(), credit.normalize(), None)
}

/// Une ligne de TVA due attendue au débit, codée.
fn tva_codee(c: &Ctx, debit: Decimal, code: i64, groupe: i64, base: Decimal) -> LigneLue {
    (
        c.tva_due,
        debit.normalize(),
        Decimal::ZERO,
        Some((code, "tax".to_string(), groupe, Some(base.normalize()))),
    )
}

/// Le formulaire d'une période (`200` exigé).
async fn formulaire(c: &Ctx, period: u32) -> Value {
    let (s, f) = get(c, &format!("/api/v1/vat-periods/2025/{period}/form")).await;
    assert_eq!(s, 200, "{f}");
    f
}

/// Le montant d'un chiffre de `figures`.
fn chiffre(f: &Value, b: u16) -> Decimal {
    f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["box"] == json!(b))
        .map(|x| dec_de(&x["amount"]))
        .unwrap_or_else(|| panic!("chiffre {b} absent : {f}"))
}

/// Les lignes par taux **non nulles** : `(box, taux, base, impôt)`, triées.
fn ventes_par_taux(f: &Value) -> Vec<(u64, Decimal, Decimal, Decimal)> {
    let mut v: Vec<_> = f["suppliesPerRate"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["box"].as_u64().unwrap(),
                dec_de(&l["rate"]),
                dec_de(&l["base"]),
                dec_de(&l["tax"]),
            )
        })
        .filter(|l| !l.2.is_zero() || !l.3.is_zero())
        .collect();
    v.sort();
    v
}

/// Chiffres et totaux de T3, comparés par valeur (l'échelle des chaînes
/// décimales varie : `0` et `0.0000`).
type Comparables = (
    Vec<(u64, Decimal)>,
    Vec<(String, Decimal)>,
    Vec<(u64, Decimal, Decimal, Decimal)>,
);

/// Ce que T3 compare : `figures`, `totals` et les lignes par taux non nulles.
fn chiffres_comparables(f: &Value) -> Comparables {
    let figures = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x["box"].as_u64().unwrap(), dec_de(&x["amount"])))
        .collect();
    let totals = f["totals"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), dec_de(v)))
        .collect();
    (figures, totals, ventes_par_taux(f))
}

/// Le chiffre de vente d'une catégorie en 2025.
fn chiffre_de_vente(cat: &str) -> u64 {
    u64::from(
        version_a_la_date(d(2025, 6, 1))
            .and_then(|v| v.chiffre_de_vente(cat))
            .expect("chiffre de vente daté"),
    )
}

/// La concordance d'une période (`200` exigé).
async fn concordance(c: &Ctx, period: u32) -> Value {
    let (s, b) = get(c, &format!("/api/v1/vat-periods/2025/{period}/concordance")).await;
    assert_eq!(s, 200, "{b}");
    b
}

/// Les écarts `UNCODED_LINE_ON_VAT_ACCOUNT` de la concordance, par ligne.
fn lignes_sans_code(b: &Value) -> Vec<i64> {
    b["discrepancies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "UNCODED_LINE_ON_VAT_ACCOUNT")
        .map(|e| e["lineId"].as_i64().unwrap())
        .collect()
}

/// Les identifiants des lignes d'une écriture.
fn ids_des_lignes(e: &Value) -> Vec<i64> {
    e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_i64().unwrap())
        .collect()
}

/// La facture de T1 : 1000.00 à 8,1 % (TVA 81.00), 500.00 à 2,6 % (TVA
/// 13.00), 200.00 à 0 % — TTC 1794.00 —, du 10 février 2025, recodée ligne
/// par ligne (bases et TVA par taux, le 0 % au code 220).
async fn facture_recodee(m: &M) -> (i64, i64) {
    let (id, vente) = facture(
        m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("500.00", "2.60", m.produit_reduit),
            ("200.00", "0.00", m.produit_exonere),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 2)),
            (m.produit_exonere, "200.00", vat(m.exonere, "base", 3)),
        ],
    )
    .await;
    (id, vente)
}

/// T1 : réglée de 1614.60 en mars, escompte du reste, 179.40 (10 % du TTC), le
/// 12 mai. À la main : part à 8,1 % = 179.40 × 81 / 1794 = 8.10 de TVA, base
/// 179.40 × 1000 / 1794 = 100.00 ; part à 2,6 % = 1.30 de TVA, base 50.00 ;
/// nature = 179.40 − 9.40 = 170.00 (la part à 0 %, 20.00, y reste).
async fn escompte_t1(m: &M, id: i64) -> Value {
    regler(m, id, "1614.60", "2025-03-01").await;
    solder_ok(m, id, "discount", "2025-05-12").await
}

// ---------------------------------------------------------------------------
// T1, T3 — escompte codé, puis annulé
// ---------------------------------------------------------------------------

/// T1 (#2165-1 et 2 ; AC-2, AC-3, AC-8) — les lignes de l'écriture du solde
/// reprennent les codes des lignes `tax` de la vente, groupes 1 et 2, bases
/// déclarées = bases des parts ; le formulaire du T2 porte l'escompte au 235 et
/// en diminution de chaque taux ; aucune ligne sans code à la concordance ; rien
/// pour la ligne à 0 %.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t1_un_escompte_entre_au_decompte_de_sa_periode(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(e["entryDate"], "2025-05-12");
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(170.00), dec!(0)),
            tva_codee(&m.c, dec!(8.10), m.normal, 1, dec!(100.00)),
            tva_codee(&m.c, dec!(1.30), m.reduit, 2, dec!(50.00)),
            sans_code(m.compte("1100"), dec!(0), dec!(179.40)),
        ]
    );

    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 235), dec!(150));
    assert_eq!(chiffre(&f, 200), dec!(0));
    assert_eq!(
        chiffre(&f, 220),
        dec!(0),
        "AC-8 : la part à 0 % n'y est pas"
    );
    assert_eq!(chiffre(&f, 289), dec!(150));
    assert_eq!(chiffre(&f, 299), dec!(-150));
    let mut attendu = vec![
        (
            chiffre_de_vente("normal"),
            dec!(8.1),
            dec!(-100),
            dec!(-8.1),
        ),
        (
            chiffre_de_vente("reduced"),
            dec!(2.6),
            dec!(-50),
            dec!(-1.3),
        ),
    ];
    attendu.sort();
    assert_eq!(ventes_par_taux(&f), attendu);
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(-9.4));
    let b = concordance(&m.c, 2).await;
    assert!(lignes_sans_code(&b).is_empty(), "AC-3 : {b}");
    assert_eq!(dec_de(&b["difference"]["taxDue"]), dec!(0), "{b}");
}

/// T3 (#2165-3, #2168 ; AC-4, AC-12) — l'annulation contre-passe l'écriture du
/// solde à sa date, codes recopiés ; le formulaire du T2 a les mêmes chiffres
/// qu'avant le solde (une vente du T2, 400.00 à 8,1 %, le rend non vide).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t3_l_annulation_ramene_le_decompte_a_l_etat_d_avant_le_solde(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    saisir(&m.c, vente(&m.c, "2025-04-20", m.normal, "400.00", "32.40")).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let avant = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&avant, 200), dec!(400), "montage");
    let solde = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_ne!(
        chiffres_comparables(&formulaire(&m.c, 2).await),
        chiffres_comparables(&avant),
        "le solde change le décompte"
    );

    let (s, b) = annuler(&m.c, id, dernier_reglement(&m.c, id).await).await;
    assert_eq!(s, 200, "annulation : {b}");
    let contre = ecriture_lue(&m.c, b["reversalJournalEntryId"].as_i64().unwrap()).await;
    assert_eq!(contre["entryDate"], "2025-05-12", "datée du solde");
    let miroir: Vec<LigneLue> = lignes_de(&solde)
        .into_iter()
        .map(|(compte, debit, credit, vat)| (compte, credit, debit, vat))
        .collect();
    let mut lues = lignes_de(&contre);
    let mut attendues = miroir;
    lues.sort_by_key(|l| (l.0, l.1, l.2));
    attendues.sort_by_key(|l| (l.0, l.1, l.2));
    assert_eq!(lues, attendues, "codes, rôles, groupes, bases recopiés");

    let apres = formulaire(&m.c, 2).await;
    assert_eq!(chiffres_comparables(&apres), chiffres_comparables(&avant));
    assert_eq!(chiffre(&apres, 235), dec!(0));
}

// ---------------------------------------------------------------------------
// T2 — perte sur débiteur
// ---------------------------------------------------------------------------

/// T2 (AC-2, AC-3) — perte sur débiteur après un règlement partiel de la moitié.
/// Facture 1000.00 à 8,1 % et 500.00 à 2,6 %, TTC 1594.00, réglée de 797.00 ;
/// perte de 797.00 le 15 août. À la main : 8,1 % → TVA 40.50, base 500.00 ;
/// 2,6 % → TVA 6.50, base 250.00 ; nature 750.00.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t2_une_perte_apres_un_reglement_partiel(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture(
        &m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("500.00", "2.60", m.produit_reduit),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 2)),
        ],
    )
    .await;
    regler(&m, id, "797.00", "2025-04-01").await;
    let e = solder_ok(&m, id, "bad_debt", "2025-08-15").await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(750.00), dec!(0)),
            tva_codee(&m.c, dec!(40.50), m.normal, 1, dec!(500.00)),
            tva_codee(&m.c, dec!(6.50), m.reduit, 2, dec!(250.00)),
            sans_code(m.compte("1100"), dec!(0), dec!(797.00)),
        ]
    );
    let f = formulaire(&m.c, 3).await;
    assert_eq!(chiffre(&f, 235), dec!(750));
    assert_eq!(chiffre(&f, 200), dec!(0));
    let mut attendu = vec![
        (
            chiffre_de_vente("normal"),
            dec!(8.1),
            dec!(-500),
            dec!(-40.5),
        ),
        (
            chiffre_de_vente("reduced"),
            dec!(2.6),
            dec!(-250),
            dec!(-6.5),
        ),
    ];
    attendu.sort();
    assert_eq!(ventes_par_taux(&f), attendu);
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(-47));
    assert!(lignes_sans_code(&concordance(&m.c, 3).await).is_empty());
}

// ---------------------------------------------------------------------------
// T4 — annulation refusée après le dépôt de la période du solde
// ---------------------------------------------------------------------------

/// T4 (#2165-4, AC-4) — l'escompte codé du T2, puis le dépôt du T2 :
/// l'annulation est refusée `409 VAT_PERIOD_FILED`, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t4_annulation_refusee_quand_la_periode_du_solde_est_deposee(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    escompte_t1(&m, id).await;
    deposer_initial(&m.c, 2).await;
    let compter = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let ecritures = compter("SELECT COUNT(*) FROM journal_entries").await;
    let reglements = compter("SELECT COUNT(*) FROM invoice_settlements").await;

    let (s, b) = annuler(&m.c, id, dernier_reglement(&m.c, id).await).await;
    assert_eq!((s, code_erreur(&b)), (409, "VAT_PERIOD_FILED"), "{b}");
    assert_eq!(
        compter("SELECT COUNT(*) FROM journal_entries").await,
        ecritures
    );
    assert_eq!(
        compter("SELECT COUNT(*) FROM invoice_settlements").await,
        reglements
    );
}

// ---------------------------------------------------------------------------
// T5 — frais bancaires et reste d'arrondi
// ---------------------------------------------------------------------------

/// T5 (#2165-5, AC-7) — sur des ventes recodées, des frais bancaires (5.00) puis,
/// sur une autre facture, un reste d'arrondi (0.03) : aucune ligne codée ; le
/// formulaire et la concordance du T2 ne changent pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t5_frais_bancaires_et_reste_d_arrondi_jamais_codes(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (x, _) = facture_recodee(&m).await;
    let (y, _) = facture_recodee(&m).await;
    regler(&m, x, "1789.00", "2025-03-01").await;
    regler(&m, y, "1793.97", "2025-03-01").await;
    let (f_avant, b_avant) = (formulaire(&m.c, 2).await, concordance(&m.c, 2).await);

    let frais = solder_ok(&m, x, "bank_fees", "2025-05-12").await;
    let arrondi = solder_ok(&m, y, "rounding", "2025-05-13").await;
    for e in [&frais, &arrondi] {
        assert!(lignes_de(e).iter().all(|l| l.3.is_none()), "{e}");
    }
    let (f_apres, b_apres) = (formulaire(&m.c, 2).await, concordance(&m.c, 2).await);
    assert_eq!(f_apres["figures"], f_avant["figures"]);
    assert_eq!(f_apres["totals"], f_avant["totals"]);
    assert_eq!(f_apres["lines"], f_avant["lines"]);
    assert_eq!(b_apres["discrepancies"], b_avant["discrepancies"]);
    assert_eq!(b_apres["difference"], b_avant["difference"]);
}

// ---------------------------------------------------------------------------
// T6 à T9 — les replis
// ---------------------------------------------------------------------------

/// L'écriture d'un escompte non codé de T1 (le repli) : celle de la 0.27.0.
fn repli_t1(m: &M) -> Vec<LigneLue> {
    vec![
        sans_code(m.compte("4000"), dec!(170.00), dec!(0)),
        sans_code(m.c.tva_due, dec!(8.10), dec!(0)),
        sans_code(m.c.tva_due, dec!(1.30), dec!(0)),
        sans_code(m.compte("1100"), dec!(0), dec!(179.40)),
    ]
}

/// T6 (AC-6) — vente non recodée : l'écriture du solde est le repli, et la
/// concordance signale ses deux lignes de TVA due sans code (comportement de la
/// 0.27.0) ; recodage partiel (une seule des deux lignes `tax`) : repli.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t6_vente_non_recodee_ou_recodee_en_partie_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let lignes = [
        ("1000.00", "8.10", m.compte("3000")),
        ("500.00", "2.60", m.produit_reduit),
        ("200.00", "0.00", m.produit_exonere),
    ];
    let (id, _) = facture(&m, "2025-02-10", &lignes).await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
    let ids = ids_des_lignes(&e);
    let sans = lignes_sans_code(&concordance(&m.c, 2).await);
    assert!(
        sans.contains(&ids[1]) && sans.contains(&ids[2]),
        "{sans:?} / {ids:?}"
    );

    // Recodage partiel : la seule ligne de TVA à 2,6 %, la première de la vente
    // (un appariement qui ne compterait pas les lignes la prendrait pour la
    // vente entière).
    let (id, vente) = facture(&m, "2025-02-10", &lignes).await;
    recoder(
        &m.c,
        vente,
        &[
            (m.produit_reduit, "500.00", vat(m.reduit, "base", 1)),
            (m.c.tva_due, "13.00", vat(m.reduit, "tax", 1)),
        ],
    )
    .await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m), "recodage partiel");
}

/// T7 (AC-1 b, AC-6) — vente recodée, puis son code au taux normal désactivé
/// avant le solde (rang 2, `CodeInactive`) : le solde réussit, non codé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_code_desactive_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(m.normal)
        .execute(&pool)
        .await
        .unwrap();
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// T7 bis (revue P1, R1-4 ; AC-1 b, AC-6) — vente recodée, puis la société
/// **désinscrite** au 31 mars 2025 (le solde du 12 mai tombe hors inscription,
/// rang 3, `NotRegistered`) : le solde réussit, non codé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_bis_date_du_solde_non_assujettie_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    sqlx::query("UPDATE vat_registrations SET registered_to = '2025-03-31' WHERE company_id = ?")
        .bind(m.c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// T7 ter (revue P1, R1-4 ; AC-1 b, AC-6) — vente de 2025 recodée, l'année 2026
/// réglée en **TDFN** (une ligne de TVA y est refusée, rang 5,
/// `TaxLineNotAllowed`) ; escompte du reste le 10 février 2026 : le solde
/// réussit, non codé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_ter_annee_du_solde_en_tdfn_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2026-02-10").await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// T7 quater (revue de l'Epic 85, garde « Servi » ; AC-1 b, AC-6) — document
/// **non codé** dont l'écriture de vente est recodée, l'année 2025 passée en
/// méthode effective à **contre-prestations reçues** avant le solde. Depuis
/// 87-1a (AC-8), cette année est **servie** : le solde reprend les codes de la
/// vente, au rôle `tax` (la facture, écrite en convenu, n'a aucun différé), sans
/// avertissement — la v0.29.0, où elle ne l'était pas, attendait le repli et
/// `origin_not_coded`. Le repli d'une année non servie reste tenu par
/// `t7_ter_annee_du_solde_en_tdfn_repli` — qui tient le **repli**, non la garde
/// `servi` : hors année servie, les contrôles de fond (rangs 3 et 5) replient
/// déjà (Story 87-6a1, AC-7). Ce test est le témoin positif de la garde : la
/// mutation `servi = false` le fait rougir.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_quater_annee_en_contre_prestations_recues_servie(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    sqlx::query(
        "UPDATE vat_years SET consideration = 'received', received_authorized_on = ?, \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(d(2024, 12, 1))
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (s, b) = solder(&m, id, "discount", "2025-05-12").await;
    assert_eq!(s, 200, "solde : {b}");
    assert_eq!(b["warnings"], json!([]), "{b}");
    let e = ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(170.00), dec!(0)),
            tva_codee(&m.c, dec!(8.10), m.normal, 1, dec!(100.00)),
            tva_codee(&m.c, dec!(1.30), m.reduit, 2, dec!(50.00)),
            sans_code(m.compte("1100"), dec!(0), dec!(179.40)),
        ]
    );
}

/// T7 sexies (jonction des Epics 86 et 87) — le témoin **non servi** : vente de
/// 2025 recodée, l'année 2026 réglée en **TDFN selon les contre-prestations
/// reçues**, la seule combinaison d'une année réglée en TDFN que Kesh ne sert
/// pas ; escompte du reste le 10 février 2026 : repli sans code. L'étape 1
/// (document non codé) conclut d'abord et n'avertit qu'en méthode effective.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_sexies_annee_du_solde_en_tdfn_recue_non_servie_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Received,
            received_authorized_on: Some(d(2025, 12, 1)),
            afc_reference: Some("Décision fictive".into()),
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (s, b) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "solde : {b}");
    assert_eq!(b["warnings"], json!([]), "{b}");
    let e = ecriture_lue(&m.c, b["journalEntryId"].as_i64().unwrap()).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

/// Reprise de la v0.29.0 (règle a du solde) — solde **sans ventilation** : aucune
/// base non nulle au prorata, mais une TVA non nulle, ce qu'admet un taux de la
/// société de plus de 50 % sur des bases de moins d'un centime. L'année du solde
/// n'est pas servie (TDFN selon les contre-prestations reçues, la méthode
/// effective en reçu l'étant depuis 87-1a) : le repli reste sans code, même si
/// l'écriture de vente est recodée. À la main : 0.0056 à 90 %
/// et 0.0056 à 95 % (TVA 0.01 à chaque taux), TTC 0.0312 ; réglé 0.01, reste
/// 0.0212 ; à chaque taux, base 0.0056 × 0.0212 / 0.0312 = 0.0038 → 0.00 et TVA
/// 0.01 × 0.0212 / 0.0312 = 0.0068 → 0.01 ; fraction de centime 0.0012.
/// Le recodage de #2167 ne se décide qu'avec une ventilation : recoder ce repli
/// rendait un `500` avant la jonction des Epics 86 et 87.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn solde_sans_ventilation_jamais_recode_en_annee_non_servie(pool: MySqlPool) {
    let m = monter(&pool).await;
    for (categorie, taux) in [("fictif-a", "90.00"), ("fictif-b", "95.00")] {
        let (s, b) = envoyer(
            &m.c,
            Method::POST,
            "/api/v1/vat-rates",
            json!({ "category": categorie, "rate": taux, "validFrom": "2020-01-01" }),
        )
        .await;
        assert_eq!(s, 201, "taux : {b}");
    }
    let ventes = m.compte("3000");
    let (id, vente) = facture(
        &m,
        "2025-02-10",
        &[
            ("0.0056", "90.00", ventes),
            ("0.0056", "95.00", m.produit_reduit),
        ],
    )
    .await;
    // Les deux lignes de TVA ont le même crédit : elles se désignent par leur
    // rang, non par `recoder` (compte et montant).
    let e = ecriture_lue(&m.c, vente).await;
    let tva: Vec<Value> = e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["accountId"] == json!(m.c.tva_due))
        .map(|l| l["id"].clone())
        .collect();
    assert_eq!(tva.len(), 2, "une ligne de TVA par taux : {e}");
    let (s, b) = envoyer(
        &m.c,
        Method::PATCH,
        &format!("/api/v1/journal-entries/{vente}/line-attributes"),
        json!({ "version": e["version"], "lines": [
            { "lineId": ligne_au_credit(&e, ventes, "0.0056"), "vat": vat(m.normal, "base", 1) },
            { "lineId": tva[0], "vat": vat(m.normal, "tax", 1) },
            { "lineId": ligne_au_credit(&e, m.produit_reduit, "0.0056"),
              "vat": vat(m.reduit, "base", 2) },
            { "lineId": tva[1], "vat": vat(m.reduit, "tax", 2) },
        ] }),
    )
    .await;
    assert_eq!(s, 200, "recodage : {b}");
    sqlx::query(
        "UPDATE vat_years SET method = 'net_tax_rate', periodicity = 'half_yearly', \
         consideration = 'received', received_authorized_on = ?, \
         afc_reference = 'Décision fictive' WHERE company_id = ? AND year = 2025",
    )
    .bind(d(2024, 12, 1))
    .bind(m.c.seeded.company_id)
    .execute(&pool)
    .await
    .unwrap();
    regler(&m, id, "0.01", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    let tva: Vec<LigneLue> = lignes_de(&e)
        .into_iter()
        .filter(|l| l.0 == m.c.tva_due)
        .collect();
    assert_eq!(
        tva,
        vec![sans_code(m.c.tva_due, dec!(0.01), Decimal::ZERO); 2],
        "TVA corrigée sans code : {e}"
    );
}

/// T7 quinquies (Story 86-9, R-9a : passe ciblée du correctif M1 de la reprise
/// de la 0.28.0, LOW-1) — vente de 2025 **à TVA séparée** sur une facture non
/// codée, recodée taux par taux, puis l'année 2026 réglée en **TDFN** ;
/// escompte du reste le 10 février 2026. L'année du solde est servie par la
/// TDFN (`ServiParTdfn`), non `Servi` : le repli de #2167 ne se code pas, et
/// l'étape 0 de la décision (86-4a, cas b) garde son avertissement
/// `sale_method_differs` (méthode de la date `net_tax_rate`, vente
/// `separate_vat`), que T7 ter ne lit pas. Attendus à la main : l'écriture du
/// repli de T1 (sans code), un seul avertissement. ⚠️ Ce test ne distingue pas
/// l'état d'avant M1 : en TDFN, le repli codé se replie déjà de lui-même (ligne
/// de TVA refusée, rang 5) ; il fixe le résultat, non la borne « année servie ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t7_quinquies_annee_du_solde_en_tdfn_garde_sale_method_differs(pool: MySqlPool) {
    let m = monter(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_year_in_tx(
        &mut tx,
        m.c.seeded.company_id,
        &kesh_core::accounting::vat_settings::ReglageAnnee {
            year: 2026,
            method: kesh_core::accounting::vat_codes::VatMethod::NetTaxRate,
            periodicity: kesh_core::accounting::vat_settings::VatPeriodicity::HalfYearly,
            consideration: kesh_core::accounting::vat_settings::VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let (id, _) = facture_recodee(&m).await;
    regler(&m, id, "1614.60", "2025-03-01").await;
    let (s, b) = solder(&m, id, "discount", "2026-02-10").await;
    assert_eq!(s, 200, "solde : {b}");
    assert_eq!(
        b["warnings"],
        json!([{ "code": "VAT_DOCUMENT_NOT_CODED", "details": {
            "reason": "sale_method_differs", "documentMethod": "net_tax_rate",
            "saleForm": "separate_vat", "invoiceId": id } }]),
        "{b}"
    );
}

/// T8 (AC-5, AC-1 c) — le T2 est déposé **avant** le solde, daté du T2 : `200`,
/// l'écriture est le repli, et le formulaire de la période déposée ne change
/// pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t8_periode_deposee_avant_le_solde_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, _) = facture_recodee(&m).await;
    saisir(&m.c, vente(&m.c, "2025-04-20", m.normal, "400.00", "32.40")).await;
    deposer_initial(&m.c, 2).await;
    let avant = formulaire(&m.c, 2).await;
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
    let apres = formulaire(&m.c, 2).await;
    assert_eq!(apres["figures"], avant["figures"]);
    assert_eq!(apres["totals"], avant["totals"]);
}

/// T9 (AC-1 a) — une ligne `tax` de la vente porte un code d'**achat** (posé par
/// SQL : le geste le refuserait) : repli.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t9_code_d_achat_sur_la_vente_repli(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture_recodee(&m).await;
    let e = ecriture_lue(&m.c, vente).await;
    sqlx::query("UPDATE journal_entry_lines SET vat_code_id = ? WHERE id = ?")
        .bind(m.achat)
        .bind(ligne_au_credit(&e, m.c.tva_due, "81.00"))
        .execute(&pool)
        .await
        .unwrap();
    let e = escompte_t1(&m, id).await;
    assert_eq!(lignes_de(&e), repli_t1(&m));
}

// ---------------------------------------------------------------------------
// T10 — une part s'arrondit à zéro
// ---------------------------------------------------------------------------

/// T10 — facture 1000.00 à 8,1 % (TVA 81.00) et 10.00 à 2,6 % (TVA 0.26), TTC
/// 1091.26, réglée de 1090.26 ; escompte de 1.00. À la main : 8,1 % → TVA
/// 1 × 81 / 1091.26 = 0.0742 → 0.07, base 1 × 1000 / 1091.26 = 0.9163 → 0.92 ;
/// 2,6 % → TVA 0.00024 → 0 : part omise. Une seule ligne codée, au code **du
/// taux normal** — non au premier taux de la vente (le réduit).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn t10_une_seule_part_codee_au_code_de_son_taux(pool: MySqlPool) {
    let m = monter(&pool).await;
    let (id, vente) = facture(
        &m,
        "2025-02-10",
        &[
            ("1000.00", "8.10", m.compte("3000")),
            ("10.00", "2.60", m.produit_reduit),
        ],
    )
    .await;
    recoder(
        &m.c,
        vente,
        &[
            (m.compte("3000"), "1000.00", vat(m.normal, "base", 1)),
            (m.c.tva_due, "81.00", vat(m.normal, "tax", 1)),
            (m.produit_reduit, "10.00", vat(m.reduit, "base", 2)),
            (m.c.tva_due, "0.26", vat(m.reduit, "tax", 2)),
        ],
    )
    .await;
    regler(&m, id, "1090.26", "2025-03-01").await;
    let e = solder_ok(&m, id, "discount", "2025-05-12").await;
    assert_eq!(
        lignes_de(&e),
        vec![
            sans_code(m.compte("4000"), dec!(0.93), dec!(0)),
            tva_codee(&m.c, dec!(0.07), m.normal, 1, dec!(0.92)),
            sans_code(m.compte("1100"), dec!(0), dec!(1.00)),
        ]
    );
    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 235), dec!(0.92));
    assert_eq!(
        ventes_par_taux(&f),
        vec![(
            chiffre_de_vente("normal"),
            dec!(8.1),
            dec!(-0.92),
            dec!(-0.07)
        )]
    );
}

// ---------------------------------------------------------------------------
// U6 (#2168, AC-14) — la contre-passation d'une diminution seule dans sa période
// ---------------------------------------------------------------------------

/// U6, par HTTP (AC-14, AC-16) — une diminution codée de février (rabais de
/// 100.00 au taux normal, base et TVA au débit), contre-passée en mai : sa
/// ligne de base contribue −100 au 235 du T2, mais le 235 s'arrête à zéro et
/// l'excédent est porté au 200 (`235 = 0`, `200 = 100`, `299 = 100`) ; le
/// fichier XML du T2 se construit sans refus et n'écrit aucune diminution.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn u6_contre_passation_d_une_diminution_seule_au_formulaire_et_au_xml(pool: MySqlPool) {
    let m = monter(&pool).await;
    let cid = m.c.seeded.company_id;
    let rabais = saisir(
        &m.c,
        common::xml_tva::diminution(&m.c, "2025-02-10", m.normal, "100.00", "8.10"),
    )
    .await;
    journal_entries::reverse(
        &pool,
        cid,
        rabais,
        Acteur::utilisateur(m.c.seeded.admin_user_id),
        d(2025, 5, 10),
    )
    .await
    .expect("contre-passation");
    let f = formulaire(&m.c, 2).await;
    assert_eq!(chiffre(&f, 235), dec!(0));
    assert_eq!(chiffre(&f, 200), dec!(100));
    assert_eq!(chiffre(&f, 289), dec!(0));
    assert_eq!(chiffre(&f, 299), dec!(100));
    let au_235: Decimal = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["contributions"].as_array().unwrap().iter())
        .filter(|c| c["box"] == json!(235) && c["rate"].is_null())
        .map(|c| dec_de(&c["amount"]))
        .sum();
    assert_eq!(au_235, dec!(-100), "contribution par ligne inchangée");
    assert_eq!(
        ventes_par_taux(&f),
        vec![(chiffre_de_vente("normal"), dec!(8.1), dec!(100), dec!(8.1))]
    );
    let r = requete(&m.c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert_eq!(valeur(&r.corps, "reductionOfConsideration"), None);
}
