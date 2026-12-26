//! Story 83-1b — le formulaire de décompte de la TVA, **par HTTP** : la liste
//! des périodes (`GET /vat-periods/{year}`) et le formulaire d'une période
//! (`GET /vat-periods/{year}/{period}/form`).
//!
//! - AC-1 : provisoire à **horloge arrêtée** (`common::horloge::avec_horloge`),
//!   la veille, le jour même et le lendemain du dernier jour, période future,
//!   nuit de Zurich ; aucune assertion de `provisional` hors d'une horloge
//!   arrêtée ;
//! - AC-2 : refus `409 VAT_FORM_UNAVAILABLE` (quatre motifs, messages des quatre
//!   locales), `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR`, ordre des
//!   contrôles ;
//! - AC-3 : la liste ×4 périodicités, inscription en cours d'année ;
//! - AC-4 : codes `DE` sans effet (JSON comparé), code désactivé compté,
//!   écriture mixte `CH`/`DE` ;
//! - AC-5 : années 2023 et 2025, deux taux dans l'année, taux désactivé après
//!   passation ;
//! - AC-7 : trace `report.generated` (session, clé d'API), rôle Consultation,
//!   refus sans trace, bras export du service ;
//! - AC-9 : groupe à plusieurs lignes de TVA, #391 (diminution, contre-passation,
//!   vente ancienne au chiffre ancien), acquisitions à deux taux et
//!   `merge_acquisitions`, #1605 (journal Banque), #390 (facture non codée),
//!   jours inscrits ; **chaque** formulaire rendu vérifie TVA-0005 et « Σ des
//!   contributions = chiffre » ([`invariants`]).
//!
//! Les codes se créent ici, par genre, chiffre, catégorie et juridiction —
//! aucun nom du jeu suisse. Les numéros de chiffre attendus se lisent dans la
//! table datée (`vat_chiffres`), jamais en dur. Fixtures fictives.

mod common;

use std::collections::BTreeMap;

use chrono::NaiveDate;
use kesh_api::middleware::auth::CurrentUser;
use kesh_api::services::acces::ContexteAcces;
use kesh_api::services::poignees::{Lecture, Trace};
use kesh_api::services::rapports::{self, Export, FormatExport};
use kesh_core::accounting::vat_chiffres::version_a_la_date;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_form::{
    CHIFFRE_AVOIR, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE, CHIFFRE_CONTRE_PRESTATIONS,
    CHIFFRE_CORRECTION_PREALABLE, CHIFFRE_DEDUCTIONS, CHIFFRE_DEGREVEMENT_ULTERIEUR,
    CHIFFRE_DIMINUTIONS, CHIFFRE_EXONEREES, CHIFFRE_IMPOT_DU, CHIFFRE_PREALABLE_CHARGES,
    CHIFFRE_PREALABLE_INVESTISSEMENTS, CHIFFRE_REDUCTION_DEDUCTION, CHIFFRES_DE_CORRECTION,
    CHIFFRES_DES_DEDUCTIONS, CodeAvertissementFormulaire, MotifFormulaireIndisponible,
};
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::{journal_entries, users};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::tva::*;

// ---------------------------------------------------------------------------
// Montage : `common::tva` (mis en commun par la Story 83-3a, AC-12)
// ---------------------------------------------------------------------------

/// Le formulaire d'une période, `200` exigé, invariants vérifiés.
async fn formulaire(c: &Ctx, year: i32, period: u32) -> Value {
    let (s, f) = get(c, &format!("/api/v1/vat-periods/{year}/{period}/form")).await;
    assert_eq!(s, 200, "{f}");
    invariants(&f);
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

/// Les lignes par taux d'une section : `(box, rate, base, tax)`.
fn par_taux(f: &Value, section: &str) -> Vec<(u16, Decimal, Decimal, Decimal)> {
    f[section]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["box"].as_u64().unwrap() as u16,
                dec_de(&l["rate"]),
                dec_de(&l["base"]),
                dec_de(&l["tax"]),
            )
        })
        .collect()
}

/// Le chiffre d'une vente imposable de catégorie `cat` à la date `j`, lu dans la
/// table datée (aucun numéro en dur).
fn chiffre_de_vente(j: NaiveDate, cat: &str) -> u16 {
    version_a_la_date(j)
        .and_then(|v| v.chiffre_de_vente(cat))
        .expect("chiffre de vente daté")
}

/// Le chiffre des acquisitions à la date `j`.
fn chiffre_d_acquisition(j: NaiveDate) -> u16 {
    version_a_la_date(j).expect("version datée").acquisition
}

/// TVA-0005 (299 = Σ des bases 3xx, 299 = 200 − 289, 289 = Σ des déductions) et
/// « Σ des contributions = chiffre » (chiffres fixes, puis par (chiffre, taux)
/// pour les lignes par taux), sur le formulaire rendu.
fn invariants(f: &Value) {
    let ventes = par_taux(f, "suppliesPerRate");
    let bases: Decimal = ventes.iter().map(|l| l.2).sum();
    let ca = chiffre(f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE);
    assert_eq!(ca, bases, "TVA-0005 : 299 ≠ Σ 3xx — {f}");
    assert_eq!(
        ca,
        chiffre(f, CHIFFRE_CONTRE_PRESTATIONS) - chiffre(f, CHIFFRE_DEDUCTIONS),
        "{f}"
    );
    let deductions: Decimal = CHIFFRES_DES_DEDUCTIONS.iter().map(|&b| chiffre(f, b)).sum();
    assert_eq!(chiffre(f, CHIFFRE_DEDUCTIONS), deductions, "{f}");

    let contributions: Vec<&Value> = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["contributions"].as_array().unwrap().iter())
        .collect();
    let calcules = [
        CHIFFRE_DEDUCTIONS,
        CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE,
        CHIFFRE_IMPOT_DU,
        CHIFFRE_AVOIR,
    ];
    // Correctif #2168, AC-16 : le 235 s'arrête à zéro, son excédent est porté
    // au 200 ; les contributions par ligne restent celles des lignes.
    let somme_sans_taux = |b: u16| -> Decimal {
        contributions
            .iter()
            .filter(|c| c["rate"].is_null() && c["box"] == json!(b))
            .map(|c| dec_de(&c["amount"]))
            .sum()
    };
    let excedent = (-somme_sans_taux(CHIFFRE_DIMINUTIONS)).max(Decimal::ZERO);
    for x in f["figures"].as_array().unwrap() {
        let b = x["box"].as_u64().unwrap() as u16;
        if calcules.contains(&b) {
            continue;
        }
        let s = if b == CHIFFRE_DIMINUTIONS || b == CHIFFRE_CONTRE_PRESTATIONS {
            somme_sans_taux(b) + excedent
        } else {
            somme_sans_taux(b)
        };
        assert_eq!(
            s.normalize(),
            dec_de(&x["amount"]),
            "Σ contributions ≠ chiffre {b} — {f}"
        );
    }
    let mut par: BTreeMap<(u16, Decimal), (Decimal, Decimal)> = BTreeMap::new();
    for c in contributions.iter().filter(|c| !c["rate"].is_null()) {
        let e = par
            .entry((c["box"].as_u64().unwrap() as u16, dec_de(&c["rate"])))
            .or_default();
        if c["part"] == "base" {
            e.0 += dec_de(&c["amount"]);
        } else {
            e.1 += dec_de(&c["amount"]);
        }
    }
    let mut lu: BTreeMap<(u16, Decimal), (Decimal, Decimal)> = BTreeMap::new();
    for l in ventes.iter().chain(par_taux(f, "acquisitions").iter()) {
        let e = lu.entry((l.0, l.1)).or_default();
        e.0 += l.2;
        e.1 += l.3;
    }
    assert_eq!(par, lu, "Σ contributions par (chiffre, taux) — {f}");
}

/// Les identifiants des lignes listées par le formulaire.
fn lignes_listees(f: &Value) -> Vec<i64> {
    f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["lineId"].as_i64().unwrap())
        .collect()
}

// ---------------------------------------------------------------------------
// AC-3 — la liste des périodes
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liste_des_periodes_selon_la_periodicite(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    let annees = [
        (2021, VatPeriodicity::Monthly, 12),
        (2022, VatPeriodicity::Quarterly, 4),
        (2023, VatPeriodicity::HalfYearly, 2),
        (2024, VatPeriodicity::Yearly, 1),
    ];
    let reglages: Vec<Annee> = annees
        .iter()
        .map(|(y, p, _)| (*y, VatMethod::Effective, *p, VatConsideration::Agreed))
        .collect();
    inscrire(&pool, cid, d(2020, 1, 1), &reglages).await;
    for (year, periodicity, n) in annees {
        let (s, l) = get(&c, &format!("/api/v1/vat-periods/{year}")).await;
        assert_eq!(s, 200, "{l}");
        assert_eq!(l["year"], year);
        assert_eq!(l["method"], "effective");
        assert_eq!(l["periodicity"], periodicity.as_str());
        assert_eq!(l["consideration"], "agreed");
        assert_eq!(l["roundPayableTo5ct"], false);
        let periodes = l["periods"].as_array().unwrap();
        assert_eq!(periodes.len(), n, "{l}");
        let mois = 12 / n as u32;
        for (i, p) in periodes.iter().enumerate() {
            let numero = i as u32 + 1;
            let du = d(year, (numero - 1) * mois + 1, 1);
            let au = du
                .checked_add_months(chrono::Months::new(mois))
                .unwrap()
                .pred_opt()
                .unwrap();
            assert_eq!(p["number"], numero, "{p}");
            assert_eq!(p["calendarFrom"], du.to_string(), "{p}");
            assert_eq!(p["calendarTill"], au.to_string(), "{p}");
            assert_eq!(p["from"], du.to_string(), "{p}");
            assert_eq!(p["till"], au.to_string(), "{p}");
            assert_eq!(p["available"], true, "{p}");
            assert!(p["unavailableReason"].is_null(), "{p}");
            assert!(p["provisional"].is_boolean(), "{p}");
        }
    }
}

/// Inscription au 15 avril : bornes ramenées, T1 `not_registered` (liste et
/// formulaire) ; mère AC-13 bis — une exportation du 10 avril est absente du 200
/// du T2 et listée sans contribution, une ligne `tax` du 10 avril rend
/// l'avertissement bloquant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_inscription_en_cours_d_annee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2025, 4, 15), &[effective_trimestrielle(2025)]).await;
    let (s, l) = get(&c, "/api/v1/vat-periods/2025").await;
    assert_eq!(s, 200, "{l}");
    let t1 = &l["periods"][0];
    assert!(t1["from"].is_null() && t1["till"].is_null(), "{t1}");
    assert_eq!(t1["available"], false);
    assert_eq!(t1["unavailableReason"], "not_registered");
    let t2 = &l["periods"][1];
    assert_eq!(t2["from"], "2025-04-15");
    assert_eq!(t2["till"], "2025-06-30");
    assert_eq!(t2["available"], true);
    let (s, b) = get(&c, "/api/v1/vat-periods/2025/1/form").await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(
        b["error"]["details"],
        json!({ "reason": "not_registered", "year": 2025, "period": "1" })
    );
    let (cle, _) = kesh_api::errors::message_formulaire_indisponible(
        MotifFormulaireIndisponible::NotRegistered,
    );
    assert_eq!(
        b["error"]["message"],
        bundle().format(&test_config().locale, cle, None)
    );

    // Avant l'inscription : posées par SQL (les contrôles de fond les refusent).
    let export = code(&pool, cid, ("EXP", "CH"), "sale", Some(220), None).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let a = &c.seeded.accounts;
    let ex = poser_sql(
        &c,
        d(2025, 4, 10),
        &[
            (a["1100"], "500", "0", None),
            (a["3000"], "0", "500", Some((export, "base", 1))),
        ],
    )
    .await;
    let tx = poser_sql(
        &c,
        d(2025, 4, 10),
        &[
            (a["1100"], "8.10", "0", None),
            (c.tva_due, "0", "8.10", Some((normal, "tax", 1))),
        ],
    )
    .await;
    // Et une exportation inscrite, le 20 avril, qui compte.
    saisir(&c, vente_sans_tva(&c, "2025-04-20", export, "300")).await;
    let f = formulaire(&c, 2025, 2).await;
    assert_eq!(chiffre(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(300));
    assert_eq!(chiffre(&f, CHIFFRE_EXONEREES), dec!(300));
    let ligne_ex = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["lineId"] == json!(ex[1]))
        .expect("exportation non inscrite listée");
    assert_eq!(ligne_ex["contributions"], json!([]), "{ligne_ex}");
    let w: Vec<&Value> = f["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["lineId"] == json!(tx[1]))
        .collect();
    assert_eq!(w.len(), 1, "{f}");
    assert_eq!(
        w[0]["code"],
        CodeAvertissementFormulaire::LineOutsideRegistration.as_str()
    );
    assert_eq!(
        w[0]["blocking"],
        CodeAvertissementFormulaire::LineOutsideRegistration.est_bloquant()
    );
}

// ---------------------------------------------------------------------------
// AC-2 — les refus
// ---------------------------------------------------------------------------

/// Les quatre motifs de `409`, leurs `details`, leur message ; la liste rend
/// `period: null` ; chaque `reason` rendue est une variante.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_nommes(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[
            effective_trimestrielle(2025),
            (
                2026,
                VatMethod::NetTaxRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
            (
                2027,
                VatMethod::FlatRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Agreed,
            ),
            (
                2028,
                VatMethod::Effective,
                VatPeriodicity::Quarterly,
                VatConsideration::Received,
            ),
            (
                2029,
                VatMethod::NetTaxRate,
                VatPeriodicity::HalfYearly,
                VatConsideration::Received,
            ),
        ],
    )
    .await;
    // `not_registered` est éprouvé par `une_inscription_en_cours_d_annee`.
    let messages = bundle();
    let config = test_config();
    let mut vus = Vec::new();
    for (chemin, motif, methode, period) in [
        (
            "/api/v1/vat-periods/2019/1/form",
            MotifFormulaireIndisponible::YearNotSet,
            None,
            json!("1"),
        ),
        // Un numéro illisible sur une année non réglée : `year_not_set` d'abord.
        (
            "/api/v1/vat-periods/2019/abc/form",
            MotifFormulaireIndisponible::YearNotSet,
            None,
            json!("abc"),
        ),
        (
            "/api/v1/vat-periods/2019",
            MotifFormulaireIndisponible::YearNotSet,
            None,
            Value::Null,
        ),
        // Story 86-5a1 (AC-26) : l'année TDFN (2026) est servie ; le cas sort de
        // la table des refus et s'affirme après la boucle.
        (
            "/api/v1/vat-periods/2027/2/form",
            MotifFormulaireIndisponible::MethodNotServed,
            Some("flat_rate"),
            json!("2"),
        ),
        // Jonction des Epics 86 et 87 : la TDFN en contre-prestations reçues est
        // la seule combinaison que le mode refuse.
        (
            "/api/v1/vat-periods/2029/1/form",
            MotifFormulaireIndisponible::ConsiderationNotServed,
            None,
            json!("1"),
        ),
    ] {
        let (s, b) = get(&c, chemin).await;
        assert_eq!(s, 409, "{chemin} : {b}");
        assert_eq!(code_erreur(&b), "VAT_FORM_UNAVAILABLE", "{chemin}");
        let details = &b["error"]["details"];
        assert_eq!(details["reason"], motif.as_str(), "{chemin} : {b}");
        let annee: i32 = chemin.split('/').nth(4).unwrap().parse().unwrap();
        assert_eq!(details["year"], annee, "{chemin}");
        assert_eq!(details["period"], period, "{chemin}");
        match methode {
            Some(m) => assert_eq!(details["method"], m, "{chemin}"),
            None => assert!(details.get("method").is_none(), "{chemin} : {b}"),
        }
        let (cle, _) = kesh_api::errors::message_formulaire_indisponible(motif);
        assert_eq!(
            b["error"]["message"],
            messages.format(&config.locale, cle, None),
            "{chemin}"
        );
        // Sens route → variante.
        let rendu = details["reason"].as_str().unwrap();
        vus.push(rendu.parse::<MotifFormulaireIndisponible>().unwrap());
    }
    // Story 86-5a1 (AC-26) : une année en TDFN est servie — sa liste porte
    // chaque période disponible, et son formulaire est rendu.
    let (s, l) = get(&c, "/api/v1/vat-periods/2026").await;
    assert_eq!(s, 200, "{l}");
    for p in l["periods"].as_array().unwrap() {
        assert_eq!(p["available"], true, "{p}");
        assert!(p["unavailableReason"].is_null(), "{p}");
    }
    let (s, f) = get(&c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f}");
    assert_eq!(f["method"], "net_tax_rate");
    // Story 87-3a (AC-19) — une année en reçu en méthode effective est servie :
    // le formulaire, et la liste (`available` vrai).
    let (s, f) = get(&c, "/api/v1/vat-periods/2028/1/form").await;
    assert_eq!(s, 200, "{f}");
    let (_, l) = get(&c, "/api/v1/vat-periods/2028").await;
    assert_eq!(l["periods"][0]["available"], true, "{l}");
    assert!(
        l["periods"][0]
            .get("unavailableReason")
            .is_none_or(Value::is_null),
        "{l}"
    );
    vus.push(MotifFormulaireIndisponible::NotRegistered); // éprouvé par l'inscription en cours d'année

    for m in MotifFormulaireIndisponible::ALL {
        assert!(vus.contains(&m), "motif non éprouvé : {m:?}");
    }
}

/// Sens variante → message : chaque motif a sa clé dans les quatre locales, et
/// la clé du `404`.
#[test]
fn chaque_motif_a_son_message_dans_les_quatre_locales() {
    let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-i18n/locales");
    let mut cles: Vec<&str> = MotifFormulaireIndisponible::ALL
        .into_iter()
        .map(|m| kesh_api::errors::message_formulaire_indisponible(m).0)
        .collect();
    cles.push("error-vat-period-not-found");
    for m in MotifFormulaireIndisponible::ALL {
        let (cle, repli) = kesh_api::errors::message_formulaire_indisponible(m);
        assert_eq!(
            cle,
            format!(
                "error-vat-form-unavailable-{}",
                m.as_str().replace('_', "-")
            )
        );
        assert!(!repli.is_empty());
    }
    for locale in ["fr-CH", "de-CH", "it-CH", "en-CH"] {
        let texte = std::fs::read_to_string(racine.join(locale).join("messages.ftl")).unwrap();
        for cle in &cles {
            let ligne = texte
                .lines()
                .find(|l| l.starts_with(&format!("{cle} = ")))
                .unwrap_or_else(|| panic!("{locale} : clé {cle} absente"));
            let valeur = ligne.split_once(" = ").unwrap().1;
            assert!(valeur.len() > 20, "{locale} : {cle} vide");
            for interdit in ["projet", "project", "progetto", "Projekt"] {
                assert!(
                    !valeur.to_lowercase().contains(&interdit.to_lowercase()),
                    "{locale} : {cle}"
                );
            }
        }
    }
}

/// `404 VAT_PERIOD_NOT_FOUND` (numéro tel qu'écrit) et `400 VALIDATION_ERROR`
/// (année) ; `01` vaut 1.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_forme(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2020, 1, 1),
        &[effective_trimestrielle(2025)],
    )
    .await;
    for (segment, ecrit) in [
        ("0", "0"),
        ("5", "5"),
        ("%2B1", "+1"),
        ("%201", " 1"),
        ("-1", "-1"),
        ("abc", "abc"),
        ("1.0", "1.0"),
        ("99999999999999999999", "99999999999999999999"),
    ] {
        let (s, b) = get(&c, &format!("/api/v1/vat-periods/2025/{segment}/form")).await;
        assert_eq!(s, 404, "{segment} : {b}");
        assert_eq!(code_erreur(&b), "VAT_PERIOD_NOT_FOUND");
        assert_eq!(
            b["error"]["details"],
            json!({ "year": 2025, "period": ecrit, "periodicity": "quarterly", "count": 4 }),
            "{segment}"
        );
    }
    let f = formulaire(&c, 2025, 1).await;
    let (s, g) = get(&c, "/api/v1/vat-periods/2025/01/form").await;
    assert_eq!(s, 200, "{g}");
    assert_eq!(g["period"]["number"], 1);
    invariants(&g);
    assert_eq!(g["figures"], f["figures"]);
    for annee in ["abc", "999", "10000", "2025.0"] {
        for chemin in [
            format!("/api/v1/vat-periods/{annee}"),
            format!("/api/v1/vat-periods/{annee}/1/form"),
        ] {
            let (s, b) = get(&c, &chemin).await;
            assert_eq!(s, 400, "{chemin} : {b}");
            assert_eq!(code_erreur(&b), "VALIDATION_ERROR");
            assert!(
                b["error"]["message"].as_str().unwrap().contains("year"),
                "{chemin} : {b}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// AC-1 — provisoire, à horloge arrêtée
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn provisoire_a_l_horloge_arretee(pool: MySqlPool) {
    let c = setup(&pool).await;
    inscrire(
        &pool,
        c.seeded.company_id,
        d(2020, 1, 1),
        &[effective_trimestrielle(2025)],
    )
    .await;
    for (moment, attendu) in [
        ("2025-03-30T12:00:00Z", true),
        ("2025-03-31T12:00:00Z", true),
        ("2025-04-01T12:00:00Z", false),
    ] {
        let url = servir(etat(&pool, Some(instant(moment)))).await;
        let (s, f) = get_avec(&c, &url, &c.admin, "/api/v1/vat-periods/2025/1/form").await;
        assert_eq!(s, 200, "{f}");
        invariants(&f);
        assert_eq!(f["period"]["provisional"], attendu, "{moment}");
        let (_, l) = get_avec(&c, &url, &c.admin, "/api/v1/vat-periods/2025").await;
        assert_eq!(l["periods"][0]["provisional"], attendu, "{moment}");
        // La période entièrement future est servie, provisoire et vide.
        let (s, f) = get_avec(&c, &url, &c.admin, "/api/v1/vat-periods/2025/4/form").await;
        assert_eq!(s, 200, "{f}");
        invariants(&f);
        assert_eq!(f["period"]["provisional"], true, "{moment}");
        assert_eq!(f["lines"], json!([]));
        assert!(
            f["figures"]
                .as_array()
                .unwrap()
                .iter()
                .all(|x| dec_de(&x["amount"]).is_zero()),
            "{f}"
        );
    }
    // 31 décembre 23 h 30 UTC = 1er janvier à Zurich : le T4 n'est plus provisoire.
    let url = servir(etat(&pool, Some(instant("2025-12-31T23:30:00Z")))).await;
    let (s, f) = get_avec(&c, &url, &c.admin, "/api/v1/vat-periods/2025/4/form").await;
    assert_eq!(s, 200, "{f}");
    invariants(&f);
    assert_eq!(f["period"]["provisional"], false, "{f}");
    let (_, l) = get_avec(&c, &url, &c.admin, "/api/v1/vat-periods/2025").await;
    assert_eq!(l["periods"][3]["provisional"], false, "{l}");
}

// ---------------------------------------------------------------------------
// AC-4 — juridiction suisse seulement
// ---------------------------------------------------------------------------

/// Codes `DE` de vente et d'achat dans la période : formulaire identique,
/// chiffre par chiffre et ligne par ligne ; un code désactivé après passation
/// compte toujours.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_codes_etrangers_sont_sans_effet(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let achat = code(
        &pool,
        cid,
        ("IP", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    saisir(&c, vente(&c, "2025-05-02", normal, "1000.00", "81.00")).await;
    let a = &c.seeded.accounts;
    saisir(
        &c,
        json!({ "entryDate": "2025-05-03", "journal": "Achats", "description": "achat",
            "lines": [
                { "accountId": a["4000"], "debit": "200.00", "credit": "0", "vat": vat(achat, "base", 1) },
                { "accountId": c.impot_prealable, "debit": "16.20", "credit": "0", "vat": vat(achat, "tax", 1) },
                { "accountId": a["2000"], "debit": "0", "credit": "216.20" } ] }),
    )
    .await;
    let sans = formulaire(&c, 2025, 2).await;
    assert_eq!(chiffre(&sans, CHIFFRE_CONTRE_PRESTATIONS), dec!(1000));
    assert_eq!(chiffre(&sans, CHIFFRE_PREALABLE_CHARGES), dec!(16.20));

    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let vente_de = code(&pool, cid, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let achat_de = code(&pool, cid, ("ADE", "DE"), "purchase", None, Some("normal")).await;
    let due_de = compte(&pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let rec_de = compte(&pool, cid, "1175", "Asset", "ForeignVatRecoverable").await;
    saisir(
        &c,
        json!({ "entryDate": "2025-05-04", "journal": "OD", "description": "vente DE",
            "lines": [
                { "accountId": a["1100"], "debit": "119.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(vente_de, "base", 1) },
                { "accountId": due_de, "debit": "0", "credit": "19.00", "vat": vat(vente_de, "tax", 1) } ] }),
    )
    .await;
    saisir(
        &c,
        json!({ "entryDate": "2025-05-05", "journal": "Achats", "description": "achat DE",
            "lines": [
                { "accountId": a["4000"], "debit": "100.00", "credit": "0", "vat": vat(achat_de, "base", 1) },
                { "accountId": rec_de, "debit": "19.00", "credit": "0", "vat": vat(achat_de, "tax", 1) },
                { "accountId": a["2000"], "debit": "0", "credit": "119.00" } ] }),
    )
    .await;
    let avec = formulaire(&c, 2025, 2).await;
    assert_eq!(avec, sans, "les lignes DE ont changé le formulaire");

    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id IN (?, ?)")
        .bind(normal)
        .bind(achat)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        formulaire(&c, 2025, 2).await,
        sans,
        "code désactivé après passation"
    );
}

/// Écriture mixte (note internationale § 7) : base `CH` d'exportation au 220,
/// TVA `DE` seule de son groupe avec sa base déclarée — la base compte au 200
/// et au 220, la ligne `DE` n'est ni aux chiffres ni aux lignes, aucun
/// avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_mixte_suisse_et_etrangere(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let export = code(&pool, cid, ("EXP", "CH"), "sale", Some(220), None).await;
    let vente_de = code(&pool, cid, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let due_de = compte(&pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let a = &c.seeded.accounts;
    let id = saisir(
        &c,
        json!({ "entryDate": "2025-05-04", "journal": "Ventes", "description": "exportation",
            "lines": [
                { "accountId": a["1100"], "debit": "119.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(export, "base", 1) },
                { "accountId": due_de, "debit": "0", "credit": "19.00",
                  "vat": { "codeId": vente_de, "role": "tax", "group": 2, "baseAmount": "100.00" } } ] }),
    )
    .await;
    let f = formulaire(&c, 2025, 2).await;
    assert_eq!(chiffre(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(100));
    assert_eq!(chiffre(&f, CHIFFRE_EXONEREES), dec!(100));
    assert_eq!(f["lines"].as_array().unwrap().len(), 1, "{f}");
    assert_eq!(f["lines"][0]["entryId"], id);
    assert_eq!(f["lines"][0]["vatCodeId"], export);
    assert_eq!(f["warnings"], json!([]), "{f}");
}

// ---------------------------------------------------------------------------
// AC-5 — le taux tel qu'il était à la date
// ---------------------------------------------------------------------------

/// 2023 rend les chiffres de vente de 2023, 2025 ceux de 2024 et après.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_chiffres_de_l_annee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    taux_2018_2023(&pool, cid).await;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[effective_trimestrielle(2023), effective_trimestrielle(2025)],
    )
    .await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let reduit = code(&pool, cid, ("R", "CH"), "sale", None, Some("reduced")).await;
    for (annee, (tn, tr)) in [(2023, ("7.70", "2.50")), (2025, ("8.10", "2.60"))] {
        let jour = format!("{annee}-05-02");
        saisir(&c, vente(&c, &jour, normal, "100.00", tn)).await;
        saisir(&c, vente(&c, &jour, reduit, "100.00", tr)).await;
        let j = d(annee, 5, 2);
        let f = formulaire(&c, annee, 2).await;
        assert_eq!(
            par_taux(&f, "suppliesPerRate"),
            vec![
                (
                    chiffre_de_vente(j, "normal"),
                    tn.parse::<Decimal>().unwrap().normalize(),
                    dec!(100),
                    tn.parse::<Decimal>().unwrap().normalize()
                ),
                (
                    chiffre_de_vente(j, "reduced"),
                    tr.parse::<Decimal>().unwrap().normalize(),
                    dec!(100),
                    tr.parse::<Decimal>().unwrap().normalize()
                ),
            ],
            "{annee}"
        );
    }
    assert_ne!(
        chiffre_de_vente(d(2023, 5, 2), "normal"),
        chiffre_de_vente(d(2025, 5, 2), "normal"),
        "montage : deux versions du formulaire"
    );
}

/// Deux taux `normal` jointifs dans l'année : deux lignes au même chiffre ; un
/// taux désactivé après passation laisse ses lignes au formulaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_taux_dans_l_annee_et_taux_desactive(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[(
            2025,
            VatMethod::Effective,
            VatPeriodicity::Yearly,
            VatConsideration::Agreed,
        )],
    )
    .await;
    sqlx::query(
        "UPDATE vat_rates SET valid_to = '2025-07-01' WHERE company_id = ? AND category = 'normal'",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from) \
         VALUES (?, 'normal', 'Normal fictif', 8.50, '2025-07-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    saisir(&c, vente(&c, "2025-03-02", normal, "100.00", "8.10")).await;
    saisir(&c, vente(&c, "2025-09-02", normal, "200.00", "17.00")).await;
    let attendu = {
        let b = chiffre_de_vente(d(2025, 9, 2), "normal");
        vec![
            (b, dec!(8.5), dec!(200), dec!(17)),
            (b, dec!(8.1), dec!(100), dec!(8.1)),
        ]
    };
    let f = formulaire(&c, 2025, 1).await;
    assert_eq!(par_taux(&f, "suppliesPerRate"), attendu);
    // Le taux du premier semestre désactivé : rien ne change.
    sqlx::query("UPDATE vat_rates SET active = FALSE WHERE company_id = ? AND rate = 8.10")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let g = formulaire(&c, 2025, 1).await;
    assert_eq!(g, f, "taux désactivé après passation");
    assert_eq!(g["warnings"], json!([]));
}

// ---------------------------------------------------------------------------
// AC-9 — le calcul de 83-1a, à travers la lecture et la route
// ---------------------------------------------------------------------------

/// Un groupe de vente à une base et deux lignes `tax` : base comptée une fois,
/// impôt = somme.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_groupe_a_plusieurs_lignes_de_tva(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let a = &c.seeded.accounts;
    saisir(
        &c,
        json!({ "entryDate": "2025-05-02", "journal": "OD", "description": "deux lignes de TVA",
            "lines": [
                { "accountId": a["1100"], "debit": "108.10", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00", "vat": vat(normal, "base", 1) },
                { "accountId": c.tva_due, "debit": "0", "credit": "4.05", "vat": vat(normal, "tax", 1) },
                { "accountId": c.tva_due, "debit": "0", "credit": "4.05", "vat": vat(normal, "tax", 1) } ] }),
    )
    .await;
    let f = formulaire(&c, 2025, 2).await;
    assert_eq!(
        par_taux(&f, "suppliesPerRate"),
        vec![(
            chiffre_de_vente(d(2025, 5, 2), "normal"),
            dec!(8.1),
            dec!(100),
            dec!(8.1)
        )]
    );
    assert_eq!(chiffre(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(100));
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(8.1));
}

/// #391 — une vente de mars et sa diminution d'août (code de diminution, puis
/// contre-passation) : le T1 garde la vente entière et ne change pas ; le T3
/// porte la diminution au 235 et réduit le chiffre de vente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_diminution_compte_dans_la_periode_de_son_ecriture(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let diminution = code(&pool, cid, ("DIM", "CH"), "sale", Some(235), Some("normal")).await;
    let mars = saisir(&c, vente(&c, "2025-03-10", normal, "1000.00", "81.00")).await;
    let t1 = formulaire(&c, 2025, 1).await;
    let b = chiffre_de_vente(d(2025, 3, 10), "normal");
    assert_eq!(
        par_taux(&t1, "suppliesPerRate"),
        vec![(b, dec!(8.1), dec!(1000), dec!(81))]
    );

    // Code de diminution, le 5 août : base et TVA au débit.
    let a = &c.seeded.accounts;
    saisir(
        &c,
        json!({ "entryDate": "2025-08-05", "journal": "OD", "description": "rabais",
            "lines": [
                { "accountId": a["3000"], "debit": "100.00", "credit": "0", "vat": vat(diminution, "base", 1) },
                { "accountId": c.tva_due, "debit": "8.10", "credit": "0", "vat": vat(diminution, "tax", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "108.10" } ] }),
    )
    .await;
    // Contre-passation de la vente de mars, datée du 20 août (recopie les codes).
    journal_entries::reverse(
        &pool,
        cid,
        mars,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2025, 8, 20),
    )
    .await
    .expect("contre-passation");
    let t3 = formulaire(&c, 2025, 3).await;
    assert_eq!(chiffre(&t3, CHIFFRE_DIMINUTIONS), dec!(1100));
    assert_eq!(chiffre(&t3, CHIFFRE_CONTRE_PRESTATIONS), dec!(0));
    assert_eq!(
        par_taux(&t3, "suppliesPerRate"),
        vec![(b, dec!(8.1), dec!(-1100), dec!(-89.1))]
    );
    assert_eq!(formulaire(&c, 2025, 1).await, t1, "le T1 ne change pas");
}

/// Décision Q-1-8 (revue P1 de 83-1a, L7) — la diminution, en 2024, d'une vente
/// de 2023 compte au chiffre et au taux de 2023 : l'historique des taux est
/// rempli par la lecture.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_diminution_d_une_vente_ancienne_au_chiffre_ancien(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    taux_2018_2023(&pool, cid).await;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[effective_trimestrielle(2023), effective_trimestrielle(2024)],
    )
    .await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let vente_2023 = saisir(&c, vente(&c, "2023-11-10", normal, "100.00", "7.70")).await;
    journal_entries::reverse(
        &pool,
        cid,
        vente_2023,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2024, 2, 10),
    )
    .await
    .expect("contre-passation");
    let f = formulaire(&c, 2024, 1).await;
    let ancien = chiffre_de_vente(d(2023, 11, 10), "normal");
    assert_ne!(
        ancien,
        chiffre_de_vente(d(2024, 2, 10), "normal"),
        "montage"
    );
    assert_eq!(
        par_taux(&f, "suppliesPerRate"),
        vec![(ancien, dec!(7.7), dec!(-100), dec!(-7.7))]
    );
}

/// Story 83-4a, décision Q-4a-1 (C-4a-14) — par HTTP : une vente de 2024 dont la
/// TVA est à l'ancien taux (posée par SQL) est signalée par
/// `VAT_FORM_RATE_OF_OTHER_PERIOD`, non bloquant, sur sa ligne `tax` ; la
/// contre-passation en 2024 d'une diminution de 2023 (base au crédit, même taux
/// ancien, `reverses_entry_id` posé par `reverse`) ne l'est pas. Les deux vont au
/// chiffre ancien (décision L5) et TVA-0005 tient.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_vente_a_l_ancien_taux_signalee_la_contre_passation_non(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    let a = c.seeded.accounts.clone();
    taux_2018_2023(&pool, cid).await;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[effective_trimestrielle(2023), effective_trimestrielle(2024)],
    )
    .await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    // Diminution de 2023 au débit, à son taux, puis contre-passée en 2024.
    let diminution = saisir(
        &c,
        ecriture(
            "2023-11-10",
            "diminution 2023",
            json!([
                { "accountId": a["3000"], "debit": "100.00", "credit": "0", "vat": vat(normal, "base", 1) },
                { "accountId": c.tva_due, "debit": "7.70", "credit": "0", "vat": vat(normal, "tax", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "107.70" },
            ]),
        ),
    )
    .await;
    let contre = journal_entries::reverse(
        &pool,
        cid,
        diminution,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2024, 2, 10),
    )
    .await
    .expect("contre-passation");
    // Vente de 2024 saisie à tort à 7,7 %.
    let fausse = poser_sql(
        &c,
        d(2024, 2, 12),
        &[
            (a["1100"], "200.00", "0", None),
            (a["3000"], "0", "200.00", Some((normal, "base", 1))),
            (c.tva_due, "0", "15.40", Some((normal, "tax", 1))),
        ],
    )
    .await;
    let f = formulaire(&c, 2024, 1).await;
    invariants(&f);
    let w = avertissements_de(&f, CodeAvertissementFormulaire::RateOfOtherPeriod);
    assert_eq!(w.len(), 1, "{f}");
    assert_eq!(w[0]["lineId"], json!(fausse[2]));
    assert_eq!(w[0]["blocking"], json!(false));
    assert_eq!(w[0]["category"], json!("normal"));
    assert_eq!(w[0]["expected"], json!("8.10"));
    assert_eq!(w[0]["found"], json!("7.70"));
    assert_ne!(w[0]["lineId"], json!(ligne_tax(&f, contre.entry.id)));
    let ancien = chiffre_de_vente(d(2023, 11, 10), "normal");
    assert_eq!(
        par_taux(&f, "suppliesPerRate"),
        vec![(ancien, dec!(7.7), dec!(300), dec!(23.1))]
    );
    assert_eq!(chiffre(&f, CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE), dec!(300));
}

/// Story 83-6 (solde ; revue P2 de 83-4a, L3) — la branche « taux postérieur »
/// de `VAT_FORM_RATE_OF_OTHER_PERIOD` vaut **quel que soit le sens** (C-4a-14) :
/// une diminution de 2023 (base au **débit**) saisie au taux de 2024 est signalée,
/// comme une vente (base au crédit) ; le test pur de 83-4a ne posait qu'une base
/// au crédit. Une garde de `posterieur` par le sens (comme `ancien`, `base > 0`)
/// rendrait ce test rouge.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_diminution_au_taux_posterieur_est_signalee_base_au_debit(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    let a = c.seeded.accounts.clone();
    taux_2018_2023(&pool, cid).await;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2023)]).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    // Diminution du 15 novembre 2023, saisie à tort au taux de 2024 (8,1 %).
    let diminution = poser_sql(
        &c,
        d(2023, 11, 15),
        &[
            (a["3000"], "100.00", "0", Some((normal, "base", 1))),
            (c.tva_due, "8.10", "0", Some((normal, "tax", 1))),
            (a["1100"], "0", "108.10", None),
        ],
    )
    .await;
    let f = formulaire(&c, 2023, 4).await;
    let w = avertissements_de(&f, CodeAvertissementFormulaire::RateOfOtherPeriod);
    assert_eq!(w.len(), 1, "{f}");
    assert_eq!(w[0]["lineId"], json!(diminution[1]));
    assert_eq!(w[0]["blocking"], json!(false));
    assert_eq!(w[0]["category"], json!("normal"));
    assert_eq!(w[0]["date"], json!("2023-11-15"));
    assert_eq!(w[0]["expected"], json!("7.70"));
    assert_eq!(w[0]["found"], json!("8.10"));
}

/// Deux acquisitions de catégories `normal` et `reduced` : deux lignes au
/// chiffre des acquisitions, et `merge_acquisitions` en voit deux taux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_acquisitions_a_deux_taux(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let aq_n = code(
        &pool,
        cid,
        ("AQN", "CH"),
        "acquisition",
        None,
        Some("normal"),
    )
    .await;
    let aq_r = code(
        &pool,
        cid,
        ("AQR", "CH"),
        "acquisition",
        None,
        Some("reduced"),
    )
    .await;
    saisir(&c, acquisition(&c, "2025-05-02", aq_n, "8.10")).await;
    saisir(&c, acquisition(&c, "2025-05-03", aq_r, "2.60")).await;
    let f = formulaire(&c, 2025, 2).await;
    let b = chiffre_d_acquisition(d(2025, 5, 2));
    let lignes = par_taux(&f, "acquisitions");
    assert_eq!(
        lignes,
        vec![
            (b, dec!(8.1), dec!(100), dec!(8.1)),
            (b, dec!(2.6), dec!(100), dec!(2.6))
        ]
    );
    // Conversion de test : (taux, base) → `RatedTurnover`.
    let rated: Vec<kesh_vat::RatedTurnover> = lignes
        .iter()
        .map(|(_, taux, base, _)| kesh_vat::RatedTurnover {
            tax_rate: kesh_vat::TaxRate::parse(&format!("{:.2}", taux)).unwrap(),
            turnover: kesh_vat::Amount::parse(&format!("{:.2}", base)).unwrap(),
        })
        .collect();
    let fusion = kesh_vat::tax::merge_acquisitions(&rated)
        .unwrap()
        .expect("deux lignes");
    assert_eq!(fusion.rates.len(), 2);
}

/// #1605 — une écriture du journal Banque, sans document, codée, compte au 200
/// et au chiffre de vente ; #390 — une facture validée dont l'écriture n'est
/// pas codée ne compte nulle part, et changer son statut ne change rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_grand_livre_code_seul_compte(pool: MySqlPool) {
    use kesh_db::entities::contact::{ContactType, NewContact, Salutation};
    use kesh_db::entities::{NewInvoice, NewInvoiceLine};
    use kesh_db::repositories::{contacts, invoices};

    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let mut corps = vente(&c, "2025-05-02", normal, "100.00", "8.10");
    corps["journal"] = json!("Banque");
    let banque = saisir(&c, corps).await;

    let contact = contacts::create(
        &pool,
        Acteur::utilisateur(c.seeded.admin_user_id),
        NewContact {
            vat_number: None,
            company_id: cid,
            contact_type: ContactType::Entreprise,
            name: "Client Fictif SA".into(),
            first_name: None,
            last_name: None,
            is_client: true,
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
        },
    )
    .await
    .unwrap()
    .id;
    let (facture, _) = invoices::create(
        &pool,
        Acteur::utilisateur(c.seeded.admin_user_id),
        NewInvoice {
            vat_rounding: Default::default(),
            reverse_charge: None,
            company_id: cid,
            contact_id: contact,
            date: d(2025, 5, 3),
            due_date: Some(d(2025, 5, 3)),
            payment_terms: None,
            project_id: None,
            lines: vec![NewInvoiceLine {
                vat_code_id: None,
                price_type: Default::default(),
                revenue_account_id: None,
                line_type: kesh_db::entities::LineType::Priced,
                description: "Prestation fictive".into(),
                quantity: dec!(1),
                unit_price: dec!(500),
                vat_rate: dec!(8.10),
            }],
        },
    )
    .await
    .unwrap();
    // Story 85-4a : la vente non codée d'avant l'Epic 85, validée sans codes.
    valider_sans_codes(&pool, cid, facture.id, c.seeded.admin_user_id).await;

    let f = formulaire(&c, 2025, 2).await;
    assert_eq!(chiffre(&f, CHIFFRE_CONTRE_PRESTATIONS), dec!(100));
    assert_eq!(
        par_taux(&f, "suppliesPerRate"),
        vec![(
            chiffre_de_vente(d(2025, 5, 2), "normal"),
            dec!(8.1),
            dec!(100),
            dec!(8.1)
        )]
    );
    let lignes = f["lines"].as_array().unwrap();
    assert_eq!(lignes.len(), 2, "{f}");
    assert!(
        lignes
            .iter()
            .all(|l| l["entryId"] == banque && l["journal"] == "Banque")
    );

    sqlx::query("UPDATE invoices SET status = 'cancelled' WHERE id = ?")
        .bind(facture.id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        formulaire(&c, 2025, 2).await,
        f,
        "le statut d'une facture n'est pas lu"
    );
    assert_eq!(lignes_listees(&f).len(), 2);
}

// ---------------------------------------------------------------------------
// AC-7 — la route, la trace, les droits
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_consultation_trace_report_generated(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let attendu = json!({ "report_type": "vat-form", "year": 2025, "period": 2,
        "period_start": "2025-04-01", "period_end": "2025-06-30" });

    // Session.
    let avant = nombre_de_traces(&pool).await;
    formulaire(&c, 2025, 2).await;
    assert_eq!(nombre_de_traces(&pool).await, avant + 1);
    let (action, actor, cle, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor.as_str(), cle),
        ("report.generated", "user", None)
    );
    assert_eq!(details, attendu);

    // Clé d'API.
    let (cle_id, jeton) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let (s, f) = get_avec(&c, &c.base_url, &jeton, "/api/v1/vat-periods/2025/2/form").await;
    assert_eq!(s, 200, "{f}");
    let (action, actor, cle, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor.as_str(), cle),
        ("report.generated", "api_key", Some(cle_id))
    );
    assert_eq!(details, attendu);
    let (s, l) = get_avec(&c, &c.base_url, &jeton, "/api/v1/vat-periods/2025").await;
    assert_eq!(s, 200, "{l}");

    // Rôle Consultation.
    let consult = users::create(
        &pool,
        NewUser {
            username: "consultation".into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: cid,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let jwt = forge_jwt(consult, "Consultation", cid);
    for chemin in [
        "/api/v1/vat-periods/2025/2/form",
        "/api/v1/vat-periods/2025",
    ] {
        let (s, b) = get_avec(&c, &c.base_url, &jwt, chemin).await;
        assert_eq!(s, 200, "{chemin} : {b}");
    }

    // La liste n'écrit aucune trace ; aucun refus non plus.
    let avant = nombre_de_traces(&pool).await;
    get(&c, "/api/v1/vat-periods/2025").await;
    for chemin in [
        "/api/v1/vat-periods/abc/1/form",
        "/api/v1/vat-periods/2025/9/form",
        "/api/v1/vat-periods/2019/1/form",
    ] {
        let (s, _) = get(&c, chemin).await;
        assert!([400, 404, 409].contains(&s), "{chemin} : {s}");
    }
    assert_eq!(
        nombre_de_traces(&pool).await,
        avant,
        "aucune trace attendue"
    );
}

/// Le bras export du service tracé, au service (la route est la 83-2a,
/// `vat_form_export_e2e.rs`) : `report.exported` et `format`,
/// en PDF et en CSV, avec un rendu factice ; un rendu en échec n'écrit rien.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_bras_export_du_service(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let acces = ContexteAcces::depuis_api(&CurrentUser {
        user_id: c.seeded.admin_user_id,
        role: Role::Admin,
        company_id: cid,
        exp: i64::MAX,
        api_key_id: None,
        idle_exp: None,
        remember: false,
    });
    let lecture = Lecture::new(pool.clone(), kesh_api::horloge::horloge_de_test());
    let trace = Trace::new(pool.clone());
    for (format, nom) in [(FormatExport::Pdf, "pdf"), (FormatExport::Csv, "csv")] {
        let r = rapports::formulaire_tva_rapport(&acces, &lecture, 2025, "3", Export(format))
            .await
            .unwrap();
        let corps = r.exporter(&trace, |_| Ok(b"x".to_vec())).await.unwrap();
        assert_eq!(corps, b"x");
        let (action, _, _, details) = derniere_trace(&pool).await;
        assert_eq!(action, "report.exported");
        assert_eq!(
            details,
            json!({ "report_type": "vat-form", "format": nom, "year": 2025, "period": 3,
                "period_start": "2025-07-01", "period_end": "2025-09-30" })
        );
    }
    let avant = nombre_de_traces(&pool).await;
    let r =
        rapports::formulaire_tva_rapport(&acces, &lecture, 2025, "3", Export(FormatExport::Pdf))
            .await
            .unwrap();
    assert!(
        r.exporter(&trace, |_| Err(kesh_api::errors::AppError::Internal(
            "rendu".into()
        )))
        .await
        .is_err()
    );
    assert_eq!(nombre_de_traces(&pool).await, avant);
}

// ---------------------------------------------------------------------------
// Story 83-4a — corrections de l'impôt préalable, part non déductible,
// acquisition au chiffre de déduction de son code (AC-8, AC-11). Ici plutôt que
// dans un fichier neuf : le montage de ce fichier sert tel quel, sans copie
// (choix C-4a-6).
// ---------------------------------------------------------------------------

/// Les avertissements d'un code.
fn avertissements_de(f: &Value, code: CodeAvertissementFormulaire) -> Vec<&Value> {
    f["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|w| w["code"] == code.as_str())
        .collect()
}

/// L'identifiant de la ligne `tax` d'une écriture listée par le formulaire.
fn ligne_tax(f: &Value, entry_id: i64) -> i64 {
    f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["entryId"] == entry_id && l["vatRole"] == "tax")
        .and_then(|l| l["lineId"].as_i64())
        .expect("ligne de TVA listée")
}

/// AC-1 : Σ des montants de `corrections` = chacun des trois chiffres de correction.
fn invariant_des_corrections(f: &Value) {
    for b in CHIFFRES_DE_CORRECTION {
        let s: Decimal = f["corrections"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["box"] == json!(b))
            .map(|x| dec_de(&x["amount"]))
            .sum();
        assert_eq!(s, chiffre(f, b), "Σ corrections ≠ {b} — {f}");
    }
}

/// AC-8 — par HTTP : un code d'achat à 50 % créé par l'API, scindé et non scindé ;
/// les trois corrections et leur motif ; une contre-passation de la correction ;
/// un code `DE` à 50 % sans effet ; la part du code changée après coup (limite
/// C-4-13) ; clé d'API et rôle Consultation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn corrections_et_part_non_deductible_par_http(pool: MySqlPool) {
    use reqwest::Method;
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let a = &c.seeded.accounts;

    let corps_achat = |deductible: &str, version: Option<i64>| {
        let mut b = json!({ "code": "ACH50", "label": "Achat partiellement déductible",
            "kind": "purchase", "formBox": CHIFFRE_PREALABLE_CHARGES, "rateCategory": "normal",
            "methods": ["effective"], "deductiblePct": deductible });
        if let Some(v) = version {
            b["version"] = json!(v);
            b["active"] = json!(true);
        }
        b
    };
    let (s, achat) = envoyer(
        &c,
        Method::POST,
        "/api/v1/vat-codes",
        corps_achat("50", None),
    )
    .await;
    assert_eq!(s, 201, "{achat}");
    let x = achat["id"].as_i64().unwrap();
    let c415 = code(
        &pool,
        cid,
        ("C415", "CH"),
        "correction",
        Some(CHIFFRE_CORRECTION_PREALABLE as i16),
        Some("normal"),
    )
    .await;
    let c410 = code(
        &pool,
        cid,
        ("C410", "CH"),
        "correction",
        Some(CHIFFRE_DEGREVEMENT_ULTERIEUR as i16),
        None,
    )
    .await;
    let c420 = code(
        &pool,
        cid,
        ("C420", "CH"),
        "correction",
        Some(CHIFFRE_REDUCTION_DEDUCTION as i16),
        None,
    )
    .await;

    // Achat scindé (part non déductible sans code sur la charge), puis non scindé.
    saisir(&c, ecriture("2025-05-02", "achat scindé", json!([
        { "accountId": a["4000"], "debit": "1000.00", "credit": "0", "vat": vat(x, "base", 1) },
        { "accountId": c.impot_prealable, "debit": "40.50", "credit": "0", "vat": vat(x, "tax", 1) },
        { "accountId": a["4000"], "debit": "40.50", "credit": "0" },
        { "accountId": a["2000"], "debit": "0", "credit": "1081.00" },
    ]))).await;
    let non_scinde = saisir(&c, ecriture("2025-05-03", "achat non scindé", json!([
        { "accountId": a["4000"], "debit": "1000.00", "credit": "0", "vat": vat(x, "base", 1) },
        { "accountId": c.impot_prealable, "debit": "81.00", "credit": "0", "vat": vat(x, "tax", 1) },
        { "accountId": a["2000"], "debit": "0", "credit": "1081.00" },
    ]))).await;
    // Les trois corrections, contreparties sans code.
    let motif = "Part privée du véhicule, art. 31 LTVA";
    let part_privee = saisir(
        &c,
        ecriture(
            "2025-05-10",
            motif,
            json!([
                tva_declaree(c.impot_prealable, c415, ("0", "8.10"), "100.00"),
                { "accountId": a["4000"], "debit": "8.10", "credit": "0" },
            ]),
        ),
    )
    .await;
    saisir(
        &c,
        ecriture(
            "2025-05-11",
            "Dégrèvement ultérieur",
            json!([
                tva_declaree(c.impot_prealable, c410, ("5.00", "0"), "61.73"),
                { "accountId": a["2000"], "debit": "0", "credit": "5.00" },
            ]),
        ),
    )
    .await;
    saisir(
        &c,
        ecriture(
            "2025-05-12",
            "Subvention reçue",
            json!([
                tva_declaree(c.impot_prealable, c420, ("0", "2.00"), "24.69"),
                { "accountId": a["4000"], "debit": "2.00", "credit": "0" },
            ]),
        ),
    )
    .await;
    // Un code `DE` à 50 %, posé par SQL avec une ligne de base (fixture).
    let de = code(
        &pool,
        cid,
        ("DE50", "DE"),
        "purchase",
        Some(CHIFFRE_PREALABLE_CHARGES as i16),
        Some("normal"),
    )
    .await;
    sqlx::query("UPDATE vat_codes SET deductible_pct = 50 WHERE id = ?")
        .bind(de)
        .execute(&pool)
        .await
        .unwrap();
    poser_sql(
        &c,
        d(2025, 5, 20),
        &[
            (a["4000"], "500.00", "0", Some((de, "base", 1))),
            // Une ligne `tax` `DE` non scindée (8,1 % de 500 déduits en entier sur
            // un code à 50 %) : si le code `DE` fuyait, elle lèverait
            // `NON_DEDUCTIBLE_NOT_SPLIT` ; sonde de la revue de code P1 (L6).
            (c.impot_prealable, "40.50", "0", Some((de, "tax", 1))),
            (a["2000"], "0", "540.50", None),
        ],
    )
    .await;

    let f = formulaire(&c, 2025, 2).await;
    invariant_des_corrections(&f);
    assert_eq!(chiffre(&f, CHIFFRE_CORRECTION_PREALABLE), dec!(8.10));
    let corrections = f["corrections"].as_array().unwrap();
    assert_eq!(corrections.len(), 3, "{f}");
    let pp = corrections
        .iter()
        .find(|x| x["entryId"] == part_privee)
        .unwrap();
    assert_eq!(pp["reason"], motif);
    assert_eq!(pp["box"], json!(CHIFFRE_CORRECTION_PREALABLE));
    assert_eq!(pp["vatCodeId"], c415);
    // Part non déductible : une entrée (le code `DE` n'y est pas).
    let nd = f["nonDeductible"].as_array().unwrap();
    assert_eq!(nd.len(), 1, "{f}");
    assert_eq!(nd[0]["vatCodeId"], x);
    assert_eq!(
        dec_de(&nd[0]["rate"]),
        dec!(8.1),
        "le taux d'un code d'achat est lu"
    );
    assert_eq!(dec_de(&nd[0]["deductiblePct"]), dec!(50));
    assert_eq!(dec_de(&nd[0]["base"]), dec!(2000));
    assert_eq!(dec_de(&nd[0]["expectedDeductible"]), dec!(81));
    assert_eq!(dec_de(&nd[0]["expectedNonDeductible"]), dec!(81));
    assert_eq!(dec_de(&nd[0]["deductedTax"]), dec!(121.50));
    let w = avertissements_de(&f, CodeAvertissementFormulaire::NonDeductibleNotSplit);
    assert_eq!(w.len(), 1, "{f}");
    assert_eq!(w[0]["lineId"], ligne_tax(&f, non_scinde));
    assert_eq!(
        (w[0]["expected"].as_str(), w[0]["found"].as_str()),
        (Some("40.50"), Some("81.00"))
    );
    assert_eq!(w[0]["blocking"], false);
    assert!(
        f["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|w| w["blocking"] == false),
        "{f}"
    );
    let figures_avant = f["figures"].clone();

    // Contre-passation de la part privée en août : 415 négatif au 3e trimestre.
    saisir(
        &c,
        ecriture(
            "2025-08-05",
            "Contre-passation de la part privée",
            json!([
                tva_declaree(c.impot_prealable, c415, ("8.10", "0"), "100.00"),
                { "accountId": a["4000"], "debit": "0", "credit": "8.10" },
            ]),
        ),
    )
    .await;
    let t3 = formulaire(&c, 2025, 3).await;
    invariant_des_corrections(&t3);
    assert_eq!(chiffre(&t3, CHIFFRE_CORRECTION_PREALABLE), dec!(-8.10));
    let w = avertissements_de(&t3, CodeAvertissementFormulaire::CorrectionNegative);
    assert_eq!(w.len(), 1, "{t3}");
    assert_eq!(w[0]["box"], json!(CHIFFRE_CORRECTION_PREALABLE));
    assert!(
        avertissements_de(
            &formulaire(&c, 2025, 2).await,
            CodeAvertissementFormulaire::CorrectionNegative
        )
        .is_empty()
    );

    // La part du code passée à 80 % après coup : l'information suit, aucun chiffre ne bouge.
    let version = achat["version"].as_i64().unwrap();
    let (s, b) = envoyer(
        &c,
        Method::PUT,
        &format!("/api/v1/vat-codes/{x}"),
        corps_achat("80", Some(version)),
    )
    .await;
    assert_eq!(s, 200, "{b}");
    let f = formulaire(&c, 2025, 2).await;
    assert_eq!(f["figures"], figures_avant);
    let nd = &f["nonDeductible"][0];
    assert_eq!(dec_de(&nd["deductiblePct"]), dec!(80));
    assert_eq!(dec_de(&nd["expectedDeductible"]), dec!(129.60));

    // Clé d'API et rôle Consultation lisent les champs neufs.
    let (_, jeton) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let consult = users::create(
        &pool,
        NewUser {
            username: "consultation".into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: cid,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    for bearer in [jeton, forge_jwt(consult, "Consultation", cid)] {
        let (s, b) = get_avec(&c, &c.base_url, &bearer, "/api/v1/vat-periods/2025/2/form").await;
        assert_eq!(s, 200, "{b}");
        assert_eq!(b["corrections"].as_array().unwrap().len(), 3);
        assert_eq!(b["nonDeductible"].as_array().unwrap().len(), 1);
    }
}

/// AC-11 — une acquisition saisie avec le code de la famille « investissements »
/// du jeu (retrouvé par genre, chiffre de déduction 405, catégorie `normal`,
/// juridiction `CH`) porte son impôt préalable au 405 et sa dette au 38x de la date.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_acquisition_au_chiffre_de_deduction_de_son_code(pool: MySqlPool) {
    use reqwest::Method;
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    let (s, r) = envoyer(&c, Method::POST, "/api/v1/vat-codes/swiss-set", json!({})).await;
    assert_eq!(s, 200, "{r}");
    let (s, liste) = get(&c, "/api/v1/vat-codes?date=2025-05-02").await;
    assert_eq!(s, 200, "{liste}");
    let famille = liste
        .as_array()
        .unwrap()
        .iter()
        .find(|x| {
            x["kind"] == "acquisition"
                && x["formBox"] == json!(CHIFFRE_PREALABLE_INVESTISSEMENTS)
                && x["rateCategory"] == "normal"
                && x["jurisdiction"] == "CH"
        })
        .expect("famille « investissements » du jeu");
    let x = famille["id"].as_i64().unwrap();
    saisir(&c, acquisition(&c, "2025-05-02", x, "8.10")).await;
    let f = formulaire(&c, 2025, 2).await;
    invariant_des_corrections(&f);
    assert_eq!(chiffre(&f, CHIFFRE_PREALABLE_INVESTISSEMENTS), dec!(8.10));
    assert_eq!(chiffre(&f, CHIFFRE_PREALABLE_CHARGES), dec!(0));
    let dette = chiffre_d_acquisition(d(2025, 5, 2));
    assert_eq!(
        par_taux(&f, "acquisitions"),
        vec![(dette, dec!(8.1), dec!(100), dec!(8.10))]
    );
    assert!(f["warnings"].as_array().unwrap().is_empty(), "{f}");
}
