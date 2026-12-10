//! Le montage commun des tests du fichier XML du décompte de la TVA (Story
//! 83-5b) : la requête de la route et la lecture de sa réponse (corps, en-têtes,
//! compte rendu décodé), la lecture du XML par `quick-xml`, et les **scénarios**
//! de l'AC-11, posés sur une seule société et rendus par la route — ceux que
//! `vat_xml_e2e.rs` contrôle (forme) et que `vat_xml_xsd.rs` valide contre le
//! XSD (AC-12).
//!
//! Les codes se créent par genre, chiffre, catégorie et juridiction — aucun nom
//! du jeu suisse. UID fictifs de la plage `CHE10000…`, chiffre de contrôle
//! calculé. Fixtures fictives.

use chrono::NaiveDate;
use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{ReglageAnnee, VatConsideration, VatPeriodicity};
use kesh_db::entities::VatRegistrationFields;
use kesh_db::repositories::vat_settings;
use quick_xml::events::Event;
use reqwest::header::HeaderMap;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use super::tva::{
    Ctx, acquisition, code, d, ecriture, instant, saisir, setup_a, taux_2018_2023, vat, vente,
    vente_sans_tva,
};

/// Un UID fictif valide (chiffre de contrôle calculé).
pub const UID_FICTIF: &str = "CHE100000012";
/// Un second UID fictif valide.
pub const UID_FICTIF_2: &str = "CHE100000029";
/// Un UID de la bonne forme dont le chiffre de contrôle est faux.
pub const UID_CONTROLE_FAUX: &str = "CHE100000013";
/// L'instant des scénarios : après la fin de 2025 (les périodes de 2025 et
/// d'avant sont closes, le premier trimestre 2026 est provisoire).
pub const INSTANT_DES_SCENARIOS: &str = "2026-01-15T10:00:00Z";
/// Son horodatage tel que le XML l'écrit.
pub const HORODATAGE_DES_SCENARIOS: &str = "2026-01-15T10:00:00Z";

/// Rend valide (UID fictif) le numéro de toutes les inscriptions de la société.
pub async fn uid_valide(pool: &MySqlPool, company_id: i64) {
    poser_uid(pool, company_id, UID_FICTIF).await;
}

/// Pose `numero` sur toutes les inscriptions de la société (SQL direct : l'API
/// refuse un numéro dont le chiffre de contrôle est faux).
pub async fn poser_uid(pool: &MySqlPool, company_id: i64, numero: &str) {
    sqlx::query("UPDATE vat_registrations SET vat_number = ? WHERE company_id = ?")
        .bind(numero)
        .bind(company_id)
        .execute(pool)
        .await
        .unwrap();
}

/// La réponse de la route.
pub struct Reponse {
    pub status: u16,
    pub headers: HeaderMap,
    pub corps: String,
}

impl Reponse {
    /// Le corps lu en JSON (refus).
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.corps)
            .unwrap_or_else(|_| panic!("corps JSON attendu : {}", self.corps))
    }

    /// Le compte rendu de l'en-tête `Kesh-Vat-Xml-Report`, décodé.
    pub fn compte_rendu(&self) -> Value {
        let brut = self
            .headers
            .get("kesh-vat-xml-report")
            .expect("en-tête Kesh-Vat-Xml-Report")
            .to_str()
            .expect("en-tête ASCII");
        let json = percent_encoding::percent_decode_str(brut)
            .decode_utf8()
            .expect("UTF-8");
        serde_json::from_str(&json).expect("compte rendu JSON")
    }

    /// Le nom du fichier (`filename*`, décodé).
    pub fn nom_du_fichier(&self) -> String {
        let cd = self
            .headers
            .get("content-disposition")
            .expect("Content-Disposition")
            .to_str()
            .unwrap();
        // `filename*=UTF-8'<langue>'<nom encodé>`.
        let apres = cd.split("filename*=UTF-8'").nth(1).expect("filename*");
        let encode = apres.split_once('\'').expect("langue de filename*").1;
        percent_encoding::percent_decode_str(encode)
            .decode_utf8()
            .unwrap()
            .into_owned()
    }

    /// Les codes des avertissements du compte rendu.
    pub fn avertissements(&self) -> Vec<String> {
        self.compte_rendu()["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["code"].as_str().unwrap().to_string())
            .collect()
    }
}

/// `GET <chemin>` avec le jeton donné.
pub async fn requete_avec(c: &Ctx, bearer: &str, chemin: &str) -> Reponse {
    let resp = c
        .client
        .get(format!("{}{chemin}", c.base_url))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let corps = resp.text().await.unwrap();
    Reponse {
        status,
        headers,
        corps,
    }
}

/// `GET <chemin>` par l'administrateur.
pub async fn requete(c: &Ctx, chemin: &str) -> Reponse {
    requete_avec(c, &c.admin, chemin).await
}

/// Le chemin du fichier XML d'une période, avec ses paramètres.
pub fn chemin_xml(year: i32, period: u32, params: &str) -> String {
    let base = format!("/api/v1/vat-periods/{year}/{period}/xml");
    if params.is_empty() {
        base
    } else {
        format!("{base}?{params}")
    }
}

// ---------------------------------------------------------------------------
// Lecture du XML
// ---------------------------------------------------------------------------

/// Un élément feuille : (nom local, texte), dans l'ordre du document.
pub type Feuille = (String, String);

/// Un événement du document : ouverture, fermeture (nom local), ou texte —
/// les textes et les références (`&amp;`, que `quick-xml` 0.42 rend à part)
/// réunis en un seul.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ev {
    Ouvre(String),
    Ferme(String),
    Texte(String),
}

/// Les événements du document, par `quick-xml` ; panique s'il est mal formé.
pub fn evenements(xml: &str) -> Vec<Ev> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut out: Vec<Ev> = Vec::new();
    let pousser_texte = |out: &mut Vec<Ev>, s: &str| match out.last_mut() {
        Some(Ev::Texte(t)) => t.push_str(s),
        _ => out.push(Ev::Texte(s.to_string())),
    };
    loop {
        match reader.read_event().expect("XML bien formé") {
            Event::Start(e) => out.push(Ev::Ouvre(e.local_name().as_ref().to_string())),
            Event::Empty(e) => {
                let nom = e.local_name().as_ref().to_string();
                out.push(Ev::Ouvre(nom.clone()));
                out.push(Ev::Ferme(nom));
            }
            Event::End(e) => out.push(Ev::Ferme(e.local_name().as_ref().to_string())),
            Event::Text(t) => {
                let brut = t.into_inner();
                pousser_texte(&mut out, &brut);
            }
            Event::GeneralRef(r) => {
                let c = match r.resolve_char_ref().expect("référence de caractère") {
                    Some(c) => c.to_string(),
                    None => quick_xml::escape::resolve_xml_entity(&r)
                        .expect("entité prédéfinie")
                        .to_string(),
                };
                pousser_texte(&mut out, &c);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    out
}

/// Les feuilles du document (éléments portant du texte non blanc).
pub fn feuilles(xml: &str) -> Vec<Feuille> {
    let mut pile: Vec<String> = Vec::new();
    let mut out = Vec::new();
    for e in evenements(xml) {
        match e {
            Ev::Ouvre(n) => pile.push(n),
            Ev::Ferme(_) => {
                pile.pop();
            }
            Ev::Texte(t) if !t.trim().is_empty() => {
                out.push((pile.last().cloned().unwrap_or_default(), t))
            }
            Ev::Texte(_) => {}
        }
    }
    out
}

/// Les valeurs de l'élément `nom`.
pub fn toutes(xml: &str, nom: &str) -> Vec<String> {
    feuilles(xml)
        .into_iter()
        .filter(|(n, _)| n == nom)
        .map(|(_, v)| v)
        .collect()
}

/// La valeur unique de l'élément `nom`, ou `None`.
pub fn valeur(xml: &str, nom: &str) -> Option<String> {
    let v = toutes(xml, nom);
    assert!(v.len() <= 1, "{nom} écrit {} fois", v.len());
    v.into_iter().next()
}

/// Le nombre d'éléments `nom` ouverts (feuilles ou non).
pub fn nombre(xml: &str, nom: &str) -> usize {
    evenements(xml)
        .iter()
        .filter(|e| matches!(e, Ev::Ouvre(n) if n == nom))
        .count()
}

/// Les couples (taux, base) des lignes `suppliesPerTaxRate` ou `acquisitionTax`.
pub fn lignes_de_taux(xml: &str, parent: &str) -> Vec<(String, String)> {
    let mut dans = false;
    let mut courant: Option<String> = None;
    let (mut taux, mut base) = (None, None);
    let mut out = Vec::new();
    for e in evenements(xml) {
        match e {
            Ev::Ouvre(n) => {
                if n == parent {
                    dans = true;
                }
                courant = Some(n);
            }
            Ev::Texte(t) if dans && !t.trim().is_empty() => match courant.as_deref() {
                Some("taxRate") => taux = Some(t.trim().to_string()),
                Some("turnover") => base = Some(t.trim().to_string()),
                _ => {}
            },
            Ev::Ferme(n) if n == parent => {
                dans = false;
                courant = None;
                out.push((taux.take().unwrap(), base.take().unwrap()));
            }
            Ev::Ferme(_) => courant = None,
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Les scénarios de l'AC-11
// ---------------------------------------------------------------------------

/// Un scénario : son nom, le chemin de la route, ce qu'il doit montrer.
pub struct Scenario {
    pub nom: &'static str,
    pub year: i32,
    pub period: u32,
    pub params: &'static str,
}

impl Scenario {
    pub fn chemin(&self) -> String {
        chemin_xml(self.year, self.period, self.params)
    }
}

/// Les identifiants des codes des scénarios.
pub struct CodesDesScenarios {
    pub normal: i64,
    pub reduit: i64,
    pub exportation: i64,
    pub diminution: i64,
    pub diminution_reduite: i64,
    pub option: i64,
    pub acquisition_normale: i64,
    pub acquisition_reduite: i64,
    pub achat: i64,
    pub degrevement: i64,
    pub correction: i64,
    pub subvention: i64,
}

/// Les scénarios et leurs écritures, sur la société de `c` : deux inscriptions
/// (2020 → 2022, puis dès le 15.02.2023, UID fictifs valides), les années 2023
/// (arrondi aux 5 centimes) à 2026 réglées en méthode effective trimestrielle.
pub async fn poser_les_scenarios(c: &Ctx) -> (Vec<Scenario>, CodesDesScenarios) {
    let pool = &c.pool;
    let cid = c.seeded.company_id;
    taux_2018_2023(pool, cid).await;
    let mut tx = pool.begin().await.unwrap();
    for (du, au, numero) in [
        (d(2020, 1, 1), Some(d(2022, 12, 31)), UID_FICTIF_2),
        (d(2023, 2, 15), None, UID_FICTIF),
    ] {
        vat_settings::create_registration_in_tx(
            &mut tx,
            cid,
            &VatRegistrationFields {
                registered_from: du,
                registered_to: au,
                vat_number: numero.into(),
            },
        )
        .await
        .unwrap();
    }
    for year in 2023..=2026 {
        vat_settings::create_year_in_tx(
            &mut tx,
            cid,
            &ReglageAnnee {
                year,
                method: VatMethod::Effective,
                periodicity: VatPeriodicity::Quarterly,
                consideration: VatConsideration::Agreed,
                received_authorized_on: None,
                afc_reference: None,
                prices_include_vat: false,
                round_payable_to_5ct: year == 2023,
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    let ch = |c: &'static str| (c, "CH");
    let codes = CodesDesScenarios {
        normal: code(pool, cid, ch("V"), "sale", None, Some("normal")).await,
        reduit: code(pool, cid, ch("R"), "sale", None, Some("reduced")).await,
        exportation: code(pool, cid, ch("EXP"), "sale", Some(220), None).await,
        diminution: code(pool, cid, ch("DIM"), "sale", Some(235), Some("normal")).await,
        diminution_reduite: code(pool, cid, ch("DIMR"), "sale", Some(235), Some("reduced")).await,
        option: code(pool, cid, ch("OPT"), "sale", Some(205), Some("normal")).await,
        acquisition_normale: code(
            pool,
            cid,
            ch("AQN"),
            "acquisition",
            Some(400),
            Some("normal"),
        )
        .await,
        acquisition_reduite: code(
            pool,
            cid,
            ch("AQR"),
            "acquisition",
            Some(400),
            Some("reduced"),
        )
        .await,
        achat: code(pool, cid, ch("ACH"), "purchase", Some(400), Some("normal")).await,
        degrevement: code(pool, cid, ch("C410"), "correction", Some(410), None).await,
        correction: code(
            pool,
            cid,
            ch("C415"),
            "correction",
            Some(415),
            Some("normal"),
        )
        .await,
        subvention: code(pool, cid, ch("HC"), "outside", Some(900), None).await,
    };
    let k = &codes;
    let a = &c.seeded.accounts;

    // 2025/1 — ventes à deux taux, diminution (235), option (205), exportation
    // (220), subvention (900).
    saisir(c, vente(c, "2025-02-03", k.normal, "1000.00", "81.00")).await;
    saisir(c, vente(c, "2025-02-04", k.reduit, "500.00", "13.00")).await;
    saisir(c, vente(c, "2025-02-05", k.option, "200.00", "16.20")).await;
    saisir(c, vente_sans_tva(c, "2025-02-06", k.exportation, "300.00")).await;
    saisir(
        c,
        diminution(c, "2025-02-07", k.diminution, "100.00", "8.10"),
    )
    .await;
    saisir(
        c,
        ecriture(
            "2025-02-08",
            "subvention",
            json!([
                { "accountId": a["1100"], "debit": "400.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "400.00", "vat": vat(k.subvention, "base", 1) },
            ]),
        ),
    )
    .await;

    // 2025/2 — acquisitions à deux taux (une ligne 383, taux mélangés), 410 et 415.
    saisir(
        c,
        acquisition(c, "2025-05-02", k.acquisition_normale, "8.10"),
    )
    .await;
    saisir(
        c,
        acquisition(c, "2025-05-03", k.acquisition_reduite, "2.60"),
    )
    .await;
    saisir(c, vente(c, "2025-05-04", k.normal, "2000.00", "162.00")).await;
    saisir(
        c,
        ecriture(
            "2025-05-10",
            "Dégrèvement ultérieur",
            json!([
                super::tva::tva_declaree(c.impot_prealable, k.degrevement, ("5.00", "0"), "61.73"),
                { "accountId": a["2000"], "debit": "0", "credit": "5.00" },
            ]),
        ),
    )
    .await;
    saisir(
        c,
        ecriture(
            "2025-05-11",
            "Part privée",
            json!([
                super::tva::tva_declaree(c.impot_prealable, k.correction, ("0", "8.10"), "100.00"),
                { "accountId": a["4000"], "debit": "8.10", "credit": "0" },
            ]),
        ),
    )
    .await;

    // 2025/3 — impôt préalable supérieur à l'impôt dû (510).
    saisir(c, achat(c, "2025-08-01", k.achat, "1000.00", "81.02")).await;
    saisir(c, vente(c, "2025-08-02", k.normal, "100.00", "8.10")).await;

    // 2025/4 — aucune écriture.

    // 2024/1 — base du taux réduit négative (diminution supérieure aux ventes).
    saisir(c, vente(c, "2024-02-01", k.normal, "1000.00", "81.00")).await;
    saisir(c, vente(c, "2024-02-02", k.reduit, "100.00", "2.60")).await;
    saisir(
        c,
        diminution(c, "2024-02-03", k.diminution_reduite, "300.00", "7.80"),
    )
    .await;

    // 2024/2 — arrondi aux 5 centimes par le paramètre (8,1 % de 100,70 = 8,1567).
    saisir(c, vente(c, "2024-05-02", k.normal, "100.70", "8.16")).await;

    // 2024/3 — décompte rectificatif.
    saisir(c, vente(c, "2024-08-02", k.normal, "300.00", "24.30")).await;

    // 2024/4 — exportation diminuée seule : 220 et 200 négatifs (reprise L6 :
    // le XSD dit s'il les admet).
    saisir(
        c,
        ecriture(
            "2024-11-04",
            "exportation diminuée",
            json!([
                { "accountId": a["3000"], "debit": "100.00", "credit": "0", "vat": vat(k.exportation, "base", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "100.00" },
            ]),
        ),
    )
    .await;

    // 2023/1 — inscription dès le 15.02 (TVA-0003), arrondi de l'année aux
    // 5 centimes (7,7 % de 100,80 = 7,7616).
    saisir(c, vente(c, "2023-03-01", k.normal, "100.80", "7.76")).await;

    // 2026/1 — période en cours (provisoire).
    saisir(c, vente(c, "2026-01-05", k.normal, "50.00", "4.05")).await;

    let s = |nom, year, period, params| Scenario {
        nom,
        year,
        period,
        params,
    };
    let scenarios = vec![
        s("ventes-deux-taux-235-205-220-900", 2025, 1, ""),
        s("acquisitions-deux-taux-410-415", 2025, 2, ""),
        s("avoir-510-au-centime", 2025, 3, ""),
        s("avoir-510-cinq-centimes", 2025, 3, "rounding=fiveCents"),
        s("periode-sans-ecriture", 2025, 4, ""),
        s("base-d-un-taux-negative", 2024, 1, ""),
        s(
            "cinq-centimes-par-le-parametre",
            2024,
            2,
            "rounding=fiveCents",
        ),
        s("rectificatif", 2024, 3, "submissionType=2"),
        s("exportation-negative", 2024, 4, ""),
        s(
            "inscription-en-cours-et-cinq-centimes-de-l-annee",
            2023,
            1,
            "",
        ),
        s("periode-provisoire", 2026, 1, ""),
    ];
    (scenarios, codes)
}

/// Monte la société et les scénarios, à l'instant [`INSTANT_DES_SCENARIOS`].
pub async fn monter_les_scenarios(pool: &MySqlPool) -> (Ctx, Vec<Scenario>, CodesDesScenarios) {
    let c = setup_a(pool, Some(instant(INSTANT_DES_SCENARIOS))).await;
    let (s, k) = poser_les_scenarios(&c).await;
    (c, s, k)
}

/// Une diminution d'une vente : base et TVA au débit, débiteur au crédit.
pub fn diminution(c: &Ctx, date: &str, x: i64, base: &str, tva: &str) -> Value {
    let a = &c.seeded.accounts;
    let total = base.parse::<rust_decimal::Decimal>().unwrap()
        + tva.parse::<rust_decimal::Decimal>().unwrap();
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("diminution {date}"),
        "lines": [
            { "accountId": a["3000"], "debit": base, "credit": "0", "vat": vat(x, "base", 1) },
            { "accountId": c.tva_due, "debit": tva, "credit": "0", "vat": vat(x, "tax", 1) },
            { "accountId": a["1100"], "debit": "0", "credit": total.to_string() },
        ],
    })
}

/// Un achat : charge 4000 (base), impôt préalable (tax), fournisseur 2000.
pub fn achat(c: &Ctx, date: &str, x: i64, base: &str, tva: &str) -> Value {
    let a = &c.seeded.accounts;
    let total = base.parse::<rust_decimal::Decimal>().unwrap()
        + tva.parse::<rust_decimal::Decimal>().unwrap();
    json!({
        "entryDate": date,
        "journal": "OD",
        "description": format!("achat {date}"),
        "lines": [
            { "accountId": a["4000"], "debit": base, "credit": "0", "vat": vat(x, "base", 1) },
            { "accountId": c.impot_prealable, "debit": tva, "credit": "0", "vat": vat(x, "tax", 1) },
            { "accountId": a["2000"], "debit": "0", "credit": total.to_string() },
        ],
    })
}

/// Une date de la crate en `AAAA-MM-JJ`.
pub fn jour(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

/// Une vente d'un code `DE` de fixture (taux `DE` de fixture, compte de TVA
/// étrangère due), saisie par l'API au jour `date`.
pub async fn saisir_une_vente_etrangere(c: &Ctx, date: &str) {
    let cid = c.seeded.company_id;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Taux fictif DE', 19.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&c.pool)
    .await
    .unwrap();
    let de = code(&c.pool, cid, ("VDE", "DE"), "sale", None, Some("normal")).await;
    let due_de = super::tva::compte(&c.pool, cid, "2210", "Liability", "ForeignVatPayable").await;
    let a = &c.seeded.accounts;
    saisir(
        c,
        json!({ "entryDate": date, "journal": "OD", "description": "vente DE",
            "lines": [
                { "accountId": a["1100"], "debit": "1190.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "1000.00", "vat": vat(de, "base", 1) },
                { "accountId": due_de, "debit": "0", "credit": "190.00", "vat": vat(de, "tax", 1) } ] }),
    )
    .await;
}
